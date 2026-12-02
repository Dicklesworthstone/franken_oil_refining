//! Independent material/reaction and first-law audits for real utility supplies.
//! All heating values and caloric coefficients here are synthetic fixtures.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_unitops::combustion::{
    CombustionCard, CombustionDomain, CombustionError, CombustionFuel, CombustionSpecies,
    CombustionTarget,
};
use forl_unitops::fuel_gas::{
    FuelEnergy, FuelGasCard, FuelGasError, FuelGasSpecification, FuelSupply, FuelSupplyStatus,
    HeatingValueConvention,
};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::utilities::{
    CombustionKernel, CombustionOperation, FuelGasKernel, UtilitiesKernelError,
};
use forl_unitops::network::*;
use std::collections::BTreeMap;

const CH4: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);
const O2: ComponentIx = ComponentIx(2);
const N2: ComponentIx = ComponentIx(3);
const CO2: ComponentIx = ComponentIx(4);
const WATER: ComponentIx = ComponentIx(5);
const SO2: ComponentIx = ComponentIx(6);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("utility-test", b"synthetic-lower-reference"))
}

fn source() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:utilities:l1:synthetic-network@0.1.0").unwrap(),
            digest: Digest32::of("utility-source", b"v1"),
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

fn demand(joules: i64) -> FuelEnergy {
    FuelEnergy {
        reference: reference(),
        convention: HeatingValueConvention::Lower,
        nanojoules: i128::from(joules) * 1_000_000_000,
    }
}

fn operation() -> CombustionOperation {
    CombustionOperation {
        temperature_k: 300.0,
        pressure_pa: 100_000.0,
        heat_duty_j: [-10_000_000, 10_000_000],
    }
}

fn fuel_spec() -> FuelGasSpecification {
    FuelGasSpecification {
        reference: reference(),
        convention: HeatingValueConvention::Lower,
        heating_values_j_per_mol: BTreeMap::from([
            (CH4, 1000),
            (H2S, 500),
            (O2, 0),
            (N2, 0),
            (CO2, 0),
            (WATER, 0),
            (SO2, 0),
        ]),
        split_denominator: 100,
        maximum_primary_nmol: None,
        maximum_makeup_nmol: None,
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new(product_reference_j_per_kg: f64) -> Self {
        let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("utility-layout", b"v1"),
            },
            vec![
                (CH4, species("CH4", vec![(1, 4), (6, 1)])),
                (H2S, species("H2S", vec![(1, 2), (16, 1)])),
                (O2, species("O2", vec![(8, 2)])),
                (N2, species("N2", vec![(7, 2)])),
                (CO2, species("CO2", vec![(6, 1), (8, 2)])),
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
                (SO2, species("SO2", vec![(8, 2), (16, 1)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("utility-weights", b"integer-masses"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (16, 32_000_000),
            ],
        )
        .unwrap();
        let cards = layout
            .slots()
            .iter()
            .map(|(component, _)| {
                let offset = if [CO2, WATER, SO2].contains(component) {
                    product_reference_j_per_kg
                } else if [CH4, H2S].contains(component) {
                    -1_000_000.0
                } else {
                    0.0
                };
                let card = CaloricCard::new(
                    reference(),
                    CaloricCoefficients {
                        reference_temperature_k: 300.0,
                        liquid_reference_j_per_kg: offset,
                        vaporization_at_reference_j_per_kg: 0.0,
                        liquid_cp_j_per_kg_k: 1000.0,
                        vapor_cp_j_per_kg_k: 1000.0,
                    },
                    CaloricDomain {
                        minimum_temperature_k: 250.0,
                        maximum_temperature_k: 600.0,
                        minimum_pressure_pa: 10_000.0,
                        maximum_pressure_pa: 1_000_000.0,
                    },
                )
                .unwrap();
                (*component, card)
            })
            .collect();
        let caloric = CaloricPackage::new(&layout, reference(), cards, BTreeMap::new()).unwrap();
        Self {
            layout,
            weights,
            caloric,
        }
    }

    fn raw(&self, rows: &[(ComponentIx, i64, i16)], joules: i64) -> ProcessStream {
        ProcessStream {
            inventory: StreamInventory::new(
                &self.layout,
                rows.iter().map(|&(component, umol, carry_nmol)| {
                    (component, MaterialAmount::Species { umol, carry_nmol })
                }),
                [],
            )
            .unwrap(),
            enthalpy: total(reference(), joules),
        }
    }

    fn stream(&self, moles: &[(ComponentIx, i64)]) -> ProcessStream {
        let rows: Vec<_> = moles
            .iter()
            .map(|&(component, amount)| (component, amount * 1_000_000, 0))
            .collect();
        let mut stream = self.raw(&rows, 0);
        stream.enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &stream.inventory,
                &self.weights,
                300.0,
                100_000.0,
                CaloricPhase::Vapor,
            )
            .unwrap()
            .enthalpy;
        stream
    }

    fn header(&self, requested_j: i64) -> FuelGasKernel {
        FuelGasKernel::new(
            &self.layout,
            source(),
            FuelGasCard::new(&self.layout, fuel_spec()).unwrap(),
            demand(requested_j),
        )
        .unwrap()
    }

    fn reactor(&self, numerator: u32, maximum_feed_nmol: Option<u128>) -> CombustionCard {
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
                temperature_k: [250.0, 600.0],
                maximum_feed_nmol,
            },
        )
        .unwrap()
    }

    fn burner(&self, operation: CombustionOperation) -> CombustionKernel<'_> {
        CombustionKernel::new(
            &self.layout,
            source(),
            self.reactor(100, None),
            &self.weights,
            &self.caloric,
            operation,
        )
        .unwrap()
    }

    fn supply_inputs(&self) -> [ProcessStream; 2] {
        [
            self.raw(&[(CH4, 10_000_000, 0), (N2, 10_000_000, 0)], -1001),
            self.raw(&[(CH4, 6_000_000, 0)], 601),
        ]
    }

    fn combustion_inputs(&self, oxygen_mol: i64) -> [ProcessStream; 2] {
        [
            self.stream(&[(CH4, 2), (H2S, 2)]),
            self.stream(&[(O2, oxygen_mol), (N2, 4 * oxygen_mol)]),
        ]
    }
}

fn actual_nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        _ => panic!("fixture contains only defined species"),
    }
}

fn audit(
    fixture: &Fixture,
    kernel: &dyn UnitKernel<Error = UtilitiesKernelError>,
    inputs: &[ProcessStream],
    output: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
    let inflows: Vec<_> = inputs
        .iter()
        .map(|stream| stream.inventory.clone())
        .collect();
    let outflows: Vec<_> = output
        .outlets
        .iter()
        .map(|stream| stream.inventory.clone())
        .collect();
    let inlet_energy: Vec<&dyn FlowEnthalpyPort> = inputs
        .iter()
        .map(|stream| stream as &dyn FlowEnthalpyPort)
        .collect();
    let outlet_energy: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|stream| stream as &dyn FlowEnthalpyPort)
        .collect();
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("utility-test/UNIT-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &fixture.layout,
        weights: &fixture.weights,
        materials: StepMaterials {
            inflows: &inflows,
            outflows: &outflows,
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
fn fuel_header_partitions_each_real_supply_and_preserves_signed_enthalpy() {
    let fixture = Fixture::new(-10_000_000.0);
    let inputs = fixture.supply_inputs();
    for (requested, expected_j, served_ch4_mol, unused_ch4_mol) in [
        (5000, [-501, -500, 601], 5, 6),
        (13_000, [-700, 0, 300], 13, 3),
    ] {
        let kernel = fixture.header(requested);
        let run = kernel
            .evaluate_with_report(&fixture.layout, &inputs, &[])
            .unwrap();
        assert_eq!(run.products.report.status, FuelSupplyStatus::Met);
        assert_eq!(
            run.products.report.delivered_nanojoules,
            demand(requested).nanojoules
        );
        assert_eq!(run.output.heat_into_unit_j, 0);
        assert_eq!(run.output.shaft_work_by_unit_j, 0);
        assert_eq!(
            actual_nmol(&run.output.outlets[0], CH4),
            served_ch4_mol * 1_000_000_000
        );
        assert_eq!(
            actual_nmol(&run.output.outlets[2], CH4),
            unused_ch4_mol * 1_000_000_000
        );
        for (stream, joules) in run.output.outlets.iter().zip(expected_j) {
            assert_eq!(stream.flow_enthalpy_on(reference()).unwrap(), joules);
        }
        assert!(run.output.apportionment_receipts.len() >= 2);
        assert_eq!(
            audit(&fixture, &kernel, &inputs, &run.output)
                .unwrap()
                .energy()
                .residual_j,
            0
        );
        assert_eq!(
            kernel.evaluate(&fixture.layout, &inputs, &[]).unwrap(),
            run.output
        );
    }
}

#[test]
fn supply_shortage_and_zero_demand_remain_explicit_conservative_outcomes() {
    let fixture = Fixture::new(-10_000_000.0);
    let inputs = fixture.supply_inputs();
    let kernel = fixture.header(20_000);
    let run = kernel
        .evaluate_with_report(&fixture.layout, &inputs, &[])
        .unwrap();
    assert_eq!(
        run.products.report.status,
        FuelSupplyStatus::InsufficientSupply
    );
    assert_eq!(
        run.products.report.unserved_nanojoules,
        demand(4000).nanojoules
    );
    assert_eq!(actual_nmol(&run.output.outlets[0], CH4), 16_000_000_000);
    assert_eq!(actual_nmol(&run.output.outlets[0], N2), 10_000_000_000);
    for empty in &run.output.outlets[1..] {
        assert!(empty.inventory.rows().is_empty());
        assert_eq!(empty.flow_enthalpy_on(reference()).unwrap(), 0);
    }
    audit(&fixture, &kernel, &inputs, &run.output).unwrap();

    let kernel = fixture.header(0);
    let run = kernel
        .evaluate_with_report(&fixture.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.products.report.status, FuelSupplyStatus::NoDemand);
    assert!(run.output.outlets[0].inventory.rows().is_empty());
    assert_eq!(run.output.outlets[1], inputs[0]);
    assert_eq!(run.output.outlets[2], inputs[1]);
    audit(&fixture, &kernel, &inputs, &run.output).unwrap();
}

#[test]
fn material_grain_endpoints_never_send_energy_to_an_empty_surplus() {
    let fixture = Fixture::new(-10_000_000.0);
    let inputs = [fixture.raw(&[(CH4, 1, 0)], -101), fixture.raw(&[], 0)];
    let mut tiny = demand(0);
    tiny.nanojoules = 1;
    let kernel = FuelGasKernel::new(
        &fixture.layout,
        source(),
        FuelGasCard::new(&fixture.layout, fuel_spec()).unwrap(),
        tiny,
    )
    .unwrap();
    let run = kernel
        .evaluate_with_report(&fixture.layout, &inputs, &[])
        .unwrap();
    assert!(run.products.report.primary.selected_parts < run.products.report.primary.denominator);
    assert_eq!(run.products.report.primary.drawn_nmol, 1000);
    assert_eq!(run.output.outlets[0], inputs[0]);
    assert_eq!(run.output.outlets[1], inputs[1]);
    assert_eq!(run.output.outlets[2], inputs[1]);
    assert!(run.products.report.excess_nanojoules > 0);
    audit(&fixture, &kernel, &inputs, &run.output).unwrap();

    // A carried species is apportioned at actual nanomole grain. It keeps a
    // real partial draw and a real residual instead of receiving the empty-leg
    // normalization used for the whole-micromole case above.
    let carried = [fixture.raw(&[(CH4, 1, -1)], -101), fixture.raw(&[], 0)];
    let run = kernel
        .evaluate_with_report(&fixture.layout, &carried, &[])
        .unwrap();
    assert_eq!(actual_nmol(&run.output.outlets[0], CH4), 10);
    assert_eq!(actual_nmol(&run.output.outlets[1], CH4), 989);
    assert_eq!(
        run.output.outlets[0].flow_enthalpy_on(reference()).unwrap(),
        -1
    );
    assert_eq!(
        run.output.outlets[1].flow_enthalpy_on(reference()).unwrap(),
        -100
    );
    audit(&fixture, &kernel, &carried, &run.output).unwrap();
}

#[test]
fn combustion_replays_both_actual_inlets_and_credits_formation_heat_once() {
    let fixture = Fixture::new(-10_000_000.0);
    let kernel = fixture.burner(operation());
    let inputs = fixture.combustion_inputs(7);
    let run = kernel
        .evaluate_with_report(&fixture.layout, &inputs, &[])
        .unwrap();
    let flue = &run.output.outlets[0];
    assert_eq!(actual_nmol(flue, CH4), 0);
    assert_eq!(actual_nmol(flue, H2S), 0);
    assert_eq!(actual_nmol(flue, O2), 0);
    assert_eq!(actual_nmol(flue, CO2), 2_000_000_000);
    assert_eq!(actual_nmol(flue, WATER), 6_000_000_000);
    assert_eq!(actual_nmol(flue, SO2), 2_000_000_000);
    assert_eq!(actual_nmol(flue, N2), 28_000_000_000);
    assert_eq!(run.products.report.oxygen_consumed_nmol, 7_000_000_000);
    assert!(!run.products.report.oxygen_limited);
    // Synthetic fuel offsets total -100 kJ. Exhaust products total -3240 kJ.
    assert_eq!(run.output.heat_into_unit_j, -3_140_000);
    assert_eq!(
        run.output.reaction_extents,
        vec![
            (CH4.0, ReactionExtent(2_000_000)),
            (H2S.0, ReactionExtent(1_000_000))
        ]
    );
    assert!(matches!(
        kernel.molecular_model(&run.output),
        MolecularModel::Reactions { .. }
    ));
    assert_eq!(
        audit(&fixture, &kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    assert_eq!(
        kernel.evaluate(&fixture.layout, &inputs, &[]).unwrap(),
        run.output
    );
}

#[test]
fn oxygen_shortage_retains_real_unburned_carbon_and_sulfur() {
    let fixture = Fixture::new(-10_000_000.0);
    let kernel = fixture.burner(operation());
    let inputs = fixture.combustion_inputs(1);
    let run = kernel
        .evaluate_with_report(&fixture.layout, &inputs, &[])
        .unwrap();
    assert!(run.products.report.oxygen_limited);
    assert_eq!(run.products.report.oxygen_consumed_nmol, 1_000_000_000);
    assert_eq!(run.products.report.residual_carbon_nmol, 1_500_000_000);
    assert_eq!(run.products.report.residual_sulfur_nmol, 2_000_000_000);
    let flue = &run.output.outlets[0];
    assert_eq!(actual_nmol(flue, CH4), 1_500_000_000);
    assert_eq!(actual_nmol(flue, H2S), 2_000_000_000);
    assert_eq!(actual_nmol(flue, CO2), 500_000_000);
    assert_eq!(actual_nmol(flue, SO2), 0);
    assert_eq!(run.output.heat_into_unit_j, -392_000);
    audit(&fixture, &kernel, &inputs, &run.output).unwrap();

    let no_oxygen = fixture.combustion_inputs(0);
    let run = kernel
        .evaluate_with_report(&fixture.layout, &no_oxygen, &[])
        .unwrap();
    assert!(run.products.report.oxygen_limited);
    assert_eq!(run.output.outlets[0], no_oxygen[0]);
    assert_eq!(run.output.heat_into_unit_j, 0);
    audit(&fixture, &kernel, &no_oxygen, &run.output).unwrap();
}

#[test]
fn required_combustion_heat_obeys_exact_inclusive_limits_without_clipping() {
    let fixture = Fixture::new(-10_000_000.0);
    let inputs = fixture.combustion_inputs(7);
    let mut op = operation();
    op.heat_duty_j = [-3_140_000, -3_140_000];
    let kernel = fixture.burner(op);
    let output = kernel.evaluate(&fixture.layout, &inputs, &[]).unwrap();
    audit(&fixture, &kernel, &inputs, &output).unwrap();

    op.heat_duty_j = [-3_139_999, 0];
    let error = fixture
        .burner(op)
        .evaluate(&fixture.layout, &inputs, &[])
        .unwrap_err();
    assert_eq!(
        error,
        UtilitiesKernelError::DutyOutsideRange {
            required_j: -3_140_000,
            allowed_j: [-3_139_999, 0],
        }
    );
    assert_eq!(error.refusal_code(), Some(106));
}

#[test]
fn references_conventions_and_empty_energy_cannot_cross_utility_boundaries() {
    let fixture = Fixture::new(-10_000_000.0);
    let wrong_reference = EnthalpyReferenceId(Digest32::of("utility-test", b"other-reference"));
    let header = FuelGasCard::new(&fixture.layout, fuel_spec()).unwrap();
    let mut wrong_demand = demand(1000);
    wrong_demand.convention = HeatingValueConvention::Higher;
    let error = FuelGasKernel::new(&fixture.layout, source(), header.clone(), wrong_demand)
        .err()
        .unwrap();
    assert_eq!(
        error,
        UtilitiesKernelError::FuelGas(FuelGasError::ConventionMismatch {
            expected: HeatingValueConvention::Lower,
            actual: HeatingValueConvention::Higher,
        })
    );
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));

    wrong_demand = demand(1000);
    wrong_demand.reference = wrong_reference;
    assert_eq!(
        FuelGasKernel::new(&fixture.layout, source(), header, wrong_demand)
            .err()
            .unwrap()
            .refusal_code(),
        Some(924)
    );

    let wrong_source = EnergyCard::new(source().unit_card().clone(), wrong_reference, 0).unwrap();
    assert_eq!(
        CombustionKernel::new(
            &fixture.layout,
            wrong_source,
            fixture.reactor(100, None),
            &fixture.weights,
            &fixture.caloric,
            operation(),
        )
        .err()
        .unwrap()
        .refusal_code(),
        Some(924)
    );

    let header = fixture.header(1000);
    let burner = fixture.burner(operation());
    let kernels: [&dyn UnitKernel<Error = UtilitiesKernelError>; 2] = [&header, &burner];
    for kernel in kernels {
        for port in 0..2 {
            let mut inputs = [fixture.raw(&[], 0), fixture.raw(&[], 0)];
            inputs[port].enthalpy = total(wrong_reference, 0);
            let error = kernel.evaluate(&fixture.layout, &inputs, &[]).unwrap_err();
            assert_eq!(error.refusal_code(), Some(924));
            assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
            inputs[port].enthalpy = total(reference(), 1);
            assert_eq!(
                kernel.evaluate(&fixture.layout, &inputs, &[]).unwrap_err(),
                UtilitiesKernelError::Network(NetworkKernelError::EnergyOnEmptyInlet(port)),
            );
        }
    }
}

#[test]
fn card_identity_binds_dispatch_reaction_thermal_data_and_operating_limits() {
    let fixture = Fixture::new(-10_000_000.0);
    let header = fixture.header(5000);
    assert_ne!(header.spec(), fixture.header(5001).spec());
    let mut altered = fuel_spec();
    altered.heating_values_j_per_mol.insert(CH4, 1001);
    let changed = FuelGasKernel::new(
        &fixture.layout,
        source(),
        FuelGasCard::new(&fixture.layout, altered).unwrap(),
        demand(5000),
    )
    .unwrap();
    assert_ne!(header.spec(), changed.spec());

    let burner = fixture.burner(operation());
    let mut op = operation();
    op.temperature_k += 1.0;
    assert_ne!(burner.spec(), fixture.burner(op).spec());
    op = operation();
    op.heat_duty_j[0] += 1;
    assert_ne!(burner.spec(), fixture.burner(op).spec());
    let changed_target = CombustionKernel::new(
        &fixture.layout,
        source(),
        fixture.reactor(98, None),
        &fixture.weights,
        &fixture.caloric,
        operation(),
    )
    .unwrap();
    assert_ne!(burner.spec(), changed_target.spec());
    let changed_thermal = Fixture::new(-9_999_999.0);
    assert_ne!(burner.spec(), changed_thermal.burner(operation()).spec());

    let mismatched = EnergyCard::new(
        UnitCardRef {
            id: source().unit_card().id.clone(),
            digest: Digest32::of("utility-source", b"another-card"),
        },
        reference(),
        0,
    )
    .unwrap();
    let error = CombustionKernel::new(
        &fixture.layout,
        mismatched,
        fixture.reactor(100, None),
        &fixture.weights,
        &fixture.caloric,
        operation(),
    )
    .err()
    .unwrap();
    assert_eq!(error, UtilitiesKernelError::SourceCardMismatch);
}

#[test]
fn independent_audit_rejects_lost_makeup_missing_exhaust_and_forged_heat_or_extent() {
    let fixture = Fixture::new(-10_000_000.0);
    let header = fixture.header(5000);
    let supply = fixture.supply_inputs();
    let output = header.evaluate(&fixture.layout, &supply, &[]).unwrap();
    let mut lost_makeup = output.clone();
    lost_makeup.outlets.pop();
    assert!(audit(&fixture, &header, &supply, &lost_makeup).is_err());
    let mut invented_heat = output;
    invented_heat.heat_into_unit_j = 1;
    assert_eq!(
        audit(&fixture, &header, &supply, &invented_heat)
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );

    let burner = fixture.burner(operation());
    let inputs = fixture.combustion_inputs(7);
    let output = burner.evaluate(&fixture.layout, &inputs, &[]).unwrap();
    let mut lost_sulfur = output.clone();
    lost_sulfur.outlets[0].inventory = StreamInventory::new(
        &fixture.layout,
        output.outlets[0]
            .inventory
            .rows()
            .iter()
            .filter(|(component, _)| **component != SO2)
            .map(|(&component, &amount)| (component, amount)),
        [],
    )
    .unwrap();
    assert!(audit(&fixture, &burner, &inputs, &lost_sulfur).is_err());
    let mut forged_extent = output.clone();
    forged_extent.reaction_extents[0].1 = ReactionExtent(0);
    assert!(audit(&fixture, &burner, &inputs, &forged_extent).is_err());
    let mut lost_heat = output;
    lost_heat.heat_into_unit_j = 0;
    assert_eq!(
        audit(&fixture, &burner, &inputs, &lost_heat)
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );
}

#[test]
fn native_supply_and_combustion_capacity_limits_pass_through_unchanged() {
    let fixture = Fixture::new(-10_000_000.0);
    let supply = fixture.supply_inputs();
    for (which, actual) in [
        (FuelSupply::Primary, 20_000_000_000),
        (FuelSupply::Makeup, 6_000_000_000),
    ] {
        let mut specification = fuel_spec();
        match which {
            FuelSupply::Primary => specification.maximum_primary_nmol = Some(actual - 1),
            FuelSupply::Makeup => specification.maximum_makeup_nmol = Some(actual - 1),
        }
        let kernel = FuelGasKernel::new(
            &fixture.layout,
            source(),
            FuelGasCard::new(&fixture.layout, specification).unwrap(),
            demand(1000),
        )
        .unwrap();
        let error = kernel.evaluate(&fixture.layout, &supply, &[]).unwrap_err();
        assert_eq!(
            error,
            UtilitiesKernelError::FuelGas(FuelGasError::CapacityExceeded {
                supply: which,
                actual_nmol: actual,
                maximum_nmol: actual - 1,
            })
        );
        assert_eq!(error.refusal_code(), Some(111));
        assert_eq!(error.raised_by(), "forl-unitops");
    }

    let inputs = fixture.combustion_inputs(7);
    let actual = 39_000_000_000;
    for maximum in [actual, actual - 1] {
        let kernel = CombustionKernel::new(
            &fixture.layout,
            source(),
            fixture.reactor(100, Some(maximum)),
            &fixture.weights,
            &fixture.caloric,
            operation(),
        )
        .unwrap();
        let output = kernel.evaluate(&fixture.layout, &inputs, &[]);
        if maximum == actual {
            audit(&fixture, &kernel, &inputs, &output.unwrap()).unwrap();
        } else {
            let error = output.unwrap_err();
            assert_eq!(
                error,
                UtilitiesKernelError::Combustion(CombustionError::CapacityExceeded {
                    actual_nmol: actual,
                    maximum_nmol: maximum,
                })
            );
            assert_eq!(error.refusal_code(), Some(111));
        }
    }
    let mut op = operation();
    op.temperature_k = 601.0;
    let error = CombustionKernel::new(
        &fixture.layout,
        source(),
        fixture.reactor(100, None),
        &fixture.weights,
        &fixture.caloric,
        op,
    )
    .err()
    .unwrap();
    assert_eq!(
        error,
        UtilitiesKernelError::Combustion(CombustionError::OutsideDomain)
    );
}
