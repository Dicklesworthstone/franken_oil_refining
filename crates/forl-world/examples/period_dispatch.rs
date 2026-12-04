//! Two exact physical closes around cargo, lifting and a heating derating.
//!
//! This uses the synthetic L0 plant. Material covers the complete world; the
//! energy witness covers process streams/holdups only, not tank thermal state.
#[allow(dead_code)]
#[path = "scheduled_dispatch.rs"]
mod scheduled;

use forl_clock::{PriorityClass, ScheduledEvent, SimTimeNs};
use forl_flowsheet::CapacityRate;
use forl_tankage::ReferenceKind;
use forl_world::scheduling::OperationalEffect;
use scheduled::{
    Action, FG_PER_GRAM, HOUR_NS, Materials, Meter, StorageLimits, event,
    generous_budget, scheduled_controls, simulation_with_accounting, tank,
};

pub fn operating_events() -> Vec<ScheduledEvent<Action>> {
    vec![
        event(
            3 * HOUR_NS / 2, PriorityClass::Close, "first-physical-close",
            Action::ClosePeriod { period_id: ReferenceKind::parse("period-1").unwrap() },
        ),
        event(
            3 * HOUR_NS / 2, PriorityClass::Commit, "cargo-and-lift",
            Action::CargoAndLift {
                lift: true, oil_umol: 2_000_000, hydrogen_umol: 7_500_000,
            },
        ),
        event(
            2 * HOUR_NS, PriorityClass::Exogenous, "heating-derating",
            Action::HeatingCapacity {
                rate: CapacityRate::new(1_000_000, HOUR_NS, SimTimeNs(0)).unwrap(),
            },
        ),
        event(
            2 * HOUR_NS, PriorityClass::Commit, "distillate-mode",
            Action::Mode { distillate: true },
        ),
        event(
            3 * HOUR_NS, PriorityClass::Close, "second-physical-close",
            Action::ClosePeriod { period_id: ReferenceKind::parse("period-2").unwrap() },
        ),
    ]
}

fn main() -> Result<(), String> {
    let materials = Materials::new();
    let mut simulation = simulation_with_accounting(
        &materials,
        StorageLimits {
            product_capacity_fg: 800 * FG_PER_GRAM,
            ..StorageLimits::default()
        },
        scheduled_controls(),
        operating_events(),
    );
    let report = simulation.advance_until(
        SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000),
    );
    println!(
        "lane=synthetic gate_eligible=false scope=whole-world-material energy_scope=process-only"
    );
    println!(
        "period,start_ns,end_ns,opening_fg,imports_fg,exports_fg,sinks_fg,closing_fg,process_energy_residual_j,receipt"
    );
    for boundary in &report.boundaries {
        for event in &boundary.events {
            match &event.effect {
                OperationalEffect::PeriodClose(close) => {
                    let mass = close.mass();
                    println!(
                        "{},{},{},{},{},{},{},{},{},{}",
                        close.period_id().as_str(), close.start().0, close.end().0,
                        mass.opening_fg, mass.imports_fg, mass.exports_fg, mass.sinks_fg,
                        mass.closing_fg, close.process_energy().residual_j, close.digest(),
                    );
                }
                OperationalEffect::EnvelopeTransition(change) => {
                    eprintln!(
                        "heating_capacity_change_at_ns={} before_graph={} after_graph={} receipt={}",
                        change.at().0, change.process().before_graph(),
                        change.process().after_graph(), change.digest(),
                    );
                }
                _ => {}
            }
        }
    }
    if let Some(error) = report.halt {
        return Err(format!("physical operating boundary refused: {error:?}"));
    }
    eprintln!(
        "accepted_intervals={} product_stock_fg={} mode={} checkpoint={}",
        simulation.state().settled_intervals(),
        simulation.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        simulation.driver().mode(), simulation.digest(),
    );
    Ok(())
}
