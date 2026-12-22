//! External decisions resume the real native simulation at its accepted wake.
//! Admission, application and failed queue insertion have separate transactions.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/ordered_dispatch.rs"]
mod fixture;

use fixture::{
    ANNOUNCED_RELEASE, Command, Driver, DriverError, Event, FG_PER_GRAM, HOUR_NS,
    Materials, Meter, Scenario, Submission, SubmissionError, channel, generous_budget,
    order, order_id, planner, publication, simulation, tank,
};
use forl_clock::{PriorityClass, QueueError, ScheduledEvent};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{
    Digest32, Encoder, KnowledgeState, SeatId, SimTimeNs,
};
use forl_gym_contract::policy::StandingOrderOp;
use forl_tankage::TankAvailability;
use forl_world::{OperationalState, SettlementResult};
use forl_world::commands::NativeCommand;
use forl_world::decisions::{DecisionAdmissionError, DecisionRequest, WakeContext};
use forl_world::orders::OrderStatus;
use forl_world::scheduling::{
    AdvanceError, AdvanceReport, EventOutcome, InputAdmissionError, OperationalDriver,
    OperationalInput, OperationalSimulation, WakeAdvanceStop,
};

type Action = NativeCommand<Command>;

#[derive(Debug, PartialEq, Eq)]
struct Physical {
    at: SimTimeNs,
    state: Digest32,
    head: Digest32,
    intervals: u64,
    product_fg: u128,
    availability: TankAvailability,
}

fn physical<'world, D: OperationalDriver<'world>>(
    world: &OperationalSimulation<'world, D>,
) -> Physical {
    let product = world.state().farm().tank(&tank(3)).unwrap();
    Physical {
        at: world.now(),
        state: world.state().digest(),
        head: world.state().head(),
        intervals: world.state().settled_intervals(),
        product_fg: product.mass_fg(),
        availability: product.availability(),
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    physical: Physical,
    simulation: Digest32,
    history: Digest32,
    queue: Digest32,
    clocks: Digest32,
    driver: Digest32,
}

fn checkpoint<'world, D: OperationalDriver<'world>>(
    world: &OperationalSimulation<'world, D>,
) -> Checkpoint {
    Checkpoint {
        physical: physical(world),
        simulation: world.digest(),
        history: world.head(),
        queue: world.queue().digest(),
        clocks: world.clocks().digest(),
        driver: world.driver().digest(),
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
    let report = world.advance_to_wake_boundary(
        ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000),
    );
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
    let at = world.now();
    let report = world.advance_until(at, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert!(report.boundaries.iter().all(|boundary| boundary.interval.is_none()));
    report
}

fn install() -> Action { NativeCommand::Order(StandingOrderOp::Install(order(Scenario::External))) }
fn abstain() -> Action { NativeCommand::Direct(Command::Abstain) }
fn shutdown() -> Action { NativeCommand::Direct(Command::SetReceiving(false)) }
fn revoke() -> Action {
    NativeCommand::Order(StandingOrderOp::Revoke {
        id: order_id(), reason: "external owner response".into(),
    })
}

fn submission(wake: &WakeContext, actions: Vec<Action>) -> Submission {
    Submission {
        seat: wake.seat().clone(),
        wake: wake.id(),
        requests: actions.into_iter().map(|action|
            DecisionRequest { action, citations: Vec::new() }).collect(),
        acknowledgements: Vec::new(),
    }
}

fn install_at_zero<'world>(world: &mut OperationalSimulation<'world, Driver<'world>>) {
    let wake = advance_wake(world, SimTimeNs(0));
    assert_eq!(classes(&wake), [PriorityClass::Wake]);
    let input = submission(world.driver().pending_wake().unwrap(), vec![install()]);
    world.admit_input(input, &mut Meter(1000)).unwrap();
    let applied = apply_now(world);
    assert_eq!(classes(&applied), [PriorityClass::ApplyMove]);
    assert!(world.driver().pending_wake().is_none());
    assert_eq!(world.driver().outcomes().last().unwrap().status(), OrderStatus::Installed);
}

#[test]
fn external_wake_submission_and_class_nine_application_are_distinct_boundaries() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::External, false);
    let first = advance_wake(&mut world, SimTimeNs(0));
    assert_eq!(classes(&first), [PriorityClass::Wake]);
    assert!(world.driver().command_outcomes().is_empty());
    assert!(world.driver().outcomes().is_empty());
    let pending = world.driver().pending_wake().unwrap();
    assert_eq!(pending.at(), SimTimeNs(0));
    assert_eq!(pending.seat(), &planner());
    let input = submission(pending, vec![install()]);
    let before = physical(&world);
    let previous = world.head();
    let receipt = world.admit_input(input, &mut Meter(1000)).unwrap();
    assert_eq!(world.head(), receipt.digest());
    assert_ne!(world.head(), previous);
    assert_eq!(physical(&world), before, "admission schedules without executing native work");
    assert!(world.driver().pending_wake().is_none());
    assert!(world.driver().command_outcomes().is_empty());
    assert_eq!(world.queue().peek().unwrap().key().class, PriorityClass::ApplyMove);
    assert_eq!(world.queue().peek().unwrap().key().t, SimTimeNs(0));
    let applied = apply_now(&mut world);
    assert_eq!(classes(&applied), [PriorityClass::ApplyMove]);
    assert_eq!(world.driver().operation_count(), 1);
    assert_eq!(world.driver().command_outcomes().len(), 1);
    assert!(world.driver().command_outcomes()[0].is_applied());
    assert_eq!(world.driver().outcomes()[0].status(), OrderStatus::Installed);

    let first_hour = advance_wake(&mut world, SimTimeNs(HOUR_NS));
    assert!(!classes(&first_hour).contains(&PriorityClass::ApplyMove));
    let pending = world.driver().pending_wake().unwrap();
    let value = pending.snapshot().channels().iter().find(|(id, _)| id == &channel()).unwrap();
    assert!(matches!(&value.1.state, KnowledgeState::Pending { .. }));
    assert_eq!(world.driver().accepted_checks(), 1, "Class 7 runs before external code sees the wake");
    assert_eq!(physical(&world).product_fg, 514 * FG_PER_GRAM);
    let input = submission(pending, vec![abstain()]);
    let before = physical(&world);
    world.admit_input(input, &mut Meter(1000)).unwrap();
    apply_now(&mut world);
    assert_eq!(physical(&world), before);

    advance_wake(&mut world, ANNOUNCED_RELEASE);
    let pending = world.driver().pending_wake().unwrap();
    let value = pending.snapshot().channels().iter().find(|(id, _)| id == &channel()).unwrap();
    match &value.1.state {
        KnowledgeState::Known { value, estimated: false } =>
            assert_eq!(value.num(), (514 * FG_PER_GRAM) as i128),
        state => panic!("the accepted release must precede the external wake: {state:?}"),
    }
    assert_eq!(physical(&world).product_fg, 1028 * FG_PER_GRAM);
    assert_eq!(physical(&world).availability, TankAvailability::OutOfService);
    let input = submission(pending, vec![abstain()]);
    world.admit_input(input, &mut Meter(1000)).unwrap();
    apply_now(&mut world);

    let mut scripted = simulation(&materials, Scenario::OnTime, false);
    let report = scripted.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    // The external admission history and scenario identity differ. Compare
    // actual native state/history and delivered snapshots, not driver digests.
    assert_eq!(physical(&world), physical(&scripted));
    assert_eq!(
        world.driver().wakes().iter().map(|snapshot| snapshot.encode()).collect::<Vec<_>>(),
        scripted.driver().wakes().iter().map(|snapshot| snapshot.encode()).collect::<Vec<_>>(),
    );
}

#[test]
fn external_owner_can_revoke_or_shutdown_at_the_same_accepted_wake() {
    let materials = Materials::new();
    for direct in [false, true] {
        let mut world = simulation(&materials, Scenario::External, false);
        install_at_zero(&mut world);
        advance_wake(&mut world, SimTimeNs(HOUR_NS));
        let input = submission(world.driver().pending_wake().unwrap(),
            vec![if direct { shutdown() } else { revoke() }]);
        let before = physical(&world);
        world.admit_input(input, &mut Meter(1000)).unwrap();
        assert_eq!(physical(&world), before);
        let applied = apply_now(&mut world);
        assert_eq!(classes(&applied), [PriorityClass::ApplyMove]);
        assert!(world.driver().command_outcomes().last().unwrap().is_applied());
        assert_eq!(world.driver().accepted_checks(), 2);
        assert_eq!(world.driver().applied_changes(), usize::from(direct));
        assert_eq!(physical(&world).availability, if direct {
            TankAvailability::OutOfService
        } else {
            TankAvailability::InService
        });
        assert_eq!(world.driver().outcomes().iter().any(|outcome|
            outcome.status() == OrderStatus::Revoked), !direct);
        if !direct {
            advance_wake(&mut world, ANNOUNCED_RELEASE);
            assert_eq!(physical(&world).availability, TankAvailability::InService);
            assert_eq!(physical(&world).product_fg, 1028 * FG_PER_GRAM);
            assert_eq!(world.driver().accepted_checks(), 2, "revocation prevents the later automatic stop");
        }
    }
}

#[test]
fn invalid_or_repeated_batches_cannot_consume_the_issued_external_wake() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::External, false);
    let not_issued = Submission {
        seat: planner(),
        wake: Digest32::of("forl.interactive-test.unissued.v1", b"wake"),
        requests: Vec::new(),
        acknowledgements: Vec::new(),
    };
    let before = checkpoint(&world);
    assert!(matches!(world.admit_input(not_issued, &mut Meter(1000)),
        Err(InputAdmissionError::Driver(SubmissionError::NotWaiting))));
    assert_eq!(checkpoint(&world), before);

    advance_wake(&mut world, SimTimeNs(0));
    let valid = submission(world.driver().pending_wake().unwrap(), vec![install()]);
    let mut wrong_seat = valid.clone();
    wrong_seat.seat = SeatId::parse("seat-not-the-issued-owner").unwrap();
    let mut wrong_wake = valid.clone();
    wrong_wake.wake = Digest32::of("forl.interactive-test.wrong-wake.v1", b"wake");
    let over_cap = submission(world.driver().pending_wake().unwrap(),
        (0..9).map(|_| abstain()).collect());
    let empty = submission(world.driver().pending_wake().unwrap(), Vec::new());
    let before = checkpoint(&world);
    for (input, expected) in [
        (wrong_seat, DecisionAdmissionError::InvalidWake),
        (wrong_wake, DecisionAdmissionError::InvalidWake),
        (over_cap, DecisionAdmissionError::BatchOverCap { moves: 9, cap: 8 }),
        (empty, DecisionAdmissionError::EmptyBatch),
    ] {
        let mut meter = Meter(1000);
        match world.admit_input(input, &mut meter) {
            Err(InputAdmissionError::Driver(SubmissionError::Admission(error))) =>
                assert_eq!(error, expected),
            other => panic!("expected the exact batch refusal, got {other:?}"),
        }
        assert_eq!(checkpoint(&world), before);
        assert_eq!(world.driver().pending_wake().unwrap().id(), valid.wake);
        assert!(meter.0 < 1000);
    }

    world.admit_input(valid.clone(), &mut Meter(1000)).unwrap();
    let admitted = checkpoint(&world);
    assert!(matches!(world.admit_input(valid.clone(), &mut Meter(1000)),
        Err(InputAdmissionError::Driver(SubmissionError::NotWaiting))));
    assert_eq!(checkpoint(&world), admitted);
    apply_now(&mut world);
    let applied = checkpoint(&world);
    assert!(matches!(world.admit_input(valid, &mut Meter(1000)),
        Err(InputAdmissionError::Driver(SubmissionError::NotWaiting))));
    assert_eq!(checkpoint(&world), applied);
}

#[test]
fn an_unanswered_external_wake_prevents_native_time_and_work_from_advancing() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::External, false);
    advance_wake(&mut world, SimTimeNs(0));
    for at in [SimTimeNs(0), SimTimeNs(HOUR_NS)] {
        assert_eq!(world.driver().pending_wake().unwrap().at(), at);
        let before = checkpoint(&world);
        let mut meter = Meter(1000);
        let report = world.advance_until(
            SimTimeNs(at.0 + HOUR_NS), generous_budget(), &mut meter,
        );
        assert!(matches!(report.halt, Some(AdvanceError::Driver {
            event: None, source: DriverError::AwaitingActor { at: waiting }, ..
        }) if waiting == at));
        assert!(report.boundaries.is_empty());
        assert_eq!(checkpoint(&world), before);
        assert_eq!(meter.0, 999, "only the scheduler's attempt unit is charged before the guard");
        if at == SimTimeNs(0) {
            let input = submission(world.driver().pending_wake().unwrap(), vec![install()]);
            world.admit_input(input, &mut Meter(1000)).unwrap();
            apply_now(&mut world);
            advance_wake(&mut world, SimTimeNs(HOUR_NS));
        }
    }
}

#[test]
fn work_stops_before_or_during_queue_insertion_leave_the_batch_retryable() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::External, false);
    advance_wake(&mut world, SimTimeNs(0));
    let input = submission(world.driver().pending_wake().unwrap(), vec![install(), abstain()]);
    let before = checkpoint(&world);
    // Admission and callback each cost one. Budgets 2 and 3 stop respectively
    // before the first insertion and after the first of two staged insertions.
    for allowance in 0..4 {
        let mut meter = Meter(allowance);
        let result = world.admit_input(input.clone(), &mut meter);
        if allowance == 1 {
            assert!(matches!(result,
                Err(InputAdmissionError::Driver(SubmissionError::WorkStopped(Stop::Budget)))));
        } else {
            assert!(matches!(result, Err(InputAdmissionError::WorkStopped(Stop::Budget))));
        }
        assert_eq!(meter.0, 0);
        assert_eq!(checkpoint(&world), before);
        assert_eq!(world.driver().pending_wake().unwrap().id(), input.wake);
        assert!(world.driver().command_outcomes().is_empty());
    }
    let accepted = world.admit_input(input.clone(), &mut Meter(1000)).unwrap();
    assert!(world.driver().pending_wake().is_none());
    let report = apply_now(&mut world);
    assert_eq!(classes(&report), [PriorityClass::ApplyMove, PriorityClass::ApplyMove]);
    assert_eq!(world.driver().command_outcomes().len(), 2);

    let mut reference = simulation(&materials, Scenario::External, false);
    advance_wake(&mut reference, SimTimeNs(0));
    let reference_admission = reference.admit_input(input, &mut Meter(1000)).unwrap();
    let reference_apply = apply_now(&mut reference);
    assert_eq!(accepted.digest(), reference_admission.digest());
    assert_eq!(report.boundaries[0].receipt.digest(), reference_apply.boundaries[0].receipt.digest());
    assert_eq!(checkpoint(&world), checkpoint(&reference));
}

#[derive(Clone, Copy)]
enum Fault {
    None,
    Duplicate,
    BehindFrontier,
    Past,
    Callback,
}

struct InjectedInput {
    submission: Submission,
    fault: Fault,
}

#[allow(dead_code, reason = "a failing test prints the field")]
#[derive(Debug)]
enum InjectedError {
    Submission(SubmissionError),
    Stopped(Stop),
    AfterAdmission,
}

#[derive(Clone)]
struct TestDriver<'world> {
    inner: Driver<'world>,
    admissions: u64,
}

impl<'world> OperationalDriver<'world> for TestDriver<'world> {
    type Event = Event;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.inner.digest().as_bytes());
        out.field(&self.admissions.to_le_bytes());
        Digest32::of("forl.interactive-test.driver.v1", &out.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'world>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.inner.next_interval_boundary(state, meter)
    }

    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'world>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        self.inner.settle_interval(state, end, meter)
    }

    fn handle_event(
        &mut self,
        state: &mut OperationalState<'world>,
        event: &ScheduledEvent<Event>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Event>, Self::Error> {
        self.inner.handle_event(state, event, meter)
    }
}

impl<'world> OperationalInput<'world> for TestDriver<'world> {
    type Input = InjectedInput;
    type InputError = InjectedError;

    fn admit_input(
        &mut self,
        state: &OperationalState<'world>,
        input: InjectedInput,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event>>, Self::InputError> {
        meter.charge(WorkUnits(1)).map_err(InjectedError::Stopped)?;
        self.admissions += 1;
        let mut events = self.inner.admit_input(state, input.submission, meter)
            .map_err(InjectedError::Submission)?;
        match input.fault {
            Fault::None => {}
            Fault::Duplicate => events.push(events[0].clone()),
            Fault::BehindFrontier => events.push(publication(state.now(), "input-behind-accepted-wake")),
            Fault::Past => events.push(publication(SimTimeNs(-1), "input-before-current-time")),
            Fault::Callback => return Err(InjectedError::AfterAdmission),
        }
        Ok(events)
    }
}

fn injected_simulation<'world>(
    materials: &'world Materials,
) -> OperationalSimulation<'world, TestDriver<'world>> {
    let base = simulation(materials, Scenario::External, false);
    let mut pending = base.queue().clone();
    let mut events = Vec::new();
    while let Some(event) = pending.peek().cloned() {
        pending.acknowledge(event.key(), event.payload_digest()).unwrap();
        events.push(event);
    }
    OperationalSimulation::new(
        base.state().clone(),
        TestDriver { inner: base.driver().clone(), admissions: 0 },
        base.queue().priority_order().clone(),
        base.clocks().clone(),
        events,
    ).unwrap()
}

#[test]
fn a_callback_or_queue_error_discards_all_staged_admission_and_partial_insertions() {
    let materials = Materials::new();
    for fault in [Fault::Duplicate, Fault::BehindFrontier, Fault::Past, Fault::Callback] {
        let mut world = injected_simulation(&materials);
        advance_wake(&mut world, SimTimeNs(0));
        let input = submission(world.driver().inner.pending_wake().unwrap(), vec![install()]);
        let before = checkpoint(&world);
        let mut meter = Meter(1000);
        let result = world.admit_input(InjectedInput { submission: input.clone(), fault }, &mut meter);
        match fault {
            Fault::Duplicate => assert!(matches!(result,
                Err(InputAdmissionError::Queue(QueueError::DuplicateId(_))))),
            Fault::BehindFrontier => assert!(matches!(result,
                Err(InputAdmissionError::Queue(QueueError::BeforeAcknowledgedOrder(_))))),
            Fault::Past => assert!(matches!(result,
                Err(InputAdmissionError::Queue(QueueError::PastEvent { .. })))),
            Fault::Callback => assert!(matches!(result,
                Err(InputAdmissionError::Driver(InjectedError::AfterAdmission)))),
            Fault::None => unreachable!(),
        }
        assert_eq!(checkpoint(&world), before);
        assert_eq!(world.driver().admissions, 0);
        assert_eq!(world.driver().inner.pending_wake().unwrap().id(), input.wake);
        assert!(world.driver().inner.command_outcomes().is_empty());
        assert!(meter.0 < 1000);

        let accepted = world.admit_input(
            InjectedInput { submission: input.clone(), fault: Fault::None }, &mut meter,
        ).unwrap();
        assert_eq!(world.driver().admissions, 1);
        assert!(world.driver().inner.pending_wake().is_none());
        let applied = apply_now(&mut world);
        assert_eq!(world.driver().inner.outcomes()[0].status(), OrderStatus::Installed);

        let mut reference = injected_simulation(&materials);
        advance_wake(&mut reference, SimTimeNs(0));
        let expected = reference.admit_input(
            InjectedInput { submission: input, fault: Fault::None }, &mut Meter(1000),
        ).unwrap();
        let expected_apply = apply_now(&mut reference);
        assert_eq!(accepted.digest(), expected.digest());
        assert_eq!(applied.boundaries[0].receipt.digest(), expected_apply.boundaries[0].receipt.digest());
        assert_eq!(checkpoint(&world), checkpoint(&reference));
    }
}

#[test]
fn pending_wake_snapshot_restore_and_forks_keep_external_decisions_independent() {
    let materials = Materials::new();
    let mut original = simulation(&materials, Scenario::External, false);
    install_at_zero(&mut original);
    advance_wake(&mut original, SimTimeNs(HOUR_NS));
    let before = checkpoint(&original);
    let wake = original.driver().pending_wake().unwrap();
    let pending_id = wake.id();
    let pending_snapshot = wake.snapshot().encode();
    let stop = submission(wake, vec![shutdown()]);
    let revoke = submission(wake, vec![revoke()]);
    let saved = original.snapshot();
    let mut left = saved.fork().unwrap();
    let mut right = saved.fork().unwrap();

    let mut left_meter = Meter(1000);
    left.admit_input(stop, &mut left_meter).unwrap();
    apply_now(&mut left);
    let right_admission = right.admit_input(revoke.clone(), &mut Meter(1000)).unwrap();
    let right_applied = apply_now(&mut right);
    assert_eq!(physical(&left).availability, TankAvailability::OutOfService);
    assert_eq!(physical(&right).availability, TankAvailability::InService);
    assert_eq!(checkpoint(&original), before);
    assert_eq!(original.driver().pending_wake().unwrap().id(), pending_id);
    assert!(left.driver().pending_wake().is_none());
    assert!(right.driver().pending_wake().is_none());

    let spent_before_restore = left_meter.0;
    left.restore(&saved).unwrap();
    assert_eq!(left_meter.0, spent_before_restore);
    assert_eq!(checkpoint(&left), before);
    assert_eq!(left.driver().pending_wake().unwrap().id(), pending_id);
    assert_eq!(left.driver().pending_wake().unwrap().snapshot().encode(), pending_snapshot);
    let replayed = left.admit_input(revoke, &mut left_meter).unwrap();
    let replayed_apply = apply_now(&mut left);
    assert_eq!(replayed.digest(), right_admission.digest());
    assert_eq!(replayed_apply.boundaries[0].receipt.digest(), right_applied.boundaries[0].receipt.digest());
    assert_eq!(checkpoint(&left), checkpoint(&right));
}

