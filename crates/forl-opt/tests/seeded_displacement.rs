//! Reuse executable cargo counterfactuals under fresh, invoice-free bounds.

use forl_opt::Budget;
use forl_opt::check::CheckError;
use forl_opt::displacement::{
    Arm, BoundedValuation, Error, Freight, Offer, PurchaseVerdict, Valuation, evaluate,
    evaluate_bounded, evaluate_bounded_seeded,
};
use forl_opt::lattice::BatchOutcome;
use forl_opt::lattice::ProjectionError;
use forl_plan::blend::{Blend, Channel, Component, Outlet, Period};
use forl_plan::landing::{Cargo, Continuation, Schedule, Slot, Supply, Tank};
use forl_plan::production::{Campaign, Feed, Mode, Operation};
use forl_plan::scenario::SimTimeNs;
use forl_plan::{Digest32, Problem, Q, Row, Sense, Stop, Variable};
use forl_plan::{WorkMeter, WorkUnits};

fn n(v: i128) -> Q {
    Q::integer(v)
}
fn q(a: i128, b: i128) -> Q {
    Q::new(a, b).unwrap()
}
fn pin(tag: u8) -> Digest32 {
    Digest32::of("forl.test.seeded-displacement", &[tag])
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

fn seeds() -> [[Q; 3]; 2] {
    [[n(0), n(4), n(0)], [n(1), n(2), n(2)]]
}

fn seeded(problem: &Problem, cap: u64) -> BoundedValuation {
    let [base, with] = seeds();
    evaluate_bounded_seeded(
        problem,
        &steps(),
        terms(),
        [&base, &with],
        cap,
        &mut Budget::new(10_000),
    )
    .unwrap()
}

#[test]
fn both_root_bounds_survive_without_claiming_the_incumbents_are_optimal() {
    let p = plant(26);
    for cap in [0, 1] {
        let v = seeded(&p, cap);
        assert!(matches!(v.base(), BatchOutcome::Feasible(_)));
        assert!(matches!(v.with(), BatchOutcome::Feasible(_)));
        assert_eq!(v.base().nodes(), 1);
        assert_eq!(v.with().nodes(), 1);
        assert_eq!(v.base().executed().lower(), n(40));
        assert_eq!(v.base().upper(), n(50));
        assert_eq!(v.with().executed().lower(), n(70));
        assert_eq!(v.with().upper(), n(80));
        assert_eq!(v.incremental_bounds(), [n(20), n(40)]);
        assert_eq!(v.p_star_bounds(), [q(17, 2), q(37, 2)]);
        assert_eq!(v.exact_p_star(), None);
        assert_eq!(v.quote(), n(13));
        assert_eq!(v.headroom_bounds(), [q(-9, 2), q(11, 2)]);
        assert_eq!(v.net_gain_bounds(), [n(-9), n(11)]);
        assert_eq!(v.witness_gain(), n(1));
        assert_eq!(v.verdict(), PurchaseVerdict::Unresolved);
        v.verify(&p, &steps(), terms(), &mut Budget::new(1000))
            .unwrap();
        assert_eq!(
            evaluate_bounded(&p, &steps(), terms(), cap, &mut Budget::new(1000)),
            Err(Error::Projection(Arm::Base, ProjectionError::NodeLimit)),
        );
    }
    let exact = seeded(&p, 3);
    assert_eq!(exact.exact_p_star(), Some(q(27, 2)));
    assert_eq!(exact.net_gain_bounds(), [n(1); 2]);
    assert_eq!(exact.verdict(), PurchaseVerdict::Profitable);
    assert_eq!(exact.exact_p_star(), Some(value(&p, terms()).p_star()));
}

#[test]
fn a_good_incumbent_difference_is_not_a_bound_on_two_optima() {
    let p = plant(26);
    let weak_base = [n(0), n(0), n(0)];
    let weak_with = [n(1), n(0), n(2)];
    let v = evaluate_bounded_seeded(
        &p,
        &steps(),
        terms(),
        [&weak_base, &weak_with],
        0,
        &mut Budget::new(10_000),
    )
    .unwrap();
    assert_eq!(v.witness_gain(), n(21));
    assert_eq!(v.incremental_bounds(), [n(0), n(80)]);
    assert_eq!(v.net_gain_bounds(), [n(-29), n(51)]);
    assert_eq!(v.verdict(), PurchaseVerdict::Unresolved);
    // Improving both plans can shrink their difference. Only the crossed
    // optimum bounds support a purchase verdict.
    let improved = evaluate_bounded_seeded(
        &p,
        &steps(),
        terms(),
        [&weak_base, &weak_with],
        3,
        &mut Budget::new(10_000),
    )
    .unwrap();
    assert_eq!(improved.witness_gain(), n(1));
    assert_eq!(improved.net_gain_bounds(), [n(1); 2]);
}

#[test]
fn repricing_reuses_quantities_but_never_inherits_the_old_invoice_or_proof() {
    let first = seeded(&plant(26), 0);
    let current = plant(30);
    let v = evaluate_bounded_seeded(
        &current,
        &steps(),
        terms(),
        [
            first.base().executed().primal(),
            first.with().executed().primal(),
        ],
        0,
        &mut Budget::new(10_000),
    )
    .unwrap();
    assert_ne!(first.original(), v.original());
    assert_eq!(first.base(), v.base());
    assert_eq!(first.with(), v.with());
    assert_eq!(v.p_star_bounds(), [q(17, 2), q(37, 2)]);
    assert_eq!(v.quote(), n(15));
    assert_eq!(v.net_gain_bounds(), [n(-13), n(7)]);
    assert_eq!(v.witness_gain(), n(-3));
    v.verify(&current, &steps(), terms(), &mut Budget::new(1000))
        .unwrap();
    assert_eq!(
        first.verify(&current, &steps(), terms(), &mut Budget::new(1000)),
        Err(Error::Stale)
    );
}

#[test]
fn each_seed_must_fit_its_own_current_counterfactual() {
    let p = plant(26);
    let [base, with] = seeds();
    for (pair, arm) in [
        ([&with[..], &base[..]], Arm::Base),
        ([&base[..], &base[..]], Arm::With),
    ] {
        assert_eq!(
            evaluate_bounded_seeded(&p, &steps(), terms(), pair, 0, &mut Budget::new(10_000)),
            Err(Error::Projection(
                arm,
                ProjectionError::Check(CheckError::OutsideBox { column: 0 })
            )),
        );
    }
    assert_eq!(
        evaluate_bounded_seeded(
            &p,
            &steps(),
            terms(),
            [&base, &[]],
            0,
            &mut Budget::new(10_000)
        ),
        Err(Error::Projection(
            Arm::With,
            ProjectionError::Check(CheckError::WrongLength {
                vector: "primal",
                expected: 3,
                actual: 0,
            })
        )),
    );
    let mut rows = p.rows().to_vec();
    rows[1].rhs = n(3);
    let tighter = Problem::new(p.context(), p.variables().to_vec(), rows).unwrap();
    assert_eq!(
        evaluate_bounded_seeded(
            &tighter,
            &steps(),
            terms(),
            [&base, &with],
            0,
            &mut Budget::new(10_000),
        ),
        Err(Error::Projection(
            Arm::Base,
            ProjectionError::Check(CheckError::RowViolation {
                row: 1,
                slack: n(-1),
            })
        )),
    );
    assert_eq!(
        evaluate_bounded_seeded(
            &p,
            &[(0, n(1)), (1, n(3))],
            terms(),
            [&base, &with],
            0,
            &mut Budget::new(10_000),
        ),
        Err(Error::Projection(
            Arm::Base,
            ProjectionError::FractionalIncumbent(1)
        )),
    );
}

struct CancelAfter(u64);
impl WorkMeter for CancelAfter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Cancelled)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

#[test]
fn neither_arm_can_be_skipped_when_work_runs_out_or_is_cancelled() {
    let p = plant(26);
    let [base, with] = seeds();
    let mut full = Budget::new(10_000);
    let expected =
        evaluate_bounded_seeded(&p, &steps(), terms(), [&base, &with], 0, &mut full).unwrap();
    let mut stopped_in_with = false;
    for available in 0..full.used() {
        let arm = match evaluate_bounded_seeded(
            &p,
            &steps(),
            terms(),
            [&base, &with],
            0,
            &mut Budget::new(available),
        ) {
            Err(Error::Projection(arm, ProjectionError::Stopped(Stop::Budget))) => arm,
            other => panic!("work {available}: expected budget refusal, got {other:?}"),
        };
        stopped_in_with |= arm == Arm::With;
        assert_eq!(
            evaluate_bounded_seeded(
                &p,
                &steps(),
                terms(),
                [&base, &with],
                0,
                &mut CancelAfter(available),
            ),
            Err(Error::Projection(
                arm,
                ProjectionError::Stopped(Stop::Cancelled)
            )),
        );
    }
    assert!(stopped_in_with);
    assert_eq!(
        evaluate_bounded_seeded(
            &p,
            &steps(),
            terms(),
            [&base, &with],
            0,
            &mut Budget::new(full.used()),
        )
        .unwrap(),
        expected,
    );
}

fn t(value: i64) -> SimTimeNs {
    SimTimeNs(value)
}

fn operating_campaign(prices: &[i128]) -> Campaign {
    Campaign {
        paths: None,
        blend: Blend {
            context: pin(10),
            qualities: vec![],
            components: vec![Component {
                name: "oil".into(),
                quality: vec![],
                opening: n(0),
                capacity: n(1),
                terminal: vec![],
            }],
            periods: prices
                .iter()
                .map(|&price| Period {
                    edition: pin(11),
                    receipts: vec![n(0)],
                    holding_cost: vec![n(1)],
                    channels: vec![Channel {
                        name: "sale".into(),
                        minimum: n(0),
                        capacity: n(1),
                        netback: n(price),
                        specs: vec![],
                    }],
                })
                .collect(),
        },
        operations: prices
            .iter()
            .map(|_| Operation {
                limits: vec![("CDU".into(), n(1))],
                feeds: vec![Feed {
                    name: "crude".into(),
                    source: pin(12),
                    minimum: n(0),
                    maximum: n(1),
                    cost: n(0),
                    pools: vec![vec![Mode {
                        name: "distill".into(),
                        physical: pin(13),
                        net: n(0),
                        loads: vec![n(1)],
                        outputs: vec![n(1)],
                    }]],
                }],
            })
            .collect(),
    }
}

fn inbound_supply(high: bool, invoice: i128, periods: usize) -> Supply {
    Supply {
        slots: (0..periods)
            .map(|i| Slot {
                at: t((i as i64 + 1) * 10),
                berth: true,
                high_water: i > 0 || high,
            })
            .collect(),
        tanks: vec![Tank {
            source: pin(12),
            opening: n(0),
            capacity: n(1),
            step: n(1),
        }],
        cargoes: vec![Cargo {
            id: pin(14),
            tank: 0,
            quantity: n(1),
            invoice: n(invoice),
            required: false,
            earliest: t(10),
            latest: t(periods as i64 * 10),
            high_water: true,
            fees: vec![n(0); periods],
        }],
    }
}

fn operating_schedule(invoice: i128) -> Schedule {
    let mut refinery = operating_campaign(&[10]);
    let operation = &mut refinery.operations[0];
    operation.limits.push(("hydrogen".into(), n(1)));
    operation.feeds[0].pools[0] = vec![
        Mode {
            name: "deep".into(),
            physical: pin(30),
            net: n(0),
            loads: vec![n(1), n(2)],
            outputs: vec![n(1)],
        },
        Mode {
            name: "lean".into(),
            physical: pin(31),
            net: n(-6),
            loads: vec![n(1), n(0)],
            outputs: vec![n(1)],
        },
    ];
    let mut inbound = inbound_supply(true, invoice, 1);
    inbound.cargoes[0].fees[0] = n(1);
    inbound.compile(&refinery).unwrap()
}

#[test]
fn seeded_cargo_bounds_replay_invoices_slot_fees_and_whole_modes_once() {
    let schedule = operating_schedule(3);
    let offer = Offer {
        column: schedule.purchases()[0],
        quantity: n(1),
        freight: Freight::Fob(n(1)),
        risk: n(1),
    };
    let previous = evaluate(
        schedule.problem(),
        schedule.steps(),
        offer,
        64,
        &mut Budget::new(100_000),
    )
    .unwrap();
    let pair = [
        previous.base().executed().primal(),
        previous.with().executed().primal(),
    ];
    let v = evaluate_bounded_seeded(
        schedule.problem(),
        schedule.steps(),
        offer,
        pair,
        0,
        &mut Budget::new(100_000),
    )
    .unwrap();
    assert!(matches!(v.base(), BatchOutcome::Optimal(_)));
    assert!(matches!(v.with(), BatchOutcome::Feasible(_)));
    assert_eq!(v.incremental_bounds(), [n(3), n(6)]);
    assert_eq!(v.p_star_bounds(), [n(1), n(4)]);
    assert_eq!(v.quote(), n(3));
    assert_eq!(v.net_gain_bounds(), [n(-2), n(1)]);
    assert_eq!(v.witness_gain(), n(-2));
    let mut replay = Budget::new(100_000);
    let [base, with] = v.replay_landing(&schedule, &mut replay).unwrap();
    assert_eq!(base.contribution, n(0));
    assert_eq!(base.invoices, n(0));
    assert_eq!(base.fees, n(0));
    assert_eq!(with.invoices, n(3));
    assert_eq!(with.fees, n(1));
    assert_eq!(with.operating.mode_net, n(-6));
    assert_eq!(with.contribution, n(0));
    assert_eq!(with.visits[0].cargo, Some(0));
    assert_eq!(with.visits[0].peak, vec![n(1)]);
    assert_eq!(with.visits[0].withdrawn, vec![n(1)]);
    assert_eq!(with.visits[0].closing, vec![n(0)]);
    assert_eq!(
        v.replay_landing(&schedule, &mut Budget::new(replay.used() - 1)),
        Err(Error::Projection(
            Arm::With,
            ProjectionError::Stopped(Stop::Budget)
        )),
    );

    let revised = operating_schedule(8);
    let repriced = evaluate_bounded_seeded(
        revised.problem(),
        revised.steps(),
        offer,
        pair,
        1,
        &mut Budget::new(100_000),
    )
    .unwrap();
    assert_eq!(repriced.p_star_bounds(), v.p_star_bounds());
    assert_eq!(repriced.quote(), n(8));
    assert_eq!(repriced.net_gain_bounds(), [n(-7), n(-4)]);
    assert_eq!(repriced.witness_gain(), n(-7));
    assert_eq!(repriced.verdict(), PurchaseVerdict::NotProfitable);
    let ledgers = repriced
        .replay_landing(&revised, &mut Budget::new(100_000))
        .unwrap();
    assert_eq!(ledgers[1].invoices, n(8));
    assert_eq!(ledgers[1].fees, n(1));
    assert_eq!(ledgers[1].contribution, n(-5));
    assert_eq!(
        v.replay_landing(&revised, &mut Budget::new(0)),
        Err(Error::Stale)
    );
}

fn retained_cargo(invoice: i128) -> Schedule {
    let mut refinery = operating_campaign(&[10]);
    refinery.blend.components[0].name = "product".into();
    refinery.blend.components[0].capacity = n(200);
    refinery.blend.periods[0].channels.clear();
    refinery.blend.periods[0].holding_cost[0] = n(0);
    refinery.operations[0].limits.clear();
    refinery.operations[0].feeds.clear();
    let inbound = Supply {
        slots: vec![Slot {
            at: t(10),
            berth: true,
            high_water: true,
        }],
        tanks: vec![Tank {
            source: pin(12),
            opening: n(0),
            capacity: n(200),
            step: n(50),
        }],
        cargoes: vec![Cargo {
            id: pin(14),
            tank: 0,
            quantity: n(150),
            invoice: n(invoice),
            required: false,
            earliest: t(10),
            latest: t(10),
            high_water: false,
            fees: vec![n(10)],
        }],
    };
    inbound
        .compile_with_terminal(
            &refinery,
            &[Continuation {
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
            }],
        )
        .unwrap()
}

#[test]
fn retained_cargo_seeds_keep_continuation_value_separate_from_the_updated_invoice() {
    let old = retained_cargo(350);
    let offer = Offer {
        column: old.purchases()[0],
        quantity: n(150),
        freight: Freight::Delivered,
        risk: n(0),
    };
    let previous = evaluate_bounded(
        old.problem(),
        old.steps(),
        offer,
        128,
        &mut Budget::new(100_000),
    )
    .unwrap();
    let current = retained_cargo(360);
    let pair = [
        previous.base().executed().primal(),
        previous.with().executed().primal(),
    ];
    for cap in [0, 1] {
        let v = evaluate_bounded_seeded(
            current.problem(),
            current.steps(),
            offer,
            pair,
            cap,
            &mut Budget::new(100_000),
        )
        .unwrap();
        assert_eq!(v.base().nodes(), 1);
        assert_eq!(v.with().nodes(), 1);
        assert_eq!(v.base().executed().lower(), n(0));
        assert_eq!(v.with().executed().lower(), n(390));
        assert_eq!(v.incremental_bounds(), [n(390); 2]);
        assert_eq!(v.exact_p_star(), Some(q(13, 5)));
        assert_eq!(v.quote(), q(12, 5));
        assert_eq!(v.net_gain_bounds(), [n(30); 2]);
        assert_eq!(v.verdict(), PurchaseVerdict::Profitable);
        let [base, with] = v
            .replay_landing(&current, &mut Budget::new(100_000))
            .unwrap();
        assert_eq!(base.contribution, n(0));
        assert_eq!(base.raw_terminal_value, n(0));
        assert_eq!(with.invoices, n(360));
        assert_eq!(with.fees, n(10));
        assert_eq!(with.operating.contribution, n(0));
        assert_eq!(with.raw_terminal_value, n(400));
        assert_eq!(with.contribution, n(30));
        assert_eq!(with.visits[0].peak, vec![n(150)]);
        assert_eq!(with.visits[0].withdrawn, vec![n(0)]);
        assert_eq!(with.visits[0].closing, vec![n(150)]);
        assert_eq!(with.raw_terminal[0].quantity, n(150));
        assert_eq!(with.raw_terminal[0].planning, n(400));
    }
}
