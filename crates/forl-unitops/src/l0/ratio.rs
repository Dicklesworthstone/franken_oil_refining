//! Compare an exact nonnegative integer ratio with a finite binary64 bound.
//! The mantissa products fit u128. A shift that would overflow has a known
//! comparison direction, so no integer inventory is rounded to floating point.

use std::cmp::Ordering;

pub(super) fn compare(numerator: u64, denominator: u64, bound: f64) -> Ordering {
    debug_assert!(denominator != 0 && bound.is_finite() && bound >= 0.0);
    if bound == 0.0 {
        return numerator.cmp(&0);
    }
    let bits = bound.to_bits();
    let stored_exponent = ((bits >> 52) & 0x7ff) as i32;
    let (mantissa, exponent) = if stored_exponent == 0 {
        (bits & ((1u64 << 52) - 1), -1074)
    } else {
        (
            (bits & ((1u64 << 52) - 1)) | (1u64 << 52),
            stored_exponent - 1075,
        )
    };
    let right = u128::from(denominator) * u128::from(mantissa);
    if exponent >= 0 {
        match 1u128
            .checked_shl(exponent as u32)
            .and_then(|scale| right.checked_mul(scale))
        {
            Some(right) => u128::from(numerator).cmp(&right),
            None => Ordering::Less,
        }
    } else if numerator == 0 {
        Ordering::Less
    } else {
        match 1u128
            .checked_shl((-exponent) as u32)
            .and_then(|scale| u128::from(numerator).checked_mul(scale))
        {
            Some(left) => left.cmp(&right),
            None => Ordering::Greater,
        }
    }
}
