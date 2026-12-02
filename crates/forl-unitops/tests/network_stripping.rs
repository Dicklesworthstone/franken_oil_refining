//! Independent material and energy witnesses for the native stripping adapters.
//! Fixed caloric offsets and recovery curves are synthetic, not qualification.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_unitops::amine::LoadingLimit;
use forl_unitops::amine_regenerator::{
    AmineRegeneratorCard, AmineRegeneratorSpecification, SteamRequirement,
};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::stripping::{
    AmineRegeneratorKernel, StrippingKernelError, StrippingOperation, SwsKernel,
};
use forl_unitops::network::*;
use forl_unitops::sws::{SwsCard, SwsRecoveryPoint, SwsSpecies, SwsSpecification};
use std::collections::{BTreeMap, BTreeSet};

const WATER: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);
const NH3: ComponentIx = ComponentIx(2);
const MEA: ComponentIx = ComponentIx(3);
const CO2: ComponentIx = ComponentIx(4);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("stripping-test", b"synthetic-datum"))
}

fn source() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:stripping:l1:synthetic-network@0.1.0").unwrap(),
            digest: Digest32::of("stripping-test-source", b"v1"),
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

fn operation() -> StrippingOperation {
    StrippingOperation {
        temperature_k: 300.0,
        pressure_pa: 100_000.0,
        heat_duty_j: [-10_000_000, 10_000_000],
    }
}

fn sws_spec() -> SwsSpecification {
    SwsSpecification {
        species: SwsSpecies {
            water: WATER,
            hydrogen_sulfide: H2S,
            ammonia: NH3,
        },
        liquid_inerts: BTreeSet::new(),
        temperature_k: 300.0,
        pressure_pa: 100_000.0,
        recovery_points: vec![
            SwsRecoveryPoint {
                steam_to_water_molar_ratio: 0.0,
                hydrogen_sulfide_recovery: 0.0,
                ammonia_recovery: 0.0,
            },
            SwsRecoveryPoint {
                steam_to_water_molar_ratio: 0.1,
                hydrogen_sulfide_recovery: 0.5,
                ammonia_recovery: 0.25,
            },
            SwsRecoveryPoint {
                steam_to_water_molar_ratio: 1.0,
                hydrogen_sulfide_recovery: 1.0,
                ammonia_recovery: 1.0,
            },
        ],
        recovery_denominator: 1_000_000,
        maximum_sour_feed_nmol: Some(10_000_000_000_000),
        maximum_steam_nmol: Some(10_000_000_000_000),
    }
}

fn regenerator_spec() -> AmineRegeneratorSpecification {
    AmineRegeneratorSpecification {
        amine: MEA,
        water: WATER,
        acid_targets: BTreeMap::from([
            (
                H2S,
                LoadingLimit {
                    acid_parts: 1,
                    amine_parts: 100,
                },
            ),
            (
                CO2,
                LoadingLimit {
                    acid_parts: 2,
                    amine_parts: 100,
                },
            ),
        ]),
        liquid_carriers: BTreeSet::new(),
        steam_requirement: SteamRequirement {
            steam_parts: 2,
            amine_parts: 1,
        },
        temperature_k: 300.0,
        pressure_pa: 100_000.0,
        maximum_amine_nmol: 2_000_000_000_000,
        maximum_steam_nmol: 5_000_000_000_000,
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new(vaporization_j_per_kg: f64) -> Self {
        let molecule = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("stripping-layout", b"v1"),
            },
            vec![
                (WATER, molecule("H2O", vec![(1, 2), (8, 1)])),
                (H2S, molecule("H2S", vec![(1, 2), (16, 1)])),
                (NH3, molecule("NH3", vec![(1, 3), (7, 1)])),
                (
                    MEA,
                    molecule("C2H7NO", vec![(1, 7), (6, 2), (7, 1), (8, 1)]),
                ),
                (CO2, molecule("CO2", vec![(6, 1), (8, 2)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("stripping-weights", b"integers"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (16, 32_000_000),
            ],
        )
        .unwrap();
        let card = CaloricCard::new(
            reference(),
            CaloricCoefficients {
                reference_temperature_k: 300.0,
                liquid_reference_j_per_kg: 0.0,
                vaporization_at_reference_j_per_kg: vaporization_j_per_kg,
                liquid_cp_j_per_kg_k: 1000.0,
                vapor_cp_j_per_kg_k: 1000.0,
            },
            CaloricDomain {
                minimum_temperature_k: 250.0,
                maximum_temperature_k: 500.0,
                minimum_pressure_pa: 10_000.0,
                maximum_pressure_pa: 1_000_000.0,
            },
        )
        .unwrap();
        let caloric = CaloricPackage::new(
            &layout,
            reference(),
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

    fn stream(&self, moles: &[(ComponentIx, i64)], phase: CaloricPhase) -> ProcessStream {
        let inventory = StreamInventory::new(
            &self.layout,
            moles.iter().map(|&(ix, moles)| {
                (
                    ix,
                    MaterialAmount::Species {
                        umol: moles * 1_000_000,
                        carry_nmol: 0,
                    },
                )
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
                300.0,
                100_000.0,
                phase,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    fn inputs(&self, regenerator: bool, steam_mol: i64) -> [ProcessStream; 2] {
        [
            self.stream(
                if regenerator {
                    &[(MEA, 1000), (WATER, 3000), (H2S, 100), (CO2, 200)]
                } else {
                    &[(WATER, 1000), (H2S, 100), (NH3, 20)]
                },
                CaloricPhase::Liquid,
            ),
            self.stream(&[(WATER, steam_mol)], CaloricPhase::Vapor),
        ]
    }

    fn sws(&self, op: StrippingOperation) -> SwsKernel<'_> {
        SwsKernel::new(
            &self.layout,
            source(),
            SwsCard::new(&self.layout, sws_spec()).unwrap(),
            &self.weights,
            &self.caloric,
            op,
        )
        .unwrap()
    }

    fn regenerator(&self, op: StrippingOperation) -> AmineRegeneratorKernel<'_> {
        AmineRegeneratorKernel::new(
            &self.layout,
            source(),
            AmineRegeneratorCard::new(&self.layout, regenerator_spec()).unwrap(),
            &self.weights,
            &self.caloric,
            op,
        )
        .unwrap()
    }

    fn kernel(
        &self,
        regenerator: bool,
        op: StrippingOperation,
    ) -> Box<dyn UnitKernel<Error = StrippingKernelError> + '_> {
        if regenerator {
            Box::new(self.regenerator(op))
        } else {
            Box::new(self.sws(op))
        }
    }
}

fn nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        _ => panic!("molecular fixture"),
    }
}

fn audit(
    f: &Fixture,
    kernel: &dyn UnitKernel<Error = StrippingKernelError>,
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
            unit: UnitId::parse("stripping-test/UNIT-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &f.layout,
        weights: &f.weights,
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
fn sws_delivers_actual_steam_and_acid_with_independently_known_duty() {
    let f = Fixture::new(100_000.0);
    let kernel = f.sws(operation());
    let inputs = f.inputs(false, 100);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(nmol(&run.output.outlets[0], WATER), 1_000_000_000_000);
    assert_eq!(nmol(&run.output.outlets[1], WATER), 100_000_000_000);
    assert_eq!(nmol(&run.output.outlets[1], H2S), 50_000_000_000);
    assert_eq!(nmol(&run.output.outlets[1], NH3), 5_000_000_000);
    // 50 mol H2S = 1.7 kg; 5 mol NH3 = 0.085 kg. Phase offset is 100 kJ/kg.
    assert_eq!(run.output.heat_into_unit_j, 178_500);
    assert_eq!(run.products.report.steam_nmol, 100_000_000_000);
    assert_eq!(run.output.apportionment_receipts, run.products.receipts);
    assert_eq!(
        audit(&f, &kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    assert!(matches!(
        kernel.molecular_model(&run.output),
        MolecularModel::Transfer
    ));
    assert_eq!(
        kernel.evaluate(&f.layout, &inputs, &[]).unwrap(),
        run.output
    );
}

#[test]
fn regenerator_duty_and_achieved_loading_respond_to_real_steam_supply() {
    let f = Fixture::new(100_000.0);
    let kernel = f.regenerator(operation());
    for (steam, h2s, co2, duty) in [
        (0, 0, 0, 0),
        (500, 22_500_000_000, 45_000_000_000, 274_500),
        (2000, 90_000_000_000, 180_000_000_000, 1_098_000),
    ] {
        let inputs = f.inputs(true, steam);
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(nmol(&run.output.outlets[1], H2S), h2s);
        assert_eq!(nmol(&run.output.outlets[1], CO2), co2);
        assert_eq!(
            nmol(&run.output.outlets[1], WATER),
            i128::from(steam) * 1_000_000_000
        );
        assert_eq!(nmol(&run.output.outlets[0], WATER), 3_000_000_000_000);
        assert_eq!(run.output.heat_into_unit_j, duty);
        assert_eq!(run.products.report.steam_limited, steam < 2000);
        assert_eq!(run.output.apportionment_receipts, run.products.receipts);
        audit(&f, &kernel, &inputs, &run.output).unwrap();
        assert_eq!(
            kernel.evaluate(&f.layout, &inputs, &[]).unwrap(),
            run.output
        );
    }
}

#[test]
fn duty_boundaries_are_inclusive_and_cannot_silently_clip_required_heat() {
    let f = Fixture::new(100_000.0);
    for (regenerator, steam, duty) in [(false, 100, 178_500), (true, 2000, 1_098_000)] {
        let inputs = f.inputs(regenerator, steam);
        let exact = f.kernel(
            regenerator,
            StrippingOperation {
                heat_duty_j: [duty, duty],
                ..operation()
            },
        );
        let output = exact.evaluate(&f.layout, &inputs, &[]).unwrap();
        assert_eq!(output.heat_into_unit_j, duty);
        audit(&f, &*exact, &inputs, &output).unwrap();
        for allowed_j in [[0, duty - 1], [duty + 1, duty + 2]] {
            let blocked = f.kernel(
                regenerator,
                StrippingOperation {
                    heat_duty_j: allowed_j,
                    ..operation()
                },
            );
            assert_eq!(
                blocked.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
                StrippingKernelError::DutyOutsideRange {
                    required_j: duty,
                    allowed_j
                }
            );
        }
    }
}

#[test]
fn every_inlet_checks_foreign_reference_and_phantom_empty_material_energy() {
    let f = Fixture::new(100_000.0);
    for (regenerator, steam) in [(false, 100), (true, 2000)] {
        let kernel = f.kernel(regenerator, operation());
        for inlet in 0..2 {
            let mut inputs = f.inputs(regenerator, steam);
            inputs[inlet].enthalpy = total(
                EnthalpyReferenceId(Digest32::of("wrong-reference", b"test")),
                0,
            );
            let error = kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err();
            assert_eq!(error.refusal_code(), Some(924));
            assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
            inputs[inlet] = ProcessStream {
                inventory: StreamInventory::new(&f.layout, [], []).unwrap(),
                enthalpy: total(reference(), 1),
            };
            assert_eq!(
                kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err(),
                StrippingKernelError::Network(NetworkKernelError::EnergyOnEmptyInlet(inlet))
            );
        }
    }
    let foreign = EnergyCard::new(
        source().unit_card().clone(),
        EnthalpyReferenceId(Digest32::of("wrong-reference", b"card")),
        0,
    )
    .unwrap();
    let error = SwsKernel::new(
        &f.layout,
        foreign.clone(),
        SwsCard::new(&f.layout, sws_spec()).unwrap(),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .err()
    .unwrap();
    assert_eq!(error.refusal_code(), Some(924));
    let error = AmineRegeneratorKernel::new(
        &f.layout,
        foreign,
        AmineRegeneratorCard::new(&f.layout, regenerator_spec()).unwrap(),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .err()
    .unwrap();
    assert_eq!(error.refusal_code(), Some(924));
}

#[test]
fn material_thermal_and_operating_parameters_all_bind_the_kernel_identity() {
    let f = Fixture::new(100_000.0);
    let different_caloric = Fixture::new(100_001.0);
    for regenerator in [false, true] {
        let original = f
            .kernel(regenerator, operation())
            .spec()
            .card
            .unit_card()
            .digest;
        let duty = f.kernel(
            regenerator,
            StrippingOperation {
                heat_duty_j: [0, 10_000_000],
                ..operation()
            },
        );
        assert_ne!(duty.spec().card.unit_card().digest, original);
        assert_ne!(
            different_caloric
                .kernel(regenerator, operation())
                .spec()
                .card
                .unit_card()
                .digest,
            original
        );
        assert_ne!(source().unit_card().digest, original);
    }
    let changed_op = StrippingOperation {
        temperature_k: 301.0,
        ..operation()
    };
    assert_eq!(
        SwsKernel::new(
            &f.layout,
            source(),
            SwsCard::new(&f.layout, sws_spec()).unwrap(),
            &f.weights,
            &f.caloric,
            changed_op
        )
        .err()
        .unwrap(),
        StrippingKernelError::UncharacterizedOperatingPoint
    );
    assert_eq!(
        AmineRegeneratorKernel::new(
            &f.layout,
            source(),
            AmineRegeneratorCard::new(&f.layout, regenerator_spec()).unwrap(),
            &f.weights,
            &f.caloric,
            changed_op
        )
        .err()
        .unwrap(),
        StrippingKernelError::UncharacterizedOperatingPoint
    );
    let mut changed_sws = sws_spec();
    changed_sws.temperature_k = 301.0;
    let revised = SwsKernel::new(
        &f.layout,
        source(),
        SwsCard::new(&f.layout, changed_sws).unwrap(),
        &f.weights,
        &f.caloric,
        changed_op,
    )
    .unwrap();
    assert_ne!(
        revised.spec().card.unit_card().digest,
        f.sws(operation()).spec().card.unit_card().digest
    );
    let mut changed_regenerator = regenerator_spec();
    changed_regenerator.temperature_k = 301.0;
    let revised = AmineRegeneratorKernel::new(
        &f.layout,
        source(),
        AmineRegeneratorCard::new(&f.layout, changed_regenerator).unwrap(),
        &f.weights,
        &f.caloric,
        changed_op,
    )
    .unwrap();
    assert_ne!(
        revised.spec().card.unit_card().digest,
        f.regenerator(operation()).spec().card.unit_card().digest
    );
    let mut changed_sws = sws_spec();
    changed_sws.recovery_points[1].ammonia_recovery = 0.3;
    let revised = SwsKernel::new(
        &f.layout,
        source(),
        SwsCard::new(&f.layout, changed_sws).unwrap(),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(
        revised.spec().card.unit_card().digest,
        f.sws(operation()).spec().card.unit_card().digest
    );
    let mut changed_regenerator = regenerator_spec();
    changed_regenerator
        .acid_targets
        .get_mut(&H2S)
        .unwrap()
        .acid_parts = 2;
    let revised = AmineRegeneratorKernel::new(
        &f.layout,
        source(),
        AmineRegeneratorCard::new(&f.layout, changed_regenerator).unwrap(),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(
        revised.spec().card.unit_card().digest,
        f.regenerator(operation()).spec().card.unit_card().digest
    );
}

#[test]
fn independent_audits_reject_a_missing_acid_gas_port_and_forged_heat() {
    let f = Fixture::new(100_000.0);
    for (regenerator, steam) in [(false, 100), (true, 2000)] {
        let kernel = f.kernel(regenerator, operation());
        let inputs = f.inputs(regenerator, steam);
        let honest = kernel.evaluate(&f.layout, &inputs, &[]).unwrap();
        audit(&f, &*kernel, &inputs, &honest).unwrap();
        let mut hidden_acid = honest.clone();
        hidden_acid.outlets.pop();
        assert!(audit(&f, &*kernel, &inputs, &hidden_acid).is_err());
        let mut forged_heat = honest.clone();
        forged_heat.heat_into_unit_j += 1;
        assert_eq!(
            audit(&f, &*kernel, &inputs, &forged_heat)
                .unwrap_err()
                .refusal_code(),
            Some(103)
        );
        let mut missing_steam = inputs.clone();
        missing_steam[1] = f.stream(&[], CaloricPhase::Vapor);
        assert!(audit(&f, &*kernel, &missing_steam, &honest).is_err());
    }
}

#[test]
fn explicit_steam_port_is_required_and_native_capacity_refusals_are_preserved() {
    let f = Fixture::new(100_000.0);
    for (regenerator, steam) in [(false, 100), (true, 2000)] {
        let kernel = f.kernel(regenerator, operation());
        let inputs = f.inputs(regenerator, steam);
        assert_eq!(
            kernel.evaluate(&f.layout, &inputs[..1], &[]).unwrap_err(),
            StrippingKernelError::Network(NetworkKernelError::InputCount {
                role: InputRole::Inlet,
                expected: 2,
                actual: 1
            })
        );
    }
    let mut limited = sws_spec();
    limited.maximum_steam_nmol = Some(99_999_999_999);
    let kernel = SwsKernel::new(
        &f.layout,
        source(),
        SwsCard::new(&f.layout, limited).unwrap(),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    let error = kernel
        .evaluate(&f.layout, &f.inputs(false, 100), &[])
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(matches!(error, StrippingKernelError::Sws(_)));
    let mut limited = regenerator_spec();
    limited.maximum_steam_nmol = 1_999_999_999_999;
    let kernel = AmineRegeneratorKernel::new(
        &f.layout,
        source(),
        AmineRegeneratorCard::new(&f.layout, limited).unwrap(),
        &f.weights,
        &f.caloric,
        operation(),
    )
    .unwrap();
    let error = kernel
        .evaluate(&f.layout, &f.inputs(true, 2000), &[])
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(matches!(error, StrippingKernelError::Regenerator(_)));
}
