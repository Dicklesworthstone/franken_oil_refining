//! Hydrotreater catalyst cycles and kinetic sulfur targeting (§18.2, BD-114).
//!
//! The caller supplies the lot activity and both deactivation parameters.
//! Activity is a slow state, with no fictitious coke sink. Exposure is integrated
//! over on-stream time at piecewise constant weighted average bed temperature
//! (WABT). The Arrhenius temperature dependence of k_d is a characterization
//! assumption. No poisoning or deposition law is inferred from elapsed time.

use super::{HdsKineticError, HdsKinetics, HydrotreaterConditions};
use forl_qty::det;
use forl_types::{SimDurationNs, TimeRefusal};

const NS_PER_HOUR: f64 = 3_600_000_000_000.0; // numbers: exact

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedTemperature {
    pub inlet_k: f64,
    pub outlet_k: f64,
    /// Relative catalyst charge. The charges need not sum to unity.
    pub weight: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalystError {
    InvalidLaw,
    InvalidBeds,
    InvalidTarget,
    InvalidWabt,
    WabtLimit,
    ActivityLimit,
    NumericalRange,
    Kinetics(HdsKineticError),
    Time(TimeRefusal),
}

impl CatalystError {
    pub fn refusal_code(self) -> u16 {
        match self {
            Self::InvalidLaw | Self::Kinetics(HdsKineticError::InvalidCard) => 902,
            Self::WabtLimit | Self::ActivityLimit => 110,
            Self::Time(_) => TimeRefusal::CODE,
            _ => 106,
        }
    }

    pub fn subcase(self) -> Option<&'static str> {
        match self {
            Self::Time(error) => Some(error.subcase()),
            _ => None,
        }
    }

    /// `forl-types` detects a time refusal; this crate only relays it.
    pub fn raised_by(self) -> &'static str {
        match self {
            Self::Time(_) => TimeRefusal::RAISER,
            _ => "forl-unitops",
        }
    }
}

/// Sum w_b (T_in + 2 T_out) / (3 sum w_b), in bed order.
pub fn weighted_bed_temperature(beds: &[BedTemperature]) -> Result<f64, CatalystError> {
    let mut weight = 0_u64;
    let mut sum = 0.0;
    for bed in beds {
        if bed.weight == 0 || !positive(bed.inlet_k) || !positive(bed.outlet_k) {
            return Err(CatalystError::InvalidBeds);
        }
        weight = weight
            .checked_add(u64::from(bed.weight))
            .ok_or(CatalystError::NumericalRange)?;
        sum += f64::from(bed.weight) * (bed.inlet_k + 2.0 * bed.outlet_k);
    }
    if weight == 0 {
        return Err(CatalystError::InvalidBeds);
    }
    let wabt = sum / (3.0 * weight as f64); // numbers: exact
    positive(wabt)
        .then_some(wabt)
        .ok_or(CatalystError::NumericalRange)
}

fn positive(x: f64) -> bool {
    x.is_finite() && x > 0.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CatalystLaw {
    pub fresh_activity: f64,
    pub minimum_activity: f64,
    pub reference_wabt_k: f64,
    /// Fractional inverse-activity growth per on-stream hour at reference WABT.
    pub deactivation_per_hour: f64,
    /// E_d/R in kelvin. Zero gives the isothermal k_d law at all WABTs.
    pub deactivation_temperature_k: f64,
    pub maximum_wabt_k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CatalystCycle {
    law: CatalystLaw,
    elapsed: SimDurationNs,
    /// Accumulated exposure up to the most recent change in temperature.
    anchor_exposure: f64,
    held: SimDurationNs,
    last_wabt_k: Option<f64>,
    exposure: f64,
}

/// A continuous kinetic prediction on the **incoming** oil mass basis.
/// Actual inventory-limited extents and product ppmw require the material card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WabtTarget {
    Met {
        wabt_k: f64,
        sulfur_ppmw: f64,
    },
    Unattainable {
        maximum_wabt_k: f64,
        sulfur_ppmw: f64,
    },
}

impl CatalystLaw {
    /// Install a new lot. No elapsed exposure is silently reset by a setpoint change.
    pub fn start(self) -> Result<CatalystCycle, CatalystError> {
        if !positive(self.minimum_activity)
            || !(self.minimum_activity..=1.0).contains(&self.fresh_activity)
            || !positive(self.reference_wabt_k)
            || !positive(self.maximum_wabt_k)
            || self.reference_wabt_k > self.maximum_wabt_k
            || !self.deactivation_per_hour.is_finite()
            || self.deactivation_per_hour < 0.0
            || !self.deactivation_temperature_k.is_finite()
            || self.deactivation_temperature_k < 0.0
        {
            return Err(CatalystError::InvalidLaw);
        }
        Ok(CatalystCycle {
            law: self,
            elapsed: SimDurationNs(0),
            anchor_exposure: 0.0,
            held: SimDurationNs(0),
            last_wabt_k: None,
            exposure: 0.0,
        })
    }
}

impl CatalystCycle {
    pub fn activity(&self) -> f64 {
        self.law.fresh_activity / (1.0 + self.exposure)
    }

    pub fn on_stream(&self) -> SimDurationNs {
        self.elapsed
    }

    pub fn last_wabt_k(&self) -> Option<f64> {
        self.last_wabt_k
    }

    pub fn law(&self) -> CatalystLaw {
        self.law
    }

    fn rate(&self, wabt_k: f64) -> Result<f64, CatalystError> {
        if !positive(wabt_k) {
            return Err(CatalystError::InvalidWabt);
        }
        let law = self.law;
        if wabt_k > law.maximum_wabt_k {
            return Err(CatalystError::WabtLimit);
        }
        if law.deactivation_per_hour == 0.0 || law.deactivation_temperature_k == 0.0 {
            return Ok(law.deactivation_per_hour);
        }
        let exponent = law.deactivation_temperature_k * (1.0 / law.reference_wabt_k - 1.0 / wabt_k);
        let rate = law.deactivation_per_hour * det::exp(exponent);
        positive(rate)
            .then_some(rate)
            .ok_or(CatalystError::NumericalRange)
    }

    /// Tentative closing state, never installed by a recycle trial. Continuing
    /// at the same WABT reuses the exact integer duration since the last change
    /// so a new event boundary cannot change the closing activity by rounding.
    pub fn project(&self, duration: SimDurationNs, wabt_k: f64) -> Result<Self, CatalystError> {
        if duration.0 <= 0 {
            return Err(CatalystError::Time(TimeRefusal::NonPositivePeriod));
        }
        let rate = self.rate(wabt_k)?;
        let elapsed = self
            .elapsed
            .checked_add(duration)
            .map_err(CatalystError::Time)?;
        let (anchor_exposure, held) = if self.last_wabt_k == Some(wabt_k) {
            (
                self.anchor_exposure,
                self.held
                    .checked_add(duration)
                    .map_err(CatalystError::Time)?,
            )
        } else {
            (self.exposure, duration)
        };
        let exposure = anchor_exposure + rate * (held.0 as f64 / NS_PER_HOUR);
        if !exposure.is_finite() {
            return Err(CatalystError::NumericalRange);
        }
        let next = Self {
            law: self.law,
            elapsed,
            anchor_exposure,
            held,
            last_wabt_k: Some(wabt_k),
            exposure,
        };
        if next.activity() < self.law.minimum_activity {
            return Err(CatalystError::ActivityLimit);
        }
        Ok(next)
    }

    /// Longest accepted on-stream interval within a finite planning horizon
    /// at the held WABT. Uses the same inclusive activity test as execution.
    /// This life limit is independent of feed quality and hydrogen availability.
    pub fn remaining_at(
        &self,
        wabt_k: f64,
        horizon: SimDurationNs,
    ) -> Result<SimDurationNs, CatalystError> {
        match self.project(horizon, wabt_k) {
            Ok(_) => return Ok(horizon),
            Err(CatalystError::ActivityLimit) => {}
            Err(error) => return Err(error),
        }
        let (mut good, mut bad) = (0_i64, horizon.0);
        while bad - good > 1 {
            let mid = good + (bad - good) / 2;
            match self.project(SimDurationNs(mid), wabt_k) {
                Ok(_) => good = mid,
                Err(CatalystError::ActivityLimit) => bad = mid,
                Err(error) => return Err(error),
            }
        }
        Ok(SimDurationNs(good))
    }

    /// Lowest feasible kinetic WABT for the current lot, clamped to both the
    /// kinetics domain and the physical temperature ceiling. A shortfall at
    /// the upper endpoint is a reported physical outcome. No extrapolation.
    pub fn target_wabt(
        &self,
        kinetics: &HdsKinetics,
        inlet_sulfur_ppmw: f64,
        refractory_share: f64,
        hydrogen_partial_pressure_pa: f64,
        lhsv_per_hour: f64,
        target_ppmw: f64,
    ) -> Result<WabtTarget, CatalystError> {
        if !(0.0..=1_000_000.0).contains(&target_ppmw) {
            return Err(CatalystError::InvalidTarget);
        }
        let [mut low, high] = kinetics.domain().temperature_k;
        let mut high = high.min(self.law.maximum_wabt_k);
        if high < low {
            return Err(CatalystError::WabtLimit);
        }
        let sulfur = |temperature_k| {
            kinetics
                .evaluate(
                    inlet_sulfur_ppmw,
                    refractory_share,
                    HydrotreaterConditions {
                        temperature_k,
                        hydrogen_partial_pressure_pa,
                        lhsv_per_hour,
                        activity: self.activity(),
                    },
                )
                .map(|e| e.outlet_sulfur_ppmw)
                .map_err(CatalystError::Kinetics)
        };
        let at_low = sulfur(low)?;
        if at_low <= target_ppmw {
            return Ok(WabtTarget::Met {
                wabt_k: low,
                sulfur_ppmw: at_low,
            });
        }
        let mut best = sulfur(high)?;
        if best > target_ppmw {
            return Ok(WabtTarget::Unattainable {
                maximum_wabt_k: high,
                sulfur_ppmw: best,
            });
        }
        // Positive finite temperatures have the same order as their unsigned
        // bit patterns. At most 63 trials, with an inclusive, feasible high.
        while high.to_bits() - low.to_bits() > 1 {
            let mid = f64::from_bits(low.to_bits() + (high.to_bits() - low.to_bits()) / 2);
            let trial = sulfur(mid)?;
            if trial <= target_ppmw {
                (high, best) = (mid, trial);
            } else {
                low = mid;
            }
        }
        Ok(WabtTarget::Met {
            wabt_k: high,
            sulfur_ppmw: best,
        })
    }
}
