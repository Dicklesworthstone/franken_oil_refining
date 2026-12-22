//! Trusted native checkpoints retain real physical and private driver history.
//! These are development fixtures, not sealed-gym or durable replay claims.
#[allow(clippy::duplicate_mod, reason = "examples and tests include each other's files by path")]
#[allow(dead_code)]
#[path = "../examples/scheduled_dispatch.rs"]
mod scheduled;
#[allow(dead_code)]
#[path = "../examples/observed_dispatch.rs"]
mod observed;
#[allow(dead_code)]
#[path = "../examples/linefill_dispatch.rs"]
mod linefill;

use forl_clock::{Digest32, PriorityClass, QueueError, ScheduledEvent, SimTimeNs};
use forl_flowsheet::network::{Encoder, StreamInventory, WorkMeter};
use forl_flowsheet::FlowsheetSequence;
use forl_gym_contract::observation_types::KnowledgeState;
use forl_world::scheduling::{
    AdvanceBudget, AdvanceError, AdvanceReport, BudgetKind, EventOutcome,
    OperationalDriver, OperationalSimulation, SnapshotError,
};
use forl_world::{OperationalState, SettlementResult};
use scheduled::{Action, FG_PER_GRAM, HOUR_NS, Materials, Meter, StorageLimits,
    default_events, event, generous_budget, simulation, tank};

/// Includes independently accessible material stocks and the complete process
/// sequence, in addition to identities of scheduling and private driver state.
#[derive(Debug, PartialEq, Eq)]
struct Fingerprint {
    at: SimTimeNs,
    lineage: Digest32,
    world: Digest32,
    history: Digest32,
    native: Digest32,
    native_history: Digest32,
    accounting: Option<Digest32>,
    driver: Digest32,
    queue: Digest32,
    clocks: Digest32,
    process: FlowsheetSequence,
    stocks: Vec<StreamInventory>,
}

fn fingerprint<'world, D: OperationalDriver<'world>>(
    world: &OperationalSimulation<'world, D>,
) -> Fingerprint {
    Fingerprint {
        at: world.now(),
        lineage: world.lineage(),
        world: world.digest(),
        history: world.head(),
        native: world.state().digest(),
        native_history: world.state().head(),
        accounting: world.state().physical_accounting_digest(),
        driver: world.driver().digest(),
        queue: world.queue().digest(),
        clocks: world.clocks().digest(),
        process: world.state().process_sequence().clone(),
        stocks: world.state().farm().tanks().values()
            .map(|tank| tank.inventory().clone()).collect(),
    }
}

fn receipts<E>(report: &AdvanceReport<E>) -> Vec<Digest32> {
    report.boundaries.iter().map(|boundary| boundary.receipt.digest()).collect()
}

#[test]
fn restoring_an_accepted_checkpoint_replays_real_production_and_receipts() {
    let materials = Materials::new();
    let mut world = simulation(&materials, StorageLimits::default(), default_events(true));
    let lineage = world.lineage();
    assert_eq!(lineage, world.head());
    let mut meter = Meter(2000);
    let prefix = world.advance_until(SimTimeNs(3 * HOUR_NS / 2), generous_budget(), &mut meter);
    assert!(prefix.is_complete(), "{:?}", prefix.halt);
    let snapshot = world.snapshot();
    let saved = fingerprint(&world);
    assert_eq!(snapshot.now(), saved.at);
    assert_eq!(snapshot.lineage(), lineage);
    assert_eq!(snapshot.state_digest(), saved.world);
    assert_eq!(snapshot.head(), saved.history);

    let first = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut meter);
    assert!(first.is_complete(), "{:?}", first.halt);
    let accepted = fingerprint(&world);
    assert_eq!(world.driver().mode(), "distillate");
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().mass_fg(), 769 * FG_PER_GRAM);
    assert_ne!(world.snapshot().digest(), snapshot.digest());
    let work_after_first = meter.0;

    world.restore(&snapshot).unwrap();
    assert_eq!(meter.0, work_after_first, "restoring state cannot refund work");
    assert_eq!(fingerprint(&world), saved);
    assert_eq!(world.snapshot().digest(), snapshot.digest());
    assert_eq!(world.driver().mode(), "naphtha");
    let replay = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut meter);
    assert!(replay.is_complete(), "{:?}", replay.halt);
    assert_eq!(fingerprint(&world), accepted);
    assert_eq!(receipts(&replay), receipts(&first));
    assert!(meter.0 < work_after_first, "replayed evaluations spend more work");
    assert_eq!(world.lineage(), lineage);
}

#[test]
fn different_queued_cargo_is_a_foreign_lineage_even_with_identical_physics() {
    let materials = Materials::new();
    let source = simulation(&materials, StorageLimits::default(), default_events(true));
    let mut target = simulation(&materials, StorageLimits::default(), default_events(false));
    assert_eq!(source.state().digest(), target.state().digest());
    assert_eq!(source.driver().digest(), target.driver().digest());
    assert_ne!(source.lineage(), target.lineage());
    let before = fingerprint(&target);
    let source_lineage = source.lineage();
    let target_lineage = target.lineage();
    let refused = target.restore(&source.snapshot());
    assert!(matches!(refused, Err(SnapshotError::ForeignLineage { expected, actual })
        if expected == target_lineage && actual == source_lineage));
    assert_eq!(fingerprint(&target), before);
}

#[test]
fn independent_forks_change_actual_yield_without_mutating_parent_or_sibling() {
    let materials = Materials::new();
    let mut parent = simulation(&materials, StorageLimits::default(), Vec::new());
    let prefix = parent.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(prefix.is_complete(), "{:?}", prefix.halt);
    let before = fingerprint(&parent);
    let mut distillate = parent.fork().unwrap();
    let mut naphtha = parent.snapshot().fork().unwrap();
    assert_eq!(fingerprint(&distillate), before);
    assert_eq!(fingerprint(&naphtha), before);

    distillate.enqueue(vec![event(HOUR_NS, PriorityClass::Commit, "branch-mode",
        Action::Mode { distillate: true })]).unwrap();
    let branch = distillate.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(branch.is_complete(), "{:?}", branch.halt);
    assert_eq!(fingerprint(&parent), before);
    assert_eq!(fingerprint(&naphtha), before);
    assert_eq!(distillate.driver().mode(), "distillate");
    // Independent fixture chemistry: the opening 514 g plus 512 g in the
    // changed operating mode, versus another 514 g in the unmodified branch.
    assert_eq!(distillate.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1026 * FG_PER_GRAM);
    let reference = naphtha.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(reference.is_complete(), "{:?}", reference.halt);
    assert_eq!(naphtha.state().farm().tank(&tank(3)).unwrap().mass_fg(), 1028 * FG_PER_GRAM);
    assert_eq!(fingerprint(&parent), before);
    assert_ne!(distillate.digest(), naphtha.digest());
    assert_eq!(distillate.lineage(), naphtha.lineage());
    assert_eq!(distillate.state().process_sequence().maximum_cumulative_abs_residual_j(),
        parent.state().process_sequence().maximum_cumulative_abs_residual_j());
}

#[test]
fn an_owned_snapshot_can_resume_after_the_original_simulator_is_dropped() {
    let materials = Materials::new();
    let snapshot = {
        let mut world = simulation(&materials, StorageLimits::default(), default_events(true));
        let prefix = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
        assert!(prefix.is_complete(), "{:?}", prefix.halt);
        world.snapshot()
    };
    let mut first = snapshot.fork().unwrap();
    let mut second = snapshot.clone().fork().unwrap();
    let a = first.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    let b = second.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(a.is_complete(), "{:?}", a.halt);
    assert!(b.is_complete(), "{:?}", b.halt);
    assert_eq!(fingerprint(&first), fingerprint(&second));
    assert_eq!(receipts(&a), receipts(&b));
}

#[test]
fn restoring_retains_consumed_event_ids_and_the_same_time_execution_frontier() {
    let materials = Materials::new();
    let consumed = event(HOUR_NS, PriorityClass::Collect, "collected-before-checkpoint",
        Action::Observe { label: "sample".into() });
    let mut world = simulation(&materials, StorageLimits::default(), vec![consumed.clone()]);
    let first = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(first.is_complete(), "{:?}", first.halt);
    let snapshot = world.snapshot();
    let later = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(later.is_complete(), "{:?}", later.halt);
    world.restore(&snapshot).unwrap();
    let mut branch = snapshot.fork().unwrap();
    for restored in [&mut world, &mut branch] {
        let before = fingerprint(restored);
        assert!(matches!(restored.enqueue(vec![consumed.clone()]),
            Err(QueueError::DuplicateId(id)) if id == consumed.key().id));
        assert_eq!(fingerprint(restored), before);
        let retroactive = event(HOUR_NS, PriorityClass::Commit, "earlier-class-after-restore",
            Action::Mode { distillate: true });
        assert!(matches!(restored.enqueue(vec![retroactive]),
            Err(QueueError::BeforeAcknowledgedOrder(_))));
        assert_eq!(fingerprint(restored), before);
        let same_time = restored.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
        assert!(same_time.is_complete());
        assert!(same_time.boundaries.is_empty());
        assert_eq!(restored.driver().handled.len(), 1);
    }
}

#[test]
fn restoring_after_a_refused_boundary_preserves_charged_work_and_retries_once() {
    let materials = Materials::new();
    let pending = event(HOUR_NS, PriorityClass::Collect, "budgeted-observation",
        Action::Observe { label: "sample".into() });
    let mut world = simulation(&materials, StorageLimits::default(), vec![pending]);
    let snapshot = world.snapshot();
    let before = fingerprint(&world);
    let mut meter = Meter(1000);
    let refused = world.advance_until(SimTimeNs(HOUR_NS),
        AdvanceBudget { max_boundaries: 16, max_events: 0 }, &mut meter);
    assert!(matches!(refused.halt,
        Some(AdvanceError::BudgetExhausted { kind: BudgetKind::Events, .. })));
    assert_eq!(fingerprint(&world), before);
    let charged = meter.0;
    assert!(charged < 1000);
    world.restore(&snapshot).unwrap();
    assert_eq!(meter.0, charged);
    let replay = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
    assert!(replay.is_complete(), "{:?}", replay.halt);
    assert_eq!(world.driver().handled.len(), 1);
    assert_eq!(world.state().settled_intervals(), 1);
    assert!(meter.0 < charged);
}

#[test]
fn snapshot_restores_private_delayed_readings_and_the_actor_wake_transcript() {
    let materials = observed::Materials::new();
    let mut world = observed::simulation(&materials,
        observed::events(observed::ANNOUNCED_RELEASE, true));
    let prefix = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(prefix.is_complete(), "{:?}", prefix.halt);
    let snapshot = world.snapshot();
    let before = fingerprint(&world);
    let pending = world.observe(&observed::planner()).unwrap().encode();
    let first = world.advance_until(observed::ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(first.is_complete(), "{:?}", first.halt);
    let accepted = fingerprint(&world);
    let delivered = world.observe(&observed::planner()).unwrap();
    assert!(matches!(&delivered.channels()[0].1.state,
        KnowledgeState::Known { value, estimated: false }
            if value.num() == (514 * FG_PER_GRAM) as i128 && value.den().get() == 1));
    let transcript: Vec<_> = world.driver().wakes().iter().map(|wake| wake.encode()).collect();

    world.restore(&snapshot).unwrap();
    assert_eq!(fingerprint(&world), before);
    assert_eq!(world.observe(&observed::planner()).unwrap().encode(), pending);
    assert_eq!(world.driver().wakes().len(), 1);
    let replay = world.advance_until(observed::ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    assert!(replay.is_complete(), "{:?}", replay.halt);
    assert_eq!(fingerprint(&world), accepted);
    assert_eq!(world.observe(&observed::planner()).unwrap().encode(), delivered.encode());
    assert_eq!(world.driver().wakes().iter().map(|wake| wake.encode()).collect::<Vec<_>>(), transcript);
    assert_eq!(receipts(&replay), receipts(&first));
}

#[test]
fn snapshot_restores_finite_fifo_source_and_physical_period_accounting_together() {
    let materials = linefill::Materials::new();
    let mut world = linefill::simulation(&materials, linefill::Scenario::Flow);
    let prefix = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(prefix.is_complete(), "{:?}", prefix.halt);
    let snapshot = world.snapshot();
    let before = fingerprint(&world);
    let carrier_before = (world.driver().line().digest(), world.driver().line().head(),
        world.driver().line().mass_fg());
    assert!(carrier_before.2 > 0);
    assert_eq!(world.driver().line().front().unwrap().id(), &linefill::interface_lot());
    assert_eq!(world.driver().delivered().len(), 1);

    let first = world.advance_until(SimTimeNs(6 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(first.is_complete(), "{:?}", first.halt);
    let accepted = fingerprint(&world);
    let delivered = world.driver().delivered().to_vec();
    let carrier_after = (world.driver().line().digest(), world.driver().line().head());
    assert_eq!(world.driver().line().mass_fg(), 0);
    assert_eq!(delivered.len(), 3);
    assert_eq!(world.state().farm().tank(&linefill::tank(1)).unwrap().mass_fg(), 0);

    world.restore(&snapshot).unwrap();
    assert_eq!(fingerprint(&world), before);
    assert_eq!((world.driver().line().digest(), world.driver().line().head(),
        world.driver().line().mass_fg()), carrier_before);
    assert_eq!(world.driver().delivered().len(), 1);
    assert_eq!(world.driver().line().front().unwrap().id(), &linefill::interface_lot());
    let replay = world.advance_until(SimTimeNs(6 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(replay.is_complete(), "{:?}", replay.halt);
    assert_eq!(fingerprint(&world), accepted);
    assert_eq!(world.driver().delivered(), delivered.as_slice());
    assert_eq!((world.driver().line().digest(), world.driver().line().head()), carrier_after);
    assert_eq!(receipts(&replay), receipts(&first));
}

/// A planted violation of the trusted driver's clone contract. Snapshot
/// validation must not accept a fork whose control state differs from its
/// retained accepted digest. The underlying physical fixture is unchanged.
struct DriftingClone<'a> {
    inner: scheduled::Driver<'a>,
    generation: u64,
}

impl Clone for DriftingClone<'_> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone(), generation: self.generation + 1 }
    }
}

impl<'a> OperationalDriver<'a> for DriftingClone<'a> {
    type Event = Action;
    type Error = scheduled::DriverError;

    fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(self.inner.digest().as_bytes());
        bytes.field(&self.generation.to_le_bytes());
        Digest32::of("forl.checkpoint-test.drifting-clone.v1", &bytes.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'a>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.inner.next_interval_boundary(state, meter)
    }

    fn settle_interval(&mut self, state: &mut OperationalState<'a>, end: SimTimeNs,
        meter: &mut dyn WorkMeter) -> Result<SettlementResult, Self::Error>
    {
        self.inner.settle_interval(state, end, meter)
    }

    fn handle_event(&mut self, state: &mut OperationalState<'a>, event: &ScheduledEvent<Action>,
        meter: &mut dyn WorkMeter) -> Result<EventOutcome<Action>, Self::Error>
    {
        self.inner.handle_event(state, event, meter)
    }
}

#[test]
fn a_digest_changing_driver_clone_cannot_be_restored_or_forked() {
    let materials = Materials::new();
    let native = simulation(&materials, StorageLimits::default(), Vec::new());
    let mut world = OperationalSimulation::new(native.state().clone(),
        DriftingClone { inner: native.driver().clone(), generation: 0 },
        native.queue().priority_order().clone(), native.clocks().clone(), Vec::new()).unwrap();
    let before = fingerprint(&world);
    assert!(matches!(world.fork(), Err(SnapshotError::StateMismatch { .. })));
    assert_eq!(fingerprint(&world), before);
    let snapshot = world.snapshot();
    assert!(matches!(snapshot.fork(), Err(SnapshotError::StateMismatch { .. })));
    assert!(matches!(world.restore(&snapshot), Err(SnapshotError::StateMismatch { .. })));
    assert_eq!(fingerprint(&world), before);
}
