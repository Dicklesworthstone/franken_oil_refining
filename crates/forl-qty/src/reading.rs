//! Volumes that a meter has read, and how readings of one basis combine (plan §57.4, INV-QTY-01; EDR C07; BD-043.2).
//!
//! A meter is a method and never a unit: a turbine's net barrel and a Coriolis meter's are the same barrel, and nothing
//! here converts one into the other. What differs is the error. Each reading declares two standard deviations: `random`,
//! which is new with every reading, and `bias`, which stays the same for all readings of one [`BiasGroupId`]. The biases
//! of two groups, and of readings without a group, are independent of each other.

use crate::exact::{Amount, MicroBblUnit};
use crate::unit::{BasisTag, BiasGroupId, ClaimRef, QtyError, QtyLaw, UncertaintyRef};
use crate::volume::VolumeBasis;
use std::collections::BTreeMap;

/// Meter class — a measurement method, NEVER a unit (§57.4, §57.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeterClass {
    Strapped,
    Atg,
    Coriolis,
    Turbine,
    Ultrasonic,
    Orifice,
    Inferred,
}

/// How a volume was measured (§57.4). It stands beside the [`VolumeBasis`] and never in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasurementMethod {
    pub meter: MeterClass,
    pub calibration: Option<ClaimRef>,
    pub bias_group: Option<BiasGroupId>,
}

/// The two standard deviations of a reading, and the record that they come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeterError {
    pub random: Amount<MicroBblUnit>,
    pub bias: Amount<MicroBblUnit>,
    pub source: UncertaintyRef,
}

/// One volume read by one meter (§57.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeReading {
    amount: Amount<MicroBblUnit>,
    basis: VolumeBasis,
    method: MeasurementMethod,
    error: MeterError,
}

/// Volumes and errors below this many micro-barrels (nine billion barrels) are exact in an `f64`.
const EXACT: i128 = 1 << 53;

fn exact(amount: i128) -> Result<f64, QtyError> {
    if amount.abs() > EXACT {
        return Err(QtyError::Overflow {
            law: QtyLaw::InvQty06,
            detail: "a volume beyond 2^53 micro-barrels in an uncertainty",
        });
    }
    Ok(amount as f64)
}

fn square(value: f64) -> f64 {
    value * value
}

impl VolumeReading {
    /// Refuses a volume that no meter reads (`IdealVol60`, INV-QTY-02), a negative deviation, and a reading without any
    /// random error: two of those could contradict each other and leave no weight to settle it by.
    pub fn new(
        amount: Amount<MicroBblUnit>,
        basis: VolumeBasis,
        method: MeasurementMethod,
        error: MeterError,
    ) -> Result<Self, QtyError> {
        basis.require_conserved_account()?;
        if error.random.value() <= 0 || error.bias.value() < 0 {
            return Err(QtyError::InvalidDomain {
                field: "MeterError",
                detail: "a reading has a random error, and no deviation is negative",
            });
        }
        for part in [amount, error.random, error.bias] {
            exact(part.value())?;
        }
        Ok(Self {
            amount,
            basis,
            method,
            error,
        })
    }

    #[must_use]
    pub const fn amount(&self) -> Amount<MicroBblUnit> {
        self.amount
    }

    #[must_use]
    pub const fn basis(&self) -> &VolumeBasis {
        &self.basis
    }

    #[must_use]
    pub const fn method(&self) -> &MeasurementMethod {
        &self.method
    }

    #[must_use]
    pub const fn error(&self) -> &MeterError {
        &self.error
    }

    fn random(&self) -> f64 {
        self.error.random.value() as f64
    }

    fn bias(&self) -> f64 {
        self.error.bias.value() as f64
    }

    fn variance(&self) -> f64 {
        square(self.random()) + square(self.bias())
    }

    fn like(&self, other: &Self) -> Result<(), QtyError> {
        self.basis.require_same(&other.basis, "two readings")
    }
}

/// One volume settled from two readings of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Reconciled {
    pub amount: Amount<MicroBblUnit>,
    pub basis: VolumeBasis,
    /// Standard deviation of `amount`, in micro-barrels.
    pub sigma: f64,
    /// What each reading counts for, in the order in which they were given. Neither is negative, and they add up to one.
    pub weights: [f64; 2],
    /// How far the readings lie apart, in standard deviations of their difference. Nothing is hidden in the result: a
    /// gap of more than about three says that a meter or its declared error is wrong.
    pub gap: f64,
}

/// Settle two readings of the SAME volume by the weights with the least variance.
///
/// With one bias group the biases are fully correlated, so the shared bias does not average out. If the formula gives the
/// reading with the larger bias a negative weight, that reading counts for nothing. The settled volume would otherwise
/// lie outside both readings (Peelle's puzzle), and far outside when the two biases are nearly alike.
pub fn reconcile(one: &VolumeReading, two: &VolumeReading) -> Result<Reconciled, QtyError> {
    one.like(two)?;
    // The smaller one first, so that the order of the two decides nothing, not even a rounding.
    let rank = |r: &VolumeReading| (r.amount, r.error.random, r.error.bias);
    let swap = rank(one) > rank(two);
    let (low, high) = if swap { (two, one) } else { (one, two) };
    let gap = exact(high.amount.checked_sub(low.amount)?.value())?;
    let shared = low.method.bias_group.is_some() && low.method.bias_group == high.method.bias_group;
    let (random_low, random_high) = (square(low.random()), square(high.random()));
    let (bias_low, bias_high) = (square(low.bias()), square(high.bias()));
    let (v_low, v_high) = (random_low + bias_low, random_high + bias_high);
    // The variance of the difference, that of the lower reading less the covariance, and v_low * v_high less the square
    // of the covariance. A bias far above the random errors would cancel to nothing in differences of such large
    // numbers, so these are multiplied out.
    let (of_difference, low_alone, product) = if shared {
        let apart = low.bias() - high.bias();
        (
            random_low + random_high + square(apart),
            random_low + low.bias() * apart,
            random_low * random_high + random_low * bias_high + random_high * bias_low,
        )
    } else {
        (v_low + v_high, v_low, v_low * v_high)
    };
    let weight = low_alone / of_difference;
    let (weight, variance) = if weight <= 0.0 {
        (0.0, v_low)
    } else if weight >= 1.0 {
        (1.0, v_high)
    } else {
        (weight, product / of_difference)
    };
    let step = (weight * gap).round_ties_even() as i128;
    let weights = if swap {
        [weight, 1.0 - weight]
    } else {
        [1.0 - weight, weight]
    };
    Ok(Reconciled {
        amount: low.amount.checked_add(Amount::new(step))?,
        basis: one.basis.clone(),
        sigma: variance.sqrt(),
        weights,
        gap: gap / of_difference.sqrt(),
    })
}

/// Several volumes added up, each read once.
#[derive(Clone, Debug, PartialEq)]
pub struct MeteredTotal {
    pub amount: Amount<MicroBblUnit>,
    pub basis: VolumeBasis,
    /// Standard deviation of `amount`, in micro-barrels.
    pub sigma: f64,
}

/// Add up readings of DIFFERENT volumes on one basis. Random errors average out, and the bias of a group does not: over
/// its readings it adds up in full.
pub fn metered_total(readings: &[VolumeReading]) -> Result<MeteredTotal, QtyError> {
    let Some((first, others)) = readings.split_first() else {
        return Err(QtyError::InvalidDomain {
            field: "readings",
            detail: "nothing to add up",
        });
    };
    let mut amount = first.amount;
    for other in others {
        first.like(other)?;
        amount = amount.checked_add(other.amount)?;
    }
    let mut groups: BTreeMap<&BiasGroupId, f64> = BTreeMap::new();
    let mut variance = 0.0;
    for reading in readings {
        match &reading.method.bias_group {
            Some(group) => {
                variance += square(reading.random());
                *groups.entry(group).or_default() += reading.bias();
            }
            None => variance += reading.variance(),
        }
    }
    for bias in groups.values() {
        variance += square(*bias);
    }
    Ok(MeteredTotal {
        amount,
        basis: first.basis.clone(),
        sigma: variance.sqrt(),
    })
}
