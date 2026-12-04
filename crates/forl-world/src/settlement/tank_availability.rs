//! Atomic tank outage and recovery at the accepted physical boundary.

use super::{OperationalState, identity};
use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs};
use forl_tankage::{
    TankAvailability, TankAvailabilityTransition, TankAvailabilityTransitionError,
    TankAvailabilityTransitionReceipt, TankId,
};

/// Caller-admitted availability evidence. No maintenance permission, outage
/// calendar, thermal consequence or authority is inferred by this primitive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatingTankAvailabilityTransition {
    pub tank: TankId,
    pub at: SimTimeNs,
    pub expected_head: Digest32,
    pub availability: TankAvailability,
    pub decision: Digest32,
}

#[derive(Debug, Eq, PartialEq)]
pub enum OperatingTankAvailabilityError {
    TimeMismatch { expected: SimTimeNs, actual: SimTimeNs },
    HeadMismatch { expected: Digest32, actual: Digest32 },
    Tank(TankAvailabilityTransitionError),
}

impl OperatingTankAvailabilityError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Tank(error) => error.refusal_code(),
            Self::TimeMismatch { .. } | Self::HeadMismatch { .. } => None,
        }
    }
}

impl std::fmt::Display for OperatingTankAvailabilityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for OperatingTankAvailabilityError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatingTankAvailabilityReceipt {
    at: SimTimeNs,
    previous: Digest32,
    before_state: Digest32,
    after_state: Digest32,
    tank: TankAvailabilityTransitionReceipt,
    digest: Digest32,
}

impl OperatingTankAvailabilityReceipt {
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn previous(&self) -> Digest32 { self.previous }
    pub fn before_state(&self) -> Digest32 { self.before_state }
    pub fn after_state(&self) -> Digest32 { self.after_state }
    pub fn tank(&self) -> &TankAvailabilityTransitionReceipt { &self.tank }
    pub fn digest(&self) -> Digest32 { self.digest }
}

impl OperationalState<'_> {
    /// Change a tank's availability without consuming material, altering its
    /// quality generation, advancing process time or resetting cumulative totals.
    /// A failed later movement leaves an accepted outage in force.
    pub fn transition_tank_availability(
        &mut self,
        operation: OperatingTankAvailabilityTransition,
    ) -> Result<OperatingTankAvailabilityReceipt, OperatingTankAvailabilityError> {
        if operation.at != self.now() {
            return Err(OperatingTankAvailabilityError::TimeMismatch {
                expected: self.now(), actual: operation.at,
            });
        }
        if operation.expected_head != self.head {
            return Err(OperatingTankAvailabilityError::HeadMismatch {
                expected: self.head, actual: operation.expected_head,
            });
        }
        let mut farm = self.farm.clone();
        let transition = farm.transition_availability(TankAvailabilityTransition {
            tank: operation.tank, at: operation.at, expected_farm: self.farm.digest(),
            availability: operation.availability, decision: operation.decision,
        }).map_err(OperatingTankAvailabilityError::Tank)?;
        let after_state = identity::state(&farm, &self.process);
        let mut bytes = Encoder::new();
        bytes.field(&operation.at.0.to_le_bytes());
        for digest in [self.head, self.digest, after_state, transition.digest()] {
            bytes.field(digest.as_bytes());
        }
        let receipt = OperatingTankAvailabilityReceipt {
            at: operation.at, previous: self.head, before_state: self.digest, after_state,
            tank: transition,
            digest: Digest32::of("forl.world.tank-availability.provisional.v1", &bytes.into_bytes()),
        };
        // Class-0 closes must precede this same-instant discrete effect. All
        // fallible checks above use staged state; a refusal changes nothing.
        self.note_boundary_effect();
        self.farm = farm;
        self.digest = after_state;
        self.head = receipt.digest();
        Ok(receipt)
    }
}
