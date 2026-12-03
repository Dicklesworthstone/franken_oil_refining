use crate::{
    Anchor, BlobStore, Body, Entry, INLINE_LIMIT, LogRecord, Metadata, StoreError,
    frame::{self, Frame, HEADER, MAX_RECORD},
    record::{self, LOG_DOMAIN},
    repair::{Repair, sync_dir},
};
use forl_types::Digest32;
use std::{
    fs::{File, OpenOptions},
    io::{Seek, SeekFrom},
    path::{Path, PathBuf},
};

pub(crate) const SEGMENT: &str = "journal.provisional";

#[derive(Clone, Copy)]
struct Position {
    start: u64,
    end: u64,
    digest: Digest32,
}

/// A single-segment provisional log. The OS holds the writer lock until drop.
pub struct Journal {
    root: PathBuf,
    path: PathBuf,
    file: File,
    blobs: BlobStore,
    records: Vec<Position>,
    poisoned: bool,
}

impl Journal {
    pub fn create(root: &Path) -> Result<Self, StoreError> {
        Self::acquire(root, true)
    }

    /// Requires an existing journal. An absent authority cannot silently become an empty one.
    pub fn open(root: &Path) -> Result<Self, StoreError> {
        Self::acquire(root, false)
    }

    fn acquire(root: &Path, create: bool) -> Result<Self, StoreError> {
        let path = root.join(SEGMENT);
        let file = OpenOptions::new()
            .read(true)
            .write(true)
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
        sync_dir(root)?;
        let mut journal = Self {
            root: root.to_owned(),
            path,
            file,
            blobs: BlobStore::open(root)?,
            records: Vec::new(),
            poisoned: false,
        };
        journal.replay()?;
        Ok(journal)
    }

    pub fn head(&self) -> Anchor {
        self.records
            .last()
            .map_or_else(Anchor::genesis, |r| Anchor {
                seq: self.records.len() as u64,
                head: r.digest,
            })
    }

    fn end(&self) -> u64 {
        self.records.last().map_or(0, |r| r.end)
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
        crate::snapshot::copy_snapshot(&mut self.file, &self.root, expected, dest)?;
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

    /// Segment header describing this provisional segment (segment 0, first_seq 1, genesis prev).
    pub fn segment_header(&self) -> crate::SegmentHeader {
        crate::SegmentHeader {
            segment: 0,
            first_seq: 1,
            prev_last: Anchor::genesis().head,
            codec: crate::SegmentHeader::PROVISIONAL_CODEC_V1,
        }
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
        if crate::contains_secret_marker(bytes) {
            return Err(StoreError::Invalid(
                "INV-STORE-03: payload contains a forbidden secret/key marker",
            ));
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
        let digest = Digest32::of(LOG_DOMAIN, &bytes);
        let start = self.end();
        let end = start
            .checked_add((HEADER + bytes.len() + 32) as u64)
            .ok_or(StoreError::Invalid("file offset overflow"))?;
        self.poisoned = true;
        self.file
            .seek(SeekFrom::Start(start))
            .and_then(|_| frame::write(&mut self.file, &bytes, digest))
            .and_then(|()| self.file.sync_all())
            .map_err(|e| StoreError::io(&self.path, e))?;
        self.records.push(Position { start, end, digest });
        self.poisoned = false;
        Ok(Anchor { seq, head: digest })
    }

    /// Verify both the record and its referenced blob on every read.
    pub fn read(&mut self, seq: u64) -> Result<Option<LogRecord>, StoreError> {
        let Some(i) = seq.checked_sub(1).and_then(|n| usize::try_from(n).ok()) else {
            return Ok(None);
        };
        let Some(&pos) = self.records.get(i) else {
            return Ok(None);
        };
        let size = self.file_size()?;
        let record = self.read_position(seq, pos, size)?;
        if let Entry::Data {
            body: Body::Cas(blob),
            ..
        } = &record.entry
        {
            self.blobs.read(*blob)?;
        }
        Ok(Some(record))
    }

    fn file_size(&self) -> Result<u64, StoreError> {
        self.file
            .metadata()
            .map(|stat| stat.len())
            .map_err(|e| StoreError::io(&self.path, e))
    }

    fn read_position(
        &mut self,
        seq: u64,
        pos: Position,
        size: u64,
    ) -> Result<LogRecord, StoreError> {
        let frame =
            frame::read(&mut self.file, &self.path, pos.start, size).map_err(|e| match e {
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
        let size = self.file_size()?;
        // Both sequences were checked against `self.records`, so they fit in usize.
        for i in after.seq as usize..through.seq as usize {
            let pos = self.records[i];
            let record = self.read_position(i as u64 + 1, pos, size)?;
            visit(&self.blobs, record)?;
        }
        Ok(())
    }

    fn replay(&mut self) -> Result<(), StoreError> {
        let size = self
            .file
            .metadata()
            .map_err(|e| StoreError::io(&self.path, e))?
            .len();
        let pending = Repair::load(&self.root)?;
        while self.end() < size {
            let start = self.end();
            let previous = self.head();
            match frame::read(&mut self.file, &self.path, start, size)? {
                Frame::Record(record, end) => {
                    if record.anchor.seq != previous.seq + 1 || record.prev != previous.head {
                        return Err(StoreError::Corrupt { offset: start });
                    }
                    self.records.push(Position {
                        start,
                        end,
                        digest: record.anchor.head,
                    });
                }
                Frame::Partial => {
                    frame::check_tail(&mut self.file, &self.path, start, size, previous.seq + 1)?;
                    break;
                }
            }
        }

        let start = self.end();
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
                self.file
                    .sync_all()
                    .map_err(|e| StoreError::io(&self.path, e))?;
                return Repair::clear(&self.root);
            }
            None if size > start => {
                let r = Repair {
                    start,
                    prev: self.head(),
                    lost: size - start,
                };
                r.persist(&self.root)?;
                r
            }
            // A previous writer may have completed the frame but failed its fsync.
            None => {
                return self
                    .file
                    .sync_all()
                    .map_err(|e| StoreError::io(&self.path, e));
            }
        };
        self.file
            .set_len(start)
            .and_then(|_| self.file.sync_all())
            .map_err(|e| StoreError::io(&self.path, e))?;
        self.append_entry(&Entry::RecoveredTail {
            discarded_bytes: repair.lost,
        })?;
        Repair::clear(&self.root)
    }
}
