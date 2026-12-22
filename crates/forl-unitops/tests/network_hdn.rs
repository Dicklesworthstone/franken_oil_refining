//! Synthetic mixed post-HDS feeds. The inlet already contains H2S and NH3,
//! so neither the partial pressure nor the NH3 production can be inferred
//! from hydrogen or product ammonia alone.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_unitops::hydrodenitrogenation::{HdnCard, HdnKinetics, HdnStoichiometry};
use forl_unitops::hydrotreater::{HydrogenSupplyStatus, HydrotreaterComponent};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::hdn::{HdnKernel, HdnKernelError, HdnOperation};
use forl_unitops::network::*;
use std::collections::BTreeMap;

const H2: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);
const NH3: ComponentIx = ComponentIx(2);
const OIL: ComponentIx = ComponentIx(3);
const GASES: [ComponentIx; 3] = [H2, H2S, NH3];

fn operation() -> HdnOperation {
    HdnOperation {
        temperature_k: 600.0,
        pressure_pa: 10_000_000.0,
        lhsv_per_hour: 1.0,
        activity: 1.0,
        heat_duty_j: [-10_000, 10_000],
    }
}

fn species(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("network-hdn-layout", b"fixture"),
        };
        let gas = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("gas").unwrap(),
        };
        let layout = ComponentLayout::new(
            revision.clone(),
            vec![
                (H2, gas("H2", &[(1, 2)])),
                (H2S, gas("H2S", &[(1, 2), (16, 1)])),
                (NH3, gas("NH3", &[(1, 3), (7, 1)])),
                (
                    OIL,
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("gas-oil").unwrap(),
                        characterization: revision,
                    },
                ),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("network-hdn-weights", b"integer-fixture"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (16, 32_000_000),
                (17, 35_000_000),
            ],
        )
        .unwrap();
        let reference = EnthalpyReferenceId(Digest32::of("network-hdn", b"datum"));
        let card = CaloricCard::new(
            reference,
            CaloricCoefficients {
                reference_temperature_k: 600.0,
                liquid_reference_j_per_kg: 0.0,
                vaporization_at_reference_j_per_kg: 100_000.0,
                liquid_cp_j_per_kg_k: 2_000.0,
                vapor_cp_j_per_kg_k: 2_000.0,
            },
            CaloricDomain {
                minimum_temperature_k: 400.0,
                maximum_temperature_k: 800.0,
                minimum_pressure_pa: 1_000_000.0,
                maximum_pressure_pa: 15_000_000.0,
            },
        )
        .unwrap();
        let caloric = CaloricPackage::new(
            &layout,
            reference,
            layout.slots().iter().map(|(ix, _)| (*ix, card)).collect(),
            BTreeMap::new(),
        )
        .unwrap();
        Self {
            layout,
            weights,
            caloric,
        }
    }

    fn kernel(
        &self,
        gases: impl IntoIterator<Item = ComponentIx>,
        op: HdnOperation,
    ) -> Result<HdnKernel<'_>, HdnKernelError> {
        let source = UnitCardRef {
            id: UnitCardId::parse("card:test:l1:network-hdn@0.1.0").unwrap(),
            digest: Digest32::of("network-hdn", b"synthetic"),
        };
        let reactor = HdnCard::new(
            source.clone(),
            &self.layout,
            [
                (OIL, HydrotreaterComponent::Oil),
                (H2S, HydrotreaterComponent::Unreacted),
            ],
            HdnStoichiometry {
                hydrogen: H2,
                ammonia: NH3,
                hydrogen_per_nitrogen: 4,
            },
            HdnKinetics {
                rate_at_reference: std::f64::consts::LN_2,
                activation_temperature_k: 12_027.0,
                reference_temperature_k: 600.0,
                reference_hydrogen_pressure_pa: 5_000_000.0,
                hydrogen_pressure_order: 1.0,
                lhsv_exponent: 1.0,
                temperature_k: [550.0, 700.0],
                hydrogen_partial_pressure_pa: [1.0, 15_000_000.0],
                lhsv_per_hour: [0.1, 10.0],
                inlet_nitrogen_ppmw: [0.0, 1_000_000.0],
            },
            [0.2, 4.0],
            1_000_000_000,
        )
        .unwrap();
        HdnKernel::new(
            &self.layout,
            EnergyCard::new(source, self.caloric.reference(), 0).unwrap(),
            reactor,
            &self.weights,
            &self.caloric,
            gases,
            op,
        )
    }

    fn feed(&self, hydrogen: MaterialAmount, sulfide: i64) -> ProcessStream {
        let oil = StreamInventory::new(
            &self.layout,
            [(
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: [10_000_000, 20_000_000, 30_000, 100_000, 0, 0, 0],
                    ash_ug: 0,
                },
            )],
            [(TraceAccount::OrganicChlorine(OIL), 17)],
        )
        .unwrap();
        let gas = StreamInventory::new(
            &self.layout,
            [
                (H2, hydrogen),
                (H2S, species(sulfide, 0)),
                (NH3, species(20_000, 0)),
            ],
            [],
        )
        .unwrap();
        // All liquid has zero enthalpy on this fixture's reference at 600 K.
        let enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &gas,
                &self.weights,
                600.0,
                10_000_000.0,
                CaloricPhase::Vapor,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory: StreamInventory::mix(&self.layout, &[oil, gas]).unwrap(),
            enthalpy,
        }
    }

    fn audit(
        &self,
        kernel: &HdnKernel<'_>,
        inlet: &ProcessStream,
        output: &KernelOutput,
    ) -> Result<UnitStepReceipt, UnitStepError> {
        let outlet = &output.outlets[0];
        audit_unit_step(UnitStep {
            key: &ScheduledStep {
                unit: UnitId::parse("HDN-TEST/REACTOR-1").unwrap(),
                step: SimTimeNs(0),
            },
            rung: kernel.spec().rung,
            card: &kernel.spec().card,
            layout: &self.layout,
            weights: &self.weights,
            materials: StepMaterials {
                inflows: std::slice::from_ref(&inlet.inventory),
                outflows: std::slice::from_ref(&outlet.inventory),
                ..Default::default()
            },
            model: kernel.molecular_model(output),
            energy: EnergyStep {
                inlets: &[inlet],
                outlets: &[outlet],
                heat_into_unit_j: output.heat_into_unit_j,
                shaft_work_by_unit_j: output.shaft_work_by_unit_j,
                ..Default::default()
            },
        })
    }
}

#[test]
fn mixed_feed_uses_actual_pressure_and_audits_nitrogen_hydrogen_and_heat() {
    let f = Fixture::new();
    let k = f.kernel(GASES, operation()).unwrap();
    let inputs = [f.feed(species(300_000, 0), 280_000)];
    let run = k.evaluate_with_report(&f.layout, &inputs, &[]).unwrap();
    assert_eq!(run.hydrogen_partial_pressure_pa, 5_000_000.0);
    assert_eq!(
        run.products.hydrogen_status,
        HydrogenSupplyStatus::Sufficient
    );
    assert_eq!(run.products.ammonia_produced_umol, 50_000);
    assert_eq!(run.products.hydrogen_consumed_umol, 200_000);
    let out = run.output;
    assert_eq!(out.reaction_extents, [(OIL.0, ReactionExtent(50_000))]);
    assert!(!out.apportionment_receipts.is_empty());
    let product = &out.outlets[0].inventory;
    assert_eq!(product.rows()[&H2], species(100_000, 0));
    assert_eq!(product.rows()[&NH3], species(70_000, 0));
    assert_eq!(product.rows()[&H2S], species(280_000, 0));
    assert_eq!(product.traces(), inputs[0].inventory.traces());
    // 0.05 mol NH3 replaces 0.2 mol H2, adding 0.45 g of vapor at 100 kJ/kg.
    assert_eq!(out.heat_into_unit_j, 45);
    f.audit(&k, &inputs[0], &out).unwrap();
    let mut forged = out.clone();
    forged.reaction_extents[0].1 = ReactionExtent(0);
    assert!(f.audit(&k, &inputs[0], &forged).is_err());
    let mut forged = out;
    forged.heat_into_unit_j += 1;
    assert_eq!(
        f.audit(&k, &inputs[0], &forged).unwrap_err().refusal_code(),
        Some(103)
    );
}

#[test]
fn signed_carry_limits_execution_and_absent_hydrogen_leaves_oil_untreated() {
    let f = Fixture::new();
    let k = f.kernel(GASES, operation()).unwrap();
    let inputs = [f.feed(species(100_000, -1), 80_000)];
    let run = k.evaluate_with_report(&f.layout, &inputs, &[]).unwrap();
    assert!(run.hydrogen_partial_pressure_pa < 5_000_000.0);
    assert_eq!(run.products.hydrogen_status, HydrogenSupplyStatus::Limited);
    assert_eq!(run.products.hydrogen_consumed_umol, 99_996);
    assert_eq!(run.products.ammonia_produced_umol, 24_999);
    assert_eq!(run.products.effluent.rows()[&H2], species(4, -1));
    f.audit(&k, &inputs[0], &run.output).unwrap();
    let inputs = [f.feed(species(0, 0), 80_000)];
    let run = k.evaluate_with_report(&f.layout, &inputs, &[]).unwrap();
    assert_eq!(run.hydrogen_partial_pressure_pa, 0.0);
    assert_eq!(
        run.products.hydrogen_status,
        HydrogenSupplyStatus::NoHydrogen
    );
    assert_eq!(run.products.effluent, inputs[0].inventory);
    assert_eq!(run.output.heat_into_unit_j, 0);
    f.audit(&k, &inputs[0], &run.output).unwrap();
}

#[test]
fn roster_and_duty_limits_are_bound_and_enforced() {
    let f = Fixture::new();
    assert_eq!(
        f.kernel([NH3, H2], operation()).err().unwrap(),
        HdnKernelError::MissingGas(H2S)
    );
    assert_eq!(
        f.kernel([NH3, H2, H2S, H2S], operation()).err().unwrap(),
        HdnKernelError::DuplicateGas(H2S)
    );
    assert_eq!(
        f.kernel([H2, H2S, NH3, OIL], operation()).err().unwrap(),
        HdnKernelError::InvalidGas(OIL)
    );
    let base = f.kernel(GASES, operation()).unwrap();
    let reordered = f.kernel([NH3, H2, H2S], operation()).unwrap();
    assert_eq!(base.spec(), reordered.spec());
    let mut op = operation();
    op.heat_duty_j = [-100, 44];
    let bounded = f.kernel(GASES, op).unwrap();
    assert_ne!(base.spec(), bounded.spec());
    let inputs = [f.feed(species(300_000, 0), 280_000)];
    assert_eq!(
        bounded.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        HdnKernelError::DutyOutsideRange {
            required_j: 45,
            allowed_j: [-100, 44],
        }
    );
    op.heat_duty_j = [45, 45];
    f.kernel(GASES, op)
        .unwrap()
        .evaluate(&f.layout, &inputs, &[])
        .unwrap();
}

#[test]
fn phantom_heat_and_mismatched_references_fail_before_reaction() {
    let f = Fixture::new();
    let k = f.kernel(GASES, operation()).unwrap();
    let mut inputs = [f.feed(species(300_000, 0), 280_000)];
    inputs[0].inventory = StreamInventory::new(&f.layout, [], []).unwrap();
    assert_eq!(
        k.evaluate(&f.layout, &inputs, &[])
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );
    let other = EnthalpyReferenceId(Digest32::of("network-hdn", b"different-datum"));
    inputs[0].enthalpy = TotalEnthalpy::sum(other, &[]).unwrap();
    let error = k.evaluate(&f.layout, &inputs, &[]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
}
