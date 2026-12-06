//! Stamping (§49.4 step "stamp"; E024; FE-05; FE-23). Every public observation carries its source vintage, a
//! `QuadTemporalStamp<UtcInstant>` on the UTC axis, its evidence lane, evidence class, event class where one applies,
//! and the row's rights label. An observation is never `Pending`: an empty cell is `Unknown`, and the next expected
//! release belongs to the ingest schedule. Values take the vintage's availability only when the table was parsed
//! from that vintage's own bytes (§49.6), and only under a rights label that carries the vintage's source
//! (INV-DATA-07). Observations are emitted in a canonical order (subject, key, record), so
//! the same bytes always yield the same sequence.

use crate::IngestError;
use crate::id::ExternalId;
use crate::table::{Record, Table};
use crate::vintage::IngestVintage;
use forl_claim::{EventObservationClass, EvidenceClass, EvidenceLane, KnowledgeState};
use forl_src::{QuadTemporalStamp, RightsLabel, SourceId, TimeAxis, UtcInstant, VintageId};

/// One sourced value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublicObservation {
    pub source: SourceId,
    pub vintage: VintageId,
    pub stamp: QuadTemporalStamp<UtcInstant>,
    /// The record's subject, from the spec's identifier column.
    pub subject: ExternalId,
    /// The column the value came from.
    pub key: &'static str,
    /// The data record it came from (1-based, the header excluded).
    pub record: usize,
    /// The cell's exact text. Family parsers type it.
    pub value: KnowledgeState<String>,
    pub lane: EvidenceLane,
    pub event_class: Option<EventObservationClass>,
    pub evidence: EvidenceClass,
    pub rights: RightsLabel,
    /// Only an observed payload's values may feed a gate. A reconstructed latest value's never do.
    pub gate_eligible: bool,
}

/// What to emit from a table.
#[derive(Clone, Debug)]
pub struct ObservationSpec<'a> {
    /// The identifier column naming each record's subject.
    pub subject: &'static str,
    /// The value columns. A declared column absent from this input emits nothing, because absence from a source is
    /// not evidence (§50.6).
    pub keys: &'a [&'static str],
    pub lane: EvidenceLane,
    pub event_class: Option<EventObservationClass>,
    pub evidence: EvidenceClass,
    /// Whether the publisher labels these values estimates (WPSR weekly values, for example).
    pub estimated: bool,
    pub rights: &'a RightsLabel,
    /// When FORL recorded the observations.
    pub recorded: UtcInstant,
}

/// Stamp every value cell of `table`, read from `vintage`, with the valid period `period` gives each record.
/// This trusted primitive accepts caller-supplied rights and recording time;
/// [`crate::DurableVintageLedger::query_observations`] derives those from verified
/// retained captures and affirmative Analyze decisions at the analysis boundary.
pub fn observe(
    table: &Table,
    vintage: &IngestVintage,
    spec: &ObservationSpec<'_>,
    period: impl Fn(&Record) -> Result<(UtcInstant, UtcInstant), IngestError>,
) -> Result<Vec<PublicObservation>, IngestError> {
    if table.parser() != vintage.parser() {
        return Err(IngestError::SchemaUnsupported {
            parser: table.parser(),
            detail: format!(
                "the table parser {} differs from vintage {}'s parser {}",
                table.parser(),
                vintage.vintage(),
                vintage.parser(),
            ),
        });
    }
    if spec.lane.is_world_lane() {
        return Err(IngestError::Misuse {
            detail: format!(
                "lane {} is a world lane; public data is never stamped on it",
                spec.lane.label()
            ),
        });
    }
    if let Some(key) = spec.keys.iter().find(|k| !table.declared().contains(*k)) {
        return Err(IngestError::Misuse {
            detail: format!("key `{key}` is not a column of parser {}", table.parser()),
        });
    }
    if !spec.rights.sources.contains(vintage.source()) {
        return Err(IngestError::Misuse {
            detail: format!(
                "the rights label does not carry {}, the source of vintage {}; a derived value never sheds its \
                 source's rights",
                vintage.source(),
                vintage.vintage()
            ),
        });
    }
    if table.bytes() != vintage.bytes() {
        return Err(IngestError::VintageNotObserved {
            source: vintage.source().clone(),
            detail: format!(
                "the table was parsed from bytes {} but vintage {} is bytes {}; values never take another \
                 payload's availability",
                table.bytes(),
                vintage.vintage(),
                vintage.bytes()
            ),
        });
    }
    let mut out = Vec::new();
    for record in table.records() {
        let subject = record.id(spec.subject).ok_or_else(|| IngestError::Misuse {
            detail: format!(
                "subject column `{}` is not an identifier column present in this table",
                spec.subject
            ),
        })?;
        let valid = period(record)?;
        let stamp = QuadTemporalStamp::new(
            TimeAxis::Utc,
            valid,
            None,
            vintage.availability().latest(),
            spec.recorded,
            Some(vintage.vintage().clone()),
        )
        .map_err(IngestError::Stamp)?;
        for key in spec.keys {
            let Some(text) = record.text(key) else {
                continue;
            };
            let value = if text.is_empty() {
                KnowledgeState::Unknown
            } else {
                KnowledgeState::Known {
                    value: text.to_owned(),
                    estimated: spec.estimated,
                }
            };
            out.push(PublicObservation {
                source: vintage.source().clone(),
                vintage: vintage.vintage().clone(),
                stamp: stamp.clone(),
                subject: subject.clone(),
                key,
                record: record.number(),
                value,
                lane: spec.lane,
                event_class: spec.event_class,
                evidence: spec.evidence.clone(),
                rights: spec.rights.clone(),
                gate_eligible: vintage.is_observed(),
            });
        }
    }
    out.sort_by(|a, b| {
        (a.subject.as_str(), a.key, a.record).cmp(&(b.subject.as_str(), b.key, b.record))
    });
    Ok(out)
}
