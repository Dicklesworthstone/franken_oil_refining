//! Explicitly characterized lumped-sulfur kinetics for the HDS material card.
//!
//! Sulfur concentrations use ppm by mass on the incoming oil basis. The unit of
//! `rate_at_reference` is consequently ppmw^(1-order) h^(-lhsv_exponent).
//! Changing the concentration convention requires a different characterization.

use forl_qty::det;

/// A fitted service's coefficients. None of these values has a default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HdsCoefficients {
    pub order: f64,
    pub rate_at_reference: f64,
    pub activation_temperature_k: f64,
    pub reference_temperature_k: f64,
    pub reference_hydrogen_pressure_pa: f64,
    pub hydrogen_pressure_order: f64,
    pub lhsv_exponent: f64,
    /// g(r) = 1 / (1 + refractory_inhibition * r), with r in [0, 1].
    pub refractory_inhibition: f64,
}

/// Closed operating bounds in the same units as the coefficients and inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HdsDomain {
    pub temperature_k: [f64; 2],
    pub hydrogen_partial_pressure_pa: [f64; 2],
    pub lhsv_per_hour: [f64; 2],
    pub inlet_sulfur_ppmw: [f64; 2],
}

/// Conditions for one accounting interval. WABT is supplied in kelvin; a
/// caller with multiple beds must form its characterized bed-weighted WABT.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HydrotreaterConditions {
    pub temperature_k: f64,
    pub hydrogen_partial_pressure_pa: f64,
    pub lhsv_per_hour: f64,
    /// The fraction of the card's reference catalyst activity, in [0, 1].
    pub activity: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HdsKineticEvaluation {
    pub inlet_sulfur_ppmw: f64,
    /// Kinetic concentration on the inlet oil mass basis, before grain settling.
    pub outlet_sulfur_ppmw: f64,
    pub removed_fraction: f64,
    pub refractory_share: f64,
    /// ln(k_app / LHSV^beta); None denotes zero rate or zero activity.
    pub log_exposure: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdsKineticError {
    InvalidCard,
    OutsideDomain,
    NumericalRange,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HdsKinetics {
    coefficients: HdsCoefficients,
    domain: HdsDomain,
}

fn range_valid(range: [f64; 2], strictly_positive: bool) -> bool {
    range[0].is_finite()
        && range[1].is_finite()
        && range[0] <= range[1]
        && if strictly_positive {
            range[0] > 0.0
        } else {
            range[0] >= 0.0
        }
}

fn inside(range: [f64; 2], value: f64) -> bool {
    value.is_finite() && range[0] <= value && value <= range[1]
}

// Correct for the rounded addition when x is small. All callers supply x in
// [0, 1], so the intermediate cannot overflow. This avoids a cancellation at
// order = 1 + one binary64 ULP without depending on a host libm log1p.
fn log1p_unit(x: f64) -> f64 {
    let one_plus = 1.0 + x;
    if one_plus == 1.0 {
        x
    } else {
        det::ln(one_plus) * (x / (one_plus - 1.0))
    }
}

impl HdsKinetics {
    /// A gas oil of 1.1 wt% sulfur over 100 cm³ of a cobalt and molybdenum catalyst: 18 designed pilot runs by Shokri et al.
    /// (2010). The order and the activation energy are the authors'. The rate is fitted to the 18 runs in
    /// `tests/plant_hydrotreater.rs`, which also states how far the law misses a run left out.
    ///
    /// The range is that of the runs. The paper prints the total pressure and no hydrogen purity, and the runs show no effect of
    /// pressure, so the pressure order is zero and the pressure range is the total pressure's.
    /// numbers: published (Shokri et al. 2010)
    pub fn pilot_gas_oil() -> Self {
        Self {
            coefficients: HdsCoefficients {
                order: 1.4,
                rate_at_reference: 0.7123, // numbers: fitted (the 18 runs)
                activation_temperature_k: 11_144.4,
                reference_temperature_k: 624.15,
                reference_hydrogen_pressure_pa: 5.0e6,
                hydrogen_pressure_order: 0.0,
                lhsv_exponent: 1.0,
                refractory_inhibition: 0.0,
            },
            domain: HdsDomain {
                temperature_k: [608.0, 640.2],
                hydrogen_partial_pressure_pa: [4.68e6, 5.32e6],
                lhsv_per_hour: [1.22, 2.25],
                // 1.1 wt% as printed, to the last digit.
                inlet_sulfur_ppmw: [10_500.0, 11_500.0],
            },
        }
    }

    pub fn new(coefficients: HdsCoefficients, domain: HdsDomain) -> Result<Self, HdsKineticError> {
        let c = coefficients;
        if !c.order.is_finite()
            || c.order < 1.0
            || ![
                c.rate_at_reference,
                c.activation_temperature_k,
                c.hydrogen_pressure_order,
                c.lhsv_exponent,
                c.refractory_inhibition,
            ]
            .into_iter()
            .all(|v| v.is_finite() && v >= 0.0)
            || c.lhsv_exponent == 0.0
            || !c.reference_temperature_k.is_finite()
            || c.reference_temperature_k <= 0.0
            || !c.reference_hydrogen_pressure_pa.is_finite()
            || c.reference_hydrogen_pressure_pa <= 0.0
            || !range_valid(domain.temperature_k, true)
            || !range_valid(domain.hydrogen_partial_pressure_pa, true)
            || !range_valid(domain.lhsv_per_hour, true)
            || !range_valid(domain.inlet_sulfur_ppmw, false)
            || domain.inlet_sulfur_ppmw[1] > 1_000_000.0
            || !inside(domain.temperature_k, c.reference_temperature_k)
            || !inside(
                domain.hydrogen_partial_pressure_pa,
                c.reference_hydrogen_pressure_pa,
            )
        {
            return Err(HdsKineticError::InvalidCard);
        }
        Ok(Self {
            coefficients,
            domain,
        })
    }

    pub fn coefficients(&self) -> HdsCoefficients {
        self.coefficients
    }

    pub fn domain(&self) -> HdsDomain {
        self.domain
    }

    fn nonpressure_inputs_in_domain(
        &self,
        inlet_sulfur_ppmw: f64,
        refractory_share: f64,
        conditions: HydrotreaterConditions,
    ) -> bool {
        let d = self.domain;
        inside(d.temperature_k, conditions.temperature_k)
            && inside(d.lhsv_per_hour, conditions.lhsv_per_hour)
            && inside(d.inlet_sulfur_ppmw, inlet_sulfur_ppmw)
            && inside([0.0, 1.0], conditions.activity)
            && inside([0.0, 1.0], refractory_share)
            && (inlet_sulfur_ppmw != 0.0 || refractory_share == 0.0)
    }

    /// A stoichiometric zero-supply branch, not the positive-pressure kinetic
    /// model evaluated outside its box. The caller has verified that H2 stock
    /// is exactly zero; all other input domains still apply.
    pub(super) fn without_hydrogen(
        &self,
        inlet_sulfur_ppmw: f64,
        refractory_share: f64,
        conditions: HydrotreaterConditions,
    ) -> Result<HdsKineticEvaluation, HdsKineticError> {
        if conditions.hydrogen_partial_pressure_pa != 0.0
            || !self.nonpressure_inputs_in_domain(inlet_sulfur_ppmw, refractory_share, conditions)
        {
            return Err(HdsKineticError::OutsideDomain);
        }
        Ok(HdsKineticEvaluation {
            inlet_sulfur_ppmw,
            outlet_sulfur_ppmw: inlet_sulfur_ppmw,
            removed_fraction: 0.0,
            refractory_share,
            log_exposure: None,
        })
    }

    /// ln(k_app / LHSV^beta) at one temperature. `None` when nothing reacts.
    pub(super) fn log_exposure(
        &self,
        refractory_share: f64,
        conditions: HydrotreaterConditions,
    ) -> Result<Option<f64>, HdsKineticError> {
        let c = self.coefficients;
        if c.rate_at_reference == 0.0 || conditions.activity == 0.0 {
            return Ok(None);
        }
        let log_exposure = det::ln(c.rate_at_reference)
            + det::ln(conditions.activity)
            + c.activation_temperature_k
                * (1.0 / c.reference_temperature_k - 1.0 / conditions.temperature_k)
            + c.hydrogen_pressure_order
                * (det::ln(conditions.hydrogen_partial_pressure_pa)
                    - det::ln(c.reference_hydrogen_pressure_pa))
            - c.lhsv_exponent * det::ln(conditions.lhsv_per_hour)
            - det::ln(1.0 + c.refractory_inhibition * refractory_share);
        if !log_exposure.is_finite() {
            return Err(HdsKineticError::NumericalRange);
        }
        Ok(Some(log_exposure))
    }

    /// ln of the share of `sulfur_ppmw` that is left after this exposure.
    pub(super) fn log_retained(
        &self,
        sulfur_ppmw: f64,
        log_exposure: f64,
    ) -> Result<f64, HdsKineticError> {
        let q = self.coefficients.order - 1.0;
        let log_retained_fraction = if q == 0.0 {
            -det::exp(log_exposure)
        } else {
            // log(1 + q*exposure*S_in^q) / q, evaluated without first
            // exponentiating a possibly enormous positive argument.
            let log_term = det::ln(q) + log_exposure + q * det::ln(sulfur_ppmw);
            if !log_term.is_finite() {
                return Err(HdsKineticError::NumericalRange);
            }
            let log_one_plus = if log_term >= 0.0 {
                log_term + log1p_unit(det::exp(-log_term))
            } else {
                log1p_unit(det::exp(log_term))
            };
            -log_one_plus / q
        };
        // Negative infinity is the representable complete-removal limit; NaN
        // and a positive logarithm would instead indicate invalid arithmetic.
        if log_retained_fraction.is_nan() || log_retained_fraction > 0.0 {
            return Err(HdsKineticError::NumericalRange);
        }
        Ok(log_retained_fraction)
    }

    /// Integrated nth-order HDS, including its continuous first-order limit.
    ///
    /// The refractory share changes the lumped rate; it is not an undeclared
    /// permanently inert pool. The material executor carries the remaining
    /// refractory subaccount alongside the remaining total sulfur.
    pub fn evaluate(
        &self,
        inlet_sulfur_ppmw: f64,
        refractory_share: f64,
        conditions: HydrotreaterConditions,
    ) -> Result<HdsKineticEvaluation, HdsKineticError> {
        if !self.nonpressure_inputs_in_domain(inlet_sulfur_ppmw, refractory_share, conditions)
            || !inside(
                self.domain.hydrogen_partial_pressure_pa,
                conditions.hydrogen_partial_pressure_pa,
            )
        {
            return Err(HdsKineticError::OutsideDomain);
        }
        let Some(log_exposure) = self.log_exposure(refractory_share, conditions)? else {
            return Ok(HdsKineticEvaluation {
                inlet_sulfur_ppmw,
                outlet_sulfur_ppmw: inlet_sulfur_ppmw,
                removed_fraction: 0.0,
                refractory_share,
                log_exposure: None,
            });
        };
        if inlet_sulfur_ppmw == 0.0 {
            return Ok(HdsKineticEvaluation {
                inlet_sulfur_ppmw,
                outlet_sulfur_ppmw: 0.0,
                removed_fraction: 0.0,
                refractory_share,
                log_exposure: Some(log_exposure),
            });
        }
        let log_retained_fraction = self.log_retained(inlet_sulfur_ppmw, log_exposure)?;
        let removed_fraction = -det::expm1(log_retained_fraction);
        let outlet_sulfur_ppmw = inlet_sulfur_ppmw * det::exp(log_retained_fraction);
        if !inside([0.0, 1.0], removed_fraction) || !outlet_sulfur_ppmw.is_finite() {
            return Err(HdsKineticError::NumericalRange);
        }
        Ok(HdsKineticEvaluation {
            inlet_sulfur_ppmw,
            outlet_sulfur_ppmw,
            removed_fraction,
            refractory_share,
            log_exposure: Some(log_exposure),
        })
    }
}
