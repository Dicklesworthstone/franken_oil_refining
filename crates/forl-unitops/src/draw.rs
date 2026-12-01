//! Fit one atmospheric-column draw on the card's declared integer rate basis (§16.5).
//! The property model supplies positive odds proportional to α_i^FI. Changing
//! the common odds multiplier shifts the draw without changing relative volatility.
use crate::cdu::{Draw, FeedAccount, Recoveries};
use forl_stream::ComponentIx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawFeed {
    pub component: ComponentIx,
    /// All feed rates, the requested draw and its tolerance use the same unit.
    pub rate: u64,
    pub odds_numerator: u32,
    pub odds_denominator: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawRecovery {
    pub component: ComponentIx,
    pub draw_weight: u64,
    pub bottoms_weight: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FittedDraw {
    pub outlet: Draw,
    pub recoveries: Vec<DrawRecovery>,
    /// Sum of allocated rates on the input model's integer rate basis.
    /// Column runs also report the physical interval mass in `BoundaryRun::mass_fg`.
    pub achieved_rate: u64,
    pub iterations: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DrawError {
    InvalidDrawPort,
    UnorderedComponents,
    InvalidOdds(ComponentIx),
    FeedRateOverflow,
    InfeasibleRate {
        requested: u64,
        available: u64,
    },
    IterationBudget,
    /// The adjacent representable settings bracket the target; neither is
    /// within tolerance at this rate grain and multiplier resolution.
    ResolutionLimit {
        lower_rate: u64,
        upper_rate: u64,
    },
}

impl DrawError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InfeasibleRate { .. } => Some(110),
            Self::IterationBudget => Some(107),
            _ => None,
        }
    }
}

// Search on p in [0, 1], where exp(c) = p/(1-p). The endpoints are
// exact routing decisions. Q32 and positive u32 odds keep the *sum*
// of both weights below u64::MAX, including at the two endpoints.
pub(crate) const SCALE: u64 = 1 << 32;

fn weights(feed: DrawFeed, p: u64) -> (u64, u64) {
    (
        p * u64::from(feed.odds_numerator),
        (SCALE - p) * u64::from(feed.odds_denominator),
    )
}

fn total_draw(feed: &[DrawFeed], p: u64) -> u64 {
    feed.iter()
        .map(|&bin| {
            let (draw, bottoms) = weights(bin, p);
            let denominator = u128::from(draw + bottoms);
            let product = u128::from(bin.rate) * u128::from(draw);
            let floor = product / denominator;
            let remainder = product % denominator;
            // Binary largest remainder. Hydrocarbon draw ports precede atmospheric residue in Draw::ALL.
            (floor + u128::from(remainder >= denominator - remainder)) as u64
        })
        .sum()
}

fn result(
    outlet: Draw,
    feed: &[DrawFeed],
    p: u64,
    achieved_rate: u64,
    iterations: u8,
) -> FittedDraw {
    let recoveries = feed
        .iter()
        .map(|&bin| {
            let (draw_weight, bottoms_weight) = weights(bin, p);
            let (mut a, mut b) = (draw_weight, bottoms_weight);
            while b != 0 {
                (a, b) = (b, a % b);
            }
            DrawRecovery {
                component: bin.component,
                draw_weight: draw_weight / a,
                bottoms_weight: bottoms_weight / a,
            }
        })
        .collect();
    FittedDraw {
        outlet,
        recoveries,
        achieved_rate,
        iterations,
    }
}

/// Evaluate an already admitted odds table at one grid setting. The column
/// uses the same weights and model-rate accounting while searching on material.
pub(crate) fn at_setting(outlet: Draw, feed: &[DrawFeed], p: u64, iterations: u8) -> FittedDraw {
    result(outlet, feed, p, total_draw(feed, p), iterations)
}

/// Fit a common multiplier by monotone bisection. Every evaluated rate
/// uses the integer recoveries and the binary split's tie convention.
/// No exponential, logarithm or floating-point quota is needed. Endpoints
/// consume zero iterations. An interior request uses at most 32 evaluations.
pub fn fit_draw(
    outlet: Draw,
    feed: &[DrawFeed],
    requested: u64,
    tolerance: u64,
    iteration_budget: u8,
) -> Result<FittedDraw, DrawError> {
    if matches!(outlet, Draw::AtmosphericResidue | Draw::SourWater) {
        return Err(DrawError::InvalidDrawPort);
    }
    if feed
        .windows(2)
        .any(|pair| pair[0].component >= pair[1].component)
    {
        return Err(DrawError::UnorderedComponents);
    }
    let mut available = 0u64;
    for bin in feed {
        if bin.odds_numerator == 0 || bin.odds_denominator == 0 {
            return Err(DrawError::InvalidOdds(bin.component));
        }
        available = available
            .checked_add(bin.rate)
            .ok_or(DrawError::FeedRateOverflow)?;
    }
    if requested > available {
        return Err(DrawError::InfeasibleRate {
            requested,
            available,
        });
    }
    if requested == 0 || requested == available {
        let p = if requested == 0 { 0 } else { SCALE };
        return Ok(result(outlet, feed, p, requested, 0));
    }
    let (mut low, mut high) = (0, SCALE);
    let (mut lower_rate, mut upper_rate) = (0, available);
    let mut iterations = 0;
    while high - low > 1 {
        if iterations == iteration_budget {
            return Err(DrawError::IterationBudget);
        }
        let p = low + (high - low) / 2;
        let rate = total_draw(feed, p);
        iterations += 1;
        if rate.abs_diff(requested) <= tolerance {
            return Ok(result(outlet, feed, p, rate, iterations));
        }
        if rate < requested {
            low = p;
            lower_rate = rate;
        } else {
            high = p;
            upper_rate = rate;
        }
    }
    // Endpoints have been known since admission and may be the only
    // representable settings inside a nonzero card tolerance.
    if lower_rate.abs_diff(requested) <= tolerance {
        return Ok(result(outlet, feed, low, lower_rate, iterations));
    }
    if upper_rate.abs_diff(requested) <= tolerance {
        return Ok(result(outlet, feed, high, upper_rate, iterations));
    }
    Err(DrawError::ResolutionLimit {
        lower_rate,
        upper_rate,
    })
}

impl FittedDraw {
    /// Recovery rows for a single draw boundary and its bottoms. Free trace
    /// and water routing follows the caller's separately admitted recovery card.
    pub fn card_rows(&self) -> impl Iterator<Item = (FeedAccount, Recoveries)> + '_ {
        self.recoveries.iter().map(|row| {
            let mut weights = [0; 7];
            weights[self.outlet as usize] = row.draw_weight;
            weights[Draw::AtmosphericResidue as usize] = row.bottoms_weight;
            (FeedAccount::Component(row.component), weights)
        })
    }
}
