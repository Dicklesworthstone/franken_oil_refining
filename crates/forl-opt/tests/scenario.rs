//! Live stochastic planning controls for §26.2, §32.3 and BD-377.2.
use forl_opt::{Budget, Outcome, Reference, check::Certificate, lattice::project};
use forl_plan::scenario::{Decision, History, InfoKey, Scenario, ScenarioError, SimTimeNs, Tree};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Solve, Variable};

fn id(n: u8) -> Digest32 {
    Digest32::of("forl.scenario.test", &[n])
}
fn t(day: i64) -> SimTimeNs {
    SimTimeNs(day)
}
fn n(x: i128) -> Q {
    Q::integer(x)
}
fn q(a: i128, b: i128) -> Q {
    Q::new(a, b).unwrap()
}

fn variable(name: &str, profit: i128, maximum: i128) -> Variable {
    Variable {
        name: name.into(),
        lower: n(0),
        upper: Some(n(maximum)),
        profit: n(profit),
    }
}

fn solve(tree: &Tree) -> Certificate {
    let Outcome::Optimal(plan) = Reference
        .solve(tree.problem(), &mut Budget::new(10_000))
        .unwrap()
    else {
        panic!("expected an optimal plan")
    };
    let proof = tree.replay(plan.primal()).unwrap();
    assert!(plan.optimal());
    assert_eq!(proof.tree(), plan.problem());
    assert_eq!(proof.partition(), tree.partition());
    assert_eq!(proof.expected(), plan.lower());
    proof.verify(tree, plan.primal()).unwrap();
    plan
}

fn assay_cases() -> Vec<Scenario> {
    [(1, 2), (2, -3)]
        .map(|(i, margin)| Scenario {
            id: id(i),
            probability: q(1, 2),
            history: History::new(vec![
                InfoKey::purchased(id(20), id(i + 10), t(0), t(1), t(2)).unwrap(),
            ])
            .unwrap(),
            problem: Problem::new(id(i), vec![variable("blend", margin, 50)], vec![]).unwrap(),
        })
        .to_vec()
}

#[test]
fn buying_the_assay_does_not_buy_a_day_of_clairvoyance() {
    let early = Tree::new(assay_cases(), vec![Decision::at(t(1))]).unwrap();
    let wait = Tree::new(assay_cases(), vec![Decision::at(t(2)).read(id(20))]).unwrap();
    let before = solve(&early);
    assert_eq!(before.primal(), &[n(0), n(0)]);
    assert_eq!(before.lower(), n(0));
    let after = solve(&wait);
    assert_eq!(after.primal(), &[n(50), n(0)]);
    assert_eq!(after.lower().sub(before.lower()), Ok(n(50)));
    assert_eq!(
        wait.replay(after.primal()).unwrap().realized(),
        &[n(100), n(0)]
    );
    let violation = early.replay(after.primal()).unwrap_err();
    assert_eq!(
        violation,
        ScenarioError::UnequalActions {
            first: 0,
            second: 1,
            column: 0
        }
    );
    assert_eq!(violation.refusal_code(), None);
    let future = Tree::new(assay_cases(), vec![Decision::at(t(1)).read(id(20))]).unwrap_err();
    assert_eq!(future.refusal_code(), Some(510));
    assert_eq!(
        future.subcase(),
        Some("tree_conditioned_on_unavailable_info")
    );
}

#[test]
fn capital_spend_cannot_depend_on_next_years_result() {
    let cases = [(1, 100), (2, 0)].map(|(i, revenue)| Scenario {
        id: id(i),
        probability: q(1, 2),
        history: History::new(vec![InfoKey::market(id(20), id(i), t(365))]).unwrap(),
        problem: Problem::new(id(i), vec![variable("invest", revenue - 60, 1)], vec![]).unwrap(),
    });
    for (day, value) in [(0, 0), (365, 20)] {
        let tree = Tree::new(cases.to_vec(), vec![Decision::at(t(day))]).unwrap();
        let projected = project(
            tree.problem(),
            &[(0, n(1)), (1, n(1))],
            10,
            &mut Budget::new(1000),
        )
        .unwrap();
        assert_eq!(projected.executed().lower(), n(value));
        assert_eq!(
            tree.replay(projected.executed().primal())
                .unwrap()
                .expected(),
            n(value)
        );
    }
}

#[test]
fn shared_purchase_then_conditional_delivery_with_indivisible_parcels() {
    let cases = [(1, 4, 33), (2, -2, 10)].map(|(i, price, demand)| Scenario {
        id: id(i),
        probability: q(1, 2),
        history: History::new(vec![InfoKey::market(id(20), id(i), t(2))]).unwrap(),
        problem: Problem::new(
            id(i),
            vec![variable("buy", -1, 50), variable("deliver", price, demand)],
            vec![Row {
                name: "stock".into(),
                sense: Sense::AtMost,
                rhs: n(0),
                terms: vec![(0, n(-1)), (1, n(1))],
            }],
        )
        .unwrap(),
    });
    let tree = Tree::new(cases.to_vec(), vec![Decision::at(t(1)), Decision::at(t(2))]).unwrap();
    assert_eq!(solve(&tree).primal(), &[n(33), n(33), n(33), n(0)]);
    let steps = [0, 1].map(|i| (tree.index(i, 0).unwrap(), n(15)));
    let p = project(tree.problem(), &steps, 32, &mut Budget::new(10_000)).unwrap();
    assert_eq!(p.executed().primal(), &[n(30), n(30), n(30), n(0)]);
    assert_eq!(p.loss(), n(3));
    let proof = tree.replay(p.executed().primal()).unwrap();
    assert_eq!(proof.realized(), &[n(90), n(-30)]);
    assert_eq!(proof.expected(), n(30));
}

#[test]
fn multistage_histories_split_only_on_public_differences() {
    // The second and third cases have different private sources for an
    // identical market print. Only the later lab result separates them.
    let cases = [
        (1, 11, [-5, -2, 3]),
        (2, 12, [1, 2, 2]),
        (3, 12, [3, -1, -1]),
    ]
    .map(|(i, print, profits)| Scenario {
        id: id(i),
        probability: q(1, 3),
        history: History::new(vec![
            InfoKey::market(id(20), id(print), t(2)).with_source(id(i)),
            InfoKey::lab(id(21), id(i), t(1), t(3)).unwrap(),
        ])
        .unwrap(),
        problem: Problem::new(
            id(i),
            profits
                .into_iter()
                .enumerate()
                .map(|(j, v)| variable(&format!("day-{j}"), v, 1))
                .collect(),
            vec![],
        )
        .unwrap(),
    });
    let tree = Tree::new(
        cases.to_vec(),
        vec![
            Decision::at(t(1)),
            Decision::at(t(2)).read(id(20)),
            Decision::at(t(3)).read(id(21)),
        ],
    )
    .unwrap();
    let plan = solve(&tree);
    assert_eq!(plan.lower(), n(2));
    assert_eq!(
        plan.primal(),
        &[n(0), n(0), n(1), n(0), n(1), n(1), n(0), n(1), n(0)]
    );
    let mut forged = plan.primal().to_vec();
    forged[tree.index(2, 1).unwrap()] = n(0);
    assert_eq!(
        tree.replay(&forged),
        Err(ScenarioError::UnequalActions {
            first: 1,
            second: 2,
            column: 1,
        })
    );
}

#[test]
fn scenario_weights_and_evidence_bind_even_when_the_actions_are_unchanged() {
    let build = |cases| Tree::new(cases, vec![Decision::at(t(1))]);
    let mut cases = assay_cases();
    let original = build(cases.clone()).unwrap();
    let plan = solve(&original);
    let proof = original.replay(plan.primal()).unwrap();
    assert!(!proof.export().is_empty());
    cases[0].probability = q(1, 4);
    assert_eq!(
        build(cases.clone()).unwrap_err(),
        ScenarioError::ProbabilitySum(q(3, 4))
    );
    cases[1].probability = q(3, 4);
    let reweighted = build(cases.clone()).unwrap();
    assert_eq!(reweighted.partition(), original.partition());
    assert_eq!(solve(&reweighted).primal(), plan.primal());
    assert_eq!(
        proof.verify(&reweighted, plan.primal()),
        Err(ScenarioError::StaleRecord)
    );
    cases[1].history = History::default();
    let missing = build(cases.clone()).unwrap();
    assert_eq!(missing.partition(), original.partition());
    assert_ne!(missing.problem().digest(), reweighted.problem().digest());
    assert_eq!(missing.replay(&[n(1)]), Err(ScenarioError::WrongLength));
    cases[1].id = id(1);
    assert_eq!(
        build(cases).unwrap_err(),
        ScenarioError::DuplicateScenario(id(1))
    );
    assert_eq!(
        Tree::new(assay_cases(), vec![]).unwrap_err(),
        ScenarioError::ColumnMismatch(0)
    );
}
