//! All witnesses here are supplied independently of any LP backend.
use Sense::{AtMost, Equal};
use forl_opt::check::{CheckError, check, farkas, inspect, unbounded};
use forl_plan::{Arithmetic, Digest32, Problem, Q, Row, Sense, Variable};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn q(num: i128, den: i128) -> Q {
    Q::new(num, den).unwrap()
}

fn variable(name: &str, lower: i128, upper: Option<i128>, profit: Q) -> Variable {
    Variable {
        name: name.into(),
        lower: n(lower),
        upper: upper.map(n),
        profit,
    }
}

fn row(name: &str, sense: Sense, rhs: i128, terms: &[(usize, Q)]) -> Row {
    Row {
        name: name.into(),
        sense,
        rhs: n(rhs),
        terms: terms.to_vec(),
    }
}

fn model(variables: Vec<Variable>, rows: Vec<Row>) -> Problem {
    Problem::new(
        Digest32::of("forl.opt.check.fixture", b"one-period"),
        variables,
        rows,
    )
    .unwrap()
}

#[test]
fn refinery_orc14_decimal_repair_and_exact_optimum() {
    let p = forl_plan::orc14();
    let decimal = [q(1_396_551, 100_000), q(26_255_172, 100_000), n(0), n(0)];
    let rounded = [q(262_069, 10), q(68_966, 10)];
    assert_eq!(
        check(&p, &rounded, &decimal),
        Err(CheckError::RowViolation {
            row: 0,
            slack: q(-24, 1000)
        })
    );
    let repaired = [q(262_068, 10), q(68_965, 10)];
    let cert = check(&p, &repaired, &decimal).unwrap();
    assert_eq!(cert.problem(), p.digest());
    assert_eq!(cert.primal(), &repaired);
    assert_eq!(cert.dual(), &decimal);
    assert_eq!(
        cert.slack(),
        &[q(1, 10), q(1, 100), q(89_658, 100), q(50_001, 100)]
    );
    assert_eq!(cert.reduced_costs(), &[q(6, 1_000_000), q(36, 10_000_000)]);
    assert_eq!(cert.lower(), q(86_027_184, 100));
    assert_eq!(cert.upper(), Some(q(860_275_902, 1000)));
    assert_eq!(cert.gap(), Some(q(4062, 1000)));
    assert!(!cert.optimal());
    let tolerance = cert.lower().div(n(2000)).unwrap();
    cert.require_gap(tolerance).unwrap();

    let display = check(&p, &repaired, &[n(14), q(2626, 10), n(0), n(0)]).unwrap();
    assert_eq!(display.upper(), Some(n(861_200)));
    assert!(matches!(
        display.require_gap(tolerance),
        Err(CheckError::GapExceeded { .. })
    ));

    let optimum = check(
        &p,
        &[q(760_000, 29), q(200_000, 29)],
        &[q(405, 29), q(7_614, 29), n(0), n(0)],
    )
    .unwrap();
    assert!(optimum.optimal());
    assert_eq!(optimum.lower(), q(24_948_000, 29));
    assert_eq!(optimum.lower(), optimum.upper().unwrap());
}

#[test]
fn approximate_duals_prove_bounds_without_a_repair_loop() {
    let p = model(
        vec![
            variable("x", 0, Some(7), n(4)),
            variable("y", 0, Some(10), n(3)),
        ],
        vec![
            row("one", AtMost, 10, &[(0, n(1)), (1, n(1))]),
            row("two", AtMost, 14, &[(0, n(2)), (1, n(1))]),
        ],
    );
    let exact = check(&p, &[n(4), n(6)], &[n(2), n(1)]).unwrap();
    assert_eq!(exact.upper(), Some(n(34)));
    assert!(exact.optimal());
    let loose = check(&p, exact.primal(), &[n(2), q(9, 10)]).unwrap();
    assert_eq!(loose.reduced_costs(), &[q(1, 5), q(1, 10)]);
    assert_eq!(loose.upper(), Some(n(35)));
    assert_eq!(loose.require_gap(n(1)), Ok(()));
    assert_eq!(
        loose.require_gap(n(0)).unwrap_err().refusal_code(),
        Some(211)
    );
    let different = check(&p, &[n(0), n(10)], exact.dual()).unwrap();
    assert_eq!(different.gap(), Some(n(4)));
    assert_eq!(
        check(&p, &[n(5), n(5)], exact.dual())
            .unwrap_err()
            .refusal_code(),
        Some(933)
    );
}

#[test]
fn free_equality_prices_and_signed_lower_bounds_survive_inequality_clamping() {
    let p = model(
        vec![
            variable("feed", -2, Some(3), n(-5)),
            variable("draw", -1, None, n(2)),
            variable("sale", 1, Some(3), n(3)),
        ],
        vec![
            row("balance", Equal, -1, &[(0, n(1)), (1, n(-1))]),
            row("limit", AtMost, 2, &[(0, n(1)), (1, n(1))]),
        ],
    );
    let proof = check(&p, &[n(-2), n(-1), n(3)], &[n(-2), n(-10)]).unwrap();
    assert_eq!(proof.dual(), &[n(-2), n(0)]);
    assert_eq!(proof.slack(), &[n(0), n(5)]);
    assert_eq!(proof.reduced_costs(), &[n(-3), n(0), n(3)]);
    assert_eq!(proof.lower(), n(17));
    assert!(proof.optimal());
}

#[test]
fn exact_zero_on_an_open_column_is_distinct_from_a_tiny_positive_residual() {
    let p = model(
        vec![variable("run", 0, None, n(1))],
        vec![row("balance", Equal, 1, &[(0, n(1))])],
    );
    assert!(check(&p, &[n(1)], &[n(1)]).unwrap().optimal());
    let d = 1i128 << 110;
    let loose = check(&p, &[n(1)], &[q(d - 1, d)]).unwrap();
    assert_eq!(loose.reduced_costs(), &[q(1, d)]);
    assert_eq!(loose.lower(), n(1));
    assert_eq!(loose.upper(), None);
    assert_eq!(loose.gap(), None);
    assert_eq!(loose.require_gap(n(10)), Err(CheckError::DualUnproved));
    assert_eq!(loose.require_gap(n(-1)), Err(CheckError::InvalidTolerance));
}

#[test]
fn a_tolerated_balance_error_never_creates_a_feasible_lower_witness() {
    let p = model(
        vec![variable("oil", 0, Some(1), n(1_000_000))],
        vec![row("empty", Equal, 0, &[(0, n(1))])],
    );
    let epsilon = q(1, 1_000_000);
    assert_eq!(
        inspect(&p, &[epsilon], &[epsilon]).unwrap(),
        [q(-1, 1_000_000)]
    );
    assert!(matches!(
        check(&p, &[epsilon], &[n(1_000_000)]),
        Err(CheckError::RowViolation { .. })
    ));
    assert!(check(&p, &[n(0)], &[n(1_000_000)]).unwrap().optimal());
    assert_eq!(
        inspect(&p, &[n(2)], &[n(3)]),
        Err(CheckError::OutsideBox { column: 0 })
    );
    assert_eq!(
        inspect(&p, &[n(0)], &[n(-1)]),
        Err(CheckError::InvalidTolerance)
    );
    let hard = model(
        p.variables().to_vec(),
        vec![row("cap", AtMost, 0, &[(0, n(1))])],
    );
    assert_eq!(
        inspect(&hard, &[epsilon], &[epsilon]),
        Err(CheckError::InvalidTolerance)
    );
}

#[test]
fn infeasibility_needs_a_strict_contradiction_with_finite_minimum() {
    let make = |upper| {
        model(
            vec![
                variable("supply", 0, upper, n(0)),
                variable("commitment", 2, None, n(0)),
            ],
            vec![row("stock", Equal, 1, &[(0, n(1)), (1, n(-1))])],
        )
    };
    assert_eq!(farkas(&make(Some(2)), &[n(-1)]), Ok(()));
    assert_eq!(
        farkas(&make(Some(3)), &[n(-1)]),
        Err(CheckError::InvalidFarkas)
    );
    assert_eq!(
        farkas(&make(None), &[n(-1)]),
        Err(CheckError::InvalidFarkas)
    );
    let p = model(
        vec![variable("feed", 0, None, n(0))],
        vec![
            row("cap", AtMost, 2, &[(0, n(1))]),
            row("demand", AtMost, -3, &[(0, n(-1))]),
        ],
    );
    assert_eq!(farkas(&p, &[n(1), n(1)]), Ok(()));
    assert_eq!(farkas(&p, &[n(-1), n(1)]), Err(CheckError::InvalidFarkas));
    assert_eq!(farkas(&p, &[n(0), n(0)]), Err(CheckError::InvalidFarkas));
}

#[test]
fn improving_ray_needs_a_feasible_origin_and_must_preserve_balance_and_box() {
    let make = |upper, sign| {
        model(
            vec![
                variable("run", 1, upper, n(-2)),
                variable("sale", 0, None, n(3)),
            ],
            vec![
                row("balance", Equal, 0, &[(0, n(1)), (1, n(-1))]),
                row("limit", AtMost, 3, &[(0, n(sign))]),
            ],
        )
    };
    let p = make(None, -1);
    let point = [n(1), n(1)];
    assert_eq!(unbounded(&p, &point, &point), Ok(()));
    for bad in [[n(0), n(0)], [n(0), n(1)], [n(-1), n(-1)]] {
        assert_eq!(unbounded(&p, &point, &bad), Err(CheckError::InvalidRay));
    }
    assert_eq!(
        unbounded(&make(Some(2), -1), &point, &point),
        Err(CheckError::InvalidRay)
    );
    assert_eq!(
        unbounded(&make(None, 1), &point, &point),
        Err(CheckError::InvalidRay)
    );
    assert!(unbounded(&p, &[n(0), n(0)], &point).is_err());
}

#[test]
fn round_after_summing_and_reject_dimension_mismatch_or_unrepresentable_products() {
    let p = model(
        vec![
            variable("a", 0, Some(1), q(1, 2)),
            variable("b", 0, Some(1), q(1, 2)),
        ],
        vec![row("sum", AtMost, 2, &[(0, n(1)), (1, n(1))])],
    );
    let proof = check(&p, &[n(1), n(1)], &[n(0)]).unwrap();
    assert_eq!(proof.money(), 1);
    assert_eq!(check(&p, &[n(1), n(0)], &[n(0)]).unwrap().money(), 0);
    for error in [
        check(&p, &[n(0)], &[n(0)]).unwrap_err(),
        check(&p, proof.primal(), &[]).unwrap_err(),
        inspect(&p, proof.primal(), &[]).unwrap_err(),
        farkas(&p, &[n(1), n(1)]).unwrap_err(),
        unbounded(&p, proof.primal(), &[]).unwrap_err(),
    ] {
        assert!(matches!(error, CheckError::WrongLength { .. }));
    }
    let huge = model(
        vec![variable("x", 0, Some(2), n(i128::MAX))],
        vec![row("limit", AtMost, 2, &[(0, n(1))])],
    );
    assert_eq!(
        check(&huge, &[n(2)], &[n(0)]),
        Err(CheckError::Arithmetic(Arithmetic::Overflow))
    );
    assert_eq!(
        check(&huge, &[n(0)], &[n(0)]),
        Err(CheckError::Arithmetic(Arithmetic::Overflow))
    );
}
