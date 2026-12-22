//! Real fuel and oxygen fund steam delivered through two headers into SWS.
//! This fixture supplies caloric states and recovery curves; it is not IF97.
//!
//! numbers: invented
#[path = "boiler_stripping/material.rs"]
mod material;
pub use material::{
    CH4, CO2, H2S, HP_PRESSURE_PA, LP_PRESSURE_PA, N2, NH3, O2, SO2, SOUR_H2S_UMOL, SOUR_NH3_UMOL,
    SOUR_WATER_UMOL, STEAM_PRESSURE_PA, WATER,
};

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::fired_boiler::{
    FiredBoilerError, FiredBoilerKernel, FiredBoilerOperation, FiredBoilerReport,
};
use forl_flowsheet::network::fired_heater::HeatRecoveryFraction;
use forl_flowsheet::network::steam::{
    SteamConsumer, SteamDeliveryReport, SteamHeaderError, SteamHeaderKernel,
    SteamHeaderSpecification, SteamSource,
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
    pub methane_umol: i64,
    pub oxygen_umol: i64,
    pub feedwater_umol: i64,
    pub hp_demand_umol: i64,
    pub maximum_steam_umol: u64,
    pub available_stripping_heat_j: i128,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            methane_umol: 2_000_000,
            oxygen_umol: 4_000_000,
            feedwater_umol: 8_000_000,
            hp_demand_umol: 2_000_000,
            maximum_steam_umol: 8_000_000,
            available_stripping_heat_j: 300_000,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidSettings,
    Boiler(FiredBoilerError),
    Steam(SteamHeaderError),
    Stripping(StrippingKernelError),
}
impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSettings => Some(110),
            Self::Boiler(e) => e.refusal_code(),
            Self::Steam(e) => e.refusal_code(),
            Self::Stripping(e) => e.refusal_code(),
        }
    }
}

#[derive(Debug)]
pub struct Case {
    pub plant: FlowsheetResult,
    pub boiler: FiredBoilerReport,
    pub oxygen_limited: bool,
    pub hp: SteamDeliveryReport,
    pub lp: SteamDeliveryReport,
}

pub fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("boiler-stripping/{name}-1")).unwrap()
}
pub fn port(name: &str, index: usize) -> Port {
    Port::new(id(name), index)
}
fn passport(name: &str) -> PassportId {
    PassportId::parse(&format!("PP-SITE-000001-BS-1-{name}")).unwrap()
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
            specific_enthalpy_j_per_kg: Some([3_200_000, 3_400_000]),
            pressure_passport: passport(&format!("{name}-consumer-pressure")),
            quality_passport: passport(&format!("{name}-consumer-quality")),
        }],
    }
}

pub fn run_case(settings: Settings) -> Result<Case, RunError<ExampleError>> {
    if !(0..=5_000_000).contains(&settings.methane_umol)
        || !(0..=10_000_000).contains(&settings.oxygen_umol)
        || !(0..=10_000_000).contains(&settings.feedwater_umol)
        || !(0..=10_000_000).contains(&settings.hp_demand_umol)
        || settings.maximum_steam_umol > 10_000_000
        || settings.available_stripping_heat_j < 0
    {
        return Err(RunError::Kernel {
            unit: id("SITE"),
            source: ExampleError::InvalidSettings,
        });
    }
    let m = material::Materials::new();
    let source = m.card("card:boiler:l1:fired-steam-chain@0.1.0");
    let boiler = FiredBoilerKernel::new(
        &m.layout,
        source.clone(),
        m.burner(source.unit_card().clone()),
        &m.weights,
        &m.caloric,
        FiredBoilerOperation {
            water_component: WATER,
            feedwater_temperature_k: 300.0,
            steam_temperature_k: 550.0,
            steam_pressure_pa: STEAM_PRESSURE_PA as f64,
            combustion_temperature_k: 1000.0,
            // Two supplied operating states: firing has400K flue; absent fuel
            // or oxygen uses a cold300K standby outlet. This is not a predicted
            // flame temperature or a dynamic boiler startup/shutdown model.
            flue_temperature_k: if settings.methane_umol == 0 || settings.oxygen_umol == 0 {
                300.0
            } else {
                400.0
            },
            flue_pressure_pa: 100_000.0,
            requested_steam_nmol: 8_000_000_000,
            maximum_steam_nmol: settings.maximum_steam_umol * 1000,
            maximum_feedwater_nmol: 10_000_000_000,
            maximum_absorbed_heat_j: 10_000_000,
            maximum_rejected_heat_j: 10_000_000,
            recovery: HeatRecoveryFraction {
                numerator: 4,
                denominator: 5,
            },
            split_denominator: 1_000_000,
        },
    )
    .map_err(|source| RunError::Kernel {
        unit: id("BOILER"),
        source: ExampleError::Boiler(source),
    })?;
    let hp = SteamHeaderKernel::new(
        &m.layout,
        &m.weights,
        m.card("card:steam:l1:boiler-hp@0.1.0"),
        header("hp", HP_PRESSURE_PA, STEAM_PRESSURE_PA, "HPUSER"),
        vec![settings.hp_demand_umol as u128 * 1000],
    )
    .unwrap();
    let lp = SteamHeaderKernel::new(
        &m.layout,
        &m.weights,
        m.card("card:steam:l1:boiler-lp@0.1.0"),
        header("lp", LP_PRESSURE_PA, HP_PRESSURE_PA, "SWS"),
        vec![6_000_000_000],
    )
    .unwrap();
    let boiler_feeds = [
        m.stream(
            &[(WATER, settings.feedwater_umol)],
            300.0,
            STEAM_PRESSURE_PA,
            CaloricPhase::Liquid,
        ),
        m.stream(
            &[(CH4, settings.methane_umol)],
            300.0,
            100_000,
            CaloricPhase::Vapor,
        ),
        m.stream(
            &[(O2, settings.oxygen_umol), (N2, 4 * settings.oxygen_umol)],
            300.0,
            100_000,
            CaloricPhase::Vapor,
        ),
    ];
    // Diagnostics use the same cards and actual streams as the audited run.
    // No diagnostic result is returned before the complete graph passes.
    let generated = boiler
        .evaluate_with_report(&m.layout, &boiler_feeds, &[])
        .map_err(|source| RunError::Kernel {
            unit: id("BOILER"),
            source: ExampleError::Boiler(source),
        })?;
    let hp_run = hp
        .evaluate_with_report(&m.layout, &[generated.output.outlets[0].clone()], &[])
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
    let boiler = MapError::new(boiler, ExampleError::Boiler);
    let hp = MapError::new(hp, ExampleError::Steam);
    let lp = MapError::new(lp, ExampleError::Steam);
    let sws = MapError::new(m.stripper(), ExampleError::Stripping);
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
        (
            id("BOILER"),
            &boiler as &dyn UnitKernel<Error = ExampleError>,
        ),
        (id("HP"), &hp as &dyn UnitKernel<Error = ExampleError>),
        (id("LP"), &lp as &dyn UnitKernel<Error = ExampleError>),
        (id("SWS"), &sws as &dyn UnitKernel<Error = ExampleError>),
    ]);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: m.reference,
        closure_card: m
            .card("card:site:l0:boiler-stripping@0.1.0")
            .unit_card()
            .clone(),
        units: kernels
            .iter()
            .map(|(id, kernel)| UnitNode {
                id: id.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        links: vec![
            Link {
                outlet: port("BOILER", 0),
                inlet: port("HP", 0),
                tear: false,
            },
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
        feeds: vec![
            port("BOILER", 0),
            port("BOILER", 1),
            port("BOILER", 2),
            port("SWS", 0),
        ],
        products: vec![
            port("BOILER", 1),
            port("BOILER", 2),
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
    let mut feeds: BTreeMap<_, _> = boiler_feeds
        .into_iter()
        .enumerate()
        .map(|(index, stream)| (port("BOILER", index), stream))
        .collect();
    feeds.insert(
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
    );
    let plant = graph.run(
        StepContext {
            step: SimTimeNs(0),
            layout: &m.layout,
            weights: &m.weights,
            feeds: &feeds,
            max_passes: 1,
            meter: &mut Meter(4),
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
        boiler: generated.report,
        oxygen_limited: generated.combustion.report.oxygen_limited,
        hp: hp_run.consumers.into_iter().next().unwrap(),
        lp: lp_run.consumers.into_iter().next().unwrap(),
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
        return Err(
            "expected [methane_umol] [oxygen_umol] [feedwater_umol] [hp_demand_umol]".into(),
        );
    }
    if let Some(v) = args.first() {
        settings.methane_umol = v.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(v) = args.get(1) {
        settings.oxygen_umol = v.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(v) = args.get(2) {
        settings.feedwater_umol = v.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(v) = args.get(3) {
        settings.hp_demand_umol = v.parse::<i64>().map_err(|e| e.to_string())?;
    }
    let result = run_case(settings).map_err(|e| {
        format!(
            "refusal {:?}: {e:?}",
            e.refusal_code_with(ExampleError::refusal_code)
        )
    })?;
    println!(
        "generated_steam_nmol,hp_delivery_nmol,sws_delivery_nmol,liquid_h2s_nmol,liquid_nh3_nmol,stack_co2_nmol,unused_bfw_nmol"
    );
    let water = &result.plant.products[&port("SWS", 0)];
    println!(
        "{},{},{},{},{},{},{}",
        result.boiler.generated_steam_nmol,
        result.hp.delivered_water_nmol,
        result.lp.delivered_water_nmol,
        species_nmol(water, H2S),
        species_nmol(water, NH3),
        species_nmol(&result.plant.products[&port("BOILER", 2)], CO2),
        result.boiler.unused_feedwater_nmol
    );
    eprintln!(
        "lane=synthetic gate_eligible=false release_j={} steam_duty_j={} rejected_heat_j={} residual_j={} receipt={:?}",
        result.boiler.combustion_release_j,
        result.boiler.absorbed_heat_j,
        result.boiler.rejected_heat_j,
        result.plant.receipt.energy.residual_j,
        result.plant.receipt.digest()
    );
    Ok(())
}
