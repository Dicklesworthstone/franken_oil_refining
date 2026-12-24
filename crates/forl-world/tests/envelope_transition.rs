//! Native utility availability decisions preserve real plant stock and history.
#[allow(dead_code)]
#[path = "../examples/plant_dispatch.rs"]
mod fixture;
mod records;

use fixture::{Controls, HOUR_NS, Materials, StorageLimits, load_controlled, settle, stock_inventory, tank, with_plant};
use forl_flowsheet::network::{Digest32, SimTimeNs, StreamInventory};
use forl_flowsheet::{CapacityRate, EnvelopeTransitionError, FlowsheetGraph, FlowsheetSequence, RunError, SequenceContextKind, SequenceError};
use forl_tankage::{DrawFraction, ReferenceKind};
use forl_world::{
    OperatingEnvelopeTransition, OperatingEnvelopeTransitionError, OperationalState,
    PeriodAccountingError, PeriodContext, PhysicalCloseOperation, SettlementError,
};

fn decision(value: &[u8]) -> Digest32 {
    Digest32::of("world-capacity-test.decision", value)
}
fn controls(maximum_j_per_hour: i128) -> Controls {
    Controls {
        heating_capacity_rate: Some(CapacityRate::new(maximum_j_per_hour, HOUR_NS, SimTimeNs(0)).unwrap()),
        ..Controls::default()
    }
}
fn graph(materials: &Materials, controls: Controls) -> FlowsheetGraph {
    with_plant(materials, controls, |graph, _| Ok(graph.clone())).unwrap()
}
fn operation(state: &OperationalState<'_>, cause: &[u8]) -> OperatingEnvelopeTransition {
    OperatingEnvelopeTransition {
        at: state.now(), expected_head: state.head(), expected_graph: state.process_sequence().graph_digest(),
        decision: decision(cause),
    }
}
struct Checkpoint {
    stocks: Vec<StreamInventory>,
    farm: Digest32,
    process: FlowsheetSequence,
    state: Digest32,
    head: Digest32,
    coverage: u128,
    accounting: Option<Digest32>,
}
fn checkpoint(state: &OperationalState<'_>) -> Checkpoint {
    Checkpoint {
        stocks: stock_inventory(state), farm: state.farm().digest(), process: state.process_sequence().clone(),
        state: state.digest(), head: state.head(),
        coverage: state.farm().tank(&tank(1)).unwrap().coverage().unwrap().remaining_fg(),
        accounting: state.physical_accounting_digest(),
    }
}
fn unchanged(state: &OperationalState<'_>, before: &Checkpoint) {
    assert_eq!(stock_inventory(state), before.stocks);
    assert_eq!(state.farm().digest(), before.farm);
    assert_eq!(state.process_sequence(), &before.process);
    assert_eq!(state.digest(), before.state);
    assert_eq!(state.head(), before.head);
    assert_eq!(state.now(), before.process.end());
    assert_eq!(state.settled_intervals(), before.process.steps());
    assert_eq!(state.farm().tank(&tank(1)).unwrap().coverage().unwrap().remaining_fg(), before.coverage);
    assert_eq!(state.physical_accounting_digest(), before.accounting);
}
fn one_hour(state: &mut OperationalState<'_>, materials: &Materials, index: i64, retained: u64, controls: Controls) {
    let opening = state.process().tears.clone();
    let result = settle(state, materials, SimTimeNs(index * HOUR_NS), SimTimeNs((index + 1) * HOUR_NS),
        DrawFraction::new(1, retained).unwrap(), controls).unwrap();
    assert!(result.flowsheet.receipt.rate_envelopes.is_some());
    assert_eq!(result.flowsheet.receipt.digest(), records::step(&result.flowsheet, &opening, 1, materials.reference));
}

#[test]
fn utility_outage_and_explicit_recovery_preserve_operational_stock_and_accounting() {
    let m = Materials::new();
    let available = controls(10_000_000);
    let outage = controls(0);
    let current_graph = graph(&m, available);
    let outage_graph = graph(&m, outage);
    let mut state = load_controlled(&m, StorageLimits::default(), available);
    one_hour(&mut state, &m, 0, 3, available);
    let before = checkpoint(&state);
    let request = operation(&state, b"shared-heat-trip");
    let receipt = state.transition_envelopes(&current_graph, &outage_graph, request.clone()).unwrap();
    assert_eq!(receipt.previous(), before.head);
    assert_eq!(receipt.before_state(), before.state);
    assert_eq!(receipt.after_state(), state.digest());
    assert_eq!(receipt.digest(), state.head());
    assert_eq!(receipt.at(), SimTimeNs(HOUR_NS));
    assert_eq!(receipt.process().previous(), before.process.digest());
    assert_eq!(receipt.process().before_graph(), current_graph.digest());
    assert_eq!(receipt.process().after_graph(), outage_graph.digest());
    assert_eq!(state.process_sequence().kernel_digest(), before.process.kernel_digest());
    assert_eq!(state.process_sequence().state(), before.process.state());
    assert_eq!(state.process_sequence().totals(), before.process.totals());
    assert_eq!(state.now(), before.process.end());
    assert_eq!(state.settled_intervals(), before.process.steps());
    assert_eq!(state.farm().digest(), before.farm);
    assert_eq!(stock_inventory(&state), before.stocks);
    assert_eq!(state.farm().tank(&tank(1)).unwrap().coverage().unwrap().remaining_fg(), before.coverage);

    let tripped = checkpoint(&state);
    let stale = settle(&mut state, &m, SimTimeNs(HOUR_NS), SimTimeNs(2 * HOUR_NS),
        DrawFraction::new(1, 2).unwrap(), available).unwrap_err();
    assert!(matches!(stale, SettlementError::Sequence(SequenceError::ContextMismatch(SequenceContextKind::Graph))));
    unchanged(&state, &tripped);
    let refused = settle(&mut state, &m, SimTimeNs(HOUR_NS), SimTimeNs(2 * HOUR_NS),
        DrawFraction::new(1, 2).unwrap(), outage).unwrap_err();
    assert!(matches!(refused, SettlementError::Flowsheet(RunError::UtilityCapacity { used_j, maximum_j: 0, .. }) if used_j > 0));
    unchanged(&state, &tripped);
    let recovery = operation(&state, b"shared-heat-recovered");
    let restored = state.transition_envelopes(&outage_graph, &current_graph, recovery).unwrap();
    assert_eq!(restored.previous(), receipt.digest());
    let after_recovery = checkpoint(&state);
    assert!(matches!(state.transition_envelopes(&current_graph, &outage_graph, request),
        Err(OperatingEnvelopeTransitionError::HeadMismatch { .. })));
    unchanged(&state, &after_recovery);
    one_hour(&mut state, &m, 1, 2, available);

    // The failed interval consumed no physical material or certificate coverage.
    let mut uninterrupted = load_controlled(&m, StorageLimits::default(), available);
    one_hour(&mut uninterrupted, &m, 0, 3, available);
    one_hour(&mut uninterrupted, &m, 1, 2, available);
    assert_eq!(stock_inventory(&state), stock_inventory(&uninterrupted));
    assert_eq!(state.process(), uninterrupted.process());
    assert_eq!(state.process_sequence().totals(), uninterrupted.process_sequence().totals());
    assert_eq!(state.settled_intervals(), 2);
    assert_ne!(state.head(), uninterrupted.head());
}

#[test]
fn world_capacity_decision_is_deterministic_and_refuses_wrong_pins_or_model_changes() {
    let m = Materials::new();
    let available = controls(10_000_000);
    let derated = controls(5_000_000);
    let current_graph = graph(&m, available);
    let derated_graph = graph(&m, derated);
    let mut state = load_controlled(&m, StorageLimits::default(), available);
    let original = state.clone();
    let valid = operation(&state, b"accepted-derating");
    let mut wrong_head = valid.clone();
    wrong_head.expected_head = decision(b"stale-head");
    let mut wrong_graph = valid.clone();
    wrong_graph.expected_graph = derated_graph.digest();
    let mut wrong_time = valid.clone();
    wrong_time.at = SimTimeNs(1);
    for request in [wrong_head, wrong_graph, wrong_time] {
        let before = checkpoint(&state);
        assert!(state.transition_envelopes(&current_graph, &derated_graph, request).is_err());
        unchanged(&state, &before);
    }
    let model_change = graph(&m, Controls { mode: "distillate", ..derated });
    let before = checkpoint(&state);
    assert!(matches!(state.transition_envelopes(&current_graph, &model_change, valid.clone()),
        Err(OperatingEnvelopeTransitionError::Process(EnvelopeTransitionError::UnitSpecificationChange(_)))));
    unchanged(&state, &before);
    let receipt = state.transition_envelopes(&current_graph, &derated_graph, valid.clone()).unwrap();
    let mut replay = original.clone();
    assert_eq!(replay.transition_envelopes(&current_graph, &derated_graph, valid).unwrap(), receipt);
    assert_eq!(replay.digest(), state.digest());
    assert_eq!(replay.head(), state.head());
    assert_eq!(replay.process_sequence(), state.process_sequence());
    let mut different_evidence = original;
    let alternative = operation(&different_evidence, b"different-admission-evidence");
    let different = different_evidence.transition_envelopes(&current_graph, &derated_graph, alternative).unwrap();
    assert_ne!(different.digest(), receipt.digest());
    assert_eq!(stock_inventory(&different_evidence), stock_inventory(&state));
}

#[test]
fn accepted_capacity_change_prevents_late_physical_close_but_refusal_does_not() {
    let m = Materials::new();
    let available = controls(10_000_000);
    let current_graph = graph(&m, available);
    let outage_graph = graph(&m, controls(0));
    let context = PeriodContext { layout: &m.layout, weights: &m.weights };
    let mut state = load_controlled(&m, StorageLimits::default(), available);
    let initial_head = state.head();
    state.begin_physical_accounting(context, initial_head).unwrap();
    one_hour(&mut state, &m, 0, 3, available);
    let mut ordinary_close = state.clone();
    let close_request = PhysicalCloseOperation {
        at: ordinary_close.now(), expected_head: ordinary_close.head(),
        period_id: ReferenceKind::parse("capacity-first-hour").unwrap(),
    };
    let expected_close = ordinary_close.close_physical_period(context, close_request.clone()).unwrap();
    let mut invalid = operation(&state, b"wrong-capacity-pin");
    invalid.expected_graph = outage_graph.digest();
    let before = checkpoint(&state);
    assert!(state.transition_envelopes(&current_graph, &outage_graph, invalid).is_err());
    unchanged(&state, &before);
    let mut after_refusal = state.clone();
    assert_eq!(after_refusal.close_physical_period(context, close_request).unwrap(), expected_close);

    let trip = operation(&state, b"trip-after-physical-advance");
    state.transition_envelopes(&current_graph, &outage_graph, trip).unwrap();
    assert_ne!(state.physical_accounting_digest(), before.accounting);
    let late = PhysicalCloseOperation {
        at: state.now(), expected_head: state.head(),
        period_id: ReferenceKind::parse("capacity-first-hour").unwrap(),
    };
    let after_trip = checkpoint(&state);
    assert_eq!(state.close_physical_period(context, late).unwrap_err(),
        PeriodAccountingError::LateClose { at: SimTimeNs(HOUR_NS) });
    unchanged(&state, &after_trip);
}
