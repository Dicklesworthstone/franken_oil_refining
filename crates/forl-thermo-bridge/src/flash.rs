//! Subcritical ideal isothermal, isobaric flash (§16.5, ORC-16).
//! Amounts are molecular amounts. Pseudocomponent mass cannot be substituted
//! for moles without a separately characterized molar mass.
use crate::vapor_pressure::{LeeKeslerCard, VaporPressureError};
use forl_stream::ComponentIx;

#[derive(Debug, Clone, Copy)]
pub struct FlashBin {
    pub component: ComponentIx,
    pub amount_nmol: u64,
    /// Equilibrium ratio y_i / x_i on a molar basis.
    pub k: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct PropertyBin {
    pub component: ComponentIx,
    pub amount_nmol: u64,
    pub card: LeeKeslerCard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    NoFlow,
    Liquid,
    TwoPhase,
    Vapor,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FlashError {
    InvalidTolerance,
    InvalidTemperature,
    InvalidPressure,
    UnorderedComponents,
    InvalidRatio(ComponentIx),
    Property(ComponentIx, VaporPressureError),
    AmountOverflow,
    /// All occupied components have unit K. At saturation PT alone does
    /// not determine the phase amounts; an additional constraint is needed.
    IndeterminatePhase,
    InvalidBracket,
    IterationBudget,
    ResolutionLimit,
}

impl FlashError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidRatio(_) | Self::Property(_, _) => Some(106),
            Self::IterationBudget => Some(107),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VaporRecovery {
    pub component: ComponentIx,
    /// Portion of this component's feed going to vapor (not y_i).
    pub vapor_fraction: f64,
}

#[derive(Debug)]
pub struct FlashResult {
    pub phase: Phase,
    /// Molar fraction of the total feed vaporized, from the Rachford–Rice root.
    pub vapor_fraction: f64,
    /// Direct sum of component feed fractions times their vapor recoveries.
    pub recovered_vapor_fraction: f64,
    pub recoveries: Vec<VaporRecovery>,
    pub iterations: u8,
}

// Accumulate small residuals after unlike-signed contributions cancel, in
// canonical component order. At the dew endpoint a tiny positive K can give
// -infinity; its sign is conclusive since positive contributions there are <=1.
fn rr(feed: &[FlashBin], total: u64, beta: f64) -> f64 {
    let mut sum: f64 = 0.0;
    let mut correction = 0.0;
    for bin in feed.iter().filter(|b| b.amount_nmol > 0) {
        let z = bin.amount_nmol as f64 / total as f64;
        let denominator = (1.0 - beta) + beta * bin.k;
        let term = (z * (bin.k - 1.0)) / denominator;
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

fn result(feed: &[FlashBin], total: u64, phase: Phase, beta: f64, iterations: u8) -> FlashResult {
    let mut vapor_moles = 0.0;
    let mut rounding = 0.0;
    let recoveries = feed
        .iter()
        .map(|bin| {
            let vapor_fraction = match phase {
                Phase::NoFlow | Phase::Liquid => 0.0,
                Phase::Vapor => 1.0,
                Phase::TwoPhase => {
                    let vapor = beta * bin.k;
                    vapor / ((1.0 - beta) + vapor)
                }
            };
            let increment = bin.amount_nmol as f64 * vapor_fraction - rounding;
            let next = vapor_moles + increment;
            rounding = (next - vapor_moles) - increment;
            vapor_moles = next;
            VaporRecovery {
                component: bin.component,
                vapor_fraction,
            }
        })
        .collect();
    FlashResult {
        phase,
        vapor_fraction: beta,
        recovered_vapor_fraction: match phase {
            Phase::TwoPhase => vapor_moles / total as f64,
            _ => beta,
        },
        recoveries,
        iterations,
    }
}

/// Solve Σ z_i(K_i−1)/(1−β+βK_i) = 0 in the physical interval [0,1].
/// A same-sign pair of endpoints is a physical single phase. Tolerance
/// bounds the width of the remaining bracket in vapor mole fraction.
/// Exact endpoint classifications and zero flow consume no interior iterations.
pub fn flash_k(
    feed: &[FlashBin],
    beta_tolerance: f64,
    budget: u8,
) -> Result<FlashResult, FlashError> {
    if !(beta_tolerance > 0.0 && beta_tolerance < 1.0) {
        return Err(FlashError::InvalidTolerance);
    }
    if feed.windows(2).any(|p| p[0].component >= p[1].component) {
        return Err(FlashError::UnorderedComponents);
    }
    let mut total = 0u64;
    let mut distinct_phases = false;
    for bin in feed {
        if !(bin.k.is_finite() && bin.k > 0.0) {
            return Err(FlashError::InvalidRatio(bin.component));
        }
        total = total
            .checked_add(bin.amount_nmol)
            .ok_or(FlashError::AmountOverflow)?;
        distinct_phases |= bin.amount_nmol != 0 && bin.k != 1.0;
    }
    if total == 0 {
        return Ok(result(feed, total, Phase::NoFlow, 0.0, 0));
    }
    if !distinct_phases {
        return Err(FlashError::IndeterminatePhase);
    }
    let bubble = rr(feed, total, 0.0);
    let dew = rr(feed, total, 1.0);
    if bubble.is_nan() || dew.is_nan() || (bubble <= 0.0 && dew >= 0.0) {
        return Err(FlashError::InvalidBracket);
    }
    if bubble <= 0.0 {
        return Ok(result(feed, total, Phase::Liquid, 0.0, 0));
    }
    if dew >= 0.0 {
        return Ok(result(feed, total, Phase::Vapor, 1.0, 0));
    }
    let (mut low, mut high) = (0.0_f64, 1.0_f64);
    for iteration in 1..=budget {
        let beta = low.midpoint(high);
        if beta == low || beta == high {
            return Err(FlashError::ResolutionLimit);
        }
        let residual = rr(feed, total, beta);
        if !residual.is_finite() {
            return Err(FlashError::InvalidBracket);
        }
        if residual == 0.0 {
            return Ok(result(feed, total, Phase::TwoPhase, beta, iteration));
        }
        if residual > 0.0 {
            low = beta;
        } else {
            high = beta;
        }
        if high - low <= beta_tolerance {
            return Ok(result(
                feed,
                total,
                Phase::TwoPhase,
                low.midpoint(high),
                iteration,
            ));
        }
    }
    Err(FlashError::IterationBudget)
}

/// Evaluate ideal Raoult-law K_i = Psat_i(T)/P on each admitted subcritical
/// card. Temperature is absolute K and system pressure is absolute Pa.
pub fn flash_pt(
    feed: &[PropertyBin],
    temperature_k: f64,
    pressure_pa: f64,
    beta_tolerance: f64,
    budget: u8,
) -> Result<FlashResult, FlashError> {
    if !(temperature_k.is_finite() && temperature_k > 0.0) {
        return Err(FlashError::InvalidTemperature);
    }
    if !(pressure_pa.is_finite() && pressure_pa > 0.0) {
        return Err(FlashError::InvalidPressure);
    }
    let mut bins = Vec::with_capacity(feed.len());
    for bin in feed {
        let saturation_pa = bin
            .card
            .saturation_pressure_pa(temperature_k)
            .map_err(|e| FlashError::Property(bin.component, e))?;
        bins.push(FlashBin {
            component: bin.component,
            amount_nmol: bin.amount_nmol,
            k: saturation_pa / pressure_pa,
        });
    }
    flash_k(&bins, beta_tolerance, budget)
}
