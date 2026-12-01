//! Convert an integer cumulative TBP assay into relative fine-bin weights.
//! Interpolation is linear between measured integer-temperature knots. No
//! extrapolation or floating-point rounding enters the material ledger.

/// A cumulative yield reading in the assay's declared integer unit. Every
/// reading of one curve must use the same yield basis and scale.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TbpKnot {
    pub temperature_c: i16,
    pub cumulative_yield: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TbpCurveError {
    IncompleteCoverage,
    NonzeroStart,
    EmptyAssay,
    UnorderedTemperature(usize),
    DecreasingYield(usize),
    WeightDomain { coarse_bin: usize },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TbpShape {
    weights: Box<[[u64; 5]; 180]>,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl TbpShape {
    /// Construct the §14.11 shape for each 5 °C parent. A plateau has five
    /// zero weights; a caller projecting nonzero material there gets a refusal.
    /// The endpoints must cover exactly the represented range [-50, 850] °C.
    pub fn from_cumulative(knots: &[TbpKnot]) -> Result<Self, TbpCurveError> {
        use TbpCurveError::*;
        let (Some(first), Some(last)) = (knots.first(), knots.last()) else {
            return Err(IncompleteCoverage);
        };
        if first.temperature_c != -50 || last.temperature_c != 850 {
            return Err(IncompleteCoverage);
        }
        if first.cumulative_yield != 0 {
            return Err(NonzeroStart);
        }
        for (i, edge) in knots.windows(2).enumerate() {
            if edge[0].temperature_c >= edge[1].temperature_c {
                return Err(UnorderedTemperature(i + 1));
            }
            if edge[0].cumulative_yield > edge[1].cumulative_yield {
                return Err(DecreasingYield(i + 1));
            }
        }
        if last.cumulative_yield == 0 {
            return Err(EmptyAssay);
        }
        let mut weights = Box::new([[0; 5]; 180]);
        let mut segment = 0;
        for (parent, row) in weights.iter_mut().enumerate() {
            let mut slopes = [(0u128, 1u128); 5];
            let mut common = 1;
            for (child, slope) in slopes.iter_mut().enumerate() {
                let lower = -50 + (5 * parent + child) as i16;
                if lower == knots[segment + 1].temperature_c {
                    segment += 1;
                }
                let a = knots[segment];
                let b = knots[segment + 1];
                let rise = u128::from(b.cumulative_yield - a.cumulative_yield);
                let width = (b.temperature_c - a.temperature_c) as u128;
                let divisor = gcd(rise, width);
                *slope = (rise / divisor, width / divisor);
                // Five denominators <= 900: their product fits u64.
                common = common / gcd(common, slope.1) * slope.1;
            }
            // (2^64 - 1) * 900^5 fits u128. Reduce BEFORE narrowing, so a
            // common change of measurement scale does not change the shape.
            let shares = slopes.map(|(rise, width)| rise * (common / width));
            let unit = shares.iter().copied().fold(0, gcd);
            if unit == 0 {
                continue;
            }
            let mut sum = 0u64;
            for (weight, share) in row.iter_mut().zip(shares) {
                *weight =
                    u64::try_from(share / unit).map_err(|_| WeightDomain { coarse_bin: parent })?;
                sum = sum
                    .checked_add(*weight)
                    .ok_or(WeightDomain { coarse_bin: parent })?;
            }
        }
        Ok(Self { weights })
    }

    pub fn weights(&self) -> &[[u64; 5]; 180] {
        &self.weights
    }
}
