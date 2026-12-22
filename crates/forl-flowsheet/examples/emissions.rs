//! Exact physical emissions from the actual fuel/heat/flare network's final
//! exhausts. Supplied synthetic physics; no regulatory reporting or permit
//! verdict. Internal PSA and fuel-header flows never become second emissions.
//! This case supplies already-integrated quantities for one declared hour;
//! the complete-period result binds that interval to the converged plant receipt.
//!
//! numbers: invented

#[allow(
    dead_code,
    reason = "each file that includes this module uses its own part of it"
)]
#[allow(
    clippy::duplicate_mod,
    reason = "examples and tests include each other's files by path"
)]
#[path = "fuel_utilities/material.rs"]
mod material;
#[allow(dead_code)]
#[path = "fuel_utilities.rs"]
mod plant;

use forl_emissions::{
    AttributionPlan, EmissionError, EmissionInterval, EmissionPeriod, OutletDestination, OutletId,
    OutletRoute, PeriodError, PhysicalEmissions, Pollutant, SimTimeNs, SourceClass, SourceRef,
};
use forl_flowsheet::{FlowsheetResult, Port, RunError};
use std::collections::{BTreeMap, BTreeSet};

#[allow(
    unused_imports,
    reason = "files that include this one by path use the rest"
)]
pub use plant::{Settings, id, port, species_nmol};

/// Fixture amounts and heat duties cover this complete synthetic hour, not rates.
pub const ACCOUNTING_INTERVAL_NS: i64 = 3_600_000_000_000;

#[derive(Debug)]
pub enum ExampleError {
    Plant(RunError<plant::ExampleError>),
    Emissions(EmissionError),
    Period(PeriodError),
    AccountingTimeOverflow,
    /// Update the attribution explicitly if the physical fixture gains or
    /// loses an external product; an unclassified exit must not be ignored.
    ProductBoundaryChanged,
}

#[derive(Debug)]
pub struct Case {
    pub plant: FlowsheetResult,
    pub emissions: PhysicalEmissions,
    pub attribution: AttributionPlan,
    pub interval: EmissionInterval,
    pub period: EmissionPeriod,
}

pub fn outlet(unit: &str, index: u16) -> OutletId {
    OutletId {
        unit: id(unit),
        port: index,
    }
}

pub fn source(unit: &str, class: SourceClass) -> SourceRef {
    SourceRef {
        unit: id(unit),
        class,
        stack: None,
    }
}

/// Run and audit the physical network before projecting its two actual stacks.
/// The PSA tail gas branches between burner and flare: only final boundaries
/// have an unambiguous source owner. No upstream atom lineage is fabricated.
pub fn run_case(settings: Settings) -> Result<Case, ExampleError> {
    let plant = plant::run_case(settings).map_err(ExampleError::Plant)?;
    let expected: BTreeSet<Port> = [
        port("PSA", 0),
        port("HEADER", 2),
        port("HEATER", 0),
        port("HEATER", 1),
        port("FLARE", 0),
    ]
    .into_iter()
    .collect();
    if plant.products.keys().cloned().collect::<BTreeSet<_>>() != expected {
        return Err(ExampleError::ProductBoundaryChanged);
    }
    let attribution = AttributionPlan::new(
        plant.receipt.graph,
        [
            OutletRoute {
                outlet: outlet("PSA", 0),
                destination: OutletDestination::NonAir,
            },
            OutletRoute {
                outlet: outlet("HEADER", 2),
                destination: OutletDestination::NonAir,
            },
            OutletRoute {
                outlet: outlet("HEATER", 0),
                destination: OutletDestination::NonAir,
            },
            OutletRoute {
                outlet: outlet("HEATER", 1),
                destination: OutletDestination::Air(source(
                    "HEATER",
                    SourceClass::StationaryCombustion,
                )),
            },
            OutletRoute {
                outlet: outlet("FLARE", 0),
                destination: OutletDestination::Air(source("FLARE", SourceClass::Flare)),
            },
        ],
    )
    .map_err(ExampleError::Emissions)?;
    let actual_air = BTreeMap::from([
        (
            outlet("HEATER", 1),
            plant.products[&port("HEATER", 1)].inventory.clone(),
        ),
        (
            outlet("FLARE", 0),
            plant.products[&port("FLARE", 0)].inventory.clone(),
        ),
    ]);
    let material = material::Fixture::new();
    let emissions = PhysicalEmissions::evaluate(
        &attribution,
        &material.layout,
        &material.weights,
        plant.receipt.step,
        &actual_air,
    )
    .map_err(ExampleError::Emissions)?;
    let start = plant.receipt.step;
    let end = SimTimeNs(
        start
            .0
            .checked_add(ACCOUNTING_INTERVAL_NS)
            .ok_or(ExampleError::AccountingTimeOverflow)?,
    );
    let interval = EmissionInterval::new(start, end, emissions.clone(), plant.receipt.digest())
        .map_err(ExampleError::Period)?;
    let period =
        EmissionPeriod::integrate(start, end, [&interval]).map_err(ExampleError::Period)?;
    Ok(Case {
        plant,
        emissions,
        attribution,
        interval,
        period,
    })
}

fn main() -> Result<(), String> {
    let mut settings = Settings::default();
    let mut args = std::env::args().skip(1);
    if let Some(arg) = args.next() {
        settings.burner_oxygen_umol = arg.parse::<i64>().map_err(|error| error.to_string())?;
    }
    if let Some(arg) = args.next() {
        settings.flare_oxygen_umol = arg.parse::<i64>().map_err(|error| error.to_string())?;
    }
    if args.next().is_some() {
        return Err("expected burner_oxygen_umol and flare_oxygen_umol".into());
    }
    let case = run_case(settings).map_err(|error| format!("{error:?}"))?;
    println!("source,source_class,pollutant,amount_nmol,mass_fg,rounded_grams");
    for (source, emissions) in case.period.sources() {
        for pollutant in Pollutant::ALL {
            let record = emissions
                .pollutant(pollutant)
                .expect("five explicit pollutant records");
            println!(
                "{},{},{},{},{},{}",
                source.unit.as_str(),
                source.class.as_str(),
                pollutant.as_str(),
                record.amount_nmol(),
                record.mass_fg(),
                record.rounded_grams()
            );
        }
    }
    let unreported = case.period.total().unreported_elements();
    eprintln!(
        "unreported_carbon_nmol={} unreported_sulfur_nmol={}",
        unreported.atoms_nmol[6], unreported.atoms_nmol[16],
    );
    eprintln!(
        "lane=synthetic gate_eligible=false physical_only=true graph={:?} plant_receipt={:?} emissions_receipt={:?}",
        case.plant.receipt.graph,
        case.plant.receipt.digest(),
        case.emissions.digest(),
    );
    eprintln!(
        "period_start_ns={} period_end_ns={} accounting_intervals={} interval_receipt={:?} period_receipt={:?}",
        case.period.start().0,
        case.period.end().0,
        case.period.steps(),
        case.interval.digest(),
        case.period.digest(),
    );
    Ok(())
}
