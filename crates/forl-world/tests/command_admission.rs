//! Mixed native commands share one issued wake, Class-9 order and claim ledger.
//! These checks use an independent adapter; failed fallback cases also mutate
//! the real tank state before failing so transaction rollback is observable.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/observed_dispatch.rs"]
mod native;

use forl_clock::{PriorityClass, PriorityOrder, ScheduledEvent};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::canon::Opaque;
use forl_gym_contract::observation_types::{
    AccessClass, AsOf, ChannelId, Digest32, Encoder, QuadTemporalStamp, Rational,
    SeatId, SimDurationNs, SimTimeNs, TimeAxis, WorldId,
};
use forl_gym_contract::{
    ActionKind, ActuatorRef, BoundedAction, EnvelopeRef, Guard, GuardAction, IrCost,
    OrderScope, PolicyIr, SafeFallbackRef, StandingOrder, StandingOrderId,
    StandingOrderOp, WakeTrigger,
};
use forl_observe::{
    ChannelDefinition, FreshnessPolicy, ObservationKey, ObservationRecord, ObservationTimeline,
};
use forl_tankage::TankAvailability;
use forl_world::{OperationalState, OperatingTankAvailabilityTransition};
use forl_world::commands::{
    CommandDispatch, CommandError, CommandScope, NativeCommand, NativeCommandRuntime,
};
use forl_world::decisions::{
    DecisionAction, DecisionAdapter, DecisionAdmissionError, DecisionError, DecisionRefusal,
    DecisionRequest, DecisionSeat, MoveFailure, QueuedDecision, ResourceClaim, WakeContext,
};
use forl_world::orders::{
    OrderActionKind, OrderAdapter, OrderDispatch, OrderError, OrderEvent, OrderNoticeKind,
    OrderRuntimeLimits, OrderStatus, ScopeDefinition,
};
use forl_world::scheduling::OperationalEffect;

const HOUR: i64 = native::HOUR_NS;
const RULE: u8 = 10;
const FALLBACK: u8 = 11;
const REFERENCE: u8 = 12;

type Runtime = NativeCommandRuntime<Control>;
type Command = NativeCommand<Direct>;
type MoveEvent = ScheduledEvent<QueuedDecision<Command>>;

fn digest(label: &str) -> Digest32 {
    Digest32::of("forl.command-admission.test.v1", label.as_bytes())
}

fn world() -> WorldId { WorldId::parse("command-admission-world").unwrap() }
fn owner() -> SeatId { SeatId::parse("seat-z-planner").unwrap() }
fn other() -> SeatId { SeatId::parse("seat-a-scheduler").unwrap() }
fn scope() -> OrderScope { OrderScope(digest("product-receiving")) }
fn channel() -> ChannelId { ChannelId::parse("released-reading").unwrap() }
fn actuator() -> ActuatorRef { ActuatorRef::parse("automatic-receiving-control").unwrap() }
fn order_id(label: &str) -> StandingOrderId { StandingOrderId::parse(label).unwrap() }

fn physical_claim() -> ResourceClaim {
    // The direct action and automatic actuator share the same physical tank,
    // even though the direct action has no automatic actuator name.
    ResourceClaim::named("native-tank", "product-3")
}

fn bounded(tag: u8) -> BoundedAction {
    BoundedAction {
        kind: ActionKind::Limit,
        actuator: actuator(),
        body: Opaque {
            schema: "command-admission-action".into(), version: 1, bytes: vec![tag],
        },
    }
}

fn catalog() -> CommandScope {
    CommandScope {
        definition: ScopeDefinition {
            scope: scope(),
            seats: [owner(), other()].into_iter().collect(),
            domains: Default::default(),
            actions: vec![bounded(RULE), bounded(FALLBACK), bounded(REFERENCE)],
            limits: EnvelopeRef(digest("envelope")),
            fallback: SafeFallbackRef(digest("fallback")),
            fallback_action: bounded(FALLBACK),
            reference_action: bounded(REFERENCE),
            critical: Vec::new(),
        },
        claims: vec![physical_claim()],
    }
}

fn order(label: &str) -> StandingOrder {
    let id = order_id(label);
    StandingOrder {
        id: id.clone(),
        seat: owner(),
        scope: scope(),
        rule: PolicyIr {
            inputs: Vec::new(),
            outputs: vec![actuator()],
            rules: vec![GuardAction {
                guard: Guard { comparisons: Vec::new() }, action: bounded(RULE),
            }],
            counters: Vec::new(),
        },
        limits: EnvelopeRef(digest("envelope")),
        escalate_when: vec![WakeTrigger::OrderFallbackFired { order: id, infeasible: true }],
        critical: Vec::new(),
        expires: SimTimeNs(2 * HOUR),
        renew_lead_ns: SimDurationNs(HOUR / 2),
        fallback: SafeFallbackRef(digest("fallback")),
        cost_bound: IrCost(64),
    }
}

fn runtime(cap: u8, control: Control) -> Runtime {
    Runtime::new(
        world(), SimTimeNs(0),
        // The planner wins before the lexically earlier scheduler.
        PriorityOrder::canonical(vec!["Planner".into(), "Scheduler".into()]).unwrap(),
        vec![
            DecisionSeat { seat: owner(), role: "Planner".into(), max_moves_per_wake: cap },
            DecisionSeat { seat: other(), role: "Scheduler".into(), max_moves_per_wake: cap },
        ],
        vec![catalog()], OrderRuntimeLimits::default(), IrCost(1000), control,
    ).unwrap()
}

fn timeline() -> ObservationTimeline {
    let mut timeline = ObservationTimeline::new(
        world(), SimTimeNs(0),
        vec![ChannelDefinition {
            channel: channel(), access: AccessClass::Actor, freshness: FreshnessPolicy::Unlimited,
        }],
    ).unwrap();
    for (revision, at, value) in [(0, 0, 10), (1, HOUR, 20)] {
        let stamp = QuadTemporalStamp::new(
            TimeAxis::Sim(world()), (SimTimeNs(0), SimTimeNs(4 * HOUR)),
            Some(SimTimeNs(0)), SimTimeNs(at), SimTimeNs(at), None,
        ).unwrap();
        timeline.queue_observation(ObservationRecord::new(
            channel(), ObservationKey { sample: 1, revision },
            stamp, Rational::from_int(value), false,
        )).unwrap();
    }
    timeline.advance_to(SimTimeNs(0)).unwrap();
    timeline
}

fn physical_at<'world>(materials: &'world native::Materials, at: i64) -> OperationalState<'world> {
    let mut simulation = native::simulation(materials, Vec::new());
    let report = simulation.advance_until(
        SimTimeNs(at), native::generous_budget(), &mut native::Meter(10_000),
    );
    assert!(report.is_complete(), "{:?}", report.halt);
    simulation.state().clone()
}

#[derive(Clone)]
struct Direct(u8);

impl DecisionAction for Direct {
    fn digest(&self) -> Digest32 {
        Digest32::of("forl.command-admission.direct.v1", &[self.0])
    }
}

#[derive(Clone, Default)]
struct Control {
    direct: Vec<u8>,
    automatic: Vec<(u8, u8)>,
    refuse_direct: bool,
    refuse_fallback: bool,
    refuse_reference: bool,
    fail_fallback: bool,
    stop_fallback: bool,
    physical_fallback: bool,
}

impl Control {
    fn identity(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(&self.direct);
        for (tag, kind) in &self.automatic { out.field(&[*tag, *kind]); }
        out.field(&[
            u8::from(self.refuse_direct), u8::from(self.refuse_fallback),
            u8::from(self.refuse_reference),
            u8::from(self.fail_fallback), u8::from(self.stop_fallback),
            u8::from(self.physical_fallback),
        ]);
        Digest32::of("forl.command-admission.control.v1", &out.into_bytes())
    }
}

impl<'world> DecisionAdapter<'world, Direct> for Control {
    type Error = &'static str;

    fn digest(&self) -> Digest32 { self.identity() }

    fn claims(
        &self,
        _: &OperationalState<'world>,
        _: &WakeContext,
        _: &Direct,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        Ok(vec![physical_claim()])
    }

    fn apply(
        &mut self,
        _: &mut OperationalState<'world>,
        _: &WakeContext,
        action: &Direct,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        self.direct.push(action.0);
        if self.refuse_direct {
            return Err(MoveFailure::Refused(DecisionRefusal::HardRequirementBreach));
        }
        Ok(OperationalEffect::Observation(self.identity()))
    }
}

impl<'world> OrderAdapter<'world> for Control {
    type Error = &'static str;

    fn digest(&self) -> Digest32 { self.identity() }

    fn apply(
        &mut self,
        state: &mut OperationalState<'world>,
        _: &StandingOrder,
        action: &BoundedAction,
        kind: OrderActionKind,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        let tag = *action.body.bytes.first().ok_or(MoveFailure::Fatal("missing action"))?;
        let kind_tag = match kind {
            OrderActionKind::Rule { .. } => 1,
            OrderActionKind::Fallback => 2,
            OrderActionKind::Reference => 3,
        };
        self.automatic.push((tag, kind_tag));
        if (kind == OrderActionKind::Fallback && self.refuse_fallback)
            || (kind == OrderActionKind::Reference && self.refuse_reference)
        {
            return Err(MoveFailure::Refused(DecisionRefusal::HardRequirementBreach));
        }
        let mut effect = OperationalEffect::Observation(self.identity());
        if kind == OrderActionKind::Fallback && self.physical_fallback {
            let receipt = state.transition_tank_availability(OperatingTankAvailabilityTransition {
                tank: native::tank(3), at: state.now(), expected_head: state.head(),
                availability: TankAvailability::OutOfService, decision: self.identity(),
            }).map_err(|_| MoveFailure::Fatal("native availability transition"))?;
            effect = OperationalEffect::TankAvailability(receipt);
        }
        if kind == OrderActionKind::Fallback && self.stop_fallback {
            meter.charge(WorkUnits(u64::MAX)).map_err(MoveFailure::Stopped)?;
        }
        if kind == OrderActionKind::Fallback && self.fail_fallback {
            return Err(MoveFailure::Fatal("fallback failed after native mutation"));
        }
        Ok(effect)
    }
}

fn request(action: Command) -> DecisionRequest<Command> {
    DecisionRequest { action, citations: Vec::new() }
}

fn direct(tag: u8) -> Command { NativeCommand::Direct(Direct(tag)) }
fn install(value: StandingOrder) -> Command { NativeCommand::Order(StandingOrderOp::Install(value)) }

fn queue(
    runtime: &mut Runtime,
    timeline: &ObservationTimeline,
    seat: &SeatId,
    wake_at: i64,
    apply_at: i64,
    commands: Vec<Command>,
) -> Vec<MoveEvent> {
    let wake = runtime.issue_wake(timeline, seat, SimTimeNs(wake_at)).unwrap();
    runtime.queue_batch(
        seat, wake.id(), SimTimeNs(apply_at), commands.into_iter().map(request).collect(),
    ).unwrap()
}

fn execute<'world>(
    runtime: &mut Runtime,
    state: &mut OperationalState<'world>,
    timeline: &ObservationTimeline,
    event: &MoveEvent,
) -> CommandDispatch {
    runtime.execute(
        state, timeline, event.key(), event.within(), event.payload(), &mut native::Meter(10_000),
    ).unwrap()
}

fn handle<'world>(
    runtime: &mut Runtime,
    state: &mut OperationalState<'world>,
    timeline: &ObservationTimeline,
    event: &ScheduledEvent<OrderEvent>,
) -> OrderDispatch {
    runtime.handle_order_event(
        state, timeline, event.key(), event.within(), event.payload(), &mut native::Meter(10_000),
    ).unwrap()
}

fn install_at_zero<'world>(
    runtime: &mut Runtime,
    state: &mut OperationalState<'world>,
    timeline: &ObservationTimeline,
    value: StandingOrder,
) -> CommandDispatch {
    let seat = value.seat.clone();
    let events = queue(runtime, timeline, &seat, 0, 0, vec![install(value)]);
    let dispatch = execute(runtime, state, timeline, &events[0]);
    assert!(dispatch.outcome.is_applied());
    assert_eq!(dispatch.order_outcome.as_ref().unwrap().status(), OrderStatus::Installed);
    dispatch
}

#[test]
fn a_mixed_batch_counts_every_move_and_over_cap_is_atomic() {
    let observations = timeline();
    let mut runtime = runtime(1, Control::default());
    let wake = runtime.issue_wake(&observations, &owner(), SimTimeNs(0)).unwrap();
    let before = runtime.evaluator_digest();
    let refused = runtime.queue_batch(
        &owner(), wake.id(), SimTimeNs(0),
        vec![request(direct(1)), request(install(order("mixed-cap")))],
    );
    match refused {
        Err(error) => {
            assert_eq!(error, DecisionAdmissionError::BatchOverCap { moves: 2, cap: 1 });
            assert_eq!((error.code(), error.subcase(), error.exit_code()),
                (702, Some("move_batch_over_cap"), 2));
        }
        Ok(_) => panic!("an oversized mixed batch was admitted"),
    }
    assert_eq!(runtime.evaluator_digest(), before);
    let accepted = runtime.queue_batch(
        &owner(), wake.id(), SimTimeNs(0), vec![request(install(order("mixed-cap")))],
    ).unwrap();
    let materials = native::Materials::new();
    let mut state = physical_at(&materials, 0);
    let result = execute(&mut runtime, &mut state, &observations, &accepted[0]);
    assert!(result.outcome.is_applied());
    assert_eq!(result.generated.len(), 2);
    assert!(runtime.control().direct.is_empty());
}

#[test]
fn direct_and_order_moves_conflict_in_both_directions_without_undoing_the_winner() {
    let materials = native::Materials::new();
    for order_first in [false, true] {
        let observations = timeline();
        let mut runtime = runtime(2, Control::default());
        let mut state = physical_at(&materials, 0);
        let commands = if order_first {
            vec![install(order("shared-tank")), direct(7)]
        } else {
            vec![direct(7), install(order("shared-tank"))]
        };
        let events = queue(&mut runtime, &observations, &owner(), 0, 0, commands);
        let winner = execute(&mut runtime, &mut state, &observations, &events[0]);
        assert!(winner.outcome.is_applied());
        let orders_after_winner = runtime.orders().evaluator_digest();
        let control_after_winner = runtime.control().identity();
        let loser = execute(&mut runtime, &mut state, &observations, &events[1]);
        assert_eq!(loser.outcome.refusal(), Some(&DecisionRefusal::SameTickConflict {
            winner: events[0].payload().identity().clone(), at: SimTimeNs(0),
        }));
        let refusal = loser.outcome.refusal().unwrap();
        assert_eq!((refusal.code(), refusal.subcase(), refusal.exit_code()),
            (702, Some("same_tick_conflict"), 6));
        assert!(loser.generated.is_empty());
        assert!(loser.order_outcome.is_none());
        assert_eq!(runtime.orders().evaluator_digest(), orders_after_winner);
        assert_eq!(runtime.control().identity(), control_after_winner);
        assert_eq!(winner.generated.len(), if order_first { 2 } else { 0 });
        assert_eq!(runtime.control().direct, if order_first { vec![] } else { vec![7] });
    }
}

#[test]
fn mixed_seat_winner_uses_role_order_independent_of_submission_order() {
    let materials = native::Materials::new();
    let mut results = Vec::new();
    for reverse in [false, true] {
        let observations = timeline();
        let mut runtime = runtime(1, Control::default());
        let mut state = physical_at(&materials, 0);
        let planner = runtime.issue_wake(&observations, &owner(), SimTimeNs(0)).unwrap();
        let scheduler = runtime.issue_wake(&observations, &other(), SimTimeNs(0)).unwrap();
        let (winner, loser) = if reverse {
            let loser = runtime.queue_batch(
                &other(), scheduler.id(), SimTimeNs(0), vec![request(direct(99))],
            ).unwrap();
            let winner = runtime.queue_batch(
                &owner(), planner.id(), SimTimeNs(0),
                vec![request(install(order("canonical-winner")))],
            ).unwrap();
            (winner, loser)
        } else {
            let winner = runtime.queue_batch(
                &owner(), planner.id(), SimTimeNs(0),
                vec![request(install(order("canonical-winner")))],
            ).unwrap();
            let loser = runtime.queue_batch(
                &other(), scheduler.id(), SimTimeNs(0), vec![request(direct(99))],
            ).unwrap();
            (winner, loser)
        };
        let before = runtime.evaluator_digest();
        assert!(matches!(runtime.execute(
            &mut state, &observations, loser[0].key(), loser[0].within(), loser[0].payload(),
            &mut native::Meter(10_000),
        ), Err(DecisionError::OrderViolation)));
        assert_eq!(runtime.evaluator_digest(), before);
        let accepted = execute(&mut runtime, &mut state, &observations, &winner[0]);
        let refused = execute(&mut runtime, &mut state, &observations, &loser[0]);
        assert!(accepted.outcome.is_applied());
        assert_eq!(refused.outcome.refusal(), Some(&DecisionRefusal::SameTickConflict {
            winner: winner[0].payload().identity().clone(), at: SimTimeNs(0),
        }));
        assert!(runtime.control().direct.is_empty());
        results.push((
            runtime.evaluator_digest(), accepted.outcome.digest(), refused.outcome.digest(),
            accepted.generated.iter().map(|event| event.digest()).collect::<Vec<_>>(),
        ));
    }
    assert_eq!(results[0], results[1]);
}

#[test]
fn invalid_order_preserves_711_without_consuming_claims_ids_or_lifecycle_events() {
    let materials = native::Materials::new();
    for then_order in [false, true] {
        let observations = timeline();
        let mut runtime = runtime(2, Control::default());
        let mut state = physical_at(&materials, 0);
        let valid = order("retry-after-711");
        let mut invalid = valid.clone();
        invalid.escalate_when.clear();
        let next = if then_order { install(valid) } else { direct(5) };
        let events = queue(
            &mut runtime, &observations, &owner(), 0, 0, vec![install(invalid), next],
        );
        let orders_before = runtime.orders().evaluator_digest();
        let refused = execute(&mut runtime, &mut state, &observations, &events[0]);
        assert!(matches!(refused.outcome.refusal(), Some(DecisionRefusal::StandingOrder(_))));
        let refusal = refused.outcome.refusal().unwrap();
        assert_eq!((refusal.code(), refusal.exit_code()), (711, 3));
        assert!(refused.generated.is_empty());
        assert_eq!(runtime.orders().evaluator_digest(), orders_before);
        assert!(runtime.control().direct.is_empty());
        assert!(runtime.control().automatic.is_empty());
        let accepted = execute(&mut runtime, &mut state, &observations, &events[1]);
        assert!(accepted.outcome.is_applied());
        assert_eq!(accepted.generated.len(), if then_order { 2 } else { 0 });
    }
}

#[test]
fn nonowner_revoke_is_refused_before_claims_and_leaves_the_policy_active() {
    let materials = native::Materials::new();
    let mut observations = timeline();
    let mut runtime = runtime(1, Control::default());
    let mut state = physical_at(&materials, 0);
    let mut owned = order("scheduler-owned");
    owned.seat = other();
    install_at_zero(&mut runtime, &mut state, &observations, owned);
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let attack = queue(
        &mut runtime, &observations, &owner(), HOUR, HOUR,
        vec![NativeCommand::Order(StandingOrderOp::Revoke {
            id: order_id("scheduler-owned"), reason: "not the owner".into(),
        })],
    );
    let legitimate = queue(
        &mut runtime, &observations, &other(), HOUR, HOUR, vec![direct(3)],
    );
    let orders_before = runtime.orders().evaluator_digest();
    let denied = execute(&mut runtime, &mut state, &observations, &attack[0]);
    let refusal = denied.outcome.refusal().unwrap();
    assert_eq!((refusal.code(), refusal.exit_code()), (702, 2));
    assert!(denied.generated.is_empty());
    assert_eq!(runtime.orders().evaluator_digest(), orders_before);
    assert!(execute(&mut runtime, &mut state, &observations, &legitimate[0]).outcome.is_applied());
    assert_eq!(runtime.control().direct, vec![3]);

    let later = HOUR + HOUR / 2;
    observations.advance_to(SimTimeNs(later)).unwrap();
    state = physical_at(&materials, later);
    let tick = runtime.execution_event(scope(), SimTimeNs(later)).unwrap();
    let automated = handle(&mut runtime, &mut state, &observations, &tick);
    assert_eq!(automated.outcome.action_kind(), Some(OrderActionKind::Rule { index: 0 }));
    assert_eq!(automated.outcome.order(), Some(&order_id("scheduler-owned")));
}

#[test]
fn order_commands_cannot_cite_a_revision_released_after_their_issued_wake() {
    let materials = native::Materials::new();
    let mut observations = timeline();
    let mut runtime = runtime(2, Control::default());
    let wake = runtime.issue_wake(&observations, &owner(), SimTimeNs(0)).unwrap();
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    let query = AsOf::at(TimeAxis::Sim(world()), SimTimeNs(HOUR)).unwrap();
    let later = observations.observe(&owner(), &query).unwrap().citations()[0].clone();
    assert_eq!(later.key.revision, 1);
    let value = order("late-citation");
    let events = runtime.queue_batch(
        &owner(), wake.id(), SimTimeNs(HOUR),
        vec![
            DecisionRequest { action: install(value.clone()), citations: vec![later] },
            request(install(value)),
        ],
    ).unwrap();
    let mut state = physical_at(&materials, HOUR);
    let denied = execute(&mut runtime, &mut state, &observations, &events[0]);
    assert_eq!(denied.outcome.refusal(), Some(&DecisionRefusal::InvalidCitation));
    assert!(denied.generated.is_empty());
    let accepted = execute(&mut runtime, &mut state, &observations, &events[1]);
    assert!(accepted.outcome.is_applied());
    assert_eq!(accepted.generated.len(), 2);
}

#[test]
fn replacement_ignores_old_expiry_and_automatic_execution_does_not_claim_class_nine() {
    let materials = native::Materials::new();
    let mut observations = timeline();
    let mut runtime = runtime(1, Control::default());
    let mut state = physical_at(&materials, 0);
    let installed = install_at_zero(
        &mut runtime, &mut state, &observations, order("original"),
    );
    let old_expiry = installed.generated.iter()
        .find(|event| event.key().t == SimTimeNs(2 * HOUR)).unwrap().clone();
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let mut next = order("replacement");
    next.expires = SimTimeNs(3 * HOUR);
    let events = queue(
        &mut runtime, &observations, &owner(), HOUR, HOUR,
        vec![NativeCommand::Order(StandingOrderOp::Replace {
            supersedes: order_id("original"), next,
        })],
    );
    let replaced = execute(&mut runtime, &mut state, &observations, &events[0]);
    assert!(replaced.outcome.is_applied());
    assert_eq!(replaced.order_outcome.as_ref().unwrap().status(), OrderStatus::Replaced);
    assert_eq!(replaced.generated.len(), 2);

    observations.advance_to(SimTimeNs(2 * HOUR)).unwrap();
    state = physical_at(&materials, 2 * HOUR);
    let expired = handle(&mut runtime, &mut state, &observations, &old_expiry);
    assert_eq!(expired.outcome.status(), OrderStatus::Ignored);
    assert!(expired.generated.is_empty());
    let tick = runtime.execution_event(scope(), SimTimeNs(2 * HOUR)).unwrap();
    assert_eq!(tick.key().class, PriorityClass::Execute);
    let automated = handle(&mut runtime, &mut state, &observations, &tick);
    assert_eq!(automated.outcome.order(), Some(&order_id("replacement")));
    assert_eq!(automated.outcome.action_kind(), Some(OrderActionKind::Rule { index: 0 }));
    let direct = queue(
        &mut runtime, &observations, &owner(), 2 * HOUR, 2 * HOUR, vec![direct(8)],
    );
    assert!(execute(&mut runtime, &mut state, &observations, &direct[0]).outcome.is_applied());
    assert_eq!(runtime.control().automatic, vec![(RULE, 1)]);
    assert_eq!(runtime.control().direct, vec![8]);
}

#[test]
fn delayed_replace_rechecks_ownership_and_existence_after_class_one_expiry() {
    let materials = native::Materials::new();
    let mut observations = timeline();
    let mut runtime = runtime(1, Control::default());
    let mut state = physical_at(&materials, 0);
    let installed = install_at_zero(
        &mut runtime, &mut state, &observations, order("expires-before-apply"),
    );
    let expiry = installed.generated.iter()
        .find(|event| event.key().t == SimTimeNs(2 * HOUR)).unwrap().clone();
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    let mut next = order("cannot-resurrect");
    next.expires = SimTimeNs(3 * HOUR);
    let delayed = queue(
        &mut runtime, &observations, &owner(), HOUR, 2 * HOUR,
        vec![NativeCommand::Order(StandingOrderOp::Replace {
            supersedes: order_id("expires-before-apply"), next,
        })],
    );
    state = physical_at(&materials, 2 * HOUR);
    // Class 1 does not read the not-yet-released observation boundary.
    let expired = handle(&mut runtime, &mut state, &observations, &expiry);
    assert_eq!(expired.outcome.status(), OrderStatus::Expired);
    assert_eq!(expired.generated.len(), 1);
    observations.advance_to(SimTimeNs(2 * HOUR)).unwrap();
    let fallback = handle(&mut runtime, &mut state, &observations, &expired.generated[0]);
    assert_eq!(fallback.outcome.action_kind(), Some(OrderActionKind::Fallback));
    let orders_after_expiry = runtime.orders().evaluator_digest();
    let denied = execute(&mut runtime, &mut state, &observations, &delayed[0]);
    let refusal = denied.outcome.refusal().unwrap();
    assert_eq!((refusal.code(), refusal.exit_code()), (702, 2));
    assert!(denied.generated.is_empty());
    assert_eq!(runtime.orders().evaluator_digest(), orders_after_expiry);
    assert_eq!(runtime.control().automatic, vec![(FALLBACK, 2)]);
}

#[test]
fn a_raw_order_operation_cannot_bypass_the_issued_batch() {
    let observations = timeline();
    let mut runtime = runtime(1, Control::default());
    let raw = runtime.orders().operation_event(
        SimTimeNs(0), &owner(), 0, StandingOrderOp::Install(order("bypass-attempt")),
    ).unwrap();
    let materials = native::Materials::new();
    let mut state = physical_at(&materials, 0);
    let before = (runtime.evaluator_digest(), state.digest(), state.head());
    assert!(matches!(runtime.handle_order_event(
        &mut state, &observations, raw.key(), raw.within(), raw.payload(), &mut native::Meter(10_000),
    ), Err(OrderError::InvalidEvent)));
    assert_eq!((runtime.evaluator_digest(), state.digest(), state.head()), before);
    let admitted = install_at_zero(
        &mut runtime, &mut state, &observations, order("bypass-attempt"),
    );
    assert_eq!(admitted.generated.len(), 2);
}

#[test]
fn fatal_or_budget_stopped_revoke_rolls_back_physical_control_and_order_state_on_each_retry() {
    let materials = native::Materials::new();
    for stop in [false, true] {
        let mut observations = timeline();
        let mut runtime = runtime(1, Control {
            fail_fallback: !stop, stop_fallback: stop, physical_fallback: true,
            ..Control::default()
        });
        let mut state = physical_at(&materials, 0);
        install_at_zero(&mut runtime, &mut state, &observations, order("retryable-revoke"));
        observations.advance_to(SimTimeNs(HOUR)).unwrap();
        state = physical_at(&materials, HOUR);
        let queued = queue(
            &mut runtime, &observations, &owner(), HOUR, HOUR,
            vec![NativeCommand::Order(StandingOrderOp::Revoke {
                id: order_id("retryable-revoke"), reason: "exercise rollback".into(),
            })],
        );
        let before = (
            runtime.evaluator_digest(), runtime.orders().evaluator_digest(),
            runtime.control().identity(), state.digest(), state.head(),
        );
        let mut meter = native::Meter(10_000);
        for _ in 0..2 {
            let work_before = meter.0;
            let result = runtime.execute(
                &mut state, &observations, queued[0].key(), queued[0].within(),
                queued[0].payload(), &mut meter,
            );
            match result {
                Err(DecisionError::WorkStopped(Stop::Budget)) if stop => {}
                Err(DecisionError::Adapter(CommandError::Order(OrderError::Adapter(
                    "fallback failed after native mutation",
                )))) if !stop => {}
                Err(error) => panic!("unexpected failure before the scripted stop: {error:?}"),
                Ok(_) => panic!("a failed fallback must stop the candidate"),
            }
            assert_eq!((
                runtime.evaluator_digest(), runtime.orders().evaluator_digest(),
                runtime.control().identity(), state.digest(), state.head(),
            ), before);
            assert_eq!(
                state.farm().tank(&native::tank(3)).unwrap().availability(),
                TankAvailability::InService,
            );
            assert!(runtime.control().automatic.is_empty());
            assert!(runtime.orders().notices(&owner()).is_empty());
            assert!(meter.0 < work_before, "failed attempts do not refund charged native work");
        }
    }
}

#[test]
fn refused_direct_mutation_cannot_leak_control_or_prevent_a_later_order_installation() {
    let materials = native::Materials::new();
    let observations = timeline();
    let mut runtime = runtime(2, Control { refuse_direct: true, ..Control::default() });
    let mut state = physical_at(&materials, 0);
    let events = queue(
        &mut runtime, &observations, &owner(), 0, 0,
        vec![direct(42), install(order("after-direct-refusal"))],
    );
    let control_before = runtime.control().identity();
    let physical_before = (state.digest(), state.head());
    let refused = execute(&mut runtime, &mut state, &observations, &events[0]);
    assert_eq!(refused.outcome.refusal(), Some(&DecisionRefusal::HardRequirementBreach));
    assert_eq!(runtime.control().identity(), control_before);
    assert!(runtime.control().direct.is_empty());
    assert_eq!((state.digest(), state.head()), physical_before);
    assert!(refused.generated.is_empty());
    let installed = execute(&mut runtime, &mut state, &observations, &events[1]);
    assert!(installed.outcome.is_applied());
    assert_eq!(installed.order_outcome.as_ref().unwrap().status(), OrderStatus::Installed);
    assert_eq!(installed.generated.len(), 2);
    assert_eq!(runtime.control().identity(), control_before);
}

#[test]
fn blocked_revoke_still_accepts_the_control_change_and_reserves_its_shared_claim() {
    let materials = native::Materials::new();
    let mut observations = timeline();
    let mut runtime = runtime(2, Control {
        refuse_fallback: true, refuse_reference: true, ..Control::default()
    });
    let mut state = physical_at(&materials, 0);
    install_at_zero(
        &mut runtime, &mut state, &observations, order("blocked-revocation"),
    );
    observations.advance_to(SimTimeNs(HOUR)).unwrap();
    state = physical_at(&materials, HOUR);
    let events = queue(
        &mut runtime, &observations, &owner(), HOUR, HOUR,
        vec![
            NativeCommand::Order(StandingOrderOp::Revoke {
                id: order_id("blocked-revocation"), reason: "owner revocation".into(),
            }),
            direct(9),
        ],
    );
    let physical_before = (state.digest(), state.head());
    let control_before = runtime.control().identity();
    let revoked = execute(&mut runtime, &mut state, &observations, &events[0]);
    assert!(revoked.outcome.is_applied());
    assert!(revoked.outcome.refusal().is_none());
    let outcome = revoked.order_outcome.as_ref().unwrap();
    assert_eq!(outcome.status(), OrderStatus::Revoked);
    assert!(outcome.is_blocked());
    assert!(outcome.action_kind().is_none());
    assert!(outcome.refusal().is_none());
    assert!(runtime.orders().is_blocked(scope()));
    assert!(revoked.generated.is_empty());
    assert_eq!((state.digest(), state.head()), physical_before);
    assert_eq!(runtime.control().identity(), control_before);
    assert!(runtime.control().automatic.is_empty());
    assert!(runtime.orders().notices(&owner()).iter().any(|notice|
        notice.kind() == OrderNoticeKind::FallbackFired { infeasible: true }));
    assert!(runtime.orders().notices(&other()).is_empty());
    let later = execute(&mut runtime, &mut state, &observations, &events[1]);
    assert_eq!(later.outcome.refusal(), Some(&DecisionRefusal::SameTickConflict {
        winner: events[0].payload().identity().clone(), at: SimTimeNs(HOUR),
    }));
    assert_eq!(runtime.control().identity(), control_before);
}


