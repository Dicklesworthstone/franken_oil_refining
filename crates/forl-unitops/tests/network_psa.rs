//! Synthetic PSA cycle and caloric coefficients; no process qualification claim.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::psa::{PsaKernel, PsaKernelError, PsaOperation};
use forl_unitops::network::*;
use forl_unitops::psa::{PsaCard, PsaConditions, PsaError, PsaPurity, PsaRecoveryCurve};
use std::collections::BTreeMap;

const H2: ComponentIx = ComponentIx(0);
const CH4: ComponentIx = ComponentIx(1);
const CO: ComponentIx = ComponentIx(2);
const CO2: ComponentIx = ComponentIx(3);
const N2: ComponentIx = ComponentIx(4);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("psa-network-fixture", b"energy-reference"))
}

fn energy_card() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:psa:l1:synthetic@0.1.0").unwrap(),
            digest: Digest32::of("psa-network-fixture", b"source"),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn weights(hydrogen: i64) -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("psa-network-fixture", b"weights"),
        &[
            (1, hydrogen),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
        ],
    )
    .unwrap()
}

fn card(layout: &ComponentLayout, impurity_parts: u64) -> PsaCard {
    let curve = PsaRecoveryCurve::new(
        vec![1_000_000.0, 2_500_000.0],
        vec![
            PsaPurity::new(9, 10).unwrap(),
            PsaPurity::new(99, 100).unwrap(),
        ],
        vec![800, 650, 900, 750],
        1000,
    )
    .unwrap();
    PsaCard::new(
        layout,
        H2,
        curve,
        [CH4, CO, CO2, N2].map(|ix| (ix, vec![200, 20, 100, impurity_parts])),
        None,
    )
    .unwrap()
}

fn caloric(layout: &ComponentLayout, cp: f64) -> CaloricPackage {
    let entry = CaloricCard::new(
        reference(),
        CaloricCoefficients {
            reference_temperature_k: 300.0,
            liquid_reference_j_per_kg: -1_000_000.0,
            vaporization_at_reference_j_per_kg: 100_000.0,
            liquid_cp_j_per_kg_k: cp,
            vapor_cp_j_per_kg_k: cp,
        },
        CaloricDomain {
            minimum_temperature_k: 300.0,
            maximum_temperature_k: 650.0,
            minimum_pressure_pa: 100_000.0,
            maximum_pressure_pa: 3_000_000.0,
        },
    )
    .unwrap();
    CaloricPackage::new(
        layout,
        reference(),
        layout.slots().iter().map(|(ix, _)| (*ix, entry)).collect(),
        BTreeMap::new(),
    )
    .unwrap()
}

fn operation() -> PsaOperation {
    PsaOperation {
        conditions: PsaConditions {
            feed_pressure_pa: 2_500_000.0,
            requested_purity: PsaPurity::new(99, 100).unwrap(),
        },
        temperature_k: 300.0,
        product_pressure_pa: 2_400_000.0,
        tail_gas_pressure_pa: 100_000.0,
        heat_duty_j: [-1_000_000, 1_000_000],
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
    feed: ProcessStream,
}

impl Fixture {
    fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("fixture").unwrap(),
            digest: Digest32::of("psa-network-fixture", b"layout"),
        };
        let molecule = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("fixture").unwrap(),
        };
        let layout = ComponentLayout::new(
            revision,
            vec![
                (H2, molecule("H2", &[(1, 2)])),
                (CH4, molecule("CH4", &[(1, 4), (6, 1)])),
                (CO, molecule("CO", &[(6, 1), (8, 1)])),
                (CO2, molecule("CO2", &[(6, 1), (8, 2)])),
                (N2, molecule("N2", &[(7, 2)])),
            ],
        )
        .unwrap();
        let weights = weights(1_000_000);
        let caloric = caloric(&layout, 2000.0);
        let inventory = StreamInventory::new(
            &layout,
            [
                (H2, 2_400_000),
                (CH4, 300_000),
                (CO, 400_000),
                (CO2, 300_000),
            ]
            .map(|(ix, umol)| {
                (
                    ix,
                    MaterialAmount::Species {
                        umol,
                        carry_nmol: 0,
                    },
                )
            }),
            [],
        )
        .unwrap();
        let enthalpy = caloric
            .evaluate(
                &layout,
                &inventory,
                &weights,
                600.0,
                2_500_000.0,
                CaloricPhase::Vapor,
            )
            .unwrap()
            .enthalpy;
        Self {
            layout,
            weights,
            caloric,
            feed: ProcessStream {
                inventory,
                enthalpy,
            },
        }
    }

    fn kernel(&self, operation: PsaOperation) -> PsaKernel<'_> {
        PsaKernel::new(
            &self.layout,
            energy_card(),
            card(&self.layout, 10),
            &self.weights,
            &self.caloric,
            operation,
        )
        .unwrap()
    }
}

fn audit(
    f: &Fixture,
    kernel: &PsaKernel<'_>,
    input: &ProcessStream,
    output: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
    let out_material: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
    let out_energy: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("PSA-TEST/UNIT-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &f.layout,
        weights: &f.weights,
        materials: StepMaterials {
            inflows: std::slice::from_ref(&input.inventory),
            outflows: &out_material,
            ..Default::default()
        },
        model: kernel.molecular_model(output),
        energy: EnergyStep {
            inlets: &[input],
            outlets: &out_energy,
            heat_into_unit_j: output.heat_into_unit_j,
            shaft_work_by_unit_j: output.shaft_work_by_unit_j,
            ..Default::default()
        },
    })
}

#[test]
fn actual_product_and_tailgas_pass_independent_molecular_and_energy_audit() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let result = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&f.feed), &[])
        .unwrap();
    assert_eq!(result.output.outlets[0].inventory, result.products.product);
    assert_eq!(result.output.outlets[1].inventory, result.products.tail_gas);
    assert_eq!(result.products.product_hydrogen_nmol, 1_800_000_000);
    assert_eq!(result.products.product_total_nmol, 1_810_000_000);
    assert_eq!(result.output.heat_into_unit_j, -20_400);
    assert_eq!(result.output.shaft_work_by_unit_j, 0);
    assert!(!result.output.apportionment_receipts.is_empty());
    assert!(matches!(
        kernel.molecular_model(&result.output),
        MolecularModel::Transfer
    ));
    assert_eq!(
        audit(&f, &kernel, &f.feed, &result.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    assert_eq!(
        kernel
            .evaluate(&f.layout, std::slice::from_ref(&f.feed), &[])
            .unwrap(),
        result.output,
    );
    assert_eq!(
        (
            kernel.spec().inlet_count,
            kernel.spec().outlet_count,
            kernel.spec().holdup_count,
            kernel.spec().sink_count
        ),
        (1, 2, 0, 0),
    );
    let mut planted = result.output;
    planted.outlets[0].enthalpy = planted.outlets[0].enthalpy.add_heat(1).unwrap();
    assert!(audit(&f, &kernel, &f.feed, &planted).is_err());
}

#[test]
fn outlet_energy_uses_actual_caloric_evaluation_at_each_declared_pressure() {
    let f = Fixture::new();
    let operation = operation();
    let kernel = f.kernel(operation);
    let result = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&f.feed), &[])
        .unwrap();
    for (outlet, pressure) in result.output.outlets.iter().zip([
        operation.product_pressure_pa,
        operation.tail_gas_pressure_pa,
    ]) {
        let expected = f
            .caloric
            .evaluate(
                &f.layout,
                &outlet.inventory,
                &f.weights,
                operation.temperature_k,
                pressure,
                CaloricPhase::Vapor,
            )
            .unwrap()
            .enthalpy;
        assert_eq!(outlet.enthalpy, expected);
    }
}

#[test]
fn heat_limits_refuse_and_heating_uses_positive_sign() {
    let f = Fixture::new();
    let mut bounded = operation();
    bounded.heat_duty_j[0] = -20_399;
    let error = f
        .kernel(bounded)
        .evaluate(&f.layout, std::slice::from_ref(&f.feed), &[])
        .unwrap_err();
    assert!(matches!(
        error,
        PsaKernelError::DutyOutsideRange {
            required_j: -20_400,
            ..
        }
    ));
    assert_eq!(error.refusal_code(), Some(110));
    let mut heated = operation();
    heated.temperature_k = 650.0;
    let kernel = f.kernel(heated);
    let out = kernel
        .evaluate(&f.layout, std::slice::from_ref(&f.feed), &[])
        .unwrap();
    assert!(out.heat_into_unit_j > 0);
    audit(&f, &kernel, &f.feed, &out).unwrap();
}

#[test]
fn no_implicit_compression_or_zero_swing_is_admitted() {
    let f = Fixture::new();
    for (product, tail) in [(2_500_001.0, 100_000.0), (2_400_000.0, 2_400_000.0)] {
        let operation = PsaOperation {
            product_pressure_pa: product,
            tail_gas_pressure_pa: tail,
            ..operation()
        };
        let result = PsaKernel::new(
            &f.layout,
            energy_card(),
            card(&f.layout, 10),
            &f.weights,
            &f.caloric,
            operation,
        );
        assert!(matches!(result, Err(PsaKernelError::InvalidOperation)));
    }
}

#[test]
fn zero_feed_has_zero_energy_and_no_purity_measurement() {
    let f = Fixture::new();
    let inventory = StreamInventory::new(&f.layout, [], []).unwrap();
    let enthalpy = f
        .caloric
        .evaluate(
            &f.layout,
            &inventory,
            &f.weights,
            300.0,
            2_500_000.0,
            CaloricPhase::Vapor,
        )
        .unwrap()
        .enthalpy;
    let input = ProcessStream {
        inventory,
        enthalpy,
    };
    let kernel = f.kernel(operation());
    let run = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&input), &[])
        .unwrap();
    assert_eq!(run.products.product_purity(), None);
    assert_eq!(run.output.heat_into_unit_j, 0);
    assert!(run.output.outlets.iter().all(|s| {
        s.inventory.rows().is_empty() && s.flow_enthalpy_on(reference()).unwrap() == 0
    }));
    audit(&f, &kernel, &input, &run.output).unwrap();
    let forged = ProcessStream {
        enthalpy: input.enthalpy.add_heat(1).unwrap(),
        ..input
    };
    assert!(matches!(
        kernel.evaluate(&f.layout, &[forged], &[]),
        Err(PsaKernelError::EnergyOnEmptyInlet(1)),
    ));
}

#[test]
fn card_digest_binds_grid_weights_caloric_and_operation() {
    let f = Fixture::new();
    let original = f.kernel(operation()).spec().card.clone();
    let changed_grid = PsaKernel::new(
        &f.layout,
        energy_card(),
        card(&f.layout, 11),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(original, changed_grid.spec().card);
    let other_weights = weights(1_000_001);
    let changed_weights = PsaKernel::new(
        &f.layout,
        energy_card(),
        card(&f.layout, 10),
        &other_weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(original, changed_weights.spec().card);
    let other_caloric = caloric(&f.layout, 2001.0);
    let changed_caloric = PsaKernel::new(
        &f.layout,
        energy_card(),
        card(&f.layout, 10),
        &f.weights,
        &other_caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(original, changed_caloric.spec().card);
    let changed_operation = f.kernel(PsaOperation {
        tail_gas_pressure_pa: 110_000.0,
        ..operation()
    });
    assert_ne!(original, changed_operation.spec().card);
    assert_eq!(original, f.kernel(operation()).spec().card);
}

#[test]
fn native_pressure_and_purity_refusals_are_preserved() {
    let f = Fixture::new();
    let bad = PsaOperation {
        conditions: PsaConditions {
            requested_purity: PsaPurity::new(999, 1000).unwrap(),
            ..operation().conditions
        },
        ..operation()
    };
    let error = PsaKernel::new(
        &f.layout,
        energy_card(),
        card(&f.layout, 10),
        &f.weights,
        &f.caloric,
        bad,
    )
    .err()
    .unwrap();
    assert!(matches!(
        error,
        PsaKernelError::Psa(PsaError::PurityOutsideEnvelope)
    ));
    assert_eq!(error.refusal_code(), Some(110));
    let other_reference =
        EnthalpyReferenceId(Digest32::of("psa-network-fixture", b"other-reference"));
    let energy = EnergyCard::new(energy_card().unit_card().clone(), other_reference, 0).unwrap();
    let error = PsaKernel::new(
        &f.layout,
        energy,
        card(&f.layout, 10),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .err()
    .unwrap();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
}
