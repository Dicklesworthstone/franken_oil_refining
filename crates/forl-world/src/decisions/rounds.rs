//! Atomic admission of every seat woken at one accepted native instant.
//!
//! This explicit zero-latency cohort is one host input transaction. Responses
//! must be collected outside canonical simulation history, then passed together
//! to the host's OperationalInput callback. Sorting separate input transactions
//! after admission cannot remove their arrival order from history receipts.

use super::{
    DecisionAction, DecisionAdmissionError, DecisionCoordinator, DecisionRequest,
    QueuedDecision,
};
use forl_clock::ScheduledEvent;
use forl_gym_contract::observation_types::{Digest32, SeatId, SimTimeNs};
use std::collections::BTreeMap;

/// Fixed upper bound on participants in one atomic response cohort. Individual
/// move and citation caps remain the registered coordinator's existing limits.
pub const MAX_ROUND_SEATS: usize = 64;

/// One host-authenticated seat's response to its exact issued wake. The host
/// supplies `seat`; actor-authored roles, claims and effective times are absent.
/// A cohort applies all of these batches at its explicit wake time.
#[derive(Clone)]
pub struct DecisionBatch<A> {
    pub seat: SeatId,
    pub wake: Digest32,
    pub requests: Vec<DecisionRequest<A>>,
}

/// A failed cohort publishes no participant's admission. These are native host
/// protocol errors; a malformed batch preserves its existing admission error
/// without inventing a refusal-catalogue subcase for the surrounding cohort.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionRoundError {
    EmptyRound,
    ParticipantLimit { participants: usize, limit: usize },
    TimeBeforeCursor,
    OlderWakeOutstanding { seat: SeatId },
    DuplicateSeat { seat: SeatId },
    MissingSeat { seat: SeatId },
    UnexpectedSeat { seat: SeatId },
    Batch { seat: SeatId, source: DecisionAdmissionError },
}

impl std::fmt::Display for DecisionRoundError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native decision round admission refused: {self:?}")
    }
}

impl std::error::Error for DecisionRoundError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Batch { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl DecisionCoordinator {
    /// Admit exactly the complete set of issued wakes at `at`, with no prior
    /// submissions in that cohort and no unanswered earlier wake. This method
    /// explicitly models zero simulated decision latency: every generated move
    /// applies at `at`. A later effective time requires a separate declared host
    /// protocol; it is never supplied by an actor response or inferred here.
    ///
    /// All roster checks precede the coordinator clone. Every batch then uses
    /// the normal wake, move-cap, citation and scheduler-order validation on
    /// that candidate. Only complete success publishes it. Returned events are
    /// ordered by the configured role rank, seat and original move index.
    ///
    /// The enclosing native driver must return all events through one
    /// OperationalInput transaction so a queue failure also rolls this back.
    /// Collecting responses must not append one history receipt per arrival.
    pub fn queue_round<A: DecisionAction>(
        &mut self,
        at: SimTimeNs,
        mut batches: Vec<DecisionBatch<A>>,
    ) -> Result<Vec<ScheduledEvent<QueuedDecision<A>>>, DecisionRoundError> {
        if batches.len() > MAX_ROUND_SEATS {
            return Err(DecisionRoundError::ParticipantLimit {
                participants: batches.len(), limit: MAX_ROUND_SEATS,
            });
        }
        if at < self.cursor {
            return Err(DecisionRoundError::TimeBeforeCursor);
        }
        if let Some((seat, _)) = self.seats.iter().find(|(_, registered)|
            registered.wake.as_ref().is_some_and(|wake|
                !wake.submitted && wake.context.at() < at
            )
        ) {
            return Err(DecisionRoundError::OlderWakeOutstanding { seat: seat.clone() });
        }
        let participants = self.seats.values().filter(|registered|
            registered.wake.as_ref().is_some_and(|wake| wake.context.at() == at)
        ).count();
        if participants > MAX_ROUND_SEATS {
            return Err(DecisionRoundError::ParticipantLimit {
                participants, limit: MAX_ROUND_SEATS,
            });
        }
        if participants == 0 {
            return Err(DecisionRoundError::EmptyRound);
        }
        let mut expected: Vec<_> = self.seats.iter().filter_map(|(seat, registered)|
            registered.wake.as_ref().filter(|wake| wake.context.at() == at)
                .map(|wake| (registered.rank, seat.clone(), wake.submitted))
        ).collect();
        expected.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        // A subset cannot complete a cohort whose other seat was already
        // admitted through the single-batch API, even if its moves have run.
        for (_, seat, submitted) in &expected {
            if *submitted {
                return Err(DecisionRoundError::Batch {
                    seat: seat.clone(), source: DecisionAdmissionError::WakeAlreadySubmitted,
                });
            }
        }
        batches.sort_by(|a, b| a.seat.cmp(&b.seat));
        for pair in batches.windows(2) {
            if pair[0].seat == pair[1].seat {
                return Err(DecisionRoundError::DuplicateSeat { seat: pair[0].seat.clone() });
            }
        }
        let mut responses: BTreeMap<_, _> = batches.into_iter()
            .map(|batch| (batch.seat.clone(), batch)).collect();
        for seat in responses.keys() {
            if !expected.iter().any(|(_, expected, _)| expected == seat) {
                return Err(DecisionRoundError::UnexpectedSeat { seat: seat.clone() });
            }
        }
        for (_, seat, _) in &expected {
            if !responses.contains_key(seat) {
                return Err(DecisionRoundError::MissingSeat { seat: seat.clone() });
            }
        }
        let mut candidate = self.clone();
        let mut events = Vec::new();
        for (_, seat, _) in expected {
            let batch = responses.remove(&seat).expect("complete cohort checked above");
            events.extend(candidate.queue_batch(&seat, batch.wake, at, batch.requests)
                .map_err(|source| DecisionRoundError::Batch { seat, source })?);
        }
        // Candidate events and seat state become available together. The
        // enclosing scheduler still stages their insertion before publication.
        *self = candidate;
        Ok(events)
    }
}

#[cfg(test)]
mod tests;
