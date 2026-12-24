//! Finite FIFO logistics inside real native production boundaries.
#[allow(dead_code)]
#[path = "../examples/linefill_dispatch.rs"]
mod fixture;

use fixture::{Driver, DriverError, Event, HOUR_NS, Materials, Meter, Scenario,
    all, batch_contents, carrier, delivery, event, events, generous_budget,
    interface_lot, lot_a, lot_b, origin, settle_arrival, simulation,
    simulation_with_events, tank};
use forl_clock::{Digest32, PriorityClass, SimTimeNs};
use forl_flowsheet::network::{Encoder, Stop, StreamInventory};
use forl_flowsheet::settlement::ApportionmentReceipt;
use forl_tankage::{CoverageVerdict, DrawFraction, TankAvailability, TankError};
use forl_tankage::linefill::{LinefillError, LinefillMovementError};
use forl_world::linefill::{LinefillArrivalError, LinefillArrivalOperation};
use forl_world::scheduling::{AdvanceBudget, AdvanceError, BudgetKind,
    OperationalDriver, OperationalEffect, OperationalSimulation};
use forl_world::{BoundaryError, PeriodEnergyScope};

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    at: SimTimeNs,
    world: Digest32,
    history: Digest32,
    driver: Digest32,
    queue: Digest32,
    clocks: Digest32,
    physical: Digest32,
    physical_history: Digest32,
    accounting: Option<Digest32>,
    carrier: Digest32,
    carrier_history: Digest32,
    line_position: Digest32,
    delivered: Vec<fixture::DeliveryWitness>,
    snapshots: Vec<fixture::Snapshot>,
}

fn checkpoint<'world>(world: &OperationalSimulation<'world, Driver<'world>>) -> Checkpoint {
    Checkpoint {
        at: world.now(), world: world.digest(), history: world.head(),
        driver: world.driver().digest(), queue: world.queue().digest(), clocks: world.clocks().digest(),
        physical: world.state().digest(), physical_history: world.state().head(),
        accounting: world.state().physical_accounting_digest(),
        carrier: world.driver().line().digest(), carrier_history: world.driver().line().head(),
        line_position: world.driver().line().position_digest(),
        delivered: world.driver().delivered().to_vec(), snapshots: world.driver().snapshots().to_vec(),
    }
}

fn advance_one<'world>(world: &mut OperationalSimulation<'world, Driver<'world>>) {
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
}

#[test]
fn actual_fifo_and_transmix_extend_native_operation_and_match_the_plant_import_ledger() {
    let materials = Materials::new();
    let supplied = StreamInventory::mix(&materials.layout, &[
        batch_contents(&materials, false).inventory().clone(),
        batch_contents(&materials, true).inventory().clone(),
    ]).unwrap();
    let mut world = simulation(&materials, Scenario::Flow);
    assert_eq!(world.driver().line().lots().iter().map(|lot| lot.id().clone()).collect::<Vec<_>>(),
        [lot_a(), interface_lot(), lot_b()]);
    let report = world.advance_until(SimTimeNs(6 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(world.state().settled_intervals(), 6);
    assert_eq!(world.driver().line().mass_fg(), 0);
    assert!(world.driver().line().lots().is_empty());
    assert_eq!(world.state().farm().tank(&tank(1)).unwrap().mass_fg(), 0);
    let delivered = world.driver().delivered();
    assert_eq!(delivered.iter().map(|record| record.parcel.lot.clone()).collect::<Vec<_>>(),
        [lot_a(), interface_lot(), lot_b()]);
    assert_eq!(delivered.iter().map(|record| record.parcel.transmix).collect::<Vec<_>>(),
        [false, true, false]);
    let mixed = StreamInventory::mix(&materials.layout, &delivered.iter()
        .map(|record| record.parcel.contents.inventory().clone()).collect::<Vec<_>>()).unwrap();
    assert_eq!(mixed, supplied, "every element, ash and named trace account is actual delivered stock");
    let interface_origins = delivered[1].parcel.contents.origins().unwrap();
    assert_eq!(interface_origins.entries().len(), 2);
    assert!(interface_origins.bound_fg(origin("cargo-a")) > 0);
    assert!(interface_origins.bound_fg(origin("cargo-b")) > 0);
    interface_origins.check_mass(delivered[1].parcel.contents.inventory(),
        &materials.layout, &materials.weights).unwrap();
    for record in delivered {
        assert!(!record.material_proofs.is_empty());
        assert!(!record.origin_proofs.is_empty());
        assert_eq!(record.source_receipt.moved_contents_digest(), record.parcel.contents.digest());
        assert_ne!(record.arrival_receipt.before_line(), record.arrival_receipt.after_line());
    }
    let logistics: Vec<_> = report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .filter_map(|event| match &event.effect {
            OperationalEffect::Logistics(result) => Some(result), _ => None,
        }).collect();
    assert_eq!(logistics.len(), 3);
    for (native, source) in logistics.iter().zip(delivered) {
        assert_eq!(native.receipt.digest(), source.arrival_receipt.native_boundary());
        assert_eq!(native.boundary.feed_mass_fg, source.source_receipt.moved_mass_fg() as i128);
        assert_eq!(native.receipts.len(), 1);
        assert_eq!(native.receipts[0].tank, tank(1));
    }
    let close = report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .find_map(|event| match &event.effect {
            OperationalEffect::PeriodClose(receipt) => Some(receipt), _ => None,
        }).expect("the plant closes the six-hour physical period");
    assert_eq!(close.material().imports, supplied.elements(&materials.layout).unwrap());
    assert_eq!(close.logistics_transactions(), 3);
    assert_eq!(close.energy_scope(), PeriodEnergyScope::ProcessOnly);
    assert_eq!(close.process_energy().residual_j, 0);

    let mut without_cargo = simulation_with_events(&materials, Vec::new());
    let limited = without_cargo.advance_until(SimTimeNs(5 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert_eq!(limited.reached, SimTimeNs(4 * HOUR_NS));
    assert!(matches!(limited.halt, Some(AdvanceError::Driver { event: None, .. })));
}

#[test]
fn partial_front_remains_first_and_same_time_multiple_parcels_fill_once() {
    let materials = Materials::new();
    let schedule = vec![
        event(SimTimeNs(HOUR_NS), PriorityClass::Commit, "first-half", Event::Arrive(vec![
            delivery("a-half", lot_a(), DrawFraction::new(1, 1).unwrap()),
        ])),
        event(SimTimeNs(2 * HOUR_NS), PriorityClass::Commit, "remaining-lots", Event::Arrive(vec![
            delivery("a-rest", lot_a(), all()),
            delivery("interface-all", interface_lot(), all()),
            delivery("b-all", lot_b(), all()),
        ])),
    ];
    let mut world = simulation_with_events(&materials, schedule);
    assert!(world.state().farm().tank(&tank(1)).unwrap().coverage().is_some());
    advance_one(&mut world);
    assert_eq!(world.driver().line().front().unwrap().id(), &lot_a());
    assert_eq!(world.driver().line().lots().len(), 3);
    assert_eq!(world.state().farm().tank(&tank(1)).unwrap().generation(), 1);
    let stale = world.state().farm().tank(&tank(1)).unwrap().coverage().unwrap();
    assert_eq!(stale.generation(), 0);
    assert_eq!(world.state().farm().check_coverage(&tank(1), stale.spec_digest(), 1).unwrap(),
        CoverageVerdict::StaleGeneration { released: 0, current: 1 });
    let report = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let OperationalEffect::Logistics(result) = &report.boundaries[0].events[0].effect else {
        panic!("expected real native logistics");
    };
    assert_eq!(result.receipts.len(), 1);
    assert_eq!(result.receipts[0].inputs.len(), 3);
    assert_eq!(world.state().farm().tank(&tank(1)).unwrap().generation(), 2,
        "all arrivals into the same tank share one native n-ary quality change");
    assert_eq!(world.driver().delivered().len(), 4);
    assert!(world.driver().line().lots().is_empty());
}

#[test]
fn future_eligibility_and_wrong_front_refuse_before_any_native_receipt() {
    let materials = Materials::new();
    for (at, front, expected) in [
        (SimTimeNs(0), lot_a(), LinefillError::NotEligible),
        (SimTimeNs(HOUR_NS), lot_b(), LinefillError::WrongFront),
    ] {
        let mut world = simulation_with_events(&materials, vec![event(at, PriorityClass::Commit,
            "invalid-front", Event::Arrive(vec![delivery("invalid-front", front, all())]))]);
        let before = checkpoint(&world);
        let report = world.advance_until(at, generous_budget(), &mut Meter(1000));
        match report.halt {
            Some(AdvanceError::Driver { source: DriverError::Arrival(
                LinefillArrivalError::CarrierMovement {
                    source: LinefillMovementError::Linefill(error), ..
                }), .. }) => assert_eq!(error, expected),
            other => panic!("unexpected eligibility/front result: {other:?}"),
        }
        assert_eq!(checkpoint(&world), before);
    }
}

#[test]
fn source_exhaustion_cannot_recreate_another_cargo() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::EmptySource);
    let accepted = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(accepted.is_complete(), "{:?}", accepted.halt);
    let before = checkpoint(&world);
    let refusal = world.advance_until(SimTimeNs(4 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(matches!(refusal.halt, Some(AdvanceError::Driver {
        source: DriverError::Arrival(LinefillArrivalError::CarrierMovement {
            source: LinefillMovementError::Linefill(LinefillError::EmptyPosition), ..
        }), ..
    })));
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().delivered().len(), 3);
}

#[test]
fn a_native_receiving_refusal_restores_outage_interval_source_and_all_histories() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::BlockedReceiver);
    let before = checkpoint(&world);
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(matches!(report.halt, Some(AdvanceError::Driver {
        source: DriverError::Arrival(LinefillArrivalError::Plant(BoundaryError::Tank {
            source: TankError::OutOfService(_), ..
        })), ..
    })));
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.state().farm().tank(&tank(1)).unwrap().availability(), TankAvailability::InService);
}

#[test]
fn a_later_event_failure_restores_the_already_staged_interface_delivery() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::LaterFailure);
    advance_one(&mut world);
    let before = checkpoint(&world);
    let report = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(matches!(report.halt, Some(AdvanceError::Driver {
        source: DriverError::ScriptedFailure, event: Some(key), ..
    }) if key.class == PriorityClass::Release));
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().line().front().unwrap().id(), &interface_lot());
    assert_eq!(world.driver().delivered().len(), 1);
}

#[test]
fn event_and_work_limits_do_not_publish_a_tentative_carrier_delivery() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::Flow);
    let before = checkpoint(&world);
    let limited = world.advance_until(SimTimeNs(HOUR_NS), AdvanceBudget {
        max_boundaries: 16, max_events: 1,
    }, &mut Meter(1000));
    assert!(matches!(limited.halt, Some(AdvanceError::BudgetExhausted { kind: BudgetKind::Events, .. })));
    assert_eq!(checkpoint(&world), before);

    // Determine this real fixture's work charge, then stop exactly at the final
    // witness after the preceding native delivery has already been staged.
    let mut complete = simulation(&materials, Scenario::Flow);
    let mut full_meter = Meter(1000);
    let accepted = complete.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut full_meter);
    assert!(accepted.is_complete(), "{:?}", accepted.halt);
    let mut stopped_meter = Meter(1000 - full_meter.0 - 1);
    let stopped = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut stopped_meter);
    assert!(matches!(stopped.halt, Some(AdvanceError::Driver {
        source: DriverError::Budget(Stop::Budget), event: Some(key), ..
    }) if key.class == PriorityClass::Collect));
    assert_eq!(stopped_meter.0, 0, "failed work is not refunded");
    assert_eq!(checkpoint(&world), before);
}

#[test]
fn direct_adapter_retries_and_late_multi_parcel_failure_leave_both_inputs_unchanged() {
    let materials = Materials::new();
    let mut background = simulation_with_events(&materials, Vec::new());
    let report = background.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let mut state = background.state().clone();
    let mut line = carrier(&materials);
    let before = (state.digest(), state.head(), state.physical_accounting_digest(), line.digest(), line.head());
    let mut operation = LinefillArrivalOperation {
        at: state.now(), expected_world_head: state.head(), expected_line_head: line.head(),
        deliveries: vec![delivery("atomic-a", lot_a(), all()), delivery("skipped-interface", lot_b(), all())],
    };
    let mut wrong_receiver = operation.clone();
    wrong_receiver.deliveries.truncate(1);
    wrong_receiver.deliveries[0].tank = tank(3);
    let refused = settle_arrival(&mut state, &mut line, &materials, wrong_receiver);
    assert!(matches!(refused, Err(DriverError::Arrival(LinefillArrivalError::Plant(BoundaryError::Tank {
        source: TankError::ForbiddenSegregation { .. }, ..
    })))));
    assert_eq!((state.digest(), state.head(), state.physical_accounting_digest(), line.digest(), line.head()), before,
        "the adapter itself rolls back a depleted parcel after native receiving refuses");
    let failed = settle_arrival(&mut state, &mut line, &materials, operation.clone());
    assert!(matches!(failed, Err(DriverError::Arrival(LinefillArrivalError::CarrierMovement {
        source: LinefillMovementError::Linefill(LinefillError::WrongFront), ..
    }))));
    assert_eq!((state.digest(), state.head(), state.physical_accounting_digest(), line.digest(), line.head()), before);

    operation.deliveries = vec![delivery("atomic-a", lot_a(), all())];
    let result = settle_arrival(&mut state, &mut line, &materials, operation.clone()).unwrap();
    assert_eq!(result.deliveries.len(), 1);
    let accepted = (state.digest(), state.head(), state.physical_accounting_digest(), line.digest(), line.head());
    let stale = settle_arrival(&mut state, &mut line, &materials, operation.clone());
    assert!(matches!(stale, Err(DriverError::Arrival(LinefillArrivalError::StaleWorldHead { .. }))));
    assert_eq!((state.digest(), state.head(), state.physical_accounting_digest(), line.digest(), line.head()), accepted);
    operation.expected_world_head = state.head();
    operation.expected_line_head = line.head();
    let replay = settle_arrival(&mut state, &mut line, &materials, operation);
    assert!(matches!(replay, Err(DriverError::Arrival(LinefillArrivalError::ReplayedDelivery(_)))));
    assert_eq!((state.digest(), state.head(), state.physical_accounting_digest(), line.digest(), line.head()), accepted);
}

/// The arrival's digest over its record, written here a second time from what the caller gets. Nothing in it may be left out or stand twice.
#[test]
fn the_arrival_digest_is_that_of_the_written_record() {
    let materials = Materials::new();
    let mut background = simulation_with_events(&materials, Vec::new());
    assert!(background.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(1000)).is_complete());
    let mut state = background.state().clone();
    let mut line = carrier(&materials);
    let operation = LinefillArrivalOperation {
        at: state.now(), expected_world_head: state.head(), expected_line_head: line.head(),
        deliveries: vec![delivery("a", lot_a(), all()), delivery("interface", interface_lot(), all())],
    };
    let result = settle_arrival(&mut state, &mut line, &materials, operation).unwrap();
    assert_eq!(result.deliveries.len(), 2);
    let receipt = &result.receipt;
    let mut record = Encoder::new();
    record.field(&receipt.at().0.to_le_bytes());
    for digest in [receipt.before_line(), receipt.after_line(), receipt.previous_line(), receipt.line_head(), receipt.native_boundary(),
        receipt.carrier_boundary(), receipt.operation()] {
        record.field(digest.as_bytes());
    }
    record.field(&2u64.to_le_bytes());
    for delivered in &result.deliveries {
        let (discharge, parcel) = (&delivered.discharge, delivered.discharge.parcel.as_ref().unwrap());
        let (material, origins) = (&discharge.material_receipts, &discharge.origin_receipts);
        assert!(!material.is_empty() && !origins.is_empty() && material != origins);
        record.field(delivered.id.as_str().as_bytes());
        record.field(delivered.tank.as_str().as_bytes());
        record.field(discharge.receipt.digest().as_bytes());
        record.field(parcel.lot.as_str().as_bytes());
        record.field(parcel.grade.as_str().as_bytes());
        record.field(parcel.segregation.as_str().as_bytes());
        record.field(&[u8::from(parcel.transmix)]);
        record.field(parcel.contents.digest().as_bytes());
        record.field(ApportionmentReceipt::digest_all(material).as_bytes());
        record.field(ApportionmentReceipt::digest_all(origins).as_bytes());
    }
    assert_eq!(receipt.digest(), Digest32::of("forl.world.linefill-arrival-receipt.provisional.v2", &record.into_bytes()));
}

#[test]
fn input_event_permutation_keeps_source_and_native_receipts_identical() {
    let materials = Materials::new();
    let mut forward = simulation(&materials, Scenario::Flow);
    let mut reversed = events(Scenario::Flow);
    reversed.reverse();
    let mut reverse = simulation_with_events(&materials, reversed);
    let first = forward.advance_until(SimTimeNs(6 * HOUR_NS), generous_budget(), &mut Meter(1000));
    let second = reverse.advance_until(SimTimeNs(6 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(first.is_complete(), "{:?}", first.halt);
    assert!(second.is_complete(), "{:?}", second.halt);
    assert_eq!(checkpoint(&forward), checkpoint(&reverse));
    assert_eq!(first.boundaries.iter().map(|boundary| boundary.receipt.digest()).collect::<Vec<_>>(),
        second.boundaries.iter().map(|boundary| boundary.receipt.digest()).collect::<Vec<_>>());
}
