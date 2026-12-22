//! Explicit synthetic C7 chemistry, HDS kinetics and caloric data.
//! These supplied values demonstrate accounting and coupling, not calibration.

use forl_balance::ReactionColumn;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_flowsheet::network::*;
use forl_stream::{ElementMassFractionLimit, ElementQualitySpec};
use forl_unitops::reformer::{
    CatalystLaw, HydrogenCarbonBand, MonotoneSurface, PnaClass, ReactionKind, ReformerCard,
    ReformerChannel, ReformerConfig, ReformerGrid, Trend,
};
use std::collections::BTreeMap;

pub const P: ComponentIx = ComponentIx(0);
pub const N: ComponentIx = ComponentIx(1);
pub const A: ComponentIx = ComponentIx(2);
pub const H2: ComponentIx = ComponentIx(3);
pub const PROPANE: ComponentIx = ComponentIx(4);
pub const BUTANE: ComponentIx = ComponentIx(5);
pub const COKE: ComponentIx = ComponentIx(6);
pub const N2: ComponentIx = ComponentIx(7);
pub const H2S: ComponentIx = ComponentIx(8);
pub const OIL: ComponentIx = ComponentIx(9);
pub const PRESSURE_PA: u64 = 2_500_000;
pub const OIL_SULFUR_UMOL: i64 = 1_000_000;

pub fn source(tag: &str) -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:reformer:l1:synthetic-c7@0.1.0").unwrap(),
        digest: Digest32::of("reformer.fixture.card", tag.as_bytes()),
    }
}

pub fn context() -> (ComponentLayout, AtomicWeights) {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-c7-pna").unwrap(),
        digest: Digest32::of("reformer.fixture.layout", b"v1"),
    };
    let pseudo = |name| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(),
        characterization: revision.clone(),
    };
    let molecule = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into_boxed_slice(),
        standard_state: ReferenceKind::parse("synthetic-gas").unwrap(),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (P, pseudo("paraffin")),
            (N, pseudo("naphthene")),
            (A, pseudo("aromatic")),
            (H2, molecule("H2", vec![(1, 2)])),
            (PROPANE, molecule("C3H8", vec![(1, 8), (6, 3)])),
            (BUTANE, molecule("C4H10", vec![(1, 10), (6, 4)])),
            (
                COKE,
                ComponentKind::AttributedLump {
                    class: ReferenceKind::parse("hydrogen-bearing-coke").unwrap(),
                    card: revision.clone(),
                },
            ),
            (N2, molecule("N2", vec![(7, 2)])),
            (H2S, molecule("H2S", vec![(1, 2), (16, 1)])),
            (OIL, pseudo("sour-diesel")),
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
            (11, 23_000_000),
            (16, 32_000_000),
            (17, 35_000_000),
            (23, 51_000_000),
            (28, 58_000_000),
            (80, 200_000_000),
        ],
    )
    .unwrap();
    (layout, weights)
}

fn atom(component: ComponentIx, atomic_number: u8) -> ReactionCoordinate {
    ReactionCoordinate::AttributedElement {
        component,
        atomic_number,
    }
}

/// C7H14 -> C7H8 + 3H2; C7H16 -> C7H8 + 4H2;
/// C7H16 + H2 -> C3H8 + C4H10; C7H8 -> C7H2(coke) + 3H2.
pub fn reactions(layout: &ComponentLayout, card: UnitCardRef) -> AttributedReactionCard {
    use ReactionCoordinate::Species;
    let mut coordinates: Vec<_> = [H2, PROPANE, BUTANE]
        .into_iter()
        .map(Species)
        .chain(
            [P, N, A, COKE]
                .into_iter()
                .flat_map(|component| [atom(component, 1), atom(component, 6)]),
        )
        .collect();
    coordinates.sort();
    let columns = [
        vec![
            (atom(N, 6), -7),
            (atom(N, 1), -14),
            (atom(A, 6), 7),
            (atom(A, 1), 8),
            (Species(H2), 3),
        ],
        vec![
            (atom(P, 6), -7),
            (atom(P, 1), -16),
            (atom(A, 6), 7),
            (atom(A, 1), 8),
            (Species(H2), 4),
        ],
        vec![
            (atom(P, 6), -7),
            (atom(P, 1), -16),
            (Species(H2), -1),
            (Species(PROPANE), 1),
            (Species(BUTANE), 1),
        ],
        vec![
            (atom(A, 6), -7),
            (atom(A, 1), -8),
            (atom(COKE, 6), 7),
            (atom(COKE, 1), 2),
            (Species(H2), 3),
        ],
    ]
    .into_iter()
    .enumerate()
    .map(|(index, entries)| {
        let entries: BTreeMap<_, _> = entries.into_iter().collect();
        ReactionColumn {
            index: index as u32,
            coefficients: coordinates
                .iter()
                .map(|coordinate| entries.get(coordinate).copied().unwrap_or(0))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        }
    })
    .collect();
    AttributedReactionCard::admit_in_layout(card, layout, coordinates, columns).unwrap()
}

pub fn constant(value: f64) -> MonotoneSurface {
    MonotoneSurface {
        values: vec![value; 4],
        ron_trend: Trend::Constant,
        feed_trend: Trend::Constant,
    }
}

pub fn configuration() -> ReformerConfig {
    ReformerConfig {
        hydrogen: H2,
        coke: COKE,
        feed_classes: [
            (P, PnaClass::Paraffin),
            (N, PnaClass::Naphthene),
            (A, PnaClass::Aromatic),
        ]
        .into_iter()
        .collect(),
        grid: ReformerGrid {
            ron: vec![95.0, 105.0],
            n_plus_2a: vec![0.0, 2.0],
        },
        channels: vec![
            ReformerChannel {
                reaction: 0,
                driver: N,
                kind: ReactionKind::NaphtheneDehydrogenation,
                fraction: MonotoneSurface {
                    values: vec![0.25, 0.5, 0.5, 0.75],
                    ron_trend: Trend::Increasing,
                    feed_trend: Trend::Increasing,
                },
            },
            ReformerChannel {
                reaction: 1,
                driver: P,
                kind: ReactionKind::ParaffinDehydrocyclization,
                fraction: MonotoneSurface {
                    values: vec![0.1, 0.2, 0.2, 0.3],
                    ron_trend: Trend::Increasing,
                    feed_trend: Trend::Increasing,
                },
            },
            ReformerChannel {
                reaction: 2,
                driver: P,
                kind: ReactionKind::Hydrocracking,
                fraction: constant(0.1),
            },
            ReformerChannel {
                reaction: 3,
                driver: A,
                kind: ReactionKind::CokeLaydown,
                fraction: constant(0.1),
            },
        ],
        base_wait_k: constant(750.0),
        catalyst: CatalystLaw {
            clean_catalyst_mass_fg: 100_000_000_000_000_000,
            fresh_activity: 1.0,
            deactivation_per_coke_mass_ratio: 4.0,
            minimum_activity: 0.1,
            maximum_coke_mass_fg: 20_000_000_000_000_000,
            wait_activity_coefficient_k: 100.0,
            maximum_wait_k: 790.0,
        },
        hydrogen_to_carbon: vec![
            HydrogenCarbonBand {
                component: P,
                minimum: [2, 1],
                maximum: [5, 2],
            },
            HydrogenCarbonBand {
                component: N,
                minimum: [2, 1],
                maximum: [2, 1],
            },
            HydrogenCarbonBand {
                component: A,
                minimum: [1, 1],
                maximum: [3, 2],
            },
            HydrogenCarbonBand {
                component: COKE,
                minimum: [1, 4],
                maximum: [1, 3],
            },
        ],
        feed_quality: ElementQualitySpec::new(vec![ElementMassFractionLimit {
            passport: PassportId::parse("PP-SITE-000001-REF-1-feed-sulfur").unwrap(),
            element: 16,
            maximum_numerator: 1,
            maximum_denominator: 2_000_000,
        }])
        .unwrap(),
        denominator: 1_000_000,
    }
}

pub fn card(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    config: ReformerConfig,
) -> ReformerCard {
    ReformerCard::new(layout, weights, reactions(layout, source("v1")), config).unwrap()
}

pub fn attributed(carbon: i64, hydrogen: i64) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol: [carbon, hydrogen, 0, 0, 0, 0, 0],
        ash_ug: 0,
    }
}

pub fn feed(
    layout: &ComponentLayout,
    paraffin: i64,
    naphthene: i64,
    aromatic: i64,
) -> StreamInventory {
    StreamInventory::new(
        layout,
        [
            (P, attributed(7 * paraffin, 16 * paraffin)),
            (N, attributed(7 * naphthene, 14 * naphthene)),
            (A, attributed(7 * aromatic, 8 * aromatic)),
        ],
        [],
    )
    .unwrap()
}

pub fn empty(layout: &ComponentLayout) -> StreamInventory {
    StreamInventory::new(layout, [], []).unwrap()
}

pub fn component_atoms(inventory: &StreamInventory, component: ComponentIx) -> [i64; 7] {
    match inventory.rows().get(&component) {
        Some(MaterialAmount::Attributed { bulk_umol, .. }) => *bulk_umol,
        None => [0; 7],
        _ => panic!("attributed test component expected"),
    }
}

pub fn species_nmol(inventory: &StreamInventory, component: ComponentIx) -> i128 {
    match inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined test species expected"),
    }
}

use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::hydrotreater::{HydrotreaterKernel, HydrotreaterOperation};
use forl_flowsheet::network::reformer::{ReformerKernel, ReformerOperation, ReformerRouting};
use forl_thermo_bridge::solid::{SolidCaloricCard, SolidCaloricCoefficients};
use forl_unitops::hydrotreater::{
    HdsCoefficients, HdsDomain, HdsKinetics, HdsStoichiometry, HydrotreaterCard,
    HydrotreaterComponent, RefractorySulfur,
};

const CALORIC: [(ComponentIx, f64, f64); 9] = [
    (P, -2_400_000.0, 2000.0),
    (N, -1_800_000.0, 2000.0),
    (A, 0.0, 2000.0),
    (H2, 0.0, 14_000.0),
    (PROPANE, -3_000_000.0, 2500.0),
    (BUTANE, -3_000_000.0, 2500.0),
    (N2, 0.0, 1000.0),
    (H2S, -1_000_000.0, 1200.0),
    (OIL, 0.0, 2000.0),
];

pub struct Materials {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub reference: EnthalpyReferenceId,
    pub caloric: CaloricPackage,
    pub coke_caloric: SolidCaloricCard,
}

impl Materials {
    pub fn new() -> Self {
        let (layout, weights) = context();
        let mut identity = Encoder::new();
        identity.field(layout.digest().as_bytes());
        identity.field(weights.digest().as_bytes());
        identity.field(&300.0f64.to_bits().to_le_bytes());
        for (component, formation, cp) in CALORIC {
            identity.field(&component.0.to_le_bytes());
            identity.field(&formation.to_bits().to_le_bytes());
            identity.field(&cp.to_bits().to_le_bytes());
        }
        let reference = EnthalpyReferenceId(Digest32::of(
            "forl.reformer-hydrogen.synthetic-reference",
            &identity.into_bytes(),
        ));
        let domain = CaloricDomain {
            minimum_temperature_k: 250.0,
            maximum_temperature_k: 1000.0,
            minimum_pressure_pa: 100_000.0,
            maximum_pressure_pa: 5_000_000.0,
        };
        let caloric = CaloricPackage::new(
            &layout,
            reference,
            CALORIC
                .into_iter()
                .map(|(component, formation, cp)| {
                    (
                        component,
                        CaloricCard::new(
                            reference,
                            CaloricCoefficients {
                                reference_temperature_k: 300.0,
                                liquid_reference_j_per_kg: formation,
                                vaporization_at_reference_j_per_kg: 0.0,
                                liquid_cp_j_per_kg_k: cp,
                                vapor_cp_j_per_kg_k: cp,
                            },
                            domain,
                        )
                        .unwrap(),
                    )
                })
                .collect(),
            BTreeMap::new(),
        )
        .unwrap();
        let coke_caloric = SolidCaloricCard::new(
            reference,
            SolidCaloricCoefficients {
                reference_temperature_k: 300.0,
                reference_pressure_pa: 100_000.0,
                reference_enthalpy_j_per_kg: 0.0,
                heat_capacity_j_per_kg_k: 1000.0,
                density_kg_per_m3: 1000.0,
            },
            domain,
        )
        .unwrap();
        Self {
            layout,
            weights,
            reference,
            caloric,
            coke_caloric,
        }
    }

    pub fn energy_card(&self, name: &str) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(name).unwrap(),
                digest: Digest32::of("forl.reformer-hydrogen.card", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    pub fn naphtha(&self) -> StreamInventory {
        feed(&self.layout, 1_000_000, 1_000_000, 500_000)
    }

    pub fn oil(&self) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [(
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: [100_000_000, 200_000_000, OIL_SULFUR_UMOL, 0, 0, 0, 0],
                    ash_ug: 0,
                },
            )],
            [],
        )
        .unwrap()
    }

    pub fn inlet(
        &self,
        inventory: StreamInventory,
        temperature_k: f64,
        phase: CaloricPhase,
    ) -> ProcessStream {
        let enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                temperature_k,
                PRESSURE_PA as f64,
                phase,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    pub fn coke_state(&self, inventory: StreamInventory, temperature_k: f64) -> ProcessHoldup {
        let energy = self
            .coke_caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                temperature_k,
                PRESSURE_PA as f64,
            )
            .unwrap()
            .internal_energy;
        ProcessHoldup { inventory, energy }
    }

    pub fn reformer(&self, ron_target: f64) -> ReformerKernel<'_> {
        ReformerKernel::new(
            &self.layout,
            EnergyCard::new(source("v1"), self.reference, 0).unwrap(),
            card(&self.layout, &self.weights, configuration()),
            &self.weights,
            &self.caloric,
            self.coke_caloric,
            ReformerRouting {
                gas_components: vec![H2, N2],
                lpg_components: vec![PROPANE, BUTANE],
            },
            ReformerOperation {
                ron_target,
                pressure_pa: PRESSURE_PA as f64,
                heat_duty_j: [-100_000_000, 100_000_000],
            },
        )
        .unwrap()
    }

    pub fn hydrotreater(&self) -> HydrotreaterKernel<'_> {
        let energy = self.energy_card("card:ht:l1:reformer-hydrogen-consumer@0.1.0");
        let reactor = HydrotreaterCard::new(
            energy.unit_card().clone(),
            &self.layout,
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
                    reference_hydrogen_pressure_pa: PRESSURE_PA as f64,
                    hydrogen_pressure_order: 1.0,
                    lhsv_exponent: 1.0,
                    refractory_inhibition: 0.0,
                },
                HdsDomain {
                    temperature_k: [500.0, 700.0],
                    hydrogen_partial_pressure_pa: [1.0, PRESSURE_PA as f64],
                    lhsv_per_hour: [0.5, 2.0],
                    inlet_sulfur_ppmw: [0.0, 1_000_000.0],
                },
            )
            .unwrap(),
            [1.0, 3.0],
            1_000_000_000,
        )
        .unwrap();
        HydrotreaterKernel::new(
            &self.layout,
            energy,
            reactor,
            RefractorySulfur::new(&self.layout, &self.oil(), [(OIL, 200_000)]).unwrap(),
            &self.weights,
            &self.caloric,
            [H2, H2S, N2],
            HydrotreaterOperation {
                temperature_k: 600.0,
                pressure_pa: PRESSURE_PA as f64,
                lhsv_per_hour: 1.0,
                activity: 1.0,
                heat_duty_j: [-100_000_000, 100_000_000],
            },
        )
        .unwrap()
    }
}

impl Default for Materials {
    fn default() -> Self {
        Self::new()
    }
}
