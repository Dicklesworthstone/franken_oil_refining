//! Explicit synthetic material, caloric and fuel data for the utility graph.
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::*;
use forl_unitops::combustion::{
    CombustionCard, CombustionDomain, CombustionFuel, CombustionSpecies, CombustionTarget,
};
use std::collections::BTreeMap;

pub const H2: ComponentIx = ComponentIx(0);
pub const CH4: ComponentIx = ComponentIx(1);
pub const CO: ComponentIx = ComponentIx(2);
pub const CO2: ComponentIx = ComponentIx(3);
pub const N2: ComponentIx = ComponentIx(4);
pub const O2: ComponentIx = ComponentIx(5);
pub const WATER: ComponentIx = ComponentIx(6);
pub const C2H6: ComponentIx = ComponentIx(7);
pub const H2S: ComponentIx = ComponentIx(8);
pub const SO2: ComponentIx = ComponentIx(9);
pub const OIL: ComponentIx = ComponentIx(10);
pub const PRESSURE_PA: f64 = 150_000.0;
pub const PSA_PRESSURE_PA: f64 = 2_500_000.0;
pub const PROCESS_UMOL: i64 = 5_000_000;
pub const PROCESS_HEAT_CAPACITY_J_PER_K: f64 = 1420.0;

/// Synthetic lower heating values, consistent with the shared formation set:
/// fuel/oxygen at 300 K -> CO2, vapor H2O and SO2 at 300 K. These values guide
/// header dispatch only. The heater derives actual heat from its material ports.
pub fn heating_values() -> BTreeMap<ComponentIx, u64> {
    BTreeMap::from([
        (H2, 180_000),
        (CH4, 800_000),
        (CO, 440_000),
        (C2H6, 1_420_000),
        (H2S, 500_000),
        (CO2, 0),
        (N2, 0),
        (O2, 0),
        (WATER, 0),
        (SO2, 0),
    ])
}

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
            digest: Digest32::of("forl.fuel-utilities.fixture", b"material-v1"),
        };
        let molecule = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            revision.clone(),
            vec![
                (H2, molecule("H2", vec![(1, 2)])),
                (CH4, molecule("CH4", vec![(1, 4), (6, 1)])),
                (CO, molecule("CO", vec![(6, 1), (8, 1)])),
                (CO2, molecule("CO2", vec![(6, 1), (8, 2)])),
                (N2, molecule("N2", vec![(7, 2)])),
                (O2, molecule("O2", vec![(8, 2)])),
                (WATER, molecule("H2O", vec![(1, 2), (8, 1)])),
                (C2H6, molecule("C2H6", vec![(1, 6), (6, 2)])),
                (H2S, molecule("H2S", vec![(1, 2), (16, 1)])),
                (SO2, molecule("SO2", vec![(8, 2), (16, 1)])),
                (OIL, molecule("C10H22", vec![(1, 22), (6, 10)])),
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
        let coefficients: BTreeMap<_, _> = layout
            .slots()
            .iter()
            .map(|(component, _)| {
                let formation = match *component {
                    CO2 => -10_000_000.0,
                    WATER => -12_000_000.0,
                    SO2 => -5_000_000.0,
                    _ => 0.0,
                };
                let cp = if *component == OIL { 2000.0 } else { 1000.0 };
                (
                    *component,
                    CaloricCoefficients {
                        reference_temperature_k: 300.0,
                        liquid_reference_j_per_kg: formation,
                        vaporization_at_reference_j_per_kg: if *component == WATER {
                            2_000_000.0
                        } else {
                            0.0
                        },
                        liquid_cp_j_per_kg_k: cp,
                        vapor_cp_j_per_kg_k: cp,
                    },
                )
            })
            .collect();
        let mut identity = Encoder::new();
        identity.field(layout.digest().as_bytes());
        identity.field(weights.digest().as_bytes());
        for (component, row) in &coefficients {
            identity.field(&component.0.to_le_bytes());
            for value in [
                row.reference_temperature_k,
                row.liquid_reference_j_per_kg,
                row.vaporization_at_reference_j_per_kg,
                row.liquid_cp_j_per_kg_k,
                row.vapor_cp_j_per_kg_k,
            ] {
                identity.field(&value.to_bits().to_le_bytes());
            }
        }
        let reference = EnthalpyReferenceId(Digest32::of(
            "forl.fuel-utilities.synthetic-reference",
            &identity.into_bytes(),
        ));
        let caloric = CaloricPackage::new(
            &layout,
            reference,
            coefficients
                .into_iter()
                .map(|(component, row)| {
                    (
                        component,
                        CaloricCard::new(
                            reference,
                            row,
                            CaloricDomain {
                                minimum_temperature_k: 250.0,
                                maximum_temperature_k: 1800.0,
                                minimum_pressure_pa: 100_000.0,
                                maximum_pressure_pa: 3_000_000.0,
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

    pub fn mixer_card(&self) -> EnergyCard {
        self.card_at_rung("relief-mix", "l0")
    }

    fn card_at_rung(&self, service: &str, rung: &str) -> EnergyCard {
        let name = format!("card:{service}:{rung}:fuel-utilities@0.1.0");
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(&name).unwrap(),
                digest: Digest32::of("forl.fuel-utilities.fixture", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    pub fn combustion(&self, service: &str, numerator: u32, denominator: u32) -> CombustionCard {
        let fuels = vec![
            CombustionFuel::Hydrogen(H2),
            CombustionFuel::CarbonMonoxide(CO),
            CombustionFuel::Hydrocarbon {
                component: CH4,
                species: SpeciesToken::parse("CH4").unwrap(),
                carbon: 1,
                hydrogen: 4,
            },
            CombustionFuel::Hydrocarbon {
                component: C2H6,
                species: SpeciesToken::parse("C2H6").unwrap(),
                carbon: 2,
                hydrogen: 6,
            },
            CombustionFuel::HydrogenSulfide(H2S),
        ];
        let targets = fuels
            .iter()
            .map(|fuel| CombustionTarget {
                fuel: fuel.component(),
                numerator,
                denominator,
            })
            .collect();
        CombustionCard::new(
            self.card(service).unit_card().clone(),
            &self.layout,
            CombustionSpecies {
                oxygen: O2,
                water: WATER,
                carbon_dioxide: CO2,
                sulfur_dioxide: SO2,
            },
            fuels,
            [N2],
            targets,
            CombustionDomain {
                temperature_k: [300.0, 1800.0],
                maximum_feed_nmol: Some(100_000_000_000),
            },
        )
        .unwrap()
    }

    pub fn stream(
        &self,
        rows: &[(ComponentIx, i64, i16)],
        temperature_k: f64,
        pressure_pa: f64,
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
                pressure_pa,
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
