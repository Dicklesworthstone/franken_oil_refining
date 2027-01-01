//! The gym types inventory (§35.3, §35.5, §35.7, §10.4; §60.3 "gym types"; BD-140). Each type is defined only here;
//! every other crate imports it. Field lists follow the plan sketches; the behaviour owners named in each doc comment
//! implement the semantics.
//!
//! A field type whose home is above K1, or that the plan names without a field list, enters as a digest-backed
//! reference, a validated token or an opaque versioned payload (`canon`), so the crate keeps its
//! `types, qty, claim` dependencies.

use crate::canon::{Canon, Opaque, digest_ref, nested, opaque, record, token, variant};
use crate::policy::{Band, StandingOrderOp};
use forl_claim::ClaimId;
/// A fixed slot asks for a forecast, and those are `forl-claim`'s (§10.2).
pub use forl_claim::{ActionCondition, ForecastRegistrationId};
use forl_qty::Rational;
use forl_types::{
    AccessClass, C1Float, ClockDecl, ClockName, Digest32, Encoder, PassportId, SeatId, SeatScope,
    SimDurationNs, SimTimeNs, TagId, UnitId,
};

token!(
    /// A decision-class id (`DC-…`, §44.6); the typed row is forl-registry's.
    DecisionClassId,
    AgentRowId,
    CastId,
    /// A human operator (OPEN-GYM-08; never a gate).
    OperatorId,
    CardId,
    VerbId,
    AltRef,
    /// A §10.4 fixed slot id.
    FixedSlotId,
    ObsRef,
    AgentPrincipal,
    SimPrincipalId,
    EffectId,
    ProductId,
    SeriesId,
    PartyId,
    HandoffId,
    StandingOrderId,
    ObligationId,
    TaskId,
    SlotFamilyId,
    ObservableId,
    /// A channel of the seat's observation schema; guards and declared ranges are keyed by it.
    ChannelRef,
    ActuatorRef,
    /// Why a slot or a wake was abstained. The plan gives no variant list; infrastructure failures carry their own
    /// reason (§10.4), so the reason is a registered token.
    AbstainReason,
);

digest_ref!(
    VerbSetRef,
    /// The seat's observation schema (declared channel ranges and ages live in it).
    ObsSchemaRef,
    ScopeRef,
    ScoringRuleRef,
    ResolutionRuleRef,
    BaselineForecastRef,
    /// Of a [`forl_claim::ScoringContract`] (§10.5).
    ScoringContractRef,
    /// The entry that last confirmed what a passport says (§42.4).
    KnowledgeRef,
    /// A model that takes a passport's value: a planner's program, a scheduler, a blend (§42.4).
    ModelRef,
);

opaque!(
    /// §42's info purchase (BD-339 verbs own the content).
    InfoPurchase,
    /// A revision of the seat's own Actor-safe planner model (forl-plannermodel, BD-147).
    PlannerModelDelta,
    TypedArgs,
    /// A card's flip condition (§35.3 `Predicate`; no field list in the plan).
    Predicate,
    /// A handoff's body (§35.7; no field list in the plan).
    HandoffBody,
);

/// §35.3. The Class-9 order of roles is `registries/priority.toml`, never this declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    CrudeTrader,
    Planner,
    Scheduler,
    UnitEngineer,
    Reliability,
    Hse,
    ProductMarketer,
    Logistics,
    Controller,
    CapitalAllocator,
}

/// §42.4 and §60.3 call the seat role `SeatRole`; §35.3 defines it as `Role`. One type, two names.
pub type SeatRole = Role;

impl Role {
    pub const ALL: [Role; 10] = [
        Role::CrudeTrader,
        Role::Planner,
        Role::Scheduler,
        Role::UnitEngineer,
        Role::Reliability,
        Role::Hse,
        Role::ProductMarketer,
        Role::Logistics,
        Role::Controller,
        Role::CapitalAllocator,
    ];
}

/// What one more unit of a limit would be worth (§42.4; E084). A degenerate program has many such prices. It names the
/// lowest and the highest, and never one that stands for all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualRange {
    lo: C1Float,
    hi: C1Float,
    degenerate: bool,
}

impl DualRange {
    /// `None` if an end is no finite number, if they stand the wrong way round, or if a degenerate range is a point.
    pub fn new(lo: f64, hi: f64, degenerate: bool) -> Option<Self> {
        let range = lo.is_finite() && hi.is_finite() && lo <= hi;
        (range && !(degenerate && lo == hi)).then(|| Self {
            lo: C1Float::new(lo),
            hi: C1Float::new(hi),
            degenerate,
        })
    }

    pub fn lo(self) -> f64 {
        self.lo.value()
    }

    pub fn hi(self) -> f64 {
        self.hi.value()
    }

    pub fn degenerate(self) -> bool {
        self.degenerate
    }
}

impl Canon for DualRange {
    fn canon(&self, e: &mut Encoder) {
        nested(e, |inner| {
            inner.field(b"DualRange");
            inner.field(b"lo");
            self.lo.canon(inner);
            inner.field(b"hi");
            self.hi.canon(inner);
            inner.field(b"degenerate");
            self.degenerate.canon(inner);
        });
    }
}

impl Canon for Role {
    fn canon(&self, e: &mut Encoder) {
        variant(e, &format!("{self:?}"), |_| {});
    }
}

/// §35.3: who occupies a seat. `Human` is OPEN-GYM-08 and never a gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Occupant {
    Agent(AgentRowId),
    Reference(CastId),
    Human(OperatorId),
}

impl Canon for Occupant {
    fn canon(&self, e: &mut Encoder) {
        match self {
            Occupant::Agent(id) => variant(e, "Agent", |i| id.canon(i)),
            Occupant::Reference(id) => variant(e, "Reference", |i| id.canon(i)),
            Occupant::Human(id) => variant(e, "Human", |i| id.canon(i)),
        }
    }
}

/// An autonomy level A0–A4 (§44.4) as its index. The typed level is forl-registry's and forl-warrant's; this crate
/// has no edge to either (P1 S3 G08-I8), and BD-159.2 maps `AuthorityClass` into warrant-local inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AutonomyRank(u8);

impl AutonomyRank {
    pub fn new(level: u8) -> Option<Self> {
        (level <= 4).then_some(Self(level))
    }

    pub const fn get(self) -> u8 {
        self.0
    }
}

impl Canon for AutonomyRank {
    fn canon(&self, e: &mut Encoder) {
        self.0.canon(e);
    }
}

record! {
    /// §35.3: every move carries one; the approver is a separate simulated principal (DR-I-N7). Gym authority never
    /// converts to a real proof (INV-WAR-3, 309).
    pub struct AuthorityClass {
        pub class: DecisionClassId,
        pub level: AutonomyRank,
        pub actor: AgentPrincipal,
        pub approver: SimPrincipalId,
        pub scope: ScopeRef,
        pub effect: EffectId,
    }
}

impl Canon for ForecastRegistrationId {
    fn canon(&self, e: &mut Encoder) {
        self.0.canon(e);
    }
}

impl Canon for ActionCondition {
    fn canon(&self, e: &mut Encoder) {
        match self {
            ActionCondition::ReferencePolicy(id) => variant(e, "ReferencePolicy", |i| id.canon(i)),
            ActionCondition::OwnPolicy => variant(e, "OwnPolicy", |_| {}),
            ActionCondition::Exogenous => variant(e, "Exogenous", |_| {}),
        }
    }
}

/// §10.4 (EDR GA-18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForecastTrack {
    Complete,
    Selective,
    DecisionSystem,
}

impl Canon for ForecastTrack {
    fn canon(&self, e: &mut Encoder) {
        variant(e, &format!("{self:?}"), |_| {});
    }
}

record! {
    /// §10.4: a fixed forecast slot, declared per task in the `BatteryManifest` before the season.
    pub struct FixedSlot {
        pub id: FixedSlotId,
        pub task: TaskId,
        pub family: SlotFamilyId,
        pub observable: ObservableId,
        pub horizon: SimDurationNs,
        pub rule: ScoringRuleRef,
        pub resolution: ResolutionRuleRef,
        pub baseline: BaselineForecastRef,
        pub contract: ScoringContractRef,
        pub condition: ActionCondition,
        pub track: ForecastTrack,
    }
}

/// §10.4: the one slot fill type, shared by gym cards and real-lane `DecisionCard`s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotFill {
    Filled(ForecastRegistrationId),
    Missing { reason: AbstainReason },
}

impl Canon for SlotFill {
    fn canon(&self, e: &mut Encoder) {
        match self {
            SlotFill::Filled(id) => variant(e, "Filled", |i| id.canon(i)),
            SlotFill::Missing { reason } => variant(e, "Missing", |i| reason.canon(i)),
        }
    }
}

record! {
    /// §35.3: the gym-reduced form of the §43 `DecisionCard`. Every cite has availability ≤ `as_of`, else 510
    /// (checked by the runner, BD-160).
    pub struct DecisionCardLite {
        pub id: CardId,
        pub seat: SeatId,
        pub as_of: SimTimeNs,
        pub class: DecisionClassId,
        pub verb: VerbId,
        pub args: TypedArgs,
        pub alternatives: Vec<AltRef>,
        pub slots: Vec<(FixedSlotId, SlotFill)>,
        pub flip_conditions: Vec<Predicate>,
        pub authority: AuthorityClass,
        pub cites: Vec<ObsRef>,
    }
}

/// §35.5: the twelve triggers that wake a seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WakeTrigger {
    Clock(ClockName),
    AlarmOrSolApproach {
        tag: TagId,
        margin: Rational,
    },
    OffSpecLab {
        product: ProductId,
    },
    Outage {
        unit: UnitId,
    },
    MarketBand {
        series: SeriesId,
        band: Band,
    },
    Counterparty {
        party: PartyId,
    },
    Handoff {
        kind: HandoffKind,
    },
    HandoffResolved {
        id: HandoffId,
    },
    PassportStale {
        passport: PassportId,
    },
    OrderExpiring {
        order: StandingOrderId,
    },
    OrderFallbackFired {
        order: StandingOrderId,
        infeasible: bool,
    },
    ObligationDue {
        obligation: ObligationId,
    },
}

impl Canon for WakeTrigger {
    fn canon(&self, e: &mut Encoder) {
        match self {
            WakeTrigger::Clock(name) => variant(e, "Clock", |i| name.canon(i)),
            WakeTrigger::AlarmOrSolApproach { tag, margin } => {
                variant(e, "AlarmOrSolApproach", |i| {
                    tag.canon(i);
                    margin.canon(i);
                })
            }
            WakeTrigger::OffSpecLab { product } => variant(e, "OffSpecLab", |i| product.canon(i)),
            WakeTrigger::Outage { unit } => variant(e, "Outage", |i| unit.canon(i)),
            WakeTrigger::MarketBand { series, band } => variant(e, "MarketBand", |i| {
                series.canon(i);
                band.canon(i);
            }),
            WakeTrigger::Counterparty { party } => variant(e, "Counterparty", |i| party.canon(i)),
            WakeTrigger::Handoff { kind } => variant(e, "Handoff", |i| kind.canon(i)),
            WakeTrigger::HandoffResolved { id } => variant(e, "HandoffResolved", |i| id.canon(i)),
            WakeTrigger::PassportStale { passport } => {
                variant(e, "PassportStale", |i| passport.canon(i))
            }
            WakeTrigger::OrderExpiring { order } => variant(e, "OrderExpiring", |i| order.canon(i)),
            WakeTrigger::OrderFallbackFired { order, infeasible } => {
                variant(e, "OrderFallbackFired", |i| {
                    order.canon(i);
                    infeasible.canon(i);
                })
            }
            WakeTrigger::ObligationDue { obligation } => {
                variant(e, "ObligationDue", |i| obligation.canon(i))
            }
        }
    }
}

/// The default per-wake move cap (§34.7, §40.6; DESIGN).
pub const DEFAULT_MAX_MOVES_PER_WAKE: u8 = 8;
/// The wake delta cap in bytes (IW-13).
pub const MAX_DELTA_BYTES: u32 = 4096;

record! {
    /// §35.5. `max_moves_per_wake` is the cap §34.7 (`MoveBatch`), §40.6 and the R2 note cite with default 8; the
    /// §35.5 sketch omits it, so it is appended after the sketch's fields.
    pub struct WakePolicy {
        pub triggers: Vec<WakeTrigger>,
        pub budget_per_season: u32,
        pub max_delta_bytes: u32,
        pub cascade_depth: u8,
        pub max_moves_per_wake: u8,
    }
}

record! {
    /// §35.3.
    pub struct SeatSpec {
        pub id: SeatId,
        pub role: Role,
        pub scope: SeatScope,
        pub clocks: Vec<ClockDecl>,
        pub verbs: VerbSetRef,
        pub obs: ObsSchemaRef,
        pub access: AccessClass,
        pub wake: WakePolicy,
        pub classes: Vec<DecisionClassId>,
        pub occupant: Occupant,
    }
}

/// The ≤ 4 kB observation delta a wake delivers, with explicit truncation and a cursor (§34.7; IW-13, INV-SG-4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObsDelta {
    /// Shared by every copy: a host holds the page that it delivered in several places.
    payload: std::sync::Arc<[u8]>,
    truncated: bool,
    cursor: u64,
}

impl ObsDelta {
    /// A delta of at most `max_delta_bytes` (≤ 4096); a longer payload is not a delta.
    pub fn new(
        payload: Vec<u8>,
        truncated: bool,
        cursor: u64,
        max_delta_bytes: u32,
    ) -> Option<Self> {
        let cap = max_delta_bytes.min(MAX_DELTA_BYTES) as usize;
        (payload.len() <= cap).then(|| Self {
            payload: payload.into(),
            truncated,
            cursor,
        })
    }

    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    pub const fn truncated(&self) -> bool {
        self.truncated
    }

    pub const fn cursor(&self) -> u64 {
        self.cursor
    }
}

impl Canon for ObsDelta {
    fn canon(&self, e: &mut Encoder) {
        nested(e, |i| {
            i.field(&self.payload);
            self.truncated.canon(i);
            self.cursor.canon(i);
        });
    }
}

/// §35.7. The company-level kinds are W2 (M3+) only; a single-site battery refuses them with 702 (BD-319).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HandoffKind {
    PlanHandoff,
    ScheduleHandoff,
    MaintenanceRequest,
    CrudeNomination,
    ProductCommitment,
    MocRequest,
    DeferralRequest,
    FeasibilityCheck,
    InterSiteTransfer,
    CapitalAllocation,
    LiquidityAlert,
}

impl HandoffKind {
    /// The W2 company-level kinds (§35.7; R2-agy_1-09).
    pub const fn company_level(self) -> bool {
        matches!(
            self,
            Self::InterSiteTransfer | Self::CapitalAllocation | Self::LiquidityAlert
        )
    }
}

impl Canon for HandoffKind {
    fn canon(&self, e: &mut Encoder) {
        variant(e, &format!("{self:?}"), |_| {});
    }
}

/// §35.7.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandoffTarget {
    Seat(SeatId),
    Principal(SimPrincipalId),
}

impl Canon for HandoffTarget {
    fn canon(&self, e: &mut Encoder) {
        match self {
            HandoffTarget::Seat(id) => variant(e, "Seat", |i| id.canon(i)),
            HandoffTarget::Principal(id) => variant(e, "Principal", |i| id.canon(i)),
        }
    }
}

record! {
    /// §35.7: a handoff carries the passports it relies on (IW-12), a deadline and an obligation id.
    pub struct TypedHandoff {
        pub id: HandoffId,
        pub kind: HandoffKind,
        pub from: SeatId,
        pub to: HandoffTarget,
        pub passports: Vec<PassportId>,
        pub deadline: SimTimeNs,
        pub obligation: ObligationId,
        pub body: HandoffBody,
    }
}

/// §35.7 (`Ack | Resolve | Refuse`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandoffReplyKind {
    Ack,
    Resolve,
    Refuse,
}

impl Canon for HandoffReplyKind {
    fn canon(&self, e: &mut Encoder) {
        variant(e, &format!("{self:?}"), |_| {});
    }
}

impl Canon for ClaimId {
    fn canon(&self, e: &mut Encoder) {
        self.0.canon(e);
    }
}

record! {
    /// §35.7: the payload of `AgentMove::HandoffReply`; each verified passport carries a fresh witness.
    pub struct HandoffResponse {
        pub handoff: HandoffId,
        pub status: HandoffReplyKind,
        pub verified_passports: Vec<(PassportId, ClaimId)>,
        pub note: String,
    }
}

/// §35.7. A handoff with no acknowledgement or action by its deadline is dropped (`Expired`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandoffState {
    Open,
    Acked {
        at: SimTimeNs,
    },
    Resolved {
        response: HandoffResponse,
        at: SimTimeNs,
    },
    Refused {
        reason: String,
        at: SimTimeNs,
    },
    Expired,
}

impl Canon for HandoffState {
    fn canon(&self, e: &mut Encoder) {
        match self {
            HandoffState::Open => variant(e, "Open", |_| {}),
            HandoffState::Acked { at } => variant(e, "Acked", |i| at.canon(i)),
            HandoffState::Resolved { response, at } => variant(e, "Resolved", |i| {
                response.canon(i);
                at.canon(i);
            }),
            HandoffState::Refused { reason, at } => variant(e, "Refused", |i| {
                reason.canon(i);
                at.canon(i);
            }),
            HandoffState::Expired => variant(e, "Expired", |_| {}),
        }
    }
}

/// §35.3: what a seat may do in one wake.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgentMove {
    Decide(DecisionCardLite),
    Order(StandingOrderOp),
    Purchase(InfoPurchase),
    Handoff(TypedHandoff),
    HandoffReply(HandoffResponse),
    ModelUpdate(PlannerModelDelta),
    Abstain {
        reason: AbstainReason,
        wake_on: Option<WakeTrigger>,
    },
}

impl Canon for AgentMove {
    fn canon(&self, e: &mut Encoder) {
        match self {
            AgentMove::Decide(card) => variant(e, "Decide", |i| card.canon(i)),
            AgentMove::Order(op) => variant(e, "Order", |i| op.canon(i)),
            AgentMove::Purchase(p) => variant(e, "Purchase", |i| p.canon(i)),
            AgentMove::Handoff(h) => variant(e, "Handoff", |i| h.canon(i)),
            AgentMove::HandoffReply(r) => variant(e, "HandoffReply", |i| r.canon(i)),
            AgentMove::ModelUpdate(d) => variant(e, "ModelUpdate", |i| d.canon(i)),
            AgentMove::Abstain { reason, wake_on } => variant(e, "Abstain", |i| {
                reason.canon(i);
                wake_on.canon(i);
            }),
        }
    }
}

/// `DecisionServiceModel.class` (§35.5: "declared, or measured from deployment traces").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceClass {
    Declared,
    Measured { traces: Digest32 },
}

/// `DecisionServiceModel.latency` (§35.5, EDR GA-20). At M1 the manifest writes `Zero` explicitly (X2 finding 228);
/// a keyed law draws per wake on `AxisKey::Sample { tag, k = wake index }` from M2 (BD-344.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LatencyLaw {
    Zero,
    Keyed { law: Digest32 },
}

/// A declared law with no M1 content: `None`, or the digest of the declared law (queueing, retries, availability;
/// §35.5 gives no field lists).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclaredLaw {
    None,
    Declared { law: Digest32 },
}

pub type QueueDiscipline = DeclaredLaw;
pub type RetryLaw = DeclaredLaw;
pub type AvailabilityLaw = DeclaredLaw;

impl Canon for ServiceClass {
    fn canon(&self, e: &mut Encoder) {
        match self {
            ServiceClass::Declared => variant(e, "Declared", |_| {}),
            ServiceClass::Measured { traces } => variant(e, "Measured", |i| traces.canon(i)),
        }
    }
}

impl Canon for LatencyLaw {
    fn canon(&self, e: &mut Encoder) {
        match self {
            LatencyLaw::Zero => variant(e, "Zero", |_| {}),
            LatencyLaw::Keyed { law } => variant(e, "Keyed", |i| law.canon(i)),
        }
    }
}

impl Canon for DeclaredLaw {
    fn canon(&self, e: &mut Encoder) {
        match self {
            DeclaredLaw::None => variant(e, "None", |_| {}),
            DeclaredLaw::Declared { law } => variant(e, "Declared", |i| law.canon(i)),
        }
    }
}

record! {
    /// §35.5 (EDR GA-20): the battery's declared decision-service model; part of the manifest, so a change makes a
    /// new battery (INV-GYM-07).
    pub struct DecisionServiceModel {
        pub class: ServiceClass,
        pub latency: LatencyLaw,
        pub queue: QueueDiscipline,
        pub retries: RetryLaw,
        pub availability: AvailabilityLaw,
        pub calibration: Option<Digest32>,
    }
}

impl DecisionServiceModel {
    /// The M1 model: declared, `L ≡ 0` written explicitly, no queueing, retry or availability law.
    pub fn m1_zero_latency() -> Self {
        Self {
            class: ServiceClass::Declared,
            latency: LatencyLaw::Zero,
            queue: DeclaredLaw::None,
            retries: DeclaredLaw::None,
            availability: DeclaredLaw::None,
            calibration: None,
        }
    }
}

/// §35.13 (A08): the reserved coordination slot, empty at M1. An empty slot is never written into the manifest's
/// canonical bytes, so BD-365 can fill it at M4 without a grammar change and an empty slot leaves `DesignId` unchanged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoordinationProtocol {
    pub protocol: Option<Opaque>,
}

impl CoordinationProtocol {
    pub const fn is_empty(&self) -> bool {
        self.protocol.is_none()
    }
}
