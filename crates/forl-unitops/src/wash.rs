//! Continuous VDU wash-zone entrainment on the qualified branch of §16.6.
use crate::{WashError, WashProducts, split_wash_liquid};
use forl_stream::{ComponentLayout, StreamInventory};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WashLawError {
    InvalidMinimumRate,
    InvalidBaseFraction,
    InvalidDecayCoefficient,
    ZeroDenominator,
}

/// e = e₀ exp(−κ (q − q_min)) for q ≥ q_min. Both rates use kg/h,
/// and κ is in h/kg. The card fixes the integer weight denominator.
#[derive(Clone, Copy, Debug)]
pub struct WashZoneLaw {
    minimum_kg_per_hour: f64,
    base_fraction: f64,
    decay_hour_per_kg: f64,
    denominator: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WashEvaluation {
    pub wash_kg_per_hour: f64,
    /// Before conversion to the card's integer weights.
    pub modeled_fraction: f64,
    /// Exact applied fraction is entrained_parts / total_parts.
    pub entrained_parts: u64,
    pub total_parts: u64,
}

impl WashZoneLaw {
    pub fn new(
        minimum_kg_per_hour: f64,
        base_fraction: f64,
        decay_hour_per_kg: f64,
        denominator: u64,
    ) -> Result<Self, WashLawError> {
        if !minimum_kg_per_hour.is_finite() || minimum_kg_per_hour < 0.0 {
            return Err(WashLawError::InvalidMinimumRate);
        }
        if !(0.0..=1.0).contains(&base_fraction) {
            return Err(WashLawError::InvalidBaseFraction);
        }
        if !decay_hour_per_kg.is_finite() || decay_hour_per_kg < 0.0 {
            return Err(WashLawError::InvalidDecayCoefficient);
        }
        if denominator == 0 {
            return Err(WashLawError::ZeroDenominator);
        }
        Ok(Self {
            minimum_kg_per_hour,
            base_fraction,
            decay_hour_per_kg,
            denominator,
        })
    }

    pub fn evaluate(&self, wash_kg_per_hour: f64) -> Result<WashEvaluation, WashError> {
        if !wash_kg_per_hour.is_finite() {
            return Err(WashError::InvalidWashRate);
        }
        if wash_kg_per_hour < self.minimum_kg_per_hour {
            return Err(WashError::BelowMinimum);
        }
        let excess = wash_kg_per_hour - self.minimum_kg_per_hour;
        let attenuation = self.decay_hour_per_kg * excess;
        let modeled_fraction = if self.base_fraction == 0.0 || !attenuation.is_finite() {
            // The exponential of a negative overflowing product is below
            // the least binary64 subnormal. Its correctly rounded value is 0.
            0.0
        } else if attenuation == 0.0 {
            self.base_fraction
        } else {
            self.base_fraction * forl_qty::det::exp(-attenuation)
        };
        Ok(WashEvaluation {
            wash_kg_per_hour,
            modeled_fraction,
            entrained_parts: quantize_fraction(modeled_fraction, self.denominator),
            total_parts: self.denominator,
        })
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        wash_kg_per_hour: f64,
        clean_hvgo: StreamInventory,
        flash_zone_liquid: &StreamInventory,
    ) -> Result<WashProducts<WashEvaluation>, WashError> {
        let point = self.evaluate(wash_kg_per_hour)?;
        split_wash_liquid(
            layout,
            clean_hvgo,
            flash_zone_liquid,
            point.entrained_parts,
            point.total_parts,
            point,
        )
    }
}

// Round the exact binary64 fraction times the card denominator to nearest,
// ties to even. A floating multiply would round before the integer tie test
// and cannot represent every u64 denominator. The product uses at most 117 bits.
fn quantize_fraction(fraction: f64, denominator: u64) -> u64 {
    debug_assert!((0.0..=1.0).contains(&fraction));
    let bits = fraction.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as u32;
    if exponent == 0 {
        // Every subnormal times u64::MAX is less than half a quantum.
        return 0;
    }
    let shift = 1075 - exponent;
    if shift >= 128 {
        return 0;
    }
    let significand = (bits & ((1u64 << 52) - 1)) | (1u64 << 52);
    let product = u128::from(significand) * u128::from(denominator);
    let whole = product >> shift;
    let remainder = product & ((1u128 << shift) - 1);
    let half = 1u128 << (shift - 1);
    (whole + u128::from(remainder > half || (remainder == half && whole & 1 != 0))) as u64
}
