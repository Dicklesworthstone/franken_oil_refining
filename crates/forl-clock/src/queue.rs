use crate::order::OrderedKey;
use crate::{PriorityError, PriorityOrder, WithinClass};
use forl_types::{Digest32, Encoder, EventKey, SharedMap, SimTimeNs, StableId};
use std::collections::BTreeMap;

/// Immutable scheduling metadata and caller-owned payload. The caller supplies
/// the canonical payload digest; this generic queue cannot validate the meaning
/// of an arbitrary T. Do not put externally mutable state behind the payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduledEvent<T> {
    key: EventKey,
    within: WithinClass,
    payload_digest: Digest32,
    payload: T,
}

impl<T> ScheduledEvent<T> {
    pub fn new(key: EventKey, within: WithinClass, payload_digest: Digest32, payload: T) -> Self {
        Self {
            key,
            within,
            payload_digest,
            payload,
        }
    }

    pub fn key(&self) -> EventKey {
        self.key
    }
    pub fn within(&self) -> &WithinClass {
        &self.within
    }
    pub fn payload_digest(&self) -> Digest32 {
        self.payload_digest
    }
    pub fn payload(&self) -> &T {
        &self.payload
    }
    pub fn into_payload(self) -> T {
        self.payload
    }

    /// Binds logical identity, instant, class, explicit role/seat/move fields
    /// and payload identity. The queue additionally binds their admitted ranks.
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        let Self {
            key,
            within,
            payload_digest,
            payload: _, // Its digest stands for it.
        } = self;
        out.field(&key.encode());
        within.encode(&mut out);
        out.field(payload_digest.as_bytes());
        Digest32::of("forl.scheduled_event.v1", &out.into_bytes())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueueError {
    Order(PriorityError),
    PastEvent {
        at: SimTimeNs,
        now: SimTimeNs,
    },
    PastCursor {
        requested: SimTimeNs,
        now: SimTimeNs,
    },
    DuplicateId(StableId),
    AmbiguousOrder {
        existing: EventKey,
        incoming: EventKey,
    },
    BeforeAcknowledgedOrder(EventKey),
    UnhandledEvent {
        at: SimTimeNs,
        requested: SimTimeNs,
    },
    Empty,
    HeadMismatch {
        expected: EventKey,
        actual: EventKey,
    },
    PayloadMismatch {
        expected: Digest32,
        actual: Digest32,
    },
}

impl QueueError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Order(error) => Some(error.refusal_code()),
            Self::AmbiguousOrder { .. } | Self::BeforeAcknowledgedOrder(_) => Some(944),
            _ => None,
        }
    }
}

impl std::fmt::Display for QueueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for QueueError {}

/// An explicit queue cursor with a same-tick execution watermark. Pushes do
/// not consume events. Checked acknowledgement removes only the expected head.
/// A clone is a separate staged branch, not a durable or global deduplication
/// service. Every admitted logical identity is retained for this queue's life.
#[derive(Clone, Debug)]
pub struct EventQueue<T: Clone> {
    now: SimTimeNs,
    order: PriorityOrder,
    pending: BTreeMap<OrderedKey, ScheduledEvent<T>>,
    /// Includes pending and acknowledged events. Values bind the original
    /// occurrence/payload even after the pending event has been removed.
    admitted: SharedMap<StableId, Digest32>,
    /// Of every acknowledged event, in the order of their acknowledgement.
    retired: Digest32,
    watermark: Option<OrderedKey>,
}

impl<T: Clone> EventQueue<T> {
    pub fn new(now: SimTimeNs, order: PriorityOrder) -> Self {
        Self {
            now,
            order,
            pending: BTreeMap::new(),
            admitted: SharedMap::new(),
            retired: Digest32::of("forl.event_queue.retired.v1", &[]),
            watermark: None,
        }
    }

    pub fn now(&self) -> SimTimeNs {
        self.now
    }
    pub fn len(&self) -> usize {
        self.pending.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
    pub fn priority_order(&self) -> &PriorityOrder {
        &self.order
    }

    pub fn peek(&self) -> Option<&ScheduledEvent<T>> {
        self.pending.first_key_value().map(|(_, event)| event)
    }

    pub fn next_time(&self) -> Option<SimTimeNs> {
        self.peek().map(|event| event.key.t)
    }

    pub fn push(&mut self, event: ScheduledEvent<T>) -> Result<(), QueueError> {
        if event.key.t < self.now {
            return Err(QueueError::PastEvent {
                at: event.key.t,
                now: self.now,
            });
        }
        if self.admitted.contains_key(&event.key.id) {
            return Err(QueueError::DuplicateId(event.key.id));
        }
        let ordered = self
            .order
            .ordered_key(event.key, &event.within)
            .map_err(QueueError::Order)?;
        if self.watermark.as_ref().is_some_and(|last| ordered <= *last) {
            return Err(QueueError::BeforeAcknowledgedOrder(event.key));
        }
        if let Some(existing) = self.pending.get(&ordered) {
            return Err(QueueError::AmbiguousOrder {
                existing: existing.key,
                incoming: event.key,
            });
        }
        self.admitted.insert(event.key.id, event.digest());
        self.pending.insert(ordered, event);
        Ok(())
    }

    /// Move the episode cursor without consuming anything. An event at the
    /// destination remains pending; an earlier unhandled event cannot be skipped.
    pub fn advance_to(&mut self, requested: SimTimeNs) -> Result<(), QueueError> {
        if requested < self.now {
            return Err(QueueError::PastCursor {
                requested,
                now: self.now,
            });
        }
        if let Some(at) = self.next_time()
            && at < requested
        {
            return Err(QueueError::UnhandledEvent { at, requested });
        }
        if requested > self.now {
            self.now = requested;
            self.watermark = None;
        }
        Ok(())
    }

    /// Acknowledge only the exact current head and payload identity. This queue
    /// does not execute the payload: a physical world must stage effects first.
    /// An acknowledged order cannot later be preceded by a new same-tick event.
    pub fn acknowledge(
        &mut self,
        expected: EventKey,
        expected_payload: Digest32,
    ) -> Result<ScheduledEvent<T>, QueueError> {
        let event = self.peek().ok_or(QueueError::Empty)?;
        if event.key != expected {
            return Err(QueueError::HeadMismatch {
                expected,
                actual: event.key,
            });
        }
        if event.payload_digest != expected_payload {
            return Err(QueueError::PayloadMismatch {
                expected: expected_payload,
                actual: event.payload_digest,
            });
        }
        let (ordered, event) = self
            .pending
            .pop_first()
            .expect("the checked head is present");
        let mut retired = Encoder::new();
        retired.field(self.retired.as_bytes());
        retired.field(self.identity(&event).as_bytes());
        self.retired = Digest32::of("forl.event_queue.retired.v1", &retired.into_bytes());
        self.now = event.key.t;
        self.watermark = Some(ordered);
        Ok(event)
    }

    /// The digest that an admitted event had when it came in.
    fn identity(&self, event: &ScheduledEvent<T>) -> Digest32 {
        *self
            .admitted
            .get(&event.key.id)
            .expect("a pending event has been admitted")
    }

    /// Canonical accepted scheduling state. Insertion permutations give the
    /// same digest. Pending payload identities, declared priorities, the
    /// execution watermark and all admitted/retired identities remain bound:
    /// what was admitted is what is pending and what the chain has retired. The
    /// cost follows the pending events and not the queue's whole life.
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        // A new field does not compile until it is named here (RC-28).
        let Self {
            now,
            order,
            pending,
            admitted,
            retired,
            watermark,
        } = self;
        out.field(&now.0.to_le_bytes());
        out.field(order.digest().as_bytes());
        match watermark {
            None => out.field(&[0]),
            Some(last) => {
                out.field(&[1]);
                out.field(&last.encode());
            }
        }
        out.field(&(pending.len() as u64).to_le_bytes());
        for (ordered, event) in pending {
            out.field(&ordered.encode());
            out.field(self.identity(event).as_bytes());
        }
        out.field(&(admitted.len() as u64).to_le_bytes());
        out.field(retired.as_bytes());
        Digest32::of("forl.event_queue.v2", &out.into_bytes())
    }
}
