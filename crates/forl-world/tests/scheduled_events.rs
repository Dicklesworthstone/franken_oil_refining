//! Generated events and dishonest effect declarations on real refinery state.
#[allow(dead_code)]
#[path = "../examples/scheduled_dispatch.rs"]
mod fixture;

use fixture::{Action, Driver, DriverError, HOUR_NS, Materials, Meter, StorageLimits};
use forl_clock::{
    Digest32, EventKey, PriorityClass, PriorityOrder, QueueError, ScheduledEvent, SimTimeNs,
    StableId, WithinClass,
};
use forl_flowsheet::network::{Encoder, StreamInventory, WorkMeter};
use forl_world::scheduling::{
    AdvanceBudget, AdvanceError, BudgetKind, EventOutcome, OperationalDriver, OperationalEffect,
    OperationalSimulation,
};
use forl_world::{OperationalState, SettlementResult};

#[derive(Clone)]
enum Behavior {
    FutureMode,
    EarlierKey,
    Replay(StableId),
    SameTickLoop,
    FalseObservation,
}

#[derive(Clone)]
struct GeneratingDriver<'a> {
    inner: Driver<'a>,
    behavior: Behavior,
    calls: u64,
}

fn ranked_id(index: u64) -> StableId {
    let mut bytes = [0; 32];
    bytes[24..].copy_from_slice(&index.to_be_bytes());
    StableId(Digest32::from_bytes(bytes))
}

fn scheduled(
    at: i64,
    class: PriorityClass,
    id: StableId,
    action: Action,
) -> ScheduledEvent<Action> {
    ScheduledEvent::new(
        EventKey {
            t: SimTimeNs(at),
            class,
            id,
        },
        WithinClass::Stable,
        action.digest(),
        action,
    )
}

fn observe(at: i64, id: u64, label: &str) -> ScheduledEvent<Action> {
    scheduled(
        at,
        PriorityClass::Release,
        ranked_id(id),
        Action::Observe {
            label: label.into(),
        },
    )
}

impl<'a> OperationalDriver<'a> for GeneratingDriver<'a> {
    type Event = Action;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.inner.digest().as_bytes());
        out.field(&self.calls.to_le_bytes());
        match self.behavior {
            Behavior::FutureMode => out.field(&[0]),
            Behavior::EarlierKey => out.field(&[1]),
            Behavior::Replay(id) => {
                out.field(&[2]);
                out.field(id.0.as_bytes());
            }
            Behavior::SameTickLoop => out.field(&[3]),
            Behavior::FalseObservation => out.field(&[4]),
        }
        Digest32::of("forl.test.generated-driver.v1", &out.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'a>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.inner.next_interval_boundary(state, meter)
    }

    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'a>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, DriverError> {
        self.inner.settle_interval(state, end, meter)
    }

    fn handle_event(
        &mut self,
        state: &mut OperationalState<'a>,
        event: &ScheduledEvent<Action>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Action>, DriverError> {
        self.calls = self.calls.checked_add(1).ok_or(DriverError::Overflow)?;
        let before = (state.digest(), state.head());
        let mut outcome = self.inner.handle_event(state, event, meter)?;
        if matches!(self.behavior, Behavior::FalseObservation) {
            // Prove the adversary really changed native state before disguising
            // a successful logistics/transition receipt as an observation.
            assert_ne!((state.digest(), state.head()), before);
            outcome.effect = OperationalEffect::Observation(self.digest());
            return Ok(outcome);
        }
        let Action::Observe { label } = event.payload() else {
            return Ok(outcome);
        };
        if label != "generate" {
            return Ok(outcome);
        }
        let child = match self.behavior {
            Behavior::FutureMode => scheduled(
                3 * HOUR_NS / 4,
                PriorityClass::Commit,
                ranked_id(20),
                Action::Mode { distillate: true },
            ),
            Behavior::EarlierKey => observe(event.key().t.0, 1, "too-early"),
            Behavior::Replay(id) => scheduled(
                2 * HOUR_NS,
                PriorityClass::Release,
                id,
                Action::Observe {
                    label: "replayed".into(),
                },
            ),
            Behavior::SameTickLoop => observe(
                event.key().t.0,
                self.calls.checked_add(1).ok_or(DriverError::Overflow)?,
                "generate",
            ),
            Behavior::FalseObservation => unreachable!("handled above"),
        };
        outcome.generated.push(child);
        Ok(outcome)
    }
}

fn world<'a>(
    materials: &'a Materials,
    behavior: Behavior,
    events: Vec<ScheduledEvent<Action>>,
) -> OperationalSimulation<'a, GeneratingDriver<'a>> {
    let base = fixture::simulation(materials, StorageLimits::default(), Vec::new());
    OperationalSimulation::new(
        base.state().clone(),
        GeneratingDriver {
            inner: base.driver().clone(),
            behavior,
            calls: 0,
        },
        PriorityOrder::canonical(Vec::new()).unwrap(),
        base.clocks().clone(),
        events,
    )
    .unwrap()
}

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    simulation: Digest32,
    history: Digest32,
    physical: Digest32,
    physical_history: Digest32,
    queue: Digest32,
    driver: Digest32,
    now: SimTimeNs,
    intervals: u64,
    stocks: Vec<StreamInventory>,
}

fn checkpoint<'a>(world: &OperationalSimulation<'a, GeneratingDriver<'a>>) -> Checkpoint {
    Checkpoint {
        simulation: world.digest(),
        history: world.head(),
        physical: world.state().digest(),
        physical_history: world.state().head(),
        queue: world.queue().digest(),
        driver: world.driver().digest(),
        now: world.now(),
        intervals: world.state().settled_intervals(),
        stocks: world
            .state()
            .farm()
            .tanks()
            .values()
            .map(|tank| tank.inventory().clone())
            .chain(
                world
                    .state()
                    .process()
                    .holdups
                    .values()
                    .flatten()
                    .map(|hold| hold.inventory.clone()),
            )
            .collect(),
    }
}

#[test]
fn future_generated_mode_splits_actual_physics_and_executes_once() {
    let materials = Materials::new();
    let parent = observe(HOUR_NS / 2, 10, "generate");
    let child = scheduled(
        3 * HOUR_NS / 4,
        PriorityClass::Commit,
        ranked_id(20),
        Action::Mode { distillate: true },
    );
    let mut actual = world(&materials, Behavior::FutureMode, vec![parent.clone()]);
    let report = actual.advance_until(
        SimTimeNs(HOUR_NS),
        fixture::generous_budget(),
        &mut Meter(1000),
    );
    assert!(report.is_complete(), "{:?}", report.halt);
    let endpoints: Vec<_> = report
        .boundaries
        .iter()
        .map(|boundary| {
            let interval = boundary.interval.as_ref().expect("positive interval");
            (interval.receipt.start().0, interval.receipt.end().0)
        })
        .collect();
    assert_eq!(
        endpoints,
        [
            (0, HOUR_NS / 2),
            (HOUR_NS / 2, 3 * HOUR_NS / 4),
            (3 * HOUR_NS / 4, HOUR_NS),
        ]
    );
    assert_eq!(
        actual.driver().inner.handled,
        [parent.key().id, child.key().id]
    );
    assert_eq!(actual.driver().calls, 2);
    assert_eq!(actual.driver().inner.mode(), "distillate");
    assert!(actual.queue().is_empty());
    // A predeclared occurrence must produce the same native physical state as
    // the dynamically generated one, including receipts and cumulative totals.
    let mut explicit =
        fixture::simulation(&materials, StorageLimits::default(), vec![parent, child]);
    let expected = explicit.advance_until(
        SimTimeNs(HOUR_NS),
        fixture::generous_budget(),
        &mut Meter(1000),
    );
    assert!(expected.is_complete(), "{:?}", expected.halt);
    assert_eq!(actual.state().digest(), explicit.state().digest());
    assert_eq!(actual.state().head(), explicit.state().head());
    assert_eq!(
        actual.state().process_sequence(),
        explicit.state().process_sequence()
    );
}

#[test]
fn earlier_same_class_generated_key_rolls_back_physics_handler_and_queue() {
    let materials = Materials::new();
    let parent = observe(HOUR_NS, 2, "generate");
    let mut world = world(&materials, Behavior::EarlierKey, vec![parent.clone()]);
    let before = checkpoint(&world);
    let mut meter = Meter(1000);
    let report = world.advance_until(SimTimeNs(HOUR_NS), fixture::generous_budget(), &mut meter);
    assert!(matches!(report.halt, Some(AdvanceError::Queue(
        QueueError::BeforeAcknowledgedOrder(key),
    )) if key.class == PriorityClass::Release && key.id == ranked_id(1)));
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.queue().peek().unwrap().key(), parent.key());
    assert!(meter.0 < 1000, "attempted native work must not be refunded");
}

#[test]
fn generated_replay_of_previously_accepted_identity_preserves_that_boundary() {
    let materials = Materials::new();
    let accepted = observe(0, 1, "accepted");
    let parent = observe(HOUR_NS, 2, "generate");
    let mut world = world(
        &materials,
        Behavior::Replay(accepted.key().id),
        vec![parent.clone(), accepted.clone()],
    );
    let first = world.advance_until(SimTimeNs(0), fixture::generous_budget(), &mut Meter(1000));
    assert!(first.is_complete(), "{:?}", first.halt);
    assert_eq!(world.driver().inner.handled, [accepted.key().id]);
    let before = checkpoint(&world);
    let report = world.advance_until(
        SimTimeNs(HOUR_NS),
        fixture::generous_budget(),
        &mut Meter(1000),
    );
    assert!(
        matches!(report.halt, Some(AdvanceError::Queue(QueueError::DuplicateId(id)))
        if id == accepted.key().id)
    );
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.queue().peek().unwrap().key(), parent.key());
    assert_eq!(world.driver().calls, 1);
}

#[test]
fn same_tick_forward_generation_cannot_escape_event_budget_or_partially_publish() {
    let materials = Materials::new();
    let mut world = world(
        &materials,
        Behavior::SameTickLoop,
        vec![observe(HOUR_NS, 1, "generate")],
    );
    let before = checkpoint(&world);
    let mut meter = Meter(1000);
    let report = world.advance_until(
        SimTimeNs(HOUR_NS),
        AdvanceBudget {
            max_boundaries: 4,
            max_events: 3,
        },
        &mut meter,
    );
    assert!(matches!(
        report.halt,
        Some(AdvanceError::BudgetExhausted {
            at: SimTimeNs(HOUR_NS),
            kind: BudgetKind::Events,
        })
    ));
    assert_eq!(report.events_attempted, 3);
    assert_eq!(report.boundaries_attempted, 1);
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert!(world.driver().inner.handled.is_empty());
    assert_eq!(world.queue().len(), 1);
    assert!(meter.0 < 1000);
}

#[test]
fn real_native_mutations_cannot_be_laundered_into_observation_receipts() {
    let materials = Materials::new();
    for action in [
        Action::Mode { distillate: true },
        Action::CargoAndLift {
            lift: false,
            oil_umol: 1_000_000,
            hydrogen_umol: 0,
        },
    ] {
        let command = scheduled(HOUR_NS, PriorityClass::Commit, ranked_id(1), action);
        let mut world = world(
            &materials,
            Behavior::FalseObservation,
            vec![command.clone()],
        );
        let before = checkpoint(&world);
        let mut meter = Meter(1000);
        let report =
            world.advance_until(SimTimeNs(HOUR_NS), fixture::generous_budget(), &mut meter);
        assert!(
            matches!(report.halt, Some(AdvanceError::InvalidEventReceipt { event })
            if event == command.key())
        );
        assert!(report.boundaries.is_empty());
        assert_eq!(checkpoint(&world), before);
        assert_eq!(world.driver().inner.mode(), "naphtha");
        assert!(meter.0 < 1000);
    }
}
