//! A failure frequency is no probability (plan §21.7, EDR PH-14; BD-043.3). A rate becomes a probability only through the
//! hazard integrated over a stated horizon. The integration itself is the compensator's (§25.6).

use crate::unit::{QtyError, canonical_f64};
use forl_types::SimTimeNs;

/// Failures per year of what is still running (§21.7). It has no conversion to a [`Probability`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FailureFrequency {
    per_year: f64,
}

/// The name that §21.7 also uses.
pub type HazardRate = FailureFrequency;

impl FailureFrequency {
    pub fn per_year(rate: f64) -> Result<Self, QtyError> {
        let per_year = canonical_f64(rate, "FailureFrequency.per_year")?;
        if per_year < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "FailureFrequency.per_year",
                detail: "a failure frequency is not negative",
            });
        }
        Ok(Self { per_year })
    }

    #[must_use]
    pub const fn value_per_year(self) -> f64 {
        self.per_year
    }
}

/// A hazard integrated over `horizon`, for what is at risk at its start (§21.7).
#[derive(Clone, Debug, PartialEq)]
pub struct IntegratedHazard {
    value: f64,
    horizon: (SimTimeNs, SimTimeNs),
    at_risk_condition: String,
}

impl IntegratedHazard {
    pub fn new(
        value: f64,
        horizon: (SimTimeNs, SimTimeNs),
        at_risk_condition: impl Into<String>,
    ) -> Result<Self, QtyError> {
        let invalid = |field, detail| Err(QtyError::InvalidDomain { field, detail });
        let value = canonical_f64(value, "IntegratedHazard.value")?;
        if value < 0.0 {
            return invalid("IntegratedHazard.value", "a hazard is not negative");
        }
        if horizon.1 <= horizon.0 {
            return invalid("IntegratedHazard.horizon", "it must end after it starts");
        }
        let at_risk_condition = at_risk_condition.into();
        if at_risk_condition.trim().is_empty() {
            return invalid("IntegratedHazard.at_risk_condition", "it must be stated");
        }
        Ok(Self {
            value,
            horizon,
            at_risk_condition,
        })
    }

    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }

    #[must_use]
    pub const fn horizon(&self) -> (SimTimeNs, SimTimeNs) {
        self.horizon
    }

    #[must_use]
    pub fn at_risk_condition(&self) -> &str {
        &self.at_risk_condition
    }
}

/// The probability of an event within a horizon. An [`IntegratedHazard`] is the only way to one, so "probability 2" is a
/// type error:
///
/// ```compile_fail,E0308
/// let two: forl_qty::Probability = 2.0;
/// ```
///
/// no number can be put into one:
///
/// ```compile_fail
/// let two = forl_qty::Probability(2.0);
/// ```
///
/// a rate does not compare with one:
///
/// ```compile_fail,E0308
/// fn same(rate: forl_qty::FailureFrequency, p: forl_qty::Probability) -> bool {
///     p == rate
/// }
/// ```
///
/// and without a horizon it does not become one:
///
/// ```compile_fail,E0277
/// fn some_day(rate: forl_qty::FailureFrequency) -> forl_qty::Probability {
///     rate.into()
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Probability(f64);

impl Probability {
    /// `1 - exp(-H)`, to the last bits for a small hazard too (FX-EDR-10: 0.8646647 for 2 and 0.9816844 for 4).
    #[must_use]
    pub fn from_integrated_hazard(hazard: &IntegratedHazard) -> Self {
        // The sum turns a minus zero into a zero.
        Self(-fs_math::det::expm1(-hazard.value) + 0.0)
    }

    #[must_use]
    pub const fn value(self) -> f64 {
        self.0
    }
}
