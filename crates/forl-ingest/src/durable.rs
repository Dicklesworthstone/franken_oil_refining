//! Durable, replayable payload vintages over the existing provisional journal.
//!
//! A capture consumes an analysis-side `StoredPayload`, never a quarantine
//! receipt. Its complete fetch/release provenance and bytes share one journal
//! body. Append is acknowledged before the in-memory ledger is published.

mod codec;
mod query;

pub use query::{
    AnalysisUse, AnalyzedCapture, ObservationFields, ObservationQuery, ObservationRead,
    ObservationReadContext,
};

use crate::{
    FetchReceipt, IngestError, IngestVintage, ParserId, Recorded, ReleaseEvidence, SelectionMode,
    StoredPayload, VintageLedger,
};
use forl_src::{
    AxisStamp, Digest32, INGEST_CAPTURE_SCHEMA, IngestCaptureRecord, QuadTemporalStamp,
    RightsLabel, SchemaId, SourceId, TimeAxis, UtcInstant,
};
use forl_store::{
    Anchor, Body, CasRef, Entry, Journal, Metadata, StoreError, VINTAGE_SCHEMA, Vintage,
};
use std::collections::BTreeMap;

const CODEC: ParserId = ParserId {
    name: "forl.ingest.capture",
    version: "1",
};

/// The exact, individual capture being committed, before a republication is
/// folded into the ledger. Release evidence is required only for an observed
/// release, and must be the evidence from which `vintage` was constructed.
#[derive(Clone, Copy)]
pub struct CaptureProof<'a> {
    pub vintage: &'a IngestVintage,
    pub receipt: &'a FetchReceipt,
    pub release: Option<&'a ReleaseEvidence>,
}

/// Full provenance retained by one durable event. A source may have multiple
/// capture records even when the ledger folds their identical bytes together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DurableCapture {
    pub anchor: Anchor,
    pub admission: Anchor,
    pub vintage: IngestVintage,
    pub receipt: FetchReceipt,
    pub release: Option<ReleaseEvidence>,
    pub stamp: QuadTemporalStamp<UtcInstant>,
    pub rights: RightsLabel,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DurableRecorded {
    pub anchor: Anchor,
    pub recorded: Recorded,
}

/// A cache of verified capture events. The journal, not this cache, is the
/// authority. Legacy source-vintage rows alone do not establish availability.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DurableVintageLedger {
    watermark: Anchor,
    ledger: VintageLedger,
    captures: BTreeMap<u64, DurableCapture>,
}

impl DurableVintageLedger {
    /// Rebuild exactly one retained prefix, including the complete correction
    /// chain. This validates the complete prefix, including correction ancestry;
    /// [`Self::as_known_at`] applies independent decision and recording cutoffs
    /// to that verified history when selecting a vintage.
    pub fn rebuild(
        journal: &mut Journal,
        through: Anchor,
        parsers: &[ParserId],
    ) -> Result<Self, IngestError> {
        let mut state = Self {
            watermark: genesis(),
            ledger: VintageLedger::new(),
            captures: BTreeMap::new(),
        };
        state.replay_to(journal, through, parsers)?;
        Ok(state)
    }

    pub fn watermark(&self) -> Anchor {
        self.watermark
    }

    /// The complete vintage projection through `watermark`. Its legacy
    /// `as_known_at` applies publication/fetch-time selection only; use this
    /// wrapper's `as_known_at` for a separate journal-recording cutoff.
    pub fn ledger(&self) -> &VintageLedger {
        &self.ledger
    }

    pub fn captures(&self) -> impl Iterator<Item = &DurableCapture> {
        self.captures.values()
    }

    /// Select a vintage using both decision time and journal knowledge time.
    /// `through` at rebuild bounds the log prefix; `recorded_through` further
    /// excludes evidence appended with a later recording stamp. A later archive
    /// capture therefore cannot retroactively enter an earlier ledger view.
    /// `RecordedBySystem` still means the original fetch time inside that view.
    /// A correction whose parent is absent from the recorded view refuses.
    /// This selects cached metadata only; [`Self::query_observations`] also
    /// revalidates storage, requires affirmative Analyze grants and preserves
    /// supporting capture rights when producing observations.
    pub fn as_known_at(
        &self,
        source: &SourceId,
        decision_at: UtcInstant,
        recorded_through: UtcInstant,
        mode: SelectionMode,
    ) -> Result<IngestVintage, IngestError> {
        let mut view = VintageLedger::new();
        for capture in self
            .captures
            .values()
            .filter(|c| c.vintage.source() == source && c.stamp.recorded() <= recorded_through)
        {
            view.record(capture.vintage.clone())?;
        }
        view.as_known_at(source, decision_at, mode).cloned()
    }

    /// Catch up without exposing a partial projection when any later record
    /// refuses. Unrelated schemas advance the watermark without inventing a
    /// vintage. Unknown versions in this capture family fail closed.
    pub fn catch_up(
        &mut self,
        journal: &mut Journal,
        through: Anchor,
        parsers: &[ParserId],
    ) -> Result<(), IngestError> {
        let mut staged = self.clone();
        staged.replay_to(journal, through, parsers)?;
        *self = staged;
        Ok(())
    }

    /// Persist one already admitted analysis payload. The supplied `expected`
    /// must be the exact current head; this projection catches up to it before
    /// checking the proposed vintage. `recorded_at` is explicit UTC, never wall
    /// time sampled by the library. A refused or indeterminate write leaves the
    /// projection unchanged; reopen the journal after an indeterminate append.
    pub fn append(
        &mut self,
        journal: &mut Journal,
        expected: Anchor,
        stored: &StoredPayload,
        proof: CaptureProof<'_>,
        recorded_at: UtcInstant,
        parsers: &[ParserId],
    ) -> Result<DurableRecorded, IngestError> {
        if journal.head() != expected {
            return Err(IngestError::Store(StoreError::StaleAnchor {
                expected,
                actual: journal.head(),
            }));
        }
        let mut staged = self.clone();
        staged.replay_to(journal, expected, parsers)?;
        let payload = journal
            .blobs()
            .read(stored.blob())
            .map_err(|e| IngestError::Store(StoreError::Blob(e)))?;
        let frame = codec::from_proof(stored, proof, payload)?;
        let bytes = frame.encode();
        drop(frame);
        // Validate the writer with the same versioned decoder used by replay.
        let frame = IngestCaptureRecord::decode(&bytes).map_err(schema_error)?;
        let admission = check_admission(journal, &frame)?;
        let AxisStamp::Utc(admitted_stamp) = admission.stamp else {
            return Err(schema_error("the admission is not on the UTC axis"));
        };
        let stamp = QuadTemporalStamp::new(
            TimeAxis::Utc,
            admitted_stamp.valid(),
            admitted_stamp.collected(),
            proof.vintage.availability().latest(),
            recorded_at,
            Some(proof.vintage.vintage().clone()),
        )
        .map_err(IngestError::Stamp)?;
        let meta = Metadata {
            schema: SchemaId::parse(INGEST_CAPTURE_SCHEMA).expect("constant schema id"),
            stamp: AxisStamp::Utc(stamp),
            rights: stored.label().clone(),
            corrects: None,
        };
        let next = expected
            .seq
            .checked_add(1)
            .ok_or_else(|| schema_error("capture sequence overflow"))?;
        let mut capture = verify_capture(
            journal,
            Anchor {
                seq: next,
                head: Digest32::from_bytes([0; 32]),
            },
            &meta,
            &frame,
            parsers,
        )?;
        if &capture.vintage != proof.vintage {
            return Err(schema_error(
                "the vintage is not this individual fetch and release proof",
            ));
        }
        let recorded = staged.ledger.record(capture.vintage.clone())?;
        // Everything that may refuse domain admission precedes publication.
        let anchor = journal
            .append(expected, meta, &bytes)
            .map_err(IngestError::Store)?;
        capture.anchor = anchor;
        staged.captures.insert(anchor.seq, capture);
        staged.watermark = anchor;
        *self = staged;
        Ok(DurableRecorded { anchor, recorded })
    }

    /// Read the exact bytes of a retained capture. It revalidates the record,
    /// admission, receipt and provenance; a replaced or missing CAS body is not
    /// hidden by this in-memory projection. The returned bytes still carry the
    /// capture's rights and require the caller's usual use-grant checks.
    /// Prefer [`Self::query_observations`] at the analysis boundary.
    pub fn read_payload(
        &self,
        journal: &mut Journal,
        anchor: Anchor,
        parsers: &[ParserId],
    ) -> Result<Vec<u8>, IngestError> {
        let known = self
            .captures
            .get(&anchor.seq)
            .filter(|capture| capture.anchor == anchor)
            .ok_or_else(|| schema_error("capture is outside this verified ledger prefix"))?;
        let record = checked_record(journal, anchor)?;
        let Entry::Data { meta, body } = record.entry else {
            return Err(schema_error("capture anchor names a recovery event"));
        };
        let frame =
            IngestCaptureRecord::decode(&body_bytes(journal, body)?).map_err(schema_error)?;
        let actual = verify_capture(journal, anchor, &meta, &frame, parsers)?;
        if &actual != known {
            return Err(schema_error("capture differs from its verified projection"));
        }
        Ok(frame.payload)
    }

    fn replay_to(
        &mut self,
        journal: &mut Journal,
        through: Anchor,
        parsers: &[ParserId],
    ) -> Result<(), IngestError> {
        check_anchor(journal, self.watermark)?;
        check_anchor(journal, through)?;
        if through.seq < self.watermark.seq {
            return Err(IngestError::Store(StoreError::StaleAnchor {
                expected: self.watermark,
                actual: through,
            }));
        }
        while self.watermark.seq < through.seq {
            let seq = self.watermark.seq + 1;
            let record = journal
                .read(seq)
                .map_err(IngestError::Store)?
                .ok_or_else(|| schema_error("journal prefix has a missing record"))?;
            if record.prev != self.watermark.head {
                return Err(IngestError::Store(StoreError::RecordMismatch { seq }));
            }
            if let Entry::Data { meta, body } = record.entry {
                if meta.schema.as_str() == INGEST_CAPTURE_SCHEMA {
                    let frame = IngestCaptureRecord::decode(&body_bytes(journal, body)?)
                        .map_err(schema_error)?;
                    let capture = verify_capture(journal, record.anchor, &meta, &frame, parsers)?;
                    self.ledger.record(capture.vintage.clone())?;
                    self.captures.insert(seq, capture);
                } else if meta.schema.as_str().starts_with("forl.ingest.capture.") {
                    return Err(schema_error(format!(
                        "unsupported capture schema {}",
                        meta.schema.as_str()
                    )));
                }
            }
            self.watermark = record.anchor;
        }
        Ok(())
    }
}

fn genesis() -> Anchor {
    Anchor {
        seq: 0,
        head: Digest32::from_bytes([0; 32]),
    }
}

fn check_anchor(journal: &mut Journal, anchor: Anchor) -> Result<(), IngestError> {
    if anchor == genesis() {
        return Ok(());
    }
    checked_record(journal, anchor).map(|_| ())
}

fn checked_record(
    journal: &mut Journal,
    anchor: Anchor,
) -> Result<forl_store::LogRecord, IngestError> {
    let record = journal.read(anchor.seq).map_err(IngestError::Store)?;
    match record {
        Some(record) if record.anchor == anchor => Ok(record),
        other => Err(IngestError::Store(StoreError::StaleAnchor {
            expected: anchor,
            actual: other.map_or_else(|| journal.head(), |r| r.anchor),
        })),
    }
}

fn body_bytes(journal: &Journal, body: Body) -> Result<Vec<u8>, IngestError> {
    match body {
        Body::Inline(bytes) => Ok(bytes),
        Body::Cas(blob) => journal
            .blobs()
            .read(blob)
            .map_err(|e| IngestError::Store(StoreError::Blob(e))),
    }
}

fn check_admission(
    journal: &mut Journal,
    frame: &IngestCaptureRecord,
) -> Result<Metadata, IngestError> {
    let record = checked_record(
        journal,
        Anchor {
            seq: frame.admission_seq,
            head: frame.admission_head,
        },
    )?;
    let Entry::Data { meta, body } = record.entry else {
        return Err(schema_error("admission anchor names a recovery event"));
    };
    if meta.schema.as_str() != VINTAGE_SCHEMA || meta.corrects.is_some() {
        return Err(schema_error(
            "admission anchor is not an original source-vintage record",
        ));
    }
    let admitted = Vintage::decode(&body_bytes(journal, body)?).map_err(IngestError::Store)?;
    if admitted.source != frame.source
        || admitted.vintage != frame.vintage
        || admitted.payload != CasRef::for_bytes(&frame.payload)
    {
        return Err(schema_error(
            "capture source, vintage or bytes differ from the admitted payload",
        ));
    }
    Ok(meta)
}

fn verify_capture(
    journal: &mut Journal,
    anchor: Anchor,
    meta: &Metadata,
    frame: &IngestCaptureRecord,
    parsers: &[ParserId],
) -> Result<DurableCapture, IngestError> {
    if meta.schema.as_str() != INGEST_CAPTURE_SCHEMA
        || meta.corrects.is_some()
        || frame.admission_seq >= anchor.seq
    {
        return Err(schema_error(
            "capture schema, ancestry or correction metadata is invalid",
        ));
    }
    let admission = check_admission(journal, frame)?;
    let (vintage, receipt, release) = codec::restore(frame, parsers)?;
    let (AxisStamp::Utc(stamp), AxisStamp::Utc(original)) = (&meta.stamp, &admission.stamp) else {
        return Err(schema_error("capture and admission must use UTC stamps"));
    };
    if stamp.valid() != original.valid()
        || stamp.collected() != original.collected()
        || stamp.available() != vintage.availability().latest()
        || stamp.recorded() < original.recorded()
        || stamp.recorded() < receipt.fetched_utc()
        || stamp.vintage() != Some(vintage.vintage())
        || original.vintage() != Some(vintage.vintage())
        || original.available() != receipt.fetched_utc()
        || !meta.rights.sources.contains(vintage.source())
        || RightsLabel::union([&meta.rights, &admission.rights]) != meta.rights
    {
        return Err(schema_error(
            "capture stamp or rights do not preserve its admission and provenance",
        ));
    }
    Ok(DurableCapture {
        anchor,
        admission: Anchor {
            seq: frame.admission_seq,
            head: frame.admission_head,
        },
        vintage,
        receipt,
        release,
        stamp: stamp.clone(),
        rights: meta.rights.clone(),
    })
}

fn schema_error(detail: impl std::fmt::Display) -> IngestError {
    IngestError::SchemaUnsupported {
        parser: CODEC,
        detail: detail.to_string(),
    }
}
