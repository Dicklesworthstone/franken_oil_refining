//! Shared synthetic material and caloric data for the treatment integration.

use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::*;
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
pub const MEA: ComponentIx = ComponentIx(11);
pub const PRESSURE_PA: f64 = 150_000.0;
pub const DUTY_J: [i64; 2] = [-100_000_000, 100_000_000];

// Component, reference liquid enthalpy J/kg, cp J/(kg K), latent J/kg.
// All values are invented fixture data, including the MEA formation energy.
const CALORIC_DATA: [(ComponentIx, f64, f64, f64); 12] = [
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
    (MEA, -4_000_000.0, 2500.0, 0.0),
];

pub struct Fixture {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub caloric: CaloricPackage,
    pub reference: EnthalpyReferenceId,
}

impl Fixture {
    pub fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("forl.sulfur-treatment.fixture", b"material-v1"),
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
                (MEA, species("MEA", vec![(1, 7), (6, 2), (7, 1), (8, 1)])),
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
        let mut data = Encoder::new();
        data.field(layout.digest().as_bytes());
        data.field(weights.digest().as_bytes());
        data.field(&300.0f64.to_bits().to_le_bytes());
        for (component, formation, cp, latent) in CALORIC_DATA {
            data.field(&component.0.to_le_bytes());
            for value in [formation, cp, latent] {
                data.field(&value.to_bits().to_le_bytes());
            }
        }
        let reference = EnthalpyReferenceId(Digest32::of(
            "forl.sulfur-treatment.synthetic-reference",
            &data.into_bytes(),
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
        Self {
            layout,
            weights,
            caloric,
            reference,
        }
    }

    pub fn card(&self, service: &str) -> EnergyCard {
        self.card_at_rung(service, "l1")
    }

    pub fn l0_card(&self, service: &str) -> EnergyCard {
        self.card_at_rung(service, "l0")
    }

    fn card_at_rung(&self, service: &str, rung: &str) -> EnergyCard {
        let name = format!("card:{service}:{rung}:sulfur-treatment@0.1.0");
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(&name).unwrap(),
                digest: Digest32::of("forl.sulfur-treatment.fixture", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    pub fn stream(
        &self,
        rows: &[(ComponentIx, i64, i16)],
        temperature_k: f64,
        phase: CaloricPhase,
    ) -> ProcessStream {
        let inventory = StreamInventory::new(
            &self.layout,
            rows.iter().map(|&(component, umol, carry_nmol)| {
                (component, MaterialAmount::Species { umol, carry_nmol })
            }),
            [],
        )
        .unwrap();
        let enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                temperature_k,
                PRESSURE_PA,
                phase,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }
}
