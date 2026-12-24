//! Atomic physical operating intervals over tank stocks and an audited flowsheet.
//!
//! This is a provisional BD-149.2 integration slice. It does not implement the
//! sealed PlantWorld, move-bearing ActorPort, custody ledger or durable log.
//! Scheduling composes these transactions on an exact event clock; observations
//! expose supplied readings through seat/time checks at accepted boundaries.
//! Flow enthalpy and process internal energy remain audited by forl-flowsheet;
//! material-only tankage does not imply a combined storage first-law claim.
#![forbid(unsafe_code)]

pub mod commands;
pub mod decisions;
pub mod linefill;
pub mod observations;
pub mod orders;
pub mod provisional;
pub mod scheduling;
pub mod wakes;
mod settlement;
pub mod blend_search;

pub use settlement::{
    BlendSettlementError, BlendSettlementReceipt, BlendSettlementResult,
    ChargeReceipt, IntervalOperation, OperatingTransition, OperatingTransitionError,
    ModeledReleaseError, ModeledReleaseOperation, ModeledReleaseReceipt,
    OperatingEnvelopeTransition, OperatingEnvelopeTransitionError,
    OperatingEnvelopeTransitionReceipt,
    OperatingTankAvailabilityError, OperatingTankAvailabilityReceipt,
    OperatingTankAvailabilityTransition,
    OperatingTransitionReceipt, OperationalState, ProductDestination, ProductRoute,
    RundownReceipt, SettlementContext, SettlementError, SettlementReceipt, SettlementResult,
    StateError, TankCharge,
    PeriodAccountingError, PeriodContext, PeriodEnergyScope, PhysicalAccountingStart,
    PhysicalCloseOperation, PhysicalPeriodMass, PhysicalPeriodMaterial, PhysicalPeriodReceipt,
};

/// Physical logistics at an already settled process boundary.
pub use settlement::boundary::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryDrawReceipt, BoundaryError,
    BoundaryFillReceipt, BoundaryOperation, BoundaryReceipt, BoundaryResult, ScreenedBoundaryError,
    ScreenedBoundaryResult, TankArrival,
};

#[cfg(test)]
mod past {
    use forl_gym_contract::observation_types::Digest32;
    use forl_gym_contract::{History, HistoryEntry};

    /// One history of `holder` gets two entries, and nothing else about the holder differs. Its digest must tell them from any other
    /// second entry, from the same two in the other order, and from the first alone. `entry(2)` to `entry(kinds - 1)` differ from
    /// `entry(1)` in one thing each.
    pub(crate) fn counts<H: Clone, K: Ord + HistoryEntry, V: HistoryEntry>(
        holder: &H, digest: impl Fn(&H) -> Digest32, history: impl Fn(&mut H) -> &mut History<K, V>,
        kinds: u8, entry: impl Fn(u8) -> (K, V),
    ) {
        let after = |entries: &[u8]| {
            let mut holder = holder.clone();
            for &which in entries {
                let (key, value) = entry(which);
                assert!(history(&mut holder).insert(key, value));
            }
            digest(&holder)
        };
        let whole = after(&[0, 1]);
        assert_eq!(after(&[0, 1]), whole);
        assert_ne!(after(&[1, 0]), whole, "the order counts");
        assert_ne!(after(&[0]), whole, "a missing entry counts");
        assert!(kinds > 2);
        for other in 2..kinds { assert_ne!(after(&[0, other]), whole, "entry {other} is not entry 1"); }
    }
}
