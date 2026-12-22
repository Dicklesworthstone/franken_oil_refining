//! Receding bounded solves revalidate an executable incumbent against the
//! current physical model, grid and released information before dispatch.

use forl_opt::Budget;
use forl_opt::lattice::{BatchOutcome, ProjectionError};
use forl_opt::policy::{BoundedPolicy, PolicyError};
use forl_plan::scenario::{Decision, History, InfoKey, Scenario, ScenarioError, SimTimeNs, Tree};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Stop, Variable, WorkMeter, WorkUnits};

fn id(value: u8) -> Digest32 {
    Digest32::of("forl.seeded-policy.test", &[value])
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
    [(0, Q::ONE), (1, Q::ONE), (2, Q::ONE)]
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
        lower: Q::ZERO,
        upper: Some(n(upper)),
        profit: n(profit),
    }
}

// A shared early decision has LP optimum (2/3, 7/3), first integer
// incumbent (0, 1), and integer optimum (1, 2). A later assay permits
// the profitable unit action in just the first branch.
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
                        terms: vec![(0, n(-2)), (1, Q::ONE)],
                        rhs: Q::ONE,
                    },
                    Row {
                        name: "high-route-loss".into(),
                        sense: Sense::AtMost,
                        terms: vec![(0, Q::ONE), (1, Q::ONE)],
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

fn solve(tree: &Tree, cap: u64) -> BoundedPolicy<'_> {
    BoundedPolicy::solve(tree, &steps(), cap, &mut Budget::new(100_000)).unwrap()
}

#[test]
fn zero_or_one_node_caps_retain_a_rechecked_prior_policy_and_an_open_bound() {
    let tree = study(1);
    let previous = solve(&tree, 3);
    assert_eq!(previous.expected_bounds(), [q(9, 2); 2]);
    for cap in [0, 1] {
        assert!(matches!(
            BoundedPolicy::solve(&tree, &steps(), cap, &mut Budget::new(100_000)),
            Err(PolicyError::Projection(ProjectionError::NodeLimit))
        ));
        let current = BoundedPolicy::solve_seeded(
            &tree,
            &steps(),
            previous.outcome().executed().primal(),
            cap,
            &mut Budget::new(100_000),
        )
        .unwrap();
        assert!(matches!(current.outcome(), BatchOutcome::Feasible(_)));
        assert_eq!(current.outcome().nodes(), 1);
        assert_eq!(current.expected_bounds(), [q(9, 2), q(29, 6)]);
        assert_eq!(current.information(), previous.information());
        assert_eq!(
            current.dispatch().at(t(0), &History::default()).unwrap(),
            previous.dispatch().at(t(0), &History::default()).unwrap()
        );
        for branch in [1, 2] {
            assert_eq!(
                current.dispatch().at(t(2), &history(branch, 1)).unwrap(),
                previous.dispatch().at(t(2), &history(branch, 1)).unwrap()
            );
        }
        assert_eq!(
            current.dispatch().at(t(2), &history(99, 1)),
            Err(PolicyError::UnknownHistory)
        );
        current.verify(&mut Budget::new(100_000)).unwrap();
    }
}

#[test]
fn current_prices_and_scenario_weights_reprice_the_seed_and_its_bound() {
    let old_tree = study(1);
    let previous = solve(&old_tree, 3);
    let seed = previous.outcome().executed().primal();
    for (probability, expected, upper) in [
        (q(1, 2), q(13, 2), q(41, 6)),
        (q(1, 4), q(17, 4), q(55, 12)),
    ] {
        let mut current = cases(1);
        let original = &current[0].problem;
        let mut columns = original.variables().to_vec();
        columns[2].profit = n(9);
        current[0].problem =
            Problem::new(original.context(), columns, original.rows().to_vec()).unwrap();
        current[0].probability = probability;
        current[1].probability = Q::ONE.sub(probability).unwrap();
        let current = Tree::new(current, decisions()).unwrap();
        let policy =
            BoundedPolicy::solve_seeded(&current, &steps(), seed, 1, &mut Budget::new(100_000))
                .unwrap();
        assert_ne!(
            policy.outcome().executed().problem(),
            previous.outcome().executed().problem()
        );
        assert_eq!(policy.expected_bounds(), [expected, upper]);
        assert_eq!(policy.information().realized(), &[n(11), n(2)]);
        assert_eq!(policy.outcome().executed().primal(), seed);
        policy.verify(&mut Budget::new(100_000)).unwrap();
    }
}

#[test]
fn delayed_results_current_rows_and_new_batch_sizes_can_invalidate_a_seed() {
    let old_tree = study(1);
    let previous = solve(&old_tree, 3);
    let seed = previous.outcome().executed().primal();
    let delayed = study(3);
    assert!(matches!(
        BoundedPolicy::solve_seeded(&delayed, &steps(), seed, 128, &mut Budget::new(100_000)),
        Err(PolicyError::Scenario(ScenarioError::UnequalActions {
            first: 0,
            second: 1,
            column: 2
        }))
    ));

    let mut restricted = cases(1);
    for scenario in &mut restricted {
        let mut columns = scenario.problem.variables().to_vec();
        columns[1].upper = Some(Q::ONE);
        scenario.problem = Problem::new(
            scenario.problem.context(),
            columns,
            scenario.problem.rows().to_vec(),
        )
        .unwrap();
    }
    let restricted = Tree::new(restricted, decisions()).unwrap();
    assert!(matches!(
        BoundedPolicy::solve_seeded(&restricted, &steps(), seed, 128, &mut Budget::new(100_000)),
        Err(PolicyError::Projection(_))
    ));
    let changed_grid = [(0, Q::ONE), (1, n(3)), (2, Q::ONE)];
    assert!(matches!(
        BoundedPolicy::solve_seeded(
            &old_tree,
            &changed_grid,
            seed,
            128,
            &mut Budget::new(100_000)
        ),
        Err(PolicyError::Projection(
            ProjectionError::FractionalIncumbent(1)
        ))
    ));
    assert!(matches!(
        BoundedPolicy::solve_seeded(
            &old_tree,
            &steps(),
            &[Q::ZERO],
            128,
            &mut Budget::new(100_000)
        ),
        Err(PolicyError::Scenario(ScenarioError::WrongLength))
    ));
    assert!(matches!(
        BoundedPolicy::solve_seeded(
            &old_tree,
            &[(3, Q::ONE)],
            seed,
            128,
            &mut Budget::new(100_000)
        ),
        Err(PolicyError::UnknownColumn(3))
    ));
}

#[test]
fn search_can_improve_the_seed_and_only_complete_coverage_closes_the_gap() {
    let tree = study(1);
    let previous = solve(&tree, 2);
    assert_eq!(previous.expected_bounds(), [q(7, 2), q(29, 6)]);
    let seed = previous.outcome().executed().primal();
    let capped =
        BoundedPolicy::solve_seeded(&tree, &steps(), seed, 1, &mut Budget::new(100_000)).unwrap();
    assert_eq!(capped.expected_bounds(), previous.expected_bounds());
    assert!(matches!(capped.outcome(), BatchOutcome::Feasible(_)));

    let improved =
        BoundedPolicy::solve_seeded(&tree, &steps(), seed, 3, &mut Budget::new(100_000)).unwrap();
    assert!(matches!(improved.outcome(), BatchOutcome::Optimal(_)));
    assert_eq!(improved.expected_bounds(), [q(9, 2); 2]);
    assert_eq!(improved.information().realized(), &[n(7), n(2)]);
    improved.verify(&mut Budget::new(100_000)).unwrap();
}

struct CancelAfter(u64);
impl WorkMeter for CancelAfter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Cancelled)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

#[test]
fn a_seed_never_turns_exhausted_work_or_cancelled_replay_into_a_policy() {
    let tree = study(1);
    let previous = solve(&tree, 3);
    let seed = previous.outcome().executed().primal();
    let mut work = Budget::new(100_000);
    let current = BoundedPolicy::solve_seeded(&tree, &steps(), seed, 1, &mut work).unwrap();
    // The last charged unit independently rebuilds the returned action table.
    for available in [0, work.used() - 1] {
        assert!(matches!(
            BoundedPolicy::solve_seeded(&tree, &steps(), seed, 1, &mut Budget::new(available)),
            Err(PolicyError::Projection(ProjectionError::Stopped(
                Stop::Budget
            )))
        ));
        assert!(matches!(
            BoundedPolicy::solve_seeded(&tree, &steps(), seed, 1, &mut CancelAfter(available)),
            Err(PolicyError::Projection(ProjectionError::Stopped(
                Stop::Cancelled
            )))
        ));
    }
    let mut replay = Budget::new(100_000);
    current.verify(&mut replay).unwrap();
    assert_eq!(
        current.verify(&mut Budget::new(replay.used() - 1)),
        Err(PolicyError::Projection(ProjectionError::Stopped(
            Stop::Budget
        )))
    );
    assert_eq!(
        current.verify(&mut CancelAfter(replay.used() - 1)),
        Err(PolicyError::Projection(ProjectionError::Stopped(
            Stop::Cancelled
        )))
    );
}
