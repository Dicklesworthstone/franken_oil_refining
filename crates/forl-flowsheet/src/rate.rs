//! Exact integration of physical capacity declarations on simulation time.

use crate::network::{Digest32, Encoder, SimTimeNs};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapacityRateError {
    NegativeAmount,
    NonpositivePeriod,
    ReversedInterval { start: SimTimeNs, end: SimTimeNs },
    AmountOverflow,
}

impl std::fmt::Display for CapacityRateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CapacityRateError {}

/// A nonnegative integer physical amount per positive integral nanosecond period.
/// Its enclosing passport specifies femtograms for feed or joules for energy.
///
/// For amount A, period P and fixed anchor T, the allowance over [s,e) is
/// floor(A*(e-T)/P) - floor(A*(s-T)/P). This is an integrated allowance, not a
/// bank: unused capacity in one interval is not transferred to another. Splits
/// telescope exactly, including negative times and intervals shorter than P.
/// Never move the anchor to the start of each queried interval.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CapacityRate {
    amount_per_period: i128,
    period_ns: i64,
    anchor: SimTimeNs,
}

impl CapacityRate {
    pub fn new(
        amount_per_period: i128,
        period_ns: i64,
        anchor: SimTimeNs,
    ) -> Result<Self, CapacityRateError> {
        if amount_per_period < 0 {
            return Err(CapacityRateError::NegativeAmount);
        }
        if period_ns <= 0 {
            return Err(CapacityRateError::NonpositivePeriod);
        }
        Ok(Self {
            amount_per_period,
            period_ns,
            anchor,
        })
    }

    pub fn amount_per_period(&self) -> i128 {
        self.amount_per_period
    }
    pub fn period_ns(&self) -> i64 {
        self.period_ns
    }
    pub fn anchor(&self) -> SimTimeNs {
        self.anchor
    }

    /// Integrate across the complete i64 time axis without evaluating either
    /// absolute cumulative product. Only the final allowance must fit i128.
    pub fn integrate(&self, start: SimTimeNs, end: SimTimeNs) -> Result<i128, CapacityRateError> {
        if end < start {
            return Err(CapacityRateError::ReversedInterval { start, end });
        }
        let span = (i128::from(end.0) - i128::from(start.0)) as u128;
        let period = self.period_ns as u128;
        let amount = self.amount_per_period as u128;
        let phase = (i128::from(start.0) - i128::from(self.anchor.0))
            .rem_euclid(i128::from(self.period_ns)) as u128;
        let whole = (amount / period)
            .checked_mul(span)
            .ok_or(CapacityRateError::AmountOverflow)?;
        // remainder < period <= i64::MAX and span <= u64::MAX, so these
        // products fit u128 even when amount * span would not.
        let remainder = amount % period;
        let fractional_span = remainder * span;
        let starting_remainder = (remainder * phase) % period;
        let carry = (fractional_span % period + starting_remainder) / period;
        let total = whole
            .checked_add(fractional_span / period)
            .and_then(|value| value.checked_add(carry))
            .ok_or(CapacityRateError::AmountOverflow)?;
        i128::try_from(total).map_err(|_| CapacityRateError::AmountOverflow)
    }

    pub fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(&self.amount_per_period.to_le_bytes());
        bytes.field(&self.period_ns.to_le_bytes());
        bytes.field(&self.anchor.0.to_le_bytes());
        Digest32::of(
            "forl.flowsheet.capacity-rate.provisional.v1",
            &bytes.into_bytes(),
        )
    }
}
