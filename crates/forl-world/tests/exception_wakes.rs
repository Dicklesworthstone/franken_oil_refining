//! Exception notices become native owner wakes without bypassing wake budgets.
//! These cases exercise real publication, Class-7 controls and Class-9 input.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/ordered_dispatch.rs"]
mod fixture;

use fixture::{
    ANNOUNCED_RELEASE, Command, Driver, DriverError, Event, FG_PER_GRAM, HOUR_NS,
    Materials, Meter, Scenario, Submission, SubmissionError, channel, generous_budget,
    order, order_id, simulation_with_wake_budget, tank,
};
use forl_clock::{PriorityClass, QueueError, ScheduledEvent};
use forl_flowsheet::network::WorkMeter;
use forl_gym_contract::observation_types::{
    Digest32, Encoder, KnowledgeState, SimDurationNs, SimTimeNs,
};
use forl_gym_contract::policy::{StandingOrder, StandingOrderOp};
use forl_tankage::TankAvailability;
use forl_world::{OperationalState, SettlementResult};
use forl_world::commands::NativeCommand;
use forl_world::decisions::{DecisionRequest, WakeContext};
use forl_world::orders::{OrderActionKind, OrderNoticeKind, OrderStatus};
use forl_world::scheduling::{
    AdvanceError, AdvanceReport, EventOutcome, InputAdmissionError, OperationalDriver,
    OperationalInput, OperationalSimulation, WakeAdvanceStop,
};

type Action = NativeCommand<Command>;

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    at: SimTimeNs,
    simulation: Digest32,
    history: Digest32,
    driver: Digest32,
    queue: Digest32,
    clocks: Digest32,
    physical: Digest32,
    physical_history: Digest32,
    intervals: u64,
    product_fg: u128,
    availability: TankAvailability,
}

fn checkpoint<'world, D: OperationalDriver<'world>>(
    world: &OperationalSimulation<'world, D>,
) -> Checkpoint {
    let product = world.state().farm().tank(&tank(3)).unwrap();
    Checkpoint {
        at: world.now(), simulation: world.digest(), history: world.head(),
        driver: world.driver().digest(), queue: world.queue().digest(),
        clocks: world.clocks().digest(), physical: world.state().digest(),
        physical_history: world.state().head(), intervals: world.state().settled_intervals(),
        product_fg: product.mass_fg(), availability: product.availability(),
    }
}

fn classes<E>(report: &AdvanceReport<E>) -> Vec<PriorityClass> {
    report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .map(|event| event.key.class).collect()
}

fn advance_wake<'world, D>(
    world: &mut OperationalSimulation<'world, D>,
    at: SimTimeNs,
) -> AdvanceReport<D::Error>
where
    D: OperationalDriver<'world>,
    D::Error: std::fmt::Debug,
{
    let report = world.advance_to_wake_boundary(at, generous_budget(), &mut Meter(10_000));
    assert!(report.advance.halt.is_none(), "{:?}", report.advance.halt);
    assert_eq!(report.reason, Some(WakeAdvanceStop::Wake { at }));
    assert_eq!(world.now(), at);
    report.advance
}

fn apply_now<'world, D>(
    world: &mut OperationalSimulation<'world, D>,
) -> AdvanceReport<D::Error>
where
    D: OperationalDriver<'world>,
    D::Error: std::fmt::Debug,
{
    let report = world.advance_until(world.now(), generous_budget(), &mut Meter(10_000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert!(report.boundaries.iter().all(|boundary| boundary.interval.is_none()));
    report
}

fn submission(wake: &WakeContext, actions: Vec<Action>, acknowledgements: Vec<Digest32>) -> Submission {
    Submission {
        seat: wake.seat().clone(), wake: wake.id(), acknowledgements,
        requests: actions.into_iter().map(|action|
            DecisionRequest { action, citations: Vec::new() }).collect(),
    }
}

fn install_at_zero<'world>(
    world: &mut OperationalSimulation<'world, Driver<'world>>,
    policy: StandingOrder,
) {
    advance_wake(world, SimTimeNs(0));
    let input = submission(world.driver().pending_wake().unwrap(),
        vec![NativeCommand::Order(StandingOrderOp::Install(policy))], Vec::new());
    world.admit_input(input, &mut Meter(10_000)).unwrap();
    apply_now(world);
    assert_eq!(world.driver().outcomes().last().unwrap().status(), OrderStatus::Installed);
}

fn acknowledge_and_abstain<'world>(world: &mut OperationalSimulation<'world, Driver<'world>>) {
    let ids = world.driver().mandatory_notices().iter().map(|notice| notice.id()).collect();
    let input = submission(world.driver().pending_wake().unwrap(), vec![NativeCommand::Abstain], ids);
    world.admit_input(input, &mut Meter(10_000)).unwrap();
    apply_now(world);
}

fn exhausted_fallback<'world>(materials: &'world Materials)
    -> OperationalSimulation<'world, Driver<'world>>
{
    let mut world = simulation_with_wake_budget(
        materials, Scenario::FallbackInfeasible, false, 1, vec![SimTimeNs(0)], true,
    );
    install_at_zero(&mut world, order(Scenario::FallbackInfeasible));
    advance_wake(&mut world, SimTimeNs(HOUR_NS));
    acknowledge_and_abstain(&mut world);
    advance_wake(&mut world, ANNOUNCED_RELEASE);
    assert!(world.driver().is_blocked());
    assert_eq!(world.driver().wake_budget_used(), 1);
    world
}

#[test]
fn clock_and_renewal_causes_share_one_native_wake_and_one_economic_credit() {
    let materials = Materials::new();
    let mut snapshots = Vec::new();
    for reverse in [false, true] {
        let mut world = simulation_with_wake_budget(
            &materials, Scenario::OnTime, reverse, 2,
            vec![SimTimeNs(0), SimTimeNs(HOUR_NS), ANNOUNCED_RELEASE], false,
        );
        let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(10_000));
        assert!(report.is_complete(), "{:?}", report.halt);
        let first_hour = report.boundaries.iter().find(|boundary|
            boundary.events.iter().any(|event| event.key.t == SimTimeNs(HOUR_NS))
        ).unwrap();
        assert_eq!(first_hour.events.iter().filter(|event|
            event.key.class == PriorityClass::Wake).count(), 1);
        assert_eq!(world.driver().wake_deliveries().len(), 2);
        assert_eq!(world.driver().wake_budget_used(), 2);
        let delivery = world.driver().wake_deliveries().last().unwrap();
        assert_eq!(delivery.at(), SimTimeNs(HOUR_NS));
        assert_eq!(delivery.ordinary_causes().len(), 1, "the existing clock is the sole economic cause");
        assert!(delivery.notices().iter().any(|notice| notice.kind() == OrderNoticeKind::Expiring));
        assert_eq!(world.driver().wake_action_counts(), &[0, 1], "native fallback precedes its owner's wake");
        snapshots.push(checkpoint(&world));
    }
    assert_eq!(snapshots[0], snapshots[1], "producer insertion order cannot change coalesced delivery");
}

#[test]
fn expiry_between_clock_ticks_publishes_and_delivers_after_the_budget_is_spent() {
    let materials = Materials::new();
    let mut world = simulation_with_wake_budget(
        &materials, Scenario::External, false, 1, vec![SimTimeNs(0)], true,
    );
    let expires = SimTimeNs(HOUR_NS + HOUR_NS / 2);
    let mut policy = order(Scenario::External);
    policy.expires = expires;
    policy.renew_lead_ns = SimDurationNs(HOUR_NS / 2);
    install_at_zero(&mut world, policy);
    // The only clock was at zero. Renewal nevertheless produces its own wake.
    advance_wake(&mut world, SimTimeNs(HOUR_NS));
    acknowledge_and_abstain(&mut world);
    let report = advance_wake(&mut world, expires);
    let classes = classes(&report);
    let index = |class| classes.iter().position(|found| *found == class).unwrap();
    assert!(index(PriorityClass::Expire) < index(PriorityClass::Release));
    assert!(index(PriorityClass::Release) < index(PriorityClass::Execute));
    assert!(index(PriorityClass::Execute) < index(PriorityClass::Wake));
    assert_eq!(classes.iter().filter(|class| **class == PriorityClass::Wake).count(), 1);
    let pending = world.driver().pending_wake().unwrap();
    assert_eq!(pending.at(), expires);
    assert_eq!(pending.snapshot().query().available_through(), expires);
    let sample = pending.snapshot().channels().iter().find(|(id, _)| id == &channel()).unwrap();
    assert!(matches!(&sample.1.state, KnowledgeState::Pending { .. }));
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 771 * FG_PER_GRAM);
    assert_eq!(world.driver().wake_budget_used(), 1, "mandatory delivery never spends an ordinary credit");
    assert!(world.driver().mandatory_notices().iter().any(|notice|
        notice.at() == expires && notice.kind() == OrderNoticeKind::Expired));
    assert!(world.driver().outcomes().iter().any(|outcome|
        outcome.at() == expires && outcome.action_kind() == Some(OrderActionKind::Fallback)));
    assert!(!world.driver().outcomes().iter().any(|outcome|
        outcome.at() == expires && matches!(outcome.action_kind(), Some(OrderActionKind::Rule { .. }))));
    acknowledge_and_abstain(&mut world);
    assert!(world.driver().mandatory_notices().is_empty());
}

#[test]
fn exhausted_budget_delivers_infeasible_fallback_but_cannot_enable_economic_moves() {
    let materials = Materials::new();
    let mut world = exhausted_fallback(&materials);
    let notices = world.driver().mandatory_notices();
    assert!(notices.iter().any(|notice| matches!(notice.kind(),
        OrderNoticeKind::FallbackFired { infeasible: true })));
    let delivery = world.driver().wake_deliveries().last().unwrap();
    assert!(delivery.budget_exhausted());
    assert!(!delivery.access().unwrap().economic_allowed());
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::OutOfService);
    let checks = world.driver().accepted_checks();
    let native_before = (world.state().digest(), world.state().head());
    let input = submission(world.driver().pending_wake().unwrap(), vec![
        NativeCommand::Direct(Command::SetReceiving(true)),
        NativeCommand::Order(StandingOrderOp::Revoke { id: order_id(), reason: "attempted budget bypass".into() }),
        NativeCommand::Abstain,
    ], notices.iter().map(|notice| notice.id()).collect());
    world.admit_input(input, &mut Meter(10_000)).unwrap();
    let applied = apply_now(&mut world);
    assert_eq!(classes(&applied), [PriorityClass::ApplyMove; 3]);
    let outcomes = world.driver().command_outcomes();
    let tail = &outcomes[outcomes.len() - 3..];
    for denied in &tail[..2] {
        assert!(!denied.is_applied());
        let refusal = denied.refusal().unwrap();
        assert_eq!((refusal.code(), refusal.exit_code()), (710, 4));
    }
    assert!(tail[2].is_applied());
    assert_eq!(world.driver().accepted_checks(), checks, "denied moves and abstention call no native control");
    assert_eq!((world.state().digest(), world.state().head()), native_before);
    assert!(world.driver().mandatory_notices().is_empty());
    assert!(world.driver().is_blocked(), "acknowledging delivery is not a physical recovery action");
    assert_eq!(world.driver().wake_budget_used(), 1);
}

#[test]
fn class_nine_notices_can_be_acknowledged_immediately_without_a_retrograde_wake() {
    let materials = Materials::new();
    let mut world = simulation_with_wake_budget(
        &materials, Scenario::External, false, 2,
        vec![SimTimeNs(0), SimTimeNs(HOUR_NS)], true,
    );
    install_at_zero(&mut world, order(Scenario::External));
    advance_wake(&mut world, SimTimeNs(HOUR_NS));
    let issued = world.driver().pending_wake().unwrap().clone();
    let renewal_ids = world.driver().mandatory_notices().iter().map(|notice| notice.id()).collect();
    let input = submission(&issued, vec![NativeCommand::Order(StandingOrderOp::Revoke {
        id: order_id(), reason: "owner revocation at accepted wake".into(),
    })], renewal_ids);
    world.admit_input(input, &mut Meter(10_000)).unwrap();
    let applied = apply_now(&mut world);
    assert_eq!(classes(&applied), [PriorityClass::ApplyMove]);
    assert!(world.driver().pending_wake().is_none());
    assert_eq!(world.driver().wake_deliveries().len(), 2);
    let notices = world.driver().mandatory_notices();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].kind(), OrderNoticeKind::Revoked);
    assert_eq!(notices[0].at(), SimTimeNs(HOUR_NS));
    assert!(world.queue().peek().is_none_or(|event| event.key().t > SimTimeNs(HOUR_NS)));

    let before = checkpoint(&world);
    let unknown = Digest32::of("forl.exception-wake.unknown-ack.v1", b"unknown");
    let invalid = submission(&issued, Vec::new(), vec![unknown]);
    assert!(matches!(world.admit_input(invalid, &mut Meter(10_000)),
        Err(InputAdmissionError::Driver(SubmissionError::InvalidAcknowledgement))));
    assert_eq!(checkpoint(&world), before);
    let acknowledged = submission(&issued, Vec::new(), vec![notices[0].id()]);
    world.admit_input(acknowledged, &mut Meter(10_000)).unwrap();
    assert!(world.driver().mandatory_notices().is_empty());
    assert_eq!(world.now(), SimTimeNs(HOUR_NS));
    assert_eq!(world.queue().digest(), before.queue);
    assert_eq!(world.state().digest(), before.physical);
    assert_eq!(world.state().head(), before.physical_history);
    assert_eq!(world.driver().wake_budget_used(), 2);
    assert!(world.driver().pending_wake().is_none());
}

#[allow(dead_code, reason = "a failing test prints the field")]
#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Debug)]
enum FaultError {
    Inner(DriverError),
    AfterWake,
}

#[derive(Clone)]
struct FaultDriver<'world> {
    inner: Driver<'world>,
    reject_wake_at: Option<SimTimeNs>,
    admissions: u64,
}

struct FaultInput {
    submission: Submission,
    duplicate: bool,
}

impl<'world> OperationalDriver<'world> for FaultDriver<'world> {
    type Event = Event;
    type Error = FaultError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.inner.digest().as_bytes());
        match self.reject_wake_at {
            None => out.field(&[0]),
            Some(at) => { out.field(&[1]); out.field(&at.0.to_le_bytes()); }
        }
        out.field(&self.admissions.to_le_bytes());
        Digest32::of("forl.exception-wake.fault-driver.v1", &out.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'world>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.inner.next_interval_boundary(state, meter).map_err(FaultError::Inner)
    }

    fn settle_interval(
        &mut self, state: &mut OperationalState<'world>, end: SimTimeNs, meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        self.inner.settle_interval(state, end, meter).map_err(FaultError::Inner)
    }

    fn handle_event(
        &mut self, state: &mut OperationalState<'world>, event: &ScheduledEvent<Event>, meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Event>, Self::Error> {
        let result = self.inner.handle_event(state, event, meter).map_err(FaultError::Inner)?;
        if self.reject_wake_at == Some(event.key().t) && matches!(event.payload(), Event::Wake(_)) {
            return Err(FaultError::AfterWake);
        }
        Ok(result)
    }
}

impl<'world> OperationalInput<'world> for FaultDriver<'world> {
    type Input = FaultInput;
    type InputError = SubmissionError;

    fn admit_input(
        &mut self, state: &OperationalState<'world>, input: FaultInput, meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event>>, Self::InputError> {
        let mut events = self.inner.admit_input(state, input.submission, meter)?;
        self.admissions += 1;
        if input.duplicate { events.push(events[0].clone()); }
        Ok(events)
    }
}

fn fault_simulation<'world>(
    materials: &'world Materials, external: bool, budget: u32, reject_wake_at: Option<SimTimeNs>,
) -> OperationalSimulation<'world, FaultDriver<'world>> {
    let base = simulation_with_wake_budget(
        materials, Scenario::OnTime, false, budget,
        vec![SimTimeNs(0), SimTimeNs(HOUR_NS)], external,
    );
    let mut pending = base.queue().clone();
    let mut events = Vec::new();
    while let Some(event) = pending.peek().cloned() {
        pending.acknowledge(event.key(), event.payload_digest()).unwrap();
        events.push(event);
    }
    OperationalSimulation::new(
        base.state().clone(),
        FaultDriver { inner: base.driver().clone(), reject_wake_at, admissions: 0 },
        base.queue().priority_order().clone(), base.clocks().clone(), events,
    ).unwrap()
}

#[test]
fn late_queue_failure_discards_acknowledgement_and_restores_the_exact_pending_wake() {
    let materials = Materials::new();
    let mut world = fault_simulation(&materials, true, 1, None);
    advance_wake(&mut world, SimTimeNs(0));
    let input = submission(world.driver().inner.pending_wake().unwrap(),
        vec![NativeCommand::Order(StandingOrderOp::Install(order(Scenario::OnTime)))], Vec::new());
    world.admit_input(FaultInput { submission: input, duplicate: false }, &mut Meter(10_000)).unwrap();
    apply_now(&mut world);
    advance_wake(&mut world, SimTimeNs(HOUR_NS));
    let notices = world.driver().inner.mandatory_notices();
    assert!(!notices.is_empty());
    let input = submission(world.driver().inner.pending_wake().unwrap(), vec![NativeCommand::Abstain],
        notices.iter().map(|notice| notice.id()).collect());
    let before = checkpoint(&world);
    let router = world.driver().inner.wake_runtime_digest();
    let mut meter = Meter(10_000);
    let failed = world.admit_input(FaultInput { submission: input.clone(), duplicate: true }, &mut meter);
    assert!(matches!(failed, Err(InputAdmissionError::Queue(QueueError::DuplicateId(_)))));
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().inner.wake_runtime_digest(), router);
    assert_eq!(world.driver().inner.mandatory_notices(), notices);
    assert_eq!(world.driver().inner.pending_wake().unwrap().id(), input.wake);
    assert_eq!(world.driver().inner.wake_budget_used(), 1);
    assert!(meter.0 < 10_000, "discarding admission must not refund attempted work");
    world.admit_input(FaultInput { submission: input, duplicate: false }, &mut meter).unwrap();
    apply_now(&mut world);
    assert!(world.driver().inner.mandatory_notices().is_empty());
    assert!(world.driver().inner.pending_wake().is_none());
}

#[test]
fn a_failure_after_tentative_wake_rolls_back_budget_notices_and_native_production() {
    let materials = Materials::new();
    let mut world = fault_simulation(&materials, false, 2, Some(SimTimeNs(HOUR_NS)));
    let installed = world.advance_until(SimTimeNs(0), generous_budget(), &mut Meter(10_000));
    assert!(installed.is_complete(), "{:?}", installed.halt);
    assert_eq!(world.driver().inner.wake_budget_used(), 1);
    let before = checkpoint(&world);
    let router = world.driver().inner.wake_runtime_digest();
    let mut meter = Meter(10_000);
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
    assert!(matches!(report.halt, Some(AdvanceError::Driver {
        event: Some(event), source: FaultError::AfterWake, ..
    }) if event.class == PriorityClass::Wake));
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().inner.wake_runtime_digest(), router);
    assert_eq!(world.driver().inner.wake_budget_used(), 1);
    assert!(world.driver().inner.mandatory_notices().is_empty());
    assert_eq!(world.driver().inner.wake_deliveries().len(), 1);
    assert!(meter.0 < 10_000);
}

#[test]
fn snapshot_forks_and_restore_preserve_exhausted_permissions_and_unacknowledged_notices() {
    let materials = Materials::new();
    let original = exhausted_fallback(&materials);
    let before = checkpoint(&original);
    let saved = original.snapshot();
    let wake = original.driver().pending_wake().unwrap();
    let notices = original.driver().mandatory_notices();
    let acknowledge = submission(wake, vec![NativeCommand::Abstain],
        notices.iter().map(|notice| notice.id()).collect());
    let attempt = submission(wake, vec![
        NativeCommand::Direct(Command::SetReceiving(true)), NativeCommand::Abstain,
    ], Vec::new());
    let mut left = saved.fork().unwrap();
    let mut right = saved.fork().unwrap();
    let mut meter = Meter(10_000);
    left.admit_input(acknowledge, &mut meter).unwrap();
    apply_now(&mut left);
    let accepted = right.admit_input(attempt.clone(), &mut Meter(10_000)).unwrap();
    let applied = apply_now(&mut right);
    assert!(left.driver().mandatory_notices().is_empty());
    assert_eq!(right.driver().mandatory_notices(), notices);
    let denied = &right.driver().command_outcomes()[right.driver().command_outcomes().len() - 2];
    assert_eq!(denied.refusal().unwrap().code(), 710);
    assert_eq!(checkpoint(&original), before);
    assert!(left.driver().is_blocked());
    assert!(right.driver().is_blocked());

    let remaining = meter.0;
    left.restore(&saved).unwrap();
    assert_eq!(meter.0, remaining);
    assert_eq!(checkpoint(&left), before);
    assert_eq!(left.driver().mandatory_notices(), notices);
    assert_eq!(left.driver().pending_wake().unwrap().id(), wake.id());
    let replayed = left.admit_input(attempt, &mut meter).unwrap();
    let replayed_apply = apply_now(&mut left);
    assert_eq!(replayed.digest(), accepted.digest());
    assert_eq!(replayed_apply.boundaries[0].receipt.digest(), applied.boundaries[0].receipt.digest());
    assert_eq!(checkpoint(&left), checkpoint(&right));
}
