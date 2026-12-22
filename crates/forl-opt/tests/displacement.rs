//! A finite lot changes the optimal use of a shared refinery bottleneck.

use forl_opt::Budget;
use forl_opt::displacement::{Arm, Error, Freight, Offer, Valuation, evaluate};
use forl_opt::lattice::ProjectionError;
use forl_plan::{Digest32, Problem, Q, Row, Sense, Stop, Variable};

fn n(v: i128) -> Q {
    Q::integer(v)
}
fn q(a: i128, b: i128) -> Q {
    Q::new(a, b).unwrap()
}
fn pin(tag: u8) -> Digest32 {
    Digest32::of("forl.test.displacement", &[tag])
}

fn col(name: &str, upper: Q, profit: Q) -> Variable {
    Variable {
        name: name.into(),
        lower: Q::ZERO,
        upper: Some(upper),
        profit,
    }
}

fn row(name: &str, sense: Sense, rhs: Q, terms: &[(usize, Q)]) -> Row {
    Row {
        name: name.into(),
        sense,
        rhs,
        terms: terms.to_vec(),
    }
}

// A competing feed earns 10 per unit in batches of two. A full new cargo
// yields two saleable units and competes for the same five-unit outlet.
fn plant(invoice: i128) -> Problem {
    Problem::new(
        pin(1),
        vec![
            col("purchase", n(1), n(-invoice)),
            col("marker", n(5), n(10)),
            col("sale", n(2), n(25)),
        ],
        vec![
            row("yield", Sense::Equal, n(0), &[(0, n(-2)), (2, n(1))]),
            row("terminal", Sense::AtMost, n(5), &[(1, n(1)), (2, n(1))]),
            row("pipeline", Sense::AtMost, n(5), &[(1, n(1)), (2, n(1))]),
        ],
    )
    .unwrap()
}

fn terms() -> Offer {
    Offer {
        column: 0,
        quantity: n(2),
        freight: Freight::Fob(n(2)),
        risk: n(1),
    }
}

fn steps() -> [(usize, Q); 2] {
    [(0, n(1)), (1, n(2))]
}

fn value(p: &Problem, offer: Offer) -> Valuation {
    let mut meter = Budget::new(10_000);
    let result = evaluate(p, &steps(), offer, 16, &mut meter).unwrap();
    result.verify(p, &steps(), offer, &mut meter).unwrap();
    result
}

#[test]
fn paired_dispatch_prices_the_displaced_marker_and_crosses_opposite_bounds() {
    let p = plant(26);
    let v = value(&p, terms());
    assert_eq!(v.original(), p.digest());
    assert_eq!(v.offer(), terms());
    assert_eq!(v.base().executed().primal(), &[n(0), n(4), n(0)]);
    assert_eq!(v.with().executed().primal(), &[n(1), n(2), n(2)]);
    assert_eq!(v.base().continuous().lower(), n(50));
    assert_eq!(v.with().continuous().lower(), n(80));
    assert_eq!(v.base().executed().lower(), n(40));
    assert_eq!(v.with().executed().lower(), n(70));
    assert_eq!(v.incremental(), n(30));
    assert_eq!(v.relaxation_bounds(), [q(17, 2), q(37, 2)]);
    assert_eq!(v.p_star(), q(27, 2));
    assert_eq!(v.quote(), n(13));
    assert_eq!(v.headroom(), q(1, 2));
    assert_eq!(v.net_gain(), n(1));
    assert!(v.profitable());
    // Delivered 28 and FOB 26 plus freight 2 are the same landed cost.
    let delivered = value(
        &plant(28),
        Offer {
            freight: Freight::Delivered,
            ..terms()
        },
    );
    assert_eq!(delivered.quote(), n(14));
    assert_eq!(delivered.p_star(), q(29, 2));
    assert_eq!(delivered.net_gain(), v.net_gain());
    assert_eq!(delivered.headroom(), v.headroom());
}

#[test]
fn repricing_leaves_the_two_invoice_free_solutions_but_invalidates_the_bid() {
    let first = value(&plant(26), terms());
    let revised = plant(27);
    let tie = value(&revised, terms());
    assert_eq!(first.base(), tie.base());
    assert_eq!(first.with(), tie.with());
    assert_eq!(first.p_star(), tie.p_star());
    assert!(!tie.profitable());
    assert_eq!(tie.headroom(), n(0));
    let mut meter = Budget::new(1000);
    assert_eq!(
        first.verify(&revised, &steps(), terms(), &mut meter),
        Err(Error::Stale)
    );
    let window = Problem::new(
        pin(2),
        revised.variables().to_vec(),
        revised.rows().to_vec(),
    )
    .unwrap();
    assert_eq!(
        tie.verify(&window, &steps(), terms(), &mut meter),
        Err(Error::Stale)
    );
    for other in [
        Offer {
            risk: n(3),
            freight: Freight::Delivered,
            ..terms()
        },
        Offer {
            quantity: n(1),
            ..terms()
        },
        Offer {
            column: 1,
            ..terms()
        },
    ] {
        assert_eq!(
            tie.verify(&revised, &steps(), other, &mut meter),
            Err(Error::Stale)
        );
    }
    tie.verify(&revised, &[(1, n(2)), (0, n(1))], terms(), &mut meter)
        .unwrap();
    assert_eq!(
        tie.verify(&revised, &[(1, n(1))], terms(), &mut meter),
        Err(Error::Projection(Arm::Base, ProjectionError::InvalidProof))
    );
}

#[test]
fn fractional_lot_size_and_price_ticks_preserve_strict_inequalities() {
    let p = Problem::new(
        pin(3),
        vec![
            col("charge", q(3, 2), n(-5)),
            col("output", q(3, 2), q(16, 3)),
        ],
        vec![row("mass", Sense::Equal, n(0), &[(0, n(1)), (1, n(-1))])],
    )
    .unwrap();
    let offer = Offer {
        column: 0,
        quantity: q(3, 2),
        freight: Freight::Delivered,
        risk: n(0),
    };
    // Fixing the purchase alone suffices even with no other grid columns.
    let v = evaluate(&p, &[], offer, 1, &mut Budget::new(1000)).unwrap();
    assert_eq!(v.with().executed().primal(), &[q(3, 2), q(3, 2)]);
    assert_eq!(v.incremental(), n(8));
    assert_eq!(v.p_star(), q(16, 3));
    assert_eq!(v.relaxation_bounds(), [v.p_star(); 2]);
    assert_eq!(v.quote(), n(5));
    assert_eq!(v.headroom(), q(1, 3));
    assert_eq!(v.net_gain(), q(1, 2));
    assert_eq!(v.price_to(n(-2), n(0), q(1, 6)), Ok(q(31, 6)));
    assert_eq!(v.price_to(q(1, 3), n(0), q(1, 6)), Ok(q(29, 6)));
    assert_eq!(v.price_to(n(0), q(1, 4), n(1)), Ok(n(5)));
    assert_eq!(v.price_to(n(6), n(0), q(1, 3)), Ok(n(-1)));
    assert_eq!(v.price_to(n(0), n(0), n(0)), Err(Error::InvalidTerms));
    assert_eq!(v.price_to(n(0), n(-1), n(1)), Err(Error::InvalidTerms));
}

#[test]
fn exclusion_and_a_broken_baseline_are_distinct_from_a_bad_price() {
    let mut meter = Budget::new(10_000);
    for (forced, failed) in [(n(0), Arm::With), (n(1), Arm::Base)] {
        let p = Problem::new(
            pin(1),
            vec![col("charge", n(1), n(-5))],
            vec![row("obligation", Sense::Equal, forced, &[(0, n(1))])],
        )
        .unwrap();
        assert_eq!(
            evaluate(&p, &[], terms(), 1, &mut meter),
            Err(Error::Projection(failed, ProjectionError::Infeasible))
        );
    }
    // The cargo fits a continuous relaxation but requires half a unit
    // from a one-unit batch service that cannot be split.
    let p = Problem::new(
        pin(1),
        vec![col("charge", n(1), n(-5)), col("service", n(1), n(-1))],
        vec![row("service", Sense::Equal, n(0), &[(0, n(-1)), (1, n(2))])],
    )
    .unwrap();
    let relaxed = evaluate(&p, &[], terms(), 1, &mut meter).unwrap();
    assert!(!relaxed.profitable());
    assert_eq!(relaxed.net_gain(), q(-17, 2));
    assert_eq!(
        evaluate(&p, &[(1, n(1))], terms(), 1, &mut meter),
        Err(Error::Projection(Arm::With, ProjectionError::NodeLimit))
    );
    assert_eq!(
        evaluate(&p, &[(1, n(1))], terms(), 3, &mut meter),
        Err(Error::Projection(Arm::With, ProjectionError::Infeasible))
    );
}

#[test]
fn invalid_terms_and_budget_exhaustion_never_return_a_partial_comparison() {
    let p = plant(26);
    for offer in [
        Offer {
            quantity: n(0),
            ..terms()
        },
        Offer {
            risk: n(-1),
            ..terms()
        },
        Offer {
            freight: Freight::Fob(n(-1)),
            ..terms()
        },
    ] {
        assert_eq!(
            evaluate(&p, &steps(), offer, 10, &mut Budget::new(1000)),
            Err(Error::InvalidTerms)
        );
    }
    let mut vars = p.variables().to_vec();
    vars[0].lower = n(1);
    let committed = Problem::new(p.context(), vars, p.rows().to_vec()).unwrap();
    assert_eq!(
        evaluate(&committed, &steps(), terms(), 10, &mut Budget::new(1000)),
        Err(Error::InvalidPurchase(0))
    );
    let mut meter = Budget::new(1000);
    let v = evaluate(&p, &steps(), terms(), 10, &mut meter).unwrap();
    let stopped = Err(Error::Projection(
        Arm::With,
        ProjectionError::Stopped(Stop::Budget),
    ));
    assert_eq!(
        evaluate(
            &p,
            &steps(),
            terms(),
            10,
            &mut Budget::new(meter.used() - 1)
        ),
        stopped
    );
    assert_eq!(
        v.verify(&p, &steps(), terms(), &mut Budget::new(v.base().nodes())),
        Err(Error::Projection(
            Arm::With,
            ProjectionError::Stopped(Stop::Budget)
        ))
    );
}
