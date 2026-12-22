//! Paired bounds must not turn an attractive incumbent into a false bid.

use forl_opt::Budget;
use forl_opt::displacement::{self, Arm, Error, Freight, Offer, PurchaseVerdict};
use forl_opt::lattice::{BatchOutcome, ProjectionError};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Stop, Variable};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn q(num: i128, den: i128) -> Q {
    Q::new(num, den).unwrap()
}

fn fixture(invoice: Q) -> (Problem, Vec<(usize, Q)>, Offer) {
    let variable = |name: &str, upper, profit| Variable {
        name: name.into(),
        lower: Q::ZERO,
        upper: Some(upper),
        profit,
    };
    let p = Problem::new(
        Digest32::of("forl.bounded-valuation.test", b"cargo"),
        vec![
            variable("route", n(2), n(0)),
            variable("sale", n(3), n(1)),
            variable("purchase", n(1), invoice.neg().unwrap()),
        ],
        vec![
            Row {
                name: "yield".into(),
                sense: Sense::AtMost,
                rhs: n(1),
                terms: vec![(0, n(-2)), (1, n(1)), (2, n(-1))],
            },
            Row {
                name: "loss".into(),
                sense: Sense::AtMost,
                rhs: n(3),
                terms: vec![(0, n(1)), (1, n(1))],
            },
        ],
    )
    .unwrap();
    (
        p,
        vec![(0, n(1)), (1, n(1)), (2, n(1))],
        Offer {
            column: 2,
            quantity: n(1),
            freight: Freight::Delivered,
            risk: n(0),
        },
    )
}

#[test]
fn apparently_profitable_incumbents_leave_the_purchase_unresolved() {
    let (p, steps, offer) = fixture(q(1, 2));
    let value =
        displacement::evaluate_bounded(&p, &steps, offer, 2, &mut Budget::new(10_000)).unwrap();
    assert!(matches!(value.base(), BatchOutcome::Feasible(_)));
    assert!(matches!(value.with(), BatchOutcome::Feasible(_)));
    assert_eq!(value.base().executed().lower(), n(1));
    assert_eq!(value.with().executed().lower(), n(2));
    assert_eq!(value.base().upper(), q(7, 3));
    assert_eq!(value.with().upper(), q(8, 3));
    assert_eq!(value.witness_gain(), q(1, 2));
    assert_eq!(value.incremental_bounds(), [q(-1, 3), q(5, 3)]);
    assert_eq!(value.p_star_bounds(), [q(-1, 3), q(5, 3)]);
    assert_eq!(value.exact_p_star(), None);
    assert_eq!(value.quote(), q(1, 2));
    assert_eq!(value.headroom_bounds(), [q(-5, 6), q(7, 6)]);
    assert_eq!(value.net_gain_bounds(), [q(-5, 6), q(7, 6)]);
    assert_eq!(value.verdict(), PurchaseVerdict::Unresolved);
    value
        .verify(&p, &steps, offer, &mut Budget::new(100))
        .unwrap();

    let solved =
        displacement::evaluate_bounded(&p, &steps, offer, 3, &mut Budget::new(10_000)).unwrap();
    let strict = displacement::evaluate(&p, &steps, offer, 3, &mut Budget::new(10_000)).unwrap();
    assert_eq!(solved.exact_p_star(), Some(n(0)));
    assert_eq!(solved.p_star_bounds(), [strict.p_star(); 2]);
    assert_eq!(solved.net_gain_bounds(), [strict.net_gain(); 2]);
    assert_eq!(solved.witness_gain(), q(-1, 2));
    assert_eq!(solved.verdict(), PurchaseVerdict::NotProfitable);
    solved
        .verify(&p, &steps, offer, &mut Budget::new(100))
        .unwrap();
}

#[test]
fn verdicts_use_both_endpoints_and_keep_negative_quotes() {
    for (invoice, expected) in [
        (n(-2), PurchaseVerdict::Profitable),
        (q(-1, 3), PurchaseVerdict::Unresolved),
        (q(1, 2), PurchaseVerdict::Unresolved),
        (q(5, 3), PurchaseVerdict::NotProfitable),
        (n(2), PurchaseVerdict::NotProfitable),
    ] {
        let (p, steps, offer) = fixture(invoice);
        let value =
            displacement::evaluate_bounded(&p, &steps, offer, 2, &mut Budget::new(10_000)).unwrap();
        assert_eq!(value.verdict(), expected);
        assert_eq!(value.quote(), invoice);
        assert_eq!(value.p_star_bounds(), [q(-1, 3), q(5, 3)]);
    }
}

#[test]
fn freight_risk_and_pricing_quantity_enter_each_endpoint_once() {
    let (p, steps, mut offer) = fixture(q(1, 2));
    offer.quantity = n(2);
    offer.freight = Freight::Fob(q(1, 6));
    offer.risk = q(1, 3);
    let value =
        displacement::evaluate_bounded(&p, &steps, offer, 2, &mut Budget::new(10_000)).unwrap();
    assert_eq!(value.p_star_bounds(), [q(-5, 12), q(7, 12)]);
    assert_eq!(value.quote(), q(1, 4));
    assert_eq!(value.headroom_bounds(), [q(-2, 3), q(1, 3)]);
    assert_eq!(value.net_gain_bounds(), [q(-4, 3), q(2, 3)]);
    assert_eq!(value.witness_gain(), n(0));
    value
        .verify(&p, &steps, offer, &mut Budget::new(100))
        .unwrap();
    let solved =
        displacement::evaluate_bounded(&p, &steps, offer, 3, &mut Budget::new(10_000)).unwrap();
    assert_eq!(solved.p_star_bounds(), [q(-1, 4); 2]);
    assert_eq!(solved.net_gain_bounds(), [n(-1); 2]);
}

#[test]
fn guaranteed_bids_use_the_lower_endpoint_and_one_tick_inside_the_boundary() {
    let (p, steps, offer) = fixture(q(1, 2));
    let value =
        displacement::evaluate_bounded(&p, &steps, offer, 2, &mut Budget::new(10_000)).unwrap();
    for tick in [q(1, 6), q(1, 4)] {
        assert_eq!(value.price_to(n(0), n(0), tick).unwrap(), q(-1, 2));
    }
    for (rival, margin, tick) in [
        (n(-1), n(0), q(1, 6)),
        (q(1, 3), q(1, 6), q(1, 4)),
        (n(0), q(1, 6), q(1, 6)),
    ] {
        let bid = value.price_to(rival, margin, tick).unwrap();
        let boundary = value.p_star_bounds()[0]
            .sub(rival.max(n(0)))
            .unwrap()
            .sub(margin)
            .unwrap();
        assert!(bid < boundary);
        assert!(bid.add(tick).unwrap() >= boundary);
    }
    assert_eq!(value.price_to(n(0), n(0), n(0)), Err(Error::InvalidTerms));
    assert_eq!(value.price_to(n(0), n(-1), n(1)), Err(Error::InvalidTerms));
    let solved =
        displacement::evaluate_bounded(&p, &steps, offer, 3, &mut Budget::new(10_000)).unwrap();
    assert_eq!(solved.price_to(n(0), n(0), q(1, 6)).unwrap(), q(-1, 6));
}

#[test]
fn stale_inputs_missing_incumbents_and_exhausted_replay_cannot_publish_a_value() {
    let (p, steps, offer) = fixture(q(1, 2));
    assert_eq!(
        displacement::evaluate_bounded(&p, &steps, offer, 1, &mut Budget::new(10_000)),
        Err(Error::Projection(Arm::Base, ProjectionError::NodeLimit))
    );
    // The exact API remains strict even when the new API can retain witnesses.
    assert_eq!(
        displacement::evaluate(&p, &steps, offer, 2, &mut Budget::new(10_000)),
        Err(Error::Projection(Arm::Base, ProjectionError::NodeLimit))
    );
    let mut ample = Budget::new(10_000);
    let value = displacement::evaluate_bounded(&p, &steps, offer, 2, &mut ample).unwrap();
    assert_eq!(
        displacement::evaluate_bounded(&p, &steps, offer, 2, &mut Budget::new(ample.used() - 1)),
        Err(Error::Projection(
            Arm::With,
            ProjectionError::Stopped(Stop::Budget)
        ))
    );
    assert_eq!(
        value.verify(&p, &steps, offer, &mut Budget::new(0)),
        Err(Error::Projection(
            Arm::Base,
            ProjectionError::Stopped(Stop::Budget)
        ))
    );
    assert_eq!(
        value.verify(
            &p,
            &steps,
            Offer {
                risk: n(1),
                ..offer
            },
            &mut Budget::new(100)
        ),
        Err(Error::Stale)
    );
    let (new_quote, _, _) = fixture(n(1));
    assert_eq!(
        value.verify(&new_quote, &steps, offer, &mut Budget::new(100)),
        Err(Error::Stale)
    );
    let mut other_steps = steps.clone();
    other_steps[0].1 = n(2);
    assert!(
        value
            .verify(&p, &other_steps, offer, &mut Budget::new(100))
            .is_err()
    );
}

#[test]
fn every_limited_interval_contains_the_independently_enumerated_optimum_difference() {
    // Invoice and fees cannot influence either invoice-free optimum.
    for invoice in [-2, 0, 1, 2] {
        for fee in [0, 1] {
            let (p, steps, mut offer) = fixture(n(invoice));
            offer.risk = n(fee);
            let mut optima = [n(0); 2];
            for (purchase, optimum) in optima.iter_mut().enumerate() {
                for x in 0..=2i128 {
                    for y in 0..=3i128 {
                        if y - 2 * x - purchase as i128 <= 1 && y + x <= 3 {
                            *optimum = (*optimum).max(n(y));
                        }
                    }
                }
            }
            let exact = optima[1].sub(optima[0]).unwrap().sub(n(fee)).unwrap();
            for limit in [2, 3, 10] {
                let value = displacement::evaluate_bounded(
                    &p,
                    &steps,
                    offer,
                    limit,
                    &mut Budget::new(10_000),
                )
                .unwrap();
                let [low, high] = value.p_star_bounds();
                assert!(low <= exact && exact <= high);
                if limit >= 3 {
                    assert_eq!([low, high], [exact; 2]);
                }
            }
        }
    }
}

#[test]
fn whole_purchase_column_scaling_is_independent_of_delivered_pricing_quantity() {
    let (original, mut steps, mut offer) = fixture(q(1, 2));
    let mut columns = original.variables().to_vec();
    columns[2].upper = Some(n(2));
    columns[2].profit = q(-1, 4); // Two column units still invoice one half.
    let mut rows = original.rows().to_vec();
    rows[0].terms = vec![(0, n(-2)), (1, n(1)), (2, q(-1, 2))];
    let p = Problem::new(original.context(), columns, rows).unwrap();
    steps[2].1 = n(2);
    offer.quantity = n(3); // Delivered pricing units are a separate basis.
    let value =
        displacement::evaluate_bounded(&p, &steps, offer, 2, &mut Budget::new(10_000)).unwrap();
    assert_eq!(value.with().executed().primal()[2], n(2));
    assert_eq!(value.quote(), q(1, 6));
    assert_eq!(value.p_star_bounds(), [q(-1, 9), q(5, 9)]);
    assert_eq!(value.net_gain_bounds(), [q(-5, 6), q(7, 6)]);
    assert_eq!(value.witness_gain(), q(1, 2));
    value
        .verify(&p, &steps, offer, &mut Budget::new(100))
        .unwrap();
}

#[test]
fn a_completed_arm_uses_its_integer_bound_while_the_other_search_remains_open() {
    let (original, steps, offer) = fixture(q(1, 2));
    let mut rows = original.rows().to_vec();
    rows[0].terms = vec![(0, n(-2)), (1, n(1))];
    rows[1].terms.push((2, q(-1, 2)));
    let p = Problem::new(original.context(), original.variables().to_vec(), rows).unwrap();
    let value =
        displacement::evaluate_bounded(&p, &steps, offer, 3, &mut Budget::new(10_000)).unwrap();
    assert!(matches!(value.base(), BatchOutcome::Optimal(_)));
    assert!(matches!(value.with(), BatchOutcome::Feasible(_)));
    assert_eq!(value.base().continuous().lower(), q(7, 3));
    assert_eq!(value.base().upper(), n(2));
    assert_eq!(value.with().executed().lower(), n(1));
    assert_eq!(value.with().upper(), q(8, 3));
    assert_eq!(value.p_star_bounds(), [n(-1), q(2, 3)]);
    assert_eq!(value.headroom_bounds(), [q(-3, 2), q(1, 6)]);
    assert_eq!(value.verdict(), PurchaseVerdict::Unresolved);
    value
        .verify(&p, &steps, offer, &mut Budget::new(100))
        .unwrap();
    let solved =
        displacement::evaluate_bounded(&p, &steps, offer, 5, &mut Budget::new(10_000)).unwrap();
    assert_eq!(solved.p_star_bounds(), [n(0); 2]);
}
