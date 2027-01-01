//! The one likelihood ratio of §25.6: log w = Σ log(h/h′) over the failures + ∫ (h′ − h) dt over the time at risk.

use crate::name::HazardFamily;
use crate::path::{PathError, Power, Stretch, Watched, grown, power_at};
use forl_gym_contract::{HazardForm, HazardLawDecl, LawKind, RepairRule, SimTimeNs, det};
use std::fmt;

/// Why a stressed law cannot stand in for a natural one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TiltError {
    /// The two laws differ in more than their numbers: in kind, in the time of their rates, in what a repair does or in what counts as exposure.
    NotOneProcess,
    /// The ratio of the two rates would depend on the state of the item, which an agent can move (OPEN-GYM-06).
    StateDependent,
    /// The stressed law never gives something that the natural one can give.
    Support,
    /// Nothing here bounds the weights of this pair beforehand.
    NoBound,
    Path(PathError),
}

impl fmt::Display for TiltError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(error) => error.fmt(f),
            other => write!(f, "no such tilt: {other:?}"),
        }
    }
}

impl std::error::Error for TiltError {}

impl From<PathError> for TiltError {
    fn from(error: PathError) -> Self {
        Self::Path(error)
    }
}

/// One hazard family with the law that it has and the law that a stressed set draws it by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tilt {
    family: HazardFamily,
    target: HazardLawDecl,
    proposal: HazardLawDecl,
}

impl Tilt {
    pub fn new(
        family: HazardFamily,
        target: HazardLawDecl,
        proposal: HazardLawDecl,
    ) -> Result<Self, TiltError> {
        let like = |l: &HazardLawDecl| (l.kind(), l.per(), l.repair(), l.at_risk());
        if like(&target) != like(&proposal) {
            return Err(TiltError::NotOneProcess);
        }
        let weights = |law: &HazardLawDecl| match law.form() {
            HazardForm::Proportional { weights, .. } => weights.clone(),
            _ => Vec::new(),
        };
        if weights(&target) != weights(&proposal) {
            return Err(TiltError::StateDependent);
        }
        let covered = match (target.form(), proposal.form()) {
            (HazardForm::Chance { chance: p }, HazardForm::Chance { chance: q }) => {
                let (p, q) = (p.value(), q.value());
                (p == 0.0 || q > 0.0) && (p == 1.0 || q < 1.0)
            }
            (natural, stressed) => changes(natural).chain(changes(stressed)).all(|since| {
                let rate = |form| power_at(form, since).map_or(0.0, |power| power.scale);
                rate(natural) == 0.0 || rate(stressed) > 0.0
            }),
        };
        if !covered {
            return Err(TiltError::Support);
        }
        Ok(Self {
            family,
            target,
            proposal,
        })
    }

    pub const fn family(&self) -> &HazardFamily {
        &self.family
    }

    /// The law that the world has.
    pub const fn target(&self) -> &HazardLawDecl {
        &self.target
    }

    /// The law that the stressed set draws by.
    pub const fn proposal(&self) -> &HazardLawDecl {
        &self.proposal
    }

    fn chances(&self) -> Option<[f64; 2]> {
        match (self.target.form(), self.proposal.form()) {
            (HazardForm::Chance { chance: p }, HazardForm::Chance { chance: q }) => {
                Some([p.value(), q.value()])
            }
            _ => None,
        }
    }

    fn stretches(&self, path: &Watched) -> Result<Vec<Stretch>, PathError> {
        path.stretches([&self.target, &self.proposal])
    }

    /// The logarithm of the weight of a path that the stressed law gave. A path that the natural law cannot give has −∞, a weight of nothing.
    pub fn log_weight(&self, path: &Watched) -> Result<f64, PathError> {
        let ratio = |natural: f64, stressed: f64| {
            if stressed == 0.0 {
                Err(PathError::Impossible)
            } else if natural == 0.0 {
                Ok(f64::NEG_INFINITY)
            } else {
                Ok(det::ln(natural / stressed))
            }
        };
        let mut sum = 0.0;
        if let Some([p, q]) = self.chances() {
            for failed in path.years(&self.target)? {
                sum += if failed {
                    ratio(p, q)?
                } else {
                    ratio(1.0 - p, 1.0 - q)?
                };
            }
        } else {
            for s in self.stretches(path)? {
                let [natural, stressed] = s.laws;
                sum += stressed.expected(s.from, s.to) - natural.expected(s.from, s.to);
                if s.failed {
                    sum += ratio(natural.rate(s.to), stressed.rate(s.to))?;
                }
            }
        }
        if sum.is_nan() || sum == f64::INFINITY {
            return Err(PathError::Overflow);
        }
        Ok(sum)
    }

    /// The mean of w² under the stressed law, for a planned exposure: exact where §25.6's laws have a closed form, otherwise never less than it is. It grows
    /// with the exposure, so a plan with the longest exposure that any arm can have bounds all of them. It is infinite if the weights have no variance.
    pub fn second_moment(&self, plan: &Watched) -> Result<f64, TiltError> {
        if !plan.failures.is_empty() {
            return Err(PathError::Planned.into());
        }
        if let Some([p, q]) = self.chances() {
            let part = |natural: f64, stressed: f64| {
                if natural == 0.0 {
                    0.0
                } else {
                    natural * natural / stressed
                }
            };
            let a_year = part(p, q) + part(1.0 - p, 1.0 - q);
            let years = plan.years(&self.target)?.len();
            return Ok((0..years).fold(1.0, |all, _| all * a_year));
        }
        let parts = self.stretches(plan)?;
        // If every failure is repaired and the clock goes on, this is the mean. Stopping at the first failure can only make it smaller.
        let repaired = det::exp(parts.iter().map(excess).sum());
        let one_shape = |s: &Stretch| s.laws[0].shape == s.laws[1].shape;
        let constant = |s: &Stretch| s.laws.iter().all(|law| law.shape == 1.0);
        match self.target.repair() {
            RepairRule::FirstFailure if parts.iter().all(one_shape) => Ok(until_first(&parts)),
            RepairRule::FirstFailure | RepairRule::MinimalRepair => Ok(repaired),
            // An item that does not age is the same after a renewal.
            RepairRule::Renewal if parts.iter().all(constant) => Ok(repaired),
            RepairRule::Renewal => lives(&parts),
        }
    }

    /// The least effective sample size for each episode that can be expected before one is run. It certifies nothing (§38.6).
    pub fn ess_ex_ante(&self, plan: &Watched) -> Result<f64, TiltError> {
        Ok(1.0 / self.second_moment(plan)?)
    }

    /// Whether what happened stayed within the exposure that [`second_moment`](Self::second_moment) was asked for.
    pub(crate) fn within(&self, path: &Watched, plan: &Watched) -> Result<bool, PathError> {
        const ROUNDING: f64 = 1.0 + 1e-9;
        if self.target.kind() == LawKind::BernoulliYear {
            return Ok(path.years(&self.target)?.len() <= plan.years(&self.target)?.len());
        }
        let (real, planned) = (self.stretches(path)?, self.stretches(plan)?);
        let constant = |s: &Stretch| s.laws.iter().all(|law| law.shape == 1.0);
        if self.target.repair() != RepairRule::Renewal || planned.iter().all(constant) {
            let sum = |parts: &[Stretch]| parts.iter().map(excess).sum::<f64>();
            return Ok(path.age == plan.age && sum(&real) <= sum(&planned) * ROUNDING);
        }
        let time = |w: &Watched| w.spans.iter().map(|s| s.to.0 - s.from.0).sum::<i64>();
        Ok(path.age == plan.age
            && path.replaced == plan.replaced
            && time(path) <= time(plan)
            && real.iter().all(|s| s.laws == planned[0].laws))
    }
}

/// When a form's numbers change.
fn changes(form: &HazardForm) -> Box<dyn Iterator<Item = SimTimeNs> + '_> {
    match form {
        HazardForm::Table(rows) => Box::new(rows.iter().map(|(since, _)| *since)),
        HazardForm::Proportional { base, .. } => changes(base),
        _ => Box::new([SimTimeNs(i64::MAX)].into_iter()),
    }
}

/// ∫ (h − h′)²/h′ dt over a stretch.
fn excess(s: &Stretch) -> f64 {
    let [natural, stressed] = s.laws;
    if stressed.scale == 0.0 {
        return 0.0;
    }
    if natural.shape == stressed.shape {
        let less = natural.scale - stressed.scale;
        return less * less / stressed.scale * grown(natural.shape, s.from, s.to);
    }
    // h²/h′ goes with age^(power − 1).
    let power = 2.0 * natural.shape - stressed.shape;
    let (top, below) = (
        natural.scale * natural.shape,
        stressed.scale * stressed.shape,
    );
    let squares = if power > 0.0 {
        grown(power, s.from, s.to) / power
    } else if s.from == 0.0 {
        f64::INFINITY
    } else if power == 0.0 {
        det::ln(s.to / s.from)
    } else {
        (det::pow(s.to, power) - det::pow(s.from, power)) / power
    };
    let squares = if top == 0.0 {
        0.0
    } else {
        top * top / below * squares
    };
    squares - 2.0 * natural.expected(s.from, s.to) + stressed.expected(s.from, s.to)
}

/// h²/h′ and h′ − 2h for one unit of age^shape.
fn rates([natural, stressed]: [Power; 2]) -> [f64; 2] {
    if stressed.scale == 0.0 {
        return [0.0, 0.0];
    }
    let squares = natural.scale * natural.scale / stressed.scale;
    [squares, stressed.scale - 2.0 * natural.scale]
}

/// ∫ e^(rate · u) du from 0 to `length`.
fn integral(rate: f64, length: f64) -> f64 {
    if rate == 0.0 {
        length
    } else {
        det::expm1(rate * length) / rate
    }
}

/// The mean of w² up to the first failure. Without one until an age it has grown by e^∫(h′ − 2h), and a failure then adds h²/h′ of it.
fn until_first(parts: &[Stretch]) -> f64 {
    let (mut mean, mut quiet) = (0.0, 1.0);
    for s in parts {
        let [squares, rate] = rates(s.laws);
        let length = grown(s.laws[0].shape, s.from, s.to);
        mean += quiet * squares * integral(rate, length);
        quiet *= det::exp(rate * length);
    }
    mean + quiet
}

/// The mean of w² where each failure begins a new life, never less than it is. With M for what is still to come, M(T) = quiet(T) + ∫ h²/h′ · quiet(x) · M(T − x) dx.
/// M grows with T, so each of the steps takes M at the step's beginning.
fn lives(parts: &[Stretch]) -> Result<f64, TiltError> {
    const STEPS: usize = 1000;
    let first = &parts[0];
    let [natural, stressed] = first.laws;
    if natural.shape != stressed.shape || parts.iter().any(|s| s.laws != first.laws) {
        return Err(TiltError::NoBound);
    }
    let [squares, rate] = rates(first.laws);
    let mut all = 1.0;
    let mut from = 0;
    while from < parts.len() {
        // From one planned replacement to the next. Time that is no exposure does not age the item.
        let next = parts[from + 1..].iter().position(|s| s.replaced);
        let until = next.map_or(parts.len(), |n| from + 1 + n);
        let run = &parts[from..until];
        let step = run.iter().map(|s| s.to - s.from).sum::<f64>() / STEPS as f64;
        let begun = |age: f64| {
            let since = |i: usize| grown(natural.shape, age, age + step * i as f64);
            let quiet: Vec<f64> = (0..=STEPS).map(|i| det::exp(rate * since(i))).collect();
            let fails: Vec<f64> = (0..STEPS)
                .map(|i| squares * quiet[i] * integral(rate, since(i + 1) - since(i)))
                .collect();
            (quiet, fails)
        };
        let (quiet, fails) = begun(0.0);
        if fails[0] >= 1.0 {
            return Err(TiltError::NoBound);
        }
        let mut new = vec![1.0];
        for j in 1..=STEPS {
            let later: f64 = (1..j).map(|i| fails[i] * new[j - i]).sum();
            new.push((quiet[j] + later) / (1.0 - fails[0]));
        }
        let (quiet, fails) = begun(run[0].from);
        let later: f64 = (0..STEPS).map(|i| fails[i] * new[STEPS - i]).sum();
        all *= quiet[STEPS] + later;
        from = until;
    }
    Ok(all)
}
