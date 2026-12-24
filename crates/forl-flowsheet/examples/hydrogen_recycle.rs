//! Synthetic hydrogen recycle with composition-dependent hydrodesulfurization.
//!
//! A makeup/recycle header, HDS reactor, cooled separator, optional amine
//! contactor, and purge/recycle splitter form one audited network. The separator
//! uses explicit characterized phase routes, not a supercritical-H2 VLE claim.
//! All kinetic/caloric numbers below are fixture inputs, not refinery data.
//! No compressor is inferred: the loop and makeup share the declared pressure.
//!
//! numbers: invented

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::amine::{AmineKernel, AmineKernelError, AmineOperation};
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::hydrotreater::{
    HydrotreaterKernel, HydrotreaterKernelError, HydrotreaterOperation,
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
use forl_unitops::hydrotreater::{
    HdsCoefficients, HdsDomain, HdsKinetics, HdsStoichiometry, HydrotreaterCard,
    HydrotreaterComponent, RefractorySulfur,
};
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
use std::collections::BTreeMap;

pub const OIL: ComponentIx = ComponentIx(0);
pub const H2: ComponentIx = ComponentIx(1);
pub const H2S: ComponentIx = ComponentIx(2);
pub const N2: ComponentIx = ComponentIx(3);
pub const MEA: ComponentIx = ComponentIx(4);
pub const OIL_SULFUR_UMOL: i64 = 1_000_000;
pub const MAKEUP_H2_UMOL: i64 = 4_000_000;
pub const MAKEUP_N2_UMOL: i64 = 1_000_000;
pub const PRESSURE_PA: f64 = 5_000_000.0;
const CALORIC_DATA: [(ComponentIx, f64, f64); 5] = [
    (OIL, 0.0, 2000.0),
    (H2, 0.0, 14_000.0),
    (H2S, -1_000_000.0, 1200.0),
    (N2, 0.0, 1000.0),
    (MEA, 0.0, 2500.0),
];

#[derive(Debug)]
pub enum ExampleError {
    Network(NetworkKernelError),
    Thermal(ThermalKernelError),
    Hydrotreater(HydrotreaterKernelError),
    Amine(AmineKernelError),
    InvalidPurge,
    InvalidFeed,
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Network(e) => e.refusal_code(),
            Self::Thermal(e) => e.refusal_code(),
            Self::Hydrotreater(e) => e.refusal_code(),
            Self::Amine(e) => e.refusal_code(),
            Self::InvalidPurge | Self::InvalidFeed => Some(110),
        }
    }
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("demo/{kind}-1")).unwrap()
}

fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
}

fn energy_card(name: &str, reference: EnthalpyReferenceId) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse(name).unwrap(),
            digest: Digest32::of("forl.hydrogen-recycle.fixture", name.as_bytes()),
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

/// The original untreated-gas fixture, retained for direct comparisons.
pub fn run_case(
    purge_percent: u8,
    max_passes: u32,
) -> Result<FlowsheetResult, RunError<ExampleError>> {
    run_configured_case(purge_percent, max_passes, MAKEUP_H2_UMOL, None)
}

/// Vary actual makeup H2 and optionally contact the separator gas with a real
/// loaded solvent feed before purge/recycle. Rich solvent is an explicit plant
/// product; no regenerator, steam consumption or solvent recovery is inferred.
/// Amounts are whole micromoles over the same accounting interval as the oil.
pub fn run_configured_case(
    purge_percent: u8,
    max_passes: u32,
    makeup_h2_umol: i64,
    amine_umol: Option<i64>,
) -> Result<FlowsheetResult, RunError<ExampleError>> {
    if !(1..=100).contains(&purge_percent) {
        return Err(RunError::Kernel {
            unit: id("PURGE"),
            source: ExampleError::InvalidPurge,
        });
    }
    // The absorber's exact routing weights have a u64-nanomole domain.
    let maximum_umol = (u64::MAX / 1000) as i64;
    if !(0..=maximum_umol).contains(&makeup_h2_umol)
        || amine_umol.is_some_and(|n| !(0..=maximum_umol).contains(&n))
    {
        return Err(RunError::Kernel {
            unit: id("HEADER"),
            source: ExampleError::InvalidFeed,
        });
    }
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("forl.hydrogen-recycle.fixture", b"material-v1"),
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
            (
                H2,
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("H2").unwrap(),
                    atoms: vec![(1, 2)].into(),
                    standard_state: ReferenceKind::parse("gas").unwrap(),
                },
            ),
            (
                H2S,
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("H2S").unwrap(),
                    atoms: vec![(1, 2), (16, 1)].into(),
                    standard_state: ReferenceKind::parse("gas").unwrap(),
                },
            ),
            (
                N2,
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("N2").unwrap(),
                    atoms: vec![(7, 2)].into(),
                    standard_state: ReferenceKind::parse("gas").unwrap(),
                },
            ),
            (
                MEA,
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("MEA").unwrap(),
                    atoms: vec![(1, 7), (6, 2), (7, 1), (8, 1)].into(),
                    standard_state: ReferenceKind::parse("liquid").unwrap(),
                },
            ),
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
    for (component, formation, cp) in CALORIC_DATA {
        reference_data.field(&component.0.to_le_bytes());
        reference_data.field(&formation.to_bits().to_le_bytes());
        reference_data.field(&cp.to_bits().to_le_bytes());
    }
    let reference = EnthalpyReferenceId(Digest32::of(
        "forl.hydrogen-recycle.synthetic-reference",
        &reference_data.into_bytes(),
    ));
    let caloric_card = |formation, cp| {
        CaloricCard::new(
            reference,
            CaloricCoefficients {
                reference_temperature_k: 300.0,
                liquid_reference_j_per_kg: formation,
                vaporization_at_reference_j_per_kg: 0.0,
                liquid_cp_j_per_kg_k: cp,
                vapor_cp_j_per_kg_k: cp,
            },
            CaloricDomain {
                minimum_temperature_k: 250.0,
                maximum_temperature_k: 800.0,
                minimum_pressure_pa: 100_000.0,
                maximum_pressure_pa: 10_000_000.0,
            },
        )
        .unwrap()
    };
    let caloric = CaloricPackage::new(
        &layout,
        reference,
        CALORIC_DATA
            .into_iter()
            .map(|(component, formation, cp)| (component, caloric_card(formation, cp)))
            .collect(),
        BTreeMap::new(),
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
    let gas = StreamInventory::new(
        &layout,
        [
            (
                H2,
                MaterialAmount::Species {
                    umol: makeup_h2_umol,
                    carry_nmol: 0,
                },
            ),
            (
                N2,
                MaterialAmount::Species {
                    umol: MAKEUP_N2_UMOL,
                    carry_nmol: 0,
                },
            ),
        ],
        [],
    )
    .unwrap();
    let inlet = |inventory: StreamInventory, phase| ProcessStream {
        enthalpy: caloric
            .evaluate(&layout, &inventory, &weights, 300.0, PRESSURE_PA, phase)
            .unwrap()
            .enthalpy,
        inventory,
    };
    let refractory = RefractorySulfur::new(&layout, &oil, [(OIL, 200_000)]).unwrap();
    let reactor_card = energy_card("card:ht:l1:hydrogen-recycle@0.1.0", reference);
    let reactor = HydrotreaterCard::new(
        reactor_card.unit_card().clone(),
        &layout,
        [
            (OIL, HydrotreaterComponent::Oil),
            (N2, HydrotreaterComponent::Unreacted),
        ],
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
                reference_hydrogen_pressure_pa: 4_000_000.0,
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
    let reactor = MapError::new(
        HydrotreaterKernel::new(
            &layout,
            reactor_card,
            reactor,
            refractory,
            &weights,
            &caloric,
            [H2, H2S, N2],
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
    let header = MapError::new(
        Mixer::new(
            energy_card("card:header:l0:hydrogen-recycle@0.1.0", reference),
            2,
        )
        .unwrap(),
        ExampleError::Network,
    );
    let separator = MapError::new(
        ThermalFlashKernel::pt(
            energy_card("card:gasplant:l1:hydrogen-separator@0.1.0", reference),
            &layout,
            ThermalFlashModel {
                weights: &weights,
                caloric: &caloric,
                bindings: BTreeMap::from([
                    (OIL, FlashBinding::Bypass(PhaseOutlet::Liquid)),
                    (H2, FlashBinding::Bypass(PhaseOutlet::Vapor)),
                    (H2S, FlashBinding::Bypass(PhaseOutlet::Vapor)),
                    (N2, FlashBinding::Bypass(PhaseOutlet::Vapor)),
                    (MEA, FlashBinding::Bypass(PhaseOutlet::Liquid)),
                ]),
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
    );
    let purge = MapError::new(
        ExactSplitter::new(
            energy_card("card:header:l0:purge-recycle@0.1.0", reference),
            vec![100 - u64::from(purge_percent), u64::from(purge_percent)],
        )
        .unwrap(),
        ExampleError::Network,
    );
    let absorber = amine_umol.map(|_| {
        MapError::new(
            AmineKernel::new(
                &layout,
                energy_card("card:amine:l1:hydrogen-recycle@0.1.0", reference),
                AmineCard::new(
                    &layout,
                    AmineSpecification {
                        temperature_k: 350.0,
                        pressure_pa: PRESSURE_PA,
                        amine: MEA,
                        acid_equilibria: BTreeMap::from([(H2S, 0.001)]),
                        gas_carriers: [H2, N2].into_iter().collect(),
                        liquid_carriers: Default::default(),
                        theoretical_stages: 3,
                        maximum_loading: LoadingLimit {
                            acid_parts: 45,
                            amine_parts: 100,
                        },
                    },
                )
                .unwrap(),
                &weights,
                &caloric,
                AmineOperation {
                    temperature_k: 350.0,
                    pressure_pa: PRESSURE_PA,
                    heat_duty_j: [-100_000_000, 100_000_000],
                },
            )
            .unwrap(),
            ExampleError::Amine,
        )
    });
    let mut kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
        (
            id("HEADER"),
            &header as &dyn UnitKernel<Error = ExampleError>,
        ),
        (id("HT"), &reactor as &dyn UnitKernel<Error = ExampleError>),
        (
            id("SEP"),
            &separator as &dyn UnitKernel<Error = ExampleError>,
        ),
        (id("PURGE"), &purge as &dyn UnitKernel<Error = ExampleError>),
    ]);
    let mut links = vec![
        Link {
            outlet: port("HEADER", 0),
            inlet: port("HT", 1),
            tear: false,
        },
        Link {
            outlet: port("HT", 0),
            inlet: port("SEP", 0),
            tear: false,
        },
        Link {
            outlet: port("PURGE", 0),
            inlet: port("HEADER", 1),
            tear: false,
        },
    ];
    let mut feed_ports = vec![port("HT", 0), port("HEADER", 0)];
    let mut product_ports = vec![port("SEP", 0), port("PURGE", 1)];
    if let Some(absorber) = &absorber {
        kernels.insert(
            id("AMINE"),
            absorber as &dyn UnitKernel<Error = ExampleError>,
        );
        links.extend([
            Link {
                outlet: port("SEP", 1),
                inlet: port("AMINE", 0),
                tear: false,
            },
            Link {
                outlet: port("AMINE", 0),
                inlet: port("PURGE", 0),
                tear: false,
            },
        ]);
        feed_ports.push(port("AMINE", 1));
        product_ports.push(port("AMINE", 1));
    } else {
        links.push(Link {
            outlet: port("SEP", 1),
            inlet: port("PURGE", 0),
            tear: false,
        });
    }
    let (graph, _) = FlowsheetGraph::with_automatic_tears(GraphSpec {
        site: id("SITE"),
        closure_card: energy_card("card:header:l0:hydrogen-site@0.1.0", reference)
            .unit_card()
            .clone(),
        reference,
        units: kernels
            .iter()
            .map(|(id, kernel)| UnitNode {
                id: id.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        links,
        feeds: feed_ports,
        products: product_ports,
    })
    .unwrap();
    let mut feeds = BTreeMap::from([
        (port("HT", 0), inlet(oil, CaloricPhase::Liquid)),
        (port("HEADER", 0), inlet(gas, CaloricPhase::Vapor)),
    ]);
    if let Some(amine_umol) = amine_umol {
        // Lean loading is exactly 0.01 mol H2S per mol active amine, with any
        // sub-micromole part carried explicitly in the solvent inventory.
        let acid_nmol = lean_h2s_nmol(amine_umol);
        let lean = StreamInventory::new(
            &layout,
            [
                (
                    MEA,
                    MaterialAmount::Species {
                        umol: amine_umol,
                        carry_nmol: 0,
                    },
                ),
                (
                    H2S,
                    MaterialAmount::Species {
                        umol: i64::try_from(acid_nmol / 1000).unwrap(),
                        carry_nmol: (acid_nmol % 1000) as i16,
                    },
                ),
            ],
            [],
        )
        .unwrap();
        feeds.insert(port("AMINE", 1), inlet(lean, CaloricPhase::Liquid));
    }
    let state = FlowsheetState {
        tears: graph
            .tear_outlets()
            .iter()
            .map(|outlet| {
                (
                    outlet.clone(),
                    ProcessStream {
                        inventory: StreamInventory::new(&layout, [], []).unwrap(),
                        enthalpy: TotalEnthalpy::sum(reference, &[]).unwrap(),
                    },
                )
            })
            .collect(),
        ..Default::default()
    };
    let mut meter = Meter(kernels.len() as u64 * u64::from(max_passes));
    graph.run(
        StepContext {
            step: SimTimeNs(0),
            layout: &layout,
            weights: &weights,
            feeds: &feeds,
            max_passes,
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

pub fn lean_h2s_nmol(amine_umol: i64) -> i128 {
    i128::from(amine_umol) * 10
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

pub fn reactor_hydrogen_pressure(result: &FlowsheetResult) -> f64 {
    let gas = &result.units[&id("HEADER")].outlets[0];
    let total = [H2, H2S, N2]
        .map(|c| species_nmol(gas, c))
        .iter()
        .sum::<i128>();
    PRESSURE_PA * (species_nmol(gas, H2) as f64 / total as f64)
}

fn main() -> Result<(), String> {
    eprintln!("lane=synthetic gate_eligible=false");
    let mut args = std::env::args().skip(1);
    let purge = args
        .next()
        .map(|v| v.parse::<u8>())
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or(20);
    let passes = args
        .next()
        .map(|v| v.parse::<u32>())
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or(256);
    let makeup = args
        .next()
        .map(|v| v.parse::<i64>())
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or(MAKEUP_H2_UMOL);
    let amine = args
        .next()
        .map(|v| v.parse::<i64>())
        .transpose()
        .map_err(|e| e.to_string())?;
    if args.next().is_some() {
        return Err(
            "usage: hydrogen_recycle [purge_percent] [max_passes] [makeup_h2_umol] [amine_umol]"
                .into(),
        );
    }
    let result = run_configured_case(purge, passes, makeup, amine).map_err(|e| {
        format!(
            "refusal {:?}: {e:?}",
            e.refusal_code_with(ExampleError::refusal_code)
        )
    })?;
    let extent = result.units[&id("HT")].reaction_extents[0].1.0;
    let rich = result.products.get(&port("AMINE", 1));
    let net_acid = rich.map_or(0, |s| species_nmol(s, H2S) - lean_h2s_nmol(amine.unwrap()));
    let purged_acid = species_nmol(&result.products[&port("PURGE", 1)], H2S);
    println!(
        "purge_percent,makeup_h2_umol,amine_umol,passes,hydrogen_partial_pressure_pa,sulfur_removed_umol,oil_sulfur_remaining_umol,h2s_purged_nmol,net_h2s_to_solvent_nmol"
    );
    println!(
        "{purge},{makeup},{},{},{},{extent},{},{purged_acid},{net_acid}",
        amine
            .map(|n| n.to_string())
            .unwrap_or_else(|| "none".into()),
        result.receipt.passes,
        reactor_hydrogen_pressure(&result),
        OIL_SULFUR_UMOL - extent
    );
    eprintln!(
        "plant_energy_residual_j={} material_receipt={:?} complete_receipt={:?}",
        result.receipt.energy.residual_j,
        result.receipt.material.digest,
        result.receipt.digest()
    );
    Ok(())
}
