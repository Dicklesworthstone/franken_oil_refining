//! Atomic physical operating intervals over tank stocks and an audited flowsheet.
//!
//! This is a provisional BD-149.2 integration slice. It does not implement the
//! sealed PlantWorld, actor views, custody ledger or durable log. A separate
//! scheduling module composes these transactions on an exact event clock.
//! Flow enthalpy and process internal energy remain audited by forl-flowsheet;
//! material-only tankage does not imply a combined storage first-law claim.
#![forbid(unsafe_code)]

pub mod scheduling;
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
