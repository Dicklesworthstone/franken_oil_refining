//! Coupled synthetic sour-water, sulfur-recovery and regenerating-amine network.
//!
//! Real SWS steam strips H2S/NH3 into the furnace and Claus train. Actual reducing
//! H2 then bounds TGTU hydrogenation. A prescribed water knockout feeds an amine
//! absorber whose rich solvent enters a direct-steam regenerator. Half of its
//! actual lean product returns through a graph tear; half is purged. Fresh MEA
//! and water makeup supplies this circulation, so recycle guesses are not an
//! additional external material source. Recovered wet acid gas is exported by
//! default. An optional split returns actual wet acid through a second graph
//! tear to the furnace feed; only the unreturned fraction remains an export.
//! Furnace oxygen is a separate actual feed control. Returning acid increases
//! furnace and absorber loading; unchanged air can increase stack sulfur even
//! while elemental recovery rises. No automatic air supply or trim is inferred.
//!
//! Fixed conversion, steam, solvent and caloric cards are synthetic. Quench
//! routes water to liquid and every other admitted component to gas; it does
//! not calculate acid dissolution. The contactor absorbs H2S only. Unreduced
//! SO2 and other declared gas spectators remain in its gas outlet and reach
//! the real-air incinerator. Regenerator steam leaves with recovered acid gas.
//! No electrolyte, pressure-drop, boiler, condenser, indirect-reboiler,
//! adiabatic-flame or permit-compliance performance is inferred.
//!
//! numbers: invented

#[path = "sulfur_treatment/material.rs"]
mod material;
pub use material::{CH4, CO, CO2, H2, H2S, MEA, N2, NH3, O2, SO2, SULFUR, WATER};
use material::{DUTY_J, Fixture, PRESSURE_PA};

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::amine::{AmineKernel, AmineKernelError, AmineOperation};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::stripping::{
    AmineRegeneratorKernel, StrippingKernelError, StrippingOperation, SwsKernel,
};
use forl_flowsheet::network::sulfur::{
    ClausKernel, ClausOperation, OxidationKernel, OxidationOperation, SulfurKernelError,
    TgtuKernel, TgtuOperation,
};
use forl_flowsheet::network::thermal::{
    PtFlashSettings, ThermalFlashKernel, ThermalFlashModel, ThermalKernelError,
};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode,
};
use forl_unitops::amine::{AmineCard, AmineSpecification, LoadingLimit};
use forl_unitops::amine_regenerator::{
    AmineRegeneratorCard, AmineRegeneratorSpecification, SteamRequirement,
};
use forl_unitops::oxidation::{
    OxidationCard, OxidationDomain, OxidationFuel, OxidationSpecies, OxidationTarget,
};
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
use forl_unitops::sru::{ClausStageCard, ClausTrainCard, SruSpecies};
use forl_unitops::sws::{SwsCard, SwsRecoveryPoint, SwsSpecies, SwsSpecification};
use forl_unitops::tgtu::{TgtuCard, TgtuDomain, TgtuReaction, TgtuSpecies, TgtuTarget};
use std::collections::BTreeMap;

pub const SOUR_H2S_UMOL: i64 = 6_000_000;
pub const SOUR_NH3_UMOL: i64 = 120_000;
pub const SOUR_WATER_UMOL: i64 = 30_000_000;
pub const FURNACE_OXYGEN_UMOL: i64 = 3_090_000;
pub const STACK_OXYGEN_UMOL: i64 = 9_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub hydrogen_umol: i64,
    pub regenerator_steam_umol: i64,
    /// Fresh MEA, with ten water molecules per MEA. The fixed half-recycle
    /// produces twice this active-amine circulation at the accepted steady state.
    pub fresh_amine_umol: i64,
    pub sws_steam_umol: i64,
    pub sour_h2s_carry_nmol: i16,
    pub max_passes: u32,
    /// Actual wet regenerator product returned to the furnace front, 0..=100.
    /// Zero preserves the original export-only graph and its single tear.
    pub acid_recycle_percent: u8,
    /// Actual O2 inventory, accompanied by the declared air nitrogen ratio.
    /// This is an independent control, not an automatic response to recycle.
    pub furnace_oxygen_umol: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hydrogen_umol: 300_000,
            regenerator_steam_umol: 1_000_000,
            fresh_amine_umol: 200_000,
            sws_steam_umol: 6_000_000,
            sour_h2s_carry_nmol: 0,
            max_passes: 256,
            acid_recycle_percent: 0,
            furnace_oxygen_umol: FURNACE_OXYGEN_UMOL,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidSettings,
    Network(NetworkKernelError),
    Sulfur(SulfurKernelError),
    Stripping(StrippingKernelError),
    Amine(AmineKernelError),
    Thermal(ThermalKernelError),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSettings => Some(110),
            Self::Network(error) => error.refusal_code(),
            Self::Sulfur(error) => error.refusal_code(),
            Self::Stripping(error) => error.refusal_code(),
            Self::Amine(error) => error.refusal_code(),
            Self::Thermal(error) => error.refusal_code(),
        }
    }
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("sulfur-treatment/{kind}-1")).unwrap()
}

pub fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
}

pub fn acid_export_port(settings: Settings) -> Port {
    port(
        if settings.acid_recycle_percent == 0 {
            "REGEN"
        } else {
            "ACIDSPLIT"
        },
        1,
    )
}

fn link(from: &str, outlet: usize, to: &str, inlet: usize) -> Link {
    Link {
        outlet: port(from, outlet),
        inlet: port(to, inlet),
        tear: false,
    }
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

pub fn air_nitrogen_umol(oxygen_umol: i64) -> i64 {
    oxygen_umol * 79 / 21
}

pub fn run_case(settings: Settings) -> Result<FlowsheetResult, RunError<ExampleError>> {
    if !(0..=2_000_000).contains(&settings.hydrogen_umol)
        || !(0..=10_000_000).contains(&settings.regenerator_steam_umol)
        || !(0..=5_000_000).contains(&settings.fresh_amine_umol)
        || !(0..=30_000_000).contains(&settings.sws_steam_umol)
        || !(-999..=999).contains(&settings.sour_h2s_carry_nmol)
        || !(1..=1024).contains(&settings.max_passes)
        || settings.acid_recycle_percent > 100
        || !(0..=10_000_000).contains(&settings.furnace_oxygen_umol)
    {
        return Err(RunError::Kernel {
            unit: id("SITE"),
            source: ExampleError::InvalidSettings,
        });
    }
    let f = Fixture::new();
    let sws_material = SwsCard::new(
        &f.layout,
        SwsSpecification {
            species: SwsSpecies {
                water: WATER,
                hydrogen_sulfide: H2S,
                ammonia: NH3,
            },
            liquid_inerts: Default::default(),
            temperature_k: 400.0,
            pressure_pa: PRESSURE_PA,
            recovery_points: [
                (0.0, 0.0, 0.0),
                (0.1, 0.8, 0.5),
                (0.2, 1.0, 1.0),
                (1.0, 1.0, 1.0),
            ]
            .map(
                |(steam_to_water_molar_ratio, hydrogen_sulfide_recovery, ammonia_recovery)| {
                    SwsRecoveryPoint {
                        steam_to_water_molar_ratio,
                        hydrogen_sulfide_recovery,
                        ammonia_recovery,
                    }
                },
            )
            .into(),
            recovery_denominator: 1_000_000,
            maximum_sour_feed_nmol: Some(40_000_000_000),
            maximum_steam_nmol: Some(30_000_000_000),
        },
    )
    .unwrap();
    let stripping_operation = StrippingOperation {
        temperature_k: 400.0,
        pressure_pa: PRESSURE_PA,
        heat_duty_j: DUTY_J,
    };
    let sws = MapError::new(
        SwsKernel::new(
            &f.layout,
            f.card("sws"),
            sws_material,
            &f.weights,
            &f.caloric,
            stripping_operation,
        )
        .unwrap(),
        ExampleError::Stripping,
    );

    let oxidation_species = OxidationSpecies {
        hydrogen_sulfide: H2S,
        sulfur_dioxide: SO2,
        sulfur: SULFUR,
        oxygen: O2,
        water: WATER,
        hydrogen: H2,
        carbon_monoxide: CO,
        carbon_dioxide: CO2,
        methane: CH4,
        nitrogen: N2,
        ammonia: Some(NH3),
    };
    let oxidation = |service| {
        let source = f.card(service);
        let material = OxidationCard::new(
            source.unit_card().clone(),
            &f.layout,
            oxidation_species,
            [],
            [
                OxidationFuel::Ammonia,
                OxidationFuel::Hydrogen,
                OxidationFuel::CarbonMonoxide,
                OxidationFuel::Methane,
                OxidationFuel::HydrogenSulfide,
                OxidationFuel::Sulfur,
            ]
            .map(|fuel| OxidationTarget {
                fuel,
                numerator: 1,
                denominator: 1,
            })
            .into(),
            OxidationDomain {
                temperature_k: [400.0, 1800.0],
                ammonia_destruction_temperature_k: 1523.15,
                maximum_feed_nmol: None,
            },
        )
        .unwrap();
        MapError::new(
            OxidationKernel::new(
                &f.layout,
                source,
                material,
                &f.weights,
                &f.caloric,
                OxidationOperation {
                    temperature_k: 1600.0,
                    pressure_pa: PRESSURE_PA,
                    heat_duty_j: DUTY_J,
                },
            )
            .unwrap(),
            ExampleError::Sulfur,
        )
    };
    let furnace = oxidation("sru-furnace");
    let incinerator = oxidation("sru-incinerator");
    let source = f.card("sru-claus");
    let claus_material = ClausTrainCard::new(
        source.unit_card().clone(),
        &f.layout,
        SruSpecies {
            hydrogen_sulfide: H2S,
            sulfur_dioxide: SO2,
            water: WATER,
            elemental_sulfur: SULFUR,
        },
        [NH3, O2, N2, CO2, H2, CO, CH4],
        [(1300.0, 0.65), (650.0, 0.70), (600.0, 0.70)]
            .map(|(temperature_k, maximum_conversion)| ClausStageCard {
                temperature_k,
                maximum_conversion,
                ratio_penalty: 0.08,
                sulfur_dew_point_k: 500.0,
                dew_margin_k: 20.0,
            })
            .into(),
        7_000_000_000,
    )
    .unwrap();
    let claus = MapError::new(
        ClausKernel::new(
            &f.layout,
            source,
            claus_material,
            &f.weights,
            &f.caloric,
            ClausOperation {
                tail_gas_temperature_k: 600.0,
                sulfur_temperature_k: 450.0,
                pressure_pa: PRESSURE_PA,
                heat_duty_j: DUTY_J,
            },
        )
        .unwrap(),
        ExampleError::Sulfur,
    );

    let source = f.card("tgtu");
    let tgtu_material = TgtuCard::new(
        source.unit_card().clone(),
        &f.layout,
        TgtuSpecies {
            hydrogen_sulfide: H2S,
            sulfur_dioxide: SO2,
            sulfur: SULFUR,
            hydrogen: H2,
            water: WATER,
            carbon_dioxide: CO2,
            carbonyl_sulfide: None,
            carbon_disulfide: None,
        },
        [NH3, O2, N2, CO, CH4],
        [
            TgtuReaction::SulfurDioxideHydrogenation,
            TgtuReaction::SulfurHydrogenation,
        ]
        .map(|reaction| TgtuTarget {
            reaction,
            numerator: 1,
            denominator: 1,
        })
        .into(),
        TgtuDomain {
            temperature_k: [500.0, 750.0],
            maximum_feed_nmol: None,
        },
    )
    .unwrap();
    let tgtu = MapError::new(
        TgtuKernel::new(
            &f.layout,
            source,
            tgtu_material,
            &f.weights,
            &f.caloric,
            TgtuOperation {
                temperature_k: 600.0,
                pressure_pa: PRESSURE_PA,
                heat_duty_j: DUTY_J,
            },
        )
        .unwrap(),
        ExampleError::Sulfur,
    );

    let quench = MapError::new(
        ThermalFlashKernel::pt(
            f.card("quench"),
            &f.layout,
            ThermalFlashModel {
                weights: &f.weights,
                caloric: &f.caloric,
                bindings: f
                    .layout
                    .slots()
                    .iter()
                    .map(|(component, _)| {
                        (
                            *component,
                            FlashBinding::Bypass(if *component == WATER {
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
                    temperature_k: 350.0,
                    pressure_pa: PRESSURE_PA,
                    beta_tolerance: 1e-12,
                    iterations: 80,
                    recovery_denominator: 1_000_000,
                },
                minimum_heat_into_unit_j: DUTY_J[0],
                maximum_heat_into_unit_j: DUTY_J[1],
            },
        )
        .unwrap(),
        ExampleError::Thermal,
    );

    let absorber_material = AmineCard::new(
        &f.layout,
        AmineSpecification {
            amine: MEA,
            temperature_k: 350.0,
            pressure_pa: PRESSURE_PA,
            acid_equilibria: BTreeMap::from([(H2S, 0.001)]),
            gas_carriers: [SO2, SULFUR, NH3, O2, N2, CO2, H2, CO, CH4].into(),
            liquid_carriers: [WATER].into(),
            theoretical_stages: 3,
            maximum_loading: LoadingLimit {
                acid_parts: 45,
                amine_parts: 100,
            },
        },
    )
    .unwrap();
    let absorber = MapError::new(
        AmineKernel::new(
            &f.layout,
            f.card("amine"),
            absorber_material,
            &f.weights,
            &f.caloric,
            AmineOperation {
                temperature_k: 350.0,
                pressure_pa: PRESSURE_PA,
                heat_duty_j: DUTY_J,
            },
        )
        .unwrap(),
        ExampleError::Amine,
    );
    let regeneration_material = AmineRegeneratorCard::new(
        &f.layout,
        AmineRegeneratorSpecification {
            amine: MEA,
            water: WATER,
            acid_targets: BTreeMap::from([(
                H2S,
                LoadingLimit {
                    acid_parts: 1,
                    amine_parts: 100,
                },
            )]),
            liquid_carriers: Default::default(),
            steam_requirement: SteamRequirement {
                steam_parts: 2,
                amine_parts: 1,
            },
            temperature_k: 400.0,
            pressure_pa: PRESSURE_PA,
            maximum_amine_nmol: 20_000_000_000,
            maximum_steam_nmol: 10_000_000_000,
        },
    )
    .unwrap();
    let regenerator = MapError::new(
        AmineRegeneratorKernel::new(
            &f.layout,
            f.card("amine-regeneration"),
            regeneration_material,
            &f.weights,
            &f.caloric,
            stripping_operation,
        )
        .unwrap(),
        ExampleError::Stripping,
    );
    let lean_split = MapError::new(
        ExactSplitter::new(f.l0_card("lean-split"), vec![1, 1]).unwrap(),
        ExampleError::Network,
    );
    let mixer = |service| {
        MapError::new(
            Mixer::new(f.l0_card(service), 2).unwrap(),
            ExampleError::Network,
        )
    };
    let furnace_air = mixer("furnace-air");
    let hydrogen = mixer("hydrogen-header");
    let solvent = mixer("solvent-makeup");
    let stack_air = mixer("incinerator-air");
    let acid_mix = (settings.acid_recycle_percent != 0).then(|| mixer("acid-return-mix"));
    let acid_split = (settings.acid_recycle_percent != 0).then(|| {
        MapError::new(
            ExactSplitter::new(
                f.l0_card("acid-return-split"),
                vec![
                    u64::from(settings.acid_recycle_percent),
                    u64::from(100 - settings.acid_recycle_percent),
                ],
            )
            .unwrap(),
            ExampleError::Network,
        )
    });

    let mut kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
        (id("SWS"), &sws as &dyn UnitKernel<Error = ExampleError>),
        (
            id("AIR"),
            &furnace_air as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("FURNACE"),
            &furnace as &dyn UnitKernel<Error = ExampleError>,
        ),
        (id("CLAUS"), &claus as &dyn UnitKernel<Error = ExampleError>),
        (
            id("HYDROGEN"),
            &hydrogen as &dyn UnitKernel<Error = ExampleError>,
        ),
        (id("TGTU"), &tgtu as &dyn UnitKernel<Error = ExampleError>),
        (
            id("QUENCH"),
            &quench as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("SOLVENT"),
            &solvent as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("AMINE"),
            &absorber as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("REGEN"),
            &regenerator as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("SPLIT"),
            &lean_split as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("STACKAIR"),
            &stack_air as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("INCINERATOR"),
            &incinerator as &dyn UnitKernel<Error = ExampleError>,
        ),
    ]);
    if let (Some(mix), Some(split)) = (&acid_mix, &acid_split) {
        kernels.insert(id("ACIDMIX"), mix);
        kernels.insert(id("ACIDSPLIT"), split);
    }
    let mut recycle = link("SPLIT", 0, "SOLVENT", 1);
    recycle.tear = true;
    let mut links = vec![
        link("AIR", 0, "FURNACE", 0),
        link("FURNACE", 0, "CLAUS", 0),
        link("CLAUS", 0, "HYDROGEN", 0),
        link("HYDROGEN", 0, "TGTU", 0),
        link("TGTU", 0, "QUENCH", 0),
        link("QUENCH", 1, "AMINE", 0),
        link("SOLVENT", 0, "AMINE", 1),
        link("AMINE", 1, "REGEN", 0),
        link("REGEN", 0, "SPLIT", 0),
        recycle,
        link("AMINE", 0, "STACKAIR", 0),
        link("STACKAIR", 0, "INCINERATOR", 0),
    ];
    if settings.acid_recycle_percent == 0 {
        links.push(link("SWS", 1, "AIR", 0));
    } else {
        let mut acid_recycle = link("ACIDSPLIT", 0, "ACIDMIX", 1);
        acid_recycle.tear = true;
        links.extend([
            link("SWS", 1, "ACIDMIX", 0),
            link("ACIDMIX", 0, "AIR", 0),
            link("REGEN", 1, "ACIDSPLIT", 0),
            acid_recycle,
        ]);
    }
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
        links,
        feeds: vec![
            port("SWS", 0),
            port("SWS", 1),
            port("AIR", 1),
            port("HYDROGEN", 1),
            port("SOLVENT", 0),
            port("REGEN", 1),
            port("STACKAIR", 1),
        ],
        products: vec![
            port("SWS", 0),
            port("CLAUS", 1),
            port("QUENCH", 0),
            acid_export_port(settings),
            port("SPLIT", 1),
            port("INCINERATOR", 0),
        ],
    })
    .unwrap();
    let air = |oxygen_umol| {
        f.stream(
            &[
                (O2, oxygen_umol, 0),
                (N2, air_nitrogen_umol(oxygen_umol), 0),
            ],
            300.0,
            CaloricPhase::Vapor,
        )
    };
    let feeds = BTreeMap::from([
        (
            port("SWS", 0),
            f.stream(
                &[
                    (H2S, SOUR_H2S_UMOL, settings.sour_h2s_carry_nmol),
                    (NH3, SOUR_NH3_UMOL, 0),
                    (WATER, SOUR_WATER_UMOL, 0),
                ],
                350.0,
                CaloricPhase::Liquid,
            ),
        ),
        (
            port("SWS", 1),
            f.stream(
                &[(WATER, settings.sws_steam_umol, 0)],
                400.0,
                CaloricPhase::Vapor,
            ),
        ),
        (port("AIR", 1), air(settings.furnace_oxygen_umol)),
        (
            port("HYDROGEN", 1),
            f.stream(
                &[(H2, settings.hydrogen_umol, 0)],
                300.0,
                CaloricPhase::Vapor,
            ),
        ),
        (
            port("SOLVENT", 0),
            f.stream(
                &[
                    (MEA, settings.fresh_amine_umol, 0),
                    (WATER, 10 * settings.fresh_amine_umol, 0),
                ],
                350.0,
                CaloricPhase::Liquid,
            ),
        ),
        (
            port("REGEN", 1),
            f.stream(
                &[(WATER, settings.regenerator_steam_umol, 0)],
                400.0,
                CaloricPhase::Vapor,
            ),
        ),
        (port("STACKAIR", 1), air(STACK_OXYGEN_UMOL)),
    ]);
    let mut tears =
        BTreeMap::from([(port("SPLIT", 0), f.stream(&[], 400.0, CaloricPhase::Liquid))]);
    if settings.acid_recycle_percent != 0 {
        tears.insert(
            port("ACIDSPLIT", 0),
            f.stream(&[], 400.0, CaloricPhase::Vapor),
        );
    }
    let state = FlowsheetState {
        holdups: BTreeMap::new(),
        tears,
    };
    let mut meter = Meter(kernels.len() as u64 * u64::from(settings.max_passes));
    graph.run(
        StepContext {
            step: SimTimeNs(0),
            layout: &f.layout,
            weights: &f.weights,
            feeds: &feeds,
            max_passes: settings.max_passes,
            meter: &mut meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        },
        &state,
        &kernels,
    )
}

pub fn species_nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("expected a defined species"),
    }
}

pub fn sulfur_nmol(stream: &ProcessStream) -> i128 {
    species_nmol(stream, H2S) + species_nmol(stream, SO2) + species_nmol(stream, SULFUR)
}

fn main() -> Result<(), String> {
    let mut settings = Settings::default();
    let mut args = std::env::args().skip(1);
    if let Some(value) = args.next() {
        settings.hydrogen_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.regenerator_steam_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.fresh_amine_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.sws_steam_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.max_passes = value.parse::<u32>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.acid_recycle_percent = value.parse::<u8>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.furnace_oxygen_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if args.next().is_some() {
        return Err("expected hydrogen_umol, regenerator_steam_umol, fresh_amine_umol, sws_steam_umol, max_passes, acid_recycle_percent, furnace_oxygen_umol".into());
    }
    let result = run_case(settings).map_err(|error| {
        format!(
            "refusal {:?}: {error:?}",
            error.refusal_code_with(ExampleError::refusal_code),
        )
    })?;
    let stack = &result.products[&port("INCINERATOR", 0)];
    let water = &result.products[&port("SWS", 0)];
    let acid = &result.products[&acid_export_port(settings)];
    let purge = &result.products[&port("SPLIT", 1)];
    let circulation = &result.units[&id("SOLVENT")].outlets[0];
    let hydrogen_consumed = 1000 * i128::from(settings.hydrogen_umol)
        - species_nmol(&result.units[&id("TGTU")].outlets[0], H2);
    let sulfur_out: i128 = result.products.values().map(sulfur_nmol).sum();
    let sulfur_in = 1000 * i128::from(SOUR_H2S_UMOL) + i128::from(settings.sour_h2s_carry_nmol);
    let nitrogen_in = 1000
        * i128::from(
            SOUR_NH3_UMOL
                + settings.fresh_amine_umol
                + 2 * (air_nitrogen_umol(settings.furnace_oxygen_umol)
                    + air_nitrogen_umol(STACK_OXYGEN_UMOL)),
        );
    let nitrogen_out: i128 = result
        .products
        .values()
        .map(|stream| {
            species_nmol(stream, NH3) + 2 * species_nmol(stream, N2) + species_nmol(stream, MEA)
        })
        .sum();
    let returned = result
        .units
        .get(&id("ACIDSPLIT"))
        .map(|unit| &unit.outlets[0]);
    println!(
        "hydrogen_umol,regenerator_steam_umol,fresh_amine_umol,sws_steam_umol,recycle_passes,actual_amine_circulation_nmol,tgtu_hydrogen_consumed_nmol,recovered_sulfur_nmol,recovered_acid_sulfur_nmol,stack_so2_nmol,stack_unoxidized_sulfur_nmol,wastewater_h2s_nmol,wastewater_nh3_nmol,solvent_purge_sulfur_nmol,sulfur_residual_nmol,nitrogen_residual_nmol,net_heat_j,plant_energy_residual_j,acid_recycle_percent,furnace_oxygen_umol,returned_acid_sulfur_nmol,returned_acid_water_nmol"
    );
    println!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        settings.hydrogen_umol,
        settings.regenerator_steam_umol,
        settings.fresh_amine_umol,
        settings.sws_steam_umol,
        result.receipt.passes,
        species_nmol(circulation, MEA),
        hydrogen_consumed,
        species_nmol(&result.products[&port("CLAUS", 1)], SULFUR),
        sulfur_nmol(acid),
        species_nmol(stack, SO2),
        species_nmol(stack, H2S) + species_nmol(stack, SULFUR),
        species_nmol(water, H2S),
        species_nmol(water, NH3),
        sulfur_nmol(purge),
        sulfur_in - sulfur_out,
        nitrogen_in - nitrogen_out,
        result.receipt.energy.heat_into_plant_j,
        result.receipt.energy.residual_j,
        settings.acid_recycle_percent,
        settings.furnace_oxygen_umol,
        returned.map_or(0, sulfur_nmol),
        returned.map_or(0, |stream| species_nmol(stream, WATER)),
    );
    eprintln!(
        "lane=synthetic gate_eligible=false complete_receipt={:?}",
        result.receipt.digest()
    );
    Ok(())
}
