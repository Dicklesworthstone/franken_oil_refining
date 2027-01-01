//! Independent physical witnesses for supplied-state, actual-fuel steam generation.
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
use forl_unitops::network::fired_boiler::{
    FiredBoilerError, FiredBoilerKernel, FiredBoilerOperation,
};
use forl_unitops::network::fired_heater::HeatRecoveryFraction;
use forl_unitops::network::*;
use std::collections::BTreeMap;

const CH4: ComponentIx = ComponentIx(0);
const O2: ComponentIx = ComponentIx(1);
const CO2: ComponentIx = ComponentIx(2);
const WATER: ComponentIx = ComponentIx(3);
const N2: ComponentIx = ComponentIx(4);
const SO2: ComponentIx = ComponentIx(5);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("boiler-test", b"synthetic-v1"))
}

fn source() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:boiler:l1:synthetic@0.1.0").unwrap(),
            digest: Digest32::of("boiler-test-source", b"v1"),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn operation() -> FiredBoilerOperation {
    FiredBoilerOperation {
        water_component: WATER,
        feedwater_temperature_k: 300.0,
        steam_temperature_k: 400.0,
        steam_pressure_pa: 3_000_000.0,
        combustion_temperature_k: 1200.0,
        flue_temperature_k: 300.0,
        flue_pressure_pa: 150_000.0,
        requested_steam_nmol: 8_000_000_000,
        maximum_steam_nmol: 10_000_000_000,
        maximum_feedwater_nmol: 10_000_000_000,
        maximum_absorbed_heat_j: 1_000_000,
        maximum_rejected_heat_j: 10_000_000,
        recovery: HeatRecoveryFraction {
            numerator: 3,
            denominator: 4,
        },
        split_denominator: 1000,
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new() -> Self {
        Self::water_datum(0.0)
    }

    fn water_datum(water_datum: f64) -> Self {
        let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("boiler-test-layout", b"v1"),
            },
            vec![
                (CH4, species("CH4", vec![(1, 4), (6, 1)])),
                (O2, species("O2", vec![(8, 2)])),
                (CO2, species("CO2", vec![(6, 1), (8, 2)])),
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
                (N2, species("N2", vec![(7, 2)])),
                (SO2, species("SO2", vec![(8, 2), (16, 1)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("boiler-test-weights", b"integer"),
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
                    let water = *component == WATER;
                    (
                        *component,
                        CaloricCard::new(
                            reference(),
                            CaloricCoefficients {
                                reference_temperature_k: 300.0,
                                liquid_reference_j_per_kg: if water {
                                    water_datum
                                } else if *component == CO2 {
                                    -20_000_000.0
                                } else {
                                    0.0
                                },
                                vaporization_at_reference_j_per_kg: if water {
                                    2_800_000.0
                                } else {
                                    0.0
                                },
                                liquid_cp_j_per_kg_k: if water { 4000.0 } else { 1000.0 },
                                vapor_cp_j_per_kg_k: if water { 2000.0 } else { 1000.0 },
                            },
                            CaloricDomain {
                                minimum_temperature_k: 250.0,
                                maximum_temperature_k: 1500.0,
                                minimum_pressure_pa: 100_000.0,
                                maximum_pressure_pa: 4_000_000.0,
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

    fn reactor(&self, conversion: u32) -> CombustionCard {
        CombustionCard::new(
            source().unit_card().clone(),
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
                numerator: conversion,
                denominator: 100,
            }],
            CombustionDomain {
                temperature_k: [300.0, 1500.0],
                maximum_feed_nmol: Some(100_000_000_000),
            },
        )
        .unwrap()
    }

    fn kernel(&self, op: FiredBoilerOperation) -> FiredBoilerKernel<'_> {
        FiredBoilerKernel::new(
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
        temperature_k: f64,
        phase: CaloricPhase,
    ) -> ProcessStream {
        let inventory = StreamInventory::new(
            &self.layout,
            rows.iter()
                .map(|&(c, umol, carry_nmol)| (c, MaterialAmount::Species { umol, carry_nmol })),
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
            self.stream(&[(WATER, 8_000_000, 0)], 300.0, CaloricPhase::Liquid),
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
        kernel: &FiredBoilerKernel<'_>,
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
                unit: UnitId::parse("boiler-test/BOILER-1").unwrap(),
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
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined species expected"),
    }
}

#[test]
fn actual_fuel_boils_existing_water_with_independent_energy_and_atom_answers() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs(1_000_000, 2_000_000);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    // 1 mol methane: .044kg CO2 at -20MJ/kg, .036kg flue H2O at +2.8MJ/kg.
    // Boiler feedwater .144kg gains 3MJ/kg to reach its supplied vapor state.
    assert_eq!(run.report.combustion_release_j, 779_200);
    assert_eq!(run.report.recoverable_heat_j, 584_400);
    assert_eq!(run.report.absorbed_heat_j, 432_000);
    assert_eq!(run.report.rejected_heat_j, 347_200);
    assert_eq!(run.report.generated_steam_nmol, 8_000_000_000);
    assert_eq!(run.report.unserved_steam_nmol, 0);
    assert_eq!(run.report.unused_feedwater_nmol, 0);
    assert_eq!(run.report.rounding_reserve_j, 0);
    assert_eq!(nmol(&run.output.outlets[0], WATER), 8_000_000_000);
    assert_eq!(nmol(&run.output.outlets[2], WATER), 2_000_000_000);
    assert_eq!(nmol(&run.output.outlets[2], CO2), 1_000_000_000);
    assert_eq!(nmol(&run.output.outlets[2], CH4), 0);
    assert_eq!(run.output.heat_into_unit_j, -347_200);
    assert_eq!(
        f.audit(&kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn fuel_shortage_retains_unconverted_feedwater_and_never_overspends_recovered_heat() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs(500_000, 2_000_000);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    // 292200J recoverable. Grid points 676 and677 need 292032 and292464J.
    assert_eq!(run.report.combustion_release_j, 389_600);
    assert_eq!(run.report.recoverable_heat_j, 292_200);
    assert_eq!(run.report.selected_parts, 676);
    assert_eq!(run.report.generated_steam_nmol, 5_408_000_000);
    assert_eq!(run.report.unused_feedwater_nmol, 2_592_000_000);
    assert_eq!(run.report.absorbed_heat_j, 292_032);
    assert_eq!(run.report.rounding_reserve_j, 4);
    assert!(run.report.fuel_limited);
    assert_eq!(run.report.rejected_heat_j, 97_568);
    f.audit(&kernel, &inputs, &run.output).unwrap();
}

#[test]
fn oxygen_shortage_changes_real_combustion_and_steam_while_unburned_fuel_leaves() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs(1_000_000, 500_000);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.report.combustion_release_j, 194_800);
    assert_eq!(run.report.recoverable_heat_j, 146_100);
    assert_eq!(run.report.selected_parts, 338);
    assert_eq!(run.report.generated_steam_nmol, 2_704_000_000);
    assert_eq!(run.report.absorbed_heat_j, 146_016);
    assert_eq!(nmol(&run.output.outlets[2], CH4), 750_000_000);
    assert_eq!(nmol(&run.output.outlets[2], CO2), 250_000_000);
    assert!(run.combustion.report.oxygen_limited);
    f.audit(&kernel, &inputs, &run.output).unwrap();
}

#[test]
fn zero_fuel_or_oxygen_cannot_generate_steam() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    for (fuel, oxygen) in [(0, 2_000_000), (1_000_000, 0)] {
        let inputs = f.inputs(fuel, oxygen);
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(run.report.generated_steam_nmol, 0);
        assert_eq!(run.report.absorbed_heat_j, 0);
        assert_eq!(run.report.combustion_release_j, 0);
        assert_eq!(run.output.outlets[1], inputs[0]);
        assert_eq!(nmol(&run.output.outlets[2], CH4), i128::from(fuel) * 1000);
        f.audit(&kernel, &inputs, &run.output).unwrap();
    }
}

#[test]
fn feedwater_shortage_limits_delivery_without_manufacturing_material() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let mut inputs = f.inputs(1_000_000, 2_000_000);
    inputs[0] = f.stream(&[(WATER, 4_000_000, 0)], 300.0, CaloricPhase::Liquid);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.report.generated_steam_nmol, 4_000_000_000);
    assert_eq!(run.report.unserved_steam_nmol, 4_000_000_000);
    assert_eq!(run.report.absorbed_heat_j, 216_000);
    assert!(run.report.water_limited);
    f.audit(&kernel, &inputs, &run.output).unwrap();
}

#[test]
fn request_and_nameplate_limits_apply_to_actual_material_draws() {
    let f = Fixture::new();
    let inputs = f.inputs(1_000_000, 2_000_000);
    for (op, expected) in [
        (
            FiredBoilerOperation {
                requested_steam_nmol: 4_000_000_000,
                ..operation()
            },
            4_000_000_000,
        ),
        (
            FiredBoilerOperation {
                maximum_steam_nmol: 3_000_000_000,
                ..operation()
            },
            3_000_000_000,
        ),
        (
            FiredBoilerOperation {
                requested_steam_nmol: 3_000_000_000,
                split_denominator: 1,
                ..operation()
            },
            0,
        ),
    ] {
        let kernel = f.kernel(op);
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(run.report.generated_steam_nmol, expected);
        assert!(run.report.generated_steam_nmol <= op.requested_steam_nmol);
        assert!(run.report.generated_steam_nmol <= op.maximum_steam_nmol);
        assert_eq!(run.report.grid_limited, op.split_denominator == 1);
        f.audit(&kernel, &inputs, &run.output).unwrap();
    }
}

#[test]
fn absorbed_duty_limit_and_zero_recovery_constrain_real_generation() {
    let f = Fixture::new();
    let inputs = f.inputs(1_000_000, 2_000_000);
    for op in [
        FiredBoilerOperation {
            maximum_absorbed_heat_j: 100_000,
            maximum_feedwater_nmol: 11_000_000_000,
            ..operation()
        },
        FiredBoilerOperation {
            maximum_absorbed_heat_j: 0,
            ..operation()
        },
        FiredBoilerOperation {
            recovery: HeatRecoveryFraction {
                numerator: 0,
                denominator: 1,
            },
            ..operation()
        },
    ] {
        let kernel = f.kernel(op);
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        if op.maximum_absorbed_heat_j == 100_000 {
            assert_eq!(run.report.generated_steam_nmol, 1_848_000_000);
            assert_eq!(run.report.absorbed_heat_j, 99_792);
            assert!(run.report.heat_capacity_limited);
        } else {
            assert_eq!(run.report.generated_steam_nmol, 0);
        }
        assert!(run.report.absorbed_heat_j <= op.maximum_absorbed_heat_j);
        assert!(run.report.absorbed_heat_j <= run.report.recoverable_heat_j);
        let (report, most) = (&run.report, op);
        let steam = report.generated_steam_nmol;
        let water = steam + report.unused_feedwater_nmol;
        let expected = [
            ("feedwater", water, most.maximum_feedwater_nmol),
            ("steam", steam, most.maximum_steam_nmol),
            (
                "absorbed-heat",
                report.absorbed_heat_j,
                most.maximum_absorbed_heat_j,
            ),
            (
                "rejected-heat",
                report.rejected_heat_j,
                most.maximum_rejected_heat_j,
            ),
        ];
        let expected = expected.map(|(name, value, most)| (name, value as f64, [0.0, most as f64]));
        let told = run.output.limits.iter();
        assert!(
            told.map(|one| (one.name, one.value(), one.supported()))
                .eq(expected)
        );
        f.audit(&kernel, &inputs, &run.output).unwrap();
    }
}

#[test]
fn empty_feedwater_or_zero_demand_rejects_all_release_explicitly() {
    let f = Fixture::new();
    for empty in [false, true] {
        let kernel = f.kernel(if empty {
            operation()
        } else {
            FiredBoilerOperation {
                requested_steam_nmol: 0,
                ..operation()
            }
        });
        let mut inputs = f.inputs(1_000_000, 2_000_000);
        if empty {
            inputs[0] = f.stream(&[], 300.0, CaloricPhase::Liquid);
        }
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(run.report.generated_steam_nmol, 0);
        assert_eq!(run.report.rejected_heat_j, 779_200);
        assert_eq!(run.output.outlets[1], inputs[0]);
        f.audit(&kernel, &inputs, &run.output).unwrap();
    }
}

#[test]
fn signed_formation_enthalpies_are_partitioned_without_datum_relabelling() {
    let f = Fixture::water_datum(-10_000_000.0);
    let kernel = f.kernel(FiredBoilerOperation {
        requested_steam_nmol: 4_000_000_000,
        ..operation()
    });
    let inputs = f.inputs(1_000_000, 2_000_000);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(inputs[0].flow_enthalpy_on(reference()).unwrap(), -1_440_000);
    assert_eq!(
        run.output.outlets[0].flow_enthalpy_on(reference()).unwrap(),
        -504_000
    );
    assert_eq!(
        run.output.outlets[1].flow_enthalpy_on(reference()).unwrap(),
        -720_000
    );
    assert_eq!(run.report.absorbed_heat_j, 216_000);
    f.audit(&kernel, &inputs, &run.output).unwrap();
}

#[test]
fn signed_material_carries_survive_generation_and_unused_water_exactly() {
    let f = Fixture::new();
    let kernel = f.kernel(FiredBoilerOperation {
        requested_steam_nmol: 4_000_000_000,
        ..operation()
    });
    for carry in [-731, 731] {
        let mut inputs = f.inputs(1_000_000, 2_000_000);
        inputs[0] = f.stream(&[(WATER, 8_000_000, carry)], 300.0, CaloricPhase::Liquid);
        inputs[1] = f.stream(&[(CH4, 1_000_000, carry)], 300.0, CaloricPhase::Vapor);
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(
            nmol(&run.output.outlets[0], WATER) + nmol(&run.output.outlets[1], WATER),
            8_000_000_000 + i128::from(carry)
        );
        assert_eq!(
            nmol(&run.output.outlets[2], CH4) + nmol(&run.output.outlets[2], CO2),
            1_000_000_000 + i128::from(carry)
        );
        assert!(run.report.generated_steam_nmol <= 4_000_000_000);
        f.audit(&kernel, &inputs, &run.output).unwrap();
    }
}

#[test]
fn declared_feedwater_state_and_purity_are_enforced_before_generation() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let mut inputs = f.inputs(1_000_000, 2_000_000);
    inputs[0].enthalpy = inputs[0].enthalpy.add_heat(1).unwrap();
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        FiredBoilerError::FeedwaterEnthalpyMismatch {
            actual_j: 1,
            expected_j: 0
        }
    );
    inputs[0] = f.stream(
        &[(WATER, 8_000_000, 0), (N2, 1, 0)],
        300.0,
        CaloricPhase::Liquid,
    );
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        FiredBoilerError::ImpureWater(N2)
    );
    inputs[0] = f.stream(&[(WATER, 11_000_000, 0)], 300.0, CaloricPhase::Liquid);
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        FiredBoilerError::FeedwaterCapacity {
            actual_nmol: 11_000_000_000,
            maximum_nmol: 10_000_000_000
        }
    );
}

#[test]
fn foreign_energy_reference_is_rejected_without_boiling() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let mut inputs = f.inputs(1_000_000, 2_000_000);
    inputs[1].enthalpy =
        TotalEnthalpy::sum(EnthalpyReferenceId(Digest32::of("foreign", b"datum")), &[]).unwrap();
    let error = kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
}

#[test]
fn hot_flue_cannot_hide_an_external_heat_source_and_rejection_limit_is_real() {
    let f = Fixture::new();
    let kernel = f.kernel(FiredBoilerOperation {
        flue_temperature_k: 400.0,
        ..operation()
    });
    let inputs = f.inputs(0, 2_000_000);
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        FiredBoilerError::FlueStateRequiresHeat { required_j: 28_800 }
    );
    let kernel = f.kernel(FiredBoilerOperation {
        maximum_rejected_heat_j: 347_199,
        ..operation()
    });
    let inputs = f.inputs(1_000_000, 2_000_000);
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        FiredBoilerError::RejectedHeatLimit {
            actual_j: 347_200,
            maximum_j: 347_199
        }
    );
}

#[test]
fn incomplete_burn_retains_fuel_and_cannot_create_its_unreleased_heat() {
    let f = Fixture::new();
    let kernel = FiredBoilerKernel::new(
        &f.layout,
        source(),
        f.reactor(50),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    let inputs = f.inputs(1_000_000, 2_000_000);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(nmol(&run.output.outlets[2], CH4), 500_000_000);
    assert_eq!(run.report.combustion_release_j, 389_600);
    assert_eq!(run.report.generated_steam_nmol, 5_408_000_000);
    f.audit(&kernel, &inputs, &run.output).unwrap();
}

#[test]
fn complete_outputs_repeat_and_operation_changes_are_bound_into_identity() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs(500_000, 2_000_000);
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap(),
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap()
    );
    for op in [
        FiredBoilerOperation {
            requested_steam_nmol: 7_000_000_000,
            ..operation()
        },
        FiredBoilerOperation {
            maximum_steam_nmol: 8_000_000_000,
            ..operation()
        },
        FiredBoilerOperation {
            steam_temperature_k: 401.0,
            ..operation()
        },
        FiredBoilerOperation {
            split_denominator: 999,
            ..operation()
        },
    ] {
        assert_ne!(
            kernel.spec().card.unit_card(),
            f.kernel(op).spec().card.unit_card()
        );
    }
}

#[test]
fn invalid_boiler_operating_data_and_mismatched_source_card_refuse() {
    let f = Fixture::new();
    for op in [
        FiredBoilerOperation {
            split_denominator: 0,
            ..operation()
        },
        FiredBoilerOperation {
            steam_pressure_pa: f64::NAN,
            ..operation()
        },
        FiredBoilerOperation {
            recovery: HeatRecoveryFraction {
                numerator: 2,
                denominator: 1,
            },
            ..operation()
        },
        FiredBoilerOperation {
            maximum_absorbed_heat_j: u64::MAX,
            ..operation()
        },
    ] {
        assert!(matches!(
            FiredBoilerKernel::new(
                &f.layout,
                source(),
                f.reactor(100),
                &f.weights,
                &f.caloric,
                op
            ),
            Err(FiredBoilerError::InvalidOperation)
        ));
    }
    let other = EnergyCard::new(
        UnitCardRef {
            id: source().unit_card().id.clone(),
            digest: Digest32::of("foreign", b"source"),
        },
        reference(),
        0,
    )
    .unwrap();
    assert!(matches!(
        FiredBoilerKernel::new(
            &f.layout,
            other,
            f.reactor(100),
            &f.weights,
            &f.caloric,
            operation()
        ),
        Err(FiredBoilerError::SourceCardMismatch)
    ));
}

#[test]
fn independent_audit_rejects_forged_steam_heat_and_disappearing_flue() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs(1_000_000, 2_000_000);
    let output = kernel.evaluate(&f.layout, &inputs, &[]).unwrap();
    let mut forged = output.clone();
    forged.outlets[0].enthalpy = forged.outlets[0].enthalpy.add_heat(1).unwrap();
    assert!(f.audit(&kernel, &inputs, &forged).is_err());
    let mut forged = output.clone();
    forged.heat_into_unit_j = 0;
    assert!(f.audit(&kernel, &inputs, &forged).is_err());
    let mut forged = output;
    forged.outlets[2].inventory = StreamInventory::new(&f.layout, [], []).unwrap();
    assert!(f.audit(&kernel, &inputs, &forged).is_err());
}
