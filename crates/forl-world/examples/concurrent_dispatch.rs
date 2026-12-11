//! Concurrent external actors submit one native decision round.
//!
//! Hse and two Planner seats receive separate frozen observation views. Replies
//! are collected outside the canonical simulation; only the complete round is
//! admitted, once, before Class 9 applies its declared role/seat/move order.
//! This synthetic in-memory host declares zero simulated latency explicitly.
#[allow(dead_code)]
#[path = "observed_dispatch.rs"]
mod observed;

pub use observed::{
    ANNOUNCED_RELEASE, FG_PER_GRAM, HOUR_NS, Materials, Meter, channel, generous_budget,
    planner, tank, world_id,
};
use forl_clock::{ClockName, EventKey, PriorityClass, PriorityOrder, ScheduledEvent};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::canon::Canon;
use forl_gym_contract::observation_types::{
    Digest32, Encoder, KnowledgeState, ObservationPage, ObservationPageLimits, Rational, SeatId, SimTimeNs,
};
use forl_gym_contract::policy::{BoundedAction, IrCost, StandingOrder};
use forl_gym_contract::DecisionServiceModel;
use forl_observe::ObservationTimeline;
use forl_tankage::TankAvailability;
use forl_world::commands::{
    ActorWake, CommandError, CompletedWakeRound, NativeCommand, NativeCommandRuntime,
    WakeObservationError, WakeRound, WakeRoundError, WakeRoundLimits,
};
use forl_world::decisions::{
    DecisionAction, DecisionAdapter, DecisionError, DecisionOutcome, DecisionRefusal,
    DecisionRequest, DecisionRoundError, DecisionSeat, MoveFailure, QueuedDecision,
    ResourceClaim, WakeContext,
};
use forl_world::observations::ObservationDriver;
use forl_world::orders::{
    OrderActionKind, OrderAdapter, OrderError, OrderEvent, OrderNotice, OrderRuntimeLimits,
};
use forl_world::scheduling::{
    EventOutcome, OperationalDriver, OperationalEffect, OperationalInput, OperationalSimulation,
    WakeAdvanceStop,
};
use forl_world::wakes::{NativeWakeRuntime, WakeError, WakeEvent, WakeRuntimeLimits, WakeSeat};
use forl_world::{
    OperatingTankAvailabilityError, OperatingTankAvailabilityTransition, OperationalState,
    SettlementResult,
};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_MOVES_PER_WAKE: u8 = 8;

pub fn hse() -> SeatId { SeatId::parse("seat-hse-1").unwrap() }
pub fn planner_peer() -> SeatId { SeatId::parse("seat-planner-2").unwrap() }
pub fn seats() -> Vec<SeatId> { vec![hse(), planner(), planner_peer()] }

fn role(seat: &SeatId) -> Option<&'static str> {
    if seat == &hse() { Some("Hse") }
    else if seat == &planner() || seat == &planner_peer() { Some("Planner") }
    else { None }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    SetReceiving(bool),
}

impl DecisionAction for Command {
    fn digest(&self) -> Digest32 {
        let Self::SetReceiving(receiving) = self;
        Digest32::of("forl.concurrent-dispatch.command.v1", &[u8::from(*receiving)])
    }
}

#[derive(Debug)]
pub enum ControlError {
    Native(OperatingTankAvailabilityError),
}

#[derive(Clone, Default)]
struct NativeControl {
    changes: Vec<Digest32>,
}

impl NativeControl {
    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        for change in &self.changes { out.field(change.as_bytes()); }
        Digest32::of("forl.concurrent-dispatch.control.v1", &out.into_bytes())
    }
}

impl<'world> DecisionAdapter<'world, Command> for NativeControl {
    type Error = ControlError;

    fn digest(&self) -> Digest32 { NativeControl::digest(self) }

    fn claims(
        &self,
        _: &OperationalState<'world>,
        wake: &WakeContext,
        _: &Command,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        if role(wake.seat()) != Some(wake.role()) {
            return Err(MoveFailure::Refused(DecisionRefusal::AccessDenied));
        }
        Ok(vec![ResourceClaim::named("tank", tank(3).as_str())])
    }

    fn apply(
        &mut self,
        state: &mut OperationalState<'world>,
        wake: &WakeContext,
        command: &Command,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        let Command::SetReceiving(receiving) = command;
        let availability = if *receiving {
            TankAvailability::InService
        } else {
            TankAvailability::OutOfService
        };
        let stock = state.farm().tank(&tank(3))
            .ok_or(MoveFailure::Refused(DecisionRefusal::PrecheckFailed))?;
        if stock.availability() == availability {
            return Ok(OperationalEffect::Observation(command.digest()));
        }
        let mut identity = Encoder::new();
        identity.field(wake.id().as_bytes());
        identity.field(command.digest().as_bytes());
        let transition = OperatingTankAvailabilityTransition {
            tank: tank(3), at: state.now(), expected_head: state.head(),
            availability,
            decision: Digest32::of("forl.concurrent-dispatch.decision.v1", &identity.into_bytes()),
        };
        let receipt = state.transition_tank_availability(transition)
            .map_err(|error| MoveFailure::Fatal(ControlError::Native(error)))?;
        self.changes.push(receipt.digest());
        Ok(OperationalEffect::TankAvailability(receipt))
    }
}

impl<'world> OrderAdapter<'world> for NativeControl {
    type Error = ControlError;
    fn digest(&self) -> Digest32 { NativeControl::digest(self) }

    fn apply(
        &mut self, _: &mut OperationalState<'world>, _: &StandingOrder,
        _: &BoundedAction, _: OrderActionKind, _: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        // This host declares no order scopes. Direct commands still use the
        // shared runtime, and an order gains no implicit physical authority.
        Err(MoveFailure::Refused(DecisionRefusal::AccessDenied))
    }
}

#[derive(Clone)]
pub enum Event {
    Observation(observed::Action),
    Wake(WakeEvent),
    Command(QueuedDecision<NativeCommand<Command>>),
    Order(OrderEvent),
}

impl Event {
    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::Observation(action) => { out.field(&[0]); out.field(action.digest().as_bytes()); }
            Self::Wake(wake) => { out.field(&[1]); out.field(wake.digest().as_bytes()); }
            Self::Command(command) => { out.field(&[2]); out.field(command.digest().as_bytes()); }
            Self::Order(order) => { out.field(&[3]); out.field(order.digest().as_bytes()); }
        }
        Digest32::of("forl.concurrent-dispatch.event.v1", &out.into_bytes())
    }
}

fn wrap<T>(event: ScheduledEvent<T>, payload: impl FnOnce(T) -> Event) -> ScheduledEvent<Event> {
    let key = event.key();
    let within = event.within().clone();
    let payload = payload(event.into_payload());
    ScheduledEvent::new(key, within, payload.digest(), payload)
}

fn publication(at: SimTimeNs) -> ScheduledEvent<Event> {
    wrap(observed::event(at, PriorityClass::Release,
        &format!("concurrent-publication-{}", at.0), observed::Action::Publish), Event::Observation)
}

#[derive(Debug)]
pub enum DriverError {
    Observed(observed::DriverError),
    Wake(WakeError),
    Delivery(WakeObservationError),
    Command(DecisionError<CommandError<ControlError>>),
    Order(OrderError<ControlError>),
    AwaitingActors { at: SimTimeNs },
    DuplicateWake,
}

#[derive(Debug)]
pub enum InputError {
    NotWaiting,
    WrongRound,
    Collection(WakeRoundError),
    Admission(DecisionRoundError),
    WorkStopped(Stop),
}

#[derive(Clone)]
pub struct Driver<'world> {
    inner: observed::Driver<'world>,
    commands: NativeCommandRuntime<NativeControl>,
    wake_runtime: NativeWakeRuntime,
    priority: PriorityOrder,
    service: DecisionServiceModel,
    publications: BTreeSet<SimTimeNs>,
    pending: BTreeMap<SeatId, ActorWake>,
    accepted_rounds: Vec<Digest32>,
    outcomes: Vec<DecisionOutcome>,
}

impl Driver<'_> {
    pub fn pending_wakes(&self) -> Vec<ActorWake> { self.pending.values().cloned().collect() }
    pub fn pending_wake(&self, seat: &SeatId) -> Option<&ActorWake> { self.pending.get(seat) }
    pub fn outcomes(&self) -> &[DecisionOutcome] { &self.outcomes }
    pub fn applied_changes(&self) -> usize { self.commands.control().changes.len() }
    pub fn wake_budget_used(&self, seat: &SeatId) -> u32 {
        self.wake_runtime.used_budget(seat).expect("configured seat")
    }
    pub fn collect_round(&self, meter: &mut dyn WorkMeter) -> Result<WakeRound<Command>, WakeRoundError> {
        WakeRound::new(
            self.priority.clone(), self.service.clone(),
            self.pending.values().cloned().map(|wake| (wake, MAX_MOVES_PER_WAKE)).collect(),
            WakeRoundLimits::default(), meter,
        )
    }
    pub fn read_wake_page(
        &self, seat: &SeatId, wake: Digest32, cursor: u64, meter: &mut dyn WorkMeter,
    ) -> Result<ObservationPage, WakeObservationError> {
        self.commands.read_wake_page(seat, wake, cursor, meter)
    }

    fn route_notices(
        &mut self, source: EventKey, notices: &[OrderNotice], meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event>>, DriverError> {
        let scheduled = self.wake_runtime.ingest_notices(source, notices, None, meter)
            .map_err(DriverError::Wake)?;
        let mut events: Vec<_> = scheduled.events.into_iter().map(|event| wrap(event, Event::Wake)).collect();
        for at in scheduled.publication_times {
            if self.inner.observations().now() != Some(at) && self.publications.insert(at) {
                events.push(publication(at));
            }
        }
        Ok(events)
    }
}

impl<'world> ObservationDriver<'world> for Driver<'world> {
    fn observations(&self) -> &ObservationTimeline { self.inner.observations() }
}

impl<'world> OperationalInput<'world> for Driver<'world> {
    type Input = CompletedWakeRound<Command>;
    type InputError = InputError;

    fn admit_input(
        &mut self, state: &OperationalState<'world>, round: Self::Input, meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event>>, Self::InputError> {
        meter.charge(WorkUnits(1)).map_err(InputError::WorkStopped)?;
        if self.pending.is_empty() { return Err(InputError::NotWaiting); }
        if round.at() != state.now() || round.id() != self.collect_round(meter)
            .map_err(InputError::Collection)?.id()
        {
            return Err(InputError::WrongRound);
        }
        let digest = round.digest();
        let events = self.commands.queue_round(state.now(), round.into_batches())
            .map_err(InputError::Admission)?;
        self.pending.clear();
        self.accepted_rounds.push(digest);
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
        out.field(self.wake_runtime.evaluator_digest().as_bytes());
        out.field(self.priority.digest().as_bytes());
        self.service.canon(&mut out);
        self.publications.canon(&mut out);
        let mut pending = Encoder::new();
        for (seat, wake) in &self.pending {
            pending.field(seat.as_str().as_bytes());
            pending.field(wake.digest().as_bytes());
        }
        out.field(&pending.into_bytes());
        let mut rounds = Encoder::new();
        for round in &self.accepted_rounds { rounds.field(round.as_bytes()); }
        out.field(&rounds.into_bytes());
        let mut outcomes = Encoder::new();
        for outcome in &self.outcomes { outcomes.field(outcome.digest().as_bytes()); }
        out.field(&outcomes.into_bytes());
        Digest32::of("forl.concurrent-dispatch.driver.v1", &out.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'world>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        if let Some(wake) = self.pending.values().next() {
            return Err(DriverError::AwaitingActors { at: wake.at() });
        }
        self.inner.next_interval_boundary(state, meter).map_err(DriverError::Observed)
    }

    fn settle_interval(
        &mut self, state: &mut OperationalState<'world>, end: SimTimeNs, meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        if let Some(wake) = self.pending.values().next() {
            return Err(DriverError::AwaitingActors { at: wake.at() });
        }
        self.inner.settle_interval(state, end, meter).map_err(DriverError::Observed)
    }

    fn handle_event(
        &mut self, state: &mut OperationalState<'world>, event: &ScheduledEvent<Event>, meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Event>, Self::Error> {
        match event.payload() {
            Event::Observation(action) => {
                let native = ScheduledEvent::new(event.key(), event.within().clone(), action.digest(), action.clone());
                let result = self.inner.handle_event(state, &native, meter).map_err(DriverError::Observed)?;
                Ok(EventOutcome {
                    effect: result.effect,
                    generated: result.generated.into_iter().map(|event| wrap(event, Event::Observation)).collect(),
                })
            }
            Event::Wake(wake) => {
                let delivery = self.wake_runtime.handle(event.key(), event.within(), wake, meter)
                    .map_err(DriverError::Wake)?;
                if let Some(access) = delivery.access() {
                    if self.pending.contains_key(delivery.seat()) { return Err(DriverError::DuplicateWake); }
                    let (_, actor) = self.commands.issue_paged_wake_with_access(
                        self.inner.observations(), delivery.seat(), delivery.at(), access,
                        ObservationPageLimits::default(), meter,
                    ).map_err(DriverError::Delivery)?;
                    self.pending.insert(actor.seat().clone(), actor);
                }
                Ok(EventOutcome { effect: OperationalEffect::Observation(delivery.digest()), generated: Vec::new() })
            }
            Event::Command(command) => {
                let dispatched = self.commands.execute(state, self.inner.observations(),
                    event.key(), event.within(), command, meter).map_err(DriverError::Command)?;
                let mut generated = self.route_notices(event.key(), &dispatched.notices, meter)?;
                generated.extend(dispatched.generated.into_iter().map(|event| wrap(event, Event::Order)));
                self.outcomes.push(dispatched.outcome);
                Ok(EventOutcome { effect: dispatched.effect, generated })
            }
            Event::Order(order) => {
                let dispatched = self.commands.handle_order_event(state, self.inner.observations(),
                    event.key(), event.within(), order, meter).map_err(DriverError::Order)?;
                let mut generated = self.route_notices(event.key(), &dispatched.notices, meter)?;
                generated.extend(dispatched.generated.into_iter().map(|event| wrap(event, Event::Order)));
                Ok(EventOutcome { effect: dispatched.effect, generated })
            }
        }
    }
}

pub fn simulation<'world>(
    materials: &'world Materials, reverse_events: bool, reverse_roles: bool,
) -> OperationalSimulation<'world, Driver<'world>> {
    let base = observed::simulation_with_readers(materials, Vec::new(), 0, seats().into_iter().collect());
    let priority = if reverse_roles {
        // Explicitly declared sensitivity order, never a hidden fallback to
        // arrival order or a claim that this is the canonical safety order.
        PriorityOrder::new(PriorityClass::ALL.to_vec(), vec!["Planner".into(), "Hse".into()]).unwrap()
    } else {
        PriorityOrder::canonical(vec!["Hse".into(), "Planner".into()]).unwrap()
    };
    let commands = NativeCommandRuntime::new(
        world_id(), base.now(), priority.clone(), seats().into_iter().map(|seat| DecisionSeat {
            role: role(&seat).unwrap().into(), seat, max_moves_per_wake: MAX_MOVES_PER_WAKE,
        }).collect(), Vec::new(), OrderRuntimeLimits::default(), IrCost(64), NativeControl::default(),
    ).unwrap();
    let clock = ClockName::parse("native-concurrent-review").unwrap();
    let mut wake_runtime = NativeWakeRuntime::new(
        world_id(), base.now(), priority.clone(), seats().into_iter().map(|seat| WakeSeat {
            role: role(&seat).unwrap().into(), seat, budget_per_season: 3, clocks: vec![clock.clone()],
        }).collect(), WakeRuntimeLimits::default(),
    ).unwrap();
    let mut events: Vec<_> = observed::events(ANNOUNCED_RELEASE, true).into_iter()
        .filter(|event| event.key().class != PriorityClass::Wake)
        .map(|event| wrap(event, Event::Observation)).collect();
    let mut publications: BTreeSet<_> = events.iter().filter(|event| event.key().class == PriorityClass::Release)
        .map(|event| event.key().t).collect();
    publications.insert(base.now());
    let mut meter = Meter(10_000);
    for at in [SimTimeNs(0), SimTimeNs(HOUR_NS), ANNOUNCED_RELEASE] {
        for seat in seats() {
            let schedule = wake_runtime.request_clock(&seat, at, &clock, &mut meter).unwrap();
            events.extend(schedule.events.into_iter().map(|event| wrap(event, Event::Wake)));
            for time in schedule.publication_times {
                if publications.insert(time) { events.push(publication(time)); }
            }
        }
    }
    if reverse_events { events.reverse(); }
    OperationalSimulation::new(
        base.state().clone(), Driver {
            inner: base.driver().clone(), commands, wake_runtime, priority: priority.clone(),
            service: DecisionServiceModel::m1_zero_latency(), publications,
            pending: BTreeMap::new(), accepted_rounds: Vec::new(), outcomes: Vec::new(),
        }, priority, base.clocks().clone(), events,
    ).unwrap()
}

/// Each callback sees only its own bounded delivery. The competing actions are
/// deliberate: they make the native same-tick resource conflict observable.
pub fn response(wake: &ActorWake, pages: &[ObservationPage]) -> Vec<DecisionRequest<NativeCommand<Command>>> {
    let known = pages.iter().flat_map(|page| page.channels()).any(|(id, reading)|
        id == &channel() && matches!(&reading.state, KnowledgeState::Known { value, .. }
            if value.checked_sub(Rational::from_int((500 * FG_PER_GRAM) as i128))
                .ok().is_some_and(|difference| difference.num() >= 0)));
    if !known {
        return vec![DecisionRequest { action: NativeCommand::Abstain, citations: Vec::new() }];
    }
    let citations = pages.iter().flat_map(|page| page.citations())
        .filter(|citation| citation.channel == channel()).cloned().collect();
    vec![DecisionRequest {
        action: NativeCommand::Direct(Command::SetReceiving(wake.seat() != &hse())), citations,
    }]
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let reverse = match args.as_slice() {
        [] => false,
        [arg] if arg == "reverse-replies" => true,
        _ => return Err("expected [reverse-replies]".into()),
    };
    let materials = Materials::new();
    let mut world = simulation(&materials, false, false);
    let mut meter = Meter(100_000);
    println!("lane=synthetic gate_eligible=false latency_ns=0 seats=3");
    loop {
        let stopped = world.advance_to_wake_boundary(ANNOUNCED_RELEASE, generous_budget(), &mut meter);
        if stopped.advance.halt.is_some() { return Err("native advancement failed".into()); }
        match stopped.reason {
            Some(WakeAdvanceStop::Horizon) => break,
            Some(WakeAdvanceStop::Wake { at }) => {
                let mut round = world.driver().collect_round(&mut meter).map_err(|_| "could not collect issued wakes")?;
                let mut wakes = world.driver().pending_wakes();
                if reverse { wakes.reverse(); }
                for wake in wakes {
                    let mut pages = vec![wake.first_page().clone()];
                    while let Some(cursor) = pages.last().and_then(ObservationPage::next_cursor) {
                        pages.push(world.driver().read_wake_page(wake.seat(), wake.id(), cursor, &mut meter)
                            .map_err(|_| "observation continuation was refused")?);
                    }
                    round.accept(wake.seat(), wake.id(), response(&wake, &pages), &mut meter)
                        .map_err(|_| "actor response was refused")?;
                }
                let complete = round.finish(&mut meter).map_err(|_| "actor round is incomplete")?;
                let previous = world.driver().outcomes().len();
                world.admit_input(complete, &mut meter).map_err(|_| "complete round was not admitted")?;
                let applied = world.advance_until(at, generous_budget(), &mut meter);
                if !applied.is_complete() { return Err("Class-9 application failed".into()); }
                for outcome in &world.driver().outcomes()[previous..] {
                    println!("lane=synthetic gate_eligible=false at_ns={} seat={} move_index={} applied={} refusal_code={}",
                        outcome.at().0, outcome.identity().seat.as_str(), outcome.identity().index,
                        outcome.is_applied(), outcome.refusal().map_or(0, DecisionRefusal::code));
                }
                if at == ANNOUNCED_RELEASE { break; }
            }
            None => return Err("native advancement returned no completion reason".into()),
        }
    }
    Ok(())
}
