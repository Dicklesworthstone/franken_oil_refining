//! Actual-inventory Kremser contact, caloric service and interval gas capacity.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, audit_unit_step};
use forl_unitops::gas_plant::{
    AbsorberBinding, AbsorberOperation as ContactOperation, GasPlantError, MolarBasis, Outlet,
};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::gas_plant::absorber::{
    AbsorberKernel, AbsorberKernelError, AbsorberModel, AbsorberOperation,
};
use forl_unitops::network::gas_plant::{GasPlantKernelError, GasPlantState};
use forl_unitops::network::*;
use std::collections::BTreeMap;

const PROPANE: ComponentIx = ComponentIx(0);
const BUTANE: ComponentIx = ComponentIx(1);
const LEAN: ComponentIx = ComponentIx(2);
const SALT: TraceAccount = TraceAccount::SodiumChloride;

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("gas-absorber-test", b"reference"))
}

fn source() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:gasplant:l1:synthetic-absorption@0.1.0").unwrap(),
            digest: Digest32::of("gas-absorber-test", b"source"),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn operation() -> AbsorberOperation {
    AbsorberOperation {
        contact: ContactOperation {
            theoretical_stages: 5,
            recovery_denominator: 6,
        },
        state: GasPlantState {
            temperature_k: 300.0,
            pressure_pa: 1_000_000.0,
        },
        heat_duty_j: [i64::MIN, i64::MAX],
        maximum_gas_mol_per_second: None,
    }
}

fn molecule(umol: i64) -> MaterialAmount {
    MaterialAmount::Species {
        umol,
        carry_nmol: 0,
    }
}

fn nmol(stock: &StreamInventory, component: ComponentIx) -> i128 {
    match stock.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("expected molecule"),
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("synthetic-gas-absorber").unwrap(),
            digest: Digest32::of("gas-absorber-test", b"layout"),
        };
        let molecule = |name, carbon, hydrogen| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: vec![(1, hydrogen), (6, carbon)].into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            revision.clone(),
            vec![
                (PROPANE, molecule("C3H8", 3, 8)),
                (BUTANE, molecule("C4H10", 4, 10)),
                (
                    LEAN,
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("lean-oil").unwrap(),
                        characterization: revision,
                    },
                ),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("gas-absorber-test", b"integer-weights"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (11, 23_000_000),
                (16, 32_000_000),
                (17, 35_000_000),
                (23, 51_000_000),
                (28, 59_000_000),
            ],
        )
        .unwrap();
        let card = || {
            CaloricCard::new(
                reference(),
                CaloricCoefficients {
                    reference_temperature_k: 300.0,
                    liquid_reference_j_per_kg: 0.0,
                    vaporization_at_reference_j_per_kg: 500_000.0,
                    liquid_cp_j_per_kg_k: 2000.0,
                    vapor_cp_j_per_kg_k: 2000.0,
                },
                CaloricDomain {
                    minimum_temperature_k: 250.0,
                    maximum_temperature_k: 800.0,
                    minimum_pressure_pa: 100_000.0,
                    maximum_pressure_pa: 2_000_000.0,
                },
            )
            .unwrap()
        };
        let caloric = CaloricPackage::new(
            &layout,
            reference(),
            layout.slots().iter().map(|(ix, _)| (*ix, card())).collect(),
            BTreeMap::from([(SALT, card())]),
        )
        .unwrap();
        Self {
            layout,
            weights,
            caloric,
        }
    }

    fn model(&self) -> AbsorberModel<'_> {
        AbsorberModel {
            weights: &self.weights,
            caloric: &self.caloric,
            gas_bindings: [PROPANE, BUTANE]
                .into_iter()
                .map(|ix| {
                    (
                        ix,
                        AbsorberBinding {
                            molar_basis: MolarBasis::Defined,
                            equilibrium_k: 0.5,
                        },
                    )
                })
                .collect(),
            lean_bindings: BTreeMap::from([(
                LEAN,
                MolarBasis::Attributed {
                    molar_mass_fg_per_nmol: 142_000_000,
                },
            )]),
            gas_traces: BTreeMap::from([(SALT, Outlet::Bottoms)]),
        }
    }

    fn kernel(&self, op: AbsorberOperation) -> AbsorberKernel<'_> {
        AbsorberKernel::new(&self.layout, source(), self.model(), op).unwrap()
    }

    fn stream(
        &self,
        inventory: StreamInventory,
        temperature_k: f64,
        phase: CaloricPhase,
    ) -> ProcessStream {
        let enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                temperature_k,
                1_000_000.0,
                phase,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    fn gas(&self, temperature_k: f64) -> ProcessStream {
        self.stream(
            StreamInventory::new(
                &self.layout,
                [
                    (PROPANE, molecule(1_000_000)),
                    (BUTANE, molecule(1_000_000)),
                ],
                [],
            )
            .unwrap(),
            temperature_k,
            CaloricPhase::Vapor,
        )
    }

    fn lean(&self, amount_umol: i64, temperature_k: f64) -> ProcessStream {
        self.stream(
            StreamInventory::new(
                &self.layout,
                [(
                    LEAN,
                    MaterialAmount::Attributed {
                        bulk_umol: [10 * amount_umol, 22 * amount_umol, 0, 0, 0, 0, 0],
                        ash_ug: 0,
                    },
                )],
                [],
            )
            .unwrap(),
            temperature_k,
            CaloricPhase::Liquid,
        )
    }

    fn inputs(&self) -> [ProcessStream; 2] {
        [self.gas(300.0), self.lean(1_000_000, 300.0)]
    }

    fn audit<K: UnitKernel>(&self, kernel: &K, inputs: &[ProcessStream], output: &KernelOutput) {
        let material_in: Vec<_> = inputs.iter().map(|s| s.inventory.clone()).collect();
        let material_out: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
        assert_eq!(
            StreamInventory::mix(&self.layout, &material_in).unwrap(),
            StreamInventory::mix(&self.layout, &material_out).unwrap()
        );
        let energy_in: Vec<&dyn FlowEnthalpyPort> =
            inputs.iter().map(|s| s as &dyn FlowEnthalpyPort).collect();
        let energy_out: Vec<&dyn FlowEnthalpyPort> = output
            .outlets
            .iter()
            .map(|s| s as &dyn FlowEnthalpyPort)
            .collect();
        let receipt = audit_unit_step(UnitStep {
            key: &ScheduledStep {
                unit: UnitId::parse("gas-test/ABS-1").unwrap(),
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
        .unwrap();
        assert_eq!(receipt.energy().residual_j, 0);
    }
}

#[test]
fn actual_unity_factor_recovers_five_sixths_and_removes_real_condensation_heat() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs();
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert!(run.report.contact_active);
    assert_eq!(run.report.gas_amount_nmol, 2_000_000_000);
    assert_eq!(run.report.lean_amount_nmol, 1_000_000_000);
    for recovery in &run.report.recoveries {
        assert_eq!(recovery.absorbed_fraction, 5.0 / 6.0);
        assert_eq!(recovery.absorbed_parts, 5);
    }
    for component in [PROPANE, BUTANE] {
        assert_eq!(
            nmol(&run.output.outlets[0].inventory, component),
            166_667_000
        );
        assert_eq!(
            nmol(&run.output.outlets[1].inventory, component),
            833_333_000
        );
    }
    assert_eq!(
        run.output.outlets[1].inventory.rows().get(&LEAN),
        inputs[1].inventory.rows().get(&LEAN)
    );
    // Native splits canonical umol rows separately from their existing carry.
    // The 102 g wet gas carries 51 kJ latent heat. Actual residue is 17.000034 g,
    // carrying 8500.017 J, which rounds to 8500 J at the external caloric port.
    assert_eq!(run.report.inlet_enthalpy_j, 51_000);
    assert_eq!(run.report.outlet_enthalpy_j, 8_500);
    assert_eq!(run.output.heat_into_unit_j, -42_500);
    assert!(run.report.elapsed_ns.is_none());
    assert!(run.report.actual_gas_mol_per_second.is_none());
    let services = kernel
        .evaluate_with_utilities(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(services.utilities.cooling_j, 42_500);
    assert_eq!(services.utilities.heating_j, 0);
    services.utilities.check(&services.output).unwrap();
    assert!(!run.output.apportionment_receipts.is_empty());
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn lean_rate_changes_recovery_using_actual_molar_characterization() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let rich = kernel
        .evaluate_with_report(&f.layout, &f.inputs(), &[])
        .unwrap();
    let inputs = [f.gas(300.0), f.lean(500_000, 300.0)];
    let lean = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    // Halving actual solvent makes A=0.5; five stages absorb31/63.
    assert_eq!(lean.report.lean_amount_nmol, 500_000_000);
    for recovery in &lean.report.recoveries {
        assert!((recovery.absorbed_fraction - 31.0 / 63.0).abs() < 1e-12);
    }
    assert!(
        nmol(&lean.output.outlets[0].inventory, PROPANE)
            > nmol(&rich.output.outlets[0].inventory, PROPANE)
    );
    assert!(lean.output.heat_into_unit_j > rich.output.heat_into_unit_j);
    f.audit(&kernel, &inputs, &lean.output);
}

#[test]
fn common_contact_state_uses_both_actual_inlet_enthalpies_and_bounded_duty() {
    let f = Fixture::new();
    let inputs = [f.gas(310.0), f.lean(1_000_000, 320.0)];
    let mut op = operation();
    op.state.temperature_k = 330.0;
    op.heat_duty_j = [-35_580, -35_580];
    let kernel = f.kernel(op);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    // Hin=0.102*(500000+2000*10)+0.142*2000*20=58720J.
    // Hout=0.244*2000*30+8500=23140J, after actual stock rounding.
    assert_eq!(run.report.inlet_enthalpy_j, 58_720);
    assert_eq!(run.report.outlet_enthalpy_j, 23_140);
    assert_eq!(run.output.heat_into_unit_j, -35_580);
    f.audit(&kernel, &inputs, &run.output);
    op.heat_duty_j = [-35_579, 0];
    assert!(matches!(
        f.kernel(op).evaluate(&f.layout, &inputs, &[]),
        Err(AbsorberKernelError::DutyOutsideRange {
            required_j: -35_580,
            ..
        })
    ));
}

#[test]
fn gas_capacity_uses_explicit_elapsed_time_and_includes_every_evaluation_path() {
    let f = Fixture::new();
    let inputs = f.inputs();
    let mut op = operation();
    op.maximum_gas_mol_per_second = Some(1.0);
    let kernel = f.kernel(op);
    assert!(matches!(
        kernel.evaluate(&f.layout, &inputs, &[]),
        Err(AbsorberKernelError::MissingInterval)
    ));
    assert!(matches!(
        kernel.evaluate_with_utilities(&f.layout, &inputs, &[]),
        Err(AbsorberKernelError::MissingInterval)
    ));
    let run = kernel
        .evaluate_interval_with_report(
            SimTimeNs(5_000_000_000),
            SimTimeNs(7_000_000_000),
            &f.layout,
            &inputs,
            &[],
        )
        .unwrap();
    assert_eq!(run.report.elapsed_ns, Some(2_000_000_000));
    assert_eq!(run.report.actual_gas_mol_per_second, Some(1.0));
    f.audit(&kernel, &inputs, &run.output);
    let short = kernel
        .evaluate_interval_with_utilities(
            SimTimeNs(0),
            SimTimeNs(1_000_000_000),
            &f.layout,
            &inputs,
            &[],
        )
        .unwrap_err();
    assert!(matches!(
        short,
        AbsorberKernelError::Physical(GasPlantKernelError::Native(
            GasPlantError::CapacityExceeded {
                actual_mol_per_second: 2.0,
                maximum_mol_per_second: 1.0
            }
        ))
    ));
    assert_eq!(short.refusal_code(), Some(110));
    let mapped = MapError::new(kernel, |error: AbsorberKernelError| error.to_string());
    assert!(
        mapped
            .evaluate_with_utilities(&f.layout, &inputs, &[])
            .is_err()
    );
    let accepted = mapped
        .evaluate_interval_with_utilities(
            SimTimeNs(0),
            SimTimeNs(2_000_000_000),
            &f.layout,
            &inputs,
            &[],
        )
        .unwrap();
    assert_eq!(accepted.output, run.output);
    assert_eq!(accepted.utilities.cooling_j, 42_500);
    accepted.utilities.check(&accepted.output).unwrap();
}

#[test]
fn interval_subtraction_is_widened_and_nonpositive_intervals_are_refused() {
    let f = Fixture::new();
    let mut op = operation();
    op.maximum_gas_mol_per_second = Some(1.0);
    let kernel = f.kernel(op);
    let run = kernel
        .evaluate_interval_with_report(
            SimTimeNs(i64::MIN),
            SimTimeNs(i64::MAX),
            &f.layout,
            &f.inputs(),
            &[],
        )
        .unwrap();
    assert_eq!(run.report.elapsed_ns, Some(i128::from(u64::MAX)));
    assert!(run.report.actual_gas_mol_per_second.unwrap() < 1e-9);
    for (start, end) in [(0, 0), (5, 4)] {
        assert!(matches!(
            kernel.evaluate_interval(
                SimTimeNs(start),
                SimTimeNs(end),
                &f.layout,
                &f.inputs(),
                &[]
            ),
            Err(AbsorberKernelError::InvalidInterval { .. })
        ));
    }
}

#[test]
fn zero_stages_and_missing_phase_are_real_bypass_states_including_free_traces() {
    let f = Fixture::new();
    let gas_stock = StreamInventory::mix(
        &f.layout,
        &[
            f.gas(300.0).inventory,
            StreamInventory::new(&f.layout, [], [(SALT, 1000)]).unwrap(),
        ],
    )
    .unwrap();
    let gas = f.stream(gas_stock, 300.0, CaloricPhase::Vapor);
    let lean = f.lean(1_000_000, 300.0);
    let mut op = operation();
    op.contact.theoretical_stages = 0;
    let kernel = f.kernel(op);
    let inputs = [gas.clone(), lean.clone()];
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert!(!run.report.contact_active);
    assert_eq!(run.output.outlets[0], gas);
    assert_eq!(run.output.outlets[1], lean);
    assert_eq!(run.output.heat_into_unit_j, 0);
    f.audit(&kernel, &inputs, &run.output);
    let kernel = f.kernel(operation());
    let no_lean = [gas.clone(), f.lean(0, 300.0)];
    let run = kernel
        .evaluate_with_report(&f.layout, &no_lean, &[])
        .unwrap();
    assert!(!run.report.contact_active);
    assert_eq!(run.output.outlets[0], gas);
    assert!(run.output.outlets[1].inventory.rows().is_empty());
    f.audit(&kernel, &no_lean, &run.output);
    let empty_gas = f.stream(
        StreamInventory::new(&f.layout, [], []).unwrap(),
        300.0,
        CaloricPhase::Vapor,
    );
    let only_lean = [empty_gas, lean.clone()];
    let run = kernel
        .evaluate_with_report(&f.layout, &only_lean, &[])
        .unwrap();
    assert_eq!(run.report.gas_amount_nmol, 0);
    assert_eq!(run.output.outlets[1], lean);
    assert_eq!(run.output.heat_into_unit_j, 0);
    f.audit(&kernel, &only_lean, &run.output);
}

#[test]
fn loaded_lean_and_phantom_inlet_heat_cannot_be_accepted_as_contact() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let loaded = StreamInventory::mix(
        &f.layout,
        &[
            f.lean(1_000_000, 300.0).inventory,
            StreamInventory::new(&f.layout, [(PROPANE, molecule(10))], []).unwrap(),
        ],
    )
    .unwrap();
    let inputs = [f.gas(300.0), f.stream(loaded, 300.0, CaloricPhase::Liquid)];
    let error = kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err();
    assert!(matches!(
        error,
        AbsorberKernelError::Physical(GasPlantKernelError::Native(
            GasPlantError::LoadedLeanSolvent(PROPANE)
        ))
    ));
    assert_eq!(error.refusal_code(), Some(106));
    let mut phantom = f.lean(0, 300.0);
    phantom.enthalpy = TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference(), 1),
        SensibleEnthalpy::on_reference(reference(), 0),
        ResidualEnthalpy::on_reference(reference(), 0),
        reference(),
    )
    .unwrap();
    assert!(matches!(
        kernel.evaluate(&f.layout, &[f.gas(300.0), phantom], &[]),
        Err(AbsorberKernelError::Physical(GasPlantKernelError::Network(
            NetworkKernelError::EnergyOnEmptyInlet(1)
        )))
    ));
}

#[test]
fn all_lean_accounts_and_absorbed_free_traces_remain_in_the_actual_rich_product() {
    let f = Fixture::new();
    let gas = StreamInventory::mix(
        &f.layout,
        &[
            f.gas(300.0).inventory,
            StreamInventory::new(&f.layout, [], [(SALT, 1007)]).unwrap(),
        ],
    )
    .unwrap();
    let lean = StreamInventory::new(
        &f.layout,
        [(
            LEAN,
            MaterialAmount::Attributed {
                bulk_umol: [10_000_000, 22_000_000, 13, 17, 19, 23, 29],
                ash_ug: 1_000_003,
            },
        )],
        [(TraceAccount::OrganicChlorine(LEAN), 1009)],
    )
    .unwrap();
    let inputs = [
        f.stream(gas, 300.0, CaloricPhase::Vapor),
        f.stream(lean.clone(), 300.0, CaloricPhase::Liquid),
    ];
    let kernel = f.kernel(operation());
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    let rich = &run.output.outlets[1].inventory;
    assert_eq!(rich.rows().get(&LEAN), lean.rows().get(&LEAN));
    assert_eq!(
        rich.traces().get(&TraceAccount::OrganicChlorine(LEAN)),
        Some(&1009)
    );
    assert_eq!(rich.traces().get(&SALT), Some(&1007));
    assert!(run.output.outlets[0].inventory.traces().is_empty());
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn rate_outage_refuses_gas_even_without_contact_but_allows_empty_gas() {
    let f = Fixture::new();
    let mut op = operation();
    op.maximum_gas_mol_per_second = Some(0.0);
    op.contact.theoretical_stages = 0;
    let kernel = f.kernel(op);
    assert!(matches!(
        kernel.evaluate_interval(
            SimTimeNs(0),
            SimTimeNs(1_000_000_000),
            &f.layout,
            &f.inputs(),
            &[]
        ),
        Err(AbsorberKernelError::Physical(GasPlantKernelError::Native(
            GasPlantError::CapacityExceeded { .. }
        )))
    ));
    let inputs = [
        f.stream(
            StreamInventory::new(&f.layout, [], []).unwrap(),
            300.0,
            CaloricPhase::Vapor,
        ),
        f.lean(1_000_000, 300.0),
    ];
    let run = kernel
        .evaluate_interval_with_report(
            SimTimeNs(0),
            SimTimeNs(1_000_000_000),
            &f.layout,
            &inputs,
            &[],
        )
        .unwrap();
    assert_eq!(run.report.actual_gas_mol_per_second, Some(0.0));
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn absorber_identity_binds_rate_context_material_laws_and_thermal_settings() {
    let f = Fixture::new();
    let base = f.kernel(operation()).spec().card.unit_card().digest;
    for change in [
        (|op: &mut AbsorberOperation| op.maximum_gas_mol_per_second = Some(1.0))
            as fn(&mut AbsorberOperation),
        |op| op.state.temperature_k += 1.0,
        |op| op.state.pressure_pa += 1.0,
        |op| op.contact.theoretical_stages += 1,
        |op| op.contact.recovery_denominator += 1,
        |op| op.heat_duty_j[0] += 1,
        |op| op.heat_duty_j[1] -= 1,
    ] {
        let mut op = operation();
        change(&mut op);
        assert_ne!(f.kernel(op).spec().card.unit_card().digest, base);
    }
    let mut model = f.model();
    model.gas_bindings.get_mut(&PROPANE).unwrap().equilibrium_k = 0.6;
    assert_ne!(
        AbsorberKernel::new(&f.layout, source(), model, operation())
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest,
        base
    );
    let mut model = f.model();
    model.lean_bindings.insert(
        LEAN,
        MolarBasis::Attributed {
            molar_mass_fg_per_nmol: 143_000_000,
        },
    );
    assert_ne!(
        AbsorberKernel::new(&f.layout, source(), model, operation())
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest,
        base
    );
    let mut model = f.model();
    model.gas_traces.insert(SALT, Outlet::Overhead);
    assert_ne!(
        AbsorberKernel::new(&f.layout, source(), model, operation())
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest,
        base
    );
    assert_eq!(f.kernel(operation()).spec().card.unit_card().digest, base);
}
