//! What a set of episodes says, and the receipt of every weighted estimate (§38.6).

use crate::error::ScenarioError;
use crate::name::HazardFamily;
use crate::path::{PathError, Watched};
use crate::sets::{Family, ScenarioSet};
use crate::tilt::Tilt;
use forl_gym_contract::{
    AtRiskRule, C1Float, Digest32, Encoder, LawKind, LawRef, RepairRule, ScenarioRef, WorkMeter,
    WorkUnits, det,
};
use std::ops::Deref;

/// Below this effective sample size for each episode, nothing is said of natural frequency (§25.6).
pub const LEAST_ESS: f64 = 0.2;
/// So many standard errors the mean weight may be away from 1.
pub const NORMALIZED: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportDecl {
    /// What the natural law can give, the stressed law can give too. [`Tilt::new`] refuses anything else.
    Covered,
}

/// What ends or restarts the clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CensoringDecl {
    pub repair: RepairRule,
    pub at_risk: AtRiskRule,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstimatorChoice {
    /// The mean of w · Y. No weight is capped.
    WeightedMean,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarianceMethod {
    /// From the spread of w · Y over episodes that do not depend on one another.
    IndependentEpisodes,
}

/// How much of Σ|w · Y| one episode may carry, and how much the heaviest one did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TailDecl {
    pub allowed: C1Float,
    pub heaviest: C1Float,
}

/// Which weights a comparison of two arms uses.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum ArmWeightRelation {
    /// Each arm has its own.
    #[default]
    ArmSpecific,
    /// One weight for both, because no policy moves the tilted process. `test` comes from [`common_measure`].
    CommonMeasure {
        exogenous_process: HazardFamily,
        test: Digest32,
    },
}

/// The record of a [`SamplingLawReceipt`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SamplingLaw {
    pub target: LawRef,
    pub proposal: LawRef,
    pub law_kind: LawKind,
    pub path_support: SupportDecl,
    pub stopping_censoring: CensoringDecl,
    pub arm_weight_relation: ArmWeightRelation,
    pub estimator: EstimatorChoice,
    pub variance_method: VarianceMethod,
    /// For each episode, from the laws and the planned exposure. Never more than the true one.
    pub ess_ex_ante: C1Float,
    /// For each episode, from the weights that came out. A sample that missed the heavy ones looks healthy.
    pub ess_ex_post: C1Float,
    pub tail_conditions: TailDecl,
    /// The episodes that it is for, with their weights and outcomes.
    pub sample: Digest32,
}

/// What a weighted estimate stands on. Only [`Sample::estimate`] makes one:
///
/// ```compile_fail,E0423
/// fn planted(law: forl_scenario::SamplingLaw) -> forl_scenario::SamplingLawReceipt {
///     forl_scenario::SamplingLawReceipt(law)
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SamplingLawReceipt(SamplingLaw);

impl Deref for SamplingLawReceipt {
    type Target = SamplingLaw;

    fn deref(&self) -> &SamplingLaw {
        &self.0
    }
}

impl SamplingLawReceipt {
    pub fn digest(&self) -> Digest32 {
        let law = &self.0;
        let mut out = Encoder::new();
        out.field(law.target.0.as_bytes());
        out.field(law.proposal.0.as_bytes());
        for words in [
            format!("{:?}", law.law_kind),
            format!("{:?}", law.path_support),
            format!("{:?}", law.stopping_censoring),
            format!("{:?}", law.arm_weight_relation),
            format!("{:?}", law.estimator),
            format!("{:?}", law.variance_method),
        ] {
            out.field(words.as_bytes());
        }
        law.ess_ex_ante.encode(&mut out);
        law.ess_ex_post.encode(&mut out);
        law.tail_conditions.allowed.encode(&mut out);
        law.tail_conditions.heaviest.encode(&mut out);
        out.field(law.sample.as_bytes());
        Digest32::of("forl.scenario.sampling_law.v1", &out.into_bytes())
    }
}

/// A mean with the standard error of independent episodes. Nobody has shown yet how often an interval from it holds the truth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mean {
    pub mean: f64,
    pub standard_error: f64,
}

fn mean(values: impl Iterator<Item = f64> + Clone) -> Mean {
    let n = values.clone().count() as f64;
    let mean = values.clone().sum::<f64>() / n;
    let squares: f64 = values.map(|x| (x - mean) * (x - mean)).sum();
    Mean {
        mean,
        standard_error: det::sqrt(squares / (n - 1.0) / n),
    }
}

/// Why a weighted mean is no estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// One episode, or outcomes without any spread. The sample cannot say how wrong it is.
    NoSpread,
    /// The mean weight is not 1 within [`NORMALIZED`] standard errors.
    Normalization,
    /// One episode carries more than the declared share.
    HeavyTail,
}

/// What may be said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reading {
    /// Of worlds as often as they occur.
    Natural(Mean),
    /// The weights leave less than [`LEAST_ESS`]. The mean is that of the stressed law named here and of nothing else.
    OnlyUnderStress {
        law: LawRef,
        mean: Mean,
    },
    Indeterminate(Doubt),
}

#[derive(Clone, Debug)]
struct Episode {
    path: Digest32,
    log_weight: f64,
    outcome: f64,
}

/// The episodes of a stressed set, each with the exact weight of its own path.
#[derive(Clone, Debug)]
pub struct Sample {
    set: ScenarioRef,
    tilt: Tilt,
    paths: Vec<Watched>,
    episodes: Vec<Episode>,
}

impl Sample {
    /// Each episode costs the budget one unit and one for each failure in it.
    pub fn weigh(
        set: &ScenarioSet,
        episodes: Vec<(Watched, f64)>,
        meter: &mut impl WorkMeter,
    ) -> Result<Self, ScenarioError> {
        let Family::Stressed(tilt) = set.family() else {
            return Err(ScenarioError::WrongFamily);
        };
        if episodes.is_empty() || episodes.iter().any(|(_, outcome)| !outcome.is_finite()) {
            return Err(ScenarioError::Outcomes);
        }
        let (mut paths, mut weighed) = (Vec::new(), Vec::new());
        for (path, outcome) in episodes {
            let units = WorkUnits(1 + path.failures.len() as u64);
            meter.charge(units).map_err(ScenarioError::Stopped)?;
            let log_weight = tilt.log_weight(&path)?;
            if !det::exp(log_weight).is_finite() {
                return Err(PathError::Overflow.into());
            }
            weighed.push(Episode {
                path: path.digest(),
                log_weight,
                outcome,
            });
            paths.push(path);
        }
        Ok(Self {
            set: set.reference(),
            tilt: (**tilt).clone(),
            paths,
            episodes: weighed,
        })
    }

    pub fn log_weights(&self) -> impl Iterator<Item = f64> + Clone {
        self.episodes.iter().map(|e| e.log_weight)
    }

    fn weights(&self) -> impl Iterator<Item = f64> + Clone {
        self.log_weights().map(det::exp)
    }

    fn outcomes(&self) -> impl Iterator<Item = f64> + Clone {
        self.episodes.iter().map(|e| e.outcome)
    }

    fn weighted(&self) -> impl Iterator<Item = f64> + Clone {
        self.weights().zip(self.outcomes()).map(|(w, y)| w * y)
    }

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.set.0.as_bytes());
        for episode in &self.episodes {
            out.field(episode.path.as_bytes());
            C1Float::new(episode.log_weight).encode(&mut out);
            C1Float::new(episode.outcome).encode(&mut out);
        }
        Digest32::of("forl.scenario.sample.v1", &out.into_bytes())
    }

    /// (Σw)²/Σw² for each episode.
    fn ess(&self) -> f64 {
        let heaviest = self.log_weights().fold(f64::NEG_INFINITY, f64::max);
        if heaviest == f64::NEG_INFINITY {
            return 0.0;
        }
        let parts = self.log_weights().map(|w| det::exp(w - heaviest));
        let (sum, squares) = parts.fold((0.0, 0.0), |(s, q), w| (s + w, q + w * w));
        sum * sum / squares / self.episodes.len() as f64
    }

    fn doubt(&self, values: Mean, law: &SamplingLaw) -> Option<Doubt> {
        let weights = mean(self.weights());
        let off = (weights.mean - 1.0).abs();
        // One episode has a spread of NaN.
        if values.standard_error.is_nan() {
            Some(Doubt::NoSpread)
        } else if off > NORMALIZED * weights.standard_error + 1e-9 {
            Some(Doubt::Normalization)
        } else if values.standard_error == 0.0 {
            Some(Doubt::NoSpread)
        } else if law.tail_conditions.heaviest.value() > law.tail_conditions.allowed.value() {
            Some(Doubt::HeavyTail)
        } else {
            None
        }
    }

    /// The natural mean of the outcome, if the weights bear it. `plan` is the longest exposure that an episode could have, and `heaviest_allowed` the share
    /// of Σ|w · Y| that one may carry. Both are declared before the run.
    pub fn estimate(
        &self,
        plan: &Watched,
        heaviest_allowed: f64,
    ) -> Result<WeightedEstimate, ScenarioError> {
        for path in &self.paths {
            if !self.tilt.within(path, plan)? {
                return Err(PathError::BeyondPlan.into());
            }
        }
        let sizes = self.weighted().map(f64::abs);
        let (sum, most) = sizes.fold((0.0, 0.0_f64), |(s, m), x| (s + x, m.max(x)));
        let law = SamplingLaw {
            target: self.tilt.target().law_ref(),
            proposal: self.tilt.proposal().law_ref(),
            law_kind: self.tilt.target().kind(),
            path_support: SupportDecl::Covered,
            stopping_censoring: CensoringDecl {
                repair: self.tilt.target().repair(),
                at_risk: self.tilt.target().at_risk(),
            },
            arm_weight_relation: ArmWeightRelation::ArmSpecific,
            estimator: EstimatorChoice::WeightedMean,
            variance_method: VarianceMethod::IndependentEpisodes,
            ess_ex_ante: C1Float::new(self.tilt.ess_ex_ante(plan)?),
            ess_ex_post: C1Float::new(self.ess()),
            tail_conditions: TailDecl {
                allowed: C1Float::new(heaviest_allowed),
                heaviest: C1Float::new(if sum > 0.0 { most / sum } else { 0.0 }),
            },
            sample: self.digest(),
        };
        let values = mean(self.weighted());
        let reading = if thin(&law) {
            Reading::OnlyUnderStress {
                law: law.proposal,
                mean: mean(self.outcomes()),
            }
        } else {
            let doubt = self.doubt(values, &law);
            doubt.map_or(Reading::Natural(values), Reading::Indeterminate)
        };
        Ok(WeightedEstimate {
            reading,
            receipt: SamplingLawReceipt(law),
        })
    }
}

fn thin(law: &SamplingLaw) -> bool {
    law.ess_ex_ante.value() < LEAST_ESS || law.ess_ex_post.value() < LEAST_ESS
}

/// An estimate from a stressed set. It has its receipt or does not exist:
///
/// ```compile_fail,E0451
/// fn planted(reading: forl_scenario::Reading, receipt: forl_scenario::SamplingLawReceipt) {
///     forl_scenario::WeightedEstimate { reading, receipt };
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct WeightedEstimate {
    reading: Reading,
    receipt: SamplingLawReceipt,
}

impl WeightedEstimate {
    pub const fn reading(&self) -> Reading {
        self.reading
    }

    pub const fn receipt(&self) -> &SamplingLawReceipt {
        &self.receipt
    }
}

/// An estimate from a natural set. A weighted one is never pooled with it:
///
/// ```compile_fail,E0308
/// fn planted(natural: forl_scenario::NaturalEstimate, weighted: forl_scenario::WeightedEstimate) {
///     natural.pool(&weighted);
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct NaturalEstimate {
    set: ScenarioRef,
    outcomes: Vec<f64>,
}

impl NaturalEstimate {
    pub fn new(set: &ScenarioSet, outcomes: Vec<f64>) -> Result<Self, ScenarioError> {
        if *set.family() != Family::Natural {
            return Err(ScenarioError::WrongFamily);
        }
        if outcomes.is_empty() || outcomes.iter().any(|y| !y.is_finite()) {
            return Err(ScenarioError::Outcomes);
        }
        Ok(Self {
            set: set.reference(),
            outcomes,
        })
    }

    /// Both with other seeds of the same set.
    pub fn pool(&self, other: &Self) -> Result<Self, ScenarioError> {
        if self.set != other.set {
            return Err(ScenarioError::WrongFamily);
        }
        Ok(Self {
            set: self.set,
            outcomes: [&*self.outcomes, &*other.outcomes].concat(),
        })
    }

    /// The standard error is NaN for one episode.
    pub fn mean(&self) -> Mean {
        mean(self.outcomes.iter().copied())
    }
}

/// One arm of a comparison with the receipt of its own weights.
#[derive(Clone, Copy, Debug)]
pub struct Arm<'a> {
    pub sample: &'a Sample,
    pub receipt: Option<&'a SamplingLawReceipt>,
}

/// Shows that no arm moved the tilted process: in every episode both arms have the same path of it. Only then one weight is right for both.
pub fn common_measure(arm: &Sample, base: &Sample) -> Result<ArmWeightRelation, ScenarioError> {
    let paths =
        |sample: &Sample| -> Vec<Digest32> { sample.episodes.iter().map(|e| e.path).collect() };
    if arm.set != base.set || paths(arm) != paths(base) {
        return Err(ScenarioError::Unpaired {
            detail: "the arms were not at risk for the same time, so no weight is right for both",
        });
    }
    let mut out = Encoder::new();
    out.field(arm.set.0.as_bytes());
    for path in paths(arm) {
        out.field(path.as_bytes());
    }
    Ok(ArmWeightRelation::CommonMeasure {
        exogenous_process: arm.tilt.family().clone(),
        test: Digest32::of("forl.scenario.common_measure.v1", &out.into_bytes()),
    })
}

/// A comparison of two arms with the digests of its receipts.
#[derive(Clone, Debug, PartialEq)]
pub struct PairedEstimate {
    pub reading: Reading,
    pub relation: ArmWeightRelation,
    pub receipts: Vec<Digest32>,
}

/// The mean of w_π · Y_π − w_b · Y_b. Each arm needs a receipt for its own weights. With a [`common_measure`] the arm's own is enough, because both have one weight.
pub fn paired(
    arm: Arm<'_>,
    base: Arm<'_>,
    relation: ArmWeightRelation,
) -> Result<PairedEstimate, ScenarioError> {
    let refused = |detail| Err(ScenarioError::Unpaired { detail });
    if arm.sample.set != base.sample.set || arm.sample.episodes.len() != base.sample.episodes.len()
    {
        return refused("the arms did not run the same episodes of one set");
    }
    let common = relation != ArmWeightRelation::ArmSpecific;
    if common && common_measure(arm.sample, base.sample)? != relation {
        return refused("the test of the common weight is for other episodes");
    }
    let receipts: Vec<_> = [&arm, &base]
        .into_iter()
        .filter_map(|a| a.receipt.map(|r| (a, r)))
        .collect();
    if arm.receipt.is_none() || (base.receipt.is_none() && !common) {
        return refused("an arm has no receipt for its weights");
    }
    if receipts.iter().any(|(a, r)| r.sample != a.sample.digest()) {
        return refused("a receipt is for other episodes");
    }
    let differences =
        |a: Vec<f64>, b: Vec<f64>| -> Vec<f64> { a.iter().zip(&b).map(|(x, y)| x - y).collect() };
    let weighted = differences(
        arm.sample.weighted().collect(),
        base.sample.weighted().collect(),
    );
    let values = mean(weighted.iter().copied());
    let reading = if receipts.iter().any(|(_, r)| thin(r)) {
        let plain = differences(
            arm.sample.outcomes().collect(),
            base.sample.outcomes().collect(),
        );
        Reading::OnlyUnderStress {
            law: receipts[0].1.proposal,
            mean: mean(plain.iter().copied()),
        }
    } else {
        let doubt = receipts.iter().find_map(|(a, r)| a.sample.doubt(values, r));
        doubt.map_or(Reading::Natural(values), Reading::Indeterminate)
    };
    Ok(PairedEstimate {
        reading,
        relation,
        receipts: receipts.iter().map(|(_, r)| r.digest()).collect(),
    })
}
