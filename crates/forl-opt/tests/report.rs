//! Conditional numerical reports (§26.3, §26.4, §26.11).

use forl_opt::{Budget, Outcome, Reference, check, lattice, report};
use forl_plan::certificate::{
    Basis, BoundKind, CalibrationStatus, CertificateError, CoverageLaw, FeasibleSet, FrameMismatch,
    GapState, ObjectiveSense, OpenReason, StatisticalBound, Uncertainty,
};
use forl_plan::scenario::{Decision, History, Scenario, SimTimeNs, Tree};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Solve, Variable};

fn pin(i: u8) -> Digest32 {
    Digest32::of("forl.report.test", &[i])
}
fn n(i: i128) -> Q {
    Q::integer(i)
}
fn q(a: i128, b: i128) -> Q {
    Q::new(a, b).unwrap()
}
fn basis() -> Basis {
    Basis::new(pin(0), SimTimeNs(1), pin(1), pin(2), n(1))
}
fn coverage() -> CoverageLaw {
    CoverageLaw {
        confidence: q(19, 20),
        batches: 20,
        batch_law: pin(5),
        independence: pin(6),
    }
}

fn model(lower: Q, upper: Option<Q>, profit: Q, rows: Vec<Row>) -> Problem {
    Problem::new(
        pin(3),
        vec![Variable {
            name: "volume".into(),
            lower,
            upper,
            profit,
        }],
        rows,
    )
    .unwrap()
}

#[test]
fn a_loss_improving_from_minus_100_to_minus_99_has_a_positive_one_percent_gap() {
    let p = model(n(99), Some(n(100)), n(-1), vec![]);
    let witness = check::check(&p, &[n(100)], &[]).unwrap();
    let plan = report::lp(&p, &witness, basis()).unwrap();
    let bound = plan.bound().unwrap();
    assert_eq!(bound.lower(), n(-100));
    assert_eq!(bound.upper(), n(-99));
    assert_eq!(bound.kind(), BoundKind::LinearDual);
    assert_eq!(
        plan.opt_gap(),
        GapState::Closed {
            absolute: n(1),
            relative: q(1, 100)
        }
    );
    assert_eq!(
        plan.require_optimal().unwrap_err().refusal_code(),
        Some(211)
    );
    plan.require_relative(&plan.frame(), q(1, 100)).unwrap();
    let mut larger = basis();
    larger.scale = n(200);
    assert_eq!(
        report::lp(&p, &witness, larger).unwrap().opt_gap(),
        GapState::Closed {
            absolute: n(1),
            relative: q(1, 200)
        }
    );
    larger.scale = n(0);
    assert_eq!(
        report::lp(&p, &witness, larger),
        Err(report::ReportError::Certificate(
            CertificateError::InvalidScale
        ))
    );
}

#[test]
fn zero_width_population_interval_cannot_close_an_unproved_dual() {
    let p = model(
        n(0),
        None,
        n(1),
        vec![Row {
            name: "supply".into(),
            sense: Sense::AtMost,
            terms: vec![(0, n(1))],
            rhs: n(8),
        }],
    );
    let feasible = check::check(&p, &[n(8)], &[n(0)]).unwrap();
    let plan = report::lp(&p, &feasible, basis()).unwrap();
    let interval = StatisticalBound::new(plan.frame(), n(8), n(8), coverage()).unwrap();
    let plan = plan.with_sampling(interval).unwrap();
    assert_eq!(plan.saa(), Some(&interval));
    assert_eq!(
        interval.frame().uncertainty,
        Uncertainty::Statistical(coverage())
    );
    assert_eq!(
        plan.opt_gap(),
        GapState::Open {
            reason: OpenReason::UnboundedResidual
        }
    );
    assert!(plan.bound().is_none());
    assert_eq!(plan.calibration(), CalibrationStatus::Uncalibrated);
    assert_eq!(
        plan.require_optimal().unwrap_err().refusal_code(),
        Some(211)
    );
    let exact = check::check(&p, &[n(8)], &[n(1)]).unwrap();
    let checked = report::lp(&p, &exact, basis())
        .unwrap()
        .with_sampling(interval)
        .unwrap();
    checked.require_optimal().unwrap();
    assert_eq!(
        checked
            .require_relative(&interval.frame(), n(0))
            .unwrap_err()
            .refusal_code(),
        Some(211)
    );
    assert_eq!(
        checked.require_projection().unwrap_err().refusal_code(),
        Some(933)
    );
    let invalid = CoverageLaw {
        batches: 1,
        ..coverage()
    };
    assert_eq!(
        StatisticalBound::new(checked.frame(), n(8), n(8), invalid),
        Err(CertificateError::InvalidCoverage)
    );
}

#[test]
fn frame_changes_block_bound_reuse_even_at_zero_objective() {
    let p = model(n(0), Some(n(1)), n(0), vec![]);
    let c = check::check(&p, &[n(0)], &[]).unwrap();
    let plan = report::lp(&p, &c, basis()).unwrap();
    assert_eq!(
        plan.opt_gap(),
        GapState::Closed {
            absolute: n(0),
            relative: n(0)
        }
    );
    report::read(&plan, &p, &[], basis()).unwrap();
    for field in [
        FrameMismatch::Problem,
        FrameMismatch::Direction,
        FrameMismatch::Units,
        FrameMismatch::Scale,
        FrameMismatch::Anchor,
        FrameMismatch::ScenarioLaw,
        FrameMismatch::Filtration,
        FrameMismatch::FeasibleSet,
        FrameMismatch::Uncertainty,
    ] {
        let mut f = plan.frame();
        match field {
            FrameMismatch::Problem => f.problem = pin(9),
            FrameMismatch::Direction => f.direction = ObjectiveSense::Min,
            FrameMismatch::Units => f.basis.units = pin(9),
            FrameMismatch::Scale => f.basis.scale = n(2),
            FrameMismatch::Anchor => f.basis.conditioning.anchor.as_of = SimTimeNs(2),
            FrameMismatch::ScenarioLaw => f.basis.conditioning.scenario_law = pin(9),
            FrameMismatch::Filtration => f.basis.conditioning.filtration.0 = pin(9),
            FrameMismatch::FeasibleSet => f.feasible_set = FeasibleSet::Toleranced { rows: pin(9) },
            FrameMismatch::Uncertainty => f.uncertainty = Uncertainty::Statistical(coverage()),
        }
        assert_eq!(
            plan.gap_in(&f),
            GapState::Open {
                reason: OpenReason::Mismatch(field)
            }
        );
        assert_eq!(
            plan.require_relative(&f, n(0)).unwrap_err().refusal_code(),
            Some(211)
        );
        if f.basis != basis() {
            assert_eq!(
                report::read(&plan, &p, &[], f.basis)
                    .unwrap_err()
                    .refusal_code(),
                Some(934)
            );
        }
    }
    let other = Problem::new(pin(4), p.variables().to_vec(), vec![]).unwrap();
    assert_eq!(
        report::lp(&other, &c, basis()).unwrap_err().refusal_code(),
        Some(934)
    );
    assert_eq!(
        report::read(&plan, &other, &[], basis())
            .unwrap_err()
            .refusal_code(),
        Some(934)
    );
}

#[test]
fn projection_loss_is_not_the_batch_optimality_gap() {
    let p = model(n(0), Some(q(52, 10)), n(1), vec![]);
    let steps = [(0, n(2))];
    let mut meter = Budget::new(100);
    let proof = lattice::project(&p, &steps, 3, &mut meter).unwrap();
    let plan = report::batch(&p, &proof, &steps, basis(), &mut meter).unwrap();
    assert_eq!(plan.value(), n(4));
    assert_eq!(plan.require_projection().unwrap().loss, q(12, 10));
    assert_eq!(plan.proof().numerical().upper(), Some(q(52, 10)));
    assert_eq!(plan.bound().unwrap().upper(), n(4));
    assert_eq!(plan.bound().unwrap().kind(), BoundKind::BatchCoverage);
    assert_ne!(plan.frame().problem, p.digest());
    plan.require_optimal().unwrap();
    assert_eq!(
        report::read(&plan, &p, &[], basis())
            .unwrap_err()
            .refusal_code(),
        Some(934)
    );
    assert!(report::batch(&p, &proof, &[(0, n(1))], basis(), &mut meter).is_err());
    assert!(report::batch(&p, &proof, &steps, basis(), &mut Budget::new(0)).is_err());
    let continuous = report::lp(&p, proof.executed(), basis()).unwrap();
    assert_eq!(
        continuous.opt_gap(),
        GapState::Closed {
            absolute: q(6, 5),
            relative: q(3, 13)
        }
    );
    assert!(continuous.require_optimal().is_err());
}

#[test]
fn release_replay_and_optimization_refer_to_the_same_policy() {
    let build = |at| {
        Tree::new(
            [(1, 3), (2, -1)]
                .map(|(i, price)| Scenario {
                    id: pin(i),
                    probability: q(1, 2),
                    history: History::default(),
                    problem: model(n(0), Some(n(5)), n(price), vec![]),
                })
                .to_vec(),
            vec![Decision::at(SimTimeNs(at))],
        )
        .unwrap()
    };
    let tree = build(1);
    let Outcome::Optimal(cert) = Reference
        .solve(tree.problem(), &mut Budget::new(100))
        .unwrap()
    else {
        panic!("expected finite policy")
    };
    let plan = report::lp(tree.problem(), &cert, basis()).unwrap();
    let report = report::attach_policy(plan, &tree).unwrap();
    let policy = report.nonanticipativity().unwrap();
    assert_eq!(policy.expected(), n(5));
    assert_eq!(policy.realized(), &[n(15), n(-5)]);
    assert_eq!(
        report::attach_policy(report, &build(2))
            .unwrap_err()
            .refusal_code(),
        Some(934)
    );
}
