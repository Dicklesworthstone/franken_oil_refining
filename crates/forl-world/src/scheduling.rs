//! Deterministic scheduling of the existing audited physical transactions.
//!
//! This is a trusted, in-memory BD-060/BD-149.2 development slice. The complete
//! boundary (its preceding interval and all events at its end) is atomic.
//! The decisions adapter adds per-move Class-9 admission and ordinary refusal
//! outcomes inside this boundary. This is not the sealed actor-facing WorldRunner.

mod advance;
mod checkpoint;
mod effect;
mod input;
mod receipt;

pub use checkpoint::{OperationalSnapshot, SnapshotError};
pub(crate) use effect::PhysicalSnapshot;
pub use input::{InputAdmissionError, OperationalInput};
pub use receipt::{ScheduleChangeReceipt, ScheduledBoundaryReceipt, ScheduledEventReceipt};

use crate::{
    BlendSettlementResult, BoundaryResult, ModeledReleaseReceipt,
    OperatingEnvelopeTransitionReceipt, OperatingTransitionReceipt, OperationalState,
    OperatingTankAvailabilityReceipt,
    PhysicalPeriodReceipt, SettlementResult,
};
use forl_clock::{
    ClockError, ClockName, ClockSet, Digest32, EventKey, EventQueue, PriorityOrder, QueueError,
    ScheduledEvent, SimTimeNs,
};
use forl_flowsheet::network::{Stop, WorkMeter};

/// Trusted integration of a physical model and its owned control state.
///
/// A clone MUST isolate every mutable field. Shared immutable model references
/// are fine; shared mutable cells, external effects, wall time and randomness
/// are not. Failed work remains charged to the supplied meter, but no other
/// mutation may escape a candidate boundary. Event payloads must also contain
/// no shared mutable state or interior mutation: cloning a queue must isolate
/// its payloads just like driver state. The digest binds all control state,
/// rates and model parameters that can affect later execution. Every
/// scheduled payload digest must describe its actual immutable payload; the
/// generic queue cannot authenticate an arbitrary user-defined event type.
///
/// Interval quantities must be integrated for the requested [state.now(), end),
/// including intervals shortened by an event or stop. Changing the duration
/// label on a nominal full-step charge violates this contract.
pub trait OperationalDriver<'world>: Clone {
    type Event: Clone;
    type Error;

    fn digest(&self) -> Digest32;

    /// Earliest mandatory physical edge strictly after the accepted cursor.
    /// The default is appropriate only when no model needs a finer physical
    /// boundary than its declared clocks and events. Drivers of clocked native
    /// kernels should query their pinned graph; wrapping drivers must forward
    /// that query. Charge discovery work to the caller's shared meter.
    ///
    /// This is a pure query over the accepted state and card-bound control
    /// parameters. It must not mutate the driver or publish any side effect.
    /// Returning an edge at or before state.now() refuses the whole tentative
    /// boundary. A future edge beyond the requested horizon is harmless.
    fn next_interval_boundary(
        &self,
        _state: &OperationalState<'world>,
        _meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        Ok(None)
    }

    /// Execute exactly one native OperationalState::settle transaction.
    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'world>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error>;

    /// Execute one instantaneous native transaction, or an observation with no
    /// physical mutation. Batch simultaneous cargo/lifts in one native logistics
    /// operation so tank fills retain their canonical n-ary semantics.
    fn handle_event(
        &mut self,
        state: &mut OperationalState<'world>,
        event: &ScheduledEvent<Self::Event>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Self::Event>, Self::Error>;
}

/// Successful native effects retain their complete material/energy evidence.
#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Debug)]
pub enum OperationalEffect {
    Logistics(BoundaryResult),
    Transition(OperatingTransitionReceipt),
    Blend(BlendSettlementResult),
    /// Actual checked modeled coverage; no CoA or human authority is granted.
    Release(ModeledReleaseReceipt),
    /// History-bound capacity changes preserve all physical/accounting state.
    EnvelopeTransition(OperatingEnvelopeTransitionReceipt),
    /// Explicit outage/recovery preserving the tank's physical stock and quality.
    TankAvailability(OperatingTankAvailabilityReceipt),
    /// A native whole-world material close, with process-only energy evidence.
    /// Scheduled closes must use PriorityClass::Close.
    PeriodClose(PhysicalPeriodReceipt),
    /// Caller-owned evidence for a control-only event.
    /// Both native physical state and native history must remain unchanged.
    Observation(Digest32),
}

#[derive(Debug)]
pub struct EventOutcome<T> {
    pub effect: OperationalEffect,
    /// Admitted only after the current event is acknowledged. Same-tick
    /// children must follow its full ordering key, and identities cannot recur.
    pub generated: Vec<ScheduledEvent<T>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdvanceBudget {
    pub max_boundaries: u64,
    pub max_events: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetKind {
    Boundaries,
    Events,
}

/// Native refusals stay typed in Driver; the runner never converts a refusal
/// into a successful empty interval or silently drops a scheduled event.
#[derive(Debug)]
pub enum AdvanceError<E> {
    StopBeforeNow {
        now: SimTimeNs,
        stop: SimTimeNs,
    },
    Clock(ClockError),
    Queue(QueueError),
    BudgetExhausted {
        at: SimTimeNs,
        kind: BudgetKind,
    },
    WorkStopped {
        at: SimTimeNs,
        source: Stop,
    },
    Driver {
        at: SimTimeNs,
        event: Option<EventKey>,
        source: E,
    },
    InvalidIntervalReceipt {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    InvalidPhysicalBoundary {
        now: SimTimeNs,
        boundary: SimTimeNs,
    },
    InvalidEventReceipt {
        event: EventKey,
    },
}

/// Receipt plus native evidence for each accepted scheduled action.
#[derive(Debug)]
pub struct ScheduledEventResult {
    pub key: EventKey,
    pub effect: OperationalEffect,
}

#[derive(Debug)]
pub struct ScheduledBoundaryResult {
    pub interval: Option<SettlementResult>,
    pub events: Vec<ScheduledEventResult>,
    pub receipt: ScheduledBoundaryReceipt,
}

/// Earlier accepted boundaries are returned even when a later boundary fails.
/// Only the failed boundary is rolled back; attempted work is never refunded.
#[derive(Debug)]
pub struct AdvanceReport<E> {
    pub from: SimTimeNs,
    pub until: SimTimeNs,
    pub reached: SimTimeNs,
    pub boundaries: Vec<ScheduledBoundaryResult>,
    pub boundaries_attempted: u64,
    pub events_attempted: u64,
    pub halt: Option<AdvanceError<E>>,
}

impl<E> AdvanceReport<E> {
    pub fn is_complete(&self) -> bool {
        self.halt.is_none() && self.reached == self.until
    }
}

/// Successful stopping condition for an accepted native wake-boundary advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WakeAdvanceStop {
    /// The complete boundary at this instant contained one or more Class-8
    /// wakes. All same-time events, including generated Class-9 moves, ran.
    Wake { at: SimTimeNs },
    /// The requested inclusive horizon was reached without an earlier wake.
    Horizon,
}

/// Native boundary progress with an explicit successful stopping condition.
/// On failure, reason is None and advance.halt retains the typed error.
/// The embedded advance.until always remains the caller's horizon, so an
/// early successful wake stop need not satisfy AdvanceReport::is_complete().
#[derive(Debug)]
pub struct WakeAdvanceReport<E> {
    pub advance: AdvanceReport<E>,
    pub reason: Option<WakeAdvanceStop>,
}

/// Physical inventory, control state, clocks and event history form one
/// checkpoint. No mutable escape is provided for any of those components.
pub struct OperationalSimulation<'world, D: OperationalDriver<'world>> {
    state: OperationalState<'world>,
    driver: D,
    queue: EventQueue<D::Event>,
    clocks: ClockSet,
    digest: Digest32,
    head: Digest32,
    /// Immutable identity of the admitted initial state, driver, queue and clocks.
    lineage: Digest32,
}

impl<'world, D: OperationalDriver<'world>> OperationalSimulation<'world, D> {
    /// Input event order does not affect the admitted queue or genesis digest.
    pub fn new(
        state: OperationalState<'world>,
        driver: D,
        priority: PriorityOrder,
        clocks: ClockSet,
        events: Vec<ScheduledEvent<D::Event>>,
    ) -> Result<Self, QueueError> {
        let mut queue = EventQueue::new(state.now(), priority);
        for event in events {
            queue.push(event)?;
        }
        let digest = receipt::checkpoint(&state, driver.digest(), queue.digest(), clocks.digest());
        let head = Digest32::of(
            "forl.world.schedule-genesis.provisional.v1",
            digest.as_bytes(),
        );
        Ok(Self {
            state,
            driver,
            queue,
            clocks,
            digest,
            head,
            lineage: head,
        })
    }

    pub fn state(&self) -> &OperationalState<'world> {
        &self.state
    }
    pub fn driver(&self) -> &D {
        &self.driver
    }
    pub fn queue(&self) -> &EventQueue<D::Event> {
        &self.queue
    }
    pub fn clocks(&self) -> &ClockSet {
        &self.clocks
    }
    pub fn now(&self) -> SimTimeNs {
        self.state.now()
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn head(&self) -> Digest32 {
        self.head
    }
    /// Identical admitted initial configurations share a replay lineage.
    /// This is an evaluator identity, not an actor credential or branch id.
    pub fn lineage(&self) -> Digest32 {
        self.lineage
    }

    /// Admit a batch atomically. Its receipt is independent of insertion order.
    /// An empty batch is a no-op and does not create another history entry.
    pub fn enqueue(
        &mut self,
        events: Vec<ScheduledEvent<D::Event>>,
    ) -> Result<ScheduleChangeReceipt, QueueError> {
        let mut queue = self.queue.clone();
        for event in events {
            queue.push(event)?;
        }
        let after = receipt::checkpoint(
            &self.state,
            self.driver.digest(),
            queue.digest(),
            self.clocks.digest(),
        );
        let change = ScheduleChangeReceipt::new(self.now(), self.head, self.digest, after);
        if after != self.digest {
            self.queue = queue;
            self.digest = after;
            self.head = change.digest();
        }
        Ok(change)
    }
}
