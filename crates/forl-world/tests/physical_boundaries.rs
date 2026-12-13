//! Long decision clocks must still settle native process edges exactly.
#[allow(dead_code)]
#[path = "../examples/scheduled_dispatch.rs"]
mod fixture;

use fixture::{Action, Driver, DriverError, HOUR_NS, Materials, Meter, StorageLimits,
    event, generous_budget, simulation};
use forl_clock::{ClockDecl, ClockName, ClockSchedule, ClockSet, PriorityClass,
    PriorityOrder, ScheduledEvent, SimDurationNs, SimTimeNs};
use forl_flowsheet::network::{Digest32, Encoder, ProcessStream, Stop, UnitId, WorkMeter};
use forl_flowsheet::{Port, RunError};
use forl_world::scheduling::{AdvanceBudget, AdvanceError, BudgetKind, EventOutcome,
    OperationalDriver, OperationalSimulation};
use forl_world::{OperationalState, SettlementError, SettlementResult};

fn day_clocks() -> ClockSet {
    ClockSet::new(vec![ClockSchedule::fixed(ClockDecl::fixed(
        ClockName::parse("day").unwrap(), 24 * HOUR_NS, SimDurationNs(0),
    ).unwrap()).unwrap()]).unwrap()
}

fn day_simulation<'a>(
    materials: &'a Materials,
    events: Vec<ScheduledEvent<Action>>,
) -> OperationalSimulation<'a, Driver<'a>> {
    let initial = simulation(materials, StorageLimits::default(), vec![]);
    // Deliberately omit both the Ops and gas-batch clock declarations. The
    // physical kernel must supply its own shorter edges through the driver.
    OperationalSimulation::new(
        initial.state().clone(), initial.driver().clone(),
        PriorityOrder::canonical(Vec::new()).unwrap(), day_clocks(), events,
    ).unwrap()
}

fn gas(interval: &SettlementResult) -> &ProcessStream {
    &interval.exports[&Port::new(UnitId::parse("plant-dispatch/BUFFER-1").unwrap(), 0)]
}

#[test]
fn day_clock_discovers_hourly_physical_edges_without_duplicating_clock_declarations() {
    let materials = Materials::new();
    let mut day = day_simulation(&materials, vec![]);
    let mut ops = simulation(&materials, StorageLimits::default(), vec![]);
    let day_report = day.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(2000));
    let ops_report = ops.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(2000));
    assert!(day_report.is_complete(), "{:?}", day_report.halt);
    assert!(ops_report.is_complete(), "{:?}", ops_report.halt);
    assert_eq!(day_report.events_attempted, 0);
    assert_eq!(day_report.boundaries.len(), 3);
    assert!(day_report.boundaries.iter().all(|boundary| boundary.receipt.clocks().is_empty()),
        "physical edges are not mislabeled as the later Day-clock boundary");
    let ends: Vec<_> = day_report.boundaries.iter()
        .map(|boundary| boundary.interval.as_ref().unwrap().receipt.end()).collect();
    assert_eq!(ends, [SimTimeNs(HOUR_NS), SimTimeNs(2 * HOUR_NS), SimTimeNs(3 * HOUR_NS)]);
    for (day, ops) in day_report.boundaries.iter().zip(&ops_report.boundaries) {
        let (day, ops) = (day.interval.as_ref().unwrap(), ops.interval.as_ref().unwrap());
        assert_eq!(gas(day), gas(ops));
        assert_eq!(day.flowsheet.receipt.energy.residual_j, 0);
        assert_eq!(day.receipt.digest(), ops.receipt.digest());
    }
    assert!(gas(day_report.boundaries[0].interval.as_ref().unwrap()).inventory.rows().is_empty());
    assert!(!gas(day_report.boundaries[1].interval.as_ref().unwrap()).inventory.rows().is_empty());
    assert_eq!(day.state().digest(), ops.state().digest());
    assert_eq!(day.state().head(), ops.state().head());
    assert_eq!(day.state().process_sequence().totals(), ops.state().process_sequence().totals());
}

#[test]
fn events_and_requested_stops_refine_a_physical_cycle_without_releasing_it_early() {
    let materials = Materials::new();
    let mut run = day_simulation(&materials, vec![event(
        3 * HOUR_NS / 2, PriorityClass::Collect, "inside-physical-cycle",
        Action::Observe { label: "inside".into() },
    )]);
    let first = run.advance_until(SimTimeNs(7 * HOUR_NS / 4), generous_budget(), &mut Meter(2000));
    assert!(first.is_complete(), "{:?}", first.halt);
    let ends: Vec<_> = first.boundaries.iter()
        .map(|boundary| boundary.interval.as_ref().unwrap().receipt.end()).collect();
    assert_eq!(ends, [SimTimeNs(HOUR_NS), SimTimeNs(3 * HOUR_NS / 2), SimTimeNs(7 * HOUR_NS / 4)]);
    for boundary in &first.boundaries {
        assert!(gas(boundary.interval.as_ref().unwrap()).inventory.rows().is_empty());
    }
    assert_eq!(run.driver().observations.len(), 1);
    let last = run.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(2000));
    assert!(last.is_complete(), "{:?}", last.halt);
    assert_eq!(last.boundaries.len(), 1);
    assert!(!gas(last.boundaries[0].interval.as_ref().unwrap()).inventory.rows().is_empty());
}

#[test]
fn failed_event_at_a_discovered_edge_preserves_the_sealed_batch_and_queue() {
    let materials = Materials::new();
    let mut run = day_simulation(&materials, vec![event(
        2 * HOUR_NS, PriorityClass::Collect, "reject-after-batch-discharge", Action::Reject,
    )]);
    assert!(run.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(2000)).is_complete());
    let before = (run.digest(), run.head(), run.state().digest(), run.state().head(), run.driver().digest());
    let mut meter = Meter(2000);
    let failed = run.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut meter);
    assert!(matches!(failed.halt, Some(AdvanceError::Driver {
        source: DriverError::ScriptedRefusal, event: Some(_), ..
    })));
    assert!(failed.boundaries.is_empty());
    assert_eq!(run.now(), SimTimeNs(HOUR_NS));
    assert_eq!((run.digest(), run.head(), run.state().digest(), run.state().head(), run.driver().digest()), before);
    assert_eq!(run.queue().next_time(), Some(SimTimeNs(2 * HOUR_NS)));
    assert!(meter.0 < 2000, "attempted discovery and settlement remain charged");
}

#[test]
fn physical_refinement_uses_the_same_boundary_and_work_entitlements() {
    let materials = Materials::new();
    let mut run = day_simulation(&materials, vec![]);
    let limited = run.advance_until(SimTimeNs(3 * HOUR_NS), AdvanceBudget {
        max_boundaries: 1, max_events: 0,
    }, &mut Meter(2000));
    assert!(matches!(limited.halt, Some(AdvanceError::BudgetExhausted {
        at: SimTimeNs(HOUR_NS), kind: BudgetKind::Boundaries,
    })));
    assert_eq!(limited.boundaries.len(), 1);
    let before = (run.digest(), run.head(), run.state().digest());
    let mut work = Meter(1);
    let stopped = run.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut work);
    assert!(matches!(stopped.halt, Some(AdvanceError::Driver {
        source: DriverError::Process(SettlementError::Flowsheet(RunError::Stopped(Stop::Budget))), ..
    })));
    assert!(stopped.boundaries.is_empty());
    assert_eq!(work.0, 0);
    assert_eq!((run.digest(), run.head(), run.state().digest()), before);
    let retry = run.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(2000));
    assert!(retry.is_complete(), "{:?}", retry.halt);
    assert_eq!(retry.boundaries.len(), 2);
    assert_eq!(run.state().settled_intervals(), 3);
}

#[derive(Clone)]
struct InvalidEdge<'a> {
    inner: Driver<'a>,
    edge: SimTimeNs,
}

impl<'a> OperationalDriver<'a> for InvalidEdge<'a> {
    type Event = Action;
    type Error = DriverError;
    fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(self.inner.digest().as_bytes());
        bytes.field(&self.edge.0.to_le_bytes());
        Digest32::of("test.invalid-physical-boundary", &bytes.into_bytes())
    }
    fn next_interval_boundary(
        &self, _: &OperationalState<'a>, _: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> { Ok(Some(self.edge)) }
    fn settle_interval(
        &mut self, state: &mut OperationalState<'a>, end: SimTimeNs, meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> { self.inner.settle_interval(state, end, meter) }
    fn handle_event(
        &mut self, state: &mut OperationalState<'a>, event: &ScheduledEvent<Action>, meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Action>, Self::Error> { self.inner.handle_event(state, event, meter) }
}

#[test]
fn nonfuture_driver_edges_refuse_without_progress_or_an_infinite_loop() {
    let materials = Materials::new();
    for edge in [SimTimeNs(0), SimTimeNs(-1)] {
        let initial = simulation(&materials, StorageLimits::default(), vec![]);
        let mut run = OperationalSimulation::new(
            initial.state().clone(), InvalidEdge { inner: initial.driver().clone(), edge },
            PriorityOrder::canonical(Vec::new()).unwrap(), day_clocks(), vec![],
        ).unwrap();
        let before = (run.digest(), run.head(), run.state().digest());
        let failed = run.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(2000));
        assert!(matches!(failed.halt, Some(AdvanceError::InvalidPhysicalBoundary {
            now: SimTimeNs(0), boundary,
        }) if boundary == edge));
        assert_eq!(failed.boundaries_attempted, 1);
        assert!(failed.boundaries.is_empty());
        assert_eq!((run.digest(), run.head(), run.state().digest()), before);
    }
}
