use crate::{
    Anchor, BlobStore, Body, Entry, INLINE_LIMIT, LogRecord, Metadata, StoreError, bodies,
    frame::{self, Frame, HEADER, MAX_RECORD},
    record::{self, LOG_DOMAIN},
    repair::Repair,
    segments::{self, SEGMENT, Segments},
    steps::{Step, Steps},
};
use forl_types::Digest32;
use std::{
    fs::OpenOptions,
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy)]
pub(crate) struct Position {
    start: u64,
    end: u64,
    pub(crate) digest: Digest32,
}

/// The provisional log, for its one writer. The OS holds the writer lock until drop.
///
/// Nothing outside this crate can change a committed record: a read hands out a copy, and the positions of the
/// records are private (INV-STORE-01). A correction is a new record.
///
/// ```compile_fail,E0616
/// fn rewrite(journal: &mut forl_store::Journal) {
///     journal.records.pop();
/// }
/// ```
pub struct Journal {
    pub(crate) root: PathBuf,
    log: Segments,
    /// Where the next record goes.
    tail: u64,
    blobs: BlobStore,
    pub(crate) records: Vec<Position>,
    poisoned: bool,
    pub(crate) steps: Steps,
}

impl Journal {
    pub fn create(root: &Path) -> Result<Self, StoreError> {
        Self::acquire(root, true, Steps::default())
    }

    /// Requires an existing journal. An absent authority cannot silently become an empty one.
    pub fn open(root: &Path) -> Result<Self, StoreError> {
        Self::acquire(root, false, Steps::default())
    }

    /// [`Self::create`] or [`Self::open`], with the watcher of [`Self::watch_steps`] told from the first step on.
    #[doc(hidden)]
    pub fn watched(
        root: &Path,
        create: bool,
        watcher: impl FnMut(Step) + Send + 'static,
    ) -> Result<Self, StoreError> {
        Self::acquire(root, create, Steps::told_to(watcher))
    }

    fn acquire(root: &Path, create: bool, steps: Steps) -> Result<Self, StoreError> {
        let path = root.join(SEGMENT);
        let mut how = OpenOptions::new();
        how.read(true).write(true);
        if create && segments::later(root)? > 0 {
            return Err(StoreError::Invalid(
                "the folder holds segments of another journal",
            ));
        }
        let file = how
            .clone()
            .create_new(create)
            .open(&path)
            .map_err(|source| {
                if create {
                    StoreError::io(&path, source)
                } else {
                    StoreError::SegmentUnreadable {
                        path: path.clone(),
                        source,
                    }
                }
            })?;
        file.try_lock()
            .map_err(|e| StoreError::io(&path, e.into()))?;
        let mut log = Segments::one(path, file);
        log.join(root, &how)?;
        // This syncs `root`, and with it the name of a segment that was created just now.
        let blobs = BlobStore::open_with(root, steps.clone())?;
        let mut journal = Self {
            root: root.to_owned(),
            log,
            tail: 0,
            blobs,
            records: Vec::new(),
            poisoned: false,
            steps,
        };
        journal.replay()?;
        Ok(journal)
    }

    /// Tell `watcher` of every step of the durability order (§62.3) that this journal and its blobs take from now on,
    /// each when it has returned. For tests that stop a commit between two steps.
    #[doc(hidden)]
    pub fn watch_steps(&mut self, watcher: impl FnMut(Step) + Send + 'static) {
        self.steps = Steps::told_to(watcher);
        self.blobs.steps = self.steps.clone();
    }

    pub fn head(&self) -> Anchor {
        self.records
            .last()
            .map_or_else(Anchor::genesis, |r| Anchor {
                seq: self.records.len() as u64,
                head: r.digest,
            })
    }

    pub fn blobs(&self) -> &BlobStore {
        &self.blobs
    }

    /// Write an independent, reachable-only copy under the current writer lock.
    /// Keep the returned anchor separately for offline verification or restore.
    pub fn backup_to(&mut self, dest: &Path) -> Result<Anchor, StoreError> {
        if self.poisoned {
            return Err(StoreError::ReopenRequired);
        }
        let expected = self.head();
        crate::snapshot::copy_snapshot(&mut self.log, &self.root, expected, dest, &self.steps)?;
        Ok(expected)
    }

    /// Build the MMR accumulator over all acknowledged record digests in this journal.
    pub fn mmr(&self) -> crate::MmrAccumulator {
        let digests: Vec<Digest32> = self.records.iter().map(|r| r.digest).collect();
        crate::MmrAccumulator::from_digests(&digests)
    }

    /// Current bagged MMR root digest over all acknowledged records (§62.3, §62.7 step 5).
    pub fn mmr_root(&self) -> Digest32 {
        self.mmr().root()
    }

    /// Produce an MMR inclusion proof for 1-based sequence `seq` against the current root.
    pub fn inclusion_proof(&self, seq: u64) -> Result<crate::MmrProof, StoreError> {
        let idx = seq
            .checked_sub(1)
            .and_then(|n| usize::try_from(n).ok())
            .filter(|&i| i < self.records.len())
            .ok_or(StoreError::Invalid("MMR proof sequence out of range"))?;
        self.mmr().prove(seq, self.records[idx].digest)
    }

    /// Build a §62.3 [`Checkpoint`] anchoring the current head, MMR root, and optional projection digest.
    pub fn checkpoint(&self, projection: Option<Digest32>) -> crate::Checkpoint {
        let head = self.head();
        crate::Checkpoint {
            seq: head.seq,
            head: head.head,
            mmr_root: self.mmr_root(),
            projection,
            signature: None,
        }
    }

    /// The header of the segment that is written now.
    pub fn segment_header(&self) -> crate::SegmentHeader {
        let from = self.log.last_from();
        let before = self.records.partition_point(|record| record.start < from);
        let head = match before.checked_sub(1) {
            None => Anchor::genesis(),
            Some(last) => Anchor {
                seq: before as u64,
                head: self.records[last].digest,
            },
        };
        segments::header(self.log.count() as u32 - 1, head)
    }

    /// Begin a new segment and return its header. The files before it are never written again. A segment without a record
    /// is not ended, so a second call in a row changes nothing. §62.3 gives no size, so whoever owns the log says when.
    pub fn rotate(&mut self) -> Result<crate::SegmentHeader, StoreError> {
        if self.poisoned {
            return Err(StoreError::ReopenRequired);
        }
        let last = self.records.last();
        if last.is_some_and(|record| record.start >= self.log.last_from()) {
            // If this fails, only reopening tells whether the new file has its name.
            self.poisoned = true;
            self.tail = self.log.add(&self.root, self.head(), &self.steps)?;
            self.poisoned = false;
        }
        Ok(self.segment_header())
    }

    /// How many bytes [`Self::append`] writes for this record: its frame, and its body if that becomes a blob. A blob that
    /// is there already is counted as a new one.
    pub(crate) fn size_of(&self, meta: &Metadata, bytes: &[u8]) -> u64 {
        let (body, blob) = if bytes.len() <= INLINE_LIMIT {
            (Body::Inline(bytes.to_vec()), 0)
        } else {
            (Body::Cas(crate::CasRef::for_bytes(bytes)), bytes.len())
        };
        let meta = meta.clone();
        let record = record::encode(0, Anchor::genesis().head, &Entry::Data { meta, body });
        (HEADER + record.len() + 32 + blob) as u64
    }

    pub fn append(
        &mut self,
        expected: Anchor,
        meta: Metadata,
        bytes: &[u8],
    ) -> Result<Anchor, StoreError> {
        if self.poisoned {
            return Err(StoreError::ReopenRequired);
        }
        let actual = self.head();
        if actual != expected {
            return Err(StoreError::StaleAnchor { expected, actual });
        }
        if meta
            .corrects
            .is_some_and(|seq| seq == 0 || seq > actual.seq)
        {
            return Err(StoreError::Invalid("correction target is outside the log"));
        }
        // Whatever cites a blob waits here until that blob is durable, whichever call the record comes from.
        if let Some(blob) = bodies::cited(&meta.schema, bytes) {
            self.blobs.confirm(blob)?;
        }
        let body = if bytes.len() <= INLINE_LIMIT {
            Body::Inline(bytes.to_vec())
        } else {
            Body::Cas(self.blobs.put(bytes)?)
        };
        self.append_entry(&Entry::Data { meta, body })
    }

    // Failure after the first filesystem operation leaves this handle poisoned.
    // Reopening establishes whether this sequence reached the verified prefix.
    fn append_entry(&mut self, entry: &Entry) -> Result<Anchor, StoreError> {
        let prev = self.head();
        let seq = prev
            .seq
            .checked_add(1)
            .ok_or(StoreError::Invalid("sequence overflow"))?;
        let bytes = record::encode(seq, prev.head, entry);
        if bytes.len() > MAX_RECORD {
            return Err(StoreError::Invalid("record metadata too large"));
        }
        // The whole record, its metadata too. The blob store scans what a record only names.
        if crate::contains_secret_marker(&bytes) {
            return Err(StoreError::Invalid(
                "INV-STORE-03: a record may not hold a private key or a secret",
            ));
        }
        let digest = Digest32::of(LOG_DOMAIN, &bytes);
        let start = self.tail;
        let end = start
            .checked_add((HEADER + bytes.len() + 32) as u64)
            .ok_or(StoreError::Invalid("file offset overflow"))?;
        self.poisoned = true;
        self.log
            .seek(SeekFrom::Start(start))
            .and_then(|_| {
                self.steps.after(Step::RecordWritten, || {
                    frame::write(&mut self.log, &bytes, digest)
                })
            })
            .map_err(|e| self.log.error(e))?;
        self.log.sync(&self.steps)?;
        self.records.push(Position { start, end, digest });
        self.tail = end;
        self.poisoned = false;
        Ok(Anchor { seq, head: digest })
    }

    /// Verify the record on every read, and the blobs that it rests on: the one that holds its body, and the one that a
    /// vintage or a migration cites.
    pub fn read(&mut self, seq: u64) -> Result<Option<LogRecord>, StoreError> {
        let Some(i) = seq.checked_sub(1).and_then(|n| usize::try_from(n).ok()) else {
            return Ok(None);
        };
        let Some(&pos) = self.records.get(i) else {
            return Ok(None);
        };
        let record = self.read_position(seq, pos)?;
        if let Entry::Data { meta, body } = &record.entry {
            bodies::verified(&self.blobs, &meta.schema, body)?;
        }
        Ok(Some(record))
    }

    fn read_position(&mut self, seq: u64, pos: Position) -> Result<LogRecord, StoreError> {
        let size = self.log.end_at(pos.start)?;
        let frame = frame::read(&mut self.log, pos.start, size).map_err(|e| match e {
            StoreError::Corrupt { .. } => StoreError::RecordMismatch { seq },
            other => other,
        })?;
        let Frame::Record(record, end) = frame else {
            return Err(StoreError::RecordMismatch { seq });
        };
        if end != pos.end
            || record.anchor
                != (Anchor {
                    seq,
                    head: pos.digest,
                })
        {
            return Err(StoreError::RecordMismatch { seq });
        }
        Ok(record)
    }

    /// Fold the data events visible at a retained sequence/digest and a pair of
    /// available/recorded cutoffs. Correction records retain their target sequence.
    /// The projector owns interpretation of schemas, supersession and rights.
    pub fn project_as_of<T>(
        &mut self,
        through: Anchor,
        query: &forl_types::AxisAsOf,
        mut state: T,
        mut apply: impl FnMut(&mut T, Anchor, Metadata, Vec<u8>) -> Result<(), StoreError>,
    ) -> Result<T, StoreError> {
        self.visit_prefix(through, |blobs, record| {
            if let Entry::Data { meta, body } = record.entry {
                let visible = meta
                    .stamp
                    .visible_as_of(query)
                    .map_err(|e| StoreError::Stamp(forl_types::TimeDecodeError::Refusal(e)))?;
                if visible {
                    let bytes = match body {
                        Body::Inline(bytes) => bytes,
                        Body::Cas(blob) => blobs.read(blob)?,
                    };
                    apply(&mut state, record.anchor, meta, bytes)?;
                }
            }
            Ok(())
        })?;
        Ok(state)
    }

    pub(crate) fn visit_prefix(
        &mut self,
        through: Anchor,
        visit: impl FnMut(&BlobStore, LogRecord) -> Result<(), StoreError>,
    ) -> Result<(), StoreError> {
        self.visit_range(Anchor::genesis(), through, visit)
    }

    /// Refuse an anchor this log does not hold: a sequence past the head, or a digest that is not the log's at that
    /// sequence. The genesis anchor is always held.
    pub(crate) fn check_member(&self, anchor: Anchor) -> Result<(), StoreError> {
        let count = usize::try_from(anchor.seq)
            .ok()
            .filter(|&n| n <= self.records.len())
            .ok_or_else(|| StoreError::StaleAnchor {
                expected: anchor,
                actual: self.head(),
            })?;
        let actual = match count.checked_sub(1) {
            None => Anchor::genesis(),
            Some(i) => Anchor {
                seq: anchor.seq,
                head: self.records[i].digest,
            },
        };
        if actual != anchor {
            return Err(StoreError::StaleAnchor {
                expected: anchor,
                actual,
            });
        }
        Ok(())
    }

    /// Visit the records after `after` through `through`, in sequence order. Both anchors must be held by this log,
    /// and `after` must not be past `through`.
    pub(crate) fn visit_range(
        &mut self,
        after: Anchor,
        through: Anchor,
        mut visit: impl FnMut(&BlobStore, LogRecord) -> Result<(), StoreError>,
    ) -> Result<(), StoreError> {
        if self.poisoned {
            return Err(StoreError::ReopenRequired);
        }
        self.check_member(through)?;
        self.check_member(after)?;
        if after.seq > through.seq {
            return Err(StoreError::StaleAnchor {
                expected: through,
                actual: after,
            });
        }
        // Both sequences were checked against `self.records`, so they fit in usize.
        for i in after.seq as usize..through.seq as usize {
            let pos = self.records[i];
            let record = self.read_position(i as u64 + 1, pos)?;
            visit(&self.blobs, record)?;
        }
        Ok(())
    }

    /// Put the log's last record on the disk for certain. The writer before this one may have written it and then
    /// failed to sync it. A system may count such pages as written, and a second sync would then succeed and do
    /// nothing, so the same bytes are written once more. Every earlier record was synced before its successor, and every
    /// earlier segment before the next one began.
    fn settle(&mut self) -> Result<(), StoreError> {
        let last = self.records.last();
        if let Some(&Position { start, end, .. }) =
            last.filter(|record| record.start >= self.log.last_from())
        {
            let mut frame = vec![0; (end - start) as usize];
            self.log
                .seek(SeekFrom::Start(start))
                .and_then(|_| self.log.read_exact(&mut frame))
                .and_then(|()| self.log.seek(SeekFrom::Start(start)))
                .and_then(|_| {
                    self.steps
                        .after(Step::RecordWritten, || self.log.write_all(&frame))
                })
                .map_err(|e| self.log.error(e))?;
        }
        self.log.sync(&self.steps)
    }

    fn replay(&mut self) -> Result<(), StoreError> {
        let size = self.log.size()?;
        let pending = Repair::load(&self.root)?;
        for segment in 0..self.log.count() {
            self.tail = self.log.begin(segment, self.head())?;
            let stop = self.log.end_of(segment)?;
            while self.tail < stop {
                let start = self.tail;
                let previous = self.head();
                match frame::read(&mut self.log, start, stop)? {
                    Frame::Record(record, end) => {
                        if record.anchor.seq != previous.seq + 1 || record.prev != previous.head {
                            return Err(StoreError::Corrupt { offset: start });
                        }
                        self.records.push(Position {
                            start,
                            end,
                            digest: record.anchor.head,
                        });
                        self.tail = end;
                    }
                    // A segment was whole when the next one began.
                    Frame::Partial if segment + 1 < self.log.count() => {
                        return Err(StoreError::Corrupt { offset: start });
                    }
                    Frame::Partial => {
                        frame::check_tail(&mut self.log, start, stop, previous.seq + 1)?;
                        break;
                    }
                }
            }
        }

        // Nothing has been written yet: a log that ends before its checkpoint is refused as it stands.
        self.check_checkpoint()?;
        let start = self.tail;
        let repair = match pending {
            Some(r) if self.head() == r.prev && start == r.start => r,
            Some(r) => {
                // A complete event may have reached disk just before the process died.
                let event = Entry::RecoveredTail {
                    discarded_bytes: r.lost,
                };
                let seq = r
                    .prev
                    .seq
                    .checked_add(1)
                    .ok_or(StoreError::Corrupt { offset: r.start })?;
                let digest = Digest32::of(LOG_DOMAIN, &record::encode(seq, r.prev.head, &event));
                if self.head() != (Anchor { seq, head: digest })
                    || start != size
                    || self.records.last().is_none_or(|p| p.start != r.start)
                {
                    return Err(StoreError::Corrupt { offset: r.start });
                }
                self.settle()?;
                return Repair::clear(&self.root, &self.steps);
            }
            None if size > start => {
                let r = Repair {
                    start,
                    prev: self.head(),
                    lost: size - start,
                };
                r.persist(&self.root, &self.steps)?;
                r
            }
            None => return self.settle(),
        };
        self.log.cut(start, &self.steps)?;
        self.append_entry(&Entry::RecoveredTail {
            discarded_bytes: repair.lost,
        })?;
        Repair::clear(&self.root, &self.steps)
    }
}
