//! §57.4 C0 exact amounts, `ElementVec`/`StepDelta`, `Money`/`UnitPrice`/`FxRate`,
//! `RoundingEvent`, `RinGal`, and distinct `FailureFrequency`/`Probability` types (BD-043.3).

use crate::unit::{MeasureUnitId, QtyError, QtyLaw, canonical_f64};
use crate::volume::VolumeBasis;
use forl_types::{AxisStamp, SimTimeNs};
use std::fmt;
use std::marker::PhantomData;
use std::num::{NonZeroU64, NonZeroU128};
use std::str::FromStr;

/// Marker trait for C0 exact integer accounting units (§57.4).
pub trait ExactUnit {
    const UNIT_NAME: &'static str;
}

macro_rules! exact_unit {
    ($name:ident, $label:literal) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name;
        impl ExactUnit for $name {
            const UNIT_NAME: &'static str = $label;
        }
    };
}

exact_unit!(MicroMol, "umol");
exact_unit!(NanoMol, "nmol");
exact_unit!(MilliKgVac, "mkg_vac");
exact_unit!(RinGal, "rin_gal");
exact_unit!(MicroBblUnit, "ubbl");

/// Exact signed integer inventory amount (`i128`, C0; never wraps — INV-QTY-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount<U: ExactUnit> {
    value: i128,
    _u: PhantomData<U>,
}

impl<U: ExactUnit> Amount<U> {
    pub const ZERO: Self = Self {
        value: 0,
        _u: PhantomData,
    };

    #[must_use]
    pub const fn new(value: i128) -> Self {
        Self {
            value,
            _u: PhantomData,
        }
    }

    #[must_use]
    pub const fn value(self) -> i128 {
        self.value
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, QtyError> {
        self.value
            .checked_add(rhs.value)
            .map(Self::new)
            .ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "Amount::checked_add",
            })
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, QtyError> {
        self.value
            .checked_sub(rhs.value)
            .map(Self::new)
            .ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "Amount::checked_sub",
            })
    }

    pub fn checked_mul(self, factor: i128) -> Result<Self, QtyError> {
        self.value
            .checked_mul(factor)
            .map(Self::new)
            .ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "Amount::checked_mul",
            })
    }
}

/// Exact micro-barrel inventory paired with its explicit [`VolumeBasis`] (INV-QTY-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasisVolumeAmount {
    pub amount: Amount<MicroBblUnit>,
    pub basis: VolumeBasis,
}

impl BasisVolumeAmount {
    #[must_use]
    pub const fn new(micro_bbl: i128, basis: VolumeBasis) -> Self {
        Self {
            amount: Amount::new(micro_bbl),
            basis,
        }
    }

    /// Combine two volume amounts only when their [`VolumeBasis`] matches identically (INV-QTY-01).
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, QtyError> {
        if self.basis != rhs.basis {
            return Err(QtyError::BasisMismatch {
                law: QtyLaw::InvQty01,
                detail: format!(
                    "cannot add volumes with differing bases: {:?} vs {:?}",
                    self.basis, rhs.basis
                ),
            });
        }
        Ok(Self {
            amount: self.amount.checked_add(rhs.amount)?,
            basis: self.basis.clone(),
        })
    }
}

/// Exact 8-column cumulative element ledger (`C, H, S, N, O, Ni, V, other/ash`; FE-31, INV-QTY-06).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ElementVec(pub [i128; 8]);

/// Exact single-step element delta (`i64`, checked widening into [`ElementVec`]; INV-QTY-06).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StepDelta(pub [i64; 8]);

impl ElementVec {
    pub const ZERO: Self = Self([0; 8]);

    /// Checked widening addition of a single step delta (never wraps; overflow refuses INV-QTY-06).
    pub fn checked_apply_delta(self, delta: StepDelta) -> Result<Self, QtyError> {
        let mut out = [0i128; 8];
        for i in 0..8 {
            out[i] = self.0[i]
                .checked_add(i128::from(delta.0[i]))
                .ok_or(QtyError::Overflow {
                    law: QtyLaw::InvQty06,
                    detail: "ElementVec::checked_apply_delta",
                })?;
        }
        Ok(Self(out))
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, QtyError> {
        let mut out = [0i128; 8];
        for i in 0..8 {
            out[i] = self.0[i].checked_add(rhs.0[i]).ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "ElementVec::checked_add",
            })?;
        }
        Ok(Self(out))
    }
}

/// Strict 3-letter ISO-4217 uppercase ASCII currency code (e.g. `"USD"`, `"CAD"`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurrencyId(String);

impl CurrencyId {
    pub fn parse(raw: &str) -> Result<Self, QtyError> {
        if raw.len() == 3 && raw.bytes().all(|b| b.is_ascii_uppercase()) {
            Ok(Self(raw.to_owned()))
        } else {
            Err(QtyError::InvalidDomain {
                field: "CurrencyId",
                detail: "expected 3 uppercase ASCII letters (ISO-4217)",
            })
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for CurrencyId {
    type Err = QtyError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl fmt::Display for CurrencyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Exact reduced signed rational (`num / den`, `den > 0`) for monetary pricing and residuals (C0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rational {
    num: i128,
    den: NonZeroU128,
}

const fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl Rational {
    pub fn new(num: i128, den: NonZeroU128) -> Self {
        if num == 0 {
            return Self {
                num: 0,
                den: NonZeroU128::new(1).expect("1 != 0"),
            };
        }
        let g = gcd_u128(num.unsigned_abs(), den.get());
        let mag = num.unsigned_abs() / g;
        let r_num = if num < 0 {
            if mag == (i128::MAX as u128) + 1 {
                i128::MIN
            } else {
                -(mag as i128)
            }
        } else {
            mag as i128
        };
        let r_den = NonZeroU128::new(den.get() / g).expect("reduced den > 0");
        Self {
            num: r_num,
            den: r_den,
        }
    }

    #[must_use]
    pub fn from_int(n: i128) -> Self {
        Self {
            num: n,
            den: NonZeroU128::new(1).expect("1 != 0"),
        }
    }

    #[must_use]
    pub const fn num(self) -> i128 {
        self.num
    }

    #[must_use]
    pub const fn den(self) -> NonZeroU128 {
        self.den
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, QtyError> {
        // Reduce by g = gcd(d1, d2) before multiplying so equal/common denominators never overflow prematurely.
        let g = gcd_u128(self.den.get(), rhs.den.get());
        let d1_red = i128::try_from(self.den.get() / g).map_err(|_| QtyError::Overflow {
            law: QtyLaw::InvQty06,
            detail: "Rational::den i128",
        })?;
        let d2_red = i128::try_from(rhs.den.get() / g).map_err(|_| QtyError::Overflow {
            law: QtyLaw::InvQty06,
            detail: "Rational::den i128",
        })?;
        let lhs_n = self.num.checked_mul(d2_red).ok_or(QtyError::Overflow {
            law: QtyLaw::InvQty06,
            detail: "Rational::checked_add lhs",
        })?;
        let rhs_n = rhs.num.checked_mul(d1_red).ok_or(QtyError::Overflow {
            law: QtyLaw::InvQty06,
            detail: "Rational::checked_add rhs",
        })?;
        let num = lhs_n.checked_add(rhs_n).ok_or(QtyError::Overflow {
            law: QtyLaw::InvQty06,
            detail: "Rational::checked_add sum",
        })?;
        let den_u = (self.den.get() / g)
            .checked_mul(rhs.den.get())
            .ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "Rational::checked_add den",
            })?;
        let den = NonZeroU128::new(den_u).expect("lcm of non-zero > 0");
        Ok(Self::new(num, den))
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, QtyError> {
        let neg_num = rhs.num.checked_neg().ok_or(QtyError::Overflow {
            law: QtyLaw::InvQty06,
            detail: "Rational::checked_sub neg",
        })?;
        self.checked_add(Self {
            num: neg_num,
            den: rhs.den,
        })
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, QtyError> {
        if self.num == 0 || rhs.num == 0 {
            return Ok(Self::from_int(0));
        }
        // Cross-reduce before multiplying to avoid intermediate overflow.
        let a = Self::new(self.num, rhs.den);
        let b = Self::new(rhs.num, self.den);
        let num = a.num.checked_mul(b.num).ok_or(QtyError::Overflow {
            law: QtyLaw::InvQty06,
            detail: "Rational::checked_mul num",
        })?;
        let den_u = a
            .den
            .get()
            .checked_mul(b.den.get())
            .ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "Rational::checked_mul den",
            })?;
        Ok(Self::new(num, NonZeroU128::new(den_u).expect("non-zero")))
    }
}

/// Exact integer money in minor units (e.g., cents; C0, INV-QTY-05).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Money {
    pub minor: i128,
    pub ccy: CurrencyId,
}

impl Money {
    #[must_use]
    pub const fn new(minor: i128, ccy: CurrencyId) -> Self {
        Self { minor, ccy }
    }

    pub fn checked_add(&self, rhs: &Self) -> Result<Self, QtyError> {
        if self.ccy != rhs.ccy {
            return Err(QtyError::CurrencyMismatch {
                left: self.ccy.to_string(),
                right: rhs.ccy.to_string(),
            });
        }
        let minor = self
            .minor
            .checked_add(rhs.minor)
            .ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "Money::checked_add",
            })?;
        Ok(Self {
            minor,
            ccy: self.ccy.clone(),
        })
    }

    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, QtyError> {
        if self.ccy != rhs.ccy {
            return Err(QtyError::CurrencyMismatch {
                left: self.ccy.to_string(),
                right: rhs.ccy.to_string(),
            });
        }
        let minor = self
            .minor
            .checked_sub(rhs.minor)
            .ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "Money::checked_sub",
            })?;
        Ok(Self {
            minor,
            ccy: self.ccy.clone(),
        })
    }
}

/// Exact rational unit price (`num / den` minor units per `per` unit, optional `VolumeBasis`; §57.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitPrice {
    pub num: i128,
    pub den: NonZeroU64,
    pub ccy: CurrencyId,
    pub per: MeasureUnitId,
    pub basis: Option<VolumeBasis>,
}

impl UnitPrice {
    /// Multiply this unit price by an exact integer count of `per` units, yielding exact minor-unit `Rational`.
    pub fn exact_total_minor(&self, quantity_units: i128) -> Result<Rational, QtyError> {
        let num = self
            .num
            .checked_mul(quantity_units)
            .ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "UnitPrice::exact_total_minor",
            })?;
        let den = NonZeroU128::new(u128::from(self.den.get())).expect("NonZeroU64 > 0");
        Ok(Rational::new(num, den))
    }
}

/// Exact rational FX rate carrying its [`AxisStamp`] (Utc for public FX, Sim for gym FX; §57.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FxRate {
    pub num: i128,
    pub den: NonZeroU64,
    pub from: CurrencyId,
    pub to: CurrencyId,
    pub stamp: AxisStamp,
}

impl FxRate {
    /// Convert an exact `Rational` in `from` currency into `to` currency, refusing currency
    /// or time-axis mismatches (Utc vs Sim; BD-030).
    pub fn convert_exact(
        &self,
        amount_ccy: &CurrencyId,
        amount_minor: Rational,
        amount_stamp: &AxisStamp,
    ) -> Result<Rational, QtyError> {
        if amount_ccy != &self.from {
            return Err(QtyError::CurrencyMismatch {
                left: amount_ccy.to_string(),
                right: self.from.to_string(),
            });
        }
        let same_axis = match (&self.stamp, amount_stamp) {
            (AxisStamp::Utc(_), AxisStamp::Utc(_)) => true,
            (AxisStamp::Sim(a), AxisStamp::Sim(b)) => a.axis() == b.axis(),
            _ => false,
        };
        if !same_axis {
            return Err(QtyError::AxisMismatch {
                detail: "cannot apply a Utc-stamped FX rate to a Sim-stamped amount or vice versa",
            });
        }
        if self.num <= 0 {
            return Err(QtyError::InvalidDomain {
                field: "FxRate.num",
                detail: "FX rate must be strictly positive",
            });
        }
        let rate = Rational::new(
            self.num,
            NonZeroU128::new(u128::from(self.den.get())).expect("NonZeroU64 > 0"),
        );
        amount_minor.checked_mul(rate)
    }
}

/// Rounding mode for [`RoundingRule`] (§57.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingMode {
    HalfEven,
    HalfUp,
    Down,
    Up,
}

/// Declared rounding boundary (INV-QTY-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingPoint {
    FaSlot,
    Invoice,
    CustodyTicket,
    Report,
}

/// Rounding rule applied at a declared [`RoundingPoint`] (§57.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundingRule {
    pub mode: RoundingMode,
    pub granularity_minor: u32,
    pub at: RoundingPoint,
}

/// Audit record emitted on every monetary rounding (INV-QTY-07, W-QTY-5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundingEvent {
    pub rule: RoundingRule,
    pub exact: Rational,
    pub rounded: Money,
    /// `exact - rounded.minor`, preserved exactly so residuals sum cleanly.
    pub residual: Rational,
}

/// Round an exact minor-unit `Rational` at a declared [`RoundingPoint`], returning `(Money, RoundingEvent)`.
pub fn round_money(
    rule: RoundingRule,
    ccy: CurrencyId,
    exact: Rational,
) -> Result<(Money, RoundingEvent), QtyError> {
    if rule.granularity_minor == 0 {
        return Err(QtyError::InvalidDomain {
            field: "granularity_minor",
            detail: "rounding granularity must be >= 1",
        });
    }
    let g = i128::from(rule.granularity_minor);
    let den_i = i128::try_from(exact.den().get()).map_err(|_| QtyError::Overflow {
        law: QtyLaw::InvQty06,
        detail: "round_money den",
    })?;
    let scaled_den = den_i.checked_mul(g).ok_or(QtyError::Overflow {
        law: QtyLaw::InvQty06,
        detail: "round_money scaled_den",
    })?;

    // Compute quotient q and non-negative remainder r such that exact.num = q * scaled_den + r,
    // with 0 <= r < scaled_den (Euclidean division). Compare r vs (scaled_den - r) without
    // doubling r so large denominators near i128::MAX never overflow unnecessarily.
    let q = exact.num().div_euclid(scaled_den);
    let r = exact.num().rem_euclid(scaled_den);
    let half_cmp = r.cmp(&(scaled_den - r));

    let rounded_steps = if r == 0 {
        q
    } else {
        match rule.mode {
            RoundingMode::Down => q,
            RoundingMode::Up => q.checked_add(1).ok_or(QtyError::Overflow {
                law: QtyLaw::InvQty06,
                detail: "round_money Up",
            })?,
            // Commercial ROUND_HALF_UP: nearest step, ties away from zero (+0.5 -> +1, -0.5 -> -1).
            RoundingMode::HalfUp => match half_cmp {
                std::cmp::Ordering::Less => q,
                std::cmp::Ordering::Greater => q.checked_add(1).ok_or(QtyError::Overflow {
                    law: QtyLaw::InvQty06,
                    detail: "round_money HalfUp",
                })?,
                std::cmp::Ordering::Equal => {
                    if exact.num() >= 0 {
                        q.checked_add(1).ok_or(QtyError::Overflow {
                            law: QtyLaw::InvQty06,
                            detail: "round_money HalfUp tie",
                        })?
                    } else {
                        q
                    }
                }
            },
            RoundingMode::HalfEven => match half_cmp {
                std::cmp::Ordering::Less => q,
                std::cmp::Ordering::Greater => q.checked_add(1).ok_or(QtyError::Overflow {
                    law: QtyLaw::InvQty06,
                    detail: "round_money HalfEven",
                })?,
                std::cmp::Ordering::Equal => {
                    if q.rem_euclid(2) == 0 {
                        q
                    } else {
                        q.checked_add(1).ok_or(QtyError::Overflow {
                            law: QtyLaw::InvQty06,
                            detail: "round_money HalfEven tie",
                        })?
                    }
                }
            },
        }
    };

    let rounded_minor = rounded_steps.checked_mul(g).ok_or(QtyError::Overflow {
        law: QtyLaw::InvQty06,
        detail: "round_money minor",
    })?;
    let money = Money::new(rounded_minor, ccy);
    let residual = exact.checked_sub(Rational::from_int(rounded_minor))?;
    let event = RoundingEvent {
        rule,
        exact,
        rounded: money.clone(),
        residual,
    };
    Ok((money, event))
}

/// Instantaneous failure frequency / hazard rate (`events per unit time`; §21.7, P1 ruling S1 G02-40).
///
/// Intentionally has NO `From`/`Into` conversion to [`Probability`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FailureFrequency {
    per_year: f64,
}

/// Alias matching §21.7 prose.
pub type HazardRate = FailureFrequency;

impl FailureFrequency {
    pub fn per_year(rate: f64) -> Result<Self, QtyError> {
        let rate = canonical_f64(rate, "FailureFrequency.per_year")?;
        if rate < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "FailureFrequency.per_year",
                detail: "hazard rate must be non-negative",
            });
        }
        Ok(Self { per_year: rate })
    }

    #[must_use]
    pub const fn value_per_year(self) -> f64 {
        self.per_year
    }
}

/// Dimensionless integrated hazard `H >= 0` paired with its stated horizon and at-risk condition (§21.7).
#[derive(Clone, Debug, PartialEq)]
pub struct IntegratedHazard {
    pub value: f64,
    pub horizon: (SimTimeNs, SimTimeNs),
    pub at_risk_condition: String,
}

impl IntegratedHazard {
    pub fn new(
        value: f64,
        horizon: (SimTimeNs, SimTimeNs),
        at_risk_condition: impl Into<String>,
    ) -> Result<Self, QtyError> {
        let value = canonical_f64(value, "IntegratedHazard.value")?;
        if value < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "IntegratedHazard.value",
                detail: "integrated hazard H must be non-negative",
            });
        }
        if horizon.1 <= horizon.0 {
            return Err(QtyError::InvalidDomain {
                field: "IntegratedHazard.horizon",
                detail: "horizon end must be strictly after start",
            });
        }
        let cond = at_risk_condition.into();
        if cond.trim().is_empty() {
            return Err(QtyError::InvalidDomain {
                field: "IntegratedHazard.at_risk_condition",
                detail: "at-risk condition must be non-empty",
            });
        }
        Ok(Self {
            value,
            horizon,
            at_risk_condition: cond,
        })
    }
}

/// Bounded event probability in `[0, 1]` (§21.7, FX-EDR-10).
///
/// Distinct from [`FailureFrequency`]; converting from a hazard requires an explicit
/// [`IntegratedHazard`] via [`Probability::from_integrated_hazard`], computing `1 - exp(-H)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probability(f64);

impl Probability {
    pub fn new(p: f64) -> Result<Self, QtyError> {
        let p = canonical_f64(p, "Probability")?;
        if !(0.0..=1.0).contains(&p) {
            return Err(QtyError::InvalidDomain {
                field: "Probability",
                detail: "probability must lie in [0.0, 1.0]",
            });
        }
        Ok(Self(p))
    }

    /// Exact survival-complement transform `P = 1 - exp(-H)` (FX-EDR-10: H=2 -> 0.8646647, H=4 -> 0.9816844).
    pub fn from_integrated_hazard(h: &IntegratedHazard) -> Result<Self, QtyError> {
        let p = 1.0 - fs_math::det::exp(-h.value);
        Self::new(p)
    }

    #[must_use]
    pub const fn value(self) -> f64 {
        self.0
    }
}
