//! Raw inventory must have a finite realizable continuation at horizon end.

use forl_opt::Budget;
use forl_opt::displacement::{Freight, Offer, PurchaseVerdict, evaluate_bounded};
use forl_opt::lattice::{Projection, ProjectionError, project};
use forl_plan::blend::{Blend, Channel, Component, Outlet, Period};
use forl_plan::landing::{Cargo, Continuation, Error, Schedule, SimTimeNs, Slot, Supply, Tank};
use forl_plan::production::{Campaign, Feed, Mode, Operation};
use forl_plan::terminal::{BridgeError, CloseMarkRef, MarkLine, Policy};
use forl_plan::{Digest32, Q};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn pin(value: u8) -> Digest32 {
    Digest32::of("forl.test.raw-terminal", &[value])
}

fn campaign(process: bool) -> Campaign {
    Campaign {
        paths: None,
        blend: Blend {
            context: pin(1),
            qualities: vec![],
            components: vec![Component {
                name: "product".into(),
                quality: vec![],
                opening: n(0),
                capacity: n(200),
                terminal: vec![],
            }],
            periods: vec![Period {
                edition: pin(2),
                receipts: vec![n(0)],
                holding_cost: vec![n(0)],
                channels: if process {
                    vec![
                        Channel {
                            name: "outlet".into(),
                            minimum: n(0),
                            capacity: n(100),
                            netback: n(5),
                            specs: vec![],
                        },
                        Channel {
                            name: "disposal".into(),
                            minimum: n(0),
                            capacity: n(100),
                            netback: n(-2),
                            specs: vec![],
                        },
                    ]
                } else {
                    vec![]
                },
            }],
        },
        operations: vec![Operation {
            limits: vec![],
            feeds: if process {
                vec![Feed {
                    name: "stored-crude".into(),
                    source: pin(3),
                    minimum: n(0),
                    maximum: n(200),
                    cost: n(0),
                    pools: vec![vec![Mode {
                        name: "convert".into(),
                        physical: pin(4),
                        net: n(0),
                        loads: vec![],
                        outputs: vec![n(1)],
                    }]],
                }]
            } else {
                vec![]
            },
        }],
    }
}

fn supply(opening: i128, at: i64) -> Supply {
    Supply {
        slots: vec![Slot {
            at: SimTimeNs(at),
            berth: true,
            high_water: true,
        }],
        tanks: vec![Tank {
            source: pin(3),
            opening: n(opening),
            capacity: n(200),
            step: n(1),
        }],
        cargoes: vec![],
    }
}

fn continuation() -> Vec<Continuation> {
    vec![Continuation {
        edition: pin(5),
        outlets: vec![
            Outlet {
                capacity: n(100),
                netback: n(5),
            },
            Outlet {
                capacity: n(100),
                netback: n(-2),
            },
        ],
    }]
}

fn solve(schedule: &Schedule) -> Projection {
    let mut meter = Budget::new(100_000);
    let plan = project(schedule.problem(), schedule.steps(), 128, &mut meter).unwrap();
    plan.verify(schedule.problem(), schedule.steps(), &mut meter)
        .unwrap();
    plan
}

fn mark(problem: Digest32, quantity: i128, value: i128) -> CloseMarkRef {
    CloseMarkRef {
        receipt: pin(6),
        problem,
        stocks: [(
            "raw.0".into(),
            MarkLine {
                quantity: n(quantity),
                value: n(value),
            },
        )]
        .into(),
    }
}

#[test]
fn retained_crude_values_400_and_preserves_the_original_empty_close_contract() {
    let input = supply(150, 10);
    let idle = campaign(false);
    let legacy = input.compile(&idle).unwrap();
    assert_eq!(
        project(
            legacy.problem(),
            legacy.steps(),
            128,
            &mut Budget::new(100_000)
        ),
        Err(ProjectionError::Infeasible)
    );

    let schedule = input.compile_with_terminal(&idle, &continuation()).unwrap();
    let plan = solve(&schedule);
    let ledger = schedule.replay(plan.executed().primal()).unwrap();
    assert_eq!(plan.executed().lower(), n(400));
    assert_eq!(ledger.raw_terminal_value, n(400));
    assert_eq!(ledger.operating.contribution, n(0));
    assert_eq!(ledger.contribution, n(400));
    assert_eq!(ledger.visits[0].opening, [n(150)]);
    assert_eq!(ledger.visits[0].withdrawn, [n(0)]);
    assert_eq!(ledger.visits[0].closing, [n(150)]);
    assert_eq!(ledger.raw_terminal[0].stock, "raw.0");
    assert_eq!(ledger.raw_terminal[0].quantity, n(150));
    assert_eq!(ledger.raw_terminal[0].planning, n(400));
    assert_eq!(ledger.raw_terminal[0].close, None);
}

#[test]
fn finite_dispositions_cannot_erase_stock_or_relax_the_actual_tank_peak() {
    let mut input = supply(150, 10);
    let idle = campaign(false);
    let mut curves = continuation();
    curves[0].outlets[1].capacity = n(49);
    for cap in [49, 0] {
        curves[0].outlets[1].capacity = n(cap);
        let schedule = input.compile_with_terminal(&idle, &curves).unwrap();
        assert_eq!(
            project(
                schedule.problem(),
                schedule.steps(),
                128,
                &mut Budget::new(100_000)
            ),
            Err(ProjectionError::Infeasible)
        );
    }
    // End-of-horizon dispositions are valuation, not an unloading service
    // that can drain the tank before a real arrival.
    input.tanks[0].capacity = n(150);
    input.cargoes.push(Cargo {
        id: pin(7),
        tank: 0,
        quantity: n(50),
        invoice: n(0),
        required: true,
        earliest: SimTimeNs(10),
        latest: SimTimeNs(10),
        high_water: false,
        fees: vec![n(0)],
    });
    let schedule = input.compile_with_terminal(&idle, &continuation()).unwrap();
    assert_eq!(
        project(
            schedule.problem(),
            schedule.steps(),
            128,
            &mut Budget::new(100_000)
        ),
        Err(ProjectionError::Infeasible)
    );
}

#[test]
fn late_cargo_value_replays_both_purchase_arms_without_counting_an_invoice_twice() {
    let mut input = supply(0, 10);
    input.tanks[0].step = n(50);
    input.cargoes.push(Cargo {
        id: pin(7),
        tank: 0,
        quantity: n(150),
        invoice: n(350),
        required: false,
        earliest: SimTimeNs(10),
        latest: SimTimeNs(10),
        high_water: false,
        fees: vec![n(10)],
    });
    let schedule = input
        .compile_with_terminal(&campaign(false), &continuation())
        .unwrap();
    let offer = Offer {
        column: schedule.purchases()[0],
        quantity: n(150),
        freight: Freight::Delivered,
        risk: n(0),
    };
    let mut meter = Budget::new(100_000);
    let value =
        evaluate_bounded(schedule.problem(), schedule.steps(), offer, 128, &mut meter).unwrap();
    assert_eq!(value.verdict(), PurchaseVerdict::Profitable);
    assert_eq!(value.exact_p_star(), Some(Q::new(13, 5).unwrap()));
    assert_eq!(value.net_gain_bounds(), [n(40); 2]);
    let [without, with] = value.replay_landing(&schedule, &mut meter).unwrap();
    assert_eq!(without.raw_terminal_value, n(0));
    assert_eq!(with.operating.contribution, n(0));
    assert_eq!(
        (with.invoices, with.fees, with.raw_terminal_value),
        (n(350), n(10), n(400))
    );
    assert_eq!(with.visits[0].closing, [n(150)]);
    assert_eq!(with.contribution.sub(without.contribution).unwrap(), n(40));

    let mut revised = continuation();
    revised[0].edition = pin(8);
    let changed = input
        .compile_with_terminal(&campaign(false), &revised)
        .unwrap();
    assert_ne!(changed.problem().digest(), schedule.problem().digest());
    assert!(matches!(
        value.replay_landing(&changed, &mut meter),
        Err(forl_opt::displacement::Error::Stale)
    ));
}

#[test]
fn raw_close_needs_matching_quantities_and_independent_marks() {
    let schedule = supply(150, 10)
        .compile_with_terminal(&campaign(false), &continuation())
        .unwrap();
    let plan = solve(&schedule);
    let policy = Policy::declare(Some(n(0)), Some(n(0))).unwrap();
    let digest = schedule.problem().digest();
    let close = |m: Option<&CloseMarkRef>| {
        policy
            .landing_raw(&schedule, digest, plan.executed().primal(), m)
            .unwrap()
    };
    let honest = mark(digest, 150, 400);
    let good = close(Some(&honest));
    assert_eq!(good.planning(), n(400));
    assert_eq!(good.mismatch(), Some(n(0)));
    assert_eq!(good.evaluator(), Some(honest.receipt));
    assert_eq!(good.refusal_code(), None);
    let inflated = close(Some(&mark(digest, 150, 750)));
    assert_eq!(inflated.mismatch(), Some(n(-350)));
    assert_eq!(inflated.refusal_code(), Some(716));
    assert_eq!(close(None).refusal_code(), Some(716));
    assert_eq!(close(None).mismatch(), None);
    assert!(matches!(
        policy.landing_raw(
            &schedule,
            digest,
            plan.executed().primal(),
            Some(&mark(digest, 149, 400))
        ),
        Err(BridgeError::WrongQuantity(0))
    ));
    assert!(matches!(
        policy.landing_raw(
            &schedule,
            digest,
            plan.executed().primal(),
            Some(&mark(pin(9), 150, 400))
        ),
        Err(BridgeError::WrongProblem)
    ));
    let mut extra = honest;
    extra.stocks.insert(
        "raw.1".into(),
        MarkLine {
            quantity: n(0),
            value: n(0),
        },
    );
    assert!(matches!(
        policy.landing_raw(&schedule, digest, plan.executed().primal(), Some(&extra)),
        Err(BridgeError::WrongStocks)
    ));
}

#[test]
fn a_real_follow_on_campaign_reproduces_the_continuation_and_checks_drift() {
    let schedule = supply(150, 10)
        .compile_with_terminal(&campaign(false), &continuation())
        .unwrap();
    let plan = solve(&schedule);
    let policy = Policy::declare(Some(n(0)), Some(n(1))).unwrap();
    let bridge = policy
        .landing_raw(
            &schedule,
            schedule.problem().digest(),
            plan.executed().primal(),
            None,
        )
        .unwrap();
    let next = supply(150, 20);
    let mut plant = campaign(true);
    for cents in [0, 1, 2] {
        plant.blend.periods[0].channels[0].netback = Q::new(500 - cents, 100).unwrap();
        let extended = bridge.extension(&next, &plant).unwrap();
        let run = solve(&extended);
        let ledger = extended.replay(run.executed().primal()).unwrap();
        assert_eq!(ledger.visits[0].withdrawn, [n(150)]);
        assert_eq!(ledger.visits[0].closing, [n(0)]);
        assert_eq!(ledger.raw_terminal_value, n(0));
        let actual = bridge.check_extension(
            &next,
            &plant,
            extended.problem().digest(),
            run.executed().primal(),
        );
        assert_eq!(
            actual,
            if cents <= 1 {
                Ok(n(-cents))
            } else {
                Err(BridgeError::HorizonDrift(n(-2)))
            }
        );
    }
    let stale = supply(150, 10);
    assert!(matches!(
        bridge.extension(&stale, &plant),
        Err(BridgeError::InvalidHorizon)
    ));
    let mut changed = next.clone();
    changed.tanks[0].opening = n(149);
    assert!(matches!(
        bridge.extension(&changed, &plant),
        Err(BridgeError::WrongQuantity(0))
    ));
    changed = next.clone();
    changed.tanks[0].source = pin(8);
    assert!(matches!(
        bridge.extension(&changed, &plant),
        Err(BridgeError::WrongStocks)
    ));
    plant.blend.components[0].opening = n(1);
    assert!(matches!(
        bridge.extension(&next, &plant),
        Err(BridgeError::ExtraReceipts)
    ));
    plant.blend.components[0].opening = n(0);
    plant.blend.periods[0].receipts[0] = n(1);
    assert!(matches!(
        bridge.extension(&next, &plant),
        Err(BridgeError::ExtraReceipts)
    ));
    plant.blend.periods[0].receipts[0] = n(0);
    plant.blend.components[0].terminal.push(Outlet {
        capacity: n(1),
        netback: n(5),
    });
    assert!(matches!(
        bridge.extension(&next, &plant),
        Err(BridgeError::ExtraReceipts)
    ));
}

#[test]
fn invalid_curves_and_forged_marginal_allocations_do_not_replay() {
    let input = supply(150, 10);
    let idle = campaign(false);
    assert!(matches!(
        input.compile_with_terminal(&idle, &[]),
        Err(Error::ContinuationLength {
            expected: 1,
            actual: 0
        })
    ));
    let mut curves = continuation();
    curves[0].outlets.reverse();
    assert!(matches!(
        input.compile_with_terminal(&idle, &curves),
        Err(Error::InvalidContinuation(0))
    ));
    curves = continuation();
    curves[0].outlets[0].capacity = n(-1);
    assert!(matches!(
        input.compile_with_terminal(&idle, &curves),
        Err(Error::InvalidContinuation(0))
    ));

    let schedule = input.compile_with_terminal(&idle, &continuation()).unwrap();
    let plan = solve(&schedule);
    let mut x = plan.executed().primal().to_vec();
    for (j, variable) in schedule.problem().variables().iter().enumerate() {
        match variable.name.as_str() {
            "raw_outlet.0.0" => x[j] = n(50),
            "raw_outlet.0.1" => x[j] = n(100),
            _ => {}
        }
    }
    // This allocation satisfies the linear inventory equations, but it
    // does not implement the declared decreasing marginal value function.
    forl_opt::check::inspect(
        schedule.problem(),
        &x,
        &vec![n(0); schedule.problem().rows().len()],
    )
    .unwrap();
    assert_eq!(schedule.replay(&x), Err(Error::IncorrectContinuation(0)));
}

#[test]
fn continuation_capacities_and_allocations_respect_the_raw_transfer_quantum() {
    let mut input = supply(150, 10);
    input.tanks[0].step = n(50);
    let idle = campaign(false);
    let mut curves = continuation();
    curves[0].outlets[0].capacity = n(75);
    assert!(matches!(
        input.compile_with_terminal(&idle, &curves),
        Err(Error::InvalidContinuation(0))
    ));

    // Equal-price tiers still cannot split one 50-unit batch into two
    // 25-unit pieces. A matching LP value does not prove executability.
    curves = continuation();
    curves[0].outlets[1].netback = n(5);
    let schedule = input.compile_with_terminal(&idle, &curves).unwrap();
    let plan = solve(&schedule);
    assert_eq!(
        schedule
            .replay(plan.executed().primal())
            .unwrap()
            .raw_terminal_value,
        n(750)
    );
    let mut x = plan.executed().primal().to_vec();
    for (j, variable) in schedule.problem().variables().iter().enumerate() {
        if variable.name.starts_with("raw_outlet.") {
            assert!(schedule.steps().contains(&(j, n(50))));
            x[j] = n(75);
        }
    }
    forl_opt::check::inspect(
        schedule.problem(),
        &x,
        &vec![n(0); schedule.problem().rows().len()],
    )
    .unwrap();
    assert_eq!(schedule.replay(&x), Err(Error::InvalidWitness));
}

#[test]
fn opposing_raw_mark_errors_do_not_cancel_qualification() {
    let mut input = supply(150, 10);
    input.tanks.push(Tank {
        source: pin(8),
        opening: n(150),
        capacity: n(200),
        step: n(1),
    });
    let mut curves = continuation();
    curves.push(curves[0].clone());
    let schedule = input
        .compile_with_terminal(&campaign(false), &curves)
        .unwrap();
    let plan = solve(&schedule);
    let mut close = mark(schedule.problem().digest(), 150, 398);
    close.stocks.insert(
        "raw.1".into(),
        MarkLine {
            quantity: n(150),
            value: n(402),
        },
    );
    let bridge = Policy::declare(Some(n(1)), Some(n(0)))
        .unwrap()
        .landing_raw(
            &schedule,
            schedule.problem().digest(),
            plan.executed().primal(),
            Some(&close),
        )
        .unwrap();
    assert_eq!(bridge.planning(), n(800));
    assert_eq!(bridge.mismatch(), Some(n(0)));
    assert_eq!(bridge.refusal_code(), Some(716));
}
