//! FORL quantities, volume/capacity bases, exact amounts, money, rounding, VCF/shrinkage cards,
//! and deterministic elementary math (§57, §61.5; BD-043.1..3, BD-044).
#![forbid(unsafe_code)]

pub use fs_math::det;

mod capacity;
mod cards;
mod exact;
pub mod fs_boundary;
mod hazard;
mod money;
mod reading;
mod unit;
mod units;
mod volume;

pub use capacity::*;
pub use cards::*;
pub use exact::*;
pub use hazard::*;
pub use money::*;
pub use reading::*;
pub use unit::*;
pub use units::*;
pub use volume::*;
