//! Actual-fuel process heating with independent material and first-law answers.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_unitops::combustion::{
    CombustionCard, CombustionDomain, CombustionFuel, CombustionSpecies, CombustionTarget,
};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::fired_heater::{
    FiredHeaterError, FiredHeaterKernel, FiredHeaterOperation, HeatRecoveryFraction,
};
use forl_unitops::network::*;
use std::collections::BTreeMap;

const CH4: ComponentIx = ComponentIx(0);
const O2: ComponentIx = ComponentIx(1);
const CO2: ComponentIx = ComponentIx(2);
const WATER: ComponentIx = ComponentIx(3);
const N2: ComponentIx = ComponentIx(4);
const H2S: ComponentIx = ComponentIx(5);
const SO2: ComponentIx = ComponentIx(6);
const OIL: ComponentIx = ComponentIx(7);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("fired-heater-test", b"synthetic-v1"))
}

fn source() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:fired-heater:l1:synthetic@0.1.0").unwrap(),
            digest: Digest32::of("fired-heater-test-source", b"v1"),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn operation() -> FiredHeaterOperation {
    FiredHeaterOperation {
        combustion_temperature_k: 1200.0,
        flue_temperature_k: 300.0,
        pressure_pa: 150_000.0,
        process_phase: CaloricPhase::Liquid,
        process_temperature_k: [300.0, 600.0],
        requested_heat_j: 284_000,
        maximum_absorbed_heat_j: 1_000_000,
        recovery: HeatRecoveryFraction {
            numerator: 3,
            denominator: 4,
        },
        maximum_rejected_heat_j: 10_000_000,
        temperature_iterations: 96,
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new() -> Self {
        let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("fired-heater-test-layout", b"v1"),
            },
            vec![
                (CH4, species("CH4", vec![(1, 4), (6, 1)])),
                (O2, species("O2", vec![(8, 2)])),
                (CO2, species("CO2", vec![(6, 1), (8, 2)])),
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
                (N2, species("N2", vec![(7, 2)])),
                (H2S, species("H2S", vec![(1, 2), (16, 1)])),
                (SO2, species("SO2", vec![(8, 2), (16, 1)])),
                (OIL, species("C10H22", vec![(1, 22), (6, 10)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("fired-heater-test-weights", b"integers"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (16, 32_000_000),
            ],
        )
        .unwrap();
        let caloric = CaloricPackage::new(
            &layout,
            reference(),
            layout
                .slots()
                .iter()
                .map(|(component, _)| {
                    let formation = match *component {
                        CO2 | WATER => -10_000_000.0,
                        SO2 => -5_000_000.0,
                        _ => 0.0,
                    };
                    let cp = if *component == OIL { 2000.0 } else { 1000.0 };
                    (
                        *component,
                        CaloricCard::new(
                            reference(),
                            CaloricCoefficients {
                                reference_temperature_k: 300.0,
                                liquid_reference_j_per_kg: formation,
                                vaporization_at_reference_j_per_kg: 0.0,
                                liquid_cp_j_per_kg_k: cp,
                                vapor_cp_j_per_kg_k: cp,
                            },
                            CaloricDomain {
                                minimum_temperature_k: 250.0,
                                maximum_temperature_k: 1600.0,
                                minimum_pressure_pa: 100_000.0,
                                maximum_pressure_pa: 200_000.0,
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
        }
    }

    fn reactor(&self, numerator: u32) -> CombustionCard {
        CombustionCard::new(
            source().unit_card().clone(),
            &self.layout,
            CombustionSpecies {
                oxygen: O2,
                water: WATER,
                carbon_dioxide: CO2,
                sulfur_dioxide: SO2,
            },
            vec![
                CombustionFuel::Hydrocarbon {
                    component: CH4,
                    species: SpeciesToken::parse("CH4").unwrap(),
                    carbon: 1,
                    hydrogen: 4,
                },
                CombustionFuel::HydrogenSulfide(H2S),
            ],
            [N2],
            vec![
                CombustionTarget {
                    fuel: CH4,
                    numerator,
                    denominator: 100,
                },
                CombustionTarget {
                    fuel: H2S,
                    numerator,
                    denominator: 100,
                },
            ],
            CombustionDomain {
                temperature_k: [300.0, 1500.0],
                maximum_feed_nmol: Some(100_000_000_000),
            },
        )
        .unwrap()
    }

    fn kernel(&self, op: FiredHeaterOperation) -> FiredHeaterKernel<'_> {
        FiredHeaterKernel::new(
            &self.layout,
            source(),
            self.reactor(100),
            &self.weights,
            &self.caloric,
            op,
        )
        .unwrap()
    }

    fn stream(
        &self,
        rows: &[(ComponentIx, i64, i16)],
        temperature: f64,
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
                temperature,
                150_000.0,
                phase,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    fn inputs(&self, methane_umol: i64, oxygen_umol: i64) -> [ProcessStream; 3] {
        [
            self.stream(&[(OIL, 5_000_000, 0)], 300.0, CaloricPhase::Liquid),
            self.stream(&[(CH4, methane_umol, 0)], 300.0, CaloricPhase::Vapor),
            self.stream(
                &[(O2, oxygen_umol, 0), (N2, 8_000_000, 0)],
                300.0,
                CaloricPhase::Vapor,
            ),
        ]
    }

    fn audit(
        &self,
        kernel: &FiredHeaterKernel<'_>,
        inputs: &[ProcessStream],
        output: &KernelOutput,
    ) -> Result<UnitStepReceipt, UnitStepError> {
        let material_in: Vec<_> = inputs
            .iter()
            .map(|stream| stream.inventory.clone())
            .collect();
        let material_out: Vec<_> = output
            .outlets
            .iter()
            .map(|stream| stream.inventory.clone())
            .collect();
        let energy_in: Vec<&dyn FlowEnthalpyPort> = inputs
            .iter()
            .map(|stream| stream as &dyn FlowEnthalpyPort)
            .collect();
        let energy_out: Vec<&dyn FlowEnthalpyPort> = output
            .outlets
            .iter()
            .map(|stream| stream as &dyn FlowEnthalpyPort)
            .collect();
        audit_unit_step(UnitStep {
            key: &ScheduledStep {
                unit: UnitId::parse("fired-test/HEATER-1").unwrap(),
                step: SimTimeNs(0),
            },
            rung: kernel.spec().rung,
            card: &kernel.spec().card,
            layout: &self.layout,
            weights: &self.weights,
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
}

fn nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        _ => panic!("expected defined species"),
    }
}

#[test]
fn actual_combustion_heats_process_and_closes_independent_first_law() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs(1_000_000, 2_000_000);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    // One mole CH4 makes .044 kg CO2 and .036 kg water at -10 MJ/kg:
    // -800 kJ flue H. Five mol C10H22 weigh .71 kg and have Cp=1420 J/K.
    assert_eq!(run.report.combustion_release_j, 800_000);
    assert_eq!(run.report.recoverable_heat_j, 600_000);
    assert_eq!(run.report.absorbed_heat_j, 284_000);
    assert_eq!(run.report.rejected_heat_j, 516_000);
    assert_eq!(run.report.unserved_heat_j, 0);
    assert!((run.report.outlet_temperature_k - 500.0).abs() < 0.001);
    assert_eq!(nmol(&run.output.outlets[1], CO2), 1_000_000_000);
    assert_eq!(nmol(&run.output.outlets[1], WATER), 2_000_000_000);
    assert_eq!(nmol(&run.output.outlets[1], CH4), 0);
    assert_eq!(nmol(&run.output.outlets[0], OIL), 5_000_000_000);
    assert_eq!(run.output.heat_into_unit_j, -516_000);
    assert_eq!(
        f.audit(&kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn fuel_and_oxygen_shortages_reduce_actual_heat_and_temperature() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    for (methane, oxygen, release, absorbed, remaining_methane) in [
        (100_000, 2_000_000, 80_000, 60_000, 0),
        (1_000_000, 500_000, 200_000, 150_000, 750_000_000),
        (0, 2_000_000, 0, 0, 0),
        (1_000_000, 0, 0, 0, 1_000_000_000),
    ] {
        let inputs = f.inputs(methane, oxygen);
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(run.report.combustion_release_j, release);
        assert_eq!(run.report.absorbed_heat_j, absorbed);
        assert_eq!(run.report.unserved_heat_j, 284_000 - absorbed);
        assert!(run.report.fuel_limited);
        assert!(
            (run.report.outlet_temperature_k - (300.0 + absorbed as f64 / 1420.0)).abs() < 0.001
        );
        assert_eq!(nmol(&run.output.outlets[1], CH4), remaining_methane);
        f.audit(&kernel, &inputs, &run.output).unwrap();
    }
}

#[test]
fn capacity_temperature_and_empty_process_limits_reject_heat_explicitly() {
    let f = Fixture::new();
    let inputs = f.inputs(1_000_000, 2_000_000);
    for (op, absorbed) in [
        (
            FiredHeaterOperation {
                maximum_absorbed_heat_j: 100_000,
                ..operation()
            },
            100_000,
        ),
        (
            FiredHeaterOperation {
                process_temperature_k: [300.0, 400.0],
                ..operation()
            },
            142_000,
        ),
        (
            FiredHeaterOperation {
                requested_heat_j: 0,
                ..operation()
            },
            0,
        ),
        (
            FiredHeaterOperation {
                recovery: HeatRecoveryFraction {
                    numerator: 0,
                    denominator: 1,
                },
                ..operation()
            },
            0,
        ),
    ] {
        let kernel = f.kernel(op);
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(run.report.absorbed_heat_j, absorbed);
        assert_eq!(run.report.rejected_heat_j, 800_000 - absorbed);
        let heat = |joules: u64, most: u64| (joules as f64, [0.0, most as f64]);
        let (kelvin, range) = (run.report.outlet_temperature_k, op.process_temperature_k);
        let expected = [
            ("absorbed-heat", heat(absorbed, op.maximum_absorbed_heat_j)),
            (
                "rejected-heat",
                heat(800_000 - absorbed, op.maximum_rejected_heat_j),
            ),
            ("process-temperature", (kelvin, range)),
        ];
        let told = run.output.limits.iter();
        assert!(
            told.map(|one| (one.name, (one.value(), one.supported())))
                .eq(expected)
        );
        f.audit(&kernel, &inputs, &run.output).unwrap();
    }
    let kernel = f.kernel(operation());
    let mut inputs = inputs;
    inputs[0] = f.stream(&[], 300.0, CaloricPhase::Liquid);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert!(run.report.no_process_flow);
    assert_eq!(run.report.absorbed_heat_j, 0);
    assert_eq!(run.report.rejected_heat_j, 800_000);
    assert_eq!(
        run.output.outlets[0].flow_enthalpy_on(reference()).unwrap(),
        0
    );
    f.audit(&kernel, &inputs, &run.output).unwrap();
}

#[test]
fn inlet_sensible_heat_and_flue_state_are_counted_once() {
    let f = Fixture::new();
    let mut inputs = f.inputs(1_000_000, 2_000_000);
    inputs[2] = f.stream(
        &[(O2, 2_000_000, 0), (N2, 8_000_000, 0)],
        400.0,
        CaloricPhase::Vapor,
    );
    let kernel = f.kernel(operation());
    let warm_air = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(warm_air.report.combustion_release_j, 828_800);
    f.audit(&kernel, &inputs, &warm_air.output).unwrap();
    let kernel = f.kernel(FiredHeaterOperation {
        flue_temperature_k: 400.0,
        ..operation()
    });
    let inputs = f.inputs(1_000_000, 2_000_000);
    let warm_flue = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    // .304 kg actual flue at 1000 J/(kg K) retains 30,400 J.
    assert_eq!(warm_flue.report.combustion_release_j, 769_600);
    f.audit(&kernel, &inputs, &warm_flue.output).unwrap();
    let inputs = f.inputs(0, 2_000_000);
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        FiredHeaterError::FlueStateRequiresHeat { required_j: 28_800 },
    );
}

#[test]
fn incomplete_conversion_and_signed_carries_remain_real_flue_material() {
    let f = Fixture::new();
    let kernel = FiredHeaterKernel::new(
        &f.layout,
        source(),
        f.reactor(98),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    let inputs = f.inputs(1_000_000, 2_000_000);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.report.combustion_release_j, 784_000);
    assert_eq!(nmol(&run.output.outlets[1], CH4), 20_000_000);
    f.audit(&kernel, &inputs, &run.output).unwrap();
    let kernel = f.kernel(operation());
    for carry in [-731, 731] {
        let mut inputs = f.inputs(1_000_000, 2_000_000);
        inputs[1] = f.stream(&[(CH4, 1_000_000, carry)], 300.0, CaloricPhase::Vapor);
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(
            nmol(&run.output.outlets[1], CH4) + nmol(&run.output.outlets[1], CO2),
            1_000_000_000 + i128::from(carry),
        );
        f.audit(&kernel, &inputs, &run.output).unwrap();
    }
}

#[test]
fn independent_audit_rejects_invented_heat_and_missing_combustion_products() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs(1_000_000, 2_000_000);
    let output = kernel.evaluate(&f.layout, &inputs, &[]).unwrap();
    let mut forged = output.clone();
    forged.outlets[0].enthalpy = forged.outlets[0].enthalpy.add_heat(1).unwrap();
    assert!(f.audit(&kernel, &inputs, &forged).is_err());
    let mut forged = output.clone();
    forged.heat_into_unit_j += 1;
    assert!(f.audit(&kernel, &inputs, &forged).is_err());
    let mut forged = output;
    forged.outlets[1].inventory = StreamInventory::new(&f.layout, [], []).unwrap();
    assert!(f.audit(&kernel, &inputs, &forged).is_err());
}

#[test]
fn explicit_limits_references_and_invalid_operations_refuse() {
    let f = Fixture::new();
    let inputs = f.inputs(1_000_000, 2_000_000);
    let kernel = f.kernel(FiredHeaterOperation {
        maximum_rejected_heat_j: 515_999,
        ..operation()
    });
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        FiredHeaterError::RejectedHeatLimit {
            actual_j: 516_000,
            maximum_j: 515_999
        },
    );
    let kernel = f.kernel(operation());
    assert!(kernel.evaluate(&f.layout, &inputs[..2], &[]).is_err());
    let other = EnthalpyReferenceId(Digest32::of("fired-heater-test", b"foreign"));
    let mut wrong = inputs.clone();
    wrong[0].enthalpy = TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(other, 0),
        SensibleEnthalpy::on_reference(other, 0),
        ResidualEnthalpy::on_reference(other, 0),
        other,
    )
    .unwrap();
    assert_eq!(
        kernel
            .evaluate(&f.layout, &wrong, &[])
            .unwrap_err()
            .refusal_code(),
        Some(924)
    );
    let mut empty_energy = inputs.clone();
    empty_energy[0] = f.stream(&[], 300.0, CaloricPhase::Liquid);
    empty_energy[0].enthalpy = empty_energy[0].enthalpy.add_heat(1).unwrap();
    assert!(kernel.evaluate(&f.layout, &empty_energy, &[]).is_err());
    for op in [
        FiredHeaterOperation {
            recovery: HeatRecoveryFraction {
                numerator: 2,
                denominator: 1,
            },
            ..operation()
        },
        FiredHeaterOperation {
            recovery: HeatRecoveryFraction {
                numerator: 0,
                denominator: 0,
            },
            ..operation()
        },
        FiredHeaterOperation {
            temperature_iterations: 0,
            ..operation()
        },
        FiredHeaterOperation {
            process_temperature_k: [600.0, 300.0],
            ..operation()
        },
        FiredHeaterOperation {
            requested_heat_j: u64::MAX,
            ..operation()
        },
    ] {
        assert!(matches!(
            FiredHeaterKernel::new(
                &f.layout,
                source(),
                f.reactor(100),
                &f.weights,
                &f.caloric,
                op
            ),
            Err(FiredHeaterError::InvalidOperation)
        ));
    }
}

#[test]
fn operating_and_reaction_changes_bind_identity_and_runs_repeat() {
    let f = Fixture::new();
    let baseline = f.kernel(operation());
    for op in [
        FiredHeaterOperation {
            requested_heat_j: 284_001,
            ..operation()
        },
        FiredHeaterOperation {
            flue_temperature_k: 301.0,
            ..operation()
        },
        FiredHeaterOperation {
            recovery: HeatRecoveryFraction {
                numerator: 1,
                denominator: 2,
            },
            ..operation()
        },
        FiredHeaterOperation {
            maximum_absorbed_heat_j: 999_999,
            ..operation()
        },
    ] {
        assert_ne!(baseline.spec().card, f.kernel(op).spec().card);
    }
    let incomplete = FiredHeaterKernel::new(
        &f.layout,
        source(),
        f.reactor(98),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(baseline.spec().card, incomplete.spec().card);
    let inputs = f.inputs(1_000_000, 2_000_000);
    let a = baseline.evaluate(&f.layout, &inputs, &[]).unwrap();
    let b = baseline.evaluate(&f.layout, &inputs, &[]).unwrap();
    assert_eq!(a, b);
    assert_eq!(
        f.audit(&baseline, &inputs, &a).unwrap().digest(),
        f.audit(&baseline, &inputs, &b).unwrap().digest(),
    );
}
