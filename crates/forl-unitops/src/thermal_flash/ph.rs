//! Bounded pressure–enthalpy inversion of the characterized material flash.
//! Every accepted result meets the caller's integer energy tolerance after
//! exact material allocation. A pure-component latent plateau is solved at
//! saturation using integer phase weights.
use super::{ThermalFlash, ThermalFlashError, evaluate_products};
use crate::separation::{
    FlashBinding, FlashConditions, MaterialFlashError, PhaseOutlet, PreparedFlash,
};
use forl_stream::energy::{EnergyReferenceMismatch, FlowEnthalpyPort};
use forl_stream::{AtomicWeights, ComponentIx, ComponentLayout, StreamInventory, TraceAccount};
use forl_thermo_bridge::TotalEnthalpy;
use forl_thermo_bridge::caloric::CaloricPackage;
use forl_thermo_bridge::flash::FlashError;
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct PhConditions {
    pub target: TotalEnthalpy,
    pub pressure_pa: f64,
    pub minimum_temperature_k: f64,
    pub maximum_temperature_k: f64,
    pub saturation_temperature_tolerance_k: f64,
    pub enthalpy_tolerance_j: u64,
    /// Shared bisection budget for temperature, saturation and phase recovery.
    /// Endpoint evaluations consume no iterations.
    pub iterations: u16,
    pub beta_tolerance: f64,
    pub flash_iterations: u8,
    pub recovery_denominator: u64,
}

impl PhConditions {
    fn at(self, temperature_k: f64) -> FlashConditions {
        FlashConditions {
            temperature_k,
            pressure_pa: self.pressure_pa,
            beta_tolerance: self.beta_tolerance,
            iterations: self.flash_iterations,
            recovery_denominator: self.recovery_denominator,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaturationBracket {
    pub lower_temperature_k: f64,
    pub upper_temperature_k: f64,
    /// Psat at the returned temperature minus the requested absolute pressure.
    pub pressure_residual_pa: f64,
    pub vapor_weight: u64,
    pub recovery_denominator: u64,
}

#[derive(Debug)]
pub struct PhFlash {
    pub flash: ThermalFlash,
    pub temperature_k: f64,
    /// Returned total enthalpy minus the declared target, on the same reference.
    pub residual_j: i128,
    pub iterations: u16,
    pub saturation: Option<SaturationBracket>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PhFlashError {
    InvalidConditions,
    Reference(EnergyReferenceMismatch),
    Thermal(ThermalFlashError),
    OutsideBracket {
        target_j: i64,
        lower_j: i64,
        upper_j: i64,
    },
    NonMonotoneEnthalpy,
    NonMonotoneSaturation,
    IterationBudget,
    TemperatureResolutionLimit,
    EnergyResolutionLimit {
        target_j: i64,
        lower_j: i64,
        upper_j: i64,
    },
}

impl PhFlashError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OutsideBracket { .. } => Some(923),
            Self::Reference(_) => Some(EnergyReferenceMismatch::CODE),
            Self::IterationBudget => Some(107),
            Self::Thermal(error) => error.refusal_code(),
            Self::InvalidConditions
            | Self::NonMonotoneEnthalpy
            | Self::NonMonotoneSaturation
            | Self::TemperatureResolutionLimit
            | Self::EnergyResolutionLimit { .. } => None,
        }
    }
}

struct Sample {
    flash: ThermalFlash,
    temperature_k: f64,
    enthalpy_j: i64,
}

struct Solver<'a> {
    prepared: PreparedFlash<'a>,
    layout: &'a ComponentLayout,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    conditions: PhConditions,
    target_j: i64,
    used: u16,
}

impl Solver<'_> {
    fn spend(&mut self) -> Result<(), PhFlashError> {
        if self.used == self.conditions.iterations {
            return Err(PhFlashError::IterationBudget);
        }
        self.used += 1;
        Ok(())
    }

    fn close(&self, sample: &Sample) -> bool {
        (i128::from(sample.enthalpy_j) - i128::from(self.target_j)).unsigned_abs()
            <= u128::from(self.conditions.enthalpy_tolerance_j)
    }

    fn result(&self, sample: Sample, saturation: Option<SaturationBracket>) -> PhFlash {
        PhFlash {
            residual_j: i128::from(sample.enthalpy_j) - i128::from(self.target_j),
            flash: sample.flash,
            temperature_k: sample.temperature_k,
            iterations: self.used,
            saturation,
        }
    }

    fn evaluate(
        &self,
        temperature_k: f64,
        saturated_weight: Option<u64>,
    ) -> Result<Sample, PhFlashError> {
        let conditions = self.conditions.at(temperature_k);
        let material = match saturated_weight {
            Some(weight) => self
                .prepared
                .saturated(weight, conditions.recovery_denominator),
            None => self.prepared.evaluate(conditions),
        }
        .map_err(|error| PhFlashError::Thermal(ThermalFlashError::Material(error)))?;
        let flash = evaluate_products(
            self.layout,
            self.weights,
            self.caloric,
            conditions,
            material,
        )
        .map_err(PhFlashError::Thermal)?;
        let enthalpy_j = flash
            .total_enthalpy
            .flow_enthalpy_on(self.caloric.reference())
            .map_err(PhFlashError::Reference)?;
        Ok(Sample {
            flash,
            temperature_k,
            enthalpy_j,
        })
    }

    fn pressure(&self, card: LeeKeslerCard, temperature_k: f64) -> Result<f64, PhFlashError> {
        card.saturation_pressure_pa(temperature_k).map_err(|error| {
            PhFlashError::Thermal(ThermalFlashError::Material(
                MaterialFlashError::Equilibrium(FlashError::Property(
                    self.prepared.bins[0].component,
                    error,
                )),
            ))
        })
    }

    fn saturation(
        &mut self,
        card: LeeKeslerCard,
        mut lower_p: f64,
        mut upper_p: f64,
    ) -> Result<(f64, SaturationBracket), PhFlashError> {
        let mut lower = self.conditions.minimum_temperature_k;
        let mut upper = self.conditions.maximum_temperature_k;
        let pressure = self.conditions.pressure_pa;
        if lower_p == pressure {
            upper = lower;
        } else if upper_p == pressure {
            lower = upper;
        }
        while upper - lower > self.conditions.saturation_temperature_tolerance_k {
            let mid = lower.midpoint(upper);
            if mid == lower || mid == upper {
                return Err(PhFlashError::TemperatureResolutionLimit);
            }
            self.spend()?;
            let p = self.pressure(card, mid)?;
            if p < lower_p || p > upper_p {
                return Err(PhFlashError::NonMonotoneSaturation);
            }
            if p == pressure {
                lower = mid;
                upper = mid;
                break;
            }
            if p < pressure {
                lower = mid;
                lower_p = p;
            } else {
                upper = mid;
                upper_p = p;
            }
        }
        let temperature_k = lower.midpoint(upper);
        Ok((
            temperature_k,
            SaturationBracket {
                lower_temperature_k: lower,
                upper_temperature_k: upper,
                pressure_residual_pa: self.pressure(card, temperature_k)? - pressure,
                vapor_weight: 0,
                recovery_denominator: self.conditions.recovery_denominator,
            },
        ))
    }

    fn check_bracket(&self, low: &Sample, high: &Sample) -> Result<(), PhFlashError> {
        if low.enthalpy_j > high.enthalpy_j {
            return Err(PhFlashError::NonMonotoneEnthalpy);
        }
        if self.target_j < low.enthalpy_j || self.target_j > high.enthalpy_j {
            return Err(PhFlashError::OutsideBracket {
                target_j: self.target_j,
                lower_j: low.enthalpy_j,
                upper_j: high.enthalpy_j,
            });
        }
        Ok(())
    }

    fn temperature_solve(
        &mut self,
        mut low: Sample,
        mut high: Sample,
    ) -> Result<PhFlash, PhFlashError> {
        self.check_bracket(&low, &high)?;
        loop {
            let mid = low.temperature_k.midpoint(high.temperature_k);
            if mid == low.temperature_k || mid == high.temperature_k {
                return Err(PhFlashError::EnergyResolutionLimit {
                    target_j: self.target_j,
                    lower_j: low.enthalpy_j,
                    upper_j: high.enthalpy_j,
                });
            }
            self.spend()?;
            let next = self.evaluate(mid, None)?;
            if self.close(&next) {
                return Ok(self.result(next, None));
            }
            if next.enthalpy_j < low.enthalpy_j || next.enthalpy_j > high.enthalpy_j {
                return Err(PhFlashError::NonMonotoneEnthalpy);
            }
            if next.enthalpy_j < self.target_j {
                low = next;
            } else {
                high = next;
            }
        }
    }

    fn fraction_solve(
        &mut self,
        temperature_k: f64,
        mut receipt: SaturationBracket,
        mut low: Sample,
        mut high: Sample,
    ) -> Result<PhFlash, PhFlashError> {
        self.check_bracket(&low, &high)?;
        let (mut lower, mut upper) = (0, self.conditions.recovery_denominator);
        while upper - lower > 1 {
            self.spend()?;
            let mid = lower + (upper - lower) / 2;
            let next = self.evaluate(temperature_k, Some(mid))?;
            if self.close(&next) {
                receipt.vapor_weight = mid;
                return Ok(self.result(next, Some(receipt)));
            }
            if next.enthalpy_j < low.enthalpy_j || next.enthalpy_j > high.enthalpy_j {
                return Err(PhFlashError::NonMonotoneEnthalpy);
            }
            if next.enthalpy_j < self.target_j {
                lower = mid;
                low = next;
            } else {
                upper = mid;
                high = next;
            }
        }
        Err(PhFlashError::EnergyResolutionLimit {
            target_j: self.target_j,
            lower_j: low.enthalpy_j,
            upper_j: high.enthalpy_j,
        })
    }

    fn solve(mut self) -> Result<PhFlash, PhFlashError> {
        let c = self.conditions;
        let mut low_saturation = None;
        let mut high_saturation = None;
        let mut pure = None;
        if self.prepared.bins.len() == 1 {
            let card = self.prepared.bins[0].card;
            let lower = self.pressure(card, c.minimum_temperature_k)?;
            let upper = self.pressure(card, c.maximum_temperature_k)?;
            if lower > upper {
                return Err(PhFlashError::NonMonotoneSaturation);
            }
            if lower == c.pressure_pa {
                low_saturation = Some(0);
            }
            if upper == c.pressure_pa {
                high_saturation = Some(c.recovery_denominator);
            }
            pure = Some((card, lower, upper));
        }
        let low = self.evaluate(c.minimum_temperature_k, low_saturation)?;
        let high = self.evaluate(c.maximum_temperature_k, high_saturation)?;
        let endpoint_receipt = |temperature_k, weight| SaturationBracket {
            lower_temperature_k: temperature_k,
            upper_temperature_k: temperature_k,
            pressure_residual_pa: 0.0,
            vapor_weight: weight,
            recovery_denominator: c.recovery_denominator,
        };
        if self.close(&low) {
            return Ok(self.result(
                low,
                low_saturation.map(|w| endpoint_receipt(c.minimum_temperature_k, w)),
            ));
        }
        if self.close(&high) {
            return Ok(self.result(
                high,
                high_saturation.map(|w| endpoint_receipt(c.maximum_temperature_k, w)),
            ));
        }
        self.check_bracket(&low, &high)?;
        if let Some((card, lower_p, upper_p)) = pure
            && lower_p <= c.pressure_pa
            && c.pressure_pa <= upper_p
        {
            let (temperature_k, mut receipt) = self.saturation(card, lower_p, upper_p)?;
            let liquid = self.evaluate(temperature_k, Some(0))?;
            let vapor = self.evaluate(temperature_k, Some(c.recovery_denominator))?;
            if liquid.enthalpy_j > vapor.enthalpy_j {
                return Err(PhFlashError::NonMonotoneEnthalpy);
            }
            if self.close(&liquid) {
                return Ok(self.result(liquid, Some(receipt)));
            }
            if self.close(&vapor) {
                receipt.vapor_weight = c.recovery_denominator;
                return Ok(self.result(vapor, Some(receipt)));
            }
            if self.target_j < liquid.enthalpy_j {
                return self.temperature_solve(low, liquid);
            }
            if self.target_j > vapor.enthalpy_j {
                return self.temperature_solve(vapor, high);
            }
            return self.fraction_solve(temperature_k, receipt, liquid, vapor);
        }
        self.temperature_solve(low, high)
    }
}

/// Invert a fixed-pressure flash in the caller's temperature bracket.
/// No-flow with a matching zero target returns the lower bound. Material and
/// property bindings are prepared once; each trial still splits the original
/// inventory and evaluates both actual products on the declared reference.
pub fn flash_inventory_ph(
    layout: &ComponentLayout,
    feed: &StreamInventory,
    weights: &AtomicWeights,
    bindings: &BTreeMap<ComponentIx, FlashBinding>,
    free_traces: &BTreeMap<TraceAccount, PhaseOutlet>,
    caloric: &CaloricPackage,
    conditions: PhConditions,
) -> Result<PhFlash, PhFlashError> {
    let c = conditions;
    if !(c.minimum_temperature_k.is_finite()
        && c.minimum_temperature_k > 0.0
        && c.maximum_temperature_k.is_finite()
        && c.minimum_temperature_k <= c.maximum_temperature_k
        && c.saturation_temperature_tolerance_k.is_finite()
        && c.saturation_temperature_tolerance_k > 0.0
        && c.pressure_pa.is_finite()
        && c.pressure_pa > 0.0
        && c.beta_tolerance > 0.0
        && c.beta_tolerance < 1.0
        && c.recovery_denominator > 0)
    {
        return Err(PhFlashError::InvalidConditions);
    }
    let target_j = c
        .target
        .flow_enthalpy_on(caloric.reference())
        .map_err(PhFlashError::Reference)?;
    let prepared = PreparedFlash::new(layout, feed, weights, bindings, free_traces)
        .map_err(|error| PhFlashError::Thermal(ThermalFlashError::Material(error)))?;
    Solver {
        prepared,
        layout,
        weights,
        caloric,
        conditions,
        target_j,
        used: 0,
    }
    .solve()
}
