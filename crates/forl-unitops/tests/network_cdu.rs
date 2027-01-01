//! Fixed-recovery CDU products with independently known material and heat answers.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::molecular_balance::MolecularAuditError;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_unitops::cdu::{CutCard, CutError, Draw, FeedAccount, Recoveries};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricError, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::cdu::{CduKernel, CduKernelError, CduOperation, CutOutletState};
use forl_unitops::network::*;
use std::collections::BTreeMap;

const LIGHT: ComponentIx = ComponentIx(0);
const HEAVY: ComponentIx = ComponentIx(1);
const METHANE: ComponentIx = ComponentIx(2);
const WATER: ComponentIx = ComponentIx(3);
const UNUSED: ComponentIx = ComponentIx(4);
const SALT: TraceAccount = TraceAccount::SodiumChloride;

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("cdu-caloric-test", b"synthetic-v1"))
}

fn source_on(id: &str, reference: EnthalpyReferenceId, marker: &[u8]) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse(id).unwrap(),
            digest: Digest32::of("cdu-caloric-test-source", marker),
        },
        reference,
        0,
    )
    .unwrap()
}

fn source() -> EnergyCard {
    source_on("card:cdu:l0:synthetic@0.1.0", reference(), b"v1")
}

fn layout(marker: &[u8]) -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("cdu-caloric-test-layout", marker),
    };
    let attributed = |name| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(),
        characterization: revision.clone(),
    };
    let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    ComponentLayout::new(
        revision.clone(),
        vec![
            (LIGHT, attributed("light")),
            (HEAVY, attributed("heavy")),
            (METHANE, species("CH4", vec![(1, 4), (6, 1)])),
            (WATER, species("H2O", vec![(1, 2), (8, 1)])),
            (UNUSED, species("N2", vec![(7, 2)])),
        ],
    )
    .unwrap()
}

fn weights(carbon: i64) -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("cdu-caloric-test-weights", b"integer-edition"),
        &[
            (1, 1_000_000),
            (6, carbon),
            (7, 14_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (16, 32_000_000),
            (17, 35_000_000),
            (23, 51_000_000),
            (28, 58_000_000),
        ],
    )
    .unwrap()
}

fn coefficients() -> CaloricCoefficients {
    CaloricCoefficients {
        reference_temperature_k: 300.0,
        liquid_reference_j_per_kg: -200_000.0,
        vaporization_at_reference_j_per_kg: 500_000.0,
        liquid_cp_j_per_kg_k: 1000.0,
        vapor_cp_j_per_kg_k: 1200.0,
    }
}

fn domain() -> CaloricDomain {
    CaloricDomain {
        minimum_temperature_k: 250.0,
        maximum_temperature_k: 900.0,
        minimum_pressure_pa: 100_000.0,
        maximum_pressure_pa: 300_000.0,
    }
}

fn caloric_card(c: CaloricCoefficients) -> CaloricCard {
    CaloricCard::new(reference(), c, domain()).unwrap()
}

fn package(layout: &ComponentLayout, c: CaloricCoefficients, include_salt: bool) -> CaloricPackage {
    CaloricPackage::new(
        layout,
        reference(),
        layout
            .slots()
            .iter()
            .map(|(ix, _)| (*ix, caloric_card(c)))
            .collect(),
        if include_salt {
            BTreeMap::from([(SALT, caloric_card(c))])
        } else {
            BTreeMap::new()
        },
    )
    .unwrap()
}

fn operation() -> CduOperation {
    let temperatures = [400.0, 350.0, 400.0, 450.0, 500.0, 550.0, 325.0];
    CduOperation {
        outlets: std::array::from_fn(|index| CutOutletState {
            temperature_k: temperatures[index],
            pressure_pa: 150_000.0,
            phase: if index == Draw::OffGas as usize {
                CaloricPhase::Vapor
            } else {
                CaloricPhase::Liquid
            },
        }),
        heat_duty_j: [-20_000_000, 20_000_000],
    }
}

fn uniform_operation(temperature_k: f64, heat_duty_j: [i64; 2]) -> CduOperation {
    CduOperation {
        outlets: [CutOutletState {
            temperature_k,
            pressure_pa: 150_000.0,
            phase: CaloricPhase::Liquid,
        }; 7],
        heat_duty_j,
    }
}

fn cut_rows() -> Vec<(FeedAccount, Recoveries)> {
    vec![
        (FeedAccount::Component(LIGHT), [1, 2, 1, 2, 1, 3, 0]),
        (FeedAccount::Component(HEAVY), [0, 0, 0, 1, 2, 7, 0]),
        (FeedAccount::Component(METHANE), Draw::OffGas.exclusive()),
        (FeedAccount::Component(WATER), Draw::SourWater.exclusive()),
        (FeedAccount::FreeTrace(SALT), Draw::SourWater.exclusive()),
    ]
}

fn energy(reference: EnthalpyReferenceId, joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference, joules),
        SensibleEnthalpy::on_reference(reference, 0),
        ResidualEnthalpy::on_reference(reference, 0),
        reference,
    )
    .unwrap()
}

fn joules(stream: &ProcessStream) -> i64 {
    stream.flow_enthalpy_on(reference()).unwrap()
}

fn nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("expected a species"),
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new() -> Self {
        let layout = layout(b"v1");
        let weights = weights(12_000_000);
        let caloric = package(&layout, coefficients(), true);
        Self {
            layout,
            weights,
            caloric,
        }
    }

    fn cut(&self) -> CutCard {
        CutCard::new(&self.layout, cut_rows()).unwrap()
    }

    fn kernel(&self, operation: CduOperation) -> CduKernel<'_> {
        CduKernel::new(
            &self.layout,
            source(),
            self.cut(),
            2,
            &self.weights,
            &self.caloric,
            operation,
        )
        .unwrap()
    }

    fn stream_with(
        &self,
        caloric: &CaloricPackage,
        inventory: StreamInventory,
        temperature_k: f64,
        phase: CaloricPhase,
    ) -> ProcessStream {
        let enthalpy = caloric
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

    fn inputs(&self) -> [ProcessStream; 2] {
        let oil = StreamInventory::new(
            &self.layout,
            [
                (
                    LIGHT,
                    MaterialAmount::Attributed {
                        bulk_umol: [1_000_000_000, 2_000_000_000, 0, 0, 0, 0, 0],
                        ash_ug: 0,
                    },
                ),
                (
                    HEAVY,
                    MaterialAmount::Attributed {
                        bulk_umol: [1_000_000_000, 1_000_000_000, 0, 0, 0, 0, 0],
                        ash_ug: 10_000_000,
                    },
                ),
            ],
            [(TraceAccount::OrganicChlorine(LIGHT), 1_000_000_000)],
        )
        .unwrap();
        let companions = StreamInventory::new(
            &self.layout,
            [METHANE, WATER].map(|ix| {
                (
                    ix,
                    MaterialAmount::Species {
                        umol: 100_000_000,
                        carry_nmol: 0,
                    },
                )
            }),
            [(SALT, 1_000_000_000)],
        )
        .unwrap();
        [
            self.stream_with(&self.caloric, oil, 600.0, CaloricPhase::Liquid),
            self.stream_with(&self.caloric, companions, 350.0, CaloricPhase::Liquid),
        ]
    }

    fn audit(
        &self,
        kernel: &CduKernel<'_>,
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
                unit: UnitId::parse("cdu-test/CDU-1").unwrap(),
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

#[test]
fn all_seven_products_have_actual_material_and_independent_caloric_answers() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let inputs = f.inputs();
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    let combined = StreamInventory::mix(
        &f.layout,
        &inputs
            .iter()
            .map(|s| s.inventory.clone())
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let native = f.cut().run(&f.layout, &combined).unwrap();
    // Light stock is 14 kg plus 35 g bound Cl. Heavy stock is 13 kg plus
    // 10 g ash. Companions are 1.6 kg CH4, 1.8 kg H2O and 58 g NaCl.
    let expected_mass_mg = [
        3_003_500, 2_807_000, 1_403_500, 4_108_000, 4_005_500, 13_317_500, 1_858_000,
    ];
    let expected_heat_j = [
        1_261_470, -421_050, -140_350, -205_400, 0, 665_875, -325_150,
    ];
    assert_eq!(run.output.outlets.len(), 7);
    for index in 0..7 {
        let stream = &run.output.outlets[index];
        assert_eq!(stream.inventory, native.streams[index]);
        assert_eq!(joules(stream), expected_heat_j[index]);
        let mass = f
            .weights
            .mass_fg(&stream.inventory.elements(&f.layout).unwrap())
            .unwrap();
        assert_eq!(
            mass,
            i128::from(expected_mass_mg[index]) * 1_000_000_000_000
        );
    }
    assert_eq!(run.output.apportionment_receipts, native.receipts);
    assert_eq!(run.report.inlet_enthalpy_j, 2_185_800);
    assert_eq!(run.report.outlet_enthalpy_j, 835_395);
    assert_eq!(run.report.required_heat_j, -1_350_405);
    assert_eq!(run.output.heat_into_unit_j, -1_350_405);
    assert_eq!(kernel.spec().rung, Rung::L0);
    assert!(run.output.closing_holdup.is_empty());
    assert!(run.output.sinks.is_empty());
    assert!(run.output.reaction_extents.is_empty());
    assert!(run.output.trace_extents_nmol.is_empty());
    assert_eq!(run.output.shaft_work_by_unit_j, 0);
    assert_eq!(
        f.audit(&kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn changing_one_outlet_phase_changes_its_actual_latent_heat_exactly_once() {
    let f = Fixture::new();
    let inputs = f.inputs();
    let vapor = f
        .kernel(operation())
        .evaluate(&f.layout, &inputs, &[])
        .unwrap();
    let mut op = operation();
    op.outlets[Draw::OffGas as usize].phase = CaloricPhase::Liquid;
    let liquid = f.kernel(op).evaluate(&f.layout, &inputs, &[]).unwrap();
    for (vapor, liquid) in vapor.outlets.iter().zip(&liquid.outlets) {
        assert_eq!(vapor.inventory, liquid.inventory);
    }
    // At 400 K, latent h is 500 kJ/kg + (1200-1000)*100 = 520 kJ/kg.
    // Actual off-gas mass is 3.0035 kg; no additional latent duty is added.
    assert_eq!(
        joules(&vapor.outlets[0]) - joules(&liquid.outlets[0]),
        1_561_820
    );
    assert_eq!(vapor.heat_into_unit_j - liquid.heat_into_unit_j, 1_561_820);
    assert_eq!(joules(&liquid.outlets[0]), -300_350);
    assert_eq!(
        f.audit(&f.kernel(op), &inputs, &liquid)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn signed_duty_bounds_are_inclusive_and_reject_unserved_heating_or_cooling() {
    let f = Fixture::new();
    let inputs = f.inputs();
    // At 700 K, h_L = -200000 + 1000*(700-300) = 200000 J/kg.
    // The 30.503 kg total gives Q = 6100600 - 2185800 = 3914800 J.
    for (mut op, required) in [
        (operation(), -1_350_405),
        (uniform_operation(700.0, [0, 20_000_000]), 3_914_800),
    ] {
        for allowed in [
            [required, required],
            [i64::MIN, required],
            [required, i64::MAX],
        ] {
            op.heat_duty_j = allowed;
            assert_eq!(
                f.kernel(op)
                    .evaluate(&f.layout, &inputs, &[])
                    .unwrap()
                    .heat_into_unit_j,
                required
            );
        }
        for allowed in [[i64::MIN, required - 1], [required + 1, i64::MAX]] {
            op.heat_duty_j = allowed;
            let error = f.kernel(op).evaluate(&f.layout, &inputs, &[]).unwrap_err();
            assert_eq!(
                error,
                CduKernelError::DutyOutsideRange {
                    required_j: required,
                    allowed_j: allowed
                }
            );
            assert_eq!(error.refusal_code(), Some(110));
        }
    }
}

#[test]
fn zero_flow_has_seven_zero_energy_ports_and_phantom_inlet_heat_is_refused() {
    let f = Fixture::new();
    let empty = StreamInventory::new(&f.layout, [], []).unwrap();
    let zero = ProcessStream {
        inventory: empty.clone(),
        enthalpy: energy(reference(), 0),
    };
    let kernel = f.kernel(operation());
    let mut inputs = [zero.clone(), zero];
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.output.outlets.len(), 7);
    assert!(
        run.output
            .outlets
            .iter()
            .all(|s| s.inventory == empty && joules(s) == 0)
    );
    assert!(run.output.apportionment_receipts.is_empty());
    assert_eq!(run.report.required_heat_j, 0);
    assert_eq!(
        f.audit(&kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    inputs[1].enthalpy = energy(reference(), 1);
    let error = kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err();
    assert_eq!(
        error,
        CduKernelError::Network(NetworkKernelError::EnergyOnEmptyInlet(1))
    );
}

#[test]
fn foreign_references_missing_properties_and_unrouted_accounts_fail_closed() {
    let f = Fixture::new();
    let inputs = f.inputs();
    let foreign = EnthalpyReferenceId(Digest32::of("cdu-caloric-test", b"foreign-reference"));
    let mut mismatched = inputs.clone();
    mismatched[0].enthalpy = energy(foreign, joules(&inputs[0]));
    let error = f
        .kernel(operation())
        .evaluate(&f.layout, &mismatched, &[])
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert!(matches!(
        CduKernel::new(
            &f.layout,
            source_on("card:cdu:l0:synthetic@0.1.0", foreign, b"v1"),
            f.cut(),
            2,
            &f.weights,
            &f.caloric,
            operation(),
        ),
        Err(CduKernelError::Reference(_))
    ));
    let no_salt = package(&f.layout, coefficients(), false);
    let kernel = CduKernel::new(
        &f.layout,
        source(),
        f.cut(),
        2,
        &f.weights,
        &no_salt,
        operation(),
    )
    .unwrap();
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        CduKernelError::Caloric(CaloricError::MissingTrace(SALT))
    );
    let no_light = CaloricPackage::new(
        &f.layout,
        reference(),
        f.layout
            .slots()
            .iter()
            .filter(|(ix, _)| *ix != LIGHT)
            .map(|(ix, _)| (*ix, caloric_card(coefficients())))
            .collect(),
        BTreeMap::from([(SALT, caloric_card(coefficients()))]),
    )
    .unwrap();
    let kernel = CduKernel::new(
        &f.layout,
        source(),
        f.cut(),
        2,
        &f.weights,
        &no_light,
        operation(),
    )
    .unwrap();
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        CduKernelError::Caloric(CaloricError::MissingComponent(LIGHT))
    );
    let cut = CutCard::new(
        &f.layout,
        cut_rows()
            .into_iter()
            .filter(|(account, _)| *account != FeedAccount::FreeTrace(SALT)),
    )
    .unwrap();
    let kernel = CduKernel::new(
        &f.layout,
        source(),
        cut,
        2,
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        CduKernelError::Cut(CutError::MissingRecovery(FeedAccount::FreeTrace(SALT)))
    );
}

#[test]
fn bound_chlorine_without_a_bulk_row_still_has_material_and_caloric_mass() {
    let f = Fixture::new();
    let inventory = StreamInventory::new(
        &f.layout,
        [],
        [(TraceAccount::OrganicChlorine(LIGHT), 1_000_000_000)],
    )
    .unwrap();
    let input = f.stream_with(&f.caloric, inventory.clone(), 600.0, CaloricPhase::Liquid);
    let kernel = CduKernel::new(
        &f.layout,
        source(),
        f.cut(),
        1,
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    let run = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&input), &[])
        .unwrap();
    assert!(
        run.output
            .outlets
            .iter()
            .all(|s| s.inventory.rows().is_empty())
    );
    assert_eq!(
        StreamInventory::mix(
            &f.layout,
            &run.output
                .outlets
                .iter()
                .map(|s| s.inventory.clone())
                .collect::<Vec<_>>(),
        )
        .unwrap(),
        inventory
    );
    assert_eq!(run.report.inlet_enthalpy_j, 3500);
    assert_eq!(run.report.outlet_enthalpy_j, 245);
    assert_eq!(run.output.heat_into_unit_j, -3255);
    assert_eq!(
        f.audit(&kernel, &[input], &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn signed_species_carry_is_split_before_caloric_rounding_and_receipts_survive() {
    let f = Fixture::new();
    let caloric = package(
        &f.layout,
        CaloricCoefficients {
            reference_temperature_k: 300.0,
            liquid_reference_j_per_kg: 31_250_000_000.0,
            vaporization_at_reference_j_per_kg: 0.0,
            liquid_cp_j_per_kg_k: 1.0,
            vapor_cp_j_per_kg_k: 1.0,
        },
        true,
    );
    // 1 umol - 997 nmol is exactly 3 nmol CH4. Native tie-breaking gives
    // 2 nmol and 1 nmol. At this datum their energies are 1 J and 0.5 J.
    let inventory = StreamInventory::new(
        &f.layout,
        [(
            METHANE,
            MaterialAmount::Species {
                umol: 1,
                carry_nmol: -997,
            },
        )],
        [],
    )
    .unwrap();
    let input = f.stream_with(&caloric, inventory.clone(), 300.0, CaloricPhase::Liquid);
    assert_eq!(joules(&input), 2); // 1.5 J ties to even.
    let cut = || {
        CutCard::new(
            &f.layout,
            [(FeedAccount::Component(METHANE), [1, 1, 0, 0, 0, 0, 0])],
        )
        .unwrap()
    };
    let native = cut().run(&f.layout, &inventory).unwrap();
    let kernel = CduKernel::new(
        &f.layout,
        source(),
        cut(),
        1,
        &f.weights,
        &caloric,
        uniform_operation(300.0, [-1, -1]),
    )
    .unwrap();
    let run = kernel
        .evaluate_with_report(&f.layout, std::slice::from_ref(&input), &[])
        .unwrap();
    assert_eq!(nmol(&run.output.outlets[0], METHANE), 2);
    assert_eq!(nmol(&run.output.outlets[1], METHANE), 1);
    assert_eq!(joules(&run.output.outlets[0]), 1);
    assert_eq!(joules(&run.output.outlets[1]), 0);
    assert_eq!(run.report.outlet_caloric[0].unrounded_j, 1.0);
    assert_eq!(run.report.outlet_caloric[1].unrounded_j, 0.5);
    assert_eq!(run.report.outlet_caloric[1].rounding_residual_j, -0.5);
    assert_eq!(run.output.heat_into_unit_j, -1);
    assert_eq!(run.output.apportionment_receipts, native.receipts);
    assert_eq!(
        f.audit(&kernel, &[input], &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn wide_totals_do_not_overflow_when_each_port_and_the_net_duty_are_representable() {
    let f = Fixture::new();
    let caloric = package(
        &f.layout,
        CaloricCoefficients {
            reference_temperature_k: 300.0,
            liquid_reference_j_per_kg: (1u64 << 58) as f64,
            vaporization_at_reference_j_per_kg: 0.0,
            liquid_cp_j_per_kg_k: 1.0,
            vapor_cp_j_per_kg_k: 1.0,
        },
        true,
    );
    let mut inputs = [METHANE, WATER].map(|ix| {
        let inventory = StreamInventory::new(
            &f.layout,
            [(
                ix,
                MaterialAmount::Species {
                    umol: 1_000_000_000,
                    carry_nmol: 0,
                },
            )],
            [],
        )
        .unwrap();
        f.stream_with(&caloric, inventory, 300.0, CaloricPhase::Liquid)
    });
    let kernel = CduKernel::new(
        &f.layout,
        source(),
        f.cut(),
        2,
        &f.weights,
        &caloric,
        uniform_operation(300.0, [0, 0]),
    )
    .unwrap();
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    // 1000 mol of each species give 16 kg methane and 18 kg water.
    let expected = 34i128 * (1i128 << 58);
    assert!(expected > i128::from(i64::MAX));
    assert_eq!(run.report.inlet_enthalpy_j, expected);
    assert_eq!(run.report.outlet_enthalpy_j, expected);
    assert_eq!(run.output.heat_into_unit_j, 0);
    assert_eq!(
        f.audit(&kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    inputs[1].enthalpy = energy(reference(), i64::MIN);
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
        CduKernelError::Overflow
    );
}

#[test]
fn derived_identity_binds_recoveries_all_properties_and_each_operating_setting() {
    let f = Fixture::new();
    let identify = |cut, weights: &AtomicWeights, caloric: &CaloricPackage, op, count, card| {
        CduKernel::new(&f.layout, card, cut, count, weights, caloric, op)
            .unwrap()
            .spec()
            .card
            .unit_card()
            .digest
    };
    let baseline = identify(f.cut(), &f.weights, &f.caloric, operation(), 2, source());
    assert_ne!(baseline, source().unit_card().digest);
    let mut reordered = cut_rows();
    reordered.reverse();
    let reordered = CutCard::new(&f.layout, reordered).unwrap();
    assert_eq!(
        f.cut().configuration_digest(),
        reordered.configuration_digest()
    );
    assert_eq!(
        baseline,
        identify(reordered, &f.weights, &f.caloric, operation(), 2, source())
    );
    assert_eq!(f.cut().layout_digest(), f.layout.digest());

    let mut changed = cut_rows();
    changed[0].1[0] += 1;
    assert_ne!(
        baseline,
        identify(
            CutCard::new(&f.layout, changed).unwrap(),
            &f.weights,
            &f.caloric,
            operation(),
            2,
            source()
        )
    );
    let mut changed = cut_rows();
    changed.last_mut().unwrap().1 = Draw::AtmosphericGasOil.exclusive();
    assert_ne!(
        baseline,
        identify(
            CutCard::new(&f.layout, changed).unwrap(),
            &f.weights,
            &f.caloric,
            operation(),
            2,
            source()
        )
    );
    let other_layout = layout(b"same-slots-new-basis");
    assert_ne!(
        f.cut().configuration_digest(),
        CutCard::new(&other_layout, cut_rows())
            .unwrap()
            .configuration_digest()
    );
    let changed_weights = weights(12_000_001); // Same edition label, actual table changed.
    assert_ne!(
        baseline,
        identify(
            f.cut(),
            &changed_weights,
            &f.caloric,
            operation(),
            2,
            source()
        )
    );

    let mut changed_coefficients = coefficients();
    changed_coefficients.liquid_cp_j_per_kg_k += 1.0;
    for changed_component in [Some(UNUSED), None] {
        let components = f
            .layout
            .slots()
            .iter()
            .map(|(ix, _)| {
                (
                    *ix,
                    caloric_card(if changed_component == Some(*ix) {
                        changed_coefficients
                    } else {
                        coefficients()
                    }),
                )
            })
            .collect();
        let free_traces = BTreeMap::from([(
            SALT,
            caloric_card(if changed_component.is_none() {
                changed_coefficients
            } else {
                coefficients()
            }),
        )]);
        let changed = CaloricPackage::new(&f.layout, reference(), components, free_traces).unwrap();
        assert_ne!(
            baseline,
            identify(f.cut(), &f.weights, &changed, operation(), 2, source())
        );
    }
    for index in 0..7 {
        let mut changed = operation();
        changed.outlets[index].temperature_k += 1.0;
        assert_ne!(
            baseline,
            identify(f.cut(), &f.weights, &f.caloric, changed, 2, source())
        );
        changed = operation();
        changed.outlets[index].pressure_pa += 1.0;
        assert_ne!(
            baseline,
            identify(f.cut(), &f.weights, &f.caloric, changed, 2, source())
        );
        changed = operation();
        changed.outlets[index].phase = match changed.outlets[index].phase {
            CaloricPhase::Liquid => CaloricPhase::Vapor,
            CaloricPhase::Vapor => CaloricPhase::Liquid,
        };
        assert_ne!(
            baseline,
            identify(f.cut(), &f.weights, &f.caloric, changed, 2, source())
        );
    }
    for index in 0..2 {
        let mut changed = operation();
        changed.heat_duty_j[index] += 1;
        assert_ne!(
            baseline,
            identify(f.cut(), &f.weights, &f.caloric, changed, 2, source())
        );
    }
    assert_ne!(
        baseline,
        identify(f.cut(), &f.weights, &f.caloric, operation(), 3, source())
    );
    assert_ne!(
        baseline,
        identify(
            f.cut(),
            &f.weights,
            &f.caloric,
            operation(),
            2,
            source_on(
                "card:cdu:l0:synthetic@0.1.0",
                reference(),
                b"changed-source"
            ),
        )
    );
}

#[test]
fn invalid_operations_false_rungs_layouts_and_outside_domain_states_are_refused() {
    let f = Fixture::new();
    for (temperature_k, pressure_pa) in [
        (f64::NAN, 150_000.0),
        (0.0, 150_000.0),
        (400.0, f64::INFINITY),
        (400.0, -1.0),
    ] {
        let mut op = operation();
        op.outlets[0].temperature_k = temperature_k;
        op.outlets[0].pressure_pa = pressure_pa;
        assert!(matches!(
            CduKernel::new(&f.layout, source(), f.cut(), 2, &f.weights, &f.caloric, op),
            Err(CduKernelError::InvalidOperation)
        ));
    }
    let mut op = operation();
    op.heat_duty_j = [1, 0];
    assert!(matches!(
        CduKernel::new(&f.layout, source(), f.cut(), 2, &f.weights, &f.caloric, op),
        Err(CduKernelError::InvalidOperation)
    ));
    assert!(matches!(
        CduKernel::new(
            &f.layout,
            source(),
            f.cut(),
            0,
            &f.weights,
            &f.caloric,
            operation()
        ),
        Err(CduKernelError::InvalidOperation)
    ));
    assert!(matches!(
        CduKernel::new(
            &f.layout,
            source_on("card:cdu:l1:synthetic@0.1.0", reference(), b"v1"),
            f.cut(),
            2,
            &f.weights,
            &f.caloric,
            operation(),
        ),
        Err(CduKernelError::Network(NetworkKernelError::RungMismatch))
    ));
    assert!(matches!(
        CduKernel::new(
            &f.layout,
            source_on("card:fired-heater:l0:synthetic@0.1.0", reference(), b"v1"),
            f.cut(),
            2,
            &f.weights,
            &f.caloric,
            operation(),
        ),
        Err(CduKernelError::SourceCardKind)
    ));
    let other = layout(b"other");
    assert!(matches!(
        CduKernel::new(
            &f.layout,
            source(),
            CutCard::new(&other, cut_rows()).unwrap(),
            2,
            &f.weights,
            &f.caloric,
            operation(),
        ),
        Err(CduKernelError::Inventory(InventoryError::LayoutMismatch))
    ));
    let inputs = f.inputs();
    assert!(matches!(
        f.kernel(operation()).evaluate(&f.layout, &inputs[..1], &[]),
        Err(CduKernelError::Network(
            NetworkKernelError::InputCount { .. }
        ))
    ));
    assert!(matches!(
        f.kernel(operation()).evaluate(&other, &inputs, &[]),
        Err(CduKernelError::Network(NetworkKernelError::Inventory(
            InventoryError::LayoutMismatch
        )))
    ));
    let mut op = operation();
    op.outlets[0].temperature_k = 200.0; // Valid syntax, outside the populated card's box.
    let error = f.kernel(op).evaluate(&f.layout, &inputs, &[]).unwrap_err();
    assert_eq!(error, CduKernelError::Caloric(CaloricError::OutsideDomain));
    assert_eq!(error.refusal_code(), Some(106));
    assert_eq!(error.raised_by(), "forl-thermo-bridge");
}

#[test]
fn cdu_audit_rejects_cut_relabeling_even_when_atoms_and_caloric_energy_are_unchanged() {
    let f = Fixture::new();
    let inputs = f.inputs();
    let kernel = f.kernel(operation());
    let mut output = kernel.evaluate(&f.layout, &inputs, &[]).unwrap();
    let draw = Draw::Diesel as usize;
    let original = &output.outlets[draw];
    let mut rows = original.inventory.rows().to_map();
    for (component, delta) in [(LIGHT, -1), (HEAVY, 1)] {
        let MaterialAmount::Attributed { bulk_umol, .. } = rows.get_mut(&component).unwrap() else {
            panic!("attributed CDU product");
        };
        bulk_umol[0] += delta;
    }
    let inventory =
        StreamInventory::new(&f.layout, rows, original.inventory.traces().clone()).unwrap();
    assert_eq!(
        inventory.elements(&f.layout).unwrap(),
        original.inventory.elements(&f.layout).unwrap()
    );
    // Both synthetic cuts have the same caloric law. Moving one carbon µmol
    // changes neither global atoms nor even the independently evaluated H.
    let state = operation().outlets[draw];
    let enthalpy = f
        .caloric
        .evaluate(
            &f.layout,
            &inventory,
            &f.weights,
            state.temperature_k,
            state.pressure_pa,
            state.phase,
        )
        .unwrap()
        .enthalpy;
    assert_eq!(enthalpy, original.enthalpy);
    output.outlets[draw] = ProcessStream {
        inventory,
        enthalpy,
    };
    assert_eq!(
        f.audit(&kernel, &inputs, &output).unwrap_err(),
        UnitStepError::Molecular(MolecularAuditError::AttributedElementResidual {
            component: LIGHT,
            atomic_number: 6,
            umol: -1,
        })
    );
}

#[test]
fn independent_audit_detects_missing_material_and_forged_heat() {
    let f = Fixture::new();
    let inputs = f.inputs();
    let kernel = f.kernel(operation());
    let output = kernel.evaluate(&f.layout, &inputs, &[]).unwrap();
    f.audit(&kernel, &inputs, &output).unwrap();
    let mut missing = output.clone();
    missing.outlets[Draw::SourWater as usize].inventory =
        StreamInventory::new(&f.layout, [], []).unwrap();
    assert!(matches!(
        f.audit(&kernel, &inputs, &missing),
        Err(UnitStepError::Molecular(_))
    ));
    let mut forged = output;
    forged.heat_into_unit_j += 1;
    assert!(matches!(
        f.audit(&kernel, &inputs, &forged),
        Err(UnitStepError::Energy(_))
    ));
}
