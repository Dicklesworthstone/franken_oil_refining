//! Supplied synthetic oil, gas and caloric data for the dispatch fixture.
//! These characterize accounting examples, not a calibrated refinery.
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::hydrotreater::{HydrotreaterKernel, HydrotreaterOperation};
use forl_flowsheet::network::*;
use forl_unitops::hydrotreater::{
    HdsCoefficients, HdsDomain, HdsKinetics, HdsStoichiometry, HydrotreaterCard,
    HydrotreaterComponent, RefractorySulfur,
};
use std::collections::BTreeMap;

pub const OIL: ComponentIx = ComponentIx(0);
pub const H2: ComponentIx = ComponentIx(1);
pub const H2S: ComponentIx = ComponentIx(2);
pub const N2: ComponentIx = ComponentIx(3);
pub const PRESSURE_PA: u64 = 2_500_000;
pub const OIL_SULFUR_UMOL: i64 = 1_000_000;
const DATA: [(ComponentIx, f64, f64); 4] = [
    (OIL, 0.0, 2000.0),
    (H2, 0.0, 14_000.0),
    (H2S, -1_000_000.0, 1200.0),
    (N2, 0.0, 1000.0),
];

pub struct Materials {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub reference: EnthalpyReferenceId,
    pub caloric: CaloricPackage,
    pub oil: StreamInventory,
}

impl Materials {
    pub fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("forl.hydrogen-dispatch.fixture", b"material-v1"),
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
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            revision.digest,
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (16, 32_000_000),
            ],
        )
        .unwrap();
        let mut identity = Encoder::new();
        identity.field(layout.digest().as_bytes());
        identity.field(weights.digest().as_bytes());
        identity.field(&300.0f64.to_bits().to_le_bytes());
        for (component, formation, cp) in DATA {
            identity.field(&component.0.to_le_bytes());
            identity.field(&formation.to_bits().to_le_bytes());
            identity.field(&cp.to_bits().to_le_bytes());
        }
        let reference = EnthalpyReferenceId(Digest32::of(
            "forl.hydrogen-dispatch.synthetic-reference",
            &identity.into_bytes(),
        ));
        let caloric = CaloricPackage::new(
            &layout,
            reference,
            DATA.into_iter()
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
                            CaloricDomain {
                                minimum_temperature_k: 250.0,
                                maximum_temperature_k: 1000.0,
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
        Self {
            layout,
            weights,
            reference,
            caloric,
            oil,
        }
    }

    pub fn card(&self, name: &str) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(name).unwrap(),
                digest: Digest32::of("forl.hydrogen-dispatch.fixture", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    pub fn gas(&self, hydrogen_umol: i64, nitrogen_umol: i64) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [
                (
                    H2,
                    MaterialAmount::Species {
                        umol: hydrogen_umol,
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

    pub fn inlet(
        &self,
        inventory: StreamInventory,
        temperature_k: f64,
        pressure_pa: u64,
        phase: CaloricPhase,
    ) -> ProcessStream {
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

    pub fn hydrotreater(&self, name: &str) -> HydrotreaterKernel<'_> {
        let energy = self.card(name);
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
            RefractorySulfur::new(&self.layout, &self.oil, [(OIL, 200_000)]).unwrap(),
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
