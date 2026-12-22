//! Contract between the planning close and an independent evaluator.
use forl_opt::{Budget, Outcome, Reference, check::Certificate};
use forl_plan::blend::{Blend, Channel, Component, Outlet, Period};
use forl_plan::production::{Campaign, Feed, Mode, Operation};
use forl_plan::terminal::{BridgeError, CloseMarkRef, MarkLine, Policy};
use forl_plan::{Digest32, Problem, Q, Solve};

fn n(x: i128) -> Q {
    Q::integer(x)
}
fn pin(x: u8) -> Digest32 {
    Digest32::of("forl.test.terminal", &[x])
}
fn exact() -> Policy {
    Policy::declare(Some(Q::ZERO), Some(Q::ZERO)).unwrap()
}

fn solve(p: &Problem) -> Certificate {
    let Outcome::Optimal(c) = Reference.solve(p, &mut Budget::new(1000)).unwrap() else {
        panic!("expected finite continuation")
    };
    assert!(c.optimal());
    c
}

fn stock() -> Blend {
    Blend {
        context: pin(1),
        qualities: vec![],
        components: vec![Component {
            name: "rundown".into(),
            quality: vec![],
            capacity: n(200),
            opening: n(150),
            terminal: vec![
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
        periods: vec![Period {
            edition: pin(2),
            receipts: vec![Q::ZERO],
            holding_cost: vec![Q::ZERO],
            channels: vec![],
        }],
    }
}

fn mark(problem: Digest32, value: i128) -> CloseMarkRef {
    CloseMarkRef {
        receipt: pin(3),
        problem,
        stocks: [(
            "rundown".into(),
            MarkLine {
                quantity: n(150),
                value: n(value),
            },
        )]
        .into(),
    }
}

#[test]
fn dual_extrapolation_overstates_the_stock_by_350_and_missing_evidence_is_distinct() {
    let b = stock();
    let c = solve(&b.compile().unwrap().problem);
    let policy = exact();
    let reconcile = |close| policy.blend(&b, c.problem(), c.primal(), close).unwrap();
    let right = mark(c.problem(), 400);
    let wrong = mark(c.problem(), 750);
    let good = reconcile(Some(&right));
    assert_eq!((good.planning(), c.lower()), (n(400), n(400)));
    assert_eq!(good.evaluator(), Some(right.receipt));
    assert_eq!(good.mismatch(), Some(Q::ZERO));
    assert_eq!(good.refusal_code(), None);
    let inflated = reconcile(Some(&wrong));
    assert_eq!(inflated.mismatch(), Some(n(-350)));
    assert_eq!(inflated.refusal_code(), Some(716));
    let missing = reconcile(None);
    assert_eq!(missing.mismatch(), None);
    assert_eq!(missing.refusal_code(), Some(716));

    // The optimization proof remains valid when a wrong evaluator mark
    // disqualifies the terminal value. Both facts must survive reporting.
    let basis = forl_opt::report::Basis::new(
        pin(10),
        forl_plan::scenario::SimTimeNs(0),
        pin(11),
        pin(12),
        Q::ONE,
    );
    let plan = forl_opt::report::lp(&b.compile().unwrap().problem, &c, basis).unwrap();
    let bad = plan.clone().close_blend(&b, policy, Some(&wrong)).unwrap();
    bad.require_optimal().unwrap();
    assert_eq!(bad.terminal().unwrap().mismatch, Some(n(-350)));
    assert_eq!(bad.require_close().unwrap_err().refusal_code(), Some(716));
    let clean = plan.close_blend(&b, policy, Some(&right)).unwrap();
    assert_eq!(
        clean.require_close().unwrap().evaluator,
        Some(right.receipt)
    );
}

#[test]
fn offspec_reblend_cost_is_real_and_offsetting_errors_cannot_hide_one_another() {
    let mut b = stock();
    b.components.push(Component {
        name: "offspec".into(),
        quality: vec![],
        capacity: n(20),
        opening: n(12),
        terminal: vec![Outlet {
            capacity: n(12),
            netback: n(-3),
        }],
    });
    b.periods[0].receipts.push(Q::ZERO);
    b.periods[0].holding_cost.push(Q::ZERO);
    let c = solve(&b.compile().unwrap().problem);
    let policy = Policy::declare(Some(Q::ONE), Some(Q::ZERO)).unwrap();
    let compare = |first, second| {
        let mut close = mark(c.problem(), first);
        close.stocks.insert(
            "offspec".into(),
            MarkLine {
                quantity: n(12),
                value: n(second),
            },
        );
        policy
            .blend(&b, c.problem(), c.primal(), Some(&close))
            .unwrap()
    };
    let good = compare(399, -35);
    assert_eq!(good.lines()[1].planning, n(-36));
    assert_eq!(good.planning(), n(364));
    assert_eq!(good.refusal_code(), None);
    let cancel = compare(398, -34);
    assert_eq!(cancel.mismatch(), Some(Q::ZERO));
    assert_eq!(cancel.refusal_code(), Some(716));
    let combined = compare(399, -37);
    assert_eq!(combined.mismatch(), Some(n(2)));
    assert_eq!(combined.refusal_code(), Some(716));
}

fn sale(name: &str, capacity: i128, netback: i128) -> Channel {
    Channel {
        name: name.into(),
        minimum: Q::ZERO,
        capacity: n(capacity),
        netback: n(netback),
        specs: vec![],
    }
}

#[test]
fn extension_liquidates_exactly_the_same_stock_and_enforces_its_own_tolerance() {
    let b = stock();
    let policy = Policy::declare(Some(Q::ZERO), Some(Q::ONE)).unwrap();
    let c = solve(&b.compile().unwrap().problem);
    let bridge = policy
        .blend(&b, c.problem(), c.primal(), Some(&mark(c.problem(), 400)))
        .unwrap();
    let mut next = Period {
        edition: pin(4),
        receipts: vec![Q::ZERO],
        holding_cost: vec![Q::ZERO],
        channels: vec![sale("lift", 100, 5), sale("disposal", 100, -2)],
    };
    for cents in [0, 1, 2] {
        next.channels[0].netback = Q::new(500 - cents, 100).unwrap();
        let run = solve(&bridge.extension(&next).unwrap());
        let result = bridge.check_extension(&next, run.problem(), run.primal());
        assert_eq!(
            result,
            if cents <= 1 {
                Ok(n(-cents))
            } else {
                Err(BridgeError::HorizonDrift(n(-2)))
            }
        );
    }
    next.receipts[0] = Q::ONE;
    assert_eq!(bridge.extension(&next), Err(BridgeError::ExtraReceipts));
}

#[test]
fn malformed_marks_or_modified_witnesses_cannot_qualify() {
    assert!(matches!(
        Policy::declare(None, Some(Q::ZERO)),
        Err(BridgeError::UndeclaredTolerance)
    ));
    assert!(matches!(
        Policy::declare(Some(Q::ONE), None),
        Err(BridgeError::UndeclaredTolerance)
    ));
    assert!(matches!(
        Policy::declare(Some(n(-1)), Some(Q::ONE)),
        Err(BridgeError::NegativeTolerance)
    ));
    let b = stock();
    let p = b.compile().unwrap();
    let c = solve(&p.problem);
    let check = |x: &[Q], m: &CloseMarkRef| exact().blend(&b, c.problem(), x, Some(m)).unwrap_err();
    let mut m = mark(c.problem(), 400);
    let mut x = c.primal().to_vec();
    x[p.periods[0].stock[0]] = n(149);
    assert_eq!(check(&x, &m), BridgeError::InvalidPrimal);
    x[p.periods[0].stock[0]] = n(150);
    x.swap(p.terminal[0][0], p.terminal[0][1]);
    assert_eq!(check(&x, &m), BridgeError::IncorrectContinuation(0));
    m.stocks.get_mut("rundown").unwrap().quantity = n(149);
    assert_eq!(check(c.primal(), &m), BridgeError::WrongQuantity(0));
    m.stocks.clear();
    assert_eq!(check(c.primal(), &m), BridgeError::WrongStocks);
    m.stocks.insert(
        "other".into(),
        MarkLine {
            quantity: n(150),
            value: n(400),
        },
    );
    assert_eq!(check(c.primal(), &m), BridgeError::WrongStocks);
    assert_eq!(
        check(c.primal(), &mark(pin(5), 400)),
        BridgeError::WrongProblem
    );
}

#[test]
fn campaign_reconciles_only_unsold_output_and_checks_the_feed_witness() {
    let mut b = stock();
    b.components[0].opening = Q::ZERO;
    b.periods[0].channels.push(sale("sold", 10, 9));
    let campaign = Campaign {
        blend: b,
        paths: None,
        operations: vec![Operation {
            limits: vec![],
            feeds: vec![Feed {
                name: "crude".into(),
                source: pin(6),
                minimum: Q::ZERO,
                maximum: Q::ONE,
                cost: n(10),
                pools: vec![vec![Mode {
                    name: "distill".into(),
                    physical: pin(7),
                    loads: vec![],
                    outputs: vec![n(160)],
                    net: Q::ZERO,
                }]],
            }],
        }],
    };
    let p = campaign.compile().unwrap();
    let mut feed = campaign.clone();
    feed.operations[0].feeds[0].minimum = Q::ONE;
    let fixed = feed.compile().unwrap();
    let c = solve(fixed.problem());
    let m = mark(c.problem(), 400);
    let bridge = exact()
        .campaign(&feed, c.problem(), c.primal(), Some(&m))
        .unwrap();
    assert_eq!(bridge.planning(), n(400));
    assert_eq!(c.lower(), n(480));
    assert_eq!(bridge.refusal_code(), None);
    let mut x = c.primal().to_vec();
    x[p.feeds()[0][0].rate] = Q::ZERO;
    assert_eq!(
        exact()
            .campaign(&campaign, p.problem().digest(), &x, None)
            .unwrap_err(),
        BridgeError::InvalidPrimal
    );
}
