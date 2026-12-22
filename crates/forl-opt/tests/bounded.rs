//! Node-limited executable plans keep a checked, nonzero optimization gap.

use forl_opt::lattice::{BatchOutcome, ProjectionError};
use forl_opt::{Budget, lattice, report};
use forl_plan::certificate::{Basis, BoundKind, GapState};
use forl_plan::scenario::SimTimeNs;
use forl_plan::{Digest32, Problem, Q, Row, Sense, Stop, Variable};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn q(num: i128, den: i128) -> Q {
    Q::new(num, den).unwrap()
}
fn pin(value: u8) -> Digest32 {
    Digest32::of("forl.bounded.test", &[value])
}
fn basis() -> Basis {
    Basis::new(pin(1), SimTimeNs(1), pin(2), pin(3), n(1))
}

fn column(name: &str, lower: Q, upper: Q, profit: Q) -> Variable {
    Variable {
        name: name.into(),
        lower,
        upper: Some(upper),
        profit,
    }
}

fn row(name: &str, sense: Sense, rhs: Q, terms: &[(usize, i128)]) -> Row {
    Row {
        name: name.into(),
        sense,
        rhs,
        terms: terms.iter().map(|&(j, a)| (j, n(a))).collect(),
    }
}

// The LP optimum is (2/3, 7/3). The first integer incumbent is (0, 1),
// but the eventual optimum is (1, 2). Early feasibility is not optimality.
fn dispatch(fixed_cost: i128) -> Problem {
    Problem::new(
        pin(0),
        vec![
            column("route", n(0), n(2), n(0)),
            column("sale", n(0), n(3), n(1)),
            column("committed-charge", n(1), n(1), n(fixed_cost)),
        ],
        vec![
            row("low-route-yield", Sense::AtMost, n(1), &[(0, -2), (1, 1)]),
            row("high-route-loss", Sense::AtMost, n(3), &[(0, 1), (1, 1)]),
        ],
    )
    .unwrap()
}

#[test]
fn capped_search_keeps_a_genuinely_suboptimal_incumbent_and_exact_root_bound() {
    let steps = [(0, n(1)), (1, n(1))];
    for fixed_cost in [0, -5] {
        let p = dispatch(fixed_cost);
        let outcome = lattice::project_bounded(&p, &steps, 2, &mut Budget::new(10_000)).unwrap();
        let BatchOutcome::Feasible(partial) = &outcome else {
            panic!("expected capped search")
        };
        assert_eq!(partial.nodes(), 2);
        assert_eq!(partial.continuous().primal(), &[q(2, 3), q(7, 3), n(1)]);
        assert_eq!(partial.executed().primal(), &[n(0), n(1), n(1)]);
        assert_eq!(partial.executed().lower(), n(fixed_cost + 1));
        assert_eq!(
            partial.executed().upper(),
            Some(n(fixed_cost).add(q(7, 3)).unwrap())
        );
        assert_eq!(partial.executed().gap(), Some(q(4, 3)));
        assert_eq!(partial.shortfall(), q(4, 3));
        assert_eq!(outcome.upper(), n(fixed_cost).add(q(7, 3)).unwrap());
        outcome.verify(&p, &steps, &mut Budget::new(100)).unwrap();

        let complete = lattice::project_bounded(&p, &steps, 3, &mut Budget::new(10_000)).unwrap();
        let BatchOutcome::Optimal(projection) = &complete else {
            panic!("expected complete proof")
        };
        assert_eq!(projection.nodes(), 3);
        assert_eq!(projection.executed().primal(), &[n(1), n(2), n(1)]);
        assert_eq!(complete.upper(), n(fixed_cost + 2));
        assert_eq!(projection.loss(), q(1, 3));
        assert!(outcome.executed().lower() < complete.executed().lower());
    }
}

#[test]
fn reports_separate_executability_search_gap_and_unavoidable_batch_cost() {
    let steps = [(0, n(1)), (1, n(1))];
    for (cost, relative) in [(0, q(4, 7)), (-5, q(1, 3))] {
        let p = dispatch(cost);
        let outcome = lattice::project_bounded(&p, &steps, 2, &mut Budget::new(10_000)).unwrap();
        let plan =
            report::batch_bounded(&p, &outcome, &steps, basis(), &mut Budget::new(100)).unwrap();
        assert_eq!(plan.value(), n(cost + 1));
        assert_eq!(plan.bound().unwrap().upper(), outcome.upper());
        assert_eq!(plan.bound().unwrap().kind(), BoundKind::BatchRelaxation);
        assert_eq!(
            plan.opt_gap(),
            GapState::Closed {
                absolute: q(4, 3),
                relative
            }
        );
        assert_eq!(plan.require_projection().unwrap().loss, q(4, 3));
        assert_eq!(plan.proof().batch_loss_bounds(), Some((n(0), q(4, 3))));
        assert_eq!(
            plan.require_optimal().unwrap_err().refusal_code(),
            Some(211)
        );

        let complete = lattice::project_bounded(&p, &steps, 3, &mut Budget::new(10_000)).unwrap();
        let exact =
            report::batch_bounded(&p, &complete, &steps, basis(), &mut Budget::new(100)).unwrap();
        exact.require_optimal().unwrap();
        assert_eq!(exact.bound().unwrap().kind(), BoundKind::BatchCoverage);
        assert_eq!(exact.proof().batch_loss_bounds(), Some((q(1, 3), q(1, 3))));
        assert_eq!(
            exact.opt_gap(),
            GapState::Closed {
                absolute: n(0),
                relative: n(0)
            }
        );
    }
}

#[test]
fn the_same_dispatch_has_distinct_evidence_before_and_after_optimality_is_proved() {
    let p = Problem::new(
        pin(0),
        vec![
            column("receipt", n(0), n(10), n(1)),
            column("peak", n(0), n(100), n(0)),
        ],
        vec![
            row(
                "peak-before-draw",
                Sense::Equal,
                q(945, 10),
                &[(1, 1), (0, -1)],
            ),
            row("delivery", Sense::AtMost, q(52, 10), &[(0, 1)]),
        ],
    )
    .unwrap();
    let steps = [(0, n(2))];
    let partial = lattice::project_bounded(&p, &steps, 2, &mut Budget::new(1000)).unwrap();
    let complete = lattice::project_bounded(&p, &steps, 3, &mut Budget::new(1000)).unwrap();
    assert!(matches!(&partial, BatchOutcome::Feasible(_)));
    assert_eq!(partial.executed().primal(), &[n(4), q(985, 10)]);
    assert_eq!(partial.digest(), complete.digest());
    let before =
        report::batch_bounded(&p, &partial, &steps, basis(), &mut Budget::new(100)).unwrap();
    let after =
        report::batch_bounded(&p, &complete, &steps, basis(), &mut Budget::new(100)).unwrap();
    assert_eq!(before.value(), after.value());
    assert_eq!(before.bound().unwrap().upper(), q(52, 10));
    assert_eq!(after.bound().unwrap().upper(), n(4));
    assert_ne!(
        before.bound().unwrap().witness(),
        after.bound().unwrap().witness()
    );
}

#[test]
fn no_incumbent_and_work_exhaustion_still_return_errors() {
    let p = dispatch(0);
    let steps = [(0, n(1)), (1, n(1))];
    for limit in [0, 1] {
        assert_eq!(
            lattice::project_bounded(&p, &steps, limit, &mut Budget::new(1000)),
            Err(ProjectionError::NodeLimit)
        );
    }
    // The strict API continues to reject the known feasible partial search.
    assert_eq!(
        lattice::project(&p, &steps, 2, &mut Budget::new(1000)),
        Err(ProjectionError::NodeLimit)
    );
    let mut ample = Budget::new(10_000);
    let outcome = lattice::project_bounded(&p, &steps, 2, &mut ample).unwrap();
    for available in [0, 1, ample.used() - 1] {
        assert_eq!(
            lattice::project_bounded(&p, &steps, 2, &mut Budget::new(available)),
            Err(ProjectionError::Stopped(Stop::Budget))
        );
    }
    assert_eq!(
        outcome.verify(&p, &steps, &mut Budget::new(1)),
        Err(ProjectionError::Stopped(Stop::Budget))
    );
    assert!(report::batch_bounded(&p, &outcome, &steps, basis(), &mut Budget::new(1)).is_err());
}

#[test]
fn partial_replay_rejects_changed_models_and_steps_but_canonicalizes_step_order() {
    let p = dispatch(0);
    let steps = [(0, n(1)), (1, n(1))];
    let outcome = lattice::project_bounded(&p, &steps, 2, &mut Budget::new(1000)).unwrap();
    let reverse = [(1, n(1)), (0, n(1))];
    assert_eq!(
        lattice::project_bounded(&p, &reverse, 2, &mut Budget::new(1000)).unwrap(),
        outcome
    );
    outcome.verify(&p, &reverse, &mut Budget::new(100)).unwrap();
    assert!(
        outcome
            .verify(&p, &[(0, n(2)), (1, n(1))], &mut Budget::new(100))
            .is_err()
    );
    let revised = Problem::new(pin(9), p.variables().to_vec(), p.rows().to_vec()).unwrap();
    assert!(
        outcome
            .verify(&revised, &steps, &mut Budget::new(100))
            .is_err()
    );
    assert_eq!(
        report::batch_bounded(&revised, &outcome, &steps, basis(), &mut Budget::new(100))
            .unwrap_err()
            .refusal_code(),
        Some(934)
    );
    let report =
        report::batch_bounded(&p, &outcome, &steps, basis(), &mut Budget::new(100)).unwrap();
    assert!(report::read(&report, &p, &[], basis()).is_err());
}

#[test]
fn integral_roots_and_proved_empty_grids_are_not_misreported_as_limited() {
    let p = Problem::new(pin(0), vec![column("batches", n(0), n(2), n(1))], vec![]).unwrap();
    let result = lattice::project_bounded(&p, &[(0, n(1))], 1, &mut Budget::new(100)).unwrap();
    assert!(matches!(result, BatchOutcome::Optimal(_)));
    let empty = Problem::new(
        pin(0),
        vec![column("batches", q(1, 4), q(3, 4), n(1))],
        vec![],
    )
    .unwrap();
    assert_eq!(
        lattice::project_bounded(&empty, &[(0, n(1))], 1, &mut Budget::new(100)),
        Err(ProjectionError::Infeasible)
    );
}
