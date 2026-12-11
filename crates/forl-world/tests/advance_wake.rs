//! Accepted native wake boundaries over real refinery and observation drivers.
#[allow(dead_code)]
#[path = "../examples/decided_dispatch.rs"]
mod decided;
#[allow(dead_code)]
#[path = "../examples/observed_dispatch.rs"]
mod observed;

use forl_clock::{
    Digest32, PriorityClass, PriorityOrder, ScheduledEvent, SimTimeNs, StableId,
};
use forl_flowsheet::network::{Encoder, WorkMeter};
use forl_tankage::TankAvailability;
use forl_world::decisions::{DecisionError, DecisionRefusal};
use forl_world::scheduling::{
    AdvanceBudget, AdvanceError, AdvanceReport, BudgetKind, EventOutcome, OperationalDriver,
    OperationalEffect, OperationalSimulation, WakeAdvanceStop,
};
use forl_world::{OperationalState, SettlementResult};

fn checkpoint<'world, D: OperationalDriver<'world>>(
    world: &OperationalSimulation<'world, D>,
) -> [Digest32; 7] {
    [
        world.digest(),
        world.head(),
        world.state().digest(),
        world.state().head(),
        world.driver().digest(),
        world.queue().digest(),
        world.clocks().digest(),
    ]
}

fn receipts<E>(report: &AdvanceReport<E>) -> Vec<Digest32> {
    report.boundaries.iter().map(|boundary| boundary.receipt.digest()).collect()
}

#[test]
fn wake_stop_drains_native_moves_and_resumes_with_uninterrupted_receipts() {
    let materials = decided::Materials::new();
    let events = decided::events(decided::ANNOUNCED_RELEASE, true);
    let mut paused = decided::simulation(&materials, decided::Scenario::StopThenConflict, events.clone());
    let mut continuous = decided::simulation(&materials, decided::Scenario::StopThenConflict, events);
    let horizon = SimTimeNs(3 * decided::HOUR_NS);
    let mut paused_meter = decided::Meter(1000);
    let first = paused.advance_to_wake_boundary(horizon, decided::generous_budget(), &mut paused_meter);
    assert_eq!(first.reason, Some(WakeAdvanceStop::Wake { at: SimTimeNs(decided::HOUR_NS) }));
    assert!(first.advance.halt.is_none(), "{:?}", first.advance.halt);
    assert_eq!(first.advance.until, horizon);
    assert!(!first.advance.is_complete(), "early successful stop retains its requested horizon");
    assert_eq!(paused.driver().wakes().len(), 1);
    assert_eq!(paused.driver().outcomes().len(), 1, "the Class-9 abstention also committed");
    assert!(paused.driver().outcomes()[0].1.is_applied());

    let second = paused.advance_to_wake_boundary(horizon, decided::generous_budget(), &mut paused_meter);
    assert_eq!(second.reason, Some(WakeAdvanceStop::Wake { at: decided::ANNOUNCED_RELEASE }));
    assert!(second.advance.halt.is_none(), "{:?}", second.advance.halt);
    assert_eq!(second.advance.from, SimTimeNs(decided::HOUR_NS));
    assert_eq!(second.advance.reached, decided::ANNOUNCED_RELEASE);
    let classes: Vec<_> = second.advance.boundaries.iter().flat_map(|boundary| &boundary.events)
        .map(|event| event.key.class).collect();
    assert_eq!(classes, [
        PriorityClass::Release, PriorityClass::Wake,
        PriorityClass::ApplyMove, PriorityClass::ApplyMove,
    ]);
    assert_eq!(paused.driver().applied_changes(), 1);
    assert_eq!(paused.state().farm().tank(&decided::tank(3)).unwrap().mass_fg(),
        1028 * decided::FG_PER_GRAM);
    assert_eq!(paused.state().farm().tank(&decided::tank(3)).unwrap().availability(),
        TankAvailability::OutOfService);
    let outcomes = paused.driver().outcomes();
    assert_eq!(outcomes[2].1.refusal(), Some(&DecisionRefusal::SameTickConflict {
        winner: outcomes[1].1.identity().clone(),
        at: decided::ANNOUNCED_RELEASE,
    }));

    let mut continuous_meter = decided::Meter(1000);
    let full = continuous.advance_until(
        decided::ANNOUNCED_RELEASE, decided::generous_budget(), &mut continuous_meter,
    );
    assert!(full.is_complete(), "{:?}", full.halt);
    let split_receipts: Vec<_> = receipts(&first.advance).into_iter()
        .chain(receipts(&second.advance)).collect();
    assert_eq!(split_receipts, receipts(&full));
    assert_eq!(checkpoint(&paused), checkpoint(&continuous));
    assert_eq!(paused_meter.0, continuous_meter.0, "pausing creates no uncharged or repeated work");
}

#[test]
fn wake_at_current_horizon_is_drained_once_without_an_extra_interval() {
    let materials = observed::Materials::new();
    let at = SimTimeNs(0);
    let mut world = observed::simulation(&materials, vec![observed::event(
        at, PriorityClass::Wake, "opening-wake", observed::Action::Wake,
    )]);
    let physical = (world.state().digest(), world.state().head());
    let mut meter = observed::Meter(1000);
    let report = world.advance_to_wake_boundary(at, observed::generous_budget(), &mut meter);
    assert_eq!(report.reason, Some(WakeAdvanceStop::Wake { at }));
    assert!(report.advance.is_complete());
    assert_eq!(report.advance.boundaries.len(), 1);
    assert!(report.advance.boundaries[0].interval.is_none());
    assert_eq!(world.state().settled_intervals(), 0);
    assert_eq!(world.driver().wakes().len(), 1);
    assert_eq!((world.state().digest(), world.state().head()), physical);

    let before = (checkpoint(&world), meter.0);
    let again = world.advance_to_wake_boundary(
        at, AdvanceBudget { max_boundaries: 0, max_events: 0 }, &mut meter,
    );
    assert_eq!(again.reason, Some(WakeAdvanceStop::Horizon));
    assert!(again.advance.is_complete());
    assert!(again.advance.boundaries.is_empty());
    assert_eq!((checkpoint(&world), meter.0), before);
}

#[test]
fn horizon_without_a_wake_preserves_later_work_and_native_continuation() {
    let materials = observed::Materials::new();
    let events: Vec<_> = observed::events(observed::ANNOUNCED_RELEASE, true).into_iter()
        .filter(|event| event.key().class != PriorityClass::Wake
            || event.key().t == observed::ANNOUNCED_RELEASE).collect();
    let mut bounded = observed::simulation(&materials, events.clone());
    let mut continuous = observed::simulation(&materials, events);
    let horizon = SimTimeNs(3 * observed::HOUR_NS / 2);
    let result = bounded.advance_to_wake_boundary(
        horizon, observed::generous_budget(), &mut observed::Meter(1000),
    );
    assert_eq!(result.reason, Some(WakeAdvanceStop::Horizon));
    assert!(result.advance.is_complete(), "{:?}", result.advance.halt);
    assert!(bounded.driver().wakes().is_empty());
    assert_eq!(bounded.queue().next_time(), Some(observed::ANNOUNCED_RELEASE));
    let expected = continuous.advance_until(
        horizon, observed::generous_budget(), &mut observed::Meter(1000),
    );
    assert!(expected.is_complete());
    assert_eq!(receipts(&result.advance), receipts(&expected));
    assert_eq!(checkpoint(&bounded), checkpoint(&continuous));
}

/// The real observation driver publishes one boundary and then discovers a
/// wake that was absent from the initial queue. Both future and same-tick
/// children use the native event-admission path.
#[derive(Clone)]
struct GeneratingDriver<'world> {
    inner: observed::Driver<'world>,
    trigger: StableId,
    wake_at: SimTimeNs,
    calls: u64,
}

impl<'world> OperationalDriver<'world> for GeneratingDriver<'world> {
    type Event = observed::Action;
    type Error = observed::DriverError;

    fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(self.inner.digest().as_bytes());
        bytes.field(self.trigger.0.as_bytes());
        bytes.field(&self.wake_at.0.to_le_bytes());
        bytes.field(&self.calls.to_le_bytes());
        Digest32::of("forl.test.wake-generator.v1", &bytes.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'world>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.inner.next_interval_boundary(state, meter)
    }

    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'world>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        self.inner.settle_interval(state, end, meter)
    }

    fn handle_event(
        &mut self,
        state: &mut OperationalState<'world>,
        event: &ScheduledEvent<Self::Event>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Self::Event>, Self::Error> {
        self.calls = self.calls.checked_add(1).ok_or(observed::DriverError::ArithmeticDomain)?;
        let mut outcome = self.inner.handle_event(state, event, meter)?;
        if event.key().id == self.trigger {
            if self.wake_at > event.key().t {
                outcome.generated.push(observed::event(
                    self.wake_at, PriorityClass::Release, "generated-publication", observed::Action::Publish,
                ));
            }
            outcome.generated.push(observed::event(
                self.wake_at, PriorityClass::Wake, "generated-wake", observed::Action::Wake,
            ));
        }
        outcome.effect = OperationalEffect::Observation(self.digest());
        Ok(outcome)
    }
}

fn generating<'world>(
    materials: &'world observed::Materials,
    wake_at: SimTimeNs,
) -> OperationalSimulation<'world, GeneratingDriver<'world>> {
    let base = observed::simulation(materials, Vec::new());
    let trigger = observed::event(
        SimTimeNs(observed::HOUR_NS), PriorityClass::Release,
        "discover-wake", observed::Action::Publish,
    );
    OperationalSimulation::new(
        base.state().clone(),
        GeneratingDriver {
            inner: base.driver().clone(), trigger: trigger.key().id, wake_at, calls: 0,
        },
        PriorityOrder::canonical(vec!["Planner".into()]).unwrap(),
        base.clocks().clone(),
        vec![
            trigger,
            observed::event(observed::ANNOUNCED_RELEASE, PriorityClass::Release,
                "later-publication", observed::Action::Publish),
            observed::event(observed::ANNOUNCED_RELEASE, PriorityClass::Wake,
                "later-wake", observed::Action::Wake),
        ],
    ).unwrap()
}

#[test]
fn generated_wakes_stop_before_the_initially_queued_wake() {
    let materials = observed::Materials::new();
    for wake_at in [SimTimeNs(observed::HOUR_NS), SimTimeNs(3 * observed::HOUR_NS / 2)] {
        let mut world = generating(&materials, wake_at);
        let result = world.advance_to_wake_boundary(
            SimTimeNs(3 * observed::HOUR_NS), observed::generous_budget(), &mut observed::Meter(1000),
        );
        assert_eq!(result.reason, Some(WakeAdvanceStop::Wake { at: wake_at }));
        assert!(result.advance.halt.is_none(), "{:?}", result.advance.halt);
        assert_eq!(world.now(), wake_at);
        assert_eq!(world.driver().inner.wakes().len(), 1);
        assert_eq!(world.queue().next_time(), Some(observed::ANNOUNCED_RELEASE));
        assert_eq!(result.advance.boundaries.last().unwrap().events.last().unwrap().key.class,
            PriorityClass::Wake);
        assert_eq!(world.state().farm().tank(&observed::tank(3)).unwrap().mass_fg(),
            if wake_at.0 == observed::HOUR_NS {
                514 * observed::FG_PER_GRAM
            } else {
                771 * observed::FG_PER_GRAM
            });
    }
}

#[test]
fn caps_are_cumulative_across_accepted_boundaries() {
    let materials = observed::Materials::new();
    let wake_at = SimTimeNs(3 * observed::HOUR_NS / 2);
    let mut accepted = generating(&materials, wake_at);
    let first = accepted.advance_until(
        SimTimeNs(observed::HOUR_NS), observed::generous_budget(), &mut observed::Meter(1000),
    );
    assert!(first.is_complete());
    for (budget, kind, boundaries, events) in [
        (AdvanceBudget { max_boundaries: 1, max_events: 32 }, BudgetKind::Boundaries, 1, 1),
        (AdvanceBudget { max_boundaries: 16, max_events: 2 }, BudgetKind::Events, 2, 2),
    ] {
        let mut world = generating(&materials, wake_at);
        let mut meter = observed::Meter(1000);
        let result = world.advance_to_wake_boundary(
            SimTimeNs(3 * observed::HOUR_NS), budget, &mut meter,
        );
        assert_eq!(result.reason, None);
        assert!(matches!(result.advance.halt,
            Some(AdvanceError::BudgetExhausted { kind: actual, .. }) if actual == kind));
        assert_eq!(result.advance.boundaries_attempted, boundaries);
        assert_eq!(result.advance.events_attempted, events);
        assert_eq!(result.advance.boundaries.len(), 1);
        assert_eq!(checkpoint(&world), checkpoint(&accepted));
        assert!(world.driver().inner.wakes().is_empty());
        assert!(meter.0 < 1000, "failed work remains charged");
    }
}

#[test]
fn event_exhaustion_after_a_wake_rolls_back_its_native_decision_boundary() {
    let materials = decided::Materials::new();
    let mut world = decided::simulation(&materials, decided::Scenario::StopThenConflict,
        decided::events(decided::ANNOUNCED_RELEASE, true));
    let before = checkpoint(&world);
    let mut meter = decided::Meter(1000);
    let result = world.advance_to_wake_boundary(
        decided::ANNOUNCED_RELEASE,
        AdvanceBudget { max_boundaries: 16, max_events: 3 }, &mut meter,
    );
    assert_eq!(result.reason, None);
    assert!(matches!(result.advance.halt,
        Some(AdvanceError::BudgetExhausted { kind: BudgetKind::Events, .. })));
    assert_eq!(result.advance.events_attempted, 3, "collection, publication and wake ran tentatively");
    assert!(result.advance.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
    assert!(world.driver().wakes().is_empty());
    assert!(world.driver().outcomes().is_empty());
    assert!(meter.0 < 1000);

    let retry = world.advance_to_wake_boundary(
        decided::ANNOUNCED_RELEASE, decided::generous_budget(), &mut meter,
    );
    assert_eq!(retry.reason, Some(WakeAdvanceStop::Wake { at: SimTimeNs(decided::HOUR_NS) }));
    assert!(retry.advance.halt.is_none());
    assert_eq!(world.driver().wakes().len(), 1);
    assert_eq!(world.driver().outcomes().len(), 1);
}

#[test]
fn fatal_or_stopped_move_after_wake_cannot_report_a_successful_stop() {
    let materials = decided::Materials::new();
    for scenario in [decided::Scenario::FailAfterStop, decided::Scenario::BudgetAfterStop] {
        let mut world = decided::simulation(&materials, scenario,
            decided::events(decided::ANNOUNCED_RELEASE, true));
        let first = world.advance_until(
            SimTimeNs(decided::HOUR_NS), decided::generous_budget(), &mut decided::Meter(1000),
        );
        assert!(first.is_complete());
        let before = checkpoint(&world);
        let mut meter = decided::Meter(1000);
        let result = world.advance_to_wake_boundary(
            SimTimeNs(3 * decided::HOUR_NS), decided::generous_budget(), &mut meter,
        );
        assert_eq!(result.reason, None);
        match scenario {
            decided::Scenario::FailAfterStop => assert!(matches!(result.advance.halt,
                Some(AdvanceError::Driver {
                    source: decided::DriverError::Decision(DecisionError::Adapter(
                        decided::ControlError::ScriptedFailure)), ..
                }))),
            decided::Scenario::BudgetAfterStop => assert!(matches!(result.advance.halt,
                Some(AdvanceError::Driver {
                    source: decided::DriverError::Decision(DecisionError::WorkStopped(_)), ..
                }))),
            _ => unreachable!(),
        }
        assert_eq!(result.advance.reached, SimTimeNs(decided::HOUR_NS));
        assert!(result.advance.boundaries.is_empty());
        assert_eq!(checkpoint(&world), before);
        assert_eq!(world.driver().wakes().len(), 1);
        assert_eq!(world.driver().outcomes().len(), 1);
        assert_eq!(world.driver().applied_changes(), 0);
        assert!(meter.0 < 1000, "the failed native attempt was not refunded");
    }
}

#[test]
fn past_horizon_and_zero_work_refuse_without_wake_success() {
    let materials = observed::Materials::new();
    let mut world = observed::simulation(&materials,
        observed::events(observed::ANNOUNCED_RELEASE, true));
    let before = checkpoint(&world);
    let mut meter = observed::Meter(1000);
    let past = world.advance_to_wake_boundary(
        SimTimeNs(-1), observed::generous_budget(), &mut meter,
    );
    assert_eq!(past.reason, None);
    assert!(matches!(past.advance.halt, Some(AdvanceError::StopBeforeNow { .. })));
    assert_eq!(past.advance.boundaries_attempted, 0);
    assert_eq!(past.advance.events_attempted, 0);
    assert_eq!(meter.0, 1000);
    assert_eq!(checkpoint(&world), before);

    let stopped = world.advance_to_wake_boundary(
        observed::ANNOUNCED_RELEASE, observed::generous_budget(), &mut observed::Meter(0),
    );
    assert_eq!(stopped.reason, None);
    assert!(matches!(stopped.advance.halt, Some(AdvanceError::WorkStopped { .. })));
    assert!(stopped.advance.boundaries.is_empty());
    assert_eq!(checkpoint(&world), before);
}
