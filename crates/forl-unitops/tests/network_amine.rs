//! Native adapter checks, including independent material/energy audit.
//! Caloric numbers are synthetic and carry no process qualification.
#[path = "bd_117_amine/fixture.rs"]
mod fixture;
use fixture::*;
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::amine::{AmineCard, LoadingLimit};
use forl_unitops::network::amine::{AmineKernel, AmineKernelError, AmineOperation};
use forl_unitops::network::*;
use std::collections::BTreeMap;

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("synthetic-amine-energy", b"common-datum"))
}

fn source() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:test:l1:amine-network@0.1.0").unwrap(),
            digest: Digest32::of("synthetic-amine-source", b"v1"),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn total(reference: EnthalpyReferenceId, joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference, joules),
        SensibleEnthalpy::on_reference(reference, 0),
        ResidualEnthalpy::on_reference(reference, 0),
        reference,
    )
    .unwrap()
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("synthetic-amine-weights", b"integers"),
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

fn caloric(layout: &ComponentLayout, vaporization: f64) -> CaloricPackage {
    let card = CaloricCard::new(
        reference(),
        CaloricCoefficients {
            reference_temperature_k: 300.0,
            liquid_reference_j_per_kg: 0.0,
            vaporization_at_reference_j_per_kg: vaporization,
            liquid_cp_j_per_kg_k: 1000.0,
            vapor_cp_j_per_kg_k: 1000.0,
        },
        CaloricDomain {
            minimum_temperature_k: 200.0,
            maximum_temperature_k: 500.0,
            minimum_pressure_pa: 10_000.0,
            maximum_pressure_pa: 10_000_000.0,
        },
    )
    .unwrap();
    CaloricPackage::new(
        layout,
        reference(),
        layout.slots().iter().map(|(ix, _)| (*ix, card)).collect(),
        BTreeMap::new(),
    )
    .unwrap()
}

fn operation() -> AmineOperation {
    AmineOperation {
        temperature_k: 300.0,
        pressure_pa: 100_000.0,
        heat_duty_j: [-10_000_000, 10_000_000],
    }
}

fn absorber(layout: &ComponentLayout) -> AmineCard {
    AmineCard::new(
        layout,
        specification(LoadingLimit {
            acid_parts: 1,
            amine_parts: 1,
        }),
    )
    .unwrap()
}

fn process(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    caloric: &CaloricPackage,
    inventory: StreamInventory,
    phase: CaloricPhase,
) -> ProcessStream {
    let enthalpy = caloric
        .evaluate(layout, &inventory, weights, 300.0, 100_000.0, phase)
        .unwrap()
        .enthalpy;
    ProcessStream {
        inventory,
        enthalpy,
    }
}

fn inputs(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    caloric: &CaloricPackage,
    stripping: bool,
) -> [ProcessStream; 2] {
    [
        process(
            layout,
            weights,
            caloric,
            inventory(
                layout,
                [(H2, mol(1000)), (H2S, mol(if stripping { 0 } else { 100 }))],
            ),
            CaloricPhase::Vapor,
        ),
        process(
            layout,
            weights,
            caloric,
            inventory(
                layout,
                [
                    (MEA, mol(1000)),
                    (H2S, mol(if stripping { 100 } else { 0 })),
                ],
            ),
            CaloricPhase::Liquid,
        ),
    ]
}

fn audit(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    kernel: &AmineKernel<'_>,
    inputs: &[ProcessStream],
    output: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
    let material_in: Vec<_> = inputs.iter().map(|s| s.inventory.clone()).collect();
    let material_out: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
    let energy_in: Vec<&dyn FlowEnthalpyPort> =
        inputs.iter().map(|s| s as &dyn FlowEnthalpyPort).collect();
    let energy_out: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("AMINE-TEST/ABSORBER-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout,
        weights,
        materials: StepMaterials {
            inflows: &material_in,
            outflows: &material_out,
            ..Default::default()
        },
        model: kernel.molecular_model(output),
        energy: EnergyStep {
            inlets: &energy_in,
            outlets: &energy_out,
            heat_into_unit_j: output.heat_into_unit_j,
            shaft_work_by_unit_j: output.shaft_work_by_unit_j,
            ..Default::default()
        },
    })
}

#[test]
fn uptake_and_desorption_have_opposite_duties_and_pass_independent_audits() {
    let layout = layout();
    let weights = weights();
    let caloric = caloric(&layout, 100_000.0);
    let kernel = AmineKernel::new(
        &layout,
        source(),
        absorber(&layout),
        &weights,
        &caloric,
        operation(),
    )
    .unwrap();
    for (stripping, expected_duty) in [(false, -170_000), (true, 170_000)] {
        let inputs = inputs(&layout, &weights, &caloric, stripping);
        let run = kernel.evaluate_with_report(&layout, &inputs, &[]).unwrap();
        // 50 mol of H2S has synthetic mass 1.7 kg and phase offset 100 kJ/kg.
        assert_eq!(run.output.heat_into_unit_j, expected_duty);
        assert_eq!(nmol(&run.output.outlets[0].inventory, H2S), 50_000_000_000);
        assert_eq!(nmol(&run.output.outlets[1].inventory, H2S), 50_000_000_000);
        assert_eq!(
            audit(&layout, &weights, &kernel, &inputs, &run.output)
                .unwrap()
                .energy()
                .residual_j,
            0
        );
        assert_closed(
            &layout,
            &inputs[0].inventory,
            &inputs[1].inventory,
            &run.products.sweet_gas,
            &run.products.rich_solvent,
        );
        assert!(run.output.reaction_extents.is_empty());
        assert!(matches!(
            kernel.molecular_model(&run.output),
            MolecularModel::Transfer
        ));
        assert_eq!(kernel.evaluate(&layout, &inputs, &[]).unwrap(), run.output);
    }
}

#[test]
fn cooling_capacity_is_inclusive_and_does_not_adjust_the_required_duty() {
    let layout = layout();
    let weights = weights();
    let caloric = caloric(&layout, 100_000.0);
    let inputs = inputs(&layout, &weights, &caloric, false);
    let mut op = operation();
    op.heat_duty_j = [-169_999, 0];
    let kernel =
        AmineKernel::new(&layout, source(), absorber(&layout), &weights, &caloric, op).unwrap();
    assert_eq!(
        kernel.evaluate(&layout, &inputs, &[]).unwrap_err(),
        AmineKernelError::DutyOutsideRange {
            required_j: -170_000,
            allowed_j: [-169_999, 0]
        }
    );
    op.heat_duty_j = [-170_000, -170_000];
    let kernel =
        AmineKernel::new(&layout, source(), absorber(&layout), &weights, &caloric, op).unwrap();
    let out = kernel.evaluate(&layout, &inputs, &[]).unwrap();
    assert_eq!(out.heat_into_unit_j, -170_000);
    audit(&layout, &weights, &kernel, &inputs, &out).unwrap();
}

#[test]
fn direct_calls_check_both_references_and_empty_stream_energy() {
    let layout = layout();
    let weights = weights();
    let caloric = caloric(&layout, 100_000.0);
    let kernel = AmineKernel::new(
        &layout,
        source(),
        absorber(&layout),
        &weights,
        &caloric,
        operation(),
    )
    .unwrap();
    for inlet in 0..2 {
        let mut inputs = inputs(&layout, &weights, &caloric, false);
        inputs[inlet].enthalpy = total(EnthalpyReferenceId(Digest32::of("wrong", b"reference")), 0);
        let error = kernel.evaluate(&layout, &inputs, &[]).unwrap_err();
        assert_eq!(error.refusal_code(), Some(924));
        assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
        inputs[inlet] = ProcessStream {
            inventory: inventory(&layout, []),
            enthalpy: total(reference(), 1),
        };
        assert_eq!(
            kernel.evaluate(&layout, &inputs, &[]).unwrap_err(),
            AmineKernelError::EmptyMaterialEnergy { inlet, joules: 1 }
        );
    }
}

#[test]
fn card_identity_changes_with_material_thermal_and_operating_inputs() {
    let layout = layout();
    let weights = weights();
    let caloric = caloric(&layout, 100_000.0);
    let digest = |absorber, op| {
        AmineKernel::new(&layout, source(), absorber, &weights, &caloric, op)
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest
    };
    let original = digest(absorber(&layout), operation());
    let mut op = operation();
    op.temperature_k += 1.0;
    let error = AmineKernel::new(&layout, source(), absorber(&layout), &weights, &caloric, op)
        .err()
        .unwrap();
    assert_eq!(error, AmineKernelError::UncharacterizedOperatingPoint);
    assert_eq!(error.refusal_code(), Some(106));
    let mut state_card = specification(LoadingLimit {
        acid_parts: 1,
        amine_parts: 1,
    });
    state_card.temperature_k = op.temperature_k;
    assert_ne!(
        digest(AmineCard::new(&layout, state_card).unwrap(), op),
        original
    );
    let mut spec = specification(LoadingLimit {
        acid_parts: 1,
        amine_parts: 1,
    });
    spec.theoretical_stages = 2;
    assert_ne!(
        digest(AmineCard::new(&layout, spec).unwrap(), operation()),
        original
    );
    let changed_caloric = self::caloric(&layout, 99_999.0);
    let changed = AmineKernel::new(
        &layout,
        source(),
        absorber(&layout),
        &weights,
        &changed_caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(changed.spec().card.unit_card().digest, original);
    assert_ne!(source().unit_card().digest, original);
}

#[test]
fn planted_material_loss_and_forged_heat_fail_independent_checks() {
    let layout = layout();
    let weights = weights();
    let caloric = caloric(&layout, 100_000.0);
    let kernel = AmineKernel::new(
        &layout,
        source(),
        absorber(&layout),
        &weights,
        &caloric,
        operation(),
    )
    .unwrap();
    let inputs = inputs(&layout, &weights, &caloric, false);
    let honest = kernel.evaluate(&layout, &inputs, &[]).unwrap();
    let mut lost = honest.clone();
    lost.outlets[1].inventory = inventory(&layout, [(MEA, mol(1000)), (H2S, mol(49))]);
    assert!(audit(&layout, &weights, &kernel, &inputs, &lost).is_err());
    let mut forged = honest;
    forged.heat_into_unit_j += 1;
    assert_eq!(
        audit(&layout, &weights, &kernel, &inputs, &forged)
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );
}
