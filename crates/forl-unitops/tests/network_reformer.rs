//! Focused adapter regressions over explicit synthetic C7 chemistry.
//! The caloric offsets below are independent accounting witnesses, not
//! calibrated reformer heats or a qualification claim.
#[path = "support/reformer.rs"]
mod chemistry;

use chemistry as chem;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_thermo_bridge::solid::{SolidCaloricCard, SolidCaloricCoefficients};
use forl_unitops::network::reformer::{
    ReformerKernel, ReformerKernelError, ReformerOperation, ReformerRouting,
};
use forl_unitops::network::*;
use forl_unitops::reformer::{
    CatalystStage, EndOfRunReason, ReformerCard, ReformerConfig, ReformerError,
};
use std::collections::BTreeMap;

const PRESSURE_PA: f64 = 2_000_000.0;

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("network-reformer-reference", b"synthetic-v1"))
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

// Used only to construct deliberate reference/energy mutants. Physical fixture
// holdups are evaluated from actual material through the solid caloric owner.
fn stored(reference: EnthalpyReferenceId, joules: i64) -> StoredInternalEnergy {
    StoredInternalEnergy::from_total_enthalpy(total(reference, joules), 0).unwrap()
}

fn domain() -> CaloricDomain {
    CaloricDomain {
        minimum_temperature_k: 300.0,
        maximum_temperature_k: 900.0,
        minimum_pressure_pa: 100_000.0,
        maximum_pressure_pa: 3_000_000.0,
    }
}

fn caloric(layout: &ComponentLayout, reference: EnthalpyReferenceId) -> CaloricPackage {
    let components = layout
        .slots()
        .iter()
        .map(|(component, _)| {
            let card = CaloricCard::new(
                reference,
                CaloricCoefficients {
                    reference_temperature_k: 500.0,
                    liquid_reference_j_per_kg: if *component == chem::A {
                        1_000_000.0
                    } else {
                        0.0
                    },
                    vaporization_at_reference_j_per_kg: 0.0,
                    liquid_cp_j_per_kg_k: 1_000.0,
                    vapor_cp_j_per_kg_k: 1_000.0,
                },
                domain(),
            )
            .unwrap();
            (*component, card)
        })
        .collect();
    CaloricPackage::new(layout, reference, components, BTreeMap::new()).unwrap()
}

fn solid(reference: EnthalpyReferenceId) -> SolidCaloricCard {
    SolidCaloricCard::new(
        reference,
        SolidCaloricCoefficients {
            reference_temperature_k: 500.0,
            reference_pressure_pa: 100_000.0,
            reference_enthalpy_j_per_kg: -200_000.0,
            heat_capacity_j_per_kg_k: 1_200.0,
            density_kg_per_m3: 1_000.0,
        },
        domain(),
    )
    .unwrap()
}

fn routing() -> ReformerRouting {
    ReformerRouting {
        gas_components: vec![chem::H2, chem::N2],
        lpg_components: vec![chem::PROPANE, chem::BUTANE],
    }
}

fn operation() -> ReformerOperation {
    ReformerOperation {
        ron_target: 100.0,
        pressure_pa: PRESSURE_PA,
        heat_duty_j: [-1_000_000, 1_000_000],
    }
}

// The shared chemistry fixture uses millimole feeds and 0.1 g of clean
// catalyst. These caloric witnesses use mole feeds, so scale both extensive
// catalyst limits by 1000 while preserving the same activity/WAIT ratios.
fn configuration() -> ReformerConfig {
    let mut config = chem::configuration();
    config.catalyst.clean_catalyst_mass_fg *= 1_000;
    config.catalyst.maximum_coke_mass_fg *= 1_000;
    config
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
    solid: SolidCaloricCard,
    inputs: Vec<ProcessStream>,
    opening: Vec<ProcessHoldup>,
}

impl Fixture {
    fn new() -> Self {
        let (layout, weights) = chem::context();
        let caloric = caloric(&layout, reference());
        let solid = solid(reference());
        let flow = |inventory: StreamInventory, phase| {
            let enthalpy = caloric
                .evaluate(&layout, &inventory, &weights, 600.0, PRESSURE_PA, phase)
                .unwrap()
                .enthalpy;
            ProcessStream {
                inventory,
                enthalpy,
            }
        };
        let inputs = vec![
            flow(
                chem::feed(&layout, 1_000_000, 1_000_000, 500_000),
                CaloricPhase::Liquid,
            ),
            flow(chem::gas(&layout, 1_000_000, 0), CaloricPhase::Vapor),
        ];
        // 0.05 mol C7H2 = 4.3 g of real opening coke, stored at 600 K.
        let inventory = StreamInventory::new(
            &layout,
            [(chem::COKE, chem::attributed(350_000, 100_000))],
            [],
        )
        .unwrap();
        let energy = solid
            .evaluate(&layout, &inventory, &weights, 600.0, PRESSURE_PA)
            .unwrap()
            .internal_energy;
        Self {
            layout,
            weights,
            caloric,
            solid,
            inputs,
            opening: vec![ProcessHoldup { inventory, energy }],
        }
    }

    fn admit(
        &self,
        reactor: ReformerCard,
        routing: ReformerRouting,
        operation: ReformerOperation,
    ) -> Result<ReformerKernel<'_>, ReformerKernelError> {
        ReformerKernel::new(
            &self.layout,
            EnergyCard::new(chem::source("v1"), reference(), 0).unwrap(),
            reactor,
            &self.weights,
            &self.caloric,
            self.solid,
            routing,
            operation,
        )
    }

    fn kernel(&self, operation: ReformerOperation) -> ReformerKernel<'_> {
        self.admit(
            chem::card(&self.layout, &self.weights, configuration()),
            routing(),
            operation,
        )
        .unwrap()
    }
}

// Independently present every material and energy leg to the balance owner.
// Omitting the real coke holdup from either side must not produce a receipt.
fn audit(
    f: &Fixture,
    kernel: &ReformerKernel<'_>,
    opening: &[ProcessHoldup],
    output: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
    let in_material: Vec<_> = f.inputs.iter().map(|s| s.inventory.clone()).collect();
    let out_material: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
    let before_material: Vec<_> = opening.iter().map(|s| s.inventory.clone()).collect();
    let after_material: Vec<_> = output
        .closing_holdup
        .iter()
        .map(|s| s.inventory.clone())
        .collect();
    let sink_material: Vec<_> = output.sinks.iter().map(|s| s.inventory.clone()).collect();
    let in_energy: Vec<&dyn FlowEnthalpyPort> = f
        .inputs
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    let out_energy: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    let before_energy: Vec<&dyn StoredEnergyPort> =
        opening.iter().map(|s| s as &dyn StoredEnergyPort).collect();
    let after_energy: Vec<&dyn StoredEnergyPort> = output
        .closing_holdup
        .iter()
        .map(|s| s as &dyn StoredEnergyPort)
        .collect();
    let sink_energy: Vec<&dyn FlowEnthalpyPort> = output
        .sinks
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("REF-TEST/REFORMER-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &f.layout,
        weights: &f.weights,
        materials: StepMaterials {
            inflows: &in_material,
            outflows: &out_material,
            holdup_before: &before_material,
            holdup_after: &after_material,
            sinks: &sink_material,
        },
        model: kernel.molecular_model(output),
        energy: EnergyStep {
            inlets: &in_energy,
            outlets: &out_energy,
            opening_holdup: &before_energy,
            closing_holdup: &after_energy,
            sinks: &sink_energy,
            heat_into_unit_j: output.heat_into_unit_j,
            shaft_work_by_unit_j: output.shaft_work_by_unit_j,
        },
    })
}

#[test]
fn real_coke_internal_energy_closes_the_independent_unit_audit() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let run = kernel
        .evaluate_with_report(&f.layout, &f.inputs, &f.opening)
        .unwrap();
    // This interval adds 4.3 g coke. Closing activity gives WAIT = 784.4 K.
    // The 224.4 g reformate includes 110.4 g aromatic at 1 MJ/kg.
    // The other fluid outlets are 7.1 g H2 and 10.2 g LPG. All fluid cp
    // values are 1 kJ/(kg K), anchored at 500 K; round each outlet once.
    assert!((run.products.report.closing_wait_k - 784.4).abs() < 1e-10);
    assert_eq!(
        run.products.report.opening_coke_mass_fg,
        4_300_000_000_000_000
    );
    assert_eq!(
        run.products.report.closing_coke_mass_fg,
        8_600_000_000_000_000
    );
    assert_eq!(
        run.output
            .outlets
            .iter()
            .map(|s| s.flow_enthalpy_on(reference()).unwrap())
            .collect::<Vec<_>>(),
        vec![174_219, 2_019, 2_901]
    );
    assert_eq!(f.opening[0].stored_energy_on(reference()).unwrap(), -344);
    // Closing coke U = -1720 + round(2935.008) - round(0.86) = 1214 J.
    // Its 17 J PV is absent from U, but present in the solid's H.
    assert_eq!(run.output.closing_holdup.len(), 1);
    assert_eq!(
        chem::component_atoms(&run.output.closing_holdup[0].inventory, chem::COKE),
        [700_000, 200_000, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        run.output.closing_holdup[0]
            .stored_energy_on(reference())
            .unwrap(),
        1_214
    );
    // Q = (174219 + 2019 + 2901) - (70400 + 200) + 1214 - (-344).
    assert_eq!(run.output.heat_into_unit_j, 110_097);
    assert_eq!(run.output.shaft_work_by_unit_j, 0);
    assert!(run.output.sinks.is_empty());
    assert_eq!(
        audit(&f, &kernel, &f.opening, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );

    let MolecularModel::AttributedReactions { card, extents } = kernel.molecular_model(&run.output)
    else {
        panic!("reformer must expose its actual admitted reaction extents");
    };
    assert_eq!(card.card(), kernel.spec().card.unit_card());
    assert_eq!(extents, &run.output.reaction_extents);

    let mut missing_coke = run.output.clone();
    missing_coke.closing_holdup[0].inventory = chem::empty(&f.layout);
    assert!(matches!(
        audit(&f, &kernel, &f.opening, &missing_coke),
        Err(UnitStepError::Molecular(_))
    ));
    let mut wrong_coke_u = run.output.clone();
    wrong_coke_u.closing_holdup[0].energy = stored(reference(), 1_215);
    assert!(matches!(
        audit(&f, &kernel, &f.opening, &wrong_coke_u),
        Err(UnitStepError::Energy(_))
    ));
}

#[test]
fn actual_opening_u_changes_required_heat_without_rewriting_coke_material() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let baseline = kernel
        .evaluate_with_report(&f.layout, &f.inputs, &f.opening)
        .unwrap();
    let actual = f
        .solid
        .evaluate(
            &f.layout,
            &f.opening[0].inventory,
            &f.weights,
            600.0,
            PRESSURE_PA,
        )
        .unwrap();
    let mut warmer = f.opening.clone();
    warmer[0].energy = StoredInternalEnergy::from_total_enthalpy(
        actual.enthalpy.add_heat(137).unwrap(),
        actual.pressure_volume_j,
    )
    .unwrap();
    let changed = kernel
        .evaluate_with_report(&f.layout, &f.inputs, &warmer)
        .unwrap();
    assert_eq!(warmer[0].inventory, f.opening[0].inventory);
    assert_eq!(warmer[0].stored_energy_on(reference()).unwrap(), -207);
    assert_eq!(changed.output.outlets, baseline.output.outlets);
    assert_eq!(
        changed.output.closing_holdup,
        baseline.output.closing_holdup
    );
    assert_eq!(
        changed.output.reaction_extents,
        baseline.output.reaction_extents
    );
    assert_eq!(changed.output.heat_into_unit_j, 109_960);
    assert_eq!(
        changed.output.heat_into_unit_j,
        baseline.output.heat_into_unit_j - 137
    );
    assert_eq!(
        audit(&f, &kernel, &warmer, &changed.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    // Using the old heat after the hotter opening state is independently false.
    let mut stale_heat = changed.output.clone();
    stale_heat.heat_into_unit_j = baseline.output.heat_into_unit_j;
    assert!(matches!(
        audit(&f, &kernel, &warmer, &stale_heat),
        Err(UnitStepError::Energy(_))
    ));
}

#[test]
fn foreign_caloric_inlet_and_stored_references_are_not_silently_rebased() {
    let f = Fixture::new();
    let foreign = EnthalpyReferenceId(Digest32::of("network-reformer-reference", b"foreign"));
    let foreign_caloric = caloric(&f.layout, foreign);
    for (fluid, coke) in [(&foreign_caloric, f.solid), (&f.caloric, solid(foreign))] {
        let error = ReformerKernel::new(
            &f.layout,
            EnergyCard::new(chem::source("v1"), reference(), 0).unwrap(),
            chem::card(&f.layout, &f.weights, configuration()),
            &f.weights,
            fluid,
            coke,
            routing(),
            operation(),
        )
        .err()
        .expect("a foreign supplied caloric reference must refuse at admission");
        assert_eq!(error.refusal_code(), Some(924));
        assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
    }

    let kernel = f.kernel(operation());
    let mut inputs = f.inputs.clone();
    inputs[0].enthalpy = total(foreign, 70_400);
    let error = kernel
        .evaluate_with_report(&f.layout, &inputs, &f.opening)
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));

    let mut opening = f.opening.clone();
    opening[0].energy = stored(foreign, -344);
    let error = kernel
        .evaluate_with_report(&f.layout, &f.inputs, &opening)
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
}

#[test]
fn empty_coke_and_empty_recycle_cannot_carry_phantom_energy() {
    let f = Fixture::new();
    let kernel = f.kernel(operation());
    let phantom_coke = [ProcessHoldup {
        inventory: chem::empty(&f.layout),
        energy: stored(reference(), 1),
    }];
    assert_eq!(
        kernel
            .evaluate_with_report(&f.layout, &f.inputs, &phantom_coke)
            .unwrap_err(),
        ReformerKernelError::EmptyCokeEnergy(1)
    );
    let mut phantom_recycle = f.inputs.clone();
    phantom_recycle[1] = ProcessStream {
        inventory: chem::empty(&f.layout),
        enthalpy: total(reference(), -1),
    };
    assert!(matches!(
        kernel.evaluate_with_report(&f.layout, &phantom_recycle, &f.opening),
        Err(ReformerKernelError::Network(
            NetworkKernelError::EnergyOnEmptyInlet(1)
        ))
    ));
}

#[test]
fn every_generated_light_species_requires_an_explicit_product_route() {
    let f = Fixture::new();
    for missing in [chem::PROPANE, chem::BUTANE] {
        let mut routes = routing();
        routes
            .lpg_components
            .retain(|component| *component != missing);
        let error = f
            .admit(
                chem::card(&f.layout, &f.weights, configuration()),
                routes,
                operation(),
            )
            .err()
            .expect("an omitted generated species must not silently become liquid reformate");
        assert_eq!(error, ReformerKernelError::MissingProductRoute(missing));
    }
}

#[test]
fn conserved_reaction_columns_are_bound_even_when_source_and_configuration_match() {
    let f = Fixture::new();
    let original = chem::reactions(&f.layout, chem::source("v1"));
    let coordinates = original.coordinates().to_vec();
    let mut columns = original.reactions().to_vec();
    // Replace only cracking: 3 C7H16 + 4 H2 -> 7 C3H8.
    // C: 21 = 7*3; H: 48 + 8 = 7*8. Both cards are admissible;
    // their source UnitCardRef, feed/severity configuration and port schema match.
    let mut cracking = vec![0; coordinates.len()];
    for (coordinate, coefficient) in [
        (
            ReactionCoordinate::AttributedElement {
                component: chem::P,
                atomic_number: 6,
            },
            -21,
        ),
        (
            ReactionCoordinate::AttributedElement {
                component: chem::P,
                atomic_number: 1,
            },
            -48,
        ),
        (ReactionCoordinate::Species(chem::H2), -4),
        (ReactionCoordinate::Species(chem::PROPANE), 7),
    ] {
        cracking[coordinates.binary_search(&coordinate).unwrap()] = coefficient;
    }
    columns
        .iter_mut()
        .find(|column| column.index == 2)
        .unwrap()
        .coefficients = cracking.into_boxed_slice();
    let alternative = AttributedReactionCard::admit_in_layout(
        chem::source("v1"),
        &f.layout,
        coordinates,
        columns,
    )
    .unwrap();
    assert_eq!(original.card(), alternative.card());
    assert_ne!(original.digest(), alternative.digest());
    let original = ReformerCard::new(&f.layout, &f.weights, original, configuration()).unwrap();
    let alternative =
        ReformerCard::new(&f.layout, &f.weights, alternative, configuration()).unwrap();
    assert_eq!(
        original.configuration_digest(),
        alternative.configuration_digest()
    );
    let first = f.admit(original, routing(), operation()).unwrap();
    let second = f.admit(alternative, routing(), operation()).unwrap();
    assert_ne!(
        first.spec().card.unit_card(),
        second.spec().card.unit_card()
    );
    let a = first
        .evaluate_with_report(&f.layout, &f.inputs, &f.opening)
        .unwrap();
    let b = second
        .evaluate_with_report(&f.layout, &f.inputs, &f.opening)
        .unwrap();
    assert_ne!(a.output.outlets[2].inventory, b.output.outlets[2].inventory);
    assert_eq!(
        audit(&f, &first, &f.opening, &a.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    assert_eq!(
        audit(&f, &second, &f.opening, &b.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn standalone_heat_and_end_of_run_failures_leave_all_supplied_state_unchanged() {
    let f = Fixture::new();
    let before_inputs = f.inputs.clone();
    let before_opening = f.opening.clone();
    let mut limited = operation();
    limited.heat_duty_j = [-1_000_000, 110_096];
    let kernel = f.kernel(limited);
    assert_eq!(
        kernel
            .evaluate_with_report(&f.layout, &f.inputs, &f.opening)
            .unwrap_err(),
        ReformerKernelError::DutyOutsideRange {
            required_j: 110_097,
            allowed_j: limited.heat_duty_j,
        }
    );
    let mut exhausted = configuration();
    exhausted.catalyst.maximum_coke_mass_fg = 8_599_999_999_999_999;
    let kernel = f
        .admit(
            chem::card(&f.layout, &f.weights, exhausted),
            routing(),
            operation(),
        )
        .unwrap();
    assert!(matches!(
        kernel.evaluate_with_report(&f.layout, &f.inputs, &f.opening),
        Err(ReformerKernelError::Reformer(ReformerError::EndOfRun {
            stage: CatalystStage::Closing,
            reason: EndOfRunReason::CokeMass,
        }))
    ));
    assert_eq!(f.inputs, before_inputs);
    assert_eq!(f.opening, before_opening);
    // Retrying an unchanged, admitted operation still consumes exactly the
    // original checkpoint; the failed candidates left no internal coke behind.
    assert_eq!(
        f.kernel(operation())
            .evaluate_with_report(&f.layout, &f.inputs, &f.opening)
            .unwrap()
            .output
            .heat_into_unit_j,
        110_097
    );
}
