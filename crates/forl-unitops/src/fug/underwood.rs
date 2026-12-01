use super::{
    ComponentIx, ComponentRecovery, FugError, FugFeed, UnderwoodOptions, UnderwoodResult, key,
    validate_feed,
};

// Neumaier summation retains small unlike-signed terms in canonical order.
fn compensated_sum(terms: impl Iterator<Item = f64>) -> f64 {
    let mut sum = 0.0_f64;
    let mut correction = 0.0;
    for term in terms {
        let next = sum + term;
        if !next.is_finite() {
            return next;
        }
        correction += if sum.abs() >= term.abs() {
            (sum - next) + term
        } else {
            (term - next) + sum
        };
        sum = next;
    }
    sum + correction
}

// Retain endpoint distances even if the rounded theta would touch a key.
fn denominator(alpha: f64, heavy_alpha: f64, light_alpha: f64, t: f64) -> f64 {
    let gap = light_alpha - heavy_alpha;
    if alpha == heavy_alpha {
        -t * gap
    } else if alpha == light_alpha {
        (1.0 - t) * gap
    } else {
        (alpha - heavy_alpha) - t * gap
    }
}

/// Solve sum(alpha_i*z_i/(alpha_i-theta)) = 1-q strictly between the keys.
/// Occupied intermediate volatilities are refused: they add poles and need a
/// multi-root distributing-key treatment beyond this L1 kernel.
pub fn underwood_minimum_reflux(
    feed: &[FugFeed],
    recoveries: &[ComponentRecovery],
    light_key: ComponentIx,
    heavy_key: ComponentIx,
    options: UnderwoodOptions,
) -> Result<UnderwoodResult, FugError> {
    let total = validate_feed(feed)?;
    if !options.feed_liquid_fraction.is_finite()
        || !(0.0..=1.0).contains(&options.feed_liquid_fraction)
    {
        return Err(FugError::InvalidFeedQuality);
    }
    if !options.root_tolerance.is_finite()
        || options.root_tolerance <= 0.0
        || options.root_tolerance >= 1.0
    {
        return Err(FugError::InvalidTolerance);
    }
    let light = key(feed, light_key)?;
    let heavy = key(feed, heavy_key)?;
    let (light_alpha, heavy_alpha) = (light.relative_volatility, heavy.relative_volatility);
    if light_alpha <= heavy_alpha {
        return Err(FugError::InvalidKeyOrder);
    }
    for bin in feed {
        if bin.amount_nmol > 0
            && bin.relative_volatility > heavy_alpha
            && bin.relative_volatility < light_alpha
        {
            return Err(FugError::NonAdjacentKeys(bin.component));
        }
    }
    if feed.len() != recoveries.len() {
        return Err(FugError::RecoveryLayoutMismatch);
    }
    for (bin, recovery) in feed.iter().zip(recoveries) {
        if bin.component != recovery.component {
            return Err(FugError::RecoveryLayoutMismatch);
        }
        if !recovery.distillate_fraction.is_finite()
            || !(0.0..=1.0).contains(&recovery.distillate_fraction)
        {
            return Err(FugError::InvalidRecovery(bin.component));
        }
    }
    let distillate = compensated_sum(feed.iter().zip(recoveries).map(|(bin, recovery)| {
        (bin.amount_nmol as f64 / total as f64) * recovery.distillate_fraction
    }));
    if distillate == 0.0 {
        return Err(FugError::NoDistillate);
    }
    let mut low = 0.0_f64;
    let mut high = 1.0_f64;
    for iteration in 1..=options.iteration_budget {
        let t = low + (high - low) * 0.5;
        if t == low || t == high {
            return Err(FugError::ResolutionLimit);
        }
        let residual = compensated_sum(feed.iter().filter(|bin| bin.amount_nmol > 0).map(|bin| {
            (bin.amount_nmol as f64 / total as f64)
                * (bin.relative_volatility
                    / denominator(bin.relative_volatility, heavy_alpha, light_alpha, t))
        })) - (1.0 - options.feed_liquid_fraction);
        if residual.is_nan() {
            return Err(FugError::NonFiniteCalculation);
        }
        let width = high - low;
        if residual == 0.0 || width <= options.root_tolerance {
            let theta = heavy_alpha + t * (light_alpha - heavy_alpha);
            if theta <= heavy_alpha || theta >= light_alpha {
                return Err(FugError::ResolutionLimit);
            }
            let reflux_plus_one = compensated_sum(
                feed.iter()
                    .zip(recoveries)
                    .filter(|(bin, recovery)| {
                        bin.amount_nmol > 0 && recovery.distillate_fraction > 0.0
                    })
                    .map(|(bin, recovery)| {
                        (bin.amount_nmol as f64 / total as f64)
                            * recovery.distillate_fraction
                            * (bin.relative_volatility
                                / denominator(bin.relative_volatility, heavy_alpha, light_alpha, t))
                    }),
            ) / distillate;
            let raw_reflux = reflux_plus_one - 1.0;
            if !raw_reflux.is_finite() {
                return Err(FugError::NonFiniteCalculation);
            }
            return Ok(UnderwoodResult {
                theta,
                minimum_reflux: raw_reflux.max(0.0),
                unconstrained_minimum_reflux: raw_reflux,
                distillate_mole_fraction: distillate,
                iterations: iteration,
                relative_bracket_width: if residual == 0.0 { 0.0 } else { width },
            });
        }
        if residual > 0.0 {
            high = t;
        } else {
            low = t;
        }
    }
    Err(FugError::IterationBudget)
}
