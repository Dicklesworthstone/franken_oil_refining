//! Verified, affirmative-use reads from an admitted capture history.

use super::{DurableCapture, DurableVintageLedger, schema_error};
use crate::{
    Gatekeeper, IngestError, IngestVintage, ObservationSpec, PublicObservation, Record, Recorded,
    SelectionMode, TableSchema, UseScope, VintageLedger, observe,
};
use forl_claim::{EventObservationClass, EvidenceClass, EvidenceLane};
use forl_src::{
    Digest32, RightsLabel, SeriesId, SourceId, TenantId, TerritoryId, UseAction, UseGrantId,
    UsePurpose, UtcInstant, VintageId,
};
use forl_store::{Anchor, Journal};
use std::collections::{BTreeMap, BTreeSet};

/// The act of analysis being authorized now. Historical selection time does
/// not backdate a grant, evade a revocation, or substitute old fetched terms.
#[derive(Clone, Copy, Debug)]
pub struct AnalysisUse<'a> {
    pub tenant: &'a TenantId,
    pub purpose: UsePurpose,
    pub at: UtcInstant,
    pub series: Option<&'a SeriesId>,
    pub territory: Option<&'a TerritoryId>,
    /// The caller's explicitly observed terms at the time of this use. The
    /// query never silently substitutes a capture's historical terms snapshot.
    pub observed_terms: &'a Digest32,
}

/// What the family parser emits. Rights and recording time are derived from
/// verified captures and grants; callers cannot replace them in this API.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservationFields<'a> {
    pub subject: &'static str,
    pub keys: &'a [&'static str],
    pub lane: EvidenceLane,
    pub event_class: Option<EventObservationClass>,
    pub evidence: EvidenceClass,
    pub estimated: bool,
}

/// An exact historical read and the separate current authorization context.
#[derive(Clone, Debug)]
pub struct ObservationQuery<'a> {
    pub source: &'a SourceId,
    pub decision_at: UtcInstant,
    pub recorded_through: UtcInstant,
    pub mode: SelectionMode,
    pub analyze: AnalysisUse<'a>,
    /// Its parser's name chooses the table, for a source can have several, each with its own releases. The version must
    /// be the selected capture's.
    pub schema: &'a TableSchema,
    pub fields: ObservationFields<'a>,
}

/// Owned context of a successful read. The journal prefix and the two historical
/// cutoffs remain distinct from the instant at which analysis was authorized.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservationReadContext {
    source: SourceId,
    through: Anchor,
    decision_at: UtcInstant,
    recorded_through: UtcInstant,
    mode: SelectionMode,
    tenant: TenantId,
    purpose: UsePurpose,
    analyzed_at: UtcInstant,
    series: Option<SeriesId>,
    territory: Option<TerritoryId>,
    observed_terms: Digest32,
}

impl ObservationReadContext {
    pub fn source(&self) -> &SourceId {
        &self.source
    }
    pub fn through(&self) -> Anchor {
        self.through
    }
    pub fn decision_at(&self) -> UtcInstant {
        self.decision_at
    }
    pub fn recorded_through(&self) -> UtcInstant {
        self.recorded_through
    }
    pub fn mode(&self) -> SelectionMode {
        self.mode
    }
    pub fn tenant(&self) -> &TenantId {
        &self.tenant
    }
    pub fn purpose(&self) -> UsePurpose {
        self.purpose
    }
    pub fn analyzed_at(&self) -> UtcInstant {
        self.analyzed_at
    }
    pub fn series(&self) -> Option<&SeriesId> {
        self.series.as_ref()
    }
    pub fn territory(&self) -> Option<&TerritoryId> {
        self.territory.as_ref()
    }
    pub fn observed_terms(&self) -> Digest32 {
        self.observed_terms
    }
}

/// One actual capture used by this read, with the affirmative Analyze decision
/// for that capture's original source/vintage identity, including folded aliases.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalyzedCapture {
    capture: DurableCapture,
    grant: UseGrantId,
    output: RightsLabel,
}

impl AnalyzedCapture {
    pub fn capture(&self) -> &DurableCapture {
        &self.capture
    }
    pub fn grant(&self) -> &UseGrantId {
        &self.grant
    }
    pub fn output(&self) -> &RightsLabel {
        &self.output
    }
}

/// A complete successful read. A refusal returns no partial observations.
///
/// The selected vintage is the canonical folded row. Its supporting captures
/// retain original aliases, receipts, releases, correction citations, admission
/// anchors, and rights. Support includes the selected row and its transitive
/// correction ancestry, in journal order, within the recording cutoff. It does
/// not include unrelated rows or evidence outside that cutoff.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservationRead {
    context: ObservationReadContext,
    vintage: IngestVintage,
    support: Vec<AnalyzedCapture>,
    rights: RightsLabel,
    observations: Vec<PublicObservation>,
}

impl ObservationRead {
    pub fn context(&self) -> &ObservationReadContext {
        &self.context
    }
    pub fn vintage(&self) -> &IngestVintage {
        &self.vintage
    }
    pub fn support(&self) -> &[AnalyzedCapture] {
        &self.support
    }
    pub fn rights(&self) -> &RightsLabel {
        &self.rights
    }
    pub fn observations(&self) -> &[PublicObservation] {
        &self.observations
    }
}

impl DurableVintageLedger {
    /// Select, authorize, verify, parse and stamp one source's archived table.
    /// This is the tenant-facing analysis path; metadata-only selection and raw
    /// parsing do not by themselves establish permission to analyze bytes.
    ///
    /// Every call revalidates the complete retained journal prefix, then applies
    /// the independent historical cutoffs. The current catalogue label, every
    /// supporting retained label and every Analyze decision's output are joined.
    /// Each original capture identity needs its own affirmative decision, even
    /// when several captures fold into one canonical vintage. A later alias
    /// outside `recorded_through` contributes neither rights nor provenance.
    ///
    /// Observations use the latest recording time of their supporting evidence,
    /// including correction ancestry. `context().analyzed_at()` separately
    /// records this invocation's use time. The period callback belongs to the
    /// exact family schema; values remain strict text until that family types
    /// them. This API neither authenticates a publisher nor qualifies a domain
    /// parser or evidence class supplied by the caller.
    pub fn query_observations(
        &self,
        journal: &mut Journal,
        gate: &Gatekeeper<'_>,
        query: &ObservationQuery<'_>,
        period: impl Fn(&Record) -> Result<(UtcInstant, UtcInstant), IngestError>,
    ) -> Result<ObservationRead, IngestError> {
        let mut rights = gate
            .catalogue
            .row(query.source)
            .map_err(IngestError::Rights)?
            .rights()
            .ok_or_else(|| IngestError::NoData {
                source: query.source.clone(),
            })?
            .label();
        // These identities were resolved against the installed registry when
        // this ledger was built. No persisted string becomes a new parser here.
        let parsers: Vec<_> = self
            .captures()
            .map(|capture| capture.vintage.parser())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let verified = Self::rebuild(journal, self.watermark(), &parsers)?;
        if &verified != self {
            return Err(schema_error(
                "the retained prefix differs from its cached projection",
            ));
        }
        let mut view = VintageLedger::new();
        let mut groups: BTreeMap<VintageId, Vec<&DurableCapture>> = BTreeMap::new();
        for capture in verified.captures().filter(|capture| {
            capture.vintage.source() == query.source
                && capture.vintage.parser().name == query.schema.parser.name
                && capture.stamp.recorded() <= query.recorded_through
        }) {
            let kept = match view.record(capture.vintage.clone())? {
                Recorded::New | Recorded::Correction { .. } => capture.vintage.vintage().clone(),
                Recorded::Republication { kept } => kept,
            };
            groups.entry(kept).or_default().push(capture);
        }
        let vintage = view
            .as_known_at(query.source, query.decision_at, query.mode)?
            .clone();
        if query.schema.parser != vintage.parser() {
            return Err(IngestError::SchemaUnsupported {
                parser: query.schema.parser,
                detail: format!(
                    "selected vintage {} requires parser {}; no other parser is tried",
                    vintage.vintage(),
                    vintage.parser(),
                ),
            });
        }
        // Use original capture identities for grants and provenance. The
        // selected row's normalized lineage only chooses the supporting groups.
        let selected_capture = groups
            .get(vintage.vintage())
            .and_then(|captures| captures.first())
            .ok_or_else(|| schema_error("selected vintage has no retained capture"))?;
        let mut needed = BTreeSet::new();
        let mut cursor = Some(vintage.vintage());
        while let Some(id) = cursor {
            if !needed.insert(id.clone()) {
                return Err(schema_error("cycle in selected correction lineage"));
            }
            let row = view
                .vintages(query.source)
                .iter()
                .find(|row| row.vintage() == id)
                .ok_or_else(|| schema_error("selected correction ancestry is absent"))?;
            cursor = row.supersedes();
        }
        let mut captures: Vec<_> = needed
            .iter()
            .flat_map(|id| groups.get(id).into_iter().flatten().copied())
            .collect();
        captures.sort_by_key(|capture| capture.anchor.seq);
        let recorded = captures
            .iter()
            .map(|capture| capture.stamp.recorded())
            .max()
            .ok_or_else(|| schema_error("selected vintage has no recording evidence"))?;
        if query.analyze.at < recorded {
            return Err(IngestError::Misuse {
                detail: "analysis use time precedes the evidence required by this read".into(),
            });
        }
        let mut support = Vec::with_capacity(captures.len());
        for capture in captures {
            let scope = UseScope {
                tenant: query.analyze.tenant,
                source: capture.vintage.source(),
                vintage: capture.vintage.vintage(),
                purpose: query.analyze.purpose,
                at: query.analyze.at,
                series: query.analyze.series,
                territory: query.analyze.territory,
            };
            let (grant, output) = gate.decide(
                &scope,
                UseAction::Analyze,
                Some(query.analyze.observed_terms),
            )?;
            rights = RightsLabel::union([&rights, &capture.rights, &output]);
            support.push(AnalyzedCapture {
                capture: capture.clone(),
                grant,
                output,
            });
        }
        let bytes = verified.read_payload(journal, selected_capture.anchor, &parsers)?;
        let table = query.schema.parse_csv(&bytes)?;
        let observations = observe(
            &table,
            &vintage,
            &ObservationSpec {
                subject: query.fields.subject,
                keys: query.fields.keys,
                lane: query.fields.lane,
                event_class: query.fields.event_class,
                evidence: query.fields.evidence.clone(),
                estimated: query.fields.estimated,
                rights: &rights,
                recorded,
            },
            period,
        )?;
        Ok(ObservationRead {
            context: ObservationReadContext {
                source: query.source.clone(),
                through: verified.watermark(),
                decision_at: query.decision_at,
                recorded_through: query.recorded_through,
                mode: query.mode,
                tenant: query.analyze.tenant.clone(),
                purpose: query.analyze.purpose,
                analyzed_at: query.analyze.at,
                series: query.analyze.series.cloned(),
                territory: query.analyze.territory.cloned(),
                observed_terms: *query.analyze.observed_terms,
            },
            vintage,
            support,
            rights,
            observations,
        })
    }
}
