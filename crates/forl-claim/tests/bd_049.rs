//! BD-049: what a registered forecast is, when it was provably there, and what its time stamps guarantee.

use forl_claim::{
    ActionCondition, Admission, Author, BaselineId, ClaimError, Commitment, Completion, Decimal,
    ForecastRegistration, ForecastRegistrationId, Form, LeadClass, NotVerified, Observable,
    OutcomeSupport, PredictiveDist, QuestionRef, ResolutionRule, ScoringContract, ScoringRule,
    TimeReceipt, TimestampPolicy, VintageRule, Visibility, Weights,
};
use forl_types::{Digest32, SimDurationNs, SourceId, TimeAxis, UtcInstant, WorldId};
use std::collections::{BTreeMap, BTreeSet};

type Forecast = Commitment<UtcInstant>;
type Registered = Result<ForecastRegistration<UtcInstant>, ClaimError>;

const SECOND: i64 = 1_000_000_000;

fn at(second: i64) -> UtcInstant {
    UtcInstant(second * SECOND)
}

fn d(text: &str) -> Digest32 {
    Digest32::of_content(text.as_bytes())
}

fn n(text: &str) -> Decimal {
    Decimal::parse(text).unwrap()
}

fn ns(texts: &[&str]) -> Vec<Decimal> {
    texts.iter().map(|text| n(text)).collect()
}

fn grid(weights: Weights, completion: Option<Completion>) -> Form {
    let levels = ns(&["0.1", "0.5", "0.9"]);
    Form::Grid {
        levels,
        weights,
        completion,
    }
}

fn contract(form: Form, rule: ScoringRule) -> ScoringContract {
    let support = OutcomeSupport {
        least: Some(Decimal::ZERO),
        most: None,
        atoms: BTreeSet::new(),
    };
    ScoringContract {
        version: "1".into(),
        form,
        support,
        rule,
    }
}

/// Recorded at 100, about the time from 1000 to 2000, due at 3000.
fn stocks() -> Forecast {
    let whole = grid(Weights::Uniform, Some(Completion::LinearWithMassAtEnds));
    Commitment {
        axis: TimeAxis::Utc,
        question: QuestionRef::Public {
            family: "F2".into(),
            instance: "F2-PADD2-gasoline-stocks".into(),
            frozen: d("questions"),
        },
        observable: Observable {
            series: "PET.WGTSTP21.W".into(),
            prop_key: "gasoline_stocks_kbbl".into(),
            support: "PADD 2, end of one report week".into(),
            unit: "thousand barrels".into(),
        },
        horizon: (at(1_000), at(2_000)),
        dist: PredictiveDist::Quantiles(ns(&["46470", "50288.5", "53990"])),
        contract: contract(whole, ScoringRule::Crps),
        condition: ActionCondition::Exogenous,
        resolution: ResolutionRule::Release {
            source: SourceId::parse("SRC:EIA-03").unwrap(),
            release: "WPSR, first release".into(),
            vintage: VintageRule::FirstRelease,
        },
        baseline: BaselineId::SeasonalNaive,
        beside: BTreeMap::from([(
            BaselineId::SeasonalNaive,
            ForecastRegistrationId(d("beside")),
        )]),
        author: Author::ModelVersion("seasonal-rw:v1".into()),
        visibility: Visibility::Public,
        recorded: at(100),
        release_due: at(3_000),
        replaces: None,
        chain_prev: d("before"),
    }
}

fn receipt(authority: &str, issued: i64) -> TimeReceipt {
    TimeReceipt {
        authority: authority.into(),
        operator: format!("{authority} Ltd."),
        root: d(authority),
        token: d("token"),
        issued: at(issued),
        accuracy: SimDurationNs(60 * SECOND),
        verified: Ok("verifier 1".into()),
    }
}

fn two(issued: i64) -> Vec<TimeReceipt> {
    vec![receipt("one", issued), receipt("other", issued + 1)]
}

const KNOWN: Admission<UtcInstant> = Admission {
    cutoff: UtcInstant(3_000 * SECOND),
    first_available: None,
    published: true,
};

fn admit(forecast: &Forecast, receipts: &[TimeReceipt]) -> Registered {
    ForecastRegistration::admit(forecast.clone(), receipts.to_vec(), &KNOWN)
}

fn refused(result: Registered) -> (u16, Option<String>) {
    let refusal = result.unwrap_err().refusal().unwrap();
    assert_eq!(refusal.raised_by(), "forl-claim");
    assert_eq!(refusal.exit().value(), 3);
    (refusal.code().value(), refusal.subcase().map(str::to_owned))
}

#[test]
fn a_decimal_has_one_value_and_few_spellings() {
    assert_eq!(n("0.5"), n("0.500"));
    assert_eq!(n("-0"), Decimal::ZERO);
    assert_eq!(n("1"), Decimal::ONE);
    assert!(n("-12.5") < n("-12.49") && n("9") < n("10"));
    // One part in 10^18 is still another number, where a float has long lost it.
    assert_ne!(n("50288.000000000000000001"), n("50288"));
    assert_ne!(n("999999999999999999"), n("999999999999999998"));
    let none = [
        "", "-", ".", ".5", "5.", "+1", "--1", "1e3", "1E-3", "NaN", "inf", "0x10", " 1", "1 ",
        "1,000", "1.2.3", "٣",
    ];
    for text in none {
        assert_eq!(Decimal::parse(text), None, "{text:?}");
    }
    assert_eq!(Decimal::parse(&"9".repeat(19)), None);
    assert_eq!(Decimal::parse(&format!("0.{}", "1".repeat(19))), None);
}

#[test]
fn a_forecast_is_admitted_with_its_lead_and_its_guarantee() {
    let forecast = stocks();
    let done = admit(&forecast, &two(200)).unwrap();
    assert_eq!(done.id(), forecast.id());
    assert_eq!(done.commitment(), &forecast);
    assert_eq!(done.receipts().len(), 2);
    // The later token, and as late as its clock may have been.
    assert_eq!(done.proven(), at(261));
    assert_eq!(done.lead(), LeadClass::Forecast);
    assert_eq!(done.policy(), TimestampPolicy::TwoIndependentTsa);
    assert!(done.counts());

    // The ledger's own clock counts when it is the later one.
    let mut later = stocks();
    later.recorded = at(900);
    assert_eq!(admit(&later, &two(200)).unwrap().proven(), at(900));

    // An older form keeps the id that its tokens cover.
    let old = ForecastRegistrationId(d("older bytes"));
    let projected = ForecastRegistration::admit_projected(old, stocks(), two(200), &KNOWN);
    assert_eq!(projected.unwrap().id(), old);
}

/// INV-RET-06. Each limit is met by one second and missed at equality.
#[test]
fn what_was_not_provably_there_in_time_is_late() {
    let late = (510, Some("registration".to_owned()));
    let forecast = stocks();
    let lead = |issued| admit(&forecast, &two(issued)).map(|done| done.lead());
    assert_eq!(lead(938), Ok(LeadClass::Forecast));
    assert_eq!(lead(939), Ok(LeadClass::Nowcast));
    assert_eq!(lead(2_938), Ok(LeadClass::Nowcast));
    assert_eq!(refused(admit(&forecast, &two(2_939))), late);

    let mut slow = stocks();
    slow.recorded = at(3_000);
    assert_eq!(refused(admit(&slow, &two(200))), late);
    slow.recorded = UtcInstant(3_000 * SECOND - 1);
    assert!(admit(&slow, &two(200)).is_ok());

    // It was out before it was due.
    let early = Admission {
        first_available: Some(at(261)),
        ..KNOWN
    };
    let result = ForecastRegistration::admit(stocks(), two(200), &early);
    assert_eq!(refused(result), late);
    let early = Admission {
        first_available: Some(at(262)),
        ..KNOWN
    };
    assert!(ForecastRegistration::admit(stocks(), two(200), &early).is_ok());
    // A release after the cutoff moves nothing.
    let after = Admission {
        first_available: Some(at(9_000)),
        ..KNOWN
    };
    let result = ForecastRegistration::admit(stocks(), two(2_939), &after);
    assert_eq!(refused(result), late);

    // The question was frozen with another cutoff, earlier or later.
    for cutoff in [2_999, 3_001] {
        let other = Admission {
            cutoff: at(cutoff),
            ..KNOWN
        };
        let result = ForecastRegistration::admit(stocks(), two(200), &other);
        assert_eq!(refused(result), late, "{cutoff}");
    }
}

#[test]
fn only_verified_and_independent_tokens_count() {
    let forecast = stocks();
    let policy = |receipts: &[TimeReceipt], published| {
        let known = Admission { published, ..KNOWN };
        let done = ForecastRegistration::admit(forecast.clone(), receipts.to_vec(), &known);
        let done = done.unwrap();
        assert_eq!(
            done.counts(),
            done.policy() == TimestampPolicy::TwoIndependentTsa
        );
        (done.policy(), done.proven())
    };
    use TimestampPolicy::{Insufficient, SingleTsaPlusGit, TwoIndependentTsa};
    assert_eq!(policy(&two(200), false), (TwoIndependentTsa, at(261)));
    assert_eq!(policy(&two(200)[..1], true), (SingleTsaPlusGit, at(260)));
    assert_eq!(policy(&two(200)[..1], false), (Insufficient, at(260)));
    assert_eq!(policy(&[], true), (Insufficient, at(100)));

    let reasons = [
        NotVerified::SignatureInvalid,
        NotVerified::CertificateUnknown,
        NotVerified::ImprintMismatch,
        NotVerified::VerifierUnrecorded,
        NotVerified::VerifierUnadmitted,
        NotVerified::PortReferenceDisagree,
    ];
    for reason in reasons {
        let mut receipts = two(200);
        receipts[1].verified = Err(reason);
        // It is kept, it proves no time, and the other one stands alone.
        assert_eq!(policy(&receipts, true), (SingleTsaPlusGit, at(260)));
        // Not even a time after the cutoff matters then.
        receipts[1].issued = at(5_000);
        assert_eq!(policy(&receipts, true), (SingleTsaPlusGit, at(260)));
        assert_eq!(admit(&forecast, &receipts).unwrap().receipts().len(), 2);
    }
    let spoilt: [fn(&mut TimeReceipt); 3] = [
        |r| r.verified = Ok(" ".into()),
        |r| r.accuracy = SimDurationNs(-1),
        |r| r.accuracy = SimDurationNs(i64::MAX),
    ];
    for spoil in spoilt {
        let mut receipts = two(200);
        spoil(&mut receipts[1]);
        assert_eq!(policy(&receipts, true), (SingleTsaPlusGit, at(260)));
    }
    let shared: [fn(&mut TimeReceipt); 3] = [
        |r| r.authority = "one".into(),
        |r| r.operator = "one Ltd.".into(),
        |r| r.root = d("one"),
    ];
    for share in shared {
        let mut receipts = two(200);
        share(&mut receipts[1]);
        assert_eq!(policy(&receipts, true), (SingleTsaPlusGit, at(261)));
        // A third one that shares nothing with one of them makes the pair, wherever it stands.
        receipts.insert(0, receipt("third", 210));
        assert_eq!(policy(&receipts, false), (TwoIndependentTsa, at(270)));
    }
}

/// §10.5: which rule scores what, and what each contract asks for.
#[test]
fn a_contract_admits_what_its_rule_can_score() {
    let whole = Some(Completion::LinearWithMassAtEnds);
    let bins = || Form::Partition(vec!["0".into(), "1".into(), "2 or more".into()]);
    let values = PredictiveDist::Quantiles(ns(&["1", "2", "2"]));
    let pmf = PredictiveDist::Pmf(ns(&["0.7", "0.2", "0.1"]));
    let chance = PredictiveDist::Probability(n("0.1"));
    let log = |p: &str| ScoringRule::LogPmf { p_min: n(p) };
    let alpha = |a: &str| ScoringRule::Interval { alpha: n(a) };
    let given = || Weights::Given(ns(&["0.25", "0.5", "0.25"]));
    let score = |form: Form, rule, dist: &PredictiveDist| {
        let mut forecast = stocks();
        forecast.contract = contract(form, rule);
        forecast.dist = dist.clone();
        let result = admit(&forecast, &two(200));
        if let Err(ClaimError::PredictiveMalformed { .. }) = result {
            let key = "predictive_representation_malformed".to_owned();
            assert_eq!(refused(result), (213, Some(key)));
            return false;
        }
        result.unwrap();
        forecast.dist = PredictiveDist::Abstain;
        admit(&forecast, &two(200)).unwrap();
        true
    };
    let uniform = |completion| grid(Weights::Uniform, completion);
    // What has to pass.
    assert!(score(uniform(whole), ScoringRule::Crps, &values));
    assert!(score(uniform(None), ScoringRule::WeightedQuantile, &values));
    let weighted = grid(given(), None);
    assert!(score(weighted, ScoringRule::WeightedQuantile, &values));
    assert!(score(uniform(None), alpha("0.2"), &values));
    assert!(score(bins(), log("0.1"), &pmf));
    assert!(score(bins(), ScoringRule::RankedProb, &pmf));
    assert!(score(Form::Event, ScoringRule::Brier, &chance));
    assert!(score(Form::Event, log("0.1"), &chance));

    // A grid is no whole distribution, so it has no CRPS.
    assert!(!score(uniform(None), ScoringRule::Crps, &values));
    // The grid has no such interval.
    for a in ["0.1", "0.4", "0", "0.200000000000000001"] {
        assert!(!score(uniform(None), alpha(a), &values), "{a}");
    }
    // Less than p_min, a p_min that nobody can meet, and none at all.
    for p in ["0.100000000000000001", "0", "1.1", "-0.1"] {
        assert!(!score(bins(), log(p), &pmf), "{p}");
        assert!(!score(Form::Event, log(p), &chance), "{p}");
    }
    let sure = PredictiveDist::Probability(n("0.95"));
    assert!(!score(Form::Event, log("0.1"), &sure));
    // The rule of another form.
    assert!(!score(uniform(whole), ScoringRule::Brier, &values));
    assert!(!score(uniform(whole), ScoringRule::RankedProb, &values));
    assert!(!score(bins(), ScoringRule::Crps, &pmf));
    assert!(!score(bins(), ScoringRule::Brier, &pmf));
    assert!(!score(Form::Event, ScoringRule::Crps, &chance));
    // The forecast of another form.
    assert!(!score(uniform(whole), ScoringRule::Crps, &pmf));
    assert!(!score(bins(), ScoringRule::RankedProb, &values));
    assert!(!score(Form::Event, ScoringRule::Brier, &pmf));

    let bad_values: [&[&str]; 5] = [
        &["1", "3", "2"],
        &["2", "1", "3"],
        &["1", "2"],
        &["1", "2", "3", "4"],
        &["-1", "2", "3"],
    ];
    for bad in bad_values {
        let bad = PredictiveDist::Quantiles(ns(bad));
        assert!(!score(uniform(whole), ScoringRule::Crps, &bad), "{bad:?}");
    }
    let bad_shares: [&[&str]; 6] = [
        &["0.7", "0.2", "0.09"],
        &["0.7", "0.2", "0.11"],
        &["0.7", "0.2", "0.100000000000000001"],
        &["1.2", "-0.1", "-0.1"],
        &["0.7", "0.3"],
        &["0.7", "0.1", "0.1", "0.1"],
    ];
    for bad in bad_shares {
        let bad = PredictiveDist::Pmf(ns(bad));
        assert!(!score(bins(), ScoringRule::RankedProb, &bad), "{bad:?}");
    }
    for bad in ["-0.1", "1.1"] {
        let bad = PredictiveDist::Probability(n(bad));
        assert!(!score(Form::Event, ScoringRule::Brier, &bad), "{bad:?}");
    }
    let bad_weights: [&[&str]; 4] = [
        &["0.3", "0.3", "0.3"],
        &["0.5", "0.5"],
        &["1.5", "-0.25", "-0.25"],
        &["0.5", "0.5", "0.1"],
    ];
    for bad in bad_weights {
        let form = grid(Weights::Given(ns(bad)), None);
        let passes = score(form, ScoringRule::WeightedQuantile, &values);
        assert!(!passes, "{bad:?}");
    }
    let bad_levels: [&[&str]; 5] = [
        &["0.5"],
        &["0.5", "0.5", "0.9"],
        &["0.5", "0.1", "0.9"],
        &["0", "0.5", "0.9"],
        &["0.1", "0.5", "1"],
    ];
    for bad in bad_levels {
        let values = PredictiveDist::Quantiles(vec![Decimal::ONE; bad.len()]);
        let form = Form::Grid {
            levels: ns(bad),
            weights: Weights::Uniform,
            completion: whole,
        };
        assert!(!score(form, ScoringRule::Crps, &values), "{bad:?}");
    }
    for bad in [vec!["0"], vec!["0", "0"], vec!["0", " "], vec!["0", "0 "]] {
        let shares = match bad.len() {
            1 => ns(&["1"]),
            _ => ns(&["0.5", "0.5"]),
        };
        let form = Form::Partition(bad.iter().map(|o| (*o).to_owned()).collect());
        let shares = PredictiveDist::Pmf(shares);
        assert!(!score(form, ScoringRule::RankedProb, &shares), "{bad:?}");
    }
}

#[test]
fn a_contract_says_which_outcomes_there_are() {
    let with = |least: Option<&str>, most: Option<&str>, atoms: &[&str]| {
        let mut forecast = stocks();
        forecast.contract.support = OutcomeSupport {
            least: least.map(n),
            most: most.map(n),
            atoms: ns(atoms).into_iter().collect(),
        };
        admit(&forecast, &two(200)).is_ok()
    };
    assert!(with(None, None, &["-5"]));
    assert!(with(Some("46470"), Some("53990"), &["46470", "53990"]));
    assert!(!with(Some("46471"), None, &[]));
    assert!(!with(None, Some("53989"), &[]));
    assert!(!with(Some("0"), None, &["-1"]));
    assert!(!with(None, Some("60000"), &["60001"]));
    assert!(!with(Some("60000"), Some("40000"), &[]));

    let mut forecast = stocks();
    forecast.contract.support = OutcomeSupport {
        least: Some(n("60000")),
        most: Some(n("40000")),
        atoms: BTreeSet::new(),
    };
    let error = admit(&forecast, &two(200)).unwrap_err();
    assert!(
        format!("{error:?}").contains("the support holds no outcome"),
        "{error:?}"
    );

    let mut forecast = stocks();
    forecast.contract.version = " ".into();
    let missing = (213, Some("scoring_contract_missing".to_owned()));
    assert_eq!(refused(admit(&forecast, &two(200))), missing);
}

#[test]
fn a_public_question_stands_on_the_public_axis() {
    let mut backwards = stocks();
    backwards.horizon = (at(1_000), at(1_000));
    let field = |field| Err(ClaimError::WireMalformed { field });
    assert_eq!(admit(&backwards, &two(200)), field("horizon"));

    let mut gym = stocks();
    gym.axis = TimeAxis::Sim(WorldId::parse("world-1").unwrap());
    let mixed = admit(&gym, &two(200));
    assert_eq!(mixed, Err(ClaimError::TimeAxisMismatch));

    let mut slot = stocks();
    slot.question = QuestionRef::Slot("slot-1".into());
    assert_eq!(admit(&slot, &two(200)), field("question"));
    let mut channel = stocks();
    channel.resolution = ResolutionRule::TruthChannel("channel-1".into());
    assert_eq!(admit(&channel, &two(200)), field("question"));
}

/// Whatever is changed, the changed forecast has an id of its own, so it can replace nothing.
#[test]
fn changed_content_has_another_id() {
    let id = |text: &str| ForecastRegistrationId(d(text));
    let changes: Vec<fn(&mut Forecast)> = vec![
        |c| c.axis = TimeAxis::Sim(WorldId::parse("world-1").unwrap()),
        |c| c.question = QuestionRef::Slot("F2".into()),
        |c| {
            c.question = QuestionRef::Public {
                family: "F2F".into(),
                instance: "2-PADD2-gasoline-stocks".into(),
                frozen: d("questions"),
            }
        },
        |c| {
            c.question = QuestionRef::Public {
                family: "F2".into(),
                instance: "F2-PADD2-gasoline-stocks".into(),
                frozen: d("other questions"),
            }
        },
        |c| c.observable.series.push('X'),
        |c| c.observable.prop_key.push('X'),
        |c| c.observable.support.push('X'),
        |c| c.observable.unit = "barrels".into(),
        |c| c.horizon.0 = at(1_001),
        |c| c.horizon.1 = at(2_001),
        |c| c.dist = PredictiveDist::Abstain,
        |c| c.dist = PredictiveDist::Pmf(ns(&["46470", "50288.5", "53990"])),
        |c| c.dist = PredictiveDist::Quantiles(ns(&["46470", "50288.5"])),
        |c| c.dist = PredictiveDist::Probability(n("46470")),
        |c| c.contract.version = "2".into(),
        |c| c.contract.form = grid(Weights::Uniform, None),
        |c| c.contract.form = grid(Weights::Given(ns(&["0.5", "0.5", "0"])), None),
        |c| c.contract.form = Form::Event,
        |c| c.contract.form = Form::Partition(vec!["a".into(), "b".into()]),
        |c| c.contract.form = Form::Partition(vec!["ab".into()]),
        |c| c.contract.support.least = None,
        |c| c.contract.support.most = Some(n("60000")),
        |c| c.contract.support.atoms = ns(&["0"]).into_iter().collect(),
        |c| c.contract.rule = ScoringRule::WeightedQuantile,
        |c| c.contract.rule = ScoringRule::Interval { alpha: n("0.2") },
        |c| c.contract.rule = ScoringRule::Interval { alpha: n("0.4") },
        |c| c.contract.rule = ScoringRule::LogPmf { p_min: n("0.2") },
        |c| c.contract.rule = ScoringRule::Brier,
        |c| c.contract.rule = ScoringRule::RankedProb,
        |c| c.condition = ActionCondition::OwnPolicy,
        |c| c.condition = ActionCondition::ReferencePolicy("hold".into()),
        |c| c.resolution = ResolutionRule::TruthChannel("t".into()),
        |c| {
            c.resolution = ResolutionRule::Release {
                source: SourceId::parse("SRC:EIA-04").unwrap(),
                release: "WPSR, first release".into(),
                vintage: VintageRule::FirstRelease,
            }
        },
        |c| {
            c.resolution = ResolutionRule::Release {
                source: SourceId::parse("SRC:EIA-03").unwrap(),
                release: "WPSR, first release".into(),
                vintage: VintageRule::Final,
            }
        },
        |c| {
            c.resolution = ResolutionRule::Release {
                source: SourceId::parse("SRC:EIA-03").unwrap(),
                release: "WPSR, first release".into(),
                vintage: VintageRule::VintageAt(at(5_000)),
            }
        },
        |c| c.baseline = BaselineId::Persistence,
        |c| c.baseline = BaselineId::Climatology,
        |c| c.baseline = BaselineId::Named("SeasonalNaive".into()),
        |c| c.beside.clear(),
        |c| {
            c.beside
                .insert(BaselineId::Persistence, ForecastRegistrationId(d("beside")));
        },
        |c| c.author = Author::Agent("seasonal-rw:v1".into()),
        |c| c.author = Author::Entrant("seasonal-rw:v1".into()),
        |c| c.author = Author::ModelVersion("seasonal-rw:v2".into()),
        |c| c.visibility = Visibility::Internal,
        |c| c.recorded = at(101),
        |c| c.release_due = at(3_001),
        |c| c.replaces = Some(ForecastRegistrationId(d("before"))),
        |c| c.chain_prev = d("another before"),
    ];
    let original = stocks();
    let mut ids = BTreeSet::from([original.id(), id("never")]);
    for (i, change) in changes.iter().enumerate() {
        let mut changed = stocks();
        change(&mut changed);
        assert_ne!(changed, original, "change {i} changes nothing");
        assert!(ids.insert(changed.id()), "change {i} has an id twice");
    }
    // 10,000 small changes of one number, none of them alike.
    for step in 1..=10_000_i64 {
        let mut changed = stocks();
        match step % 4 {
            0 => changed.recorded = UtcInstant(100 * SECOND + step),
            1 => changed.release_due = UtcInstant(3_000 * SECOND + step),
            2 => changed.horizon.1 = UtcInstant(2_000 * SECOND + step),
            _ => {
                let value = format!("50288.{step:018}");
                changed.dist = PredictiveDist::Quantiles(ns(&["46470", &value, "53990"]));
            }
        }
        assert!(ids.insert(changed.id()), "step {step}");
    }
    assert_eq!(original.id(), stocks().id());
}
