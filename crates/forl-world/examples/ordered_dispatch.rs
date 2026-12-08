//! A standing order controls native receiving from its owner's released data.
//!
//! A Class-9 installation programs later Class-7 checks; no new actor decision
//! is needed when the delayed stock sample arrives. Direct actions and order
//! operations share one wake batch and resource ledger. This is a synthetic,
//! in-memory execution example, without production authority or durable notices.
#[allow(dead_code)]
#[path = "observed_dispatch.rs"]
mod observed;

pub use observed::{
    ANNOUNCED_RELEASE, FG_PER_GRAM, HOUR_NS, Materials, Meter, channel, generous_budget,
    planner, tank, world_id,
};
use forl_clock::{PriorityClass, PriorityOrder, ScheduledEvent};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::canon::{Canon, Opaque};
use forl_gym_contract::observation_types::{
    Digest32, Encoder, KnowledgeState, Rational, SeatId, SimDurationNs, SimTimeNs,
};
use forl_gym_contract::policy::{
    ActionKind, BoundedAction, ChannelDomain, ChannelDomains, CmpOp, Comparison,
    CriticalTriggerRef, EnvelopeRef, Guard, GuardAction, IrCost, OrderScope, PolicyIr,
    SafeFallbackRef, StandingOrder,
};
use forl_gym_contract::{ActuatorRef, StandingOrderId, WakeTrigger};
use forl_gym_contract::policy::StandingOrderOp;
use forl_observe::{ActorSnapshot, ObservationTimeline};
use forl_tankage::TankAvailability;
use forl_world::commands::{CommandError, CommandScope, NativeCommand, NativeCommandRuntime};
use forl_world::decisions::{
    DecisionAction, DecisionAdapter, DecisionAdmissionError, DecisionError, DecisionOutcome,
    DecisionRefusal, DecisionRequest, DecisionSeat, MoveFailure, QueuedDecision,
    ResourceClaim, WakeContext,
};
use forl_world::observations::ObservationDriver;
use forl_world::orders::{
    CriticalGuard, OrderActionKind, OrderAdapter, OrderError, OrderEvent, OrderNotice,
    OrderOutcome, OrderRuntimeLimits, ScopeDefinition,
};
use forl_world::scheduling::{
    EventOutcome, OperationalDriver, OperationalEffect, OperationalInput, OperationalSimulation,
};
use forl_world::{OperatingTankAvailabilityError, OperatingTankAvailabilityTransition, OperationalState};
use forl_world::SettlementResult;

pub const STOP_THRESHOLD_FG: u128 = 500 * FG_PER_GRAM;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    OnTime,
    Late,
    Hidden,
    Expiring,
    FallbackInfeasible,
    Replace,
    Revoke,
    FatalAfterChange,
    BudgetAfterChange,
    PolicyBudget,
    DirectBeforeRevoke,
    RevokeBeforeDirect,
    External,
}

impl Scenario {
    fn tag(self) -> u8 {
        match self {
            Self::OnTime => 0,
            Self::Late => 1,
            Self::Hidden => 2,
            Self::Expiring => 3,
            Self::FallbackInfeasible => 4,
            Self::Replace => 5,
            Self::Revoke => 6,
            Self::FatalAfterChange => 7,
            Self::BudgetAfterChange => 8,
            Self::PolicyBudget => 9,
            Self::DirectBeforeRevoke => 10,
            Self::RevokeBeforeDirect => 11,
            Self::External => 12,
        }
    }

    pub fn release_at(self) -> SimTimeNs {
        match self {
            Self::Late | Self::Hidden => SimTimeNs(ANNOUNCED_RELEASE.0 + 1),
            Self::FallbackInfeasible => SimTimeNs(3 * HOUR_NS),
            _ => ANNOUNCED_RELEASE,
        }
    }

    fn announce(self) -> bool { self != Self::Hidden }

    fn receiving_limit_fg(self) -> u128 {
        if self == Self::FallbackInfeasible { 1000 * FG_PER_GRAM } else { 2000 * FG_PER_GRAM }
    }
}

#[derive(Clone)]
pub enum Command {
    SetReceiving(bool),
    Abstain,
}

/// A host-authenticated, zero-simulated-latency response to an accepted wake.
/// The queued moves still undergo their real Class-9 execution checks.
#[derive(Clone)]
pub struct Submission {
    pub seat: SeatId,
    pub wake: Digest32,
    pub requests: Vec<DecisionRequest<NativeCommand<Command>>>,
}

#[derive(Debug)]
pub enum SubmissionError {
    NotWaiting,
    Admission(DecisionAdmissionError),
    WorkStopped(Stop),
}

impl DecisionAction for Command {
    fn digest(&self) -> Digest32 {
        let bytes = match self {
            Self::SetReceiving(receiving) => [0, u8::from(*receiving)],
            Self::Abstain => [1, 0],
        };
        Digest32::of("forl.ordered-dispatch.direct.v1", &bytes)
    }
}

fn receiving_claim() -> ResourceClaim {
    ResourceClaim::named("tank", "product-tank-3")
}

impl<'world> DecisionAdapter<'world, Command> for NativeControl {
    type Error = ControlError;

    fn digest(&self) -> Digest32 { self.identity() }

    fn claims(
        &self,
        _: &OperationalState<'world>,
        wake: &WakeContext,
        command: &Command,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        if wake.seat() != &planner() || wake.role() != "Planner" {
            return Err(MoveFailure::Refused(DecisionRefusal::AccessDenied));
        }
        Ok(match command {
            Command::SetReceiving(_) => vec![receiving_claim()],
            Command::Abstain => Vec::new(),
        })
    }

    fn apply(
        &mut self,
        state: &mut OperationalState<'world>,
        _: &WakeContext,
        command: &Command,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        match command {
            Command::SetReceiving(receiving) =>
                self.apply_checked(state, &order(self.scenario), &action(*receiving), meter),
            Command::Abstain => Ok(OperationalEffect::Observation(command.digest())),
        }
    }
}

impl<'world> OrderAdapter<'world> for NativeControl {
    type Error = ControlError;

    fn digest(&self) -> Digest32 { self.identity() }

    fn apply(
        &mut self,
        state: &mut OperationalState<'world>,
        order: &StandingOrder,
        action: &BoundedAction,
        _kind: OrderActionKind,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        self.apply_checked(state, order, action, meter)
    }
}

fn scope_definition(scenario: Scenario) -> ScopeDefinition {
    ScopeDefinition {
        scope: scope(),
        seats: [planner()].into_iter().collect(),
        domains: domains(),
        actions: vec![action(false), action(true)],
        limits: limits(scenario),
        fallback: fallback_ref(),
        fallback_action: action(true),
        reference_action: action(false),
        critical: vec![CriticalGuard {
            reference: critical(),
            guard: Guard { comparisons: vec![Comparison {
                terms: vec![(channel(), Rational::from_int(1))],
                op: CmpOp::Ge,
                rhs: Rational::from_int((1000 * FG_PER_GRAM) as i128),
            }] },
        }],
    }
}

#[derive(Clone)]
pub enum Event {
    Observation(observed::Action),
    Order(OrderEvent),
    Command(QueuedDecision<NativeCommand<Command>>),
}

impl Event {
    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::Observation(action) => {
                out.field(&[0]);
                out.field(action.digest().as_bytes());
            }
            Self::Order(event) => {
                out.field(&[1]);
                out.field(event.digest().as_bytes());
            }
            Self::Command(command) => {
                out.field(&[2]);
                out.field(command.digest().as_bytes());
            }
        }
        Digest32::of("forl.ordered-dispatch.event.v1", &out.into_bytes())
    }
}

fn wrap<T>(event: ScheduledEvent<T>, payload: impl FnOnce(T) -> Event) -> ScheduledEvent<Event> {
    let key = event.key();
    let within = event.within().clone();
    let payload = payload(event.into_payload());
    ScheduledEvent::new(key, within, payload.digest(), payload)
}

pub fn publication(at: SimTimeNs, name: &str) -> ScheduledEvent<Event> {
    wrap(observed::event(at, PriorityClass::Release, name, observed::Action::Publish), Event::Observation)
}

#[derive(Debug)]
pub enum DriverError {
    Observed(observed::DriverError),
    Admission(DecisionAdmissionError),
    Order(OrderError<ControlError>),
    Command(DecisionError<CommandError<ControlError>>),
    AwaitingActor { at: SimTimeNs },
}

/// The runtime, native adapter and output buffers are plain owned clone state.
/// No callback emits a notice or actor transcript before boundary acceptance.
#[derive(Clone)]
pub struct Driver<'world> {
    inner: observed::Driver<'world>,
    commands: NativeCommandRuntime<NativeControl>,
    scenario: Scenario,
    outcomes: Vec<OrderOutcome>,
    command_outcomes: Vec<DecisionOutcome>,
    pending_wake: Option<WakeContext>,
    operations: u64,
    wake_action_counts: Vec<usize>,
}

impl Driver<'_> {
    pub fn wakes(&self) -> &[ActorSnapshot] { self.inner.wakes() }
    pub fn outcomes(&self) -> &[OrderOutcome] { &self.outcomes }
    pub fn command_outcomes(&self) -> &[DecisionOutcome] { &self.command_outcomes }
    pub fn pending_wake(&self) -> Option<&WakeContext> { self.pending_wake.as_ref() }
    pub fn operation_count(&self) -> u64 { self.operations }
    pub fn wake_action_counts(&self) -> &[usize] { &self.wake_action_counts }
    pub fn applied_changes(&self) -> usize { self.commands.control().changes.len() }
    pub fn accepted_checks(&self) -> usize { self.commands.control().accepted.len() }
    pub fn is_blocked(&self) -> bool { self.commands.orders().is_blocked(scope()) }
    pub fn notices(&self) -> Vec<OrderNotice> { self.commands.orders().notices(&planner()) }
    pub fn orders_digest(&self) -> Digest32 { self.commands.orders().evaluator_digest() }
    pub fn commands_digest(&self) -> Digest32 { self.commands.evaluator_digest() }

    fn on_wake(&mut self, at: SimTimeNs) -> Result<Vec<ScheduledEvent<Event>>, DriverError> {
        self.wake_action_counts.push(self.outcomes.iter().filter(|outcome|
            outcome.action_kind().is_some()).count());
        if self.scenario == Scenario::External {
            let wake = self.commands.issue_wake(self.inner.observations(), &planner(), at)
                .map_err(DriverError::Admission)?;
            self.pending_wake = Some(wake);
            return Ok(Vec::new());
        }
        let operation = if at == SimTimeNs(0) && self.operations == 0 {
            Some(StandingOrderOp::Install(order(self.scenario)))
        } else if at == SimTimeNs(HOUR_NS) && self.operations == 1 {
            match self.scenario {
                Scenario::Replace => {
                    let mut next = order(self.scenario);
                    next.id = replacement_id();
                    next.expires = SimTimeNs(4 * HOUR_NS);
                    next.renew_lead_ns = SimDurationNs(HOUR_NS);
                    next.rule.rules[0].guard.comparisons[0].rhs =
                        Rational::from_int((2000 * FG_PER_GRAM) as i128);
                    next.escalate_when = vec![WakeTrigger::OrderFallbackFired {
                        order: replacement_id(), infeasible: true,
                    }];
                    Some(StandingOrderOp::Replace { supersedes: order_id(), next })
                }
                Scenario::Revoke | Scenario::DirectBeforeRevoke | Scenario::RevokeBeforeDirect => Some(StandingOrderOp::Revoke {
                    id: order_id(), reason: "synthetic owner revocation".into(),
                }),
                _ => None,
            }
        } else {
            None
        };
        let mut actions = match operation {
            None => vec![NativeCommand::Direct(Command::Abstain)],
            Some(operation) => {
                self.operations += 1;
                vec![NativeCommand::Order(operation)]
            }
        };
        if at == SimTimeNs(HOUR_NS) {
            match self.scenario {
                Scenario::DirectBeforeRevoke =>
                    actions.insert(0, NativeCommand::Direct(Command::SetReceiving(false))),
                Scenario::RevokeBeforeDirect =>
                    actions.push(NativeCommand::Direct(Command::SetReceiving(false))),
                _ => {}
            }
        }
        let wake = self.commands.issue_wake(self.inner.observations(), &planner(), at)
            .map_err(DriverError::Admission)?;
        let requests = actions.into_iter().map(|action|
            DecisionRequest { action, citations: Vec::new() }).collect();
        let events = self.commands.queue_batch(&planner(), wake.id(), at, requests)
            .map_err(DriverError::Admission)?;
        Ok(events.into_iter().map(|event| wrap(event, Event::Command)).collect())
    }
}

impl<'world> ObservationDriver<'world> for Driver<'world> {
    fn observations(&self) -> &ObservationTimeline { self.inner.observations() }
}

impl<'world> OperationalInput<'world> for Driver<'world> {
    type Input = Submission;
    type InputError = SubmissionError;

    fn admit_input(
        &mut self,
        state: &OperationalState<'world>,
        submission: Submission,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event>>, Self::InputError> {
        meter.charge(WorkUnits(1)).map_err(SubmissionError::WorkStopped)?;
        let pending = self.pending_wake.as_ref().ok_or(SubmissionError::NotWaiting)?;
        if pending.seat() != &submission.seat || pending.id() != submission.wake
            || pending.at() != state.now()
        {
            return Err(SubmissionError::Admission(DecisionAdmissionError::InvalidWake));
        }
        let events = self.commands.queue_batch(
            &submission.seat, submission.wake, state.now(), submission.requests,
        ).map_err(SubmissionError::Admission)?;
        let operations = events.iter()
            .filter(|event| matches!(event.payload().action(), NativeCommand::Order(_))).count();
        self.operations += operations as u64;
        self.pending_wake = None;
        Ok(events.into_iter().map(|event| wrap(event, Event::Command)).collect())
    }
}

impl<'world> OperationalDriver<'world> for Driver<'world> {
    type Event = Event;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.inner.digest().as_bytes());
        out.field(self.commands.evaluator_digest().as_bytes());
        out.field(&[self.scenario.tag()]);
        out.field(&self.operations.to_le_bytes());
        for outcome in &self.outcomes { out.field(outcome.digest().as_bytes()); }
        for outcome in &self.command_outcomes { out.field(outcome.digest().as_bytes()); }
        match &self.pending_wake {
            None => out.field(&[0]),
            Some(wake) => {
                out.field(&[1]);
                out.field(wake.id().as_bytes());
                out.field(wake.snapshot().digest().as_bytes());
            }
        }
        for count in &self.wake_action_counts { out.field(&(*count as u64).to_le_bytes()); }
        Digest32::of("forl.ordered-dispatch.driver.v1", &out.into_bytes())
    }

    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'world>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        if let Some(wake) = &self.pending_wake {
            return Err(DriverError::AwaitingActor { at: wake.at() });
        }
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
            Event::Order(order_event) => {
                let dispatched = self.commands.handle_order_event(
                    state, self.inner.observations(), event.key(), event.within(), order_event,
                    meter,
                ).map_err(DriverError::Order)?;
                self.outcomes.push(dispatched.outcome);
                Ok(EventOutcome {
                    effect: dispatched.effect,
                    generated: dispatched.generated.into_iter().map(|event| wrap(event, Event::Order)).collect(),
                })
            }
            Event::Command(command) => {
                let dispatched = self.commands.execute(
                    state, self.inner.observations(), event.key(), event.within(), command, meter,
                ).map_err(DriverError::Command)?;
                self.command_outcomes.push(dispatched.outcome);
                if let Some(outcome) = dispatched.order_outcome { self.outcomes.push(outcome); }
                Ok(EventOutcome {
                    effect: dispatched.effect,
                    generated: dispatched.generated.into_iter().map(|event| wrap(event, Event::Order)).collect(),
                })
            }
        }
    }
}

pub fn simulation<'world>(
    materials: &'world Materials,
    scenario: Scenario,
    reverse_events: bool,
) -> OperationalSimulation<'world, Driver<'world>> {
    let base = observed::simulation(materials, Vec::new());
    let priority = PriorityOrder::canonical(vec!["Planner".into()]).unwrap();
    let cost = if scenario == Scenario::PolicyBudget { IrCost(0) } else { IrCost(64) };
    let commands = NativeCommandRuntime::new(
        world_id(), base.now(), priority.clone(),
        vec![DecisionSeat { seat: planner(), role: "Planner".into(), max_moves_per_wake: 8 }],
        vec![CommandScope { definition: scope_definition(scenario), claims: vec![receiving_claim()] }],
        OrderRuntimeLimits::default(), cost,
        NativeControl { scenario, accepted: Vec::new(), changes: Vec::new() },
    ).unwrap();
    let mut events: Vec<_> = observed::events(scenario.release_at(), scenario.announce())
        .into_iter().map(|event| wrap(event, Event::Observation)).collect();
    events.push(wrap(observed::event(
        SimTimeNs(0), PriorityClass::Wake, "install-native-standing-order", observed::Action::Wake,
    ), Event::Observation));
    for at in [SimTimeNs(HOUR_NS), ANNOUNCED_RELEASE] {
        events.push(wrap(commands.execution_event(scope(), at).unwrap(), Event::Order));
    }
    if reverse_events { events.reverse(); }
    OperationalSimulation::new(
        base.state().clone(),
        Driver {
            inner: base.driver().clone(),
            commands,
            scenario,
            outcomes: Vec::new(),
            command_outcomes: Vec::new(),
            pending_wake: None,
            operations: 0,
            wake_action_counts: Vec::new(),
        },
        priority,
        base.clocks().clone(),
        events,
    ).unwrap()
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 1 {
        return Err("expected [on-time|late|hidden|expires|fallback-infeasible|direct-first|revoke-first]".into());
    }
    let scenario = match args.first().map(String::as_str).unwrap_or("on-time") {
        "on-time" => Scenario::OnTime,
        "late" => Scenario::Late,
        "hidden" => Scenario::Hidden,
        "expires" => Scenario::Expiring,
        "fallback-infeasible" => Scenario::FallbackInfeasible,
        "direct-first" => Scenario::DirectBeforeRevoke,
        "revoke-first" => Scenario::RevokeBeforeDirect,
        _ => return Err("expected on-time, late, hidden, expires, fallback-infeasible, direct-first or revoke-first".into()),
    };
    let materials = Materials::new();
    let mut world = simulation(&materials, scenario, false);
    let horizon = if matches!(scenario, Scenario::DirectBeforeRevoke | Scenario::RevokeBeforeDirect) {
        SimTimeNs(HOUR_NS)
    } else {
        ANNOUNCED_RELEASE
    };
    let report = world.advance_until(horizon, generous_budget(), &mut Meter(1000));
    if !report.is_complete() {
        return Err("native standing-order scenario did not complete".into());
    }
    // These are safe owner acknowledgements. No private runtime digest or live
    // inventory is printed, and no callback wrote output from tentative work.
    for snapshot in world.driver().wakes() {
        for (channel, value) in snapshot.channels() {
            let at = snapshot.query().available_through().0;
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
    for outcome in world.driver().outcomes() {
        if let Some(kind) = outcome.action_kind() {
            let action = match kind {
                OrderActionKind::Rule { .. } => "rule",
                OrderActionKind::Fallback => "fallback",
                OrderActionKind::Reference => "reference",
            };
            println!(
                "lane=synthetic gate_eligible=false at_ns={} source={action} status={:?} scope_blocked={}",
                outcome.at().0, outcome.status(), outcome.is_blocked(),
            );
        }
    }
    for notice in world.driver().notices() {
        println!(
            "lane=synthetic gate_eligible=false at_ns={} owner_notice={:?}",
            notice.at().0, notice.kind(),
        );
    }
    for outcome in world.driver().command_outcomes() {
        println!(
            "lane=synthetic gate_eligible=false at_ns={} move_index={} applied={} refusal_code={}",
            outcome.at().0, outcome.identity().index, outcome.is_applied(),
            outcome.refusal().map_or(0, DecisionRefusal::code),
        );
    }
    println!(
        "lane=synthetic gate_eligible=false submitted_operations={} owner_notices={}",
        world.driver().operation_count(), world.driver().notices().len(),
    );
    Ok(())
}

pub fn order_id() -> StandingOrderId {
    StandingOrderId::parse("product-receiving-order-1").unwrap()
}

pub fn replacement_id() -> StandingOrderId {
    StandingOrderId::parse("product-receiving-order-2").unwrap()
}

pub fn scope() -> OrderScope {
    OrderScope(Digest32::of("forl.ordered-dispatch.scope.v1", b"product-tank-receiving"))
}

pub fn actuator() -> ActuatorRef {
    ActuatorRef::parse("product-tank-3-receiving").unwrap()
}

pub fn limits(scenario: Scenario) -> EnvelopeRef {
    EnvelopeRef(Digest32::of("forl.ordered-dispatch.envelope.v1", &scenario.receiving_limit_fg().to_le_bytes()))
}

pub fn fallback_ref() -> SafeFallbackRef {
    SafeFallbackRef(Digest32::of("forl.ordered-dispatch.fallback.v1", b"checked-keep-receiving"))
}

pub fn critical() -> CriticalTriggerRef {
    CriticalTriggerRef(Digest32::of("forl.ordered-dispatch.critical.v1", b"receiving-envelope-check"))
}

pub fn action(receiving: bool) -> BoundedAction {
    BoundedAction {
        kind: ActionKind::Setpoint,
        actuator: actuator(),
        body: Opaque {
            schema: "forl.synthetic.product-receiving".into(),
            version: 1,
            bytes: vec![u8::from(receiving)],
        },
    }
}

pub fn domains() -> ChannelDomains {
    [(channel(), ChannelDomain {
        lo: Some(Rational::from_int(0)),
        hi: Some(Rational::from_int((2000 * FG_PER_GRAM) as i128)),
        integer: true,
        max_age_ns: HOUR_NS as u64,
    })].into_iter().collect()
}

pub fn order(scenario: Scenario) -> StandingOrder {
    let expires = if scenario == Scenario::Expiring {
        ANNOUNCED_RELEASE
    } else {
        SimTimeNs(3 * HOUR_NS)
    };
    StandingOrder {
        id: order_id(),
        seat: planner(),
        scope: scope(),
        rule: PolicyIr {
            inputs: vec![channel()],
            outputs: vec![actuator()],
            rules: vec![GuardAction {
                guard: Guard { comparisons: vec![Comparison {
                    terms: vec![(channel(), Rational::from_int(1))],
                    op: CmpOp::Ge,
                    rhs: Rational::from_int(STOP_THRESHOLD_FG as i128),
                }] },
                action: action(false),
            }],
            counters: Vec::new(),
        },
        limits: limits(scenario),
        escalate_when: vec![WakeTrigger::OrderFallbackFired { order: order_id(), infeasible: true }],
        critical: Vec::new(),
        expires,
        renew_lead_ns: SimDurationNs(expires.0 - HOUR_NS),
        fallback: fallback_ref(),
        cost_bound: IrCost(64),
    }
}

#[derive(Debug)]
pub enum ControlError {
    Native(OperatingTankAvailabilityError),
    ScriptedFailure,
}

/// Both ordinary and fallback actions pass the same current physical check.
#[derive(Clone)]
struct NativeControl {
    scenario: Scenario,
    accepted: Vec<Digest32>,
    changes: Vec<Digest32>,
}

impl NativeControl {
    fn identity(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(&[self.scenario.tag()]);
        out.field(&self.scenario.receiving_limit_fg().to_le_bytes());
        for action in &self.accepted { out.field(action.as_bytes()); }
        out.field(&[255]);
        for receipt in &self.changes { out.field(receipt.as_bytes()); }
        Digest32::of("forl.ordered-dispatch.control.v1", &out.into_bytes())
    }

    fn apply_checked(
        &mut self,
        state: &mut OperationalState<'_>,
        order: &StandingOrder,
        command: &BoundedAction,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<ControlError>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        if order.scope != scope() || order.limits != limits(self.scenario)
            || command.kind != ActionKind::Setpoint || command.actuator != actuator()
            || command.body.schema != "forl.synthetic.product-receiving"
            || command.body.version != 1 || command.body.bytes.len() != 1
            || command.body.bytes[0] > 1
        {
            return Err(MoveFailure::Refused(DecisionRefusal::PrecheckFailed));
        }
        let availability = if command.body.bytes[0] == 1 {
            TankAvailability::InService
        } else {
            TankAvailability::OutOfService
        };
        let stock = state.farm().tank(&tank(3))
            .ok_or(MoveFailure::Refused(DecisionRefusal::PrecheckFailed))?;
        // This is the trusted execution precheck, separate from the policy's
        // delivered observation. An old safe fallback cannot bypass it.
        if availability == TankAvailability::InService
            && stock.mass_fg() > self.scenario.receiving_limit_fg()
        {
            return Err(MoveFailure::Refused(DecisionRefusal::HardRequirementBreach));
        }
        let digest = Digest32::of("forl.ordered-dispatch.command.v1", &command.canonical_bytes());
        self.accepted.push(digest);
        if stock.availability() == availability {
            return Ok(OperationalEffect::Observation(digest));
        }
        let operation = OperatingTankAvailabilityTransition {
            tank: tank(3),
            at: state.now(),
            expected_head: state.head(),
            availability,
            decision: digest,
        };
        let receipt = state.transition_tank_availability(operation)
            .map_err(|error| MoveFailure::Fatal(ControlError::Native(error)))?;
        self.changes.push(receipt.digest());
        match self.scenario {
            Scenario::FatalAfterChange => Err(MoveFailure::Fatal(ControlError::ScriptedFailure)),
            Scenario::BudgetAfterChange => {
                meter.charge(WorkUnits(u64::MAX)).map_err(MoveFailure::Stopped)?;
                Err(MoveFailure::Fatal(ControlError::ScriptedFailure))
            }
            _ => Ok(OperationalEffect::TankAvailability(receipt)),
        }
    }
}
