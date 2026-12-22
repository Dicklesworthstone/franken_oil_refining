//! Price, inventory and blend decisions with original-unit witness replay.
use forl_opt::{Budget, Outcome, Reference, check};
use forl_plan::blend::{Allocation, Blend, Channel, Component, Outlet, Period, Spec, Summary};
use forl_plan::{Digest32, Q, Solve};

fn n(x: i128) -> Q {
    Q::integer(x)
}
fn q(x: i128, y: i128) -> Q {
    Q::new(x, y).unwrap()
}
fn pin(id: u8) -> Digest32 {
    Digest32::of("forl.blend.solve.test", &[id])
}

fn channel(name: &str, price: i128, capacity: i128) -> Channel {
    Channel {
        name: name.into(),
        netback: n(price),
        capacity: n(capacity),
        minimum: Q::ZERO,
        specs: Vec::new(),
    }
}

fn optimal(blend: &Blend) -> (Allocation, check::Certificate, Summary) {
    let plan = blend.compile().unwrap();
    let Outcome::Optimal(c) = Reference
        .solve(&plan.problem, &mut Budget::new(1000))
        .unwrap()
    else {
        panic!("expected a finite blend optimum")
    };
    assert!(c.optimal());
    assert_eq!(plan.problem.digest(), c.problem());
    assert_eq!(
        check::check(&plan.problem, c.primal(), c.dual()).unwrap(),
        c
    );
    let report = plan.summarize(c.primal()).unwrap();
    assert_eq!(report.contribution, c.lower());
    (plan, c, report)
}

fn infeasible(blend: &Blend) {
    let p = blend.compile().unwrap().problem;
    let Outcome::Infeasible { problem, dual } =
        Reference.solve(&p, &mut Budget::new(1000)).unwrap()
    else {
        panic!("expected a proven physical or commercial conflict")
    };
    assert_eq!(p.digest(), problem);
    check::farkas(&p, &dual).unwrap();
}

fn two_streams() -> Blend {
    let stock = |name: &str, mass, sulfur, nitrogen| Component {
        name: name.into(),
        opening: n(mass),
        capacity: n(100),
        quality: vec![n(sulfur), n(nitrogen)],
        terminal: vec![],
    };
    let mut premium = channel("domestic", 9, 100);
    premium.specs = vec![Spec::Max(n(10)), Spec::Any];
    let mut export = channel("export", 4, 100);
    export.specs = vec![Spec::Any; 2];
    Blend {
        context: pin(0),
        qualities: vec!["sulfur-ppm".into(), "nitrogen-ppm".into()],
        components: vec![stock("light", 60, 5, 7), stock("heavy", 40, 35, 1)],
        periods: vec![Period {
            edition: pin(1),
            receipts: vec![Q::ZERO; 2],
            holding_cost: vec![Q::ZERO; 2],
            channels: vec![premium, export],
        }],
    }
}

#[test]
fn premium_volume_follows_the_exact_quality_frontier_across_spec_editions() {
    let mut b = two_streams();
    for limit in 4..=18 {
        b.periods[0].edition = pin(limit as u8);
        b.periods[0].channels[0].specs[0] = Spec::Max(n(limit));
        let (_, _, r) = optimal(&b);
        // The smallest achievable sulfur is 5. Up to the whole-pool
        // average of 17, every premium unit consumes (35 − limit)/30
        // units of light stock. There are only 60 available.
        let premium = if limit < 5 {
            Q::ZERO
        } else {
            q(60 * 30, 35 - limit).min(n(100))
        };
        assert_eq!(r.sales[0][0].amount, premium);
        assert_eq!(r.sales[0][1].amount, n(100).sub(premium).unwrap());
        assert_eq!(r.revenue, n(400).add(n(5).mul(premium).unwrap()).unwrap());
        let sulfur = r.sales[0][0].quality.as_ref().map(|values| values[0]);
        assert_eq!(sulfur, (limit >= 5).then_some(n(limit.min(17))));
        if limit >= 17 {
            assert!(r.sales[0][1].quality.is_none());
        }
    }
}

#[test]
fn simultaneous_limits_can_make_a_previously_feasible_contract_impossible() {
    let mut b = two_streams();
    let (_, _, initial) = optimal(&b);
    assert_eq!(initial.sales[0][0].amount, n(72));
    // Subject to this additional band, heavy stock is limited to 10%.
    let minimum = q(32, 5);
    b.periods[0].channels[0].specs[1] = Spec::Band {
        minimum,
        maximum: n(7),
    };
    let (plan, c, report) = optimal(&b);
    let sales = &report.sales[0][0];
    assert_eq!(sales.amount, q(200, 3));
    assert_eq!(sales.quality, Some(vec![n(8), minimum]));
    let flows = &plan.periods[0].flows[0];
    assert_eq!(c.primal()[flows[0]], n(60));
    assert_eq!(c.primal()[flows[1]], q(20, 3));
    b.periods[0].channels[0].minimum = sales.amount;
    optimal(&b);
    b.periods[0].channels[0].minimum = sales.amount.add(q(1, 1_000_000)).unwrap();
    infeasible(&b);
}

fn storage() -> Blend {
    Blend {
        context: pin(2),
        qualities: vec![],
        components: vec![Component {
            name: "rundown".into(),
            quality: vec![],
            opening: n(80),
            capacity: n(100),
            terminal: vec![],
        }],
        periods: vec![
            Period {
                edition: pin(3),
                receipts: vec![Q::ZERO],
                holding_cost: vec![n(2)],
                channels: vec![channel("early", 5, 150)],
            },
            Period {
                edition: pin(4),
                receipts: vec![n(50)],
                holding_cost: vec![Q::ZERO],
                channels: vec![channel("late", 10, 150)],
            },
        ],
    }
}

#[test]
fn storage_value_is_capped_by_the_next_receipt_and_reverses_at_high_carry_cost() {
    let mut b = storage();
    let (plan, c, r) = optimal(&b);
    assert_eq!(r.sales[0][0].amount, n(30));
    assert_eq!(c.primal()[plan.periods[0].stock[0]], n(50));
    assert_eq!(c.slack()[plan.periods[1].peak[0]], Q::ZERO);
    assert_eq!(r.sales[1][0].amount, n(100));
    assert_eq!(r.holding_cost, n(100));
    assert_eq!(r.contribution, n(1050));
    b.components[0].capacity = n(101);
    let (_, _, extra) = optimal(&b);
    assert_eq!(extra.contribution.sub(r.contribution).unwrap(), n(3));
    b.periods[0].holding_cost[0] = n(6);
    let (_, _, sell_now) = optimal(&b);
    assert_eq!(sell_now.sales[0][0].amount, n(80));
    assert_eq!(sell_now.sales[1][0].amount, n(50));
    assert_eq!(sell_now.contribution, n(900));
}

#[test]
fn an_outage_requires_room_before_the_next_sale_even_if_final_stock_is_zero() {
    let mut b = storage();
    b.periods[0].channels.clear();
    b.periods[1].receipts[0] = n(20);
    let (plan, cert, r) = optimal(&b);
    assert_eq!(cert.primal()[plan.periods[0].stock[0]], n(80));
    assert_eq!(cert.primal()[plan.periods[1].stock[0]], Q::ZERO);
    assert_eq!(r.sales[1][0].amount, n(100));
    // A second dock can sell the extra grain, but only after the fill.
    b.periods[1].channels.push(channel("extra", 4, 1));
    b.periods[1].receipts[0] = n(20).add(q(1, 1_000_000)).unwrap();
    infeasible(&b);
    b.periods[0].channels.push(channel("relief", 1, 1));
    let (_, _, relief) = optimal(&b);
    assert_eq!(relief.sales[0][0].amount, q(1, 1_000_000));
}

#[test]
fn terminal_value_matches_an_explicit_continuation_with_costly_disposal() {
    let mut b = storage();
    b.periods.truncate(1);
    b.periods[0].channels.clear();
    b.periods[0].holding_cost[0] = Q::ZERO;
    b.components[0].capacity = n(150);
    b.components[0].opening = n(150);
    b.components[0].terminal = vec![
        Outlet {
            capacity: n(100),
            netback: n(5),
        },
        Outlet {
            capacity: n(150),
            netback: n(-2),
        },
    ];
    let (p, c, mark) = optimal(&b);
    assert_eq!(mark.terminal_value, n(400));
    assert_eq!(c.primal()[p.terminal[0][0]], n(100));
    assert_eq!(c.primal()[p.terminal[0][1]], n(50));
    b.components[0].terminal.clear();
    infeasible(&b);
    b.periods.push(Period {
        edition: pin(5),
        receipts: vec![Q::ZERO],
        holding_cost: vec![Q::ZERO],
        channels: vec![channel("lift", 5, 100), channel("disposal", -2, 150)],
    });
    let (_, _, extended) = optimal(&b);
    assert_eq!(extended.terminal_value, Q::ZERO);
    assert_eq!(extended.contribution, mark.contribution);
}
