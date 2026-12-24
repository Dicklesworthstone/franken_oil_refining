//! Native FCC with finite air, actual steam and final-stack emissions.
//! Synthetic one-second charges; the hydrocarbon output is an unresolved pool.
//! Supplied calorics require explicitly budgeted additional heat service.
//!
//! numbers: invented
#[path = "fcc_regenerator/material.rs"]
pub mod material;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_emissions::{
    AttributionPlan, EmissionError, EmissionInterval, EmissionPeriod, OutletDestination, OutletId,
    OutletRoute, PeriodError, PhysicalEmissions, Pollutant, SourceClass, SourceRef,
};
use forl_flowsheet::network::fcc::{FccKernel, FccKernelError, FccOperation, FccSpecies};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    AdvanceError, FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Port, SequenceStep,
    StepContext, UnitNode, UtilityCapacity, UtilityKind,
};
use forl_unitops::fcc::{FccL1Card, RegeneratorMode, RiserContact};
use material::*;
use std::collections::BTreeMap;

pub const INTERVAL_NS: i64 = 1_000_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub partial_burn: bool,
    pub oxygen_umol: i64,
    pub nitrogen_umol: i64,
    pub caloric_correction_limit_w: u64,
    pub heating_capacity_j: i128,
    pub cooling_capacity_j: i128,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            partial_burn: false,
            oxygen_umol: NOMINAL_OXYGEN_UMOL,
            nitrogen_umol: NOMINAL_NITROGEN_UMOL,
            caloric_correction_limit_w: 100_000_000,
            heating_capacity_j: 100_000_000,
            cooling_capacity_j: 100_000_000,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    Kernel(FccKernelError),
    Plant(AdvanceError<FccKernelError>),
    Emissions(EmissionError),
    Period(PeriodError),
}

#[derive(Debug)]
pub struct Case {
    pub sequence: FlowsheetSequence,
    pub step: SequenceStep,
    pub attribution: AttributionPlan,
    pub emissions: PhysicalEmissions,
    pub interval: EmissionInterval,
    pub period: EmissionPeriod,
}

pub fn id() -> UnitId {
    UnitId::parse("fcc-native/FCC-1").unwrap()
}
pub fn port(index: usize) -> Port {
    Port::new(id(), index)
}
pub fn outlet(index: u16) -> OutletId {
    OutletId {
        unit: id(),
        port: index,
    }
}
pub fn source() -> SourceRef {
    SourceRef {
        unit: id(),
        class: SourceClass::FccRegenerator,
        stack: None,
    }
}

pub struct Meter(pub u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

pub fn with_prepared_case<R>(
    settings: Settings,
    execute: impl FnOnce(
        &Materials,
        &FlowsheetGraph,
        &BTreeMap<Port, ProcessStream>,
        &BTreeMap<UnitId, &dyn UnitKernel<Error = FccKernelError>>,
    ) -> R,
) -> Result<R, FccKernelError> {
    let m = Materials::new();
    let model = FccL1Card {
        mode: if settings.partial_burn {
            RegeneratorMode::PartialBurn {
                co_to_co2_ratio: 0.25,
            }
        } else {
            RegeneratorMode::FullBurn {
                co_to_co2_ratio: 0.005,
                excess_o2_frac: 0.02,
            }
        },
        ..FccL1Card::default()
    };
    let kernel = FccKernel::new(
        &m.layout,
        m.energy_card("card:fcc:l1:finite-air-example@0.1.0"),
        model,
        &m.weights,
        &m.caloric,
        FccSpecies {
            feed: OIL,
            hydrocarbon_products: HYDROCARBONS,
            oxygen: O2,
            nitrogen: N2,
            water: H2O,
            carbon_dioxide: CO2,
            carbon_monoxide: CO,
            sulfur_dioxide: SO2,
        },
        FccOperation {
            rot_k: 798.15,
            oil_inlet_k: 494.0,
            contact: RiserContact::Seconds(3.0),
            air_inlet_k: 423.15,
            steam_inlet_k: 473.15,
            cat_cooler_kw: 0.0,
            s_to_coke_frac: 0.15,
            n_to_coke_frac: 0.35,
            product_pressure_pa: PRESSURE_PA,
            flue_pressure_pa: PRESSURE_PA,
            heat_duty_j: [-100_000_000, 100_000_000],
            caloric_correction_limit_w: settings.caloric_correction_limit_w,
        },
    )?;
    let graph = FlowsheetGraph::new(GraphSpec {
        site: UnitId::parse("fcc-native/SITE-1").unwrap(),
        reference: m.reference,
        closure_card: m
            .energy_card("card:header:l0:fcc-site@0.1.0")
            .unit_card()
            .clone(),
        units: vec![UnitNode {
            id: id(),
            spec: kernel.spec().clone(),
            max_feed_mass_fg: None,
        }],
        links: vec![],
        feeds: vec![port(0), port(1), port(2)],
        products: vec![port(0), port(1), port(2)],
    })
    .unwrap()
    .with_utility_capacities(vec![
        UtilityCapacity {
            passport: PassportId::parse("PP-SITE-000001-FCC-1-heating").unwrap(),
            kind: UtilityKind::Heating,
            units: vec![id()],
            maximum_j: settings.heating_capacity_j,
        },
        UtilityCapacity {
            passport: PassportId::parse("PP-SITE-000001-FCC-1-cooling").unwrap(),
            kind: UtilityKind::Cooling,
            units: vec![id()],
            maximum_j: settings.cooling_capacity_j,
        },
    ])
    .unwrap();
    let feeds = BTreeMap::from([
        (port(0), m.inlet(m.feed(), 494.0)),
        (
            port(1),
            m.inlet(m.air(settings.oxygen_umol, settings.nitrogen_umol), 423.15),
        ),
        (port(2), m.inlet(m.steam(), 473.15)),
    ]);
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = FccKernelError>> =
        BTreeMap::from([(id(), &kernel as &dyn UnitKernel<Error = FccKernelError>)]);
    Ok(execute(&m, &graph, &feeds, &kernels))
}

pub fn advance(
    sequence: &mut FlowsheetSequence,
    m: &Materials,
    graph: &FlowsheetGraph,
    feeds: &BTreeMap<Port, ProcessStream>,
    kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = FccKernelError>>,
) -> Result<SequenceStep, AdvanceError<FccKernelError>> {
    let start = sequence.end();
    sequence.advance(
        graph,
        SimTimeNs(start.0 + INTERVAL_NS),
        StepContext {
            step: start,
            layout: &m.layout,
            weights: &m.weights,
            feeds,
            max_passes: 1,
            meter: &mut Meter(1),
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        },
        kernels,
    )
}

pub fn run_case(settings: Settings) -> Result<Case, ExampleError> {
    with_prepared_case(settings, |m, graph, feeds, kernels| {
        let mut sequence = FlowsheetSequence::new(
            graph,
            &m.layout,
            &m.weights,
            SimTimeNs(0),
            FlowsheetState::default(),
            0,
        )
        .map_err(|error| ExampleError::Plant(AdvanceError::Sequence(error)))?;
        let step = advance(&mut sequence, m, graph, feeds, kernels).map_err(ExampleError::Plant)?;
        let attribution = AttributionPlan::new(
            step.result.receipt.graph,
            [
                OutletRoute {
                    outlet: outlet(0),
                    destination: OutletDestination::NonAir,
                },
                OutletRoute {
                    outlet: outlet(1),
                    destination: OutletDestination::Air(source()),
                },
                OutletRoute {
                    outlet: outlet(2),
                    destination: OutletDestination::NonAir,
                },
            ],
        )
        .map_err(ExampleError::Emissions)?;
        let air = BTreeMap::from([(outlet(1), step.result.products[&port(1)].inventory.clone())]);
        let emissions =
            PhysicalEmissions::evaluate(&attribution, &m.layout, &m.weights, SimTimeNs(0), &air)
                .map_err(ExampleError::Emissions)?;
        let interval = EmissionInterval::new(
            SimTimeNs(0),
            SimTimeNs(INTERVAL_NS),
            emissions.clone(),
            step.result.receipt.digest(),
        )
        .map_err(ExampleError::Period)?;
        let period = EmissionPeriod::integrate(SimTimeNs(0), SimTimeNs(INTERVAL_NS), [&interval])
            .map_err(ExampleError::Period)?;
        Ok(Case {
            sequence,
            step,
            attribution,
            emissions,
            interval,
            period,
        })
    })
    .map_err(ExampleError::Kernel)?
}

fn main() -> Result<(), String> {
    eprintln!("lane=synthetic gate_eligible=false");
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "full".into());
    let settings = match mode.as_str() {
        "full" => Settings::default(),
        "partial" => Settings {
            partial_burn: true,
            ..Settings::default()
        },
        "air-shortage" => Settings {
            oxygen_umol: 1_000,
            nitrogen_umol: 3_760,
            ..Settings::default()
        },
        "strict-heat" => Settings {
            caloric_correction_limit_w: 0,
            ..Settings::default()
        },
        _ => return Err("expected full, partial, air-shortage or strict-heat".into()),
    };
    if args.next().is_some() {
        return Err("expected one mode".into());
    }
    let case = run_case(settings).map_err(|error| {
        let code = match &error {
            ExampleError::Plant(error) => error.refusal_code_with(FccKernelError::refusal_code),
            ExampleError::Kernel(error) => error.refusal_code(),
            ExampleError::Emissions(_) | ExampleError::Period(_) => None,
        };
        format!("refusal {code:?}: {error:?}")
    })?;
    for pollutant in [Pollutant::Co2, Pollutant::Co, Pollutant::So2] {
        let amount = case.emissions.total().pollutant(pollutant).unwrap();
        println!(
            "pollutant={} amount_nmol={} mass_fg={}",
            pollutant.as_str(),
            amount.amount_nmol(),
            amount.mass_fg()
        );
    }
    println!(
        "unused_oxygen_nmol={} unused_nitrogen_nmol={}",
        species_nmol(&case.step.result.products[&port(2)].inventory, O2),
        species_nmol(&case.step.result.products[&port(2)].inventory, N2)
    );
    println!(
        "net_heat_j={} energy_residual_j={}",
        case.step.result.units[&id()].heat_into_unit_j,
        case.step.result.receipt.energy.residual_j
    );
    for utility in &case.step.result.receipt.utilities {
        println!("utility={:?} used_j={}", utility.kind, utility.used_j);
    }
    eprintln!(
        "aggregate_hydrocarbons=true plant_receipt={:?} emissions_receipt={:?}",
        case.step.result.receipt.digest(),
        case.period.digest()
    );
    Ok(())
}
