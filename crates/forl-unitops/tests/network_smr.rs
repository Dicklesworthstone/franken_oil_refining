//! Synthetic caloric and independent-audit regressions for the SMR adapter.
//! The artificial formation offsets give a separately calculated 37,600 J
//! duty at the analytic equilibrium; this is not a qualified reaction heat.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::smr::{SmrKernel, SmrKernelError, SmrOperation};
use forl_unitops::network::*;
use forl_unitops::smr::*;
use std::collections::BTreeMap;

const CH4: ComponentIx = ComponentIx(0);
const WATER: ComponentIx = ComponentIx(1);
const CO: ComponentIx = ComponentIx(2);
const CO2: ComponentIx = ComponentIx(3);
const H2: ComponentIx = ComponentIx(4);
const N2: ComponentIx = ComponentIx(5);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("network-smr-reference", b"synthetic"))
}

fn source() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:smr:l1:network-equilibrium@0.1.0").unwrap(),
        digest: Digest32::of("network-smr-source", b"synthetic"),
    }
}

fn energy_card() -> EnergyCard {
    EnergyCard::new(source(), reference(), 0).unwrap()
}

fn constants() -> [LogEquilibriumConstant; 2] {
    [
        LogEquilibriumConstant {
            reference_temperature_k: 1100.0,
            log_k_at_reference: (16000.0_f64 / 81.0).ln(),
            inverse_temperature_coefficient_k: 20_000.0,
        },
        LogEquilibriumConstant {
            reference_temperature_k: 1100.0,
            log_k_at_reference: 0.9_f64.ln(),
            inverse_temperature_coefficient_k: -5_000.0,
        },
    ]
}

fn reactor(layout: &ComponentLayout, constants: [LogEquilibriumConstant; 2]) -> SmrCard {
    SmrCard::new(
        source(),
        layout,
        SmrSpecies {
            methane: CH4,
            water: WATER,
            carbon_monoxide: CO,
            carbon_dioxide: CO2,
            hydrogen: H2,
        },
        [N2],
        constants,
        100_000.0,
        SmrDomain {
            temperature_k: [800.0, 1300.0],
            pressure_pa: [100_000.0, 5_000_000.0],
            approach_temperature_k: [0.0, 50.0],
            steam_to_carbon: [0.0, 10.0],
        },
        SmrSolve {
            max_evaluations: 8192,
            log_equilibrium_tolerance: 1e-10,
            max_quantized_log_residual: 1e-4,
        },
    )
    .unwrap()
}

fn operation() -> SmrOperation {
    SmrOperation {
        conditions: SmrConditions {
            temperature_k: 1100.0,
            pressure_pa: 2_500_000.0,
            approach_temperature_k: 0.0,
        },
        heat_duty_j: [-1_000_000, 1_000_000],
    }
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

fn caloric(layout: &ComponentLayout, co_datum: f64) -> CaloricPackage {
    let card = |datum| {
        CaloricCard::new(
            reference(),
            CaloricCoefficients {
                reference_temperature_k: 1100.0,
                liquid_reference_j_per_kg: datum,
                vaporization_at_reference_j_per_kg: 0.0,
                liquid_cp_j_per_kg_k: 1_000.0,
                vapor_cp_j_per_kg_k: 1_000.0,
            },
            CaloricDomain {
                minimum_temperature_k: 300.0,
                maximum_temperature_k: 1400.0,
                minimum_pressure_pa: 100_000.0,
                maximum_pressure_pa: 5_000_000.0,
            },
        )
        .unwrap()
    };
    CaloricPackage::new(
        layout,
        reference(),
        layout
            .slots()
            .iter()
            .map(|(ix, _)| {
                (
                    *ix,
                    card(if *ix == CO {
                        co_datum
                    } else if *ix == CO2 {
                        2_000_000.0
                    } else {
                        0.0
                    }),
                )
            })
            .collect(),
        BTreeMap::new(),
    )
    .unwrap()
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
    inlet: ProcessStream,
}

impl Fixture {
    fn new() -> Self {
        let molecule = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("fixture").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("network-smr-layout", b"fixture"),
            },
            vec![
                (CH4, molecule("CH4", &[(1, 4), (6, 1)])),
                (WATER, molecule("H2O", &[(1, 2), (8, 1)])),
                (CO, molecule("CO", &[(6, 1), (8, 1)])),
                (CO2, molecule("CO2", &[(6, 1), (8, 2)])),
                (H2, molecule("H2", &[(1, 2)])),
                (N2, molecule("N2", &[(7, 2)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("network-smr-weights", b"integer"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
            ],
        )
        .unwrap();
        let caloric = caloric(&layout, 1_000_000.0);
        let inventory = StreamInventory::new(
            &layout,
            [
                (
                    CH4,
                    MaterialAmount::Species {
                        umol: 1_000_000,
                        carry_nmol: 0,
                    },
                ),
                (
                    WATER,
                    MaterialAmount::Species {
                        umol: 3_000_000,
                        carry_nmol: 0,
                    },
                ),
            ],
            [],
        )
        .unwrap();
        let enthalpy = caloric
            .evaluate(
                &layout,
                &inventory,
                &weights,
                1100.0,
                2_500_000.0,
                CaloricPhase::Vapor,
            )
            .unwrap()
            .enthalpy;
        Self {
            layout,
            weights,
            caloric,
            inlet: ProcessStream {
                inventory,
                enthalpy,
            },
        }
    }

    fn kernel(&self, operation: SmrOperation) -> SmrKernel<'_> {
        SmrKernel::new(
            &self.layout,
            energy_card(),
            reactor(&self.layout, constants()),
            &self.weights,
            &self.caloric,
            operation,
        )
        .unwrap()
    }
}

fn audit(
    f: &Fixture,
    kernel: &SmrKernel<'_>,
    inlet: &ProcessStream,
    output: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
    let output_material: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
    let inlet_energy: [&dyn FlowEnthalpyPort; 1] = [inlet];
    let outlet_energy: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("SMR-TEST/REACTOR-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &f.layout,
        weights: &f.weights,
        materials: StepMaterials {
            inflows: std::slice::from_ref(&inlet.inventory),
            outflows: &output_material,
            ..Default::default()
        },
        model: kernel.molecular_model(output),
        energy: EnergyStep {
            inlets: &inlet_energy,
            outlets: &outlet_energy,
            heat_into_unit_j: output.heat_into_unit_j,
            shaft_work_by_unit_j: output.shaft_work_by_unit_j,
            ..Default::default()
        },
    })
}

#[test]
fn known_species_formation_offsets_give_exact_duty_and_independent_audits() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let run = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&f.inlet), &[])
        .unwrap();
    assert_eq!(
        run.output.reaction_extents,
        vec![(0, ReactionExtent(700_000)), (1, ReactionExtent(300_000))]
    );
    // 0.4 mol CO * 0.028 kg/mol * 1 MJ/kg +
    // 0.3 mol CO2 * 0.044 kg/mol * 2 MJ/kg = 37,600 J.
    assert_eq!(run.output.heat_into_unit_j, 37_600);
    assert_eq!(run.output.shaft_work_by_unit_j, 0);
    assert_eq!(run.output.sinks.len(), 0);
    assert_eq!(run.output.outlets[0].inventory, run.products.effluent);
    assert_eq!(
        audit(&f, &kernel, &f.inlet, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    let MolecularModel::Reactions { matrix, extents } = kernel.molecular_model(&run.output) else {
        panic!("SMR must expose its admitted reaction columns for independent replay");
    };
    assert_eq!(matrix.card(), kernel.spec().card.unit_card());
    assert_ne!(matrix.card(), &source());
    assert_eq!(extents, &run.output.reaction_extents);
    assert_eq!(
        kernel
            .evaluate(&f.layout, std::slice::from_ref(&f.inlet), &[])
            .unwrap(),
        run.output
    );
}

#[test]
fn actual_inlet_enthalpy_sets_duty_and_bounds_are_inclusive() {
    let f = Fixture::new();
    let mut inlet = f.inlet.clone();
    inlet.enthalpy = total(reference(), 123);
    let exact = f.kernel(SmrOperation {
        heat_duty_j: [37_477, 37_477],
        ..operation()
    });
    let output = exact
        .evaluate(&f.layout, std::slice::from_ref(&inlet), &[])
        .unwrap();
    assert_eq!(output.heat_into_unit_j, 37_477);
    audit(&f, &exact, &inlet, &output).unwrap();
    let insufficient = f.kernel(SmrOperation {
        heat_duty_j: [0, 37_476],
        ..operation()
    });
    let original = inlet.clone();
    let error = insufficient
        .evaluate(&f.layout, std::slice::from_ref(&inlet), &[])
        .unwrap_err();
    assert_eq!(
        error,
        SmrKernelError::DutyOutsideRange {
            required_j: 37_477,
            allowed_j: [0, 37_476]
        }
    );
    assert_eq!(error.refusal_code(), Some(106));
    assert_eq!(inlet, original);
}

#[test]
fn independent_audit_rejects_planted_heat_and_molecular_extent_errors() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let output = kernel
        .evaluate(&f.layout, std::slice::from_ref(&f.inlet), &[])
        .unwrap();
    let mut wrong_heat = output.clone();
    wrong_heat.heat_into_unit_j += 1;
    assert!(audit(&f, &kernel, &f.inlet, &wrong_heat).is_err());
    let mut wrong_extent = output;
    wrong_extent.reaction_extents[0].1.0 -= 1;
    assert!(audit(&f, &kernel, &f.inlet, &wrong_extent).is_err());
}

#[test]
fn reference_mismatch_and_empty_inlet_energy_are_explicit_refusals() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let mut wrong = f.inlet.clone();
    wrong.enthalpy = total(
        EnthalpyReferenceId(Digest32::of("wrong-reference", b"fixture")),
        0,
    );
    let error = kernel.evaluate(&f.layout, &[wrong], &[]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
    let empty = StreamInventory::new(&f.layout, [], []).unwrap();
    let invalid = ProcessStream {
        inventory: empty.clone(),
        enthalpy: total(reference(), 17),
    };
    assert_eq!(
        kernel.evaluate(&f.layout, &[invalid], &[]).unwrap_err(),
        SmrKernelError::EmptyInletEnergy
    );
    let empty = ProcessStream {
        inventory: empty,
        enthalpy: total(reference(), 0),
    };
    let run = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&empty), &[])
        .unwrap();
    assert_eq!(run.output.heat_into_unit_j, 0);
    assert_eq!(run.products.equilibrium.quantized_log_residual, None);
    audit(&f, &kernel, &empty, &run.output).unwrap();
}

#[test]
fn derived_card_binds_equilibrium_laws_caloric_data_and_operation() {
    let f = Fixture::new();
    let nominal = f.kernel(operation()).spec().card.unit_card().digest;
    let mut changed_constants = constants();
    changed_constants[0].inverse_temperature_coefficient_k += 1.0;
    let changed = SmrKernel::new(
        &f.layout,
        energy_card(),
        reactor(&f.layout, changed_constants),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(changed.spec().card.unit_card().digest, nominal);
    let changed_caloric = caloric(&f.layout, 1_000_001.0);
    let changed = SmrKernel::new(
        &f.layout,
        energy_card(),
        reactor(&f.layout, constants()),
        &f.weights,
        &changed_caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(changed.spec().card.unit_card().digest, nominal);
    for operation in [
        SmrOperation {
            heat_duty_j: [0, 1_000_000],
            ..operation()
        },
        SmrOperation {
            conditions: SmrConditions {
                pressure_pa: 2_000_000.0,
                ..operation().conditions
            },
            ..operation()
        },
        SmrOperation {
            conditions: SmrConditions {
                approach_temperature_k: 10.0,
                ..operation().conditions
            },
            ..operation()
        },
    ] {
        assert_ne!(f.kernel(operation).spec().card.unit_card().digest, nominal);
    }
}

#[test]
fn port_shape_and_source_card_mismatch_do_not_reach_a_reaction() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    assert!(matches!(
        kernel.evaluate(&f.layout, &[], &[]).unwrap_err(),
        SmrKernelError::Network(NetworkKernelError::InputCount { .. })
    ));
    let mut source = source();
    source.digest = Digest32::of("other-source", b"fixture");
    let error = SmrKernel::new(
        &f.layout,
        EnergyCard::new(source, reference(), 0).unwrap(),
        reactor(&f.layout, constants()),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .err()
    .unwrap();
    assert_eq!(error, SmrKernelError::SourceCardMismatch);
    let error = SmrKernel::new(
        &f.layout,
        energy_card(),
        reactor(&f.layout, constants()),
        &f.weights,
        &f.caloric,
        SmrOperation {
            heat_duty_j: [1, 0],
            ..operation()
        },
    )
    .err()
    .unwrap();
    assert_eq!(error, SmrKernelError::InvalidOperation);
}
