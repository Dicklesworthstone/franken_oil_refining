//! Atomic physical operating intervals over tank stocks and an audited flowsheet.
//!
//! This is a provisional BD-149.2 integration slice. It does not implement the
//! sealed PlantWorld, event scheduler, actor views, custody ledger or durable log.
//! Flow enthalpy and process internal energy remain audited by forl-flowsheet;
//! material-only tankage does not imply a combined storage first-law claim.
#![forbid(unsafe_code)]

mod settlement;

pub use settlement::{
    ChargeReceipt, IntervalOperation, OperationalState, ProductDestination, ProductRoute,
    RundownReceipt, SettlementContext, SettlementError, SettlementReceipt, SettlementResult,
    StateError, TankCharge,
};
