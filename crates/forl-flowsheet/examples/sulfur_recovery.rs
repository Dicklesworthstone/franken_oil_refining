//! Synthetic acid-gas furnace, Claus recovery and incinerator (§18.7–§18.8).
//!
//! Actual oxygen and nitrogen enter through two explicit air mixers. The
//! furnace's oxygen supply sets the H2S/SO2 ratio seen by three characterized
//! Claus stages. Recovered liquid sulfur and the final stack are the only
//! external products. Oxygen shortage and sub-reaction-grain sulfur remain
//! visible in the stack; neither is silently replaced by an SO2 estimate.
//!
//! All conversion and caloric coefficients are invented development fixtures.
//! Reaction extents use the common whole-micromole contract; signed nanomole
//! carries are conserved. Stage temperatures are prescribed card points, and
//! the adapters report bounded signed duties on one caloric reference. This
//! example does not model TGTU recycle, SWS, amine regeneration, combustion
//! kinetics, NOx chemistry, adiabatic flame temperature or permit compliance.
//!
//! numbers: invented

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::sulfur::{
    ClausKernel, ClausOperation, OxidationKernel, OxidationOperation, SulfurKernelError,
};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode,
};
use forl_unitops::oxidation::{
    OxidationCard, OxidationDomain, OxidationFuel, OxidationSpecies, OxidationTarget,
};
use forl_unitops::sru::{ClausStageCard, ClausTrainCard, SruSpecies};
use std::collections::BTreeMap;

pub const H2S: ComponentIx = ComponentIx(0);
pub const SO2: ComponentIx = ComponentIx(1);
pub const SULFUR: ComponentIx = ComponentIx(2);
pub const NH3: ComponentIx = ComponentIx(3);
pub const WATER: ComponentIx = ComponentIx(4);
pub const O2: ComponentIx = ComponentIx(5);
pub const N2: ComponentIx = ComponentIx(6);
pub const CO2: ComponentIx = ComponentIx(7);
pub const H2: ComponentIx = ComponentIx(8);
pub const CO: ComponentIx = ComponentIx(9);
pub const CH4: ComponentIx = ComponentIx(10);
pub const PRESSURE_PA: f64 = 150_000.0;
pub const STACK_TEMPERATURE_K: f64 = 1600.0;
pub const SULFUR_TEMPERATURE_K: f64 = 450.0;

// Component, reference liquid enthalpy J/kg, cp J/(kg K), latent J/kg.
const CALORIC_DATA: [(ComponentIx, f64, f64, f64); 11] = [
    (H2S, -1_000_000.0, 1200.0, 0.0),
    (SO2, -4_000_000.0, 800.0, 0.0),
    (SULFUR, 0.0, 700.0, 50_000.0),
    (NH3, -2_000_000.0, 2100.0, 0.0),
    (WATER, -16_000_000.0, 4000.0, 2_400_000.0),
    (O2, 0.0, 910.0, 0.0),
    (N2, 0.0, 1000.0, 0.0),
    (CO2, -9_000_000.0, 900.0, 0.0),
    (H2, 0.0, 14_000.0, 0.0),
    (CO, -4_000_000.0, 1000.0, 0.0),
    (CH4, -4_000_000.0, 2500.0, 0.0),
];

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub acid_h2s_umol: i64,
    pub h2s_carry_nmol: i16,
    pub furnace_oxygen_umol: i64,
    pub incinerator_oxygen_umol: i64,
    pub furnace_temperature_k: f64,
    /// Multiplies the three fixed maximum conversions, in [0, 1].
    pub stage_activity: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            acid_h2s_umol: 6_000_000,
            h2s_carry_nmol: 0,
            furnace_oxygen_umol: 3_090_000,
            incinerator_oxygen_umol: 9_000_000,
            furnace_temperature_k: 1600.0,
            stage_activity: 1.0,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidOperation,
    Network(NetworkKernelError),
    Sulfur(SulfurKernelError),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::Network(error) => error.refusal_code(),
            Self::Sulfur(error) => error.refusal_code(),
        }
    }
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("sulfur/{kind}-1")).unwrap()
}

pub fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
}

fn card(name: &str, reference: EnthalpyReferenceId) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse(name).unwrap(),
            digest: Digest32::of("forl.sulfur-recovery.fixture", name.as_bytes()),
        },
        reference,
        0,
    )
    .unwrap()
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

/// Explicit integer-grained nitrogen in the synthetic 21:79 oxidant mixture.
pub fn air_nitrogen_umol(oxygen_umol: i64) -> i64 {
    oxygen_umol * 79 / 21
}

/// Acid gas has declared whole-µmol CO2, NH3 and water amounts of H2S/10,
/// H2S/50 and H2S/20 respectively. All four amounts enter the material ledger.
pub fn run_case(settings: Settings) -> Result<FlowsheetResult, RunError<ExampleError>> {
    if !(0..=10_000_000).contains(&settings.acid_h2s_umol)
        || !(-999..=999).contains(&settings.h2s_carry_nmol)
        || (settings.acid_h2s_umol == 0 && settings.h2s_carry_nmol < 0)
        || !(0..=20_000_000).contains(&settings.furnace_oxygen_umol)
        || !(0..=20_000_000).contains(&settings.incinerator_oxygen_umol)
        || !(400.0..=1800.0).contains(&settings.furnace_temperature_k)
        || !(0.0..=1.0).contains(&settings.stage_activity)
    {
        return Err(RunError::Kernel {
            unit: id("FURNACE"),
            source: ExampleError::InvalidOperation,
        });
    }
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("forl.sulfur-recovery.fixture", b"material-v1"),
    };
    let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (H2S, species("H2S", vec![(1, 2), (16, 1)])),
            (SO2, species("SO2", vec![(8, 2), (16, 1)])),
            (SULFUR, species("S", vec![(16, 1)])),
            (NH3, species("NH3", vec![(1, 3), (7, 1)])),
            (WATER, species("H2O", vec![(1, 2), (8, 1)])),
            (O2, species("O2", vec![(8, 2)])),
            (N2, species("N2", vec![(7, 2)])),
            (CO2, species("CO2", vec![(6, 1), (8, 2)])),
            (H2, species("H2", vec![(1, 2)])),
            (CO, species("CO", vec![(6, 1), (8, 1)])),
            (CH4, species("CH4", vec![(1, 4), (6, 1)])),
        ],
    )
    .unwrap();
    let weights = AtomicWeights::new(
        revision.digest,
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (16, 32_000_000),
        ],
    )
    .unwrap();
    let mut reference_data = Encoder::new();
    reference_data.field(layout.digest().as_bytes());
    reference_data.field(weights.digest().as_bytes());
    reference_data.field(&300.0f64.to_bits().to_le_bytes());
    for (component, formation, cp, latent) in CALORIC_DATA {
        reference_data.field(&component.0.to_le_bytes());
        for value in [formation, cp, latent] {
            reference_data.field(&value.to_bits().to_le_bytes());
        }
    }
    let reference = EnthalpyReferenceId(Digest32::of(
        "forl.sulfur-recovery.synthetic-reference",
        &reference_data.into_bytes(),
    ));
    let caloric = CaloricPackage::new(
        &layout,
        reference,
        CALORIC_DATA
            .into_iter()
            .map(|(component, formation, cp, latent)| {
                (
                    component,
                    CaloricCard::new(
                        reference,
                        CaloricCoefficients {
                            reference_temperature_k: 300.0,
                            liquid_reference_j_per_kg: formation,
                            vaporization_at_reference_j_per_kg: latent,
                            liquid_cp_j_per_kg_k: cp,
                            vapor_cp_j_per_kg_k: cp,
                        },
                        CaloricDomain {
                            minimum_temperature_k: 250.0,
                            maximum_temperature_k: 1800.0,
                            minimum_pressure_pa: 100_000.0,
                            maximum_pressure_pa: 500_000.0,
                        },
                    )
                    .unwrap(),
                )
            })
            .collect(),
        BTreeMap::new(),
    )
    .unwrap();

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
    let oxidation = |name, temperature_k| {
        let source = card(name, reference);
        let material = OxidationCard::new(
            source.unit_card().clone(),
            &layout,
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
            .into_iter()
            .map(|fuel| OxidationTarget {
                fuel,
                numerator: 1,
                denominator: 1,
            })
            .collect(),
            OxidationDomain {
                temperature_k: [400.0, 1800.0],
                ammonia_destruction_temperature_k: 1523.15,
                maximum_feed_nmol: None,
            },
        )
        .unwrap();
        MapError::new(
            OxidationKernel::new(
                &layout,
                source,
                material,
                &weights,
                &caloric,
                OxidationOperation {
                    temperature_k,
                    pressure_pa: PRESSURE_PA,
                    heat_duty_j: [-100_000_000, 100_000_000],
                },
            )
            .unwrap(),
            ExampleError::Sulfur,
        )
    };
    let furnace = oxidation(
        "card:sru:l1:sulfur-furnace@0.1.0",
        settings.furnace_temperature_k,
    );
    let incinerator = oxidation("card:sru:l1:sulfur-incinerator@0.1.0", STACK_TEMPERATURE_K);
    let source = card("card:sru:l1:sulfur-converters@0.1.0", reference);
    let material = ClausTrainCard::new(
        source.unit_card().clone(),
        &layout,
        SruSpecies {
            hydrogen_sulfide: H2S,
            sulfur_dioxide: SO2,
            water: WATER,
            elemental_sulfur: SULFUR,
        },
        [NH3, O2, N2, CO2, H2, CO, CH4],
        [(1300.0, 0.65), (650.0, 0.70), (600.0, 0.70)]
            .into_iter()
            .map(|(temperature_k, maximum_conversion)| ClausStageCard {
                temperature_k,
                maximum_conversion: maximum_conversion * settings.stage_activity,
                ratio_penalty: 0.08,
                sulfur_dew_point_k: 500.0,
                dew_margin_k: 20.0,
            })
            .collect(),
        7_000_000_000,
    )
    .unwrap();
    let claus = MapError::new(
        ClausKernel::new(
            &layout,
            source,
            material,
            &weights,
            &caloric,
            ClausOperation {
                tail_gas_temperature_k: 600.0,
                sulfur_temperature_k: SULFUR_TEMPERATURE_K,
                pressure_pa: PRESSURE_PA,
                heat_duty_j: [-100_000_000, 100_000_000],
            },
        )
        .unwrap(),
        ExampleError::Sulfur,
    );
    let mixer = |name| {
        MapError::new(
            Mixer::new(card(name, reference), 2).unwrap(),
            ExampleError::Network,
        )
    };
    let furnace_air = mixer("card:header:l0:sulfur-furnace-air@0.1.0");
    let incinerator_air = mixer("card:header:l0:sulfur-incinerator-air@0.1.0");
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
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
            id("STACKAIR"),
            &incinerator_air as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("INCINERATOR"),
            &incinerator as &dyn UnitKernel<Error = ExampleError>,
        ),
    ]);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference,
        closure_card: card("card:header:l0:sulfur-site@0.1.0", reference)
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
        links: vec![
            Link {
                outlet: port("AIR", 0),
                inlet: port("FURNACE", 0),
                tear: false,
            },
            Link {
                outlet: port("FURNACE", 0),
                inlet: port("CLAUS", 0),
                tear: false,
            },
            Link {
                outlet: port("CLAUS", 0),
                inlet: port("STACKAIR", 0),
                tear: false,
            },
            Link {
                outlet: port("STACKAIR", 0),
                inlet: port("INCINERATOR", 0),
                tear: false,
            },
        ],
        feeds: vec![port("AIR", 0), port("AIR", 1), port("STACKAIR", 1)],
        products: vec![port("CLAUS", 1), port("INCINERATOR", 0)],
    })
    .unwrap();
    let inventory = |rows: Vec<(ComponentIx, i64, i16)>| {
        StreamInventory::new(
            &layout,
            rows.into_iter().map(|(component, umol, carry_nmol)| {
                (component, MaterialAmount::Species { umol, carry_nmol })
            }),
            [],
        )
        .unwrap()
    };
    let acid = inventory(vec![
        (H2S, settings.acid_h2s_umol, settings.h2s_carry_nmol),
        (CO2, settings.acid_h2s_umol / 10, 0),
        (NH3, settings.acid_h2s_umol / 50, 0),
        (WATER, settings.acid_h2s_umol / 20, 0),
    ]);
    let air = |oxygen_umol| {
        inventory(vec![
            (O2, oxygen_umol, 0),
            (N2, air_nitrogen_umol(oxygen_umol), 0),
        ])
    };
    let inlet = |inventory: StreamInventory, temperature_k| ProcessStream {
        enthalpy: caloric
            .evaluate(
                &layout,
                &inventory,
                &weights,
                temperature_k,
                PRESSURE_PA,
                CaloricPhase::Vapor,
            )
            .unwrap()
            .enthalpy,
        inventory,
    };
    let feeds = BTreeMap::from([
        (port("AIR", 0), inlet(acid, 350.0)),
        (
            port("AIR", 1),
            inlet(air(settings.furnace_oxygen_umol), 300.0),
        ),
        (
            port("STACKAIR", 1),
            inlet(air(settings.incinerator_oxygen_umol), 300.0),
        ),
    ]);
    let mut meter = Meter(5);
    graph.run(
        StepContext {
            step: SimTimeNs(0),
            layout: &layout,
            weights: &weights,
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
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("expected a defined species"),
    }
}

pub fn unoxidized_sulfur_nmol(stream: &ProcessStream) -> i128 {
    species_nmol(stream, H2S) + species_nmol(stream, SULFUR)
}

fn main() -> Result<(), String> {
    eprintln!("lane=synthetic gate_eligible=false");
    let mut settings = Settings::default();
    let mut args = std::env::args().skip(1);
    if let Some(value) = args.next() {
        settings.furnace_oxygen_umol = value.parse::<i64>().map_err(|error| error.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.incinerator_oxygen_umol =
            value.parse::<i64>().map_err(|error| error.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.stage_activity = value.parse::<f64>().map_err(|error| error.to_string())?;
    }
    if let Some(value) = args.next() {
        settings.furnace_temperature_k = value.parse::<f64>().map_err(|error| error.to_string())?;
    }
    if args.next().is_some() {
        return Err("expected furnace_oxygen_umol, incinerator_oxygen_umol, stage_activity, furnace_temperature_k".into());
    }
    let result = run_case(settings).map_err(|error| {
        format!(
            "refusal {:?}: {error:?}",
            error.refusal_code_with(ExampleError::refusal_code)
        )
    })?;
    let sulfur = &result.products[&port("CLAUS", 1)];
    let stack = &result.products[&port("INCINERATOR", 0)];
    let recovered = species_nmol(sulfur, SULFUR);
    let feed_sulfur =
        1000 * i128::from(settings.acid_h2s_umol) + i128::from(settings.h2s_carry_nmol);
    let recovery = if feed_sulfur == 0 {
        "undefined_empty_feed".into()
    } else {
        (recovered as f64 / feed_sulfur as f64).to_string()
    };
    println!(
        "furnace_oxygen_umol,incinerator_oxygen_umol,stage_activity,furnace_temperature_k,sulfur_recovery,recovered_sulfur_nmol,stack_so2_nmol,stack_unoxidized_sulfur_nmol,stack_ammonia_nmol,net_heat_j,plant_energy_residual_j"
    );
    println!(
        "{},{},{},{},{recovery},{recovered},{},{},{},{},{}",
        settings.furnace_oxygen_umol,
        settings.incinerator_oxygen_umol,
        settings.stage_activity,
        settings.furnace_temperature_k,
        species_nmol(stack, SO2),
        unoxidized_sulfur_nmol(stack),
        species_nmol(stack, NH3),
        result.receipt.energy.heat_into_plant_j,
        result.receipt.energy.residual_j,
    );
    eprintln!(
        "material_receipt={:?} complete_receipt={:?}",
        result.receipt.material.digest,
        result.receipt.digest()
    );
    Ok(())
}
