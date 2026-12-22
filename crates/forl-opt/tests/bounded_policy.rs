//! Capped search retains executable causal policies and honest value-of-information bounds.

use forl_opt::Budget;
use forl_opt::lattice::{BatchOutcome, ProjectionError};
use forl_opt::policy::{BoundedPolicy, Policy, PolicyError};
use forl_plan::scenario::{Decision, History, InfoKey, Scenario, SimTimeNs, Tree};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Stop, Variable};

fn id(value: u8) -> Digest32 {
    Digest32::of("forl.bounded-policy.test", &[value])
}
fn t(value: i64) -> SimTimeNs {
    SimTimeNs(value)
}
fn n(value: i128) -> Q {
    Q::integer(value)
}
fn q(num: i128, den: i128) -> Q {
    Q::new(num, den).unwrap()
}
fn steps() -> [(usize, Q); 3] {
    [(0, n(1)), (1, n(1)), (2, n(1))]
}

fn history(result: u8, release: i64) -> History {
    History::new(vec![
        InfoKey::purchased(id(20), id(result), t(0), t(0), t(release)).unwrap(),
    ])
    .unwrap()
}

fn column(name: &str, upper: i128, profit: i128) -> Variable {
    Variable {
        name: name.into(),
        lower: n(0),
        upper: Some(n(upper)),
        profit: n(profit),
    }
}

// Both branches share the early route/sale choice. Its LP optimum is
// (2/3, 7/3), its first integer incumbent (0, 1), and its optimum (1, 2).
// A later unit action earns +5 or -3. Learning the assay before that action
// adds 3/2 to the true expected optimum; buying a future result adds nothing.
fn cases(release: i64) -> Vec<Scenario> {
    [(1, 5), (2, -3)]
        .map(|(branch, margin)| Scenario {
            id: id(branch),
            probability: q(1, 2),
            history: history(branch, release),
            problem: Problem::new(
                id(branch),
                vec![
                    column("route", 2, 0),
                    column("sale", 3, 1),
                    column("assay-recourse", 1, margin),
                ],
                vec![
                    Row {
                        name: "low-route-yield".into(),
                        sense: Sense::AtMost,
                        terms: vec![(0, n(-2)), (1, n(1))],
                        rhs: n(1),
                    },
                    Row {
                        name: "high-route-loss".into(),
                        sense: Sense::AtMost,
                        terms: vec![(0, n(1)), (1, n(1))],
                        rhs: n(3),
                    },
                ],
            )
            .unwrap(),
        })
        .to_vec()
}

fn decisions() -> Vec<Decision> {
    vec![Decision::at(t(0)), Decision::at(t(0)), Decision::at(t(2))]
}

fn study(release: i64) -> Tree {
    Tree::new(cases(release), decisions()).unwrap()
}

fn solve(tree: &Tree, node_limit: u64) -> BoundedPolicy<'_> {
    BoundedPolicy::solve(tree, &steps(), node_limit, &mut Budget::new(10_000)).unwrap()
}

#[test]
fn capped_policy_dispatches_only_checked_actions_from_released_histories() {
    let tree = study(1);
    let policy = solve(&tree, 2);
    assert!(matches!(policy.outcome(), BatchOutcome::Feasible(_)));
    assert_eq!(policy.outcome().nodes(), 2);
    assert_eq!(policy.expected_bounds(), [q(7, 2), q(29, 6)]);
    assert_eq!(policy.information().realized(), &[n(6), n(1)]);
    assert_eq!(
        policy.information().expected(),
        policy.outcome().executed().lower()
    );
    assert_eq!(
        policy.expanded_steps(),
        &[
            (0, n(1)),
            (1, n(1)),
            (2, n(1)),
            (3, n(1)),
            (4, n(1)),
            (5, n(1)),
        ]
    );

    let shared = policy.dispatch().at(t(0), &History::default()).unwrap();
    assert_eq!(
        shared
            .iter()
            .map(|a| (a.column, a.amount))
            .collect::<Vec<_>>(),
        vec![(0, n(0)), (1, n(1))]
    );
    // Neither private outcome nor an unseen future result selects an early action.
    for actual in [history(1, 1), history(2, 1), history(99, 3)] {
        assert_eq!(policy.dispatch().at(t(0), &actual).unwrap(), shared);
    }
    for (result, amount) in [(1, n(1)), (2, n(0))] {
        let actions = policy.dispatch().at(t(2), &history(result, 1)).unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].column, 2);
        assert_eq!(actions[0].name, "assay-recourse");
        assert_eq!(actions[0].amount, amount);
    }
    for actual in [History::default(), history(99, 1), history(1, 3)] {
        assert_eq!(
            policy.dispatch().at(t(2), &actual),
            Err(PolicyError::UnknownHistory)
        );
    }
    assert_eq!(
        policy.dispatch().at(t(1), &history(1, 1)),
        Err(PolicyError::UnknownTime)
    );
    policy
        .information()
        .verify(&tree, policy.outcome().executed().primal())
        .unwrap();
    policy.verify(&mut Budget::new(100)).unwrap();

    let delayed = study(3);
    let delayed_policy = solve(&delayed, 2);
    assert_eq!(delayed_policy.expected_bounds(), [n(2), q(10, 3)]);
    assert_eq!(delayed_policy.information().realized(), &[n(6), n(-2)]);
    for actual in [History::default(), history(1, 3), history(2, 3)] {
        assert_eq!(
            delayed_policy.dispatch().at(t(2), &actual).unwrap()[0].amount,
            n(1)
        );
    }
}

#[test]
fn information_value_crosses_bounds_and_charges_the_fee_once() {
    let fine = study(1);
    let coarse = study(3);
    let fine_partial = solve(&fine, 2);
    let coarse_partial = solve(&coarse, 2);
    let fine_exact = solve(&fine, 3);
    let coarse_exact = solve(&coarse, 3);
    assert!(matches!(fine_exact.outcome(), BatchOutcome::Optimal(_)));
    assert!(matches!(coarse_exact.outcome(), BatchOutcome::Optimal(_)));
    assert_eq!(fine_exact.expected_bounds(), [q(9, 2), q(9, 2)]);
    assert_eq!(coarse_exact.expected_bounds(), [n(3), n(3)]);

    let fee = q(1, 2);
    assert_eq!(
        fine_partial.advantage_bounds(&coarse_partial, fee),
        Ok([q(-1, 3), q(7, 3)])
    );
    assert_eq!(
        fine_partial.advantage_bounds(&coarse_exact, fee),
        Ok([n(0), q(4, 3)])
    );
    assert_eq!(
        fine_exact.advantage_bounds(&coarse_partial, fee),
        Ok([q(2, 3), n(2)])
    );
    assert_eq!(
        fine_exact.advantage_bounds(&coarse_exact, fee),
        Ok([n(1), n(1)])
    );
    assert_eq!(
        fine_exact.advantage_bounds(&coarse_exact, n(2)),
        Ok([q(-1, 2), q(-1, 2)])
    );
    assert_eq!(
        fine_exact.advantage_bounds(&fine_exact, fee),
        Ok([q(-1, 2), q(-1, 2)])
    );
    // Retain the raw crossed lower bound, including before any fee is charged.
    assert_eq!(
        fine_partial.advantage_bounds(&fine_partial, n(0)),
        Ok([q(-4, 3), q(4, 3)])
    );

    let strict_fine = Policy::solve(&fine, &steps(), 3, &mut Budget::new(10_000)).unwrap();
    let strict_coarse = Policy::solve(&coarse, &steps(), 3, &mut Budget::new(10_000)).unwrap();
    assert_eq!(strict_fine.advantage(&strict_coarse, fee), Ok(n(1)));
    assert_eq!(strict_fine.information(), fine_exact.information());
    assert_eq!(
        strict_fine.dispatch().at(t(2), &history(1, 1)).unwrap(),
        fine_exact.dispatch().at(t(2), &history(1, 1)).unwrap()
    );
}

#[test]
fn comparison_requires_the_same_physical_law_weights_clocks_and_batch_grid() {
    let fine = study(1);
    let coarse = study(3);
    let candidate = solve(&fine, 2);
    let baseline = solve(&coarse, 2);
    assert_eq!(
        candidate.advantage_bounds(&baseline, n(-1)),
        Err(PolicyError::NegativeFee)
    );
    assert_eq!(
        baseline.advantage_bounds(&candidate, n(0)),
        Err(PolicyError::Incomparable)
    );

    let mut reweighted = cases(1);
    reweighted[0].probability = q(1, 4);
    reweighted[1].probability = q(3, 4);
    let reweighted = Tree::new(reweighted, decisions()).unwrap();
    let mut repriced = cases(1);
    let problem = &repriced[0].problem;
    let mut columns = problem.variables().to_vec();
    columns[2].profit = n(6);
    let revised = Problem::new(problem.context(), columns, problem.rows().to_vec()).unwrap();
    repriced[0].problem = revised;
    let repriced = Tree::new(repriced, decisions()).unwrap();
    let mut clocks = decisions();
    clocks[2] = Decision::at(t(3));
    let reclocked = Tree::new(cases(1), clocks).unwrap();
    let mut renamed = cases(1);
    renamed[0].id = id(90);
    let renamed = Tree::new(renamed, decisions()).unwrap();
    for changed in [&reweighted, &repriced, &reclocked, &renamed] {
        assert_eq!(
            solve(changed, 16).advantage_bounds(&baseline, n(0)),
            Err(PolicyError::Incomparable)
        );
    }

    let relaxed_grid =
        BoundedPolicy::solve(&fine, &[(0, n(1)), (1, n(1))], 2, &mut Budget::new(10_000)).unwrap();
    assert_eq!(
        relaxed_grid.advantage_bounds(&baseline, n(0)),
        Err(PolicyError::Incomparable)
    );
    let reverse = [(2, n(1)), (1, n(1)), (0, n(1))];
    let reordered = BoundedPolicy::solve(&fine, &reverse, 2, &mut Budget::new(10_000)).unwrap();
    assert_eq!(reordered.expanded_steps(), candidate.expanded_steps());
    assert_eq!(
        reordered.advantage_bounds(&baseline, q(1, 2)),
        candidate.advantage_bounds(&baseline, q(1, 2))
    );
}

#[test]
fn absence_of_an_incumbent_and_exhausted_replay_never_produce_a_policy() {
    let tree = study(1);
    for cap in [0, 1] {
        assert!(matches!(
            BoundedPolicy::solve(&tree, &steps(), cap, &mut Budget::new(10_000)),
            Err(PolicyError::Projection(ProjectionError::NodeLimit))
        ));
    }
    assert!(matches!(
        Policy::solve(&tree, &steps(), 2, &mut Budget::new(10_000)),
        Err(PolicyError::Projection(ProjectionError::NodeLimit))
    ));

    let mut budget = Budget::new(10_000);
    let policy = BoundedPolicy::solve(&tree, &steps(), 2, &mut budget).unwrap();
    // One unit short reaches the post-solve history replay and must still stop.
    for available in [0, budget.used() - 1] {
        assert!(matches!(
            BoundedPolicy::solve(&tree, &steps(), 2, &mut Budget::new(available)),
            Err(PolicyError::Projection(ProjectionError::Stopped(
                Stop::Budget
            )))
        ));
    }
    let mut replay = Budget::new(100);
    policy.verify(&mut replay).unwrap();
    for available in [0, replay.used() - 1] {
        assert_eq!(
            policy.verify(&mut Budget::new(available)),
            Err(PolicyError::Projection(ProjectionError::Stopped(
                Stop::Budget
            )))
        );
    }
}

#[test]
fn branch_local_grid_errors_remain_explicit() {
    let tree = study(1);
    assert!(matches!(
        BoundedPolicy::solve(&tree, &[(3, n(1))], 3, &mut Budget::new(100)),
        Err(PolicyError::UnknownColumn(3))
    ));
    assert!(matches!(
        BoundedPolicy::solve(&tree, &[(0, n(1)), (0, n(1))], 3, &mut Budget::new(100)),
        Err(PolicyError::Projection(ProjectionError::DuplicateColumn(0)))
    ));
    assert!(matches!(
        BoundedPolicy::solve(&tree, &[(0, n(0))], 3, &mut Budget::new(100)),
        Err(PolicyError::Projection(ProjectionError::InvalidStep(0)))
    ));
}
