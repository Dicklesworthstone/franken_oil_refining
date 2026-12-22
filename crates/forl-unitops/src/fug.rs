//! Fenske–Underwood–Gilliland shortcut columns (§16.7, O-17).
//!
//! Volatilities are fixed positive correlation-card values. Feed amounts are
//! molar. Keys must be adjacent occupied volatility groups; a single Underwood
//! root does not represent distributing components between the keys. Stage
//! counts are equilibrium stages, including a reboiler when the card has one.
use forl_qty::det::{exp, expm1, ln, sqrt};
use forl_stream::ComponentIx;

mod underwood;
pub use underwood::underwood_minimum_reflux;

#[derive(Debug, Clone, Copy)]
pub struct FugFeed {
    pub component: ComponentIx,
    pub amount_nmol: u64,
    pub relative_volatility: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct KeyRecoverySpec {
    pub light_key: ComponentIx,
    pub heavy_key: ComponentIx,
    pub light_to_distillate: f64,
    pub heavy_to_distillate: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct UnderwoodOptions {
    /// q=1: saturated liquid; q=0: saturated vapor. This L1 card supports only
    /// those endpoints and the two-phase feeds between them.
    pub feed_liquid_fraction: f64,
    /// Maximum remaining root-bracket width divided by the LK/HK alpha gap.
    pub root_tolerance: f64,
    /// Interior residual evaluations. This budget is never enlarged.
    pub iteration_budget: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComponentRecovery {
    pub component: ComponentIx,
    /// Fraction of this component's feed going to distillate, not x_D.
    pub distillate_fraction: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct UnderwoodResult {
    pub theta: f64,
    /// Physical lower bound, max(0, unconstrained_minimum_reflux).
    pub minimum_reflux: f64,
    pub unconstrained_minimum_reflux: f64,
    pub distillate_mole_fraction: f64,
    pub iterations: u8,
    /// On the same scale as root_tolerance.
    pub relative_bracket_width: f64,
}

#[derive(Debug)]
pub struct FugDesign {
    pub minimum_stages: f64,
    pub minimum_reflux: f64,
    pub reflux_ratio: f64,
    pub required_stages: f64,
    pub recoveries: Vec<ComponentRecovery>,
    pub underwood: UnderwoodResult,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FugError {
    UnorderedComponents,
    InvalidVolatility(ComponentIx),
    AmountOverflow,
    NoFlow,
    MissingKey(ComponentIx),
    EmptyKey(ComponentIx),
    InvalidKeyOrder,
    NonAdjacentKeys(ComponentIx),
    InvalidRecoverySpecification,
    RecoveryLayoutMismatch,
    InvalidRecovery(ComponentIx),
    NoDistillate,
    InvalidFeedQuality,
    InvalidTolerance,
    InvalidStages,
    InvalidReflux,
    InfeasibleReflux,
    InsufficientStages,
    IterationBudget,
    ResolutionLimit,
    NonFiniteCalculation,
}

impl FugError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::IterationBudget => Some(107),
            Self::InfeasibleReflux | Self::InsufficientStages => Some(110),
            Self::InvalidVolatility(_)
            | Self::NonAdjacentKeys(_)
            | Self::InvalidFeedQuality
            | Self::ResolutionLimit
            | Self::NonFiniteCalculation => Some(106),
            _ => None,
        }
    }
}

fn validate_feed(feed: &[FugFeed]) -> Result<u64, FugError> {
    let mut total = 0_u64;
    let mut previous = None;
    for bin in feed {
        if previous.is_some_and(|component| component >= bin.component) {
            return Err(FugError::UnorderedComponents);
        }
        previous = Some(bin.component);
        if !bin.relative_volatility.is_finite() || bin.relative_volatility <= 0.0 {
            return Err(FugError::InvalidVolatility(bin.component));
        }
        total = total
            .checked_add(bin.amount_nmol)
            .ok_or(FugError::AmountOverflow)?;
    }
    if total == 0 {
        return Err(FugError::NoFlow);
    }
    Ok(total)
}

fn key(feed: &[FugFeed], component: ComponentIx) -> Result<&FugFeed, FugError> {
    let bin = feed
        .iter()
        .find(|bin| bin.component == component)
        .ok_or(FugError::MissingKey(component))?;
    if bin.amount_nmol == 0 {
        return Err(FugError::EmptyKey(component));
    }
    Ok(bin)
}

fn log_ratio(numerator: f64, denominator: f64) -> f64 {
    let ratio = numerator / denominator;
    if ratio.is_finite() && ratio.is_normal() {
        ln(ratio)
    } else {
        ln(numerator) - ln(denominator)
    }
}

fn log_odds(recovery: f64) -> f64 {
    ln(recovery) - ln(1.0 - recovery)
}

fn logistic(log_odds: f64) -> f64 {
    if log_odds >= 0.0 {
        1.0 / (1.0 + exp(-log_odds))
    } else {
        let odds = exp(log_odds);
        odds / (1.0 + odds)
    }
}

/// Total-reflux stages for two key feed-to-distillate recoveries. Perfect key
/// recoveries would require infinite stages and are refused.
pub fn fenske_minimum_stages(
    light_to_distillate: f64,
    heavy_to_distillate: f64,
    light_to_heavy_relative_volatility: f64,
) -> Result<f64, FugError> {
    if !light_to_distillate.is_finite()
        || !heavy_to_distillate.is_finite()
        || heavy_to_distillate <= 0.0
        || light_to_distillate >= 1.0
        || light_to_distillate <= heavy_to_distillate
    {
        return Err(FugError::InvalidRecoverySpecification);
    }
    if !light_to_heavy_relative_volatility.is_finite() || light_to_heavy_relative_volatility <= 1.0
    {
        return Err(FugError::InvalidKeyOrder);
    }
    let n = (log_odds(light_to_distillate) - log_odds(heavy_to_distillate))
        / ln(light_to_heavy_relative_volatility);
    if n.is_finite() {
        Ok(n)
    } else {
        Err(FugError::NonFiniteCalculation)
    }
}

/// Explicit Fenske distribution: d_i/b_i = (d_HK/b_HK) alpha_i,HK^N_min.
/// Log-odds prevent overflow for very light/heavy non-keys. No material moves
/// here; recoveries must be quantized and applied by the exact apportioner.
pub fn fenske_recoveries(
    feed: &[FugFeed],
    heavy_key: ComponentIx,
    heavy_to_distillate: f64,
    minimum_stages: f64,
) -> Result<Vec<ComponentRecovery>, FugError> {
    validate_feed(feed)?;
    let heavy = key(feed, heavy_key)?;
    if !heavy_to_distillate.is_finite() || heavy_to_distillate <= 0.0 || heavy_to_distillate >= 1.0
    {
        return Err(FugError::InvalidRecoverySpecification);
    }
    if !minimum_stages.is_finite() || minimum_stages < 0.0 {
        return Err(FugError::InvalidStages);
    }
    let anchor = log_odds(heavy_to_distillate);
    Ok(feed
        .iter()
        .map(|bin| ComponentRecovery {
            component: bin.component,
            distillate_fraction: if bin.relative_volatility == heavy.relative_volatility
                || minimum_stages == 0.0
            {
                heavy_to_distillate
            } else {
                logistic(
                    anchor
                        + minimum_stages
                            * log_ratio(bin.relative_volatility, heavy.relative_volatility),
                )
            },
        })
        .collect())
}

fn gilliland_fractions(minimum_reflux: f64, reflux_ratio: f64) -> Result<(f64, f64), FugError> {
    if !minimum_reflux.is_finite()
        || minimum_reflux < 0.0
        || !reflux_ratio.is_finite()
        || reflux_ratio < 0.0
    {
        return Err(FugError::InvalidReflux);
    }
    if reflux_ratio <= minimum_reflux {
        return Err(FugError::InfeasibleReflux);
    }
    let x = (reflux_ratio - minimum_reflux) / (reflux_ratio + 1.0);
    let exponent = ((1.0 + 54.4 * x) / (11.0 + 117.2 * x)) * (x - 1.0) / sqrt(x); // numbers: published (Molokanov, in NPTEL Mass Transfer Operation 1, module 5, lecture 8)
    // Keep 1-Y separately to retain precision near minimum reflux.
    let one_minus_y = exp(exponent);
    let y = -expm1(exponent);
    if one_minus_y == 0.0 {
        return Err(FugError::InfeasibleReflux);
    }
    Ok((y, one_minus_y))
}

/// Gilliland/Molokanov equilibrium stages at actual reflux L/D.
/// Exactly minimum reflux is an infinite-stage pinch and is refused.
pub fn gilliland_required_stages(
    minimum_stages: f64,
    minimum_reflux: f64,
    reflux_ratio: f64,
) -> Result<f64, FugError> {
    if !minimum_stages.is_finite() || minimum_stages < 0.0 {
        return Err(FugError::InvalidStages);
    }
    let (y, one_minus_y) = gilliland_fractions(minimum_reflux, reflux_ratio)?;
    let stages = (minimum_stages + y) / one_minus_y;
    if stages.is_finite() {
        Ok(stages)
    } else {
        Err(FugError::NonFiniteCalculation)
    }
}

/// Equivalent Fenske stages at a declared R_min. R_min must refer to the same
/// separation/reference condition; this function does not silently solve the
/// composition coupling if the resulting recoveries change product composition.
pub fn gilliland_effective_stages(
    actual_stages: f64,
    minimum_reflux: f64,
    reflux_ratio: f64,
) -> Result<f64, FugError> {
    if !actual_stages.is_finite() || actual_stages < 0.0 {
        return Err(FugError::InvalidStages);
    }
    let (y, one_minus_y) = gilliland_fractions(minimum_reflux, reflux_ratio)?;
    let minimum_stages = actual_stages * one_minus_y - y;
    if minimum_stages < 0.0 {
        Err(FugError::InsufficientStages)
    } else {
        Ok(minimum_stages)
    }
}

fn prepare_design(
    feed: &[FugFeed],
    specification: KeyRecoverySpec,
    options: UnderwoodOptions,
) -> Result<(f64, Vec<ComponentRecovery>, UnderwoodResult), FugError> {
    validate_feed(feed)?;
    let light = key(feed, specification.light_key)?;
    let heavy = key(feed, specification.heavy_key)?;
    let minimum_stages = fenske_minimum_stages(
        specification.light_to_distillate,
        specification.heavy_to_distillate,
        light.relative_volatility / heavy.relative_volatility,
    )?;
    let mut recoveries = fenske_recoveries(
        feed,
        specification.heavy_key,
        specification.heavy_to_distillate,
        minimum_stages,
    )?;
    for (bin, recovery) in feed.iter().zip(&mut recoveries) {
        if bin.relative_volatility == light.relative_volatility {
            recovery.distillate_fraction = specification.light_to_distillate;
        }
    }
    let underwood = underwood_minimum_reflux(
        feed,
        &recoveries,
        specification.light_key,
        specification.heavy_key,
        options,
    )?;
    Ok((minimum_stages, recoveries, underwood))
}

/// Coherent design at specified key recoveries and actual reflux. Non-key
/// distribution determines the same distillate composition used by Underwood.
/// Compare the returned required stages with the installed equilibrium stages.
pub fn design_column(
    feed: &[FugFeed],
    specification: KeyRecoverySpec,
    reflux_ratio: f64,
    options: UnderwoodOptions,
) -> Result<FugDesign, FugError> {
    let (minimum_stages, recoveries, underwood) = prepare_design(feed, specification, options)?;
    let required_stages =
        gilliland_required_stages(minimum_stages, underwood.minimum_reflux, reflux_ratio)?;
    Ok(FugDesign {
        minimum_stages,
        minimum_reflux: underwood.minimum_reflux,
        reflux_ratio,
        required_stages,
        recoveries,
        underwood,
    })
}

/// Coherent design with the card's R/R_min multiplier. Zero R_min requires
/// explicit positive reflux through design_column; multiplication cannot define
/// a finite-stage operation in that case.
pub fn design_column_at_reflux_multiple(
    feed: &[FugFeed],
    specification: KeyRecoverySpec,
    reflux_multiple: f64,
    options: UnderwoodOptions,
) -> Result<FugDesign, FugError> {
    if !reflux_multiple.is_finite() || reflux_multiple <= 1.0 {
        return Err(FugError::InvalidReflux);
    }
    let (minimum_stages, recoveries, underwood) = prepare_design(feed, specification, options)?;
    let reflux_ratio = reflux_multiple * underwood.minimum_reflux;
    let required_stages =
        gilliland_required_stages(minimum_stages, underwood.minimum_reflux, reflux_ratio)?;
    Ok(FugDesign {
        minimum_stages,
        minimum_reflux: underwood.minimum_reflux,
        reflux_ratio,
        required_stages,
        recoveries,
        underwood,
    })
}
