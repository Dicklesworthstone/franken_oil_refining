//! Bounded shipper-side FIFO material positions (physical slice of BD-123.3).
//!
//! Lots remain physically ordered. Eligibility is an explicit exogenous time;
//! this module supplies no hydraulics, density, volume conversion, carrier
//! operation, custody ticket or release authority. Interface cards split exact
//! material accounts by declared weights, not by an invented BBL60 law.
//!
//! Every mutation stages a clone. Operation identities are retained for the
//! lifetime of the position, including discharged lot identities. A duplicate
//! operation returns its immutable receipt and no newly deliverable material.
//! Receipt hashes describe trusted physical state; do not put them into actor
//! observations without the normal observation/access boundary.

mod material;
mod receive;
mod state;
mod withdraw;

use crate::{
    AtomicWeights, ComponentIx, ComponentLayout, Digest32, DrawFraction, ExactApportioner,
    InventoryError, OriginBudget, OriginError, OriginInflow, OriginPolicy, OriginSplitError,
    OriginVec, RecipientWeight, ReferenceKind, SegClassId, SegregationRegistry, SimTimeNs,
    SplitError, StreamInventory, TankContents, TankError, TauRet,
};
pub use forl_types::GradeToken;
use forl_types::{Encoder, Fields, History, HistoryEntry, SharedMap};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Versioned grade identity and its supplied physical admission class. Grade
/// metadata is never used to manufacture a composition or quality certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinefillGrade {
    pub grade: GradeToken,
    pub segregation: SegClassId,
}

/// Explicit old-tail/new-head material-account cuts at one ordered boundary.
/// Both weights may declare zero transfer. Missing cards are not zero-mix
/// defaults, including for consecutive lots carrying the same grade token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialInterfaceCard {
    pub id: ReferenceKind,
    pub from: GradeToken,
    pub to: GradeToken,
    pub tail_fraction: DrawFraction,
    pub head_fraction: DrawFraction,
    pub transmix_grade: GradeToken,
}

/// Immutable configuration. ReferenceKind identifiers are provisional native
/// references, not replacements for the plan's eventual carrier/cycle/lot IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinefillSpec {
    pub line: ReferenceKind,
    pub shipper: ReferenceKind,
    pub capacity_fg: u128,
    pub max_lots: usize,
    pub max_operations: usize,
    pub max_lot_ids: usize,
    pub track_origins: bool,
    pub origin_policy: OriginPolicy,
    pub line_class: SegClassId,
    pub grades: Vec<LinefillGrade>,
    pub interfaces: Vec<MaterialInterfaceCard>,
}

/// An externally supplied physical batch. Enqueue time is the operation's time;
/// eligibility cannot precede enqueue. Different batches never merge merely
/// because they share a grade or cycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinefillBatch {
    pub id: ReferenceKind,
    pub cycle: ReferenceKind,
    pub grade: GradeToken,
    pub contents: TankContents,
    pub eligible_at: SimTimeNs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum LotSource {
    Batch {
        cycle: ReferenceKind,
    },
    Interface {
        left: ReferenceKind,
        right: ReferenceKind,
        card: ReferenceKind,
    },
}

/// Admitted, immutable-view lot. Partial discharge keeps its original identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinefillLot {
    id: ReferenceKind,
    grade: GradeToken,
    segregation: SegClassId,
    contents: TankContents,
    eligible_at: SimTimeNs,
    source: LotSource,
}

impl LinefillLot {
    pub fn id(&self) -> &ReferenceKind {
        &self.id
    }
    pub fn grade(&self) -> &GradeToken {
        &self.grade
    }
    pub fn segregation(&self) -> &SegClassId {
        &self.segregation
    }
    pub fn contents(&self) -> &TankContents {
        &self.contents
    }
    pub fn eligible_at(&self) -> SimTimeNs {
        self.eligible_at
    }
    pub fn is_transmix(&self) -> bool {
        matches!(self.source, LotSource::Interface { .. })
    }
    pub fn cycle(&self) -> Option<&ReferenceKind> {
        match &self.source {
            LotSource::Batch { cycle } => Some(cycle),
            _ => None,
        }
    }
    pub fn digest(&self) -> Digest32 {
        state::lot_digest(self)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinefillParcel {
    pub lot: ReferenceKind,
    pub grade: GradeToken,
    pub segregation: SegClassId,
    pub contents: TankContents,
    pub transmix: bool,
}

impl LinefillParcel {
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        let Self {
            lot,
            grade,
            segregation,
            contents,
            transmix,
        } = self;
        out.field(lot.as_str().as_bytes());
        out.field(grade.as_str().as_bytes());
        out.field(segregation.as_str().as_bytes());
        out.field(contents.digest().as_bytes());
        out.field(&[u8::from(*transmix)]);
        Digest32::of("forl.linefill.parcel.provisional.v1", &out.into_bytes())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinefillOperationKind {
    Receive,
    Discharge,
}

/// An immutable physical receipt. before/after_position bind the ordered
/// physical stocks and time; before/after_state additionally bind replay
/// history. The after-state is computable without hashing itself: state history
/// records request and result digests, while the receipt chain is separate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinefillReceipt {
    operation: ReferenceKind,
    kind: LinefillOperationKind,
    at: SimTimeNs,
    request: Digest32,
    before_state: Digest32,
    after_state: Digest32,
    before_position: Digest32,
    after_position: Digest32,
    previous: Digest32,
    moved_contents: Digest32,
    moved_mass_fg: u128,
    interface: Option<Digest32>,
    material_proofs: Vec<Digest32>,
    origin_proofs: Vec<Digest32>,
    digest: Digest32,
}

impl LinefillReceipt {
    pub fn operation(&self) -> &ReferenceKind {
        &self.operation
    }
    pub fn kind(&self) -> LinefillOperationKind {
        self.kind
    }
    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn request_digest(&self) -> Digest32 {
        self.request
    }
    pub fn before_state(&self) -> Digest32 {
        self.before_state
    }
    pub fn after_state(&self) -> Digest32 {
        self.after_state
    }
    pub fn before_position(&self) -> Digest32 {
        self.before_position
    }
    pub fn after_position(&self) -> Digest32 {
        self.after_position
    }
    pub fn previous(&self) -> Digest32 {
        self.previous
    }
    pub fn moved_contents_digest(&self) -> Digest32 {
        self.moved_contents
    }
    pub fn moved_mass_fg(&self) -> u128 {
        self.moved_mass_fg
    }
    pub fn interface_digest(&self) -> Option<Digest32> {
        self.interface
    }
    pub fn material_proofs(&self) -> &[Digest32] {
        &self.material_proofs
    }
    pub fn origin_proofs(&self) -> &[Digest32] {
        &self.origin_proofs
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Debug)]
pub struct LinefillReceive<R> {
    pub receipt: LinefillReceipt,
    pub material_receipts: Vec<R>,
    pub origin_receipts: Vec<R>,
    pub replayed: bool,
}

#[derive(Debug)]
pub struct LinefillDischarge<R> {
    /// None only on idempotent replay: an old receipt cannot recreate material.
    pub parcel: Option<LinefillParcel>,
    pub receipt: LinefillReceipt,
    pub material_receipts: Vec<R>,
    pub origin_receipts: Vec<R>,
    pub replayed: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LinefillError {
    InvalidConfiguration,
    UnknownGrade(GradeToken),
    DuplicateGrade(GradeToken),
    DuplicateInterface,
    MissingInterface,
    InterfaceIdRequired,
    UnexpectedInterfaceId,
    LotIdUsed(ReferenceKind),
    OperationConflict(ReferenceKind),
    CapacityExceeded { actual_fg: u128, maximum_fg: u128 },
    LotCapacity,
    OperationCapacity,
    IdentityCapacity,
    EmptyLot,
    EmptyPosition,
    WrongFront,
    NotEligible,
    EligibilityBeforeEnqueue,
    TimeWentBackwards,
    InvalidFraction,
    ZeroDischarge,
    OriginsRequired,
    OriginsForbidden,
    Conservation,
    Overflow,
    Tank(TankError),
    Inventory(InventoryError),
    Origin(OriginError),
}

impl LinefillError {
    /// Only already-owned underlying failures carry registered numeric codes.
    /// Provisional linefill conditions do not invent new refusal subcases.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Tank(error) => error.refusal_code(),
            Self::Origin(error) => error.refusal_code(),
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            _ => None,
        }
    }
}

impl std::fmt::Display for LinefillError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for LinefillError {}

#[derive(Debug, PartialEq, Eq)]
pub enum LinefillMovementError<E> {
    Linefill(LinefillError),
    Split(SplitError<E>),
    OriginSplit(OriginSplitError<E>),
}

impl<E> From<LinefillError> for LinefillMovementError<E> {
    fn from(error: LinefillError) -> Self {
        Self::Linefill(error)
    }
}
impl<E> LinefillMovementError<E> {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Linefill(error) => error.refusal_code(),
            Self::OriginSplit(error) => error.refusal_code(),
            Self::Split(SplitError::Overflow) => Some(102),
            _ => None,
        }
    }
}
impl<E: std::fmt::Debug> std::fmt::Display for LinefillMovementError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl<E: std::fmt::Debug> std::error::Error for LinefillMovementError<E> {}

struct Applied {
    request: Digest32,
    result: Digest32,
}

impl HistoryEntry for Applied {
    fn write(&self, out: &mut impl Fields) {
        let Self { request, result } = self;
        out.field(request.as_bytes());
        out.field(result.as_bytes());
    }
}

/// Trusted exact-material carrier position. Clones share immutable component
/// definitions only; all mutable stock, history and identity maps are owned.
#[derive(Clone)]
pub struct LinefillPosition<'a> {
    layout: &'a ComponentLayout,
    weights: &'a AtomicWeights,
    segregation: SegregationRegistry,
    spec: LinefillSpec,
    grades: BTreeMap<GradeToken, SegClassId>,
    interfaces: BTreeMap<(GradeToken, GradeToken), MaterialInterfaceCard>,
    tau: TauRet,
    origin_budget: OriginBudget,
    configuration: Digest32,
    now: SimTimeNs,
    lots: VecDeque<LinefillLot>,
    mass_fg: u128,
    used_lots: History<ReferenceKind>,
    applied: History<ReferenceKind, Applied>,
    /// Of every applied operation. The digest of the state is part of a receipt, so a receipt cannot be part of the state.
    receipts: SharedMap<ReferenceKind, LinefillReceipt>,
    head: Digest32,
}
