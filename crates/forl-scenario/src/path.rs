//! What happened to one item in one episode, and for how long it was at risk (§25.6).

use forl_gym_contract::{
    AtRiskRule, C1Float, ChannelRef, Digest32, Encoder, HazardForm, HazardLawDecl, RepairRule,
    SimDurationNs, SimTimeNs, det,
};
use std::fmt;

/// A stretch of time at risk, with what the item was exposed to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub from: SimTimeNs,
    pub to: SimTimeNs,
    /// Only a law with weights reads them. What changes needs a span of its own.
    pub channels: Vec<(ChannelRef, C1Float)>,
}

/// One item in one episode under one arm. Before an episode the same record says what exposure is planned. Then it has no failures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watched {
    /// How long the item had been at risk since it was new, when watching began.
    pub age: SimDurationNs,
    /// In order. A last one without a failure at its end is censored there.
    pub spans: Vec<Span>,
    pub failures: Vec<SimTimeNs>,
    /// When somebody replaced the item before it failed.
    pub replaced: Vec<SimTimeNs>,
}

/// Why something is no path of a law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathError {
    /// Spans, failures or replacements that are empty, overlap or stand in no order.
    Order,
    /// The law counts all time as exposure, and this path has a gap.
    Gap,
    /// A failure while the item was not at risk.
    NotAtRisk,
    /// Exposure or a second failure after the failure that ends it.
    AfterTheEnd,
    /// The law stands on a channel that a span does not give.
    NoChannel,
    /// Exposure before the first rate of a table.
    BeforeTable,
    /// Exposure that is no whole number of years, or a year with two failures.
    Years,
    /// The plan of an exposure has failures.
    Planned,
    /// The law that the path was drawn by cannot give it.
    Impossible,
    /// A number that is too large.
    Overflow,
    /// More exposure than the plan that the least effective sample size was worked out for.
    BeyondPlan,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no path of this law: {self:?}")
    }
}

impl std::error::Error for PathError {}

/// `scale` · age^`shape` failures are expected up to an age. A constant rate has the shape 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Power {
    pub scale: f64,
    pub shape: f64,
}

impl Power {
    pub fn expected(self, from: f64, to: f64) -> f64 {
        self.scale * grown(self.shape, from, to)
    }

    pub fn rate(self, age: f64) -> f64 {
        if self.shape == 1.0 {
            self.scale
        } else {
            self.scale * self.shape * det::pow(age, self.shape - 1.0)
        }
    }

    /// At what age after `from` so many failures more are expected.
    pub fn age_at(self, from: f64, expected: f64) -> f64 {
        if self.shape == 1.0 {
            from + expected / self.scale
        } else {
            let power = det::pow(from, self.shape) + expected / self.scale;
            det::pow(power, 1.0 / self.shape)
        }
    }
}

/// to^shape − from^shape.
pub(crate) fn grown(shape: f64, from: f64, to: f64) -> f64 {
    if shape == 1.0 {
        to - from
    } else {
        det::pow(to, shape) - det::pow(from, shape)
    }
}

/// A part of a path in which each law is one [`Power`]. Ages are counted in the time that the laws' rates are for.
#[derive(Clone, Debug)]
pub(crate) struct Stretch {
    pub begins: SimTimeNs,
    pub ends: SimTimeNs,
    pub from: f64,
    pub to: f64,
    pub laws: [Power; 2],
    /// Somebody replaced the item just before.
    pub replaced: bool,
    /// The item failed at the end.
    pub failed: bool,
}

pub(crate) fn per(law: &HazardLawDecl) -> f64 {
    law.per().0 as f64
}

fn base(form: &HazardForm) -> &HazardForm {
    match form {
        HazardForm::Proportional { base, .. } => base,
        other => other,
    }
}

/// The form from `begins` on, without its channels.
pub(crate) fn power_at(form: &HazardForm, begins: SimTimeNs) -> Result<Power, PathError> {
    let constant = |rate: &C1Float| Power {
        scale: rate.value(),
        shape: 1.0,
    };
    match base(form) {
        HazardForm::Power { scale, shape } => Ok(Power {
            scale: scale.value(),
            shape: shape.value(),
        }),
        HazardForm::Table(rows) => {
            let row = rows.iter().rev().find(|(since, _)| *since <= begins);
            row.map(|(_, rate)| constant(rate))
                .ok_or(PathError::BeforeTable)
        }
        HazardForm::Constant { rate } | HazardForm::Chance { chance: rate } => Ok(constant(rate)),
        HazardForm::Proportional { .. } => unreachable!("no base has channels of its own"),
    }
}

/// By how much the channels raise the rate.
fn raised(form: &HazardForm, span: &Span) -> Result<f64, PathError> {
    let HazardForm::Proportional { weights, .. } = form else {
        return Ok(1.0);
    };
    let mut sum = 0.0;
    for (channel, weight) in weights {
        let found = span.channels.iter().find(|(name, _)| name == channel);
        sum += weight.value() * found.ok_or(PathError::NoChannel)?.1.value();
    }
    Ok(det::exp(sum))
}

impl Watched {
    /// An item that is new at `from` and at risk from then until `to`.
    pub fn new_item(from: SimTimeNs, to: SimTimeNs) -> Self {
        let channels = Vec::new();
        Self {
            age: SimDurationNs(0),
            spans: vec![Span { from, to, channels }],
            failures: Vec::new(),
            replaced: Vec::new(),
        }
    }

    fn check(&self, law: &HazardLawDecl) -> Result<(), PathError> {
        let rising = |times: &[SimTimeNs]| times.windows(2).all(|w| w[0] < w[1]);
        let (spans, last) = (&self.spans, self.failures.last());
        if self.age.0 < 0
            || spans.iter().any(|s| s.from >= s.to)
            || spans.windows(2).any(|w| w[0].to > w[1].from)
            || !rising(&self.failures)
            || !rising(&self.replaced)
        {
            return Err(PathError::Order);
        }
        if law.at_risk() == AtRiskRule::Always && spans.windows(2).any(|w| w[0].to != w[1].from) {
            return Err(PathError::Gap);
        }
        let at_risk = |t: &SimTimeNs| spans.iter().any(|s| s.from < *t && *t <= s.to);
        if !self.failures.iter().all(at_risk) {
            return Err(PathError::NotAtRisk);
        }
        if law.repair() == RepairRule::FirstFailure
            && last.is_some_and(|t| self.failures.len() > 1 || spans.last().unwrap().to != *t)
        {
            return Err(PathError::AfterTheEnd);
        }
        Ok(())
    }

    /// The path in parts, each with the numbers of both laws. They differ in their numbers only.
    pub(crate) fn stretches(&self, laws: [&HazardLawDecl; 2]) -> Result<Vec<Stretch>, PathError> {
        self.check(laws[0])?;
        let mut cuts: Vec<SimTimeNs> = self
            .failures
            .iter()
            .chain(&self.replaced)
            .copied()
            .collect();
        for law in laws {
            if let HazardForm::Table(rows) = base(law.form()) {
                cuts.extend(rows.iter().map(|(since, _)| *since));
            }
        }
        cuts.sort_unstable();
        cuts.dedup();
        let per = per(laws[0]);
        let mut replaced = self.replaced.iter().peekable();
        let (mut age, mut parts) = (self.age.0, Vec::new());
        for span in &self.spans {
            let inner = cuts.iter().filter(|t| span.from < **t && **t < span.to);
            let mut begins = span.from;
            for ends in inner.chain([&span.to]).copied() {
                let mut new = false;
                while replaced.next_if(|t| **t <= begins).is_some() {
                    (age, new) = (0, true);
                }
                let of = |law: &HazardLawDecl| {
                    let power = power_at(law.form(), begins)?;
                    let scale = power.scale * raised(law.form(), span)?;
                    Ok(Power { scale, ..power })
                };
                let older = age + (ends.0 - begins.0);
                let failed = self.failures.binary_search(&ends).is_ok();
                parts.push(Stretch {
                    begins,
                    ends,
                    from: age as f64 / per,
                    to: older as f64 / per,
                    laws: [of(laws[0])?, of(laws[1])?],
                    replaced: new,
                    failed,
                });
                let as_new = failed && laws[0].repair() == RepairRule::Renewal;
                age = if as_new { 0 } else { older };
                begins = ends;
            }
        }
        Ok(parts)
    }

    /// For a law that draws once a year: whether each year had a failure. A failure at a year's end belongs to that year.
    pub(crate) fn years(&self, law: &HazardLawDecl) -> Result<Vec<bool>, PathError> {
        self.check(law)?;
        let (year, mut years) = (law.per().0, Vec::new());
        for span in &self.spans {
            let length = span.to.0 - span.from.0;
            if length % year != 0 {
                return Err(PathError::Years);
            }
            for k in 0..length / year {
                let (from, to) = (span.from.0 + k * year, span.from.0 + (k + 1) * year);
                let within = self.failures.iter().filter(|t| from < t.0 && t.0 <= to);
                match within.count() {
                    count @ 0..=1 => years.push(count == 1),
                    _ => return Err(PathError::Years),
                }
            }
        }
        Ok(years)
    }

    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        let times = |out: &mut Encoder, times: &[SimTimeNs]| {
            out.field(&(times.len() as u64).to_le_bytes());
            times.iter().for_each(|t| {
                out.field(&t.0.to_le_bytes());
            });
        };
        out.field(&self.age.0.to_le_bytes());
        out.field(&(self.spans.len() as u64).to_le_bytes());
        for span in &self.spans {
            times(&mut out, &[span.from, span.to]);
            out.field(&(span.channels.len() as u64).to_le_bytes());
            for (name, value) in &span.channels {
                out.field(name.as_str().as_bytes());
                value.encode(&mut out);
            }
        }
        times(&mut out, &self.failures);
        times(&mut out, &self.replaced);
        Digest32::of("forl.scenario.path.v1", &out.into_bytes())
    }
}

/// How many failures a law expects on a planned exposure, if each were repaired and the item stayed as old as it is.
pub fn expected_failures(law: &HazardLawDecl, plan: &Watched) -> Result<f64, PathError> {
    let parts = plan.stretches([law, law])?;
    Ok(parts.iter().map(|s| s.laws[0].expected(s.from, s.to)).sum())
}
