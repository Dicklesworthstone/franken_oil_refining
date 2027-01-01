use forl_flowsheet::network::{
    AtomicWeights, ComponentLayout, Digest32, EnergyReferenceMismatch, EnthalpyReferenceId,
    ProcessStream, SimTimeNs, TotalEnthalpy, WorkMeter,
};
use forl_flowsheet::settlement::{
    ApportionmentError, ApportionmentReceipt, MaterialBoundaryError, MaterialClosure,
    PlantEnergyBudget,
};
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetSequence, FlowsheetState, Port, RunError,
    SequenceError,
};
use forl_tankage::{
    DrawFraction, MovementError, MovementReceipt, OriginSplitError, SegClassId, SplitError,
    TankError, TankFarm, TankId, Withdrawal,
};
use std::collections::BTreeMap;

pub mod boundary;
mod execute;
mod envelope_transition;
mod identity;
mod period;
mod recipe;
mod release;
mod tank_availability;
mod transition;
pub use recipe::{BlendSettlementError, BlendSettlementReceipt, BlendSettlementResult};
pub use envelope_transition::{
    OperatingEnvelopeTransition, OperatingEnvelopeTransitionError,
    OperatingEnvelopeTransitionReceipt,
};
pub use period::{
    PeriodAccountingError, PeriodContext, PeriodEnergyScope, PhysicalAccountingStart,
    PhysicalCloseOperation, PhysicalPeriodMass, PhysicalPeriodMaterial, PhysicalPeriodReceipt,
};
pub use release::{ModeledReleaseError, ModeledReleaseOperation, ModeledReleaseReceipt};
pub use tank_availability::{
    OperatingTankAvailabilityError, OperatingTankAvailabilityReceipt,
    OperatingTankAvailabilityTransition,
};
pub use transition::{OperatingTransition, OperatingTransitionError, OperatingTransitionReceipt};

/// One exact draw from opening tank stock into a declared flowsheet feed.
/// A source tank can appear only once per interval; use a process splitter for
/// several destinations. Fractions apply to complete material, including carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TankCharge {
    pub feed: Port,
    pub tank: TankId,
    pub fraction: DrawFraction,
    /// If supplied, native tankage must consume valid coverage for this spec.
    pub required_spec: Option<Digest32>,
}

/// A physical destination for one complete process product. Tank rundowns are
/// plain process material: no missing crude/slop origin map is manufactured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProductDestination {
    Tank {
        tank: TankId,
        segregation: SegClassId,
    },
    Export,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductRoute {
    pub product: Port,
    pub destination: ProductDestination,
}

/// Quantities already integrated for the complete half-open interval.
/// External feeds plus charges must cover every graph feed exactly once;
/// product routes must cover every graph product exactly once.
#[derive(Clone, Debug)]
pub struct IntervalOperation {
    pub start: SimTimeNs,
    pub end: SimTimeNs,
    /// Identity of the pure caller-supplied actual-charge caloric evaluator.
    /// The runner records its evaluated total energy as well as this identity.
    pub enthalpy_model: Digest32,
    pub charges: Vec<TankCharge>,
    pub external_feeds: BTreeMap<Port, ProcessStream>,
    pub product_routes: Vec<ProductRoute>,
}

pub struct SettlementContext<'a> {
    pub graph: &'a FlowsheetGraph,
    pub layout: &'a ComponentLayout,
    pub weights: &'a AtomicWeights,
    pub max_passes: u32,
    /// Failed evaluations still spend work. A work meter is not physical state.
    pub meter: &'a mut dyn WorkMeter,
    pub energy_budget: PlantEnergyBudget,
}

/// The exact drawn material, any originating crude/slop attribution, native
/// integer allocation proofs and evaluated inlet enthalpy remain available.
#[derive(Debug)]
pub struct ChargeReceipt {
    pub feed: Port,
    pub tank: TankId,
    pub withdrawal: Withdrawal<ApportionmentReceipt>,
    pub enthalpy: TotalEnthalpy,
}

/// All products received by this tank form one native n-ary receive call.
#[derive(Debug)]
pub struct RundownReceipt {
    pub tank: TankId,
    pub products: Vec<Port>,
    pub movement: MovementReceipt,
}

/// Only returned after every draw, process audit, rundown and independent whole
/// material-boundary audit has passed. Process products in the execution report
/// are evidence; products routed to tanks are already included in stored stock.
#[derive(Debug)]
pub struct SettlementResult {
    pub flowsheet: FlowsheetResult,
    pub exports: BTreeMap<Port, ProcessStream>,
    pub charges: Vec<ChargeReceipt>,
    pub rundowns: Vec<RundownReceipt>,
    pub boundary: MaterialClosure,
    pub receipt: SettlementReceipt,
}

/// A development receipt, not a signed custody or durable event-log record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettlementReceipt {
    start: SimTimeNs,
    end: SimTimeNs,
    sequence: u64,
    previous: Digest32,
    before_state: Digest32,
    after_state: Digest32,
    operation: Digest32,
    flowsheet: Digest32,
    boundary: Digest32,
    enthalpy_model: Digest32,
    digest: Digest32,
}

impl SettlementReceipt {
    pub fn start(&self) -> SimTimeNs {
        self.start
    }
    pub fn end(&self) -> SimTimeNs {
        self.end
    }
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
    pub fn previous(&self) -> Digest32 {
        self.previous
    }
    pub fn before_state(&self) -> Digest32 {
        self.before_state
    }
    pub fn after_state(&self) -> Digest32 {
        self.after_state
    }
    pub fn operation(&self) -> Digest32 {
        self.operation
    }
    pub fn flowsheet(&self) -> Digest32 {
        self.flowsheet
    }
    pub fn boundary(&self) -> Digest32 {
        self.boundary
    }
    pub fn enthalpy_model(&self) -> Digest32 {
        self.enthalpy_model
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateError {
    ContextLayoutMismatch,
    ContextWeightsMismatch,
    FutureTank {
        tank: TankId,
        changed_at: SimTimeNs,
        now: SimTimeNs,
    },
}

impl StateError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::ContextLayoutMismatch | Self::ContextWeightsMismatch => Some(902),
            Self::FutureTank { .. } => None,
        }
    }
}

/// Owns tank stocks and an admitted flowsheet sequence. Mutable access is
/// deliberately absent: only a fully accepted settlement advances either.
/// The process sequence supplies time, numerical state, lifetime totals and
/// pinned graph/layout/atomic weights and explicitly admitted kernel transitions.
#[derive(Clone, Debug)]
pub struct OperationalState<'a> {
    farm: TankFarm<'a>,
    process: FlowsheetSequence,
    /// Composite checkpoint identity, excluding this settlement-chain head.
    digest: Digest32,
    head: Digest32,
    /// Optional physical-period projection, attached at an explicit checkpoint.
    period_accounting: Option<period::PhysicalPeriodAccounting>,
}

impl<'a> OperationalState<'a> {
    pub fn new(
        farm: TankFarm<'a>,
        process: FlowsheetSequence,
    ) -> Result<Self, StateError> {
        if farm.layout_digest() != process.layout_digest() {
            return Err(StateError::ContextLayoutMismatch);
        }
        if farm.weights_digest() != process.weights_digest() {
            return Err(StateError::ContextWeightsMismatch);
        }
        for (id, tank) in farm.tanks() {
            if let Some(changed_at) = tank.last_changed_at()
                && changed_at > process.end()
            {
                return Err(StateError::FutureTank {
                    tank: id.clone(),
                    changed_at,
                    now: process.end(),
                });
            }
        }
        let digest = identity::state(&farm, &process);
        let head = Digest32::of(
            "forl.world.settlement-genesis.provisional.v1",
            digest.as_bytes(),
        );
        Ok(Self { farm, process, digest, head, period_accounting: None })
    }

    pub fn now(&self) -> SimTimeNs {
        self.process.end()
    }
    pub fn reference(&self) -> EnthalpyReferenceId {
        self.process.reference()
    }
    pub fn farm(&self) -> &TankFarm<'a> {
        &self.farm
    }
    pub fn process(&self) -> &FlowsheetState {
        self.process.state()
    }
    pub fn process_sequence(&self) -> &FlowsheetSequence {
        &self.process
    }
    /// Includes intervals already admitted in a supplied process checkpoint.
    pub fn settled_intervals(&self) -> u64 {
        self.process.steps()
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn head(&self) -> Digest32 {
        self.head
    }
    /// What a checkpoint binds of this state. A new field does not compile until it is named here (RC-28).
    pub(crate) fn bound(&self) -> [Digest32; 2] {
        // The digest stands for the farm and the process. The accounts follow from the accepted history, which the head binds.
        let Self { farm: _, process: _, digest, head, period_accounting: _ } = self;
        [*digest, *head]
    }
}

#[derive(Debug)]
pub enum SettlementError<E> {
    StartMismatch {
        expected: SimTimeNs,
        actual: SimTimeNs,
    },
    InvalidInterval {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    ContextLayoutMismatch,
    ContextWeightsMismatch,
    Reference(EnergyReferenceMismatch),
    DuplicateFeed(Port),
    UnexpectedFeed(Port),
    MissingFeed(Port),
    DuplicateSourceTank(TankId),
    DuplicateProduct(Port),
    UnexpectedProduct(Port),
    MissingProduct(Port),
    UnknownTank(TankId),
    ChargeEnthalpy {
        feed: Port,
        source: E,
    },
    Movement {
        feed: Port,
        source: MovementError<ApportionmentError>,
    },
    Tank {
        tank: TankId,
        source: TankError,
    },
    Flowsheet(RunError<E>),
    Sequence(SequenceError),
    Boundary(MaterialBoundaryError),
    Accounting(PeriodAccountingError),
    State(StateError),
    ArithmeticOverflow,
}

impl<E> SettlementError<E> {
    /// Preserve the caller's native caloric/kernel error without coercion.
    pub fn refusal_code_with(&self, kernel_code: impl Fn(&E) -> Option<u16>) -> Option<u16> {
        match self {
            Self::ChargeEnthalpy { source, .. } => kernel_code(source),
            Self::Flowsheet(source) => source.refusal_code_with(kernel_code),
            _ => self.refusal_code(),
        }
    }

    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Reference(_) => Some(924),
            Self::ContextLayoutMismatch
            | Self::ContextWeightsMismatch
            | Self::DuplicateFeed(_)
            | Self::UnexpectedFeed(_)
            | Self::MissingFeed(_)
            | Self::DuplicateSourceTank(_)
            | Self::DuplicateProduct(_)
            | Self::UnexpectedProduct(_)
            | Self::MissingProduct(_)
            | Self::UnknownTank(_) => Some(902),
            Self::Movement { source, .. } => movement_code(source),
            Self::Tank { source, .. } => source.refusal_code(),
            Self::Flowsheet(source) => source.refusal_code(),
            Self::Sequence(source) => source.refusal_code(),
            Self::Boundary(source) => source.refusal_code(),
            Self::Accounting(source) => source.refusal_code(),
            Self::State(source) => source.refusal_code(),
            Self::ArithmeticOverflow => Some(102),
            Self::StartMismatch { .. }
            | Self::InvalidInterval { .. }
            | Self::ChargeEnthalpy { .. } => None,
        }
    }
}

fn split_code(source: &SplitError<ApportionmentError>) -> Option<u16> {
    match source {
        SplitError::Apportionment(_) | SplitError::InvalidAllocation | SplitError::Overflow => {
            Some(102)
        }
        // Whole units that cannot be shared out break no law: nothing was moved.
        SplitError::InvalidRecipients | SplitError::NoChildren(..) => None,
    }
}

fn movement_code(source: &MovementError<ApportionmentError>) -> Option<u16> {
    match source {
        MovementError::Tank(error) => error.refusal_code(),
        MovementError::Split(error) => split_code(error),
        MovementError::OriginSplit(error) => match error {
            OriginSplitError::Material(error) => split_code(error),
            OriginSplitError::Origin(error) => error.refusal_code(),
            OriginSplitError::WeightDomain
            | OriginSplitError::Apportionment(_)
            | OriginSplitError::InvalidAllocation => Some(102),
        },
    }
}

impl std::fmt::Display for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for StateError {}

impl<E: std::fmt::Debug> std::fmt::Display for SettlementError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl<E: std::fmt::Debug> std::error::Error for SettlementError<E> {}
