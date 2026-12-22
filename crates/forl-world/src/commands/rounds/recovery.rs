//! Bounded host recovery for the native zero-latency wake collector.
//!
//! The transport supplies elapsed milliseconds from the original publication.
//! This module never reads a clock. Retries do not reset that origin or issue a
//! new wake. Replay consumes the retained inputs, including an independent host
//! deadline, without consulting live wall time. These are trusted in-memory
//! records, not signed wire receipts or a season-validity/authority service.

use super::{
    ActorWake, DecisionAction, DecisionRequest, Digest32, Encoder, NativeCommand,
    PriorityOrder, Reply, SeatId, WakeRound, WakeRoundError, WakeRoundLimits,
    WorkMeter, WorkUnits, requests_digest, validate_requests,
};
use forl_gym_contract::DecisionServiceModel;
use std::collections::BTreeMap;

/// A finite wall cap, shared by the original delivery and every redelivery.
/// The cap is exclusive: an elapsed reading at or beyond it times out. It is
/// diagnostic host time, never a simulation duration or decision latency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WakeRecoveryPolicy {
    wake_wall_cap_ms: u64,
    max_redeliveries: u8,
}

impl WakeRecoveryPolicy {
    pub fn new(wake_wall_cap_ms: u64, max_redeliveries: u8) -> Result<Self, WakeRoundError> {
        if wake_wall_cap_ms == 0 || max_redeliveries > 2 {
            return Err(WakeRoundError::InvalidRecoveryPolicy);
        }
        Ok(Self { wake_wall_cap_ms, max_redeliveries })
    }

    pub const fn wake_wall_cap_ms(self) -> u64 { self.wake_wall_cap_ms }
    pub const fn max_redeliveries(self) -> u8 { self.max_redeliveries }

    pub fn digest(self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(&self.wake_wall_cap_ms.to_le_bytes());
        out.field(&[self.max_redeliveries]);
        Digest32::of("forl.native-wake-recovery.policy.v1", &out.into_bytes())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WakeTimeoutReason {
    WallCap,
    TransportExhausted,
}

/// A terminal seat outcome for canonical conduct accounting. Transport details
/// deliberately do not cross this boundary. Only a complete native admission
/// should publish these outcomes; collection alone does not increment conduct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WakeCompletion {
    seat: SeatId,
    wake: Digest32,
    timed_out: bool,
}

impl WakeCompletion {
    pub(super) fn new(seat: SeatId, wake: Digest32, timed_out: bool) -> Self {
        Self { seat, wake, timed_out }
    }

    pub fn seat(&self) -> &SeatId { &self.seat }
    pub const fn wake(&self) -> Digest32 { self.wake }
    pub const fn timed_out(&self) -> bool { self.timed_out }
}

/// Recorded input from a trusted host, not actor-selected timing or identity.
/// Elapsed readings are relative to each wake's original publication and must
/// not decrease. The authenticated seat must own the exact issued wake. A late
/// batch is discarded before inspection and recorded as `WallCapReached`.
#[derive(Clone)]
pub enum WakeRecoveryInput<A> {
    Batch {
        seat: SeatId,
        wake: Digest32,
        elapsed_ms: u64,
        requests: Vec<DecisionRequest<NativeCommand<A>>>,
    },
    TransportFailure { seat: SeatId, wake: Digest32, elapsed_ms: u64 },
    WallCapReached { seat: SeatId, wake: Digest32, elapsed_ms: u64 },
    /// Independent execution invalidation, never a seat timeout or abstention.
    HostDeadline,
}

#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WakeRecoveryEffect {
    BatchAccepted,
    Redeliver(ActorWake),
    TimedOut(WakeTimeoutReason),
    HostInvalidated,
}

/// Opaque, bounded replay material for this exact round. Keep it beside the
/// native checkpoint, outside canonical history and away from individual actors.
/// Events are grouped in canonical seat order, preserving each seat's own event
/// sequence. There are at most three inputs per seat and one host deadline.
#[derive(Clone)]
pub struct WakeRecoveryLog<A> {
    round: Digest32,
    events: Vec<WakeRecoveryInput<A>>,
    digest: Digest32,
}

impl<A> WakeRecoveryLog<A> {
    pub const fn round_id(&self) -> Digest32 { self.round }
    pub const fn digest(&self) -> Digest32 { self.digest }
    pub fn event_count(&self) -> usize { self.events.len() }
    pub fn events(&self) -> &[WakeRecoveryInput<A>] { &self.events }
}

#[derive(Clone)]
pub(super) struct RecoveryMember<A> {
    elapsed_ms: u64,
    redeliveries: u8,
    pub(super) timeout: Option<WakeTimeoutReason>,
    events: Vec<WakeRecoveryInput<A>>,
}

#[derive(Clone)]
pub(super) struct RecoveryState<A> {
    policy: WakeRecoveryPolicy,
    pub(super) members: BTreeMap<SeatId, RecoveryMember<A>>,
    pub(super) host_deadline: bool,
}

impl<A: DecisionAction> RecoveryState<A> {
    pub(super) fn digest(&self, canonical: Digest32, order: &[SeatId]) -> Digest32 {
        let mut out = Encoder::new();
        out.field(canonical.as_bytes());
        out.field(self.policy.digest().as_bytes());
        out.field(&[u8::from(self.host_deadline)]);
        for seat in order {
            let member = &self.members[seat];
            let mut row = Encoder::new();
            row.field(seat.as_str().as_bytes());
            row.field(&member.elapsed_ms.to_le_bytes());
            row.field(&[member.redeliveries]);
            row.field(&[match member.timeout {
                None => 0,
                Some(WakeTimeoutReason::WallCap) => 1,
                Some(WakeTimeoutReason::TransportExhausted) => 2,
            }]);
            for event in &member.events { row.field(event.digest().as_bytes()); }
            out.field(&row.into_bytes());
        }
        Digest32::of("forl.native-wake-recovery.checkpoint.v1", &out.into_bytes())
    }
}

impl<A: DecisionAction> WakeRecoveryInput<A> {
    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::HostDeadline => out.field(&[3]),
            Self::Batch { seat, wake, elapsed_ms, requests } => {
                out.field(&[0]);
                encode_delivery(&mut out, seat, *wake, *elapsed_ms);
                out.field(requests_digest(requests).as_bytes());
            }
            Self::TransportFailure { seat, wake, elapsed_ms } => {
                out.field(&[1]);
                encode_delivery(&mut out, seat, *wake, *elapsed_ms);
            }
            Self::WallCapReached { seat, wake, elapsed_ms } => {
                out.field(&[2]);
                encode_delivery(&mut out, seat, *wake, *elapsed_ms);
            }
        }
        Digest32::of("forl.native-wake-recovery.input.v1", &out.into_bytes())
    }

    fn copy_work(&self) -> u64 {
        match self {
            Self::Batch { requests, .. } => 1 + requests.len() as u64
                + requests.iter().map(|request| request.citations.len() as u64).sum::<u64>(),
            _ => 1,
        }
    }
}

fn encode_delivery(out: &mut Encoder, seat: &SeatId, wake: Digest32, elapsed_ms: u64) {
    out.field(seat.as_str().as_bytes());
    out.field(wake.as_bytes());
    out.field(&elapsed_ms.to_le_bytes());
}

impl<A: DecisionAction> WakeRound<A> {
    pub fn new_with_recovery(
        priority: PriorityOrder,
        service: DecisionServiceModel,
        roster: Vec<(ActorWake, u8)>,
        limits: WakeRoundLimits,
        policy: WakeRecoveryPolicy,
        meter: &mut dyn WorkMeter,
    ) -> Result<Self, WakeRoundError> {
        let mut round = Self::new(priority, service, roster, limits, meter)?;
        meter.charge(WorkUnits(1 + round.len() as u64)).map_err(WakeRoundError::WorkStopped)?;
        let mut identity = Encoder::new();
        identity.field(round.id.as_bytes());
        identity.field(policy.digest().as_bytes());
        round.id = Digest32::of("forl.native-wake-round.recoverable.v1", &identity.into_bytes());
        round.recovery = Some(RecoveryState {
            policy, host_deadline: false,
            members: round.order.iter().cloned().map(|seat| (seat, RecoveryMember {
                elapsed_ms: 0, redeliveries: 0, timeout: None, events: Vec::new(),
            })).collect(),
        });
        Ok(round)
    }

    pub fn recovery_policy(&self) -> Option<WakeRecoveryPolicy> {
        self.recovery.as_ref().map(|recovery| recovery.policy)
    }

    /// Apply one recorded transport outcome atomically. Identity and finality
    /// are checked before any actor payload. Once a valid batch is received it
    /// stays final, even if native admission must retry or Class 9 later refuses
    /// a move. A stopped meter changes neither the reply nor recovery history.
    pub fn record(
        &mut self,
        input: WakeRecoveryInput<A>,
        meter: &mut dyn WorkMeter,
    ) -> Result<WakeRecoveryEffect, WakeRoundError> {
        let recovery = self.recovery.as_ref().ok_or(WakeRoundError::RecoveryNotEnabled)?;
        if recovery.host_deadline { return Err(WakeRoundError::HostDeadline); }
        let (seat, wake, elapsed_ms) = match &input {
            WakeRecoveryInput::HostDeadline => {
                meter.charge(WorkUnits(1)).map_err(WakeRoundError::WorkStopped)?;
                self.recovery.as_mut().expect("recovery checked above").host_deadline = true;
                return Ok(WakeRecoveryEffect::HostInvalidated);
            }
            WakeRecoveryInput::Batch { seat, wake, elapsed_ms, .. }
            | WakeRecoveryInput::TransportFailure { seat, wake, elapsed_ms }
            | WakeRecoveryInput::WallCapReached { seat, wake, elapsed_ms } =>
                (seat.clone(), *wake, *elapsed_ms),
        };
        let member = self.members.get(&seat).filter(|member| member.wake.id() == wake)
            .ok_or(WakeRoundError::InvalidWake)?;
        if member.reply.is_some() { return Err(WakeRoundError::AlreadySubmitted); }
        let delivery = &recovery.members[&seat];
        if elapsed_ms < delivery.elapsed_ms { return Err(WakeRoundError::TimeRegression); }
        if elapsed_ms >= recovery.policy.wake_wall_cap_ms {
            return self.record_timeout(
                seat.clone(), WakeTimeoutReason::WallCap,
                WakeRecoveryInput::WallCapReached { seat, wake, elapsed_ms }, elapsed_ms, meter,
            );
        }
        match input {
            WakeRecoveryInput::Batch { requests, .. } => {
                // Bound before traversing/copying actor-controlled requests.
                let copy_work = validate_requests(&requests, member.cap)?;
                meter.charge(WorkUnits(1 + copy_work)).map_err(WakeRoundError::WorkStopped)?;
                self.accept_reply(&seat, wake, requests, meter)?;
                // The preceding charge covers this normalized replay copy.
                let requests = self.members[&seat].reply.as_ref()
                    .expect("reply was just accepted").requests.clone();
                let delivery = self.recovery.as_mut().expect("recovery checked above")
                    .members.get_mut(&seat).expect("member checked above");
                delivery.elapsed_ms = elapsed_ms;
                delivery.events.push(WakeRecoveryInput::Batch { seat, wake, elapsed_ms, requests });
                Ok(WakeRecoveryEffect::BatchAccepted)
            }
            WakeRecoveryInput::TransportFailure { .. } => {
                if delivery.redeliveries == recovery.policy.max_redeliveries {
                    return self.record_timeout(seat, WakeTimeoutReason::TransportExhausted,
                        input, elapsed_ms, meter);
                }
                // One bounded first-page copy; no new observation or wake credit.
                meter.charge(WorkUnits(2)).map_err(WakeRoundError::WorkStopped)?;
                let wake = member.wake.clone();
                let delivery = self.recovery.as_mut().expect("recovery checked above")
                    .members.get_mut(&seat).expect("member checked above");
                delivery.redeliveries += 1;
                delivery.elapsed_ms = elapsed_ms;
                delivery.events.push(input);
                Ok(WakeRecoveryEffect::Redeliver(wake))
            }
            WakeRecoveryInput::WallCapReached { .. } => Err(WakeRoundError::DeadlineNotReached),
            WakeRecoveryInput::HostDeadline => unreachable!("host deadline handled above"),
        }
    }

    fn record_timeout(
        &mut self,
        seat: SeatId,
        reason: WakeTimeoutReason,
        input: WakeRecoveryInput<A>,
        elapsed_ms: u64,
        meter: &mut dyn WorkMeter,
    ) -> Result<WakeRecoveryEffect, WakeRoundError> {
        meter.charge(WorkUnits(3)).map_err(WakeRoundError::WorkStopped)?;
        let requests = vec![DecisionRequest { action: NativeCommand::Abstain, citations: Vec::new() }];
        let digest = requests_digest(&requests);
        self.members.get_mut(&seat).expect("member checked before timeout").reply =
            Some(Reply { requests, digest, copy_work: 1 });
        let delivery = self.recovery.as_mut().expect("recovery checked before timeout")
            .members.get_mut(&seat).expect("member checked before timeout");
        delivery.elapsed_ms = elapsed_ms;
        delivery.timeout = Some(reason);
        delivery.events.push(input);
        Ok(WakeRecoveryEffect::TimedOut(reason))
    }

    /// Retain a bounded, isolated replay copy. Rejected calls do not grow it.
    /// Late payloads are absent; only their terminal wall-cap event is retained.
    pub fn recovery_log(
        &self, meter: &mut dyn WorkMeter,
    ) -> Result<WakeRecoveryLog<A>, WakeRoundError> {
        let recovery = self.recovery.as_ref().ok_or(WakeRoundError::RecoveryNotEnabled)?;
        let work = 1 + self.len() as u64 + u64::from(recovery.host_deadline)
            + recovery.members.values().flat_map(|member| &member.events)
                .map(WakeRecoveryInput::copy_work).sum::<u64>();
        meter.charge(WorkUnits(work)).map_err(WakeRoundError::WorkStopped)?;
        let mut events: Vec<_> = self.order.iter().flat_map(|seat|
            recovery.members[seat].events.iter().cloned()
        ).collect();
        if recovery.host_deadline { events.push(WakeRecoveryInput::HostDeadline); }
        Ok(WakeRecoveryLog { round: self.id, events, digest: self.digest() })
    }

    /// Replay onto a fresh collector for the same issued roster and policy.
    /// Partial logs restore remaining retry allowance, and complete logs restore
    /// final replies. All replay changes publish together; attempted work remains
    /// charged on failure. This is in-memory recovery, not a durable wire codec.
    pub fn replay(
        &mut self, log: &WakeRecoveryLog<A>, meter: &mut dyn WorkMeter,
    ) -> Result<(), WakeRoundError> {
        let recovery = self.recovery.as_ref().ok_or(WakeRoundError::RecoveryNotEnabled)?;
        if self.id != log.round { return Err(WakeRoundError::RecoveryMismatch); }
        if recovery.host_deadline || recovery.members.values().any(|member| !member.events.is_empty())
            || self.members.values().any(|member| member.reply.is_some())
        {
            return Err(WakeRoundError::RecoveryAlreadyStarted);
        }
        let work = 1 + self.len() as u64 + log.events.iter()
            .map(WakeRecoveryInput::copy_work).sum::<u64>();
        meter.charge(WorkUnits(work)).map_err(WakeRoundError::WorkStopped)?;
        let mut candidate = self.clone();
        for event in &log.events { candidate.record(event.clone(), meter)?; }
        if candidate.digest() != log.digest { return Err(WakeRoundError::RecoveryMismatch); }
        *self = candidate;
        Ok(())
    }
}
