//! Native period closes, logistics and capacity decisions share one history.
#[allow(dead_code)]
#[path = "../examples/scheduled_dispatch.rs"]
mod fixture;

use fixture::{
    Action, FG_PER_GRAM, HOUR_NS, Materials, Meter, StorageLimits, event,
    generous_budget, scheduled_controls, simulation_with_accounting, tank,
};
use forl_clock::{PriorityClass, SimTimeNs};
use forl_flowsheet::CapacityRate;
use forl_tankage::ReferenceKind;
use forl_world::scheduling::OperationalEffect;

fn close(at: i64, name: &str) -> forl_clock::ScheduledEvent<Action> {
    event(at, PriorityClass::Close, name, Action::ClosePeriod {
        period_id: ReferenceKind::parse(name).unwrap(),
    })
}

#[test]
fn cargo_at_close_enters_next_period_and_derating_preserves_mode_change_history() {
    let materials = Materials::new();
    let events = vec![
        close(3 * HOUR_NS / 2, "P1"),
        event(3 * HOUR_NS / 2, PriorityClass::Commit, "cargo-lift", Action::CargoAndLift {
            lift: true, oil_umol: 2_000_000, hydrogen_umol: 7_500_000,
        }),
        event(2 * HOUR_NS, PriorityClass::Exogenous, "derate", Action::HeatingCapacity {
            rate: CapacityRate::new(1_000_000, HOUR_NS, SimTimeNs(0)).unwrap(),
        }),
        event(2 * HOUR_NS, PriorityClass::Commit, "mode", Action::Mode { distillate: true }),
        close(3 * HOUR_NS, "P2"),
    ];
    let mut world = simulation_with_accounting(
        &materials,
        StorageLimits { product_capacity_fg: 800 * FG_PER_GRAM, ..StorageLimits::default() },
        scheduled_controls(), events,
    );
    let report = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let closes: Vec<_> = report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .filter_map(|event| match &event.effect {
            OperationalEffect::PeriodClose(receipt) => Some(receipt), _ => None,
        }).collect();
    assert_eq!(closes.len(), 2);
    let (first, second) = (closes[0], closes[1]);
    assert_eq!((first.start(), first.end(), second.start(), second.end()), (
        SimTimeNs(0), SimTimeNs(3 * HOUR_NS / 2),
        SimTimeNs(3 * HOUR_NS / 2), SimTimeNs(3 * HOUR_NS),
    ));
    assert_eq!((first.index(), second.index()), (1, 2));
    assert_eq!((first.settled_intervals(), second.settled_intervals()), (2, 2));
    assert_eq!((first.logistics_transactions(), second.logistics_transactions()), (0, 1));
    assert_eq!(first.mass().imports_fg, 0);
    // Declared synthetic cargo: 2 mol heavy feed plus 7.5 mol H2 and the
    // fixture's explicit nitrogen, carries and contaminant accounts.
    assert_eq!(second.mass().imports_fg, 691_390_002_437_000_000);
    assert_eq!(first.material().closing, second.material().opening);
    assert_eq!(second.opening_head(), first.digest());
    assert_eq!(first.process_energy().residual_j, 0);
    assert_eq!(second.process_energy().residual_j, 0);
    assert_eq!(first.mass().opening_fg + second.mass().imports_fg,
        first.mass().exports_fg + second.mass().exports_fg
            + first.mass().sinks_fg + second.mass().sinks_fg + second.mass().closing_fg);
    assert_eq!(world.state().settled_intervals(), 4);
    assert_eq!(world.driver().mode(), "distillate");
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 769 * FG_PER_GRAM);
    let changes: Vec<_> = report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .filter_map(|event| match &event.effect {
            OperationalEffect::EnvelopeTransition(receipt) => Some(receipt), _ => None,
        }).collect();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].at(), SimTimeNs(2 * HOUR_NS));
    assert_eq!(changes[0].process().after_graph(), world.state().process_sequence().graph_digest());
    let final_interval = report.boundaries.last().unwrap().interval.as_ref().unwrap();
    assert_eq!(final_interval.flowsheet.receipt.rate_envelopes.as_ref().unwrap()
        .utility_capacities()[0].maximum_j, 1_000_000);
}

#[test]
fn accepted_outage_survives_failed_interval_and_explicit_recovery_continues_period() {
    let materials = Materials::new();
    let events = vec![
        close(HOUR_NS, "P1"),
        event(HOUR_NS, PriorityClass::Exogenous, "outage", Action::HeatingCapacity {
            rate: CapacityRate::new(0, HOUR_NS, SimTimeNs(0)).unwrap(),
        }),
        close(2 * HOUR_NS, "P2"),
    ];
    let mut world = simulation_with_accounting(
        &materials, StorageLimits::default(), scheduled_controls(), events,
    );
    let mut meter = Meter(1000);
    let report = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut meter);
    assert!(report.halt.is_some());
    assert_eq!(report.boundaries.len(), 1);
    assert_eq!(world.now(), SimTimeNs(HOUR_NS));
    assert_eq!(world.state().settled_intervals(), 1);
    let outage = report.boundaries[0].events.iter().find_map(|event| match &event.effect {
        OperationalEffect::EnvelopeTransition(receipt) => Some(receipt), _ => None,
    }).unwrap();
    assert_eq!(world.state().head(), outage.digest());
    assert_eq!(world.state().process_sequence().graph_digest(), outage.process().after_graph());
    let checkpoint = (world.digest(), world.state().physical_accounting_digest());
    let budget_before_retry = meter.0;
    let repeated = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut meter);
    assert!(repeated.halt.is_some());
    assert!(repeated.boundaries.is_empty());
    assert_eq!((world.digest(), world.state().physical_accounting_digest()), checkpoint);
    assert!(meter.0 < budget_before_retry);
    // No failed interval advances physical time. An explicit later-in-order
    // recovery decision is accepted at the retained boundary before retrying.
    world.enqueue(vec![event(HOUR_NS, PriorityClass::Commit, "recovery", Action::HeatingCapacity {
        rate: CapacityRate::new(10_000_000, HOUR_NS, SimTimeNs(0)).unwrap(),
    })]).unwrap();
    let recovered = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut meter);
    assert!(recovered.is_complete(), "{:?}", recovered.halt);
    assert_eq!(world.state().settled_intervals(), 2);
    let second_close = recovered.boundaries.iter().flat_map(|boundary| &boundary.events)
        .find_map(|event| match &event.effect {
            OperationalEffect::PeriodClose(receipt) => Some(receipt), _ => None,
        }).unwrap();
    assert_eq!(second_close.index(), 2);
    assert_eq!(second_close.settled_intervals(), 1);
    assert_eq!(second_close.start(), SimTimeNs(HOUR_NS));
    assert_eq!(second_close.process_energy().residual_j, 0);
}
