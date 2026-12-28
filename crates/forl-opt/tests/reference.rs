use forl_opt::{Budget, Outcome, Reference, SolveError, check};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Solve, Stop, Variable, orc14};

fn n(i: i128) -> Q {
    Q::integer(i)
}
fn q(i: i128, d: i128) -> Q {
    Q::new(i, d).unwrap()
}
fn col(label: &str, price: Q, low: i128, high: Option<i128>) -> Variable {
    Variable {
        name: label.into(),
        profit: price,
        lower: n(low),
        upper: high.map(n),
    }
}

fn model(cols: Vec<Variable>, rows: Vec<(Sense, Vec<Q>, i128)>) -> Problem {
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(i, (sense, a, b))| Row {
            name: format!("r{i}"),
            sense,
            terms: a.into_iter().enumerate().collect(),
            rhs: n(b),
        })
        .collect();
    Problem::new(Digest32::of("forl.reference.test", b"1"), cols, rows).unwrap()
}

fn optimal(p: &Problem) -> check::Certificate {
    let Outcome::Optimal(cert) = Reference.solve(p, &mut Budget::new(200)).unwrap() else {
        panic!("expected a finite optimum")
    };
    assert!(cert.optimal());
    assert_eq!(cert.problem(), p.digest());
    assert_eq!(check::check(p, cert.primal(), cert.dual()).unwrap(), cert);
    cert
}

#[test]
fn textbook_crude_rates_and_opportunity_costs_are_exact() {
    let p = orc14();
    let c = optimal(&p);
    assert_eq!(c.primal(), &[q(760_000, 29), q(200_000, 29)]);
    assert_eq!(c.dual(), &[q(405, 29), q(7_614, 29), n(0), n(0)]);
    assert_eq!(c.lower(), q(24_948_000, 29));
    assert_eq!(c, optimal(&p));
}

/// z comes first, so the solver knows its price before the second step. That step takes it from -1/OLD to -1/NEW, and the difference of the two needs a denominator of
/// 10^39, which no fraction here holds. z costs more than the old price brings and less than the new one, so whoever keeps the old one leaves z out and stops too early.
#[test]
fn a_price_whose_move_does_not_fit_is_summed_up_again() {
    const NEW: i128 = 10_i128.pow(19);
    const OLD: i128 = 10_i128.pow(20) + 1;
    let p = model(
        vec![
            col("z", q(-1, 4 * NEW), 0, Some(1)),
            col("x", n(1), 0, None),
            col("y", q(OLD, NEW), 0, None),
        ],
        vec![(Sense::AtMost, vec![q(-1, OLD), n(1), n(1)], 1)],
    );
    let gain = q(OLD, NEW).sub(n(1)).unwrap();
    assert!(gain.mul(q(-1, OLD)).is_err());
    let c = optimal(&p);
    assert_eq!(c.primal(), &[n(1), n(0), q(OLD + 1, OLD)]);
    assert_eq!(c.dual(), &[q(OLD, NEW)]);
}

#[test]
fn a_signed_box_with_redundant_equalities_and_a_minimum_draw() {
    // x+y=3, y>=4, -3<=x<=2. Maximize 5x-y.
    let p = model(
        vec![col("x", n(5), -3, Some(2)), col("y", n(-1), 0, None)],
        vec![
            (Sense::Equal, vec![n(1), n(1)], 3),
            (Sense::Equal, vec![n(-2), n(-2)], -6),
            (Sense::AtMost, vec![n(0), n(-1)], -4),
            (Sense::Equal, vec![], 0),
        ],
    );
    let c = optimal(&p);
    assert_eq!(c.primal(), &[n(-1), n(4)]);
    assert_eq!(c.lower(), n(-9));
}

#[test]
fn impossible_demands_and_improving_rays_come_with_checkable_proofs() {
    for (terms, b) in [(vec![n(-1)], -5), (vec![], -1)] {
        let p = model(
            vec![col("x", n(1), 1, Some(4))],
            vec![(Sense::AtMost, terms, b)],
        );
        let Outcome::Infeasible { problem, dual } =
            Reference.solve(&p, &mut Budget::new(100)).unwrap()
        else {
            panic!("expected shortage")
        };
        assert_eq!(p.digest(), problem);
        check::farkas(&p, &dual).unwrap();
    }
    let p = model(
        vec![col("x", n(3), 1, None), col("y", n(-1), 0, None)],
        vec![(Sense::Equal, vec![n(1), n(-2)], 3)],
    );
    let Outcome::Unbounded {
        problem,
        point,
        ray,
    } = Reference.solve(&p, &mut Budget::new(100)).unwrap()
    else {
        panic!("expected unbounded")
    };
    assert_eq!(p.digest(), problem);
    check::unbounded(&p, &point, &ray).unwrap();
}

#[test]
fn bland_ties_escape_the_classic_cycling_tableau() {
    let cols = [10, -57, -9, -24]
        .into_iter()
        .enumerate()
        .map(|(j, c)| col(&format!("x{j}"), n(c), 0, None))
        .collect();
    let p = model(
        cols,
        vec![
            (Sense::AtMost, vec![q(1, 2), q(-11, 2), q(-5, 2), n(9)], 0),
            (Sense::AtMost, vec![q(1, 2), q(-3, 2), q(-1, 2), n(1)], 0),
            (Sense::AtMost, vec![n(1)], 1),
        ],
    );
    assert_eq!(optimal(&p).lower(), Q::ONE);
}

#[test]
fn interruption_never_publishes_an_incumbent() {
    let p = orc14();
    let mut meter = Budget::new(100);
    Reference.solve(&p, &mut meter).unwrap();
    let cost = meter.used();
    assert!(cost > 1);
    for units in 0..cost {
        assert_eq!(
            Reference.solve(&p, &mut Budget::new(units)),
            Err(SolveError::Stopped(Stop::Budget))
        );
    }
    assert!(Reference.solve(&p, &mut Budget::new(cost)).is_ok());
}

#[test]
fn compare_signed_resource_models_with_an_independent_vertex_enumeration() {
    // Evaluate determinants in raw integers. Zero is always feasible.
    for slope in -4..=4 {
        for cap in 0..=6 {
            for price in [-3, 0, 2, 7] {
                let lines = [
                    (-1, 0, 0),
                    (0, -1, 0),
                    (1, 0, 5),
                    (0, 1, 7),
                    (slope, 2, cap),
                    (3, -1, 8),
                ];
                let mut best = n(0);
                for &(a, b, c) in &lines {
                    for &(d, e, f) in &lines {
                        let determinant: i128 = a * e - b * d;
                        if determinant == 0 {
                            continue;
                        }
                        let x = (c * e - b * f) * determinant.signum();
                        let y = (a * f - c * d) * determinant.signum();
                        let den = determinant.abs();
                        if lines.iter().all(|&(i, j, k)| i * x + j * y <= den * k) {
                            best = best.max(q(x * price + 3 * y, den));
                        }
                    }
                }
                let p = model(
                    vec![col("x", n(price), 0, Some(5)), col("y", n(3), 0, Some(7))],
                    vec![
                        (Sense::AtMost, vec![n(slope), n(2)], cap),
                        (Sense::AtMost, vec![n(3), n(-1)], 8),
                    ],
                );
                assert_eq!(optimal(&p).lower(), best, "{slope} {cap} {price}");
            }
        }
    }
}
