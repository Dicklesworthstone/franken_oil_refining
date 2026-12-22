//! A cargo must reach its own source tank before the refinery can process it.

use forl_opt::Budget;
use forl_opt::displacement::{Freight, Offer, evaluate};
use forl_opt::lattice::{ProjectionError, project};
use forl_opt::policy::Policy;
use forl_plan::blend::{Blend, Channel, Component, Outlet, Period};
use forl_plan::landing::{Cargo, Continuation, Error, SimTimeNs, Slot, Supply, Tank};
use forl_plan::production::{Campaign, Feed, Mode, Operation};
use forl_plan::scenario::{History, InfoKey, Scenario, Tree};
use forl_plan::{Digest32, Q};

fn n(v: i128) -> Q {
    Q::integer(v)
}
fn pin(v: u8) -> Digest32 {
    Digest32::of("forl.landing.test", &[v])
}

// One charge fits the CDU per period. A unit run produces a unit for sale.
// Decreasing sale prices make the earliest possible processing day valuable.
fn refinery(prices: &[i128], sources: u8) -> Campaign {
    let periods = prices
        .iter()
        .enumerate()
        .map(|(t, &price)| Period {
            edition: pin(20 + t as u8),
            receipts: vec![n(0)],
            holding_cost: vec![n(1)],
            channels: vec![Channel {
                name: "product".into(),
                minimum: n(0),
                capacity: n(1),
                netback: n(price),
                specs: vec![],
            }],
        })
        .collect();
    let operations = prices
        .iter()
        .map(|_| Operation {
            limits: vec![("CDU".into(), n(1))],
            feeds: (0..sources)
                .map(|i| Feed {
                    name: format!("grade-{i}"),
                    source: pin(i),
                    cost: n(0),
                    minimum: n(0),
                    maximum: n(1),
                    pools: vec![vec![Mode {
                        name: "distill".into(),
                        physical: pin(10 + i),
                        net: n(0),
                        loads: vec![n(1)],
                        outputs: vec![n(1)],
                    }]],
                })
                .collect(),
        })
        .collect();
    Campaign {
        operations,
        paths: None,
        blend: Blend {
            context: pin(50),
            qualities: vec![],
            periods,
            components: vec![Component {
                name: "product".into(),
                opening: n(0),
                capacity: n(1),
                quality: vec![],
                terminal: vec![],
            }],
        },
    }
}

fn tank(source: u8, opening: i128) -> Tank {
    Tank {
        source: pin(source),
        opening: n(opening),
        capacity: n(1),
        step: n(1),
    }
}

fn cargo(tank: usize, invoice: i128, fees: &[i128]) -> Cargo {
    Cargo {
        id: pin(30 + tank as u8),
        tank,
        quantity: n(1),
        invoice: n(invoice),
        required: false,
        earliest: SimTimeNs(10),
        latest: SimTimeNs(10 * fees.len() as i64),
        high_water: false,
        fees: fees.iter().copied().map(n).collect(),
    }
}

fn slot(at: i64) -> Slot {
    Slot {
        at: SimTimeNs(at),
        berth: true,
        high_water: true,
    }
}

fn harbor() -> Supply {
    let mut slots = [10, 20, 30, 40, 50].map(slot).to_vec();
    slots[1].berth = false;
    slots[2].high_water = false;
    let candidate = Cargo {
        high_water: true,
        ..cargo(0, 20, &[0, 1, 2, 3, 4])
    };
    let committed = Cargo {
        required: true,
        earliest: SimTimeNs(40),
        latest: SimTimeNs(40),
        ..cargo(1, 10, &[1; 5])
    };
    Supply {
        slots,
        tanks: vec![tank(0, 1), tank(1, 0)],
        cargoes: vec![candidate, committed],
    }
}

#[test]
fn the_earliest_landing_depends_on_peak_berth_tide_and_prior_commitments() {
    let campaign = refinery(&[100, 90, 80, 70, 60], 2);
    // At 10 the tank is already full, even though it will be drawn that day.
    // At 20 the berth is shut, at 30 the tide is low and at 40 it is booked.
    for (change, arrival, booked, fees, contribution) in [
        ("none", 50, 40, 5, 195),
        ("space", 10, 40, 1, 229),
        ("berth", 20, 40, 2, 228),
        ("tide", 30, 40, 3, 217),
        ("window", 40, 30, 4, 216),
    ] {
        let mut supply = harbor();
        match change {
            "space" => supply.tanks[0].capacity = n(2),
            "berth" => supply.slots[1].berth = true,
            "tide" => supply.slots[2].high_water = true,
            "window" => supply.cargoes[1].earliest = SimTimeNs(30),
            _ => {}
        }
        let schedule = supply.compile(&campaign).unwrap();
        let mut meter = Budget::new(100_000);
        let p = schedule.problem();
        let plan = project(p, schedule.steps(), 2048, &mut meter).unwrap();
        plan.verify(p, schedule.steps(), &mut meter).unwrap();
        let x = plan.executed().primal();
        let log = schedule.replay(x).unwrap();
        assert_eq!(log.invoices, n(30));
        assert_eq!(log.fees, n(fees));
        assert_eq!(log.contribution, n(contribution), "{change}");
        assert_eq!(log.contribution, plan.executed().lower());
        assert_eq!(log.visits.len(), 5);
        let mut stock = [n(1), n(0)];
        for (t, v) in log.visits.iter().enumerate() {
            assert_eq!(v.at, supply.slots[t].at);
            let expected = if v.at == SimTimeNs(arrival) {
                Some(0)
            } else if v.at == SimTimeNs(booked) {
                Some(1)
            } else {
                None
            };
            assert_eq!(v.cargo, expected, "{change}");
            assert_eq!(v.opening, stock);
            if let Some(i) = expected {
                stock[i] = stock[i].add(n(1)).unwrap();
            }
            assert_eq!(v.peak, stock);
            let mut run = [n(0), n(0)];
            if stock[0] > n(0) {
                run[0] = n(1);
            } else if stock[1] > n(0) {
                run[1] = n(1);
            }
            assert_eq!(v.withdrawn, run);
            for i in 0..2 {
                stock[i] = stock[i].sub(run[i]).unwrap();
            }
            assert_eq!(v.closing, stock);
        }
        assert_eq!(stock, [n(0); 2]);
        let mut tampered = x.to_vec();
        tampered[schedule.purchases()[0]] = n(0);
        assert!(schedule.replay(&tampered).is_err());
    }
}

#[test]
fn a_whole_ship_cannot_split_its_only_charge_between_operating_modes() {
    let mut campaign = refinery(&[10], 1);
    let op = &mut campaign.operations[0];
    op.limits.push(("hydrogen".into(), n(1)));
    let pool = &mut op.feeds[0].pools[0];
    pool[0].loads.push(n(0));
    pool[0].net = n(-6);
    pool.push(Mode {
        name: "deep".into(),
        physical: pin(60),
        net: n(0),
        loads: vec![n(1), n(2)],
        outputs: vec![n(1)],
    });
    let supply = Supply {
        slots: vec![slot(10)],
        tanks: vec![tank(0, 0)],
        cargoes: vec![cargo(0, 3, &[0])],
    };
    let schedule = supply.compile(&campaign).unwrap();
    let plan = project(
        schedule.problem(),
        schedule.steps(),
        2048,
        &mut Budget::new(100_000),
    )
    .unwrap();
    let buy = schedule.purchases()[0];
    assert_eq!(plan.continuous().primal()[buy], n(1));
    assert_eq!(plan.executed().primal()[buy], n(1));
    // The relaxed split saves half the six-unit processing cost.
    assert_eq!(plan.continuous().lower(), n(4));
    assert_eq!(plan.executed().lower(), n(1));
    assert_eq!(plan.loss(), n(3));
    assert!(schedule.replay(plan.continuous().primal()).is_err());
    let log = schedule.replay(plan.executed().primal()).unwrap();
    assert_eq!(log.contribution, n(1));
    assert_eq!(log.visits[0].withdrawn, [n(1)]);
}

#[test]
fn the_offer_displaces_another_ship_and_keeps_its_own_landing_fee() {
    // Both lots would fit the CDU and product system together. Only
    // unloading service is shared at a capacity of one ship.
    let mut campaign = refinery(&[10], 2);
    campaign.operations[0].limits[0].1 = n(2);
    campaign.blend.components[0].capacity = n(2);
    campaign.blend.periods[0].channels[0].capacity = n(2);
    let supply = Supply {
        slots: vec![slot(10)],
        tanks: vec![tank(0, 0), tank(1, 0)],
        cargoes: vec![cargo(0, 3, &[2]), cargo(1, 5, &[1])],
    };
    let schedule = supply.compile(&campaign).unwrap();
    let offer = Offer {
        column: schedule.purchases()[0],
        quantity: n(1),
        freight: Freight::Delivered,
        risk: n(0),
    };
    let mut meter = Budget::new(100_000);
    let bid = evaluate(
        schedule.problem(),
        schedule.steps(),
        offer,
        2048,
        &mut meter,
    )
    .unwrap();
    bid.verify(schedule.problem(), schedule.steps(), offer, &mut meter)
        .unwrap();
    let base = schedule.replay(bid.base().executed().primal()).unwrap();
    let with = schedule.replay(bid.with().executed().primal()).unwrap();
    assert_eq!(base.visits[0].cargo, Some(1));
    assert_eq!(with.visits[0].cargo, Some(0));
    assert_eq!(
        (base.invoices, base.fees, base.contribution),
        (n(5), n(1), n(4))
    );
    assert_eq!(
        (with.invoices, with.fees, with.contribution),
        (n(3), n(2), n(5))
    );
    assert_eq!(bid.with().executed().lower(), n(8));
    assert_eq!(bid.p_star(), n(4));
    assert_eq!(bid.net_gain(), n(1));
}

#[test]
fn a_closed_window_excludes_an_offer_but_breaks_a_committed_schedule() {
    let campaign = refinery(&[10], 1);
    let mut supply = Supply {
        slots: vec![Slot {
            high_water: false,
            ..slot(10)
        }],
        tanks: vec![tank(0, 0)],
        cargoes: vec![Cargo {
            high_water: true,
            ..cargo(0, 1, &[0])
        }],
    };
    let mut meter = Budget::new(10_000);
    let optional = supply.compile(&campaign).unwrap();
    let idle = project(optional.problem(), optional.steps(), 32, &mut meter).unwrap();
    assert_eq!(idle.executed().lower(), n(0));
    assert_eq!(
        optional.replay(idle.executed().primal()).unwrap().visits[0].cargo,
        None
    );
    supply.cargoes[0].required = true;
    let committed = supply.compile(&campaign).unwrap();
    assert_eq!(
        project(committed.problem(), committed.steps(), 32, &mut meter),
        Err(ProjectionError::Infeasible)
    );
}

#[test]
fn a_duplicate_feed_charge_or_a_second_tank_for_one_source_is_refused() {
    let mut campaign = refinery(&[100, 90, 80, 70, 60], 2);
    let mut supply = harbor();
    campaign.operations[0].feeds[0].cost = n(1);
    assert!(
        matches!(supply.compile(&campaign), Err(Error::DuplicateInvoice(source)) if source == pin(0))
    );
    campaign.operations[0].feeds[0].cost = n(0);
    supply.tanks.push(tank(0, 0));
    assert!(matches!(
        supply.compile(&campaign),
        Err(Error::InvalidTank(2))
    ));
}

#[test]
fn tide_scenarios_share_a_booking_but_adapt_only_after_the_tide_is_released() {
    let campaign = refinery(&[10, 6], 1);
    let supply = Supply {
        slots: vec![slot(10), slot(20)],
        tanks: vec![tank(0, 0)],
        cargoes: vec![Cargo {
            high_water: true,
            ..cargo(0, 4, &[0, 0])
        }],
    };
    let high = supply.compile(&campaign).unwrap();
    let mut low_supply = supply.clone();
    low_supply.slots[0].high_water = false;
    let low = low_supply.compile(&campaign).unwrap();
    let names = |s: &forl_plan::landing::Schedule| {
        s.problem()
            .variables()
            .iter()
            .map(|v| v.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&high), names(&low));
    assert_eq!(high.steps(), low.steps());
    let clocks = high.decisions(&[SimTimeNs(0)]).unwrap();
    assert_eq!(clocks, low.decisions(&[SimTimeNs(0)]).unwrap());
    assert_eq!(clocks[high.purchases()[0]].time(), SimTimeNs(0));
    for (t, feeds) in high.plant().feeds().iter().enumerate() {
        assert_eq!(clocks[feeds[0].rate].time(), supply.slots[t].at);
    }

    // A forecast available before unloading permits the high-tide branch
    // to sell early. A result released at the second slot cannot do so.
    for (release, expected) in [(10, 4), (20, 2)] {
        let scenarios = [&high, &low]
            .into_iter()
            .enumerate()
            .map(|(i, schedule)| Scenario {
                id: pin(70 + i as u8),
                probability: Q::new(1, 2).unwrap(),
                history: History::new(vec![InfoKey::market(
                    pin(72),
                    pin(73 + i as u8),
                    SimTimeNs(release),
                )])
                .unwrap(),
                problem: schedule.problem().clone(),
            })
            .collect();
        let tree = Tree::new(scenarios, clocks.clone()).unwrap();
        let policy = Policy::solve(&tree, high.steps(), 256, &mut Budget::new(100_000)).unwrap();
        assert_eq!(policy.information().expected(), n(expected));
        let early = policy
            .dispatch()
            .at(SimTimeNs(0), &History::default())
            .unwrap();
        assert_eq!(early.len(), 1);
        assert_eq!(early[0].column, high.purchases()[0]);
        assert_eq!(early[0].amount, n(1));

        let width = high.problem().variables().len();
        let primal = policy.projection().executed().primal();
        let logs: Vec<_> = [&high, &low]
            .into_iter()
            .enumerate()
            .map(|(i, schedule)| {
                schedule
                    .replay(&primal[i * width..(i + 1) * width])
                    .unwrap()
            })
            .collect();
        assert_eq!(
            logs[0]
                .contribution
                .add(logs[1].contribution)
                .unwrap()
                .div(n(2))
                .unwrap(),
            n(expected)
        );
        assert_eq!(logs[1].visits[0].cargo, None);
        assert_eq!(logs[1].visits[1].cargo, Some(0));
        assert_eq!(
            logs[0].visits[0].cargo,
            if release == 10 { Some(0) } else { None }
        );
        for log in logs {
            assert_eq!(log.invoices, n(4));
            assert_eq!(log.visits.last().unwrap().closing, [n(0)]);
        }
    }
}

#[test]
fn closed_berths_and_delivery_windows_keep_the_same_action_vocabulary() {
    let campaign = refinery(&[10, 6], 1);
    let supply = Supply {
        slots: vec![slot(10), slot(20)],
        tanks: vec![tank(0, 0)],
        cargoes: vec![cargo(0, 4, &[0, 0])],
    };
    let open = supply.compile(&campaign).unwrap();
    for restriction in ["berth", "earliest", "latest"] {
        let mut changed = supply.clone();
        match restriction {
            "berth" => changed.slots[0].berth = false,
            "earliest" => changed.cargoes[0].earliest = SimTimeNs(20),
            "latest" => changed.cargoes[0].latest = SimTimeNs(5),
            _ => unreachable!(),
        }
        if restriction == "latest" {
            changed.cargoes[0].earliest = SimTimeNs(0);
        }
        let closed = changed.compile(&campaign).unwrap();
        assert_eq!(open.steps(), closed.steps());
        assert!(
            open.problem()
                .variables()
                .iter()
                .zip(closed.problem().variables())
                .all(|(a, b)| a.name == b.name)
        );
        let plan = project(
            closed.problem(),
            closed.steps(),
            64,
            &mut Budget::new(10_000),
        )
        .unwrap();
        let log = closed.replay(plan.executed().primal()).unwrap();
        assert_eq!(log.visits[0].cargo, None);
        assert_eq!(
            log.visits[1].cargo,
            if restriction == "latest" {
                None
            } else {
                Some(0)
            }
        );
    }
}

#[test]
fn booking_clocks_cannot_follow_a_possible_arrival_even_if_its_tide_is_closed() {
    let campaign = refinery(&[10, 6], 1);
    let supply = Supply {
        slots: vec![
            Slot {
                high_water: false,
                ..slot(10)
            },
            slot(20),
        ],
        tanks: vec![tank(0, 0)],
        cargoes: vec![Cargo {
            high_water: true,
            ..cargo(0, 4, &[0, 0])
        }],
    };
    let schedule = supply.compile(&campaign).unwrap();
    assert_eq!(schedule.decisions(&[]), Err(Error::InvalidPurchaseTimes));
    assert_eq!(
        schedule.decisions(&[SimTimeNs(20)]),
        Err(Error::PurchaseAfterArrival(0))
    );
    assert!(schedule.decisions(&[SimTimeNs(-10)]).is_ok());
    assert!(schedule.decisions(&[SimTimeNs(10)]).is_ok());
}

#[test]
fn retained_raw_crude_uses_the_horizon_clock_and_preserves_its_physical_value() {
    let campaign = refinery(&[0], 1);
    let supply = Supply {
        slots: vec![slot(10)],
        tanks: vec![tank(0, 1)],
        cargoes: vec![],
    };
    let schedule = supply
        .compile_with_terminal(
            &campaign,
            &[Continuation {
                edition: pin(90),
                outlets: vec![Outlet {
                    capacity: n(1),
                    netback: n(5),
                }],
            }],
        )
        .unwrap();
    let clocks = schedule.decisions(&[]).unwrap();
    assert_eq!(clocks.len(), schedule.problem().variables().len());
    assert!(clocks.iter().all(|clock| clock.time() == SimTimeNs(10)));
    let tree = Tree::new(
        vec![Scenario {
            id: pin(91),
            probability: n(1),
            history: History::default(),
            problem: schedule.problem().clone(),
        }],
        clocks,
    )
    .unwrap();
    let policy = Policy::solve(&tree, schedule.steps(), 32, &mut Budget::new(10_000)).unwrap();
    let ledger = schedule
        .replay(policy.projection().executed().primal())
        .unwrap();
    assert_eq!(ledger.visits[0].closing, [n(1)]);
    assert_eq!(ledger.raw_terminal_value, n(5));
    assert_eq!(ledger.contribution, policy.information().expected());
    assert_eq!(ledger.contribution, n(5));
}
