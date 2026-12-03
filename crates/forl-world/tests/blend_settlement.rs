#[allow(dead_code)]
#[path = "../examples/blend_recipe.rs"]
mod fixture;

use fixture::{
    FG_PER_GRAM, Materials, OIL, TEMPERATURE_MK, card, class, dependency, digest,
    opening_farm, profile, request, sulfur, tank,
};
use forl_flowsheet::network::*;
use forl_flowsheet::settlement::PlantEnergyBudget;
use forl_flowsheet::{FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Port, UnitNode};
use forl_tankage::{BlendGrade, CoverageVerdict, DrawFraction, Tank, TankContents, TankId};
use forl_world::blend_search::{
    BlendExecution, BlendProposal, BlendRequirements, BlendSearchError,
    CharacterizedBlendRequirements, search_blend,
};
use forl_world::{
    BlendSettlementError, BoundaryContext, BoundaryError, BoundaryOperation, IntervalOperation,
    OperatingTransition, OperationalState, ProductDestination, ProductRoute, SettlementContext,
    TankArrival, TankCharge,
};
use std::collections::BTreeMap;

fn unit() -> UnitId { UnitId::parse("blend-recipe/MIX-1").unwrap() }
fn port() -> Port { Port::new(unit(), 0) }
fn energy(reference: EnthalpyReferenceId, joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference, 0),
        SensibleEnthalpy::on_reference(reference, joules),
        ResidualEnthalpy::on_reference(reference, 0), reference,
    ).unwrap()
}
fn transfer_with_hold(
    _: &ComponentLayout, inputs: &[ProcessStream], holdups: &[ProcessHoldup],
) -> Result<KernelOutput, NetworkKernelError> {
    let mut output = KernelOutput::transfer(inputs.to_vec());
    output.closing_holdup = holdups.to_vec();
    Ok(output)
}

struct Fixture {
    materials: Materials,
    graph: FlowsheetGraph,
    reference: EnthalpyReferenceId,
}

impl Fixture {
    fn new() -> Self {
        let materials = Materials::new();
        let reference = EnthalpyReferenceId(digest("operating-datum"));
        let card = EnergyCard::new(UnitCardRef {
            id: UnitCardId::parse("card:blend:l0:transfer@0.1.0").unwrap(), digest: digest("transfer-card"),
        }, reference, 0).unwrap();
        let closure_card = card.unit_card().clone();
        let spec = KernelSpec {
            card, rung: Rung::L0, inlet_count: 1, outlet_count: 1, holdup_count: 1, sink_count: 0,
        };
        let graph = FlowsheetGraph::new(GraphSpec {
            site: UnitId::parse("blend-recipe/SITE-1").unwrap(), reference, closure_card,
            units: vec![UnitNode { id: unit(), spec, max_feed_mass_fg: None }],
            links: vec![], feeds: vec![port()], products: vec![port()],
        }).unwrap();
        Self { materials, graph, reference }
    }

    fn state(&self) -> OperationalState<'_> {
        let mut farm = opening_farm(&self.materials);
        farm.release(&tank(1), digest("old-release"), 600 * FG_PER_GRAM).unwrap();
        farm.release(&tank(3), digest("old-release"), 400 * FG_PER_GRAM).unwrap();
        let initial = FlowsheetState {
            tears: BTreeMap::new(),
            holdups: BTreeMap::from([(unit(), vec![ProcessHoldup {
                inventory: self.materials.oil(7, 0),
                energy: StoredInternalEnergy::from_total_enthalpy(energy(self.reference, 1234), 0).unwrap(),
            }])]),
        };
        let process = FlowsheetSequence::new(
            &self.graph, &self.materials.layout, &self.materials.weights, SimTimeNs(1), initial, 0,
        ).unwrap();
        OperationalState::new(farm, process).unwrap()
    }

    fn context(&self) -> BoundaryContext<'_> {
        BoundaryContext { graph: &self.graph, layout: &self.materials.layout, weights: &self.materials.weights }
    }

    fn proposal(&self, state: &OperationalState<'_>) -> BlendProposal {
        let spec = sulfur(50_000);
        search_blend(state.farm(), request(7), BlendRequirements {
            elements: &spec, characterized: None,
        }).unwrap().best().unwrap().clone()
    }
}

type Checkpoint = (Digest32, Digest32, FlowsheetSequence, BTreeMap<TankId, Tank>);
fn snapshot(state: &OperationalState<'_>) -> Checkpoint {
    (state.digest(), state.head(), state.process_sequence().clone(), state.farm().tanks().clone())
}

fn total_atoms(state: &OperationalState<'_>) -> [i128; 7] {
    let mut result = [0_i128; 7];
    let inventories = state.farm().tanks().values().map(|tank| tank.inventory())
        .chain(state.process().holdups.values().flatten().map(|holdup| &holdup.inventory));
    for inventory in inventories {
        if let Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) = inventory.rows().get(&OIL) {
            for (total, amount) in result.iter_mut().zip(bulk_umol) { *total += i128::from(*amount); }
            assert_eq!(*ash_ug, 0);
        }
    }
    result
}

#[test]
fn trusted_blend_publishes_corrected_stock_and_receipt_without_advancing_process() {
    let f = Fixture::new();
    let mut state = f.state();
    let proposal = f.proposal(&state);
    let before = snapshot(&state);
    let atoms = total_atoms(&state);
    let spec = sulfur(50_000);
    let result = state.settle_blend(f.context(), before.1, &proposal, BlendRequirements {
        elements: &spec, characterized: None,
    }).unwrap();
    assert_eq!(state.farm().digest(), proposal.projected_farm_digest());
    assert_eq!(state.farm().tank(&tank(3)).unwrap().mass_fg(), 900_000_004_000_000_000);
    assert_eq!(state.farm().tank(&tank(1)).unwrap().mass_fg(), 99_999_996_000_000_000);
    assert_eq!(total_atoms(&state), atoms);
    assert_eq!(atoms, [80_000_007, 0, 1_250_000, 0, 0, 0, 0]);
    assert_eq!(result.boundary.feed_mass_fg, 0);
    assert!(result.boundary.holdup_delta.atoms_nmol.iter().all(|n| *n == 0));
    assert_eq!(result.boundary.holdup_delta.ash_ug, 0);
    assert_eq!(state.process_sequence(), &before.2);
    assert_eq!(state.process_sequence().totals().energy.opening_holdup_j, 1234);
    assert_eq!(state.process_sequence().totals().energy.closing_holdup_j, 1234);
    assert_eq!(state.now(), SimTimeNs(1));
    assert_eq!(state.settled_intervals(), 0);
    assert_eq!(result.receipt.at(), state.now());
    assert_eq!(result.receipt.previous(), before.1);
    assert_eq!(result.receipt.before_state(), before.0);
    assert_eq!(result.receipt.after_state(), state.digest());
    assert_eq!(result.receipt.proposal(), proposal.digest());
    assert_eq!(result.receipt.execution(), result.execution.digest());
    assert_eq!(result.receipt.boundary(), result.boundary.digest);
    assert_eq!(result.receipt.digest(), state.head());
    assert!(matches!(state.farm().check_coverage(&tank(3), digest("old-release"), 1).unwrap(),
        CoverageVerdict::StaleGeneration { .. }));
    assert_eq!(state.farm().tank(&tank(1)).unwrap().coverage().unwrap().remaining_fg(),
        99_999_996_000_000_000);
}

#[test]
fn stale_world_head_rejects_an_intervening_decision_even_when_farm_is_unchanged() {
    let f = Fixture::new();
    let mut state = f.state();
    let proposal = f.proposal(&state);
    let old_head = state.head();
    let old_farm = state.farm().digest();
    let mut replacement = f.graph.clone();
    let mut spec = replacement.units()[&unit()].spec.clone();
    spec.card = EnergyCard::new(UnitCardRef {
        id: spec.card.unit_card().id.clone(), digest: digest("replacement-operating-card"),
    }, f.reference, 0).unwrap();
    replacement.replace_kernel(&unit(), spec).unwrap();
    let request = OperatingTransition {
        at: state.now(), expected_head: state.head(), expected_kernels: f.graph.kernel_digest(),
        decision: digest("operator-repin"),
    };
    state.transition_kernels(&f.graph, &replacement, request).unwrap();
    assert_eq!(state.farm().digest(), old_farm);
    let before = snapshot(&state);
    let limits = sulfur(50_000);
    assert!(matches!(state.settle_blend(BoundaryContext {
        graph: &replacement, layout: &f.materials.layout, weights: &f.materials.weights,
    }, old_head, &proposal, BlendRequirements { elements: &limits, characterized: None }),
        Err(BlendSettlementError::Boundary(BoundaryError::StaleHead { .. }))));
    assert_eq!(snapshot(&state), before);
    let result = state.settle_blend(BoundaryContext {
        graph: &replacement, layout: &f.materials.layout, weights: &f.materials.weights,
    }, before.1, &proposal, BlendRequirements { elements: &limits, characterized: None }).unwrap();
    assert_eq!(result.receipt.previous(), before.1);
    assert_eq!(state.process_sequence(), &before.2);
}

#[test]
fn an_intervening_arrival_makes_the_farm_bound_proposal_stale_with_full_rollback() {
    let f = Fixture::new();
    let mut state = f.state();
    let proposal = f.proposal(&state);
    let operation = BoundaryOperation {
        at: state.now(), expected_head: state.head(),
        receipts: vec![TankArrival {
            id: ReferenceKind::parse("additional-clean-stock").unwrap(), tank: tank(1), segregation: class(),
            contents: TankContents::plain(f.materials.oil(1, 0)),
        }],
        draws: vec![],
    };
    state.settle_boundary(f.context(), operation).unwrap();
    let before = snapshot(&state);
    let spec = sulfur(50_000);
    assert!(matches!(state.settle_blend(f.context(), before.1, &proposal, BlendRequirements {
        elements: &spec, characterized: None,
    }), Err(BlendSettlementError::Blend(BlendSearchError::StaleFarm { .. }))));
    assert_eq!(snapshot(&state), before);
}

#[test]
fn changed_spec_or_proposal_time_cannot_mutate_the_operational_checkpoint() {
    let f = Fixture::new();
    let mut state = f.state();
    let proposal = f.proposal(&state);
    let before = snapshot(&state);
    let changed = sulfur(60_000);
    assert!(matches!(state.settle_blend(f.context(), before.1, &proposal, BlendRequirements {
        elements: &changed, characterized: None,
    }), Err(BlendSettlementError::Blend(BlendSearchError::ChangedRequirements { .. }))));
    assert_eq!(snapshot(&state), before);
    let spec = sulfur(50_000);
    for at in [SimTimeNs(0), SimTimeNs(2)] {
        let mut settings = request(7);
        settings.at = at;
        let report = search_blend(state.farm(), settings, BlendRequirements {
            elements: &spec, characterized: None,
        }).unwrap();
        assert!(matches!(state.settle_blend(f.context(), before.1, report.best().unwrap(), BlendRequirements {
            elements: &spec, characterized: None,
        }), Err(BlendSettlementError::Boundary(BoundaryError::TimeMismatch { .. }))));
        assert_eq!(snapshot(&state), before);
    }
}

#[test]
fn graph_kernel_layout_and_atomic_weight_contexts_are_pinned_at_blend_execution() {
    let f = Fixture::new();
    let mut state = f.state();
    let proposal = f.proposal(&state);
    let before = snapshot(&state);
    let limits = sulfur(50_000);
    let requirements = BlendRequirements { elements: &limits, characterized: None };
    let graph = f.graph.clone().with_utility_capacities(vec![forl_flowsheet::UtilityCapacity {
        passport: PassportId::parse("PP-SITE-000001-MIX-1-heat").unwrap(),
        kind: forl_flowsheet::UtilityKind::Heating, units: vec![unit()], maximum_j: 1,
    }]).unwrap();
    assert!(matches!(state.settle_blend(BoundaryContext {
        graph: &graph, ..f.context()
    }, before.1, &proposal, requirements), Err(BlendSettlementError::Boundary(BoundaryError::ContextGraphMismatch))));
    let mut replacement = f.graph.clone();
    let mut spec = replacement.units()[&unit()].spec.clone();
    spec.card = EnergyCard::new(UnitCardRef {
        id: spec.card.unit_card().id.clone(), digest: digest("another-kernel"),
    }, f.reference, 0).unwrap();
    replacement.replace_kernel(&unit(), spec).unwrap();
    assert_eq!(replacement.digest(), f.graph.digest());
    assert_ne!(replacement.kernel_digest(), f.graph.kernel_digest());
    assert!(matches!(state.settle_blend(BoundaryContext {
        graph: &replacement, ..f.context()
    }, before.1, &proposal, requirements), Err(BlendSettlementError::Boundary(BoundaryError::ContextGraphMismatch))));
    let layout = ComponentLayout::new(dependency("different-layout"), vec![(OIL,
        ComponentKind::Pseudocomponent { cut: ReferenceKind::parse("oil").unwrap(), characterization: dependency("oil") },
    )]).unwrap();
    assert!(matches!(state.settle_blend(BoundaryContext {
        layout: &layout, ..f.context()
    }, before.1, &proposal, requirements), Err(BlendSettlementError::Boundary(BoundaryError::ContextLayoutMismatch))));
    let weights = AtomicWeights::new(digest("different-weight-edition"), &[
        (1, 1_000_000), (6, 12_000_000), (16, 32_000_000),
    ]).unwrap();
    assert!(matches!(state.settle_blend(BoundaryContext {
        weights: &weights, ..f.context()
    }, before.1, &proposal, requirements), Err(BlendSettlementError::Boundary(BoundaryError::ContextWeightsMismatch))));
    assert_eq!(snapshot(&state), before);
}

#[test]
fn characterized_world_blend_retains_usable_profiles_and_refuses_a_changed_grade() {
    let f = Fixture::new();
    let mut state = f.state();
    let profiles = BTreeMap::from([(tank(1), profile(&f.materials, state.farm(), 1, 10.0))]);
    let heel = profile(&f.materials, state.farm(), 3, 380.0);
    let spec = sulfur(50_000);
    let card = card();
    let grade = BlendGrade::new(TEMPERATURE_MK, [29.0, 32.0]).unwrap();
    let requirements = BlendRequirements {
        elements: &spec, characterized: Some(CharacterizedBlendRequirements {
            source_profiles: &profiles, heel_profile: Some(&heel), card: &card, grade: &grade,
        }),
    };
    let report = search_blend(state.farm(), request(7), requirements).unwrap();
    let proposal = report.best().unwrap();
    let before = snapshot(&state);
    let other_grade = BlendGrade::new(TEMPERATURE_MK, [0.0, 40.0]).unwrap();
    let changed = BlendRequirements {
        elements: &spec, characterized: Some(CharacterizedBlendRequirements {
            grade: &other_grade, ..requirements.characterized.unwrap()
        }),
    };
    assert!(matches!(state.settle_blend(f.context(), before.1, proposal, changed),
        Err(BlendSettlementError::Blend(BlendSearchError::ChangedRequirements { .. }))));
    assert_eq!(snapshot(&state), before);
    let result = state.settle_blend(f.context(), before.1, proposal, requirements).unwrap();
    let BlendExecution::Characterized(execution) = &result.execution else {
        panic!("world settlement must retain the complete characterized result");
    };
    execution.destination_profile.check(state.farm(), &tank(3)).unwrap();
    execution.remaining_profiles[&tank(1)].check(state.farm(), &tank(1)).unwrap();
    assert_eq!(state.farm().tank(&tank(1)).unwrap().mass_fg(), 0);
    assert_eq!(state.farm().tank(&tank(3)).unwrap().mass_fg(), 1000 * FG_PER_GRAM);
    assert!((execution.quality.viscosity_cst() - 30.121_417_188_930_597).abs() < 1e-9);
    assert_eq!(state.process_sequence(), &before.2);
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits { WorkUnits(self.0) }
}

#[test]
fn later_logistics_and_process_settlement_continue_the_blend_receipt_chain() {
    let f = Fixture::new();
    let mut state = f.state();
    let proposal = f.proposal(&state);
    let spec = sulfur(50_000);
    let head = state.head();
    let blended = state.settle_blend(f.context(), head, &proposal, BlendRequirements {
        elements: &spec, characterized: None,
    }).unwrap();
    let boundary_operation = BoundaryOperation {
        at: state.now(), expected_head: state.head(),
        receipts: vec![TankArrival {
            id: ReferenceKind::parse("following-arrival").unwrap(), tank: tank(1), segregation: class(),
            contents: TankContents::plain(f.materials.oil(1, 0)),
        }], draws: vec![],
    };
    let arrived = state.settle_boundary(f.context(), boundary_operation).unwrap();
    assert_eq!(arrived.receipt.previous(), blended.receipt.digest());
    let before = snapshot(&state);
    let kernel = FnKernel::new(f.graph.units()[&unit()].spec.clone(), transfer_with_hold).unwrap();
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = NetworkKernelError>> =
        BTreeMap::from([(unit(), &kernel as &dyn UnitKernel<Error = NetworkKernelError>)]);
    let result = state.settle(SettlementContext {
        graph: &f.graph, layout: &f.materials.layout, weights: &f.materials.weights,
        max_passes: 1, meter: &mut Meter(1),
        energy_budget: PlantEnergyBudget { max_abs_residual_j: 0, max_cumulative_abs_residual_j: 0 },
    }, IntervalOperation {
        start: SimTimeNs(1), end: SimTimeNs(2), enthalpy_model: digest("zero-flow-enthalpy"),
        charges: vec![TankCharge {
            feed: port(), tank: tank(3), fraction: DrawFraction::new(1, 1).unwrap(), required_spec: None,
        }],
        external_feeds: BTreeMap::new(),
        product_routes: vec![ProductRoute { product: port(), destination: ProductDestination::Export }],
    }, &kernels, |_, _| Ok(energy(f.reference, 0))).unwrap();
    assert_eq!(result.receipt.previous(), arrived.receipt.digest());
    assert_eq!(result.receipt.before_state(), before.0);
    assert_eq!(result.receipt.digest(), state.head());
    assert_eq!(state.now(), SimTimeNs(2));
    assert_eq!(state.settled_intervals(), 1);
    assert_eq!(state.process().holdups, before.2.state().holdups);
    assert_eq!(state.process_sequence().totals().energy.opening_holdup_j, 1234);
    assert_eq!(state.process_sequence().totals().energy.closing_holdup_j, 1234);
    assert_eq!(state.process_sequence().totals().energy.residual_j, 0);
    assert_eq!(state.process_sequence().totals().energy.cumulative_abs_residual_j, 0);
    assert_eq!(result.exports.len(), 1);
    assert_eq!(result.exports[&port()].inventory, result.charges[0].withdrawal.contents.inventory().clone());
}
