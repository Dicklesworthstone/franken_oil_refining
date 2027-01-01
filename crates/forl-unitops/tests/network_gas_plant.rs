//! Independent material, first-law and gross-service answers for an L1 gas plant.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepReceipt, audit_unit_step};
use forl_unitops::fug::{FugError, KeyRecoverySpec, UnderwoodOptions};
use forl_unitops::gas_plant::column::{ColumnBinding, ColumnOperation};
use forl_unitops::gas_plant::{GasPlantError, MolarBasis, Outlet};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricError, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::gas_plant::{
    FractionatorKernel, FractionatorModel, FractionatorOperation, GasPlantKernelError,
    GasPlantState,
};
use forl_unitops::network::*;
use std::collections::BTreeMap;

const PROPANE: ComponentIx = ComponentIx(0);
const BUTANE: ComponentIx = ComponentIx(1);
const HEAVY: ComponentIx = ComponentIx(2);
const PENTANE: ComponentIx = ComponentIx(3);
const SALT: TraceAccount = TraceAccount::SodiumChloride;

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of(
        "gas-plant-network-test",
        b"synthetic-reference",
    ))
}

fn source() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:gasplant:l1:synthetic@0.1.0").unwrap(),
            digest: Digest32::of("gas-plant-network-test", b"synthetic-source"),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-gas-plant").unwrap(),
        digest: Digest32::of("gas-plant-network-test", b"layout"),
    };
    let molecule = |name, carbon, hydrogen| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: vec![(1, hydrogen), (6, carbon)].into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    ComponentLayout::new(
        revision.clone(),
        vec![
            (PROPANE, molecule("C3H8", 3, 8)),
            (BUTANE, molecule("C4H10", 4, 10)),
            (
                HEAVY,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("heavy-gas-plant-oil").unwrap(),
                    characterization: revision,
                },
            ),
            (PENTANE, molecule("C5H12", 5, 12)),
        ],
    )
    .unwrap()
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("gas-plant-network-test", b"integer-weights"),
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
    .unwrap()
}

fn coefficients(latent: f64) -> CaloricCoefficients {
    CaloricCoefficients {
        reference_temperature_k: 300.0,
        liquid_reference_j_per_kg: 0.0,
        vaporization_at_reference_j_per_kg: latent,
        liquid_cp_j_per_kg_k: 2000.0,
        vapor_cp_j_per_kg_k: 2000.0,
    }
}

fn package(layout: &ComponentLayout, c: CaloricCoefficients, salt: bool) -> CaloricPackage {
    let card = || {
        CaloricCard::new(
            reference(),
            c,
            CaloricDomain {
                minimum_temperature_k: 250.0,
                maximum_temperature_k: 800.0,
                minimum_pressure_pa: 100_000.0,
                maximum_pressure_pa: 2_000_000.0,
            },
        )
        .unwrap()
    };
    CaloricPackage::new(
        layout,
        reference(),
        layout.slots().iter().map(|(ix, _)| (*ix, card())).collect(),
        if salt {
            BTreeMap::from([(SALT, card())])
        } else {
            BTreeMap::new()
        },
    )
    .unwrap()
}

fn state(temperature_k: f64) -> GasPlantState {
    GasPlantState {
        temperature_k,
        pressure_pa: 1_000_000.0,
    }
}

fn operation() -> FractionatorOperation {
    FractionatorOperation {
        column: ColumnOperation {
            keys: KeyRecoverySpec {
                light_key: PROPANE,
                heavy_key: BUTANE,
                light_to_distillate: 0.95,
                heavy_to_distillate: 0.05,
            },
            reflux_ratio: 1.65,
            installed_theoretical_stages: 64.0,
            underwood: UnderwoodOptions {
                feed_liquid_fraction: 1.0,
                root_tolerance: 1e-12,
                iteration_budget: 64,
            },
            recovery_denominator: 1_000_000_000,
        },
        top: state(300.0),
        bottom: state(300.0),
        maximum_reboiler_j: u64::MAX,
        maximum_condenser_j: u64::MAX,
    }
}

fn bindings() -> BTreeMap<ComponentIx, ColumnBinding> {
    BTreeMap::from([
        (
            PROPANE,
            ColumnBinding::Volatile {
                molar_basis: MolarBasis::Defined,
                relative_volatility: 2.5,
            },
        ),
        (
            BUTANE,
            ColumnBinding::Volatile {
                molar_basis: MolarBasis::Defined,
                relative_volatility: 1.0,
            },
        ),
        (HEAVY, ColumnBinding::Bypass(Outlet::Bottoms)),
        (
            PENTANE,
            ColumnBinding::Volatile {
                molar_basis: MolarBasis::Defined,
                relative_volatility: 0.5,
            },
        ),
    ])
}

fn molecule(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

fn energy(joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference(), 0),
        SensibleEnthalpy::on_reference(reference(), joules),
        ResidualEnthalpy::on_reference(reference(), 0),
        reference(),
    )
    .unwrap()
}

fn nmol(stock: &StreamInventory, component: ComponentIx) -> i128 {
    match stock.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("expected defined molecules"),
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new() -> Self {
        let layout = layout();
        let caloric = package(&layout, coefficients(500_000.0), true);
        Self {
            layout,
            weights: weights(),
            caloric,
        }
    }

    fn model(&self) -> FractionatorModel<'_> {
        FractionatorModel {
            weights: &self.weights,
            caloric: &self.caloric,
            bindings: bindings(),
            free_traces: BTreeMap::from([(SALT, Outlet::Bottoms)]),
        }
    }

    fn kernel(&self, operation: FractionatorOperation) -> FractionatorKernel<'_> {
        FractionatorKernel::new(&self.layout, source(), 1, self.model(), operation).unwrap()
    }

    fn feed(&self, umol: i64, temperature_k: f64) -> ProcessStream {
        let inventory = StreamInventory::new(
            &self.layout,
            [(PROPANE, molecule(umol, 0)), (BUTANE, molecule(umol, 0))],
            [],
        )
        .unwrap();
        self.stream(inventory, temperature_k)
    }

    fn stream(&self, inventory: StreamInventory, temperature_k: f64) -> ProcessStream {
        let enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                temperature_k,
                1_000_000.0,
                CaloricPhase::Liquid,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    fn audit<K: UnitKernel>(
        &self,
        kernel: &K,
        inputs: &[ProcessStream],
        output: &KernelOutput,
    ) -> UnitStepReceipt {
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
                unit: UnitId::parse("gas-test/GP-1").unwrap(),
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
        .unwrap()
    }
}

#[test]
fn binary_o17_products_use_real_reboiler_and_condenser_at_zero_net_heat() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let feed = f.feed(1_000_000, 300.0);
    let run = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    let d = &run.output.outlets[0];
    let b = &run.output.outlets[1];
    assert_eq!(nmol(&d.inventory, PROPANE), 950_000_000);
    assert_eq!(nmol(&d.inventory, BUTANE), 50_000_000);
    assert_eq!(nmol(&b.inventory, PROPANE), 50_000_000);
    assert_eq!(nmol(&b.inventory, BUTANE), 950_000_000);
    // D contains 0.95*44 + 0.05*58 = 44.7 g. Its latent heat is 22,350 J.
    // Total condenser load is (1 + 1.65)*22,350 = 59,227.5 J -> 59,228 J.
    assert_eq!(run.report.distillate_vapor.unrounded_j, 22_350.0);
    assert_eq!(run.report.condenser_unrounded_j, 59_227.5);
    assert_eq!(run.report.condenser_rounding_residual_j, 0.5);
    assert_eq!(run.utilities.heating_j, 59_228);
    assert_eq!(run.utilities.cooling_j, 59_228);
    assert_eq!(run.output.heat_into_unit_j, 0);
    run.utilities.check(&run.output).unwrap();
    let design = run.report.design.as_ref().unwrap();
    assert!((design.minimum_stages - 6.42687).abs() < 1e-5);
    assert!((design.minimum_reflux - 1.1).abs() < 1e-10);
    assert!((design.required_stages - 12.603).abs() < 0.001);
    assert_eq!(kernel.spec().rung, Rung::L1);
    assert!(!run.output.apportionment_receipts.is_empty());
    assert_eq!(
        f.audit(&kernel, &[feed], &run.output).energy().residual_j,
        0
    );
}

#[test]
fn reflux_consumes_gross_services_without_changing_the_requested_separation() {
    let f = Fixture::new();
    let feed = f.feed(1_000_000, 300.0);
    let low = f
        .kernel(operation())
        .evaluate_with_utilities(&f.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    let mut op = operation();
    op.column.reflux_ratio = 3.0;
    let high = f
        .kernel(op)
        .evaluate_with_utilities(&f.layout, &[feed], &[])
        .unwrap();
    // Only the two services come nearer to their most.
    let parted = KernelOutput {
        limits: low.output.limits.clone(),
        ..high.output.clone()
    };
    assert_eq!(low.output, parted);
    assert_ne!(low.output.limits, high.output.limits);
    assert_eq!(high.utilities.heating_j, 89_400);
    assert_eq!(high.utilities.cooling_j, 89_400);
    assert!(high.utilities.cooling_j > low.utilities.cooling_j);
    high.utilities.check(&high.output).unwrap();
}

#[test]
fn different_product_states_and_actual_inlet_heat_determine_net_duty() {
    let f = Fixture::new();
    let mut op = operation();
    op.top = state(320.0);
    op.bottom = state(360.0);
    let kernel = f.kernel(op);
    let feed = f.feed(1_000_000, 310.0);
    let run = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    // Cp=2000 J/kg/K. D=0.0447 kg, B=0.0573 kg, feed=0.102 kg.
    assert_eq!(
        run.output.outlets[0].flow_enthalpy_on(reference()).unwrap(),
        1788
    );
    assert_eq!(
        run.output.outlets[1].flow_enthalpy_on(reference()).unwrap(),
        6876
    );
    assert_eq!(run.report.inlet_enthalpy_j, 2040);
    assert_eq!(run.report.outlet_enthalpy_j, 8664);
    assert_eq!(run.output.heat_into_unit_j, 6624);
    assert_eq!(run.utilities.cooling_j, 59_228);
    assert_eq!(run.utilities.heating_j, 65_852);
    run.utilities.check(&run.output).unwrap();
    assert_eq!(
        f.audit(&kernel, &[feed], &run.output).energy().residual_j,
        0
    );
}

#[test]
fn gross_limits_are_inclusive_and_cannot_be_cancelled_by_the_opposite_service() {
    let f = Fixture::new();
    let feed = f.feed(1_000_000, 300.0);
    let mut exact = operation();
    exact.maximum_reboiler_j = 59_228;
    exact.maximum_condenser_j = 59_228;
    let both = f
        .kernel(exact)
        .evaluate_with_utilities(&f.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    let told = both.output.limits.iter().map(|one| (one.name, one.room()));
    assert!(told.eq([("condenser-duty", 0.0), ("reboiler-duty", 0.0)]));
    let mut heating_short = exact;
    heating_short.maximum_reboiler_j -= 1;
    let err = f
        .kernel(heating_short)
        .evaluate(&f.layout, std::slice::from_ref(&feed), &[])
        .unwrap_err();
    assert!(matches!(
        err,
        GasPlantKernelError::ReboilerCapacity {
            required_j: 59_228,
            maximum_j: 59_227
        }
    ));
    assert_eq!(err.refusal_code(), Some(110));
    let mut cooling_short = exact;
    cooling_short.maximum_condenser_j -= 1;
    let err = f
        .kernel(cooling_short)
        .evaluate(&f.layout, &[feed], &[])
        .unwrap_err();
    assert!(matches!(
        err,
        GasPlantKernelError::CondenserCapacity {
            required_j: 59_228,
            maximum_j: 59_227
        }
    ));
    assert_eq!(err.refusal_code(), Some(110));
}

#[test]
fn integrated_actual_molecules_and_rounding_drive_service_totals() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let doubled = kernel
        .evaluate_with_report(&f.layout, &[f.feed(2_000_000, 300.0)], &[])
        .unwrap();
    // One rounding on the actual double-sized cut: 2*59,227.5 = 118,455 J.
    assert_eq!(doubled.utilities.heating_j, 118_455);
    assert_eq!(doubled.utilities.cooling_j, 118_455);
    assert_eq!(doubled.report.condenser_rounding_residual_j, 0.0);
    let stock = StreamInventory::new(
        &f.layout,
        [
            (PROPANE, molecule(1_000_000, 499)),
            (BUTANE, molecule(1_000_000, -499)),
        ],
        [],
    )
    .unwrap();
    let feed = f.stream(stock.clone(), 300.0);
    let run = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    assert_eq!(
        StreamInventory::mix(
            &f.layout,
            &run.output
                .outlets
                .iter()
                .map(|s| s.inventory.clone())
                .collect::<Vec<_>>()
        )
        .unwrap(),
        stock
    );
    assert!(run.report.condenser_rounding_residual_j.abs() <= 0.5);
    run.utilities.check(&run.output).unwrap();
    f.audit(&kernel, &[feed], &run.output);
}

#[test]
fn attributed_elements_ash_bound_chlorine_and_free_salts_retain_their_accounts() {
    let f = Fixture::new();
    let binary = f.feed(1_000_000, 300.0).inventory;
    let heavy = StreamInventory::new(
        &f.layout,
        [(
            HEAVY,
            MaterialAmount::Attributed {
                bulk_umol: [1_000_003, 2_000_007, 13, 17, 19, 23, 29],
                ash_ug: 1_000_001,
            },
        )],
        [(TraceAccount::OrganicChlorine(HEAVY), 1003), (SALT, 1007)],
    )
    .unwrap();
    let stock = StreamInventory::mix(&f.layout, &[binary, heavy.clone()]).unwrap();
    let feed = f.stream(stock.clone(), 300.0);
    let kernel = f.kernel(operation());
    let run = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    let bottoms = &run.output.outlets[1].inventory;
    assert_eq!(bottoms.rows().get(&HEAVY), heavy.rows().get(&HEAVY));
    assert_eq!(bottoms.traces(), heavy.traces());
    assert!(run.output.outlets[0].inventory.traces().is_empty());
    assert_eq!(
        StreamInventory::mix(
            &f.layout,
            &run.output
                .outlets
                .iter()
                .map(|s| s.inventory.clone())
                .collect::<Vec<_>>()
        )
        .unwrap(),
        stock
    );
    assert_eq!(run.utilities.cooling_j, 59_228);
    assert_eq!(
        f.audit(&kernel, &[feed], &run.output).energy().residual_j,
        0
    );
}

#[test]
fn every_evaluation_path_and_error_mapping_preserves_gross_demand() {
    let f = Fixture::new();
    let feed = f.feed(1_000_000, 300.0);
    let inputs = [feed];
    let kernel = f.kernel(operation());
    let expected = kernel
        .evaluate_with_utilities(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(
        kernel
            .evaluate_interval_with_utilities(
                SimTimeNs(0),
                SimTimeNs(1_000_000_000),
                &f.layout,
                &inputs,
                &[]
            )
            .unwrap(),
        expected
    );
    let mapped = MapError::new(kernel, |error: GasPlantKernelError| error.to_string());
    assert_eq!(
        mapped
            .evaluate_with_utilities(&f.layout, &inputs, &[])
            .unwrap(),
        expected
    );
    assert_eq!(
        mapped
            .evaluate_interval_with_utilities(
                SimTimeNs(0),
                SimTimeNs(1_000_000_000),
                &f.layout,
                &inputs,
                &[]
            )
            .unwrap(),
        expected
    );
    assert_eq!(
        mapped.evaluate(&f.layout, &inputs, &[]).unwrap(),
        expected.output
    );
    assert_eq!(
        mapped
            .evaluate_with_utilities(&f.layout, &inputs, &[])
            .unwrap(),
        expected
    );
}

#[test]
fn gross_duties_can_exceed_i64_while_net_remains_representable() {
    let f = Fixture::new();
    let feed = f.feed(1_000_000_000_000_000, 300.0);
    let mut op = operation();
    op.column.reflux_ratio = 500_000.0;
    let kernel = f.kernel(op);
    let run = kernel
        .evaluate_with_utilities(&f.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    assert!(run.utilities.heating_j > i64::MAX as u64);
    assert_eq!(run.utilities.heating_j, run.utilities.cooling_j);
    assert_eq!(run.output.heat_into_unit_j, 0);
    run.utilities.check(&run.output).unwrap();
    f.audit(&kernel, std::slice::from_ref(&feed), &run.output);
    op.column.reflux_ratio = 1_000_000.0;
    assert!(matches!(
        f.kernel(op).evaluate(&f.layout, &[feed], &[]),
        Err(GasPlantKernelError::Overflow)
    ));
}

#[test]
fn unattainable_stages_reflux_and_unmodelled_cooling_refuse_without_outputs() {
    let f = Fixture::new();
    let feed = f.feed(1_000_000, 300.0);
    let mut op = operation();
    op.column.installed_theoretical_stages = 6.0;
    let err = f
        .kernel(op)
        .evaluate(&f.layout, std::slice::from_ref(&feed), &[])
        .unwrap_err();
    assert!(matches!(
        err,
        GasPlantKernelError::Native(GasPlantError::InsufficientStages { .. })
    ));
    assert_eq!(err.refusal_code(), Some(110));
    op = operation();
    op.column.reflux_ratio = 1.0;
    assert!(matches!(
        f.kernel(op)
            .evaluate(&f.layout, std::slice::from_ref(&feed), &[]),
        Err(GasPlantKernelError::Native(GasPlantError::Fug(
            FugError::InfeasibleReflux
        )))
    ));
    let overheated = ProcessStream {
        inventory: feed.inventory,
        enthalpy: energy(100_000),
    };
    let err = f
        .kernel(operation())
        .evaluate(&f.layout, &[overheated], &[])
        .unwrap_err();
    assert!(matches!(
        err,
        GasPlantKernelError::ReboilerWouldCool {
            required_j: -40_772
        }
    ));
    assert_eq!(err.refusal_code(), Some(110));
}

#[test]
fn zero_flow_is_zero_service_but_phantom_heat_and_inactive_columns_refuse() {
    let f = Fixture::new();
    let empty = StreamInventory::new(&f.layout, [], []).unwrap();
    let kernel = f.kernel(operation());
    let run = kernel
        .evaluate_with_report(
            &f.layout,
            &[ProcessStream {
                inventory: empty.clone(),
                enthalpy: energy(0),
            }],
            &[],
        )
        .unwrap();
    assert_eq!(run.utilities, UnitUtilityDemand::default());
    assert!(run.report.design.is_none());
    assert!(
        run.output
            .outlets
            .iter()
            .all(|s| s.inventory.rows().is_empty() && s.inventory.traces().is_empty())
    );
    assert_eq!(run.output.heat_into_unit_j, 0);
    assert!(matches!(
        kernel.evaluate(
            &f.layout,
            &[ProcessStream {
                inventory: empty,
                enthalpy: energy(1)
            }],
            &[]
        ),
        Err(GasPlantKernelError::Network(
            NetworkKernelError::EnergyOnEmptyInlet(0)
        ))
    ));
    let traces_only = StreamInventory::new(&f.layout, [], [(SALT, 1000)]).unwrap();
    assert!(matches!(
        kernel.evaluate(&f.layout, &[f.stream(traces_only, 300.0)], &[]),
        Err(GasPlantKernelError::NoActiveColumn)
    ));
    let mut model = f.model();
    model
        .bindings
        .insert(HEAVY, ColumnBinding::Bypass(Outlet::Overhead));
    assert!(matches!(
        FractionatorKernel::new(&f.layout, source(), 1, model, operation()),
        Err(GasPlantKernelError::OverheadBypass(HEAVY))
    ));
    let mut model = f.model();
    model.free_traces.insert(SALT, Outlet::Overhead);
    assert!(matches!(
        FractionatorKernel::new(&f.layout, source(), 1, model, operation()),
        Err(GasPlantKernelError::OverheadTrace(SALT))
    ));
}

#[test]
fn missing_properties_and_noncondensable_latent_laws_fail_closed() {
    let f = Fixture::new();
    let no_latent = package(&f.layout, coefficients(0.0), true);
    let mut model = f.model();
    model.caloric = &no_latent;
    let kernel = FractionatorKernel::new(&f.layout, source(), 1, model, operation()).unwrap();
    assert!(matches!(
        kernel.evaluate(&f.layout, &[f.feed(1_000_000, 300.0)], &[]),
        Err(GasPlantKernelError::NonCondensingDistillate)
    ));
    let no_salt = package(&f.layout, coefficients(500_000.0), false);
    let mut model = f.model();
    model.caloric = &no_salt;
    let kernel = FractionatorKernel::new(&f.layout, source(), 1, model, operation()).unwrap();
    let stock = StreamInventory::mix(
        &f.layout,
        &[
            f.feed(1_000_000, 300.0).inventory,
            StreamInventory::new(&f.layout, [], [(SALT, 1000)]).unwrap(),
        ],
    )
    .unwrap();
    assert!(matches!(
        kernel.evaluate(&f.layout, &[f.stream(stock, 300.0)], &[]),
        Err(GasPlantKernelError::Caloric(CaloricError::MissingTrace(
            SALT
        )))
    ));
}

#[test]
fn card_identity_pins_physics_routes_numerics_and_gross_limits() {
    let f = Fixture::new();
    let base = f.kernel(operation()).spec().card.unit_card().digest;
    let mut alternatives = Vec::new();
    for mutate in [
        (|op: &mut FractionatorOperation| op.column.reflux_ratio += 0.1)
            as fn(&mut FractionatorOperation),
        |op| op.column.installed_theoretical_stages += 1.0,
        |op| op.column.keys.light_to_distillate -= 0.01,
        |op| op.column.keys.heavy_to_distillate += 0.01,
        |op| op.column.underwood.feed_liquid_fraction = 0.5,
        |op| op.column.underwood.root_tolerance *= 2.0,
        |op| op.column.underwood.iteration_budget -= 1,
        |op| op.column.recovery_denominator -= 1,
        |op| op.top.temperature_k += 1.0,
        |op| op.bottom.temperature_k += 1.0,
        |op| op.top.pressure_pa += 1.0,
        |op| op.bottom.pressure_pa += 1.0,
        |op| op.maximum_reboiler_j -= 1,
        |op| op.maximum_condenser_j -= 1,
    ] {
        let mut op = operation();
        mutate(&mut op);
        alternatives.push(f.kernel(op).spec().card.unit_card().digest);
    }
    let mut model = f.model();
    model.bindings.insert(
        PENTANE,
        ColumnBinding::Volatile {
            molar_basis: MolarBasis::Defined,
            relative_volatility: 0.4,
        },
    );
    alternatives.push(
        FractionatorKernel::new(&f.layout, source(), 1, model, operation())
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest,
    );
    let mut model = f.model();
    model.bindings.insert(
        HEAVY,
        ColumnBinding::Volatile {
            molar_basis: MolarBasis::Attributed {
                molar_mass_fg_per_nmol: 140_000_000,
            },
            relative_volatility: 0.1,
        },
    );
    alternatives.push(
        FractionatorKernel::new(&f.layout, source(), 1, model, operation())
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest,
    );
    let mut model = f.model();
    model
        .free_traces
        .insert(TraceAccount::CalciumChloride, Outlet::Bottoms);
    alternatives.push(
        FractionatorKernel::new(&f.layout, source(), 1, model, operation())
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest,
    );
    let revised = package(&f.layout, coefficients(500_001.0), true);
    let mut model = f.model();
    model.caloric = &revised;
    alternatives.push(
        FractionatorKernel::new(&f.layout, source(), 1, model, operation())
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest,
    );
    alternatives.push(
        FractionatorKernel::new(&f.layout, source(), 2, f.model(), operation())
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest,
    );
    assert!(alternatives.iter().all(|digest| *digest != base));
    assert_eq!(f.kernel(operation()).spec().card.unit_card().digest, base);
}
