//! Connected synthetic CDU and debutanizer, with shared gross utility limits.
//!
//! The actual CDU naphtha inventory feeds the native FUG fractionator. All
//! remaining CDU draws and both fractionator products cross the site boundary.
//! The declared 330 K naphtha is saturated liquid for this synthetic q=1
//! characterization; neither the caloric law nor this example predicts VLE.
//! Reflux changes the condenser/reboiler loads even when net column heat is zero.
//!
//! numbers: invented

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode, UtilityCapacity, UtilityKind,
};
use forl_unitops::cdu::{CutCard, Draw, FeedAccount};
use forl_unitops::fug::{KeyRecoverySpec, UnderwoodOptions};
use forl_unitops::gas_plant::column::{ColumnBinding, ColumnOperation};
use forl_unitops::gas_plant::{MolarBasis, Outlet};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::cdu::{CduKernel, CduKernelError, CduOperation, CutOutletState};
use forl_unitops::network::gas_plant::{
    FractionatorKernel, FractionatorModel, FractionatorOperation, GasPlantKernelError,
    GasPlantState,
};
use std::collections::BTreeMap;

pub const BUTANE: ComponentIx = ComponentIx(0);
pub const PENTANE: ComponentIx = ComponentIx(1);
pub const OIL: ComponentIx = ComponentIx(2);

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub reflux_ratio: f64,
    pub installed_stages: f64,
    /// Complete-interval micromoles of each defined light component.
    pub light_feed_umol: i64,
    pub heating_capacity_j: u64,
    pub cooling_capacity_j: u64,
}

impl Default for Case {
    fn default() -> Self {
        Self {
            reflux_ratio: 1.65,
            installed_stages: 30.0,
            light_feed_umol: 50_000_000,
            heating_capacity_j: 3_200_000,
            cooling_capacity_j: 4_000_000,
        }
    }
}

#[derive(Debug)]
pub enum ExampleKernelError {
    Cdu(CduKernelError),
    GasPlant(GasPlantKernelError),
    InvalidFeed,
}

impl ExampleKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Cdu(error) => error.refusal_code(),
            Self::GasPlant(error) => error.refusal_code(),
            Self::InvalidFeed => Some(902),
        }
    }
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("SITE-GAS/{kind}-1")).unwrap()
}

pub fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
}

fn digest(label: &str) -> Digest32 {
    Digest32::of("forl.example.cdu-gas-plant.v1", label.as_bytes())
}

fn source(name: &str, reference: EnthalpyReferenceId) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse(name).unwrap(),
            digest: digest(name),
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

/// Fixed synthetic property/assay data, with caller-controlled operating
/// choices validated by the real adapters and shared-utility evaluator.
pub fn run_case(case: Case) -> Result<FlowsheetResult, RunError<ExampleKernelError>> {
    if !(0..=1_000_000_000).contains(&case.light_feed_umol) {
        return Err(RunError::Kernel {
            unit: id("CDU"),
            source: ExampleKernelError::InvalidFeed,
        });
    }
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-cdu-gas").unwrap(),
        digest: digest("layout"),
    };
    let molecule = |name, carbon, hydrogen| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: vec![(1, hydrogen), (6, carbon)].into(),
        standard_state: ReferenceKind::parse("synthetic-liquid").unwrap(),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (BUTANE, molecule("C4H10", 4, 10)),
            (PENTANE, molecule("C5H12", 5, 12)),
            (
                OIL,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("synthetic-heavy-oil").unwrap(),
                    characterization: revision,
                },
            ),
        ],
    )
    .unwrap();
    let weights = AtomicWeights::new(
        digest("integer-atomic-weights"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (16, 32_000_000),
            (23, 51_000_000),
            (28, 59_000_000),
        ],
    )
    .unwrap();
    let reference = EnthalpyReferenceId(digest("synthetic-caloric-reference"));
    let caloric = CaloricPackage::new(
        &layout,
        reference,
        layout
            .slots()
            .iter()
            .map(|(ix, _)| {
                (
                    *ix,
                    CaloricCard::new(
                        reference,
                        CaloricCoefficients {
                            reference_temperature_k: 300.0,
                            liquid_reference_j_per_kg: 0.0,
                            vaporization_at_reference_j_per_kg: 400_000.0,
                            liquid_cp_j_per_kg_k: 2000.0,
                            vapor_cp_j_per_kg_k: 2000.0,
                        },
                        CaloricDomain {
                            minimum_temperature_k: 250.0,
                            maximum_temperature_k: 600.0,
                            minimum_pressure_pa: 100_000.0,
                            maximum_pressure_pa: 1_000_000.0,
                        },
                    )
                    .unwrap(),
                )
            })
            .collect(),
        BTreeMap::new(),
    )
    .unwrap();
    let cut = CutCard::new(
        &layout,
        [
            (FeedAccount::Component(BUTANE), Draw::Naphtha.exclusive()),
            (FeedAccount::Component(PENTANE), Draw::Naphtha.exclusive()),
            (
                FeedAccount::Component(OIL),
                Draw::AtmosphericResidue.exclusive(),
            ),
        ],
    )
    .unwrap();
    let mut outlets = [CutOutletState {
        temperature_k: 330.0,
        pressure_pa: 500_000.0,
        phase: CaloricPhase::Liquid,
    }; 7];
    outlets[Draw::AtmosphericResidue as usize].temperature_k = 360.0;
    let cdu = CduKernel::new(
        &layout,
        source("card:cdu:l0:synthetic-gas-feed@0.1.0", reference),
        cut,
        1,
        &weights,
        &caloric,
        CduOperation {
            outlets,
            heat_duty_j: [i64::MIN, i64::MAX],
        },
    )
    .map_err(|source| RunError::Kernel {
        unit: id("CDU"),
        source: ExampleKernelError::Cdu(source),
    })?;
    let gas = FractionatorKernel::new(
        &layout,
        source("card:gasplant:l1:synthetic-debutanizer@0.1.0", reference),
        1,
        FractionatorModel {
            weights: &weights,
            caloric: &caloric,
            bindings: BTreeMap::from([
                (
                    BUTANE,
                    ColumnBinding::Volatile {
                        molar_basis: MolarBasis::Defined,
                        relative_volatility: 2.5,
                    },
                ),
                (
                    PENTANE,
                    ColumnBinding::Volatile {
                        molar_basis: MolarBasis::Defined,
                        relative_volatility: 1.0,
                    },
                ),
                (OIL, ColumnBinding::Bypass(Outlet::Bottoms)),
            ]),
            free_traces: BTreeMap::new(),
        },
        FractionatorOperation {
            column: ColumnOperation {
                keys: KeyRecoverySpec {
                    light_key: BUTANE,
                    heavy_key: PENTANE,
                    light_to_distillate: 0.95,
                    heavy_to_distillate: 0.05,
                },
                reflux_ratio: case.reflux_ratio,
                installed_theoretical_stages: case.installed_stages,
                underwood: UnderwoodOptions {
                    feed_liquid_fraction: 1.0,
                    root_tolerance: 1e-12,
                    iteration_budget: 96,
                },
                recovery_denominator: 1_000_000,
            },
            top: GasPlantState {
                temperature_k: 330.0,
                pressure_pa: 500_000.0,
            },
            bottom: GasPlantState {
                temperature_k: 330.0,
                pressure_pa: 500_000.0,
            },
            maximum_reboiler_j: 1_000_000_000,
            maximum_condenser_j: 1_000_000_000,
        },
    )
    .map_err(|source| RunError::Kernel {
        unit: id("GAS"),
        source: ExampleKernelError::GasPlant(source),
    })?;
    let cdu = MapError::new(cdu, ExampleKernelError::Cdu);
    let gas = MapError::new(gas, ExampleKernelError::GasPlant);
    let mut products: Vec<_> = Draw::ALL
        .into_iter()
        .filter(|draw| *draw != Draw::Naphtha)
        .map(|draw| port("CDU", draw as usize))
        .collect();
    products.extend([port("GAS", 0), port("GAS", 1)]);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        closure_card: UnitCardRef {
            id: UnitCardId::parse("card:header:l0:synthetic-cdu-gas-site@0.1.0").unwrap(),
            digest: digest("site-closure"),
        },
        reference,
        units: vec![
            UnitNode {
                id: id("CDU"),
                spec: cdu.spec().clone(),
                max_feed_mass_fg: None,
            },
            UnitNode {
                id: id("GAS"),
                spec: gas.spec().clone(),
                max_feed_mass_fg: None,
            },
        ],
        links: vec![Link {
            outlet: port("CDU", Draw::Naphtha as usize),
            inlet: port("GAS", 0),
            tear: false,
        }],
        feeds: vec![port("CDU", 0)],
        products,
    })
    .unwrap()
    .with_utility_capacities(vec![
        UtilityCapacity {
            passport: PassportId::parse("PP-SITE-000001-UTIL-1-HEAT").unwrap(),
            kind: UtilityKind::Heating,
            units: vec![id("CDU"), id("GAS")],
            maximum_j: i128::from(case.heating_capacity_j),
        },
        UtilityCapacity {
            passport: PassportId::parse("PP-SITE-000001-UTIL-1-COOL").unwrap(),
            kind: UtilityKind::Cooling,
            units: vec![id("CDU"), id("GAS")],
            maximum_j: i128::from(case.cooling_capacity_j),
        },
    ])
    .unwrap();
    let inventory = StreamInventory::new(
        &layout,
        [
            (
                BUTANE,
                MaterialAmount::Species {
                    umol: case.light_feed_umol,
                    carry_nmol: 0,
                },
            ),
            (
                PENTANE,
                MaterialAmount::Species {
                    umol: case.light_feed_umol,
                    carry_nmol: 0,
                },
            ),
            (
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: [100_000_000, 200_000_000, 0, 0, 0, 0, 0],
                    ash_ug: 0,
                },
            ),
        ],
        [],
    )
    .unwrap();
    let enthalpy = caloric
        .evaluate(
            &layout,
            &inventory,
            &weights,
            380.0,
            500_000.0,
            CaloricPhase::Liquid,
        )
        .unwrap()
        .enthalpy;
    let feeds = BTreeMap::from([(
        port("CDU", 0),
        ProcessStream {
            inventory,
            enthalpy,
        },
    )]);
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleKernelError>> = BTreeMap::from([
        (
            id("CDU"),
            &cdu as &dyn UnitKernel<Error = ExampleKernelError>,
        ),
        (
            id("GAS"),
            &gas as &dyn UnitKernel<Error = ExampleKernelError>,
        ),
    ]);
    let mut meter = Meter(2);
    graph.run_interval(
        SimTimeNs(1_000_000_000),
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

pub fn species_nmol(stream: &ProcessStream, ix: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&ix) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("the requested component is not a defined molecule"),
    }
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let reflux_ratio = args
        .next()
        .map(|v| v.parse::<f64>())
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or(1.65);
    let heating_capacity_j = args
        .next()
        .map(|v| v.parse::<u64>())
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or(3_200_000);
    if args.next().is_some() {
        return Err("usage: cdu_gas_plant [reflux-ratio] [site-heating-capacity-j]".into());
    }
    let result = run_case(Case {
        reflux_ratio,
        heating_capacity_j,
        ..Case::default()
    })
    .map_err(|e| {
        format!(
            "refusal {:?}: {e:?}",
            e.refusal_code_with(ExampleKernelError::refusal_code)
        )
    })?;
    println!("lane=synthetic gate_eligible=false truth_qualified=false");
    println!(
        "reflux={reflux_ratio} net_heat_j={} residual_j={} receipt={}",
        result.receipt.energy.heat_into_plant_j,
        result.receipt.energy.residual_j,
        result.receipt.digest()
    );
    for usage in &result.receipt.utilities {
        println!(
            "service={:?} used_j={} maximum_j={}",
            usage.kind, usage.used_j, usage.maximum_j
        );
    }
    for (index, name) in ["distillate", "bottoms"].into_iter().enumerate() {
        let product = &result.products[&port("GAS", index)];
        println!(
            "product={name} butane_nmol={} pentane_nmol={}",
            species_nmol(product, BUTANE),
            species_nmol(product, PENTANE)
        );
    }
    Ok(())
}
