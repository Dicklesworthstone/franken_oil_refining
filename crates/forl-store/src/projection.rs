//! Projections (BD-034.2; §62.1, §62.3 step 6, §62.5, INV-STORE-02). A projection is a cache of the log, never an
//! authority: it is rebuilt from the log, it lags the log and never leads it, and its digest is computed over its
//! content, so a projection published record by record and one rebuilt from the log at the same anchor compare equal.
//!
//! [`MemIndex`] is the in-memory index: the KILL-STORE-01 fallback and the read path while no fsqlite candidate is
//! admitted ("SQL stays absent; log plus in-memory index serve reads"). `SqlProjection`, the fsqlite backend, exists only
//! in a build with this crate's feature `fsqlite`, which nothing turns on by itself.
//!
//! Every backend can hand out its content as a [`MemIndex`]. The digest is taken over that, so two backends at one
//! anchor compare by what they hold and never by how they lay it out.
//!
//! Each projection publishes its watermark, the anchor of the last record it applied. A read names the anchor it
//! requires (by default the log's head, or the anchor an append returned). [`Journal::read_at`] serves the projection
//! when its watermark is at or past that anchor, and otherwise replays the acknowledged tail onto a copy, so a record
//! acknowledged at step 5 is visible to every later read even while step 6 is pending.

use crate::{Anchor, BlobStore, Body, Entry, Journal, LogRecord, StoreError};
use forl_types::{
    AxisAsOf, AxisStamp, Digest32, Encoder, RightsLabel, SchemaId, Stop, TimeDecodeError,
    WorkMeter, WorkUnits,
};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
};

/// The domain of [`MemIndex::digest`]. Provisional, like the store's other record names: the projection digest is not
/// yet declared in the migration lock.
pub const MEMINDEX_DIGEST: &str = "forl.store.memindex.v1";

/// A cache rebuilt from the log. Records arrive in sequence order only, each the successor of the watermark.
pub trait Projection {
    /// The anchor of the last record applied; the genesis anchor for an empty projection.
    fn watermark(&self) -> Anchor;

    /// Apply the record after the watermark. A record whose predecessor is not the watermark refuses with
    /// [`StoreError::StaleAnchor`], so a projection never mixes two logs or skips a record.
    fn apply(&mut self, record: &LogRecord) -> Result<(), StoreError>;

    /// Called after each run of [`Self::apply`], whether the run ended well or not. A backend that writes a file commits
    /// here, so that a thousand records are one transaction.
    fn settle(&mut self) -> Result<(), StoreError> {
        Ok(())
    }

    /// Everything the projection holds, as the in-memory index of the same anchor. A backend that keeps its content
    /// elsewhere reads all of it back, each table from where its own reads take it.
    fn content(&self) -> Result<Cow<'_, MemIndex>, StoreError>;
}

/// Refuse a record that does not follow the watermark: the check every backend's [`Projection::apply`] begins with.
pub(crate) fn check_follows(watermark: Anchor, record: &LogRecord) -> Result<(), StoreError> {
    let predecessor = Anchor {
        seq: record.anchor.seq.wrapping_sub(1),
        head: record.prev,
    };
    if predecessor != watermark || record.anchor.seq == 0 {
        return Err(StoreError::StaleAnchor {
            expected: watermark,
            actual: predecessor,
        });
    }
    Ok(())
}

/// Where two projections differ: the table, and the key within it, in the canonical order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectionMismatch {
    pub table: &'static str,
    pub key: String,
}

/// One data record as the index holds it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndexedRecord {
    pub anchor: Anchor,
    pub schema: SchemaId,
    pub stamp: AxisStamp,
    pub rights: RightsLabel,
    pub corrects: Option<u64>,
    /// The body as the log holds it: inline bytes, or the CAS reference [`MemIndex::payload`] reads.
    pub body: Body,
}

/// The in-memory index. Tables, in their canonical order: the data records by sequence, the recovery events by
/// sequence, the data records of each schema, and the corrections of each corrected sequence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MemIndex {
    pub(crate) watermark: Anchor,
    pub(crate) records: BTreeMap<u64, IndexedRecord>,
    pub(crate) recovered: BTreeMap<u64, u64>,
    pub(crate) by_schema: BTreeMap<SchemaId, BTreeSet<u64>>,
    pub(crate) corrections: BTreeMap<u64, BTreeSet<u64>>,
}

impl Default for MemIndex {
    fn default() -> Self {
        Self {
            watermark: Anchor::genesis(),
            records: BTreeMap::new(),
            recovered: BTreeMap::new(),
            by_schema: BTreeMap::new(),
            corrections: BTreeMap::new(),
        }
    }
}

impl MemIndex {
    /// The data record at `seq`; `None` for a recovery event, a sequence past the watermark or one an as-of view
    /// left out.
    pub fn get(&self, seq: u64) -> Option<&IndexedRecord> {
        self.records.get(&seq)
    }

    /// The data records of one schema, in sequence order.
    pub fn of_schema<'a>(
        &'a self,
        schema: &SchemaId,
    ) -> impl Iterator<Item = &'a IndexedRecord> + use<'a> {
        self.by_schema
            .get(schema)
            .into_iter()
            .flatten()
            .filter_map(|seq| self.records.get(seq))
    }

    /// The records that correct `seq`, in sequence order. Which correction supersedes is the reader's to decide.
    pub fn corrections_of(&self, seq: u64) -> impl Iterator<Item = &IndexedRecord> + '_ {
        self.corrections
            .get(&seq)
            .into_iter()
            .flatten()
            .filter_map(|s| self.records.get(s))
    }

    /// The schemas that have at least one record, in order.
    pub fn schemas(&self) -> impl Iterator<Item = &SchemaId> {
        self.by_schema.keys()
    }

    /// The recovery events: each one's sequence and the bytes of torn tail it discarded.
    pub fn recovered_tails(&self) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.recovered.iter().map(|(&seq, &bytes)| (seq, bytes))
    }

    /// The number of data records.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// The bytes of the record at `seq`: inline bytes as held, CAS bytes read and verified through `blobs`.
    pub fn payload(&self, seq: u64, blobs: &BlobStore) -> Result<Option<Vec<u8>>, StoreError> {
        let Some(record) = self.records.get(&seq) else {
            return Ok(None);
        };
        match &record.body {
            Body::Inline(bytes) => Ok(Some(bytes.clone())),
            Body::Cas(blob) => Ok(Some(blobs.read(*blob)?)),
        }
    }

    fn insert(&mut self, record: &LogRecord) {
        let seq = record.anchor.seq;
        match &record.entry {
            Entry::Data { meta, body } => {
                self.by_schema
                    .entry(meta.schema.clone())
                    .or_default()
                    .insert(seq);
                if let Some(target) = meta.corrects {
                    self.corrections.entry(target).or_default().insert(seq);
                }
                self.records.insert(
                    seq,
                    IndexedRecord {
                        anchor: record.anchor,
                        schema: meta.schema.clone(),
                        stamp: meta.stamp.clone(),
                        rights: meta.rights.clone(),
                        corrects: meta.corrects,
                        body: body.clone(),
                    },
                );
            }
            Entry::RecoveredTail { discarded_bytes } => {
                self.recovered.insert(seq, *discarded_bytes);
            }
        }
    }

    /// The canonical digest of the content, independent of the order in which it was built.
    pub fn digest(&self) -> Digest32 {
        let mut e = Encoder::new();
        e.field(&self.watermark.seq.to_le_bytes());
        e.field(self.watermark.head.as_bytes());
        e.field(&(self.records.len() as u64).to_le_bytes());
        for record in self.records.values() {
            encode_record(&mut e, record);
        }
        e.field(&(self.recovered.len() as u64).to_le_bytes());
        for (seq, bytes) in &self.recovered {
            e.field(&seq.to_le_bytes());
            e.field(&bytes.to_le_bytes());
        }
        e.field(&(self.by_schema.len() as u64).to_le_bytes());
        for (schema, seqs) in &self.by_schema {
            e.field(schema.as_str().as_bytes());
            encode_seqs(&mut e, seqs);
        }
        e.field(&(self.corrections.len() as u64).to_le_bytes());
        for (target, seqs) in &self.corrections {
            e.field(&target.to_le_bytes());
            encode_seqs(&mut e, seqs);
        }
        Digest32::of(MEMINDEX_DIGEST, &e.into_bytes())
    }

    /// The first table and key at which two projections differ, if any; what a parity check reports.
    pub fn first_difference(&self, other: &Self) -> Option<ProjectionMismatch> {
        if self.watermark != other.watermark {
            return Some(ProjectionMismatch {
                table: "watermark",
                key: self.watermark.seq.max(other.watermark.seq).to_string(),
            });
        }
        let mismatch = |table, key: String| Some(ProjectionMismatch { table, key });
        if let Some(seq) = first_key_differing(&self.records, &other.records) {
            return mismatch("records", seq.to_string());
        }
        if let Some(seq) = first_key_differing(&self.recovered, &other.recovered) {
            return mismatch("recovered", seq.to_string());
        }
        if let Some(schema) = first_key_differing(&self.by_schema, &other.by_schema) {
            return mismatch("by_schema", schema.as_str().to_owned());
        }
        if let Some(seq) = first_key_differing(&self.corrections, &other.corrections) {
            return mismatch("corrections", seq.to_string());
        }
        None
    }
}

impl Projection for MemIndex {
    fn watermark(&self) -> Anchor {
        self.watermark
    }

    fn apply(&mut self, record: &LogRecord) -> Result<(), StoreError> {
        check_follows(self.watermark, record)?;
        self.insert(record);
        self.watermark = record.anchor;
        Ok(())
    }

    fn content(&self) -> Result<Cow<'_, MemIndex>, StoreError> {
        Ok(Cow::Borrowed(self))
    }
}

fn encode_record(e: &mut Encoder, record: &IndexedRecord) {
    e.field(&record.anchor.seq.to_le_bytes());
    e.field(record.anchor.head.as_bytes());
    e.field(record.schema.as_str().as_bytes());
    e.field(&record.stamp.encode());
    e.field(&record.rights.encode());
    match record.corrects {
        None => e.field(&[]),
        Some(seq) => e.field(&seq.to_le_bytes()),
    }
    match &record.body {
        Body::Inline(bytes) => {
            e.field(&[0]);
            e.field(bytes);
        }
        Body::Cas(blob) => {
            e.field(&[1]);
            e.field(blob.digest.as_bytes());
            e.field(&blob.len.to_le_bytes());
        }
    }
}

fn encode_seqs(e: &mut Encoder, seqs: &BTreeSet<u64>) {
    e.field(&(seqs.len() as u64).to_le_bytes());
    for seq in seqs {
        e.field(&seq.to_le_bytes());
    }
}

/// The smallest key whose entry differs between the two maps (present in one only, or with different values).
fn first_key_differing<'a, K: Ord, V: Eq>(
    a: &'a BTreeMap<K, V>,
    b: &'a BTreeMap<K, V>,
) -> Option<&'a K> {
    let mut left = a.iter().peekable();
    let mut right = b.iter().peekable();
    loop {
        match (left.peek(), right.peek()) {
            (None, None) => return None,
            (Some((k, _)), None) | (None, Some((k, _))) => return Some(k),
            (Some((ka, va)), Some((kb, vb))) => match ka.cmp(kb) {
                std::cmp::Ordering::Less => return Some(ka),
                std::cmp::Ordering::Greater => return Some(kb),
                std::cmp::Ordering::Equal if va != vb => return Some(ka),
                std::cmp::Ordering::Equal => {
                    left.next();
                    right.next();
                }
            },
        }
    }
}

/// The meter of a run that nobody limits: a reader's tail, or a publication after each append.
struct Unmetered;

impl WorkMeter for Unmetered {
    fn charge(&mut self, _: WorkUnits) -> Result<(), Stop> {
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(u64::MAX)
    }
}

impl Journal {
    /// A projection rebuilt from the log through `upto`, which the log must hold.
    pub fn rebuild<P: Projection + Default>(&mut self, upto: Anchor) -> Result<P, StoreError> {
        let mut projection = P::default();
        self.catch_up(&mut projection, upto)?;
        Ok(projection)
    }

    /// Apply the records after the projection's watermark through `through`. The watermark must be a record of this
    /// log (a projection of another log, or one past `through`, refuses with [`StoreError::StaleAnchor`]). A run that the
    /// log or the meter ends part of the way keeps the records before that. A backend that fails says for itself what it kept.
    pub fn catch_up<P: Projection>(
        &mut self,
        projection: &mut P,
        through: Anchor,
    ) -> Result<(), StoreError> {
        self.catch_up_within(projection, through, &mut Unmetered)
    }

    /// [`Self::catch_up`] for a job with a declared budget: one unit of work for each record, charged before it is
    /// applied. A run that the meter stops ends with [`StoreError::Stopped`] at a true watermark, and the next run goes
    /// on from there. That error says that the records paid for are kept: if they could not be, it is the backend's instead.
    pub fn catch_up_within<P: Projection>(
        &mut self,
        projection: &mut P,
        through: Anchor,
        meter: &mut impl WorkMeter,
    ) -> Result<(), StoreError> {
        let after = projection.watermark();
        let applied = self.visit_range(after, through, |_, record| {
            meter.charge(WorkUnits(1)).map_err(StoreError::Stopped)?;
            projection.apply(&record)
        });
        let settled = projection.settle();
        if let Err(StoreError::Stopped(_)) = applied {
            settled?;
            return applied;
        }
        applied.and(settled)
    }

    /// Step 6 of the durability order: bring the projection up to the log's head. Returns the new watermark. The
    /// step's other half, the checkpoint, is [`Journal::publish_checkpoint`]: it syncs a file, so its caller decides how
    /// often.
    pub fn publish<P: Projection>(&mut self, projection: &mut P) -> Result<Anchor, StoreError> {
        let head = self.head();
        self.catch_up(projection, head)?;
        Ok(projection.watermark())
    }

    /// A read that requires `required`: the projection's content when its watermark is at or past it, otherwise a copy
    /// with the acknowledged tail through `required` replayed onto it. The live projection is never advanced here, so
    /// its watermark stays where publication left it. Both anchors must be records of this log.
    ///
    /// A backend on disk reads its whole content back for this. Who can publish first asks the backend itself instead.
    pub fn read_at<'p, P: Projection>(
        &mut self,
        projection: &'p P,
        required: Anchor,
    ) -> Result<Cow<'p, MemIndex>, StoreError> {
        self.check_member(required)?;
        let watermark = projection.watermark();
        self.check_member(watermark)?;
        let content = projection.content()?;
        if watermark.seq >= required.seq {
            return Ok(content);
        }
        let mut copy = content.into_owned();
        self.catch_up(&mut copy, required)?;
        Ok(Cow::Owned(copy))
    }

    /// The rebuild-parity check (INV-STORE-02): rebuild an index from the log through the live projection's watermark
    /// and hold the projection's content against it, whichever backend keeps it. `Ok(None)` when the two agree;
    /// otherwise the first table and key at which they differ.
    pub fn check_projection<P: Projection>(
        &mut self,
        live: &P,
    ) -> Result<Option<ProjectionMismatch>, StoreError> {
        let rebuilt: MemIndex = self.rebuild(live.watermark())?;
        let live = live.content()?;
        if rebuilt.digest() == live.digest() {
            return Ok(None);
        }
        Ok(Some(rebuilt.first_difference(&live).unwrap_or(
            ProjectionMismatch {
                table: "digest",
                key: String::new(),
            },
        )))
    }

    /// The in-memory index as of a cut: the data records through `through` that are visible at `query`'s available
    /// and recorded cutoffs, replayed into a fresh index (never a query over the live one). Recovery events carry no
    /// stamp and are left out. The view's watermark is `through`.
    pub fn index_as_of(
        &mut self,
        through: Anchor,
        query: &AxisAsOf,
    ) -> Result<MemIndex, StoreError> {
        let mut index = MemIndex::default();
        self.visit_prefix(through, |_, record| {
            if let Entry::Data { meta, .. } = &record.entry {
                let visible = meta
                    .stamp
                    .visible_as_of(query)
                    .map_err(|e| StoreError::Stamp(TimeDecodeError::Refusal(e)))?;
                if visible {
                    index.insert(&record);
                }
            }
            Ok(())
        })?;
        index.watermark = through;
        Ok(index)
    }
}
