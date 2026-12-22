//! Actual HP steam surplus supplies an LP header and real sour-water stripping.
//! Supplied synthetic caloric states and recovery curves, not IF97 evaluation.
//!
//! numbers: invented
#[path = "steam_stripping/material.rs"]
mod material;
pub use material::{
    H2S, HP_PRESSURE_PA, LP_PRESSURE_PA, NH3, SOUR_H2S_UMOL, SOUR_NH3_UMOL, SOUR_WATER_UMOL, WATER,
};

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::steam::{
    SteamConsumer, SteamDeliveryReport, SteamHeaderError, SteamHeaderKernel,
    SteamHeaderSpecification, SteamSource, SteamSourceReport,
};
use forl_flowsheet::network::stripping::StrippingKernelError;
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode, UtilityCapacity, UtilityKind,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub supply_water_umol: i64,
    pub supply_pressure_pa: u64,
    /// Hot uses the supplied vapor state at400K; cold is liquid at300K.
    pub hot_supply: bool,
    /// This HP service has priority over the LP surplus exported to the SWS.
    pub hp_demand_umol: i64,
    pub quality_known: bool,
    pub available_stripping_heat_j: i128,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            supply_water_umol: 8_000_000,
            supply_pressure_pa: 3_000_000,
            hot_supply: true,
            hp_demand_umol: 2_000_000,
            quality_known: true,
            available_stripping_heat_j: 300_000,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidSettings,
    Steam(SteamHeaderError),
    Stripping(StrippingKernelError),
}
impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSettings => Some(110),
            Self::Steam(e) => e.refusal_code(),
            Self::Stripping(e) => e.refusal_code(),
        }
    }
}

#[derive(Debug)]
pub struct Case {
    pub plant: FlowsheetResult,
    pub hp_sources: Vec<SteamSourceReport>,
    pub hp_consumers: Vec<SteamDeliveryReport>,
    pub lp_consumers: Vec<SteamDeliveryReport>,
}

pub fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("steam-stripping/{name}-1")).unwrap()
}
pub fn port(name: &str, index: usize) -> Port {
    Port::new(id(name), index)
}
fn passport(name: &str) -> PassportId {
    PassportId::parse(&format!("PP-SITE-000001-ST-1-{name}")).unwrap()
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

fn header(
    name: &str,
    pressure: u64,
    source_pressure: u64,
    consumer: &str,
    quality_known: bool,
) -> SteamHeaderSpecification {
    SteamHeaderSpecification {
        water: WATER,
        pressure_pa: pressure,
        split_denominator: 1_000_000,
        availability_passport: passport(&format!("{name}-availability")),
        sources: vec![SteamSource {
            unit: id(if name == "hp" { "BOILER" } else { "HP" }),
            maximum_water_nmol: 10_000_000_000,
            pressure_pa: source_pressure,
            capacity_passport: passport(&format!("{name}-source-capacity")),
            pressure_passport: passport(&format!("{name}-source-pressure")),
        }],
        consumers: vec![SteamConsumer {
            unit: id(consumer),
            minimum_pressure_pa: pressure,
            specific_enthalpy_j_per_kg: quality_known.then_some([2_900_000, 3_100_000]),
            pressure_passport: passport(&format!("{name}-consumer-pressure")),
            quality_passport: passport(&format!("{name}-consumer-quality")),
        }],
    }
}

pub fn run_case(settings: Settings) -> Result<Case, RunError<ExampleError>> {
    if !(0..=10_000_000).contains(&settings.supply_water_umol)
        || !(100_000..=5_000_000).contains(&settings.supply_pressure_pa)
        || !(0..=10_000_000).contains(&settings.hp_demand_umol)
        || settings.available_stripping_heat_j < 0
    {
        return Err(RunError::Kernel {
            unit: id("SITE"),
            source: ExampleError::InvalidSettings,
        });
    }
    let m = material::Materials::new();
    let hp = SteamHeaderKernel::new(
        &m.layout,
        &m.weights,
        m.card("card:steam:l1:high-pressure-cascade@0.1.0"),
        header(
            "hp",
            HP_PRESSURE_PA,
            settings.supply_pressure_pa,
            "HPUSER",
            settings.quality_known,
        ),
        vec![settings.hp_demand_umol as u128 * 1000],
    )
    .unwrap();
    let lp = SteamHeaderKernel::new(
        &m.layout,
        &m.weights,
        m.card("card:steam:l1:low-pressure-cascade@0.1.0"),
        header(
            "lp",
            LP_PRESSURE_PA,
            hp.specification().pressure_pa,
            "SWS",
            settings.quality_known,
        ),
        vec![6_000_000_000],
    )
    .unwrap();
    let supplied = m.stream(
        &[(WATER, settings.supply_water_umol)],
        if settings.hot_supply { 400.0 } else { 300.0 },
        settings.supply_pressure_pa,
        if settings.hot_supply {
            CaloricPhase::Vapor
        } else {
            CaloricPhase::Liquid
        },
    );
    // Pure diagnostics use the same fixed cards/feeds as the audited graph.
    // They escape only after that graph's own execution succeeds.
    let hp_run = hp
        .evaluate_with_report(&m.layout, std::slice::from_ref(&supplied), &[])
        .map_err(|source| RunError::Kernel {
            unit: id("HP"),
            source: ExampleError::Steam(source),
        })?;
    let lp_run = lp
        .evaluate_with_report(&m.layout, &[hp_run.output.outlets[1].clone()], &[])
        .map_err(|source| RunError::Kernel {
            unit: id("LP"),
            source: ExampleError::Steam(source),
        })?;
    let hp = MapError::new(hp, ExampleError::Steam);
    let lp = MapError::new(lp, ExampleError::Steam);
    let sws = MapError::new(m.stripper(), ExampleError::Stripping);
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
        (id("HP"), &hp as &dyn UnitKernel<Error = ExampleError>),
        (id("LP"), &lp as &dyn UnitKernel<Error = ExampleError>),
        (id("SWS"), &sws as &dyn UnitKernel<Error = ExampleError>),
    ]);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: m.reference,
        closure_card: m
            .card("card:steam:l0:steam-stripping-site@0.1.0")
            .unit_card()
            .clone(),
        units: kernels
            .iter()
            .map(|(id, k)| UnitNode {
                id: id.clone(),
                spec: k.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        links: vec![
            Link {
                outlet: port("HP", 1),
                inlet: port("LP", 0),
                tear: false,
            },
            Link {
                outlet: port("LP", 0),
                inlet: port("SWS", 1),
                tear: false,
            },
        ],
        feeds: vec![port("HP", 0), port("SWS", 0)],
        products: vec![
            port("HP", 0),
            port("HP", 2),
            port("LP", 1),
            port("LP", 2),
            port("SWS", 0),
            port("SWS", 1),
        ],
    })
    .unwrap()
    .with_utility_capacities(vec![UtilityCapacity {
        passport: passport("stripping-heat"),
        kind: UtilityKind::Heating,
        units: vec![id("SWS")],
        maximum_j: settings.available_stripping_heat_j,
    }])
    .unwrap();
    let feeds = BTreeMap::from([
        (port("HP", 0), supplied),
        (
            port("SWS", 0),
            m.stream(
                &[
                    (WATER, SOUR_WATER_UMOL),
                    (H2S, SOUR_H2S_UMOL),
                    (NH3, SOUR_NH3_UMOL),
                ],
                300.0,
                LP_PRESSURE_PA,
                CaloricPhase::Liquid,
            ),
        ),
    ]);
    let mut meter = Meter(3);
    let plant = graph.run(
        StepContext {
            step: SimTimeNs(0),
            layout: &m.layout,
            weights: &m.weights,
            feeds: &feeds,
            max_passes: 1,
            meter: &mut meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        },
        &FlowsheetState::default(),
        &kernels,
    )?;
    Ok(Case {
        plant,
        hp_sources: hp_run.sources,
        hp_consumers: hp_run.consumers,
        lp_consumers: lp_run.consumers,
    })
}

pub fn species_nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined species expected"),
    }
}

fn main() -> Result<(), String> {
    let mut settings = Settings::default();
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 4 {
        return Err("expected supply_water_umol supply_pressure_pa hot|cold hp_demand_umol".into());
    }
    if let Some(s) = args.first() {
        settings.supply_water_umol = s.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(s) = args.get(1) {
        settings.supply_pressure_pa = s.parse::<u64>().map_err(|e| e.to_string())?;
    }
    if let Some(s) = args.get(2) {
        settings.hot_supply = match s.as_str() {
            "hot" => true,
            "cold" => false,
            _ => return Err("quality state must be hot or cold".into()),
        };
    }
    if let Some(s) = args.get(3) {
        settings.hp_demand_umol = s.parse::<i64>().map_err(|e| e.to_string())?;
    }
    let case = run_case(settings).map_err(|e| {
        format!(
            "refusal {:?}: {e:?}",
            e.refusal_code_with(ExampleError::refusal_code)
        )
    })?;
    println!("lane=synthetic gate_eligible=false");
    println!("header,requested_water_nmol,delivered_water_nmol,unserved_water_nmol,status");
    for (name, report) in [("HP", &case.hp_consumers[0]), ("LP", &case.lp_consumers[0])] {
        println!(
            "{name},{},{},{},{:?}",
            report.requested_water_nmol,
            report.delivered_water_nmol,
            report.unserved_water_nmol,
            report.status
        );
    }
    let water = &case.plant.products[&port("SWS", 0)];
    eprintln!(
        "stripped_water_h2s_nmol={} stripped_water_nh3_nmol={} stripping_heat_j={} plant_energy_residual_j={} receipt={:?}",
        species_nmol(water, H2S),
        species_nmol(water, NH3),
        case.plant.receipt.utilities[0].used_j,
        case.plant.receipt.energy.residual_j,
        case.plant.receipt.digest()
    );
    Ok(())
}
