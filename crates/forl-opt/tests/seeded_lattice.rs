//! Reuse an executable dispatch under a fresh checked bound, even with no branch expansion.

use forl_opt::check::CheckError;
use forl_opt::lattice::{self, BatchOutcome, ProjectionError};
use forl_opt::{Budget, report};
use forl_plan::certificate::{Basis, BoundKind};
use forl_plan::scenario::SimTimeNs;
use forl_plan::{Digest32, Problem, Q, Row, Sense, Stop, Variable, WorkMeter, WorkUnits};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn q(num: i128, den: i128) -> Q {
    Q::new(num, den).unwrap()
}
fn pin(value: u8) -> Digest32 {
    Digest32::of("forl.seeded-lattice.test", &[value])
}
fn steps() -> [(usize, Q); 2] {
    [(0, n(1)), (1, n(1))]
}

fn variable(name: &str, lower: Q, upper: Option<Q>, profit: Q) -> Variable {
    Variable {
        name: name.into(),
        lower,
        upper,
        profit,
    }
}

fn row(name: &str, sense: Sense, rhs: Q, terms: &[(usize, i128)]) -> Row {
    Row {
        name: name.into(),
        sense,
        rhs,
        terms: terms
            .iter()
            .map(|&(j, coefficient)| (j, n(coefficient)))
            .collect(),
    }
}

// The root has route=2/3, sale=7/3. Whole routes and sales can reach 2.
// Left-first branching first finds (route=0, sale=1), then (1, 2).
fn dispatch(price: i128, fixed_cost: i128) -> Problem {
    Problem::new(
        pin(0),
        vec![
            variable("route", n(0), Some(n(2)), n(0)),
            variable("sale", n(0), Some(n(3)), n(price)),
            variable("commitment", n(1), Some(n(1)), n(fixed_cost)),
        ],
        vec![
            row("low-route-yield", Sense::AtMost, n(1), &[(0, -2), (1, 1)]),
            row("high-route-loss", Sense::AtMost, n(3), &[(0, 1), (1, 1)]),
        ],
    )
    .unwrap()
}

fn solve(problem: &Problem, seed: &[Q], limit: u64) -> BatchOutcome {
    lattice::project_bounded_seeded(problem, &steps(), seed, limit, &mut Budget::new(10_000))
        .unwrap()
}

#[test]
fn a_root_only_search_keeps_the_seed_with_an_independently_checked_gap() {
    let seed = [n(0), n(1), n(1)];
    for fixed_cost in [0, -5] {
        let problem = dispatch(1, fixed_cost);
        for limit in [0, 1] {
            let outcome = solve(&problem, &seed, limit);
            assert!(matches!(&outcome, BatchOutcome::Feasible(_)));
            assert_eq!(outcome.nodes(), 1);
            assert_eq!(outcome.executed().primal(), &seed);
            assert_eq!(outcome.executed().problem(), problem.digest());
            assert_eq!(outcome.executed().lower(), n(fixed_cost + 1));
            assert_eq!(outcome.upper(), n(fixed_cost).add(q(7, 3)).unwrap());
            assert_eq!(outcome.shortfall(), q(4, 3));
            outcome
                .verify(&problem, &steps(), &mut Budget::new(100))
                .unwrap();

            let basis = Basis::new(pin(1), SimTimeNs(0), pin(2), pin(3), n(1));
            let plan =
                report::batch_bounded(&problem, &outcome, &steps(), basis, &mut Budget::new(100))
                    .unwrap();
            plan.require_projection().unwrap();
            assert_eq!(plan.bound().unwrap().kind(), BoundKind::BatchRelaxation);
            assert_eq!(plan.proof().batch_loss_bounds(), Some((n(0), q(4, 3))));
            assert_eq!(
                plan.require_optimal().unwrap_err().refusal_code(),
                Some(211)
            );

            // Existing callers retain their unseeded node-cap semantics.
            assert_eq!(
                lattice::project(&problem, &steps(), limit, &mut Budget::new(1000)),
                Err(ProjectionError::NodeLimit),
            );
            assert_eq!(
                lattice::project_bounded(&problem, &steps(), limit, &mut Budget::new(1000)),
                Err(ProjectionError::NodeLimit),
            );
        }
    }
}

#[test]
fn further_search_improves_a_weak_seed_but_never_discards_a_better_one() {
    let problem = dispatch(1, 0);
    let weak = [n(0), n(0), n(1)];
    let strong = [n(1), n(2), n(1)];
    assert_eq!(solve(&problem, &weak, 0).executed().lower(), n(0));

    let improved = solve(&problem, &weak, 2);
    assert!(matches!(&improved, BatchOutcome::Feasible(_)));
    assert_eq!(improved.executed().primal(), &[n(0), n(1), n(1)]);
    assert_eq!(improved.upper(), q(7, 3));

    let retained = solve(&problem, &strong, 2);
    assert!(matches!(&retained, BatchOutcome::Feasible(_)));
    assert_eq!(retained.executed().primal(), &strong);
    assert_eq!(retained.upper(), q(7, 3));
    assert_eq!(retained.shortfall(), q(1, 3));

    for seed in [&weak, &strong] {
        let completed = solve(&problem, seed, 3);
        assert!(matches!(&completed, BatchOutcome::Optimal(_)));
        assert_eq!(completed.executed().primal(), &strong);
        assert_eq!(completed.upper(), n(2));
        completed
            .verify(&problem, &steps(), &mut Budget::new(100))
            .unwrap();
    }
}

#[test]
fn only_a_checked_root_bound_can_prove_optimality_without_branching() {
    let integral = Problem::new(
        pin(4),
        vec![variable("sale", n(0), Some(n(4)), n(1))],
        vec![],
    )
    .unwrap();
    for seed in [[n(0)], [n(4)]] {
        let outcome = lattice::project_bounded_seeded(
            &integral,
            &[(0, n(1))],
            &seed,
            0,
            &mut Budget::new(1000),
        )
        .unwrap();
        assert!(matches!(&outcome, BatchOutcome::Optimal(_)));
        assert_eq!(outcome.nodes(), 1);
        assert_eq!(outcome.executed().primal(), &[n(4)]);
        assert_eq!(outcome.upper(), n(4));
    }

    // A root vertex at (1/2, 1) may be fractional while a different point
    // (1, 1) on its optimal face is executable and meets the same dual bound.
    let face = Problem::new(
        pin(5),
        vec![
            variable("route", n(0), Some(n(1)), n(0)),
            variable("sale", n(0), Some(n(1)), n(1)),
        ],
        vec![row(
            "linked-output",
            Sense::AtMost,
            n(0),
            &[(0, -2), (1, 1)],
        )],
    )
    .unwrap();
    let outcome =
        lattice::project_bounded_seeded(&face, &steps(), &[n(1), n(1)], 1, &mut Budget::new(1000))
            .unwrap();
    assert!(matches!(&outcome, BatchOutcome::Optimal(_)));
    assert_eq!(outcome.nodes(), 1);
    assert_eq!(outcome.executed().lower(), n(1));
    assert_eq!(outcome.upper(), n(1));
    outcome
        .verify(&face, &steps(), &mut Budget::new(100))
        .unwrap();
}

#[test]
fn invalid_seeds_fail_before_search_instead_of_being_ignored() {
    let problem = dispatch(1, 0);
    let invalid = [
        (
            vec![n(0), n(1)],
            ProjectionError::Check(CheckError::WrongLength {
                vector: "primal",
                expected: 3,
                actual: 2,
            }),
            1,
        ),
        (
            vec![n(0), n(1), n(1), n(0)],
            ProjectionError::Check(CheckError::WrongLength {
                vector: "primal",
                expected: 3,
                actual: 4,
            }),
            1,
        ),
        (
            vec![n(3), n(0), n(1)],
            ProjectionError::Check(CheckError::OutsideBox { column: 0 }),
            1,
        ),
        (
            vec![n(0), n(2), n(1)],
            ProjectionError::Check(CheckError::RowViolation {
                row: 0,
                slack: n(-1),
            }),
            1,
        ),
        (
            vec![q(1, 2), n(1), n(1)],
            ProjectionError::FractionalIncumbent(0),
            2,
        ),
    ];
    for (seed, error, work) in invalid {
        let mut meter = Budget::new(1000);
        assert_eq!(
            lattice::project_bounded_seeded(&problem, &steps(), &seed, 2048, &mut meter),
            Err(error),
        );
        assert_eq!(meter.used(), work);
    }
}

#[test]
fn a_previous_dispatch_is_repriced_and_rechecked_against_current_inputs() {
    let seed = [n(1), n(2), n(1)];
    let old_problem = dispatch(1, -5);
    let old = solve(&old_problem, &seed, 0);
    assert_eq!(old.executed().lower(), n(-3));

    let current = dispatch(3, -11);
    let repriced = solve(&current, old.executed().primal(), 0);
    assert_eq!(repriced.executed().lower(), n(-5));
    assert_eq!(repriced.upper(), n(-4));
    assert_eq!(repriced.shortfall(), n(1));
    repriced
        .verify(&current, &steps(), &mut Budget::new(100))
        .unwrap();
    assert!(
        old.verify(&current, &steps(), &mut Budget::new(100))
            .is_err()
    );
    assert!(
        repriced
            .verify(&old_problem, &steps(), &mut Budget::new(100))
            .is_err()
    );

    let mut tighter_rows = current.rows().to_vec();
    tighter_rows[1].rhs = n(2);
    let tighter = Problem::new(
        current.context(),
        current.variables().to_vec(),
        tighter_rows,
    )
    .unwrap();
    assert_eq!(
        lattice::project_bounded_seeded(&tighter, &steps(), &seed, 0, &mut Budget::new(1000),),
        Err(ProjectionError::Check(CheckError::RowViolation {
            row: 1,
            slack: n(-1)
        })),
    );
    assert_eq!(
        lattice::project_bounded_seeded(
            &current,
            &[(0, n(2)), (1, n(1))],
            &seed,
            0,
            &mut Budget::new(1000),
        ),
        Err(ProjectionError::FractionalIncumbent(0)),
    );
    let reversed = lattice::project_bounded_seeded(
        &current,
        &[(1, n(1)), (0, n(1))],
        &seed,
        0,
        &mut Budget::new(1000),
    )
    .unwrap();
    assert_eq!(reversed, repriced);
}

#[test]
fn exact_linked_quantities_are_required_but_continuous_recourse_may_be_fractional() {
    let problem = Problem::new(
        pin(6),
        vec![
            variable("receipt", n(0), Some(n(10)), n(1)),
            variable("peak", n(0), Some(n(100)), n(0)),
        ],
        vec![
            row(
                "receipt-before-withdrawal",
                Sense::Equal,
                q(189, 2),
                &[(0, -1), (1, 1)],
            ),
            row("arrival-limit", Sense::AtMost, q(26, 5), &[(0, 1)]),
        ],
    )
    .unwrap();
    let grid = [(0, n(2))];
    let outcome = lattice::project_bounded_seeded(
        &problem,
        &grid,
        &[n(4), q(197, 2)],
        0,
        &mut Budget::new(1000),
    )
    .unwrap();
    assert_eq!(outcome.executed().lower(), n(4));
    assert_eq!(outcome.upper(), q(26, 5));
    assert_eq!(outcome.shortfall(), q(6, 5));
    outcome
        .verify(&problem, &grid, &mut Budget::new(100))
        .unwrap();

    for (seed, error) in [
        (
            [n(6), q(201, 2)],
            ProjectionError::Check(CheckError::OutsideBox { column: 1 }),
        ),
        (
            [n(4), n(98)],
            ProjectionError::Check(CheckError::RowViolation {
                row: 0,
                slack: q(1, 2),
            }),
        ),
        ([n(5), q(199, 2)], ProjectionError::FractionalIncumbent(0)),
    ] {
        assert_eq!(
            lattice::project_bounded_seeded(&problem, &grid, &seed, 0, &mut Budget::new(1000),),
            Err(error),
        );
    }
}

#[test]
fn a_valid_seed_cannot_replace_a_missing_finite_relaxation_bound() {
    let problem = Problem::new(
        pin(7),
        vec![variable("free-sale", n(0), None, n(1))],
        vec![],
    )
    .unwrap();
    assert_eq!(
        lattice::project_bounded_seeded(&problem, &[], &[n(0)], 0, &mut Budget::new(1000),),
        Err(ProjectionError::UnboundedRelaxation),
    );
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
fn exhaustion_and_cancellation_never_escape_as_a_successful_seed_fallback() {
    let problem = dispatch(1, 0);
    let seed = [n(0), n(1), n(1)];
    for limit in [0, 2, 3] {
        let mut full = Budget::new(10_000);
        let expected =
            lattice::project_bounded_seeded(&problem, &steps(), &seed, limit, &mut full).unwrap();
        for available in 0..full.used() {
            assert_eq!(
                lattice::project_bounded_seeded(
                    &problem,
                    &steps(),
                    &seed,
                    limit,
                    &mut Budget::new(available),
                ),
                Err(ProjectionError::Stopped(Stop::Budget)),
                "node cap {limit}, available work {available}",
            );
            assert_eq!(
                lattice::project_bounded_seeded(
                    &problem,
                    &steps(),
                    &seed,
                    limit,
                    &mut CancelAfter(available),
                ),
                Err(ProjectionError::Stopped(Stop::Cancelled)),
                "node cap {limit}, available work {available}",
            );
        }
        assert_eq!(
            lattice::project_bounded_seeded(
                &problem,
                &steps(),
                &seed,
                limit,
                &mut Budget::new(full.used()),
            )
            .unwrap(),
            expected,
        );
        let mut replay = Budget::new(1000);
        expected.verify(&problem, &steps(), &mut replay).unwrap();
        for available in 0..replay.used() {
            assert_eq!(
                expected.verify(&problem, &steps(), &mut Budget::new(available)),
                Err(ProjectionError::Stopped(Stop::Budget)),
            );
        }
    }
}
