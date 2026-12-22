//! Supplied synthetic FCC material and caloric data for the native graph example.
//! The hydrocarbon row is an unresolved CHSN pool, not a gasoline assay.

use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::*;
use std::collections::BTreeMap;

pub const OIL: ComponentIx = ComponentIx(0);
pub const O2: ComponentIx = ComponentIx(1);
pub const N2: ComponentIx = ComponentIx(2);
pub const CO2: ComponentIx = ComponentIx(3);
pub const CO: ComponentIx = ComponentIx(4);
pub const H2O: ComponentIx = ComponentIx(5);
pub const SO2: ComponentIx = ComponentIx(6);
pub const HYDROCARBONS: ComponentIx = ComponentIx(7);
pub const PRESSURE_PA: f64 = 200_000.0;
pub const NOMINAL_OXYGEN_UMOL: i64 = 400_000_000;
pub const NOMINAL_NITROGEN_UMOL: i64 = 1_504_000_000;
pub const STEAM_UMOL: i64 = 111_012_433;

// Formation terms and constant heat capacities are declared fixture inputs.
// They are not fitted to make the reduced FCC heat model close. The adapter
// reports and bounds the additional actual service needed on this reference.
const CALORIC: [(ComponentIx, f64, f64); 8] = [
    (OIL, 0.0, 2_000.0),
    (O2, 0.0, 1_050.0),
    (N2, 0.0, 1_050.0),
    (CO2, -8_940_000.0, 1_100.0),
    (CO, -3_945_000.0, 1_100.0),
    (H2O, -13_420_000.0, 2_100.0),
    (SO2, -4_635_000.0, 1_000.0),
    (HYDROCARBONS, 0.0, 2_000.0),
];

pub struct Materials {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub reference: EnthalpyReferenceId,
    pub caloric: CaloricPackage,
}

impl Materials {
    pub fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("fcc-native-synthetic").unwrap(),
            digest: Digest32::of("forl.fcc-native.fixture", b"CHSN-and-dry-air-v1"),
        };
        let molecule = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into_boxed_slice(),
            standard_state: ReferenceKind::parse("synthetic-gas").unwrap(),
        };
        let layout = ComponentLayout::new(
            revision.clone(),
            vec![
                (
                    OIL,
                    ComponentKind::AttributedLump {
                        class: ReferenceKind::parse("unresolved-hydrocarbon-pool").unwrap(),
                        card: revision.clone(),
                    },
                ),
                (O2, molecule("O2", vec![(8, 2)])),
                (N2, molecule("N2", vec![(7, 2)])),
                (CO2, molecule("CO2", vec![(6, 1), (8, 2)])),
                (CO, molecule("CO", vec![(6, 1), (8, 1)])),
                (H2O, molecule("H2O", vec![(1, 2), (8, 1)])),
                (SO2, molecule("SO2", vec![(8, 2), (16, 1)])),
                (
                    HYDROCARBONS,
                    ComponentKind::AttributedLump {
                        class: ReferenceKind::parse("unresolved-cracked-hydrocarbons").unwrap(),
                        card: revision.clone(),
                    },
                ),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("forl.fcc-native.weights", b"CHSNO-v1"),
            &[
                (1, 1_008_000),
                (6, 12_011_000),
                (7, 14_007_000),
                (8, 15_999_000),
                (16, 32_060_000),
            ],
        )
        .unwrap();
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
            "forl.fcc-native.synthetic-reference",
            &identity.into_bytes(),
        ));
        let domain = CaloricDomain {
            minimum_temperature_k: 250.0,
            maximum_temperature_k: 1_200.0,
            minimum_pressure_pa: 100_000.0,
            maximum_pressure_pa: 500_000.0,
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
        Self {
            layout,
            weights,
            reference,
            caloric,
        }
    }

    pub fn energy_card(&self, name: &str) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(name).unwrap(),
                digest: Digest32::of("forl.fcc-native.card", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    pub fn feed(&self) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [(
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: [
                        2_864_000_000,
                        4_762_000_000,
                        18_715_000,
                        14_278_000,
                        0,
                        0,
                        0,
                    ],
                    ash_ug: 0,
                },
            )],
            [],
        )
        .unwrap()
    }

    pub fn air(&self, oxygen_umol: i64, nitrogen_umol: i64) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [
                (
                    O2,
                    MaterialAmount::Species {
                        umol: oxygen_umol,
                        carry_nmol: 0,
                    },
                ),
                (
                    N2,
                    MaterialAmount::Species {
                        umol: nitrogen_umol,
                        carry_nmol: 0,
                    },
                ),
            ],
            [],
        )
        .unwrap()
    }

    pub fn steam(&self) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [(
                H2O,
                MaterialAmount::Species {
                    umol: STEAM_UMOL,
                    carry_nmol: 0,
                },
            )],
            [],
        )
        .unwrap()
    }

    pub fn inlet(&self, inventory: StreamInventory, temperature_k: f64) -> ProcessStream {
        let enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                temperature_k,
                PRESSURE_PA,
                CaloricPhase::Vapor,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }
}

impl Default for Materials {
    fn default() -> Self {
        Self::new()
    }
}

pub fn species_nmol(inventory: &StreamInventory, component: ComponentIx) -> i128 {
    match inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1_000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined fixture species expected"),
    }
}
