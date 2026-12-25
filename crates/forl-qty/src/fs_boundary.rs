//! The FrankenSim quantity types that `forl-thermo-bridge` hands to `fs-thermochem` (plan §55, §56.1; INV-FLG-01).
//!
//! `forl-qty` is the only crate that may name `fs-qty`. Each type wraps one `f64` in SI units: `new` in, `value` out. None
//! of them may enter a durable format (INV-FLG-02).

pub use fs_qty::{Amount, Density, Length, MolarMass, Pressure, Temperature};
