use super::{ClockName, Digest32, EventKey, OperationalState, SimTimeNs};
use forl_flowsheet::network::Encoder;

/// Simulation history for admitting pending work. This is separate from the
/// native material/energy history and never represents physical movement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleChangeReceipt {
    at: SimTimeNs,
    previous: Digest32,
    before: Digest32,
    after: Digest32,
    digest: Digest32,
}

impl ScheduleChangeReceipt {
    pub(super) fn new(
        at: SimTimeNs,
        previous: Digest32,
        before: Digest32,
        after: Digest32,
    ) -> Self {
        let digest = if before == after {
            previous
        } else {
            let mut bytes = Encoder::new();
            bytes.field(&at.0.to_le_bytes());
            for value in [previous, before, after] {
                bytes.field(value.as_bytes());
            }
            Digest32::of(
                "forl.world.schedule-change.provisional.v1",
                &bytes.into_bytes(),
            )
        };
        Self {
            at,
            previous,
            before,
            after,
            digest,
        }
    }

    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn previous(&self) -> Digest32 {
        self.previous
    }
    pub fn before_state(&self) -> Digest32 {
        self.before
    }
    pub fn after_state(&self) -> Digest32 {
        self.after
    }
    pub fn changed(&self) -> bool {
        self.before != self.after
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

/// Exact trace inputs retained after an event leaves the pending queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduledEventReceipt {
    pub key: EventKey,
    pub scheduled_event: Digest32,
    pub effect: Digest32,
}

/// Accepted complete boundary, including the preceding physical interval.
/// Zero-duration receipts contain events only; they never repeat physics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduledBoundaryReceipt {
    start: SimTimeNs,
    end: SimTimeNs,
    previous: Digest32,
    before: Digest32,
    after: Digest32,
    clocks: Vec<ClockName>,
    interval: Option<Digest32>,
    events: Vec<EventKey>,
    event_receipts: Vec<ScheduledEventReceipt>,
    digest: Digest32,
}

impl ScheduledBoundaryReceipt {
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    pub(super) fn new(
        start: SimTimeNs,
        end: SimTimeNs,
        previous: Digest32,
        before: Digest32,
        after: Digest32,
        clocks: Vec<ClockName>,
        interval: Option<Digest32>,
        events: &[(EventKey, Digest32, Digest32)],
    ) -> Self {
        let mut bytes = Encoder::new();
        bytes.field(&start.0.to_le_bytes());
        bytes.field(&end.0.to_le_bytes());
        for value in [previous, before, after] {
            bytes.field(value.as_bytes());
        }
        bytes.field(&(clocks.len() as u64).to_le_bytes());
        for clock in &clocks {
            bytes.field(clock.as_str().as_bytes());
        }
        match interval {
            Some(value) => {
                bytes.field(&[1]);
                bytes.field(value.as_bytes());
            }
            None => bytes.field(&[0]),
        }
        bytes.field(&(events.len() as u64).to_le_bytes());
        for (key, scheduled, effect) in events {
            bytes.field(&key.encode());
            bytes.field(scheduled.as_bytes());
            bytes.field(effect.as_bytes());
        }
        let digest = Digest32::of(
            "forl.world.scheduled-boundary.provisional.v1",
            &bytes.into_bytes(),
        );
        Self {
            start,
            end,
            previous,
            before,
            after,
            clocks,
            interval,
            events: events.iter().map(|entry| entry.0).collect(),
            event_receipts: events
                .iter()
                .map(|(key, scheduled, effect)| ScheduledEventReceipt {
                    key: *key,
                    scheduled_event: *scheduled,
                    effect: *effect,
                })
                .collect(),
            digest,
        }
    }

    pub fn start(&self) -> SimTimeNs {
        self.start
    }
    pub fn end(&self) -> SimTimeNs {
        self.end
    }
    pub fn previous(&self) -> Digest32 {
        self.previous
    }
    pub fn before_state(&self) -> Digest32 {
        self.before
    }
    pub fn after_state(&self) -> Digest32 {
        self.after
    }
    pub fn clocks(&self) -> &[ClockName] {
        &self.clocks
    }
    pub fn interval(&self) -> Option<Digest32> {
        self.interval
    }
    pub fn events(&self) -> &[EventKey] {
        &self.events
    }
    pub fn event_receipts(&self) -> &[ScheduledEventReceipt] {
        &self.event_receipts
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

pub(super) fn checkpoint(
    state: &OperationalState<'_>,
    driver: Digest32,
    queue: Digest32,
    clocks: Digest32,
) -> Digest32 {
    let mut bytes = Encoder::new();
    for digest in state.bound().into_iter().chain([driver, queue, clocks]) {
        bytes.field(digest.as_bytes());
    }
    Digest32::of(
        "forl.world.scheduled-checkpoint.provisional.v1",
        &bytes.into_bytes(),
    )
}
