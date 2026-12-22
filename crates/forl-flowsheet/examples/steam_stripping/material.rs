//! Synthetic caloric and stripping inputs; no IF97 or phase certification.
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::stripping::{StrippingOperation, SwsKernel};
use forl_flowsheet::network::*;
use forl_unitops::sws::{SwsCard, SwsRecoveryPoint, SwsSpecies, SwsSpecification};
use std::collections::BTreeMap;

pub const WATER: ComponentIx = ComponentIx(0);
pub const H2S: ComponentIx = ComponentIx(1);
pub const NH3: ComponentIx = ComponentIx(2);
pub const HP_PRESSURE_PA: u64 = 2_500_000;
pub const LP_PRESSURE_PA: u64 = 500_000;
pub const SOUR_WATER_UMOL: i64 = 30_000_000;
pub const SOUR_H2S_UMOL: i64 = 1_000_000;
pub const SOUR_NH3_UMOL: i64 = 400_000;
const DATA: [(ComponentIx, f64, f64, f64); 3] = [
    (WATER, 2_800_000.0, 4200.0, 2000.0),
    (H2S, 100_000.0, 1000.0, 1000.0),
    (NH3, 100_000.0, 1000.0, 1000.0),
];

pub struct Materials {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub reference: EnthalpyReferenceId,
    pub caloric: CaloricPackage,
}

impl Materials {
    pub fn new() -> Self {
        let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("steam-stripping", b"layout-v1"),
            },
            vec![
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
                (H2S, species("H2S", vec![(1, 2), (16, 1)])),
                (NH3, species("NH3", vec![(1, 3), (7, 1)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("steam-stripping", b"weights-v1"),
            &[
                (1, 1_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (16, 32_000_000),
            ],
        )
        .unwrap();
        let mut identity = Encoder::new();
        identity.field(layout.digest().as_bytes());
        identity.field(weights.digest().as_bytes());
        identity.field(&300.0f64.to_bits().to_le_bytes());
        for (component, latent, liquid_cp, vapor_cp) in DATA {
            identity.field(&component.0.to_le_bytes());
            for value in [latent, liquid_cp, vapor_cp] {
                identity.field(&value.to_bits().to_le_bytes());
            }
        }
        let reference = EnthalpyReferenceId(Digest32::of(
            "steam-stripping.caloric-reference",
            &identity.into_bytes(),
        ));
        let caloric = CaloricPackage::new(
            &layout,
            reference,
            DATA.into_iter()
                .map(|(component, latent, liquid_cp, vapor_cp)| {
                    (
                        component,
                        CaloricCard::new(
                            reference,
                            CaloricCoefficients {
                                reference_temperature_k: 300.0,
                                liquid_reference_j_per_kg: 0.0,
                                vaporization_at_reference_j_per_kg: latent,
                                liquid_cp_j_per_kg_k: liquid_cp,
                                vapor_cp_j_per_kg_k: vapor_cp,
                            },
                            CaloricDomain {
                                minimum_temperature_k: 250.0,
                                maximum_temperature_k: 600.0,
                                minimum_pressure_pa: 100_000.0,
                                maximum_pressure_pa: 5_000_000.0,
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
            reference,
            caloric,
        }
    }

    pub fn card(&self, name: &str) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(name).unwrap(),
                digest: Digest32::of("steam-stripping.source-card", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    pub fn stream(
        &self,
        rows: &[(ComponentIx, i64)],
        temperature_k: f64,
        pressure_pa: u64,
        phase: CaloricPhase,
    ) -> ProcessStream {
        let inventory = StreamInventory::new(
            &self.layout,
            rows.iter().map(|(ix, umol)| {
                (
                    *ix,
                    MaterialAmount::Species {
                        umol: *umol,
                        carry_nmol: 0,
                    },
                )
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
                pressure_pa as f64,
                phase,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    pub fn stripper(&self) -> SwsKernel<'_> {
        let card = SwsCard::new(
            &self.layout,
            SwsSpecification {
                species: SwsSpecies {
                    water: WATER,
                    hydrogen_sulfide: H2S,
                    ammonia: NH3,
                },
                liquid_inerts: Default::default(),
                temperature_k: 400.0,
                pressure_pa: LP_PRESSURE_PA as f64,
                recovery_points: [
                    (0.0, 0.0, 0.0),
                    (0.1, 0.5, 0.25),
                    (0.2, 0.9, 0.75),
                    (1.0, 1.0, 1.0),
                ]
                .map(|(ratio, sulfur, ammonia)| SwsRecoveryPoint {
                    steam_to_water_molar_ratio: ratio,
                    hydrogen_sulfide_recovery: sulfur,
                    ammonia_recovery: ammonia,
                })
                .into(),
                recovery_denominator: 1_000_000,
                maximum_sour_feed_nmol: Some(40_000_000_000),
                maximum_steam_nmol: Some(10_000_000_000),
            },
        )
        .unwrap();
        SwsKernel::new(
            &self.layout,
            self.card("card:sws:l1:steam-cascade@0.1.0"),
            card,
            &self.weights,
            &self.caloric,
            StrippingOperation {
                temperature_k: 400.0,
                pressure_pa: LP_PRESSURE_PA as f64,
                heat_duty_j: [-10_000_000, 10_000_000],
            },
        )
        .unwrap()
    }
}
