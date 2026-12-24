//! Price a faster assay with the same two possible refinery operations.
//! Illustrative USD per parcel. No calibrated assay law is implied.
use forl_opt::{Budget, policy::Policy, report};
use forl_plan::scenario::{Decision, History, InfoKey, Scenario, SimTimeNs, Tree};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Variable};

fn id(name: &str) -> Digest32 {
    Digest32::of("forl.assay-value.example.v1", name.as_bytes())
}
fn day(d: i64) -> SimTimeNs {
    SimTimeNs(d * 86_400_000_000_000)
}
fn n(i: i128) -> Q {
    Q::integer(i)
}

fn history(assay: &str, release: i64) -> History {
    let result = InfoKey::purchased(id("sulfur"), id(assay), day(0), day(0), day(release)).unwrap();
    History::new(vec![result]).unwrap()
}

fn tree(release: i64) -> Tree {
    let cases = [("sweet", 1), ("sour", 4)].map(|(assay, load)| {
        let columns =
            [("buy", -1000), ("polish", 1400), ("export", 600)].map(|(name, profit)| Variable {
                name: name.into(),
                lower: Q::ZERO,
                upper: Some(Q::ONE),
                profit: n(profit),
            });
        // One unit of polishing service can upgrade a whole sweet cargo
        // or one quarter of a sour cargo. Every remaining unit is exported.
        let rows = vec![
            Row {
                name: "oil".into(),
                terms: vec![(0, n(-1)), (1, n(1)), (2, n(1))],
                sense: Sense::Equal,
                rhs: Q::ZERO,
            },
            Row {
                name: "polisher".into(),
                terms: vec![(1, n(load))],
                sense: Sense::AtMost,
                rhs: Q::ONE,
            },
        ];
        Scenario {
            id: id(assay),
            probability: Q::new(1, 2).unwrap(),
            history: history(assay, release),
            problem: Problem::new(id(assay), columns.to_vec(), rows).unwrap(),
        }
    });
    Tree::new(
        cases.to_vec(),
        vec![
            Decision::at(day(1)),
            Decision::at(day(3)),
            Decision::at(day(3)),
        ],
    )
    .unwrap()
}

fn solve(model: &Tree) -> Policy<'_> {
    let mut meter = Budget::new(10_000);
    let policy = Policy::solve(model, &[(0, Q::ONE)], 128, &mut meter).unwrap();
    let basis = report::Basis::new(
        id("offer"),
        day(0),
        model.problem().context(),
        id("USD"),
        Q::ONE,
    );
    let proof = report::batch(
        model.problem(),
        policy.projection(),
        policy.expanded_steps(),
        basis,
        &mut meter,
    )
    .unwrap();
    let checked = report::attach_policy(proof, model).unwrap();
    checked.require_optimal().unwrap();
    assert_eq!(checked.nonanticipativity(), Some(policy.information()));
    policy
}

fn main() {
    let early = tree(1);
    let ordinary = tree(2);
    let late = tree(4);
    let rush = solve(&early);
    let routine = solve(&ordinary);
    let delayed = solve(&late);
    println!("lane=synthetic gate_eligible=false uncalibrated=true currency=USD");
    for (day_released, plan) in [(4, &delayed), (2, &routine), (1, &rush)] {
        println!(
            "release_day={day_released} expected={} fractional_gain={}",
            plan.information().expected().round_even(),
            plan.projection().loss().round_even()
        );
        for assay in ["sweet", "sour"] {
            let observed = history(assay, day_released);
            let purchase = plan.dispatch().at(day(1), &observed).unwrap();
            let operation = plan.dispatch().at(day(3), &observed).unwrap();
            println!(
                "  realized={assay} buy={} polish_pct={} export_pct={}",
                purchase[0].amount.num(),
                operation[0].amount.mul(n(100)).unwrap().round_even(),
                operation[1].amount.mul(n(100)).unwrap().round_even()
            );
        }
    }
    println!(
        "rush_break_even={} net_at_80={}",
        rush.advantage(&routine, Q::ZERO).unwrap().round_even(),
        rush.advantage(&routine, n(80)).unwrap().round_even()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use forl_opt::policy::PolicyError;

    #[test]
    fn test_price_depends_on_which_commitments_are_still_open() {
        let (a, b, c) = (tree(1), tree(2), tree(4));
        let (rush, ordinary, late) = (solve(&a), solve(&b), solve(&c));
        assert_eq!(late.information().expected(), Q::ZERO);
        // Buying 1/4 of the parcel looks profitable but cannot execute.
        assert_eq!(late.projection().loss(), n(100));
        assert_eq!(ordinary.information().realized(), &[n(400), n(-200)]);
        assert_eq!(rush.information().realized(), &[n(400), n(0)]);
        assert_eq!(ordinary.advantage(&late, Q::ZERO), Ok(n(100)));
        assert_eq!(rush.advantage(&ordinary, n(80)), Ok(n(20)));
        assert_eq!(rush.advantage(&ordinary, n(101)), Ok(n(-1)));
        assert_eq!(
            ordinary.advantage(&rush, Q::ZERO),
            Err(PolicyError::Incomparable)
        );
    }

    #[test]
    fn actor_looks_up_only_the_observed_prefix_and_fails_on_unknown_results() {
        let model = tree(2);
        let plan = solve(&model);
        let dispatch = plan.dispatch();
        let absent = History::default();
        let sour = history("sour", 2);
        let before = dispatch.at(day(1), &absent).unwrap();
        assert_eq!(before, dispatch.at(day(1), &sour).unwrap());
        assert_eq!(before[0].amount, Q::ONE);
        assert_eq!(
            dispatch.at(day(3), &sour).unwrap()[0].amount,
            Q::new(1, 4).unwrap()
        );
        assert_eq!(
            dispatch.at(day(3), &history("sweet", 2)).unwrap()[0].amount,
            Q::ONE
        );
        assert_eq!(
            dispatch.at(day(3), &absent),
            Err(PolicyError::UnknownHistory)
        );
        assert_eq!(
            dispatch.at(day(3), &history("unknown", 2)),
            Err(PolicyError::UnknownHistory)
        );
        assert_eq!(dispatch.at(day(2), &sour), Err(PolicyError::UnknownTime));
    }

    #[test]
    fn reject_a_changed_price_or_fractional_purchase_as_signal_value() {
        let normal = tree(2);
        let faster = tree(1);
        let baseline = solve(&normal);
        let fractional = Policy::solve(&faster, &[], 10, &mut Budget::new(1000)).unwrap();
        assert_eq!(
            fractional.advantage(&baseline, Q::ZERO),
            Err(PolicyError::Incomparable)
        );
        let mut cases = faster.scenarios().to_vec();
        let p = &cases[0].problem;
        let mut vars = p.variables().to_vec();
        vars[1].profit = n(2000);
        cases[0].problem = Problem::new(p.context(), vars, p.rows().to_vec()).unwrap();
        let revised = Tree::new(cases, faster.decisions().to_vec()).unwrap();
        assert_eq!(
            solve(&revised).advantage(&baseline, Q::ZERO),
            Err(PolicyError::Incomparable)
        );
    }
}
