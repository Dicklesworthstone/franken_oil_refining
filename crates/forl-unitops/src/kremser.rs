//! Ideal dilute-solute absorber and stripper recoveries (§16.7, EDR PH-19).
//!
//! Phase flows share one molar basis, K is equilibrium y/x, and stages are
//! equilibrium stages. Entering solvent (absorber) or gas (stripper) is
//! solute-free. Apply these solute fractions with the exact apportioner; they
//! do not include the carrier-phase inventory.
use forl_qty::det::{exp, expm1, ln};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KremserError {
    InvalidFlow,
    InvalidEquilibriumRatio,
    InvalidFactor,
}

impl KremserError {
    pub fn refusal_code(&self) -> Option<u16> {
        Some(106)
    }
}

fn from_log_factor(stages: u16, log_factor: f64) -> f64 {
    if stages == 0 || log_factor == f64::NEG_INFINITY {
        return 0.0;
    }
    let n = f64::from(stages);
    if log_factor == 0.0 {
        return n / (n + 1.0);
    }
    if log_factor > 0.0 {
        expm1(-n * log_factor) / expm1(-(n + 1.0) * log_factor)
    } else {
        exp(log_factor) * expm1(n * log_factor) / expm1((n + 1.0) * log_factor)
    }
}

/// Transfer fraction for an absorption or stripping factor. Zero stages is a
/// bypass; positive infinity is complete transfer. Exactly one returns N/(N+1).
pub fn factor_fraction(stages: u16, factor: f64) -> Result<f64, KremserError> {
    if factor.is_nan() || factor < 0.0 {
        return Err(KremserError::InvalidFactor);
    }
    if factor == 0.0 || stages == 0 {
        return Ok(0.0);
    }
    Ok(from_log_factor(stages, ln(factor)))
}

fn validate(liquid_flow: f64, vapor_flow: f64, k: f64) -> Result<(), KremserError> {
    if !liquid_flow.is_finite() || liquid_flow < 0.0 || !vapor_flow.is_finite() || vapor_flow < 0.0
    {
        return Err(KremserError::InvalidFlow);
    }
    if !k.is_finite() || k < 0.0 {
        return Err(KremserError::InvalidEquilibriumRatio);
    }
    Ok(())
}

// Prefer direct division for the exact unity branch. Use logs when a product
// or quotient overflows, underflows, or loses precision in the subnormal range.
fn absorption_log_factor(liquid_flow: f64, vapor_flow: f64, k: f64) -> f64 {
    let denominator = k * vapor_flow;
    if denominator.is_normal() {
        let factor = liquid_flow / denominator;
        if factor.is_finite() && factor > 0.0 {
            return ln(factor);
        }
    }
    let flow_ratio = liquid_flow / vapor_flow;
    if flow_ratio.is_normal() {
        let factor = flow_ratio / k;
        if factor.is_finite() && factor > 0.0 {
            return ln(factor);
        }
    }
    let distribution_ratio = liquid_flow / k;
    if distribution_ratio.is_normal() {
        let factor = distribution_ratio / vapor_flow;
        if factor.is_finite() && factor > 0.0 {
            return ln(factor);
        }
    }
    ln(liquid_flow) - ln(k) - ln(vapor_flow)
}

/// Gas-feed solute fraction absorbed into initially solute-free liquid.
/// Branch order is zero gas, zero liquid, then the K=0 complete-uptake limit.
pub fn absorbed_fraction(
    stages: u16,
    liquid_flow: f64,
    vapor_flow: f64,
    k: f64,
) -> Result<f64, KremserError> {
    validate(liquid_flow, vapor_flow, k)?;
    if vapor_flow == 0.0 || liquid_flow == 0.0 || stages == 0 {
        return Ok(0.0);
    }
    if k == 0.0 {
        return Ok(1.0);
    }
    Ok(from_log_factor(
        stages,
        absorption_log_factor(liquid_flow, vapor_flow, k),
    ))
}

/// Liquid-feed solute fraction stripped into initially solute-free vapor.
/// The stripping factor is K V/L, reciprocal of the absorption factor.
pub fn stripped_fraction(
    stages: u16,
    liquid_flow: f64,
    vapor_flow: f64,
    k: f64,
) -> Result<f64, KremserError> {
    validate(liquid_flow, vapor_flow, k)?;
    if liquid_flow == 0.0 || vapor_flow == 0.0 || k == 0.0 || stages == 0 {
        return Ok(0.0);
    }
    Ok(from_log_factor(
        stages,
        -absorption_log_factor(liquid_flow, vapor_flow, k),
    ))
}
