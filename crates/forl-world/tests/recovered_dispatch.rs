//! Recorded host failures close a native wake cohort without changing timing.
//! Transport diagnostics stay outside canonical simulation history; terminal
//! timeout conduct is accepted atomically with the actual native commands.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/concurrent_dispatch.rs"]
mod fixture;

use fixture::{
    ANNOUNCED_RELEASE, Command, Driver, DriverError, Event, FG_PER_GRAM, HOUR_NS,
    InputError, MAX_MOVES_PER_WAKE, Materials, Meter, WAKE_WALL_CAP_MS,
    generous_budget, hse, planner, planner_peer, recovery_policy, seats,
    simulation, simulation_with_recovery, tank,
};
use forl_clock::{PriorityClass, QueueError, ScheduledEvent};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::DecisionServiceModel;
use forl_gym_contract::observation_types::{Digest32, Encoder, SeatId, SimTimeNs};
use forl_tankage::TankAvailability;
use forl_world::commands::{
    ActorWake, CompletedWakeRound, NativeCommand, WakeRecoveryEffect, WakeRecoveryInput,
    WakeRecoveryPolicy, WakeRound, WakeRoundError, WakeRoundLimits, WakeTimeoutReason,
};
use forl_world::decisions::{DecisionRefusal, DecisionRequest};
use forl_world::scheduling::{
    AdvanceError, AdvanceReport, EventOutcome, InputAdmissionError, OperationalDriver,
    OperationalInput, OperationalSimulation, WakeAdvanceStop,
};
use forl_world::{OperationalState, SettlementResult};
use std::collections::BTreeSet;

const WORK: u64 = 100_000;
type Request = DecisionRequest<NativeCommand<Command>>;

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
        at: world.now(), state: world.state().digest(), head: world.state().head(),
        intervals: world.state().settled_intervals(), product_fg: product.mass_fg(),
        availability: product.availability(),
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    physical: Physical,
    simulation: Digest32,
    history: Digest32,
    driver: Digest32,
    queue: Digest32,
    clocks: Digest32,
}

fn checkpoint<'world, D: OperationalDriver<'world>>(
    world: &OperationalSimulation<'world, D>,
) -> Checkpoint {
    Checkpoint {
        physical: physical(world), simulation: world.digest(), history: world.head(),
        driver: world.driver().digest(), queue: world.queue().digest(), clocks: world.clocks().digest(),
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

fn batch(
    round: &mut WakeRound<Command>, wake: &ActorWake, elapsed_ms: u64, requests: Vec<Request>,
) {
    assert_eq!(round.record(WakeRecoveryInput::Batch {
        seat: wake.seat().clone(), wake: wake.id(), elapsed_ms, requests,
    }, &mut Meter(WORK)).unwrap(), WakeRecoveryEffect::BatchAccepted);
}

fn timeout(round: &mut WakeRound<Command>, wake: &ActorWake) {
    assert_eq!(round.record(WakeRecoveryInput::WallCapReached {
        seat: wake.seat().clone(), wake: wake.id(), elapsed_ms: WAKE_WALL_CAP_MS,
    }, &mut Meter(WORK)).unwrap(), WakeRecoveryEffect::TimedOut(WakeTimeoutReason::WallCap));
}

fn completed(
    driver: &Driver<'_>, order: &[SeatId], missing: &[SeatId], redeliveries: u8,
    mut response: impl FnMut(&SeatId) -> Vec<Request>,
) -> CompletedWakeRound<Command> {
    let mut round = driver.collect_round(&mut Meter(WORK)).unwrap();
    for seat in order {
        let wake = driver.pending_wake(seat).unwrap();
        for attempt in 0..redeliveries {
            let effect = round.record(WakeRecoveryInput::TransportFailure {
                seat: seat.clone(), wake: wake.id(), elapsed_ms: u64::from(attempt) + 1,
            }, &mut Meter(WORK)).unwrap();
            assert_eq!(effect, WakeRecoveryEffect::Redeliver(wake.clone()));
        }
        if missing.contains(seat) { timeout(&mut round, wake); }
        else {
            batch(&mut round, wake, if redeliveries == 0 { 1 } else { WAKE_WALL_CAP_MS - 1 },
                response(seat));
        }
    }
    round.finish(&mut Meter(WORK)).unwrap()
}

fn recovery_simulation(materials: &Materials) -> OperationalSimulation<'_, Driver<'_>> {
    simulation_with_recovery(materials, false, false, recovery_policy())
}

#[test]
fn every_actor_can_time_out_and_native_production_still_reaches_the_next_hour() {
    let materials = Materials::new();
    let mut world = recovery_simulation(&materials);
    let order: Vec<_> = seats().into_iter().rev().collect();
    for (index, at) in [SimTimeNs(0), SimTimeNs(HOUR_NS), ANNOUNCED_RELEASE].into_iter().enumerate() {
        advance_wake(&mut world, at);
        let before = checkpoint(&world);
        let input = completed(world.driver(), &order, &seats(), 2, |_| unreachable!());
        assert_eq!(input.wake_timeouts(), 3);
        assert_eq!(input.completions().len(), 3);
        assert!(input.batches().iter().all(|batch| batch.requests.len() == 1
            && matches!(&batch.requests[0].action, NativeCommand::Abstain)
            && batch.requests[0].citations.is_empty()));
        assert_eq!(checkpoint(&world), before, "host collection is not native admission");
        world.admit_input(input, &mut Meter(WORK)).unwrap();
        assert_eq!(physical(&world), before.physical, "admission performs no physical move");
        apply_now(&mut world);
        assert!(world.driver().pending_wakes().is_empty());
        assert_eq!(world.driver().applied_changes(), 0);
        for seat in seats() {
            assert_eq!(world.driver().wake_timeouts(&seat), index as u64 + 1);
            assert_eq!(world.driver().wake_budget_used(&seat), index as u32 + 1);
        }
    }
    assert_eq!(world.driver().total_wake_timeouts(), 9);
    assert_eq!(world.driver().outcomes().len(), 9);
    assert!(world.driver().outcomes().iter().all(|outcome| outcome.is_applied()));
    let continued = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(WORK));
    assert!(continued.is_complete(), "{:?}", continued.halt);
    assert_eq!(physical(&world).product_fg, 1542 * FG_PER_GRAM);
    assert_eq!(physical(&world).availability, TankAvailability::InService);
    assert_eq!(world.driver().total_wake_timeouts(), 9);
}

#[test]
fn a_timed_out_safety_seat_does_not_claim_the_tank_a_responsive_planner_can_control() {
    let materials = Materials::new();
    let mut world = recovery_simulation(&materials);
    for at in [SimTimeNs(0), SimTimeNs(HOUR_NS)] {
        advance_wake(&mut world, at);
        let input = completed(world.driver(), &seats(), &[], 0, |_| vec![abstain()]);
        world.admit_input(input, &mut Meter(WORK)).unwrap();
        apply_now(&mut world);
    }
    advance_wake(&mut world, ANNOUNCED_RELEASE);
    let input = completed(world.driver(), &[planner_peer(), planner(), hse()], &[hse()], 1, |seat| {
        if seat == &planner() { vec![receiving(false), receiving(true)] }
        else { vec![receiving(true)] }
    });
    assert_eq!(input.wake_timeouts(), 1);
    world.admit_input(input, &mut Meter(WORK)).unwrap();
    apply_now(&mut world);
    let outcomes = &world.driver().outcomes()[6..];
    assert_eq!(outcomes.len(), 4);
    assert_eq!(outcomes[0].identity().seat, hse());
    assert!(outcomes[0].is_applied(), "the timeout's builtin abstention claims no tank");
    assert_eq!(outcomes[1].identity().seat, planner());
    assert_eq!(outcomes[1].identity().index, 0);
    assert!(outcomes[1].is_applied());
    for outcome in &outcomes[2..] {
        assert!(matches!(outcome.refusal(), Some(DecisionRefusal::SameTickConflict { winner, at })
            if winner == outcomes[1].identity() && *at == ANNOUNCED_RELEASE));
    }
    assert_eq!(world.driver().applied_changes(), 1);
    assert_eq!(world.driver().wake_timeouts(&hse()), 1);
    assert_eq!(world.driver().wake_timeouts(&planner()), 0);
    assert_eq!(physical(&world).product_fg, 1028 * FG_PER_GRAM);
    assert_eq!(physical(&world).availability, TankAvailability::OutOfService);
}

#[test]
fn harmless_transport_retries_and_reply_permutations_preserve_complete_native_history() {
    let materials = Materials::new();
    let roster = seats();
    let mut reference = None;
    let mut diagnostic_digests = BTreeSet::new();
    for reverse_events in [false, true] {
        for indices in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            for redeliveries in 0..=2 {
                let mut world = simulation_with_recovery(&materials, reverse_events, false, recovery_policy());
                let wake = advance_wake(&mut world, SimTimeNs(0));
                let order: Vec<_> = indices.into_iter().map(|index| roster[index].clone()).collect();
                let input = completed(world.driver(), &order, &[], redeliveries, |_| vec![receiving(false)]);
                diagnostic_digests.insert(input.host_digest());
                let mut receipts: Vec<_> = wake.boundaries.iter().map(|boundary| boundary.receipt.digest()).collect();
                receipts.push(input.digest());
                receipts.push(world.admit_input(input, &mut Meter(WORK)).unwrap().digest());
                let apply = apply_now(&mut world);
                receipts.extend(apply.boundaries.iter().map(|boundary| boundary.receipt.digest()));
                assert_eq!(world.driver().applied_changes(), 1);
                assert_eq!(world.driver().total_wake_timeouts(), 0);
                assert_eq!(world.driver().accepted_rounds().len(), 1);
                let result = (checkpoint(&world), receipts, world.driver().outcomes().to_vec());
                if let Some(expected) = &reference { assert_eq!(&result, expected); }
                else { reference = Some(result); }
            }
        }
    }
    assert_eq!(diagnostic_digests.len(), 3, "diagnostics retain zero, one and two retries");
}

#[test]
fn timeout_and_voluntary_abstention_have_equal_physics_but_distinct_conduct_history() {
    let materials = Materials::new();
    let mut idle = recovery_simulation(&materials);
    advance_wake(&mut idle, SimTimeNs(0));
    let mut timed_out = idle.fork().unwrap();
    let idle_input = completed(idle.driver(), &seats(), &[], 0, |_| vec![abstain()]);
    let timeout_input = completed(timed_out.driver(), &seats(), &[hse()], 0, |_| vec![abstain()]);
    assert_ne!(idle_input.digest(), timeout_input.digest());
    idle.admit_input(idle_input, &mut Meter(WORK)).unwrap();
    timed_out.admit_input(timeout_input, &mut Meter(WORK)).unwrap();
    apply_now(&mut idle);
    apply_now(&mut timed_out);
    assert_eq!(physical(&idle), physical(&timed_out));
    assert_eq!(idle.driver().outcomes(), timed_out.driver().outcomes());
    assert_eq!(idle.driver().total_wake_timeouts(), 0);
    assert_eq!(timed_out.driver().total_wake_timeouts(), 1);
    assert_ne!(idle.digest(), timed_out.digest());
    assert_ne!(idle.head(), timed_out.head());
}

#[test]
fn immutable_redelivery_partial_replay_and_snapshot_restore_preserve_recovery() {
    let materials = Materials::new();
    let mut world = recovery_simulation(&materials);
    advance_wake(&mut world, SimTimeNs(0));
    let saved = world.snapshot();
    let before = checkpoint(&world);
    let original_wake = world.driver().pending_wake(&hse()).unwrap().clone();
    let mut round = world.driver().collect_round(&mut Meter(WORK)).unwrap();
    let effect = round.record(WakeRecoveryInput::TransportFailure {
        seat: hse(), wake: original_wake.id(), elapsed_ms: WAKE_WALL_CAP_MS - 1,
    }, &mut Meter(WORK)).unwrap();
    assert_eq!(effect, WakeRecoveryEffect::Redeliver(original_wake.clone()));
    assert_eq!(world.driver().read_wake_page(&hse(), original_wake.id(), 0, &mut Meter(WORK)).unwrap(),
        *original_wake.first_page());
    let partial = round.recovery_log(&mut Meter(WORK)).unwrap();
    let mut restored_round = world.driver().collect_round(&mut Meter(WORK)).unwrap();
    restored_round.replay(&partial, &mut Meter(WORK)).unwrap();
    assert_eq!(restored_round.digest(), round.digest());
    assert_eq!(restored_round.canonical_digest(), round.canonical_digest());
    for collector in [&mut round, &mut restored_round] {
        timeout(collector, &original_wake);
        batch(collector, world.driver().pending_wake(&planner()).unwrap(), 1, vec![receiving(false)]);
        batch(collector, world.driver().pending_wake(&planner_peer()).unwrap(), 1, vec![abstain()]);
    }
    assert_eq!(restored_round.digest(), round.digest());
    let log = round.recovery_log(&mut Meter(WORK)).unwrap();
    assert_eq!(log.event_count(), 4);
    let input = round.finish(&mut Meter(WORK)).unwrap();
    let mut replayed = saved.fork().unwrap();
    let mut replay_round = replayed.driver().collect_round(&mut Meter(WORK)).unwrap();
    replay_round.replay(&log, &mut Meter(WORK)).unwrap();
    let replay_input = replay_round.finish(&mut Meter(WORK)).unwrap();
    assert_eq!(replay_input.digest(), input.digest());
    assert_eq!(replay_input.host_digest(), input.host_digest());
    assert_eq!(checkpoint(&world), before);
    let replay_admission = replayed.admit_input(replay_input, &mut Meter(WORK)).unwrap();
    let replay_apply = apply_now(&mut replayed);
    let admission = world.admit_input(input.clone(), &mut Meter(WORK)).unwrap();
    let applied = apply_now(&mut world);
    assert_eq!(admission.digest(), replay_admission.digest());
    assert_eq!(applied.boundaries[0].receipt.digest(), replay_apply.boundaries[0].receipt.digest());
    assert_eq!(checkpoint(&world), checkpoint(&replayed));
    assert_eq!(world.driver().total_wake_timeouts(), 1);
    world.restore(&saved).unwrap();
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().total_wake_timeouts(), 0);
    world.admit_input(input, &mut Meter(WORK)).unwrap();
    apply_now(&mut world);
    assert_eq!(checkpoint(&world), checkpoint(&replayed));
}

#[test]
fn accepted_batches_are_final_and_late_or_exhausted_peers_cannot_replace_them() {
    let materials = Materials::new();
    let mut world = recovery_simulation(&materials);
    advance_wake(&mut world, SimTimeNs(0));
    let mut round = world.driver().collect_round(&mut Meter(WORK)).unwrap();
    let owner = world.driver().pending_wake(&hse()).unwrap();
    batch(&mut round, owner, 1, vec![receiving(false)]);
    let first = round.digest();
    for input in [
        WakeRecoveryInput::TransportFailure { seat: hse(), wake: owner.id(), elapsed_ms: 2 },
        WakeRecoveryInput::WallCapReached { seat: hse(), wake: owner.id(), elapsed_ms: WAKE_WALL_CAP_MS },
        WakeRecoveryInput::Batch { seat: hse(), wake: owner.id(), elapsed_ms: 2, requests: vec![receiving(true)] },
    ] {
        assert!(matches!(round.record(input, &mut Meter(WORK)), Err(WakeRoundError::AlreadySubmitted)));
        assert_eq!(round.digest(), first);
    }
    let late = world.driver().pending_wake(&planner()).unwrap();
    assert_eq!(round.record(WakeRecoveryInput::Batch {
        seat: planner(), wake: late.id(), elapsed_ms: WAKE_WALL_CAP_MS,
        requests: vec![receiving(true)],
    }, &mut Meter(WORK)).unwrap(), WakeRecoveryEffect::TimedOut(WakeTimeoutReason::WallCap));
    assert!(matches!(round.record(WakeRecoveryInput::Batch {
        seat: planner(), wake: late.id(), elapsed_ms: WAKE_WALL_CAP_MS + 1,
        requests: vec![receiving(false)],
    }, &mut Meter(WORK)), Err(WakeRoundError::AlreadySubmitted)));
    let peer = world.driver().pending_wake(&planner_peer()).unwrap();
    for elapsed_ms in 1..=3 {
        let effect = round.record(WakeRecoveryInput::TransportFailure {
            seat: planner_peer(), wake: peer.id(), elapsed_ms,
        }, &mut Meter(WORK)).unwrap();
        if elapsed_ms <= 2 { assert_eq!(effect, WakeRecoveryEffect::Redeliver(peer.clone())); }
        else { assert_eq!(effect, WakeRecoveryEffect::TimedOut(WakeTimeoutReason::TransportExhausted)); }
    }
    let input = round.finish(&mut Meter(WORK)).unwrap();
    assert_eq!(input.wake_timeouts(), 2);
    world.admit_input(input.clone(), &mut Meter(WORK)).unwrap();
    let accepted = checkpoint(&world);
    assert!(matches!(world.admit_input(input, &mut Meter(WORK)),
        Err(InputAdmissionError::Driver(InputError::NotWaiting))));
    assert_eq!(checkpoint(&world), accepted);
    apply_now(&mut world);
    assert_eq!(world.driver().applied_changes(), 1);
    assert_eq!(world.driver().wake_timeouts(&hse()), 0);
    assert_eq!(world.driver().wake_timeouts(&planner()), 1);
    assert_eq!(world.driver().wake_timeouts(&planner_peer()), 1);
    assert_eq!(physical(&world).availability, TankAvailability::OutOfService);
    assert!(seats().iter().all(|seat| world.driver().wake_budget_used(seat) == 1));
}

#[test]
fn a_host_deadline_never_becomes_seat_timeout_conduct_or_an_admissible_round() {
    let materials = Materials::new();
    let mut world = recovery_simulation(&materials);
    advance_wake(&mut world, SimTimeNs(0));
    let before = checkpoint(&world);
    let mut round = world.driver().collect_round(&mut Meter(WORK)).unwrap();
    batch(&mut round, world.driver().pending_wake(&hse()).unwrap(), 1, vec![receiving(false)]);
    assert_eq!(round.record(WakeRecoveryInput::HostDeadline, &mut Meter(WORK)).unwrap(),
        WakeRecoveryEffect::HostInvalidated);
    assert!(!round.is_complete());
    assert!(matches!(round.finish(&mut Meter(WORK)), Err(WakeRoundError::HostDeadline)));
    let log = round.recovery_log(&mut Meter(WORK)).unwrap();
    let mut replay = world.driver().collect_round(&mut Meter(WORK)).unwrap();
    replay.replay(&log, &mut Meter(WORK)).unwrap();
    assert_eq!(replay.digest(), round.digest());
    assert!(matches!(replay.finish(&mut Meter(WORK)), Err(WakeRoundError::HostDeadline)));
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().total_wake_timeouts(), 0);
    assert_eq!(world.driver().pending_wakes().len(), 3);
    let attempted = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(WORK));
    assert!(matches!(attempted.halt, Some(AdvanceError::Driver {
        event: None, source: DriverError::AwaitingActors { at }, ..
    }) if at == SimTimeNs(0)));
    assert_eq!(checkpoint(&world), before);
}

#[test]
fn the_issued_recovery_policy_cannot_be_extended_or_bypassed_by_a_completed_round() {
    let materials = Materials::new();
    let mut world = recovery_simulation(&materials);
    advance_wake(&mut world, SimTimeNs(0));
    let before = checkpoint(&world);
    let roster = world.driver().pending_wakes().into_iter()
        .map(|wake| (wake, MAX_MOVES_PER_WAKE)).collect();
    let mut extended = WakeRound::new_with_recovery(
        world.queue().priority_order().clone(), DecisionServiceModel::m1_zero_latency(),
        roster, WakeRoundLimits::default(),
        WakeRecoveryPolicy::new(WAKE_WALL_CAP_MS + 1, 2).unwrap(), &mut Meter(WORK),
    ).unwrap();
    for wake in world.driver().pending_wakes() {
        batch(&mut extended, &wake, WAKE_WALL_CAP_MS, vec![receiving(false)]);
    }
    assert!(matches!(world.admit_input(extended.finish(&mut Meter(WORK)).unwrap(), &mut Meter(WORK)),
        Err(InputAdmissionError::Driver(InputError::WrongRound))));
    let mut legacy_world = simulation(&materials, false, false);
    advance_wake(&mut legacy_world, SimTimeNs(0));
    let mut legacy = legacy_world.driver().collect_round(&mut Meter(WORK)).unwrap();
    for wake in legacy_world.driver().pending_wakes() {
        legacy.accept(wake.seat(), wake.id(), vec![receiving(false)], &mut Meter(WORK)).unwrap();
    }
    assert!(matches!(world.admit_input(legacy.finish(&mut Meter(WORK)).unwrap(), &mut Meter(WORK)),
        Err(InputAdmissionError::Driver(InputError::WrongRound))));
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().total_wake_timeouts(), 0);
}

#[test]
fn every_admission_work_stop_rolls_back_timeout_conduct_and_the_native_cohort() {
    let materials = Materials::new();
    let mut world = recovery_simulation(&materials);
    advance_wake(&mut world, SimTimeNs(0));
    let before = checkpoint(&world);
    let input = completed(world.driver(), &seats(), &[hse()], 1, |seat| {
        vec![if seat == &planner() { receiving(false) } else { abstain() }]
    });
    let mut reference = world.fork().unwrap();
    let mut complete_meter = Meter(WORK);
    let clean_admission = reference.admit_input(input.clone(), &mut complete_meter).unwrap();
    let required = WORK - complete_meter.0;
    assert!(required > 3, "exercise failures after the conduct and queue are tentatively staged");
    let clean_apply = apply_now(&mut reference);
    for allowance in 0..required {
        let mut meter = Meter(allowance);
        let rejected = world.admit_input(input.clone(), &mut meter);
        assert!(matches!(rejected,
            Err(InputAdmissionError::WorkStopped(Stop::Budget))
            | Err(InputAdmissionError::Driver(InputError::WorkStopped(Stop::Budget)))
            | Err(InputAdmissionError::Driver(InputError::Collection(
                WakeRoundError::WorkStopped(Stop::Budget)
            )))
        ));
        assert!(meter.0 < allowance || allowance == 0);
        assert_eq!(checkpoint(&world), before);
        assert_eq!(world.driver().total_wake_timeouts(), 0);
        assert!(world.driver().accepted_rounds().is_empty());
        assert_eq!(world.driver().pending_wakes().len(), 3);
    }
    let retried = world.admit_input(input, &mut Meter(WORK)).unwrap();
    let applied = apply_now(&mut world);
    assert_eq!(retried.digest(), clean_admission.digest());
    assert_eq!(applied.boundaries[0].receipt.digest(), clean_apply.boundaries[0].receipt.digest());
    assert_eq!(checkpoint(&world), checkpoint(&reference));
    assert_eq!(world.driver().total_wake_timeouts(), 1);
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
        Digest32::of("forl.recovered-dispatch.injected-driver.v1", &out.into_bytes())
    }

    fn settle_interval(
        &mut self, state: &mut OperationalState<'world>, end: SimTimeNs, meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> { self.inner.settle_interval(state, end, meter) }

    fn next_interval_boundary(
        &self, state: &OperationalState<'world>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> { self.inner.next_interval_boundary(state, meter) }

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
    let base = recovery_simulation(materials);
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
fn callback_and_queue_failures_roll_back_recovery_counters_before_identical_retry() {
    let materials = Materials::new();
    for fault in [Fault::Duplicate, Fault::StopAfterAdmission] {
        let mut world = injected_simulation(&materials);
        advance_wake(&mut world, SimTimeNs(0));
        let before = checkpoint(&world);
        let input = completed(&world.driver().inner, &seats(), &[hse()], 2, |seat| {
            vec![if seat == &planner() { receiving(false) } else { abstain() }]
        });
        let mut reference = world.fork().unwrap();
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
        assert_eq!(world.driver().inner.total_wake_timeouts(), 0);
        assert!(world.driver().inner.accepted_rounds().is_empty());
        let admitted = world.admit_input(
            InjectedInput { round: input.clone(), fault: Fault::None }, &mut Meter(WORK),
        ).unwrap();
        let applied = apply_now(&mut world);
        let clean_admission = reference.admit_input(
            InjectedInput { round: input, fault: Fault::None }, &mut Meter(WORK),
        ).unwrap();
        let clean_apply = apply_now(&mut reference);
        assert_eq!(admitted.digest(), clean_admission.digest());
        assert_eq!(applied.boundaries[0].receipt.digest(), clean_apply.boundaries[0].receipt.digest());
        assert_eq!(checkpoint(&world), checkpoint(&reference));
        assert_eq!(world.driver().inner.total_wake_timeouts(), 1);
        assert_eq!(world.driver().inner.applied_changes(), 1);
    }
}
