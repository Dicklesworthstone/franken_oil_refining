//! Synthetic two-bed charge and common caloric reference for the six-unit train.

use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricError, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::gas_plant::GasPlantState;
use forl_flowsheet::network::gas_plant::absorber::{
    AbsorberKernel, AbsorberModel, AbsorberOperation,
};
use forl_flowsheet::network::hdn::{HdnKernel, HdnOperation};
use forl_flowsheet::network::hydrotreater::{
    HydrotreaterKernel, HydrotreaterKernelError, HydrotreaterOperation,
};
use forl_flowsheet::network::stripping::{StrippingOperation, SwsKernel};
use forl_flowsheet::network::thermal::{PtFlashSettings, ThermalFlashKernel, ThermalFlashModel};
use forl_flowsheet::network::*;
use forl_unitops::gas_plant::{AbsorberBinding, AbsorberOperation as Contact, MolarBasis};
use forl_unitops::hydrodenitrogenation::{HdnCard, HdnKinetics, HdnStoichiometry};
use forl_unitops::hydrotreater::{
    HdsCoefficients, HdsDomain, HdsKinetics, HdsStoichiometry, HydrotreaterCard,
    HydrotreaterComponent::{Oil, Unreacted},
    RefractorySulfur,
};
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
use forl_unitops::sws::{SwsCard, SwsRecoveryPoint, SwsSpecies, SwsSpecification};
use std::collections::BTreeMap;

pub const OIL: ComponentIx = ComponentIx(0);
pub const H2: ComponentIx = ComponentIx(1);
pub const H2S: ComponentIx = ComponentIx(2);
pub const NH3: ComponentIx = ComponentIx(3);
pub const WATER: ComponentIx = ComponentIx(4);
// Additional roles are installed only by the coupled sulfur-recovery example.
pub const O2: ComponentIx = ComponentIx(5);
pub const N2: ComponentIx = ComponentIx(6);
pub const SO2: ComponentIx = ComponentIx(7);
pub const SULFUR: ComponentIx = ComponentIx(8);
pub const CO: ComponentIx = ComponentIx(9);
pub const CO2: ComponentIx = ComponentIx(10);
pub const CH4: ComponentIx = ComponentIx(11);
pub const MEA: ComponentIx = ComponentIx(12);
pub const CHARGE_UMOL: [i64; 7] = [100_000_000, 200_000_000, 1_000_000, 250_000, 0, 0, 0];
pub const HIGH_PA: f64 = 4_000_000.0;
pub const LOW_PA: f64 = 200_000.0;
const DUTY_J: [i64; 2] = [-10_000_000, 10_000_000];

// Liquid datum and vaporization in J/kg, then liquid and vapor Cp in J/(kg K).
const DATA: [(ComponentIx, f64, f64, f64, f64); 5] = [
    (OIL, 0.0, 0.0, 2000.0, 2000.0),
    (H2, 0.0, 0.0, 14_000.0, 14_000.0),
    (H2S, -700_000.0, 100_000.0, 1000.0, 1000.0),
    (NH3, -2_800_000.0, 100_000.0, 2000.0, 2000.0),
    (WATER, 0.0, 2_300_000.0, 4200.0, 2000.0),
];

pub struct Materials {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub reference: EnthalpyReferenceId,
    pub(super) caloric: CaloricPackage,
}

#[allow(
    dead_code,
    reason = "each file that includes this module uses its own part of it"
)]
enum Train {
    Oil,
    Sulfur,
    Polished,
}

/// Shared synthetic weight edition across the hydroprocessing and residue legs.
/// A new crude revision changes the oil characterization, never these weights.
pub fn atomic_weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("forl.hydroprocessing.layout", b"v1"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (16, 32_000_000),
        ],
    )
    .unwrap()
}

impl Materials {
    pub fn new() -> Self {
        Self::build(Train::Oil, None)
    }

    #[allow(dead_code)]
    pub fn with_sulfur() -> Self {
        Self::build(Train::Sulfur, None)
    }

    #[allow(dead_code)]
    pub fn for_parcel(parcel: Digest32) -> Self {
        Self::build(Train::Sulfur, Some(parcel))
    }

    #[allow(
        dead_code,
        reason = "each file that includes this module uses its own part of it"
    )]
    pub fn for_polished_parcel(parcel: Digest32) -> Self {
        Self::build(Train::Polished, Some(parcel))
    }

    fn build(train: Train, parcel: Option<Digest32>) -> Self {
        let sulfur = !matches!(train, Train::Oil);
        let revision = DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("forl.hydroprocessing.layout", b"v1"),
        };
        let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
            atoms: atoms.into(),
        };
        let oil = ComponentKind::Pseudocomponent {
            cut: ReferenceKind::parse("sour-diesel").unwrap(),
            characterization: match parcel {
                Some(digest) => DependencyRef {
                    kind: ReferenceKind::parse("assay-overhead").unwrap(),
                    digest,
                },
                None => revision.clone(),
            },
        };
        let mut slots = vec![
            (OIL, oil),
            (H2, species("H2", vec![(1, 2)])),
            (H2S, species("H2S", vec![(1, 2), (16, 1)])),
            (NH3, species("NH3", vec![(1, 3), (7, 1)])),
            (WATER, species("H2O", vec![(1, 2), (8, 1)])),
        ];
        let mut data = DATA.to_vec();
        if sulfur {
            slots.extend([
                (O2, species("O2", vec![(8, 2)])),
                (N2, species("N2", vec![(7, 2)])),
                (SO2, species("SO2", vec![(8, 2), (16, 1)])),
                (SULFUR, species("S", vec![(16, 1)])),
                (CO, species("CO", vec![(6, 1), (8, 1)])),
                (CO2, species("CO2", vec![(6, 1), (8, 2)])),
                (CH4, species("CH4", vec![(1, 4), (6, 1)])),
            ]);
            // A single high-temperature package covers every unit. Include
            // formation energy for newly formed water and keep its synthetic
            // latent heat nonnegative over the full furnace temperature box.
            data[WATER.0 as usize] = (WATER, -16_000_000.0, 2_300_000.0, 4200.0, 2800.0);
            data.extend([
                (O2, 0.0, 0.0, 910.0, 910.0),
                (N2, 0.0, 0.0, 1000.0, 1000.0),
                (SO2, -4_000_000.0, 0.0, 800.0, 800.0),
                (SULFUR, 0.0, 50_000.0, 700.0, 700.0),
                (CO, -4_000_000.0, 0.0, 1000.0, 1000.0),
                (CO2, -9_000_000.0, 0.0, 900.0, 900.0),
                (CH4, -4_000_000.0, 0.0, 2500.0, 2500.0),
            ]);
        }
        if matches!(train, Train::Polished) {
            // Keep the original train's layout, energy datum and receipts
            // unchanged when solvent service is absent.
            slots.push((MEA, species("MEA", vec![(1, 7), (6, 2), (7, 1), (8, 1)])));
            data.push((MEA, -4_000_000.0, 0.0, 2500.0, 2500.0));
        }
        let layout = ComponentLayout::new(revision.clone(), slots).unwrap();
        let weights = atomic_weights();
        let mut identity = Encoder::new();
        identity.field(layout.digest().as_bytes());
        identity.field(weights.digest().as_bytes());
        identity.field(&300.0f64.to_bits().to_le_bytes());
        for &(ix, datum, latent, liquid, vapor) in &data {
            identity.field(&ix.0.to_le_bytes());
            for value in [datum, latent, liquid, vapor] {
                identity.field(&value.to_bits().to_le_bytes());
            }
        }
        let reference = EnthalpyReferenceId(Digest32::of(
            "forl.hydroprocessing.reference",
            &identity.into_bytes(),
        ));
        let cards = data
            .into_iter()
            .map(|(ix, datum, latent, liquid, vapor)| {
                let coefficients = CaloricCoefficients {
                    reference_temperature_k: 300.0,
                    liquid_reference_j_per_kg: datum,
                    vaporization_at_reference_j_per_kg: latent,
                    liquid_cp_j_per_kg_k: liquid,
                    vapor_cp_j_per_kg_k: vapor,
                };
                let domain = CaloricDomain {
                    minimum_temperature_k: 280.0,
                    maximum_temperature_k: if sulfur { 1800.0 } else { 700.0 },
                    minimum_pressure_pa: 100_000.0,
                    maximum_pressure_pa: HIGH_PA,
                };
                (
                    ix,
                    CaloricCard::new(reference, coefficients, domain).unwrap(),
                )
            })
            .collect();
        let caloric = CaloricPackage::new(&layout, reference, cards, BTreeMap::new()).unwrap();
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
                digest: Digest32::of("forl.hydroprocessing.card", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    pub fn feed(
        &self,
        ix: ComponentIx,
        amount: MaterialAmount,
        temperature_k: f64,
        pressure_pa: f64,
        phase: CaloricPhase,
    ) -> ProcessStream {
        self.try_feed(ix, amount, temperature_k, pressure_pa, phase)
            .unwrap()
    }

    pub fn try_feed(
        &self,
        ix: ComponentIx,
        amount: MaterialAmount,
        temperature_k: f64,
        pressure_pa: f64,
        phase: CaloricPhase,
    ) -> Result<ProcessStream, CaloricError> {
        let inventory = StreamInventory::new(&self.layout, [(ix, amount)], [])
            .map_err(CaloricError::Inventory)?;
        let enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                temperature_k,
                pressure_pa,
                phase,
            )?
            .enthalpy;
        Ok(ProcessStream {
            inventory,
            enthalpy,
        })
    }

    pub fn hds(&self, oil: &StreamInventory, temperature_k: f64) -> HydrotreaterKernel<'_> {
        self.try_hds(oil, temperature_k).unwrap()
    }

    pub fn try_hds(
        &self,
        oil: &StreamInventory,
        temperature_k: f64,
    ) -> Result<HydrotreaterKernel<'_>, HydrotreaterKernelError> {
        let Some(MaterialAmount::Attributed { bulk_umol, .. }) = oil.rows().get(&OIL) else {
            return Err(HydrotreaterKernelError::InvalidOperation);
        };
        // Synthetic refractory share is 20% of this charge's sulfur. Settle
        // once to the nearest µmol rather than reusing another grade's amount.
        let sulfur = bulk_umol[2];
        let hard = sulfur / 5 + i64::from(sulfur % 5 >= 3);
        let refractory = RefractorySulfur::new(&self.layout, oil, [(OIL, hard)])
            .map_err(HydrotreaterKernelError::Hydrotreater)?;
        let source = self.card("card:ht:l1:series-hds@0.1.0");
        let kinetics = HdsKinetics::new(
            HdsCoefficients {
                order: 1.0,
                rate_at_reference: std::f64::consts::LN_2,
                activation_temperature_k: 12_000.0,
                reference_temperature_k: 600.0,
                reference_hydrogen_pressure_pa: HIGH_PA,
                hydrogen_pressure_order: 1.0,
                lhsv_exponent: 1.0,
                refractory_inhibition: 0.0,
            },
            HdsDomain {
                temperature_k: [575.0, 650.0],
                hydrogen_partial_pressure_pa: [1.0, HIGH_PA],
                lhsv_per_hour: [0.5, 2.0],
                inlet_sulfur_ppmw: [0.0, 50_000.0],
            },
        )
        .unwrap();
        let reactor = HydrotreaterCard::new(
            source.unit_card().clone(),
            &self.layout,
            [(OIL, Oil)],
            HdsStoichiometry {
                hydrogen: H2,
                hydrogen_sulfide: H2S,
                hydrogen_per_sulfur: 2,
            },
            kinetics,
            [1.0, 3.0],
            1_000_000_000,
        )
        .unwrap();
        HydrotreaterKernel::new(
            &self.layout,
            source,
            reactor,
            refractory,
            &self.weights,
            &self.caloric,
            [H2, H2S],
            HydrotreaterOperation {
                temperature_k,
                pressure_pa: HIGH_PA,
                lhsv_per_hour: 1.0,
                activity: 1.0,
                heat_duty_j: DUTY_J,
            },
        )
    }

    pub fn hdn(&self) -> HdnKernel<'_> {
        let source = self.card("card:ht:l1:series-hdn@0.1.0");
        let reactor = HdnCard::new(
            source.unit_card().clone(),
            &self.layout,
            [(OIL, Oil), (H2S, Unreacted)],
            HdnStoichiometry {
                hydrogen: H2,
                ammonia: NH3,
                hydrogen_per_nitrogen: 4,
            },
            HdnKinetics {
                rate_at_reference: 2.0,
                activation_temperature_k: 10_000.0,
                reference_temperature_k: 600.0,
                reference_hydrogen_pressure_pa: HIGH_PA,
                hydrogen_pressure_order: 1.0,
                lhsv_exponent: 1.0,
                temperature_k: [575.0, 650.0],
                hydrogen_partial_pressure_pa: [1.0, HIGH_PA],
                lhsv_per_hour: [0.5, 2.0],
                inlet_nitrogen_ppmw: [0.0, 10_000.0],
            },
            [1.0, 3.0],
            1_000_000_000,
        )
        .unwrap();
        HdnKernel::new(
            &self.layout,
            source,
            reactor,
            &self.weights,
            &self.caloric,
            [H2, H2S, NH3],
            HdnOperation {
                temperature_k: 600.0,
                pressure_pa: HIGH_PA,
                lhsv_per_hour: 1.0,
                activity: 1.0,
                heat_duty_j: DUTY_J,
            },
        )
        .unwrap()
    }

    /// Supplied phase routes are applied to the actual molecular stocks.
    pub fn separator(
        &self,
        name: &str,
        pressure_pa: f64,
        vapor: &[ComponentIx],
    ) -> ThermalFlashKernel<'_> {
        let bindings = [OIL, H2, H2S, NH3, WATER]
            .into_iter()
            .map(|ix| {
                let phase = if vapor.contains(&ix) {
                    PhaseOutlet::Vapor
                } else {
                    PhaseOutlet::Liquid
                };
                (ix, FlashBinding::Bypass(phase))
            })
            .collect();
        ThermalFlashKernel::pt(
            self.card(name),
            &self.layout,
            ThermalFlashModel {
                weights: &self.weights,
                caloric: &self.caloric,
                bindings,
                free_traces: BTreeMap::new(),
            },
            PtFlashSettings {
                conditions: FlashConditions {
                    temperature_k: 300.0,
                    pressure_pa,
                    beta_tolerance: 1e-12,
                    iterations: 48,
                    recovery_denominator: 1_000_000,
                },
                minimum_heat_into_unit_j: DUTY_J[0],
                maximum_heat_into_unit_j: DUTY_J[1],
            },
        )
        .unwrap()
    }

    pub fn wash(&self) -> AbsorberKernel<'_> {
        let gas_bindings = [(H2, 1500.0), (H2S, 4.0), (NH3, 1.0)]
            .into_iter()
            .map(|(ix, equilibrium_k)| {
                (
                    ix,
                    AbsorberBinding {
                        molar_basis: MolarBasis::Defined,
                        equilibrium_k,
                    },
                )
            })
            .collect();
        AbsorberKernel::new(
            &self.layout,
            self.card("card:gasplant:l1:series-wash@0.1.0"),
            AbsorberModel {
                weights: &self.weights,
                caloric: &self.caloric,
                gas_bindings,
                lean_bindings: BTreeMap::from([(WATER, MolarBasis::Defined)]),
                gas_traces: BTreeMap::new(),
            },
            AbsorberOperation {
                contact: Contact {
                    theoretical_stages: 2,
                    recovery_denominator: 1_000_000,
                },
                state: GasPlantState {
                    temperature_k: 300.0,
                    pressure_pa: HIGH_PA,
                },
                heat_duty_j: DUTY_J,
                maximum_gas_mol_per_second: None,
            },
        )
        .unwrap()
    }

    pub fn stripper(&self) -> SwsKernel<'_> {
        let recovery_points = [(0.0, 0.0, 0.0), (0.15, 0.9995, 0.995), (0.5, 1.0, 1.0)]
            .map(|(ratio, sulfur, ammonia)| SwsRecoveryPoint {
                steam_to_water_molar_ratio: ratio,
                hydrogen_sulfide_recovery: sulfur,
                ammonia_recovery: ammonia,
            })
            .into();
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
                pressure_pa: LOW_PA,
                recovery_points,
                recovery_denominator: 1_000_000,
                maximum_sour_feed_nmol: Some(31_000_000_000),
                maximum_steam_nmol: Some(7_500_000_000),
            },
        )
        .unwrap();
        SwsKernel::new(
            &self.layout,
            self.card("card:sws:l1:series-stripper@0.1.0"),
            card,
            &self.weights,
            &self.caloric,
            StrippingOperation {
                temperature_k: 400.0,
                pressure_pa: LOW_PA,
                heat_duty_j: DUTY_J,
            },
        )
        .unwrap()
    }
}
