//! Bounded collection is independent of native state and arrival order.

use super::*;
use forl_gym_contract::{
    DecisionServiceModel, DeclaredLaw, LatencyLaw, ObservationPageLimits, ServiceClass,
};
use forl_gym_contract::observation_types::{ObservationCitation, ObservationKey};
use forl_observe::{AccessClass, ChannelDefinition, ChannelId, FreshnessPolicy};

#[path = "rounds/recovery.rs"]
mod recovery;

fn round_priority() -> PriorityOrder {
    PriorityOrder::canonical(vec!["Planner".into(), "Scheduler".into()]).unwrap()
}

fn issued(world_name: &str, at: i64, channel_count: usize) -> Vec<ActorWake> {
    let world = WorldId::parse(world_name).unwrap();
    let definitions = (0..channel_count).map(|index| ChannelDefinition {
        channel: ChannelId::parse(&format!("round-channel-{index}")).unwrap(),
        access: AccessClass::Actor,
        freshness: FreshnessPolicy::Unlimited,
    }).collect();
    let mut observations = ObservationTimeline::new(world.clone(), SimTimeNs(0), definitions).unwrap();
    observations.advance_to(SimTimeNs(at)).unwrap();
    let seats = vec![
        DecisionSeat { seat: SeatId::parse("z-planner").unwrap(), role: "Planner".into(), max_moves_per_wake: 2 },
        DecisionSeat { seat: SeatId::parse("b-scheduler").unwrap(), role: "Scheduler".into(), max_moves_per_wake: 2 },
        DecisionSeat { seat: SeatId::parse("a-scheduler").unwrap(), role: "Scheduler".into(), max_moves_per_wake: 2 },
    ];
    let mut runtime = NativeCommandRuntime::new(
        world, SimTimeNs(0), round_priority(), seats.clone(), Vec::new(),
        OrderRuntimeLimits::default(), IrCost(100), (),
    ).unwrap();
    seats.into_iter().map(|seat| runtime.issue_paged_wake_with_access(
        &observations, &seat.seat, SimTimeNs(at), CommandAccess::ordinary(),
        ObservationPageLimits::default(), &mut Meter(100),
    ).unwrap().1).collect()
}

fn round(wakes: &[ActorWake]) -> WakeRound<Direct> {
    WakeRound::new(
        round_priority(), DecisionServiceModel::m1_zero_latency(),
        wakes.iter().cloned().map(|wake| (wake, 2)).collect(),
        WakeRoundLimits::default(), &mut Meter(1000),
    ).unwrap()
}

fn reply(value: u8) -> Vec<DecisionRequest<NativeCommand<Direct>>> {
    vec![request(NativeCommand::Direct(Direct(value))), request(NativeCommand::Abstain)]
}

fn citation(channel: &str) -> ObservationCitation {
    ObservationCitation {
        channel: ChannelId::parse(channel).unwrap(),
        key: ObservationKey { sample: 1, revision: 0 },
        digest: digest(channel),
    }
}

#[test]
fn roster_and_reply_permutations_produce_one_canonical_complete_submission() {
    let wakes = issued("round-world", 0, 0);
    let mut first = round(&wakes);
    let mut reversed = wakes.clone();
    reversed.reverse();
    let mut second = round(&reversed);
    assert_eq!(first.id(), second.id());
    assert_eq!(first.digest(), second.digest());
    assert_eq!(first.len(), 3);
    assert!(!first.is_empty());
    assert_eq!(first.at(), SimTimeNs(0));
    assert_eq!(first.world().as_str(), "round-world");
    assert_eq!(first.limits().max_seats(), 64);
    assert_eq!(first.pending_seats().iter().map(|seat| seat.as_str()).collect::<Vec<_>>(),
        vec!["z-planner", "a-scheduler", "b-scheduler"]);
    for (index, wake) in wakes.iter().enumerate() {
        first.accept(wake.seat(), wake.id(), reply(index as u8), &mut Meter(100)).unwrap();
    }
    for (index, wake) in wakes.iter().enumerate().rev() {
        second.accept(wake.seat(), wake.id(), reply(index as u8), &mut Meter(100)).unwrap();
    }
    assert!(first.is_complete());
    assert!(first.pending_seats().is_empty());
    assert_eq!(first.digest(), second.digest());
    let complete = first.finish(&mut Meter(100)).unwrap();
    let other = second.finish(&mut Meter(100)).unwrap();
    assert_eq!(complete.id(), first.id());
    assert_eq!(complete.world(), first.world());
    assert_eq!(complete.at(), first.at());
    assert_eq!(complete.digest(), first.digest());
    assert_eq!(complete.digest(), other.digest());
    assert_eq!(complete.batches().iter().map(|batch| batch.seat.as_str()).collect::<Vec<_>>(),
        vec!["z-planner", "a-scheduler", "b-scheduler"]);
    for (batch, index) in complete.batches().iter().zip([0, 2, 1]) {
        assert_eq!(batch.wake, wakes[index].id());
        assert_eq!(batch.requests.len(), 2);
        assert!(matches!(&batch.requests[0].action, NativeCommand::Direct(Direct(value)) if *value == index as u8));
        assert!(matches!(&batch.requests[1].action, NativeCommand::Abstain));
    }
    assert_eq!(complete.into_batches().len(), 3);
    assert_eq!(first.finish(&mut Meter(100)).unwrap().digest(), other.digest());
}

#[test]
fn invalid_identity_duplicates_and_bad_batches_leave_collected_replies_intact() {
    let wakes = issued("round-world", 0, 0);
    let mut pending = round(&wakes);
    let before = pending.digest();
    for (seat, wake) in [
        (SeatId::parse("unknown-seat").unwrap(), wakes[0].id()),
        (wakes[0].seat().clone(), wakes[1].id()),
        (wakes[0].seat().clone(), digest("unissued-wake")),
    ] {
        assert!(matches!(pending.accept(&seat, wake, Vec::new(), &mut Meter(0)),
            Err(WakeRoundError::InvalidWake)));
        assert_eq!(pending.digest(), before);
    }
    assert!(matches!(pending.accept(wakes[0].seat(), wakes[0].id(), Vec::new(), &mut Meter(100)),
        Err(WakeRoundError::Batch(DecisionAdmissionError::EmptyBatch))));
    assert_eq!(pending.digest(), before);
    let oversized = vec![request(NativeCommand::Abstain); 3];
    assert!(matches!(pending.accept(wakes[0].seat(), wakes[0].id(), oversized, &mut Meter(100)),
        Err(WakeRoundError::Batch(DecisionAdmissionError::BatchOverCap { moves: 3, cap: 2 }))));
    assert_eq!(pending.digest(), before);
    let too_many_citations = vec![DecisionRequest {
        action: NativeCommand::Abstain,
        citations: vec![citation("channel"); 65],
    }];
    assert!(matches!(pending.accept(
        wakes[0].seat(), wakes[0].id(), too_many_citations, &mut Meter(100),
    ), Err(WakeRoundError::Batch(DecisionAdmissionError::CitationLimitExceeded))));
    assert_eq!(pending.digest(), before);
    pending.accept(wakes[0].seat(), wakes[0].id(), reply(7), &mut Meter(100)).unwrap();
    let accepted = pending.digest();
    assert_ne!(accepted, before);
    assert!(matches!(pending.accept(wakes[0].seat(), wakes[0].id(), reply(8), &mut Meter(100)),
        Err(WakeRoundError::AlreadySubmitted)));
    assert_eq!(pending.digest(), accepted);
    assert_eq!(pending.pending_seats().len(), 2);
}

#[test]
fn incomplete_and_stopped_finish_are_retryable_and_do_not_consume_replies() {
    let wakes = issued("round-world", 0, 0);
    let mut pending = round(&wakes[..1]);
    let before = pending.digest();
    assert!(matches!(pending.finish(&mut Meter(0)), Err(WakeRoundError::Incomplete { pending: 1 })));
    assert_eq!(pending.digest(), before);
    assert!(matches!(pending.accept(
        wakes[0].seat(), wakes[0].id(), vec![request(NativeCommand::Abstain)], &mut Meter(1),
    ), Err(WakeRoundError::WorkStopped(Stop::Budget))));
    assert_eq!(pending.digest(), before);
    let mut accept_work = Meter(2);
    pending.accept(
        wakes[0].seat(), wakes[0].id(), vec![request(NativeCommand::Abstain)], &mut accept_work,
    ).unwrap();
    assert_eq!(accept_work.remaining(), WorkUnits(0));
    let accepted = pending.digest();
    assert!(matches!(pending.finish(&mut Meter(2)), Err(WakeRoundError::WorkStopped(Stop::Budget))));
    assert_eq!(pending.digest(), accepted);
    let mut finish_work = Meter(3);
    let complete = pending.finish(&mut finish_work).unwrap();
    assert_eq!(finish_work.remaining(), WorkUnits(0));
    assert_eq!(complete.digest(), accepted);
    assert_eq!(pending.digest(), accepted);
    assert_eq!(pending.finish(&mut Meter(3)).unwrap().digest(), accepted);
}

#[test]
fn citation_order_is_canonical_but_move_order_and_independent_forks_are_preserved() {
    let wakes = issued("round-world", 0, 0);
    let mut first = round(&wakes[..1]);
    let mut second = first.clone();
    let a = citation("a-channel");
    let b = citation("b-channel");
    for (collector, citations) in [
        (&mut first, vec![b.clone(), a.clone(), a.clone()]),
        (&mut second, vec![a.clone(), b.clone()]),
    ] {
        collector.accept(wakes[0].seat(), wakes[0].id(), vec![DecisionRequest {
            action: NativeCommand::Direct(Direct(3)), citations,
        }], &mut Meter(100)).unwrap();
    }
    assert_eq!(first.digest(), second.digest());
    assert_eq!(first.finish(&mut Meter(100)).unwrap().batches()[0].requests[0].citations, vec![a, b]);
    let mut original = round(&wakes);
    original.accept(wakes[0].seat(), wakes[0].id(), reply(1), &mut Meter(100)).unwrap();
    let saved = original.digest();
    let mut branch = original.clone();
    branch.accept(wakes[1].seat(), wakes[1].id(), reply(2), &mut Meter(100)).unwrap();
    assert_eq!(original.digest(), saved);
    assert_ne!(branch.digest(), saved);
    assert_eq!(original.pending_seats().len(), 2);
    assert_eq!(branch.pending_seats().len(), 1);
    let mut reordered_moves = round(&wakes[..1]);
    let mut reversed = reply(3);
    reversed.reverse();
    reordered_moves.accept(wakes[0].seat(), wakes[0].id(), reversed, &mut Meter(100)).unwrap();
    let mut canonical_moves = round(&wakes[..1]);
    canonical_moves.accept(wakes[0].seat(), wakes[0].id(), reply(3), &mut Meter(100)).unwrap();
    assert_ne!(reordered_moves.digest(), canonical_moves.digest());
}

#[test]
fn constructor_rejects_incomplete_roster_metadata_and_all_unsupported_service_laws() {
    let wakes = issued("round-world", 0, 0);
    assert!(matches!(WakeRoundLimits::new(0), Err(WakeRoundError::InvalidLimits)));
    assert!(matches!(WakeRoundLimits::new(65), Err(WakeRoundError::InvalidLimits)));
    assert_eq!(WakeRoundLimits::new(64).unwrap(), WakeRoundLimits::default());
    let build = |roster, service, priority, limits| WakeRound::<Direct>::new(
        priority, service, roster, limits, &mut Meter(1000),
    );
    assert!(matches!(build(Vec::new(), DecisionServiceModel::m1_zero_latency(),
        round_priority(), WakeRoundLimits::default()), Err(WakeRoundError::EmptyRound)));
    assert!(matches!(build(vec![(wakes[0].clone(), 2); 65], DecisionServiceModel::m1_zero_latency(),
        round_priority(), WakeRoundLimits::default()),
        Err(WakeRoundError::ParticipantLimit { participants: 65, limit: 64 })));
    assert!(matches!(build(vec![(wakes[0].clone(), 2); 2], DecisionServiceModel::m1_zero_latency(),
        round_priority(), WakeRoundLimits::new(1).unwrap()),
        Err(WakeRoundError::ParticipantLimit { participants: 2, limit: 1 })));
    assert!(matches!(build(vec![(wakes[0].clone(), 2); 2], DecisionServiceModel::m1_zero_latency(),
        round_priority(), WakeRoundLimits::default()), Err(WakeRoundError::DuplicateSeat { .. })));
    for cap in [0, 65] {
        assert!(matches!(build(vec![(wakes[0].clone(), cap)], DecisionServiceModel::m1_zero_latency(),
            round_priority(), WakeRoundLimits::default()), Err(WakeRoundError::InvalidSeatCap { .. })));
    }
    assert!(matches!(build(vec![(wakes[1].clone(), 2)], DecisionServiceModel::m1_zero_latency(),
        PriorityOrder::canonical(vec!["Planner".into()]).unwrap(), WakeRoundLimits::default()),
        Err(WakeRoundError::UnknownRole { .. })));
    let foreign = issued("foreign-round-world", 0, 0);
    assert!(matches!(build(vec![(wakes[0].clone(), 2), (foreign[1].clone(), 2)],
        DecisionServiceModel::m1_zero_latency(), round_priority(), WakeRoundLimits::default()),
        Err(WakeRoundError::WrongWorld)));
    let later = issued("round-world", 1, 0);
    assert!(matches!(build(vec![(wakes[0].clone(), 2), (later[1].clone(), 2)],
        DecisionServiceModel::m1_zero_latency(), round_priority(), WakeRoundLimits::default()),
        Err(WakeRoundError::WrongTime)));
    for variant in 0..6 {
        let mut service = DecisionServiceModel::m1_zero_latency();
        match variant {
            0 => service.latency = LatencyLaw::Keyed { law: digest("latency") },
            1 => service.queue = DeclaredLaw::Declared { law: digest("queue") },
            2 => service.retries = DeclaredLaw::Declared { law: digest("retries") },
            3 => service.availability = DeclaredLaw::Declared { law: digest("outages") },
            4 => service.class = ServiceClass::Measured { traces: digest("service-trace") },
            _ => service.calibration = Some(digest("calibration")),
        }
        assert!(matches!(build(vec![(wakes[0].clone(), 2)], service, round_priority(),
            WakeRoundLimits::default()), Err(WakeRoundError::UnsupportedServiceModel)));
    }
}

#[test]
fn round_identity_binds_delivered_first_pages_priority_and_declared_limits() {
    let wakes = issued("round-world", 0, 0);
    let changed_pages = issued("round-world", 0, 1);
    for (before, after) in wakes.iter().zip(&changed_pages) {
        assert_eq!(before.id(), after.id());
        assert_ne!(before.digest(), after.digest());
    }
    let baseline = round(&wakes);
    assert_ne!(baseline.id(), round(&changed_pages).id());
    let alternate = WakeRound::<Direct>::new(
        PriorityOrder::canonical(vec!["Scheduler".into(), "Planner".into()]).unwrap(),
        DecisionServiceModel::m1_zero_latency(),
        wakes.iter().cloned().map(|wake| (wake, 2)).collect(),
        WakeRoundLimits::default(), &mut Meter(100),
    ).unwrap();
    assert_ne!(baseline.id(), alternate.id());
    assert_eq!(alternate.pending_seats().iter().map(|seat| seat.as_str()).collect::<Vec<_>>(),
        vec!["a-scheduler", "b-scheduler", "z-planner"]);
    let smaller = WakeRound::<Direct>::new(
        round_priority(), DecisionServiceModel::m1_zero_latency(),
        wakes.iter().cloned().map(|wake| (wake, 2)).collect(),
        WakeRoundLimits::new(3).unwrap(), &mut Meter(100),
    ).unwrap();
    assert_ne!(baseline.id(), smaller.id());
    let smaller_batch = WakeRound::<Direct>::new(
        round_priority(), DecisionServiceModel::m1_zero_latency(),
        wakes.iter().cloned().map(|wake| (wake, 1)).collect(),
        WakeRoundLimits::default(), &mut Meter(100),
    ).unwrap();
    assert_ne!(baseline.id(), smaller_batch.id());
}
