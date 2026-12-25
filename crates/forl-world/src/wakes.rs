//! Bounded native owner attention over admitted clocks and sealed order notices.
//!
//! This is an in-memory host component, not the durable ObligationQueue or the
//! full gym WakePolicy. Keep it in the driver's isolated clone and bind its
//! evaluator digest. Publish generated events and actor deliveries only with
//! the enclosing accepted native boundary. The host authenticates all seats.
//!
//! Every clock and order cause for a seat/time shares one immutable Class-8
//! occurrence. Causes live in this runtime, so adding a notice never changes a
//! payload already admitted to the event queue. Mandatory notices have their
//! own acknowledged inbox; they are neither economic-budgeted nor placed in a
//! truncatable observation delta. A notice-only response permits abstention.

use crate::commands::CommandAccess;
use crate::orders::{OrderNotice, OrderNoticeAttention, OrderNoticeKind};
use forl_clock::{
    ClockName, EventKey, PriorityClass, PriorityOrder, ScheduledEvent, StableId, WithinClass,
};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::History;
use forl_gym_contract::observation_types::{Digest32, Encoder, SeatId, SimTimeNs, WorldId};
use std::collections::{BTreeMap, BTreeSet};

/// A deliberately narrow native policy. Other canonical WakePolicy triggers,
/// cascade laws, observation deltas and durable obligations belong to the host.
#[derive(Clone)]
pub struct WakeSeat {
    pub seat: SeatId,
    pub role: String,
    pub clocks: Vec<ClockName>,
    pub budget_per_season: u32,
}

/// Every retained collection has an explicit finite bound. Receipt capacity
/// counts source outboxes, distinct notices and accepted wake deliveries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WakeRuntimeLimits {
    pub max_seats: usize,
    pub max_clocks_per_seat: usize,
    pub max_pending_slots: usize,
    pub max_causes_per_slot: usize,
    pub max_notices: usize,
    pub max_receipts: usize,
}

impl Default for WakeRuntimeLimits {
    fn default() -> Self {
        Self {
            max_seats: 64,
            max_clocks_per_seat: 32,
            max_pending_slots: 256,
            max_causes_per_slot: 256,
            max_notices: 256,
            max_receipts: 8192,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WakeError {
    InvalidLimits,
    SeatCapacity,
    ClockCapacity,
    DuplicateSeat,
    DuplicateClock,
    UnknownRole,
    UnknownSeat,
    UnknownClock,
    WrongWorld,
    TimeBeforeCursor,
    EarlierWakePending,
    ClosedSlot,
    InvalidEvent,
    InvalidNoticeSource,
    InvalidFollowup,
    PendingCapacity,
    CauseCapacity,
    NoticeCapacity,
    ReceiptCapacity,
    ConflictingReceipt,
    WorkStopped(Stop),
}

impl std::fmt::Display for WakeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native wake routing stopped: {self:?}")
    }
}
impl std::error::Error for WakeError {}

/// Immutable occurrence identity. Only the router constructs these payloads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WakeEvent {
    world: WorldId,
    seat: SeatId,
    role: String,
    at: SimTimeNs,
}

impl WakeEvent {
    pub fn world(&self) -> &WorldId { &self.world }
    pub fn seat(&self) -> &SeatId { &self.seat }
    pub fn role(&self) -> &str { &self.role }
    pub fn at(&self) -> SimTimeNs { self.at }

    pub fn digest(&self) -> Digest32 {
        let Self { world, seat, role, at } = self;
        let mut out = Encoder::new();
        out.field(world.as_str().as_bytes());
        out.field(seat.as_str().as_bytes());
        out.field(role.as_bytes());
        out.field(&at.0.to_le_bytes());
        Digest32::of("forl.native-wake.occurrence.provisional.v1", &out.into_bytes())
    }

    fn key(&self) -> EventKey {
        EventKey {
            t: self.at,
            class: PriorityClass::Wake,
            id: StableId::logical("native-owner-wake", &[self.digest().as_bytes()]),
        }
    }

    fn within(&self) -> WithinClass {
        WithinClass::Wake { role: self.role.clone(), seat: self.seat.clone() }
    }

    fn scheduled(&self) -> ScheduledEvent<Self> {
        ScheduledEvent::new(self.key(), self.within(), self.digest(), self.clone())
    }
}

/// Only new occurrences are returned. Publication times are requirements for
/// the host to satisfy once, not events to insert blindly: a Class-7 source has
/// already passed that instant's publication phase. Class-1 renewal/expiry may
/// introduce an otherwise unscheduled boundary that still needs publication.
#[derive(Clone, Default)]
pub struct WakeSchedule {
    pub events: Vec<ScheduledEvent<WakeEvent>>,
    pub publication_times: Vec<SimTimeNs>,
}

/// An economic reason is either an admitted clock or a native order's sealed
/// authored escalation. Actors cannot manufacture a mandatory reason here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WakeCause {
    Clock(ClockName),
    Order(OrderNotice),
}

impl WakeCause {
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::Clock(clock) => {
                out.field(&[0]);
                out.field(clock.as_str().as_bytes());
            }
            Self::Order(notice) => {
                out.field(&[1]);
                out.field(notice.digest().as_bytes());
            }
        }
        Digest32::of("forl.native-wake.cause.provisional.v1", &out.into_bytes())
    }

    fn is_ordinary(&self) -> bool {
        match self {
            Self::Clock(_) => true,
            Self::Order(notice) => notice.ordinary_wake_requested(),
        }
    }
}

/// Actor-safe reasons and complete owned mandatory payload. The host freezes a
/// real observation with the returned access through issue_wake_with_access.
/// An ordinary-only budget denial has no access and opens no command context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WakeDelivery {
    seat: SeatId,
    at: SimTimeNs,
    notices: Vec<OrderNotice>,
    ordinary_causes: Vec<WakeCause>,
    ordinary_admitted: bool,
    budget_exhausted: bool,
}

impl WakeDelivery {
    pub fn seat(&self) -> &SeatId { &self.seat }
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn notices(&self) -> &[OrderNotice] { &self.notices }
    pub fn ordinary_causes(&self) -> &[WakeCause] { &self.ordinary_causes }
    pub fn ordinary_admitted(&self) -> bool { self.ordinary_admitted }
    pub fn budget_exhausted(&self) -> bool { self.budget_exhausted }

    pub fn refusal_code(&self) -> Option<u16> {
        (!self.ordinary_causes.is_empty() && !self.ordinary_admitted).then_some(710)
    }

    pub fn refusal_exit(&self) -> Option<u8> {
        self.refusal_code().map(|_| 4)
    }

    pub fn access(&self) -> Option<CommandAccess> {
        if self.ordinary_admitted {
            Some(CommandAccess::ordinary())
        } else if !self.notices.is_empty() {
            Some(CommandAccess::notice_only(self.budget_exhausted))
        } else {
            None
        }
    }

    pub fn digest(&self) -> Digest32 {
        let Self { seat, at, notices: told, ordinary_causes, ordinary_admitted, budget_exhausted } = self;
        let mut out = Encoder::new();
        out.field(seat.as_str().as_bytes());
        out.field(&at.0.to_le_bytes());
        out.field(&[u8::from(*ordinary_admitted), u8::from(*budget_exhausted)]);
        let mut notices = Encoder::new();
        for notice in told { notices.field(notice.digest().as_bytes()); }
        out.field(&notices.into_bytes());
        let mut causes = Encoder::new();
        for cause in ordinary_causes { causes.field(cause.digest().as_bytes()); }
        out.field(&causes.into_bytes());
        Digest32::of("forl.native-wake.delivery.provisional.v1", &out.into_bytes())
    }
}

type SlotKey = (SimTimeNs, u32, SeatId);

#[derive(Clone)]
struct SeatState {
    role: String,
    rank: u32,
    clocks: BTreeSet<ClockName>,
    budget: u32,
    used: u32,
}

#[derive(Clone)]
struct Slot {
    event: WakeEvent,
    causes: BTreeMap<Digest32, WakeCause>,
}

/// A finite single-season runtime. Construct a new runtime for a new season;
/// there is no reset that could replenish a live actor's economic allowance.
#[derive(Clone)]
pub struct NativeWakeRuntime {
    world: WorldId,
    start: SimTimeNs,
    cursor: SimTimeNs,
    priority: PriorityOrder,
    seats: BTreeMap<SeatId, SeatState>,
    pending: BTreeMap<SlotKey, Slot>,
    notices: BTreeMap<Digest32, OrderNotice>,
    receipts: History<Digest32, Digest32>,
    watermark: Option<SlotKey>,
    limits: WakeRuntimeLimits,
    history: Digest32,
}

impl NativeWakeRuntime {
    pub fn new(
        world: WorldId,
        start: SimTimeNs,
        priority: PriorityOrder,
        seats: Vec<WakeSeat>,
        limits: WakeRuntimeLimits,
    ) -> Result<Self, WakeError> {
        if [limits.max_seats, limits.max_clocks_per_seat, limits.max_pending_slots,
            limits.max_causes_per_slot, limits.max_notices, limits.max_receipts]
            .contains(&0)
        {
            return Err(WakeError::InvalidLimits);
        }
        if seats.len() > limits.max_seats { return Err(WakeError::SeatCapacity); }
        let mut admitted = BTreeMap::new();
        for seat in seats {
            if seat.clocks.len() > limits.max_clocks_per_seat {
                return Err(WakeError::ClockCapacity);
            }
            let rank = priority.role_rank(&seat.role).map_err(|_| WakeError::UnknownRole)?;
            let count = seat.clocks.len();
            let clocks: BTreeSet<_> = seat.clocks.into_iter().collect();
            if clocks.len() != count { return Err(WakeError::DuplicateClock); }
            if admitted.insert(seat.seat, SeatState {
                role: seat.role, rank, clocks, budget: seat.budget_per_season, used: 0,
            }).is_some() {
                return Err(WakeError::DuplicateSeat);
            }
        }
        Ok(Self {
            world, start, cursor: start, priority, seats: admitted,
            pending: BTreeMap::new(), notices: BTreeMap::new(), receipts: History::new("forl.native-wake.receipts.provisional.v1"),
            watermark: None, limits,
            history: Digest32::of("forl.native-wake.genesis.provisional.v1", &[]),
        })
    }

    /// Coalesce a declared clock without spending its future wake credit.
    /// The caller publishes the returned queue additions in the same candidate
    /// transaction as this state. A failed admission must discard both.
    pub fn request_clock(
        &mut self,
        seat: &SeatId,
        at: SimTimeNs,
        clock: &ClockName,
        meter: &mut dyn WorkMeter,
    ) -> Result<WakeSchedule, WakeError> {
        meter.charge(WorkUnits(1)).map_err(WakeError::WorkStopped)?;
        let registered = self.seats.get(seat).ok_or(WakeError::UnknownSeat)?;
        if !registered.clocks.contains(clock) { return Err(WakeError::UnknownClock); }
        let mut candidate = self.clone();
        let mut schedule = WakeSchedule::default();
        candidate.add_cause(seat, at, WakeCause::Clock(clock.clone()), &mut schedule)?;
        *self = candidate;
        Ok(schedule)
    }

    /// Ingest only the native runtime's accepted outbox, never a scan of old
    /// notices. Source replay is inert, including after owner acknowledgement.
    /// Class-9 notices enter the owner inbox now, but need an explicitly supplied
    /// later time to schedule another command opportunity. No delay is invented.
    /// All validation, capacity and work failures leave this runtime unchanged.
    pub fn ingest_notices(
        &mut self,
        source: EventKey,
        notices: &[OrderNotice],
        followup: Option<SimTimeNs>,
        meter: &mut dyn WorkMeter,
    ) -> Result<WakeSchedule, WakeError> {
        meter.charge(WorkUnits(1)).map_err(WakeError::WorkStopped)?;
        if notices.is_empty() { return Ok(WakeSchedule::default()); }
        if notices.len() > self.limits.max_notices { return Err(WakeError::NoticeCapacity); }
        if !matches!(source.class, PriorityClass::Expire | PriorityClass::Execute | PriorityClass::ApplyMove) {
            return Err(WakeError::InvalidNoticeSource);
        }
        if followup.is_some_and(|at| at <= source.t) { return Err(WakeError::InvalidFollowup); }
        let mut normalized = BTreeMap::new();
        for notice in notices {
            meter.charge(WorkUnits(1)).map_err(WakeError::WorkStopped)?;
            if notice.world() != &self.world { return Err(WakeError::WrongWorld); }
            if notice.at() != source.t || !source_allows(source.class, notice.kind()) {
                return Err(WakeError::InvalidNoticeSource);
            }
            if !self.seats.contains_key(notice.seat()) { return Err(WakeError::UnknownSeat); }
            if let Some(previous) = normalized.insert(notice.id(), notice)
                && previous != notice
            {
                return Err(WakeError::ConflictingReceipt);
            }
        }
        let source_receipt = receipt_key("source", source.id.0);
        let mut source_bytes = Encoder::new();
        source_bytes.field(&source.encode());
        match followup {
            None => source_bytes.field(&[0]),
            Some(at) => { source_bytes.field(&[1]); source_bytes.field(&at.0.to_le_bytes()); }
        }
        for notice in normalized.values() { source_bytes.field(notice.digest().as_bytes()); }
        let source_digest = Digest32::of("forl.native-wake.source.provisional.v1", &source_bytes.into_bytes());
        if let Some(receipt) = self.receipts.get(&source_receipt) {
            return if *receipt == source_digest {
                Ok(WakeSchedule::default())
            } else {
                Err(WakeError::ConflictingReceipt)
            };
        }
        self.check_current_time(source.t)?;
        let same_time = source.class != PriorityClass::ApplyMove
            && self.priority.class_rank(source.class) < self.priority.class_rank(PriorityClass::Wake);
        let at = if same_time { Some(source.t) } else { followup };
        let mut candidate = self.clone();
        let mut schedule = WakeSchedule::default();
        candidate.insert_receipt(source_receipt, source_digest)?;
        for notice in normalized.values() {
            meter.charge(WorkUnits(1)).map_err(WakeError::WorkStopped)?;
            let seen = receipt_key("notice", notice.id());
            if let Some(receipt) = candidate.receipts.get(&seen) {
                if *receipt != notice.digest() { return Err(WakeError::ConflictingReceipt); }
                continue;
            }
            candidate.insert_receipt(seen, notice.digest())?;
            let mandatory = notice.attention() == OrderNoticeAttention::Mandatory;
            if mandatory {
                if candidate.notices.len() >= candidate.limits.max_notices {
                    return Err(WakeError::NoticeCapacity);
                }
                candidate.notices.insert(notice.id(), (**notice).clone());
            }
            if let Some(at) = at
                && (mandatory || notice.ordinary_wake_requested())
            {
                candidate.add_cause(notice.seat(), at, WakeCause::Order((**notice).clone()), &mut schedule)?;
            }
        }
        candidate.advance_cursor(source.t);
        schedule.publication_times.sort();
        schedule.publication_times.dedup();
        *self = candidate;
        Ok(schedule)
    }

    /// Accept the next router-owned Class-8 slot in the admitted role order.
    /// The enclosing driver must also succeed in freezing any returned command
    /// context and publishing its result before this delivery reaches an actor.
    pub fn handle(
        &mut self,
        key: EventKey,
        within: &WithinClass,
        event: &WakeEvent,
        meter: &mut dyn WorkMeter,
    ) -> Result<WakeDelivery, WakeError> {
        meter.charge(WorkUnits(1)).map_err(WakeError::WorkStopped)?;
        if event.world != self.world { return Err(WakeError::WrongWorld); }
        if key != event.key() || within != &event.within() { return Err(WakeError::InvalidEvent); }
        let registered = self.seats.get(event.seat()).ok_or(WakeError::UnknownSeat)?;
        if event.role != registered.role { return Err(WakeError::InvalidEvent); }
        let slot_key = (event.at, registered.rank, event.seat.clone());
        let Some((first, slot)) = self.pending.first_key_value() else { return Err(WakeError::ClosedSlot); };
        if first != &slot_key { return Err(WakeError::EarlierWakePending); }
        if slot.event != *event { return Err(WakeError::InvalidEvent); }
        if event.at < self.cursor { return Err(WakeError::TimeBeforeCursor); }
        let mut causes = Vec::new();
        for cause in slot.causes.values() {
            meter.charge(WorkUnits(1)).map_err(WakeError::WorkStopped)?;
            if cause.is_ordinary() { causes.push(cause.clone()); }
        }
        let mut notices = Vec::new();
        for notice in self.notices.values() {
            meter.charge(WorkUnits(1)).map_err(WakeError::WorkStopped)?;
            if notice.seat() == event.seat() { notices.push(notice.clone()); }
        }
        notices.sort_by_key(|notice| (notice.at(), notice.id()));
        let exhausted = registered.used >= registered.budget;
        let ordinary_admitted = !causes.is_empty() && !exhausted;
        let delivery = WakeDelivery {
            seat: event.seat.clone(), at: event.at, notices,
            ordinary_causes: causes, ordinary_admitted, budget_exhausted: exhausted,
        };
        let mut candidate = self.clone();
        candidate.insert_receipt(receipt_key("delivery", key.id.0), delivery.digest())?;
        candidate.pending.remove(&slot_key);
        if ordinary_admitted {
            candidate.seats.get_mut(event.seat()).expect("registered seat checked above").used += 1;
        }
        candidate.advance_cursor(event.at);
        candidate.watermark = Some(slot_key);
        let mut history = Encoder::new();
        history.field(candidate.history.as_bytes());
        history.field(event.digest().as_bytes());
        history.field(delivery.digest().as_bytes());
        candidate.history = Digest32::of("forl.native-wake.accepted.provisional.v1", &history.into_bytes());
        *self = candidate;
        Ok(delivery)
    }

    /// Complete pending mandatory inbox for an authenticated owner. This also
    /// exposes accepted Class-9 notices without requiring a retrograde wake.
    pub fn notices(&self, seat: &SeatId) -> Result<Vec<OrderNotice>, WakeError> {
        if !self.seats.contains_key(seat) { return Err(WakeError::UnknownSeat); }
        let mut notices: Vec<_> = self.notices.values().filter(|n| n.seat() == seat).cloned().collect();
        notices.sort_by_key(|notice| (notice.at(), notice.id()));
        Ok(notices)
    }

    /// Acknowledgement records delivery, not a control action. It clears no
    /// native order block. The host stages this together with the native order's
    /// acknowledgement and any response admission in its candidate transaction.
    pub fn acknowledge(&mut self, seat: &SeatId, id: Digest32) -> Result<bool, WakeError> {
        if !self.seats.contains_key(seat) { return Err(WakeError::UnknownSeat); }
        if !self.notices.get(&id).is_some_and(|notice| notice.seat() == seat) { return Ok(false); }
        self.notices.remove(&id);
        let mut history = Encoder::new();
        history.field(self.history.as_bytes());
        history.field(seat.as_str().as_bytes());
        history.field(id.as_bytes());
        self.history = Digest32::of("forl.native-wake.ack.provisional.v1", &history.into_bytes());
        Ok(true)
    }

    pub fn used(&self, seat: &SeatId) -> Result<u32, WakeError> {
        self.seats.get(seat).map(|seat| seat.used).ok_or(WakeError::UnknownSeat)
    }

    pub fn used_budget(&self, seat: &SeatId) -> Result<u32, WakeError> { self.used(seat) }

    pub fn remaining(&self, seat: &SeatId) -> Result<u32, WakeError> {
        self.seats.get(seat).map(|seat| seat.budget - seat.used).ok_or(WakeError::UnknownSeat)
    }

    pub fn pending_slots(&self) -> usize { self.pending.len() }

    /// How much of `max_notices` and of `max_receipts` is used.
    pub(crate) fn kept(&self) -> [usize; 2] { [self.notices.len(), self.receipts.len()] }

    fn check_current_time(&self, at: SimTimeNs) -> Result<(), WakeError> {
        if at < self.cursor { return Err(WakeError::TimeBeforeCursor); }
        if self.pending.first_key_value().is_some_and(|(key, _)| key.0 < at) {
            return Err(WakeError::EarlierWakePending);
        }
        Ok(())
    }

    fn add_cause(
        &mut self,
        seat: &SeatId,
        at: SimTimeNs,
        cause: WakeCause,
        schedule: &mut WakeSchedule,
    ) -> Result<(), WakeError> {
        if at < self.cursor { return Err(WakeError::TimeBeforeCursor); }
        let registered = self.seats.get(seat).ok_or(WakeError::UnknownSeat)?;
        let key = (at, registered.rank, seat.clone());
        if self.watermark.as_ref().is_some_and(|last| key <= *last) { return Err(WakeError::ClosedSlot); }
        if let Some(slot) = self.pending.get_mut(&key) {
            let id = cause.digest();
            if slot.causes.contains_key(&id) { return Ok(()); }
            if slot.causes.len() >= self.limits.max_causes_per_slot { return Err(WakeError::CauseCapacity); }
            slot.causes.insert(id, cause);
        } else {
            if self.pending.len() >= self.limits.max_pending_slots { return Err(WakeError::PendingCapacity); }
            let event = WakeEvent { world: self.world.clone(), seat: seat.clone(), role: registered.role.clone(), at };
            if self.receipts.contains_key(&receipt_key("delivery", event.key().id.0)) {
                return Err(WakeError::ClosedSlot);
            }
            self.pending.insert(key, Slot { event: event.clone(), causes: BTreeMap::from([(cause.digest(), cause)]) });
            schedule.events.push(event.scheduled());
            schedule.publication_times.push(at);
        }
        Ok(())
    }

    fn insert_receipt(&mut self, id: Digest32, digest: Digest32) -> Result<(), WakeError> {
        if let Some(previous) = self.receipts.get(&id) {
            return if *previous == digest { Ok(()) } else { Err(WakeError::ConflictingReceipt) };
        }
        if self.receipts.len() >= self.limits.max_receipts { return Err(WakeError::ReceiptCapacity); }
        self.receipts.insert(id, digest);
        Ok(())
    }

    fn advance_cursor(&mut self, at: SimTimeNs) {
        if at > self.cursor { self.cursor = at; self.watermark = None; }
    }

    /// Trusted checkpoint only; never expose this complete evaluator state to
    /// an actor. It binds pending merged causes, all receipts, acknowledgements,
    /// consumed credits, immutable seat policy and the explicit resource bounds.
    pub fn evaluator_digest(&self) -> Digest32 {
        // A new field does not compile until it is named here (RC-28).
        let Self { world, start, cursor, priority, seats: known, pending: slots, notices: open, receipts, watermark, limits, history } = self;
        let WakeRuntimeLimits { max_seats, max_clocks_per_seat, max_pending_slots, max_causes_per_slot, max_notices, max_receipts } = *limits;
        let mut out = Encoder::new();
        out.field(world.as_str().as_bytes());
        out.field(&start.0.to_le_bytes());
        out.field(&cursor.0.to_le_bytes());
        out.field(priority.digest().as_bytes());
        out.field(history.as_bytes());
        for limit in [max_seats, max_clocks_per_seat, max_pending_slots, max_causes_per_slot, max_notices, max_receipts] {
            out.field(&(limit as u64).to_le_bytes());
        }
        let mut seats = Encoder::new();
        for (id, SeatState { role, rank, clocks, budget, used }) in known {
            let mut row = Encoder::new();
            row.field(id.as_str().as_bytes());
            row.field(role.as_bytes());
            row.field(&rank.to_le_bytes());
            row.field(&budget.to_le_bytes());
            row.field(&used.to_le_bytes());
            for clock in clocks { row.field(clock.as_str().as_bytes()); }
            seats.field(&row.into_bytes());
        }
        out.field(&seats.into_bytes());
        let mut pending = Encoder::new();
        for Slot { event, causes } in slots.values() {
            let mut row = Encoder::new();
            row.field(event.digest().as_bytes());
            for (id, cause) in causes {
                row.field(id.as_bytes());
                row.field(cause.digest().as_bytes());
            }
            pending.field(&row.into_bytes());
        }
        out.field(&pending.into_bytes());
        let mut notices = Encoder::new();
        for (id, notice) in open {
            notices.field(id.as_bytes()); notices.field(notice.digest().as_bytes());
        }
        out.field(&notices.into_bytes());
        receipts.write(&mut out);
        match watermark {
            None => out.field(&[0]),
            Some((at, rank, seat)) => {
                out.field(&[1]); out.field(&at.0.to_le_bytes());
                out.field(&rank.to_le_bytes()); out.field(seat.as_str().as_bytes());
            }
        }
        Digest32::of("forl.native-wake.runtime.provisional.v2", &out.into_bytes())
    }
}

fn receipt_key(kind: &str, identity: Digest32) -> Digest32 {
    let mut out = Encoder::new();
    out.field(kind.as_bytes()); out.field(identity.as_bytes());
    Digest32::of("forl.native-wake.receipt-key.provisional.v1", &out.into_bytes())
}

fn source_allows(class: PriorityClass, kind: OrderNoticeKind) -> bool {
    match class {
        PriorityClass::Expire => matches!(kind, OrderNoticeKind::Expiring | OrderNoticeKind::Expired),
        PriorityClass::Execute => matches!(kind,
            OrderNoticeKind::Escalated | OrderNoticeKind::Critical | OrderNoticeKind::FallbackFired { .. }),
        PriorityClass::ApplyMove => matches!(kind,
            OrderNoticeKind::Expiring | OrderNoticeKind::Revoked | OrderNoticeKind::Critical
                | OrderNoticeKind::Escalated | OrderNoticeKind::FallbackFired { .. }),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::past;

    /// The receipts of past causes are under the digest by themselves (RC-18.4). `history` holds them as well.
    #[test]
    fn every_receipt_of_a_wake_counts() {
        let of = |n: u8| Digest32::of("test.rc-18.4", &[n]);
        let wakes = NativeWakeRuntime::new(
            WorldId::parse("world-wakes-past").unwrap(), SimTimeNs(0), PriorityOrder::canonical(vec![]).unwrap(),
            Vec::new(), WakeRuntimeLimits::default(),
        ).unwrap();
        // Entry 2 has another key than entry 1, and entry 3 another value.
        past::counts(&wakes, NativeWakeRuntime::evaluator_digest, |wakes| &mut wakes.receipts, 4, |n| {
            (of(if n == 3 { 1 } else { n }), of(u8::from(n == 3)))
        });
    }
}
