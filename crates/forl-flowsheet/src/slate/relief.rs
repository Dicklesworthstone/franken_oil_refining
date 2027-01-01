//! Counterfactual crude-slate economics (§13.10, §18.8, BD-122).
//!
//! Both assays face the same prices, plant limits and registered physical
//! increments. Each arm solves the original problem and the relaxed problem
//! independently, including a strictly slack control. Only differences of
//! period contributions are comparable across resources. These are exact
//! finite-menu results, without extrapolation to unlisted operating points.

use super::{Limits, Loads, PlanError, Resource, RouteBook, SlatePlan, encode_loads};
use crate::network::{Digest32, Encoder, WorkMeter};
use forl_unitops::slate::CrudeParcel;
use std::collections::BTreeSet;

pub type Inputs<'a> = (&'a CrudeParcel, &'a RouteBook);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    SulfurChain,
    BottomsOutlet,
}

impl Resource {
    pub fn group(self) -> Group {
        match self {
            Self::HydrogenNmol | Self::SulfurNmol | Self::AmineNmol => Group::SulfurChain,
            Self::CokerFeedFg | Self::FuelOilFg | Self::FccFeedFg => Group::BottomsOutlet,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum ReliefError {
    InvalidVector(Group),
    InvalidScale,
    IncomparableSlates,
    Plan(PlanError),
    NegativeGain,
    SlackControl,
    ScaleDependence(Resource),
}

impl From<PlanError> for ReliefError {
    fn from(error: PlanError) -> Self {
        Self::Plan(error)
    }
}

/// Site, baseline and both non-overlapping vectors are fixed together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReliefStudy {
    limits: Limits,
    sulfur: Loads,
    bottoms: Loads,
    digest: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pair {
    pub base: SlatePlan,
    pub relieved: SlatePlan,
    /// Tight rows in the registered vector at the selected baseline.
    pub binding: BTreeSet<Resource>,
    pub gain_micro_usd: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReliefComparison {
    pub light: Pair,
    pub heavy: Pair,
    pub slack_light: Pair,
    pub slack_heavy: Pair,
}

impl ReliefComparison {
    pub fn supports_swap(&self) -> bool {
        self.heavy.gain_micro_usd > self.light.gain_micro_usd
            && !self.heavy.binding.is_empty()
            && self.slack_light.gain_micro_usd == 0
            && self.slack_heavy.gain_micro_usd == 0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StudyResult {
    pub study: Digest32,
    pub sulfur: ReliefComparison,
    pub bottoms: ReliefComparison,
}

impl StudyResult {
    /// The two measured increases and binding witnesses are independent.
    /// This diagnostic never grants a qualification or a release.
    pub fn supports_swap(&self) -> bool {
        self.sulfur.supports_swap() && self.bottoms.supports_swap()
    }
}

fn raised(limits: &Limits, increment: &Loads) -> Result<Limits, ReliefError> {
    let mut extra = limits.clone();
    for (&row, &delta) in increment {
        let amount = extra
            .capacity
            .get_mut(&row)
            .ok_or(PlanError::MissingCapacity(row))?;
        *amount = amount.checked_add(delta).ok_or(PlanError::Overflow)?;
    }
    Ok(extra)
}

fn pair(
    (parcel, book): Inputs<'_>,
    limits: &Limits,
    increment: &Loads,
    meter: &mut dyn WorkMeter,
) -> Result<Pair, ReliefError> {
    let extra = raised(limits, increment)?;
    let base = book.solve(limits, meter)?;
    let slack = book.check(parcel, limits, &base)?;
    let relieved = book.solve(&extra, meter)?;
    book.check(parcel, &extra, &relieved)?;
    // A zero limit on a resource no route can use cannot be a witness.
    let binding = increment
        .keys()
        .copied()
        .filter(|row| {
            slack[row] == 0
                && book
                    .blocks()
                    .iter()
                    .flatten()
                    .any(|route| route.loads.get(row).is_some_and(|&x| x > 0))
        })
        .collect();
    let gain_micro_usd = relieved
        .value_micro_usd
        .checked_sub(base.value_micro_usd)
        .ok_or(PlanError::Overflow)?;
    if gain_micro_usd < 0 {
        return Err(ReliefError::NegativeGain);
    }
    Ok(Pair {
        base,
        relieved,
        binding,
        gain_micro_usd,
    })
}

impl ReliefStudy {
    pub fn new(limits: Limits, sulfur: Loads, bottoms: Loads) -> Result<Self, ReliefError> {
        if limits.capacity.values().any(|&x| x < 0) {
            return Err(PlanError::InvalidLimits.into());
        }
        let mut e = Encoder::new();
        e.field(limits.digest().as_bytes());
        for (group, vector) in [
            (Group::SulfurChain, &sulfur),
            (Group::BottomsOutlet, &bottoms),
        ] {
            if vector.is_empty() {
                return Err(ReliefError::InvalidVector(group));
            }
            for (&key, &delta) in vector {
                if key.group() != group || delta <= 0 {
                    return Err(ReliefError::InvalidVector(group));
                }
                let &current = limits
                    .capacity
                    .get(&key)
                    .ok_or(PlanError::MissingCapacity(key))?;
                current.checked_add(delta).ok_or(PlanError::Overflow)?;
            }
            encode_loads(&mut e, vector);
        }
        Ok(Self {
            limits,
            sulfur,
            bottoms,
            digest: Digest32::of("forl.slate.relief-study.v1", &e.into_bytes()),
        })
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn limits(&self) -> &Limits {
        &self.limits
    }
    /// Reconstruct the exact limits needed to settle a selected relief plan.
    pub fn relieved_limits(&self, group: Group) -> Result<Limits, ReliefError> {
        raised(&self.limits, self.increment(group))
    }
    pub fn increment(&self, group: Group) -> &Loads {
        match group {
            Group::SulfurChain => &self.sulfur,
            Group::BottomsOutlet => &self.bottoms,
        }
    }

    /// Relax every row strictly above its largest possible use on either
    /// slate. Summing each block's maximum is safe even with competing routes.
    fn slack_limits(&self, books: [&RouteBook; 2]) -> Result<Limits, ReliefError> {
        let mut slack = self.limits.clone();
        for (row, amount) in &mut slack.capacity {
            for book in books {
                let mut total = 1i128;
                for block in book.blocks() {
                    let largest = block
                        .iter()
                        .filter_map(|r| r.loads.get(row))
                        .max()
                        .copied()
                        .unwrap_or(0);
                    total = total.checked_add(largest).ok_or(PlanError::Overflow)?;
                }
                *amount = (*amount).max(total);
            }
        }
        Ok(slack)
    }

    /// Sixteen fresh optimizations. A stop or failed control returns no
    /// partial comparison. The caller declares the order of the two grades.
    pub fn compare(
        &self,
        light: Inputs<'_>,
        heavy: Inputs<'_>,
        meter: &mut dyn WorkMeter,
    ) -> Result<StudyResult, ReliefError> {
        for (parcel, book) in [light, heavy] {
            if parcel.digest() != book.parcel() {
                return Err(PlanError::StaleParcel.into());
            }
        }
        if light.1.revision() == heavy.1.revision()
            || light.1.prices() != heavy.1.prices()
            || light.1.blocks().len() != heavy.1.blocks().len()
            || light.0.lane() != heavy.0.lane()
            || light.0.cutoff_c() != heavy.0.cutoff_c()
        {
            return Err(ReliefError::IncomparableSlates);
        }
        let slack = self.slack_limits([light.1, heavy.1])?;
        let mut arm = |vector: &Loads| -> Result<ReliefComparison, ReliefError> {
            let comparison = ReliefComparison {
                light: pair(light, &self.limits, vector, meter)?,
                heavy: pair(heavy, &self.limits, vector, meter)?,
                slack_light: pair(light, &slack, vector, meter)?,
                slack_heavy: pair(heavy, &slack, vector, meter)?,
            };
            for control in [&comparison.slack_light, &comparison.slack_heavy] {
                if control.gain_micro_usd != 0
                    || !control.binding.is_empty()
                    || control.base.choices != control.relieved.choices
                {
                    return Err(ReliefError::SlackControl);
                }
            }
            Ok(comparison)
        };
        Ok(StudyResult {
            study: self.digest,
            sulfur: arm(&self.sulfur)?,
            bottoms: arm(&self.bottoms)?,
        })
    }

    /// Re-express one entire row (coefficients, capacities and increments)
    /// in finer units. Solve both representations from scratch and compare
    /// all selections, objective values and binding witnesses. Scaled inputs
    /// stay private so their numbers cannot escape as physical measurements.
    pub fn check_scale(
        &self,
        light: Inputs<'_>,
        heavy: Inputs<'_>,
        row: Resource,
        multiplier: i128,
        meter: &mut dyn WorkMeter,
    ) -> Result<(), ReliefError> {
        if multiplier <= 1 || !self.limits.capacity.contains_key(&row) {
            return Err(ReliefError::InvalidScale);
        }
        let multiply = |loads: &mut Loads| -> Result<(), PlanError> {
            if let Some(n) = loads.get_mut(&row) {
                *n = n.checked_mul(multiplier).ok_or(PlanError::Overflow)?;
            }
            Ok(())
        };
        let convert = |(parcel, book): Inputs<'_>| -> Result<RouteBook, PlanError> {
            let mut blocks = book.blocks().to_vec();
            for route in blocks.iter_mut().flatten() {
                multiply(&mut route.loads)?;
            }
            RouteBook::new(parcel, book.prices(), blocks)
        };
        let mut limits = self.limits.clone();
        let mut sulfur = self.sulfur.clone();
        let mut bottoms = self.bottoms.clone();
        multiply(&mut limits.capacity)?;
        multiply(&mut sulfur)?;
        multiply(&mut bottoms)?;
        let scaled = Self::new(limits, sulfur, bottoms)?;
        let original = self.compare(light, heavy, meter)?;
        let changed = scaled.compare(
            (light.0, &convert(light)?),
            (heavy.0, &convert(heavy)?),
            meter,
        )?;
        for (a, b) in [
            (&original.sulfur, &changed.sulfur),
            (&original.bottoms, &changed.bottoms),
        ] {
            for (left, right) in [
                (&a.light, &b.light),
                (&a.heavy, &b.heavy),
                (&a.slack_light, &b.slack_light),
                (&a.slack_heavy, &b.slack_heavy),
            ] {
                if left.gain_micro_usd != right.gain_micro_usd || left.binding != right.binding {
                    return Err(ReliefError::ScaleDependence(row));
                }
                for (x, y) in [(&left.base, &right.base), (&left.relieved, &right.relieved)] {
                    let mut used = x.used.clone();
                    multiply(&mut used)?;
                    if x.choices != y.choices
                        || x.value_micro_usd != y.value_micro_usd
                        || used != y.used
                    {
                        return Err(ReliefError::ScaleDependence(row));
                    }
                }
            }
        }
        Ok(())
    }
}
