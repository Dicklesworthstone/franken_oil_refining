//! Real hydrogen scarcity and priority coupled to two audited oil reactors.
//!
//! All feed, kinetic and caloric inputs are synthetic development fixtures.
//! Supplies are physical gas streams, not predictions of PSA/SMR production.
//! The header models neither compression nor pressure-dependent enthalpy.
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
#[path = "hydrogen_dispatch/material.rs"]
mod material;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::hydrogen::{HydrogenHeaderKernel, HydrogenHeaderKernelError};
use forl_flowsheet::network::hydrotreater::HydrotreaterKernelError;
use forl_flowsheet::network::thermal::{
    PtFlashSettings, ThermalFlashKernel, ThermalFlashModel, ThermalKernelError,
};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode, UtilityCapacity, UtilityKind,
};
use forl_unitops::hydrogen_header::{
    HydrogenConsumer, HydrogenHeaderCard, HydrogenHeaderProducts, HydrogenHeaderSpecification,
    HydrogenPurity, HydrogenSource,
};
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
#[allow(
    unused_imports,
    reason = "files that include this one by path use the rest"
)]
pub use material::{H2, H2S, N2, OIL, OIL_SULFUR_UMOL, PRESSURE_PA};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub primary_hydrogen_umol: i64,
    pub primary_nitrogen_umol: i64,
    pub backup_hydrogen_umol: i64,
    pub backup_pressure_pa: u64,
    pub a_first: bool,
    /// Both consumers' required actual H2 mole fraction, in percent.
    pub minimum_purity_percent: u32,
    /// Available external reactor heat for this accounting interval, in J.
    pub available_heat_j: i128,
}

impl Default for Case {
    fn default() -> Self {
        Self {
            primary_hydrogen_umol: 1_000_000,
            primary_nitrogen_umol: 100_000,
            backup_hydrogen_umol: 1_000_000,
            backup_pressure_pa: 3_000_000,
            a_first: true,
            minimum_purity_percent: 80,
            available_heat_j: 2_000_000,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidOperation,
    Header(HydrogenHeaderKernelError),
    Hydrotreater(HydrotreaterKernelError),
    Thermal(ThermalKernelError),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::Header(error) => error.refusal_code(),
            Self::Hydrotreater(error) => error.refusal_code(),
            Self::Thermal(error) => error.refusal_code(),
        }
    }
}

#[derive(Debug)]
pub struct CaseResult {
    pub flowsheet: FlowsheetResult,
    pub allocation: HydrogenHeaderProducts,
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("dispatch/{kind}-1")).unwrap()
}

pub fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
}

fn passport(name: &str) -> PassportId {
    PassportId::parse(&format!("PP-SITE-000001-H2-1-{name}")).unwrap()
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

/// Prepare the same physical model for a single step or a sequential composer.
/// The optional explicit product separators cool to 300 K and route the oil
/// into liquid products while retaining H2/H2S/N2 in separate gas outlets.
/// Their supplied phase routing is not a claim of rigorous phase equilibrium.
pub fn with_prepared_case<R>(
    case: Case,
    separate_oil: bool,
    execute: impl FnOnce(
        &FlowsheetGraph,
        &ComponentLayout,
        &AtomicWeights,
        &BTreeMap<Port, ProcessStream>,
        &BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>>,
        HydrogenHeaderProducts,
    ) -> R,
) -> Result<R, RunError<ExampleError>> {
    if !(0..=2_000_000).contains(&case.primary_hydrogen_umol)
        || !(0..=2_000_000).contains(&case.primary_nitrogen_umol)
        || !(0..=2_000_000).contains(&case.backup_hydrogen_umol)
        || !(100_000..=5_000_000).contains(&case.backup_pressure_pa)
        || !(80..=100).contains(&case.minimum_purity_percent)
        || case.available_heat_j < 0
    {
        return Err(RunError::Kernel {
            unit: id("HEADER"),
            source: ExampleError::InvalidOperation,
        });
    }
    let m = material::Materials::new();
    let consumers = if case.a_first {
        ["HTA", "HTB"]
    } else {
        ["HTB", "HTA"]
    };
    let header_card = HydrogenHeaderCard::new(
        &m.layout,
        HydrogenHeaderSpecification {
            hydrogen: H2,
            admitted_species: BTreeSet::from([H2, H2S, N2]),
            pressure_pa: PRESSURE_PA,
            split_denominator: 1_000_000,
            availability_passport: passport("available"),
            sources: ["SUPPLYA", "SUPPLYB"]
                .into_iter()
                .enumerate()
                .map(|(i, name)| HydrogenSource {
                    unit: id(name),
                    maximum_hydrogen_nmol: 2_000_000_000,
                    pressure_pa: if i == 0 {
                        3_000_000
                    } else {
                        case.backup_pressure_pa
                    },
                    capacity_passport: passport(&format!("source-{i}-capacity")),
                    pressure_passport: passport(&format!("source-{i}-pressure")),
                })
                .collect(),
            consumers: consumers
                .iter()
                .map(|name| HydrogenConsumer {
                    unit: id(name),
                    minimum_purity: HydrogenPurity {
                        numerator: case.minimum_purity_percent,
                        denominator: 100,
                    },
                    minimum_pressure_pa: PRESSURE_PA,
                    purity_passport: passport(if *name == "HTA" {
                        "a-purity"
                    } else {
                        "b-purity"
                    }),
                    pressure_passport: passport(if *name == "HTA" {
                        "a-pressure"
                    } else {
                        "b-pressure"
                    }),
                })
                .collect(),
        },
    )
    .unwrap();
    let header = HydrogenHeaderKernel::new(
        &m.layout,
        m.card("card:header:l1:two-reactor-dispatch@0.1.0"),
        header_card,
        vec![1_000_000_000, 1_000_000_000],
    )
    .unwrap();
    let inputs = [
        m.inlet(
            m.gas(case.primary_hydrogen_umol, case.primary_nitrogen_umol),
            350.0,
            3_000_000,
            CaloricPhase::Vapor,
        ),
        m.inlet(
            m.gas(case.backup_hydrogen_umol, 0),
            350.0,
            case.backup_pressure_pa,
            CaloricPhase::Vapor,
        ),
    ];
    // This pure diagnostic evaluation uses exactly the inputs/spec used below;
    // the graph separately audits its own execution before this report escapes.
    let allocation = header
        .evaluate_with_report(&m.layout, &inputs, &[])
        .map_err(|source| RunError::Kernel {
            unit: id("HEADER"),
            source: ExampleError::Header(source),
        })?
        .products;
    let header = MapError::new(header, ExampleError::Header);
    let a = MapError::new(
        m.hydrotreater("card:ht:l1:dispatch-a@0.1.0"),
        ExampleError::Hydrotreater,
    );
    let b = MapError::new(
        m.hydrotreater("card:ht:l1:dispatch-b@0.1.0"),
        ExampleError::Hydrotreater,
    );
    let separator = |name| {
        MapError::new(
            ThermalFlashKernel::pt(
                m.card(name),
                &m.layout,
                ThermalFlashModel {
                    weights: &m.weights,
                    caloric: &m.caloric,
                    bindings: [OIL, H2, H2S, N2]
                        .into_iter()
                        .map(|component| {
                            (
                                component,
                                FlashBinding::Bypass(if component == OIL {
                                    PhaseOutlet::Liquid
                                } else {
                                    PhaseOutlet::Vapor
                                }),
                            )
                        })
                        .collect(),
                    free_traces: BTreeMap::new(),
                },
                PtFlashSettings {
                    conditions: FlashConditions {
                        temperature_k: 300.0,
                        pressure_pa: PRESSURE_PA as f64,
                        beta_tolerance: 1e-12,
                        iterations: 48,
                        recovery_denominator: 1_000_000,
                    },
                    minimum_heat_into_unit_j: -100_000_000,
                    maximum_heat_into_unit_j: 100_000_000,
                },
            )
            .unwrap(),
            ExampleError::Thermal,
        )
    };
    let separator_a = separator("card:gasplant:l1:dispatch-oil-a@0.1.0");
    let separator_b = separator("card:gasplant:l1:dispatch-oil-b@0.1.0");
    let mut kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
        (
            id("HEADER"),
            &header as &dyn UnitKernel<Error = ExampleError>,
        ),
        (id("HTA"), &a as &dyn UnitKernel<Error = ExampleError>),
        (id("HTB"), &b as &dyn UnitKernel<Error = ExampleError>),
    ]);
    let mut links: Vec<_> = consumers
        .iter()
        .enumerate()
        .map(|(index, name)| Link {
            outlet: port("HEADER", index),
            inlet: port(name, 1),
            tear: false,
        })
        .collect();
    let mut products = vec![port("HEADER", 2), port("HEADER", 3), port("HEADER", 4)];
    if separate_oil {
        kernels.insert(id("SEPA"), &separator_a);
        kernels.insert(id("SEPB"), &separator_b);
        for (reactor, separator) in [("HTA", "SEPA"), ("HTB", "SEPB")] {
            links.push(Link {
                outlet: port(reactor, 0),
                inlet: port(separator, 0),
                tear: false,
            });
            products.extend([port(separator, 0), port(separator, 1)]);
        }
    } else {
        products.extend([port("HTA", 0), port("HTB", 0)]);
    }
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: m.reference,
        closure_card: m
            .card("card:header:l0:two-reactor-site@0.1.0")
            .unit_card()
            .clone(),
        units: kernels
            .iter()
            .map(|(unit, kernel)| UnitNode {
                id: unit.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        links,
        feeds: vec![
            port("HEADER", 0),
            port("HEADER", 1),
            port("HTA", 0),
            port("HTB", 0),
        ],
        products,
    })
    .unwrap()
    .with_utility_capacities(vec![UtilityCapacity {
        passport: passport("reactor-heat"),
        kind: UtilityKind::Heating,
        units: vec![id("HTA"), id("HTB")],
        maximum_j: case.available_heat_j,
    }])
    .unwrap();
    let feeds = BTreeMap::from([
        (port("HEADER", 0), inputs[0].clone()),
        (port("HEADER", 1), inputs[1].clone()),
        (
            port("HTA", 0),
            m.inlet(m.oil.clone(), 300.0, PRESSURE_PA, CaloricPhase::Liquid),
        ),
        (
            port("HTB", 0),
            m.inlet(m.oil.clone(), 300.0, PRESSURE_PA, CaloricPhase::Liquid),
        ),
    ]);
    Ok(execute(
        &graph, &m.layout, &m.weights, &feeds, &kernels, allocation,
    ))
}

pub fn run_case(case: Case) -> Result<CaseResult, RunError<ExampleError>> {
    with_prepared_case(
        case,
        false,
        |graph, layout, weights, feeds, kernels, allocation| {
            let mut meter = Meter(3);
            let flowsheet = graph.run(
                StepContext {
                    step: SimTimeNs(0),
                    layout,
                    weights,
                    feeds,
                    max_passes: 1,
                    meter: &mut meter,
                    energy_budget: PlantEnergyBudget {
                        max_abs_residual_j: 0,
                        max_cumulative_abs_residual_j: 0,
                    },
                },
                &FlowsheetState::default(),
                kernels,
            )?;
            Ok(CaseResult {
                flowsheet,
                allocation,
            })
        },
    )?
}

pub fn species_nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined gas species expected"),
    }
}

pub fn oil_sulfur_umol(result: &CaseResult, consumer: &str) -> i64 {
    let MaterialAmount::Attributed { bulk_umol, .. } = result.flowsheet.products
        [&port(consumer, 0)]
        .inventory
        .rows()[&OIL]
    else {
        panic!("characterized oil expected")
    };
    bulk_umol[2]
}

fn main() -> Result<(), String> {
    println!("lane=synthetic gate_eligible=false");
    let mut case = Case::default();
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 6 {
        return Err("expected primary_H2_umol backup_H2_umol backup_pressure_pa A|B minimum_purity_percent available_heat_j".into());
    }
    if let Some(s) = args.first() {
        case.primary_hydrogen_umol = s.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(s) = args.get(1) {
        case.backup_hydrogen_umol = s.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(s) = args.get(2) {
        case.backup_pressure_pa = s.parse::<u64>().map_err(|e| e.to_string())?;
    }
    if let Some(s) = args.get(3) {
        case.a_first = match s.as_str() {
            "A" => true,
            "B" => false,
            _ => return Err("priority must be A or B".into()),
        };
    }
    if let Some(s) = args.get(4) {
        case.minimum_purity_percent = s.parse::<u32>().map_err(|e| e.to_string())?;
    }
    if let Some(s) = args.get(5) {
        case.available_heat_j = s.parse::<i128>().map_err(|e| e.to_string())?;
    }
    let result = run_case(case).map_err(|error| {
        format!(
            "refusal {:?}: {error:?}",
            error.refusal_code_with(ExampleError::refusal_code),
        )
    })?;
    println!(
        "consumer,requested_H2_nmol,delivered_H2_nmol,unserved_H2_nmol,status,sulfur_remaining_umol"
    );
    for delivery in &result.allocation.consumers {
        let name = if delivery.consumer == id("HTA") {
            "HTA"
        } else {
            "HTB"
        };
        println!(
            "{name},{},{},{},{:?},{}",
            delivery.requested_hydrogen_nmol,
            delivery.delivered.hydrogen_nmol,
            delivery.unserved_hydrogen_nmol,
            delivery.status,
            oil_sulfur_umol(&result, name)
        );
    }
    eprintln!(
        "shared_heat_j={} plant_energy_residual_j={} receipt={:?}",
        result.flowsheet.receipt.utilities[0].used_j,
        result.flowsheet.receipt.energy.residual_j,
        result.flowsheet.receipt.digest()
    );
    Ok(())
}
