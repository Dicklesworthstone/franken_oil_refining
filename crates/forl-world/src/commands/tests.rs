//! Command permissions are enforced before economic control or order admission.
//! A separate minimal physical fixture avoids depending on the wake router's
//! implementation when checking its issued access boundary.

use super::*;
use crate::orders::OrderActionKind;
use forl_flowsheet::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, DependencyRef,
    EnergyCard, EnthalpyReferenceId, Mixer, ReferenceKind, SpeciesToken, Stop,
    UnitCardId, UnitCardRef, UnitId, UnitKernel,
};
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Port, UnitNode,
};
use forl_gym_contract::gym::StandingOrderId;
use forl_gym_contract::policy::{BoundedAction, StandingOrder};
use forl_tankage::{OriginPolicy, SegClassId, SegregationRegistry, TankFarm};

mod paging;
mod rounds;

fn digest(label: &str) -> Digest32 {
    Digest32::of("forl.command-wake-access.test.v1", label.as_bytes())
}
fn world() -> WorldId { WorldId::parse("command-wake-access-world").unwrap() }
fn owner() -> SeatId { SeatId::parse("seat-planner").unwrap() }

struct Materials { layout: ComponentLayout, weights: AtomicWeights }

impl Materials {
    fn new() -> Self {
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(), digest: digest("layout"),
            },
            vec![(ComponentIx(0), ComponentKind::DefinedSpecies {
                species: SpeciesToken::parse("H2O").unwrap(), atoms: vec![(1, 2), (8, 1)].into(),
                standard_state: ReferenceKind::parse("liquid").unwrap(),
            })],
        ).unwrap();
        let weights = AtomicWeights::new(digest("weights"), &[(1, 1_000_000), (8, 16_000_000)])
            .unwrap();
        Self { layout, weights }
    }

    fn state(&self, at: i64) -> OperationalState<'_> {
        let reference = EnthalpyReferenceId(digest("reference"));
        let card = EnergyCard::new(UnitCardRef {
            id: UnitCardId::parse("card:command-access:l0:water@0.1.0").unwrap(),
            digest: digest("card"),
        }, reference, 0).unwrap();
        let closure_card = card.unit_card().clone();
        let kernel = Mixer::new(card, 1).unwrap();
        let unit = UnitId::parse("command-access/MIX-1").unwrap();
        let port = Port::new(unit.clone(), 0);
        let graph = FlowsheetGraph::new(GraphSpec {
            site: UnitId::parse("command-access/SITE-1").unwrap(), reference,
            closure_card,
            units: vec![UnitNode { id: unit, spec: kernel.spec().clone(), max_feed_mass_fg: None }],
            links: Vec::new(), feeds: vec![port.clone()], products: vec![port],
        }).unwrap();
        let class = SegClassId::parse("water").unwrap();
        let farm = TankFarm::new(
            &self.layout, &self.weights,
            SegregationRegistry::new(vec![class.clone()], vec![(class.clone(), class)]).unwrap(),
            OriginPolicy { retention_numerator: 1, retention_denominator: 100, max_entries: 8 },
            Vec::new(),
        ).unwrap();
        let process = FlowsheetSequence::new(
            &graph, &self.layout, &self.weights, SimTimeNs(at), FlowsheetState::default(), 0,
        ).unwrap();
        OperationalState::new(farm, process).unwrap()
    }
}

#[derive(Clone)]
struct Direct(u8);

impl DecisionAction for Direct {
    fn digest(&self) -> Digest32 {
        Digest32::of("forl.command-wake-access.direct.v1", &[self.0])
    }
}

#[derive(Clone)]
struct Control { panic_on_action: bool, value: u64 }

impl Control {
    fn identity(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(&[u8::from(self.panic_on_action)]);
        out.field(&self.value.to_le_bytes());
        Digest32::of("forl.command-wake-access.control.v1", &out.into_bytes())
    }
}

impl<'world> DecisionAdapter<'world, Direct> for Control {
    type Error = &'static str;
    fn digest(&self) -> Digest32 { self.identity() }
    fn claims(
        &self, _: &OperationalState<'world>, _: &WakeContext, _: &Direct,
        _: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<Self::Error>> {
        assert!(!self.panic_on_action, "restricted command reached control claims");
        Ok(vec![ResourceClaim::named("command-access", "counter")])
    }
    fn apply(
        &mut self, _: &mut OperationalState<'world>, _: &WakeContext, action: &Direct,
        _: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        assert!(!self.panic_on_action, "restricted command reached control apply");
        self.value += u64::from(action.0);
        Ok(OperationalEffect::Observation(self.identity()))
    }
}

impl<'world> OrderAdapter<'world> for Control {
    type Error = &'static str;
    fn digest(&self) -> Digest32 { self.identity() }
    fn apply(
        &mut self, _: &mut OperationalState<'world>, _: &StandingOrder,
        _: &BoundedAction, _: OrderActionKind, _: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        panic!("restricted command reached the order adapter")
    }
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits { WorkUnits(self.0) }
}

type Runtime = NativeCommandRuntime<Control>;
type Command = NativeCommand<Direct>;
type MoveEvent = ScheduledEvent<QueuedDecision<Command>>;

fn runtime(cap: u8, panic_on_action: bool) -> Runtime {
    Runtime::new(
        world(), SimTimeNs(0), PriorityOrder::canonical(vec!["Planner".into()]).unwrap(),
        vec![DecisionSeat { seat: owner(), role: "Planner".into(), max_moves_per_wake: cap }],
        Vec::new(), OrderRuntimeLimits::default(), IrCost(1000),
        Control { panic_on_action, value: 0 },
    ).unwrap()
}

fn timeline() -> ObservationTimeline {
    let mut timeline = ObservationTimeline::new(world(), SimTimeNs(0), Vec::new()).unwrap();
    timeline.advance_to(SimTimeNs(0)).unwrap();
    timeline
}

fn request(action: Command) -> DecisionRequest<Command> {
    DecisionRequest { action, citations: Vec::new() }
}

fn revoke() -> Command {
    // This is intentionally unknown. The wake gate must run before order
    // lookup, and return 710 rather than exposing an order admission outcome.
    NativeCommand::Order(StandingOrderOp::Revoke {
        id: StandingOrderId::parse("unknown-order").unwrap(), reason: "actor requested".into(),
    })
}

fn execute<'world>(
    runtime: &mut Runtime, state: &mut OperationalState<'world>,
    timeline: &ObservationTimeline, event: &MoveEvent, meter: &mut Meter,
) -> Result<CommandDispatch, DecisionError<CommandError<&'static str>>> {
    runtime.execute(state, timeline, event.key(), event.within(), event.payload(), meter)
}

#[test]
fn mandatory_only_access_refuses_economic_moves_individually_and_keeps_abstention_legal() {
    let materials = Materials::new();
    for (exhausted, expected) in [
        (true, DecisionRefusal::WakeBudgetExhausted),
        (false, DecisionRefusal::PrecheckFailed),
    ] {
        let observations = timeline();
        let mut runtime = runtime(3, true);
        let mut state = materials.state(0);
        let physical_before = (state.digest(), state.head());
        let control_before = runtime.control().identity();
        let orders_before = runtime.orders().evaluator_digest();
        let wake = runtime.issue_wake_with_access(
            &observations, &owner(), SimTimeNs(0), CommandAccess::notice_only(exhausted),
        ).unwrap();
        let events = runtime.queue_batch(&owner(), wake.id(), SimTimeNs(0), vec![
            request(NativeCommand::Direct(Direct(1))), request(revoke()), request(NativeCommand::Abstain),
        ]).unwrap();
        // Only the coordinator's one work unit per move is available. The
        // denied order must not enter catalog checks or native execution.
        let mut meter = Meter(3);
        for (index, event) in events.iter().enumerate() {
            let dispatch = execute(&mut runtime, &mut state, &observations, event, &mut meter).unwrap();
            assert_eq!(dispatch.outcome.identity().index, index as u32);
            if index < 2 {
                assert_eq!(dispatch.outcome.refusal(), Some(&expected));
                assert_eq!(expected.code(), if exhausted { 710 } else { 702 });
                assert_eq!(expected.exit_code(), if exhausted { 4 } else { 2 });
            } else {
                assert!(dispatch.outcome.is_applied());
            }
            assert!(dispatch.generated.is_empty());
            assert!(dispatch.notices.is_empty());
            assert!(dispatch.order_outcome.is_none());
            assert_eq!((state.digest(), state.head()), physical_before);
            assert_eq!(runtime.control().identity(), control_before);
            assert_eq!(runtime.orders().evaluator_digest(), orders_before);
        }
        assert_eq!(meter.0, 0);
    }
}

#[test]
fn ordinary_wake_keeps_shared_claims_and_builtin_abstention_claims_nothing() {
    let materials = Materials::new();
    let observations = timeline();
    let mut runtime = runtime(3, false);
    let mut state = materials.state(0);
    let wake = runtime.issue_wake(&observations, &owner(), SimTimeNs(0)).unwrap();
    let events = runtime.queue_batch(&owner(), wake.id(), SimTimeNs(0), vec![
        request(NativeCommand::Abstain), request(NativeCommand::Direct(Direct(2))),
        request(NativeCommand::Direct(Direct(3))),
    ]).unwrap();
    let mut meter = Meter(100);
    assert!(execute(&mut runtime, &mut state, &observations, &events[0], &mut meter)
        .unwrap().outcome.is_applied());
    let winner = execute(&mut runtime, &mut state, &observations, &events[1], &mut meter).unwrap();
    assert!(winner.outcome.is_applied());
    let loser = execute(&mut runtime, &mut state, &observations, &events[2], &mut meter).unwrap();
    assert_eq!(loser.outcome.refusal(), Some(&DecisionRefusal::SameTickConflict {
        winner: winner.outcome.identity().clone(), at: SimTimeNs(0),
    }));
    assert_eq!(runtime.control().value, 2);
}

#[test]
fn failed_wake_issuance_cannot_upgrade_access_or_grow_the_seat_map() {
    let observations = timeline();
    let mut runtime = runtime(1, true);
    let wake = runtime.issue_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::notice_only(true),
    ).unwrap();
    let before = runtime.evaluator_digest();
    assert!(matches!(runtime.issue_wake(&observations, &owner(), SimTimeNs(0)),
        Err(DecisionAdmissionError::WakeOutstanding)));
    let stranger = SeatId::parse("seat-unregistered").unwrap();
    assert!(matches!(runtime.issue_wake(&observations, &stranger, SimTimeNs(0)),
        Err(DecisionAdmissionError::UnknownSeat)));
    assert_eq!(runtime.evaluator_digest(), before);
    assert_eq!(runtime.access.len(), 1);
    let issued = runtime.access.get(&owner()).unwrap().as_ref().unwrap();
    assert_eq!(issued.wake, wake.id());
    assert!(!issued.access.economic_allowed());
    assert!(issued.access.budget_exhausted());
}

#[test]
fn checkpoint_binds_access_without_putting_permissions_in_public_wake_identity() {
    let observations = timeline();
    let initial = runtime(1, false);
    let mut ordinary = initial.clone();
    let mut notice = initial.clone();
    let ordinary_wake = ordinary.issue_wake(&observations, &owner(), SimTimeNs(0)).unwrap();
    let notice_wake = notice.issue_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::notice_only(true),
    ).unwrap();
    assert_eq!(ordinary_wake.id(), notice_wake.id());
    assert_eq!(ordinary_wake.snapshot().digest(), notice_wake.snapshot().digest());
    assert_ne!(ordinary.evaluator_digest(), notice.evaluator_digest());
    assert_eq!(notice.clone().evaluator_digest(), notice.evaluator_digest());
}

#[test]
fn next_successful_wake_replaces_access_and_old_context_cannot_reuse_it() {
    let materials = Materials::new();
    let mut observations = timeline();
    let mut runtime = runtime(1, false);
    let mut state = materials.state(0);
    let first = runtime.issue_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::notice_only(true),
    ).unwrap();
    let prior = runtime.queue_batch(&owner(), first.id(), SimTimeNs(0),
        vec![request(NativeCommand::Abstain)]).unwrap();
    execute(&mut runtime, &mut state, &observations, &prior[0], &mut Meter(10)).unwrap();
    observations.advance_to(SimTimeNs(1)).unwrap();
    state = materials.state(1);
    let next = runtime.issue_wake(&observations, &owner(), SimTimeNs(1)).unwrap();
    let events = runtime.queue_batch(&owner(), next.id(), SimTimeNs(1),
        vec![request(NativeCommand::Direct(Direct(4)))]).unwrap();
    let before = runtime.evaluator_digest();
    assert!(matches!(execute(&mut runtime, &mut state, &observations, &prior[0], &mut Meter(10)),
        Err(DecisionError::InvalidEvent)));
    assert_eq!(runtime.evaluator_digest(), before);
    assert!(execute(&mut runtime, &mut state, &observations, &events[0], &mut Meter(10))
        .unwrap().outcome.is_applied());
    assert_eq!(runtime.control().value, 4);
}

#[test]
fn mismatched_access_cannot_authorize_even_builtin_abstention_or_consume_the_move() {
    let materials = Materials::new();
    let observations = timeline();
    let mut runtime = runtime(1, true);
    let mut state = materials.state(0);
    let wake = runtime.issue_wake(&observations, &owner(), SimTimeNs(0)).unwrap();
    let events = runtime.queue_batch(&owner(), wake.id(), SimTimeNs(0),
        vec![request(NativeCommand::Abstain)]).unwrap();
    runtime.access.get_mut(&owner()).unwrap().as_mut().unwrap().wake = digest("unrelated-wake");
    let before = runtime.evaluator_digest();
    let physical = (state.digest(), state.head());
    assert!(matches!(execute(&mut runtime, &mut state, &observations, &events[0], &mut Meter(10)),
        Err(DecisionError::InvalidEvent)));
    assert_eq!(runtime.evaluator_digest(), before);
    assert_eq!((state.digest(), state.head()), physical);
    runtime.access.get_mut(&owner()).unwrap().as_mut().unwrap().wake = wake.id();
    assert!(execute(&mut runtime, &mut state, &observations, &events[0], &mut Meter(10))
        .unwrap().outcome.is_applied());
}

#[test]
fn mandatory_abstention_still_obeys_the_batch_cap_and_failed_work_is_retryable() {
    let materials = Materials::new();
    let observations = timeline();
    let mut runtime = runtime(1, true);
    let mut state = materials.state(0);
    let wake = runtime.issue_wake_with_access(
        &observations, &owner(), SimTimeNs(0), CommandAccess::notice_only(true),
    ).unwrap();
    let issued = runtime.evaluator_digest();
    assert!(matches!(runtime.queue_batch(&owner(), wake.id(), SimTimeNs(0), vec![
        request(NativeCommand::Abstain), request(NativeCommand::Abstain),
    ]), Err(DecisionAdmissionError::BatchOverCap { moves: 2, cap: 1 })));
    assert_eq!(runtime.evaluator_digest(), issued);
    let events = runtime.queue_batch(&owner(), wake.id(), SimTimeNs(0),
        vec![request(NativeCommand::Abstain)]).unwrap();
    let queued = runtime.evaluator_digest();
    assert!(matches!(execute(&mut runtime, &mut state, &observations, &events[0], &mut Meter(0)),
        Err(DecisionError::WorkStopped(Stop::Budget))));
    assert_eq!(runtime.evaluator_digest(), queued);
    assert!(execute(&mut runtime, &mut state, &observations, &events[0], &mut Meter(1))
        .unwrap().outcome.is_applied());
}
