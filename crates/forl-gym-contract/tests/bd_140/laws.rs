//! BD-140, criterion 14: the hazard-law record (§25.6) and the certificate of what can be identified (§24.7).

use forl_gym_contract::canon::Canon;
use forl_gym_contract::*;
use forl_types::{C1Float, Digest32, SimDurationNs, SimTimeNs, WorldId};
use std::collections::{BTreeMap, BTreeSet};

const HOUR: SimDurationNs = SimDurationNs(3_600_000_000_000);
const YEAR: SimDurationNs = SimDurationNs(365 * 24 * 3_600_000_000_000);
const DAY: i64 = 24 * 3_600_000_000_000;

fn f(value: f64) -> C1Float {
    C1Float::new(value)
}

fn channel(name: &str) -> ChannelRef {
    ChannelRef::parse(name).unwrap()
}

fn constant(rate: f64) -> HazardForm {
    HazardForm::Constant { rate: f(rate) }
}

fn table(rows: &[(i64, f64)]) -> HazardForm {
    let row = |&(day, rate): &(i64, f64)| (SimTimeNs(day * DAY), f(rate));
    HazardForm::Table(rows.iter().map(row).collect())
}

fn fouling(weight: f64) -> HazardForm {
    HazardForm::Proportional {
        base: Box::new(constant(0.3)),
        weights: vec![(channel("e101.fouling"), f(weight))],
    }
}

/// The six laws that §25.9 wants weighed: ORC-34's bearing (η = 1,000 h, β = 2), and FX-EDR-10's 0.02 a year as a rate and as a chance.
fn six() -> Vec<HazardLawDecl> {
    use AtRiskRule::{Always, WhileInService};
    use LawKind as K;
    use RepairRule::{FirstFailure, MinimalRepair, Renewal};
    let weibull = HazardForm::Power {
        scale: f(1000f64.powi(-2)),
        shape: f(2.0),
    };
    let chance = HazardForm::Chance { chance: f(0.02) };
    [
        (
            K::HomogeneousPoisson,
            constant(0.02),
            YEAR,
            MinimalRepair,
            Always,
        ),
        (
            K::Nhpp,
            table(&[(0, 0.1), (30, 0.4)]),
            YEAR,
            MinimalRepair,
            WhileInService,
        ),
        (
            K::CensoredFirstFailure,
            constant(0.3),
            YEAR,
            FirstFailure,
            WhileInService,
        ),
        (K::Renewal, weibull, HOUR, Renewal, WhileInService),
        (
            K::ConditionDependent,
            fouling(0.7),
            YEAR,
            MinimalRepair,
            WhileInService,
        ),
        (K::BernoulliYear, chance, YEAR, MinimalRepair, Always),
    ]
    .map(|(kind, form, per, repair, at_risk)| {
        HazardLawDecl::new(kind, form, per, repair, at_risk).unwrap()
    })
    .to_vec()
}

#[test]
fn every_part_of_a_hazard_law_is_in_its_digest() {
    let laws = six();
    let kinds: BTreeSet<_> = laws.iter().map(HazardLawDecl::kind).collect();
    assert_eq!(kinds.len(), 6);
    let mut seen: BTreeSet<_> = laws.iter().map(HazardLawDecl::law_ref).collect();
    assert_eq!(seen.len(), 6);
    let one = &laws[4];
    let again = |form: HazardForm, per, repair, at_risk| {
        HazardLawDecl::new(one.kind(), form, per, repair, at_risk).unwrap()
    };
    let same = again(one.form().clone(), one.per(), one.repair(), one.at_risk());
    assert_eq!((&same, same.law_ref()), (one, one.law_ref()));
    let others = [
        again(fouling(0.8), YEAR, one.repair(), one.at_risk()),
        again(one.form().clone(), HOUR, one.repair(), one.at_risk()),
        again(one.form().clone(), YEAR, RepairRule::Renewal, one.at_risk()),
        again(one.form().clone(), YEAR, one.repair(), AtRiskRule::Always),
    ];
    for other in others {
        assert!(seen.insert(other.law_ref()), "{other:?}");
    }
    let nhpp = |rows: &[(i64, f64)]| {
        let (kind, repair) = (LawKind::Nhpp, RepairRule::MinimalRepair);
        HazardLawDecl::new(kind, table(rows), YEAR, repair, AtRiskRule::WhileInService)
    };
    for rows in [[(0, 0.1), (31, 0.4)], [(0, 0.1), (30, 0.5)]] {
        assert!(seen.insert(nhpp(&rows).unwrap().law_ref()));
    }
}

/// The same number as a rate and as a chance is two laws, and a law of one kind does not take the numbers of another.
#[test]
fn a_law_that_is_none_is_not_made() {
    let laws = six();
    for law in &laws {
        for other in &laws {
            let made = HazardLawDecl::new(
                law.kind(),
                other.form().clone(),
                YEAR,
                law.repair(),
                law.at_risk(),
            );
            let mut fits = law.kind() == other.kind();
            // Renewal and first failure take more than one form.
            fits |= matches!(
                (law.kind(), other.kind()),
                (
                    LawKind::Renewal,
                    LawKind::HomogeneousPoisson | LawKind::CensoredFirstFailure
                ) | (
                    LawKind::CensoredFirstFailure,
                    LawKind::HomogeneousPoisson | LawKind::Nhpp | LawKind::Renewal
                ) | (LawKind::Nhpp, LawKind::Renewal)
                    | (LawKind::HomogeneousPoisson, LawKind::CensoredFirstFailure)
            );
            let wrong = made.as_ref().err().copied();
            assert_eq!(
                wrong,
                (!fits).then_some(LawError::Form),
                "{law:?} {other:?}"
            );
        }
        let repairs = [
            RepairRule::FirstFailure,
            RepairRule::MinimalRepair,
            RepairRule::Renewal,
        ];
        let made = repairs.map(|repair| {
            let form = law.form().clone();
            HazardLawDecl::new(law.kind(), form, YEAR, repair, law.at_risk()).is_ok()
        });
        let fits = match law.kind() {
            LawKind::HomogeneousPoisson | LawKind::Nhpp => [false, true, false],
            LawKind::CensoredFirstFailure => [true, false, false],
            LawKind::Renewal => [false, false, true],
            LawKind::ConditionDependent => [true, true, true],
            LawKind::BernoulliYear => [false, true, true],
        };
        assert_eq!(made, fits, "{law:?}");
    }
    let of = |kind, form, per| {
        let repair = RepairRule::MinimalRepair;
        HazardLawDecl::new(kind, form, per, repair, AtRiskRule::Always).unwrap_err()
    };
    let poisson = |rate| of(LawKind::HomogeneousPoisson, constant(rate), YEAR);
    assert_eq!(poisson(-0.1), LawError::Number);
    assert_eq!(poisson(f64::NAN), LawError::Number);
    assert_eq!(poisson(f64::INFINITY), LawError::Number);
    let chance = HazardForm::Chance { chance: f(1.01) };
    assert_eq!(of(LawKind::BernoulliYear, chance, YEAR), LawError::Number);
    let flat = HazardForm::Power {
        scale: f(1.0),
        shape: f(0.0),
    };
    assert_eq!(of(LawKind::Nhpp, flat, YEAR), LawError::Number);
    for rows in [&[][..], &[(3, 0.1), (3, 0.2)], &[(4, 0.1), (3, 0.2)]] {
        assert_eq!(of(LawKind::Nhpp, table(rows), YEAR), LawError::Table);
    }
    let kind = LawKind::HomogeneousPoisson;
    assert_eq!(of(kind, constant(0.1), SimDurationNs(0)), LawError::Per);
    let on = |base: HazardForm, names: &[&str]| {
        let weights = names.iter().map(|name| (channel(name), f(1.0))).collect();
        let base = Box::new(base);
        let form = HazardForm::Proportional { base, weights };
        of(LawKind::ConditionDependent, form, YEAR)
    };
    assert_eq!(on(constant(0.1), &[]), LawError::Weights);
    assert_eq!(on(constant(0.1), &["a", "b", "a"]), LawError::Weights);
    assert_eq!(on(fouling(1.0), &["a"]), LawError::Weights);
    let chance = HazardForm::Chance { chance: f(0.1) };
    assert_eq!(on(chance, &["a"]), LawError::Weights);
    assert_eq!(on(constant(-0.1), &["a"]), LawError::Number);
    let form = fouling(f64::NAN);
    assert_eq!(
        of(LawKind::ConditionDependent, form, YEAR),
        LawError::Number
    );
}

fn param(name: &str) -> ParamKey {
    ParamKey::parse(name).unwrap()
}

/// A certificate over `names` in which each difference shows after 40 of 90 days.
fn cert(names: &[&str], rank: u32, verdict: IdentVerdict) -> IdentCert {
    let params: Vec<_> = names.iter().map(|name| param(name)).collect();
    let shows = Some(SimDurationNs(40 * DAY));
    IdentCert {
        world: WorldId::parse("w-0").unwrap(),
        channels: vec![channel("fcc.ron")],
        horizon: SimDurationNs(90 * DAY),
        fisher_rank: rank,
        k: u32::try_from(params.len()).unwrap(),
        max_pair_corr: f(0.2),
        contrasts: vec![],
        detection_time: params.iter().map(|p| (p.clone(), shows)).collect(),
        params,
        verdict,
        equivalence: None,
        perturbation_digest: Digest32::of_content(b"b_m = 0.3, b_a = 0.1"),
    }
}

fn local() -> IdentVerdict {
    IdentVerdict::LocalSensitivityIdentifiable {
        neighbourhood: BTreeMap::from([(param("theta"), (f(0.9), f(1.1)))]),
        design: IdentDesign::Passive,
    }
}

/// The values of a grid from -2 to 2, put together where they give the same observation.
fn classes(law: impl Fn(f64) -> f64) -> EquivalenceClassReport {
    let mut classes: Vec<(f64, EquivalenceClass)> = Vec::new();
    for step in -8..=8 {
        let theta = f64::from(step) / 4.0;
        let member = BTreeMap::from([(param("theta"), f(theta))]);
        match classes.iter_mut().find(|(seen, _)| *seen == law(theta)) {
            Some((_, class)) => class.members.push(member),
            None => {
                let members = vec![member];
                classes.push((law(theta), EquivalenceClass { members }));
            }
        }
    }
    EquivalenceClassReport {
        method: EquivMethod::ExhaustiveGrid,
        admissible: BTreeMap::from([(param("theta"), (f(-2.0), f(2.0)))]),
        classes: classes.into_iter().map(|(_, class)| class).collect(),
        decision_relevant: true,
    }
}

/// FX-EDR-09: y = θ² with σ = 0.1. At θ = 1 the information is (2θ/σ)² = 400, so the rank is full, and still -1 gives the same observations.
#[test]
fn full_rank_does_not_recover_a_value_with_a_twin() {
    let nothing = BTreeSet::new();
    let slope: f64 = 2.0 * 1.0 / 0.1;
    assert!((slope.powi(2) - 400.0).abs() < 1e-9);
    let mut at_one = cert(&["theta"], 1, local());
    assert_eq!(at_one.check(), Ok(()));
    // Small differences are learned. That the value itself was found may not be said.
    assert!(at_one.teaches(&param("theta"), &nothing));
    assert!(!at_one.recovers());

    let squares = classes(|theta| theta * theta);
    let sizes: Vec<_> = squares.classes.iter().map(|c| c.members.len()).collect();
    assert_eq!(sizes, [2, 2, 2, 2, 2, 2, 2, 2, 1]);
    at_one.verdict = IdentVerdict::GloballyIdentifiable;
    assert_eq!(at_one.check(), Err(IdentError::NotGlobal));
    at_one.equivalence = Some(squares.clone());
    assert_eq!(at_one.check(), Err(IdentError::NotGlobal));
    // An observation that has the sign tells the twins apart.
    at_one.equivalence = Some(classes(|theta| theta * theta + theta));
    assert_eq!(at_one.check(), Err(IdentError::NotGlobal));
    at_one.equivalence = Some(classes(|theta| theta.powi(3)));
    assert_eq!((at_one.check(), at_one.recovers()), (Ok(()), true));
    // A report without a class says nothing.
    at_one.equivalence.as_mut().unwrap().classes.clear();
    assert_eq!(at_one.check(), Err(IdentError::NotGlobal));

    // With φ = θ³ the slope at 0 is 0 and the local rank with it. The classes stay as they were.
    let cubes = classes(|theta| theta.powi(3).powi(2));
    assert_eq!(cubes, squares);
    let at_zero = cert(&["theta"], 0, local());
    assert_eq!(at_zero.check(), Err(IdentError::NotLocal));
}

#[test]
fn what_shows_too_late_is_not_learned() {
    let nothing = BTreeSet::new();
    let theta = param("theta");
    let mut weak = cert(&["theta"], 1, local());
    for (shows, learned) in [(Some(90), true), (Some(91), false), (None, false)] {
        let time = shows.map(|days: i64| SimDurationNs(days * DAY));
        weak.detection_time.insert(theta.clone(), time);
        assert_eq!(weak.check(), Ok(()));
        assert_eq!(weak.teaches(&theta, &nothing), learned, "{shows:?}");
    }
    assert!(!weak.teaches(&param("another"), &nothing));
}

/// Only the sum of two parameters shows: the sum may be claimed, and neither of them.
#[test]
fn a_sum_is_no_part_of_it() {
    let (one, two) = (param("theta1"), param("theta2"));
    let mut sum = cert(&["theta1", "theta2"], 1, IdentVerdict::ContrastOnly);
    assert_eq!(sum.check(), Err(IdentError::Contrast));
    sum.contrasts = vec![DeterminedContrast {
        weights: BTreeMap::from([(one.clone(), f(1.0)), (two.clone(), f(1.0))]),
        detection_time: Some(SimDurationNs(10 * DAY)),
        least: f(0.3),
    }];
    assert_eq!(sum.check(), Ok(()));
    let nothing = BTreeSet::new();
    assert!(![&one, &two].iter().any(|p| sum.teaches(p, &nothing)));
    let mut local = IdentCert {
        verdict: local(),
        ..sum.clone()
    };
    assert_eq!(local.check(), Err(IdentError::NotLocal));
    // Two directions, and still the two move together.
    local.fisher_rank = 2;
    for (together, right) in [(0.80, true), (0.81, false)] {
        local.max_pair_corr = f(together);
        let error = (!right).then_some(IdentError::NotLocal);
        assert_eq!(local.check().err(), error);
    }
    sum.contrasts[0].weights.insert(param("other"), f(1.0));
    assert_eq!(sum.check(), Err(IdentError::Contrast));
    sum.contrasts[0].weights.clear();
    assert_eq!(sum.check(), Err(IdentError::Contrast));
}

/// Two tests are needed together. One of them earns nothing.
#[test]
fn a_design_counts_when_all_of_it_was_delivered() {
    let run = |n: u8| TestExecutionRef(Digest32::of_content(&[n]));
    let kind = |name: &str| TestRunKind::parse(name).unwrap();
    let design = QualifyingDesign {
        purchases: vec![kind("fcc.riser-step"), kind("fcc.feed-step")],
        executions: vec![run(1), run(2)],
        observations: vec![channel("fcc.ron")],
        detection_time: SimDurationNs(60 * DAY),
    };
    let theta = param("theta");
    let with = |design: &QualifyingDesign| {
        let verdict = IdentVerdict::IdentifiableWithTest(vec![design.clone()]);
        cert(&["theta"], 0, verdict)
    };
    let tested = with(&design);
    assert_eq!(tested.check(), Ok(()));
    for (done, learned) in [
        (&[][..], false),
        (&[1][..], false),
        (&[2, 3][..], false),
        (&[1, 2][..], true),
        (&[1, 2, 3][..], true),
    ] {
        let done = done.iter().map(|&n| run(n)).collect();
        assert_eq!(tested.teaches(&theta, &done), learned, "{done:?}");
        assert!(!tested.teaches(&param("another"), &done));
    }
    let both = BTreeSet::from([run(1), run(2)]);
    let late = QualifyingDesign {
        detection_time: SimDurationNs(91 * DAY),
        ..design.clone()
    };
    assert!(!with(&late).teaches(&theta, &both));
    let broken: [fn(&mut QualifyingDesign); 4] = [
        |d| d.executions.truncate(1),
        |d| d.executions[1] = d.executions[0],
        |d| d.observations.clear(),
        |d| {
            d.purchases.clear();
            d.executions.clear();
        },
    ];
    for (n, breaks) in broken.iter().enumerate() {
        let mut design = design.clone();
        breaks(&mut design);
        assert_eq!(with(&design).check(), Err(IdentError::Design), "{n}");
    }
    let none = cert(&["theta"], 0, IdentVerdict::IdentifiableWithTest(vec![]));
    assert_eq!(none.check(), Err(IdentError::Design));
}

#[test]
fn a_certificate_that_contradicts_itself_is_no_certificate() {
    let good = cert(&["a", "b"], 1, IdentVerdict::ByDesignUnidentifiable);
    assert_eq!(good.check(), Ok(()));
    type Break = (fn(&mut IdentCert), IdentError);
    let broken: [Break; 9] = [
        (|c| c.k = 3, IdentError::Params),
        (
            |c| {
                c.params[1] = c.params[0].clone();
                c.detection_time.remove(&param("b"));
            },
            IdentError::Params,
        ),
        (|c| c.params[1] = param("c"), IdentError::Params),
        (|c| c.detection_time.clear(), IdentError::Params),
        (
            |c| {
                c.k = 0;
                c.params.clear();
                c.detection_time.clear();
            },
            IdentError::Params,
        ),
        (|c| c.horizon = SimDurationNs(0), IdentError::Horizon),
        (|c| c.fisher_rank = 3, IdentError::Rank),
        (|c| c.max_pair_corr = f(1.1), IdentError::Correlation),
        (|c| c.max_pair_corr = f(f64::NAN), IdentError::Correlation),
    ];
    for (n, (breaks, error)) in broken.iter().enumerate() {
        let mut cert = good.clone();
        breaks(&mut cert);
        assert_eq!(cert.check(), Err(*error), "{n}");
        assert_ne!(cert.canonical_bytes(), good.canonical_bytes(), "{n}");
    }
}

/// The fields of the plan's sketches, in their order (§24.7).
#[test]
fn the_certificate_has_the_fields_of_the_plan() {
    assert_eq!(
        IdentCert::FIELDS.join(" "),
        "world params channels horizon fisher_rank k max_pair_corr contrasts detection_time verdict equivalence perturbation_digest"
    );
    assert_eq!(
        EquivalenceClassReport::FIELDS.join(" "),
        "method admissible classes decision_relevant"
    );
    assert_eq!(
        QualifyingDesign::FIELDS.join(" "),
        "purchases executions observations detection_time"
    );
}
