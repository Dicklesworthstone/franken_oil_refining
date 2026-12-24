//! Native attention has one owner/time slot, finite economic credit and a
//! separate mandatory inbox. Notice cases use actual accepted order execution.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/ordered_dispatch.rs"]
mod fixture;

use forl_clock::{ClockName, EventKey, PriorityClass, PriorityOrder, SimTimeNs, StableId};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{Digest32, SeatId, WorldId};
use forl_world::orders::{OrderNotice, OrderNoticeAttention, OrderNoticeKind};
use forl_world::wakes::{NativeWakeRuntime, WakeError, WakeRuntimeLimits, WakeSeat};

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        if units.0 > self.0 { return Err(Stop::Budget); }
        self.0 -= units.0;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits { WorkUnits(self.0) }
}

fn clock() -> ClockName { ClockName::parse("planner-clock").unwrap() }
fn second_clock() -> ClockName { ClockName::parse("review-clock").unwrap() }
fn other() -> SeatId { SeatId::parse("seat-a-scheduler").unwrap() }

fn runtime(budget: u32, limits: WakeRuntimeLimits) -> NativeWakeRuntime {
    NativeWakeRuntime::new(
        fixture::world_id(), SimTimeNs(0),
        PriorityOrder::canonical(vec!["Planner".into(), "Scheduler".into()]).unwrap(),
        vec![
            WakeSeat {
                seat: fixture::planner(), role: "Planner".into(),
                clocks: vec![clock(), second_clock()], budget_per_season: budget,
            },
            WakeSeat {
                seat: other(), role: "Scheduler".into(),
                clocks: vec![clock()], budget_per_season: budget,
            },
        ],
        limits,
    ).unwrap()
}

fn source(notice: &OrderNotice, class: PriorityClass, label: &str) -> EventKey {
    EventKey { t: notice.at(), class, id: StableId::logical(label, &[notice.id().as_bytes()]) }
}

fn native_notices(scenario: fixture::Scenario) -> Vec<OrderNotice> {
    let materials = fixture::Materials::new();
    let mut world = fixture::simulation(&materials, scenario, false);
    let result = world.advance_until(
        SimTimeNs(fixture::HOUR_NS), fixture::generous_budget(), &mut fixture::Meter(100_000),
    );
    assert!(result.is_complete());
    world.driver().notices()
}

fn renewal() -> OrderNotice {
    native_notices(fixture::Scenario::OnTime).into_iter()
        .find(|notice| notice.kind() == OrderNoticeKind::Expiring).unwrap()
}

fn revocation() -> OrderNotice {
    native_notices(fixture::Scenario::Revoke).into_iter()
        .find(|notice| notice.kind() == OrderNoticeKind::Revoked).unwrap()
}

#[test]
fn coalesced_clock_causes_keep_the_queued_payload_immutable_and_spend_one_credit() {
    let mut first = runtime(1, WakeRuntimeLimits::default());
    let mut reverse = first.clone();
    let mut meter = Meter(1000);
    let seat = fixture::planner();
    let at = SimTimeNs(17);
    let first_event = first.request_clock(&seat, at, &clock(), &mut meter).unwrap().events.remove(0);
    let payload = first_event.digest();
    assert!(first.request_clock(&seat, at, &second_clock(), &mut meter).unwrap().events.is_empty());
    assert!(first.request_clock(&seat, at, &clock(), &mut meter).unwrap().events.is_empty());
    let reverse_event = reverse.request_clock(&seat, at, &second_clock(), &mut meter).unwrap().events.remove(0);
    assert!(reverse.request_clock(&seat, at, &clock(), &mut meter).unwrap().events.is_empty());
    assert_eq!(payload, first_event.digest());
    assert_eq!(payload, reverse_event.digest());
    assert_eq!(first.evaluator_digest(), reverse.evaluator_digest());
    assert_eq!(first.used(&seat).unwrap(), 0);
    let one = first.handle(first_event.key(), first_event.within(), first_event.payload(), &mut meter).unwrap();
    let two = reverse.handle(reverse_event.key(), reverse_event.within(), reverse_event.payload(), &mut meter).unwrap();
    assert_eq!(one, two);
    assert_eq!(one.ordinary_causes().len(), 2);
    assert!(one.access().unwrap().economic_allowed());
    assert_eq!(first.used(&seat).unwrap(), 1);
    assert_eq!(first.remaining(&seat).unwrap(), 0);
    assert_eq!(first.evaluator_digest(), reverse.evaluator_digest());
}

#[test]
fn budget_exhaustion_is_710_without_opening_an_economic_context() {
    let mut wakes = runtime(1, WakeRuntimeLimits::default());
    let mut meter = Meter(1000);
    let seat = fixture::planner();
    for (at, admitted) in [(SimTimeNs(0), true), (SimTimeNs(1), false)] {
        let event = wakes.request_clock(&seat, at, &clock(), &mut meter).unwrap().events.remove(0);
        let delivery = wakes.handle(event.key(), event.within(), event.payload(), &mut meter).unwrap();
        assert_eq!(delivery.ordinary_admitted(), admitted);
        assert_eq!(delivery.refusal_code(), if admitted { None } else { Some(710) });
        assert_eq!(delivery.refusal_exit(), if admitted { None } else { Some(4) });
        assert_eq!(delivery.access().is_some(), admitted);
    }
    assert_eq!(wakes.used_budget(&seat).unwrap(), 1);
    assert_eq!(wakes.used(&other()).unwrap(), 0);
}

#[test]
fn role_order_and_owner_budgets_are_independent_of_request_order() {
    let mut wakes = runtime(1, WakeRuntimeLimits::default());
    let mut meter = Meter(1000);
    let other_event = wakes.request_clock(&other(), SimTimeNs(0), &clock(), &mut meter).unwrap().events.remove(0);
    let owner_event = wakes.request_clock(&fixture::planner(), SimTimeNs(0), &clock(), &mut meter).unwrap().events.remove(0);
    let before = wakes.evaluator_digest();
    assert!(matches!(wakes.handle(other_event.key(), other_event.within(), other_event.payload(), &mut meter),
        Err(WakeError::EarlierWakePending)));
    assert_eq!(wakes.evaluator_digest(), before);
    for event in [owner_event, other_event] {
        let delivery = wakes.handle(event.key(), event.within(), event.payload(), &mut meter).unwrap();
        assert!(delivery.access().unwrap().economic_allowed());
    }
    assert_eq!(wakes.used(&fixture::planner()).unwrap(), 1);
    assert_eq!(wakes.used(&other()).unwrap(), 1);
}

#[test]
fn cancelled_or_capacity_limited_delivery_does_not_spend_credit_or_retire_the_slot() {
    let mut wakes = runtime(1, WakeRuntimeLimits::default());
    let event = wakes.request_clock(&fixture::planner(), SimTimeNs(0), &clock(), &mut Meter(20)).unwrap().events.remove(0);
    let before = wakes.evaluator_digest();
    assert!(matches!(wakes.handle(event.key(), event.within(), event.payload(), &mut Meter(1)),
        Err(WakeError::WorkStopped(Stop::Budget))));
    assert_eq!(wakes.evaluator_digest(), before);
    assert_eq!(wakes.used(&fixture::planner()).unwrap(), 0);
    assert_eq!(wakes.pending_slots(), 1);
    assert!(wakes.handle(event.key(), event.within(), event.payload(), &mut Meter(20)).unwrap().ordinary_admitted());
    let accepted = wakes.evaluator_digest();
    assert!(matches!(wakes.handle(event.key(), event.within(), event.payload(), &mut Meter(20)), Err(WakeError::ClosedSlot)));
    assert_eq!(wakes.evaluator_digest(), accepted);
    assert!(matches!(wakes.request_clock(&fixture::planner(), SimTimeNs(0), &clock(), &mut Meter(20)),
        Err(WakeError::ClosedSlot)));
}

#[test]
fn pending_and_cause_capacity_fail_before_publishing_any_change() {
    let limits = WakeRuntimeLimits { max_pending_slots: 1, max_causes_per_slot: 1, ..WakeRuntimeLimits::default() };
    let mut wakes = runtime(1, limits);
    let mut meter = Meter(1000);
    wakes.request_clock(&fixture::planner(), SimTimeNs(0), &clock(), &mut meter).unwrap();
    let before = wakes.evaluator_digest();
    assert!(matches!(wakes.request_clock(&fixture::planner(), SimTimeNs(1), &clock(), &mut meter),
        Err(WakeError::PendingCapacity)));
    assert!(matches!(wakes.request_clock(&fixture::planner(), SimTimeNs(0), &second_clock(), &mut meter),
        Err(WakeError::CauseCapacity)));
    assert_eq!(wakes.evaluator_digest(), before);
    let unknown = ClockName::parse("unregistered-clock").unwrap();
    assert!(matches!(wakes.request_clock(&fixture::planner(), SimTimeNs(0), &unknown, &mut meter),
        Err(WakeError::UnknownClock)));
    assert_eq!(wakes.evaluator_digest(), before);
}

#[test]
fn mandatory_renewal_coalesces_with_an_exhausted_clock_without_losing_owner_payload() {
    let notice = renewal();
    assert_eq!(notice.attention(), OrderNoticeAttention::Mandatory);
    let mut wakes = runtime(0, WakeRuntimeLimits::default());
    let mut meter = Meter(1000);
    let clock_event = wakes.request_clock(notice.seat(), notice.at(), &clock(), &mut meter).unwrap().events.remove(0);
    let schedule = wakes.ingest_notices(source(&notice, PriorityClass::Expire, "renew"), std::slice::from_ref(&notice), None, &mut meter).unwrap();
    assert!(schedule.events.is_empty());
    let delivery = wakes.handle(clock_event.key(), clock_event.within(), clock_event.payload(), &mut meter).unwrap();
    assert_eq!(delivery.notices(), std::slice::from_ref(&notice));
    assert_eq!(delivery.refusal_code(), Some(710));
    let access = delivery.access().unwrap();
    assert!(!access.economic_allowed());
    assert!(access.budget_exhausted());
    assert_eq!(wakes.used(notice.seat()).unwrap(), 0);
    assert_eq!(wakes.notices(notice.seat()).unwrap(), vec![notice.clone()]);
    assert!(!wakes.acknowledge(&other(), notice.id()).unwrap());
    assert!(wakes.acknowledge(notice.seat(), notice.id()).unwrap());
    assert!(!wakes.acknowledge(notice.seat(), notice.id()).unwrap());
    assert!(wakes.notices(notice.seat()).unwrap().is_empty());
}

#[test]
fn mandatory_only_wake_does_not_spend_available_economic_credit() {
    let notice = renewal();
    let mut wakes = runtime(3, WakeRuntimeLimits::default());
    let mut meter = Meter(1000);
    let schedule = wakes.ingest_notices(source(&notice, PriorityClass::Expire, "renew"), std::slice::from_ref(&notice), None, &mut meter).unwrap();
    assert_eq!(schedule.publication_times, vec![notice.at()]);
    assert_eq!(schedule.events.len(), 1);
    let event = &schedule.events[0];
    let delivery = wakes.handle(event.key(), event.within(), event.payload(), &mut meter).unwrap();
    assert!(delivery.ordinary_causes().is_empty());
    assert_eq!(delivery.refusal_code(), None);
    let access = delivery.access().unwrap();
    assert!(!access.economic_allowed());
    assert!(!access.budget_exhausted());
    assert_eq!(wakes.remaining(notice.seat()).unwrap(), 3);
}

#[test]
fn class_nine_delivery_is_immediate_inbox_only_and_replay_cannot_resurrect_acknowledged_notice() {
    let notice = revocation();
    let mut wakes = runtime(0, WakeRuntimeLimits::default());
    let mut meter = Meter(1000);
    let source = source(&notice, PriorityClass::ApplyMove, "revoke");
    let schedule = wakes.ingest_notices(source, std::slice::from_ref(&notice), None, &mut meter).unwrap();
    assert!(schedule.events.is_empty());
    assert!(schedule.publication_times.is_empty());
    assert_eq!(wakes.notices(notice.seat()).unwrap(), vec![notice.clone()]);
    assert!(wakes.acknowledge(notice.seat(), notice.id()).unwrap());
    let after_ack = wakes.evaluator_digest();
    assert!(wakes.ingest_notices(source, std::slice::from_ref(&notice), None, &mut meter).unwrap().events.is_empty());
    assert_eq!(wakes.evaluator_digest(), after_ack);
    assert!(wakes.notices(notice.seat()).unwrap().is_empty());
    let second_source = EventKey { id: StableId::logical("another-source", &[]), ..source };
    assert!(wakes.ingest_notices(second_source, std::slice::from_ref(&notice), None, &mut meter).unwrap().events.is_empty());
    assert!(wakes.notices(notice.seat()).unwrap().is_empty());
}

#[test]
fn class_nine_followup_requires_an_explicit_strictly_later_instant() {
    let notice = revocation();
    let mut wakes = runtime(0, WakeRuntimeLimits::default());
    let mut meter = Meter(1000);
    let source = source(&notice, PriorityClass::ApplyMove, "revoke");
    let before = wakes.evaluator_digest();
    assert!(matches!(wakes.ingest_notices(source, std::slice::from_ref(&notice), Some(notice.at()), &mut meter),
        Err(WakeError::InvalidFollowup)));
    assert_eq!(wakes.evaluator_digest(), before);
    let later = SimTimeNs(notice.at().0 + fixture::HOUR_NS);
    let schedule = wakes.ingest_notices(source, std::slice::from_ref(&notice), Some(later), &mut meter).unwrap();
    assert_eq!(schedule.publication_times, vec![later]);
    assert_eq!(schedule.events.len(), 1);
    assert_eq!(schedule.events[0].key().t, later);
    assert_eq!(wakes.notices(notice.seat()).unwrap(), vec![notice.clone()]);
    let event = &schedule.events[0];
    let delivery = wakes.handle(event.key(), event.within(), event.payload(), &mut meter).unwrap();
    assert_eq!(delivery.notices(), &[notice]);
    assert!(!delivery.access().unwrap().economic_allowed());
}

#[test]
fn informational_fallback_does_not_wake_or_fill_mandatory_inbox() {
    let notice = native_notices(fixture::Scenario::OnTime).into_iter()
        .find(|notice| matches!(notice.kind(), OrderNoticeKind::FallbackFired { infeasible: false })).unwrap();
    assert_eq!(notice.attention(), OrderNoticeAttention::Informational);
    assert!(!notice.ordinary_wake_requested());
    let mut wakes = runtime(0, WakeRuntimeLimits::default());
    let schedule = wakes.ingest_notices(source(&notice, PriorityClass::Execute, "fallback"), std::slice::from_ref(&notice), None, &mut Meter(1000)).unwrap();
    assert!(schedule.events.is_empty());
    assert!(wakes.notices(notice.seat()).unwrap().is_empty());
}

/// A notice that wakes nobody and waits for nobody leaves only its receipts behind. The digest still tells which event brought it (RC-18.4).
#[test]
fn receipts_that_leave_nothing_else_are_in_the_digest() {
    let notice = native_notices(fixture::Scenario::OnTime).into_iter()
        .find(|notice| matches!(notice.kind(), OrderNoticeKind::FallbackFired { infeasible: false })).unwrap();
    let after = |labels: &[&str]| {
        let mut wakes = runtime(0, WakeRuntimeLimits::default());
        for label in labels {
            let source = source(&notice, PriorityClass::Execute, label);
            assert!(wakes.ingest_notices(source, std::slice::from_ref(&notice), None, &mut Meter(1000)).unwrap().events.is_empty());
        }
        assert!(wakes.notices(notice.seat()).unwrap().is_empty());
        wakes.evaluator_digest()
    };
    assert_eq!(after(&["first", "second"]), after(&["first", "second"]));
    let digests = [after(&[]), after(&["first"]), after(&["second"]), after(&["first", "second"]), after(&["first", "third"])];
    for (at, digest) in digests.iter().enumerate() {
        assert!(!digests[..at].contains(digest), "{at}");
    }
}

#[test]
fn source_world_phase_time_and_payload_replays_are_checked_atomically() {
    let notice = renewal();
    let mut wakes = runtime(0, WakeRuntimeLimits::default());
    let mut meter = Meter(1000);
    let before = wakes.evaluator_digest();
    let wrong_phase = source(&notice, PriorityClass::Release, "wrong-phase");
    assert!(matches!(wakes.ingest_notices(wrong_phase, std::slice::from_ref(&notice), None, &mut meter),
        Err(WakeError::InvalidNoticeSource)));
    let wrong_time = EventKey { t: SimTimeNs(notice.at().0 + 1), ..source(&notice, PriorityClass::Expire, "wrong-time") };
    assert!(matches!(wakes.ingest_notices(wrong_time, std::slice::from_ref(&notice), None, &mut meter),
        Err(WakeError::InvalidNoticeSource)));
    assert_eq!(wakes.evaluator_digest(), before);
    let mut foreign = NativeWakeRuntime::new(
        WorldId::parse("other-world").unwrap(), SimTimeNs(0),
        PriorityOrder::canonical(vec!["Planner".into()]).unwrap(),
        vec![WakeSeat { seat: fixture::planner(), role: "Planner".into(), clocks: Vec::new(), budget_per_season: 0 }],
        WakeRuntimeLimits::default(),
    ).unwrap();
    let foreign_before = foreign.evaluator_digest();
    assert!(matches!(foreign.ingest_notices(source(&notice, PriorityClass::Expire, "renew"), std::slice::from_ref(&notice), None, &mut meter),
        Err(WakeError::WrongWorld)));
    assert_eq!(foreign.evaluator_digest(), foreign_before);
    let source = source(&notice, PriorityClass::Expire, "renew");
    wakes.ingest_notices(source, std::slice::from_ref(&notice), None, &mut meter).unwrap();
    let accepted = wakes.evaluator_digest();
    assert!(matches!(wakes.ingest_notices(source, std::slice::from_ref(&notice), Some(SimTimeNs(notice.at().0 + 1)), &mut meter),
        Err(WakeError::ConflictingReceipt)));
    assert_eq!(wakes.evaluator_digest(), accepted);
}

#[test]
fn inbox_receipt_and_work_bounds_do_not_partially_publish_a_notice_or_spend_credit() {
    let notice = renewal();
    let mut wakes = runtime(0, WakeRuntimeLimits { max_notices: 1, ..WakeRuntimeLimits::default() });
    let mut meter = Meter(1000);
    let before = wakes.evaluator_digest();
    assert!(matches!(wakes.ingest_notices(source(&notice, PriorityClass::Expire, "renew"), std::slice::from_ref(&notice), None, &mut Meter(2)),
        Err(WakeError::WorkStopped(Stop::Budget))));
    assert_eq!(wakes.evaluator_digest(), before);
    let schedule = wakes.ingest_notices(source(&notice, PriorityClass::Expire, "renew"), std::slice::from_ref(&notice), None, &mut meter).unwrap();
    let event = &schedule.events[0];
    wakes.handle(event.key(), event.within(), event.payload(), &mut meter).unwrap();
    let accepted = wakes.evaluator_digest();
    let revoked = revocation();
    assert!(matches!(wakes.ingest_notices(source(&revoked, PriorityClass::ApplyMove, "revoke"), &[revoked], None, &mut meter),
        Err(WakeError::NoticeCapacity)));
    assert_eq!(wakes.evaluator_digest(), accepted);
    assert_eq!(wakes.notices(notice.seat()).unwrap(), vec![notice.clone()]);

    let mut limited = runtime(0, WakeRuntimeLimits { max_receipts: 2, ..WakeRuntimeLimits::default() });
    let schedule = limited.ingest_notices(source(&notice, PriorityClass::Expire, "renew"), &[notice], None, &mut meter).unwrap();
    let event = &schedule.events[0];
    let before = limited.evaluator_digest();
    assert!(matches!(limited.handle(event.key(), event.within(), event.payload(), &mut meter), Err(WakeError::ReceiptCapacity)));
    assert_eq!(limited.evaluator_digest(), before);
    assert_eq!(limited.pending_slots(), 1);
}

#[test]
fn clone_preserves_pending_causes_and_acknowledgements_are_isolated() {
    let notice = renewal();
    let mut original = runtime(1, WakeRuntimeLimits::default());
    let mut meter = Meter(1000);
    let schedule = original.ingest_notices(source(&notice, PriorityClass::Expire, "renew"), std::slice::from_ref(&notice), None, &mut meter).unwrap();
    let mut restored = original.clone();
    let event = &schedule.events[0];
    let first = original.handle(event.key(), event.within(), event.payload(), &mut meter).unwrap();
    let second = restored.handle(event.key(), event.within(), event.payload(), &mut meter).unwrap();
    assert_eq!(first, second);
    assert_eq!(original.evaluator_digest(), restored.evaluator_digest());
    assert!(restored.acknowledge(notice.seat(), notice.id()).unwrap());
    assert_ne!(original.evaluator_digest(), restored.evaluator_digest());
    assert_eq!(original.notices(notice.seat()).unwrap(), vec![notice]);
}

#[test]
fn invalid_configuration_does_not_admit_duplicate_clocks_or_unbounded_collections() {
    let priority = PriorityOrder::canonical(vec!["Planner".into()]).unwrap();
    let seat = WakeSeat {
        seat: fixture::planner(), role: "Planner".into(),
        clocks: vec![clock(), clock()], budget_per_season: 1,
    };
    assert!(matches!(NativeWakeRuntime::new(fixture::world_id(), SimTimeNs(0), priority.clone(), vec![seat.clone()], WakeRuntimeLimits::default()),
        Err(WakeError::DuplicateClock)));
    assert!(matches!(NativeWakeRuntime::new(fixture::world_id(), SimTimeNs(0), priority, vec![seat],
        WakeRuntimeLimits { max_pending_slots: 0, ..WakeRuntimeLimits::default() }), Err(WakeError::InvalidLimits)));
    let unknown = SeatId::parse("unknown-seat").unwrap();
    let mut wakes = runtime(1, WakeRuntimeLimits::default());
    assert!(matches!(wakes.notices(&unknown), Err(WakeError::UnknownSeat)));
    assert!(matches!(wakes.acknowledge(&unknown, Digest32::of("test", &[])), Err(WakeError::UnknownSeat)));
}
