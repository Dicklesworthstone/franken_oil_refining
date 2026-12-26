//! Synthetic methane-to-hydrogen-to-treated-oil integration (§18.3–§18.4).
//!
//! SMR equilibrium, a characterized water knockout, PSA purification and HDS
//! share one exact material graph and one enthalpy reference. Reducing methane
//! supply can leave sulfur in the oil; no hydrogen is supplied off-ledger.
//! All equilibrium, caloric, PSA and oil data are explicitly invented fixtures.
//! Knockout routing is prescribed, not high-pressure phase-equilibrium evidence.
//! The reformer reports absorbed heat; no furnace, fuel consumption, compressor
//! work, steam-generation efficiency or emissions qualification is inferred.
//!
//! numbers: invented

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::hydrotreater::{
    HydrotreaterKernel, HydrotreaterKernelError, HydrotreaterOperation,
};
use forl_flowsheet::network::psa::{PsaKernel, PsaKernelError, PsaOperation};
use forl_flowsheet::network::smr::{SmrKernel, SmrKernelError, SmrOperation};
use forl_flowsheet::network::thermal::{
    PtFlashSettings, ThermalFlashKernel, ThermalFlashModel, ThermalKernelError,
};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode,
};
use forl_unitops::hydrotreater::{
    HdsCoefficients, HdsDomain, HdsKinetics, HdsStoichiometry, HydrotreaterCard,
    HydrotreaterComponent, RefractorySulfur,
};
use forl_unitops::psa::{PsaCard, PsaConditions, PsaPurity, PsaRecoveryCurve};
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
use forl_unitops::smr::{
    LogEquilibriumConstant, SmrCard, SmrConditions, SmrDomain, SmrSolve, SmrSpecies,
};
use std::collections::BTreeMap;

pub const OIL: ComponentIx = ComponentIx(0);
pub const H2: ComponentIx = ComponentIx(1);
pub const H2S: ComponentIx = ComponentIx(2);
pub const N2: ComponentIx = ComponentIx(3);
pub const CH4: ComponentIx = ComponentIx(4);
pub const WATER: ComponentIx = ComponentIx(5);
pub const CO: ComponentIx = ComponentIx(6);
pub const CO2: ComponentIx = ComponentIx(7);
pub const OIL_SULFUR_UMOL: i64 = 1_000_000;
pub const PRESSURE_PA: f64 = 2_500_000.0;
const GASES: [ComponentIx; 6] = [H2, H2S, N2, CH4, CO, CO2];
// Component, reference liquid enthalpy J/kg, phase cp J/(kg K), latent J/kg.
const CALORIC_DATA: [(ComponentIx, f64, f64, f64); 8] = [
    (OIL, 0.0, 2000.0, 0.0),
    (H2, 0.0, 14_000.0, 0.0),
    (H2S, -1_000_000.0, 1200.0, 0.0),
    (N2, 0.0, 1000.0, 0.0),
    (CH4, -4_000_000.0, 2500.0, 0.0),
    (WATER, -16_000_000.0, 4000.0, 2_400_000.0),
    (CO, -4_000_000.0, 1000.0, 0.0),
    (CO2, -9_000_000.0, 1000.0, 0.0),
];

#[derive(Debug)]
pub enum ExampleError {
    InvalidOperation,
    Smr(SmrKernelError),
    Psa(PsaKernelError),
    Thermal(ThermalKernelError),
    Hydrotreater(HydrotreaterKernelError),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::Smr(error) => error.refusal_code(),
            Self::Psa(error) => error.refusal_code(),
            Self::Thermal(error) => error.refusal_code(),
            Self::Hydrotreater(error) => error.refusal_code(),
        }
    }
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("hydrogen/{kind}-1")).unwrap()
}

fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
}

fn card(name: &str, reference: EnthalpyReferenceId) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse(name).unwrap(),
            digest: Digest32::of("forl.hydrogen-production.fixture", name.as_bytes()),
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

/// One accounting interval, with a fixed oil charge and a 3:1 steam/methane
/// feed. The three controls vary source quantity, PSA severity and SMR heat.
pub fn run_case(
    methane_umol: i64,
    purity_percent: u8,
    reformer_temperature_k: f64,
) -> Result<FlowsheetResult, RunError<ExampleError>> {
    if !(0..=2_000_000).contains(&methane_umol)
        || !(90..=99).contains(&purity_percent)
        || !(1000.0..=1200.0).contains(&reformer_temperature_k)
    {
        return Err(RunError::Kernel {
            unit: id("SMR"),
            source: ExampleError::InvalidOperation,
        });
    }
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("forl.hydrogen-production.fixture", b"material-v1"),
    };
    let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("gas").unwrap(),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (
                OIL,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("diesel").unwrap(),
                    characterization: revision.clone(),
                },
            ),
            (H2, species("H2", vec![(1, 2)])),
            (H2S, species("H2S", vec![(1, 2), (16, 1)])),
            (N2, species("N2", vec![(7, 2)])),
            (CH4, species("CH4", vec![(1, 4), (6, 1)])),
            (WATER, species("H2O", vec![(1, 2), (8, 1)])),
            (CO, species("CO", vec![(6, 1), (8, 1)])),
            (CO2, species("CO2", vec![(6, 1), (8, 2)])),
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
        "forl.hydrogen-production.synthetic-reference",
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
                            maximum_temperature_k: 1400.0,
                            minimum_pressure_pa: 100_000.0,
                            maximum_pressure_pa: 10_000_000.0,
                        },
                    )
                    .unwrap(),
                )
            })
            .collect(),
        BTreeMap::new(),
    )
    .unwrap();
    let feed = StreamInventory::new(
        &layout,
        [
            (
                CH4,
                MaterialAmount::Species {
                    umol: methane_umol,
                    carry_nmol: 0,
                },
            ),
            (
                WATER,
                MaterialAmount::Species {
                    umol: 3 * methane_umol,
                    carry_nmol: 0,
                },
            ),
        ],
        [],
    )
    .unwrap();
    let oil = StreamInventory::new(
        &layout,
        [(
            OIL,
            MaterialAmount::Attributed {
                bulk_umol: [100_000_000, 200_000_000, OIL_SULFUR_UMOL, 0, 0, 0, 0],
                ash_ug: 0,
            },
        )],
        [],
    )
    .unwrap();
    let inlet = |inventory: StreamInventory, temperature_k, phase| ProcessStream {
        enthalpy: caloric
            .evaluate(
                &layout,
                &inventory,
                &weights,
                temperature_k,
                PRESSURE_PA,
                phase,
            )
            .unwrap()
            .enthalpy,
        inventory,
    };

    // These Kp values are derived backwards from the plan's exact FX-EDR-20
    // material example at 1100 K. They are a reproducible synthetic equilibrium
    // problem, not thermochemical reference data. Total outlet amount is 5.4.
    let q_smr = (0.4 * det::powi(2.4, 3) / (0.3 * 2.0)) * det::powi(25.0 / 5.4, 2);
    let smr_energy = card("card:smr:l1:hydrogen-production@0.1.0", reference);
    let smr_card = SmrCard::new(
        smr_energy.unit_card().clone(),
        &layout,
        SmrSpecies {
            methane: CH4,
            water: WATER,
            carbon_monoxide: CO,
            carbon_dioxide: CO2,
            hydrogen: H2,
        },
        [N2],
        [
            LogEquilibriumConstant {
                reference_temperature_k: 1100.0,
                log_k_at_reference: det::ln(q_smr),
                inverse_temperature_coefficient_k: 20_000.0,
            },
            LogEquilibriumConstant {
                reference_temperature_k: 1100.0,
                log_k_at_reference: det::ln(0.9),
                inverse_temperature_coefficient_k: -4000.0,
            },
        ],
        100_000.0,
        SmrDomain {
            temperature_k: [900.0, 1300.0],
            pressure_pa: [1_000_000.0, 4_000_000.0],
            approach_temperature_k: [0.0, 20.0],
            steam_to_carbon: [2.5, 4.0],
        },
        SmrSolve {
            max_evaluations: 8192,
            log_equilibrium_tolerance: 1e-10,
            max_quantized_log_residual: 0.001,
        },
    )
    .unwrap();
    let smr = MapError::new(
        SmrKernel::new(
            &layout,
            smr_energy,
            smr_card,
            &weights,
            &caloric,
            SmrOperation {
                conditions: SmrConditions {
                    temperature_k: reformer_temperature_k,
                    pressure_pa: PRESSURE_PA,
                    approach_temperature_k: 0.0,
                },
                heat_duty_j: [-100_000_000, 100_000_000],
            },
        )
        .unwrap(),
        ExampleError::Smr,
    );

    let separator = |name, liquid_components: &[ComponentIx]| {
        MapError::new(
            ThermalFlashKernel::pt(
                card(name, reference),
                &layout,
                ThermalFlashModel {
                    weights: &weights,
                    caloric: &caloric,
                    bindings: [OIL, H2, H2S, N2, CH4, WATER, CO, CO2]
                        .into_iter()
                        .map(|component| {
                            (
                                component,
                                FlashBinding::Bypass(if liquid_components.contains(&component) {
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
    let knockout = separator("card:gasplant:l1:production-water-knockout@0.1.0", &[WATER]);
    let product_separator = separator(
        "card:gasplant:l1:production-oil-separator@0.1.0",
        &[OIL, WATER],
    );

    // Higher purity has lower H2 recovery AND less impurity slip. Both output
    // inventories come from these characterized recoveries, then actual product
    // purity is independently checked by the PSA kernel at integer grain.
    let curve = PsaRecoveryCurve::new(
        vec![2_000_000.0, 3_000_000.0],
        vec![
            PsaPurity::new(9, 10).unwrap(),
            PsaPurity::new(99, 100).unwrap(),
        ],
        vec![880_000, 730_000, 920_000, 770_000],
        1_000_000,
    )
    .unwrap();
    let psa_card = PsaCard::new(
        &layout,
        H2,
        curve,
        [CH4, CO, CO2, N2, WATER, H2S]
            .into_iter()
            .map(|component| (component, vec![100_000, 10_000, 100_000, 10_000])),
        Some(20_000_000_000),
    )
    .unwrap();
    let psa = MapError::new(
        PsaKernel::new(
            &layout,
            card("card:psa:l1:hydrogen-production@0.1.0", reference),
            psa_card,
            &weights,
            &caloric,
            PsaOperation {
                conditions: PsaConditions {
                    feed_pressure_pa: PRESSURE_PA,
                    requested_purity: PsaPurity::new(u64::from(purity_percent), 100).unwrap(),
                },
                temperature_k: 350.0,
                product_pressure_pa: PRESSURE_PA,
                tail_gas_pressure_pa: 100_000.0,
                heat_duty_j: [-100_000_000, 100_000_000],
            },
        )
        .unwrap(),
        ExampleError::Psa,
    );

    let ht_energy = card("card:ht:l1:production-limited@0.1.0", reference);
    let ht_card = HydrotreaterCard::new(
        ht_energy.unit_card().clone(),
        &layout,
        std::iter::once((OIL, HydrotreaterComponent::Oil)).chain(
            [N2, CH4, CO, CO2]
                .into_iter()
                .map(|component| (component, HydrotreaterComponent::Unreacted)),
        ),
        HdsStoichiometry {
            hydrogen: H2,
            hydrogen_sulfide: H2S,
            hydrogen_per_sulfur: 2,
        },
        HdsKinetics::new(
            HdsCoefficients {
                order: 1.0,
                rate_at_reference: 2.0,
                activation_temperature_k: 0.0,
                reference_temperature_k: 600.0,
                reference_hydrogen_pressure_pa: PRESSURE_PA,
                hydrogen_pressure_order: 1.0,
                lhsv_exponent: 1.0,
                refractory_inhibition: 0.0,
            },
            HdsDomain {
                temperature_k: [500.0, 700.0],
                hydrogen_partial_pressure_pa: [1.0, PRESSURE_PA],
                lhsv_per_hour: [0.5, 2.0],
                inlet_sulfur_ppmw: [0.0, 1_000_000.0],
            },
        )
        .unwrap(),
        [1.0, 3.0],
        1_000_000_000,
    )
    .unwrap();
    let ht = MapError::new(
        HydrotreaterKernel::new(
            &layout,
            ht_energy,
            ht_card,
            RefractorySulfur::new(&layout, &oil, [(OIL, 200_000)]).unwrap(),
            &weights,
            &caloric,
            GASES,
            HydrotreaterOperation {
                temperature_k: 600.0,
                pressure_pa: PRESSURE_PA,
                lhsv_per_hour: 1.0,
                activity: 1.0,
                heat_duty_j: [-100_000_000, 100_000_000],
            },
        )
        .unwrap(),
        ExampleError::Hydrotreater,
    );

    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
        (id("SMR"), &smr as &dyn UnitKernel<Error = ExampleError>),
        (id("KO"), &knockout as &dyn UnitKernel<Error = ExampleError>),
        (id("PSA"), &psa as &dyn UnitKernel<Error = ExampleError>),
        (id("HT"), &ht as &dyn UnitKernel<Error = ExampleError>),
        (
            id("SEP"),
            &product_separator as &dyn UnitKernel<Error = ExampleError>,
        ),
    ]);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference,
        closure_card: card("card:header:l0:hydrogen-production-site@0.1.0", reference)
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
                outlet: port("SMR", 0),
                inlet: port("KO", 0),
                tear: false,
            },
            Link {
                outlet: port("KO", 1),
                inlet: port("PSA", 0),
                tear: false,
            },
            Link {
                outlet: port("PSA", 0),
                inlet: port("HT", 1),
                tear: false,
            },
            Link {
                outlet: port("HT", 0),
                inlet: port("SEP", 0),
                tear: false,
            },
        ],
        feeds: vec![port("SMR", 0), port("HT", 0)],
        products: vec![
            port("KO", 0),
            port("PSA", 1),
            port("SEP", 0),
            port("SEP", 1),
        ],
    })
    .unwrap();
    let feeds = BTreeMap::from([
        (port("SMR", 0), inlet(feed, 700.0, CaloricPhase::Vapor)),
        (port("HT", 0), inlet(oil, 300.0, CaloricPhase::Liquid)),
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
        _ => panic!("expected a defined gas species"),
    }
}

pub fn hydrogen_purity(stream: &ProcessStream) -> Option<f64> {
    let total: i128 = GASES
        .into_iter()
        .map(|component| species_nmol(stream, component))
        .sum();
    (total > 0).then(|| species_nmol(stream, H2) as f64 / total as f64)
}

fn main() -> Result<(), String> {
    eprintln!("lane=synthetic gate_eligible=false");
    let mut args = std::env::args().skip(1);
    let methane = args
        .next()
        .map(|s| s.parse::<i64>())
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or(1_000_000);
    let purity = args
        .next()
        .map(|s| s.parse::<u8>())
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or(90);
    let temperature = args
        .next()
        .map(|s| s.parse::<f64>())
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or(1100.0);
    if args.next().is_some() {
        return Err("expected methane_umol, purity_percent, reformer_temperature_k".into());
    }
    let result = run_case(methane, purity, temperature).map_err(|error| {
        format!(
            "refusal {:?}: {error:?}",
            error.refusal_code_with(ExampleError::refusal_code)
        )
    })?;
    let smr = &result.units[&id("SMR")];
    let product = &result.units[&id("PSA")].outlets[0];
    let ht = &result.units[&id("HT")];
    let removed = ht.reaction_extents[0].1.0;
    let purity_text = hydrogen_purity(product)
        .map(|value| value.to_string())
        .unwrap_or_else(|| "undefined_empty_product".into());
    println!(
        "methane_umol,smr_temperature_k,target_purity_percent,product_purity,hydrogen_delivered_nmol,sulfur_removed_umol,oil_sulfur_remaining_umol,smr_heat_j,plant_energy_residual_j"
    );
    println!(
        "{methane},{temperature},{purity},{purity_text},{},{removed},{},{},{}",
        species_nmol(product, H2),
        OIL_SULFUR_UMOL - removed,
        smr.heat_into_unit_j,
        result.receipt.energy.residual_j
    );
    eprintln!(
        "material_receipt={:?} complete_receipt={:?}",
        result.receipt.material.digest,
        result.receipt.digest()
    );
    Ok(())
}
