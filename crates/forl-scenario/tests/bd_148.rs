//! BD-148: the weights of all six kinds of law against a second program, and what may be said from them.

use forl_gym_contract::{
    AtRiskRule, AxisId, AxisKey, BatteryId, C1Float, ChannelRef, Commitments, DesignId, Digest32,
    EquipId, HazardForm, HazardLawDecl, LawKind, ModeId, RepairRule, SeedBlockId, SimDurationNs,
    SimTimeNs, Stop, WorkMeter, WorkUnits,
};
use forl_runtime::{BudgetLedger, JobBudget, JobBudgetDecl, RetryPolicy, RootSeed, ScratchQuota};
use forl_scenario::*;
use serde_json::Value;

const YEAR: i64 = 31_536_000_000_000_000;

fn family(name: &str) -> HazardFamily {
    HazardFamily::parse(name).unwrap()
}

fn id(name: &str) -> SetId {
    SetId::parse(name).unwrap()
}

fn law(kind: LawKind, form: HazardForm, repair: RepairRule) -> HazardLawDecl {
    HazardLawDecl::new(
        kind,
        form,
        SimDurationNs(YEAR),
        repair,
        AtRiskRule::WhileInService,
    )
    .unwrap()
}

fn constant(rate: f64) -> HazardForm {
    let rate = C1Float::new(rate);
    HazardForm::Constant { rate }
}

fn poisson(rate: f64) -> HazardLawDecl {
    law(
        LawKind::HomogeneousPoisson,
        constant(rate),
        RepairRule::MinimalRepair,
    )
}

fn first(rate: f64) -> HazardLawDecl {
    law(
        LawKind::CensoredFirstFailure,
        constant(rate),
        RepairRule::FirstFailure,
    )
}

fn tilt(natural: HazardLawDecl, stressed: HazardLawDecl) -> Tilt {
    Tilt::new(family("furnace-tubes"), natural, stressed).unwrap()
}

fn years(n: f64) -> Watched {
    Watched::new_item(SimTimeNs(0), SimTimeNs((n * YEAR as f64) as i64))
}

/// Failed at the end of its exposure.
fn failed(n: f64) -> Watched {
    let mut path = years(n);
    path.failures.push(path.spans[0].to);
    path
}

fn set(tilt: &Tilt) -> ScenarioSet {
    ScenarioSet::stressed(id("st-furnace"), vec![tilt.clone()]).unwrap()
}

fn near(found: f64, want: f64, relative: f64) {
    assert!(
        (found - want).abs() <= relative * want.abs(),
        "{found} where {want} is right"
    );
}

/// As much as it takes.
struct Free;

impl WorkMeter for Free {
    fn charge(&mut self, _: WorkUnits) -> Result<(), Stop> {
        Ok(())
    }

    fn remaining(&self) -> WorkUnits {
        WorkUnits(u64::MAX)
    }
}

fn weigh(tilt: &Tilt, episodes: Vec<(Watched, f64)>) -> Sample {
    Sample::weigh(&set(tilt), episodes, &mut Free).unwrap()
}

fn draws(design: &str, season: u32) -> Draws {
    let design = DesignId::parse(design).unwrap();
    let tree = SetDraws::new(RootSeed::from_label("bd-148"), &design, &block("block-1"));
    tree.draws(AxisId::Equipment, life(), season).unwrap()
}

fn block(name: &str) -> SeedBlockId {
    SeedBlockId::parse(name).unwrap()
}

fn life() -> AxisKey {
    AxisKey::Life {
        equipment: EquipId::parse("H-101").unwrap(),
        mode: ModeId::parse("tube-rupture").unwrap(),
        renewal: 0,
    }
}

// --- the second program's laws ---

fn number(value: &Value) -> f64 {
    value.as_str().unwrap().parse().unwrap()
}

fn form(value: &Value) -> HazardForm {
    let c1 = |value: &Value| C1Float::new(number(value));
    if let Some(rows) = value["table"].as_array() {
        let row = |row: &Value| (SimTimeNs(row[0].as_i64().unwrap()), c1(&row[1]));
        HazardForm::Table(rows.iter().map(row).collect())
    } else if value["scale"].is_string() {
        HazardForm::Power {
            scale: c1(&value["scale"]),
            shape: c1(&value["shape"]),
        }
    } else if value["chance"].is_string() {
        HazardForm::Chance {
            chance: c1(&value["chance"]),
        }
    } else if let Some(weights) = value["weights"].as_object() {
        let weight = |(name, w): (&String, &Value)| (ChannelRef::parse(name).unwrap(), c1(w));
        HazardForm::Proportional {
            base: Box::new(form(&value["base"])),
            weights: weights.iter().map(weight).collect(),
        }
    } else {
        constant(number(&value["rate"]))
    }
}

fn path(value: &Value) -> Watched {
    let time = |value: &Value| SimTimeNs(value.as_i64().unwrap());
    let times = |value: &Value| value.as_array().unwrap().iter().map(time).collect();
    let span = |value: &Value| Span {
        from: time(&value[0]),
        to: time(&value[1]),
        channels: value[2]
            .as_object()
            .unwrap()
            .iter()
            .map(|(name, x)| (ChannelRef::parse(name).unwrap(), C1Float::new(number(x))))
            .collect(),
    };
    Watched {
        age: SimDurationNs(value["age"].as_i64().unwrap()),
        spans: value["spans"]
            .as_array()
            .unwrap()
            .iter()
            .map(span)
            .collect(),
        failures: times(&value["failures"]),
        replaced: times(&value["replaced"]),
    }
}

struct Reference {
    name: String,
    tilt: Tilt,
    row: Value,
}

fn references() -> Vec<Reference> {
    const TEXT: &str = include_str!("../../../tests/fixtures/bd_148/laws.json");
    let rows: Vec<Value> = serde_json::from_str(TEXT).unwrap();
    let read = |row: Value| {
        let kind = match row["kind"].as_str().unwrap() {
            "HomogeneousPoisson" => LawKind::HomogeneousPoisson,
            "Nhpp" => LawKind::Nhpp,
            "CensoredFirstFailure" => LawKind::CensoredFirstFailure,
            "Renewal" => LawKind::Renewal,
            "ConditionDependent" => LawKind::ConditionDependent,
            "BernoulliYear" => LawKind::BernoulliYear,
            other => panic!("{other}"),
        };
        let repair = match row["repair"].as_str().unwrap() {
            "MinimalRepair" => RepairRule::MinimalRepair,
            "FirstFailure" => RepairRule::FirstFailure,
            "Renewal" => RepairRule::Renewal,
            other => panic!("{other}"),
        };
        let of = |side: &str| law(kind, form(&row[side]), repair);
        Reference {
            name: row["name"].as_str().unwrap().to_owned(),
            tilt: tilt(of("natural"), of("stressed")),
            row,
        }
    };
    rows.into_iter().map(read).collect()
}

// --- the weight of a path ---

#[test]
fn known_answer_five_year() {
    let five = tilt(poisson(0.02), poisson(0.25));
    let quiet = five.log_weight(&years(5.0)).unwrap().exp();
    near(quiet, 3.158_192_91, 2e-9);
    let never = |law| (-expected_failures(law, &years(5.0)).unwrap()).exp();
    let (natural, stressed) = (never(five.target()), never(five.proposal()));
    near(natural, 0.904_837_42, 5e-9);
    near(stressed * quiet, natural, 1e-14);
    // A weight capped at 2 leads somewhere else.
    near(stressed * quiet.min(2.0), 0.573_009_59, 1e-8);
}

#[test]
fn first_failure_0_25yr() {
    let tube = tilt(first(0.3), first(2.0));
    let weight = tube.log_weight(&failed(0.25)).unwrap().exp();
    near(weight, 0.15 * 0.425_f64.exp(), 1e-14);
    assert_eq!(format!("{weight:.3}"), "0.229");
    // A whole year of exposure after the failure is the mistake that gives 0.821.
    let mut mistaken = years(1.0);
    mistaken.failures.push(SimTimeNs(YEAR / 4));
    let fixed = tilt(poisson(0.3), poisson(2.0))
        .log_weight(&mistaken)
        .unwrap();
    assert_eq!(format!("{:.3}", fixed.exp()), "0.821");
    assert_eq!(tube.log_weight(&mistaken), Err(PathError::AfterTheEnd));
}

#[test]
fn six_law_reference() {
    let (mut kinds, mut paths) = (Vec::new(), 0);
    for Reference { name, tilt, row } in references() {
        for given in row["paths"].as_array().unwrap() {
            let (found, want) = (
                tilt.log_weight(&path(given)).unwrap(),
                number(&given["log_weight"]),
            );
            assert!(
                (found - want).abs() <= 1e-12,
                "{name}: {found} where {want} is right"
            );
            paths += 1;
        }
        kinds.push(tilt.target().kind());
    }
    kinds.sort_unstable();
    kinds.dedup();
    assert_eq!((kinds.len(), paths), (6, 22));
}

#[test]
fn ess_ex_ante() {
    for Reference { name, tilt, row } in references() {
        let plan = &row["plan"];
        if plan.is_null() {
            continue;
        }
        let found = tilt.second_moment(&path(plan)).unwrap();
        let want = plan["second_moment"].as_f64().unwrap();
        println!("told {name}: mean of w² {found:.6}, second program {want:.6}");
        // Where a renewal starts an item's age again, there is a bound instead of the mean.
        let bound = matches!(&*name, "renewal" | "infant failures");
        assert!(found >= want * (1.0 - 1e-9), "{name}: {found} below {want}");
        near(found, want, if bound { 1e-3 } else { 1e-9 });
    }
    let one = tilt(poisson(0.3), poisson(2.0))
        .ess_ex_ante(&years(1.0))
        .unwrap();
    assert_eq!(format!("{one:.3} {:.3}", one * one), "0.236 0.056");
}

/// The mean weight of paths that the stressed law gives is 1, and that of paths which the natural law gives is the mean of w².
#[test]
fn normalization() {
    const N: u32 = 4000;
    for (k, Reference { name, tilt, row }) in references().into_iter().enumerate() {
        let plan = if row["plan"].is_null() {
            path(&row["paths"][0])
        } else {
            path(&row["plan"])
        };
        let plan = Watched {
            failures: Vec::new(),
            ..plan
        };
        let mean_weight = |law: &HazardLawDecl, season: u32| {
            let mut stream = draws("normalization", season);
            let weights: Vec<f64> = (0..N)
                .map(|_| {
                    tilt.log_weight(&stream.path(law, &plan).unwrap())
                        .unwrap()
                        .exp()
                })
                .collect();
            let mean = weights.iter().sum::<f64>() / f64::from(N);
            let squares = weights.iter().map(|w| (w - mean).powi(2)).sum::<f64>();
            (mean, (squares / f64::from(N - 1) / f64::from(N)).sqrt())
        };
        let (mean, error) = mean_weight(tilt.proposal(), 2 * k as u32);
        println!("told {name}: mean weight {mean:.4} ± {error:.4} of {N} paths");
        assert!(
            (mean - 1.0).abs() <= 3.0 * error,
            "{name}: {mean} ± {error}"
        );
        if let Ok(most) = tilt.second_moment(&plan) {
            let (mean, error) = mean_weight(tilt.target(), 2 * k as u32 + 1);
            assert!(
                (mean - most).abs() <= 4.0 * error,
                "{name}: {mean} ± {error} for {most}"
            );
        }
    }
}

/// The quiet-year factor (1 − p)/(1 − q) belongs to one draw a year. For a rate it is wrong, and the mean weight shows it.
#[test]
fn bernoulli_substitution_mutant() {
    let chance = |p: f64| {
        let chance = C1Float::new(p);
        law(
            LawKind::BernoulliYear,
            HazardForm::Chance { chance },
            RepairRule::MinimalRepair,
        )
    };
    let (rate, yearly) = (
        tilt(poisson(0.02), poisson(0.25)),
        tilt(chance(0.02), chance(0.25)),
    );
    let quiet = yearly.log_weight(&years(5.0)).unwrap().exp();
    assert_eq!(format!("{quiet:.2}"), "3.81");
    near(
        (0.75_f64.powi(5) * quiet).ln(),
        0.98_f64.powi(5).ln(),
        1e-12,
    );
    assert!((quiet / 3.158_192_91 - 1.0).abs() > 0.2);
    let mut stream = draws("mutant", 0);
    let n = 4000;
    let (mut right, mut wrong) = (Vec::new(), Vec::new());
    for _ in 0..n {
        let path = stream.path(rate.proposal(), &years(5.0)).unwrap();
        right.push(rate.log_weight(&path).unwrap().exp());
        wrong.push(0.08_f64.powi(path.failures.len() as i32) * quiet);
    }
    let off = |weights: &[f64]| {
        let mean = weights.iter().sum::<f64>() / f64::from(n);
        let squares = weights.iter().map(|w| (w - mean).powi(2)).sum::<f64>();
        (mean - 1.0).abs() / (squares / f64::from(n - 1) / f64::from(n)).sqrt()
    };
    assert!(
        off(&right) < 3.0 && off(&wrong) > 6.0,
        "{} {}",
        off(&right),
        off(&wrong)
    );
}

// --- what is no tilt ---

#[test]
fn two_family_tilt_refused() {
    let (natural, stressed) = (poisson(0.3), poisson(2.0));
    let other = Tilt::new(family("hurricane"), natural.clone(), stressed.clone()).unwrap();
    let error =
        ScenarioSet::stressed(id("st-two"), vec![tilt(natural, stressed), other]).unwrap_err();
    let refusal = error.refusal().unwrap();
    assert_eq!((refusal.code().value(), refusal.exit().value()), (715, 3));
    assert_eq!(
        (refusal.subcase(), refusal.raised_by()),
        (Some("two_family_tilt"), "forl-scenario")
    );
    for name in ["st-two", "furnace-tubes", "hurricane"] {
        assert!(error.to_string().contains(name), "{error}");
    }
    let twice = tilt(poisson(0.3), poisson(2.0));
    let same = ScenarioSet::stressed(id("st-twice"), vec![twice.clone(), twice]);
    assert_eq!(same, Err(ScenarioError::NotOneTilt));
    assert_eq!(
        ScenarioSet::stressed(id("st-none"), vec![]),
        Err(ScenarioError::NotOneTilt)
    );
}

#[test]
fn a_tilt_covers_the_natural_law_and_leaves_the_agent_out() {
    let new = |natural, stressed| Tilt::new(family("f"), natural, stressed).unwrap_err();
    assert_eq!(new(poisson(0.3), poisson(0.0)), TiltError::Support);
    assert!(Tilt::new(family("f"), poisson(0.0), poisson(1.0)).is_ok());
    let table = |rows: &[(i64, f64)]| {
        let row = |(since, rate): &(i64, f64)| (SimTimeNs(*since), C1Float::new(*rate));
        let form = HazardForm::Table(rows.iter().map(row).collect());
        law(LawKind::Nhpp, form, RepairRule::MinimalRepair)
    };
    // The stressed rate is nothing for a while in which the natural one is not.
    assert_eq!(
        new(table(&[(0, 0.1)]), table(&[(0, 1.0), (5, 0.0), (9, 1.0)])),
        TiltError::Support
    );
    assert_eq!(
        new(table(&[(0, 0.1)]), table(&[(5, 1.0)])),
        TiltError::Support
    );
    assert!(
        Tilt::new(
            family("f"),
            table(&[(0, 0.1), (5, 0.0)]),
            table(&[(0, 1.0), (5, 0.0)])
        )
        .is_ok()
    );
    let chance = |p: f64| {
        let chance = C1Float::new(p);
        law(
            LawKind::BernoulliYear,
            HazardForm::Chance { chance },
            RepairRule::MinimalRepair,
        )
    };
    assert_eq!(new(chance(0.1), chance(1.0)), TiltError::Support);
    assert_eq!(new(chance(0.1), chance(0.0)), TiltError::Support);
    assert_eq!(new(poisson(0.3), first(2.0)), TiltError::NotOneProcess);
    let fouled = |weight: f64| {
        let weights = vec![(ChannelRef::parse("fouling").unwrap(), C1Float::new(weight))];
        let base = Box::new(constant(0.1));
        let form = HazardForm::Proportional { base, weights };
        law(LawKind::ConditionDependent, form, RepairRule::MinimalRepair)
    };
    assert_eq!(new(fouled(0.5), fouled(0.9)), TiltError::StateDependent);
}

#[test]
fn what_is_no_path_of_a_law() {
    let rate = tilt(poisson(0.3), poisson(2.0));
    let weight = |path: &Watched| rate.log_weight(path).unwrap_err();
    let mut late = years(1.0);
    late.failures.push(SimTimeNs(YEAR + 1));
    assert_eq!(weight(&late), PathError::NotAtRisk);
    late.failures[0] = SimTimeNs(0);
    assert_eq!(weight(&late), PathError::NotAtRisk);
    late.failures = vec![SimTimeNs(9), SimTimeNs(9)];
    assert_eq!(weight(&late), PathError::Order);
    assert_eq!(weight(&years(0.0)), PathError::Order);
    let always = |rate| {
        let (kind, repair) = (LawKind::HomogeneousPoisson, RepairRule::MinimalRepair);
        let per = SimDurationNs(YEAR);
        HazardLawDecl::new(kind, constant(rate), per, repair, AtRiskRule::Always).unwrap()
    };
    let mut gap = years(1.0);
    gap.spans.push(Span {
        from: SimTimeNs(2 * YEAR),
        to: SimTimeNs(3 * YEAR),
        channels: vec![],
    });
    near(rate.log_weight(&gap).unwrap(), 3.4, 1e-14);
    assert_eq!(
        tilt(always(0.3), always(2.0)).log_weight(&gap),
        Err(PathError::Gap)
    );
    let chance = |p: f64| {
        let chance = C1Float::new(p);
        law(
            LawKind::BernoulliYear,
            HazardForm::Chance { chance },
            RepairRule::MinimalRepair,
        )
    };
    let yearly = tilt(chance(0.1), chance(0.3));
    assert_eq!(yearly.log_weight(&years(1.5)), Err(PathError::Years));
    // What the natural law cannot give weighs nothing.
    let never = tilt(poisson(0.0), poisson(1.0));
    assert_eq!(never.log_weight(&failed(1.0)), Ok(f64::NEG_INFINITY));
    // Nobody can bound a pair of ageing laws of two shapes whose clock starts again.
    let ageing = |shape: f64| {
        let (scale, shape) = (C1Float::new(0.5), C1Float::new(shape));
        law(
            LawKind::Renewal,
            HazardForm::Power { scale, shape },
            RepairRule::Renewal,
        )
    };
    let two = tilt(ageing(2.0), ageing(1.5));
    assert_eq!(two.second_moment(&years(1.0)), Err(TiltError::NoBound));
    assert_eq!(
        rate.second_moment(&failed(1.0)),
        Err(TiltError::Path(PathError::Planned))
    );
}

// --- what may be said ---

/// Episodes that the stressed law gives, with 1 for each that had a failure.
fn run(tilt: &Tilt, plan: &Watched, n: usize, design: &str) -> Vec<(Watched, f64)> {
    let mut stream = draws(design, 7);
    let episode = |_| {
        let path = stream.path(tilt.proposal(), plan).unwrap();
        let outcome = f64::from(u8::from(!path.failures.is_empty()));
        (path, outcome)
    };
    (0..n).map(episode).collect()
}

#[test]
fn a_stressed_set_finds_the_natural_frequency() {
    let mild = tilt(poisson(0.02), poisson(0.06));
    let plan = years(1.0);
    let sample = weigh(&mild, run(&mild, &plan, 1000, "finds"));
    let estimate = sample.estimate(&plan, 0.05).unwrap();
    let Reading::Natural(found) = estimate.reading() else {
        panic!("{:?}", estimate.reading())
    };
    let truth = 1.0 - (-0.02_f64).exp();
    println!(
        "told: {:.5} ± {:.5}, in truth {truth:.5}",
        found.mean, found.standard_error
    );
    assert!((found.mean - truth).abs() <= 3.0 * found.standard_error);
    // A natural set of the same size knows it less well.
    assert!(found.standard_error < 0.8 * (truth * (1.0 - truth) / 1000.0).sqrt());
    let law = estimate.receipt();
    assert_eq!(
        (law.law_kind, law.target),
        (LawKind::HomogeneousPoisson, mild.target().law_ref())
    );
    assert_eq!(law.proposal, mild.proposal().law_ref());
    assert_eq!(law.ess_ex_ante.value(), mild.ess_ex_ante(&plan).unwrap());
    let weights: Vec<f64> = sample.log_weights().map(f64::exp).collect();
    let squares = weights.iter().map(|w| w * w).sum::<f64>();
    near(
        law.ess_ex_post.value(),
        weights.iter().sum::<f64>().powi(2) / squares / 1000.0,
        1e-12,
    );
    println!(
        "told: ess ex ante {:.4}, ex post {:.4}",
        law.ess_ex_ante.value(),
        law.ess_ex_post.value()
    );
}

#[test]
fn below_a_fifth_only_the_stressed_law_speaks() {
    let hard = tilt(poisson(0.3), poisson(2.4));
    let plan = years(1.0);
    let before = hard.ess_ex_ante(&plan).unwrap();
    assert!((0.14..0.17).contains(&before), "{before}");
    let sample = weigh(&hard, run(&hard, &plan, 1000, "withheld"));
    let estimate = sample.estimate(&plan, 1.0).unwrap();
    let Reading::OnlyUnderStress { law, mean } = estimate.reading() else {
        panic!()
    };
    assert_eq!(law, hard.proposal().law_ref());
    // The plain mean of the stressed worlds, and it is not the natural one.
    assert!((mean.mean - (1.0 - (-2.4_f64).exp())).abs() <= 3.0 * mean.standard_error);
    println!(
        "told: ess ex ante {before:.3}, under stress {:.3}, natural {:.3}",
        mean.mean,
        1.0 - (-0.3_f64).exp()
    );
}

/// Ten years of their own, seven of them quiet, two with one failure and one with two. Under half the natural rate of 0.6 a year a path of n failures weighs
/// 2^n·e^−0.3. So the mean number of failures is 1.2·e^−0.3, and its standard error 0.8·e^−0.3. The heaviest path weighs 2.96, and that counts in full.
#[test]
fn no_weight_is_capped() {
    let half = tilt(poisson(0.6), poisson(0.3));
    let year = |failures: i64| {
        let mut path = years(1.0);
        path.failures = (1..=failures).map(|n| SimTimeNs(n * 1_000)).collect();
        (path, failures as f64)
    };
    let counts = [0, 0, 0, 0, 0, 0, 0, 1, 1, 2];
    let sample = weigh(&half, counts.map(year).to_vec());
    let estimate = sample.estimate(&years(1.0), 0.7).unwrap();
    let Reading::Natural(found) = estimate.reading() else {
        panic!("{:?}", estimate.reading())
    };
    let quiet = (-0.3_f64).exp();
    near(found.mean, 1.2 * quiet, 1e-12);
    near(found.standard_error, 0.8 * quiet, 1e-12);
    // That path carries two thirds of the sum, and less was allowed here.
    near(
        estimate.receipt().tail_conditions.heaviest.value(),
        2.0 / 3.0,
        1e-12,
    );
    let strict = sample.estimate(&years(1.0), 0.6).unwrap();
    assert_eq!(strict.reading(), Reading::Indeterminate(Doubt::HeavyTail));
}

/// Either effective size alone withholds the estimate: the one before the run, because a sample that missed the failures looks healthy, and the one after it,
/// because a single heavy path can spoil a good plan.
#[test]
fn either_effective_size_is_enough_to_withhold() {
    let withheld = |tilt: &Tilt, episodes: Vec<(Watched, f64)>| {
        let estimate = weigh(tilt, episodes).estimate(&years(1.0), 1.0).unwrap();
        assert!(
            matches!(estimate.reading(), Reading::OnlyUnderStress { .. }),
            "{:?}",
            estimate.reading()
        );
        let law = estimate.receipt();
        (law.ess_ex_ante.value(), law.ess_ex_post.value())
    };
    let hard = tilt(poisson(0.1), poisson(2.2));
    let (before, after) = withheld(&hard, vec![(years(1.0), 0.0); 20]);
    assert!(before < 0.14 && after == 1.0, "{before} {after}");
    let half = tilt(poisson(0.6), poisson(0.3));
    let mut heavy = years(1.0);
    heavy.failures = (1..=12).map(|n| SimTimeNs(n * 1_000)).collect();
    let mut episodes = vec![(years(1.0), 0.0); 19];
    episodes.push((heavy, 1.0));
    let (before, after) = withheld(&half, episodes);
    assert!(before > 0.7 && after < 0.06, "{before} {after}");
}

#[test]
fn a_sample_that_missed_the_failures_is_no_estimate() {
    let five = tilt(poisson(0.02), poisson(0.25));
    let plan = years(5.0);
    let quiet = |n| {
        weigh(&five, vec![(years(5.0), 0.0); n])
            .estimate(&plan, 1.0)
            .unwrap()
    };
    // Every weight is the same, so the sample looks as good as one can. The mean weight is 3.16 and gives it away.
    assert_eq!(quiet(40).receipt().ess_ex_post.value(), 1.0);
    assert_eq!(
        quiet(40).reading(),
        Reading::Indeterminate(Doubt::Normalization)
    );
    assert_eq!(quiet(1).reading(), Reading::Indeterminate(Doubt::NoSpread));
    let mild = tilt(poisson(0.02), poisson(0.06));
    let sample = weigh(&mild, run(&mild, &years(1.0), 1000, "finds"));
    let strict = sample.estimate(&years(1.0), 0.001).unwrap();
    assert_eq!(strict.reading(), Reading::Indeterminate(Doubt::HeavyTail));
    // More exposure than the plan: the effective size was not worked out for it.
    let longer = sample.estimate(&years(0.5), 1.0);
    assert_eq!(
        longer,
        Err(ScenarioError::Tilt(TiltError::Path(PathError::BeyondPlan)))
    );
}

#[test]
fn never_pooled() {
    let natural = ScenarioSet::natural(id("nf"));
    let a = NaturalEstimate::new(&natural, vec![1.0, 2.0]).unwrap();
    let b = NaturalEstimate::new(&natural, vec![6.0]).unwrap();
    let both = a.pool(&b).unwrap().mean();
    assert_eq!(both.mean, 3.0);
    near(both.standard_error, (7.0_f64 / 3.0).sqrt(), 1e-14);
    let other = NaturalEstimate::new(&ScenarioSet::natural(id("nf-2")), vec![1.0]).unwrap();
    assert_eq!(a.pool(&other), Err(ScenarioError::WrongFamily));
    let stressed = set(&tilt(poisson(0.3), poisson(2.0)));
    for set in [
        &stressed,
        &ScenarioSet::replay(id("hc"), Wave::Hcw1),
        &ScenarioSet::foil(id("foil"), Foil::Foil7),
    ] {
        assert_eq!(
            NaturalEstimate::new(set, vec![1.0]),
            Err(ScenarioError::WrongFamily)
        );
    }
    let weighed = Sample::weigh(&natural, vec![(years(1.0), 1.0)], &mut Free);
    assert_eq!(weighed.unwrap_err(), ScenarioError::WrongFamily);
}

// --- two arms ---

fn refused_715(error: &ScenarioError) {
    let refusal = error.refusal().unwrap();
    assert_eq!((refusal.code().value(), refusal.exit().value()), (715, 3));
    assert_eq!(
        (refusal.subcase(), refusal.raised_by()),
        (None, "forl-scenario")
    );
}

fn with<'a>(sample: &'a Sample, estimate: &'a WeightedEstimate) -> Arm<'a> {
    let receipt = Some(estimate.receipt());
    Arm { sample, receipt }
}

/// One arm stays at risk for a year, the other takes the item out after half of it.
#[test]
fn arm_specific_default() {
    let tube = tilt(first(0.3), first(2.0));
    let weight = |path: &Watched| format!("{:.3}", tube.log_weight(path).unwrap().exp());
    assert_eq!(
        [weight(&years(1.0)), weight(&years(0.5))],
        ["5.474", "2.340"]
    );
    assert_eq!(ArmWeightRelation::default(), ArmWeightRelation::ArmSpecific);
}

#[test]
fn arm_specific_unequal_histories_admitted_shared_weight_refused() {
    let tube = tilt(first(0.1), first(0.3));
    let plan = years(1.0);
    let stayed = run(&tube, &plan, 2000, "arms");
    // The same draws, but this arm replaces the tube by a new kind after half a year.
    let half = SimTimeNs(YEAR / 2);
    let cut = |(path, outcome): &(Watched, f64)| {
        let fell = path.failures.first().is_some_and(|t| *t <= half);
        if fell {
            (path.clone(), *outcome)
        } else {
            (years(0.5), 0.0)
        }
    };
    let taken: Vec<_> = stayed.iter().map(cut).collect();
    let (arm, base) = (weigh(&tube, taken), weigh(&tube, stayed.clone()));
    let (a, b) = (
        arm.estimate(&plan, 1.0).unwrap(),
        base.estimate(&plan, 1.0).unwrap(),
    );
    let (a, b) = (&a, &b);
    let found = paired(
        with(&arm, a),
        with(&base, b),
        ArmWeightRelation::ArmSpecific,
    )
    .unwrap();
    let Reading::Natural(mean) = found.reading else {
        panic!("{:?}", found.reading)
    };
    let truth = (-0.1_f64).exp() - (-0.05_f64).exp();
    println!(
        "told: {:.4} ± {:.4}, in truth {truth:.4}",
        mean.mean, mean.standard_error
    );
    assert!((mean.mean - truth).abs() <= 3.0 * mean.standard_error);
    assert_eq!(found.receipts, [a.receipt().digest(), b.receipt().digest()]);
    assert_ne!(found.receipts[0], found.receipts[1]);

    // One weight for both would be wrong, and nothing here makes it.
    refused_715(&common_measure(&arm, &base).unwrap_err());
    let claimed = ArmWeightRelation::CommonMeasure {
        exogenous_process: family("furnace-tubes"),
        test: Digest32::of("bd-148", b"said so"),
    };
    refused_715(&paired(with(&arm, a), with(&base, b), claimed.clone()).unwrap_err());
    refused_715(&paired(with(&base, b), with(&base, b), claimed).unwrap_err());
    // No receipt, or one of other episodes.
    let without = |sample| Arm {
        sample,
        receipt: None,
    };
    let own = ArmWeightRelation::ArmSpecific;
    refused_715(&paired(with(&arm, a), without(&base), own.clone()).unwrap_err());
    refused_715(&paired(without(&arm), with(&base, b), own.clone()).unwrap_err());
    refused_715(&paired(with(&arm, a), with(&base, a), own.clone()).unwrap_err());
    let fewer = weigh(&tube, stayed[..1000].to_vec());
    refused_715(&paired(with(&arm, a), without(&fewer), own).unwrap_err());
}

/// A hurricane comes to both arms. Then one receipt is enough, and the numbers are the same as with two.
#[test]
fn a_process_that_no_arm_moves_has_one_weight() {
    let storm = tilt(poisson(0.2), poisson(0.5));
    let plan = years(1.0);
    let hit = run(&storm, &plan, 1000, "storm");
    let milder = hit
        .iter()
        .map(|(path, y)| (path.clone(), 0.4 * y))
        .collect();
    let (arm, base) = (weigh(&storm, milder), weigh(&storm, hit));
    let (a, b) = (
        arm.estimate(&plan, 1.0).unwrap(),
        base.estimate(&plan, 1.0).unwrap(),
    );
    let relation = common_measure(&arm, &base).unwrap();
    let of = |sample, receipt| Arm { sample, receipt };
    let one = paired(of(&arm, Some(a.receipt())), of(&base, None), relation).unwrap();
    let own = ArmWeightRelation::ArmSpecific;
    let two = paired(
        of(&arm, Some(a.receipt())),
        of(&base, Some(b.receipt())),
        own,
    )
    .unwrap();
    assert_eq!((one.reading, one.receipts.len()), (two.reading, 1));
    let Reading::Natural(mean) = one.reading else {
        panic!()
    };
    let truth = -0.6 * (1.0 - (-0.2_f64).exp());
    assert!((mean.mean - truth).abs() <= 3.0 * mean.standard_error);
}

// --- seeds, sets and budgets ---

#[test]
fn seed_tree_design_keyed() {
    let (a, b) = (
        DesignId::parse("design-a").unwrap(),
        DesignId::parse("design-b").unwrap(),
    );
    let law = poisson(3.0);
    let path = |design: &DesignId, name: &str, season| {
        let tree = SetDraws::new(RootSeed::from_label("root"), design, &block(name));
        let mut stream = tree.draws(AxisId::Equipment, life(), season).unwrap();
        stream.path(&law, &years(4.0)).unwrap()
    };
    // Two batteries of one design hold other commitments. No draw can tell, because only the design goes in.
    let sealed = |truth: &[u8]| Commitments {
        seed_blocks: vec![(block("block-1"), Digest32::of("bd-148", truth))],
        truth: Digest32::of("bd-148", truth),
        baseline_results: Digest32::of("bd-148", b"baselines"),
    };
    assert_ne!(
        BatteryId::derive(&a, &sealed(b"1")),
        BatteryId::derive(&a, &sealed(b"2"))
    );
    assert_eq!(path(&a, "block-1", 1), path(&a, "block-1", 1));
    let others = [
        path(&b, "block-1", 1),
        path(&a, "block-2", 1),
        path(&a, "block-1", 2),
    ];
    assert!(others.iter().all(|other| *other != path(&a, "block-1", 1)));
    let tree = SetDraws::new(RootSeed::from_label("root"), &a, &block("block-1"));
    assert!(tree.draws(AxisId::Weather, life(), 1).is_err());
}

#[test]
fn a_set_is_named_by_what_it_draws() {
    let stressed = |rate| set(&tilt(poisson(0.3), poisson(rate))).reference();
    let sets = [
        ScenarioSet::natural(id("st-furnace")).reference(),
        stressed(2.0),
        stressed(1.9),
        ScenarioSet::replay(id("st-furnace"), Wave::Hcw1).reference(),
        ScenarioSet::replay(id("st-furnace"), Wave::Hcw2).reference(),
        ScenarioSet::foil(id("st-furnace"), Foil::Foil5).reference(),
    ];
    for (i, one) in sets.iter().enumerate() {
        assert!(sets[i + 1..].iter().all(|other| other != one));
    }
    assert_eq!(stressed(2.0), stressed(2.0));
    assert!(Foil::Foil5.in_defective_world() && !Foil::Foil7.in_defective_world());
    assert_eq!(
        ScenarioSet::hidden(id("ms"), vec![]),
        Err(ScenarioError::NothingHidden)
    );
    assert_eq!(SetId::parse("Two words"), None);
    assert_eq!(HazardFamily::parse(""), None);
}

#[test]
fn weighing_is_paid_from_a_declared_budget() {
    let undeclared = BudgetLedger::new(None, 1).unwrap_err();
    assert_eq!(undeclared.refusal().unwrap().code().value(), 919);
    let budget = |work| {
        JobBudget::new(JobBudgetDecl {
            cores: 1,
            mem_bytes: 1 << 20,
            wall_ns: 1_000_000_000,
            work: WorkUnits(work),
            poll_quota: 100,
            priority: 0,
            retries: RetryPolicy::new(1).unwrap(),
            scratch: ScratchQuota::new(0, 0),
        })
        .unwrap()
    };
    let rate = tilt(poisson(0.3), poisson(2.0));
    let episodes = vec![(years(1.0), 0.0), (failed(1.0), 1.0)];
    let weighed = |work| {
        let mut ledger = BudgetLedger::new(Some(budget(work)), 1).unwrap();
        let mut probe = || false;
        let mut attempt = ledger.begin_attempt(&mut probe).unwrap();
        let sample = Sample::weigh(&set(&rate), episodes.clone(), &mut attempt).map(|_| ());
        let error = attempt.terminal_error().and_then(|e| e.refusal().cloned());
        (sample, error.map(|refusal| refusal.code().value()))
    };
    // One unit for each episode and one for the failure.
    assert_eq!(weighed(3), (Ok(()), None));
    assert_eq!(
        weighed(2),
        (Err(ScenarioError::Stopped(Stop::Budget)), Some(903))
    );
}
