//! One driver that joins a synthetic plant with the world's observations, wakes, commands and orders.
//!
//! Until now every example wrote this composition again. The plant owns the physics and its calendar. The host owns the
//! rest: it publishes observations before a wake, wakes seats on their clocks, admits one move at a time and applies it.

use super::port::{MoveAnswer, WakeMessage};
use crate::commands::{
    ActorWake, CommandAccess, CommandAdmissionError, CommandError, CommandScope, NativeCommand, NativeCommandRuntime,
    WakeObservationError,
};
use crate::decisions::{
    DecisionAction, DecisionAdapter, DecisionAdmissionError, DecisionError, DecisionOutcome, DecisionRefusal,
    DecisionRequest, DecisionSeat, QueuedDecision, WakeContext,
};
use crate::observations::ObservationDriver;
use crate::orders::{
    OrderAdapter, OrderAdmissionError, OrderError, OrderEvent, OrderNotice, OrderNoticeAttention, OrderRuntimeLimits,
};
use crate::scheduling::{
    EventOutcome, OperationalDriver, OperationalEffect, OperationalInput, OperationalSimulation,
};
use crate::wakes::{NativeWakeRuntime, WakeCause, WakeError, WakeEvent, WakeRuntimeLimits, WakeSchedule, WakeSeat};
use crate::{
    OperationalState, PeriodAccountingError, PeriodContext, PhysicalCloseOperation, PhysicalPeriodReceipt,
    SettlementResult,
};
use forl_clock::{
    ClockError, ClockName, ClockSchedule, ClockSet, EventKey, PriorityClass, PriorityError, PriorityOrder, QueueError,
    ScheduledEvent, StableId, WithinClass,
};
use forl_flowsheet::network::{ReferenceKind, Stop, WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{Digest32, Encoder, ObservationPageLimits, SeatId, SimTimeNs, WorldId};
use forl_gym_contract::policy::IrCost;
use forl_gym_contract::{
    AgentMove, Fields, History, HistoryEntry, OrderScope, SharedMap, TypedArgs, VerbId, WakeSet,
};
use forl_observe::{AdmissionError, ChannelDefinition, ObservationTimeline};
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

/// An order may cost what its own `cost_bound` says, which admission checks. A second limit here would accept an order and
/// then run its fallback in place of its rules.
const ORDER_COST: IrCost = IrCost(u64::MAX);

/// How much the books of a season have room for, counted from its start. Nothing is ever taken out of the first two and of the last. When the
/// first is full, the next order is refused. When another one is, the season stops at the next entry and names the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps {
    /// Standing orders that were ever installed.
    pub orders: usize,
    /// Runs and operations of standing orders, and the notices that they ever sent.
    pub order_receipts: usize,
    /// Notices of standing orders that no seat has acknowledged yet.
    pub order_notices: usize,
    /// Wakes that lie ahead.
    pub wakes_ahead: usize,
    /// Notices that wait for a wake.
    pub wake_notices: usize,
    /// Wakes that were delivered, and what caused them.
    pub wake_receipts: usize,
}
impl Caps {
    /// The season's own calendar bounds its ticks, wakes and notices, and the harness's budget pays for each. So a season needs no caps.
    pub const NONE: Self = Self {
        orders: usize::MAX,
        order_receipts: usize::MAX,
        order_notices: usize::MAX,
        wakes_ahead: usize::MAX,
        wake_notices: usize::MAX,
        wake_receipts: usize::MAX,
    };

    fn of_orders(self) -> OrderRuntimeLimits {
        OrderRuntimeLimits { max_orders: self.orders, max_receipts: self.order_receipts, max_notices: self.order_notices }
    }
    fn of_wakes(self) -> WakeRuntimeLimits {
        WakeRuntimeLimits {
            max_pending_slots: self.wakes_ahead,
            max_causes_per_slot: usize::MAX,
            max_notices: self.wake_notices,
            max_receipts: self.wake_receipts,
            ..WakeRuntimeLimits::default()
        }
    }
}

/// A made-up plant that the host can drive. `Control` is everything a move or a standing order may change.
///
/// A clone must be independent, and `digest` must cover every field that can change a later step. Nothing here may read a
/// clock, a file or a random source.
pub trait SyntheticPlant<'world>: Clone {
    /// `write` must cover everything that the event brings. The host binds it from the opening on.
    type Event: Clone + HistoryEntry;
    type Action: DecisionAction;
    type Control: DecisionAdapter<'world, Self::Action, Error = Self::Error> + OrderAdapter<'world, Error = Self::Error>;
    type Error: std::fmt::Debug;

    fn digest(&self) -> Digest32;
    fn period_context(&self) -> PeriodContext<'_>;
    /// The native action that a card's verb and arguments mean, or `None` if this plant has no such action.
    fn action(&self, verb: &VerbId, args: &TypedArgs) -> Option<Self::Action>;
    /// The registered code and raiser of a failure, if a crate below has one.
    fn refusal(error: &Self::Error) -> Option<(u16, &'static str)>;
    /// Why the plant refused this action, in words for the seat that asked. The text leaves the trusted side, so it may name
    /// a rule or a published limit, and never a stock, a rate or a parameter that the seat has not been told. A move that never
    /// reached the plant is not asked about here.
    fn reason(&self, action: &Self::Action, refusal: &DecisionRefusal) -> String;
    fn next_interval_boundary(
        &self,
        control: &Self::Control,
        state: &OperationalState<'world>,
        meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error>;
    fn settle_interval(
        &mut self,
        control: &Self::Control,
        state: &mut OperationalState<'world>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error>;
    /// Handle an event of the plant's own calendar. A measurement goes into `timeline`; the host releases it.
    fn handle_event(
        &mut self,
        control: &Self::Control,
        state: &mut OperationalState<'world>,
        timeline: &mut ObservationTimeline,
        event: &ScheduledEvent<Self::Event>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Self::Event>, Self::Error>;
}

/// One seat: how many moves a wake may bring, how many wakes a season has, and which clocks wake it.
#[derive(Clone)]
pub struct SeatPlan {
    pub seat: SeatId,
    pub role: String,
    pub max_moves_per_wake: u8,
    pub wakes_per_season: u32,
    /// Every tick wakes the seat.
    pub routine: Vec<ClockSchedule>,
    /// The next tick wakes the seat if it asks for that when it abstains.
    pub on_request: Vec<ClockSchedule>,
}

/// What a standing order may hold, and the clock that runs its rule. The rule runs at every tick while the order holds the
/// scope, before any seat wakes at that instant.
#[derive(Clone)]
pub struct ScopePlan {
    pub scope: CommandScope,
    pub clock: ClockSchedule,
}

/// Everything a synthetic season starts from.
pub struct Opening<'world, P: SyntheticPlant<'world>> {
    pub world: WorldId,
    pub state: OperationalState<'world>,
    pub plant: P,
    pub control: P::Control,
    pub channels: Vec<ChannelDefinition>,
    /// Roles in the order in which their moves apply at one instant.
    pub roles: Vec<String>,
    pub seats: Vec<SeatPlan>,
    pub scopes: Vec<ScopePlan>,
    /// Clocks that end a settled interval.
    pub clocks: ClockSet,
    pub events: Vec<ScheduledEvent<P::Event>>,
    /// Physical closes. They are part of the calendar, because a close comes before every other event of its instant.
    pub closes: Vec<(SimTimeNs, ReferenceKind)>,
    pub end: SimTimeNs,
    pub caps: Caps,
}

/// A season that does not fit together.
#[derive(Debug)]
pub enum OpeningError {
    Roles(PriorityError),
    Commands(CommandAdmissionError),
    Wakes(WakeError),
    Observations(AdmissionError),
    Clock(ClockError),
    Queue(QueueError),
    Accounting(PeriodAccountingError),
    /// The season ends before it starts, or an event lies after its end.
    Calendar,
    /// More channels than one wake can deliver.
    TooManyChannels,
}

#[derive(Clone)]
enum Payload<E, A> {
    Plant(ScheduledEvent<E>),
    Publish,
    Close(ReferenceKind),
    Wake(ScheduledEvent<WakeEvent>),
    Command(ScheduledEvent<QueuedDecision<NativeCommand<A>>>),
    Order(ScheduledEvent<OrderEvent>),
}

/// An event of the joined calendar. Only the host makes and reads them.
#[derive(Clone)]
pub struct HostEvent<E, A>(Payload<E, A>);

type Event<'world, P> = HostEvent<<P as SyntheticPlant<'world>>::Event, <P as SyntheticPlant<'world>>::Action>;

/// Keep the part's own key, order and digest, so that a wrapped event is still the event its runtime issued.
fn wrap<T, E, A>(
    event: ScheduledEvent<T>,
    part: u8,
    payload: impl FnOnce(ScheduledEvent<T>) -> Payload<E, A>,
) -> ScheduledEvent<HostEvent<E, A>> {
    let mut out = Encoder::new();
    out.field(&[part]);
    out.field(event.digest().as_bytes());
    let digest = Digest32::of("forl.provisional-host.event.v1", &out.into_bytes());
    ScheduledEvent::new(event.key(), event.within().clone(), digest, HostEvent(payload(event)))
}

/// An event of the plant's own calendar. The digest that came with it may leave out what it brings, and then two seasons
/// that differ only in what is still at sea would open with one digest. So the host works it out.
fn own<E: HistoryEntry, A>(event: ScheduledEvent<E>) -> ScheduledEvent<HostEvent<E, A>> {
    let mut out = Encoder::new();
    event.payload().write(&mut out);
    let brings = Digest32::of("forl.provisional-host.plant-event.v1", &out.into_bytes());
    let (key, within) = (event.key(), event.within().clone());
    wrap(ScheduledEvent::new(key, within, brings, event.into_payload()), 0, Payload::Plant)
}

fn plain<E, A>(at: SimTimeNs, class: PriorityClass, name: &str, payload: Payload<E, A>) -> ScheduledEvent<HostEvent<E, A>> {
    let id = StableId::logical("forl.provisional-host.calendar.v1", &[name.as_bytes(), &at.0.to_le_bytes()]);
    ScheduledEvent::new(EventKey { t: at, class, id }, WithinClass::Stable, id.0, HostEvent(payload))
}

/// A seat that has been woken and may still move.
#[derive(Clone)]
struct Awake {
    context: WakeContext,
    delivered: ActorWake,
    access: CommandAccess,
    notices: Vec<OrderNotice>,
    answered: bool,
}

/// One move of a seat that is awake.
pub(super) struct SeatMove<A> {
    pub seat: SeatId,
    pub request: DecisionRequest<NativeCommand<A>>,
    /// Wake the seat at this clock's next tick.
    pub wake_on: Option<ClockName>,
    /// Covers the seat and every field of the move.
    pub digest: Digest32,
    pub whole: Submitted,
}

/// A move as its seat sent it, with the parts that the world does not act on: a card's alternatives, slots, flip conditions
/// and authority, or the reason of an abstention.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Submitted {
    pub seat: SeatId,
    pub at: SimTimeNs,
    pub mv: AgentMove,
}

#[derive(Debug)]
pub enum HostError<E> {
    Plant(E),
    /// Time cannot pass while a woken seat has not answered. An idle seat abstains.
    AwaitingAnswer { seat: SeatId },
    Wake(WakeError),
    Delivery(WakeObservationError),
    Command(DecisionError<CommandError<E>>),
    Order(OrderError<E>),
    Publication(AdmissionError),
    Close(PeriodAccountingError),
    Clock(ClockError),
    /// The next run of a standing order cannot be queued.
    NextRun(OrderAdmissionError),
    WorkStopped(Stop),
}

impl<E> HostError<E> {
    /// The stop behind this error, if the work ran out.
    pub fn stop(&self) -> Option<Stop> {
        match self {
            Self::WorkStopped(stop)
            | Self::Wake(WakeError::WorkStopped(stop))
            | Self::Delivery(WakeObservationError::WorkStopped(stop))
            | Self::Command(
                DecisionError::WorkStopped(stop)
                | DecisionError::Adapter(CommandError::Order(OrderError::WorkStopped(stop))),
            )
            | Self::Order(OrderError::WorkStopped(stop)) => Some(*stop),
            _ => None,
        }
    }

    /// The plant's own error, wherever it surfaced.
    pub fn plant(&self) -> Option<&E> {
        match self {
            Self::Plant(error)
            | Self::Order(OrderError::Adapter(error))
            | Self::Command(DecisionError::Adapter(
                CommandError::Direct(error) | CommandError::Order(OrderError::Adapter(error)),
            )) => Some(error),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub enum MoveError {
    /// The seat is not awake, so it has no move.
    Asleep,
    Admission(DecisionAdmissionError),
    /// The clock is not one of this seat's.
    UnknownClock,
    /// The clock does not tick again before the season ends.
    PastEnd,
    /// The seat has used up its wakes, so no clock can wake it again.
    NoWakesLeft,
    Notice(OrderAdmissionError),
    /// A delivered notice is not in the world's inboxes.
    UnknownNotice,
    Wake(WakeError),
    Clock(ClockError),
    WorkStopped(Stop),
}

fn publication<E, A>(at: SimTimeNs) -> ScheduledEvent<HostEvent<E, A>> {
    plain(at, PriorityClass::Release, "publish", Payload::Publish)
}

struct Closed(PhysicalPeriodReceipt);

impl HistoryEntry for Closed {
    fn write(&self, out: &mut impl Fields) {
        out.field(self.0.digest().as_bytes());
    }
}

/// The driver of a provisional season.
#[derive(Clone)]
pub struct Host<'world, P: SyntheticPlant<'world>> {
    plant: P,
    timeline: ObservationTimeline,
    commands: NativeCommandRuntime<P::Control>,
    wakes: NativeWakeRuntime,
    caps: BTreeMap<SeatId, u8>,
    routine: BTreeMap<SeatId, Vec<ClockSchedule>>,
    on_request: BTreeMap<SeatId, Vec<ClockSchedule>>,
    /// The clock of each scope, and the last tick that was queued for it.
    rounds: BTreeMap<OrderScope, ClockSchedule>,
    ticks: BTreeMap<OrderScope, SimTimeNs>,
    configuration: Digest32,
    end: SimTimeNs,
    /// Instants that already have a publication in the queue.
    publications: BTreeSet<SimTimeNs>,
    /// In the order in which their moves apply.
    awake: Vec<Awake>,
    /// What became of each seat's last moves, until it answers its next wake.
    answers: BTreeMap<SeatId, Vec<MoveAnswer>>,
    submitted: Digest32,
    moves: SharedMap<usize, Submitted>,
    last: Option<DecisionOutcome>,
    missed: Vec<(SeatId, SimTimeNs)>,
    closes: History<u64, Closed>,
    world: PhantomData<&'world ()>,
}

impl<'world, P: SyntheticPlant<'world>> Host<'world, P> {
    pub fn plant(&self) -> &P {
        &self.plant
    }
    pub fn control(&self) -> &P::Control {
        self.commands.control()
    }
    /// The books of moves and standing orders, for a trusted reader.
    pub fn commands(&self) -> &NativeCommandRuntime<P::Control> {
        &self.commands
    }
    pub fn end(&self) -> SimTimeNs {
        self.end
    }
    /// What each woken seat was given, in the order in which their moves apply.
    pub fn awake(&self) -> impl Iterator<Item = &ActorWake> {
        self.awake.iter().map(|awake| &awake.delivered)
    }
    /// The first seat that still owes an answer.
    pub fn unanswered(&self) -> Option<&SeatId> {
        self.awake.iter().find(|awake| !awake.answered).map(|awake| awake.context.seat())
    }
    /// Every seat that has not answered, in the order in which their moves apply.
    pub(super) fn wake_set(&self, t: SimTimeNs) -> WakeSet {
        let waiting = self.awake.iter().filter(|awake| !awake.answered);
        WakeSet { t, seats: waiting.map(|awake| awake.context.seat().clone()).collect() }
    }
    pub(super) fn context(&self, seat: &SeatId) -> Option<&WakeContext> {
        self.awake.iter().map(|awake| &awake.context).find(|context| context.seat() == seat)
    }
    /// What each seat that has not answered may know, in the order in which their moves apply.
    pub(super) fn messages(&self) -> Result<Vec<WakeMessage>, WakeError> {
        let waiting = self.awake.iter().filter(|awake| !awake.answered);
        let message = |awake: &Awake| {
            let seat = awake.context.seat();
            Ok(WakeMessage {
                wake: awake.delivered.clone(),
                observations: awake.context.snapshot().clone(),
                notices: awake.notices.clone(),
                answers: self.answers.get(seat).cloned().unwrap_or_default(),
                max_moves: self.caps[seat],
                wakes_left: self.wakes.remaining(seat)?,
                access: awake.access.clone(),
            })
        };
        waiting.map(message).collect()
    }
    /// The outcome of the last move that reached Class 9.
    pub(super) fn last(&self) -> Option<&DecisionOutcome> {
        self.last.as_ref()
    }
    /// How full the books are.
    pub fn filled(&self) -> Caps {
        let [orders, order_receipts, order_notices] = self.commands.orders().kept();
        let [wake_notices, wake_receipts] = self.wakes.kept();
        Caps { orders, order_receipts, order_notices, wakes_ahead: self.wakes.pending_slots(), wake_notices, wake_receipts }
    }
    pub fn closes(&self) -> Vec<&PhysicalPeriodReceipt> {
        self.closes.values().map(|close| &close.0).collect()
    }
    /// Every move that was admitted, in order, also those that were then refused.
    pub fn moves(&self) -> Vec<&Submitted> {
        self.moves.iter().map(|(_, sent)| sent).collect()
    }
    /// What became of the seat's last moves. The seat hears of it with its next wake, this reader at once.
    pub fn answers(&self, seat: &SeatId) -> &[MoveAnswer] {
        self.answers.get(seat).map_or(&[], Vec::as_slice)
    }
    /// The first wake of each routine clock that its seat did not get, because it had used up its wakes (refusal 710). The
    /// clock is not set again after that. A seat that is not woken cannot be told.
    pub fn missed_wakes(&self) -> &[(SeatId, SimTimeNs)] {
        &self.missed
    }
    /// Everything the seat's standing orders have told it since it last answered. `WakeSet` has no place for it. Its answer
    /// to the wake acknowledges these notices.
    pub fn notices(&self, seat: &SeatId) -> &[OrderNotice] {
        let awake = self.awake.iter().find(|awake| awake.context.seat() == seat);
        awake.map_or(&[], |awake| &awake.notices)
    }

    fn require_answers(&self) -> Result<(), HostError<P::Error>> {
        match self.unanswered() {
            Some(seat) => Err(HostError::AwaitingAnswer { seat: seat.clone() }),
            None => Ok(()),
        }
    }

    fn arm(
        &mut self,
        seat: &SeatId,
        clock: &ClockSchedule,
        after: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event<'world, P>>>, ArmError> {
        let at = clock.next_after(after).map_err(ArmError::Clock)?;
        self.arm_at(seat, clock, at, meter).map_err(ArmError::Wake)
    }

    fn arm_at(
        &mut self,
        seat: &SeatId,
        clock: &ClockSchedule,
        at: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event<'world, P>>>, WakeError> {
        if at > self.end {
            return Ok(Vec::new());
        }
        let schedule = self.wakes.request_clock(seat, at, clock.declaration().name(), meter)?;
        Ok(self.queue_wakes(schedule))
    }

    /// Queue the next run of every order that holds a scope. The world runs an order's rule only when its host asks for it.
    fn tick_orders(
        &mut self,
        now: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event<'world, P>>>, HostError<P::Error>> {
        let mut events = Vec::new();
        for (scope, clock) in &self.rounds {
            let queued = self.ticks.get(scope).is_some_and(|at| *at > now);
            if queued || !self.commands.orders().holds(*scope) {
                continue;
            }
            meter.charge(WorkUnits(1)).map_err(HostError::WorkStopped)?;
            let at = clock.next_after(now).map_err(HostError::Clock)?;
            if at > self.end {
                continue;
            }
            self.ticks.insert(*scope, at);
            events.push(wrap(self.commands.execution_event(*scope, at).map_err(HostError::NextRun)?, 3, Payload::Order));
            if self.publications.insert(at) {
                events.push(publication(at));
            }
        }
        Ok(events)
    }

    fn queue_wakes(&mut self, schedule: WakeSchedule) -> Vec<ScheduledEvent<Event<'world, P>>> {
        let mut events: Vec<_> = schedule.events.into_iter().map(|event| wrap(event, 1, Payload::Wake)).collect();
        for at in schedule.publication_times {
            if self.timeline.now() != Some(at) && self.publications.insert(at) {
                events.push(publication(at));
            }
        }
        events
    }

    fn follow_up(
        &mut self,
        source: EventKey,
        notices: &[OrderNotice],
        generated: Vec<ScheduledEvent<OrderEvent>>,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Event<'world, P>>>, HostError<P::Error>> {
        let schedule = self.wakes.ingest_notices(source, notices, None, meter).map_err(HostError::Wake)?;
        let mut events = self.queue_wakes(schedule);
        events.extend(generated.into_iter().map(|event| wrap(event, 3, Payload::Order)));
        events.extend(self.tick_orders(source.t, meter)?);
        Ok(events)
    }

    fn wake(
        &mut self,
        event: &ScheduledEvent<WakeEvent>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Event<'world, P>>, HostError<P::Error>> {
        let delivery =
            self.wakes.handle(event.key(), event.within(), event.payload(), meter).map_err(HostError::Wake)?;
        let mut generated = Vec::new();
        if delivery.refusal_code().is_some() {
            self.missed.push((delivery.seat().clone(), delivery.at()));
        }
        if let Some(access) = delivery.access() {
            let (context, delivered) = self
                .commands
                .issue_paged_wake_with_access(
                    &self.timeline,
                    delivery.seat(),
                    delivery.at(),
                    access.clone(),
                    ObservationPageLimits::default(),
                    meter,
                )
                .map_err(HostError::Delivery)?;
            // The orders' own inbox also holds the notices that are not worth a wake of their own.
            let notices = self.commands.orders().notices(delivery.seat());
            self.awake.push(Awake { context, delivered, access, notices, answered: false });
        }
        if !delivery.budget_exhausted() {
            for clock in self.routine.get(delivery.seat()).cloned().unwrap_or_default() {
                let due = WakeCause::Clock(clock.declaration().name().clone());
                if delivery.ordinary_causes().contains(&due) {
                    generated.extend(self.arm(delivery.seat(), &clock, delivery.at(), meter)?);
                }
            }
        }
        Ok(EventOutcome { effect: OperationalEffect::Observation(delivery.digest()), generated })
    }
}

enum ArmError {
    Clock(ClockError),
    Wake(WakeError),
}
impl<E> From<ArmError> for HostError<E> {
    fn from(error: ArmError) -> Self {
        match error {
            ArmError::Clock(error) => Self::Clock(error),
            ArmError::Wake(error) => Self::Wake(error),
        }
    }
}

impl<'world, P: SyntheticPlant<'world>> ObservationDriver<'world> for Host<'world, P> {
    fn observations(&self) -> &ObservationTimeline {
        &self.timeline
    }
}

impl<'world, P: SyntheticPlant<'world>> OperationalDriver<'world> for Host<'world, P> {
    type Event = Event<'world, P>;
    type Error = HostError<P::Error>;

    fn digest(&self) -> Digest32 {
        // A new field does not compile until it is named here (RC-28).
        // The configuration is the digest of the clocks and the end. The coordinator in `commands` binds the caps, and `submitted` the moves.
        // The last outcome and the missed wakes are effects of accepted events, which the head of the schedule binds.
        let Self {
            plant, timeline, commands, wakes, caps: _, routine: _, on_request: _, rounds: _, ticks: queued, configuration, end: _, publications, awake: seats,
            answers: kept, submitted, moves: _, last: _, missed: _, closes, world: _,
        } = self;
        let mut out = Encoder::new();
        out.field(configuration.as_bytes());
        out.field(plant.digest().as_bytes());
        out.field(timeline.evaluator_digest().as_bytes());
        out.field(commands.evaluator_digest().as_bytes());
        out.field(wakes.evaluator_digest().as_bytes());
        out.field(submitted.as_bytes());
        let mut times = Encoder::new();
        for at in publications {
            times.field(&at.0.to_le_bytes());
        }
        out.field(&times.into_bytes());
        let mut ticks = Encoder::new();
        for (scope, at) in queued {
            ticks.field(scope.0.as_bytes());
            ticks.field(&at.0.to_le_bytes());
        }
        out.field(&ticks.into_bytes());
        let mut awake = Encoder::new();
        // The access follows from what was delivered. The notices are the inbox of that moment, which the head of the schedule binds.
        for Awake { context, delivered, access: _, notices: _, answered } in seats {
            awake.field(context.seat().as_str().as_bytes());
            awake.field(delivered.digest().as_bytes());
            awake.field(&[u8::from(*answered)]);
        }
        out.field(&awake.into_bytes());
        let mut answers = Encoder::new();
        for (seat, given) in kept {
            answers.field(seat.as_str().as_bytes());
            answers.field(&(given.len() as u64).to_le_bytes());
            given.iter().for_each(|answer| answer.encode(&mut answers));
        }
        out.field(&answers.into_bytes());
        closes.write(&mut out);
        Digest32::of("forl.provisional-host.driver.v2", &out.into_bytes())
    }

    fn next_interval_boundary(
        &self,
        state: &OperationalState<'world>,
        meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.require_answers()?;
        self.plant.next_interval_boundary(self.commands.control(), state, meter).map_err(HostError::Plant)
    }

    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'world>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        self.require_answers()?;
        self.awake.clear();
        self.publications = self.publications.split_off(&end);
        self.plant.settle_interval(self.commands.control(), state, end, meter).map_err(HostError::Plant)
    }

    fn handle_event(
        &mut self,
        state: &mut OperationalState<'world>,
        event: &ScheduledEvent<Self::Event>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Self::Event>, Self::Error> {
        match &event.payload().0 {
            Payload::Plant(event) => {
                let done = self
                    .plant
                    .handle_event(self.commands.control(), state, &mut self.timeline, event, meter)
                    .map_err(HostError::Plant)?;
                let generated = done.generated.into_iter().map(own).collect();
                Ok(EventOutcome { effect: done.effect, generated })
            }
            Payload::Publish => {
                meter.charge(WorkUnits(1)).map_err(HostError::WorkStopped)?;
                self.timeline.advance_to(state.now()).map_err(HostError::Publication)?;
                Ok(EventOutcome { effect: OperationalEffect::Observation(event.digest()), generated: Vec::new() })
            }
            Payload::Close(period) => {
                meter.charge(WorkUnits(1)).map_err(HostError::WorkStopped)?;
                let operation = PhysicalCloseOperation {
                    at: state.now(),
                    expected_head: state.head(),
                    period_id: period.clone(),
                };
                let receipt =
                    state.close_physical_period(self.plant.period_context(), operation).map_err(HostError::Close)?;
                self.closes.push(Closed(receipt.clone()));
                Ok(EventOutcome { effect: OperationalEffect::PeriodClose(receipt), generated: Vec::new() })
            }
            Payload::Wake(event) => self.wake(event, meter),
            Payload::Command(event) => {
                let done = self
                    .commands
                    .execute(state, &self.timeline, event.key(), event.within(), event.payload(), meter)
                    .map_err(HostError::Command)?;
                self.last = Some(done.outcome);
                let generated = self.follow_up(event.key(), &done.notices, done.generated, meter)?;
                Ok(EventOutcome { effect: done.effect, generated })
            }
            Payload::Order(event) => {
                let done = self
                    .commands
                    .handle_order_event(state, &self.timeline, event.key(), event.within(), event.payload(), meter)
                    .map_err(HostError::Order)?;
                let generated = self.follow_up(event.key(), &done.notices, done.generated, meter)?;
                Ok(EventOutcome { effect: done.effect, generated })
            }
        }
    }
}

impl<'world, P: SyntheticPlant<'world>> OperationalInput<'world> for Host<'world, P> {
    type Input = HostInput<P::Action>;
    type InputError = MoveError;

    fn admit_input(
        &mut self,
        _: &OperationalState<'world>,
        input: Self::Input,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Self::Event>>, Self::InputError> {
        meter.charge(WorkUnits(1)).map_err(MoveError::WorkStopped)?;
        let SeatMove { seat, request, wake_on, digest, whole } = match input.0 {
            Input::Move(sent) => sent,
            Input::Answers(seat, answers) => {
                self.answers.insert(seat, answers);
                return Ok(Vec::new());
            }
        };
        let index = self.awake.iter().position(|awake| awake.context.seat() == &seat).ok_or(MoveError::Asleep)?;
        let (wake, at) = (self.awake[index].context.id(), self.awake[index].context.at());
        let event = self.commands.queue_move(&seat, wake, request).map_err(MoveError::Admission)?;
        let mut events = vec![wrap(event, 2, Payload::Command)];
        self.awake[index].answered = true;
        // The seat has read its notices once it answers the wake that brought them.
        for notice in std::mem::take(&mut self.awake[index].notices) {
            meter.charge(WorkUnits(1)).map_err(MoveError::WorkStopped)?;
            let woken = self.wakes.acknowledge(&seat, notice.id()).map_err(MoveError::Wake)?;
            let ordered = self.commands.acknowledge(&seat, notice.id()).map_err(MoveError::Notice)?;
            if !ordered || (notice.attention() == OrderNoticeAttention::Mandatory && !woken) {
                return Err(MoveError::UnknownNotice);
            }
        }
        if let Some(name) = wake_on {
            let clocks = [&self.routine, &self.on_request].into_iter().filter_map(|clocks| clocks.get(&seat)).flatten();
            let clock = clocks.into_iter().find(|clock| clock.declaration().name() == &name).cloned();
            let clock = clock.ok_or(MoveError::UnknownClock)?;
            if self.wakes.remaining(&seat).map_err(MoveError::Wake)? == 0 {
                return Err(MoveError::NoWakesLeft);
            }
            let next = clock.next_after(at).map_err(MoveError::Clock)?;
            if next > self.end {
                return Err(MoveError::PastEnd);
            }
            events.extend(self.arm_at(&seat, &clock, next, meter).map_err(MoveError::Wake)?);
        }
        let mut out = Encoder::new();
        out.field(self.submitted.as_bytes());
        out.field(digest.as_bytes());
        self.moves.insert(self.moves.len(), whole);
        self.submitted = Digest32::of("forl.provisional-host.submitted.v1", &out.into_bytes());
        Ok(events)
    }
}

/// What the runner hands to the simulation. Nobody else can make one.
pub struct HostInput<A>(pub(super) Input<A>);

#[allow(clippy::large_enum_variant, reason = "a value lives for one step; boxing would only add an allocation")]
pub(super) enum Input<A> {
    Move(SeatMove<A>),
    /// Keep what became of a seat's moves for its next wake.
    Answers(SeatId, Vec<MoveAnswer>),
}

impl<'world, P: SyntheticPlant<'world>> Opening<'world, P> {
    /// Build the simulation. Material accounting starts here, because the world does not account for a period afterwards.
    pub(super) fn start(self) -> Result<OperationalSimulation<'world, Host<'world, P>>, OpeningError> {
        let mut state = self.state;
        let start = state.now();
        if self.end <= start || self.events.iter().any(|event| event.key().t > self.end) {
            return Err(OpeningError::Calendar);
        }
        if self.channels.len() > ObservationPageLimits::default().max_channels() {
            return Err(OpeningError::TooManyChannels);
        }
        let head = state.head();
        state.begin_physical_accounting(self.plant.period_context(), head).map_err(OpeningError::Accounting)?;
        let priority = PriorityOrder::canonical(self.roles).map_err(OpeningError::Roles)?;
        let rounds: BTreeMap<_, _> =
            self.scopes.iter().map(|plan| (plan.scope.definition.scope, plan.clock.clone())).collect();
        let timeline =
            ObservationTimeline::new(self.world.clone(), start, self.channels).map_err(OpeningError::Observations)?;
        let decision_seats = self.seats.iter().map(|plan| DecisionSeat {
            seat: plan.seat.clone(),
            role: plan.role.clone(),
            max_moves_per_wake: plan.max_moves_per_wake,
        });
        let commands = NativeCommandRuntime::new(
            self.world.clone(),
            start,
            priority.clone(),
            decision_seats.collect(),
            self.scopes.into_iter().map(|plan| plan.scope).collect(),
            self.caps.of_orders(),
            ORDER_COST,
            self.control,
        )
        .map_err(OpeningError::Commands)?;
        let clocks_of = |plan: &SeatPlan| -> Vec<ClockSchedule> {
            plan.routine.iter().chain(&plan.on_request).cloned().collect()
        };
        let wake_seats = self.seats.iter().map(|plan| WakeSeat {
            seat: plan.seat.clone(),
            role: plan.role.clone(),
            clocks: clocks_of(plan).iter().map(|clock| clock.declaration().name().clone()).collect(),
            budget_per_season: plan.wakes_per_season,
        });
        let wakes = NativeWakeRuntime::new(
            self.world,
            start,
            priority.clone(),
            wake_seats.collect(),
            self.caps.of_wakes(),
        )
        .map_err(OpeningError::Wakes)?;
        // By seat and by clock name, so that the order of the lists means nothing.
        let clocks_by_seat = |pick: fn(&SeatPlan) -> &Vec<ClockSchedule>| -> BTreeMap<SeatId, Vec<ClockSchedule>> {
            let sorted = |plan: &SeatPlan| {
                let mut clocks = pick(plan).clone();
                clocks.sort_by(|a, b| a.declaration().name().cmp(b.declaration().name()));
                clocks
            };
            self.seats.iter().map(|plan| (plan.seat.clone(), sorted(plan))).collect()
        };
        let caps = self.seats.iter().map(|plan| (plan.seat.clone(), plan.max_moves_per_wake)).collect();
        let (routine, on_request) = (clocks_by_seat(|plan| &plan.routine), clocks_by_seat(|plan| &plan.on_request));
        let mut configuration = Encoder::new();
        configuration.field(&self.end.0.to_le_bytes());
        for (kind, seats) in [(0u8, &routine), (1, &on_request)] {
            for (seat, clocks) in seats {
                configuration.field(&[kind]);
                configuration.field(seat.as_str().as_bytes());
                clocks.iter().for_each(|clock| configuration.field(clock.digest().as_bytes()));
            }
        }
        for (scope, clock) in &rounds {
            configuration.field(&[2]);
            configuration.field(scope.0.as_bytes());
            configuration.field(clock.digest().as_bytes());
        }
        let mut host = Host {
            plant: self.plant,
            timeline,
            commands,
            wakes,
            caps,
            routine: routine.clone(),
            on_request,
            rounds,
            ticks: BTreeMap::new(),
            configuration: Digest32::of("forl.provisional-host.configuration.v1", &configuration.into_bytes()),
            end: self.end,
            publications: BTreeSet::new(),
            awake: Vec::new(),
            answers: BTreeMap::new(),
            submitted: Digest32::of("forl.provisional-host.submitted.v1", &[]),
            moves: SharedMap::new(),
            last: None,
            missed: Vec::new(),
            closes: History::new("forl.provisional-host.closes.v1"),
            world: PhantomData,
        };
        let mut events: Vec<_> = self.events.into_iter().map(own).collect();
        for (at, period) in self.closes {
            if at > self.end {
                return Err(OpeningError::Calendar);
            }
            events.push(plain(at, PriorityClass::Close, period.as_str(), Payload::Close(period.clone())));
        }
        // Setting up is not metered: its size is the season's own and small.
        let mut free = Free;
        for (seat, clocks) in &routine {
            for clock in clocks {
                let now = clock.at(start).map_err(OpeningError::Clock)?;
                let first = if now { start } else { clock.next_after(start).map_err(OpeningError::Clock)? };
                events.extend(host.arm_at(seat, clock, first, &mut free).map_err(OpeningError::Wakes)?);
            }
        }
        OperationalSimulation::new(state, host, priority, self.clocks, events).map_err(OpeningError::Queue)
    }
}

struct Free;
impl WorkMeter for Free {
    fn charge(&mut self, _: WorkUnits) -> Result<(), Stop> {
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(u64::MAX)
    }
}
