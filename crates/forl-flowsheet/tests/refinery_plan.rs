//! Whole-charge commitments and continuous recourse on measured products.
#[allow(dead_code)]
#[path = "../examples/refinery_plan.rs"]
mod fixture;
use fixture::{Study, campaign, optimize, port};
use forl_opt::{Budget, Outcome, Reference, check};
use forl_plan::{Q, Solve};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn q(num: i128, den: i128) -> Q {
    Q::new(num, den).unwrap()
}

fn plan(h2: Q, cost: i128) -> Study {
    let s = optimize(&campaign(h2, n(cost)));
    let c = s.plan.executed();
    let p = s.model.problem();
    s.plan
        .verify(p, &s.steps, &mut Budget::new(100_000))
        .unwrap();
    s.bid
        .verify(p, &s.steps, s.bid.offer(), &mut Budget::new(100_000))
        .unwrap();
    assert_eq!(s.bid.quote(), n(1_070_000));
    assert_eq!(s.bid.profitable(), decisions(&s).0 == Q::ONE);
    assert_eq!(check::check(p, c.primal(), c.dual()).unwrap(), *c);
    assert_eq!(s.cash.contribution, c.lower());
    assert_eq!(s.cash.products.terminal_value, Q::ZERO);
    let blend = s.model.blend();
    for (t, period) in blend.periods.iter().enumerate() {
        let f = &s.model.feeds()[t][0];
        for pool in &f.modes {
            let total = pool
                .iter()
                .fold(Q::ZERO, |v, &j| v.add(c.primal()[j]).unwrap());
            assert_eq!(total, c.primal()[f.rate]);
        }
        for &i in &period.peak {
            assert!(c.slack()[i] >= Q::ZERO);
        }
        for &i in &period.balance {
            assert_eq!(c.slack()[i], Q::ZERO);
        }
        if let Some(quality) = &s.cash.products.sales[t][0].quality {
            assert!(quality[0] <= q(123, 10_000));
            assert!(quality[1] <= q(7, 10_000));
        }
    }
    s
}

fn decisions(s: &Study) -> (Q, Q, Q) {
    let f = &s.model.feeds()[1][0];
    let x = s.plan.executed().primal();
    let carry = s.model.blend().periods[0].stock[0];
    (x[f.rate], x[f.modes[0][1]], x[carry])
}

#[test]
fn blending_with_earlier_clean_stock_changes_the_purchase_decision() {
    let scarce = plan(q(3, 2), 10_000);
    let (buy, deep, hold) = decisions(&scarce);
    assert_eq!((buy, deep), (Q::ONE, Q::ZERO));
    assert!(hold > Q::ZERO);
    let late = &scarce.cash.products.sales[1];
    assert!(late[0].amount > hold);
    assert!(late[1].amount > Q::ZERO);
    assert_eq!(late[0].quality.as_ref().unwrap()[1], q(7, 10_000));
    assert!(late[1].quality.as_ref().unwrap()[1] > q(7, 10_000));
    assert_eq!(scarce.cash.feed_cost, n(2_070_000));
    // Without the offered cargo it is better to sell all the light oil now.
    let stock = scarce.model.blend().periods[0].stock[0];
    assert_eq!(scarce.bid.base().executed().primal()[stock], Q::ZERO);
    assert_eq!(scarce.bid.with().executed().primal()[stock], hold);
    assert!(scarce.bid.p_star() > n(1_090_000));

    let costly = plan(q(3, 2), 500_000);
    assert_eq!(decisions(&costly), (Q::ZERO, Q::ZERO, Q::ZERO));
    assert_eq!(costly.cash.feed_cost, n(1_000_000));
    assert!(costly.bid.p_star() < costly.bid.quote());
    assert!(costly.bid.net_gain() < Q::ZERO);
    assert!(costly.cash.contribution < scarce.cash.contribution);
}

#[test]
fn fractional_hydrogen_relief_cannot_upgrade_half_a_physical_lot() {
    let scarce = plan(q(3, 2), 10_000);
    let partial = plan(n(2), 10_000);
    assert!(partial.plan.loss() > Q::ZERO);
    assert_eq!(partial.cash, scarce.cash);
    assert_eq!(partial.bid.p_star(), scarce.bid.p_star());
    let full = plan(q(5, 2), 10_000);
    assert_eq!(decisions(&full), (Q::ONE, Q::ONE, Q::ZERO));
    assert_eq!(full.cash.products.sales[1][1].amount, Q::ZERO);
    assert!(full.cash.contribution > partial.cash.contribution);
    assert!(full.bid.p_star() > n(1_360_000));
    // The relaxation can still blend small fractions of lean and deep
    // product from this one charge. The executed plan runs one whole mode.
    assert_eq!(full.plan.executed().gap(), Some(full.plan.loss()));
}

#[test]
fn a_closed_tide_or_a_waiting_bill_can_remove_the_blending_opportunity() {
    let input = campaign(q(3, 2), n(10_000));
    let reference = optimize(&input);
    let open = port(&input, true, n(0));
    assert_eq!(open.visits[0].cargo, Some(0));
    assert_eq!(open.visits[1].cargo, Some(1));
    assert_eq!(open.operating.products, reference.cash.products);
    assert_eq!(open.contribution, reference.cash.contribution);
    // The heavy cargo is worth its headroom. A waiting bill just under that is paid; just over it, the ship stays away.
    let worth = reference.bid.headroom();
    assert!(worth > n(1));
    let bill = worth.sub(n(1)).unwrap();
    let charged = port(&input, true, bill);
    assert_eq!(charged.visits[1].cargo, Some(1));
    assert_eq!(charged.contribution, open.contribution.sub(bill).unwrap());
    let too_much = worth.add(n(1)).unwrap();
    for log in [port(&input, false, n(0)), port(&input, true, too_much)] {
        assert_eq!(log.visits[1].cargo, None);
        assert_eq!(log.invoices, n(1_000_000));
        assert_eq!(log.fees, Q::ZERO);
        assert_eq!(log.contribution, reference.bid.base().executed().lower());
        assert_eq!(log.operating.products.sales[1][0].amount, Q::ZERO);
        assert!(log.operating.products.sales[0][0].amount > Q::ZERO);
    }
}

#[test]
fn an_unreachable_minimum_sale_is_a_physical_conflict() {
    let mut input = campaign(q(3, 2), n(10_000));
    input.blend.periods[1].channels[0].minimum = n(3);
    let model = input.compile().unwrap();
    let p = model.problem();
    let Outcome::Infeasible { dual, .. } = Reference.solve(p, &mut Budget::new(10_000)).unwrap()
    else {
        panic!("the refinery cannot supply three kilograms")
    };
    check::farkas(p, &dual).unwrap();
}
