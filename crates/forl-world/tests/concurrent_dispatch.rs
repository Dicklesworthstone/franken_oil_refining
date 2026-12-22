//! A complete external response cohort enters the native simulation once.
//! Reply arrival order must not enter history, conflict precedence or physics.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/concurrent_dispatch.rs"]
mod fixture;

use fixture::{
    ANNOUNCED_RELEASE, Command, Driver, DriverError, Event, FG_PER_GRAM, HOUR_NS,
    InputError, Materials, Meter, channel, generous_budget, hse, planner,
    planner_peer, seats, simulation, tank,
};
use forl_clock::{PriorityClass, QueueError, ScheduledEvent};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{
    Digest32, Encoder, KnowledgeState, ObservationCitation, ObservationKey, SeatId, SimTimeNs,
};
use forl_tankage::TankAvailability;
use forl_world::commands::{
    CompletedWakeRound, NativeCommand, WakeObservationError, WakeRound, WakeRoundError,
};
use forl_world::decisions::{DecisionAdmissionError, DecisionRefusal, DecisionRequest};
use forl_world::scheduling::{
    AdvanceError, AdvanceReport, EventOutcome, InputAdmissionError, OperationalDriver,
    OperationalInput, OperationalSimulation, WakeAdvanceStop,
};
use forl_world::{OperationalState, SettlementResult};

const WORK: u64 = 100_000;
type Request = DecisionRequest<NativeCommand<Command>>;

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    at: SimTimeNs,
    simulation: Digest32,
    history: Digest32,
    driver: Digest32,
    queue: Digest32,
    clocks: Digest32,
    physical: Digest32,
    physical_head: Digest32,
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
        physical_head: world.state().head(), intervals: world.state().settled_intervals(),
        product_fg: product.mass_fg(), availability: product.availability(),
    }
}

fn advance_wake<'world, D>(
    world: &mut OperationalSimulation<'world, D>, at: SimTimeNs,
) -> AdvanceReport<D::Error>
where D: OperationalDriver<'world>, D::Error: std::fmt::Debug {
    let report = world.advance_to_wake_boundary(
        ANNOUNCED_RELEASE, generous_budget(), &mut Meter(WORK),
    );
    assert!(report.advance.halt.is_none(), "{:?}", report.advance.halt);
    assert_eq!(report.reason, Some(WakeAdvanceStop::Wake { at }));
    assert_eq!(world.now(), at);
    report.advance
}

fn apply_now<'world, D>(world: &mut OperationalSimulation<'world, D>) -> AdvanceReport<D::Error>
where D: OperationalDriver<'world>, D::Error: std::fmt::Debug {
    let at = world.now();
    let report = world.advance_until(at, generous_budget(), &mut Meter(WORK));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert!(report.boundaries.iter().all(|boundary| boundary.interval.is_none()));
    assert!(report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .all(|event| event.key.class == PriorityClass::ApplyMove));
    report
}

fn abstain() -> Request {
    DecisionRequest { action: NativeCommand::Abstain, citations: Vec::new() }
}

fn receiving(value: bool) -> Request {
    DecisionRequest {
        action: NativeCommand::Direct(Command::SetReceiving(value)), citations: Vec::new(),
    }
}

fn collect(
    driver: &Driver<'_>, order: &[SeatId], mut response: impl FnMut(&SeatId) -> Vec<Request>,
) -> CompletedWakeRound<Command> {
    let mut round = driver.collect_round(&mut Meter(WORK)).unwrap();
    for seat in order {
        let wake = driver.pending_wake(seat).unwrap();
        round.accept(seat, wake.id(), response(seat), &mut Meter(WORK)).unwrap();
    }
    assert!(round.is_complete());
    round.finish(&mut Meter(WORK)).unwrap()
}

fn all_stop(driver: &Driver<'_>) -> CompletedWakeRound<Command> {
    collect(driver, &seats(), |_| vec![receiving(false)])
}

#[test]
fn all_reply_permutations_and_event_insertions_have_identical_native_history() {
    let materials = Materials::new();
    let roster = seats();
    let mut reference = None;
    for reverse_events in [false, true] {
        for indices in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let order: Vec<_> = indices.into_iter().map(|index| roster[index].clone()).collect();
            let mut world = simulation(&materials, reverse_events, false);
            let mut receipts = Vec::new();
            for at in [SimTimeNs(0), SimTimeNs(HOUR_NS), ANNOUNCED_RELEASE] {
                let delivered = advance_wake(&mut world, at);
                receipts.extend(delivered.boundaries.iter().map(|boundary| boundary.receipt.digest()));
                assert_eq!(world.driver().pending_wakes().len(), 3);
                for wake in world.driver().pending_wakes() {
                    assert_eq!(wake.at(), at);
                    assert_eq!(wake.first_page().seat(), wake.seat());
                    assert!(wake.first_page().delta().payload().len() <= 4096);
                    if at == ANNOUNCED_RELEASE {
                        let stock = wake.first_page().channels().iter()
                            .find(|(id, _)| id == &channel()).unwrap();
                        assert!(matches!(&stock.1.state, KnowledgeState::Known { value, .. }
                            if value.num() == (514 * FG_PER_GRAM) as i128));
                    }
                }
                let before_collection = checkpoint(&world);
                let completed = collect(world.driver(), &order, |_| {
                    vec![if at == ANNOUNCED_RELEASE { receiving(false) } else { abstain() }]
                });
                assert_eq!(checkpoint(&world), before_collection);
                receipts.push(completed.digest());
                let admission = world.admit_input(completed, &mut Meter(WORK)).unwrap();
                receipts.push(admission.digest());
                assert!(world.driver().pending_wakes().is_empty());
                let applied = apply_now(&mut world);
                receipts.extend(applied.boundaries.iter().map(|boundary| boundary.receipt.digest()));
            }
            assert_eq!(world.driver().applied_changes(), 1);
            assert_eq!(checkpoint(&world).product_fg, 1028 * FG_PER_GRAM);
            assert_eq!(checkpoint(&world).availability, TankAvailability::OutOfService);
            assert!(seats().iter().all(|seat| world.driver().wake_budget_used(seat) == 3));
            let last = &world.driver().outcomes()[6..];
            assert_eq!(last.len(), 3);
            assert_eq!(last[0].identity().seat, hse());
            assert!(last[0].is_applied());
            for refused in &last[1..] {
                assert!(matches!(refused.refusal(), Some(DecisionRefusal::SameTickConflict { winner, at })
                    if winner == last[0].identity() && *at == ANNOUNCED_RELEASE));
                assert_eq!(refused.refusal().unwrap().code(), 702);
            }
            let result = (checkpoint(&world), receipts, world.driver().outcomes().to_vec());
            if let Some(expected) = &reference { assert_eq!(&result, expected); }
            else { reference = Some(result); }
        }
    }
}

#[test]
fn declared_role_then_seat_order_decides_the_shared_tank_winner() {
    let materials = Materials::new();
    for reverse_roles in [false, true] {
        let mut world = simulation(&materials, true, reverse_roles);
        advance_wake(&mut world, SimTimeNs(0));
        let input = collect(world.driver(), &[planner_peer(), planner(), hse()], |_| vec![receiving(false)]);
        let mut expected = vec![planner(), planner_peer()];
        expected.sort();
        if reverse_roles { expected.push(hse()); } else { expected.insert(0, hse()); }
        assert_eq!(input.batches().iter().map(|batch| batch.seat.clone()).collect::<Vec<_>>(), expected);
        world.admit_input(input, &mut Meter(WORK)).unwrap();
        apply_now(&mut world);
        let outcomes = world.driver().outcomes();
        assert_eq!(outcomes.iter().map(|outcome| outcome.identity().seat.clone()).collect::<Vec<_>>(), expected);
        assert!(outcomes[0].is_applied());
        for outcome in &outcomes[1..] {
            assert!(matches!(outcome.refusal(), Some(DecisionRefusal::SameTickConflict { winner, at })
                if winner == outcomes[0].identity() && *at == SimTimeNs(0)));
        }
        assert_eq!(world.driver().applied_changes(), 1);
        assert_eq!(checkpoint(&world).availability, TankAvailability::OutOfService);
    }
}

#[test]
fn partial_collection_cannot_advance_time_or_change_any_native_state() {
    let materials = Materials::new();
    let mut world = simulation(&materials, false, false);
    advance_wake(&mut world, SimTimeNs(0));
    let before = checkpoint(&world);
    let mut round = world.driver().collect_round(&mut Meter(WORK)).unwrap();
    let owner = planner();
    round.accept(&owner, world.driver().pending_wake(&owner).unwrap().id(),
        vec![receiving(false)], &mut Meter(WORK)).unwrap();
    assert_eq!(round.pending_seats().len(), 2);
    assert!(matches!(round.finish(&mut Meter(WORK)), Err(WakeRoundError::Incomplete { pending: 2 })));
    assert_eq!(checkpoint(&world), before);
    let mut meter = Meter(WORK);
    let attempted = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
    assert!(matches!(attempted.halt, Some(AdvanceError::Driver {
        event: None, source: DriverError::AwaitingActors { at }, ..
    }) if at == SimTimeNs(0)));
    assert!(attempted.boundaries.is_empty());
    assert_eq!(meter.0, WORK - 1,
        "the actor pause refuses before charging inner physical-boundary discovery");
    assert_eq!(checkpoint(&world), before);
    for seat in [hse(), planner_peer()] {
        round.accept(&seat, world.driver().pending_wake(&seat).unwrap().id(),
            vec![abstain()], &mut Meter(WORK)).unwrap();
    }
    world.admit_input(round.finish(&mut Meter(WORK)).unwrap(), &mut Meter(WORK)).unwrap();
    assert_eq!(world.driver().applied_changes(), 0, "admission alone performs no physical work");
    apply_now(&mut world);
    assert_eq!(world.driver().applied_changes(), 1);
}

#[test]
fn invalid_batches_and_stopped_collection_preserve_retries_and_first_response_finality() {
    let materials = Materials::new();
    let mut world = simulation(&materials, false, false);
    advance_wake(&mut world, SimTimeNs(0));
    let native = checkpoint(&world);
    let mut round: WakeRound<Command> = world.driver().collect_round(&mut Meter(WORK)).unwrap();
    let original = round.digest();
    let owner = hse();
    let wake = world.driver().pending_wake(&owner).unwrap().id();
    let stranger = SeatId::parse("seat-outside-concurrent-roster").unwrap();
    let other = planner();
    let bogus = Digest32::of("forl.concurrent-test.invalid-wake.v1", b"not-issued");
    for (seat, identity) in [(&stranger, wake), (&other, wake), (&owner, bogus)] {
        assert!(matches!(round.accept(seat, identity, vec![abstain()], &mut Meter(WORK)),
            Err(WakeRoundError::InvalidWake)));
        assert_eq!(round.digest(), original);
    }
    assert!(matches!(round.accept(&owner, wake, Vec::new(), &mut Meter(WORK)),
        Err(WakeRoundError::Batch(DecisionAdmissionError::EmptyBatch))));
    assert!(matches!(round.accept(&owner, wake, (0..9).map(|_| abstain()).collect(), &mut Meter(WORK)),
        Err(WakeRoundError::Batch(DecisionAdmissionError::BatchOverCap { moves: 9, cap: 8 }))));
    assert!(matches!(round.accept(&owner, wake, vec![abstain()], &mut Meter(0)),
        Err(WakeRoundError::WorkStopped(Stop::Budget))));
    assert_eq!(round.digest(), original);
    round.accept(&owner, wake, vec![receiving(false)], &mut Meter(WORK)).unwrap();
    let accepted = round.digest();
    assert!(matches!(round.accept(&owner, wake, vec![abstain()], &mut Meter(WORK)),
        Err(WakeRoundError::AlreadySubmitted)));
    assert_eq!(round.digest(), accepted);
    for seat in [planner(), planner_peer()] {
        round.accept(&seat, world.driver().pending_wake(&seat).unwrap().id(),
            vec![abstain()], &mut Meter(WORK)).unwrap();
    }
    let complete = round.digest();
    assert!(matches!(round.finish(&mut Meter(0)), Err(WakeRoundError::WorkStopped(Stop::Budget))));
    assert_eq!(round.digest(), complete);
    assert_eq!(checkpoint(&world), native);
    let input = round.finish(&mut Meter(WORK)).unwrap();
    assert_eq!(input.digest(), complete);
    world.admit_input(input.clone(), &mut Meter(WORK)).unwrap();
    let admitted = checkpoint(&world);
    assert!(matches!(world.admit_input(input.clone(), &mut Meter(WORK)),
        Err(InputAdmissionError::Driver(InputError::NotWaiting))));
    assert_eq!(checkpoint(&world), admitted);
    apply_now(&mut world);
    assert_eq!(world.driver().applied_changes(), 1);
    let applied = checkpoint(&world);
    assert!(matches!(world.admit_input(input, &mut Meter(WORK)),
        Err(InputAdmissionError::Driver(InputError::NotWaiting))));
    assert_eq!(checkpoint(&world), applied);
}

#[test]
fn work_stops_during_complete_round_admission_or_partial_queue_insertion_are_atomic() {
    let materials = Materials::new();
    let mut world = simulation(&materials, false, false);
    advance_wake(&mut world, SimTimeNs(0));
    let input = all_stop(world.driver());
    let before = checkpoint(&world);
    // One scheduler unit, one callback unit, four roster-validation units,
    // then three individually metered queue insertions. Stop at every point,
    // including after one or two members have entered the tentative queue.
    for allowance in 0..9 {
        let mut meter = Meter(allowance);
        let result = world.admit_input(input.clone(), &mut meter);
        assert!(matches!(result,
            Err(InputAdmissionError::WorkStopped(Stop::Budget))
            | Err(InputAdmissionError::Driver(InputError::WorkStopped(Stop::Budget)))
            | Err(InputAdmissionError::Driver(InputError::Collection(
                WakeRoundError::WorkStopped(Stop::Budget)
            )))
        ));
        assert!(meter.0 < allowance || allowance == 0, "accepted work is not refunded");
        assert_eq!(checkpoint(&world), before);
        assert_eq!(world.driver().pending_wakes().len(), 3);
        assert!(world.driver().outcomes().is_empty());
    }
    world.admit_input(input, &mut Meter(WORK)).unwrap();
    apply_now(&mut world);
    assert_eq!(world.driver().outcomes().len(), 3);
    assert_eq!(world.driver().applied_changes(), 1);
}

#[derive(Clone, Copy)]
enum Fault { None, Duplicate, StopAfterAdmission }

struct InjectedInput { round: CompletedWakeRound<Command>, fault: Fault }

#[allow(dead_code, reason = "a failing test prints the field")]
#[derive(Debug)]
enum InjectedError { Native(InputError), Stopped(Stop) }

#[derive(Clone)]
struct TestDriver<'world> { inner: Driver<'world>, admissions: u64 }

impl<'world> OperationalDriver<'world> for TestDriver<'world> {
    type Event = Event;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.inner.digest().as_bytes());
        out.field(&self.admissions.to_le_bytes());
        Digest32::of("forl.concurrent-test.injected-driver.v1", &out.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'world>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.inner.next_interval_boundary(state, meter)
    }

    fn settle_interval(
        &mut self, state: &mut OperationalState<'world>, end: SimTimeNs, meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> { self.inner.settle_interval(state, end, meter) }

    fn handle_event(
        &mut self, state: &mut OperationalState<'world>, event: &ScheduledEvent<Event>, meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Event>, Self::Error> { self.inner.handle_event(state, event, meter) }
}

impl<'world> OperationalInput<'world> for TestDriver<'world> {
    type Input = InjectedInput;
    type InputError = InjectedError;

    fn admit_input(
        &mut self, state: &OperationalState<'world>, input: InjectedInput, meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event>>, Self::InputError> {
        meter.charge(WorkUnits(1)).map_err(InjectedError::Stopped)?;
        self.admissions += 1;
        let mut events = self.inner.admit_input(state, input.round, meter).map_err(InjectedError::Native)?;
        match input.fault {
            Fault::None => {}
            Fault::Duplicate => events.push(events[0].clone()),
            Fault::StopAfterAdmission => meter.charge(WorkUnits(u64::MAX)).map_err(InjectedError::Stopped)?,
        }
        Ok(events)
    }
}

fn injected_simulation(materials: &Materials) -> OperationalSimulation<'_, TestDriver<'_>> {
    let base = simulation(materials, false, false);
    let mut pending = base.queue().clone();
    let mut events = Vec::new();
    while let Some(event) = pending.peek().cloned() {
        pending.acknowledge(event.key(), event.payload_digest()).unwrap();
        events.push(event);
    }
    OperationalSimulation::new(
        base.state().clone(), TestDriver { inner: base.driver().clone(), admissions: 0 },
        base.queue().priority_order().clone(), base.clocks().clone(), events,
    ).unwrap()
}

#[test]
fn callback_and_queue_failures_restore_the_entire_cohort_for_identical_retry() {
    let materials = Materials::new();
    for fault in [Fault::Duplicate, Fault::StopAfterAdmission] {
        let mut world = injected_simulation(&materials);
        advance_wake(&mut world, SimTimeNs(0));
        let input = all_stop(&world.driver().inner);
        let before = checkpoint(&world);
        let mut meter = Meter(WORK);
        let rejected = world.admit_input(InjectedInput { round: input.clone(), fault }, &mut meter);
        match fault {
            Fault::Duplicate => assert!(matches!(rejected,
                Err(InputAdmissionError::Queue(QueueError::DuplicateId(_))))),
            Fault::StopAfterAdmission => assert!(matches!(rejected,
                Err(InputAdmissionError::Driver(InjectedError::Stopped(Stop::Budget))))),
            Fault::None => unreachable!(),
        }
        assert!(meter.0 < WORK);
        assert_eq!(checkpoint(&world), before);
        assert_eq!(world.driver().admissions, 0);
        assert_eq!(world.driver().inner.pending_wakes().len(), 3);
        let admitted = world.admit_input(
            InjectedInput { round: input.clone(), fault: Fault::None }, &mut Meter(WORK),
        ).unwrap();
        let applied = apply_now(&mut world);
        let mut reference = injected_simulation(&materials);
        advance_wake(&mut reference, SimTimeNs(0));
        let clean_admission = reference.admit_input(
            InjectedInput { round: input, fault: Fault::None }, &mut Meter(WORK),
        ).unwrap();
        let clean_apply = apply_now(&mut reference);
        assert_eq!(admitted.digest(), clean_admission.digest());
        assert_eq!(applied.boundaries[0].receipt.digest(), clean_apply.boundaries[0].receipt.digest());
        assert_eq!(checkpoint(&world), checkpoint(&reference));
    }
}

#[test]
fn invalid_earlier_citation_does_not_claim_tank_and_successful_move_keeps_its_precedence() {
    let materials = Materials::new();
    let mut world = simulation(&materials, false, false);
    advance_wake(&mut world, SimTimeNs(0));
    let input = collect(world.driver(), &[planner_peer(), planner(), hse()], |seat| {
        if seat == &hse() {
            let mut invalid = receiving(false);
            invalid.citations.push(ObservationCitation {
                channel: channel(), key: ObservationKey { sample: u64::MAX, revision: 0 },
                digest: Digest32::of("forl.concurrent-test.invalid-citation.v1", b"not-delivered"),
            });
            vec![invalid]
        } else if seat == &planner() { vec![receiving(false), receiving(true)] }
        else { vec![receiving(false)] }
    });
    world.admit_input(input, &mut Meter(WORK)).unwrap();
    apply_now(&mut world);
    let outcomes = world.driver().outcomes();
    assert_eq!(outcomes.len(), 4);
    assert_eq!(outcomes[0].identity().seat, hse());
    assert_eq!(outcomes[0].refusal(), Some(&DecisionRefusal::InvalidCitation));
    assert_eq!(outcomes[0].refusal().unwrap().code(), 510);
    assert_eq!(outcomes[1].identity().seat, planner());
    assert_eq!(outcomes[1].identity().index, 0);
    assert!(outcomes[1].is_applied());
    for outcome in &outcomes[2..] {
        assert!(matches!(outcome.refusal(), Some(DecisionRefusal::SameTickConflict { winner, .. })
            if winner == outcomes[1].identity()));
    }
    assert_eq!(world.driver().applied_changes(), 1);
    assert_eq!(checkpoint(&world).availability, TankAvailability::OutOfService);
}

#[test]
fn independent_forks_and_restore_preserve_collected_round_and_pending_deliveries() {
    let materials = Materials::new();
    let mut world = simulation(&materials, false, false);
    advance_wake(&mut world, SimTimeNs(0));
    let before = checkpoint(&world);
    let wakes = world.driver().pending_wakes();
    let saved = world.snapshot();
    let input = all_stop(world.driver());
    let mut stopped = saved.fork().unwrap();
    let mut idle = world.fork().unwrap();
    stopped.admit_input(input.clone(), &mut Meter(WORK)).unwrap();
    apply_now(&mut stopped);
    let idle_input = collect(idle.driver(), &seats(), |_| vec![abstain()]);
    idle.admit_input(idle_input, &mut Meter(WORK)).unwrap();
    apply_now(&mut idle);
    assert_eq!(checkpoint(&stopped).availability, TankAvailability::OutOfService);
    assert_eq!(checkpoint(&idle).availability, TankAvailability::InService);
    assert_eq!(checkpoint(&world), before);
    world.admit_input(input.clone(), &mut Meter(WORK)).unwrap();
    apply_now(&mut world);
    assert_eq!(checkpoint(&world), checkpoint(&stopped));
    world.restore(&saved).unwrap();
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().pending_wakes().iter().map(|wake| wake.digest()).collect::<Vec<_>>(),
        wakes.iter().map(|wake| wake.digest()).collect::<Vec<_>>());
    world.admit_input(input, &mut Meter(WORK)).unwrap();
    apply_now(&mut world);
    assert_eq!(checkpoint(&world), checkpoint(&stopped));
}

#[test]
fn each_actor_reads_only_its_own_frozen_page_before_and_after_application() {
    let materials = Materials::new();
    let mut world = simulation(&materials, false, false);
    advance_wake(&mut world, SimTimeNs(0));
    let wakes = world.driver().pending_wakes();
    let outsider = SeatId::parse("seat-not-a-stock-reader").unwrap();
    assert!(world.observe(&outsider).unwrap().channels().is_empty());
    for wake in &wakes {
        let before = checkpoint(&world);
        let page = world.driver().read_wake_page(wake.seat(), wake.id(), 0, &mut Meter(WORK)).unwrap();
        assert_eq!(&page, wake.first_page());
        for seat in seats().into_iter().chain([outsider.clone()]).filter(|seat| seat != wake.seat()) {
            assert!(matches!(world.driver().read_wake_page(&seat, wake.id(), 0, &mut Meter(WORK)),
                Err(WakeObservationError::InvalidWake)));
        }
        assert_eq!(checkpoint(&world), before);
    }
    world.admit_input(all_stop(world.driver()), &mut Meter(WORK)).unwrap();
    apply_now(&mut world);
    assert_eq!(checkpoint(&world).availability, TankAvailability::OutOfService);
    for wake in &wakes {
        let before = checkpoint(&world);
        let page = world.driver().read_wake_page(wake.seat(), wake.id(), 0, &mut Meter(WORK)).unwrap();
        assert_eq!(&page, wake.first_page(), "Class 9 must not rebuild a delivered page from live state");
        assert_eq!(checkpoint(&world), before);
    }
}
