//! Standing-order lifecycle and checked actions inside native boundaries.
#[allow(dead_code)]
#[path = "../examples/ordered_dispatch.rs"]
mod fixture;

use fixture::{
    ANNOUNCED_RELEASE, ControlError, Driver, DriverError, FG_PER_GRAM, HOUR_NS,
    Materials, Meter, Scenario, channel, generous_budget, order_id, planner,
    publication, replacement_id, simulation, tank,
};
use forl_clock::{Digest32, PriorityClass, QueueError, SimTimeNs};
use forl_flowsheet::network::Stop;
use forl_gym_contract::observation_types::{KnowledgeState, Rational};
use forl_observe::ActorSnapshot;
use forl_tankage::TankAvailability;
use forl_world::observations::{ObservationDriver, ObservationReadError};
use forl_world::decisions::DecisionRefusal;
use forl_world::orders::{OrderActionKind, OrderError, OrderNotice, OrderNoticeKind, OrderStatus};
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
        other => panic!("expected the released exact sample, got {other:?}"),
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
    commands: Digest32,
    orders: Digest32,
    observations: Digest32,
    physical: Digest32,
    physical_history: Digest32,
    intervals: u64,
    product_fg: u128,
    availability: TankAvailability,
    applied_changes: usize,
    accepted_checks: usize,
    operations: u64,
    wakes: Vec<Vec<u8>>,
    wake_action_counts: Vec<usize>,
    outcomes: Vec<Digest32>,
    command_outcomes: Vec<Digest32>,
    notices: Vec<OrderNotice>,
    blocked: bool,
}

fn checkpoint<'world>(world: &OperationalSimulation<'world, Driver<'world>>) -> Checkpoint {
    Checkpoint {
        now: world.now(),
        simulation: world.digest(),
        history: world.head(),
        queue: world.queue().digest(),
        clocks: world.clocks().digest(),
        driver: world.driver().digest(),
        commands: world.driver().commands_digest(),
        orders: world.driver().orders_digest(),
        observations: world.driver().observations().evaluator_digest(),
        physical: world.state().digest(),
        physical_history: world.state().head(),
        intervals: world.state().settled_intervals(),
        product_fg: world.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        availability: world.state().farm().tank(&tank(3)).unwrap().availability(),
        applied_changes: world.driver().applied_changes(),
        accepted_checks: world.driver().accepted_checks(),
        operations: world.driver().operation_count(),
        wakes: world.driver().wakes().iter().map(ActorSnapshot::encode).collect(),
        wake_action_counts: world.driver().wake_action_counts().to_vec(),
        outcomes: world.driver().outcomes().iter().map(|outcome| outcome.digest()).collect(),
        command_outcomes: world.driver().command_outcomes().iter().map(|outcome| outcome.digest()).collect(),
        notices: world.driver().notices(),
        blocked: world.driver().is_blocked(),
    }
}

fn first_boundary<'world>(world: &mut OperationalSimulation<'world, Driver<'world>>) {
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(world.driver().operation_count(), 1);
    assert_eq!(world.driver().wakes().len(), 2);
    assert_eq!(world.driver().accepted_checks(), 1);
    assert_eq!(world.driver().applied_changes(), 0);
    assert!(world.driver().outcomes().iter().any(|outcome|
        outcome.at() == SimTimeNs(0) && outcome.status() == OrderStatus::Installed));
    assert!(world.driver().outcomes().iter().any(|outcome|
        outcome.at() == SimTimeNs(HOUR_NS)
            && outcome.action_kind() == Some(OrderActionKind::Fallback)));
}

#[test]
fn installed_order_acts_on_a_released_sample_before_the_actor_abstains() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::OnTime, false);
    let install = world.advance_until(SimTimeNs(0), generous_budget(), &mut Meter(1000));
    assert!(install.is_complete(), "{:?}", install.halt);
    assert_eq!(install.boundaries.iter().flat_map(|boundary| &boundary.events)
        .map(|event| event.key.class).collect::<Vec<_>>(),
        [PriorityClass::Wake, PriorityClass::ApplyMove]);
    first_boundary(&mut world);
    assert!(matches!(value(&world.driver().wakes()[1]), KnowledgeState::Pending { .. }));

    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let classes: Vec<_> = report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .map(|event| event.key.class).collect();
    assert_eq!(classes, [
        PriorityClass::Release, PriorityClass::Execute, PriorityClass::Wake, PriorityClass::ApplyMove,
    ]);
    assert_eq!(world.driver().operation_count(), 1);
    assert_eq!(world.driver().wake_action_counts(), &[0, 1, 2]);
    assert_eq!(known_mass(&world.driver().wakes()[2]), (514 * FG_PER_GRAM) as i128);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);
    assert_eq!(world.driver().applied_changes(), 1);
    assert_eq!(world.driver().accepted_checks(), 2);
    assert!(world.driver().outcomes().iter().any(|outcome|
        outcome.at() == ANNOUNCED_RELEASE
            && outcome.action_kind() == Some(OrderActionKind::Rule { index: 0 })
            && outcome.is_applied()));
    let native = report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .find_map(|event| match &event.effect {
            OperationalEffect::TankAvailability(receipt) => Some(receipt),
            _ => None,
        }).unwrap();
    assert_eq!(native.tank().tank(), &tank(3));
    assert_eq!(native.tank().after(), TankAvailability::OutOfService);
    assert_eq!(native.after_state(), world.state().digest());
    assert_eq!(native.digest(), world.state().head());

    // The action changed the real receiving path. A failed subsequent native
    // interval cannot restore receiving or publish its planned future reading.
    let later = SimTimeNs(3 * HOUR_NS);
    world.enqueue(vec![publication(later, "publication-after-automatic-stop")]).unwrap();
    let before = checkpoint(&world);
    let stopped = world.advance_until(later, generous_budget(), &mut Meter(1000));
    assert!(matches!(stopped.halt, Some(AdvanceError::Driver {
        event: None, source: DriverError::Observed(_), ..
    })));
    assert_eq!(checkpoint(&world), before);
    assert!(matches!(world.observe_as_of(&planner(), later), Err(ObservationReadError::FutureDecision)));
}

#[test]
fn pending_unknown_and_exhausted_policy_cost_use_the_same_checked_native_fallback() {
    let materials = Materials::new();
    for scenario in [Scenario::Late, Scenario::Hidden, Scenario::PolicyBudget] {
        let mut world = simulation(&materials, scenario, false);
        let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
        assert!(report.is_complete(), "{:?}", report.halt);
        assert_eq!(world.driver().operation_count(), 1);
        assert_eq!(world.driver().accepted_checks(), 2);
        assert_eq!(world.driver().applied_changes(), 0);
        assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::InService);
        assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);
        let actions: Vec<_> = world.driver().outcomes().iter()
            .filter_map(|outcome| outcome.action_kind()).collect();
        assert_eq!(actions, [OrderActionKind::Fallback, OrderActionKind::Fallback]);
        let snapshot = world.observe(&planner()).unwrap();
        match scenario {
            Scenario::Late => assert!(matches!(value(&snapshot), KnowledgeState::Pending { .. })),
            Scenario::Hidden => assert!(matches!(value(&snapshot), KnowledgeState::Unknown)),
            Scenario::PolicyBudget => assert_eq!(known_mass(&snapshot), (514 * FG_PER_GRAM) as i128),
            _ => unreachable!(),
        }
        assert!(!world.driver().is_blocked());
    }
}

#[test]
fn renewal_precedes_expiry_and_expiry_prevents_a_rule_at_the_exact_release_time() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::Expiring, false);
    first_boundary(&mut world);
    let renewal: Vec<_> = world.driver().notices().into_iter()
        .filter(|notice| notice.kind() == OrderNoticeKind::Expiring).collect();
    assert_eq!(renewal.len(), 1);
    assert_eq!(renewal[0].at(), SimTimeNs(HOUR_NS));
    assert_eq!(renewal[0].seat(), &planner());
    assert_eq!(renewal[0].order(), &order_id());

    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let classes: Vec<_> = report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .map(|event| event.key.class).collect();
    let expired = classes.iter().position(|class| *class == PriorityClass::Expire).unwrap();
    let released = classes.iter().position(|class| *class == PriorityClass::Release).unwrap();
    let executed = classes.iter().position(|class| *class == PriorityClass::Execute).unwrap();
    let wake = classes.iter().position(|class| *class == PriorityClass::Wake).unwrap();
    assert!(expired < released && released < executed && executed < wake);
    assert_eq!(known_mass(&world.observe(&planner()).unwrap()), (514 * FG_PER_GRAM) as i128);
    assert_eq!(world.driver().accepted_checks(), 2, "explicit tick and generated expiry fallback must coalesce");
    assert_eq!(world.driver().applied_changes(), 0);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::InService);
    assert!(world.driver().outcomes().iter().any(|outcome|
        outcome.at() == ANNOUNCED_RELEASE && outcome.status() == OrderStatus::Expired));
    assert!(!world.driver().outcomes().iter().any(|outcome|
        matches!(outcome.action_kind(), Some(OrderActionKind::Rule { .. }))));
    assert!(world.driver().notices().iter().any(|notice|
        notice.at() == ANNOUNCED_RELEASE && notice.kind() == OrderNoticeKind::Expired));
}

#[test]
fn class_nine_replacement_changes_the_next_automatic_rule_without_reinstalling_the_old_one() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::Replace, false);
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(world.driver().operation_count(), 2);
    assert!(world.driver().outcomes().iter().any(|outcome|
        outcome.at() == SimTimeNs(HOUR_NS) && outcome.status() == OrderStatus::Replaced));
    let later = world.driver().outcomes().iter().find(|outcome|
        outcome.at() == ANNOUNCED_RELEASE && outcome.action_kind().is_some()).unwrap();
    assert_eq!(later.order(), Some(&replacement_id()));
    assert_eq!(later.action_kind(), Some(OrderActionKind::Fallback));
    assert_eq!(world.driver().applied_changes(), 0);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::InService);
    assert_eq!(known_mass(&world.observe(&planner()).unwrap()), (514 * FG_PER_GRAM) as i128);
}

#[test]
fn class_nine_revocation_applies_checked_fallback_and_prevents_later_automatic_stop() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::Revoke, false);
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(world.driver().operation_count(), 2);
    let revoked = world.driver().outcomes().iter()
        .find(|outcome| outcome.status() == OrderStatus::Revoked).unwrap();
    assert_eq!(revoked.at(), SimTimeNs(HOUR_NS));
    assert_eq!(revoked.action_kind(), Some(OrderActionKind::Fallback));
    assert!(world.driver().accepted_checks() >= 2);
    assert_eq!(world.driver().applied_changes(), 0);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::InService);
    assert!(!world.driver().outcomes().iter().any(|outcome|
        outcome.at() == ANNOUNCED_RELEASE
            && matches!(outcome.action_kind(), Some(OrderActionKind::Rule { .. }))));
    assert!(world.driver().notices().iter().any(|notice|
        notice.kind() == OrderNoticeKind::Revoked && notice.seat() == &planner()));
}

#[test]
fn infeasible_fallback_is_replaced_by_a_checked_native_reference_and_owner_notice() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::FallbackInfeasible, false);
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert!(matches!(value(&world.observe(&planner()).unwrap()), KnowledgeState::Pending { .. }));
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);
    assert_eq!(world.driver().accepted_checks(), 2, "one prior fallback and one checked reference");
    assert_eq!(world.driver().applied_changes(), 1);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::OutOfService);
    assert!(world.driver().is_blocked());
    let reference = world.driver().outcomes().iter().find(|outcome|
        outcome.at() == ANNOUNCED_RELEASE && outcome.action_kind() == Some(OrderActionKind::Reference)).unwrap();
    assert!(reference.is_applied());
    assert!(reference.is_blocked());
    assert!(world.driver().notices().iter().any(|notice|
        notice.at() == ANNOUNCED_RELEASE && notice.seat() == &planner()
            && matches!(notice.kind(), OrderNoticeKind::FallbackFired { infeasible: true })));
    assert_eq!(report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .filter(|event| matches!(&event.effect, OperationalEffect::TankAvailability(_))).count(), 1);
}

#[test]
fn fatal_after_a_native_order_mutation_restores_the_entire_current_boundary() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::FatalAfterChange, false);
    first_boundary(&mut world);
    let before = checkpoint(&world);
    let mut meter = Meter(1000);
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut meter);
    assert!(matches!(report.halt, Some(AdvanceError::Driver {
        source: DriverError::Order(OrderError::Adapter(ControlError::ScriptedFailure)), ..
    })));
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert!(meter.0 < 1000);
    assert!(matches!(value(&world.observe(&planner()).unwrap()), KnowledgeState::Pending { .. }));
}

#[test]
fn global_work_stop_rolls_back_native_order_and_actor_state_without_refunding_work() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::BudgetAfterChange, false);
    first_boundary(&mut world);
    let before = checkpoint(&world);
    let mut meter = Meter(1000);
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut meter);
    assert!(matches!(report.halt, Some(AdvanceError::Driver {
        source: DriverError::Order(OrderError::WorkStopped(Stop::Budget)), ..
    })));
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert!(meter.0 < 1000);
}

#[test]
fn event_cap_after_class_seven_discards_receipts_and_retries_identically() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::OnTime, false);
    first_boundary(&mut world);
    let before = checkpoint(&world);
    let mut meter = Meter(1000);
    let stopped = world.advance_until(ANNOUNCED_RELEASE,
        AdvanceBudget { max_boundaries: 16, max_events: 2 }, &mut meter);
    assert!(matches!(stopped.halt, Some(AdvanceError::BudgetExhausted { kind: BudgetKind::Events, .. })));
    assert!(stopped.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert!(meter.0 < 1000);
    let retry = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut meter);
    assert!(retry.is_complete(), "{:?}", retry.halt);
    let mut reference = simulation(&materials, Scenario::OnTime, false);
    let uninterrupted = reference.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(uninterrupted.is_complete(), "{:?}", uninterrupted.halt);
    assert_eq!(checkpoint(&world), checkpoint(&reference));
}

#[test]
fn insertion_order_preserves_automatic_actions_notices_and_native_history() {
    let materials = Materials::new();
    for scenario in [Scenario::OnTime, Scenario::Expiring, Scenario::FallbackInfeasible] {
        let mut first = simulation(&materials, scenario, false);
        let mut second = simulation(&materials, scenario, true);
        assert_eq!(checkpoint(&first), checkpoint(&second));
        for world in [&mut first, &mut second] {
            let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
            assert!(report.is_complete(), "{:?}", report.halt);
        }
        assert_eq!(checkpoint(&first), checkpoint(&second));
    }
}

#[test]
fn native_shutdown_and_owner_revocation_share_one_class_nine_resource_claim() {
    let materials = Materials::new();
    for (scenario, direct_wins) in [
        (Scenario::DirectBeforeRevoke, true),
        (Scenario::RevokeBeforeDirect, false),
    ] {
        let mut world = simulation(&materials, scenario, false);
        let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
        assert!(report.is_complete(), "{:?}", report.halt);
        let outcomes = world.driver().command_outcomes();
        assert_eq!(outcomes.len(), 3, "installation plus the two-command owner batch");
        let winner = &outcomes[1];
        let loser = &outcomes[2];
        assert!(winner.is_applied());
        assert_eq!(winner.identity().index, 0);
        assert_eq!(loser.identity().index, 1);
        assert_eq!(loser.refusal(), Some(&DecisionRefusal::SameTickConflict {
            winner: winner.identity().clone(), at: SimTimeNs(HOUR_NS),
        }));
        assert_eq!(world.driver().operation_count(), 2);
        assert_eq!(world.driver().accepted_checks(), 2,
            "the automatic fallback and the winner run, but the losing move never reaches control");
        assert_eq!(world.driver().applied_changes(), usize::from(direct_wins));
        let product = world.state().farm().tank(&tank(3)).unwrap();
        assert_eq!(product.mass_fg(), 514 * FG_PER_GRAM);
        assert_eq!(product.availability(), if direct_wins {
            TankAvailability::OutOfService
        } else {
            TankAvailability::InService
        });
        assert_eq!(world.driver().outcomes().iter().any(|outcome|
            outcome.status() == OrderStatus::Revoked), !direct_wins);
        assert_eq!(world.driver().notices().iter().any(|notice|
            notice.kind() == OrderNoticeKind::Revoked), !direct_wins);
        let native_changes = report.boundaries.iter().flat_map(|boundary| &boundary.events)
            .filter(|event| matches!(&event.effect, OperationalEffect::TankAvailability(_))).count();
        assert_eq!(native_changes, usize::from(direct_wins));
        assert_eq!(world.driver().wake_action_counts(), &[0, 1],
            "Class-7 execution is visible before the mixed batch is authored");
    }
}

#[test]
fn a_later_event_stop_rolls_back_the_winning_native_move_and_its_shared_admission() {
    let materials = Materials::new();
    for scenario in [Scenario::DirectBeforeRevoke, Scenario::RevokeBeforeDirect] {
        let mut reference = simulation(&materials, scenario, false);
        let installed = reference.advance_until(SimTimeNs(0), generous_budget(), &mut Meter(1000));
        assert!(installed.is_complete(), "{:?}", installed.halt);
        let accepted = reference.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
        assert!(accepted.is_complete(), "{:?}", accepted.halt);
        let classes: Vec<_> = accepted.boundaries.iter().flat_map(|boundary| &boundary.events)
            .map(|event| event.key.class).collect();
        let first_move = classes.iter().position(|class| *class == PriorityClass::ApplyMove).unwrap();
        assert_eq!(&classes[first_move..], &[PriorityClass::ApplyMove, PriorityClass::ApplyMove]);

        let mut world = simulation(&materials, scenario, false);
        let installed = world.advance_until(SimTimeNs(0), generous_budget(), &mut Meter(1000));
        assert!(installed.is_complete(), "{:?}", installed.halt);
        let before = checkpoint(&world);
        let mut meter = Meter(1000);
        let stopped = world.advance_until(
            SimTimeNs(HOUR_NS),
            AdvanceBudget { max_boundaries: 16, max_events: (first_move + 1) as u64 },
            &mut meter,
        );
        assert!(matches!(stopped.halt, Some(AdvanceError::BudgetExhausted {
            at: SimTimeNs(HOUR_NS), kind: BudgetKind::Events,
        })));
        assert!(stopped.boundaries.is_empty());
        assert_eq!(checkpoint(&world), before);
        assert!(meter.0 < 1000);
        let spent_after_failure = meter.0;
        let retried = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
        assert!(retried.is_complete(), "{:?}", retried.halt);
        assert!(meter.0 < spent_after_failure);
        assert_eq!(checkpoint(&world), checkpoint(&reference));
        assert_eq!(
            retried.boundaries.iter().map(|boundary| boundary.receipt.digest()).collect::<Vec<_>>(),
            accepted.boundaries.iter().map(|boundary| boundary.receipt.digest()).collect::<Vec<_>>(),
        );
    }
}

#[test]
fn lifecycle_queue_rejection_rolls_back_installation_and_snapshot_retry_replays() {
    let materials = Materials::new();
    let mut reference = simulation(&materials, Scenario::OnTime, false);
    let accepted = reference.advance_until(SimTimeNs(0), generous_budget(), &mut Meter(1000));
    assert!(accepted.is_complete(), "{:?}", accepted.halt);
    // Obtain the real generated expiry from an independent accepted run. No
    // test duplicates the runtime's event-id or payload hashing algorithm.
    let mut pending = reference.queue().clone();
    let expiry = loop {
        let event = pending.peek().expect("installation must schedule expiry").clone();
        pending.acknowledge(event.key(), event.payload_digest()).unwrap();
        if event.key().class == PriorityClass::Expire && event.key().t == SimTimeNs(3 * HOUR_NS) {
            break event;
        }
    };
    let expiry_id = expiry.key().id;
    let mut world = simulation(&materials, Scenario::OnTime, false);
    let clean = world.snapshot();
    world.enqueue(vec![expiry]).unwrap();
    let before = checkpoint(&world);
    let mut meter = Meter(1000);
    let stopped = world.advance_until(SimTimeNs(0), generous_budget(), &mut meter);
    assert!(matches!(stopped.halt,
        Some(AdvanceError::Queue(QueueError::DuplicateId(id))) if id == expiry_id));
    assert!(stopped.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert!(world.driver().command_outcomes().is_empty());
    assert!(world.driver().outcomes().is_empty());
    assert!(world.driver().notices().is_empty());
    assert!(meter.0 < 1000);
    let spent_after_failure = meter.0;
    world.restore(&clean).unwrap();
    assert_eq!(meter.0, spent_after_failure);
    let retried = world.advance_until(SimTimeNs(0), generous_budget(), &mut meter);
    assert!(retried.is_complete(), "{:?}", retried.halt);
    assert!(meter.0 < spent_after_failure);
    assert_eq!(checkpoint(&world), checkpoint(&reference));
    assert_eq!(retried.boundaries[0].receipt.digest(), accepted.boundaries[0].receipt.digest());
}
