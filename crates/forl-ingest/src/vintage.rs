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
use std::collections::BTreeMap;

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

impl SelectionMode {
    fn admits(self, vintage: &IngestVintage, t_dec: UtcInstant) -> bool {
        match self {
            Self::PubliclyAvailableAtTime => matches!(
                vintage.payload,
                PayloadKind::ObservedPayload {
                    evidence: AvailabilityEvidence::Release { .. }
                }
            ),
            Self::RecordedBySystem => vintage.receipts.iter().any(|r| r.fetched_utc <= t_dec),
        }
    }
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

/// Every recorded vintage, by source.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VintageLedger {
    sources: BTreeMap<SourceId, Vec<IngestVintage>>,
}

impl VintageLedger {
    pub fn new() -> Self {
        Self::default()
    }

    /// One source's vintages, in recording order.
    pub fn vintages(&self, source: &SourceId) -> &[IngestVintage] {
        self.sources.get(source).map_or(&[], Vec::as_slice)
    }

    /// File a vintage. Unchanged observed bytes are a republication, and the earliest evidenced release is kept. A
    /// corrected file must name the vintage it supersedes and carry other bytes. Recording the same vintage again is
    /// idempotent, and reusing its id for anything else is a misuse.
    pub fn record(&mut self, vintage: IngestVintage) -> Result<Recorded, IngestError> {
        let list = self.sources.entry(vintage.source.clone()).or_default();
        if let Some(same) = list.iter().find(|v| v.vintage == vintage.vintage) {
            if *same == vintage {
                return Ok(Recorded::Republication {
                    kept: same.vintage.clone(),
                });
            }
            return Err(IngestError::Misuse {
                detail: format!(
                    "vintage {} of {} is already recorded with other bytes or provenance",
                    vintage.vintage, vintage.source
                ),
            });
        }
        if let Some(previous) = vintage.supersedes.clone() {
            let Some(old) = list.iter().find(|v| v.vintage == previous) else {
                return Err(IngestError::Misuse {
                    detail: format!(
                        "vintage {} supersedes {previous}, which is not recorded for {}",
                        vintage.vintage, vintage.source
                    ),
                });
            };
            if old.bytes == vintage.bytes {
                return Err(IngestError::Misuse {
                    detail: format!(
                        "vintage {} supersedes {previous} with the same bytes; unchanged bytes are a republication",
                        vintage.vintage
                    ),
                });
            }
            list.push(vintage);
            return Ok(Recorded::Correction {
                supersedes: previous,
            });
        }
        if vintage.is_observed()
            && let Some(kept) = list
                .iter_mut()
                .find(|v| v.is_observed() && v.bytes == vintage.bytes)
        {
            kept.receipts.extend(vintage.receipts.iter().copied());
            kept.receipts.sort();
            kept.receipts.dedup();
            if vintage.availability.latest < kept.availability.latest {
                kept.availability = vintage.availability;
                kept.payload = vintage.payload;
                kept.release_label = vintage.release_label;
            }
            return Ok(Recorded::Republication {
                kept: kept.vintage.clone(),
            });
        }
        list.push(vintage);
        Ok(Recorded::New)
    }

    /// The confirmation read (§49.6): the observed payload with the latest availability at or before `t_dec` that
    /// `mode` admits. A reconstructed latest value standing for a vintage knowable at `t_dec` refuses 510
    /// `vintage_not_observed`, as does a mode no vintage meets. When every observed vintage arrives later, the read
    /// refuses 510 `observation`.
    pub fn as_known_at(
        &self,
        source: &SourceId,
        t_dec: UtcInstant,
        mode: SelectionMode,
    ) -> Result<&IngestVintage, IngestError> {
        let list = self.vintages(source);
        let available = |v: &&IngestVintage| v.is_observed() && v.availability.latest <= t_dec;
        if let Some(found) = list
            .iter()
            .filter(available)
            .filter(|v| mode.admits(v, t_dec))
            .max_by(|a, b| latest_first(a, b, |v| v.availability.latest))
        {
            return Ok(found);
        }
        let not_observed = |detail: String| IngestError::VintageNotObserved {
            source: source.clone(),
            detail,
        };
        if let Some(stand_in) = list.iter().find(|v| {
            matches!(&v.payload, PayloadKind::ReconstructedLatest { nominal, .. } if nominal.latest <= t_dec)
        }) {
            return Err(not_observed(format!(
                "at {} ns only the ReconstructedLatest vintage {} (fetched later) stands for `{}`; a latest download \
                 never stands in for an uncaptured vintage",
                t_dec.0, stand_in.vintage, stand_in.release_label
            )));
        }
        let unmet = list.iter().filter(available).count();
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
        if let Some(vintage) = list
            .iter()
            .filter(|v| v.visible_at() <= t_dec)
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
