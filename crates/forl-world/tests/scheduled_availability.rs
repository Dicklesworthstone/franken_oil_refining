//! Tank outages share the scheduler's atomic physical boundary and close order.
#[allow(dead_code)]
#[path = "../examples/scheduled_dispatch.rs"]
mod fixture;

use fixture::{
    Action, Driver, DriverError, FG_PER_GRAM, HOUR_NS, Materials, Meter, StorageLimits,
    event, generous_budget, scheduled_controls, simulation_with_accounting, tank,
};
use forl_clock::{PriorityClass, PriorityOrder, ScheduledEvent, SimTimeNs};
use forl_flowsheet::FlowsheetSequence;
use forl_flowsheet::network::{Digest32, WorkMeter};
use forl_tankage::{MovementError, ReferenceKind, Tank, TankAvailability, TankError, TankId};
use forl_world::scheduling::{
    AdvanceError, EventOutcome, OperationalDriver, OperationalEffect, OperationalSimulation,
};
use forl_world::{BoundaryError, OperationalState, SettlementError, SettlementResult};
use std::collections::BTreeMap;

fn close(at: i64, name: &str) -> ScheduledEvent<Action> {
    event(at, PriorityClass::Close, name, Action::ClosePeriod {
        period_id: ReferenceKind::parse(name).unwrap(),
    })
}

fn availability(at: i64, number: u8, active: bool) -> ScheduledEvent<Action> {
    event(
        at,
        if active { PriorityClass::Commit } else { PriorityClass::Exogenous },
        if active { "explicit-tank-recovery" } else { "explicit-tank-outage" },
        Action::TankAvailability {
            tank: tank(number),
            availability: if active { TankAvailability::InService } else { TankAvailability::OutOfService },
        },
    )
}

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    simulation: Digest32,
    history: Digest32,
    queue: Digest32,
    clocks: Digest32,
    driver: Digest32,
    physical: Digest32,
    physical_history: Digest32,
    accounting: Option<Digest32>,
    process: FlowsheetSequence,
    tanks: BTreeMap<TankId, Tank>,
}

fn checkpoint<'a, D: OperationalDriver<'a>>(world: &OperationalSimulation<'a, D>) -> Checkpoint {
    Checkpoint {
        simulation: world.digest(), history: world.head(), queue: world.queue().digest(),
        clocks: world.clocks().digest(), driver: world.driver().digest(),
        physical: world.state().digest(), physical_history: world.state().head(),
        accounting: world.state().physical_accounting_digest(),
        process: world.state().process_sequence().clone(), tanks: world.state().farm().tanks().clone(),
    }
}

#[test]
fn accepted_close_and_receiving_tank_outage_survive_failed_rundown_until_explicit_recovery() {
    let materials = Materials::new();
    let events = vec![close(HOUR_NS, "P1"), availability(HOUR_NS, 3, false), close(2 * HOUR_NS, "P2")];
    let mut world = simulation_with_accounting(
        &materials, StorageLimits::default(), scheduled_controls(), events,
    );
    let mut meter = Meter(1000);
    let report = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut meter);
    assert!(matches!(&report.halt, Some(AdvanceError::Driver {
        event: None,
        source: DriverError::Process(SettlementError::Tank {
            tank: failed_tank, source: TankError::OutOfService(unavailable),
        }), ..
    }) if failed_tank == &tank(3) && unavailable == &tank(3)));
    assert_eq!(report.boundaries.len(), 1);
    assert_eq!(world.now(), SimTimeNs(HOUR_NS));
    assert_eq!(world.state().settled_intervals(), 1);
    let first_events = &report.boundaries[0].events;
    assert_eq!(first_events.len(), 2);
    let OperationalEffect::PeriodClose(first_close) = &first_events[0].effect else {
        panic!("Class-0 physical close must precede the outage");
    };
    let OperationalEffect::TankAvailability(outage) = &first_events[1].effect else {
        panic!("native outage evidence must follow the close");
    };
    assert_eq!(outage.previous(), first_close.digest());
    assert_eq!(world.state().head(), outage.digest());
    assert_eq!(outage.tank().after(), TankAvailability::OutOfService);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::OutOfService);
    // The preceding interval produced the declared synthetic 514 g. The
    // rejected next rundown must not withdraw fresh feed or deposit more oil.
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 514 * FG_PER_GRAM);
    let accepted = checkpoint(&world);
    let budget_before_retry = meter.0;
    let failed_again = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut meter);
    assert!(failed_again.halt.is_some());
    assert!(failed_again.boundaries.is_empty());
    assert_eq!(checkpoint(&world), accepted);
    assert!(meter.0 < budget_before_retry);

    // A later ordering class at the retained instant admits explicit recovery;
    // no failed production attempt changes the accepted clock or close bucket.
    world.enqueue(vec![availability(HOUR_NS, 3, true)]).unwrap();
    let recovered = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut meter);
    assert!(recovered.is_complete(), "{:?}", recovered.halt);
    assert_eq!(recovered.boundaries.len(), 2);
    assert!(recovered.boundaries[0].interval.is_none());
    let OperationalEffect::TankAvailability(restored) = &recovered.boundaries[0].events[0].effect else {
        panic!("native recovery evidence required");
    };
    assert_eq!(restored.previous(), outage.digest());
    assert_eq!(restored.tank().after(), TankAvailability::InService);
    let second_close = recovered.boundaries[1].events.iter().find_map(|event| match &event.effect {
        OperationalEffect::PeriodClose(receipt) => Some(receipt), _ => None,
    }).unwrap();
    assert_eq!((second_close.start(), second_close.end(), second_close.index()),
        (SimTimeNs(HOUR_NS), SimTimeNs(2 * HOUR_NS), 2));
    assert_eq!(second_close.opening_head(), first_close.digest());
    assert_eq!(second_close.settled_intervals(), 1);
    assert_eq!(second_close.logistics_transactions(), 0);
    assert_eq!(second_close.mass().imports_fg, 0);
    assert_eq!(second_close.process_energy().residual_j, 0);
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);

    let mut uninterrupted = simulation_with_accounting(
        &materials, StorageLimits::default(), scheduled_controls(),
        vec![close(HOUR_NS, "P1"), close(2 * HOUR_NS, "P2")],
    );
    let control = uninterrupted.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(control.is_complete(), "{:?}", control.halt);
    let control_closes: Vec<_> = control.boundaries.iter().flat_map(|boundary| &boundary.events)
        .filter_map(|event| match &event.effect {
            OperationalEffect::PeriodClose(receipt) => Some(receipt), _ => None,
        }).collect();
    assert_eq!(control_closes.len(), 2);
    for (actual, expected) in [first_close, second_close].into_iter().zip(control_closes) {
        assert_eq!(actual.material(), expected.material());
        assert_eq!(actual.mass(), expected.mass());
        assert_eq!(actual.process_energy(), expected.process_energy());
    }
    assert_eq!(world.state().process_sequence(), uninterrupted.state().process_sequence());
    for (id, stock) in world.state().farm().tanks() {
        let expected = uninterrupted.state().farm().tank(id).unwrap();
        assert_eq!(stock.inventory(), expected.inventory());
        assert_eq!(stock.generation(), expected.generation());
        assert_eq!(stock.coverage(), expected.coverage());
    }
    assert_ne!(world.state().head(), uninterrupted.state().head());
    assert!(world.queue().is_empty());
}

#[test]
fn same_boundary_outage_followed_by_refused_cargo_or_lift_rolls_back_close_and_interval() {
    let materials = Materials::new();
    for unavailable_tank in [1, 3] {
        let events = vec![
            close(HOUR_NS, "candidate-close"), availability(HOUR_NS, unavailable_tank, false),
            event(HOUR_NS, PriorityClass::Commit, "cargo-and-lift", Action::CargoAndLift {
                lift: true, oil_umol: 2_000_000, hydrogen_umol: 7_500_000,
            }),
        ];
        let mut world = simulation_with_accounting(
            &materials, StorageLimits::default(), scheduled_controls(), events,
        );
        let original = checkpoint(&world);
        let mut meter = Meter(1000);
        let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
        let Some(AdvanceError::Driver { event: Some(_), source: DriverError::Boundary(error), .. }) = &report.halt else {
            panic!("expected native cargo/lift availability refusal: {:?}", report.halt);
        };
        match error {
            BoundaryError::Tank { source: TankError::OutOfService(id), .. }
            | BoundaryError::Movement { source: MovementError::Tank(TankError::OutOfService(id)), .. } => {
                assert_eq!(id, &tank(unavailable_tank));
            }
            other => panic!("expected unavailable endpoint, got {other:?}"),
        }
        assert!(report.boundaries.is_empty());
        assert_eq!(checkpoint(&world), original);
        assert_eq!(world.now(), SimTimeNs(0));
        assert_eq!(world.state().farm().tank(&tank(unavailable_tank)).unwrap().availability(), TankAvailability::InService);
        assert!(meter.0 < 1000);
    }
}

#[derive(Clone)]
struct ConcealingDriver<'a> { inner: Driver<'a> }

impl<'a> OperationalDriver<'a> for ConcealingDriver<'a> {
    type Event = Action;
    type Error = DriverError;
    fn digest(&self) -> Digest32 { self.inner.digest() }
    fn next_interval_boundary(
        &self, state: &OperationalState<'a>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.inner.next_interval_boundary(state, meter)
    }
    fn settle_interval(
        &mut self, state: &mut OperationalState<'a>, end: SimTimeNs, meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        self.inner.settle_interval(state, end, meter)
    }
    fn handle_event(
        &mut self, state: &mut OperationalState<'a>, event: &ScheduledEvent<Action>, meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Action>, Self::Error> {
        let before = (state.digest(), state.head(), state.physical_accounting_digest());
        let mut outcome = self.inner.handle_event(state, event, meter)?;
        if matches!(event.payload(), Action::TankAvailability { .. }) {
            assert_ne!((state.digest(), state.head(), state.physical_accounting_digest()), before);
            assert!(matches!(&outcome.effect, OperationalEffect::TankAvailability(_)));
            outcome.effect = OperationalEffect::Observation(outcome.effect.digest());
        }
        Ok(outcome)
    }
}

#[test]
fn outage_disguised_as_observation_cannot_commit_state_or_reset_period_accounting() {
    let materials = Materials::new();
    let initial = simulation_with_accounting(
        &materials, StorageLimits::default(), scheduled_controls(), vec![],
    );
    let mut world = OperationalSimulation::new(
        initial.state().clone(), ConcealingDriver { inner: initial.driver().clone() },
        PriorityOrder::canonical(vec![]).unwrap(), initial.clocks().clone(),
        vec![close(HOUR_NS, "candidate-close"), availability(HOUR_NS, 3, false)],
    ).unwrap();
    let original = checkpoint(&world);
    let mut meter = Meter(1000);
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
    assert!(matches!(report.halt, Some(AdvanceError::InvalidEventReceipt { .. })));
    assert!(report.boundaries.is_empty());
    assert_eq!(checkpoint(&world), original);
    assert!(meter.0 < 1000);
}
