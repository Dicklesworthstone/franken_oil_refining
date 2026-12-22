//! Bounded operational recipe exploration over actual tank inventories.
//!
//! Every candidate is independently admitted by native tankage, exact element
//! quality and, when requested, the supplied nonlinear blend model. Search does
//! not change physical state. Its objective is a declared dimensionless penalty
//! on actual moved mass, not money, and its result is not a Slate certificate or
//! a claim about recipes outside the declared finite grid.

use forl_flowsheet::network::{Digest32, Encoder};
use forl_flowsheet::settlement::{ApportionmentError, ApportionmentReceipt};
use forl_tankage::{
    BlendDraw, BlendError, BlendGrade, BlendOutcome, BlendQuality, CharacterizedBlendError,
    CharacterizedBlendOutcome, DrawFraction, ElementQualityReport, ElementQualitySpec,
    GradeAssessment, RefutasCard, SegClassId, SimTimeNs, TankBlendProfile, TankId,
};
use std::collections::BTreeMap;

mod execute;
mod identity;
mod search;

pub use execute::execute_blend_proposal;
pub use search::search_blend;

/// Explicit choices for a fraction of one complete opening source inventory.
/// A zero fraction is a real option; no stock is manufactured to meet a target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendSourceOptions {
    pub tank: TankId,
    pub fractions: Vec<DrawFraction>,
    /// Dimensionless preference multiplied by the actual withdrawn mass in fg.
    /// Use zero for required process stock and a positive weight for a scarce
    /// corrective component. This is neither a price nor an accounting amount.
    pub penalty_per_mass: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendSearchRequest {
    pub destination: TankId,
    pub at: SimTimeNs,
    pub sources: Vec<BlendSourceOptions>,
    /// Inclusive bounds on the complete final destination, including its heel.
    pub final_mass_range_fg: [u128; 2],
    /// Maximum candidate transactions, including rejected candidates. Mandatory
    /// and nonzero. A partial search returns its incumbent and states the gap.
    pub maximum_candidates: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct CharacterizedBlendRequirements<'a> {
    pub source_profiles: &'a BTreeMap<TankId, TankBlendProfile>,
    pub heel_profile: Option<&'a TankBlendProfile>,
    pub card: &'a RefutasCard,
    pub grade: &'a BlendGrade,
}

#[derive(Clone, Copy, Debug)]
pub struct BlendRequirements<'a> {
    pub elements: &'a ElementQualitySpec,
    pub characterized: Option<CharacterizedBlendRequirements<'a>>,
}

impl BlendRequirements<'_> {
    /// Binds the exact limits and, when present, every characterization, model,
    /// temperature and nonlinear grade. An execution must supply the same set.
    pub fn digest(&self) -> Digest32 {
        identity::requirements(*self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BlendCandidateRejectionKind {
    ElementQuality,
    Viscosity,
    EmptyProduct,
    DestinationCapacity,
    WithdrawalFloor,
    Segregation,
    FinalMass,
}

/// Expected physical infeasibility, distinct from malformed evidence,
/// arithmetic failures, allocator errors and model-domain failures.
#[derive(Clone, Debug, PartialEq)]
pub enum BlendCandidateRejection {
    ElementQuality(ElementQualityReport),
    Viscosity { quality: BlendQuality, assessment: GradeAssessment },
    EmptyProduct,
    DestinationCapacity { tank: TankId, actual_fg: u128, maximum_fg: u128 },
    WithdrawalFloor { tank: TankId, remaining_fg: u128, minimum_fg: u128 },
    Segregation { source: SegClassId, destination: SegClassId },
    FinalMass { actual_fg: u128, allowed_fg: [u128; 2] },
}

impl BlendCandidateRejection {
    pub fn kind(&self) -> BlendCandidateRejectionKind {
        match self {
            Self::ElementQuality(_) => BlendCandidateRejectionKind::ElementQuality,
            Self::Viscosity { .. } => BlendCandidateRejectionKind::Viscosity,
            Self::EmptyProduct => BlendCandidateRejectionKind::EmptyProduct,
            Self::DestinationCapacity { .. } => BlendCandidateRejectionKind::DestinationCapacity,
            Self::WithdrawalFloor { .. } => BlendCandidateRejectionKind::WithdrawalFloor,
            Self::Segregation { .. } => BlendCandidateRejectionKind::Segregation,
            Self::FinalMass { .. } => BlendCandidateRejectionKind::FinalMass,
        }
    }
}

#[derive(Debug)]
pub enum BlendSearchError {
    EmptySources,
    EmptySourceOptions(TankId),
    DuplicateSource(TankId),
    DuplicateFraction(TankId),
    DestinationIsSource(TankId),
    UnknownTank(TankId),
    InvalidMassRange,
    ZeroBudget,
    CardinalityOverflow,
    ScoreOverflow,
    Native(BlendError<ApportionmentError>),
    Characterized(CharacterizedBlendError<ApportionmentError>),
    StaleFarm { expected: Digest32, actual: Digest32 },
    ChangedRequirements { expected: Digest32, actual: Digest32 },
    RecheckRejected(BlendCandidateRejection),
    RecheckMismatch,
}

impl std::fmt::Display for BlendSearchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for BlendSearchError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendSearchCompleteness {
    /// Every point in the declared finite Cartesian grid was checked. This is
    /// not a bound on the continuous blend problem or a certified global solve.
    Exhaustive,
    /// Unvisited points remain; even an absent incumbent is not infeasibility.
    BudgetExhausted,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RejectedBlendCandidate {
    draws: Vec<BlendDraw>,
    reason: BlendCandidateRejection,
}

impl RejectedBlendCandidate {
    pub fn draws(&self) -> &[BlendDraw] { &self.draws }
    pub fn reason(&self) -> &BlendCandidateRejection { &self.reason }
}

/// Immutable, executable candidate checked against one opening farm and one
/// complete set of quality evidence. No mutable recipe or quality fields are
/// exposed, and execution repeats the native physical transaction.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendProposal {
    destination: TankId,
    at: SimTimeNs,
    draws: Vec<BlendDraw>,
    opening_farm: Digest32,
    requirements: Digest32,
    request: Digest32,
    projected_farm: Digest32,
    execution: Digest32,
    element_quality: ElementQualityReport,
    viscosity_quality: Option<BlendQuality>,
    penalty_mass_fg: u128,
    moved_mass_fg: u128,
    final_mass_fg: u128,
    digest: Digest32,
}

impl BlendProposal {
    pub fn destination(&self) -> &TankId { &self.destination }
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn draws(&self) -> &[BlendDraw] { &self.draws }
    pub fn opening_farm_digest(&self) -> Digest32 { self.opening_farm }
    pub fn requirements_digest(&self) -> Digest32 { self.requirements }
    pub fn request_digest(&self) -> Digest32 { self.request }
    pub fn projected_farm_digest(&self) -> Digest32 { self.projected_farm }
    pub fn execution_digest(&self) -> Digest32 { self.execution }
    pub fn element_quality(&self) -> &ElementQualityReport { &self.element_quality }
    pub fn viscosity_quality(&self) -> Option<&BlendQuality> { self.viscosity_quality.as_ref() }
    pub fn penalty_mass_fg(&self) -> u128 { self.penalty_mass_fg }
    pub fn moved_mass_fg(&self) -> u128 { self.moved_mass_fg }
    pub fn final_mass_fg(&self) -> u128 { self.final_mass_fg }
    pub fn digest(&self) -> Digest32 { self.digest }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlendSearchReport {
    completeness: BlendSearchCompleteness,
    total_candidates: u128,
    examined: u64,
    feasible: u64,
    rejected: BTreeMap<BlendCandidateRejectionKind, u64>,
    first_rejection: Option<RejectedBlendCandidate>,
    best: Option<BlendProposal>,
    opening_farm: Digest32,
    requirements: Digest32,
    request: Digest32,
    digest: Digest32,
}

impl BlendSearchReport {
    pub fn completeness(&self) -> BlendSearchCompleteness { self.completeness }
    pub fn total_candidates(&self) -> u128 { self.total_candidates }
    pub fn examined(&self) -> u64 { self.examined }
    pub fn feasible(&self) -> u64 { self.feasible }
    pub fn rejected(&self) -> &BTreeMap<BlendCandidateRejectionKind, u64> { &self.rejected }
    pub fn first_rejection(&self) -> Option<&RejectedBlendCandidate> { self.first_rejection.as_ref() }
    pub fn best(&self) -> Option<&BlendProposal> { self.best.as_ref() }
    pub fn opening_farm_digest(&self) -> Digest32 { self.opening_farm }
    pub fn requirements_digest(&self) -> Digest32 { self.requirements }
    pub fn request_digest(&self) -> Digest32 { self.request }
    pub fn digest(&self) -> Digest32 { self.digest }
}

/// The complete native transaction witness. Characterized execution also
/// returns the destination and remaining-source profiles for the next action.
#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Debug)]
pub enum BlendExecution {
    Elements(BlendOutcome<ApportionmentReceipt>),
    Characterized(CharacterizedBlendOutcome<ApportionmentReceipt>),
}

impl BlendExecution {
    pub fn physical(&self) -> &BlendOutcome<ApportionmentReceipt> {
        match self {
            Self::Elements(outcome) => outcome,
            Self::Characterized(outcome) => &outcome.physical,
        }
    }
    pub fn viscosity_quality(&self) -> Option<&BlendQuality> {
        match self {
            Self::Elements(_) => None,
            Self::Characterized(outcome) => Some(&outcome.quality),
        }
    }
    pub fn digest(&self) -> Digest32 {
        match self {
            Self::Elements(outcome) => outcome.receipt.digest(),
            Self::Characterized(outcome) => outcome.digest(),
        }
    }
}

#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
enum CandidateVerdict {
    Accepted(BlendExecution),
    Rejected(BlendCandidateRejection),
}

fn encode_draws(bytes: &mut Encoder, draws: &[BlendDraw]) {
    bytes.field(&(draws.len() as u64).to_le_bytes());
    for draw in draws {
        bytes.field(draw.source.as_str().as_bytes());
        bytes.field(&draw.fraction.withdraw_weight().to_le_bytes());
        bytes.field(&draw.fraction.retained_weight().to_le_bytes());
    }
}
