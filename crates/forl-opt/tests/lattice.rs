//! Exact batch dispatch against the original physical rows (§26.2).

use ProjectionError::*;
use Sense::{AtMost, Equal};
use forl_opt::Budget;
use forl_opt::check::{CheckError, check};
use forl_opt::lattice::{ProjectionError, project};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Stop, Variable};

fn n(x: i128) -> Q {
    Q::integer(x)
}
fn q(a: i128, b: i128) -> Q {
    Q::new(a, b).unwrap()
}

fn column(name: &str, lower: Q, upper: Q, profit: i128) -> Variable {
    Variable {
        name: name.into(),
        lower,
        upper: Some(upper),
        profit: n(profit),
    }
}

fn row(name: &str, sense: Sense, rhs: Q, terms: &[(usize, i128)]) -> Row {
    Row {
        name: name.into(),
        sense,
        rhs,
        terms: terms.iter().map(|&(j, value)| (j, n(value))).collect(),
    }
}

fn model(variables: Vec<Variable>, rows: Vec<Row>) -> Problem {
    Problem::new(
        Digest32::of("forl.opt.lattice.test", b"plant"),
        variables,
        rows,
    )
    .unwrap()
}

fn tank() -> Problem {
    model(
        vec![
            column("receipt", n(0), n(10), 1),
            column("peak", n(0), n(100), 0),
        ],
        vec![
            row("peak-before-draw", Equal, q(945, 10), &[(1, 1), (0, -1)]),
            row("delivery", AtMost, q(52, 10), &[(0, 1)]),
        ],
    )
}

#[test]
fn tank_cap_is_rechecked_before_any_later_draw() {
    let p = tank();
    let steps = [(0, n(2))];
    let plan = project(&p, &steps, 3, &mut Budget::new(1000)).unwrap();
    assert_eq!(plan.continuous().primal(), &[q(52, 10), q(997, 10)]);
    let nearest = [n(6), q(1005, 10)];
    assert_eq!(
        check(&p, &nearest, plan.continuous().dual()),
        Err(CheckError::OutsideBox { column: 1 })
    );
    assert_eq!(plan.nodes(), 3);
    assert_eq!(plan.executed().primal(), &[n(4), q(985, 10)]);
    assert_eq!(plan.executed().problem(), p.digest());
    assert_eq!(plan.executed().upper(), Some(q(52, 10)));
    assert_eq!(plan.executed().gap(), Some(q(12, 10)));
    assert_eq!(plan.loss(), q(12, 10));
    plan.verify(&p, &steps, &mut Budget::new(100)).unwrap();
    assert_eq!(
        plan.verify(&p, &[(0, n(1))], &mut Budget::new(100)),
        Err(InvalidProof)
    );
    let revised = Problem::new(
        Digest32::of("forl.opt.lattice.test", b"other-plant"),
        p.variables().to_vec(),
        p.rows().to_vec(),
    )
    .unwrap();
    assert_eq!(
        plan.verify(&revised, &steps, &mut Budget::new(100)),
        Err(InvalidProof)
    );
}

#[test]
fn a_partial_search_or_partial_proof_cannot_publish_an_optimum() {
    let p = tank();
    let steps = [(0, n(2))];
    // At the second node the feasible four-unit dispatch already exists.
    // The other child still needs a checked infeasibility witness.
    for limit in [0, 1, 2] {
        assert_eq!(
            project(&p, &steps, limit, &mut Budget::new(1000)),
            Err(NodeLimit)
        );
    }
    let mut ample = Budget::new(1000);
    let plan = project(&p, &steps, 20, &mut ample).unwrap();
    let spent = ample.used();
    for available in [0, 1, spent - 1] {
        assert_eq!(
            project(&p, &steps, 20, &mut Budget::new(available)),
            Err(Stopped(Stop::Budget))
        );
    }
    assert_eq!(
        plan.verify(&p, &steps, &mut Budget::new(1)),
        Err(Stopped(Stop::Budget))
    );
}

#[test]
fn signed_fractional_steps_allow_continuous_balancing_flows() {
    for (profit, expected) in [(1, q(-3, 2)), (-1, q(-9, 2))] {
        let p = model(
            vec![
                column("signed-change", q(-19, 4), q(-5, 4), 0),
                column("closing", n(0), n(5), profit),
            ],
            vec![row("balance", Equal, n(5), &[(0, -1), (1, 1)])],
        );
        let plan = project(&p, &[(0, q(3, 2))], 10, &mut Budget::new(1000)).unwrap();
        assert_eq!(
            plan.executed().primal(),
            &[expected, n(5).add(expected).unwrap()]
        );
        assert_eq!(plan.loss(), q(1, 4));
    }
}

#[test]
fn no_integer_point_differs_from_an_infeasible_relaxation_and_bad_step_data() {
    for demand in [q(1, 2), n(2)] {
        let p = model(
            vec![column("x", n(0), n(1), 1)],
            vec![row("exact", Equal, demand, &[(0, 1)])],
        );
        let relaxed = project(&p, &[], 1, &mut Budget::new(1000));
        assert_eq!(relaxed.is_ok(), demand == q(1, 2));
        assert_eq!(
            project(&p, &[(0, n(1))], 3, &mut Budget::new(1000)),
            Err(Infeasible)
        );
    }
    let narrow = model(vec![column("x", q(1, 4), q(3, 4), 1)], vec![]);
    assert_eq!(
        project(&narrow, &[(0, n(1))], 1, &mut Budget::new(1000)),
        Err(Infeasible)
    );
    for (steps, error) in [
        (vec![(0, n(0))], InvalidStep(0)),
        (vec![(0, n(-1))], InvalidStep(0)),
        (vec![(0, n(1)), (0, n(2))], DuplicateColumn(0)),
        (vec![(1, n(1))], InvalidColumn(1)),
    ] {
        assert_eq!(
            project(&narrow, &steps, 3, &mut Budget::new(100)),
            Err(error)
        );
    }
    let unbounded = model(
        vec![Variable {
            upper: None,
            ..column("x", n(0), n(1), 1)
        }],
        vec![],
    );
    assert_eq!(
        project(&unbounded, &[(0, n(1))], 1, &mut Budget::new(100)),
        Err(MissingUpper(0))
    );
    assert_eq!(
        project(&unbounded, &[], 1, &mut Budget::new(100)),
        Err(UnboundedRelaxation)
    );
}

#[test]
fn two_unequal_parcel_sizes_match_enumeration_under_competing_limits() {
    for hydrogen in 1..=12 {
        for steam in 1..=12 {
            let p = model(
                vec![column("a", n(0), n(8), 3), column("b", n(0), n(9), 4)],
                vec![
                    row("hydrogen", AtMost, n(hydrogen), &[(0, 2), (1, 1)]),
                    row("steam", AtMost, n(steam), &[(0, 1), (1, 2)]),
                ],
            );
            let mut best = 0;
            for a in [0, 2, 4, 6, 8] {
                for b in [0, 3, 6, 9] {
                    if 2 * a + b <= hydrogen && a + 2 * b <= steam {
                        best = best.max(3 * a + 4 * b);
                    }
                }
            }
            let first =
                project(&p, &[(1, n(3)), (0, n(2))], 100, &mut Budget::new(10_000)).unwrap();
            let again =
                project(&p, &[(0, n(2)), (1, n(3))], 100, &mut Budget::new(10_000)).unwrap();
            assert_eq!(first, again);
            assert_eq!(first.executed().lower(), n(best));
            assert_eq!(
                first.loss(),
                first.continuous().lower().sub(n(best)).unwrap()
            );
        }
    }
}
