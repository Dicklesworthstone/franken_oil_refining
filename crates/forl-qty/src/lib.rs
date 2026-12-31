//! FORL quantities, volume/capacity bases, exact amounts, money, rounding, VCF/shrinkage cards,
//! and deterministic elementary math (§57, §61.5; BD-043.1..3, BD-044).
#![forbid(unsafe_code)]

pub use fs_math::det;

mod exact;
pub mod fs_boundary;
mod unit;
mod units;
mod volume;

pub use exact::*;
pub use unit::*;
pub use units::*;
pub use volume::*;
