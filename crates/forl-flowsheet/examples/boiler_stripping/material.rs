//! Supplied synthetic molecular, caloric and recovery data for the boiler chain.
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::stripping::{StrippingOperation, SwsKernel};
use forl_flowsheet::network::*;
use forl_unitops::combustion::{
    CombustionCard, CombustionDomain, CombustionFuel, CombustionSpecies, CombustionTarget,
};
use forl_unitops::sws::{SwsCard, SwsRecoveryPoint, SwsSpecies, SwsSpecification};
use std::collections::BTreeMap;

pub const WATER: ComponentIx = ComponentIx(0);
pub const H2S: ComponentIx = ComponentIx(1);
pub const NH3: ComponentIx = ComponentIx(2);
pub const CH4: ComponentIx = ComponentIx(3);
pub const O2: ComponentIx = ComponentIx(4);
pub const N2: ComponentIx = ComponentIx(5);
pub const CO2: ComponentIx = ComponentIx(6);
pub const SO2: ComponentIx = ComponentIx(7);
pub const STEAM_PRESSURE_PA: u64 = 3_000_000;
pub const HP_PRESSURE_PA: u64 = 2_500_000;
pub const LP_PRESSURE_PA: u64 = 500_000;
pub const SOUR_WATER_UMOL: i64 = 30_000_000;
pub const SOUR_H2S_UMOL: i64 = 1_000_000;
pub const SOUR_NH3_UMOL: i64 = 400_000;

// component, liquid formation datum, vaporization at300K, liquid cp, vapor cp.
// The arbitrary CO2 datum supplies the declared synthetic reaction heat. No
// HHV/LHV number is added separately to the common-reference energy balance.
const DATA: [(ComponentIx, f64, f64, f64, f64); 8] = [
    (WATER, 0.0, 2_800_000.0, 4200.0, 2000.0),
    (H2S, 0.0, 100_000.0, 1000.0, 1000.0),
    (NH3, 0.0, 100_000.0, 1000.0, 1000.0),
    (CH4, 0.0, 0.0, 1000.0, 1000.0),
    (O2, 0.0, 0.0, 1000.0, 1000.0),
    (N2, 0.0, 0.0, 1000.0, 1000.0),
    (CO2, -10_000_000.0, 0.0, 1000.0, 1000.0),
    (SO2, -5_000_000.0, 0.0, 1000.0, 1000.0),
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
                digest: Digest32::of("boiler-stripping", b"layout-v1"),
            },
            vec![
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
                (H2S, species("H2S", vec![(1, 2), (16, 1)])),
                (NH3, species("NH3", vec![(1, 3), (7, 1)])),
                (CH4, species("CH4", vec![(1, 4), (6, 1)])),
                (O2, species("O2", vec![(8, 2)])),
                (N2, species("N2", vec![(7, 2)])),
                (CO2, species("CO2", vec![(6, 1), (8, 2)])),
                (SO2, species("SO2", vec![(8, 2), (16, 1)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("boiler-stripping", b"weights-v1"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (16, 32_000_000),
            ],
        )
        .unwrap();
        let mut identity = Encoder::new();
        identity.field(layout.digest().as_bytes());
        identity.field(weights.digest().as_bytes());
        for (component, formation, latent, liquid_cp, vapor_cp) in DATA {
            identity.field(&component.0.to_le_bytes());
            for value in [300.0, formation, latent, liquid_cp, vapor_cp] {
                identity.field(&value.to_bits().to_le_bytes());
            }
        }
        let reference = EnthalpyReferenceId(Digest32::of(
            "boiler-stripping.caloric-reference",
            &identity.into_bytes(),
        ));
        let caloric = CaloricPackage::new(
            &layout,
            reference,
            DATA.into_iter()
                .map(|(component, formation, latent, liquid_cp, vapor_cp)| {
                    (
                        component,
                        CaloricCard::new(
                            reference,
                            CaloricCoefficients {
                                reference_temperature_k: 300.0,
                                liquid_reference_j_per_kg: formation,
                                vaporization_at_reference_j_per_kg: latent,
                                liquid_cp_j_per_kg_k: liquid_cp,
                                vapor_cp_j_per_kg_k: vapor_cp,
                            },
                            CaloricDomain {
                                minimum_temperature_k: 250.0,
                                maximum_temperature_k: 1200.0,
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
                digest: Digest32::of("boiler-stripping.source-card", name.as_bytes()),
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

    pub fn burner(&self, source: UnitCardRef) -> CombustionCard {
        CombustionCard::new(
            source,
            &self.layout,
            CombustionSpecies {
                oxygen: O2,
                water: WATER,
                carbon_dioxide: CO2,
                sulfur_dioxide: SO2,
            },
            vec![CombustionFuel::Hydrocarbon {
                component: CH4,
                species: SpeciesToken::parse("CH4").unwrap(),
                carbon: 1,
                hydrogen: 4,
            }],
            [N2],
            vec![CombustionTarget {
                fuel: CH4,
                numerator: 1,
                denominator: 1,
            }],
            CombustionDomain {
                temperature_k: [250.0, 1200.0],
                maximum_feed_nmol: None,
            },
        )
        .unwrap()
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
            self.card("card:sws:l1:fired-steam@0.1.0"),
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
