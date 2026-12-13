//! Collect one complete zero-latency response cohort before native admission.
//!
//! Keep this buffer outside `OperationalSimulation::admit_input`: individual
//! arrivals are not canonical simulation events. Once every issued seat has
//! replied or reached its declared recovery outcome, submit the complete cohort
//! in one native transaction. The native
//! coordinator independently checks that its entire outstanding roster is
//! present and rechecks every command at Class 9.
//!
//! This is trusted in-memory host machinery, not an authentication provider,
//! actor port or asynchronous decision service. It never reads a clock, queue,
//! live observation timeline or physical state. Actors receive only their own
//! `ActorWake` and command outcomes, never the collector or another seat's reply.

use super::{ActorWake, NativeCommand};
use crate::decisions::{
    DecisionAction, DecisionAdmissionError, DecisionBatch, DecisionRequest,
    MAX_CITATIONS_PER_MOVE, MAX_ROUND_SEATS,
};
use forl_clock::PriorityOrder;
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::DecisionServiceModel;
use forl_gym_contract::canon::Canon;
use forl_gym_contract::observation_types::{Digest32, Encoder, SeatId, SimTimeNs, TimeAxis, WorldId};
use std::collections::BTreeMap;

pub(super) mod recovery;
use recovery::{RecoveryState, WakeCompletion};

const MAX_ROUND_MOVES_PER_SEAT: u8 = 64;

/// The host declares a finite participant bound, at most the native cohort
/// limit. Each roster entry separately supplies its declared seat batch cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WakeRoundLimits {
    max_seats: usize,
}

impl WakeRoundLimits {
    pub fn new(max_seats: usize) -> Result<Self, WakeRoundError> {
        if max_seats == 0 || max_seats > MAX_ROUND_SEATS {
            return Err(WakeRoundError::InvalidLimits);
        }
        Ok(Self { max_seats })
    }

    pub const fn max_seats(self) -> usize { self.max_seats }
}

impl Default for WakeRoundLimits {
    fn default() -> Self { Self { max_seats: MAX_ROUND_SEATS } }
}

/// Host collection errors. Invalid identity is checked before inspecting an
/// actor's batch; native authority and citation checks still happen at apply.
#[derive(Debug)]
pub enum WakeRoundError {
    InvalidLimits,
    EmptyRound,
    ParticipantLimit { participants: usize, limit: usize },
    UnsupportedServiceModel,
    InvalidSeatCap { seat: SeatId, cap: u8 },
    UnknownRole { seat: SeatId },
    DuplicateSeat { seat: SeatId },
    WrongWorld,
    WrongTime,
    InvalidActorWake { seat: SeatId },
    InvalidWake,
    AlreadySubmitted,
    InvalidRecoveryPolicy,
    RecoveryNotEnabled,
    RecoveryEventRequired,
    TimeRegression,
    DeadlineNotReached,
    RecoveryMismatch,
    RecoveryAlreadyStarted,
    HostDeadline,
    Batch(DecisionAdmissionError),
    Incomplete { pending: usize },
    WorkStopped(Stop),
}

impl std::fmt::Display for WakeRoundError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native wake round stopped: {self:?}")
    }
}
impl std::error::Error for WakeRoundError {}

#[derive(Clone)]
struct Reply<A> {
    requests: Vec<DecisionRequest<NativeCommand<A>>>,
    digest: Digest32,
    copy_work: u64,
}

#[derive(Clone)]
struct Member<A> {
    wake: ActorWake,
    rank: u32,
    cap: u8,
    reply: Option<Reply<A>>,
}

/// A fixed roster of same-world, same-time issued wakes with bounded replies.
///
/// The `u8` paired with each wake is the trusted host's declared seat cap. This
/// helper admits caps 1..=64; the native coordinator enforces its own configured
/// cap again. Generic direct-action payloads retain `DecisionAction`'s trusted,
/// isolated-clone/digest contract; their decoder must bound payload size before
/// constructing a request. This helper bounds participants, moves and citations.
///
/// The complete model declaration must be `m1_zero_latency()`. Nonzero latency,
/// queue/retry/outage laws and measured service classes need a decision service
/// implementation, so they cannot be silently treated as zero-latency here.
///
/// Clone/digest support host checkpoints and retries. There is deliberately no
/// `Debug` or serialization implementation that can dump other seats' replies.
#[derive(Clone)]
pub struct WakeRound<A> {
    id: Digest32,
    world: WorldId,
    at: SimTimeNs,
    limits: WakeRoundLimits,
    order: Vec<SeatId>,
    members: BTreeMap<SeatId, Member<A>>,
    recovery: Option<RecoveryState<A>>,
}

/// An immutable complete cohort, ordered by declared role, seat and original
/// move index. Admission still authenticates each issued native wake and is
/// atomic; obtaining this value does not schedule or apply any command.
#[derive(Clone)]
pub struct CompletedWakeRound<A> {
    id: Digest32,
    world: WorldId,
    at: SimTimeNs,
    digest: Digest32,
    host_digest: Digest32,
    batches: Vec<DecisionBatch<NativeCommand<A>>>,
    completions: Vec<WakeCompletion>,
}

impl<A> CompletedWakeRound<A> {
    pub const fn id(&self) -> Digest32 { self.id }
    pub fn world(&self) -> &WorldId { &self.world }
    pub const fn at(&self) -> SimTimeNs { self.at }
    pub const fn digest(&self) -> Digest32 { self.digest }
    /// Recovery diagnostics, including elapsed wall readings and deliveries.
    /// Keep this outside canonical native history and actor projections.
    pub const fn host_digest(&self) -> Digest32 { self.host_digest }
    pub fn completions(&self) -> &[WakeCompletion] { &self.completions }
    pub fn wake_timeouts(&self) -> usize {
        self.completions.iter().filter(|completion| completion.timed_out()).count()
    }
    pub fn batches(&self) -> &[DecisionBatch<NativeCommand<A>>] { &self.batches }
    pub fn into_batches(self) -> Vec<DecisionBatch<NativeCommand<A>>> { self.batches }
}

impl<A: DecisionAction> WakeRound<A> {
    pub fn new(
        priority: PriorityOrder,
        service: DecisionServiceModel,
        roster: Vec<(ActorWake, u8)>,
        limits: WakeRoundLimits,
        meter: &mut dyn WorkMeter,
    ) -> Result<Self, WakeRoundError> {
        if roster.is_empty() {
            return Err(WakeRoundError::EmptyRound);
        }
        if roster.len() > limits.max_seats {
            return Err(WakeRoundError::ParticipantLimit {
                participants: roster.len(), limit: limits.max_seats,
            });
        }
        if service != DecisionServiceModel::m1_zero_latency() {
            return Err(WakeRoundError::UnsupportedServiceModel);
        }
        meter.charge(WorkUnits(1 + roster.len() as u64))
            .map_err(WakeRoundError::WorkStopped)?;
        let world = roster[0].0.first_page().world().clone();
        let at = roster[0].0.at();
        let mut members = BTreeMap::new();
        for (wake, cap) in roster {
            let seat = wake.seat().clone();
            if cap == 0 || cap > MAX_ROUND_MOVES_PER_SEAT {
                return Err(WakeRoundError::InvalidSeatCap { seat, cap });
            }
            if wake.first_page().world() != &world {
                return Err(WakeRoundError::WrongWorld);
            }
            if wake.at() != at {
                return Err(WakeRoundError::WrongTime);
            }
            let page = wake.first_page();
            if page.binding() != wake.id() || page.cursor() != 0
                || page.query().recorded_through() != at
                || !matches!(page.query().axis(), TimeAxis::Sim(id) if id == &world)
            {
                return Err(WakeRoundError::InvalidActorWake { seat });
            }
            let rank = priority.role_rank(wake.role())
                .map_err(|_| WakeRoundError::UnknownRole { seat: seat.clone() })?;
            if members.contains_key(&seat) {
                return Err(WakeRoundError::DuplicateSeat { seat });
            }
            members.insert(seat, Member { wake, rank, cap, reply: None });
        }
        let mut order: Vec<_> = members.keys().cloned().collect();
        order.sort_by(|left, right| members[left].rank.cmp(&members[right].rank)
            .then_with(|| left.cmp(right)));
        let mut identity = Encoder::new();
        identity.field(world.as_str().as_bytes());
        identity.field(&at.0.to_le_bytes());
        identity.field(priority.digest().as_bytes());
        service.canon(&mut identity);
        identity.field(&(limits.max_seats as u64).to_le_bytes());
        for seat in &order {
            let member = &members[seat];
            let mut row = Encoder::new();
            row.field(seat.as_str().as_bytes());
            row.field(member.wake.role().as_bytes());
            row.field(member.wake.id().as_bytes());
            row.field(member.wake.digest().as_bytes());
            row.field(&[member.cap]);
            identity.field(&row.into_bytes());
        }
        let id = Digest32::of("forl.native-wake-round.logical.v1", &identity.into_bytes());
        Ok(Self { id, world, at, limits, order, members, recovery: None })
    }

    pub const fn id(&self) -> Digest32 { self.id }
    pub fn world(&self) -> &WorldId { &self.world }
    pub const fn at(&self) -> SimTimeNs { self.at }
    pub const fn limits(&self) -> WakeRoundLimits { self.limits }
    pub fn len(&self) -> usize { self.members.len() }
    pub fn is_empty(&self) -> bool { self.members.is_empty() }

    /// Unanswered seats in declared role/seat order, for the trusted host only.
    pub fn pending_seats(&self) -> Vec<&SeatId> {
        self.order.iter().filter(|seat| self.members[*seat].reply.is_none()).collect()
    }

    pub fn is_complete(&self) -> bool {
        !self.recovery.as_ref().is_some_and(|recovery| recovery.host_deadline)
            && self.members.values().all(|member| member.reply.is_some())
    }

    /// Accept one immutable response for an authenticated seat and exact wake.
    /// Validation, work charging and canonicalization finish before publication.
    /// Duplicate, malformed and stopped replies leave every prior reply intact.
    ///
    /// Citation order and repeated identical citations are normalized exactly
    /// like native batch admission. Move order is never changed. No observation
    /// is authenticated here: the native apply path checks frozen citations.
    /// Recoverable rounds require `record` with a host timing event instead.
    pub fn accept(
        &mut self,
        authenticated_seat: &SeatId,
        wake: Digest32,
        requests: Vec<DecisionRequest<NativeCommand<A>>>,
        meter: &mut dyn WorkMeter,
    ) -> Result<(), WakeRoundError> {
        if self.recovery.is_some() {
            return Err(WakeRoundError::RecoveryEventRequired);
        }
        self.accept_reply(authenticated_seat, wake, requests, meter)
    }

    fn accept_reply(
        &mut self,
        authenticated_seat: &SeatId,
        wake: Digest32,
        mut requests: Vec<DecisionRequest<NativeCommand<A>>>,
        meter: &mut dyn WorkMeter,
    ) -> Result<(), WakeRoundError> {
        let member = self.members.get(authenticated_seat)
            .filter(|member| member.wake.id() == wake)
            .ok_or(WakeRoundError::InvalidWake)?;
        if member.reply.is_some() {
            return Err(WakeRoundError::AlreadySubmitted);
        }
        let work = 1 + validate_requests(&requests, member.cap)?;
        meter.charge(WorkUnits(work)).map_err(WakeRoundError::WorkStopped)?;
        for request in &mut requests {
            request.citations.sort_by(|left, right| left.channel.cmp(&right.channel)
                .then_with(|| left.key.cmp(&right.key))
                .then_with(|| left.digest.cmp(&right.digest)));
            request.citations.dedup();
        }
        let digest = requests_digest(&requests);
        let copy_work = requests.len() as u64
            + requests.iter().map(|request| request.citations.len() as u64).sum::<u64>();
        self.members.get_mut(authenticated_seat).expect("authenticated roster member checked above")
            .reply = Some(Reply { requests, digest, copy_work });
        Ok(())
    }

    /// Prepare the one atomic native submission only after every member has
    /// replied. This read-only operation is retryable: a stopped copy or later
    /// queue-admission failure cannot consume the host's collected responses.
    /// Reusing the completed value cannot bypass native wake finality.
    pub fn finish(
        &self,
        meter: &mut dyn WorkMeter,
    ) -> Result<CompletedWakeRound<A>, WakeRoundError> {
        if self.recovery.as_ref().is_some_and(|recovery| recovery.host_deadline) {
            return Err(WakeRoundError::HostDeadline);
        }
        let pending = self.members.values().filter(|member| member.reply.is_none()).count();
        if pending != 0 {
            return Err(WakeRoundError::Incomplete { pending });
        }
        let work = 1 + self.members.values().map(|member|
            1 + member.reply.as_ref().expect("complete roster checked above").copy_work
        ).sum::<u64>();
        meter.charge(WorkUnits(work)).map_err(WakeRoundError::WorkStopped)?;
        let batches = self.order.iter().map(|seat| {
            let member = &self.members[seat];
            DecisionBatch {
                seat: seat.clone(),
                wake: member.wake.id(),
                requests: member.reply.as_ref().expect("complete roster checked above").requests.clone(),
            }
        }).collect();
        let completions = self.order.iter().map(|seat| WakeCompletion::new(
            seat.clone(), self.members[seat].wake.id(),
            self.recovery.as_ref().is_some_and(|recovery| recovery.members[seat].timeout.is_some()),
        )).collect();
        Ok(CompletedWakeRound {
            id: self.id, world: self.world.clone(), at: self.at,
            digest: self.canonical_digest(), host_digest: self.digest(), batches, completions,
        })
    }

    /// Host checkpoint identity. It binds delivered first pages and accepted
    /// replies in canonical roster order; it never records cross-seat arrival
    /// order. Recoverable rounds additionally bind transport diagnostics. Use
    /// `canonical_digest` for native history, and this digest for host recovery.
    /// This aggregate must not be returned to individual actors.
    pub fn digest(&self) -> Digest32 {
        let canonical = self.canonical_digest();
        match &self.recovery {
            Some(recovery) => recovery.digest(canonical, &self.order),
            None => canonical,
        }
    }

    /// Accepted actions and timeout conduct, independent of elapsed wall time
    /// and harmless transport retries. A recovery policy is part of the issued
    /// identity; a voluntary abstention and a timeout are distinct outcomes.
    pub fn canonical_digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.id.as_bytes());
        for seat in &self.order {
            let member = &self.members[seat];
            let mut row = Encoder::new();
            row.field(seat.as_str().as_bytes());
            row.field(member.wake.digest().as_bytes());
            match &member.reply {
                None => row.field(&[0]),
                Some(reply) => {
                    row.field(&[1]);
                    row.field(reply.digest.as_bytes());
                    if let Some(recovery) = &self.recovery {
                        row.field(&[u8::from(recovery.members[seat].timeout.is_some())]);
                    }
                }
            }
            out.field(&row.into_bytes());
        }
        if let Some(recovery) = &self.recovery {
            out.field(&[u8::from(recovery.host_deadline)]);
        }
        Digest32::of("forl.native-wake-round.checkpoint.v1", &out.into_bytes())
    }
}

fn validate_requests<A>(
    requests: &[DecisionRequest<NativeCommand<A>>], cap: u8,
) -> Result<u64, WakeRoundError> {
    if requests.is_empty() {
        return Err(WakeRoundError::Batch(DecisionAdmissionError::EmptyBatch));
    }
    if requests.len() > usize::from(cap) {
        return Err(WakeRoundError::Batch(DecisionAdmissionError::BatchOverCap {
            moves: requests.len(), cap,
        }));
    }
    if requests.iter().any(|request| request.citations.len() > MAX_CITATIONS_PER_MOVE) {
        return Err(WakeRoundError::Batch(DecisionAdmissionError::CitationLimitExceeded));
    }
    Ok(requests.len() as u64
        + requests.iter().map(|request| request.citations.len() as u64).sum::<u64>())
}

fn requests_digest<A: DecisionAction>(requests: &[DecisionRequest<NativeCommand<A>>]) -> Digest32 {
    let mut out = Encoder::new();
    for (index, request) in requests.iter().enumerate() {
        let mut row = Encoder::new();
        row.field(&(index as u32).to_le_bytes());
        row.field(request.action.digest().as_bytes());
        for citation in &request.citations {
            let mut evidence = Encoder::new();
            evidence.field(citation.channel.as_str().as_bytes());
            evidence.field(&citation.key.sample.to_le_bytes());
            evidence.field(&citation.key.revision.to_le_bytes());
            evidence.field(citation.digest.as_bytes());
            row.field(&evidence.into_bytes());
        }
        out.field(&row.into_bytes());
    }
    Digest32::of("forl.native-wake-round.response.v1", &out.into_bytes())
}
