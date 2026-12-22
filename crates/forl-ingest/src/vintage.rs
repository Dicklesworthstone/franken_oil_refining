//! Payload vintages and the lookahead rule (§49.6; INV-DATA-01, INV-DATA-14; FE-37; EDR CD-02).
//!
//! `available` belongs to the exact payload, not to the period it describes. It is the publisher's timestamp or the
//! release-calendar date of the release that contains these bytes, or a reconstructed bound for an identified
//! archived release, or else FORL's first verified fetch. Release evidence is bound to bytes by digest. A payload
//! whose digest is not the one a release's evidence records never receives that release's availability, so a later
//! revision cannot pass as an earlier release. An unknown release time is stored as the interval its evidence
//! supports, and admission uses the interval's late end, which fails closed.
//!
//! `ObservedPayload` and `ReconstructedLatest` are different kinds. A confirmation read (`as_known_at`) admits only
//! an observed payload available by the cutoff. A reconstructed latest value there refuses 510
//! `vintage_not_observed`. `as_known_at_exploratory` may return it, labelled, and its result is never gate-eligible.

use crate::{IngestError, ParserId};
use forl_src::{Digest32, KeyRef, LagBound, SourceId, UtcInstant, VintageId};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// How an availability interval is known.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AvailabilityBasis {
    /// The publisher's own timestamp for the release that holds the bytes: a WPSR release time, or a
    /// `Last-Modified` captured at fetch.
    PublisherTimestamp,
    /// The release calendar's date for the identified release.
    ReleaseCalendar,
    /// An archived release FORL did not capture live, tied to these bytes by evidence, dated with a lag bound.
    Reconstructed { lag_upper: LagBound },
    /// No release could be established, so the bytes are available from FORL's first verified fetch.
    FirstFetch,
}

/// The basis release evidence may carry. `FirstFetch` is not release evidence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseBasis {
    PublisherTimestamp,
    ReleaseCalendar,
    Reconstructed { lag_upper: LagBound },
}

impl From<ReleaseBasis> for AvailabilityBasis {
    fn from(basis: ReleaseBasis) -> Self {
        match basis {
            ReleaseBasis::PublisherTimestamp => Self::PublisherTimestamp,
            ReleaseBasis::ReleaseCalendar => Self::ReleaseCalendar,
            ReleaseBasis::Reconstructed { lag_upper } => Self::Reconstructed { lag_upper },
        }
    }
}

/// When a payload became available, as the interval its evidence supports. Admission uses `latest`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AvailabilityInterval {
    earliest: UtcInstant,
    latest: UtcInstant,
    basis: AvailabilityBasis,
}

impl AvailabilityInterval {
    /// `None` when `earliest` is after `latest`.
    pub fn new(earliest: UtcInstant, latest: UtcInstant, basis: AvailabilityBasis) -> Option<Self> {
        (earliest <= latest).then_some(Self {
            earliest,
            latest,
            basis,
        })
    }

    /// A known instant.
    pub fn at(instant: UtcInstant, basis: AvailabilityBasis) -> Self {
        Self {
            earliest: instant,
            latest: instant,
            basis,
        }
    }

    pub fn earliest(&self) -> UtcInstant {
        self.earliest
    }

    /// The late end: a payload is admitted at a cutoff only when this is at or before it.
    pub fn latest(&self) -> UtcInstant {
        self.latest
    }

    pub fn basis(&self) -> AvailabilityBasis {
        self.basis
    }
}

/// Evidence that an identified release held particular bytes: an archived release page, a captured `Last-Modified`
/// header, or a release-calendar entry with the release's file digest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseEvidence {
    release_label: String,
    payload: Digest32,
    evidence: Digest32,
    availability: AvailabilityInterval,
}

impl ReleaseEvidence {
    /// `payload` is the BLAKE3 (`b3sum`) of the release's bytes as the evidence records them, and `evidence` the
    /// digest of the evidence artifact itself. When the release was embargoed, it is available at the embargo's lift
    /// and not at its file time, so both ends move to at least `embargo_lift`. `None` when `earliest` is after
    /// `latest`.
    pub fn new(
        release_label: &str,
        payload: Digest32,
        evidence: Digest32,
        (earliest, latest): (UtcInstant, UtcInstant),
        basis: ReleaseBasis,
        embargo_lift: Option<UtcInstant>,
    ) -> Option<Self> {
        let lift = embargo_lift.unwrap_or(earliest);
        let availability =
            AvailabilityInterval::new(earliest.max(lift), latest.max(lift), basis.into())?;
        Some(Self {
            release_label: release_label.to_owned(),
            payload,
            evidence,
            availability,
        })
    }

    pub fn release_label(&self) -> &str {
        &self.release_label
    }

    pub fn payload(&self) -> Digest32 {
        self.payload
    }

    /// The archived evidence artifact binding this identified release to its
    /// bytes. Durable captures retain it rather than retaining only the label.
    pub fn evidence(&self) -> Digest32 {
        self.evidence
    }

    pub fn availability(&self) -> AvailabilityInterval {
        self.availability
    }

    /// The release's availability for these bytes, or 510 `vintage_not_observed` when they are not the release's
    /// bytes. A digest mismatch never receives the release's availability.
    pub fn bind(
        &self,
        source: &SourceId,
        bytes: &Digest32,
    ) -> Result<AvailabilityInterval, IngestError> {
        if &self.payload != bytes {
            return Err(IngestError::VintageNotObserved {
                source: source.clone(),
                detail: format!(
                    "payload {bytes} is not the payload {} that release `{}`'s evidence {} records, so it never \
                     receives that release's availability",
                    self.payload, self.release_label, self.evidence
                ),
            });
        }
        Ok(self.availability)
    }
}

/// The fields of a fetch other than its bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FetchSpec {
    pub source: SourceId,
    /// The access route, such as an API path. A key is named only by `key_ref`, never written into the route.
    pub route: String,
    pub fetched_utc: UtcInstant,
    pub http_status: u16,
    /// The mirror used when the publisher blocks automated clients.
    pub mirror: Option<String>,
    pub key_ref: Option<KeyRef>,
    /// BLAKE3 of the terms page as fetched with the payload.
    pub terms_snapshot: Digest32,
}

/// FORL's record of one fetch: the fetch's fields and the BLAKE3 and length of the bytes it returned.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FetchReceipt {
    spec: FetchSpec,
    bytes: Digest32,
    byte_len: u64,
}

const FETCH_RECEIPT_SCHEMA: &str = "forl.ingest.fetch_receipt.v1";

impl FetchReceipt {
    pub fn new(spec: FetchSpec, payload: &[u8]) -> Self {
        Self {
            spec,
            bytes: Digest32::of_content(payload),
            byte_len: payload.len() as u64,
        }
    }

    pub fn spec(&self) -> &FetchSpec {
        &self.spec
    }

    pub fn source(&self) -> &SourceId {
        &self.spec.source
    }

    pub fn fetched_utc(&self) -> UtcInstant {
        self.spec.fetched_utc
    }

    /// BLAKE3 (`b3sum`) of the payload.
    pub fn bytes(&self) -> Digest32 {
        self.bytes
    }

    pub fn byte_len(&self) -> u64 {
        self.byte_len
    }

    /// The receipt's canonical digest: each field length-prefixed, in declaration order.
    pub fn digest(&self) -> Digest32 {
        let mut out = Vec::new();
        let mut field = |bytes: &[u8]| {
            out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            out.extend_from_slice(bytes);
        };
        let s = &self.spec;
        field(s.source.as_str().as_bytes());
        field(s.route.as_bytes());
        field(&s.fetched_utc.0.to_le_bytes());
        field(&s.http_status.to_le_bytes());
        field(s.mirror.as_deref().unwrap_or("").as_bytes());
        field(&[u8::from(s.mirror.is_some())]);
        field(s.key_ref.as_ref().map_or("", |k| k.as_str()).as_bytes());
        field(&[u8::from(s.key_ref.is_some())]);
        field(s.terms_snapshot.as_bytes());
        field(self.bytes.as_bytes());
        field(&self.byte_len.to_le_bytes());
        Digest32::of(FETCH_RECEIPT_SCHEMA, &out)
    }

    fn reference(&self) -> ReceiptRef {
        ReceiptRef {
            receipt: self.digest(),
            fetched_utc: self.spec.fetched_utc,
        }
    }
}

/// A fetch receipt a vintage cites, with its capture time for `RecordedBySystem` reads.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ReceiptRef {
    pub receipt: Digest32,
    pub fetched_utc: UtcInstant,
}

/// What ties an observed payload to its availability.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AvailabilityEvidence {
    Release { release_label: String },
    FirstFetch { receipt: Digest32 },
}

/// Which kind of payload a vintage holds (FE-37).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PayloadKind {
    /// Bytes as published: a live capture, or an archived release tied to these bytes.
    ObservedPayload { evidence: AvailabilityEvidence },
    /// A later download standing for a vintage FORL never captured. `nominal` is when the uncaptured vintage would
    /// have been available; the bytes themselves are available only from `fetched`.
    ReconstructedLatest {
        fetched: UtcInstant,
        stands_for: String,
        nominal: AvailabilityInterval,
    },
}

/// One payload vintage of one source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IngestVintage {
    vintage: VintageId,
    source: SourceId,
    release_label: String,
    bytes: Digest32,
    availability: AvailabilityInterval,
    payload: PayloadKind,
    receipts: Vec<ReceiptRef>,
    parser: ParserId,
    supersedes: Option<VintageId>,
}

impl IngestVintage {
    /// An observed payload tied to an identified release: 510 `vintage_not_observed` when the fetched bytes are not
    /// the release's.
    pub fn observed(
        vintage: VintageId,
        receipt: &FetchReceipt,
        release: &ReleaseEvidence,
        parser: ParserId,
    ) -> Result<Self, IngestError> {
        let availability = release.bind(receipt.source(), &receipt.bytes())?;
        Ok(Self {
            vintage,
            source: receipt.source().clone(),
            release_label: release.release_label.clone(),
            bytes: receipt.bytes(),
            availability,
            payload: PayloadKind::ObservedPayload {
                evidence: AvailabilityEvidence::Release {
                    release_label: release.release_label.clone(),
                },
            },
            receipts: vec![receipt.reference()],
            parser,
            supersedes: None,
        })
    }

    /// An observed payload whose release cannot be established: available from this, FORL's first verified fetch.
    pub fn first_fetch(
        vintage: VintageId,
        receipt: &FetchReceipt,
        release_label: &str,
        parser: ParserId,
    ) -> Self {
        Self {
            vintage,
            source: receipt.source().clone(),
            release_label: release_label.to_owned(),
            bytes: receipt.bytes(),
            availability: AvailabilityInterval::at(
                receipt.fetched_utc(),
                AvailabilityBasis::FirstFetch,
            ),
            payload: PayloadKind::ObservedPayload {
                evidence: AvailabilityEvidence::FirstFetch {
                    receipt: receipt.digest(),
                },
            },
            receipts: vec![receipt.reference()],
            parser,
            supersedes: None,
        }
    }

    /// A later download standing for the uncaptured vintage `stands_for`, which would have been available at
    /// `nominal`. The bytes are available only from the fetch.
    pub fn reconstructed_latest(
        vintage: VintageId,
        receipt: &FetchReceipt,
        stands_for: &str,
        nominal: AvailabilityInterval,
        parser: ParserId,
    ) -> Self {
        Self {
            vintage,
            source: receipt.source().clone(),
            release_label: stands_for.to_owned(),
            bytes: receipt.bytes(),
            availability: AvailabilityInterval::at(
                receipt.fetched_utc(),
                AvailabilityBasis::FirstFetch,
            ),
            payload: PayloadKind::ReconstructedLatest {
                fetched: receipt.fetched_utc(),
                stands_for: stands_for.to_owned(),
                nominal,
            },
            receipts: vec![receipt.reference()],
            parser,
            supersedes: None,
        }
    }

    /// The same vintage, recorded as a correction of `previous` (a corrected file: new bytes, new vintage).
    pub fn superseding(mut self, previous: VintageId) -> Self {
        self.supersedes = Some(previous);
        self
    }

    pub fn vintage(&self) -> &VintageId {
        &self.vintage
    }

    pub fn source(&self) -> &SourceId {
        &self.source
    }

    pub fn release_label(&self) -> &str {
        &self.release_label
    }

    pub fn bytes(&self) -> Digest32 {
        self.bytes
    }

    /// When these bytes became available. For a reconstructed latest value this is its fetch.
    pub fn availability(&self) -> AvailabilityInterval {
        self.availability
    }

    pub fn payload(&self) -> &PayloadKind {
        &self.payload
    }

    pub fn receipts(&self) -> &[ReceiptRef] {
        &self.receipts
    }

    pub fn parser(&self) -> ParserId {
        self.parser
    }

    pub fn supersedes(&self) -> Option<&VintageId> {
        self.supersedes.as_ref()
    }

    pub fn is_observed(&self) -> bool {
        matches!(self.payload, PayloadKind::ObservedPayload { .. })
    }

    fn has_release_evidence(&self) -> bool {
        matches!(
            self.payload,
            PayloadKind::ObservedPayload {
                evidence: AvailabilityEvidence::Release { .. }
            }
        )
    }

    /// When a confirmation read in `mode` may first read these bytes. `PubliclyAvailableAtTime` uses the late end of
    /// the evidenced release, and has no answer without release evidence. `RecordedBySystem` uses FORL's earliest
    /// fetch receipt. A reconstructed latest value is never read in confirmation.
    fn readable_from(&self, mode: SelectionMode) -> Option<UtcInstant> {
        if !self.is_observed() {
            return None;
        }
        match mode {
            SelectionMode::PubliclyAvailableAtTime => self
                .has_release_evidence()
                .then_some(self.availability.latest),
            SelectionMode::RecordedBySystem => self.receipts.iter().map(|r| r.fetched_utc).min(),
        }
    }

    /// Fold a republication of the same bytes into this vintage. Receipts accumulate. Release evidence is never
    /// replaced by a first fetch, and is replaced only by earlier release evidence. A first fetch gives way to any
    /// release evidence, and otherwise to an earlier first fetch.
    fn absorb(&mut self, other: Self) {
        self.receipts.extend(other.receipts.iter().copied());
        self.receipts.sort();
        self.receipts.dedup();
        let replace = match (self.has_release_evidence(), other.has_release_evidence()) {
            (false, true) => true,
            (true, false) => false,
            _ => other.availability.latest < self.availability.latest,
        };
        if replace {
            self.availability = other.availability;
            self.payload = other.payload;
            self.release_label = other.release_label;
        }
    }

    /// When an exploratory read may see this vintage: an observed payload at its availability, and a reconstructed
    /// latest value at the vintage it stands for.
    fn visible_at(&self) -> UtcInstant {
        match &self.payload {
            PayloadKind::ObservedPayload { .. } => self.availability.latest,
            PayloadKind::ReconstructedLatest { nominal, .. } => nominal.latest,
        }
    }
}

/// What a replay reads (§49.6; §9).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionMode {
    /// What the public could read then. This needs archived-release evidence.
    PubliclyAvailableAtTime,
    /// What FORL itself captured then. This needs a FORL fetch receipt at or before the cutoff.
    RecordedBySystem,
}

/// How `VintageLedger::record` filed a vintage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Recorded {
    New,
    /// Unchanged bytes republished: the earliest evidenced release is kept, under the kept vintage's id, and the
    /// new receipts are added to it.
    Republication {
        kept: VintageId,
    },
    /// A corrected file: new bytes, a new vintage that supersedes the named one.
    Correction {
        supersedes: VintageId,
    },
}

/// The result of an exploratory read: a labelled vintage that is never gate-eligible.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExploratoryRead<'a> {
    pub vintage: &'a IngestVintage,
    pub gate_eligible: bool,
}

/// The canonical row and normalized declared lineage of one accepted id. A
/// republication may omit the canonical row's correction link, so its own
/// declared lineage must remain available when the same id is recorded again.
#[derive(Clone, Debug, Eq, PartialEq)]
struct VintageIdentity {
    kept: VintageId,
    supersedes: Option<VintageId>,
}

/// Every recorded vintage, by source, including the identities of republications
/// folded into canonical rows.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VintageLedger {
    sources: BTreeMap<SourceId, Vec<IngestVintage>>,
    identities: BTreeMap<SourceId, BTreeMap<VintageId, VintageIdentity>>,
}

impl VintageLedger {
    pub fn new() -> Self {
        Self::default()
    }

    /// One source's canonical vintages, in recording order. Republication ids
    /// remain valid correction targets even though they have no separate row.
    pub fn vintages(&self, source: &SourceId) -> &[IngestVintage] {
        self.sources.get(source).map_or(&[], Vec::as_slice)
    }

    /// File a vintage. Unchanged observed bytes under the same parser are a
    /// republication: receipts accumulate, release evidence is never displaced
    /// by a first fetch, and the earliest evidence of the same kind is kept.
    /// Every accepted id remains a valid correction target; stored correction
    /// links name canonical rows. A corrected file must carry different bytes.
    /// Recording any accepted id again is idempotent, and reusing it for other
    /// bytes, another parser, payload kind or declared lineage is a misuse.
    /// Identical bytes in distinct correction lineages require an explicit
    /// predecessor to disambiguate a new republication id. Refusal is atomic.
    pub fn record(&mut self, mut vintage: IngestVintage) -> Result<Recorded, IngestError> {
        let source = vintage.source.clone();
        let id = vintage.vintage.clone();
        let supersedes = if let Some(previous) = vintage.supersedes.as_ref() {
            let Some(identity) = self
                .identities
                .get(&source)
                .and_then(|ids| ids.get(previous))
            else {
                return Err(IngestError::Misuse {
                    detail: format!(
                        "vintage {id} supersedes {previous}, which is not recorded for {source}"
                    ),
                });
            };
            Some(identity.kept.clone())
        } else {
            None
        };
        let list = self.vintages(&source);
        if let Some(identity) = self
            .identities
            .get(&source)
            .and_then(|ids| ids.get(&id))
            .cloned()
        {
            let index = list
                .iter()
                .position(|v| v.vintage == identity.kept)
                .expect("every accepted identity has a canonical row");
            let same = &list[index];
            // The same id for the same bytes, parser and lineage is the same vintage again: an observed payload folds
            // in the new evidence, and a reconstructed one must match exactly.
            let same_kind = match (&same.payload, &vintage.payload) {
                (PayloadKind::ObservedPayload { .. }, PayloadKind::ObservedPayload { .. }) => true,
                (a, b) => a == b && same.release_label == vintage.release_label,
            };
            if same_kind
                && same.bytes == vintage.bytes
                && same.parser == vintage.parser
                && identity.supersedes == supersedes
            {
                self.sources
                    .get_mut(&source)
                    .expect("every accepted identity has a source")[index]
                    .absorb(vintage);
                return Ok(Recorded::Republication {
                    kept: identity.kept,
                });
            }
            return Err(IngestError::Misuse {
                detail: format!(
                    "vintage {} of {} is already recorded with other bytes or provenance",
                    vintage.vintage, vintage.source
                ),
            });
        }
        if let Some(previous) = supersedes.as_ref() {
            let old = list
                .iter()
                .find(|v| &v.vintage == previous)
                .expect("every accepted predecessor has a canonical row");
            if old.bytes == vintage.bytes {
                return Err(IngestError::Misuse {
                    detail: format!(
                        "vintage {} supersedes {previous} with the same bytes; unchanged bytes are a republication",
                        vintage.vintage
                    ),
                });
            }
        }
        let republication = if vintage.is_observed() {
            let mut candidates = list.iter().enumerate().filter(|(_, v)| {
                v.is_observed()
                    && v.bytes == vintage.bytes
                    && v.parser == vintage.parser
                    && (supersedes.is_none() || v.supersedes == supersedes)
            });
            let first = candidates.next().map(|(index, _)| index);
            if candidates.next().is_some() {
                return Err(IngestError::Misuse {
                    detail: format!(
                        "vintage {id} of {source} matches multiple correction lineages; name the predecessor explicitly"
                    ),
                });
            }
            first
        } else {
            None
        };
        let (kept, recorded) = if let Some(index) = republication {
            let kept = list[index].vintage.clone();
            self.sources
                .get_mut(&source)
                .expect("a republication has a recorded source")[index]
                .absorb(vintage);
            (kept.clone(), Recorded::Republication { kept })
        } else {
            vintage.supersedes = supersedes.clone();
            let recorded = match &supersedes {
                Some(previous) => Recorded::Correction {
                    supersedes: previous.clone(),
                },
                None => Recorded::New,
            };
            self.sources
                .entry(source.clone())
                .or_default()
                .push(vintage);
            (id.clone(), recorded)
        };
        self.identities
            .entry(source)
            .or_default()
            .insert(id, VintageIdentity { kept, supersedes });
        Ok(recorded)
    }

    /// The confirmation read (§49.6): of the observed payloads `mode` can read by `t_dec`, and that no other such
    /// payload supersedes, the one read from latest. A reconstructed latest value standing for an unobserved release
    /// knowable at `t_dec`, and later than the payload found, refuses 510 `vintage_not_observed`, as does a mode no
    /// vintage meets. When every observed vintage arrives later, the read refuses 510 `observation`.
    pub fn as_known_at(
        &self,
        source: &SourceId,
        t_dec: UtcInstant,
        mode: SelectionMode,
    ) -> Result<&IngestVintage, IngestError> {
        let list = self.vintages(source);
        let readable = |v: &IngestVintage| v.readable_from(mode).filter(|at| *at <= t_dec);
        let candidates: Vec<&IngestVintage> =
            list.iter().filter(|v| readable(v).is_some()).collect();
        let not_observed = |detail: String| IngestError::VintageNotObserved {
            source: source.clone(),
            detail,
        };
        if let Some(found) = current(list, &candidates)
            .into_iter()
            .max_by(|a, b| latest_first(a, b, |v| readable(v).unwrap_or(UtcInstant(i64::MIN))))
        {
            let found_at = readable(found).unwrap_or(UtcInstant(i64::MIN));
            let missed = list.iter().find(|v| {
                matches!(&v.payload, PayloadKind::ReconstructedLatest { nominal, .. }
                    if nominal.latest <= t_dec && nominal.latest > found_at)
                    && !candidates
                        .iter()
                        .any(|c| c.release_label == v.release_label)
            });
            if let Some(stand_in) = missed {
                return Err(not_observed(format!(
                    "at {} ns the release `{}` was knowable, but only the ReconstructedLatest vintage {} stands for it; \
                     reading the older {} instead would hide that release",
                    t_dec.0, stand_in.release_label, stand_in.vintage, found.vintage
                )));
            }
            return Ok(found);
        }
        if let Some(stand_in) = list.iter().find(|v| {
            matches!(&v.payload, PayloadKind::ReconstructedLatest { nominal, .. } if nominal.latest <= t_dec)
        }) {
            return Err(not_observed(format!(
                "at {} ns only the ReconstructedLatest vintage {} (fetched later) stands for `{}`; a latest download \
                 never stands in for an uncaptured vintage",
                t_dec.0, stand_in.vintage, stand_in.release_label
            )));
        }
        let unmet = list
            .iter()
            .filter(|v| v.is_observed() && v.availability.latest <= t_dec)
            .count();
        if unmet > 0 {
            return Err(not_observed(format!(
                "{unmet} observed vintage(s) were available by {} ns, but none meets {mode:?}",
                t_dec.0
            )));
        }
        match list
            .iter()
            .filter(|v| v.is_observed())
            .map(|v| v.availability.latest)
            .min()
        {
            Some(next_available) => Err(IngestError::Lookahead {
                source: source.clone(),
                t_dec,
                next_available,
            }),
            None => Err(not_observed(format!(
                "no observed vintage of {source} is recorded"
            ))),
        }
    }

    /// The exploratory read: the vintage of either kind most recently visible at `t_dec`, an observed payload
    /// before a reconstructed one at the same instant. The result is labelled by its kind and is never
    /// gate-eligible.
    pub fn as_known_at_exploratory(
        &self,
        source: &SourceId,
        t_dec: UtcInstant,
    ) -> Result<ExploratoryRead<'_>, IngestError> {
        let list = self.vintages(source);
        let visible: Vec<&IngestVintage> =
            list.iter().filter(|v| v.visible_at() <= t_dec).collect();
        if let Some(vintage) = current(list, &visible)
            .into_iter()
            .max_by(|a, b| latest_first(a, b, IngestVintage::visible_at))
        {
            return Ok(ExploratoryRead {
                vintage,
                gate_eligible: false,
            });
        }
        match list.iter().map(IngestVintage::visible_at).min() {
            Some(next_available) => Err(IngestError::Lookahead {
                source: source.clone(),
                t_dec,
                next_available,
            }),
            None => Err(IngestError::VintageNotObserved {
                source: source.clone(),
                detail: format!("no vintage of {source} is recorded"),
            }),
        }
    }
}

/// The candidates that no other candidate supersedes, directly or through recorded corrections, so a correction
/// is never outranked by the file it corrects.
fn current<'a>(
    list: &'a [IngestVintage],
    candidates: &[&'a IngestVintage],
) -> Vec<&'a IngestVintage> {
    let mut superseded: BTreeSet<&VintageId> = BTreeSet::new();
    for candidate in candidates {
        let mut next = candidate.supersedes.as_ref();
        while let Some(id) = next {
            if !superseded.insert(id) {
                break;
            }
            next = list
                .iter()
                .find(|v| &v.vintage == id)
                .and_then(|v| v.supersedes.as_ref());
        }
    }
    candidates
        .iter()
        .copied()
        .filter(|c| !superseded.contains(&c.vintage))
        .collect()
}

/// Order by `at`, then an observed payload over a reconstructed one, then vintage id, so the maximum is unique.
fn latest_first(
    a: &IngestVintage,
    b: &IngestVintage,
    at: impl Fn(&IngestVintage) -> UtcInstant,
) -> Ordering {
    at(a)
        .cmp(&at(b))
        .then(a.is_observed().cmp(&b.is_observed()))
        .then_with(|| a.vintage.cmp(&b.vintage))
}
