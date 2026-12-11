//! Recovery preserves one terminal response and keeps transport diagnostics
//! outside the canonical native completion. All elapsed readings are supplied
//! fixtures; neither collection nor replay consults a wall clock.

use super::*;
use crate::commands::{
    WakeRecoveryEffect, WakeRecoveryInput, WakeRecoveryPolicy, WakeTimeoutReason,
};

const WORK: u64 = 100_000;

fn recovering_with(wakes: &[ActorWake], cap_ms: u64, retries: u8) -> WakeRound<Direct> {
    WakeRound::new_with_recovery(
        round_priority(), DecisionServiceModel::m1_zero_latency(),
        wakes.iter().cloned().map(|wake| (wake, 2)).collect(),
        WakeRoundLimits::default(), WakeRecoveryPolicy::new(cap_ms, retries).unwrap(),
        &mut Meter(WORK),
    ).unwrap()
}

fn recovering(wakes: &[ActorWake]) -> WakeRound<Direct> {
    recovering_with(wakes, 100, 2)
}

fn batch(
    wake: &ActorWake, elapsed_ms: u64,
    requests: Vec<DecisionRequest<NativeCommand<Direct>>>,
) -> WakeRecoveryInput<Direct> {
    WakeRecoveryInput::Batch {
        seat: wake.seat().clone(), wake: wake.id(), elapsed_ms, requests,
    }
}

fn failure(wake: &ActorWake, elapsed_ms: u64) -> WakeRecoveryInput<Direct> {
    WakeRecoveryInput::TransportFailure {
        seat: wake.seat().clone(), wake: wake.id(), elapsed_ms,
    }
}

fn expiry(wake: &ActorWake, elapsed_ms: u64) -> WakeRecoveryInput<Direct> {
    WakeRecoveryInput::WallCapReached {
        seat: wake.seat().clone(), wake: wake.id(), elapsed_ms,
    }
}

fn abstention() -> Vec<DecisionRequest<NativeCommand<Direct>>> {
    vec![request(NativeCommand::Abstain)]
}

fn complete(collector: &WakeRound<Direct>) -> CompletedWakeRound<Direct> {
    collector.finish(&mut Meter(WORK)).unwrap()
}

#[test]
fn recovery_policy_is_explicit_bounded_and_part_of_the_issued_round() {
    assert!(WakeRecoveryPolicy::new(0, 2).is_err());
    assert!(WakeRecoveryPolicy::new(100, 3).is_err());
    assert!(WakeRecoveryPolicy::new(100, u8::MAX).is_err());
    let wakes = issued("recovery-world", 0, 0);
    let mut legacy = round(&wakes);
    let legacy_before = legacy.digest();
    assert!(matches!(legacy.record(expiry(&wakes[0], 100), &mut Meter(WORK)),
        Err(WakeRoundError::RecoveryNotEnabled)));
    assert_eq!(legacy.digest(), legacy_before);
    let mut collector = recovering(&wakes);
    assert_ne!(collector.id(), legacy.id());
    assert_ne!(collector.id(), recovering_with(&wakes, 101, 2).id());
    assert_ne!(collector.id(), recovering_with(&wakes, 100, 1).id());
    let before = collector.digest();
    assert!(matches!(collector.accept(
        wakes[0].seat(), wakes[0].id(), abstention(), &mut Meter(WORK),
    ), Err(WakeRoundError::RecoveryEventRequired)));
    assert_eq!(collector.digest(), before);
    assert!(!collector.is_complete());
}

#[test]
fn retry_budget_returns_identical_deliveries_then_one_timeout_abstention() {
    let wakes = issued("recovery-world", 17, 16);
    let wake = &wakes[0];
    for retries in 0..=2 {
        let mut collector = recovering_with(&wakes[..1], 100, retries);
        let canonical_before = collector.canonical_digest();
        for attempt in 0..retries {
            let host_before = collector.digest();
            let effect = collector.record(failure(wake, u64::from(attempt) + 1), &mut Meter(WORK)).unwrap();
            match effect {
                WakeRecoveryEffect::Redeliver(redelivery) => {
                    assert_eq!(redelivery, *wake);
                    assert_eq!(redelivery.first_page().delta(), wake.first_page().delta());
                }
                _ => panic!("an available retry did not return the original delivery"),
            }
            assert_eq!(collector.canonical_digest(), canonical_before);
            assert_ne!(collector.digest(), host_before);
            assert!(!collector.is_complete());
        }
        assert!(matches!(collector.record(
            failure(wake, u64::from(retries) + 1), &mut Meter(WORK),
        ).unwrap(), WakeRecoveryEffect::TimedOut(WakeTimeoutReason::TransportExhausted)));
        assert!(collector.is_complete());
        assert!(collector.pending_seats().is_empty());
        let completed = complete(&collector);
        assert_eq!(completed.at(), SimTimeNs(17));
        assert_eq!(completed.wake_timeouts(), 1);
        assert_eq!(completed.completions().len(), 1);
        assert_eq!(completed.completions()[0].seat(), wake.seat());
        assert_eq!(completed.completions()[0].wake(), wake.id());
        assert!(completed.completions()[0].timed_out());
        let requests = &completed.batches()[0].requests;
        assert_eq!(requests.len(), 1);
        assert!(matches!(&requests[0].action, NativeCommand::Abstain));
        assert!(requests[0].citations.is_empty());
        assert_eq!(collector.recovery_log(&mut Meter(WORK)).unwrap().event_count(),
            usize::from(retries) + 1);
    }
}

#[test]
fn reconnecting_near_the_deadline_never_renews_the_original_cap() {
    let wakes = issued("recovery-world", 0, 0);
    let wake = &wakes[0];
    let mut waiting = recovering(&wakes[..1]);
    for elapsed in [90, 99] {
        assert!(matches!(waiting.record(failure(wake, elapsed), &mut Meter(WORK)).unwrap(),
            WakeRecoveryEffect::Redeliver(_)));
    }
    let before = waiting.digest();
    assert!(matches!(waiting.record(expiry(wake, 99), &mut Meter(WORK)),
        Err(WakeRoundError::DeadlineNotReached)));
    assert_eq!(waiting.digest(), before);
    // The cap wins even over a third transport failure or an oversized late
    // payload. Expiration does not inspect or retain that actor payload.
    for event in [
        expiry(wake, 100),
        failure(wake, 100),
        batch(wake, 100, vec![request(NativeCommand::Direct(Direct(9))); 3]),
    ] {
        let mut fork = waiting.clone();
        assert!(matches!(fork.record(event, &mut Meter(WORK)).unwrap(),
            WakeRecoveryEffect::TimedOut(WakeTimeoutReason::WallCap)));
        assert_eq!(complete(&fork).wake_timeouts(), 1);
        assert!(matches!(&complete(&fork).batches()[0].requests[0].action, NativeCommand::Abstain));
        let log = fork.recovery_log(&mut Meter(WORK)).unwrap();
        assert_eq!(log.event_count(), 3);
        assert!(matches!(log.events().last(), Some(WakeRecoveryInput::WallCapReached { elapsed_ms: 100, .. })));
    }
    assert_eq!(waiting.digest(), before);
}

#[test]
fn exact_cap_is_late_even_at_integer_time_limits() {
    let wakes = issued("recovery-world", 0, 0);
    let wake = &wakes[0];
    for cap in [1, 100, u64::MAX] {
        let mut before_cap = recovering_with(&wakes[..1], cap, 2);
        assert!(matches!(before_cap.record(batch(wake, cap - 1, reply(7)), &mut Meter(WORK)).unwrap(),
            WakeRecoveryEffect::BatchAccepted));
        assert_eq!(complete(&before_cap).wake_timeouts(), 0);
        let mut at_cap = recovering_with(&wakes[..1], cap, 2);
        assert!(matches!(at_cap.record(batch(wake, cap, reply(7)), &mut Meter(WORK)).unwrap(),
            WakeRecoveryEffect::TimedOut(WakeTimeoutReason::WallCap)));
        assert_eq!(complete(&at_cap).wake_timeouts(), 1);
    }
}

#[test]
fn first_accepted_batch_survives_lost_acknowledgement_and_later_timeout_events() {
    let wakes = issued("recovery-world", 0, 0);
    let wake = &wakes[0];
    let mut collector = recovering(&wakes[..1]);
    let before = collector.digest();
    assert!(matches!(collector.record(batch(wake, 10, Vec::new()), &mut Meter(WORK)),
        Err(WakeRoundError::Batch(DecisionAdmissionError::EmptyBatch))));
    assert_eq!(collector.digest(), before);
    assert!(matches!(collector.record(batch(wake, 10, reply(7)), &mut Meter(WORK)).unwrap(),
        WakeRecoveryEffect::BatchAccepted));
    let accepted = collector.digest();
    let canonical = collector.canonical_digest();
    for event in [batch(wake, 11, reply(8)), failure(wake, 12), expiry(wake, 100), batch(wake, 101, Vec::new())] {
        assert!(matches!(collector.record(event, &mut Meter(WORK)), Err(WakeRoundError::AlreadySubmitted)));
        assert_eq!(collector.digest(), accepted);
        assert_eq!(collector.canonical_digest(), canonical);
    }
    let completed = complete(&collector);
    assert_eq!(completed.wake_timeouts(), 0);
    assert!(matches!(&completed.batches()[0].requests[0].action, NativeCommand::Direct(Direct(7))));
    assert!(!completed.completions()[0].timed_out());
}

#[test]
fn timeout_is_final_and_is_not_an_actor_authored_abstention() {
    let wakes = issued("recovery-world", 0, 0);
    let wake = &wakes[0];
    let mut timed_out = recovering(&wakes[..1]);
    timed_out.record(expiry(wake, 100), &mut Meter(WORK)).unwrap();
    let terminal = timed_out.digest();
    for event in [batch(wake, 101, reply(9)), failure(wake, 102), expiry(wake, 103)] {
        assert!(matches!(timed_out.record(event, &mut Meter(WORK)), Err(WakeRoundError::AlreadySubmitted)));
        assert_eq!(timed_out.digest(), terminal);
    }
    let mut voluntary = recovering(&wakes[..1]);
    voluntary.record(batch(wake, 10, abstention()), &mut Meter(WORK)).unwrap();
    let timeout = complete(&timed_out);
    let actor = complete(&voluntary);
    assert_eq!(timeout.batches()[0].requests[0].action.digest(), actor.batches()[0].requests[0].action.digest());
    assert_eq!(timeout.batches()[0].wake, actor.batches()[0].wake);
    assert_eq!(timeout.wake_timeouts(), 1);
    assert_eq!(actor.wake_timeouts(), 0);
    assert_ne!(timeout.digest(), actor.digest());
}

#[test]
fn identity_checks_precede_timing_payload_inspection_and_work() {
    let wakes = issued("recovery-world", 0, 0);
    let mut collector = recovering(&wakes);
    let before = collector.digest();
    for (seat, wake) in [
        (SeatId::parse("unknown-seat").unwrap(), wakes[0].id()),
        (wakes[0].seat().clone(), wakes[1].id()),
        (wakes[0].seat().clone(), digest("unissued-wake")),
    ] {
        for event in [
            WakeRecoveryInput::Batch { seat: seat.clone(), wake, elapsed_ms: 100, requests: Vec::new() },
            WakeRecoveryInput::TransportFailure { seat: seat.clone(), wake, elapsed_ms: 100 },
            WakeRecoveryInput::WallCapReached { seat: seat.clone(), wake, elapsed_ms: 0 },
        ] {
            assert!(matches!(collector.record(event, &mut Meter(0)), Err(WakeRoundError::InvalidWake)));
            assert_eq!(collector.digest(), before);
        }
    }
}

#[test]
fn elapsed_time_is_monotone_per_seat_and_does_not_order_other_seats() {
    let wakes = issued("recovery-world", 0, 0);
    let mut collector = recovering(&wakes);
    collector.record(failure(&wakes[0], 50), &mut Meter(WORK)).unwrap();
    let before = collector.digest();
    for event in [failure(&wakes[0], 49), batch(&wakes[0], 49, reply(1)), expiry(&wakes[0], 49)] {
        assert!(matches!(collector.record(event, &mut Meter(WORK)), Err(WakeRoundError::TimeRegression)));
        assert_eq!(collector.digest(), before);
    }
    assert!(matches!(collector.record(batch(&wakes[1], 1, reply(2)), &mut Meter(WORK)).unwrap(),
        WakeRecoveryEffect::BatchAccepted));
    assert!(matches!(collector.record(batch(&wakes[0], 50, reply(1)), &mut Meter(WORK)).unwrap(),
        WakeRecoveryEffect::BatchAccepted));
}

#[test]
fn equivalent_replies_ignore_transport_counts_and_wall_diagnostics_in_canonical_history() {
    let wakes = issued("recovery-world", 0, 0);
    let mut direct = recovering(&wakes);
    let mut reversed = wakes.clone();
    reversed.reverse();
    let mut retried = recovering(&reversed);
    assert_eq!(direct.id(), retried.id());
    for (index, wake) in wakes.iter().enumerate() {
        direct.record(batch(wake, 10, reply(index as u8)), &mut Meter(WORK)).unwrap();
    }
    for (index, wake) in wakes.iter().enumerate().rev() {
        retried.record(failure(wake, 30), &mut Meter(WORK)).unwrap();
        retried.record(failure(wake, 60), &mut Meter(WORK)).unwrap();
        retried.record(batch(wake, 99, reply(index as u8)), &mut Meter(WORK)).unwrap();
    }
    assert_eq!(direct.canonical_digest(), retried.canonical_digest());
    assert_ne!(direct.digest(), retried.digest());
    let first = complete(&direct);
    let second = complete(&retried);
    assert_eq!(first.digest(), second.digest());
    assert_eq!(first.digest(), direct.canonical_digest());
    assert_eq!(first.host_digest(), direct.digest());
    assert_eq!(second.host_digest(), retried.digest());
    assert_ne!(first.host_digest(), second.host_digest());
    assert_eq!(first.wake_timeouts(), 0);
    assert_eq!(second.wake_timeouts(), 0);
    assert_eq!(first.batches().iter().map(|batch| batch.seat.as_str()).collect::<Vec<_>>(),
        vec!["z-planner", "a-scheduler", "b-scheduler"]);
}

#[test]
fn independent_host_event_interleavings_have_identical_recovery_checkpoints() {
    let wakes = issued("recovery-world", 0, 0);
    let mut first = recovering(&wakes);
    let mut second = recovering(&wakes);
    for index in [0, 1, 2] {
        first.record(failure(&wakes[index], 10), &mut Meter(WORK)).unwrap();
    }
    for index in [2, 1, 0] {
        first.record(batch(&wakes[index], 20, reply(index as u8)), &mut Meter(WORK)).unwrap();
        second.record(failure(&wakes[index], 10), &mut Meter(WORK)).unwrap();
        second.record(batch(&wakes[index], 20, reply(index as u8)), &mut Meter(WORK)).unwrap();
    }
    assert_eq!(first.digest(), second.digest());
    assert_eq!(first.canonical_digest(), second.canonical_digest());
}

fn mixed_recording(wakes: &[ActorWake]) -> WakeRound<Direct> {
    let mut collector = recovering(wakes);
    collector.record(failure(&wakes[0], 10), &mut Meter(WORK)).unwrap();
    let a = citation("a-channel");
    let b = citation("b-channel");
    collector.record(batch(&wakes[0], 20, vec![DecisionRequest {
        action: NativeCommand::Direct(Direct(7)), citations: vec![b, a.clone(), a],
    }]), &mut Meter(WORK)).unwrap();
    collector.record(expiry(&wakes[1], 100), &mut Meter(WORK)).unwrap();
    for elapsed in [1, 2, 3] {
        collector.record(failure(&wakes[2], elapsed), &mut Meter(WORK)).unwrap();
    }
    collector
}

#[test]
fn recorded_replay_recovers_batches_timeouts_and_exact_host_state_without_a_clock() {
    let wakes = issued("recovery-world", 0, 0);
    let recorded = mixed_recording(&wakes);
    let log = recorded.recovery_log(&mut Meter(WORK)).unwrap();
    assert_eq!(log.round_id(), recorded.id());
    assert_eq!(log.digest(), recorded.digest());
    assert_eq!(log.event_count(), 6);
    let mut replayed = recovering(&wakes);
    replayed.replay(&log, &mut Meter(WORK)).unwrap();
    assert_eq!(replayed.digest(), recorded.digest());
    assert_eq!(replayed.canonical_digest(), recorded.canonical_digest());
    let actual = complete(&replayed);
    let expected = complete(&recorded);
    assert_eq!(actual.digest(), expected.digest());
    assert_eq!(actual.host_digest(), expected.host_digest());
    assert_eq!(actual.wake_timeouts(), 2);
    assert_eq!(actual.completions().iter().map(|item| (item.seat().as_str(), item.wake(), item.timed_out()))
        .collect::<Vec<_>>(), expected.completions().iter()
        .map(|item| (item.seat().as_str(), item.wake(), item.timed_out())).collect::<Vec<_>>());
    assert_eq!(actual.batches()[0].requests[0].citations, vec![citation("a-channel"), citation("b-channel")]);
    let before = replayed.digest();
    assert!(matches!(replayed.replay(&log, &mut Meter(WORK)), Err(WakeRoundError::RecoveryAlreadyStarted)));
    assert_eq!(replayed.digest(), before);
    let changed = issued("recovery-world", 0, 1);
    for mut wrong in [recovering_with(&wakes, 101, 2), recovering(&changed)] {
        let before = wrong.digest();
        assert!(matches!(wrong.replay(&log, &mut Meter(WORK)), Err(WakeRoundError::RecoveryMismatch)));
        assert_eq!(wrong.digest(), before);
    }
}

#[test]
fn replay_of_partial_collection_preserves_remaining_retries_and_fork_isolation() {
    let wakes = issued("recovery-world", 0, 0);
    let wake = &wakes[0];
    let mut original = recovering(&wakes[..1]);
    original.record(failure(wake, 10), &mut Meter(WORK)).unwrap();
    let before = original.digest();
    let log = original.recovery_log(&mut Meter(WORK)).unwrap();
    let mut restored = recovering(&wakes[..1]);
    restored.replay(&log, &mut Meter(WORK)).unwrap();
    assert_eq!(restored.digest(), before);
    assert!(!restored.is_complete());
    assert!(matches!(restored.record(failure(wake, 20), &mut Meter(WORK)).unwrap(),
        WakeRecoveryEffect::Redeliver(_)));
    assert!(matches!(restored.record(failure(wake, 30), &mut Meter(WORK)).unwrap(),
        WakeRecoveryEffect::TimedOut(WakeTimeoutReason::TransportExhausted)));
    assert_eq!(original.digest(), before);
    assert_eq!(complete(&restored).wake_timeouts(), 1);
    let mut answered = original.clone();
    answered.record(batch(wake, 20, reply(5)), &mut Meter(WORK)).unwrap();
    assert_eq!(complete(&answered).wake_timeouts(), 0);
    assert_ne!(complete(&answered).digest(), complete(&restored).digest());
    assert_eq!(original.digest(), before);
}

fn assert_atomic_record(base: &WakeRound<Direct>, event: WakeRecoveryInput<Direct>) {
    let mut successful = base.clone();
    let mut meter = Meter(WORK);
    successful.record(event.clone(), &mut meter).unwrap();
    let cost = WORK - meter.0;
    assert!(cost > 0);
    for available in 0..cost {
        let mut stopped = base.clone();
        let mut meter = Meter(available);
        assert!(matches!(stopped.record(event.clone(), &mut meter), Err(WakeRoundError::WorkStopped(_))));
        assert_eq!(stopped.digest(), base.digest());
        assert_eq!(stopped.canonical_digest(), base.canonical_digest());
        assert_eq!(stopped.pending_seats(), base.pending_seats());
        assert_eq!(stopped.is_complete(), base.is_complete());
    }
}

#[test]
fn every_recovery_transition_is_atomic_under_each_work_stop() {
    let wakes = issued("recovery-world", 0, 0);
    let wake = &wakes[0];
    let base = recovering(&wakes[..1]);
    for event in [batch(wake, 10, reply(7)), failure(wake, 10), expiry(wake, 100), WakeRecoveryInput::HostDeadline] {
        assert_atomic_record(&base, event);
    }
    let mut twice = base.clone();
    twice.record(failure(wake, 10), &mut Meter(WORK)).unwrap();
    twice.record(failure(wake, 20), &mut Meter(WORK)).unwrap();
    assert_atomic_record(&twice, failure(wake, 30));
    assert_atomic_record(&twice, batch(wake, 100, reply(8)));
}

#[test]
fn replay_log_copy_and_completion_do_not_consume_state_when_work_stops() {
    let wakes = issued("recovery-world", 0, 0);
    let recorded = mixed_recording(&wakes);
    let before = recorded.digest();
    assert!(matches!(recorded.recovery_log(&mut Meter(0)), Err(WakeRoundError::WorkStopped(_))));
    assert!(matches!(recorded.finish(&mut Meter(0)), Err(WakeRoundError::WorkStopped(_))));
    assert_eq!(recorded.digest(), before);
    let log = recorded.recovery_log(&mut Meter(WORK)).unwrap();
    let pristine = recovering(&wakes);
    let mut replayed = pristine.clone();
    let mut meter = Meter(WORK);
    replayed.replay(&log, &mut meter).unwrap();
    let cost = WORK - meter.0;
    assert!(cost > 0);
    for available in 0..cost {
        let mut stopped = pristine.clone();
        assert!(matches!(stopped.replay(&log, &mut Meter(available)), Err(WakeRoundError::WorkStopped(_))));
        assert_eq!(stopped.digest(), pristine.digest());
        assert_eq!(stopped.canonical_digest(), pristine.canonical_digest());
        assert_eq!(stopped.pending_seats().len(), wakes.len());
    }
    assert_eq!(replayed.digest(), before);
}

#[test]
fn host_deadline_invalidates_the_round_without_inventing_seat_timeouts() {
    let wakes = issued("recovery-world", 0, 0);
    let mut collector = recovering(&wakes);
    collector.record(batch(&wakes[0], 10, reply(7)), &mut Meter(WORK)).unwrap();
    assert!(matches!(collector.record(WakeRecoveryInput::HostDeadline, &mut Meter(WORK)).unwrap(),
        WakeRecoveryEffect::HostInvalidated));
    assert!(!collector.is_complete());
    assert_eq!(collector.pending_seats().len(), 2);
    assert!(matches!(collector.finish(&mut Meter(WORK)), Err(WakeRoundError::HostDeadline)));
    let before = collector.digest();
    for event in [batch(&wakes[1], 20, reply(8)), failure(&wakes[1], 20), expiry(&wakes[1], 100)] {
        assert!(matches!(collector.record(event, &mut Meter(WORK)), Err(WakeRoundError::HostDeadline)));
        assert_eq!(collector.digest(), before);
    }
    let log = collector.recovery_log(&mut Meter(WORK)).unwrap();
    assert_eq!(log.event_count(), 2);
    assert!(matches!(log.events().last(), Some(WakeRecoveryInput::HostDeadline)));
    let mut replayed = recovering(&wakes);
    replayed.replay(&log, &mut Meter(WORK)).unwrap();
    assert_eq!(replayed.digest(), before);
    assert_eq!(replayed.pending_seats().len(), 2);
    assert!(matches!(replayed.finish(&mut Meter(WORK)), Err(WakeRoundError::HostDeadline)));
}
