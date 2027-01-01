//! A model's floating shares as integer weights (plan §14.13, rule 1).

use crate::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use ApportionmentError::{InvalidShares, ProductOutOfRange, ZeroDenominator};
use forl_basis::{ColumnSplit, ComponentIx, ExactApportioner, RecipientWeight};
use forl_types::Digest32;

/// Shares that a model computed, each rounded once to whole parts. This is the only floating step of a split. Its receipt says
/// how far the rounding moved a share, and needs no float to be checked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModelWeights {
    recipients: Box<[RecipientWeight]>,
    deviation: u64,
}

impl ModelWeights {
    /// A binary64 number has 53 significant bits, so finer parts than these say nothing.
    pub const MOST_PARTS: u64 = 1 << 53;

    /// Each share of the sum in `parts` parts, ties to even. The recipient of a share is its place in the list.
    ///
    /// # Errors
    ///
    /// 102 if a share is negative or no number, if there is nothing to share, or if every share rounds to nothing.
    pub fn new(shares: &[f64], parts: u64) -> Result<Self, ApportionmentError> {
        let sum: f64 = shares.iter().sum();
        let amount = |x: f64| x.is_finite() && x >= 0.0;
        if !(1..=Self::MOST_PARTS).contains(&parts)
            || !shares.iter().all(|&share| amount(share))
            || !(sum > 0.0 && amount(sum))
        {
            return Err(InvalidShares);
        }
        let weight = |share: &f64| (share / sum * parts as f64).round_ties_even() as u64;
        let weights: Vec<_> = shares.iter().map(weight).collect();
        if weights.iter().all(|&weight| weight == 0) {
            return Err(ZeroDenominator);
        }
        let deviation = deviation(shares, &weights).ok_or(ProductOutOfRange)?;
        let of = |(ix, weight)| RecipientWeight {
            component: ComponentIx(ix),
            weight,
        };
        Ok(Self {
            recipients: (0..).zip(weights).map(of).collect(),
            deviation,
        })
    }

    pub fn recipients(&self) -> &[RecipientWeight] {
        &self.recipients
    }

    /// Split a column by these weights.
    ///
    /// # Errors
    ///
    /// 102 as [`IntegerApportioner`] refuses.
    pub fn apportion(
        &self,
        column: Digest32,
        total: i128,
    ) -> Result<ColumnSplit<ApportionmentReceipt>, ApportionmentError> {
        let mut split = IntegerApportioner.apportion(column, total, &self.recipients)?;
        split.receipt.weight_deviation = self.deviation;
        Ok(split)
    }
}

/// The largest |w/Σw - f/Σf|, in parts of 2^64 and rounded up. `None` if so many shares do not fit into the integers used.
fn deviation(shares: &[f64], weights: &[u64]) -> Option<u64> {
    // A float is its mantissa times 2^(exponent - 1075).
    let read = |share: &f64| {
        let bits = share.to_bits();
        let (exponent, fraction) = ((bits >> 52) as u32 & 0x7ff, bits & ((1 << 52) - 1));
        match exponent {
            0 => (1, fraction),
            _ => (exponent, fraction | 1 << 52),
        }
    };
    let floats: Vec<_> = shares.iter().map(read).collect();
    let top = floats.iter().map(|float| float.0).max()?;
    // All in units of the largest one's last bit over 2^10. What a small share has below that is cut off, and allowed for.
    let units = |&(exponent, mantissa): &(u32, u64)| {
        u128::from(mantissa << 10)
            .checked_shr(top - exponent)
            .unwrap_or(0)
    };
    let cut = |&(exponent, mantissa): &(u32, u64)| {
        mantissa != 0 && mantissa.trailing_zeros() + 10 < top - exponent
    };
    let whole: u128 = floats.iter().map(units).sum();
    let parts: u128 = weights.iter().map(|&weight| u128::from(weight)).sum();
    let of = whole.checked_mul(parts).filter(|of| *of < 1 << 126)?;
    let slack = if floats.iter().any(cut) {
        shares.len() as u128 * parts
    } else {
        0
    };
    let apart =
        |(float, &weight): (_, &u64)| (u128::from(weight) * whole).abs_diff(units(float) * parts);
    let most = floats.iter().zip(weights).map(apart).max()? + slack;
    // Long division, a bit at a time.
    let (mut found, mut rest) = (most / of, most % of);
    for _ in 0..64 {
        rest *= 2;
        found = 2 * found + rest / of;
        rest %= of;
    }
    Some(u64::try_from(found + u128::from(rest > 0)).unwrap_or(u64::MAX))
}
