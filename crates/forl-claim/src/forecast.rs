//! Forecasts that are registered before anybody knows the outcome (§10.2, §10.5; INV-RET-06; BD-049).
//!
//! A [`Commitment`] is what the time stamps cover: the question, the distribution and how it will be scored. From the
//! receipts, [`ForecastRegistration::admit`] works out when it was provably there, and refuses one that came too late.
//! This crate reads no token. Whoever calls it has verified them and says by what.
//!
//! No registration has a calibration, and there is no field to claim one.

use crate::evidence::ClaimError;
use forl_types::{AxisInstant, Digest32, DurationNs, Encoder, SourceId, TimeAxis, UtcInstant};
use std::collections::{BTreeMap, BTreeSet};

/// A decimal number, held exactly in units of 10⁻¹⁸. Shares add up to one or they do not, and a float cannot tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Decimal(i128);

impl Decimal {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1_000_000_000_000_000_000);

    /// `46470`, `0.05` or `-12.5`. None for any other spelling and for more than 18 digits on a side of the point.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('-').unwrap_or(text);
        let (whole, part) = digits.split_once('.').unwrap_or((digits, "0"));
        let fits = |s: &str| matches!(s.len(), 1..=18) && s.bytes().all(|b| b.is_ascii_digit());
        if !fits(whole) || !fits(part) {
            return None;
        }
        let units: i128 = format!("{whole}{part:0<18}").parse().ok()?;
        Some(Self(if digits == text { units } else { -units }))
    }

    /// Is it between 0 and 1, both included?
    fn is_share(self) -> bool {
        (Self::ZERO..=Self::ONE).contains(&self)
    }
}

/// Do these shares add up to exactly one?
fn whole(shares: &[Decimal]) -> bool {
    shares.iter().all(|s| s.is_share())
        && shares.iter().map(|s| s.0).sum::<i128>() == Decimal::ONE.0
}

/// The digest of the bytes that the time stamps cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ForecastRegistrationId(pub Digest32);

/// What is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuestionRef {
    /// A question of the public ledger. `frozen` is the digest of the question set, fixed before anybody forecast.
    Public {
        family: String,
        instance: String,
        frozen: Digest32,
    },
    /// A fixed slot of the gym's ledger (§10.4).
    Slot(String),
}

/// The published number that answers the question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observable {
    pub series: String,
    pub prop_key: String,
    pub support: String,
    pub unit: String,
}

/// What a forecast says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PredictiveDist {
    /// A value for each level of the contract's grid.
    Quantiles(Vec<Decimal>),
    /// A share for each outcome of the contract's partition.
    Pmf(Vec<Decimal>),
    /// The probability that it happens.
    Probability(Decimal),
    /// No forecast. It counts as one that was not made.
    Abstain,
}

/// How much each level of a grid counts in the weighted quantile score.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Weights {
    Uniform,
    /// One for each level. Together they are one.
    Given(Vec<Decimal>),
}

/// How a grid of quantiles becomes a whole distribution. Two completions of one grid are two distributions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    /// Linear between two levels. What lies beyond the outermost ones sits on their values, as a point mass on each.
    LinearWithMassAtEnds,
}

/// What a contract asks a forecaster for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    Grid {
        levels: Vec<Decimal>,
        weights: Weights,
        completion: Option<Completion>,
    },
    /// Outcomes that exclude one another and leave none out.
    Partition(Vec<String>),
    /// It happens or it does not.
    Event,
}

/// Which outcomes are possible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutcomeSupport {
    pub least: Option<Decimal>,
    pub most: Option<Decimal>,
    /// Single values that have a probability of their own, such as no run at all.
    pub atoms: BTreeSet<Decimal>,
}

impl OutcomeSupport {
    fn holds(&self, value: Decimal) -> bool {
        self.least.is_none_or(|least| least <= value) && self.most.is_none_or(|most| value <= most)
    }
}

/// The proper score (§10.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScoringRule {
    /// Scores a whole distribution. So a grid needs its completion.
    Crps,
    WeightedQuantile,
    /// Scores the interval between the levels alpha/2 and 1 − alpha/2.
    Interval {
        alpha: Decimal,
    },
    Brier,
    /// Each outcome gets at least `p_min` from the forecaster. No score is clipped afterwards.
    LogPmf {
        p_min: Decimal,
    },
    /// The outcomes of the partition are in order.
    RankedProb,
}

/// What a forecast means and how it is scored, fixed before the outcome (§10.5; FE-36). The one place that says so: a
/// registration names no second rule. Which PIT applies is not part of it yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoringContract {
    /// Scores of two versions are never pooled.
    pub version: String,
    pub form: Form,
    pub support: OutcomeSupport,
    pub rule: ScoringRule,
}

const fn malformed(detail: &'static str) -> ClaimError {
    ClaimError::PredictiveMalformed { detail }
}

impl ScoringContract {
    /// Can the rule score what this contract asks for?
    fn check(&self) -> Result<(), ClaimError> {
        if self.version.trim().is_empty() {
            return Err(ClaimError::ScoringContractMissing { field: "version" });
        }
        let (least, most) = (self.support.least, self.support.most);
        let empty = least.zip(most).is_some_and(|(least, most)| least > most);
        if empty || !self.support.atoms.iter().all(|a| self.support.holds(*a)) {
            return Err(malformed("the support holds no outcome, or not its atoms"));
        }
        let fits = match (&self.form, self.rule) {
            (Form::Grid { completion, .. }, ScoringRule::Crps) => completion.is_some(),
            (Form::Grid { .. }, ScoringRule::WeightedQuantile) => true,
            (Form::Grid { levels, .. }, ScoringRule::Interval { alpha }) => {
                // An odd number of units has no exact half.
                let low = Decimal(alpha.0 / 2);
                let ends = [low, Decimal(Decimal::ONE.0 - low.0)];
                alpha.0 % 2 == 0 && ends.iter().all(|end| levels.contains(end))
            }
            (Form::Partition(_), ScoringRule::RankedProb) => true,
            (Form::Partition(_) | Form::Event, ScoringRule::LogPmf { p_min }) => {
                p_min > Decimal::ZERO && p_min.is_share()
            }
            (Form::Event, ScoringRule::Brier) => true,
            _ => false,
        };
        if !fits {
            return Err(malformed("this rule does not score such a forecast"));
        }
        match &self.form {
            Form::Grid {
                levels, weights, ..
            } => {
                let inside = |level: &Decimal| *level > Decimal::ZERO && *level < Decimal::ONE;
                let rise = levels.windows(2).all(|pair| pair[0] < pair[1]);
                if levels.len() < 2 || !rise || !levels.iter().all(inside) {
                    return Err(malformed("the levels of a grid rise between 0 and 1"));
                }
                match weights {
                    Weights::Uniform => Ok(()),
                    Weights::Given(w) if w.len() == levels.len() && whole(w) => Ok(()),
                    Weights::Given(_) => {
                        Err(malformed("the weights of a grid are not one together"))
                    }
                }
            }
            Form::Partition(outcomes) => {
                let distinct: BTreeSet<&str> = outcomes.iter().map(|o| o.trim()).collect();
                if outcomes.len() < 2 || distinct.len() < outcomes.len() || distinct.contains("") {
                    return Err(malformed(
                        "a partition names at least two different outcomes",
                    ));
                }
                Ok(())
            }
            Form::Event => Ok(()),
        }
    }

    /// Is this the forecast that the contract asks for?
    fn admits(&self, dist: &PredictiveDist) -> Result<(), ClaimError> {
        match (&self.form, dist) {
            (_, PredictiveDist::Abstain) => return Ok(()),
            (Form::Grid { levels, .. }, PredictiveDist::Quantiles(values)) => {
                if values.len() != levels.len() {
                    return Err(malformed("not one value for each level"));
                }
                if values.windows(2).any(|pair| pair[0] > pair[1]) {
                    return Err(malformed("crossing quantiles"));
                }
                if !values.iter().all(|value| self.support.holds(*value)) {
                    return Err(malformed("a quantile outside the support"));
                }
            }
            (Form::Partition(outcomes), PredictiveDist::Pmf(shares)) => {
                if shares.len() != outcomes.len() {
                    return Err(malformed("not one share for each outcome"));
                }
                if !whole(shares) {
                    return Err(malformed("the shares are not one together"));
                }
            }
            (Form::Event, PredictiveDist::Probability(p)) => {
                if !p.is_share() {
                    return Err(malformed("a probability outside 0 to 1"));
                }
            }
            _ => return Err(malformed("not the form that the contract asks for")),
        }
        let ScoringRule::LogPmf { p_min } = self.rule else {
            return Ok(());
        };
        let enough = match dist {
            PredictiveDist::Pmf(shares) => shares.iter().all(|share| *share >= p_min),
            PredictiveDist::Probability(p) => p.0.min(Decimal::ONE.0 - p.0) >= p_min.0,
            PredictiveDist::Quantiles(_) | PredictiveDist::Abstain => true,
        };
        if !enough {
            return Err(malformed("an outcome has less than p_min"));
        }
        Ok(())
    }
}

/// Whose actions the outcome depends on (§10.4; EDR GA-18). Skill is compared only under the same condition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionCondition {
    /// The forecaster does nothing that could change it.
    Exogenous,
    ReferencePolicy(String),
    /// The forecaster acts on it, so the score is one of forecasts and decisions together.
    OwnPolicy,
}

/// Which edition of a published number counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VintageRule<T> {
    FirstRelease,
    VintageAt(T),
    Final,
}

/// What settles the question. The rule on editions is fixed here, or a forecaster could pick the kinder one later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolutionRule<T> {
    Release {
        source: SourceId,
        release: String,
        vintage: VintageRule<T>,
    },
    /// A sealed channel of the gym's world.
    TruthChannel(String),
}

/// The simple forecast that this one has to beat.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BaselineId {
    Persistence,
    SeasonalNaive,
    Climatology,
    Named(String),
}

/// Who forecasts: a model, an agent or an entrant of the ledger, by the name of its role. No person is named here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Author {
    ModelVersion(String),
    Agent(String),
    Entrant(String),
}

/// Who may see it (§10.3). A question about a named site stays inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Internal,
}

/// A time axis with a ledger. The gym's joins with its season log, whose receipts are of another kind (INV-RET-10).
///
/// ```compile_fail,E0277
/// fn ledger<T: forl_claim::LedgerAxis>() {}
/// ledger::<forl_types::SimTimeNs>();
/// ```
/// ```
/// fn ledger<T: forl_claim::LedgerAxis>() {}
/// ledger::<forl_types::UtcInstant>();
/// ```
pub trait LedgerAxis: AxisInstant {
    /// What shows when a registration was there.
    type Receipt: Clone + std::fmt::Debug + Eq;

    fn is_on(axis: &TimeAxis) -> bool;

    fn canonical(self) -> Vec<u8>;

    /// The latest moment at which this receipt was issued. None if it does not count.
    fn latest(receipt: &Self::Receipt) -> Option<Self>;

    /// What these receipts guarantee together. `published`: the commitment lies in a public commit too.
    fn policy(receipts: &[Self::Receipt], published: bool) -> TimestampPolicy;
}

/// Everything about a forecast that is fixed when it is registered (§10.2). It names no receipt, no lead class and no
/// guarantee: those follow from receipts over these very bytes, so they stand outside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commitment<T> {
    pub axis: TimeAxis,
    pub question: QuestionRef,
    pub observable: Observable,
    /// The time that the outcome is about: from here until before there.
    pub horizon: (T, T),
    pub dist: PredictiveDist,
    pub contract: ScoringContract,
    pub condition: ActionCondition,
    pub resolution: ResolutionRule<T>,
    /// The baseline that counts for skill.
    pub baseline: BaselineId,
    /// The baselines that were registered beside this forecast.
    pub beside: BTreeMap<BaselineId, ForecastRegistrationId>,
    pub author: Author,
    pub visibility: Visibility,
    /// When the ledger took it, by the ledger's clock.
    pub recorded: T,
    /// The last moment before which it counts, as the frozen question says.
    pub release_due: T,
    /// The registration that this one corrects. Both stay.
    pub replaces: Option<ForecastRegistrationId>,
    /// The registration before it in the ledger.
    pub chain_prev: Digest32,
}

/// Hash domain of [`Commitment::id`].
pub const COMMITMENT_DOMAIN: &str = "forl.forecast.commitment.v2";

impl<T: LedgerAxis> Commitment<T> {
    fn check(&self) -> Result<(), ClaimError> {
        let field = |field| Err(ClaimError::WireMalformed { field });
        if !T::is_on(&self.axis) {
            return Err(ClaimError::TimeAxisMismatch);
        }
        if self.horizon.0 >= self.horizon.1 {
            return field("horizon");
        }
        let of_the_axis = matches!(
            (&self.axis, &self.question, &self.resolution),
            (
                TimeAxis::Utc,
                QuestionRef::Public { .. },
                ResolutionRule::Release { .. }
            ) | (
                TimeAxis::Sim(_),
                QuestionRef::Slot(_),
                ResolutionRule::TruthChannel(_)
            )
        );
        if !of_the_axis {
            return field("question");
        }
        self.contract.check()?;
        self.contract.admits(&self.dist)
    }

    /// INV-RET-06: the moment by which it was there for certain, the last that the ledger's clock and its receipts show.
    #[must_use]
    pub fn proven_by(&self, receipts: &[T::Receipt]) -> T {
        let shown = receipts.iter().filter_map(T::latest);
        shown.fold(self.recorded, Ord::max)
    }

    /// The one spelling of this commitment. Every field that differs makes other bytes.
    #[must_use]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        match &self.axis {
            TimeAxis::Utc => enc.field(b"Utc"),
            TimeAxis::Sim(world) => tagged(&mut enc, "Sim", &[world.as_str().as_bytes()]),
        }
        match &self.question {
            QuestionRef::Public {
                family,
                instance,
                frozen,
            } => tagged(
                &mut enc,
                "Public",
                &[family.as_bytes(), instance.as_bytes(), frozen.as_bytes()],
            ),
            QuestionRef::Slot(slot) => tagged(&mut enc, "Slot", &[slot.as_bytes()]),
        }
        let Observable {
            series,
            prop_key,
            support,
            unit,
        } = &self.observable;
        for text in [series, prop_key, support, unit] {
            enc.field(text.as_bytes());
        }
        enc.field(&self.horizon.0.canonical());
        enc.field(&self.horizon.1.canonical());
        match &self.dist {
            PredictiveDist::Quantiles(values) => numbers(&mut enc, "Quantiles", values),
            PredictiveDist::Pmf(shares) => numbers(&mut enc, "Pmf", shares),
            PredictiveDist::Probability(p) => numbers(&mut enc, "Probability", &[*p]),
            PredictiveDist::Abstain => enc.field(b"Abstain"),
        }
        self.contract.encode(&mut enc);
        match &self.condition {
            ActionCondition::Exogenous => enc.field(b"Exogenous"),
            ActionCondition::ReferencePolicy(id) => {
                tagged(&mut enc, "ReferencePolicy", &[id.as_bytes()]);
            }
            ActionCondition::OwnPolicy => enc.field(b"OwnPolicy"),
        }
        match &self.resolution {
            ResolutionRule::Release {
                source,
                release,
                vintage,
            } => {
                let head = [source.as_str().as_bytes(), release.as_bytes()];
                tagged(&mut enc, "Release", &head);
                match vintage {
                    VintageRule::FirstRelease => enc.field(b"FirstRelease"),
                    VintageRule::VintageAt(at) => {
                        tagged(&mut enc, "VintageAt", &[&at.canonical()]);
                    }
                    VintageRule::Final => enc.field(b"Final"),
                }
            }
            ResolutionRule::TruthChannel(id) => {
                tagged(&mut enc, "TruthChannel", &[id.as_bytes()]);
            }
        }
        self.baseline.encode(&mut enc);
        enc.field(&(self.beside.len() as u64).to_le_bytes());
        for (baseline, id) in &self.beside {
            baseline.encode(&mut enc);
            enc.field(id.0.as_bytes());
        }
        let (kind, name) = match &self.author {
            Author::ModelVersion(name) => ("ModelVersion", name),
            Author::Agent(name) => ("Agent", name),
            Author::Entrant(name) => ("Entrant", name),
        };
        tagged(&mut enc, kind, &[name.as_bytes()]);
        enc.field(match self.visibility {
            Visibility::Public => b"Public",
            Visibility::Internal => b"Internal",
        });
        enc.field(&self.recorded.canonical());
        enc.field(&self.release_due.canonical());
        match &self.replaces {
            Some(id) => enc.field(id.0.as_bytes()),
            None => enc.field(b""),
        }
        enc.field(self.chain_prev.as_bytes());
        enc.into_bytes()
    }

    #[must_use]
    pub fn id(&self) -> ForecastRegistrationId {
        ForecastRegistrationId(Digest32::of(COMMITMENT_DOMAIN, &self.canonical_bytes()))
    }
}

fn tagged(enc: &mut Encoder, tag: &str, fields: &[&[u8]]) {
    enc.field(tag.as_bytes());
    for field in fields {
        enc.field(field);
    }
}

/// A list says how long it is, so no two lists have the same bytes.
fn numbers(enc: &mut Encoder, tag: &str, values: &[Decimal]) {
    enc.field(tag.as_bytes());
    enc.field(&(values.len() as u64).to_le_bytes());
    for value in values {
        enc.field(&value.0.to_le_bytes());
    }
}

impl BaselineId {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            Self::Persistence => enc.field(b"Persistence"),
            Self::SeasonalNaive => enc.field(b"SeasonalNaive"),
            Self::Climatology => enc.field(b"Climatology"),
            Self::Named(name) => tagged(enc, "Named", &[name.as_bytes()]),
        }
    }
}

impl ScoringContract {
    fn encode(&self, enc: &mut Encoder) {
        enc.field(self.version.as_bytes());
        match &self.form {
            Form::Grid {
                levels,
                weights,
                completion,
            } => {
                numbers(enc, "Grid", levels);
                match weights {
                    Weights::Uniform => enc.field(b"Uniform"),
                    Weights::Given(weights) => numbers(enc, "Given", weights),
                }
                enc.field(match completion {
                    Some(Completion::LinearWithMassAtEnds) => b"LinearWithMassAtEnds",
                    None => b"",
                });
            }
            Form::Partition(outcomes) => {
                enc.field(b"Partition");
                enc.field(&(outcomes.len() as u64).to_le_bytes());
                for outcome in outcomes {
                    enc.field(outcome.as_bytes());
                }
            }
            Form::Event => enc.field(b"Event"),
        }
        for end in [self.support.least, self.support.most] {
            let end: Vec<Decimal> = end.into_iter().collect();
            numbers(enc, "End", &end);
        }
        let atoms: Vec<Decimal> = self.support.atoms.iter().copied().collect();
        numbers(enc, "Atoms", &atoms);
        match self.rule {
            ScoringRule::Crps => enc.field(b"Crps"),
            ScoringRule::WeightedQuantile => enc.field(b"WeightedQuantile"),
            ScoringRule::Interval { alpha } => numbers(enc, "Interval", &[alpha]),
            ScoringRule::Brier => enc.field(b"Brier"),
            ScoringRule::LogPmf { p_min } => numbers(enc, "LogPmf", &[p_min]),
            ScoringRule::RankedProb => enc.field(b"RankedProb"),
        }
    }
}

/// Why a token shows nothing (§10.2; P1 lead decision). It is kept, and it never counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotVerified {
    SignatureInvalid,
    /// Its certificate is not among the archived ones.
    CertificateUnknown,
    /// It covers other bytes.
    ImprintMismatch,
    /// Nobody wrote down what verified it.
    VerifierUnrecorded,
    VerifierUnadmitted,
    /// Two verifiers disagree. Neither is believed.
    PortReferenceDisagree,
}

/// An RFC 3161 token over the bytes of a commitment, as its verifier and the archived certificates describe it. Nothing in
/// it is the word of whoever hands in the forecast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeReceipt {
    pub authority: String,
    pub operator: String,
    /// The key at which its certificates end.
    pub root: Digest32,
    /// The digest of the token's bytes.
    pub token: Digest32,
    pub issued: UtcInstant,
    /// How far off the authority's clock may be.
    pub accuracy: DurationNs,
    /// What verified it, by name and version, or why it does not count.
    pub verified: Result<String, NotVerified>,
}

/// What the receipts of a registration guarantee (§52.4). It is computed and never taken from anybody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimestampPolicy {
    TwoIndependentTsa,
    /// The weaker one: a single authority and a public commit.
    SingleTsaPlusGit,
    Insufficient,
}

impl LedgerAxis for UtcInstant {
    type Receipt = TimeReceipt;

    fn is_on(axis: &TimeAxis) -> bool {
        *axis == TimeAxis::Utc
    }

    fn canonical(self) -> Vec<u8> {
        self.0.to_le_bytes().to_vec()
    }

    fn latest(receipt: &TimeReceipt) -> Option<Self> {
        let by_whom = receipt.verified.as_ref().ok()?;
        if by_whom.trim().is_empty() || receipt.accuracy.0 < 0 {
            return None;
        }
        receipt.issued.checked_add(receipt.accuracy).ok()
    }

    fn policy(receipts: &[TimeReceipt], published: bool) -> TimestampPolicy {
        let count: Vec<&TimeReceipt> = receipts
            .iter()
            .filter(|r| Self::latest(r).is_some())
            .collect();
        let independent = |a: &TimeReceipt, b: &TimeReceipt| {
            a.authority != b.authority && a.operator != b.operator && a.root != b.root
        };
        let pair = count
            .iter()
            .enumerate()
            .any(|(i, a)| count[i + 1..].iter().any(|b| independent(a, b)));
        if pair {
            TimestampPolicy::TwoIndependentTsa
        } else if published && !count.is_empty() {
            TimestampPolicy::SingleTsaPlusGit
        } else {
            TimestampPolicy::Insufficient
        }
    }
}

/// How early a forecast was. The two are never scored together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeadClass {
    /// Provably there before the time that the outcome is about.
    Forecast,
    /// Before the release, but the time had begun.
    Nowcast,
}

/// What the ledger knows about a commitment, beside its receipts.
#[derive(Clone, Copy, Debug)]
pub struct Admission<T> {
    /// The cutoff of the frozen question.
    pub cutoff: T,
    /// When the outcome was first to be had, if that is known.
    pub first_available: Option<T>,
    /// The commitment lies in a public commit.
    pub published: bool,
}

/// A forecast that was provably there in time. Only [`Self::admit`] and [`Self::admit_projected`] make one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForecastRegistration<T: LedgerAxis> {
    id: ForecastRegistrationId,
    commitment: Commitment<T>,
    receipts: Vec<T::Receipt>,
    proven: T,
    lead: LeadClass,
    policy: TimestampPolicy,
}

impl<T: LedgerAxis> ForecastRegistration<T> {
    /// Admit a commitment whose own bytes the receipts cover.
    ///
    /// # Errors
    ///
    /// 213 for a forecast that its contract cannot score, 510 `registration` for one that came too late.
    pub fn admit(
        commitment: Commitment<T>,
        receipts: Vec<T::Receipt>,
        known: &Admission<T>,
    ) -> Result<Self, ClaimError> {
        Self::admit_projected(commitment.id(), commitment, receipts, known)
    }

    /// Admit one whose receipts cover older bytes. `id` names those, and `commitment` is what they say. The caller read it from them.
    ///
    /// # Errors
    ///
    /// As [`Self::admit`].
    pub fn admit_projected(
        id: ForecastRegistrationId,
        commitment: Commitment<T>,
        receipts: Vec<T::Receipt>,
        known: &Admission<T>,
    ) -> Result<Self, ClaimError> {
        commitment.check()?;
        let late = |detail| Err(ClaimError::RegistrationLate { detail });
        if commitment.release_due != known.cutoff {
            return late("its cutoff is not that of the frozen question");
        }
        let proven = commitment.proven_by(&receipts);
        let first = known.first_available.unwrap_or(known.cutoff);
        if proven >= known.cutoff.min(first) {
            return late("it was not provably there before the cutoff and the first release");
        }
        let lead = if proven < commitment.horizon.0 {
            LeadClass::Forecast
        } else {
            LeadClass::Nowcast
        };
        let policy = T::policy(&receipts, known.published);
        Ok(Self {
            id,
            commitment,
            receipts,
            proven,
            lead,
            policy,
        })
    }

    #[must_use]
    pub const fn id(&self) -> ForecastRegistrationId {
        self.id
    }

    #[must_use]
    pub const fn commitment(&self) -> &Commitment<T> {
        &self.commitment
    }

    #[must_use]
    pub fn receipts(&self) -> &[T::Receipt] {
        &self.receipts
    }

    /// The moment by which it was there for certain.
    #[must_use]
    pub const fn proven(&self) -> T {
        self.proven
    }

    #[must_use]
    pub const fn lead(&self) -> LeadClass {
        self.lead
    }

    #[must_use]
    pub const fn policy(&self) -> TimestampPolicy {
        self.policy
    }

    /// Does it meet the two-receipt requirement of G-M0-FORECAST? A public commit makes up for no receipt.
    #[must_use]
    pub fn counts(&self) -> bool {
        self.policy == TimestampPolicy::TwoIndependentTsa
    }
}
