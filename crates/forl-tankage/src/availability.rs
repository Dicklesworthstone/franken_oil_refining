//! Explicit tank availability decisions over exact physical state (BD-123.1).
//!
//! This is the execution primitive for an admitted outage or recovery, not an
//! outage-window calendar or a maintenance/authority model. Time is supplied by
//! the caller, and only the world layer knows an accepted process boundary.

use crate::{Digest32, SimTimeNs, TankError, TankFarm, TankId};
use forl_types::Encoder;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TankAvailability {
    InService,
    OutOfService,
}

impl TankAvailability {
    pub(crate) fn tag(self) -> u8 {
        match self {
            Self::InService => 0,
            Self::OutOfService => 1,
        }
    }
}

/// The expected farm identity includes material, release and availability
/// history. A replay cannot overwrite an intervening same-time decision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TankAvailabilityTransition {
    pub tank: TankId,
    pub at: SimTimeNs,
    pub expected_farm: Digest32,
    pub availability: TankAvailability,
    pub decision: Digest32,
}

#[derive(Debug, Eq, PartialEq)]
pub enum TankAvailabilityTransitionError {
    FarmMismatch {
        expected: Digest32,
        actual: Digest32,
    },
    AlreadyInState {
        tank: TankId,
        availability: TankAvailability,
    },
    Tank(TankError),
}

impl TankAvailabilityTransitionError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Tank(error) => error.refusal_code(),
            Self::FarmMismatch { .. } | Self::AlreadyInState { .. } => None,
        }
    }
}

impl std::fmt::Display for TankAvailabilityTransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for TankAvailabilityTransitionError {}

/// Immutable development witness. Contents, origins, quality generation and
/// remaining release coverage survive both outage and recovery unchanged.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TankAvailabilityTransitionReceipt {
    tank: TankId,
    at: SimTimeNs,
    decision: Digest32,
    before: TankAvailability,
    after: TankAvailability,
    before_farm: Digest32,
    after_farm: Digest32,
    before_tank: Digest32,
    after_tank: Digest32,
    digest: Digest32,
}

impl TankAvailabilityTransitionReceipt {
    pub fn tank(&self) -> &TankId {
        &self.tank
    }
    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn decision(&self) -> Digest32 {
        self.decision
    }
    pub fn before(&self) -> TankAvailability {
        self.before
    }
    pub fn after(&self) -> TankAvailability {
        self.after
    }
    pub fn before_farm_digest(&self) -> Digest32 {
        self.before_farm
    }
    pub fn after_farm_digest(&self) -> Digest32 {
        self.after_farm
    }
    pub fn before_tank_digest(&self) -> Digest32 {
        self.before_tank
    }
    pub fn after_tank_digest(&self) -> Digest32 {
        self.after_tank
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

impl TankFarm<'_> {
    /// Apply one explicit physical availability decision. Positive material
    /// receives and draws then refuse until a later admitted recovery; merely
    /// advancing the caller's timestamp never restores service implicitly.
    pub fn transition_availability(
        &mut self,
        operation: TankAvailabilityTransition,
    ) -> Result<TankAvailabilityTransitionReceipt, TankAvailabilityTransitionError> {
        use TankAvailabilityTransitionError::{AlreadyInState, FarmMismatch, Tank};
        let before_farm = self.digest();
        if operation.expected_farm != before_farm {
            return Err(FarmMismatch {
                expected: before_farm,
                actual: operation.expected_farm,
            });
        }
        let stock = self
            .tank(&operation.tank)
            .ok_or_else(|| Tank(TankError::UnknownTank(operation.tank.clone())))?;
        Self::check_time(stock, operation.at).map_err(Tank)?;
        if stock.availability() == operation.availability {
            return Err(AlreadyInState {
                tank: operation.tank,
                availability: operation.availability,
            });
        }
        let before = stock.availability();
        let before_tank = stock.digest();
        let mut candidate = stock.parts().clone();
        candidate.availability = operation.availability;
        candidate.last_changed_at = Some(operation.at);
        let mut history = Encoder::new();
        history.field(before_farm.as_bytes());
        history.field(stock.availability_history_digest().as_bytes());
        history.field(operation.tank.as_str().as_bytes());
        history.field(&operation.at.0.to_le_bytes());
        history.field(&[before.tag(), operation.availability.tag()]);
        history.field(operation.decision.as_bytes());
        candidate.availability_history = Digest32::of(
            "forl.tankage.availability-history.provisional.v1",
            &history.into_bytes(),
        );
        let candidate = candidate.seal();
        let after_tank = candidate.digest();
        let mut staged = self.clone();
        staged.stock.put([candidate]);
        let after_farm = staged.digest();
        let mut bytes = Encoder::new();
        bytes.field(operation.tank.as_str().as_bytes());
        bytes.field(&operation.at.0.to_le_bytes());
        bytes.field(operation.decision.as_bytes());
        bytes.field(&[before.tag(), operation.availability.tag()]);
        for digest in [before_farm, after_farm, before_tank, after_tank] {
            bytes.field(digest.as_bytes());
        }
        let receipt = TankAvailabilityTransitionReceipt {
            tank: operation.tank,
            at: operation.at,
            decision: operation.decision,
            before,
            after: operation.availability,
            before_farm,
            after_farm,
            before_tank,
            after_tank,
            digest: Digest32::of(
                "forl.tankage.availability-transition.provisional.v1",
                &bytes.into_bytes(),
            ),
        };
        *self = staged;
        Ok(receipt)
    }
}
