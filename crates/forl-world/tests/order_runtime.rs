//! Adversarial checks of the admitted native standing-order runtime.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/observed_dispatch.rs"]
mod native;

use forl_clock::{PriorityClass, PriorityOrder, ScheduledEvent};
use forl_flowsheet::network::{WorkMeter, WorkUnits};
use forl_gym_contract::canon::Opaque;
use forl_gym_contract::observation_types::{
    AccessClass, ChannelId, Digest32, Encoder, QuadTemporalStamp, Rational, SeatId,
    SimDurationNs, SimTimeNs, TimeAxis, WorldId,
};
use forl_gym_contract::{
    ActionKind, ActuatorRef, Band, BoundedAction, BoundedCounter, ChannelDomain,
    ChannelDomains, ChannelRef, CmpOp, Comparison, CounterId, CriticalTriggerRef,
    EnvelopeRef, Guard, GuardAction, IrCost, OrderScope, PolicyIr, ProductId,
    SafeFallbackRef, SeriesId, StandingOrder, StandingOrderId, StandingOrderOp,
    WakeTrigger,
};
use forl_observe::{
    ChannelDefinition, FreshnessPolicy, ObservationKey, ObservationRecord, ObservationTimeline,
};
use forl_world::OperationalState;
use forl_world::decisions::{DecisionRefusal, MoveFailure};
use forl_world::orders::{
    CriticalGuard, NativeOrderRuntime, OrderActionKind, OrderAdapter, OrderDispatch,
    OrderError, OrderEvent, OrderNoticeAttention, OrderNoticeKind, OrderRuntimeLimits, OrderSeat, OrderStatus,
    ScopeDefinition,
};
use forl_world::scheduling::OperationalEffect;
use std::collections::{BTreeMap, BTreeSet};

const HOUR: i64 = native::HOUR_NS;
const PRIMARY: u8 = 1;
const SECONDARY: u8 = 2;
const FALLBACK: u8 = 3;
const REFERENCE: u8 = 4;

fn digest(label: &str) -> Digest32 {
    Digest32::of("forl.order-runtime.test.v1", label.as_bytes())
}

fn world() -> WorldId { WorldId::parse("order-runtime-world").unwrap() }
fn owner() -> SeatId { SeatId::parse("seat-planner").unwrap() }
fn other() -> SeatId { SeatId::parse("seat-scheduler").unwrap() }
fn scope() -> OrderScope { OrderScope(digest("scope")) }
fn channel() -> ChannelRef { ChannelRef::parse("stock-reading").unwrap() }
fn channel_id() -> ChannelId { ChannelId::parse(channel().as_str()).unwrap() }
fn safety_channel() -> ChannelRef { ChannelRef::parse("safety-reading").unwrap() }
fn safety_channel_id() -> ChannelId { ChannelId::parse(safety_channel().as_str()).unwrap() }
fn actuator() -> ActuatorRef { ActuatorRef::parse("receiving-control").unwrap() }
fn order_id(name: &str) -> StandingOrderId { StandingOrderId::parse(name).unwrap() }

fn action(tag: u8) -> BoundedAction {
    BoundedAction {
        kind: ActionKind::Limit,
        actuator: actuator(),
        body: Opaque { schema: "native-order-test-action".into(), version: 1, bytes: vec![tag] },
    }
}

fn guard(op: CmpOp, threshold: i128) -> Guard {
    Guard { comparisons: vec![Comparison {
        terms: vec![(channel(), Rational::from_int(1))],
        op,
        rhs: Rational::from_int(threshold),
    }] }
}

fn safety_guard(op: CmpOp, threshold: i128) -> Guard {
    let mut guard = guard(op, threshold);
    guard.comparisons[0].terms[0].0 = safety_channel();
    guard
}

fn domains() -> ChannelDomains {
    let domain = ChannelDomain {
        lo: Some(Rational::from_int(0)), hi: Some(Rational::from_int(100)),
        integer: true, max_age_ns: HOUR as u64,
    };
    BTreeMap::from([(channel(), domain.clone()), (safety_channel(), domain)])
}

fn catalog() -> ScopeDefinition {
    ScopeDefinition {
        scope: scope(),
        seats: [owner(), other()].into_iter().collect(),
        domains: domains(),
        actions: vec![action(PRIMARY), action(SECONDARY), action(FALLBACK), action(REFERENCE)],
        limits: EnvelopeRef(digest("envelope")),
        fallback: SafeFallbackRef(digest("fallback")),
        fallback_action: action(FALLBACK),
        reference_action: action(REFERENCE),
        critical: vec![CriticalGuard {
            reference: CriticalTriggerRef(digest("critical")),
            guard: safety_guard(CmpOp::Gt, 95),
        }],
    }
}

fn runtime_with(scopes: Vec<ScopeDefinition>, limits: OrderRuntimeLimits) -> NativeOrderRuntime {
    NativeOrderRuntime::new(
        world(), SimTimeNs(0),
        PriorityOrder::canonical(vec!["Planner".into(), "Scheduler".into()]).unwrap(),
        vec![
            OrderSeat { seat: owner(), role: "Planner".into() },
            OrderSeat { seat: other(), role: "Scheduler".into() },
        ],
        scopes, limits,
    ).unwrap()
}

fn runtime() -> NativeOrderRuntime {
    runtime_with(vec![catalog()], OrderRuntimeLimits::default())
}

fn order(name: &str) -> StandingOrder {
    StandingOrder {
        id: order_id(name), seat: owner(), scope: scope(),
        rule: PolicyIr {
            inputs: vec![channel(), safety_channel()], outputs: vec![actuator()],
            rules: vec![
                GuardAction { guard: guard(CmpOp::Gt, 50), action: action(PRIMARY) },
                GuardAction {
                    guard: Guard { comparisons: Vec::new() }, action: action(SECONDARY),
                },
            ],
            counters: Vec::new(),
        },
        limits: EnvelopeRef(digest("envelope")),
        escalate_when: vec![WakeTrigger::MarketBand {
            series: SeriesId::parse(safety_channel().as_str()).unwrap(),
            band: Band { bounds: vec![(CmpOp::Gt, Rational::from_int(90))] },
        }],
        critical: Vec::new(), expires: SimTimeNs(4 * HOUR),
        renew_lead_ns: SimDurationNs(HOUR),
        fallback: SafeFallbackRef(digest("fallback")), cost_bound: IrCost(100),
    }
}

fn timeline(value: Option<i128>, freshness: FreshnessPolicy) -> ObservationTimeline {
    let mut timeline = ObservationTimeline::new(world(), SimTimeNs(0), vec![
        ChannelDefinition {
            channel: channel_id(),
            access: AccessClass::SeatRestricted([owner()].into_iter().collect()),
            freshness,
        },
        ChannelDefinition {
            channel: safety_channel_id(), access: AccessClass::Actor, freshness: FreshnessPolicy::Unlimited,
        },
    ]).unwrap();
    let mut records = vec![(safety_channel_id(), 0)];
    if let Some(value) = value { records.push((channel_id(), value)); }
    for (channel, value) in records {
        let stamp = QuadTemporalStamp::new(
            TimeAxis::Sim(world()), (SimTimeNs(0), SimTimeNs(8 * HOUR)),
            Some(SimTimeNs(0)), SimTimeNs(0), SimTimeNs(0), None,
        ).unwrap();
        timeline.queue_observation(ObservationRecord::new(
            channel, ObservationKey { sample: 1, revision: 0 },
            stamp, Rational::from_int(value), false,
        )).unwrap();
    }
    timeline.advance_to(SimTimeNs(0)).unwrap();
    timeline
}

fn physical_at<'world>(materials: &'world native::Materials, at: i64) -> OperationalState<'world> {
    let mut simulation = native::simulation(materials, Vec::new());
    let report = simulation.advance_until(SimTimeNs(at), native::generous_budget(), &mut native::Meter(10_000));
    assert!(report.is_complete(), "{:?}", report.halt);
    simulation.state().clone()
}

#[derive(Clone, Default)]
struct RecordingAdapter {
    applied: Vec<(u8, u8)>,
    refused: BTreeSet<u8>,
    fatal: Option<u8>,
}

impl<'world> OrderAdapter<'world> for RecordingAdapter {
    type Error = &'static str;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        for (tag, kind) in &self.applied { out.field(&[*tag, *kind]); }
        for tag in &self.refused { out.field(&[*tag]); }
        out.field(&[self.fatal.unwrap_or(0)]);
        Digest32::of("forl.order-runtime.adapter.v1", &out.into_bytes())
    }

    fn apply(
        &mut self,
        _state: &mut OperationalState<'world>,
        _order: &StandingOrder,
        action: &BoundedAction,
        kind: OrderActionKind,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        let tag = *action.body.bytes.first().ok_or(MoveFailure::Fatal("missing action"))?;
        let kind = match kind {
            OrderActionKind::Rule { .. } => 1,
            OrderActionKind::Fallback => 2,
            OrderActionKind::Reference => 3,
        };
        self.applied.push((tag, kind));
        if self.fatal == Some(tag) { return Err(MoveFailure::Fatal("scripted failure")); }
        if self.refused.contains(&tag) {
            return Err(MoveFailure::Refused(DecisionRefusal::HardRequirementBreach));
        }
        Ok(OperationalEffect::Observation(self.digest()))
    }
}

fn operation(runtime: &NativeOrderRuntime, at: i64, seat: &SeatId, index: u32, op: StandingOrderOp)
    -> ScheduledEvent<OrderEvent>
{
    runtime.operation_event(SimTimeNs(at), seat, index, op).unwrap()
}

fn handle<'world>(
    runtime: &mut NativeOrderRuntime,
    state: &mut OperationalState<'world>,
    timeline: &ObservationTimeline,
    event: &ScheduledEvent<OrderEvent>,
    adapter: &mut RecordingAdapter,
) -> Result<OrderDispatch, OrderError<&'static str>> {
    runtime.handle(state, timeline, event.key(), event.within(), event.payload(),
        adapter, IrCost(1000), &mut native::Meter(10_000))
}

fn install<'world>(
    runtime: &mut NativeOrderRuntime,
    state: &mut OperationalState<'world>,
    timeline: &ObservationTimeline,
    adapter: &mut RecordingAdapter,
    order: StandingOrder,
) -> OrderDispatch {
    let event = operation(runtime, state.now().0, &order.seat, 0,
        StandingOrderOp::Install(order.clone()));
    let installed = handle(runtime, state, timeline, &event, adapter).unwrap();
    assert_eq!(installed.outcome.status(), OrderStatus::Installed);
    installed
}

#[test]
fn raw_operations_cannot_bypass_policy_admission_or_the_frozen_catalog() {
    let materials = native::Materials::new();
    let mut state = physical_at(&materials, 0);
    let observations = timeline(Some(75), FreshnessPolicy::Unlimited);
    let mut runtime = runtime();
    let mut adapter = RecordingAdapter::default();
    let physical_before = (state.digest(), state.head());
    let original = order("order-admission");
    let mut cases = Vec::new();

    let mut malformed = original.clone();
    malformed.expires = SimTimeNs(i64::MAX);
    cases.push((malformed, 711));
    let mut malformed = original.clone();
    malformed.escalate_when.clear();
    cases.push((malformed, 711));
    let mut malformed = original.clone();
    malformed.rule.counters.push(BoundedCounter { id: CounterId::parse("counter").unwrap(), max: 1 });
    cases.push((malformed, 702));
    let mut malformed = original.clone();
    malformed.escalate_when = vec![WakeTrigger::OffSpecLab { product: ProductId::parse("product").unwrap() }];
    cases.push((malformed, 702));
    let mut malformed = original.clone();
    malformed.seat = other();
    cases.push((malformed, 702));
    let mut malformed = original.clone();
    malformed.limits = EnvelopeRef(digest("actor-invented-envelope"));
    cases.push((malformed, 702));
    let mut malformed = original.clone();
    malformed.fallback = SafeFallbackRef(digest("actor-invented-fallback"));
    cases.push((malformed, 702));
    let mut malformed = original.clone();
    malformed.rule.rules[0].action.body.bytes = vec![99];
    cases.push((malformed, 702));
    let mut malformed = original.clone();
    malformed.rule.outputs.push(ActuatorRef::parse("unowned-actuator").unwrap());
    cases.push((malformed, 702));
    let mut malformed = original.clone();
    malformed.rule.inputs.push(ChannelRef::parse("undeclared-channel").unwrap());
    cases.push((malformed, 702));

    let count = cases.len() as u32;
    for (index, (malformed, code)) in cases.into_iter().enumerate() {
        let event = operation(&runtime, 0, &owner(), index as u32,
            StandingOrderOp::Install(malformed));
        let rejected = handle(&mut runtime, &mut state, &observations, &event, &mut adapter).unwrap();
        assert_eq!(rejected.outcome.status(), OrderStatus::Refused);
        let refusal = rejected.outcome.refusal().unwrap();
        assert_eq!((refusal.code, refusal.exit), (code, if code == 711 { 3 } else { 2 }));
        assert!(!rejected.outcome.is_applied());
        assert!(rejected.generated.is_empty());
        assert!(rejected.notices.is_empty(), "a refusal must not publish a notice outbox");
        assert!(adapter.applied.is_empty());
        assert_eq!((state.digest(), state.head()), physical_before);
    }
    // Rejected requests did not reserve this otherwise valid fresh order id.
    let honest = operation(&runtime, 0, &owner(), count, StandingOrderOp::Install(original));
    let admitted = handle(&mut runtime, &mut state, &observations, &honest, &mut adapter).unwrap();
    assert_eq!(admitted.outcome.status(), OrderStatus::Installed);
}

#[test]
fn first_match_false_and_unavailable_inputs_take_distinct_runtime_paths() {
    let materials = native::Materials::new();
    for (reading, expected, kind) in [
        (Some(75), PRIMARY, OrderActionKind::Rule { index: 0 }),
        (Some(25), SECONDARY, OrderActionKind::Rule { index: 1 }),
        (None, FALLBACK, OrderActionKind::Fallback),
    ] {
        let mut runtime = runtime();
        let mut observations = timeline(reading, FreshnessPolicy::Unlimited);
        let mut adapter = RecordingAdapter::default();
        let mut state = physical_at(&materials, 0);
        install(&mut runtime, &mut state, &observations, &mut adapter, order("order-first-match"));
        observations.advance_to(SimTimeNs(HOUR)).unwrap();
        state = physical_at(&materials, HOUR);
        let event = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
        let result = handle(&mut runtime, &mut state, &observations, &event, &mut adapter).unwrap();
        assert_eq!(result.outcome.action_kind(), Some(kind));
        assert!(result.outcome.is_applied());
        assert_eq!(adapter.applied.len(), 1);
        assert_eq!(adapter.applied[0].0, expected);
        assert!(!runtime.is_blocked(scope()));
    }
}

#[test]
fn stale_age_is_inclusive_and_arithmetic_failure_cannot_fall_through_to_a_rule() {
    let materials = native::Materials::new();
    let mut runtime = runtime();
    let mut observations = timeline(Some(75), FreshnessPolicy::MaxAgeNs(0));
    let mut adapter = RecordingAdapter::default();
    let mut state = physical_at(&materials, 0);
    install(&mut runtime, &mut state, &observations, &mut adapter, order("order-stale"));
    for (at, expected) in [(HOUR, OrderActionKind::Rule { index: 0 }), (2 * HOUR, OrderActionKind::Fallback)] {
        observations.advance_to(SimTimeNs(at)).unwrap();
        state = physical_at(&materials, at);
        let event = runtime.execution_event(scope(), SimTimeNs(at)).unwrap();
        let result = handle(&mut runtime, &mut state, &observations, &event, &mut adapter).unwrap();
        assert_eq!(result.outcome.action_kind(), Some(expected));
    }
    assert_eq!(adapter.applied, vec![(PRIMARY, 1), (FALLBACK, 2)]);

    let mut runtime = runtime_with(vec![catalog()], OrderRuntimeLimits::default());
    let mut observations = timeline(Some(75), FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter::default();
    let mut state = physical_at(&materials, 0);
    let mut overflowing = order("order-arithmetic");
    overflowing.rule.rules[0].guard.comparisons[0].terms[0].1 = Rational::from_int(i128::MAX);
    install(&mut runtime, &mut state, &observations, &mut adapter, overflowing);
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let event = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
    let result = handle(&mut runtime, &mut state, &observations, &event, &mut adapter).unwrap();
    assert_eq!(result.outcome.action_kind(), Some(OrderActionKind::Fallback));
    assert_eq!(adapter.applied, vec![(FALLBACK, 2)]);
}

#[test]
fn replacement_is_owner_checked_atomic_and_immune_to_the_old_expiry_event() {
    let materials = native::Materials::new();
    let mut runtime = runtime();
    let mut observations = timeline(Some(75), FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter::default();
    let mut state = physical_at(&materials, 0);
    let mut original = order("order-original");
    original.expires = SimTimeNs(3 * HOUR);
    let installed = install(&mut runtime, &mut state, &observations, &mut adapter, original.clone());
    let old_expiry = installed.generated.iter()
        .find(|event| event.key().class == PriorityClass::Expire).unwrap().clone();
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);

    let mut bad = order("order-replacement");
    bad.cost_bound = IrCost(0);
    for (index, next) in [bad, original.clone()].into_iter().enumerate() {
        let event = operation(&runtime, HOUR, &owner(), index as u32,
            StandingOrderOp::Replace { supersedes: original.id.clone(), next });
        let result = handle(&mut runtime, &mut state, &observations, &event, &mut adapter).unwrap();
        assert_eq!(result.outcome.status(), OrderStatus::Refused);
        assert_eq!(result.outcome.refusal().unwrap().code, 702);
    }
    let stolen = operation(&runtime, HOUR, &other(), 0,
        StandingOrderOp::Revoke { id: original.id.clone(), reason: "not-my-order".into() });
    let refused = handle(&mut runtime, &mut state, &observations, &stolen, &mut adapter).unwrap();
    assert_eq!(refused.outcome.status(), OrderStatus::Refused);
    assert_eq!(refused.outcome.refusal().unwrap().code, 702);
    assert!(adapter.applied.is_empty());

    observations.advance_to(SimTimeNs(2 * HOUR)).unwrap();
    state = physical_at(&materials, 2 * HOUR);
    let mut replacement = order("order-replacement");
    replacement.rule.rules[0].action = action(SECONDARY);
    let replace = operation(&runtime, 2 * HOUR, &owner(), 0,
        StandingOrderOp::Replace { supersedes: original.id.clone(), next: replacement.clone() });
    let replaced = handle(&mut runtime, &mut state, &observations, &replace, &mut adapter).unwrap();
    assert_eq!(replaced.outcome.status(), OrderStatus::Replaced);

    observations.advance_to(SimTimeNs(3 * HOUR)).unwrap();
    state = physical_at(&materials, 3 * HOUR);
    let stale = handle(&mut runtime, &mut state, &observations, &old_expiry, &mut adapter).unwrap();
    assert_eq!(stale.outcome.status(), OrderStatus::Ignored);
    assert!(stale.generated.is_empty());
    let tick = runtime.execution_event(scope(), SimTimeNs(3 * HOUR)).unwrap();
    let executed = handle(&mut runtime, &mut state, &observations, &tick, &mut adapter).unwrap();
    assert_eq!(executed.outcome.order(), Some(&replacement.id));
    assert_eq!(adapter.applied, vec![(SECONDARY, 1)]);
}

#[test]
fn replay_is_a_noop_but_a_later_occurrence_executes_again() {
    let materials = native::Materials::new();
    let mut runtime = runtime();
    let mut observations = timeline(Some(75), FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter::default();
    let mut state = physical_at(&materials, 0);
    install(&mut runtime, &mut state, &observations, &mut adapter, order("order-replay"));
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let first = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
    let applied = handle(&mut runtime, &mut state, &observations, &first, &mut adapter).unwrap();
    assert!(applied.outcome.is_applied());
    let before = (runtime.evaluator_digest(), state.digest(), adapter.digest());
    let replay = handle(&mut runtime, &mut state, &observations, &first, &mut adapter).unwrap();
    assert!(replay.outcome.is_replay());
    assert!(replay.generated.is_empty());
    assert!(replay.notices.is_empty(), "replay cannot redeliver an accepted notice");
    assert_eq!((runtime.evaluator_digest(), state.digest(), adapter.digest()), before);
    assert_eq!(adapter.applied, vec![(PRIMARY, 1)]);

    observations.advance_to(SimTimeNs(2 * HOUR)).unwrap();
    state = physical_at(&materials, 2 * HOUR);
    let later = runtime.execution_event(scope(), SimTimeNs(2 * HOUR)).unwrap();
    assert_ne!(first.key().id, later.key().id);
    let repeated = handle(&mut runtime, &mut state, &observations, &later, &mut adapter).unwrap();
    assert!(repeated.outcome.is_applied());
    assert!(!repeated.outcome.is_replay());
    assert_eq!(adapter.applied, vec![(PRIMARY, 1), (PRIMARY, 1)]);
}

#[test]
fn expiry_invalidates_before_release_and_never_recycles_the_order_id() {
    let materials = native::Materials::new();
    let mut runtime = runtime();
    let mut observations = timeline(Some(75), FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter::default();
    let mut state = physical_at(&materials, 0);
    let mut short = order("order-expiry");
    short.expires = SimTimeNs(HOUR);
    short.renew_lead_ns = SimDurationNs(1);
    let installed = install(&mut runtime, &mut state, &observations, &mut adapter, short.clone());
    let expiry = installed.generated.iter()
        .find(|event| event.key().class == PriorityClass::Expire).unwrap().clone();
    assert_eq!(expiry.key().t, SimTimeNs(HOUR));
    state = physical_at(&materials, HOUR);
    // Class 1 has no publication at this tick yet. It must invalidate without
    // reading future knowledge or running an unchecked physical fallback.
    let expired = handle(&mut runtime, &mut state, &observations, &expiry, &mut adapter).unwrap();
    assert_eq!(expired.outcome.status(), OrderStatus::Expired);
    assert!(adapter.applied.is_empty());
    assert!(!expired.outcome.is_applied());
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    let fallback = expired.generated.iter()
        .find(|event| event.key().class == PriorityClass::Execute).unwrap().clone();
    let automatic = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
    let mut occurrences = [fallback, automatic];
    occurrences.sort_by_key(|event| event.key().id);
    let result = handle(&mut runtime, &mut state, &observations, &occurrences[0], &mut adapter).unwrap();
    assert_eq!(result.outcome.action_kind(), Some(OrderActionKind::Fallback));
    let coalesced = handle(&mut runtime, &mut state, &observations, &occurrences[1], &mut adapter).unwrap();
    assert!(!coalesced.outcome.is_applied());
    assert_eq!(adapter.applied, vec![(FALLBACK, 2)]);

    short.expires = SimTimeNs(4 * HOUR);
    let reused = operation(&runtime, HOUR, &owner(), 0, StandingOrderOp::Install(short));
    let refused = handle(&mut runtime, &mut state, &observations, &reused, &mut adapter).unwrap();
    assert_eq!(refused.outcome.status(), OrderStatus::Refused);
    assert_eq!(refused.outcome.refusal().unwrap().code, 702);
}

#[test]
fn fallback_and_reference_are_checked_and_acknowledgment_cannot_unblock_a_scope() {
    let materials = native::Materials::new();
    for reference_is_feasible in [true, false] {
        let mut runtime = runtime();
        let mut observations = timeline(None, FreshnessPolicy::Unlimited);
        let mut adapter = RecordingAdapter {
            refused: if reference_is_feasible {
                [FALLBACK].into_iter().collect()
            } else {
                [FALLBACK, REFERENCE].into_iter().collect()
            },
            ..RecordingAdapter::default()
        };
        let mut state = physical_at(&materials, 0);
        install(&mut runtime, &mut state, &observations, &mut adapter, order("order-fallback"));
        observations.advance_to(SimTimeNs(HOUR)).unwrap();
        state = physical_at(&materials, HOUR);
        let physical_before = (state.digest(), state.head());
        let tick = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
        let result = handle(&mut runtime, &mut state, &observations, &tick, &mut adapter).unwrap();
        assert_eq!((state.digest(), state.head()), physical_before);
        assert_eq!(adapter.applied, if reference_is_feasible { vec![(REFERENCE, 3)] } else { Vec::new() });
        assert_eq!(result.outcome.action_kind(), reference_is_feasible.then_some(OrderActionKind::Reference));
        assert!(runtime.is_blocked(scope()), "an infeasible fallback constrains the scope even when its reference is usable");
        let notices = runtime.notices(&owner());
        assert!(notices.iter().any(|notice| notice.kind() == OrderNoticeKind::FallbackFired { infeasible: true }));
        let id = notices.iter().find(|notice|
            notice.kind() == OrderNoticeKind::FallbackFired { infeasible: true }
        ).unwrap().id();
        let count = notices.len();
        drop(notices);
        assert!(runtime.notices(&other()).is_empty());
        let _ = runtime.acknowledge(&other(), id);
        assert_eq!(runtime.notices(&owner()).len(), count);
        let _ = runtime.acknowledge(&owner(), id);
        assert_eq!(runtime.notices(&owner()).len(), count - 1);
        assert!(runtime.is_blocked(scope()), "acknowledging delivery is not permission to resume");
    }
}

#[test]
fn full_notice_queue_rejects_atomically_and_the_same_event_can_retry_after_acknowledgment() {
    let materials = native::Materials::new();
    let mut runtime = runtime_with(vec![catalog()], OrderRuntimeLimits {
        max_notices: 1, ..OrderRuntimeLimits::default()
    });
    let mut observations = timeline(None, FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter::default();
    let mut state = physical_at(&materials, 0);
    install(&mut runtime, &mut state, &observations, &mut adapter, order("order-notice-cap"));
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let first = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
    handle(&mut runtime, &mut state, &observations, &first, &mut adapter).unwrap();
    assert_eq!(runtime.notices(&owner()).len(), 1);
    let retained_id = runtime.notices(&owner())[0].id();
    assert_eq!(adapter.applied, vec![(FALLBACK, 2)]);

    observations.advance_to(SimTimeNs(2 * HOUR)).unwrap();
    state = physical_at(&materials, 2 * HOUR);
    let next = runtime.execution_event(scope(), SimTimeNs(2 * HOUR)).unwrap();
    let before = (runtime.evaluator_digest(), state.digest(), state.head(), adapter.digest());
    let failed = handle(&mut runtime, &mut state, &observations, &next, &mut adapter);
    assert!(matches!(failed, Err(OrderError::NoticeCapacity)));
    assert_eq!((runtime.evaluator_digest(), state.digest(), state.head(), adapter.digest()), before);
    assert_eq!(runtime.notices(&owner()).len(), 1);
    assert_eq!(runtime.notices(&owner())[0].id(), retained_id);

    // Acknowledgments in a rolled-back candidate cannot leak into the original.
    let mut candidate = runtime.clone();
    let _ = candidate.acknowledge(&owner(), retained_id);
    assert!(candidate.notices(&owner()).is_empty());
    assert_eq!(runtime.notices(&owner())[0].id(), retained_id);
    let _ = runtime.acknowledge(&owner(), retained_id);
    let retry = handle(&mut runtime, &mut state, &observations, &next, &mut adapter).unwrap();
    assert!(retry.outcome.is_applied());
    assert!(!retry.outcome.is_replay());
    assert_eq!(adapter.applied, vec![(FALLBACK, 2), (FALLBACK, 2)]);
    assert_eq!(runtime.notices(&owner()).len(), 1);
    assert_ne!(runtime.notices(&owner())[0].id(), retained_id);
}

#[test]
fn catalog_rejects_actuator_overlap_and_scope_membership_is_enforced() {
    let mut duplicate = catalog();
    duplicate.scope = OrderScope(digest("other-scope"));
    let ambiguous = NativeOrderRuntime::new(
        world(), SimTimeNs(0),
        PriorityOrder::canonical(vec!["Planner".into(), "Scheduler".into()]).unwrap(),
        vec![OrderSeat { seat: owner(), role: "Planner".into() },
            OrderSeat { seat: other(), role: "Scheduler".into() }],
        vec![catalog(), duplicate], OrderRuntimeLimits::default(),
    );
    assert!(matches!(ambiguous, Err(forl_world::orders::OrderAdmissionError::ActuatorOverlap)));

    let materials = native::Materials::new();
    let mut definition = catalog();
    definition.seats = [owner()].into_iter().collect();
    let mut runtime = runtime_with(vec![definition], OrderRuntimeLimits::default());
    let observations = timeline(Some(75), FreshnessPolicy::Unlimited);
    let mut state = physical_at(&materials, 0);
    let mut adapter = RecordingAdapter::default();
    let mut denied = order("order-wrong-scope");
    denied.seat = other();
    let event = operation(&runtime, 0, &other(), 0, StandingOrderOp::Install(denied));
    let refused = handle(&mut runtime, &mut state, &observations, &event, &mut adapter).unwrap();
    assert_eq!(refused.outcome.status(), OrderStatus::Refused);
    assert_eq!(refused.outcome.refusal().unwrap().code, 702);
    assert!(adapter.applied.is_empty());
    assert!(runtime.notices(&other()).is_empty());
}

#[test]
fn public_acknowledgments_bind_policy_content_without_hashing_unrelated_private_values() {
    let materials = native::Materials::new();
    let mut acknowledgments = Vec::new();
    for (reading, chosen_action) in [(75, PRIMARY), (77, PRIMARY), (75, SECONDARY)] {
        let mut runtime = runtime();
        let observations = timeline(Some(reading), FreshnessPolicy::Unlimited);
        let mut state = physical_at(&materials, 0);
        let mut adapter = RecordingAdapter::default();
        let mut policy = order("same-logical-order");
        policy.rule.rules[0].action = action(chosen_action);
        let installed = install(&mut runtime, &mut state, &observations, &mut adapter, policy);
        acknowledgments.push(installed.outcome);
    }
    assert_eq!(acknowledgments[0], acknowledgments[1]);
    assert_eq!(acknowledgments[0].request_digest(), acknowledgments[1].request_digest());
    assert_ne!(acknowledgments[0].request_digest(), acknowledgments[2].request_digest());
    assert_ne!(acknowledgments[0].digest(), acknowledgments[2].digest());
}

#[test]
fn rejected_nonowner_requests_never_commit_to_another_seats_private_policy() {
    let materials = native::Materials::new();
    let mut refusals = Vec::new();
    for private_action in [PRIMARY, SECONDARY] {
        let mut runtime = runtime();
        let mut observations = timeline(Some(75), FreshnessPolicy::Unlimited);
        let mut state = physical_at(&materials, 0);
        let mut adapter = RecordingAdapter::default();
        let mut private_order = order("other-owners-order");
        private_order.rule.rules[0].action = action(private_action);
        install(&mut runtime, &mut state, &observations, &mut adapter, private_order);
        observations.advance_to(SimTimeNs(HOUR)).unwrap();
        state = physical_at(&materials, HOUR);
        let revoke = operation(&runtime, HOUR, &other(), 0, StandingOrderOp::Revoke {
            id: order_id("other-owners-order"), reason: "same-unprivileged-request".into(),
        });
        let rejected_revoke = handle(&mut runtime, &mut state, &observations, &revoke, &mut adapter).unwrap();
        assert_eq!(rejected_revoke.outcome.status(), OrderStatus::Refused);
        assert_eq!(rejected_revoke.outcome.scope(), None);
        assert!(runtime.notices(&other()).is_empty());

        let mut duplicate = order("other-owners-order");
        duplicate.seat = other();
        let install = operation(&runtime, HOUR, &other(), 1, StandingOrderOp::Install(duplicate));
        let rejected_install = handle(&mut runtime, &mut state, &observations, &install, &mut adapter).unwrap();
        assert_eq!(rejected_install.outcome.status(), OrderStatus::Refused);
        assert!(adapter.applied.is_empty());
        refusals.push((rejected_revoke.outcome, rejected_install.outcome));
    }
    assert_eq!(refusals[0], refusals[1]);
    assert_eq!(refusals[0].0.request_digest(), refusals[1].0.request_digest());
    assert_eq!(refusals[0].1.request_digest(), refusals[1].1.request_digest());
    assert_eq!(refusals[0].0.digest(), refusals[1].0.digest());
    assert_eq!(refusals[0].1.digest(), refusals[1].1.digest());
}

#[test]
fn ordinary_ticks_cannot_resolve_a_block_but_an_owners_checked_revoke_can() {
    let materials = native::Materials::new();
    let mut runtime = runtime();
    let mut observations = timeline(None, FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter {
        refused: [FALLBACK].into_iter().collect(), ..RecordingAdapter::default()
    };
    let mut state = physical_at(&materials, 0);
    let installed_order = order("order-block-resolution");
    install(&mut runtime, &mut state, &observations, &mut adapter, installed_order.clone());
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let first = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
    let held = handle(&mut runtime, &mut state, &observations, &first, &mut adapter).unwrap();
    assert_eq!(held.outcome.action_kind(), Some(OrderActionKind::Reference));
    assert!(runtime.is_blocked(scope()));
    for notice in runtime.notices(&owner()) {
        assert!(runtime.acknowledge(&owner(), notice.id()).unwrap());
    }
    adapter.refused.clear();

    let changed_safety = QuadTemporalStamp::new(
        TimeAxis::Sim(world()), (SimTimeNs(2 * HOUR), SimTimeNs(8 * HOUR)),
        Some(SimTimeNs(2 * HOUR)), SimTimeNs(2 * HOUR), SimTimeNs(2 * HOUR), None,
    ).unwrap();
    observations.queue_observation(ObservationRecord::new(
        safety_channel_id(), ObservationKey { sample: 2, revision: 0 },
        changed_safety, Rational::from_int(99), false,
    )).unwrap();

    observations.advance_to(SimTimeNs(2 * HOUR)).unwrap();
    state = physical_at(&materials, 2 * HOUR);
    let tick = runtime.execution_event(scope(), SimTimeNs(2 * HOUR)).unwrap();
    let still_held = handle(&mut runtime, &mut state, &observations, &tick, &mut adapter).unwrap();
    assert_eq!(still_held.outcome.action_kind(), Some(OrderActionKind::Reference));
    assert!(runtime.is_blocked(scope()));
    assert_eq!(adapter.applied, vec![(REFERENCE, 3), (REFERENCE, 3)]);
    assert!(runtime.notices(&owner()).iter().any(|notice| notice.kind() == OrderNoticeKind::Critical),
        "a hold cannot suppress a newly released mandatory critical trigger");
    let nonowner = operation(&runtime, 2 * HOUR, &other(), 0, StandingOrderOp::Revoke {
        id: installed_order.id.clone(), reason: "nonowner-cannot-resolve".into(),
    });
    let refused = handle(&mut runtime, &mut state, &observations, &nonowner, &mut adapter).unwrap();
    assert_eq!(refused.outcome.status(), OrderStatus::Refused);
    assert!(runtime.is_blocked(scope()));

    observations.advance_to(SimTimeNs(3 * HOUR)).unwrap();
    state = physical_at(&materials, 3 * HOUR);
    let resolution = operation(&runtime, 3 * HOUR, &owner(), 0, StandingOrderOp::Revoke {
        id: installed_order.id, reason: "owner-rechecks-current-fallback".into(),
    });
    let resolved = handle(&mut runtime, &mut state, &observations, &resolution, &mut adapter).unwrap();
    assert_eq!(resolved.outcome.status(), OrderStatus::Revoked);
    assert_eq!(resolved.outcome.action_kind(), Some(OrderActionKind::Fallback));
    assert!(!runtime.is_blocked(scope()));
    assert_eq!(adapter.applied, vec![(REFERENCE, 3), (REFERENCE, 3), (FALLBACK, 2)]);
}

#[test]
fn admitted_replacement_cannot_be_shadowed_by_the_retired_orders_pending_fallback() {
    let materials = native::Materials::new();
    let mut runtime = runtime();
    let mut observations = timeline(None, FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter {
        refused: [FALLBACK].into_iter().collect(), ..RecordingAdapter::default()
    };
    let mut state = physical_at(&materials, 0);
    let old = order("old-held-policy");
    install(&mut runtime, &mut state, &observations, &mut adapter, old.clone());
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let tick = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
    handle(&mut runtime, &mut state, &observations, &tick, &mut adapter).unwrap();
    assert!(runtime.is_blocked(scope()));
    assert_eq!(adapter.applied, vec![(REFERENCE, 3)]);

    observations.advance_to(SimTimeNs(2 * HOUR)).unwrap();
    state = physical_at(&materials, 2 * HOUR);
    let mut next = order("replacement-policy");
    next.rule.rules = vec![GuardAction {
        guard: Guard { comparisons: Vec::new() }, action: action(SECONDARY),
    }];
    let replace = operation(&runtime, 2 * HOUR, &owner(), 0,
        StandingOrderOp::Replace { supersedes: old.id, next: next.clone() });
    let replacement = handle(&mut runtime, &mut state, &observations, &replace, &mut adapter).unwrap();
    assert_eq!(replacement.outcome.status(), OrderStatus::Replaced);
    assert!(!runtime.is_blocked(scope()));

    observations.advance_to(SimTimeNs(3 * HOUR)).unwrap();
    state = physical_at(&materials, 3 * HOUR);
    let tick = runtime.execution_event(scope(), SimTimeNs(3 * HOUR)).unwrap();
    let executed = handle(&mut runtime, &mut state, &observations, &tick, &mut adapter).unwrap();
    assert_eq!(executed.outcome.order(), Some(&next.id));
    assert_eq!(executed.outcome.action_kind(), Some(OrderActionKind::Rule { index: 0 }));
    assert_eq!(adapter.applied, vec![(REFERENCE, 3), (SECONDARY, 1)]);
    assert!(!runtime.is_blocked(scope()));
}

#[test]
fn a_feasible_fallback_requests_attention_only_when_the_admitted_order_asks_for_it() {
    let materials = native::Materials::new();
    for authored_trigger in [false, true] {
        let mut runtime = runtime();
        let mut observations = timeline(None, FreshnessPolicy::Unlimited);
        let mut adapter = RecordingAdapter::default();
        let mut state = physical_at(&materials, 0);
        let mut policy = order("order-fallback-attention");
        // A request for an infeasible fallback must not turn every successful
        // fallback while the reading is unavailable into an economic wake.
        policy.escalate_when.push(WakeTrigger::OrderFallbackFired {
            order: policy.id.clone(), infeasible: !authored_trigger,
        });
        let installed = install(&mut runtime, &mut state, &observations, &mut adapter, policy);
        assert!(installed.notices.is_empty());
        observations.advance_to(SimTimeNs(HOUR)).unwrap();
        state = physical_at(&materials, HOUR);
        let first = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
        let dispatch = handle(&mut runtime, &mut state, &observations, &first, &mut adapter).unwrap();
        assert_eq!(dispatch.notices.len(), 1);
        let notice = &dispatch.notices[0];
        assert_eq!(notice.world(), &world());
        assert_eq!(notice.seat(), &owner());
        assert_eq!(notice.scope(), scope());
        assert_eq!(notice.kind(), OrderNoticeKind::FallbackFired { infeasible: false });
        assert_eq!(notice.ordinary_wake_requested(), authored_trigger);
        assert_eq!(notice.attention(), if authored_trigger {
            OrderNoticeAttention::Ordinary
        } else {
            OrderNoticeAttention::Informational
        });
        assert_eq!(runtime.notices(&owner()), dispatch.notices);
        assert!(runtime.notices(&other()).is_empty());

        // Retained older notices stay in the inbox; only the new occurrence is
        // returned for routing from the next accepted native event.
        observations.advance_to(SimTimeNs(2 * HOUR)).unwrap();
        state = physical_at(&materials, 2 * HOUR);
        let next = runtime.execution_event(scope(), SimTimeNs(2 * HOUR)).unwrap();
        let later = handle(&mut runtime, &mut state, &observations, &next, &mut adapter).unwrap();
        assert_eq!(later.notices.len(), 1);
        assert_eq!(later.notices[0].at(), SimTimeNs(2 * HOUR));
        assert_ne!(later.notices[0].id(), notice.id());
        assert_ne!(later.notices[0].digest(), notice.digest());
        assert_eq!(runtime.notices(&owner()).len(), 2);
        assert!(runtime.acknowledge(&owner(), later.notices[0].id()).unwrap());
        let before = (runtime.evaluator_digest(), state.digest(), adapter.digest());
        let replay = handle(&mut runtime, &mut state, &observations, &next, &mut adapter).unwrap();
        assert!(replay.outcome.is_replay());
        assert!(replay.notices.is_empty());
        assert_eq!((runtime.evaluator_digest(), state.digest(), adapter.digest()), before);
        assert_eq!(runtime.notices(&owner()), dispatch.notices);
    }
}

#[test]
fn mandatory_lifecycle_delivery_is_separate_from_an_authored_economic_wake() {
    let materials = native::Materials::new();
    for authored_trigger in [false, true] {
        let mut runtime = runtime();
        let observations = timeline(Some(75), FreshnessPolicy::Unlimited);
        let mut adapter = RecordingAdapter::default();
        let mut state = physical_at(&materials, 0);
        let mut policy = order("order-lifecycle-attention");
        policy.expires = SimTimeNs(2 * HOUR);
        policy.renew_lead_ns = SimDurationNs(2 * HOUR);
        if authored_trigger {
            policy.escalate_when.push(WakeTrigger::OrderExpiring { order: policy.id.clone() });
        }
        let install_event = operation(&runtime, 0, &owner(), 0, StandingOrderOp::Install(policy));
        let installed = handle(&mut runtime, &mut state, &observations, &install_event, &mut adapter).unwrap();
        assert_eq!(installed.outcome.status(), OrderStatus::Installed);
        assert_eq!(installed.notices.len(), 1, "renewal is already due at Class-9 installation");
        let renewal = &installed.notices[0];
        assert_eq!(renewal.kind(), OrderNoticeKind::Expiring);
        assert_eq!(renewal.at(), SimTimeNs(0));
        assert_eq!(renewal.attention(), OrderNoticeAttention::Mandatory);
        assert_eq!(renewal.ordinary_wake_requested(), authored_trigger);
        let replay = handle(&mut runtime, &mut state, &observations, &install_event, &mut adapter).unwrap();
        assert!(replay.outcome.is_replay());
        assert!(replay.notices.is_empty());

        let expiry = installed.generated.iter().find(|event|
            event.key().t == SimTimeNs(2 * HOUR) && event.key().class == PriorityClass::Expire
        ).unwrap();
        state = physical_at(&materials, 2 * HOUR);
        // Expiry remains deliverable before publication at its native Class-1
        // boundary; it needs no fresh economic observation to invalidate policy.
        let expired = handle(&mut runtime, &mut state, &observations, expiry, &mut adapter).unwrap();
        assert_eq!(expired.outcome.status(), OrderStatus::Expired);
        assert_eq!(expired.notices.len(), 1);
        assert_eq!(expired.notices[0].kind(), OrderNoticeKind::Expired);
        assert_eq!(expired.notices[0].attention(), OrderNoticeAttention::Mandatory);
        assert!(!expired.notices[0].ordinary_wake_requested());
        assert_eq!(runtime.notices(&owner()).len(), 2);
        assert!(adapter.applied.is_empty());
    }
}

#[test]
fn one_accepted_native_event_emits_all_critical_escalation_and_failed_fallback_notices() {
    let materials = native::Materials::new();
    let mut runtime = runtime();
    let mut observations = timeline(None, FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter {
        refused: [FALLBACK].into_iter().collect(), ..RecordingAdapter::default()
    };
    let mut state = physical_at(&materials, 0);
    let mut policy = order("order-combined-attention");
    policy.escalate_when.push(WakeTrigger::OrderFallbackFired {
        order: policy.id.clone(), infeasible: true,
    });
    install(&mut runtime, &mut state, &observations, &mut adapter, policy);
    let stamp = QuadTemporalStamp::new(
        TimeAxis::Sim(world()), (SimTimeNs(HOUR), SimTimeNs(8 * HOUR)),
        Some(SimTimeNs(HOUR)), SimTimeNs(HOUR), SimTimeNs(HOUR), None,
    ).unwrap();
    observations.queue_observation(ObservationRecord::new(
        safety_channel_id(), ObservationKey { sample: 2, revision: 0 },
        stamp, Rational::from_int(99), false,
    )).unwrap();
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let tick = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
    let dispatch = handle(&mut runtime, &mut state, &observations, &tick, &mut adapter).unwrap();
    assert_eq!(dispatch.notices.len(), 3);
    assert_eq!(runtime.notices(&owner()), dispatch.notices);
    for notice in &dispatch.notices {
        assert_eq!(notice.world(), &world());
        assert_eq!(notice.seat(), &owner());
        assert_eq!(notice.at(), SimTimeNs(HOUR));
        let (attention, ordinary) = match notice.kind() {
            OrderNoticeKind::Critical => (OrderNoticeAttention::Mandatory, false),
            OrderNoticeKind::Escalated => (OrderNoticeAttention::Ordinary, true),
            OrderNoticeKind::FallbackFired { infeasible: true } =>
                (OrderNoticeAttention::Mandatory, true),
            other => panic!("unexpected notice: {other:?}"),
        };
        assert_eq!(notice.attention(), attention);
        assert_eq!(notice.ordinary_wake_requested(), ordinary);
    }
    assert_eq!(dispatch.outcome.action_kind(), Some(OrderActionKind::Reference));
    assert!(dispatch.outcome.is_blocked());
    assert_eq!(adapter.applied, vec![(REFERENCE, 3)]);
    let replay = handle(&mut runtime, &mut state, &observations, &tick, &mut adapter).unwrap();
    assert!(replay.notices.is_empty());
    assert_eq!(runtime.notices(&owner()).len(), 3);
}

#[test]
fn acknowledged_fallback_notice_cannot_resurrect_during_same_tick_owner_retry() {
    let materials = native::Materials::new();
    let mut runtime = runtime();
    let mut observations = timeline(None, FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter {
        refused: [FALLBACK].into_iter().collect(), ..RecordingAdapter::default()
    };
    let mut state = physical_at(&materials, 0);
    let policy = order("order-acknowledged-fallback");
    install(&mut runtime, &mut state, &observations, &mut adapter, policy.clone());
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let automatic = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
    let failed = handle(&mut runtime, &mut state, &observations, &automatic, &mut adapter).unwrap();
    assert_eq!(failed.notices.len(), 1);
    assert_eq!(failed.notices[0].kind(), OrderNoticeKind::FallbackFired { infeasible: true });
    let acknowledged_id = failed.notices[0].id();
    assert!(runtime.acknowledge(&owner(), acknowledged_id).unwrap());
    assert!(runtime.notices(&owner()).is_empty());
    assert!(runtime.is_blocked(scope()));

    // The owner can retry at Class 9 after acknowledging the Class-7 failure.
    // The new revocation is deliverable; the identical acknowledged fallback
    // occurrence must remain absent from both the pending inbox and outbox.
    let retry = operation(&runtime, HOUR, &owner(), 0, StandingOrderOp::Revoke {
        id: policy.id.clone(), reason: "checked same-tick owner retry".into(),
    });
    let retried = handle(&mut runtime, &mut state, &observations, &retry, &mut adapter).unwrap();
    assert_eq!(retried.outcome.status(), OrderStatus::Revoked);
    assert_eq!(retried.outcome.action_kind(), Some(OrderActionKind::Reference));
    assert!(retried.outcome.is_blocked());
    assert_eq!(retried.notices.len(), 1);
    assert_eq!(retried.notices[0].kind(), OrderNoticeKind::Revoked);
    assert_ne!(retried.notices[0].id(), acknowledged_id);
    assert_eq!(runtime.notices(&owner()), retried.notices);
    assert_eq!(adapter.applied, vec![(REFERENCE, 3), (REFERENCE, 3)]);
    assert!(!runtime.acknowledge(&owner(), acknowledged_id).unwrap());
    assert!(runtime.acknowledge(&owner(), retried.notices[0].id()).unwrap());

    let another = operation(&runtime, HOUR, &owner(), 1, StandingOrderOp::Revoke {
        id: policy.id.clone(), reason: "second checked same-tick retry".into(),
    });
    let duplicate = handle(&mut runtime, &mut state, &observations, &another, &mut adapter).unwrap();
    assert!(duplicate.notices.is_empty());
    assert!(runtime.notices(&owner()).is_empty());
    assert!(runtime.is_blocked(scope()));

    // A later failed retry is a distinct logical occurrence and must still be
    // delivered; tombstones cannot suppress new information at a later tick.
    observations.advance_to(SimTimeNs(2 * HOUR)).unwrap();
    state = physical_at(&materials, 2 * HOUR);
    let later = operation(&runtime, 2 * HOUR, &owner(), 0, StandingOrderOp::Revoke {
        id: policy.id, reason: "later checked owner retry".into(),
    });
    let later = handle(&mut runtime, &mut state, &observations, &later, &mut adapter).unwrap();
    assert_eq!(later.notices.len(), 2);
    let failure = later.notices.iter().find(|notice|
        notice.kind() == OrderNoticeKind::FallbackFired { infeasible: true }).unwrap();
    assert_ne!(failure.id(), acknowledged_id);
    assert_eq!(failure.at(), SimTimeNs(2 * HOUR));
    assert!(runtime.is_blocked(scope()));
}

#[test]
fn lifetime_notice_receipt_capacity_rolls_back_the_entire_multi_notice_event() {
    let materials = native::Materials::new();
    let mut runtime = runtime_with(vec![catalog()], OrderRuntimeLimits {
        max_receipts: 2, ..OrderRuntimeLimits::default()
    });
    let mut observations = timeline(None, FreshnessPolicy::Unlimited);
    let mut adapter = RecordingAdapter {
        refused: [FALLBACK].into_iter().collect(), ..RecordingAdapter::default()
    };
    let mut state = physical_at(&materials, 0);
    install(&mut runtime, &mut state, &observations, &mut adapter, order("order-receipt-cap"));
    let stamp = QuadTemporalStamp::new(
        TimeAxis::Sim(world()), (SimTimeNs(HOUR), SimTimeNs(8 * HOUR)),
        Some(SimTimeNs(HOUR)), SimTimeNs(HOUR), SimTimeNs(HOUR), None,
    ).unwrap();
    observations.queue_observation(ObservationRecord::new(
        safety_channel_id(), ObservationKey { sample: 2, revision: 0 },
        stamp, Rational::from_int(99), false,
    )).unwrap();
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let tick = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
    // Only the installation has an event receipt, so the failure comes from
    // this event's three notice receipts (critical, escalation, fallback).
    let before = (runtime.evaluator_digest(), state.digest(), state.head(), adapter.digest());
    assert!(matches!(handle(&mut runtime, &mut state, &observations, &tick, &mut adapter),
        Err(OrderError::ReceiptCapacity)));
    assert_eq!((runtime.evaluator_digest(), state.digest(), state.head(), adapter.digest()), before);
    assert!(runtime.notices(&owner()).is_empty());
    assert!(adapter.applied.is_empty());
    assert!(!runtime.is_blocked(scope()));
}

/// The digest lists no past event. Three pairs of runtimes that stand alike now, with the same orders and no notices, still differ in it: by an
/// order that was refused, by the rule that led to the same action, and by what the catalogue would do instead of an order.
#[test]
fn the_digest_remembers_the_past_and_the_catalogue() {
    let materials = native::Materials::new();
    let after_refusing = |catalogue: ScopeDefinition, change: fn(&mut StandingOrder)| {
        let mut runtime = runtime_with(vec![catalogue], OrderRuntimeLimits::default());
        let mut state = physical_at(&materials, 0);
        let mut bad = order("order-refused");
        change(&mut bad);
        let event = operation(&runtime, 0, &owner(), 0, StandingOrderOp::Install(bad));
        let observations = timeline(Some(75), FreshnessPolicy::Unlimited);
        let refused = handle(&mut runtime, &mut state, &observations, &event, &mut RecordingAdapter::default()).unwrap();
        assert_eq!(refused.outcome.status(), OrderStatus::Refused);
        runtime.evaluator_digest()
    };
    let free: fn(&mut StandingOrder) = |order| order.cost_bound = IrCost(0);
    let first = after_refusing(catalog(), free);
    assert_eq!(after_refusing(catalog(), free), first);
    assert_ne!(after_refusing(catalog(), |order| order.fallback = SafeFallbackRef(digest("invented"))), first);
    let mut otherwise = catalog();
    otherwise.fallback_action = action(SECONDARY);
    assert_ne!(after_refusing(otherwise, free), first);

    let after_a_tick = |reading| {
        let mut runtime = runtime();
        let mut observations = timeline(Some(reading), FreshnessPolicy::Unlimited);
        let mut adapter = RecordingAdapter::default();
        let mut state = physical_at(&materials, 0);
        let mut alike = order("order-alike");
        alike.rule.rules[1].action = action(PRIMARY);
        install(&mut runtime, &mut state, &observations, &mut adapter, alike);
        observations.advance_to(SimTimeNs(HOUR)).unwrap();
        state = physical_at(&materials, HOUR);
        let tick = runtime.execution_event(scope(), SimTimeNs(HOUR)).unwrap();
        handle(&mut runtime, &mut state, &observations, &tick, &mut adapter).unwrap();
        (adapter.digest(), runtime.evaluator_digest())
    };
    let [over, under] = [75, 25].map(after_a_tick);
    assert_eq!(over.0, under.0, "the plant was told the same");
    assert_ne!(over.1, under.1);
}
