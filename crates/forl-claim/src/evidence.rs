//! Evidence classes, antichain `EvidenceFloor`, FE-23 `EvidenceLane`/`LaneSet`/
//! `EventObservationClass`, FE-38 subject/kind tags, and claim colours (§7.4–§7.5, §8.2; BD-046).

use crate::no_launder::Parent;
use forl_types::{
    DecodeError, Digest32, DigestMismatch, Encoder, Refusal, RefusalAdapterError, TenantId,
};
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;

/// Domain errors for `forl-claim` (K0 pure typed errors).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimError {
    /// P1 S2 G03-Q7: an empty `LaneSet` refuses at construction.
    EmptyLaneSet,
    /// Caller attempted to construct or override an evidence class/kind directly (PO-RET-07).
    CallerSetEvidenceRefused { detail: &'static str },
    /// Nobody vouches for the record or the claim that this evidence is said to come from.
    NotVouchedFor { what: &'static str },
    /// Wire decode failed integrity check (`ClaimId` != recomputed canonical body digest).
    DerivedIdMismatch(DigestMismatch),
    /// World lane (`ArchetypeSimulated` or `SyntheticTruth`) cannot become a real-target
    /// `Observation` or `AdministrativeRecord` (LN-1, LN-2).
    WorldOriginPromotionRefused { detail: &'static str },
    /// `PilotObserved` claim must name its owning pilot tenant (LN-5).
    PilotTenantRequired,
    /// Transfer validation missing for world-origin real-target forecast/counterfactual (LN-2a).
    TransferValidationMissing,
    /// Transfer validation expired (`at >= review_by`) or revalidation trigger fired (TV-3).
    TransferValidationExpired { detail: String },
    /// Holdout claim appears in training lineage (TV-2).
    HoldoutNotIndependent { overlapping_claim: Digest32 },
    /// Request lies outside the validation's target, domain, kind, or horizon (TV-1).
    OutsideValidationScope { detail: String },
    /// `Conflicted` and `NotApplicable` exist only on claims, never raw channels (§11.1).
    NotChannelRepresentable { state: &'static str },
    /// `Sim` and `Utc` time axes never mix (INV-RET-10).
    TimeAxisMismatch,
    /// NL-6: an input was refused, and for this reason the result is too.
    RefusalAbsorbing(Refusal),
    /// NL-4: nothing has calibrated this forecast, and what it calibrated of its inputs does not count.
    CalibrationRequired,
    /// NL-8: a score of other forecasts than those of the fixed slots.
    CalibrationScoreInvalid { detail: &'static str },
    /// A forecast that nobody can score, because its contract leaves this open (§10.5).
    ScoringContractMissing { field: &'static str },
    /// A forecast that is no distribution, or not the one that its contract asks for (§10.5).
    PredictiveMalformed { detail: &'static str },
    /// INV-RET-06: a forecast that was not provably there in time.
    RegistrationLate { detail: &'static str },
    /// A field holds what its type does not allow.
    WireMalformed { field: &'static str },
    /// These bytes are no claim.
    Undecodable(DecodeError),
}

impl ClaimError {
    /// The registered refusal of this error (§60.9). An error that has no row there says so instead of inventing a code.
    pub fn refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        let (code, subcase) = match self {
            Self::EmptyLaneSet => (208, Some("lane_set_empty")),
            Self::CallerSetEvidenceRefused { .. } | Self::NotVouchedFor { .. } => (208, None),
            Self::WorldOriginPromotionRefused { .. } => (202, None),
            Self::TransferValidationMissing => (212, Some("transfer_validation_missing")),
            Self::TransferValidationExpired { .. } => (212, Some("transfer_validation_expired")),
            Self::OutsideValidationScope { .. } => (212, Some("outside_validation_scope")),
            Self::HoldoutNotIndependent { .. } => (212, Some("holdout_not_independent")),
            Self::CalibrationScoreInvalid { .. } => (208, None),
            Self::CalibrationRequired => (213, None),
            Self::ScoringContractMissing { .. } => (213, Some("scoring_contract_missing")),
            Self::PredictiveMalformed { .. } => (213, Some("predictive_representation_malformed")),
            Self::RegistrationLate { .. } => (510, Some("registration")),
            Self::RefusalAbsorbing(refusal) => return Ok(refusal.clone()),
            Self::DerivedIdMismatch(error) => return Refusal::try_from(error),
            Self::Undecodable(error) => return Refusal::try_from(error),
            Self::PilotTenantRequired
            | Self::NotChannelRepresentable { .. }
            | Self::TimeAxisMismatch
            | Self::WireMalformed { .. } => {
                return Err(RefusalAdapterError::Unregistered {
                    kind: "ClaimError",
                    what: self.to_string(),
                });
            }
        };
        let what = self.to_string();
        Ok(Refusal::new(code, subcase, "forl-claim", what)?)
    }
}

impl From<DigestMismatch> for ClaimError {
    fn from(error: DigestMismatch) -> Self {
        Self::DerivedIdMismatch(error)
    }
}

impl From<DecodeError> for ClaimError {
    fn from(error: DecodeError) -> Self {
        Self::Undecodable(error)
    }
}

impl fmt::Display for ClaimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLaneSet => write!(
                f,
                "lane_set_empty: LaneSet must contain at least one EvidenceLane"
            ),
            Self::CallerSetEvidenceRefused { detail } => {
                write!(f, "caller-set evidence or class refused: {detail}")
            }
            Self::NotVouchedFor { what } => write!(f, "nobody vouches for {what}"),
            Self::DerivedIdMismatch(error) => error.fmt(f),
            Self::WorldOriginPromotionRefused { detail } => {
                write!(f, "non-promotion violation (LN-1/LN-2): {detail}")
            }
            Self::PilotTenantRequired => {
                write!(f, "LN-5: PilotObserved claim must carry a pilot TenantId")
            }
            Self::TransferValidationMissing => {
                write!(
                    f,
                    "transfer_validation_missing: real-site forecast with world origin requires TransferValidation"
                )
            }
            Self::TransferValidationExpired { detail } => {
                write!(f, "transfer_validation_expired: {detail}")
            }
            Self::HoldoutNotIndependent { overlapping_claim } => {
                write!(
                    f,
                    "holdout_not_independent: claim {overlapping_claim} is in both training lineage and holdout"
                )
            }
            Self::OutsideValidationScope { detail } => {
                write!(f, "outside_validation_scope: {detail}")
            }
            Self::NotChannelRepresentable { state } => {
                write!(
                    f,
                    "ClaimState::{state} arises only from reconciliation and cannot project to a raw channel"
                )
            }
            Self::TimeAxisMismatch => {
                write!(f, "INV-RET-10: cannot compare Sim and Utc AxisStamps")
            }
            Self::RefusalAbsorbing(refusal) => {
                write!(f, "NL-6: an input was refused: {}", refusal.what())
            }
            Self::CalibrationRequired => {
                write!(f, "NL-4: this forecast has no calibration of its own")
            }
            Self::CalibrationScoreInvalid { detail } => {
                write!(f, "NL-8 calibration_score invalid: {detail}")
            }
            Self::ScoringContractMissing { field } => {
                write!(f, "the scoring contract names no {field}")
            }
            Self::PredictiveMalformed { detail } => write!(f, "malformed forecast: {detail}"),
            Self::RegistrationLate { detail } => write!(f, "INV-RET-06: {detail}"),
            Self::WireMalformed { field } => {
                write!(f, "ClaimWire missing or invalid field: {field}")
            }
            Self::Undecodable(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ClaimError {}

/// §7.4 evidence classes with partial order:
/// `Measured > Derived > ModelledCalibrated > {ModelledUncalibrated, Transferred{aoa}, Elicited} > Assumed > Assertion`.
/// The three middle classes are mutually incomparable!
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceClass {
    Measured,
    Derived,
    ModelledCalibrated,
    ModelledUncalibrated,
    Transferred { aoa: String },
    Elicited,
    Assumed,
    Assertion,
}

impl EvidenceClass {
    const fn rank_tier(&self) -> u8 {
        match self {
            Self::Measured => 5,
            Self::Derived => 4,
            Self::ModelledCalibrated => 3,
            Self::ModelledUncalibrated | Self::Transferred { .. } | Self::Elicited => 2,
            Self::Assumed => 1,
            Self::Assertion => 0,
        }
    }

    /// Partial-order comparison per §7.4 (`None` for distinct incomparable middle classes).
    #[must_use]
    pub fn partial_order(&self, other: &Self) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }
        match self.rank_tier().cmp(&other.rank_tier()) {
            Ordering::Greater => Some(Ordering::Greater),
            Ordering::Less => Some(Ordering::Less),
            Ordering::Equal => None, // Mutually incomparable middle tier
        }
    }

    /// True iff `self >= min` in the §7.4 partial order.
    #[must_use]
    pub fn meets(&self, min: &Self) -> bool {
        matches!(
            self.partial_order(min),
            Some(Ordering::Greater | Ordering::Equal)
        )
    }

    pub(crate) fn encode_into(&self, enc: &mut Encoder) {
        match self {
            Self::Measured => enc.field(b"Measured"),
            Self::Derived => enc.field(b"Derived"),
            Self::ModelledCalibrated => enc.field(b"ModelledCalibrated"),
            Self::ModelledUncalibrated => enc.field(b"ModelledUncalibrated"),
            Self::Transferred { aoa } => {
                enc.field(b"Transferred");
                enc.field(aoa.as_bytes());
            }
            Self::Elicited => enc.field(b"Elicited"),
            Self::Assumed => enc.field(b"Assumed"),
            Self::Assertion => enc.field(b"Assertion"),
        }
    }
}

/// Non-empty antichain of minimal input [`EvidenceClass`]es (§7.4, NL-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceFloor {
    minimal: BTreeSet<EvidenceClass>,
}

impl EvidenceFloor {
    #[must_use]
    pub fn singleton(class: EvidenceClass) -> Self {
        let mut minimal = BTreeSet::new();
        minimal.insert(class);
        Self { minimal }
    }

    /// Compute the minimal antichain over a non-empty list of input classes (NL-2).
    /// Any input carrying `Assertion` dominates everything down to `{Assertion}`.
    pub fn from_classes(
        classes: impl IntoIterator<Item = EvidenceClass>,
    ) -> Result<Self, ClaimError> {
        let all: Vec<EvidenceClass> = classes.into_iter().collect();
        if all.is_empty() {
            return Err(ClaimError::WireMalformed {
                field: "evidence_floor",
            });
        }
        let mut minimal = BTreeSet::new();
        for c in &all {
            let strictly_above_another = all
                .iter()
                .any(|other| matches!(c.partial_order(other), Some(Ordering::Greater)));
            if !strictly_above_another {
                minimal.insert(c.clone());
            }
        }
        Ok(Self { minimal })
    }

    /// Derive the antichain floor of a deterministic transform from parent floors (NL-2).
    /// A deterministic transform has ceiling `Derived`, so even `Measured` inputs cap at `Derived`.
    pub fn derive_transform(parent_floors: &[Self]) -> Result<Self, ClaimError> {
        if parent_floors.is_empty() {
            return Err(ClaimError::WireMalformed {
                field: "parent_floors",
            });
        }
        let mut candidates = Vec::new();
        for floor in parent_floors {
            for c in &floor.minimal {
                if *c == EvidenceClass::Measured {
                    candidates.push(EvidenceClass::Derived);
                } else {
                    candidates.push(c.clone());
                }
            }
        }
        Self::from_classes(candidates)
    }

    /// Join multiple floors without imposing a `Derived` ceiling (pure minimal-antichain meet).
    pub fn meet(floors: &[Self]) -> Result<Self, ClaimError> {
        let mut all = Vec::new();
        for f in floors {
            all.extend(f.minimal.iter().cloned());
        }
        Self::from_classes(all)
    }

    #[must_use]
    pub fn members(&self) -> &BTreeSet<EvidenceClass> {
        &self.minimal
    }

    /// Use admission passes iff **every** member of the floor meets `min` (§7.4).
    #[must_use]
    pub fn meets_minimum(&self, min: &EvidenceClass) -> bool {
        self.minimal.iter().all(|c| c.meets(min))
    }

    #[must_use]
    pub fn contains_assertion(&self) -> bool {
        self.minimal.contains(&EvidenceClass::Assertion)
    }

    pub(crate) fn encode_into(&self, enc: &mut Encoder) {
        let mut inner = Encoder::new();
        for c in &self.minimal {
            c.encode_into(&mut inner);
        }
        enc.field(&inner.into_bytes());
    }
}

/// FE-23 evidence world lane (never merged with [`EventObservationClass`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceLane {
    PublicObserved = 0,
    ArchetypeSimulated = 1,
    SyntheticTruth = 2,
    PilotObserved = 3,
}

impl EvidenceLane {
    pub const ALL: [Self; 4] = [
        Self::PublicObserved,
        Self::ArchetypeSimulated,
        Self::SyntheticTruth,
        Self::PilotObserved,
    ];

    const fn bit(self) -> u8 {
        1u8 << (self as u8)
    }

    #[must_use]
    pub const fn is_world_lane(self) -> bool {
        matches!(self, Self::ArchetypeSimulated | Self::SyntheticTruth)
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::PublicObserved => "public_observed",
            Self::ArchetypeSimulated => "archetype",
            Self::SyntheticTruth => "synthetic",
            Self::PilotObserved => "pilot_observed",
        }
    }
}

/// Non-empty monotone bitset of [`EvidenceLane`] origins (FE-38, P1 S2 G03-Q7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LaneSet(u8);

impl LaneSet {
    #[must_use]
    pub const fn singleton(lane: EvidenceLane) -> Self {
        Self(lane.bit())
    }

    /// Construct a `LaneSet`; refuses empty sets (`ClaimError::EmptyLaneSet`).
    pub fn from_lanes(lanes: impl IntoIterator<Item = EvidenceLane>) -> Result<Self, ClaimError> {
        let mut bits = 0u8;
        for lane in lanes {
            bits |= lane.bit();
        }
        if bits == 0 {
            return Err(ClaimError::EmptyLaneSet);
        }
        Ok(Self(bits))
    }

    /// Monotone union of origin lanes (LN-1).
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[must_use]
    pub const fn contains(self, lane: EvidenceLane) -> bool {
        (self.0 & lane.bit()) != 0
    }

    #[must_use]
    pub const fn contains_world_lane(self) -> bool {
        self.contains(EvidenceLane::ArchetypeSimulated)
            || self.contains(EvidenceLane::SyntheticTruth)
    }

    #[must_use]
    pub const fn contains_pilot(self) -> bool {
        self.contains(EvidenceLane::PilotObserved)
    }

    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }
}

/// FE-23 distinct enum for how a real-site event is known (NEVER merged with [`EvidenceLane`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventObservationClass {
    ObservedRegulatorOrSatellite,
    ReportedDisclosure,
    InferredFromAggregates,
}

impl EventObservationClass {
    pub const ALL: [Self; 3] = [
        Self::ObservedRegulatorOrSatellite,
        Self::ReportedDisclosure,
        Self::InferredFromAggregates,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ObservedRegulatorOrSatellite => "ObservedRegulatorOrSatellite",
            Self::ReportedDisclosure => "ReportedDisclosure",
            Self::InferredFromAggregates => "InferredFromAggregates",
        }
    }
}

/// FE-38 subject world: real refinery target, compiled archetype, or synthetic world.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SubjectWorld {
    Real(String),
    Archetype(String),
    Synthetic(String),
}

impl SubjectWorld {
    #[must_use]
    pub const fn is_real(&self) -> bool {
        matches!(self, Self::Real(_))
    }

    pub(crate) fn encode_into(&self, enc: &mut Encoder) {
        match self {
            Self::Real(id) => {
                enc.field(b"Real");
                enc.field(id.as_bytes());
            }
            Self::Archetype(id) => {
                enc.field(b"Archetype");
                enc.field(id.as_bytes());
            }
            Self::Synthetic(id) => {
                enc.field(b"Synthetic");
                enc.field(id.as_bytes());
            }
        }
    }
}

/// FE-38 claim kind (fixed by origin, never caller-set).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClaimKind {
    Observation,
    Forecast,
    Counterfactual,
    ArithmeticIdentity,
    AdministrativeRecord,
}

impl ClaimKind {
    pub const ALL: [Self; 5] = [
        Self::Observation,
        Self::Forecast,
        Self::Counterfactual,
        Self::ArithmeticIdentity,
        Self::AdministrativeRecord,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Observation => "Observation",
            Self::Forecast => "Forecast",
            Self::Counterfactual => "Counterfactual",
            Self::ArithmeticIdentity => "ArithmeticIdentity",
            Self::AdministrativeRecord => "AdministrativeRecord",
        }
    }
}

/// Claim display/admission colour (§8.2, NL-1).
/// `Uncolored < Estimated < Validated < Verified`; `Assertion` always has `Uncolored`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClaimColor {
    Uncolored = 0,
    Estimated = 1,
    Validated = 2,
    Verified = 3,
}

/// §8.2: project colour from `EvidenceFloor` and admission state.
/// Without formal calibration/verification admission, the ceiling is `Estimated`;
/// any `Assertion` floor is `Uncolored`.
#[must_use]
pub fn project_color(floor: &EvidenceFloor, has_calibration_admission: bool) -> ClaimColor {
    if floor.contains_assertion() {
        return ClaimColor::Uncolored;
    }
    if has_calibration_admission && floor.meets_minimum(&EvidenceClass::ModelledCalibrated) {
        ClaimColor::Validated
    } else {
        ClaimColor::Estimated
    }
}

/// Origin descriptor passed to `Claim::from_origin` (§8.1).
/// Fixes evidence class, kind, and FE-38 fields so callers can never launder evidence classes.
#[derive(Clone, Debug)]
pub enum ClaimOrigin {
    /// Instrument, lab QA, or `forl-observe` channel value -> `Measured`, `Observation`. `record` is the QA record or
    /// the channel value; the caller's [`Vouch`](crate::Vouch) has to know it.
    InstrumentOrLabQa {
        record: Digest32,
        lane: EvidenceLane,
        subject: SubjectWorld,
        observation_class: Option<EventObservationClass>,
        pilot_tenant: Option<TenantId>,
    },
    /// Registered deterministic transform -> `Derived` ceiling. Floor, lanes, kind, rights and tenant come from the
    /// claims that it computes with.
    DeterministicTransform {
        parents: Vec<Parent>,
        subject: SubjectWorld,
    },
    /// An integer ledger that closes -> an `ArithmeticIdentity` with the class of what it adds up. Its value has to be exact,
    /// and only the crates that keep such ledgers can make one (INV-RET-14).
    LedgerClosure {
        parents: Vec<Parent>,
        subject: SubjectWorld,
    },
    /// Uncalibrated kernel/model output -> `ModelledUncalibrated`, or less if an input is less. `inputs` are the claims
    /// that it computes with, was trained on or is calibrated by.
    ModelKernel {
        inputs: Vec<Parent>,
        subject: SubjectWorld,
        lanes: LaneSet,
        kind: ClaimKind,
        pilot_tenant: Option<TenantId>,
    },
    /// Transferred analogue within a declared Area of Applicability -> `Transferred { aoa }`.
    Analogue {
        aoa: String,
        subject: SubjectWorld,
        lanes: LaneSet,
        kind: ClaimKind,
        pilot_tenant: Option<TenantId>,
    },
    /// Structured expert elicitation -> `Elicited`.
    Elicitation {
        subject: SubjectWorld,
        lanes: LaneSet,
        kind: ClaimKind,
        pilot_tenant: Option<TenantId>,
    },
    /// Declared premise -> `Assumed`.
    DeclaredPremise {
        subject: SubjectWorld,
        lanes: LaneSet,
        kind: ClaimKind,
        pilot_tenant: Option<TenantId>,
    },
    /// Unreviewed import, LLM extraction, vendor figure, or announcement -> `Assertion`.
    UnreviewedAssertion {
        subject: SubjectWorld,
        lanes: LaneSet,
        kind: ClaimKind,
        pilot_tenant: Option<TenantId>,
    },
}
