//! Source vintages (BD-034.2; §49.6, §49.9, §62.3). Publishers revise data, and a revision is a new vintage: a new log
//! record that never overwrites the earlier one, so as-of reads still see the vintage that was current then.
//!
//! The payload is already in CAS (ingest puts the fetched bytes there); a vintage record cites the blob, and
//! [`Journal::append_vintage`] refuses unless the blob is present and intact. Reads replay the log through
//! [`Journal::project_as_of`]; [`Journal::vintages_as_of`] folds the visible vintage records into a [`VintageIndex`].
//! Which vintage a reader means (`ObservedPayload` against `ReconstructedLatest`, `as_known_at`) is BD-062's and
//! BD-035's to decide; this module only stores and replays.

use crate::{Anchor, CasRef, Journal, Metadata, StoreError};
use forl_types::{
    AxisAsOf, AxisStamp, Decoder, Digest32, Encoder, RightsLabel, SchemaId, SourceId, VintageId,
};
use std::collections::BTreeMap;

/// The schema id of a vintage record. Provisional: the migration lock that freezes durable schemas is not built yet.
pub const VINTAGE_SCHEMA: &str = "forl.store.vintage.v1";

/// What a vintage record says: one vintage of one source, and the CAS blob that holds its bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vintage {
    pub source: SourceId,
    pub vintage: VintageId,
    pub payload: CasRef,
}

impl Vintage {
    /// Decode the existing provisional source-vintage body. This permits a
    /// higher-layer provenance record to check its exact admission anchor
    /// without duplicating this format or reading a whole as-of projection.
    pub fn decode(bytes: &[u8]) -> Result<Self, StoreError> {
        decode(bytes)
    }
}

/// A vintage as the log recorded it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VintageRecord {
    /// Where the log holds the record. Two records of one vintage, even with identical bytes, differ here.
    pub anchor: Anchor,
    pub vintage: Vintage,
    pub stamp: AxisStamp,
    pub rights: RightsLabel,
    /// The record this one corrects. `append_vintage` writes none (a revision is a new vintage, not a correction),
    /// but a replay keeps whatever the log holds.
    pub corrects: Option<u64>,
}

/// The vintage records visible at one as-of cut, keyed by source and vintage, each key's records in log order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VintageIndex {
    records: BTreeMap<(SourceId, VintageId), Vec<VintageRecord>>,
}

impl VintageIndex {
    /// Every record of one vintage, oldest first; empty when the cut holds none.
    pub fn records(&self, source: &SourceId, vintage: &VintageId) -> &[VintageRecord] {
        self.records
            .get(&(source.clone(), vintage.clone()))
            .map_or(&[], Vec::as_slice)
    }

    /// One source's vintages, in vintage-id order, each with its records.
    pub fn of_source(
        &self,
        source: &SourceId,
    ) -> impl Iterator<Item = (&VintageId, &[VintageRecord])> + '_ {
        let source = source.clone();
        self.records
            .iter()
            .filter(move |((s, _), _)| *s == source)
            .map(|((_, v), records)| (v, records.as_slice()))
    }

    /// Every record, by source, then vintage, then log order.
    pub fn iter(&self) -> impl Iterator<Item = &VintageRecord> {
        self.records.values().flatten()
    }

    /// The number of records (not of distinct vintages).
    pub fn len(&self) -> usize {
        self.records.values().map(Vec::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

fn schema() -> SchemaId {
    SchemaId::parse(VINTAGE_SCHEMA).expect("VINTAGE_SCHEMA is a registry token")
}

fn encode(v: &Vintage) -> Vec<u8> {
    let mut e = Encoder::new();
    e.field(v.source.as_str().as_bytes());
    e.field(v.vintage.as_str().as_bytes());
    e.field(v.payload.digest.as_bytes());
    e.field(&v.payload.len.to_le_bytes());
    e.into_bytes()
}

fn decode(bytes: &[u8]) -> Result<Vintage, StoreError> {
    let mut d = Decoder::new(VINTAGE_SCHEMA, bytes);
    let source = SourceId::parse(d.text()?).map_err(StoreError::Id)?;
    let vintage = VintageId::parse(d.text()?).map_err(StoreError::Id)?;
    let digest = Digest32::from_bytes(d.fixed()?);
    let len = u64::from_le_bytes(d.fixed()?);
    d.finish()?;
    Ok(Vintage {
        source,
        vintage,
        payload: CasRef { digest, len },
    })
}

impl Journal {
    /// Append `vintage` as a new record at `expected`, stamped and labelled by the caller. It never replaces an earlier
    /// record: a second vintage of the same period, or the same vintage again, is another record. The payload blob is
    /// read back first, so a missing blob refuses 506 and a damaged one 505, and nothing is appended.
    pub fn append_vintage(
        &mut self,
        expected: Anchor,
        vintage: &Vintage,
        stamp: AxisStamp,
        rights: RightsLabel,
    ) -> Result<Anchor, StoreError> {
        self.blobs().read(vintage.payload)?;
        let meta = Metadata {
            schema: schema(),
            stamp,
            rights,
            corrects: None,
        };
        self.append(expected, meta, &encode(vintage))
    }

    /// The vintage records visible at `query` in the log's prefix through `through`, replayed from the log. Records of
    /// other schemas are skipped. A vintage record whose body does not decode refuses 902, and one holding a malformed
    /// id refuses with that id's code.
    pub fn vintages_as_of(
        &mut self,
        through: Anchor,
        query: &AxisAsOf,
    ) -> Result<VintageIndex, StoreError> {
        self.project_as_of(
            through,
            query,
            VintageIndex::default(),
            |index, anchor, meta, bytes| {
                if meta.schema.as_str() != VINTAGE_SCHEMA {
                    return Ok(());
                }
                let vintage = decode(&bytes)?;
                index
                    .records
                    .entry((vintage.source.clone(), vintage.vintage.clone()))
                    .or_default()
                    .push(VintageRecord {
                        anchor,
                        vintage,
                        stamp: meta.stamp,
                        rights: meta.rights,
                        corrects: meta.corrects,
                    });
                Ok(())
            },
        )
    }
}
