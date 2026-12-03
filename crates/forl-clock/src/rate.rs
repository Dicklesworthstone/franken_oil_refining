use forl_types::{Digest32, Encoder, SimDurationNs, SimTimeNs, TimeRefusal};

/// Invalid interval declarations or an integrated count that cannot fit u64.
/// Count overflow is not a simulation-time overflow or a material-balance code;
/// the consuming domain owns the units and any physical refusal mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateError {
    Time(TimeRefusal),
    ReversedInterval { start: SimTimeNs, end: SimTimeNs },
    CountOverflow,
}

impl RateError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Time(_) => Some(TimeRefusal::CODE),
            Self::ReversedInterval { .. } | Self::CountOverflow => None,
        }
    }
}

impl std::fmt::Display for RateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Time(error) => std::fmt::Display::fmt(error, f),
            Self::ReversedInterval { start, end } => {
                write!(
                    f,
                    "integer-rate interval ends at {} before start {}",
                    end.0, start.0
                )
            }
            Self::CountOverflow => f.write_str("integrated integer-rate count exceeds u64"),
        }
    }
}

impl std::error::Error for RateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Time(error) => Some(error),
            Self::ReversedInterval { .. } | Self::CountOverflow => None,
        }
    }
}

/// A nonnegative dimensionless count per integral simulation-time period.
///
/// The domain owner determines the count's meaning and performs any quantity,
/// inventory or capacity conversion. This helper does not create material,
/// choose physical units, authorize a draw or round material accounts.
///
/// For a declaration with amount A, period P and anchor T, the integrated count
/// over [start, end) is floor(A * (end - T) / P) - floor(A * (start - T) / P).
/// Quantization therefore telescopes over arbitrary interval splits, including
/// negative times. Keep the same anchor across retries and subdivisions; using
/// each interval's start as a new anchor would discard fractional counts.
///
/// No mutable remainder is stored. The phase is derived from the declared
/// anchor, so querying intervals in another order cannot alter their counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntegralRate {
    amount_per_period: u64,
    period: SimDurationNs,
    anchor: SimTimeNs,
}

impl IntegralRate {
    pub fn new(
        amount_per_period: u64,
        period: SimDurationNs,
        anchor: SimTimeNs,
    ) -> Result<Self, RateError> {
        if period.0 <= 0 {
            return Err(RateError::Time(TimeRefusal::NonPositivePeriod));
        }
        Ok(Self {
            amount_per_period,
            period,
            anchor,
        })
    }

    pub fn amount_per_period(&self) -> u64 {
        self.amount_per_period
    }
    pub fn period(&self) -> SimDurationNs {
        self.period
    }
    pub fn anchor(&self) -> SimTimeNs {
        self.anchor
    }

    /// Integrate using exact integer arithmetic over the complete i64 time
    /// axis. Equal endpoints yield zero; reversed endpoints refuse. Neither
    /// absolute cumulative count has to fit i128, and a span may exceed i64.
    pub fn integrate(&self, start: SimTimeNs, end: SimTimeNs) -> Result<u64, RateError> {
        if end < start {
            return Err(RateError::ReversedInterval { start, end });
        }
        let span = (i128::from(end.0) - i128::from(start.0)) as u128;
        let period = self.period.0 as u128;
        let amount = u128::from(self.amount_per_period);
        let phase = (i128::from(start.0) - i128::from(self.anchor.0))
            .rem_euclid(i128::from(self.period.0)) as u128;

        // span <= u64::MAX and amount <= u64::MAX: this product fits u128.
        // phase < period <= i64::MAX, so amount * phase also fits u128.
        // Reducing the starting phase avoids overflowing signed absolute
        // cumulatives when the anchor is near the other end of the time axis.
        let scaled_span = amount * span;
        let starting_remainder = (amount * phase) % period;
        let complete = scaled_span / period;
        let carry = (scaled_span % period + starting_remainder) / period;
        // carry is at most one. For period == 1 it is zero; otherwise
        // complete <= scaled_span / 2, so this addition cannot overflow.
        u64::try_from(complete + carry).map_err(|_| RateError::CountOverflow)
    }

    /// Binds every declaration field, including an inert whole-period shift of
    /// the anchor. Equal output counts do not erase changed input provenance.
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(&self.amount_per_period.to_le_bytes());
        out.field(&self.period.0.to_le_bytes());
        out.field(&self.anchor.0.to_le_bytes());
        Digest32::of("forl.integral_rate.v1", &out.into_bytes())
    }
}
