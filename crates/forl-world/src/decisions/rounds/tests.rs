//! Complete-cohort admission is atomic and independent of response arrival.

use super::*;
use crate::decisions::{DecisionSeat, MAX_CITATIONS_PER_MOVE};
use forl_clock::{EventKey, PriorityClass, PriorityOrder, WithinClass};
use forl_gym_contract::observation_types::{
    ChannelId, ObservationCitation, ObservationKey, WorldId,
};
use forl_observe::ObservationTimeline;

fn world() -> WorldId { WorldId::parse("decision-round-world").unwrap() }
fn seat(name: &str) -> SeatId { SeatId::parse(name).unwrap() }
fn safety() -> SeatId { seat("seat-z-hse") }
fn planner_a() -> SeatId { seat("seat-a-planner") }
fn planner_b() -> SeatId { seat("seat-b-planner") }
fn idle() -> SeatId { seat("seat-idle-planner") }
fn digest(label: &str) -> Digest32 {
    Digest32::of("forl.decision-round.test.v1", label.as_bytes())
}

#[derive(Clone)]
struct Action(u8);

impl DecisionAction for Action {
    fn digest(&self) -> Digest32 {
        Digest32::of("forl.decision-round.action.test.v1", &[self.0])
    }
}

fn request(value: u8) -> DecisionRequest<Action> {
    DecisionRequest { action: Action(value), citations: Vec::new() }
}

fn observations(at: SimTimeNs) -> ObservationTimeline {
    let mut timeline = ObservationTimeline::new(world(), SimTimeNs(0), Vec::new()).unwrap();
    timeline.advance_to(at).unwrap();
    timeline
}

fn configured() -> DecisionCoordinator {
    DecisionCoordinator::new(
        world(), SimTimeNs(0),
        PriorityOrder::canonical(vec!["Hse".into(), "Planner".into()]).unwrap(),
        vec![
            DecisionSeat { seat: planner_b(), role: "Planner".into(), max_moves_per_wake: 2 },
            DecisionSeat { seat: idle(), role: "Planner".into(), max_moves_per_wake: 2 },
            DecisionSeat { seat: safety(), role: "Hse".into(), max_moves_per_wake: 2 },
            DecisionSeat { seat: planner_a(), role: "Planner".into(), max_moves_per_wake: 2 },
        ],
    ).unwrap()
}

fn fixture(at: SimTimeNs) -> (DecisionCoordinator, Vec<DecisionBatch<Action>>) {
    let mut coordinator = configured();
    let timeline = observations(at);
    let mut batches = Vec::new();
    // The issued order and lexical seat order both disagree with role order.
    for (owner, actions) in [
        (planner_b(), vec![30, 31]), (safety(), vec![10, 11]), (planner_a(), vec![20]),
    ] {
        let wake = coordinator.issue_wake(&timeline, &owner, at).unwrap();
        batches.push(DecisionBatch {
            seat: owner, wake: wake.id(), requests: actions.into_iter().map(request).collect(),
        });
    }
    (coordinator, batches)
}

fn error<T>(result: Result<T, DecisionRoundError>) -> DecisionRoundError {
    match result {
        Err(error) => error,
        Ok(_) => panic!("invalid cohort was accepted"),
    }
}

fn event_trace(
    events: &[ScheduledEvent<QueuedDecision<Action>>],
) -> Vec<(EventKey, WithinClass, Digest32)> {
    events.iter().map(|event|
        (event.key(), event.within().clone(), event.payload().digest())
    ).collect()
}

#[test]
fn every_response_permutation_has_the_same_coordinator_and_canonical_moves() {
    let at = SimTimeNs(7);
    let (initial, batches) = fixture(at);
    let mut reference = initial.clone();
    let expected_events = reference.queue_round(at, batches.clone()).unwrap();
    let expected = event_trace(&expected_events);
    let moves: Vec<_> = expected_events.iter().map(|event|
        (event.payload().identity().seat.clone(), event.payload().identity().index)
    ).collect();
    assert_eq!(moves, vec![
        (safety(), 0), (safety(), 1), (planner_a(), 0), (planner_b(), 0), (planner_b(), 1),
    ]);
    for event in &expected_events {
        assert_eq!(event.key().class, PriorityClass::ApplyMove);
        assert_eq!(event.key().t, at);
        assert_eq!(event.payload().wake_at(), at);
        assert_eq!(event.payload().apply_at(), at);
    }
    for permutation in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let mut coordinator = initial.clone();
        let arrived = permutation.into_iter().map(|index| batches[index].clone()).collect();
        let events = coordinator.queue_round(at, arrived).unwrap();
        assert_eq!(event_trace(&events), expected);
        assert_eq!(coordinator.evaluator_digest(), reference.evaluator_digest());
    }
}

#[test]
fn missing_duplicate_unwoken_and_unknown_seats_never_admit_a_partial_round() {
    let at = SimTimeNs(0);
    let (initial, batches) = fixture(at);
    let mut missing = batches.clone();
    missing.retain(|batch| batch.seat != planner_a());
    let mut duplicate = batches.clone();
    duplicate.push(batches[0].clone());
    let mut unwoken = batches.clone();
    unwoken.push(DecisionBatch { seat: idle(), wake: digest("not-issued"), requests: vec![request(1)] });
    let mut unknown = batches.clone();
    unknown.push(DecisionBatch {
        seat: seat("seat-unknown"), wake: digest("not-issued"), requests: vec![request(1)],
    });
    for (arrived, expected) in [
        (missing, DecisionRoundError::MissingSeat { seat: planner_a() }),
        (duplicate, DecisionRoundError::DuplicateSeat { seat: planner_b() }),
        (unwoken, DecisionRoundError::UnexpectedSeat { seat: idle() }),
        (unknown, DecisionRoundError::UnexpectedSeat { seat: seat("seat-unknown") }),
        (Vec::new(), DecisionRoundError::MissingSeat { seat: safety() }),
    ] {
        let mut coordinator = initial.clone();
        let before = coordinator.evaluator_digest();
        assert_eq!(error(coordinator.queue_round(at, arrived)), expected);
        assert_eq!(coordinator.evaluator_digest(), before);
        assert_eq!(coordinator.queue_round(at, batches.clone()).unwrap().len(), 5);
    }
}

#[test]
fn a_malformed_last_batch_restores_earlier_staged_admissions_and_is_retryable() {
    let at = SimTimeNs(0);
    let (initial, batches) = fixture(at);
    let mut forged = batches[0].clone();
    forged.wake = digest("forged-wake");
    let mut empty = batches[0].clone();
    empty.requests.clear();
    let mut oversized = batches[0].clone();
    oversized.requests.push(request(32));
    let mut citations = batches[0].clone();
    citations.requests[0].citations = vec![ObservationCitation {
        channel: ChannelId::parse("never-delivered").unwrap(),
        key: ObservationKey { sample: 1, revision: 0 }, digest: digest("citation"),
    }; MAX_CITATIONS_PER_MOVE + 1];
    let mut reference = initial.clone();
    let expected_events = reference.queue_round(at, batches.clone()).unwrap();
    for (bad_last, cause) in [
        (forged, DecisionAdmissionError::InvalidWake),
        (empty, DecisionAdmissionError::EmptyBatch),
        (oversized, DecisionAdmissionError::BatchOverCap { moves: 3, cap: 2 }),
        (citations, DecisionAdmissionError::CitationLimitExceeded),
    ] {
        let mut coordinator = initial.clone();
        let before = coordinator.evaluator_digest();
        let mut arrived = batches.clone();
        // Planner B is first on the transport but last in the canonical round,
        // so this failure follows both other seats' staged admissions.
        arrived[0] = bad_last;
        assert_eq!(error(coordinator.queue_round(at, arrived)), DecisionRoundError::Batch {
            seat: planner_b(), source: cause,
        });
        assert_eq!(coordinator.evaluator_digest(), before);
        let retried = coordinator.queue_round(at, batches.clone()).unwrap();
        assert_eq!(event_trace(&retried), event_trace(&expected_events));
        assert_eq!(coordinator.evaluator_digest(), reference.evaluator_digest());
    }
}

#[test]
fn already_submitted_members_cannot_be_omitted_or_submitted_again() {
    let at = SimTimeNs(0);
    let (mut coordinator, batches) = fixture(at);
    let first = &batches[1];
    assert_eq!(first.seat, safety());
    coordinator.queue_batch(&first.seat, first.wake, at, first.requests.clone()).unwrap();
    let before = coordinator.evaluator_digest();
    let mut remaining = batches.clone();
    remaining.retain(|batch| batch.seat != safety());
    for input in [remaining, batches.clone()] {
        assert_eq!(error(coordinator.queue_round(at, input)), DecisionRoundError::Batch {
            seat: safety(), source: DecisionAdmissionError::WakeAlreadySubmitted,
        });
        assert_eq!(coordinator.evaluator_digest(), before);
    }
    let (mut coordinator, batches) = fixture(at);
    coordinator.queue_round(at, batches.clone()).unwrap();
    let before = coordinator.evaluator_digest();
    assert_eq!(error(coordinator.queue_round(at, batches)), DecisionRoundError::Batch {
        seat: safety(), source: DecisionAdmissionError::WakeAlreadySubmitted,
    });
    assert_eq!(coordinator.evaluator_digest(), before);
}

#[test]
fn rounds_cannot_skip_unanswered_wakes_invent_future_contexts_or_move_backwards() {
    let mut empty = configured();
    let before = empty.evaluator_digest();
    assert_eq!(error(empty.queue_round::<Action>(SimTimeNs(0), Vec::new())),
        DecisionRoundError::EmptyRound);
    assert_eq!(empty.evaluator_digest(), before);
    let mut coordinator = configured();
    coordinator.issue_wake(&observations(SimTimeNs(0)), &safety(), SimTimeNs(0)).unwrap();
    let before = coordinator.evaluator_digest();
    assert_eq!(error(coordinator.queue_round::<Action>(SimTimeNs(1), Vec::new())),
        DecisionRoundError::OlderWakeOutstanding { seat: safety() });
    assert_eq!(coordinator.evaluator_digest(), before);
    let (mut coordinator, batches) = fixture(SimTimeNs(7));
    let before = coordinator.evaluator_digest();
    assert_eq!(error(coordinator.queue_round(SimTimeNs(6), batches)),
        DecisionRoundError::TimeBeforeCursor);
    assert_eq!(coordinator.evaluator_digest(), before);
}

#[test]
fn participant_bounds_apply_to_input_and_issued_cohort_without_counting_idle_seats() {
    let at = SimTimeNs(0);
    let (mut coordinator, batches) = fixture(at);
    let before = coordinator.evaluator_digest();
    assert_eq!(error(coordinator.queue_round(at, vec![batches[0].clone(); MAX_ROUND_SEATS + 1])),
        DecisionRoundError::ParticipantLimit { participants: MAX_ROUND_SEATS + 1, limit: MAX_ROUND_SEATS });
    assert_eq!(coordinator.evaluator_digest(), before);

    let timeline = observations(at);
    let seats: Vec<_> = (0..=MAX_ROUND_SEATS).map(|index| DecisionSeat {
        seat: seat(&format!("seat-planner-{index:03}")), role: "Planner".into(), max_moves_per_wake: 1,
    }).collect();
    let initial = DecisionCoordinator::new(
        world(), at, PriorityOrder::canonical(vec!["Planner".into()]).unwrap(), seats.clone(),
    ).unwrap();
    for participants in [1, MAX_ROUND_SEATS, MAX_ROUND_SEATS + 1] {
        let mut coordinator = initial.clone();
        let mut batches = Vec::new();
        for policy in seats.iter().take(participants) {
            let wake = coordinator.issue_wake(&timeline, &policy.seat, at).unwrap();
            batches.push(DecisionBatch {
                seat: policy.seat.clone(), wake: wake.id(), requests: vec![request(1)],
            });
        }
        let before = coordinator.evaluator_digest();
        if participants > MAX_ROUND_SEATS {
            // Even a bounded input cannot admit only part of an oversized
            // issued cohort. Reject before cloning the coordinator candidate.
            batches.pop();
            assert_eq!(error(coordinator.queue_round(at, batches)),
                DecisionRoundError::ParticipantLimit { participants, limit: MAX_ROUND_SEATS });
            assert_eq!(coordinator.evaluator_digest(), before);
        } else {
            assert_eq!(coordinator.queue_round(at, batches).unwrap().len(), participants);
        }
    }
}
