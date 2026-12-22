//! A released stock observation drives an actual native receiving stop.
//!
//! The actor policy receives only an owned K-level snapshot. At two hours its
//! latest delivered sample still contains the 514 g collected after one hour;
//! the policy cannot read the 1028 g now held by the native product tank. The
//! released sample exceeds its declared 500 g demonstration threshold, so it
//! requests a receiving stop. A later same-tank recovery request loses the
//! Class-9 claim while the accepted stop stays in force.
//!
//! Synthetic development example: no instrument calibration, production safety
//! policy, authority grant, full ActorPort or gym qualification is implied.
#[allow(clippy::duplicate_mod, reason = "examples and tests include each other's files by path")]
#[allow(dead_code)]
#[path = "observed_dispatch.rs"]
mod observed;

pub use observed::{
    ANNOUNCED_RELEASE, FG_PER_GRAM, HOUR_NS, Materials, Meter, channel, generous_budget,
    planner, tank, world_id,
};
use forl_clock::{PriorityClass, PriorityOrder, ScheduledEvent};
use forl_flowsheet::network::{WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{Digest32, Encoder, KnowledgeState, SimTimeNs};
use forl_observe::{ActorSnapshot, ObservationTimeline};
use forl_tankage::TankAvailability;
use forl_world::decisions::{
    DecisionAction, DecisionAdapter, DecisionAdmissionError, DecisionCoordinator,
    DecisionError, DecisionOutcome, DecisionRefusal, DecisionRequest, DecisionSeat,
    MoveFailure, QueuedDecision, ResourceClaim, WakeContext,
};
use forl_world::observations::ObservationDriver;
use forl_world::scheduling::{
    EventOutcome, OperationalDriver, OperationalEffect, OperationalSimulation,
};
use forl_world::{
    OperatingTankAvailabilityError, OperatingTankAvailabilityTransition, OperationalState,
    SettlementResult,
};

/// Explicit synthetic policy parameter, expressed in the channel's femtograms.
pub const STOP_THRESHOLD_FG: u128 = 500 * FG_PER_GRAM;

/// Fault modes are owned fixture configuration, never actor-provided claims.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    None,
    RefuseAfterChange,
    FailAfterChange,
    StopAfterChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlAction {
    Abstain,
    Receiving { tank: u8, availability: TankAvailability, fault: Fault },
}

impl ControlAction {
    fn receiving(number: u8, availability: TankAvailability, fault: Fault) -> Self {
        Self::Receiving { tank: number, availability, fault }
    }

    pub fn is_abstention(&self) -> bool {
        matches!(self, Self::Abstain)
    }
}

impl DecisionAction for ControlAction {
    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::Abstain => out.field(&[0]),
            Self::Receiving { tank: number, availability, fault } => {
                out.field(&[1]);
                // The same concrete TankId supplies the claim and transaction.
                out.field(tank(*number).as_str().as_bytes());
                out.field(&[match availability {
                    TankAvailability::InService => 0,
                    TankAvailability::OutOfService => 1,
                }]);
                out.field(&[match fault {
                    Fault::None => 0,
                    Fault::RefuseAfterChange => 1,
                    Fault::FailAfterChange => 2,
                    Fault::StopAfterChange => 3,
                }]);
            }
        }
        Digest32::of("forl.decided-dispatch.action.v1", &out.into_bytes())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    StopThenConflict,
    RefuseThenStop,
    FailAfterStop,
    BudgetAfterStop,
    OverCap,
}

impl Scenario {
    fn tag(self) -> u8 {
        match self {
            Self::StopThenConflict => 0,
            Self::RefuseThenStop => 1,
            Self::FailAfterStop => 2,
            Self::BudgetAfterStop => 3,
            Self::OverCap => 4,
        }
    }
}

/// Pure actor-side policy. Its arguments contain no native state, timeline,
/// evaluator digest, clock escape or unpublished observation buffer.
pub fn policy(snapshot: &ActorSnapshot, scenario: Scenario) -> Vec<ControlAction> {
    let stop = snapshot.channels().iter().any(|(id, channel_value)| {
        id == &channel()
            && matches!(&channel_value.state,
                KnowledgeState::Known { value, estimated: false }
                    if value.den().get() == 1 && value.num() >= STOP_THRESHOLD_FG as i128)
    });
    if !stop {
        return vec![ControlAction::Abstain];
    }
    let close = ControlAction::receiving(3, TankAvailability::OutOfService, Fault::None);
    let recover = ControlAction::receiving(3, TankAvailability::InService, Fault::None);
    match scenario {
        Scenario::StopThenConflict | Scenario::OverCap => vec![close, recover],
        Scenario::RefuseThenStop => vec![
            ControlAction::receiving(3, TankAvailability::OutOfService, Fault::RefuseAfterChange),
            close,
        ],
        // A different real tank avoids contention masking the intended fault.
        Scenario::FailAfterStop => vec![
            close,
            ControlAction::receiving(4, TankAvailability::OutOfService, Fault::FailAfterChange),
        ],
        Scenario::BudgetAfterStop => vec![
            close,
            ControlAction::receiving(4, TankAvailability::OutOfService, Fault::StopAfterChange),
        ],
    }
}

#[derive(Debug)]
pub enum ControlError {
    Native(OperatingTankAvailabilityError),
    ScriptedFailure,
}

/// This trusted adapter carries real native receipt identities only in its
/// private checkpoint. Public decision outcomes never contain these hashes.
#[derive(Clone, Default)]
struct NativeControl {
    changes: Vec<Digest32>,
}

impl<'world> DecisionAdapter<'world, ControlAction> for NativeControl {
    type Error = ControlError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        for digest in &self.changes {
            out.field(digest.as_bytes());
        }
        Digest32::of("forl.decided-dispatch.native-control.v1", &out.into_bytes())
    }

    fn claims(
        &self,
        _state: &OperationalState<'world>,
        _wake: &WakeContext,
        action: &ControlAction,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        Ok(match action {
            ControlAction::Abstain => Vec::new(),
            ControlAction::Receiving { tank: number, .. } => vec![ResourceClaim::named(
                "forl.decided-dispatch.tank",
                tank(*number).as_str(),
            )],
        })
    }

    fn apply(
        &mut self,
        state: &mut OperationalState<'world>,
        wake: &WakeContext,
        action: &ControlAction,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        let ControlAction::Receiving { tank: number, availability, fault } = action else {
            return Ok(OperationalEffect::Observation(action.digest()));
        };
        let mut decision = Encoder::new();
        decision.field(wake.id().as_bytes());
        decision.field(action.digest().as_bytes());
        let operation = OperatingTankAvailabilityTransition {
            tank: tank(*number),
            at: state.now(),
            expected_head: state.head(),
            availability: *availability,
            decision: Digest32::of("forl.decided-dispatch.native-decision.v1", &decision.into_bytes()),
        };
        let receipt = state.transition_tank_availability(operation)
            .map_err(|error| MoveFailure::Fatal(ControlError::Native(error)))?;
        self.changes.push(receipt.digest());
        match fault {
            Fault::None => Ok(OperationalEffect::TankAvailability(receipt)),
            Fault::RefuseAfterChange => Err(MoveFailure::Refused(DecisionRefusal::PrecheckFailed)),
            Fault::FailAfterChange => Err(MoveFailure::Fatal(ControlError::ScriptedFailure)),
            Fault::StopAfterChange => {
                // Charge after both candidate mutations to exercise rollback of
                // attempted work. Earlier charged units remain spent.
                meter.charge(WorkUnits(u64::MAX)).map_err(MoveFailure::Stopped)?;
                Err(MoveFailure::Fatal(ControlError::ScriptedFailure))
            }
        }
    }
}

#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Clone)]
pub enum Event {
    Observation(observed::Action),
    Decision(QueuedDecision<ControlAction>),
}

impl Event {
    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::Observation(action) => {
                out.field(&[0]);
                out.field(action.digest().as_bytes());
            }
            Self::Decision(decision) => {
                out.field(&[1]);
                out.field(decision.digest().as_bytes());
            }
        }
        Digest32::of("forl.decided-dispatch.event.v1", &out.into_bytes())
    }
}

fn wrap<T>(event: ScheduledEvent<T>, payload: impl FnOnce(T) -> Event) -> ScheduledEvent<Event> {
    let key = event.key();
    let within = event.within().clone();
    let payload = payload(event.into_payload());
    ScheduledEvent::new(key, within, payload.digest(), payload)
}

pub fn events(available: SimTimeNs, announce: bool) -> Vec<ScheduledEvent<Event>> {
    observed::events(available, announce).into_iter()
        .map(|event| wrap(event, Event::Observation)).collect()
}

/// A future read or decision boundary still requires explicit publication.
pub fn publication(at: SimTimeNs, name: &str) -> ScheduledEvent<Event> {
    wrap(observed::event(at, PriorityClass::Release, name, observed::Action::Publish), Event::Observation)
}

pub fn wake(at: SimTimeNs, name: &str) -> ScheduledEvent<Event> {
    wrap(observed::event(at, PriorityClass::Wake, name, observed::Action::Wake), Event::Observation)
}

#[derive(Debug)]
pub enum DriverError {
    Observed(observed::DriverError),
    Admission(DecisionAdmissionError),
    Decision(DecisionError<ControlError>),
}

/// All mutable state participates in the native scheduler's boundary clone.
#[derive(Clone)]
pub struct Driver<'world> {
    inner: observed::Driver<'world>,
    coordinator: DecisionCoordinator,
    control: NativeControl,
    scenario: Scenario,
    outcomes: Vec<(ControlAction, DecisionOutcome)>,
    batch_refusals: Vec<(SimTimeNs, usize, u8)>,
}

impl Driver<'_> {
    pub fn wakes(&self) -> &[ActorSnapshot] { self.inner.wakes() }
    pub fn outcomes(&self) -> &[(ControlAction, DecisionOutcome)] { &self.outcomes }
    pub fn batch_refusals(&self) -> &[(SimTimeNs, usize, u8)] { &self.batch_refusals }
    pub fn applied_changes(&self) -> usize { self.control.changes.len() }

    fn on_wake(&mut self, at: SimTimeNs) -> Result<Vec<ScheduledEvent<Event>>, DriverError> {
        let context = self.coordinator.issue_wake(self.inner.observations(), &planner(), at)
            .map_err(DriverError::Admission)?;
        let requests = policy(context.snapshot(), self.scenario).into_iter()
            .map(|action| DecisionRequest {
                action,
                citations: context.snapshot().citations().to_vec(),
            }).collect();
        let queued = match self.coordinator.queue_batch(&planner(), context.id(), at, requests) {
            Ok(queued) => queued,
            Err(DecisionAdmissionError::BatchOverCap { moves, cap }) => {
                // The original batch has no effects. A bounded abstention
                // completes this wake and permits later legitimate wakes.
                self.batch_refusals.push((at, moves, cap));
                self.coordinator.queue_batch(&planner(), context.id(), at, vec![DecisionRequest {
                    action: ControlAction::Abstain,
                    citations: Vec::new(),
                }]).map_err(DriverError::Admission)?
            }
            Err(error) => return Err(DriverError::Admission(error)),
        };
        Ok(queued.into_iter().map(|event| wrap(event, Event::Decision)).collect())
    }
}

impl<'world> ObservationDriver<'world> for Driver<'world> {
    fn observations(&self) -> &ObservationTimeline { self.inner.observations() }
}

impl<'world> OperationalDriver<'world> for Driver<'world> {
    type Event = Event;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.inner.digest().as_bytes());
        out.field(self.coordinator.evaluator_digest().as_bytes());
        out.field(self.control.digest().as_bytes());
        out.field(&[self.scenario.tag()]);
        for (action, outcome) in &self.outcomes {
            out.field(action.digest().as_bytes());
            out.field(outcome.digest().as_bytes());
        }
        for (at, moves, cap) in &self.batch_refusals {
            out.field(&at.0.to_le_bytes());
            out.field(&(*moves as u64).to_le_bytes());
            out.field(&[*cap]);
        }
        Digest32::of("forl.decided-dispatch.driver.v1", &out.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'world>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.inner.next_interval_boundary(state, meter).map_err(DriverError::Observed)
    }

    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'world>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        self.inner.settle_interval(state, end, meter).map_err(DriverError::Observed)
    }

    fn handle_event(
        &mut self,
        state: &mut OperationalState<'world>,
        event: &ScheduledEvent<Event>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Event>, Self::Error> {
        match event.payload() {
            Event::Observation(action) => {
                let native = ScheduledEvent::new(
                    event.key(), event.within().clone(), action.digest(), action.clone(),
                );
                let result = self.inner.handle_event(state, &native, meter)
                    .map_err(DriverError::Observed)?;
                let mut generated: Vec<_> = result.generated.into_iter()
                    .map(|event| wrap(event, Event::Observation)).collect();
                if matches!(action, observed::Action::Wake) {
                    generated.extend(self.on_wake(state.now())?);
                }
                Ok(EventOutcome { effect: result.effect, generated })
            }
            Event::Decision(decision) => {
                let executed = self.coordinator.execute(
                    state, self.inner.observations(), event.key(), event.within(), decision,
                    &mut self.control, meter,
                ).map_err(DriverError::Decision)?;
                self.outcomes.push((*decision.action(), executed.outcome));
                Ok(EventOutcome { effect: executed.effect, generated: Vec::new() })
            }
        }
    }
}

pub fn simulation<'world>(
    materials: &'world Materials,
    scenario: Scenario,
    events: Vec<ScheduledEvent<Event>>,
) -> OperationalSimulation<'world, Driver<'world>> {
    let base = observed::simulation(materials, Vec::new());
    let priority = PriorityOrder::canonical(vec!["Planner".into()]).unwrap();
    let coordinator = DecisionCoordinator::new(world_id(), base.now(), priority.clone(), vec![DecisionSeat {
        seat: planner(),
        role: "Planner".into(),
        max_moves_per_wake: if scenario == Scenario::OverCap { 1 } else { 8 },
    }]).unwrap();
    OperationalSimulation::new(
        base.state().clone(),
        Driver {
            inner: base.driver().clone(),
            coordinator,
            control: NativeControl::default(),
            scenario,
            outcomes: Vec::new(),
            batch_refusals: Vec::new(),
        },
        priority,
        base.clocks().clone(),
        events,
    ).unwrap()
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 1 {
        return Err("expected [on-time|late|hidden]".into());
    }
    let (available, announce) = match args.first().map(String::as_str).unwrap_or("on-time") {
        "on-time" => (ANNOUNCED_RELEASE, true),
        "late" => (SimTimeNs(ANNOUNCED_RELEASE.0 + 1), true),
        "hidden" => (SimTimeNs(ANNOUNCED_RELEASE.0 + 1), false),
        _ => return Err("expected on-time, late or hidden".into()),
    };
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::StopThenConflict, events(available, announce));
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    if !report.is_complete() {
        return Err("native decision scenario did not complete".into());
    }
    // Output only accepted actor snapshots and safe move acknowledgements.
    for wake in world.driver().wakes() {
        for (channel, value) in wake.channels() {
            let at = wake.query().available_through().0;
            match &value.state {
                KnowledgeState::Known { value, .. } => println!(
                    "lane=synthetic gate_eligible=false at_ns={at} channel={} state=Known mass_fg={}/{}",
                    channel.as_str(), value.num(), value.den().get(),
                ),
                KnowledgeState::Pending { .. } => println!(
                    "lane=synthetic gate_eligible=false at_ns={at} channel={} state=Pending",
                    channel.as_str(),
                ),
                _ => println!(
                    "lane=synthetic gate_eligible=false at_ns={at} channel={} state=NoUsableReading",
                    channel.as_str(),
                ),
            }
        }
    }
    for (action, outcome) in world.driver().outcomes() {
        let request = match action {
            ControlAction::Abstain => "abstain",
            ControlAction::Receiving { availability: TankAvailability::OutOfService, .. } => "stop_receiving",
            ControlAction::Receiving { availability: TankAvailability::InService, .. } => "recover_receiving",
        };
        match outcome.refusal() {
            None => println!(
                "lane=synthetic gate_eligible=false at_ns={} move={} request={request} outcome=applied",
                outcome.at().0, outcome.identity().index,
            ),
            Some(refusal) => println!(
                "lane=synthetic gate_eligible=false at_ns={} move={} request={request} outcome=refused code={} subcase={} exit={}",
                outcome.at().0, outcome.identity().index, refusal.code(),
                refusal.subcase().unwrap_or("none"), refusal.exit_code(),
            ),
        }
    }
    Ok(())
}
