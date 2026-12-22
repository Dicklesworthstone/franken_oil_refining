//! Observe actual produced stock through a delayed, seat-restricted channel.
//!
//! The physical process is the same synthetic L0 refinery as scheduled_dispatch.
//! A Class-4 collection reads the native product tank after one hour. A Class-5
//! release publishes it after another hour. The sample stays the original
//! reading even while the product tank continues filling.
//!
//! This is a modeled measurement, not an instrument calibration, laboratory
//! certification, sealed gym or permission to release product.
#[allow(clippy::duplicate_mod, reason = "examples and tests include each other's files by path")]
#[allow(dead_code)]
#[path = "scheduled_dispatch.rs"]
mod plant;

#[allow(
    unused_imports,
    reason = "files that include this one by path use the rest"
)]
pub use plant::{FG_PER_GRAM, HOUR_NS, Materials, Meter, StorageLimits, generous_budget, tank};
use forl_clock::{
    EventKey, PriorityClass, PriorityOrder, ScheduledEvent, StableId, WithinClass,
};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{
    AccessClass, AsOf, ChannelId, Digest32, Encoder, KnowledgeState, QuadTemporalStamp,
    Rational, SeatId, SimTimeNs, StampError, TimeAxis, WorldId,
};
use forl_observe::{
    ActorSnapshot, AdmissionError, ChannelDefinition, FreshnessPolicy, ObservationKey, ObservationRecord,
    ObservationTimeline, ObserveError, ScheduleNotice,
};
use forl_world::observations::ObservationDriver;
use forl_world::scheduling::{
    EventOutcome, OperationalDriver, OperationalEffect, OperationalSimulation,
};
use forl_world::{OperationalState, SettlementResult};
use std::collections::BTreeSet;

pub fn world_id() -> WorldId {
    WorldId::parse("observed-native-refinery").unwrap()
}

pub fn planner() -> SeatId {
    SeatId::parse("seat-planner-1").unwrap()
}

pub fn channel() -> ChannelId {
    ChannelId::parse("tank-product-mass-fg").unwrap()
}

/// The caller-visible schedule is deliberately independent of actual delay.
pub const ANNOUNCED_RELEASE: SimTimeNs = SimTimeNs(2 * HOUR_NS);

/// Events carry requests and timing, never collected result payloads.
#[derive(Clone)]
pub enum Action {
    Collect {
        sample: u64,
        available: SimTimeNs,
        announce: bool,
    },
    Publish,
    Wake,
    Reject,
}

impl Action {
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::Collect { sample, available, announce } => {
                out.field(&[0]);
                out.field(&sample.to_le_bytes());
                out.field(&available.0.to_le_bytes());
                out.field(&[u8::from(*announce)]);
            }
            Self::Publish => out.field(&[1]),
            Self::Wake => out.field(&[2]),
            Self::Reject => out.field(&[3]),
        }
        Digest32::of("forl.observed-dispatch.action.v1", &out.into_bytes())
    }
}

pub fn event(
    at: SimTimeNs,
    class: PriorityClass,
    name: &str,
    action: Action,
) -> ScheduledEvent<Action> {
    let within = if class == PriorityClass::Wake {
        WithinClass::Wake {
            role: "Planner".into(),
            seat: planner(),
        }
    } else {
        WithinClass::Stable
    };
    ScheduledEvent::new(
        EventKey {
            t: at,
            class,
            id: StableId::logical("forl.observed-dispatch.event.v1", &[name.as_bytes()]),
        },
        within,
        action.digest(),
        action,
    )
}

pub fn events(available: SimTimeNs, announce: bool) -> Vec<ScheduledEvent<Action>> {
    let mut events = vec![
        event(
            SimTimeNs(HOUR_NS),
            PriorityClass::Collect,
            "collect-produced-stock",
            Action::Collect { sample: 1, available, announce },
        ),
        event(
            SimTimeNs(HOUR_NS),
            PriorityClass::Release,
            "publish-first-boundary",
            Action::Publish,
        ),
        event(
            SimTimeNs(HOUR_NS),
            PriorityClass::Wake,
            "planner-after-collection",
            Action::Wake,
        ),
        event(
            ANNOUNCED_RELEASE,
            PriorityClass::Release,
            "publish-second-boundary",
            Action::Publish,
        ),
        event(
            ANNOUNCED_RELEASE,
            PriorityClass::Wake,
            "planner-at-announced-release",
            Action::Wake,
        ),
    ];
    if available > ANNOUNCED_RELEASE {
        events.push(event(
            available,
            PriorityClass::Release,
            "actual-late-release",
            Action::Publish,
        ));
    }
    events
}

#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Debug)]
pub enum DriverError {
    Native(plant::DriverError),
    Observation(ObserveError),
    Admission(AdmissionError),
    Stamp(StampError),
    Budget(Stop),
    WrongEventClass,
    UnpublishedBoundary,
    ArithmeticDomain,
    ScriptedRefusal,
}

/// Ordinary owned fields make the observation buffer part of native rollback.
/// No Debug implementation can accidentally print the prerelease buffer.
#[derive(Clone)]
pub struct Driver<'a> {
    inner: plant::Driver<'a>,
    timeline: ObservationTimeline,
    readers: BTreeSet<SeatId>,
    handled: Vec<StableId>,
    wakes: Vec<ActorSnapshot>,
}

impl Driver<'_> {
    pub fn wakes(&self) -> &[ActorSnapshot] {
        &self.wakes
    }
}

impl<'a> ObservationDriver<'a> for Driver<'a> {
    fn observations(&self) -> &ObservationTimeline {
        &self.timeline
    }
}

impl<'a> OperationalDriver<'a> for Driver<'a> {
    type Event = Action;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.inner.digest().as_bytes());
        out.field(self.timeline.evaluator_digest().as_bytes());
        let mut readers = Encoder::new();
        for seat in &self.readers { readers.field(seat.as_str().as_bytes()); }
        out.field(&readers.into_bytes());
        out.field(&(self.handled.len() as u64).to_le_bytes());
        for id in &self.handled {
            out.field(id.0.as_bytes());
        }
        out.field(&(self.wakes.len() as u64).to_le_bytes());
        for wake in &self.wakes {
            out.field(wake.digest().as_bytes());
        }
        // Trusted checkpoint only: never copied into an actor projection.
        Digest32::of("forl.observed-dispatch.driver.v1", &out.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'a>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.inner.next_interval_boundary(state, meter).map_err(DriverError::Native)
    }

    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'a>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        // Do not seal the observation cursor here: Class-4 collection must
        // still be able to stage a reading at this interval's end.
        self.inner
            .settle_interval(state, end, meter)
            .map_err(DriverError::Native)
    }

    fn handle_event(
        &mut self,
        state: &mut OperationalState<'a>,
        event: &ScheduledEvent<Action>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Action>, Self::Error> {
        meter.charge(WorkUnits(1)).map_err(DriverError::Budget)?;
        self.handled.push(event.key().id);
        match event.payload() {
            Action::Collect { sample, available, announce } => {
                if event.key().class != PriorityClass::Collect {
                    return Err(DriverError::WrongEventClass);
                }
                let mass_fg = state
                    .farm()
                    .tank(&tank(3))
                    .ok_or(DriverError::ArithmeticDomain)?
                    .mass_fg();
                let value = Rational::from_int(
                    i128::try_from(mass_fg).map_err(|_| DriverError::ArithmeticDomain)?,
                );
                let stamp = QuadTemporalStamp::new(
                    TimeAxis::Sim(world_id()),
                    (state.now(), SimTimeNs(24 * HOUR_NS)),
                    Some(state.now()),
                    *available,
                    state.now(),
                    None,
                )
                .map_err(DriverError::Stamp)?;
                self.timeline
                    .queue_observation(ObservationRecord::new(
                        channel(),
                        ObservationKey { sample: *sample, revision: 0 },
                        stamp,
                        value,
                        false,
                    ))
                    .map_err(DriverError::Admission)?;
                if *announce {
                    self.timeline
                        .queue_notice(ScheduleNotice::new(
                            world_id(),
                            channel(),
                            *sample,
                            *sample,
                            AccessClass::SeatRestricted(self.readers.clone()),
                            state.now(),
                            state.now(),
                            Some(ANNOUNCED_RELEASE),
                        ).map_err(DriverError::Admission)?)
                        .map_err(DriverError::Admission)?;
                }
            }
            Action::Publish => {
                if event.key().class != PriorityClass::Release {
                    return Err(DriverError::WrongEventClass);
                }
                self.timeline
                    .advance_to(state.now())
                    .map_err(DriverError::Admission)?;
            }
            Action::Wake => {
                if event.key().class != PriorityClass::Wake {
                    return Err(DriverError::WrongEventClass);
                }
                if self.timeline.now() != Some(state.now()) {
                    return Err(DriverError::UnpublishedBoundary);
                }
                let query = AsOf::at(TimeAxis::Sim(world_id()), state.now())
                    .map_err(DriverError::Stamp)?;
                let snapshot = self.timeline
                    .observe(&planner(), &query)
                    .map_err(DriverError::Observation)?;
                // Staged in the cloned driver, never emitted externally while
                // the boundary may still fail. Only committed wakes are read.
                self.wakes.push(snapshot);
            }
            Action::Reject => return Err(DriverError::ScriptedRefusal),
        }
        Ok(EventOutcome {
            effect: OperationalEffect::Observation(self.digest()),
            generated: Vec::new(),
        })
    }
}

pub fn simulation<'a>(
    materials: &'a Materials,
    events: Vec<ScheduledEvent<Action>>,
) -> OperationalSimulation<'a, Driver<'a>> {
    simulation_with_extra_channels(materials, events, 0)
}

/// Explicit synthetic auxiliary observations exercise bounded actor delivery.
/// The product channel still comes only from the native Class-4 collection.
pub fn simulation_with_extra_channels<'a>(
    materials: &'a Materials,
    events: Vec<ScheduledEvent<Action>>,
    extra_channels: usize,
) -> OperationalSimulation<'a, Driver<'a>> {
    simulation_with_readers(materials, events, extra_channels, [planner()].into_iter().collect())
}

/// The trusted fixture explicitly declares the readers of both the collected
/// value and its release notice. Other seats retain the ordinary access filter.
pub fn simulation_with_readers<'a>(
    materials: &'a Materials,
    events: Vec<ScheduledEvent<Action>>,
    extra_channels: usize,
    readers: BTreeSet<SeatId>,
) -> OperationalSimulation<'a, Driver<'a>> {
    let base = plant::simulation(materials, StorageLimits::default(), Vec::new());
    let mut definitions = vec![ChannelDefinition {
        channel: channel(),
        access: AccessClass::SeatRestricted(readers.clone()),
        freshness: FreshnessPolicy::Unlimited,
    }];
    let auxiliary: Vec<_> = (0..extra_channels).map(|index|
        ChannelId::parse(&format!("aux-observation-{index:04}")).unwrap()).collect();
    definitions.extend(auxiliary.iter().map(|channel| ChannelDefinition {
        channel: channel.clone(),
        access: AccessClass::SeatRestricted(readers.clone()),
        freshness: FreshnessPolicy::Unlimited,
    }));
    let mut timeline = ObservationTimeline::new(
        world_id(),
        SimTimeNs(0),
        definitions,
    )
    .unwrap();
    for (index, channel) in auxiliary.into_iter().enumerate() {
        let sample = u64::try_from(index).unwrap().checked_add(100).unwrap();
        let stamp = QuadTemporalStamp::new(
            TimeAxis::Sim(world_id()),
            (SimTimeNs(0), SimTimeNs(24 * HOUR_NS)),
            Some(SimTimeNs(0)), SimTimeNs(0), SimTimeNs(0), None,
        ).unwrap();
        timeline.queue_observation(ObservationRecord::new(
            channel, ObservationKey { sample, revision: 0 }, stamp,
            Rational::from_int(index as i128), false,
        )).unwrap();
    }
    timeline.advance_to(SimTimeNs(0)).unwrap();
    OperationalSimulation::new(
        base.state().clone(),
        Driver {
            inner: base.driver().clone(),
            timeline,
            readers,
            handled: Vec::new(),
            wakes: Vec::new(),
        },
        PriorityOrder::canonical(vec!["Planner".into()]).unwrap(),
        base.clocks().clone(),
        events,
    )
    .unwrap()
}

fn print_snapshot(snapshot: &ActorSnapshot) {
    for (channel, value) in snapshot.channels() {
        let at = snapshot.query().available_through().0;
        match &value.state {
            KnowledgeState::Known { value, .. } => println!(
                "lane=synthetic gate_eligible=false at_ns={} channel={} state=Known mass_fg={}/{}",
                at, channel.as_str(), value.num(), value.den().get(),
            ),
            KnowledgeState::Pending { .. } => println!(
                "lane=synthetic gate_eligible=false at_ns={} channel={} state=Pending",
                at, channel.as_str(),
            ),
            KnowledgeState::Unknown => println!(
                "lane=synthetic gate_eligible=false at_ns={} channel={} state=Unknown",
                at, channel.as_str(),
            ),
            KnowledgeState::Stale { .. } => println!(
                "lane=synthetic gate_eligible=false at_ns={} channel={} state=Stale",
                at, channel.as_str(),
            ),
            KnowledgeState::Redacted { .. } => println!(
                "lane=synthetic gate_eligible=false at_ns={} channel={} state=Redacted",
                at, channel.as_str(),
            ),
        }
    }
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
    let mut world = simulation(&materials, events(available, announce));
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(1000));
    if let Some(error) = report.halt {
        return Err(format!("native observation scenario refused: {error:?}"));
    }
    for wake in world.driver().wakes() {
        print_snapshot(wake);
    }
    let view = world.observe(&planner()).map_err(|error| error.to_string())?;
    if view.channels().len() != 1 {
        return Err("expected exactly one permitted product-stock channel".into());
    }
    Ok(())
}
