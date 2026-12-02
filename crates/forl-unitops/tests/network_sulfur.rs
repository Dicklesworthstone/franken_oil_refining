//! Independent molecular/energy checks with explicitly synthetic caloric data.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::sulfur::{
    ClausKernel, ClausOperation, OxidationKernel, OxidationOperation, SulfurKernelError,
    TgtuKernel, TgtuOperation,
};
use forl_unitops::network::*;
use forl_unitops::oxidation::{
    OxidationCard, OxidationDomain, OxidationFuel, OxidationSpecies, OxidationTarget,
};
use forl_unitops::sru::{ClausStageCard, ClausTrainCard, SruSpecies};
use forl_unitops::tgtu::{TgtuCard, TgtuDomain, TgtuReaction, TgtuSpecies, TgtuTarget};
use std::collections::BTreeMap;

const H2S: ComponentIx = ComponentIx(0);
const SO2: ComponentIx = ComponentIx(1);
const S: ComponentIx = ComponentIx(2);
const O2: ComponentIx = ComponentIx(3);
const WATER: ComponentIx = ComponentIx(4);
const H2: ComponentIx = ComponentIx(5);
const CO: ComponentIx = ComponentIx(6);
const CO2: ComponentIx = ComponentIx(7);
const CH4: ComponentIx = ComponentIx(8);
const N2: ComponentIx = ComponentIx(9);
const NH3: ComponentIx = ComponentIx(10);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("sulfur-network-test", b"synthetic-datum"))
}

fn source(family: &str) -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse(&format!("card:{family}:l1:network-test@0.1.0")).unwrap(),
        digest: Digest32::of("sulfur-network-test-source", family.as_bytes()),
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

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new(so2_datum_j_per_kg: f64) -> Self {
        let molecule = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("sulfur-network-layout", b"v1"),
            },
            vec![
                (H2S, molecule("H2S", vec![(1, 2), (16, 1)])),
                (SO2, molecule("SO2", vec![(8, 2), (16, 1)])),
                (S, molecule("S", vec![(16, 1)])),
                (O2, molecule("O2", vec![(8, 2)])),
                (WATER, molecule("H2O", vec![(1, 2), (8, 1)])),
                (H2, molecule("H2", vec![(1, 2)])),
                (CO, molecule("CO", vec![(6, 1), (8, 1)])),
                (CO2, molecule("CO2", vec![(6, 1), (8, 2)])),
                (CH4, molecule("CH4", vec![(1, 4), (6, 1)])),
                (N2, molecule("N2", vec![(7, 2)])),
                (NH3, molecule("NH3", vec![(1, 3), (7, 1)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("sulfur-network-weights", b"integers"),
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
                .map(|(ix, _)| {
                    (
                        *ix,
                        CaloricCard::new(
                            reference(),
                            CaloricCoefficients {
                                reference_temperature_k: 300.0,
                                liquid_reference_j_per_kg: if *ix == SO2 {
                                    so2_datum_j_per_kg
                                } else {
                                    0.0
                                },
                                vaporization_at_reference_j_per_kg: if *ix == S {
                                    100_000.0
                                } else {
                                    0.0
                                },
                                liquid_cp_j_per_kg_k: 1000.0,
                                vapor_cp_j_per_kg_k: 1000.0,
                            },
                            CaloricDomain {
                                minimum_temperature_k: 250.0,
                                maximum_temperature_k: 2000.0,
                                minimum_pressure_pa: 100_000.0,
                                maximum_pressure_pa: 1_000_000.0,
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

    fn stream(&self, rows: &[(ComponentIx, i64)], temperature_k: f64) -> ProcessStream {
        let inventory = StreamInventory::new(
            &self.layout,
            rows.iter().map(|&(ix, umol)| {
                (
                    ix,
                    MaterialAmount::Species {
                        umol,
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
                temperature_k,
                100_000.0,
                CaloricPhase::Vapor,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    fn oxidizer(&self, operation: OxidationOperation) -> OxidationKernel<'_> {
        let reactor = OxidationCard::new(
            source("oxidation"),
            &self.layout,
            OxidationSpecies {
                hydrogen_sulfide: H2S,
                sulfur_dioxide: SO2,
                sulfur: S,
                oxygen: O2,
                water: WATER,
                hydrogen: H2,
                carbon_monoxide: CO,
                carbon_dioxide: CO2,
                methane: CH4,
                nitrogen: N2,
                ammonia: Some(NH3),
            },
            [],
            [
                OxidationFuel::Ammonia,
                OxidationFuel::HydrogenSulfide,
                OxidationFuel::Sulfur,
                OxidationFuel::Hydrogen,
                OxidationFuel::CarbonMonoxide,
                OxidationFuel::Methane,
            ]
            .into_iter()
            .map(|fuel| OxidationTarget {
                fuel,
                numerator: 1,
                denominator: 1,
            })
            .collect(),
            OxidationDomain {
                temperature_k: [250.0, 2000.0],
                ammonia_destruction_temperature_k: 1523.15,
                maximum_feed_nmol: None,
            },
        )
        .unwrap();
        OxidationKernel::new(
            &self.layout,
            EnergyCard::new(source("oxidation"), reference(), 0).unwrap(),
            reactor,
            &self.weights,
            &self.caloric,
            operation,
        )
        .unwrap()
    }

    fn claus(&self, operation: ClausOperation) -> ClausKernel<'_> {
        let reactor = ClausTrainCard::new(
            source("sru"),
            &self.layout,
            SruSpecies {
                hydrogen_sulfide: H2S,
                sulfur_dioxide: SO2,
                water: WATER,
                elemental_sulfur: S,
            },
            [O2, H2, CO, CO2, CH4, N2, NH3],
            vec![ClausStageCard {
                temperature_k: 600.0,
                maximum_conversion: 1.0,
                ratio_penalty: 0.0,
                sulfur_dew_point_k: 400.0,
                dew_margin_k: 20.0,
            }],
            10_000_000_000,
        )
        .unwrap();
        ClausKernel::new(
            &self.layout,
            EnergyCard::new(source("sru"), reference(), 0).unwrap(),
            reactor,
            &self.weights,
            &self.caloric,
            operation,
        )
        .unwrap()
    }
}

fn oxidation_operation() -> OxidationOperation {
    OxidationOperation {
        temperature_k: 1600.0,
        pressure_pa: 100_000.0,
        heat_duty_j: [-10_000_000, 10_000_000],
    }
}

fn claus_operation() -> ClausOperation {
    ClausOperation {
        tail_gas_temperature_k: 600.0,
        sulfur_temperature_k: 400.0,
        pressure_pa: 100_000.0,
        heat_duty_j: [-10_000_000, 10_000_000],
    }
}

fn audit(
    fixture: &Fixture,
    kernel: &dyn UnitKernel<Error = SulfurKernelError>,
    inlet: &ProcessStream,
    output: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
    let material: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
    let inlet_energy: [&dyn FlowEnthalpyPort; 1] = [inlet];
    let outlet_energy: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("sulfur-test/UNIT-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &fixture.layout,
        weights: &fixture.weights,
        materials: StepMaterials {
            inflows: std::slice::from_ref(&inlet.inventory),
            outflows: &material,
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
fn oxidation_uses_the_common_formation_datum_once_and_replays_real_oxygen() {
    let fixture = Fixture::new(-1_000_000.0);
    let kernel = fixture.oxidizer(oxidation_operation());
    let feed = fixture.stream(&[(H2S, 2_000_000), (O2, 3_000_000)], 1600.0);
    let run = kernel
        .evaluate_with_report(&fixture.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    // Two mol SO2 = 0.128 kg at the artificial -1 MJ/kg datum. Equal cp
    // and conserved mass make sensible enthalpy cancel at equal temperatures.
    assert_eq!(run.output.heat_into_unit_j, -128_000);
    assert_eq!(run.output.reaction_extents[0].1.0, 1_000_000);
    assert_eq!(
        audit(&fixture, &kernel, &feed, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    assert!(matches!(
        kernel.molecular_model(&run.output),
        MolecularModel::Reactions { .. }
    ));
    assert!(run.output.sinks.is_empty());
    assert_eq!(
        kernel.evaluate(&fixture.layout, &[feed], &[]).unwrap(),
        run.output
    );
}

#[test]
fn claus_condensed_sulfur_has_its_own_caloric_outlet_and_exact_cooling_duty() {
    let fixture = Fixture::new(0.0);
    let kernel = fixture.claus(claus_operation());
    let feed = fixture.stream(&[(H2S, 2_000_000), (SO2, 1_000_000)], 600.0);
    let run = kernel
        .evaluate_with_report(&fixture.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    // Three mol S = 0.096 kg cools by 200 K at 1000 J/(kg K).
    // All formation offsets are zero in this separate synthetic fixture.
    assert_eq!(run.output.heat_into_unit_j, -19_200);
    assert_eq!(run.output.reaction_extents[0].1.0, 1_000_000);
    assert_eq!(
        run.output.outlets[1].inventory.rows()[&S],
        MaterialAmount::Species {
            umol: 3_000_000,
            carry_nmol: 0
        }
    );
    assert_eq!(run.output.outlets[1].inventory.rows().len(), 1);
    assert!(!run.output.apportionment_receipts.is_empty());
    assert_eq!(
        audit(&fixture, &kernel, &feed, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn utility_limits_admit_the_boundary_and_never_change_required_heat() {
    let fixture = Fixture::new(-1_000_000.0);
    let feed = fixture.stream(&[(H2S, 2_000_000), (O2, 3_000_000)], 1600.0);
    let mut operation = oxidation_operation();
    operation.heat_duty_j = [-127_999, 0];
    let error = fixture
        .oxidizer(operation)
        .evaluate(&fixture.layout, std::slice::from_ref(&feed), &[])
        .unwrap_err();
    assert_eq!(
        error,
        SulfurKernelError::DutyOutsideRange {
            required_j: -128_000,
            allowed_j: [-127_999, 0],
        }
    );
    operation.heat_duty_j = [-128_000, -128_000];
    let kernel = fixture.oxidizer(operation);
    let output = kernel
        .evaluate(&fixture.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    audit(&fixture, &kernel, &feed, &output).unwrap();
}

#[test]
fn sulfur_adapters_reject_wrong_references_and_phantom_inlet_energy() {
    let fixture = Fixture::new(0.0);
    let oxidation = fixture.oxidizer(oxidation_operation());
    let claus = fixture.claus(claus_operation());
    let tail_gas = tgtu(&fixture, tgtu_operation());
    let kernels: [&dyn UnitKernel<Error = SulfurKernelError>; 3] = [&oxidation, &claus, &tail_gas];
    for kernel in kernels {
        let mut empty = fixture.stream(&[], 300.0);
        empty.enthalpy = total(
            EnthalpyReferenceId(Digest32::of("wrong", b"sulfur-reference")),
            0,
        );
        let error = kernel
            .evaluate(&fixture.layout, std::slice::from_ref(&empty), &[])
            .unwrap_err();
        assert_eq!(error.refusal_code(), Some(924));
        assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
        empty.enthalpy = total(reference(), 1);
        assert_eq!(
            kernel
                .evaluate(&fixture.layout, std::slice::from_ref(&empty), &[])
                .unwrap_err()
                .refusal_code(),
            Some(103)
        );
        empty.enthalpy = total(reference(), 0);
        let output = kernel
            .evaluate(&fixture.layout, std::slice::from_ref(&empty), &[])
            .unwrap();
        assert_eq!(output.heat_into_unit_j, 0);
        audit(&fixture, kernel, &empty, &output).unwrap();
    }
}

#[test]
fn independent_audit_detects_lost_sulfur_forged_extents_and_forged_heat() {
    let fixture = Fixture::new(0.0);
    let kernel = fixture.claus(claus_operation());
    let feed = fixture.stream(&[(H2S, 2_000_000), (SO2, 1_000_000)], 600.0);
    let honest = kernel
        .evaluate(&fixture.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    let mut lost = honest.clone();
    lost.outlets[1].inventory = fixture.stream(&[(S, 2_999_999)], 400.0).inventory;
    assert!(audit(&fixture, &kernel, &feed, &lost).is_err());
    let mut wrong_extent = honest.clone();
    wrong_extent.reaction_extents[0].1.0 -= 1;
    assert!(audit(&fixture, &kernel, &feed, &wrong_extent).is_err());
    let mut wrong_heat = honest;
    wrong_heat.heat_into_unit_j += 1;
    assert_eq!(
        audit(&fixture, &kernel, &feed, &wrong_heat)
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );
}

#[test]
fn derived_cards_bind_outlet_temperatures_limits_and_caloric_characterization() {
    let fixture = Fixture::new(0.0);
    let mut operation = claus_operation();
    let original = fixture.claus(operation).spec().card.unit_card().digest;
    operation.sulfur_temperature_k += 1.0;
    assert_ne!(
        fixture.claus(operation).spec().card.unit_card().digest,
        original
    );
    operation = claus_operation();
    operation.heat_duty_j[0] -= 1;
    assert_ne!(
        fixture.claus(operation).spec().card.unit_card().digest,
        original
    );
    let changed = Fixture::new(1.0);
    assert_ne!(
        changed
            .claus(claus_operation())
            .spec()
            .card
            .unit_card()
            .digest,
        original
    );
    assert_ne!(original, source("sru").digest);
}

fn tgtu_operation() -> TgtuOperation {
    TgtuOperation {
        temperature_k: 600.0,
        pressure_pa: 100_000.0,
        heat_duty_j: [-10_000_000, 10_000_000],
    }
}

fn tgtu(fixture: &Fixture, operation: TgtuOperation) -> TgtuKernel<'_> {
    let reactor = TgtuCard::new(
        source("tgtu"),
        &fixture.layout,
        TgtuSpecies {
            hydrogen_sulfide: H2S,
            sulfur_dioxide: SO2,
            sulfur: S,
            hydrogen: H2,
            water: WATER,
            carbon_dioxide: CO2,
            carbonyl_sulfide: None,
            carbon_disulfide: None,
        },
        [O2, CO, CH4, N2, NH3],
        [
            TgtuReaction::SulfurDioxideHydrogenation,
            TgtuReaction::SulfurHydrogenation,
        ]
        .into_iter()
        .map(|reaction| TgtuTarget {
            reaction,
            numerator: 1,
            denominator: 1,
        })
        .collect(),
        TgtuDomain {
            temperature_k: [400.0, 900.0],
            maximum_feed_nmol: None,
        },
    )
    .unwrap();
    TgtuKernel::new(
        &fixture.layout,
        EnergyCard::new(source("tgtu"), reference(), 0).unwrap(),
        reactor,
        &fixture.weights,
        &fixture.caloric,
        operation,
    )
    .unwrap()
}

#[test]
fn tgtu_consumes_real_hydrogen_and_replays_both_reaction_columns() {
    let fixture = Fixture::new(-1_000_000.0);
    let kernel = tgtu(&fixture, tgtu_operation());
    let feed = fixture.stream(
        &[
            (SO2, 1_000_000),
            (S, 500_000),
            (H2, 3_250_000),
            (N2, 1_000_000),
        ],
        600.0,
    );
    let run = kernel
        .evaluate_with_report(&fixture.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    let amount = |ix| match run.output.outlets[0].inventory.rows().get(&ix) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("expected defined species"),
    };
    assert_eq!(amount(H2S), 1_250_000_000);
    assert_eq!(amount(WATER), 2_000_000_000);
    assert_eq!(amount(S), 250_000_000);
    assert_eq!(amount(SO2), 0);
    assert_eq!(amount(H2), 0);
    assert_eq!(amount(N2), 1_000_000_000);
    assert!(run.products.report.hydrogen_limited);
    // Removing one mol SO2's -64 kJ formation offset adds 64 kJ.
    // Consuming 0.25 mol vapor sulfur removes 0.008 kg * 100 kJ/kg.
    // Conserved mass at equal temperature cancels the common sensible term.
    assert_eq!(run.output.heat_into_unit_j, 63_200);
    let receipt = audit(&fixture, &kernel, &feed, &run.output).unwrap();
    assert_eq!(receipt.energy().residual_j, 0);
    assert_eq!(
        kernel.evaluate(&fixture.layout, &[feed], &[]).unwrap(),
        run.output
    );
}

#[test]
fn tgtu_audit_rejects_forged_conversion_and_heat_and_limits_are_live() {
    let fixture = Fixture::new(-1_000_000.0);
    let feed = fixture.stream(&[(SO2, 1_000_000), (H2, 3_000_000)], 600.0);
    let kernel = tgtu(&fixture, tgtu_operation());
    let output = kernel
        .evaluate(&fixture.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    assert_eq!(output.heat_into_unit_j, 64_000);
    audit(&fixture, &kernel, &feed, &output).unwrap();
    let mut forged = output.clone();
    forged.reaction_extents[0].1.0 -= 1;
    assert!(audit(&fixture, &kernel, &feed, &forged).is_err());
    forged = output;
    forged.heat_into_unit_j += 1;
    assert_eq!(
        audit(&fixture, &kernel, &feed, &forged)
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );
    let mut operation = tgtu_operation();
    operation.heat_duty_j = [0, 63_999];
    let error = tgtu(&fixture, operation)
        .evaluate(&fixture.layout, std::slice::from_ref(&feed), &[])
        .unwrap_err();
    assert_eq!(
        error,
        SulfurKernelError::DutyOutsideRange {
            required_j: 64_000,
            allowed_j: [0, 63_999]
        }
    );
    operation.heat_duty_j = [64_000, 64_000];
    let bounded = tgtu(&fixture, operation);
    let output = bounded
        .evaluate(&fixture.layout, std::slice::from_ref(&feed), &[])
        .unwrap();
    audit(&fixture, &bounded, &feed, &output).unwrap();
}

#[test]
fn tgtu_card_identity_binds_thermal_settings_and_caloric_data() {
    let fixture = Fixture::new(0.0);
    let operation = tgtu_operation();
    let original = tgtu(&fixture, operation).spec().card.unit_card().digest;
    let changed = TgtuOperation {
        temperature_k: 601.0,
        ..operation
    };
    assert_ne!(
        original,
        tgtu(&fixture, changed).spec().card.unit_card().digest
    );
    let changed = TgtuOperation {
        heat_duty_j: [-1, 1],
        ..operation
    };
    assert_ne!(
        original,
        tgtu(&fixture, changed).spec().card.unit_card().digest
    );
    let other = Fixture::new(1.0);
    assert_ne!(
        original,
        tgtu(&other, operation).spec().card.unit_card().digest
    );
}
