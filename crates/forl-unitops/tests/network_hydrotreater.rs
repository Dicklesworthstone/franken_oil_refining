//! Synthetic reacting-network fixtures. These coefficients exercise accounting
//! and coupling; they are not calibrated refinery kinetics or reaction heats.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::hydrotreater::{
    HdsCoefficients, HdsDomain, HdsKinetics, HdsStoichiometry, HydrogenPolicy,
    HydrogenSupplyStatus, HydrotreaterCard, HydrotreaterComponent, HydrotreaterError,
    RefractorySulfur,
};
use forl_unitops::network::hydrotreater::{
    HydrotreaterKernel, HydrotreaterKernelError, HydrotreaterOperation,
};
use forl_unitops::network::*;
use std::collections::BTreeMap;

const H2: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);
const N2: ComponentIx = ComponentIx(2);
const OIL: ComponentIx = ComponentIx(3);
const WATER: ComponentIx = ComponentIx(4);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("network-hds-reference", b"synthetic"))
}

fn source() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:test:l1:network-hds@0.1.0").unwrap(),
        digest: Digest32::of("network-hds-source", b"synthetic"),
    }
}

fn energy_card() -> EnergyCard {
    EnergyCard::new(source(), reference(), 0).unwrap()
}

fn species(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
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

fn atomic_weights(hydrogen: i64) -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("network-hds-weights", b"integer-fixture"),
        &[
            (1, hydrogen),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (16, 32_000_000),
            (17, 35_000_000),
        ],
    )
    .unwrap()
}

fn caloric(layout: &ComponentLayout, oil_datum: f64) -> CaloricPackage {
    let card = |datum| {
        CaloricCard::new(
            reference(),
            CaloricCoefficients {
                reference_temperature_k: 600.0,
                liquid_reference_j_per_kg: datum,
                vaporization_at_reference_j_per_kg: 100_000.0,
                liquid_cp_j_per_kg_k: 2_000.0,
                vapor_cp_j_per_kg_k: 2_000.0,
            },
            CaloricDomain {
                minimum_temperature_k: 450.0,
                maximum_temperature_k: 750.0,
                minimum_pressure_pa: 1_000_000.0,
                maximum_pressure_pa: 15_000_000.0,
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
            .map(|(ix, _)| (*ix, card(if *ix == OIL { oil_datum } else { -1_000_000.0 })))
            .collect(),
        BTreeMap::from([(TraceAccount::SodiumChloride, card(-1_000_000.0))]),
    )
    .unwrap()
}

fn coefficients() -> HdsCoefficients {
    HdsCoefficients {
        order: 1.0,
        rate_at_reference: std::f64::consts::LN_2,
        activation_temperature_k: 12_027.0,
        reference_temperature_k: 600.0,
        reference_hydrogen_pressure_pa: 5_000_000.0,
        hydrogen_pressure_order: 1.0,
        lhsv_exponent: 1.0,
        refractory_inhibition: 0.0,
    }
}

fn domain() -> HdsDomain {
    HdsDomain {
        temperature_k: [550.0, 700.0],
        hydrogen_partial_pressure_pa: [1_000_000.0, 15_000_000.0],
        lhsv_per_hour: [0.1, 10.0],
        inlet_sulfur_ppmw: [0.0, 1_000_000.0],
    }
}

fn reactor(layout: &ComponentLayout, coefficients: HdsCoefficients) -> HydrotreaterCard {
    HydrotreaterCard::new(
        source(),
        layout,
        [
            (OIL, HydrotreaterComponent::Oil),
            (N2, HydrotreaterComponent::Unreacted),
            (WATER, HydrotreaterComponent::Unreacted),
        ],
        HdsStoichiometry {
            hydrogen: H2,
            hydrogen_sulfide: H2S,
            hydrogen_per_sulfur: 2,
        },
        HdsKinetics::new(coefficients, domain()).unwrap(),
        [0.2, 4.0],
        1_000_000_000,
    )
    .unwrap()
}

fn operation() -> HydrotreaterOperation {
    HydrotreaterOperation {
        temperature_k: 600.0,
        pressure_pa: 5_000_000.0,
        lhsv_per_hour: 1.0,
        activity: 1.0,
        heat_duty_j: [-1_000_000, 1_000_000],
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
    oil: ProcessStream,
    gas: ProcessStream,
}

impl Fixture {
    fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("network-hds-layout", b"fixture"),
        };
        let molecule = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("fixture").unwrap(),
        };
        let layout = ComponentLayout::new(
            revision.clone(),
            vec![
                (H2, molecule("H2", &[(1, 2)])),
                (H2S, molecule("H2S", &[(1, 2), (16, 1)])),
                (N2, molecule("N2", &[(7, 2)])),
                (
                    OIL,
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("gas-oil").unwrap(),
                        characterization: revision,
                    },
                ),
                (WATER, molecule("H2O", &[(1, 2), (8, 1)])),
            ],
        )
        .unwrap();
        let weights = atomic_weights(1_000_000);
        let caloric = caloric(&layout, -1_000_000.0);
        let oil_inventory = StreamInventory::new(
            &layout,
            [(
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: [10_000_000, 20_000_000, 100_000, 0, 0, 0, 0],
                    ash_ug: 0,
                },
            )],
            [
                (TraceAccount::OrganicChlorine(OIL), 17),
                (TraceAccount::SodiumChloride, 29),
            ],
        )
        .unwrap();
        let gas_inventory =
            StreamInventory::new(&layout, [(H2, species(1_000_000, 0))], []).unwrap();
        let enthalpy = |inventory: &StreamInventory, phase| {
            caloric
                .evaluate(&layout, inventory, &weights, 600.0, 5_000_000.0, phase)
                .unwrap()
                .enthalpy
        };
        let oil = ProcessStream {
            enthalpy: enthalpy(&oil_inventory, CaloricPhase::Liquid),
            inventory: oil_inventory,
        };
        let gas = ProcessStream {
            enthalpy: enthalpy(&gas_inventory, CaloricPhase::Vapor),
            inventory: gas_inventory,
        };
        Self {
            layout,
            weights,
            caloric,
            oil,
            gas,
        }
    }

    fn refractory(&self) -> RefractorySulfur {
        RefractorySulfur::new(&self.layout, &self.oil.inventory, [(OIL, 60_000)]).unwrap()
    }

    fn kernel(&self, operation: HydrotreaterOperation) -> HydrotreaterKernel<'_> {
        HydrotreaterKernel::new(
            &self.layout,
            energy_card(),
            reactor(&self.layout, coefficients()),
            self.refractory(),
            &self.weights,
            &self.caloric,
            [H2, H2S, N2],
            operation,
        )
        .unwrap()
    }

    fn kernel_with_policy(
        &self,
        operation: HydrotreaterOperation,
        policy: HydrogenPolicy,
    ) -> HydrotreaterKernel<'_> {
        HydrotreaterKernel::new_with_hydrogen_policy(
            &self.layout,
            energy_card(),
            reactor(&self.layout, coefficients()),
            self.refractory(),
            &self.weights,
            &self.caloric,
            [H2, H2S, N2],
            operation,
            policy,
        )
        .unwrap()
    }

    fn inputs(&self) -> [ProcessStream; 2] {
        [self.oil.clone(), self.gas.clone()]
    }

    fn gas(
        &self,
        rows: impl IntoIterator<Item = (ComponentIx, MaterialAmount)>,
        traces: impl IntoIterator<Item = (TraceAccount, i64)>,
    ) -> ProcessStream {
        ProcessStream {
            inventory: StreamInventory::new(&self.layout, rows, traces).unwrap(),
            enthalpy: total(reference(), 0),
        }
    }
}

fn audit(
    f: &Fixture,
    kernel: &HydrotreaterKernel<'_>,
    inputs: &[ProcessStream],
    output: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
    let input_material: Vec<_> = inputs.iter().map(|s| s.inventory.clone()).collect();
    let output_material: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
    let inlet_energy: Vec<&dyn FlowEnthalpyPort> =
        inputs.iter().map(|s| s as &dyn FlowEnthalpyPort).collect();
    let outlet_energy: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("HDS-TEST/REACTOR-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &f.layout,
        weights: &f.weights,
        materials: StepMaterials {
            inflows: &input_material,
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
fn exact_hds_extents_and_caloric_duty_pass_independent_unit_audit() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs();
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.hydrogen_partial_pressure_pa, 5_000_000.0);
    assert_eq!(run.products.hydrogen_consumed_umol, 100_000);
    assert_eq!(run.products.hydrogen_sulfide_produced_umol, 50_000);
    assert_eq!(run.products.refractory.amounts_umol()[&OIL], 30_000);
    assert_eq!(
        run.output.reaction_extents,
        vec![(OIL.0, ReactionExtent(50_000))]
    );
    assert_eq!(
        run.output.outlets[0].inventory.traces(),
        f.oil.inventory.traces()
    );
    // The synthetic datum is equal per kg in all species. Moving 0.0015 kg
    // from liquid to vapor adds exactly 150 J of the declared latent offset.
    assert_eq!(run.output.heat_into_unit_j, 150);
    let MolecularModel::AttributedReactions { card, extents } = kernel.molecular_model(&run.output)
    else {
        panic!("reacting kernel must provide the admitted molecular model");
    };
    assert_eq!(card.card(), kernel.spec().card.unit_card());
    assert_eq!(extents, &run.output.reaction_extents);
    assert_ne!(card.card(), &source());
    assert_eq!(
        audit(&f, &kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap(),
        run.output
    );
}

#[test]
fn gas_dilution_uses_actual_signed_nanomoles_and_changes_conversion() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let pure = kernel
        .evaluate_with_report(&f.layout, &f.inputs(), &[])
        .unwrap();
    let mut inputs = f.inputs();
    inputs[1] = f.gas(
        [
            (H2, species(1_000_000, -399)),
            (N2, species(1_000_000, 399)),
        ],
        [],
    );
    let diluted = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(
        diluted.hydrogen_partial_pressure_pa,
        5_000_000.0 * (999_999_601.0 / 2_000_000_000.0)
    );
    assert!(diluted.products.hydrogen_consumed_umol < pure.products.hydrogen_consumed_umol);
    assert_eq!(
        diluted.products.effluent.rows()[&N2],
        inputs[1].inventory.rows()[&N2]
    );
    audit(&f, &kernel, &inputs, &diluted.output).unwrap();
}

#[test]
fn gas_port_rejects_oil_undeclared_species_and_trace_accounts() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    for gas in [
        f.gas(
            [
                (H2, species(1_000_000, 0)),
                (OIL, f.oil.inventory.rows()[&OIL]),
            ],
            [],
        ),
        f.gas([(H2, species(1_000_000, 0)), (WATER, species(1, 0))], []),
    ] {
        let error = kernel
            .evaluate(&f.layout, &[f.oil.clone(), gas], &[])
            .unwrap_err();
        assert!(matches!(
            error,
            HydrotreaterKernelError::UnexpectedGasComponent(_)
        ));
    }
    let gas = f.gas(
        [(H2, species(1_000_000, 0))],
        [(TraceAccount::HydrogenChloride, 1)],
    );
    assert_eq!(
        kernel
            .evaluate(&f.layout, &[f.oil.clone(), gas], &[])
            .unwrap_err(),
        HydrotreaterKernelError::GasContainsTrace
    );
}

#[test]
fn changing_oil_cannot_silently_reset_refractory_sulfur() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let mut inputs = f.inputs();
    inputs[0].inventory = StreamInventory::new(
        &f.layout,
        f.oil
            .inventory
            .rows()
            .iter()
            .map(|(&ix, &amount)| (ix, amount)),
        [],
    )
    .unwrap();
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        HydrotreaterKernelError::Hydrotreater(HydrotreaterError::StaleRefractorySulfur)
    );
}

#[test]
fn characterized_oil_cannot_hide_gas_excluded_from_partial_pressure() {
    let f = Fixture::new();
    let mut oil = f.oil.clone();
    oil.inventory =
        StreamInventory::mix(&f.layout, &[oil.inventory, f.gas.inventory.clone()]).unwrap();
    let refractory = RefractorySulfur::new(&f.layout, &oil.inventory, [(OIL, 60_000)]).unwrap();
    let kernel = HydrotreaterKernel::new(
        &f.layout,
        energy_card(),
        reactor(&f.layout, coefficients()),
        refractory,
        &f.weights,
        &f.caloric,
        [H2, H2S, N2],
        operation(),
    )
    .unwrap();
    assert_eq!(
        kernel
            .evaluate(&f.layout, &[oil, f.gas.clone()], &[])
            .unwrap_err(),
        HydrotreaterKernelError::OilContainsGas(H2)
    );
}

#[test]
fn insufficient_hydrogen_keeps_native_reaction_refusal_and_inputs() {
    let f = Fixture::new();
    let kernel = f.kernel_with_policy(operation(), HydrogenPolicy::RequireKineticConversion);
    let inputs = [f.oil.clone(), f.gas([(H2, species(100_000, -1))], [])];
    let snapshot = inputs.clone();
    let error = kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(105));
    assert_eq!(error.subcase(), Some("extent_drives_species_negative"));
    assert_eq!(error.raised_by(), "forl-balance");
    assert_eq!(inputs, snapshot);
}

#[test]
fn default_network_policy_turns_hydrogen_shortage_into_audited_sulfur_slip() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let plentiful = kernel
        .evaluate_with_report(&f.layout, &f.inputs(), &[])
        .unwrap();
    let inputs = [f.oil.clone(), f.gas([(H2, species(50_000, -1))], [])];
    let snapshot = inputs.clone();
    let limited = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(inputs, snapshot);
    assert_eq!(limited.hydrogen_partial_pressure_pa, 5_000_000.0);
    assert_eq!(
        limited.products.hydrogen_supply.policy,
        HydrogenPolicy::LimitToAvailable
    );
    assert_eq!(
        limited.products.hydrogen_supply.status,
        HydrogenSupplyStatus::Limited
    );
    assert_eq!(limited.products.hydrogen_supply.available_nmol, 49_999_999);
    assert_eq!(
        limited.products.hydrogen_supply.kinetic_demand_umol,
        Some(100_000)
    );
    assert_eq!(limited.products.hydrogen_consumed_umol, 49_998);
    assert_eq!(limited.products.hydrogen_sulfide_produced_umol, 24_999);
    assert_eq!(
        limited.output.reaction_extents,
        vec![(OIL.0, ReactionExtent(24_999))]
    );
    assert_eq!(limited.products.refractory.amounts_umol()[&OIL], 45_001);
    assert!(limited.products.product_sulfur_ppmw > plentiful.products.product_sulfur_ppmw);
    assert!(limited.products.sulfur_supply_shortfall_ppmw > 0.0);
    audit(&f, &kernel, &inputs, &limited.output).unwrap();
    let mut forged = limited.output.clone();
    forged.reaction_extents[0].1 = ReactionExtent(50_000);
    assert!(audit(&f, &kernel, &inputs, &forged).is_err());
}

#[test]
fn signed_isothermal_duty_must_fit_explicit_inclusive_bounds() {
    let f = Fixture::new();
    let mut op = operation();
    op.heat_duty_j = [0, 0];
    let error = f
        .kernel(op)
        .evaluate(&f.layout, &f.inputs(), &[])
        .unwrap_err();
    assert_eq!(
        error,
        HydrotreaterKernelError::DutyOutsideRange {
            required_j: 150,
            allowed_j: [0, 0]
        }
    );
    op.heat_duty_j = [150, 150];
    assert_eq!(
        f.kernel(op)
            .evaluate(&f.layout, &f.inputs(), &[])
            .unwrap()
            .heat_into_unit_j,
        150
    );
    let mut inputs = f.inputs();
    inputs[0].enthalpy = total(
        reference(),
        inputs[0].flow_enthalpy_on(reference()).unwrap() + 1_000,
    );
    op.heat_duty_j = [-850, -850];
    let kernel = f.kernel(op);
    let output = kernel.evaluate(&f.layout, &inputs, &[]).unwrap();
    assert_eq!(output.heat_into_unit_j, -850);
    audit(&f, &kernel, &inputs, &output).unwrap();
}

#[test]
fn incompatible_energy_reference_and_duty_overflow_fail_closed() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let mut inputs = f.inputs();
    inputs[1].enthalpy = total(EnthalpyReferenceId(Digest32::of("different", b"datum")), 0);
    let error = kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
    for input in &mut inputs {
        input.enthalpy = total(reference(), i64::MIN);
    }
    let error = kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err();
    assert_eq!(error, HydrotreaterKernelError::Overflow);
    assert_eq!(error.refusal_code(), Some(102));
}

#[test]
fn empty_or_hydrogen_free_gas_is_an_explicit_no_conversion_branch() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    for gas in [f.gas([], []), f.gas([(N2, species(1_000_000, 0))], [])] {
        let inputs = [f.oil.clone(), gas];
        let out = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(out.hydrogen_partial_pressure_pa, 0.0);
        assert_eq!(
            out.products.hydrogen_supply.status,
            HydrogenSupplyStatus::NoHydrogen
        );
        assert_eq!(out.products.hydrogen_supply.kinetic_demand_umol, None);
        assert_eq!(out.products.hydrogen_consumed_umol, 0);
        assert_eq!(
            out.output.reaction_extents,
            vec![(OIL.0, ReactionExtent(0))]
        );
        assert_eq!(
            out.output.outlets[0].inventory,
            StreamInventory::mix(
                &f.layout,
                &[inputs[0].inventory.clone(), inputs[1].inventory.clone()]
            )
            .unwrap()
        );
        assert_eq!(
            out.products.refractory.amounts_umol(),
            f.refractory().amounts_umol()
        );
        audit(&f, &kernel, &inputs, &out.output).unwrap();
        let strict = f.kernel_with_policy(operation(), HydrogenPolicy::RequireKineticConversion);
        assert_eq!(
            strict.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
            HydrotreaterKernelError::UndefinedHydrogenPartialPressure
        );
    }
}

#[test]
fn absent_hydrogen_never_bypasses_other_domains_or_admits_phantom_energy() {
    let f = Fixture::new();
    let inputs = [f.oil.clone(), f.gas([], [])];
    for op in [
        HydrotreaterOperation {
            temperature_k: 500.0,
            ..operation()
        },
        HydrotreaterOperation {
            lhsv_per_hour: 100.0,
            ..operation()
        },
    ] {
        let error = f.kernel(op).evaluate(&f.layout, &inputs, &[]).unwrap_err();
        assert_eq!(error.refusal_code(), Some(106));
    }
    let mut empty_with_heat = inputs.clone();
    empty_with_heat[1].enthalpy = total(reference(), 1);
    let error = f
        .kernel(operation())
        .evaluate(&f.layout, &empty_with_heat, &[])
        .unwrap_err();
    assert_eq!(
        error,
        HydrotreaterKernelError::EmptyMaterialEnergy {
            inlet: 1,
            joules: 1
        }
    );
    assert_eq!(error.refusal_code(), Some(103));
    let dilute = [
        f.oil.clone(),
        f.gas([(H2, species(1, 0)), (N2, species(1_000_000, 0))], []),
    ];
    let error = f
        .kernel(operation())
        .evaluate(&f.layout, &dilute, &[])
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(106));
}

#[test]
fn derived_identity_binds_operating_characterization_and_caloric_data() {
    let f = Fixture::new();
    let original = f.kernel(operation()).spec().card.unit_card().digest;
    let strict = f.kernel_with_policy(operation(), HydrogenPolicy::RequireKineticConversion);
    assert_ne!(strict.spec().card.unit_card().digest, original);
    let mut op = operation();
    op.pressure_pa += 1.0;
    assert_ne!(f.kernel(op).spec().card.unit_card().digest, original);
    op = operation();
    op.heat_duty_j[0] += 1;
    assert_ne!(f.kernel(op).spec().card.unit_card().digest, original);
    let mut c = coefficients();
    c.rate_at_reference *= 2.0;
    let altered = HydrotreaterKernel::new(
        &f.layout,
        energy_card(),
        reactor(&f.layout, c),
        f.refractory(),
        &f.weights,
        &f.caloric,
        [H2, H2S, N2],
        operation(),
    )
    .unwrap();
    assert_ne!(altered.spec().card.unit_card().digest, original);
    let hard = RefractorySulfur::new(&f.layout, &f.oil.inventory, [(OIL, 50_000)]).unwrap();
    let altered = HydrotreaterKernel::new(
        &f.layout,
        energy_card(),
        reactor(&f.layout, coefficients()),
        hard,
        &f.weights,
        &f.caloric,
        [H2, H2S, N2],
        operation(),
    )
    .unwrap();
    assert_ne!(altered.spec().card.unit_card().digest, original);
    let changed_caloric = caloric(&f.layout, -999_999.0);
    let altered = HydrotreaterKernel::new(
        &f.layout,
        energy_card(),
        reactor(&f.layout, coefficients()),
        f.refractory(),
        &f.weights,
        &changed_caloric,
        [H2, H2S, N2],
        operation(),
    )
    .unwrap();
    assert_ne!(altered.spec().card.unit_card().digest, original);
    let changed_weights = atomic_weights(1_000_001);
    let altered = HydrotreaterKernel::new(
        &f.layout,
        energy_card(),
        reactor(&f.layout, coefficients()),
        f.refractory(),
        &changed_weights,
        &f.caloric,
        [H2, H2S, N2],
        operation(),
    )
    .unwrap();
    assert_ne!(altered.spec().card.unit_card().digest, original);
    let reordered = HydrotreaterKernel::new(
        &f.layout,
        energy_card(),
        reactor(&f.layout, coefficients()),
        f.refractory(),
        &f.weights,
        &f.caloric,
        [N2, H2S, H2],
        operation(),
    )
    .unwrap();
    assert_eq!(reordered.spec().card.unit_card().digest, original);
}

#[test]
fn admission_requires_reaction_gas_roster_and_matching_source_cards() {
    let f = Fixture::new();
    for (gases, expected) in [
        (
            vec![H2, N2],
            HydrotreaterKernelError::MissingReactionGas(H2S),
        ),
        (
            vec![H2, H2S, OIL],
            HydrotreaterKernelError::GasComponentNotDefined(OIL),
        ),
        (
            vec![H2, H2S, H2],
            HydrotreaterKernelError::DuplicateGasComponent(H2),
        ),
    ] {
        let error = HydrotreaterKernel::new(
            &f.layout,
            energy_card(),
            reactor(&f.layout, coefficients()),
            f.refractory(),
            &f.weights,
            &f.caloric,
            gases,
            operation(),
        )
        .err()
        .unwrap();
        assert_eq!(error, expected);
    }
    let mut other = source();
    other.digest = Digest32::of("other-card", b"source");
    let error = HydrotreaterKernel::new(
        &f.layout,
        EnergyCard::new(other, reference(), 0).unwrap(),
        reactor(&f.layout, coefficients()),
        f.refractory(),
        &f.weights,
        &f.caloric,
        [H2, H2S, N2],
        operation(),
    )
    .err()
    .unwrap();
    assert_eq!(error, HydrotreaterKernelError::SourceCardMismatch);
}

#[test]
fn independent_audit_rejects_erased_reaction_extent_and_forged_heat() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs();
    let output = kernel.evaluate(&f.layout, &inputs, &[]).unwrap();
    let mut erased = output.clone();
    erased.reaction_extents.clear();
    assert!(audit(&f, &kernel, &inputs, &erased).is_err());
    let mut altered = output;
    altered.heat_into_unit_j += 1;
    assert_eq!(
        audit(&f, &kernel, &inputs, &altered)
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );
}

#[test]
fn catalyst_siblings_repin_conversion_and_duty_without_mutating_the_opening_template() {
    use forl_unitops::hydrotreater::catalyst::CatalystLaw;
    let f = Fixture::new();
    let template = f.kernel(operation());
    let fresh = CatalystLaw {
        fresh_activity: 1.0,
        minimum_activity: 0.5,
        reference_wabt_k: 600.0,
        deactivation_per_hour: 0.25,
        deactivation_temperature_k: 0.0,
        maximum_wabt_k: 650.0,
    }
    .start()
    .unwrap();
    let inputs = f.inputs();
    let original = template.evaluate(&f.layout, &inputs, &[]).unwrap();
    let closed = |wabt| {
        fresh
            .project(SimDurationNs(3_600_000_000_000), wabt)
            .unwrap()
    };
    let cool = template
        .at_closing_activity(&f.layout, &closed(600.0))
        .unwrap();
    let hot = template
        .at_closing_activity(&f.layout, &closed(620.0))
        .unwrap();
    assert_eq!(template.weights_digest(), f.weights.digest());
    assert_ne!(
        template.weights_digest(),
        atomic_weights(2_000_000).digest()
    );
    assert_ne!(template.spec(), cool.spec());
    assert_ne!(cool.spec(), hot.spec());
    assert!(matches!(
        template.at_closing_activity(&f.layout, &fresh),
        Err(HydrotreaterKernelError::InvalidOperation)
    ));
    let a = cool.evaluate_with_report(&f.layout, &inputs, &[]).unwrap();
    let b = hot.evaluate_with_report(&f.layout, &inputs, &[]).unwrap();
    // At reference WABT the first-order exposure is 0.8 ln(2).
    assert_eq!(a.products.hydrogen_sulfide_produced_umol, 42_565);
    assert!(b.products.hydrogen_sulfide_produced_umol > 50_000);
    assert!(b.output.heat_into_unit_j > a.output.heat_into_unit_j);
    audit(&f, &cool, &inputs, &a.output).unwrap();
    audit(&f, &hot, &inputs, &b.output).unwrap();
    assert_eq!(
        template.evaluate(&f.layout, &inputs, &[]).unwrap(),
        original
    );
}
