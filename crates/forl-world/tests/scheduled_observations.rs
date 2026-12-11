//! Actual native stock reaches agents only through a committed release boundary.
#[allow(dead_code)]
#[path = "../examples/observed_dispatch.rs"]
mod fixture;

use fixture::{
    Action, ANNOUNCED_RELEASE, Driver, DriverError, FG_PER_GRAM, HOUR_NS, Materials,
    Meter, channel, event, events, generous_budget, planner, simulation, tank,
};
use forl_clock::{
    Digest32, EventKey, PriorityClass, ScheduledEvent, SimTimeNs, StableId, WithinClass,
};
use forl_gym_contract::observation_types::{KnowledgeState, Rational, SeatId};
use forl_observe::ActorSnapshot;
use forl_world::observations::{ObservationDriver, ObservationReadError};
use forl_world::scheduling::{
    AdvanceBudget, AdvanceError, BudgetKind, OperationalDriver, OperationalSimulation,
};

fn state(snapshot: &ActorSnapshot) -> &KnowledgeState<Rational> {
    &snapshot.channels().iter().find(|(id, _)| id == &channel()).unwrap().1.state
}

fn known_mass(snapshot: &ActorSnapshot) -> i128 {
    match state(snapshot) {
        KnowledgeState::Known { value, estimated: false } => {
            assert_eq!(value.den().get(), 1);
            value.num()
        }
        other => panic!("expected an exact modeled stock reading, got {other:?}"),
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    now: SimTimeNs,
    simulation: Digest32,
    history: Digest32,
    queue: Digest32,
    driver: Digest32,
    observations: Digest32,
    physical: Digest32,
    physical_history: Digest32,
    intervals: u64,
    product_fg: u128,
    wakes: Vec<Vec<u8>>,
}

fn checkpoint<'world>(world: &OperationalSimulation<'world, Driver<'world>>) -> Checkpoint {
    Checkpoint {
        now: world.now(),
        simulation: world.digest(),
        history: world.head(),
        queue: world.queue().digest(),
        driver: world.driver().digest(),
        observations: world.driver().observations().evaluator_digest(),
        physical: world.state().digest(),
        physical_history: world.state().head(),
        intervals: world.state().settled_intervals(),
        product_fg: world.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        wakes: world.driver().wakes().iter().map(ActorSnapshot::encode).collect(),
    }
}

#[test]
fn observation_adapter_forwards_physical_edges_under_a_day_clock() {
    use forl_clock::{ClockDecl, ClockName, ClockSchedule, ClockSet, SimDurationNs};
    let materials = Materials::new();
    let initial = simulation(&materials, Vec::new());
    let observations = initial.driver().observations().evaluator_digest();
    let clocks = ClockSet::new(vec![ClockSchedule::fixed(ClockDecl::fixed(
        ClockName::parse("day").unwrap(), 24 * HOUR_NS, SimDurationNs(0),
    ).unwrap()).unwrap()]).unwrap();
    // Keep the real observation wrapper but omit the native Ops/batch clocks.
    // A swallowed default hook would cross the first gas-batch edge and refuse.
    let mut world = OperationalSimulation::new(
        initial.state().clone(), initial.driver().clone(),
        initial.queue().priority_order().clone(), clocks, Vec::new(),
    ).unwrap();
    let report = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(2000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(report.boundaries.len(), 3);
    assert_eq!(report.boundaries.iter().map(|boundary|
        boundary.interval.as_ref().unwrap().receipt.end()).collect::<Vec<_>>(),
        [SimTimeNs(HOUR_NS), SimTimeNs(2 * HOUR_NS), SimTimeNs(3 * HOUR_NS)]);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1542 * FG_PER_GRAM);
    assert_eq!(world.state().process_sequence().totals().energy.residual_j, 0);
    assert_eq!(world.driver().observations().evaluator_digest(), observations);
    assert!(world.driver().wakes().is_empty());
}

#[test]
fn release_delivers_collected_physical_stock_before_the_same_time_wake() {
    let materials = Materials::new();
    let mut world = simulation(&materials, events(ANNOUNCED_RELEASE, true));
    assert!(matches!(state(&world.observe(&planner()).unwrap()), KnowledgeState::Unknown));

    let first = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(first.is_complete(), "{:?}", first.halt);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 514 * FG_PER_GRAM);
    assert_eq!(world.driver().wakes().len(), 1);
    let earlier = world.observe(&planner()).unwrap();
    assert!(matches!(state(&earlier), KnowledgeState::Pending { expected_at: Some(_) }));
    assert!(earlier.citations().is_empty());
    assert_eq!(earlier.encode(), world.driver().wakes()[0].encode());
    assert!(matches!(
        world.observe_as_of(&planner(), ANNOUNCED_RELEASE),
        Err(ObservationReadError::FutureDecision)
    ));

    let second = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(second.is_complete(), "{:?}", second.halt);
    let order: Vec<_> = second.boundaries.iter().flat_map(|b| &b.events)
        .map(|event| event.key.class).collect();
    assert_eq!(order, [PriorityClass::Release, PriorityClass::Wake]);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);
    let delivered = world.observe(&planner()).unwrap();
    assert_eq!(known_mass(&delivered), (514 * FG_PER_GRAM) as i128);
    assert_eq!(delivered.citations().len(), 1);
    assert_eq!(delivered.citations()[0].key.sample, 1);
    let value = &delivered.channels()[0].1;
    assert_eq!(value.stamp.collected(), Some(SimTimeNs(HOUR_NS)));
    assert_eq!(value.stamp.available(), ANNOUNCED_RELEASE);
    assert_eq!(value.stamp.recorded(), SimTimeNs(HOUR_NS));
    assert_eq!(delivered.encode(), world.driver().wakes()[1].encode());
    assert_eq!(
        earlier.encode(),
        world.observe_as_of(&planner(), SimTimeNs(HOUR_NS)).unwrap().encode(),
    );

    let other_seat = SeatId::parse("seat-crude-trader-1").unwrap();
    let other = world.observe(&other_seat).unwrap();
    assert!(other.channels().is_empty());
    assert!(other.citations().is_empty());
}

#[test]
fn one_nanosecond_late_is_pending_only_for_an_independently_announced_request() {
    let materials = Materials::new();
    let mut on_time = simulation(&materials, events(ANNOUNCED_RELEASE, true));
    let mut late = simulation(&materials, events(SimTimeNs(ANNOUNCED_RELEASE.0 + 1), true));
    let mut later = simulation(&materials, events(SimTimeNs(3 * HOUR_NS), true));
    let mut hidden = simulation(&materials, events(SimTimeNs(ANNOUNCED_RELEASE.0 + 1), false));
    for world in [&mut on_time, &mut late, &mut later, &mut hidden] {
        let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
        assert!(report.is_complete(), "{:?}", report.halt);
        assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);
    }
    assert_eq!(known_mass(&on_time.observe(&planner()).unwrap()), (514 * FG_PER_GRAM) as i128);
    let pending = late.observe(&planner()).unwrap();
    assert!(matches!(state(&pending), KnowledgeState::Pending { expected_at: Some(_) }));
    assert!(pending.citations().is_empty());
    assert_eq!(pending.encode(), later.observe(&planner()).unwrap().encode());
    assert_eq!(pending.digest(), later.observe(&planner()).unwrap().digest());
    let unknown = hidden.observe(&planner()).unwrap();
    assert!(matches!(state(&unknown), KnowledgeState::Unknown));
    assert!(unknown.citations().is_empty());

    // A completely absent reading must look identical to an undisclosed,
    // buffered result. Their private control state and queue do differ.
    let without_collection: Vec<_> = events(SimTimeNs(ANNOUNCED_RELEASE.0 + 1), false)
        .into_iter()
        .filter(|event| !matches!(event.payload(), Action::Collect { .. }))
        .collect();
    let mut absent = simulation(&materials, without_collection);
    let report = absent.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_ne!(hidden.digest(), absent.digest());
    assert_eq!(unknown.encode(), absent.observe(&planner()).unwrap().encode());
    assert_eq!(unknown.digest(), absent.observe(&planner()).unwrap().digest());
}

#[test]
fn budget_failure_after_release_rolls_back_physics_timeline_and_wake_then_retries() {
    let materials = Materials::new();
    let mut world = simulation(&materials, events(ANNOUNCED_RELEASE, true));
    let first = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(first.is_complete(), "{:?}", first.halt);
    let before = checkpoint(&world);
    let actor_before = world.observe(&planner()).unwrap().encode();
    let mut meter = Meter(1000);

    // The candidate interval and its Release event execute, but the next
    // event hits the cap. None of that candidate boundary may be published.
    let stopped = world.advance_until(
        ANNOUNCED_RELEASE,
        AdvanceBudget { max_boundaries: 16, max_events: 1 },
        &mut meter,
    );
    assert!(matches!(
        stopped.halt,
        Some(AdvanceError::BudgetExhausted { kind: BudgetKind::Events, .. })
    ));
    assert!(stopped.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.observe(&planner()).unwrap().encode(), actor_before);
    assert!(meter.0 < 1000);

    let retry = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut meter);
    assert!(retry.is_complete(), "{:?}", retry.halt);
    assert_eq!(world.driver().wakes().len(), 2);
    assert_eq!(known_mass(&world.observe(&planner()).unwrap()), (514 * FG_PER_GRAM) as i128);

    let mut reference = simulation(&materials, events(ANNOUNCED_RELEASE, true));
    let uninterrupted = reference.advance_until(
        ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000),
    );
    assert!(uninterrupted.is_complete(), "{:?}", uninterrupted.halt);
    assert_eq!(checkpoint(&world), checkpoint(&reference));
}

#[test]
fn an_event_after_wake_cannot_leak_a_snapshot_from_a_failed_boundary() {
    let materials = Materials::new();
    let reject = Action::Reject;
    let mut scheduled = events(ANNOUNCED_RELEASE, true);
    scheduled.push(ScheduledEvent::new(
        EventKey {
            t: ANNOUNCED_RELEASE,
            class: PriorityClass::ApplyMove,
            id: StableId::logical("forl.observed-test", &[b"refuse-after-wake"]),
        },
        WithinClass::ApplyMove {
            role: "Planner".into(),
            seat: planner(),
            move_index: 0,
        },
        reject.digest(),
        reject,
    ));
    let mut world = simulation(&materials, scheduled);
    let first = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(first.is_complete(), "{:?}", first.halt);
    let before = checkpoint(&world);
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(matches!(
        report.halt,
        Some(AdvanceError::Driver { source: DriverError::ScriptedRefusal, .. })
    ));
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().wakes().len(), 1);
    assert!(matches!(state(&world.observe(&planner()).unwrap()), KnowledgeState::Pending { .. }));
}

#[test]
fn an_unpublished_stop_refuses_reads_until_explicit_class_five_publication() {
    let materials = Materials::new();
    let mut world = simulation(&materials, events(ANNOUNCED_RELEASE, true));
    let stop = SimTimeNs(3 * HOUR_NS / 2);
    let report = world.advance_until(stop, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let before = checkpoint(&world);
    assert!(matches!(
        world.observe(&planner()),
        Err(ObservationReadError::UnalignedBoundary)
    ));
    assert_eq!(checkpoint(&world), before);

    world.enqueue(vec![event(
        stop, PriorityClass::Release, "publish-intermediate-stop", Action::Publish,
    )]).unwrap();
    let publication = world.advance_until(stop, generous_budget(), &mut Meter(1000));
    assert!(publication.is_complete(), "{:?}", publication.halt);
    assert_eq!(publication.boundaries.len(), 1);
    assert!(publication.boundaries[0].interval.is_none());
    assert_eq!(world.state().settled_intervals(), before.intervals);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), before.product_fg);
    assert!(matches!(state(&world.observe(&planner()).unwrap()), KnowledgeState::Pending { .. }));
}

#[test]
fn collecting_under_release_class_is_rejected_without_publishing_any_state() {
    let materials = Materials::new();
    let misplaced = event(
        SimTimeNs(HOUR_NS),
        PriorityClass::Release,
        "collection-in-wrong-class",
        Action::Collect { sample: 1, available: ANNOUNCED_RELEASE, announce: true },
    );
    let mut world = simulation(&materials, vec![misplaced]);
    let before = checkpoint(&world);
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(matches!(
        report.halt,
        Some(AdvanceError::Driver { source: DriverError::WrongEventClass, .. })
    ));
    assert_eq!(checkpoint(&world), before);
    assert!(world.driver().wakes().is_empty());
}

#[test]
fn insertion_order_changes_neither_native_history_nor_actor_transcript() {
    let materials = Materials::new();
    let scheduled = events(ANNOUNCED_RELEASE, true);
    let mut reversed = scheduled.clone();
    reversed.reverse();
    let mut first = simulation(&materials, scheduled);
    let mut second = simulation(&materials, reversed);
    assert_eq!(checkpoint(&first), checkpoint(&second));
    for world in [&mut first, &mut second] {
        let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
        assert!(report.is_complete(), "{:?}", report.halt);
    }
    assert_eq!(checkpoint(&first), checkpoint(&second));
    assert_eq!(
        first.observe(&planner()).unwrap().encode(),
        second.observe(&planner()).unwrap().encode(),
    );
}
