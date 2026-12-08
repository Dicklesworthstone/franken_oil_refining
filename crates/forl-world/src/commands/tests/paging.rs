//! Atomic delivery, authenticated continuation and permission binding.

use super::*;
use forl_gym_contract::{ObservationPageError, ObservationPageLimits};
use forl_observe::{AccessClass, ChannelDefinition, ChannelId, FreshnessPolicy};

fn channel_timeline(count: usize) -> ObservationTimeline {
    let definitions = (0..count).map(|index| ChannelDefinition {
        channel: ChannelId::parse(&format!("observed-channel-{index}")).unwrap(),
        access: AccessClass::Actor,
        freshness: FreshnessPolicy::Unlimited,
    }).collect();
    let mut timeline = ObservationTimeline::new(world(), SimTimeNs(0), definitions).unwrap();
    timeline.advance_to(SimTimeNs(0)).unwrap();
    timeline
}

#[test]
fn failed_page_construction_or_work_does_not_consume_the_wake() {
    let observations = timeline();
    let mut runtime = runtime(1, false);
    let before = runtime.evaluator_digest();
    let tiny = ObservationPageLimits::new(1, 1, 1).unwrap();
    assert!(matches!(runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(), tiny, &mut Meter(10),
    ), Err(WakeObservationError::Page(ObservationPageError::HeaderTooLarge { .. }))));
    assert_eq!(runtime.evaluator_digest(), before);
    // Admission spends the available unit; the final page charge stops after
    // building the candidate, before any coordinator/access/cache is published.
    let mut stopped = Meter(1);
    assert!(matches!(runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::default(), &mut stopped,
    ), Err(WakeObservationError::WorkStopped(Stop::Budget))));
    assert_eq!(stopped.0, 0);
    assert_eq!(runtime.evaluator_digest(), before);
    assert!(runtime.access.get(&owner()).unwrap().is_none());
    let (context, actor) = runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::default(), &mut Meter(2),
    ).unwrap();
    assert_eq!(actor.id(), context.id());
    assert_eq!(actor.seat(), context.seat());
    assert_eq!(actor.role(), context.role());
    assert_eq!(actor.at(), context.at());
    assert_eq!(actor.first_page().binding(), context.id());
    assert!(actor.first_page().channels().is_empty());
    assert_eq!(actor.first_page().next_cursor(), None);
}

#[test]
fn channel_bound_is_enforced_before_building_or_publishing_pages() {
    let observations = channel_timeline(3);
    let mut runtime = runtime(1, false);
    let before = runtime.evaluator_digest();
    let mut meter = Meter(10);
    assert!(matches!(runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::new(4096, 2, 2).unwrap(), &mut meter,
    ), Err(WakeObservationError::Page(ObservationPageError::ChannelLimit {
        actual: 3, limit: 2,
    }))));
    assert_eq!(runtime.evaluator_digest(), before);
    assert_eq!(meter.0, 9);
    runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::default(), &mut meter,
    ).unwrap();
}

#[test]
fn page_reads_authenticate_seat_and_exact_wake_before_interpreting_cursor() {
    let observations = timeline();
    let other = SeatId::parse("seat-other").unwrap();
    let mut runtime = Runtime::new(
        world(), SimTimeNs(0), PriorityOrder::canonical(vec!["Planner".into()]).unwrap(),
        vec![owner(), other.clone()].into_iter().map(|seat| DecisionSeat {
            seat, role: "Planner".into(), max_moves_per_wake: 1,
        }).collect(), Vec::new(), OrderRuntimeLimits::default(), IrCost(1000),
        Control { panic_on_action: false, value: 0 },
    ).unwrap();
    let (_, actor) = runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::default(), &mut Meter(10),
    ).unwrap();
    let (_, other_actor) = runtime.issue_paged_wake_with_access(
        &observations, &other, SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::default(), &mut Meter(10),
    ).unwrap();
    let before = runtime.evaluator_digest();
    for (seat, wake) in [
        (other.clone(), actor.id()), (owner(), other_actor.id()),
        (owner(), digest("forged-wake")),
        (SeatId::parse("seat-unregistered").unwrap(), actor.id()),
    ] {
        // Neither a valid cursor nor a malformed cursor should reveal which
        // pages the other wake contains, even with no remaining work budget.
        for cursor in [0, u64::MAX] {
            assert!(matches!(runtime.read_wake_page(&seat, wake, cursor, &mut Meter(0)),
                Err(WakeObservationError::InvalidWake)));
        }
    }
    assert!(matches!(runtime.read_wake_page(&owner(), actor.id(), 0, &mut Meter(0)),
        Err(WakeObservationError::WorkStopped(Stop::Budget))));
    assert!(matches!(runtime.read_wake_page(&owner(), actor.id(), u64::MAX, &mut Meter(1)),
        Err(WakeObservationError::Page(ObservationPageError::InvalidCursor { .. }))));
    let mut meter = Meter(1);
    assert_eq!(runtime.read_wake_page(&owner(), actor.id(), 0, &mut meter).unwrap(),
        *actor.first_page());
    assert_eq!(meter.0, 0);
    assert_eq!(runtime.evaluator_digest(), before);
    assert_eq!(runtime.access.len(), 2);
}

#[test]
fn failed_replacement_preserves_cached_pages_and_issued_permission() {
    let materials = Materials::new();
    let mut observations = timeline();
    let mut runtime = runtime(1, false);
    let (_, actor) = runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::notice_only(true),
        ObservationPageLimits::default(), &mut Meter(10),
    ).unwrap();
    let events = runtime.queue_batch(&owner(), actor.id(), SimTimeNs(0),
        vec![request(NativeCommand::Abstain)]).unwrap();
    let mut state = materials.state(0);
    execute(&mut runtime, &mut state, &observations, &events[0], &mut Meter(10)).unwrap();
    observations.advance_to(SimTimeNs(1)).unwrap();
    let before = runtime.evaluator_digest();
    assert!(matches!(runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(1), CommandAccess::ordinary(),
        ObservationPageLimits::new(1, 1, 1).unwrap(), &mut Meter(10),
    ), Err(WakeObservationError::Page(_))));
    assert_eq!(runtime.evaluator_digest(), before);
    assert_eq!(runtime.read_wake_page(&owner(), actor.id(), 0, &mut Meter(1)).unwrap(),
        *actor.first_page());
    let access = runtime.access.get(&owner()).unwrap().as_ref().unwrap();
    assert!(!access.access.economic_allowed());
    assert!(access.access.budget_exhausted());
    // A subsequent successful legacy wake has no page delivery contract and
    // must not accidentally keep serving the previous context's cache.
    let next = runtime.issue_wake(&observations, &owner(), SimTimeNs(1)).unwrap();
    assert!(runtime.access.get(&owner()).unwrap().as_ref().unwrap().pages.is_none());
    for wake in [actor.id(), next.id()] {
        assert!(matches!(runtime.read_wake_page(&owner(), wake, 0, &mut Meter(1)),
            Err(WakeObservationError::InvalidWake)));
    }
    assert_eq!(runtime.access.len(), 1);
}

#[test]
fn paged_delivery_keeps_notice_only_command_restrictions() {
    let materials = Materials::new();
    let observations = timeline();
    let mut runtime = runtime(2, true);
    let (_, actor) = runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::notice_only(true),
        ObservationPageLimits::default(), &mut Meter(10),
    ).unwrap();
    let before = runtime.evaluator_digest();
    assert!(matches!(runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::default(), &mut Meter(10),
    ), Err(WakeObservationError::Admission(DecisionAdmissionError::WakeOutstanding))));
    assert_eq!(runtime.evaluator_digest(), before);
    let events = runtime.queue_batch(&owner(), actor.id(), SimTimeNs(0), vec![
        request(NativeCommand::Direct(Direct(1))), request(NativeCommand::Abstain),
    ]).unwrap();
    let mut state = materials.state(0);
    let refused = execute(&mut runtime, &mut state, &observations, &events[0], &mut Meter(1))
        .unwrap();
    assert_eq!(refused.outcome.refusal(), Some(&DecisionRefusal::WakeBudgetExhausted));
    assert!(execute(&mut runtime, &mut state, &observations, &events[1], &mut Meter(1))
        .unwrap().outcome.is_applied());
    assert_eq!(runtime.read_wake_page(&owner(), actor.id(), 0, &mut Meter(1)).unwrap(),
        *actor.first_page());
}

#[test]
fn evaluator_checkpoint_binds_cache_bounds_without_disclosing_them_in_actor_identity() {
    let observations = timeline();
    let mut first = runtime(1, false);
    let mut second = first.clone();
    let (_, first_actor) = first.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::new(4096, 10, 10).unwrap(), &mut Meter(10),
    ).unwrap();
    let (_, second_actor) = second.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::new(4096, 20, 20).unwrap(), &mut Meter(10),
    ).unwrap();
    assert_eq!(first_actor, second_actor);
    assert_eq!(first_actor.digest(), second_actor.digest());
    assert_ne!(first.evaluator_digest(), second.evaluator_digest());
    let cloned = first.clone();
    assert_eq!(cloned.evaluator_digest(), first.evaluator_digest());
    assert_eq!(cloned.read_wake_page(&owner(), first_actor.id(), 0, &mut Meter(1)).unwrap(),
        *first_actor.first_page());
}

#[test]
fn paged_wake_issuance_does_not_require_cloning_native_control() {
    struct ControlWithoutClone;
    let observations = timeline();
    let mut runtime = NativeCommandRuntime::new(
        world(), SimTimeNs(0), PriorityOrder::canonical(vec!["Planner".into()]).unwrap(),
        vec![DecisionSeat { seat: owner(), role: "Planner".into(), max_moves_per_wake: 1 }],
        Vec::new(), OrderRuntimeLimits::default(), IrCost(10), ControlWithoutClone,
    ).unwrap();
    let (context, actor) = runtime.issue_paged_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::ordinary(),
        ObservationPageLimits::default(), &mut Meter(2),
    ).unwrap();
    assert_eq!(context.id(), actor.id());
}
