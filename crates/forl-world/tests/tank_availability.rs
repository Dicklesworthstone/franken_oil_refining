//! Tank outages compose with native process, logistics and physical closes.
#[allow(dead_code)]
#[path = "../examples/plant_dispatch.rs"]
mod fixture;

use fixture::{Controls, HOUR_NS, Materials, StorageLimits, feed_spec, load, settle, stock_inventory, tank, with_plant};
use forl_flowsheet::network::{Digest32, SimTimeNs};
use forl_flowsheet::FlowsheetSequence;
use forl_tankage::{
    DrawFraction, MovementError, ReferenceKind, SegClassId, Tank, TankAvailability,
    TankAvailabilityTransitionError, TankContents, TankError, TankId,
};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryError, BoundaryOperation,
    OperatingTankAvailabilityError, OperatingTankAvailabilityTransition, OperationalState,
    PeriodAccountingError, PeriodContext, PhysicalCloseOperation, SettlementError, TankArrival,
};
use std::collections::BTreeMap;

fn decision(value: &str) -> Digest32 { Digest32::of("world-tank-availability-test", value.as_bytes()) }
fn name(value: &str) -> ReferenceKind { ReferenceKind::parse(value).unwrap() }
fn request(state: &OperationalState<'_>, number: u8, availability: TankAvailability) -> OperatingTankAvailabilityTransition {
    OperatingTankAvailabilityTransition {
        tank: tank(number), at: state.now(), expected_head: state.head(), availability,
        decision: decision("admitted-decision"),
    }
}
fn set(state: &mut OperationalState<'_>, number: u8, availability: TankAvailability) {
    let operation = request(state, number, availability);
    state.transition_tank_availability(operation).unwrap();
}
fn one_hour(state: &mut OperationalState<'_>, m: &Materials, start: i64, retained: u64) {
    settle(state, m, SimTimeNs(start * HOUR_NS), SimTimeNs((start + 1) * HOUR_NS),
        DrawFraction::new(1, retained).unwrap(), Controls::default()).unwrap();
}
type Checkpoint = (Digest32, Digest32, BTreeMap<TankId, Tank>, FlowsheetSequence, Option<Digest32>);
fn checkpoint(state: &OperationalState<'_>) -> Checkpoint {
    (state.digest(), state.head(), state.farm().tanks().clone(), state.process_sequence().clone(),
        state.physical_accounting_digest())
}

#[test]
fn unavailable_charge_or_rundown_rolls_back_interval_and_recovers_without_resetting_history() {
    let m = Materials::new();
    let mut uninterrupted = load(&m, StorageLimits::default());
    one_hour(&mut uninterrupted, &m, 0, 3);
    one_hour(&mut uninterrupted, &m, 1, 2);
    for unavailable in [1, 3] {
        let mut state = load(&m, StorageLimits::default());
        let context = PeriodContext { layout: &m.layout, weights: &m.weights };
        let initial_head = state.head();
        state.begin_physical_accounting(context, initial_head).unwrap();
        one_hour(&mut state, &m, 0, 3);
        let before = checkpoint(&state);
        let operation = request(&state, unavailable, TankAvailability::OutOfService);
        let receipt = state.transition_tank_availability(operation.clone()).unwrap();
        assert_eq!(receipt.previous(), before.1);
        assert_eq!(receipt.before_state(), before.0);
        assert_eq!(receipt.after_state(), state.digest());
        assert_eq!(receipt.digest(), state.head());
        assert_eq!(receipt.at(), SimTimeNs(HOUR_NS));
        assert_eq!(receipt.tank().tank(), &tank(unavailable));
        assert_eq!(state.process_sequence(), &before.3);
        let before_tank = &before.2[&tank(unavailable)];
        let after_tank = state.farm().tank(&tank(unavailable)).unwrap();
        assert_eq!(after_tank.contents(), before_tank.contents());
        assert_eq!(after_tank.generation(), before_tank.generation());
        assert_eq!(after_tank.quality_history_digest(), before_tank.quality_history_digest());
        assert_eq!(after_tank.coverage(), before_tank.coverage());

        let tripped = checkpoint(&state);
        let error = settle(&mut state, &m, SimTimeNs(HOUR_NS), SimTimeNs(2 * HOUR_NS),
            DrawFraction::new(1, 2).unwrap(), Controls::default()).unwrap_err();
        if unavailable == 1 {
            assert!(matches!(error, SettlementError::Movement {
                source: MovementError::Tank(TankError::OutOfService(id)), ..
            } if id == tank(1)));
        } else {
            // This refusal happens after valid feed draws and process execution.
            assert!(matches!(error, SettlementError::Tank {
                tank: id, source: TankError::OutOfService(_),
            } if id == tank(3)));
        }
        assert_eq!(checkpoint(&state), tripped);
        assert_eq!(state.now(), SimTimeNs(HOUR_NS));
        set(&mut state, unavailable, TankAvailability::InService);
        let recovered = checkpoint(&state);
        assert!(matches!(state.transition_tank_availability(operation), Err(OperatingTankAvailabilityError::HeadMismatch { .. })));
        assert_eq!(checkpoint(&state), recovered);
        one_hour(&mut state, &m, 1, 2);
        assert_eq!(stock_inventory(&state), stock_inventory(&uninterrupted));
        assert_eq!(state.process(), uninterrupted.process());
        assert_eq!(state.process_sequence().totals(), uninterrupted.process_sequence().totals());
        assert_eq!(state.settled_intervals(), 2);
        let close = PhysicalCloseOperation { at: state.now(), expected_head: state.head(), period_id: name("recovered-period") };
        let period = state.close_physical_period(context, close).unwrap();
        assert_eq!(period.settled_intervals(), 2);
        assert_eq!(period.logistics_transactions(), 0);
        assert_eq!(period.process_energy().residual_j, 0);
        assert_eq!(period.material().imports, forl_flowsheet::network::ElementInventory::default());
    }
}

#[test]
fn unavailable_cargo_destination_rolls_back_prior_covered_lift_and_recovery_reuses_no_stock() {
    let m = Materials::new();
    let graph = with_plant(&m, Controls::default(), |graph, _| Ok(graph.clone())).unwrap();
    let context = || BoundaryContext { graph: &graph, layout: &m.layout, weights: &m.weights };
    let mut state = load(&m, StorageLimits::default());
    one_hour(&mut state, &m, 0, 3);
    let original_source = state.farm().tank(&tank(1)).unwrap().clone();
    set(&mut state, 2, TankAvailability::OutOfService);
    let mut operation = BoundaryOperation {
        at: state.now(), expected_head: state.head(),
        draws: vec![BoundaryDraw {
            id: name("covered-lift"), source: tank(1), fraction: DrawFraction::new(1, 1).unwrap(),
            required_spec: Some(feed_spec()), destination: BoundaryDestination::Export,
        }],
        receipts: vec![TankArrival {
            id: name("gas-cargo"), tank: tank(2), segregation: SegClassId::parse("hydrogen").unwrap(),
            contents: TankContents::plain(m.gas(1_000_000)),
        }],
    };
    let tripped = checkpoint(&state);
    assert!(matches!(state.settle_boundary(context(), operation.clone()),
        Err(BoundaryError::Tank { source: TankError::OutOfService(id), .. }) if id == tank(2)));
    assert_eq!(checkpoint(&state), tripped);
    assert_eq!(state.farm().tank(&tank(1)).unwrap(), &original_source);
    set(&mut state, 2, TankAvailability::InService);
    operation.expected_head = state.head();
    let result = state.settle_boundary(context(), operation).unwrap();
    let lifted_fg = result.draws[0].withdrawal.receipt.moved_mass_fg();
    assert!(lifted_fg > 0);
    let remaining = state.farm().tank(&tank(1)).unwrap();
    assert_eq!(remaining.mass_fg() + lifted_fg, original_source.mass_fg());
    assert_eq!(remaining.coverage().unwrap().remaining_fg() + lifted_fg,
        original_source.coverage().unwrap().remaining_fg());

    set(&mut state, 1, TankAvailability::OutOfService);
    let before_lift = checkpoint(&state);
    let blocked_lift = BoundaryOperation {
        at: state.now(), expected_head: state.head(), receipts: vec![],
        draws: vec![BoundaryDraw {
            id: name("blocked-covered-lift"), source: tank(1), fraction: DrawFraction::new(1, 1).unwrap(),
            required_spec: Some(feed_spec()), destination: BoundaryDestination::Export,
        }],
    };
    assert!(matches!(state.settle_boundary(context(), blocked_lift),
        Err(BoundaryError::Movement { source: MovementError::Tank(TankError::OutOfService(id)), .. }) if id == tank(1)));
    assert_eq!(checkpoint(&state), before_lift);
}

#[test]
fn native_outage_requires_current_time_and_head_and_only_accepted_decision_blocks_late_close() {
    let m = Materials::new();
    let context = PeriodContext { layout: &m.layout, weights: &m.weights };
    let mut state = load(&m, StorageLimits::default());
    let head = state.head();
    state.begin_physical_accounting(context, head).unwrap();
    one_hour(&mut state, &m, 0, 3);
    let before = checkpoint(&state);
    let mut late = request(&state, 3, TankAvailability::OutOfService);
    late.at = SimTimeNs(HOUR_NS - 1);
    let mut future = late.clone();
    future.at = SimTimeNs(HOUR_NS + 1);
    let mut stale = request(&state, 3, TankAvailability::OutOfService);
    stale.expected_head = decision("stale");
    for operation in [late, future, stale] {
        assert!(state.transition_tank_availability(operation).is_err());
        assert_eq!(checkpoint(&state), before);
    }
    let no_change = request(&state, 3, TankAvailability::InService);
    assert!(matches!(state.transition_tank_availability(no_change),
        Err(OperatingTankAvailabilityError::Tank(TankAvailabilityTransitionError::AlreadyInState { .. }))));
    assert_eq!(checkpoint(&state), before);
    let unknown = request(&state, 9, TankAvailability::OutOfService);
    assert!(matches!(state.transition_tank_availability(unknown),
        Err(OperatingTankAvailabilityError::Tank(TankAvailabilityTransitionError::Tank(TankError::UnknownTank(_))))));
    assert_eq!(checkpoint(&state), before);
    let close = PhysicalCloseOperation { at: state.now(), expected_head: state.head(), period_id: name("first-hour") };
    let mut honest_close = state.clone();
    honest_close.close_physical_period(context, close).unwrap();

    let outage = request(&state, 3, TankAvailability::OutOfService);
    let mut replay = state.clone();
    let receipt = state.transition_tank_availability(outage.clone()).unwrap();
    assert_eq!(replay.transition_tank_availability(outage).unwrap(), receipt);
    assert_eq!(checkpoint(&replay), checkpoint(&state));
    let tripped = checkpoint(&state);
    let late_close = PhysicalCloseOperation { at: state.now(), expected_head: state.head(), period_id: name("first-hour") };
    assert_eq!(state.close_physical_period(context, late_close).unwrap_err(),
        PeriodAccountingError::LateClose { at: SimTimeNs(HOUR_NS) });
    assert_eq!(checkpoint(&state), tripped);
}
