//! Physical arrivals, tank movements and lifts at an accepted interval boundary.
//!
//! All draws use opening stock; all incoming stocks are merged once per receiving
//! tank after the draws. Nothing here creates release coverage or custody title.

use forl_flowsheet::network::{AtomicWeights, ComponentLayout, Digest32, SimTimeNs};
use forl_flowsheet::settlement::{
    ApportionmentError, ApportionmentReceipt, MaterialBoundaryError, MaterialClosure,
};
use forl_flowsheet::FlowsheetGraph;
use forl_tankage::{
    DrawFraction, MovementError, MovementReceipt, ReferenceKind, SegClassId, TankContents,
    TankError, TankId, Withdrawal,
};
use std::collections::BTreeMap;

mod execute;
mod identity;
mod screened;
pub use screened::{ScreenedBoundaryError, ScreenedBoundaryResult};

/// One actual external arrival. The supplied logical ID must be stable across
/// retries and distinct from every arrival/draw ID in the same transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TankArrival {
    pub id: ReferenceKind,
    pub tank: TankId,
    pub segregation: SegClassId,
    pub contents: TankContents,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundaryDestination {
    /// Segregation is taken from the actual source tank, never overridden.
    Tank(TankId),
    /// An actual physical outflow, not a custody/title or accounting assertion.
    Export,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryDraw {
    pub id: ReferenceKind,
    pub source: TankId,
    pub fraction: DrawFraction,
    /// Required for every export from a Product-service tank. When supplied
    /// for any draw, native release coverage is checked and consumed exactly.
    pub required_spec: Option<Digest32>,
    pub destination: BoundaryDestination,
}

/// A batch at the accepted process cursor. The expected settlement-chain head
/// prevents stale retries from receiving or withdrawing material a second time.
/// A newly intended operation must bind the new head explicitly. This is not
/// a durable/global idempotency or custody log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryOperation {
    pub at: SimTimeNs,
    pub expected_head: Digest32,
    pub receipts: Vec<TankArrival>,
    pub draws: Vec<BoundaryDraw>,
}

pub struct BoundaryContext<'a> {
    pub graph: &'a FlowsheetGraph,
    pub layout: &'a ComponentLayout,
    pub weights: &'a AtomicWeights,
}

#[derive(Debug)]
pub struct BoundaryDrawReceipt {
    pub id: ReferenceKind,
    pub source: TankId,
    pub destination: BoundaryDestination,
    pub withdrawal: Withdrawal<ApportionmentReceipt>,
}

/// External arrivals and internal transfers into one tank share a single
/// native n-ary receive, generation increment and origin-retention pass.
#[derive(Debug)]
pub struct BoundaryFillReceipt {
    pub tank: TankId,
    pub inputs: Vec<ReferenceKind>,
    pub movement: MovementReceipt,
}

#[derive(Debug)]
pub struct BoundaryResult {
    pub draws: Vec<BoundaryDrawReceipt>,
    pub receipts: Vec<BoundaryFillReceipt>,
    pub exports: BTreeMap<ReferenceKind, TankContents>,
    pub boundary: MaterialClosure,
    pub receipt: BoundaryReceipt,
}

/// Provisional physical receipt. Process time, holdups, cumulative totals and
/// process history do not advance during a boundary logistics transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryReceipt {
    at: SimTimeNs,
    previous: Digest32,
    before_state: Digest32,
    after_state: Digest32,
    operation: Digest32,
    boundary: Digest32,
    crude_screens: Option<BTreeMap<TankId, Digest32>>,
    digest: Digest32,
}

impl BoundaryReceipt {
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn previous(&self) -> Digest32 { self.previous }
    pub fn before_state(&self) -> Digest32 { self.before_state }
    pub fn after_state(&self) -> Digest32 { self.after_state }
    pub fn operation(&self) -> Digest32 { self.operation }
    pub fn boundary(&self) -> Digest32 { self.boundary }
    /// Movement-bound model evidence by receiving tank. A screened transaction
    /// with no positive crude/slop fills has an empty map.
    pub fn crude_screens(&self) -> Option<&BTreeMap<TankId, Digest32>> { self.crude_screens.as_ref() }
    pub fn digest(&self) -> Digest32 { self.digest }
}

#[derive(Debug)]
pub enum BoundaryError {
    TimeMismatch { expected: SimTimeNs, actual: SimTimeNs },
    StaleHead { expected: Digest32, actual: Digest32 },
    ContextGraphMismatch,
    ContextLayoutMismatch,
    ContextWeightsMismatch,
    EmptyOperation,
    DuplicateMovement(ReferenceKind),
    DuplicateSourceTank(TankId),
    UnknownTank(TankId),
    ProductReleaseRequired(TankId),
    Movement { id: ReferenceKind, source: MovementError<ApportionmentError> },
    Tank { tank: TankId, source: TankError },
    Boundary(MaterialBoundaryError),
    Accounting(super::PeriodAccountingError),
}

impl BoundaryError {
    /// Preserve the underlying physical owner's established refusal code.
    /// Chronology, stale-request and release-policy errors remain typed here;
    /// this slice does not invent authority/custody refusal ownership.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::ContextGraphMismatch | Self::ContextLayoutMismatch
            | Self::ContextWeightsMismatch | Self::EmptyOperation
            | Self::DuplicateMovement(_) | Self::DuplicateSourceTank(_)
            | Self::UnknownTank(_) => Some(902),
            Self::Movement { source, .. } => super::movement_code(source),
            Self::Tank { source, .. } => source.refusal_code(),
            Self::Boundary(source) => source.refusal_code(),
            Self::Accounting(source) => source.refusal_code(),
            Self::TimeMismatch { .. } | Self::StaleHead { .. }
            | Self::ProductReleaseRequired(_) => None,
        }
    }
}

impl std::fmt::Display for BoundaryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for BoundaryError {}
