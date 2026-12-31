//! The FrankenSim quantity types that `forl-thermo-bridge` hands to `fs-thermochem` (plan §55, §56.1; INV-FLG-01).
//!
//! `forl-qty` is the only crate that may name `fs-qty`. Each type wraps one `f64` in SI units: `new` in, `value` out. None
//! of them may enter a durable format (INV-FLG-02).
//!
//! [`to_fs`] and [`from_fs`] carry a [`Quantity`] across (BD-043.1). In the base unit of its dimension the number stays the
//! same bit for bit. FrankenSim's types know no basis, so a quantity that has one is refused and never stripped of it.

use crate::unit::{BasisTag, MeasureUnitId, NoBasis, QtyError, QtyLaw, Quantity, canonical_f64};
use crate::units::{DensityDim, Dim, MolarMassDim, PressureDim, TemperatureDim};

pub use fs_qty::{Amount, Density, Length, MolarMass, Pressure, Temperature};

/// FrankenSim's quantity under the name of plan §57.4: SI floats for engineering at this boundary, never money or
/// inventory.
pub type Si<const M: i8, const KG: i8, const S: i8, const K: i8, const A: i8, const MOL: i8> =
    fs_qty::Qty<M, KG, S, K, A, MOL>;

/// A dimension that FrankenSim has a type for.
pub trait Crosses: Dim {
    type Fs: Copy;
    /// FrankenSim's own powers of metre, kilogram, second, kelvin, ampere and mole.
    const EXPONENTS: [i8; 6];
    fn from_si(value: f64) -> Self::Fs;
    fn si(quantity: Self::Fs) -> f64;
}

macro_rules! crosses {
    ($($dim:ident => $fs:ident),* $(,)?) => {
        $(impl Crosses for $dim {
            type Fs = $fs;
            const EXPONENTS: [i8; 6] = $fs::DIMS.0;
            fn from_si(value: f64) -> $fs {
                $fs::new(value)
            }
            fn si(quantity: $fs) -> f64 {
                quantity.value()
            }
        })*
    };
}

crosses! {
    TemperatureDim => Temperature,
    PressureDim => Pressure,
    DensityDim => Density,
    MolarMassDim => MolarMass,
}

/// The quantity as FrankenSim takes it, in SI units.
pub fn to_fs<D: Crosses, B: BasisTag>(quantity: &Quantity<D, B>) -> Result<D::Fs, QtyError> {
    if !quantity.basis().encode_basis().is_empty() {
        return Err(QtyError::BasisMismatch {
            law: QtyLaw::InvQty01,
            detail: format!("FrankenSim's {} has no place for a basis", D::NAME),
        });
    }
    canonical_f64(quantity.unit().row().to_base(quantity.value()), D::NAME).map(D::from_si)
}

/// What FrankenSim gave back, in the unit that the caller names.
pub fn from_fs<D: Crosses>(
    quantity: D::Fs,
    unit: MeasureUnitId,
) -> Result<Quantity<D, NoBasis>, QtyError> {
    Quantity::new(unit.row().from_base(D::si(quantity)), unit, NoBasis)
}
