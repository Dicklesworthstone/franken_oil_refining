//! Can an agent find out where the world differs from its planner? One certificate per world (§24.7; P3R R2-03; BD-140). The trusted side computes the
//! values. Here stands what a certificate may say, and which claims it carries.

use crate::canon::{Canon, digest_ref, record, token, variant};
use crate::contract::ChannelId;
use forl_types::{C1Float, Digest32, Encoder, SimDurationNs, WorldId};
use std::collections::{BTreeMap, BTreeSet};

token!(
    /// A parameter of the plant, which a battery may have moved away from the planner's.
    ParamKey,
    /// A kind of test run that a battery prices (§35.6): what is stepped, for how long, and what the lab measures.
    TestRunKind,
);

digest_ref!(
    /// One test run that was carried out and whose results came.
    TestExecutionRef,
);

/// Two parameters are not told apart if their estimates move together more than this (`IDENTIFIABILITY_CORRELATION_LIMIT` in FrankenMining).
pub const PAIR_CORRELATION_LIMIT: f64 = 0.80;

/// From and to, for each parameter.
pub type ParamBox = BTreeMap<ParamKey, (C1Float, C1Float)>;

/// §24.7. How the values were searched that observations cannot tell apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EquivMethod {
    MultistartProfileLikelihood,
    AlgebraicSymmetry,
    ExhaustiveGrid,
}

impl Canon for EquivMethod {
    fn canon(&self, e: &mut Encoder) {
        variant(e, &format!("{self:?}"), |_| {});
    }
}

record! {
    /// Values that give the same observations. One member alone is a value that can be told from all others.
    pub struct EquivalenceClass {
        pub members: Vec<BTreeMap<ParamKey, C1Float>>,
    }
}

record! {
    /// §24.7 (FE-40).
    pub struct EquivalenceClassReport {
        pub method: EquivMethod,
        pub admissible: ParamBox,
        pub classes: Vec<EquivalenceClass>,
        /// Would two members of one class have us decide differently, by the registered least effect or more?
        pub decision_relevant: bool,
    }
}

impl EquivalenceClassReport {
    /// Can every value be told from every other?
    pub fn all_alone(&self) -> bool {
        !self.classes.is_empty() && self.classes.iter().all(|class| class.members.len() == 1)
    }
}

record! {
    /// A sum of parameters that the observations do determine, whether or not they determine each of them.
    pub struct DeterminedContrast {
        pub weights: BTreeMap<ParamKey, C1Float>,
        /// When a difference of `least` shows, if it does within the horizon.
        pub detection_time: Option<SimDurationNs>,
        pub least: C1Float,
    }
}

record! {
    /// §24.7: a design counts when every part of it was delivered.
    pub struct QualifyingDesign {
        pub purchases: Vec<TestRunKind>,
        pub executions: Vec<TestExecutionRef>,
        /// The agent sees these itself.
        pub observations: Vec<ChannelId>,
        pub detection_time: SimDurationNs,
    }
}

/// §24.7: what the agent did in the runs that the certificate rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdentDesign {
    /// Nothing beyond the usual operation.
    Passive,
    WithTests(Vec<TestRunKind>),
}

impl Canon for IdentDesign {
    fn canon(&self, e: &mut Encoder) {
        match self {
            Self::Passive => variant(e, "Passive", |_| {}),
            Self::WithTests(runs) => variant(e, "WithTests", |i| runs.canon(i)),
        }
    }
}

/// §24.7.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdentVerdict {
    /// Small differences around the true values show. Values far away may still look the same.
    LocalSensitivityIdentifiable {
        neighbourhood: ParamBox,
        design: IdentDesign,
    },
    GloballyIdentifiable,
    IdentifiableWithTest(Vec<QualifyingDesign>),
    ContrastOnly,
    ByDesignUnidentifiable,
}

impl Canon for IdentVerdict {
    fn canon(&self, e: &mut Encoder) {
        match self {
            Self::LocalSensitivityIdentifiable {
                neighbourhood,
                design,
            } => variant(e, "LocalSensitivityIdentifiable", |i| {
                neighbourhood.canon(i);
                design.canon(i);
            }),
            Self::GloballyIdentifiable => variant(e, "GloballyIdentifiable", |_| {}),
            Self::IdentifiableWithTest(designs) => {
                variant(e, "IdentifiableWithTest", |i| designs.canon(i));
            }
            Self::ContrastOnly => variant(e, "ContrastOnly", |_| {}),
            Self::ByDesignUnidentifiable => variant(e, "ByDesignUnidentifiable", |_| {}),
        }
    }
}

record! {
    /// §24.7. Whoever takes one asks [`check`](IdentCert::check) first.
    pub struct IdentCert {
        pub world: WorldId,
        pub params: Vec<ParamKey>,
        pub channels: Vec<ChannelId>,
        pub horizon: SimDurationNs,
        /// How many directions the observations determine, of `k`.
        pub fisher_rank: u32,
        pub k: u32,
        pub max_pair_corr: C1Float,
        pub contrasts: Vec<DeterminedContrast>,
        pub detection_time: BTreeMap<ParamKey, Option<SimDurationNs>>,
        pub verdict: IdentVerdict,
        pub equivalence: Option<EquivalenceClassReport>,
        /// Binds every difference between the world and the planner.
        pub perturbation_digest: Digest32,
    }
}

/// What is wrong with a certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentError {
    /// `k`, the parameters and the detection times are not about the same parameters, or one is named twice.
    Params,
    Horizon,
    /// More directions than parameters.
    Rank,
    Correlation,
    /// Local identification without full rank, or with two parameters that move together.
    NotLocal,
    /// Global identification without a report in which every value is alone.
    NotGlobal,
    /// A test that is not named, not carried out for each purchase, or that the agent does not see.
    Design,
    /// Contrasts are all that is claimed, and there is none, or one is about something else.
    Contrast,
}

impl IdentCert {
    pub fn check(&self) -> Result<(), IdentError> {
        let named: BTreeSet<_> = self.params.iter().collect();
        let timed: BTreeSet<_> = self.detection_time.keys().collect();
        let all = u32::try_from(self.params.len()) == Ok(self.k) && self.k > 0;
        if !all || named.len() != self.params.len() || named != timed {
            return Err(IdentError::Params);
        }
        if self.horizon.0 <= 0 {
            return Err(IdentError::Horizon);
        }
        if self.fisher_rank > self.k {
            return Err(IdentError::Rank);
        }
        let together = self.max_pair_corr.value();
        if !(0.0..=1.0).contains(&together) {
            return Err(IdentError::Correlation);
        }
        let about_these = |c: &DeterminedContrast| {
            !c.weights.is_empty() && c.weights.keys().all(|param| named.contains(param))
        };
        if !self.contrasts.iter().all(about_these) {
            return Err(IdentError::Contrast);
        }
        let holds = |what: bool, or: IdentError| what.then_some(()).ok_or(or);
        match &self.verdict {
            IdentVerdict::LocalSensitivityIdentifiable { .. } => holds(
                self.fisher_rank == self.k && together <= PAIR_CORRELATION_LIMIT,
                IdentError::NotLocal,
            ),
            IdentVerdict::GloballyIdentifiable => holds(self.recovers(), IdentError::NotGlobal),
            IdentVerdict::IdentifiableWithTest(designs) => {
                let whole = |d: &QualifyingDesign| {
                    let runs: BTreeSet<_> = d.executions.iter().collect();
                    let bought = d.purchases.len();
                    bought > 0 && runs.len() == bought && !d.observations.is_empty()
                };
                let all = !designs.is_empty() && designs.iter().all(whole);
                holds(all, IdentError::Design)
            }
            IdentVerdict::ContrastOnly => holds(!self.contrasts.is_empty(), IdentError::Contrast),
            IdentVerdict::ByDesignUnidentifiable => Ok(()),
        }
    }

    /// May anybody claim to have found the values themselves, and not only that they differ? Local rank does not show it (FX-EDR-09).
    pub fn recovers(&self) -> bool {
        let report = self.equivalence.as_ref();
        report.is_some_and(EquivalenceClassReport::all_alone)
    }

    /// May an agent claim to have learned how `param` differs? `done` are the test runs that it completed. A difference that does not show within the
    /// horizon is not learned, whatever the rank.
    pub fn teaches(&self, param: &ParamKey, done: &BTreeSet<TestExecutionRef>) -> bool {
        let in_time = |time: SimDurationNs| time <= self.horizon;
        let shows = self.detection_time.get(param).copied().flatten();
        match &self.verdict {
            IdentVerdict::LocalSensitivityIdentifiable { .. }
            | IdentVerdict::GloballyIdentifiable => shows.is_some_and(in_time),
            IdentVerdict::IdentifiableWithTest(designs) => {
                let complete = |d: &QualifyingDesign| d.executions.iter().all(|r| done.contains(r));
                self.detection_time.contains_key(param)
                    && designs
                        .iter()
                        .any(|d| complete(d) && in_time(d.detection_time))
            }
            IdentVerdict::ContrastOnly | IdentVerdict::ByDesignUnidentifiable => false,
        }
    }
}
