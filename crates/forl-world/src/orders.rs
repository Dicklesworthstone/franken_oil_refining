//! Bounded native standing orders over released, seat-filtered observations.
//!
//! This trusted in-memory adapter supplies an executable subset of BD-161.
//! Existing PolicyIr, admission and OrderBook remain canonical in gym-contract.
//! The host authenticates seats and supplies the frozen scope catalog and real
//! action checks. No authority grant, durable ObligationQueue, full gym runtime
//! or policy compilation is provided here.
//!
//! Every event stages the runtime, native state and action adapter together.
//! Ordinary order refusals are observation effects; internal failures and stopped
//! work propagate to the native scheduler. Mandatory owner notices are bounded
//! and never dropped: a full notice queue refuses the whole candidate event,
//! leaving its scheduled occurrence available for retry. Acknowledgment alone
//! never clears a blocked scope.
//!
//! Execution ticks are supplied explicitly. Expiry invalidates at Class 1 and
//! schedules a separate checked fallback at Class 7, after publication. A policy
//! cannot run at its expiry instant. One automatic execution per scope/tick
//! coalesces an explicit tick with the generated fallback. Class-9 revoke may
//! apply its checked fallback after that tick's automatic action.
//!
//! Scope actuator ownership is disjoint. Every installation/replacement requires
//! a fresh order id; same-id replacement and counters are unsupported rather than
//! silently acquiring invented replay or counter semantics. Public notices carry
//! logical occurrence identifiers only, never another seat's snapshot hashes.

mod catalog;
mod execute;
mod runtime;

use crate::OperationalState;
use crate::decisions::MoveFailure;
use crate::scheduling::OperationalEffect;
use forl_clock::{EventKey, PriorityClass, PriorityOrder, ScheduledEvent, StableId, WithinClass};
use forl_flowsheet::network::{Stop, WorkMeter};
use forl_gym_contract::canon::Canon;
use forl_gym_contract::gym::{ChannelRef, StandingOrderId, WakeTrigger};
use forl_gym_contract::observation_types::{
    ActorSnapshot, Digest32, Encoder, SeatId, SimTimeNs, WorldId,
};
use forl_gym_contract::policy::{
    AdmissionError as PolicyAdmissionError, BoundedAction, ChannelDomains,
    CriticalTriggerRef, EnvelopeRef, Guard, IrCost, OrderBook, OrderScope,
    SafeFallbackRef, StandingOrder, StandingOrderOp,
};
use forl_gym_contract::{Fields, History, HistoryEntry};
use forl_observe::{ObservationTimeline, ObserveError};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderSeat {
    pub seat: SeatId,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CriticalGuard {
    pub reference: CriticalTriggerRef,
    pub guard: Guard,
}

/// Trusted scope configuration, frozen for this runtime. Actor-authored actions
/// must equal one of actions; fallback/reference actions are supplied here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeDefinition {
    pub scope: OrderScope,
    pub seats: BTreeSet<SeatId>,
    pub domains: ChannelDomains,
    pub actions: Vec<BoundedAction>,
    pub limits: EnvelopeRef,
    pub fallback: SafeFallbackRef,
    pub fallback_action: BoundedAction,
    pub reference_action: BoundedAction,
    pub critical: Vec<CriticalGuard>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderRuntimeLimits {
    /// Lifetime unique order ids; ids are never recycled into old receipts.
    pub max_orders: usize,
    /// Bounds applied event receipts and, separately, lifetime notice IDs.
    /// Acknowledgement never makes a logical occurrence reusable.
    pub max_receipts: usize,
    pub max_notices: usize,
}

impl Default for OrderRuntimeLimits {
    fn default() -> Self {
        Self { max_orders: 128, max_receipts: 4096, max_notices: 256 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderActionKind {
    Rule { index: u32 },
    Fallback,
    Reference,
}

/// Clone must isolate all mutable state. No external effects, wall time or
/// output to actors may escape an attempt. Every action, including fallback and
/// reference, must pass the adapter's real current checks before its native
/// transaction is accepted. No action is exempt because the catalog names it.
pub trait OrderAdapter<'world>: Clone {
    type Error;
    fn digest(&self) -> Digest32;
    fn apply(
        &mut self,
        state: &mut OperationalState<'world>,
        order: &StandingOrder,
        action: &BoundedAction,
        kind: OrderActionKind,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OrderAdmissionError {
    InvalidConfiguration,
    DuplicateSeat,
    UnknownSeat,
    UnknownRole,
    DuplicateScope,
    UnknownScope,
    ActuatorOverlap,
    UnknownChannel,
    ScopeDenied,
    ScopeOccupied,
    MalformedOrder,
    UnsupportedCounter,
    UnsupportedTrigger,
    UndeclaredAction,
    WrongEnvelope,
    WrongFallback,
    OrderIdUsed,
    UnknownOrder,
    NotOwner,
    OrderLimit,
    TimeBeforeCursor,
    Policy(PolicyAdmissionError),
    Observation(ObserveError),
}

impl OrderAdmissionError {
    pub fn code(&self) -> u16 {
        match self {
            Self::Policy(error) => error.refusal().0,
            Self::Observation(error) => error.code(),
            Self::UnknownRole => 944,
            _ => 702,
        }
    }
    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Policy(error) => error.refusal().1,
            Self::Observation(error) => error.subcase(),
            _ => None,
        }
    }
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Observation(error) => error.exit_code(),
            Self::Policy(error) if error.refusal().0 == 711 => 3,
            Self::UnknownRole => 3,
            _ => 2,
        }
    }
    pub(crate) fn public_refusal(&self) -> OrderRefusal {
        OrderRefusal { code: self.code(), subcase: self.subcase(), exit: self.exit_code() }
    }
}

impl std::fmt::Display for OrderAdmissionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native order admission refused: {self:?}")
    }
}
impl std::error::Error for OrderAdmissionError {}

#[derive(Debug)]
pub enum OrderError<E> {
    InvalidEvent,
    WrongWorld,
    UnalignedBoundary,
    NonMonotonicTime,
    InvalidEffect,
    NoticeCapacity,
    ReceiptCapacity,
    WorkStopped(Stop),
    Adapter(E),
    CatalogInvariant,
}
impl<E: std::fmt::Debug> std::fmt::Display for OrderError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native order execution stopped: {self:?}")
    }
}
impl<E: std::fmt::Debug> std::error::Error for OrderError<E> {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderRefusal {
    pub code: u16,
    pub subcase: Option<&'static str>,
    pub exit: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderStatus {
    Installed,
    Replaced,
    Revoked,
    Expired,
    Expiring,
    Executed,
    Blocked,
    Ignored,
    Refused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderOutcome {
    seat: Option<SeatId>,
    order: Option<StandingOrderId>,
    request_digest: Digest32,
    scope: Option<OrderScope>,
    at: SimTimeNs,
    status: OrderStatus,
    action_kind: Option<OrderActionKind>,
    refusal: Option<OrderRefusal>,
    blocked: bool,
    replay: bool,
}

impl OrderOutcome {
    pub fn seat(&self) -> Option<&SeatId> { self.seat.as_ref() }
    pub fn order(&self) -> Option<&StandingOrderId> { self.order.as_ref() }
    pub fn request_digest(&self) -> Digest32 { self.request_digest }
    pub fn scope(&self) -> Option<OrderScope> { self.scope }
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn status(&self) -> OrderStatus { self.status }
    pub fn action_kind(&self) -> Option<OrderActionKind> { self.action_kind }
    pub fn refusal(&self) -> Option<OrderRefusal> { self.refusal }
    pub fn is_applied(&self) -> bool { self.action_kind.is_some() }
    pub fn is_blocked(&self) -> bool { self.blocked }
    pub fn is_replay(&self) -> bool { self.replay }
    pub fn digest(&self) -> Digest32 {
        let Self { seat, order, request_digest, scope, at, status, action_kind, refusal, blocked, replay } = self;
        let mut out = Encoder::new();
        seat.canon(&mut out);
        order.canon(&mut out);
        out.field(request_digest.as_bytes());
        scope.canon(&mut out);
        at.canon(&mut out);
        out.field(&[*status as u8]);
        encode_action_kind(*action_kind, &mut out);
        match refusal {
            None => out.field(&[0]),
            Some(OrderRefusal { code, subcase, exit }) => {
                out.field(&[1]);
                out.field(&code.to_le_bytes());
                out.field(subcase.unwrap_or("").as_bytes());
                out.field(&[*exit]);
            }
        }
        out.field(&[u8::from(*blocked), u8::from(*replay)]);
        Digest32::of("forl.native-order.outcome.provisional.v1", &out.into_bytes())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderNoticeKind {
    Expiring,
    Expired,
    Revoked,
    Escalated,
    Critical,
    FallbackFired { infeasible: bool },
}

/// Delivery importance is sealed by the admitted order and native execution.
/// Informational fallbacks do not request a wake on every ordinary tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderNoticeAttention {
    Informational,
    Ordinary,
    Mandatory,
}

/// Owned notices are returned only to the authenticated owner. IDs do not bind
/// snapshot values, rule results or physical/evaluator commitments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderNotice {
    id: Digest32,
    world: WorldId,
    seat: SeatId,
    scope: OrderScope,
    order: StandingOrderId,
    at: SimTimeNs,
    kind: OrderNoticeKind,
    attention: OrderNoticeAttention,
    ordinary_wake_requested: bool,
}
impl OrderNotice {
    pub fn id(&self) -> Digest32 { self.id }
    pub fn world(&self) -> &WorldId { &self.world }
    pub fn seat(&self) -> &SeatId { &self.seat }
    pub fn scope(&self) -> OrderScope { self.scope }
    pub fn order(&self) -> &StandingOrderId { &self.order }
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn kind(&self) -> OrderNoticeKind { self.kind }
    pub fn attention(&self) -> OrderNoticeAttention { self.attention }
    /// An authored trigger may request an economic response to a notice that
    /// must also be delivered independently of the ordinary wake budget.
    pub fn ordinary_wake_requested(&self) -> bool { self.ordinary_wake_requested }

    pub fn digest(&self) -> Digest32 {
        let Self { id, world, seat, scope, order, at, kind, attention, ordinary_wake_requested } = self;
        let mut out = Encoder::new();
        out.field(id.as_bytes());
        out.field(world.as_str().as_bytes());
        seat.canon(&mut out);
        scope.canon(&mut out);
        order.canon(&mut out);
        at.canon(&mut out);
        runtime::encode_notice_kind(*kind, &mut out);
        out.field(&[*attention as u8, u8::from(*ordinary_wake_requested)]);
        Digest32::of("forl.native-order.notice-payload.provisional.v1", &out.into_bytes())
    }
}

#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Clone)]
enum EventKind {
    Operation { seat: SeatId, role: String, move_index: u32, op: StandingOrderOp },
    Execute { scope: OrderScope },
    Renew { scope: OrderScope, seat: SeatId, order: StandingOrderId },
    Expire { scope: OrderScope, seat: SeatId, order: StandingOrderId },
    Fallback { scope: OrderScope, seat: SeatId, order: StandingOrderId },
}

/// Immutable trusted scheduler payload; wrap it in a host event enum while
/// preserving the generated key and WithinClass ordering.
#[derive(Clone)]
pub struct OrderEvent {
    world: WorldId,
    at: SimTimeNs,
    kind: EventKind,
}

impl OrderEvent {
    pub fn digest(&self) -> Digest32 {
        let Self { world, at, kind } = self;
        let mut out = Encoder::new();
        out.field(world.as_str().as_bytes());
        at.canon(&mut out);
        match kind {
            EventKind::Operation { seat, role, move_index, op } => {
                out.field(&[0]);
                seat.canon(&mut out);
                role.canon(&mut out);
                move_index.canon(&mut out);
                op.canon(&mut out);
            }
            EventKind::Execute { scope } => {
                out.field(&[1]);
                scope.canon(&mut out);
            }
            EventKind::Renew { scope, seat, order }
            | EventKind::Expire { scope, seat, order }
            | EventKind::Fallback { scope, seat, order } => {
                out.field(&[match kind {
                    EventKind::Renew { .. } => 2,
                    EventKind::Expire { .. } => 3,
                    _ => 4,
                }]);
                scope.canon(&mut out);
                seat.canon(&mut out);
                order.canon(&mut out);
            }
        }
        Digest32::of("forl.native-order.event.provisional.v1", &out.into_bytes())
    }
}

pub struct OrderDispatch {
    pub effect: OperationalEffect,
    pub generated: Vec<ScheduledEvent<OrderEvent>>,
    pub outcome: OrderOutcome,
    /// Only notices newly emitted by this accepted event. A replay has no
    /// outbox, and a discarded outer boundary must discard these notices too.
    pub notices: Vec<OrderNotice>,
}

#[derive(Clone)]
struct ScopeState {
    /// Fixed at the start, and with it its digest.
    definition: Arc<ScopeDefinition>,
    definition_digest: Digest32,
    active: Option<StandingOrderId>,
    pending_fallback: Option<StandingOrder>,
    blocked: bool,
    last_tick: Option<SimTimeNs>,
}

struct AppliedEvent {
    payload: Digest32,
    outcome: OrderOutcome,
}

impl HistoryEntry for AppliedEvent {
    fn write(&self, out: &mut impl Fields) {
        let Self { payload, outcome } = self;
        out.field(payload.as_bytes());
        out.field(outcome.digest().as_bytes());
    }
}

/// Owned server state. Keep it in the native driver's isolated clone and bind
/// evaluator_digest in the driver's trusted checkpoint, never actor output.
#[derive(Clone)]
pub struct NativeOrderRuntime {
    world: WorldId,
    cursor: SimTimeNs,
    priority: PriorityOrder,
    seats: BTreeMap<SeatId, String>,
    scopes: BTreeMap<OrderScope, ScopeState>,
    book: OrderBook,
    used_ids: History<StandingOrderId>,
    applied: History<StableId, AppliedEvent>,
    notices: BTreeMap<Digest32, OrderNotice>,
    emitted_notices: History<Digest32>,
    limits: OrderRuntimeLimits,
    history: Digest32,
}

fn encode_action_kind(kind: Option<OrderActionKind>, out: &mut Encoder) {
    match kind {
        None => out.field(&[0]),
        Some(OrderActionKind::Rule { index }) => {
            out.field(&[1]);
            out.field(&index.to_le_bytes());
        }
        Some(OrderActionKind::Fallback) => out.field(&[2]),
        Some(OrderActionKind::Reference) => out.field(&[3]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::past;

    /// Orders whose ids are used up, events that were applied and notices that went out: each is under the digest by itself (RC-18.4).
    #[test]
    fn every_history_of_the_orders_counts() {
        let of = |n: u8| Digest32::of("test.rc-18.4", &[n]);
        let runtime = NativeOrderRuntime::new(
            WorldId::parse("world-orders-past").unwrap(), SimTimeNs(0), PriorityOrder::canonical(vec![]).unwrap(),
            Vec::new(), Vec::new(), OrderRuntimeLimits::default(),
        ).unwrap();
        let digest = NativeOrderRuntime::evaluator_digest;
        past::counts(&runtime, digest, |runtime| &mut runtime.used_ids, 3, |n| {
            (StandingOrderId::parse(&format!("order-{n}")).unwrap(), ())
        });
        past::counts(&runtime, digest, |runtime| &mut runtime.emitted_notices, 3, |n| (of(n), ()));
        // Entry 2 has another id than entry 1, entry 3 another payload and entry 4 another outcome.
        past::counts(&runtime, digest, |runtime| &mut runtime.applied, 5, |n| {
            let outcome = OrderOutcome {
                seat: None, order: None, request_digest: of(0), scope: None, at: SimTimeNs(5),
                status: if n == 4 { OrderStatus::Ignored } else { OrderStatus::Executed },
                action_kind: None, refusal: None, blocked: false, replay: false,
            };
            (StableId(of(if n > 2 { 1 } else { n })), AppliedEvent { payload: of(u8::from(n == 3)), outcome })
        });
    }
}
