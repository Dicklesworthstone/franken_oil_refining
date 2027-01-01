//! Independent checks of the issued-wake, citation and resource-claim boundary.
//! Native physical effects and whole-boundary rollback are covered separately
//! by scheduled_decisions; this target isolates admission and actor privacy.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/observed_dispatch.rs"]
mod native;

use forl_clock::{PriorityOrder, ScheduledEvent, WithinClass};
use forl_flowsheet::network::{WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{
    AccessClass, AsOf, ChannelId, Digest32, ObservationCitation, QuadTemporalStamp,
    Rational, SeatId, SimTimeNs, TimeAxis, WorldId,
};
use forl_observe::{
    ChannelDefinition, FreshnessPolicy, ObservationKey, ObservationRecord, ObservationTimeline,
};
use forl_world::OperationalState;
use forl_world::decisions::{
    DecisionAction, DecisionAdapter, DecisionAdmissionError, DecisionCoordinator,
    DecisionError, DecisionExecution, DecisionOutcome, DecisionRefusal, DecisionRequest,
    DecisionSeat, MoveFailure, QueuedDecision, ResourceClaim, WakeContext,
};
use forl_world::scheduling::OperationalEffect;

fn world() -> WorldId {
    WorldId::parse("decision-admission-world").unwrap()
}

fn planner() -> SeatId {
    SeatId::parse("seat-a-planner").unwrap()
}

fn scheduler() -> SeatId {
    SeatId::parse("seat-z-scheduler").unwrap()
}

fn channel() -> ChannelId {
    ChannelId::parse("private-control-reading").unwrap()
}

fn timeline(
    world: WorldId,
    access: AccessClass,
    revisions: &[(u32, i64, i64, i128)],
) -> ObservationTimeline {
    let mut timeline = ObservationTimeline::new(
        world.clone(),
        SimTimeNs(0),
        vec![ChannelDefinition {
            channel: channel(),
            access,
            freshness: FreshnessPolicy::Unlimited,
        }],
    )
    .unwrap();
    for &(revision, available, recorded, value) in revisions {
        let stamp = QuadTemporalStamp::new(
            TimeAxis::Sim(world.clone()),
            (SimTimeNs(0), SimTimeNs(1)),
            Some(SimTimeNs(0)),
            SimTimeNs(available),
            SimTimeNs(recorded),
            None,
        )
        .unwrap();
        timeline
            .queue_observation(ObservationRecord::new(
                channel(),
                ObservationKey { sample: 1, revision },
                stamp,
                Rational::from_int(value),
                false,
            ))
            .unwrap();
    }
    timeline.advance_to(SimTimeNs(0)).unwrap();
    timeline
}

fn coordinator(cap: u8) -> DecisionCoordinator {
    DecisionCoordinator::new(
        world(),
        SimTimeNs(0),
        // Registered role order deliberately disagrees with lexical seat order.
        PriorityOrder::canonical(vec!["Scheduler".into(), "Planner".into()]).unwrap(),
        vec![
            DecisionSeat {
                seat: planner(),
                role: "Planner".into(),
                max_moves_per_wake: cap,
            },
            DecisionSeat {
                seat: scheduler(),
                role: "Scheduler".into(),
                max_moves_per_wake: cap,
            },
        ],
    )
    .unwrap()
}

fn physical_at<'a>(materials: &'a native::Materials, at: i64) -> OperationalState<'a> {
    let mut simulation = native::simulation(materials, Vec::new());
    let report = simulation.advance_until(
        SimTimeNs(at),
        native::generous_budget(),
        &mut native::Meter(10_000),
    );
    assert!(report.is_complete(), "{:?}", report.halt);
    simulation.state().clone()
}

#[derive(Clone)]
struct Increment(u64);

impl DecisionAction for Increment {
    fn digest(&self) -> Digest32 {
        Digest32::of("forl.test.increment.v1", &self.0.to_le_bytes())
    }
}

#[derive(Clone, Default)]
struct Counter {
    value: u64,
}

impl<'world> DecisionAdapter<'world, Increment> for Counter {
    type Error = &'static str;

    fn digest(&self) -> Digest32 {
        Digest32::of("forl.test.counter.v1", &self.value.to_le_bytes())
    }

    fn claims(
        &self,
        _: &OperationalState<'world>,
        _: &WakeContext,
        _: &Increment,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        Ok(vec![ResourceClaim::named("test-control", "shared-counter")])
    }

    fn apply(
        &mut self,
        _: &mut OperationalState<'world>,
        _: &WakeContext,
        action: &Increment,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        self.value = self.value.checked_add(action.0)
            .ok_or(MoveFailure::Fatal("counter overflow"))?;
        Ok(OperationalEffect::Observation(self.digest()))
    }
}

fn request(increment: u64, citations: Vec<ObservationCitation>) -> DecisionRequest<Increment> {
    DecisionRequest { action: Increment(increment), citations }
}

fn admission_error<T>(result: Result<T, DecisionAdmissionError>) -> DecisionAdmissionError {
    match result {
        Err(error) => error,
        Ok(_) => panic!("invalid admission succeeded"),
    }
}

fn execute<'world>(
    coordinator: &mut DecisionCoordinator,
    state: &mut OperationalState<'world>,
    timeline: &ObservationTimeline,
    event: &ScheduledEvent<QueuedDecision<Increment>>,
    adapter: &mut Counter,
) -> Result<DecisionExecution, DecisionError<&'static str>> {
    coordinator.execute(
        state,
        timeline,
        event.key(),
        event.within(),
        event.payload(),
        adapter,
        &mut native::Meter(1000),
    )
}

#[test]
fn forged_wake_seat_world_and_batch_preflight_cannot_consume_the_context() {
    let observations = timeline(world(), AccessClass::Actor, &[(0, 0, 0, 100)]);
    let foreign = timeline(
        WorldId::parse("another-world").unwrap(),
        AccessClass::Actor,
        &[(0, 0, 0, 100)],
    );
    let mut coordinator = coordinator(1);
    let initial = coordinator.evaluator_digest();
    let wrong_world = admission_error(
        coordinator.issue_wake(&foreign, &planner(), SimTimeNs(0)),
    );
    assert_eq!(wrong_world.code(), 109);
    assert_eq!(coordinator.evaluator_digest(), initial);

    let wake = coordinator.issue_wake(&observations, &planner(), SimTimeNs(0)).unwrap();
    let admitted = coordinator.evaluator_digest();
    assert_eq!(
        admission_error(coordinator.queue_batch(
            &planner(), Digest32::of_content(b"forged wake"), SimTimeNs(0),
            vec![request(1, Vec::new())],
        )),
        DecisionAdmissionError::InvalidWake
    );
    assert_eq!(
        admission_error(coordinator.queue_batch(
            &scheduler(), wake.id(), SimTimeNs(0), vec![request(1, Vec::new())],
        )),
        DecisionAdmissionError::InvalidWake
    );
    assert_eq!(
        admission_error(coordinator.queue_batch::<Increment>(
            &planner(), wake.id(), SimTimeNs(0), Vec::new(),
        )),
        DecisionAdmissionError::EmptyBatch
    );
    let over_cap = admission_error(coordinator.queue_batch(
        &planner(), wake.id(), SimTimeNs(0),
        vec![request(1, Vec::new()), request(2, Vec::new())],
    ));
    assert_eq!(over_cap, DecisionAdmissionError::BatchOverCap { moves: 2, cap: 1 });
    assert_eq!(over_cap.subcase(), Some("move_batch_over_cap"));
    assert_eq!(over_cap.exit_code(), 2);
    assert_eq!(coordinator.evaluator_digest(), admitted);

    let events = coordinator.queue_batch(
        &planner(), wake.id(), SimTimeNs(0), vec![request(1, Vec::new())],
    ).unwrap();
    let materials = native::Materials::new();
    let mut state = physical_at(&materials, 0);
    let mut adapter = Counter::default();
    assert!(execute(&mut coordinator, &mut state, &observations, &events[0], &mut adapter)
        .unwrap().outcome.is_applied());
    assert_eq!(adapter.value, 1);
}

#[test]
fn citations_are_pinned_to_wake_time_for_both_availability_and_recording() {
    let materials = native::Materials::new();
    for (available, recorded) in [(native::HOUR_NS, 0), (0, native::HOUR_NS)] {
        let mut observations = timeline(
            world(), AccessClass::Actor,
            &[(0, 0, 0, 100), (1, available, recorded, 80)],
        );
        let mut coordinator = coordinator(2);
        let wake = coordinator.issue_wake(&observations, &planner(), SimTimeNs(0)).unwrap();
        let originally_delivered = wake.snapshot().citations()[0].clone();
        assert_eq!(originally_delivered.key.revision, 0);

        observations.advance_to(SimTimeNs(native::HOUR_NS)).unwrap();
        let query = AsOf::at(TimeAxis::Sim(world()), SimTimeNs(native::HOUR_NS)).unwrap();
        let later = observations.observe(&planner(), &query).unwrap().citations()[0].clone();
        assert_eq!(later.key.revision, 1);
        let events = coordinator.queue_batch(
            &planner(), wake.id(), SimTimeNs(native::HOUR_NS),
            vec![request(99, vec![later]), request(1, vec![originally_delivered])],
        ).unwrap();
        let mut state = physical_at(&materials, native::HOUR_NS);
        let mut adapter = Counter::default();
        let rejected = execute(
            &mut coordinator, &mut state, &observations, &events[0], &mut adapter,
        ).unwrap();
        assert_eq!(rejected.outcome.refusal(), Some(&DecisionRefusal::InvalidCitation));
        assert_eq!(rejected.outcome.refusal().unwrap().code(), 510);
        assert_eq!(adapter.value, 0);
        let accepted = execute(
            &mut coordinator, &mut state, &observations, &events[1], &mut adapter,
        ).unwrap();
        assert!(accepted.outcome.is_applied());
        assert_eq!(adapter.value, 1);
    }
}

#[test]
fn a_new_wake_rejects_an_old_ticket_and_an_eligible_but_unissued_revision() {
    let materials = native::Materials::new();
    let mut observations = timeline(
        world(), AccessClass::Actor,
        &[(0, 0, 0, 100), (1, native::HOUR_NS, native::HOUR_NS, 80)],
    );
    let mut coordinator = coordinator(1);
    let old_wake = coordinator.issue_wake(&observations, &planner(), SimTimeNs(0)).unwrap();
    let old_citation = old_wake.snapshot().citations()[0].clone();
    let first = coordinator.queue_batch(
        &planner(), old_wake.id(), SimTimeNs(0), vec![request(1, vec![old_citation.clone()])],
    ).unwrap();
    let mut state = physical_at(&materials, 0);
    let mut adapter = Counter::default();
    assert!(execute(&mut coordinator, &mut state, &observations, &first[0], &mut adapter)
        .unwrap().outcome.is_applied());

    observations.advance_to(SimTimeNs(native::HOUR_NS)).unwrap();
    let new_wake = coordinator.issue_wake(
        &observations, &planner(), SimTimeNs(native::HOUR_NS),
    ).unwrap();
    assert_ne!(old_wake.id(), new_wake.id());
    assert_eq!(new_wake.snapshot().citations()[0].key.revision, 1);
    let before = coordinator.evaluator_digest();
    assert_eq!(
        admission_error(coordinator.queue_batch(
            &planner(), old_wake.id(), SimTimeNs(native::HOUR_NS),
            vec![request(99, Vec::new())],
        )),
        DecisionAdmissionError::InvalidWake
    );
    assert_eq!(coordinator.evaluator_digest(), before);
    // The older immutable record remains a valid historical observation, but
    // was not delivered by this exact wake. This bounded API admits only that
    // wake's issued references rather than silently widening its evidence.
    assert!(observations.check_citation(
        &planner(), &old_citation, new_wake.snapshot().query(),
    ).is_ok());
    let next = coordinator.queue_batch(
        &planner(), new_wake.id(), SimTimeNs(native::HOUR_NS),
        vec![request(99, vec![old_citation])],
    ).unwrap();
    let mut state = physical_at(&materials, native::HOUR_NS);
    let result = execute(
        &mut coordinator, &mut state, &observations, &next[0], &mut adapter,
    ).unwrap();
    assert_eq!(result.outcome.refusal(), Some(&DecisionRefusal::InvalidCitation));
    assert_eq!(adapter.value, 1);
}

#[test]
fn registered_role_rank_controls_conflicts_not_batch_arrival_or_seat_spelling() {
    let observations = timeline(world(), AccessClass::Actor, &[]);
    let mut coordinator = coordinator(1);
    let planner_wake = coordinator.issue_wake(&observations, &planner(), SimTimeNs(0)).unwrap();
    let scheduler_wake = coordinator.issue_wake(&observations, &scheduler(), SimTimeNs(0)).unwrap();
    let planner_events = coordinator.queue_batch(
        &planner(), planner_wake.id(), SimTimeNs(0), vec![request(99, Vec::new())],
    ).unwrap();
    let scheduler_events = coordinator.queue_batch(
        &scheduler(), scheduler_wake.id(), SimTimeNs(0), vec![request(1, Vec::new())],
    ).unwrap();
    let materials = native::Materials::new();
    let mut state = physical_at(&materials, 0);
    let mut adapter = Counter::default();
    let before = coordinator.evaluator_digest();
    assert!(matches!(
        execute(&mut coordinator, &mut state, &observations, &planner_events[0], &mut adapter),
        Err(DecisionError::OrderViolation)
    ));
    assert_eq!(coordinator.evaluator_digest(), before);
    assert_eq!(adapter.value, 0);
    let winner = execute(
        &mut coordinator, &mut state, &observations, &scheduler_events[0], &mut adapter,
    ).unwrap();
    assert!(winner.outcome.is_applied());
    let loser = execute(
        &mut coordinator, &mut state, &observations, &planner_events[0], &mut adapter,
    ).unwrap();
    assert_eq!(adapter.value, 1);
    assert_eq!(
        loser.outcome.refusal(),
        Some(&DecisionRefusal::SameTickConflict {
            winner: scheduler_events[0].payload().identity().clone(),
            at: SimTimeNs(0),
        })
    );
    let refusal = loser.outcome.refusal().unwrap();
    let told = (refusal.code(), refusal.subcase(), refusal.exit_code());
    assert_eq!(told, (702, Some("same_tick_conflict"), 6));
}

#[test]
fn a_round_sent_move_by_move_gives_the_outcomes_of_a_batch() {
    let observations = timeline(world(), AccessClass::Actor, &[]);
    let materials = native::Materials::new();
    // Every move claims the one counter, so the first wins and the others lose to it.
    let play = |one_by_one: bool| {
        let mut coordinator = coordinator(2);
        let mut state = physical_at(&materials, 0);
        let mut adapter = Counter::default();
        let wakes = [scheduler(), planner()].map(|seat| {
            let wake = coordinator.issue_wake(&observations, &seat, SimTimeNs(0)).unwrap();
            (seat, wake.id())
        });
        let mut outcomes = Vec::new();
        if one_by_one {
            for (seat, wake) in &wakes {
                for value in [3, 4] {
                    let event = coordinator.queue_move(seat, *wake, request(value, Vec::new())).unwrap();
                    outcomes.push(execute(&mut coordinator, &mut state, &observations, &event, &mut adapter).unwrap());
                }
            }
        } else {
            let mut events = Vec::new();
            for (seat, wake) in &wakes {
                let round = vec![request(3, Vec::new()), request(4, Vec::new())];
                events.extend(coordinator.queue_batch(seat, *wake, SimTimeNs(0), round).unwrap());
            }
            for event in &events {
                outcomes.push(execute(&mut coordinator, &mut state, &observations, event, &mut adapter).unwrap());
            }
        }
        let outcomes: Vec<_> = outcomes.iter().map(|done| done.outcome.digest()).collect();
        (outcomes, adapter.value, state.digest())
    };
    let batch = play(false);
    assert_eq!((batch.0.len(), batch.1), (4, 3));
    assert_eq!(play(true), batch);
}

#[test]
fn single_moves_keep_the_canonical_order_and_the_cap() {
    let observations = timeline(world(), AccessClass::Actor, &[]);
    let materials = native::Materials::new();
    let mut coordinator = coordinator(1);
    let mut state = physical_at(&materials, 0);
    let mut adapter = Counter::default();
    let first = coordinator.issue_wake(&observations, &scheduler(), SimTimeNs(0)).unwrap().id();
    let second = coordinator.issue_wake(&observations, &planner(), SimTimeNs(0)).unwrap().id();
    let one = || request(1, Vec::new());
    let before = coordinator.evaluator_digest();
    assert_eq!(
        admission_error(coordinator.queue_move(&planner(), second, one())),
        DecisionAdmissionError::WakeOutstanding
    );
    assert_eq!(
        admission_error(coordinator.queue_move(&scheduler(), second, one())),
        DecisionAdmissionError::InvalidWake
    );
    assert_eq!(coordinator.evaluator_digest(), before);
    let event = coordinator.queue_move(&scheduler(), first, one()).unwrap();
    assert_eq!(
        admission_error(coordinator.queue_move(&planner(), second, one())),
        DecisionAdmissionError::EarlierMovesPending
    );
    assert!(execute(&mut coordinator, &mut state, &observations, &event, &mut adapter)
        .unwrap().outcome.is_applied());
    let answered = coordinator.evaluator_digest();
    assert_eq!(
        admission_error(coordinator.queue_move(&scheduler(), first, one())),
        DecisionAdmissionError::BatchOverCap { moves: 2, cap: 1 }
    );
    assert_eq!(
        admission_error(coordinator.queue_batch(&scheduler(), first, SimTimeNs(0), vec![one()])),
        DecisionAdmissionError::WakeAlreadySubmitted
    );
    assert_eq!(coordinator.evaluator_digest(), answered);
    coordinator.queue_move(&planner(), second, one()).unwrap();
}

#[test]
fn forged_scheduler_metadata_cannot_change_or_consume_an_admitted_move() {
    let observations = timeline(world(), AccessClass::Actor, &[]);
    let mut coordinator = coordinator(1);
    let wake = coordinator.issue_wake(&observations, &planner(), SimTimeNs(0)).unwrap();
    let events = coordinator.queue_batch(
        &planner(), wake.id(), SimTimeNs(0), vec![request(1, Vec::new())],
    ).unwrap();
    let event = &events[0];
    let materials = native::Materials::new();
    let mut state = physical_at(&materials, 0);
    let mut adapter = Counter::default();
    let before = coordinator.evaluator_digest();
    let wrong_order = WithinClass::ApplyMove {
        role: "Scheduler".into(), seat: scheduler(), move_index: 0,
    };
    assert!(matches!(
        coordinator.execute(
            &mut state, &observations, event.key(), &wrong_order, event.payload(),
            &mut adapter, &mut native::Meter(1000),
        ),
        Err(DecisionError::InvalidEvent)
    ));
    assert_eq!(coordinator.evaluator_digest(), before);
    assert_eq!(adapter.value, 0);
    assert!(execute(&mut coordinator, &mut state, &observations, event, &mut adapter)
        .unwrap().outcome.is_applied());
    assert_eq!(adapter.value, 1);
}

#[test]
fn conflict_receipt_cannot_disclose_a_winners_seat_restricted_observation_hash() {
    let materials = native::Materials::new();
    let mut results: Vec<(Digest32, DecisionOutcome)> = Vec::new();
    for private_value in [100, 777] {
        let observations = timeline(
            world(),
            AccessClass::SeatRestricted([scheduler()].into_iter().collect()),
            &[(0, 0, 0, private_value)],
        );
        let mut coordinator = coordinator(1);
        let winner_wake = coordinator.issue_wake(
            &observations, &scheduler(), SimTimeNs(0),
        ).unwrap();
        let loser_wake = coordinator.issue_wake(
            &observations, &planner(), SimTimeNs(0),
        ).unwrap();
        assert!(loser_wake.snapshot().channels().is_empty());
        let winner = coordinator.queue_batch(
            &scheduler(), winner_wake.id(), SimTimeNs(0),
            vec![request(1, winner_wake.snapshot().citations().to_vec())],
        ).unwrap();
        let loser = coordinator.queue_batch(
            &planner(), loser_wake.id(), SimTimeNs(0), vec![request(99, Vec::new())],
        ).unwrap();
        let mut state = physical_at(&materials, 0);
        let mut adapter = Counter::default();
        assert!(execute(&mut coordinator, &mut state, &observations, &winner[0], &mut adapter)
            .unwrap().outcome.is_applied());
        let outcome = execute(
            &mut coordinator, &mut state, &observations, &loser[0], &mut adapter,
        ).unwrap().outcome;
        assert!(matches!(outcome.refusal(), Some(DecisionRefusal::SameTickConflict { .. })));
        results.push((winner_wake.snapshot().digest(), outcome));
    }
    assert_ne!(results[0].0, results[1].0, "the winner's actual private observations must differ");
    assert_eq!(results[0].1, results[1].1, "the losing seat must see identical feedback");
    assert_eq!(results[0].1.digest(), results[1].1.digest());
}

#[test]
fn acknowledgments_bind_the_command_without_hashing_uncited_private_observations() {
    let materials = native::Materials::new();
    let mut outcomes = Vec::new();
    for (private_value, increment) in [(100, 1), (777, 1), (100, 2)] {
        let observations = timeline(
            world(), AccessClass::SeatRestricted([planner()].into_iter().collect()),
            &[(0, 0, 0, private_value)],
        );
        let mut coordinator = coordinator(1);
        let wake = coordinator.issue_wake(&observations, &planner(), SimTimeNs(0)).unwrap();
        let events = coordinator.queue_batch(
            &planner(), wake.id(), SimTimeNs(0), vec![request(increment, Vec::new())],
        ).unwrap();
        let mut state = physical_at(&materials, 0);
        let mut adapter = Counter::default();
        outcomes.push(execute(
            &mut coordinator, &mut state, &observations, &events[0], &mut adapter,
        ).unwrap().outcome);
    }
    assert_eq!(outcomes[0], outcomes[1]);
    assert_eq!(outcomes[0].digest(), outcomes[1].digest());
    assert_ne!(outcomes[0].request_digest(), outcomes[2].request_digest());
    assert_ne!(outcomes[0].digest(), outcomes[2].digest());
}
