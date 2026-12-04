//! The same previously sealed gas must reach the native export at the same
//! physical instant even when the scheduler inserts observations or stops.
#[allow(dead_code)]
#[path = "../examples/scheduled_dispatch.rs"]
mod fixture;

use fixture::{Action, Controls, HOUR_NS, Materials, Meter, StorageLimits, event,
    generous_budget, scheduled_controls, simulation, simulation_with_controls};
use forl_clock::{PriorityClass, SimDurationNs, SimTimeNs};
use forl_flowsheet::network::batch_accumulator::BatchCycle;
use forl_flowsheet::network::{ProcessStream, UnitId};
use forl_flowsheet::Port;
use forl_world::SettlementResult;

fn buffer() -> UnitId { UnitId::parse("plant-dispatch/BUFFER-1").unwrap() }
fn exported(interval: &SettlementResult) -> &ProcessStream {
    &interval.exports[&Port::new(buffer(), 0)]
}

#[test]
fn stopping_or_observing_between_edges_cannot_release_a_sealed_gas_batch_early() {
    let materials = Materials::new();
    let mut coarse = simulation(&materials, StorageLimits::default(), vec![]);
    let mut fine = simulation(&materials, StorageLimits::default(), vec![
        event(3 * HOUR_NS / 2, PriorityClass::Collect, "gas-reading",
            Action::Observe { label: "sealed-gas-stock".into() }),
    ]);
    let mut meter = Meter(2000);
    for run in [&mut coarse, &mut fine] {
        let first = run.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
        assert!(first.is_complete(), "{:?}", first.halt);
        assert_eq!(first.boundaries.len(), 1);
        let first = first.boundaries[0].interval.as_ref().unwrap();
        assert!(exported(first).inventory.rows().is_empty());
        assert_eq!(first.flowsheet.receipt.energy.residual_j, 0);
    }
    let sealed = coarse.state().process().holdups[&buffer()][1].clone();
    assert!(!sealed.inventory.rows().is_empty());
    assert_eq!(fine.state().process().holdups[&buffer()][1], sealed);
    let intermediate = fine.advance_until(SimTimeNs(7 * HOUR_NS / 4), generous_budget(), &mut meter);
    assert!(intermediate.is_complete(), "{:?}", intermediate.halt);
    assert_eq!(intermediate.boundaries.len(), 2);
    for boundary in &intermediate.boundaries {
        let interval = boundary.interval.as_ref().unwrap();
        assert!(exported(interval).inventory.rows().is_empty());
        assert_eq!(interval.flowsheet.state.holdups[&buffer()][1], sealed);
        assert_eq!(interval.flowsheet.receipt.energy.residual_j, 0);
    }
    let advance_coarse = coarse.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut meter);
    let advance_fine = fine.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut meter);
    assert!(advance_coarse.is_complete() && advance_fine.is_complete());
    let coarse_end = advance_coarse.boundaries[0].interval.as_ref().unwrap();
    let fine_end = advance_fine.boundaries[0].interval.as_ref().unwrap();
    assert_eq!(exported(coarse_end).inventory, sealed.inventory);
    assert_eq!(exported(coarse_end), exported(fine_end));
    for interval in [coarse_end, fine_end] {
        assert!(interval.flowsheet.state.holdups[&buffer()][0].inventory.rows().is_empty());
        assert_eq!(interval.flowsheet.receipt.energy.residual_j, 0);
    }
}

#[test]
fn configured_shifted_batch_cycle_generates_physical_boundaries_between_ops_ticks() {
    let materials = Materials::new();
    let cycle = BatchCycle::new(SimTimeNs(HOUR_NS / 4), SimDurationNs(HOUR_NS)).unwrap();
    let controls = Controls { gas_batch_cycle: Some(cycle), ..scheduled_controls() };
    let mut run = simulation_with_controls(&materials, StorageLimits::default(), controls, vec![]);
    let mut meter = Meter(2000);
    let report = run.advance_until(SimTimeNs(5 * HOUR_NS / 4), generous_budget(), &mut meter);
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(report.boundaries.len(), 3);
    let intervals: Vec<_> = report.boundaries.iter().map(|boundary| boundary.interval.as_ref().unwrap()).collect();
    assert_eq!(intervals.iter().map(|i| i.receipt.end()).collect::<Vec<_>>(), vec![
        SimTimeNs(HOUR_NS / 4), SimTimeNs(HOUR_NS), SimTimeNs(5 * HOUR_NS / 4),
    ]);
    let original = &intervals[0].flowsheet.state.holdups[&buffer()][1];
    assert!(!original.inventory.rows().is_empty());
    assert_eq!(&intervals[1].flowsheet.state.holdups[&buffer()][1], original);
    assert!(exported(intervals[1]).inventory.rows().is_empty());
    assert_eq!(exported(intervals[2]).inventory, original.inventory);
}
