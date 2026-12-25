//! Synthetic PSA tail-gas supply, fuel dispatch, process heating and flaring.
//!
//! **As a picture of a refinery's fuel this is superseded since RC-33.70:** `crude_refinery.rs` burns the gas that its own units make, with measured
//! chimneys. This one stays because it checks the books of what that refinery does not have: a flare, relief gas, and bought gas when its own runs short.
//!
//! Actual PSA tail gas and bounded methane makeup feed a fuel header. Delivered
//! fuel burns with a real air inlet in a process heater; primary surplus mixes
//! with explicit relief gas and burns in a separate flare. Hydrogen product,
//! heated oil, both exhausts and unused makeup are all external products.
//!
//! The supplied lower heating values agree with the shared formation set. They
//! control dispatch; useful process heat comes only from actual fuel/air minus
//! actual flue enthalpy. Both exhausts are prescribed cooled vapor at 300 K;
//! the flare has no positive external heat allowance. Zero fuel therefore does
//! not require an invented firing source. Heat rejection is explicit.
//! Independently rounded material/enthalpy splits can make a declared exhaust
//! state require one extra joule at fine grain. The strict energy model refuses
//! that state instead of supplying the missing heat implicitly.
//!
//! PSA recovery, fuel composition, conversion, calorics and heat recovery are
//! synthetic characterization. No compressor work, ignition, flame temperature,
//! burner stability, steam/IF97, boiler or emissions-compliance verdict is inferred.
//!
//! numbers: invented

#[path = "fuel_utilities/material.rs"]
mod material;
pub use material::{
    C2H6, CH4, CO, CO2, H2, H2S, N2, O2, OIL, PROCESS_HEAT_CAPACITY_J_PER_K, PROCESS_UMOL, SO2,
    WATER,
};
use material::{Fixture, PRESSURE_PA, PSA_PRESSURE_PA, heating_values};

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::fired_heater::{
    FiredHeaterError, FiredHeaterKernel, FiredHeaterOperation, HeatRecoveryFraction,
};
use forl_flowsheet::network::psa::{PsaKernel, PsaKernelError, PsaOperation};
use forl_flowsheet::network::utilities::{
    CombustionKernel, CombustionOperation, FuelGasKernel, UtilitiesKernelError,
};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode,
};
use forl_unitops::fuel_gas::{
    FuelEnergy, FuelGasCard, FuelGasSpecification, HeatingValueConvention,
};
use forl_unitops::psa::{PsaCard, PsaConditions, PsaPurity, PsaRecoveryCurve};
use std::collections::BTreeMap;

pub const SYNGAS_H2_UMOL: i64 = 4_000_000;
pub const SYNGAS_CH4_UMOL: i64 = 1_000_000;
pub const SYNGAS_CO_UMOL: i64 = 500_000;
pub const SYNGAS_CO2_UMOL: i64 = 500_000;
pub const SYNGAS_N2_UMOL: i64 = 100_000;
pub const RELIEF_CH4_UMOL: i64 = 80_000;
pub const RELIEF_C2H6_UMOL: i64 = 10_000;
pub const RELIEF_H2_UMOL: i64 = 10_000;
pub const RELIEF_H2S_UMOL: i64 = 1_000;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub psa_purity_percent: u8,
    pub feed_percent: u32,
    pub makeup_ch4_umol: i64,
    pub burner_oxygen_umol: i64,
    pub requested_heat_j: u64,
    pub fuel_demand_j: u64,
    pub flare_oxygen_umol: i64,
    pub relief_percent: u32,
    /// Regression control for signed material grain; not a CLI position.
    pub psa_methane_carry_nmol: i16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            psa_purity_percent: 99,
            feed_percent: 100,
            makeup_ch4_umol: 1_000_000,
            burner_oxygen_umol: 3_000_000,
            requested_heat_j: 284_000,
            fuel_demand_j: 951_840,
            flare_oxygen_umol: 1_000_000,
            relief_percent: 100,
            psa_methane_carry_nmol: 0,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidSettings,
    Network(NetworkKernelError),
    Psa(PsaKernelError),
    Utilities(UtilitiesKernelError),
    FiredHeater(FiredHeaterError),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSettings => Some(110),
            Self::Network(error) => error.refusal_code(),
            Self::Psa(error) => error.refusal_code(),
            Self::Utilities(error) => error.refusal_code(),
            Self::FiredHeater(error) => error.refusal_code(),
        }
    }
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("fuel-utilities/{kind}-1")).unwrap()
}

pub fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
}

fn link(from: &str, outlet: usize, to: &str, inlet: usize) -> Link {
    Link {
        outlet: port(from, outlet),
        inlet: port(to, inlet),
        tear: false,
    }
}

pub fn air_nitrogen_umol(oxygen_umol: i64) -> i64 {
    oxygen_umol * 79 / 21
}

fn scaled(base: i64, percent: u32) -> i64 {
    base * i64::from(percent) / 100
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

pub fn run_case(settings: Settings) -> Result<FlowsheetResult, RunError<ExampleError>> {
    if !(90..=99).contains(&settings.psa_purity_percent)
        || settings.feed_percent > 400
        || !(0..=5_000_000).contains(&settings.makeup_ch4_umol)
        || !(0..=10_000_000).contains(&settings.burner_oxygen_umol)
        || settings.requested_heat_j > 2_000_000
        || settings.fuel_demand_j > 10_000_000
        || !(0..=10_000_000).contains(&settings.flare_oxygen_umol)
        || settings.relief_percent > 1000
        || !(-999..=999).contains(&settings.psa_methane_carry_nmol)
        || (settings.feed_percent == 0 && settings.psa_methane_carry_nmol != 0)
    {
        return Err(RunError::Kernel {
            unit: id("SITE"),
            source: ExampleError::InvalidSettings,
        });
    }
    let f = Fixture::new();
    let curve = PsaRecoveryCurve::new(
        vec![2_000_000.0, 3_000_000.0],
        vec![
            PsaPurity::new(90, 100).unwrap(),
            PsaPurity::new(99, 100).unwrap(),
        ],
        vec![900_000, 750_000, 900_000, 750_000],
        1_000_000,
    )
    .unwrap();
    let psa_card = PsaCard::new(
        &f.layout,
        H2,
        curve,
        [CH4, CO, CO2, N2]
            .into_iter()
            .map(|component| (component, vec![100_000, 10_000, 100_000, 10_000])),
        Some(30_000_000_000),
    )
    .unwrap();
    let psa = MapError::new(
        PsaKernel::new(
            &f.layout,
            f.card("psa"),
            psa_card,
            &f.weights,
            &f.caloric,
            PsaOperation {
                conditions: PsaConditions {
                    feed_pressure_pa: PSA_PRESSURE_PA,
                    requested_purity: PsaPurity::new(u64::from(settings.psa_purity_percent), 100)
                        .unwrap(),
                },
                temperature_k: 300.0,
                product_pressure_pa: PSA_PRESSURE_PA,
                tail_gas_pressure_pa: PRESSURE_PA,
                // Only independent port-rounding differences can require one J.
                heat_duty_j: [-1, 1],
            },
        )
        .unwrap(),
        ExampleError::Psa,
    );
    let header_card = FuelGasCard::new(
        &f.layout,
        FuelGasSpecification {
            reference: f.reference,
            convention: HeatingValueConvention::Lower,
            heating_values_j_per_mol: heating_values(),
            split_denominator: 1000,
            maximum_primary_nmol: Some(40_000_000_000),
            maximum_makeup_nmol: Some(5_000_000_000),
        },
    )
    .unwrap();
    let header = MapError::new(
        FuelGasKernel::new(
            &f.layout,
            f.card("fuel-gas"),
            header_card,
            FuelEnergy {
                reference: f.reference,
                convention: HeatingValueConvention::Lower,
                nanojoules: i128::from(settings.fuel_demand_j) * 1_000_000_000,
            },
        )
        .unwrap(),
        ExampleError::Utilities,
    );
    let heater = MapError::new(
        FiredHeaterKernel::new(
            &f.layout,
            f.card("fired-heater"),
            f.combustion("fired-heater", 1, 1),
            &f.weights,
            &f.caloric,
            FiredHeaterOperation {
                combustion_temperature_k: 1200.0,
                flue_temperature_k: 300.0,
                pressure_pa: PRESSURE_PA,
                process_phase: CaloricPhase::Liquid,
                process_temperature_k: [300.0, 900.0],
                requested_heat_j: settings.requested_heat_j,
                maximum_absorbed_heat_j: 1_000_000,
                recovery: HeatRecoveryFraction {
                    numerator: 3,
                    denominator: 4,
                },
                maximum_rejected_heat_j: 100_000_000,
                temperature_iterations: 96,
            },
        )
        .unwrap(),
        ExampleError::FiredHeater,
    );
    let relief = MapError::new(
        Mixer::new(f.mixer_card(), 2).unwrap(),
        ExampleError::Network,
    );
    let flare = MapError::new(
        CombustionKernel::new(
            &f.layout,
            f.card("flare"),
            f.combustion("flare", 98, 100),
            &f.weights,
            &f.caloric,
            CombustionOperation {
                temperature_k: 300.0,
                pressure_pa: PRESSURE_PA,
                heat_duty_j: [-100_000_000, 0],
            },
        )
        .unwrap(),
        ExampleError::Utilities,
    );
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
        (id("PSA"), &psa as &dyn UnitKernel<Error = ExampleError>),
        (
            id("HEADER"),
            &header as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("HEATER"),
            &heater as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("RELIEF"),
            &relief as &dyn UnitKernel<Error = ExampleError>,
        ),
        (id("FLARE"), &flare as &dyn UnitKernel<Error = ExampleError>),
    ]);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: f.reference,
        closure_card: f.card("closure").unit_card().clone(),
        units: kernels
            .iter()
            .map(|(unit, kernel)| UnitNode {
                id: unit.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        links: vec![
            link("PSA", 1, "HEADER", 0),
            link("HEADER", 0, "HEATER", 1),
            link("HEADER", 1, "RELIEF", 0),
            link("RELIEF", 0, "FLARE", 0),
        ],
        feeds: vec![
            port("PSA", 0),
            port("HEADER", 1),
            port("HEATER", 0),
            port("HEATER", 2),
            port("RELIEF", 1),
            port("FLARE", 1),
        ],
        products: vec![
            port("PSA", 0),
            port("HEADER", 2),
            port("HEATER", 0),
            port("HEATER", 1),
            port("FLARE", 0),
        ],
    })
    .unwrap();
    let gas =
        |rows: &[(ComponentIx, i64, i16)]| f.stream(rows, 300.0, PRESSURE_PA, CaloricPhase::Vapor);
    let air = |oxygen_umol| {
        gas(&[
            (O2, oxygen_umol, 0),
            (N2, air_nitrogen_umol(oxygen_umol), 0),
        ])
    };
    let feeds = BTreeMap::from([
        (
            port("PSA", 0),
            f.stream(
                &[
                    (H2, scaled(SYNGAS_H2_UMOL, settings.feed_percent), 0),
                    (
                        CH4,
                        scaled(SYNGAS_CH4_UMOL, settings.feed_percent),
                        settings.psa_methane_carry_nmol,
                    ),
                    (CO, scaled(SYNGAS_CO_UMOL, settings.feed_percent), 0),
                    (CO2, scaled(SYNGAS_CO2_UMOL, settings.feed_percent), 0),
                    (N2, scaled(SYNGAS_N2_UMOL, settings.feed_percent), 0),
                ],
                300.0,
                PSA_PRESSURE_PA,
                CaloricPhase::Vapor,
            ),
        ),
        (
            port("HEADER", 1),
            gas(&[(CH4, settings.makeup_ch4_umol, 0)]),
        ),
        (
            port("HEATER", 0),
            f.stream(
                &[(OIL, PROCESS_UMOL, 0)],
                300.0,
                PRESSURE_PA,
                CaloricPhase::Liquid,
            ),
        ),
        (port("HEATER", 2), air(settings.burner_oxygen_umol)),
        (
            port("RELIEF", 1),
            gas(&[
                (CH4, scaled(RELIEF_CH4_UMOL, settings.relief_percent), 0),
                (C2H6, scaled(RELIEF_C2H6_UMOL, settings.relief_percent), 0),
                (H2, scaled(RELIEF_H2_UMOL, settings.relief_percent), 0),
                (H2S, scaled(RELIEF_H2S_UMOL, settings.relief_percent), 0),
            ]),
        ),
        (port("FLARE", 1), air(settings.flare_oxygen_umol)),
    ]);
    let mut meter = Meter(kernels.len() as u64);
    graph.run(
        StepContext {
            step: SimTimeNs(0),
            layout: &f.layout,
            weights: &f.weights,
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
    )
}

pub fn species_nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        _ => panic!("defined-species fixture"),
    }
}

/// Admitted fuel-stream heating value; neither process oil nor heat is added.
pub fn fuel_energy_nanojoules(stream: &ProcessStream) -> i128 {
    heating_values()
        .iter()
        .map(|(component, heat)| species_nmol(stream, *component) * i128::from(*heat))
        .sum()
}

pub fn absorbed_heat_j(result: &FlowsheetResult) -> i64 {
    // Process enters at 300 K with zero formation enthalpy in this fixture.
    result.products[&port("HEATER", 0)]
        .flow_enthalpy_on(result.receipt.energy.reference)
        .unwrap()
}

pub fn process_temperature_k(result: &FlowsheetResult) -> f64 {
    300.0 + absorbed_heat_j(result) as f64 / PROCESS_HEAT_CAPACITY_J_PER_K
}

/// C/H/O/N/S atom amounts, used only to present actual external products.
pub fn product_atoms(stream: &ProcessStream) -> [i128; 5] {
    let n = |component| species_nmol(stream, component);
    [
        n(CH4) + 2 * n(C2H6) + n(CO) + n(CO2) + 10 * n(OIL),
        2 * n(H2) + 4 * n(CH4) + 6 * n(C2H6) + 2 * n(H2S) + 2 * n(WATER) + 22 * n(OIL),
        2 * n(O2) + n(CO) + 2 * n(CO2) + n(WATER) + 2 * n(SO2),
        2 * n(N2),
        n(H2S) + n(SO2),
    ]
}

fn main() -> Result<(), String> {
    let mut settings = Settings::default();
    let mut args = std::env::args().skip(1);
    if let Some(value) = args.next() {
        settings.psa_purity_percent = value.parse::<u8>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.feed_percent = value.parse::<u32>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.makeup_ch4_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.burner_oxygen_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.requested_heat_j = value.parse::<u64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.fuel_demand_j = value.parse::<u64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.flare_oxygen_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.relief_percent = value.parse::<u32>().map_err(|e| e.to_string())?;
    }
    if args.next().is_some() {
        return Err("expected psa_purity_percent, feed_percent, makeup_ch4_umol, burner_oxygen_umol, requested_heat_j, fuel_demand_j, flare_oxygen_umol, relief_percent".into());
    }
    let result = run_case(settings).map_err(|error| {
        format!(
            "refusal {:?}: {error:?}",
            error.refusal_code_with(ExampleError::refusal_code),
        )
    })?;
    let delivered = &result.units[&id("HEADER")].outlets[0];
    let hydrogen = &result.products[&port("PSA", 0)];
    let flare = &result.products[&port("FLARE", 0)];
    let burner = &result.products[&port("HEATER", 1)];
    let supplied_fuel = fuel_energy_nanojoules(delivered);
    let unserved = (i128::from(settings.fuel_demand_j) * 1_000_000_000 - supplied_fuel).max(0);
    let makeup_used = 1000 * i128::from(settings.makeup_ch4_umol)
        - species_nmol(&result.products[&port("HEADER", 2)], CH4);
    let totals = result
        .products
        .values()
        .fold([0i128; 5], |mut sum, stream| {
            for (total, amount) in sum.iter_mut().zip(product_atoms(stream)) {
                *total += amount;
            }
            sum
        });
    println!(
        "psa_purity_percent,feed_percent,makeup_used_ch4_nmol,hydrogen_product_nmol,delivered_fuel_nj,unserved_fuel_nj,absorbed_heat_j,unserved_heat_j,process_temperature_k,burner_co2_nmol,burner_unburned_ch4_nmol,flare_co2_nmol,flare_unburned_ch4_nmol,flare_so2_nmol,flare_h2s_nmol,external_carbon_nmol,external_hydrogen_nmol,external_oxygen_nmol,external_nitrogen_nmol,external_sulfur_nmol,net_heat_into_plant_j,plant_energy_residual_j"
    );
    println!(
        "{},{},{},{},{},{},{},{},{:.6},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        settings.psa_purity_percent,
        settings.feed_percent,
        makeup_used,
        species_nmol(hydrogen, H2),
        supplied_fuel,
        unserved,
        absorbed_heat_j(&result),
        i128::from(settings.requested_heat_j) - i128::from(absorbed_heat_j(&result)),
        process_temperature_k(&result),
        species_nmol(burner, CO2),
        species_nmol(burner, CH4),
        species_nmol(flare, CO2),
        species_nmol(flare, CH4),
        species_nmol(flare, SO2),
        species_nmol(flare, H2S),
        totals[0],
        totals[1],
        totals[2],
        totals[3],
        totals[4],
        result.receipt.energy.heat_into_plant_j,
        result.receipt.energy.residual_j,
    );
    eprintln!(
        "lane=synthetic gate_eligible=false cooled_exhaust_k=300 complete_receipt={:?}",
        result.receipt.digest()
    );
    Ok(())
}
