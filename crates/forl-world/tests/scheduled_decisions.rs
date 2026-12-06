//! Released evidence drives native controls inside the scheduled boundary.
#[allow(dead_code)]
#[path = "../examples/decided_dispatch.rs"]
mod fixture;

use fixture::{
    ANNOUNCED_RELEASE, ControlAction, ControlError, Driver, DriverError, FG_PER_GRAM,
    HOUR_NS, Materials, Meter, Scenario, channel, events, generous_budget, planner,
    policy, publication, simulation, tank, wake,
};
use forl_clock::{Digest32, PriorityClass, SimTimeNs};
use forl_flowsheet::network::Stop;
use forl_gym_contract::observation_types::{KnowledgeState, Rational};
use forl_observe::ActorSnapshot;
use forl_tankage::TankAvailability;
use forl_world::decisions::{DecisionAction, DecisionError, DecisionRefusal};
use forl_world::observations::{ObservationDriver, ObservationReadError};
use forl_world::scheduling::{
    AdvanceBudget, AdvanceError, BudgetKind, OperationalDriver, OperationalEffect,
    OperationalSimulation,
};

fn value(snapshot: &ActorSnapshot) -> &KnowledgeState<Rational> {
    &snapshot.channels().iter().find(|(id, _)| id == &channel()).unwrap().1.state
}

fn known_mass(snapshot: &ActorSnapshot) -> i128 {
    match value(snapshot) {
        KnowledgeState::Known { value, estimated: false } => {
            assert_eq!(value.den().get(), 1);
            value.num()
        }
        other => panic!("expected a released exact stock reading, got {other:?}"),
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    now: SimTimeNs,
    simulation: Digest32,
    history: Digest32,
    queue: Digest32,
    clocks: Digest32,
    driver: Digest32,
    observations: Digest32,
    physical: Digest32,
    physical_history: Digest32,
    intervals: u64,
    product_fg: u128,
    availability: [TankAvailability; 2],
    applied_changes: usize,
    wakes: Vec<Vec<u8>>,
    outcomes: Vec<(Digest32, Digest32)>,
}

fn checkpoint<'world>(world: &OperationalSimulation<'world, Driver<'world>>) -> Checkpoint {
    Checkpoint {
        now: world.now(),
        simulation: world.digest(),
        history: world.head(),
        queue: world.queue().digest(),
        clocks: world.clocks().digest(),
        driver: world.driver().digest(),
        observations: world.driver().observations().evaluator_digest(),
        physical: world.state().digest(),
        physical_history: world.state().head(),
        intervals: world.state().settled_intervals(),
        product_fg: world.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        availability: [
            world.state().farm().tank(&tank(3)).unwrap().availability(),
            world.state().farm().tank(&tank(4)).unwrap().availability(),
        ],
        applied_changes: world.driver().applied_changes(),
        wakes: world.driver().wakes().iter().map(ActorSnapshot::encode).collect(),
        outcomes: world.driver().outcomes().iter()
            .map(|(action, outcome)| (action.digest(), outcome.digest())).collect(),
    }
}

fn first_boundary<'world>(world: &mut OperationalSimulation<'world, Driver<'world>>) {
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(world.driver().wakes().len(), 1);
    assert_eq!(world.driver().outcomes().len(), 1);
    assert!(world.driver().outcomes()[0].0.is_abstention());
    assert!(world.driver().outcomes()[0].1.is_applied());
    assert_eq!(world.driver().applied_changes(), 0);
}

#[test]
fn released_stock_drives_a_native_stop_and_later_conflict_preserves_the_winner() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::StopThenConflict, events(ANNOUNCED_RELEASE, true));
    first_boundary(&mut world);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 514 * FG_PER_GRAM);
    assert!(matches!(value(&world.driver().wakes()[0]), KnowledgeState::Pending { .. }));

    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let classes: Vec<_> = report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .map(|event| event.key.class).collect();
    assert_eq!(classes, [PriorityClass::Release, PriorityClass::Wake,
        PriorityClass::ApplyMove, PriorityClass::ApplyMove]);
    let delivered = &world.driver().wakes()[1];
    assert_eq!(known_mass(delivered), (514 * FG_PER_GRAM) as i128);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);
    assert_eq!(delivered.citations().len(), 1);
    assert_eq!(delivered.citations()[0].key.sample, 1);

    let outcomes = world.driver().outcomes();
    assert_eq!(outcomes.len(), 3);
    assert_eq!(outcomes[1].1.identity().index, 0);
    assert_eq!(outcomes[2].1.identity().index, 1);
    assert!(outcomes[1].1.is_applied());
    assert_eq!(outcomes[2].1.refusal(), Some(&DecisionRefusal::SameTickConflict {
        winner: outcomes[1].1.identity().clone(),
        at: ANNOUNCED_RELEASE,
    }));
    let refusal = outcomes[2].1.refusal().unwrap();
    assert_eq!((refusal.code(), refusal.subcase(), refusal.exit_code()),
        (702, Some("same_tick_conflict"), 6));
    assert_eq!(world.driver().applied_changes(), 1);
    let receipts: Vec<_> = report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .filter_map(|event| match &event.effect {
            OperationalEffect::TankAvailability(receipt) => Some(receipt),
            _ => None,
        }).collect();
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0].at(), ANNOUNCED_RELEASE);
    assert_eq!(receipts[0].tank().tank(), &tank(3));
    assert_eq!(receipts[0].tank().before(), TankAvailability::InService);
    assert_eq!(receipts[0].tank().after(), TankAvailability::OutOfService);
    assert_eq!(receipts[0].after_state(), world.state().digest());
    assert_eq!(receipts[0].digest(), world.state().head());

    // The accepted action is a physical restriction: subsequent native
    // production cannot receive product into this tank. The failed interval
    // and its future publication cannot undo the earlier accepted stop.
    let later = SimTimeNs(3 * HOUR_NS);
    world.enqueue(vec![publication(later, "publish-after-native-stop")]).unwrap();
    let before = checkpoint(&world);
    let stopped = world.advance_until(later, generous_budget(), &mut Meter(1000));
    assert!(matches!(stopped.halt, Some(AdvanceError::Driver {
        event: None, source: DriverError::Observed(_), ..
    })));
    assert!(stopped.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::OutOfService);
    assert!(matches!(world.observe_as_of(&planner(), later), Err(ObservationReadError::FutureDecision)));
}

#[test]
fn undelivered_results_cannot_change_moves_and_later_release_requires_a_new_wake() {
    let materials = Materials::new();
    let late_at = SimTimeNs(3 * HOUR_NS);
    let mut late = simulation(&materials, Scenario::StopThenConflict, events(late_at, true));
    let mut later = simulation(&materials, Scenario::StopThenConflict, events(SimTimeNs(4 * HOUR_NS), true));
    let mut hidden = simulation(&materials, Scenario::StopThenConflict, events(late_at, false));
    let mut nanosecond_late = simulation(&materials, Scenario::StopThenConflict,
        events(SimTimeNs(ANNOUNCED_RELEASE.0 + 1), true));
    for world in [&mut late, &mut later, &mut hidden, &mut nanosecond_late] {
        let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
        assert!(report.is_complete(), "{:?}", report.halt);
        assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);
        assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::InService);
        assert!(world.driver().outcomes().iter().all(|(action, outcome)| action.is_abstention() && outcome.is_applied()));
        assert_eq!(world.driver().applied_changes(), 0);
    }
    let late_view = late.observe(&planner()).unwrap();
    let later_view = later.observe(&planner()).unwrap();
    assert_eq!(late_view.encode(), later_view.encode());
    assert_eq!(late_view.encode(), nanosecond_late.observe(&planner()).unwrap().encode());
    assert_eq!(checkpoint(&late).outcomes, checkpoint(&later).outcomes);
    assert_eq!(policy(&late_view, Scenario::StopThenConflict), vec![ControlAction::Abstain]);
    assert!(matches!(value(&late_view), KnowledgeState::Pending { .. }));
    assert!(matches!(value(&hidden.observe(&planner()).unwrap()), KnowledgeState::Unknown));

    // A new publication advances knowledge but never rewrites prior decisions.
    let previous_moves = checkpoint(&late).outcomes;
    let previous_wakes = checkpoint(&late).wakes;
    let released = late.advance_until(late_at, generous_budget(), &mut Meter(1000));
    assert!(released.is_complete(), "{:?}", released.halt);
    assert_eq!(known_mass(&late.observe(&planner()).unwrap()), (514 * FG_PER_GRAM) as i128);
    assert_eq!(checkpoint(&late).outcomes, previous_moves);
    assert_eq!(checkpoint(&late).wakes, previous_wakes);
    assert_eq!(late.driver().applied_changes(), 0);
    late.enqueue(vec![wake(late_at, "planner-after-actual-release")]).unwrap();
    let new_wake = late.advance_until(late_at, generous_budget(), &mut Meter(1000));
    assert!(new_wake.is_complete(), "{:?}", new_wake.halt);
    assert!(new_wake.boundaries.iter().all(|boundary| boundary.interval.is_none()));
    assert_eq!(late.driver().applied_changes(), 1);
    assert_eq!(late.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::OutOfService);
    assert_eq!(late.driver().wakes()[1].encode(), previous_wakes[1]);
}

#[test]
fn oversized_batch_refuses_before_any_native_or_adapter_effect() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::OverCap, events(ANNOUNCED_RELEASE, true));
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(world.driver().batch_refusals(), &[(ANNOUNCED_RELEASE, 2, 1)]);
    assert_eq!(world.driver().applied_changes(), 0);
    assert!(world.driver().outcomes().iter().all(|(action, outcome)| action.is_abstention() && outcome.is_applied()));
    assert!(report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .all(|event| !matches!(&event.effect, OperationalEffect::TankAvailability(_))));
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::InService);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);

    // A refused batch did not strand the seat's wake or acquire a tank claim.
    let later = SimTimeNs(3 * HOUR_NS);
    world.enqueue(vec![publication(later, "publish-after-cap"), wake(later, "wake-after-cap")]).unwrap();
    let next = world.advance_until(later, generous_budget(), &mut Meter(1000));
    assert!(next.is_complete(), "{:?}", next.halt);
    assert_eq!(world.driver().batch_refusals().len(), 2);
    assert_eq!(world.driver().applied_changes(), 0);
}

#[test]
fn ordinary_refusal_discards_only_that_move_and_does_not_poison_the_resource_claim() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::RefuseThenStop, events(ANNOUNCED_RELEASE, true));
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let outcomes = world.driver().outcomes();
    assert_eq!(outcomes.len(), 3);
    assert_eq!(outcomes[1].1.refusal(), Some(&DecisionRefusal::PrecheckFailed));
    assert!(outcomes[2].1.is_applied());
    assert_eq!(outcomes[2].1.identity().index, 1);
    // The refused adapter mutated its candidate tank and receipt log first;
    // leaking either would make the next stop fail or leave two changes.
    assert_eq!(world.driver().applied_changes(), 1);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::OutOfService);
    assert_eq!(world.state().farm().tank(&tank(4)).unwrap().availability(), TankAvailability::InService);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);
    assert_eq!(report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .filter(|event| matches!(&event.effect, OperationalEffect::TankAvailability(_))).count(), 1);
}

#[test]
fn fatal_after_a_successful_move_rolls_back_the_whole_current_boundary() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::FailAfterStop, events(ANNOUNCED_RELEASE, true));
    first_boundary(&mut world);
    let before = checkpoint(&world);
    let mut meter = Meter(1000);
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut meter);
    assert!(matches!(report.halt, Some(AdvanceError::Driver {
        source: DriverError::Decision(DecisionError::Adapter(ControlError::ScriptedFailure)), ..
    })));
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert!(meter.0 < 1000);
    assert!(matches!(value(&world.observe(&planner()).unwrap()), KnowledgeState::Pending { .. }));
}

#[test]
fn stopped_work_after_candidate_mutation_restores_native_and_actor_state_but_not_work() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::BudgetAfterStop, events(ANNOUNCED_RELEASE, true));
    first_boundary(&mut world);
    let before = checkpoint(&world);
    let mut meter = Meter(1000);
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut meter);
    assert!(matches!(report.halt, Some(AdvanceError::Driver {
        source: DriverError::Decision(DecisionError::WorkStopped(Stop::Budget)), ..
    })));
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert!(meter.0 < 1000);
}

#[test]
fn event_cap_after_first_move_restores_pending_context_and_retries_identically() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::StopThenConflict, events(ANNOUNCED_RELEASE, true));
    first_boundary(&mut world);
    let before = checkpoint(&world);
    let mut meter = Meter(1000);
    // Release, Wake and the accepted receiving stop execute tentatively. The
    // cap then stops the conflicting request before the boundary can publish.
    let stopped = world.advance_until(ANNOUNCED_RELEASE,
        AdvanceBudget { max_boundaries: 16, max_events: 3 }, &mut meter);
    assert!(matches!(stopped.halt, Some(AdvanceError::BudgetExhausted { kind: BudgetKind::Events, .. })));
    assert!(stopped.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert!(meter.0 < 1000);
    let retried = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut meter);
    assert!(retried.is_complete(), "{:?}", retried.halt);
    let mut reference = simulation(&materials, Scenario::StopThenConflict, events(ANNOUNCED_RELEASE, true));
    let uninterrupted = reference.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(uninterrupted.is_complete(), "{:?}", uninterrupted.halt);
    assert_eq!(checkpoint(&world), checkpoint(&reference));
}

#[test]
fn insertion_order_changes_neither_native_winner_nor_safe_actor_outcomes() {
    let materials = Materials::new();
    let scheduled = events(ANNOUNCED_RELEASE, true);
    let mut reversed = scheduled.clone();
    reversed.reverse();
    let mut first = simulation(&materials, Scenario::StopThenConflict, scheduled);
    let mut second = simulation(&materials, Scenario::StopThenConflict, reversed);
    assert_eq!(checkpoint(&first), checkpoint(&second));
    for world in [&mut first, &mut second] {
        let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
        assert!(report.is_complete(), "{:?}", report.halt);
    }
    assert_eq!(checkpoint(&first), checkpoint(&second));
}
