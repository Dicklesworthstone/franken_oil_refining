//! Landing closes must qualify every raw and product stock on the exact
//! executable witness, independently of the numerical optimization claim.

use forl_opt::lattice::{BatchOutcome, Projection, project, project_bounded};
use forl_opt::{Budget, Outcome, Reference, report};
use forl_plan::blend::{Blend, Channel, Component, Outlet, Period};
use forl_plan::certificate::CertificateError;
use forl_plan::landing::{
    Cargo, Continuation, Error as LandingError, Schedule, SimTimeNs, Slot, Supply, Tank,
};
use forl_plan::production::{Campaign, Feed, Mode, Operation};
use forl_plan::terminal::{BridgeError, CloseMarkRef, MarkLine, Policy};
use forl_plan::{Digest32, Q, Solve};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn pin(value: u8) -> Digest32 {
    Digest32::of("forl.test.landing-close", &[value])
}
fn exact() -> Policy {
    Policy::declare(Some(Q::ZERO), Some(Q::ZERO)).unwrap()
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

fn refinery() -> (Campaign, Supply) {
    let campaign = Campaign {
        paths: None,
        blend: Blend {
            context: pin(1),
            qualities: vec![],
            components: vec![Component {
                name: "rundown".into(),
                quality: vec![],
                opening: Q::ZERO,
                capacity: n(200),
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
                channels: vec![sale("current-sale", 10, 9)],
            }],
        },
        operations: vec![Operation {
            limits: vec![],
            feeds: vec![Feed {
                name: "crude".into(),
                source: pin(3),
                minimum: Q::ZERO,
                maximum: Q::ONE,
                cost: Q::ZERO,
                pools: vec![vec![Mode {
                    name: "distill".into(),
                    physical: pin(4),
                    net: Q::ZERO,
                    loads: vec![],
                    outputs: vec![n(160)],
                }]],
            }],
        }],
    };
    let supply = Supply {
        slots: vec![Slot {
            at: SimTimeNs(10),
            berth: true,
            high_water: true,
        }],
        tanks: vec![Tank {
            source: pin(3),
            opening: Q::ZERO,
            capacity: Q::ONE,
            step: Q::ONE,
        }],
        cargoes: vec![Cargo {
            id: pin(5),
            tank: 0,
            quantity: Q::ONE,
            invoice: n(10),
            required: true,
            earliest: SimTimeNs(10),
            latest: SimTimeNs(10),
            high_water: true,
            fees: vec![n(2)],
        }],
    };
    (campaign, supply)
}

fn batch(schedule: &Schedule) -> Projection {
    project(
        schedule.problem(),
        schedule.steps(),
        256,
        &mut Budget::new(100_000),
    )
    .unwrap()
}

fn basis() -> report::Basis {
    report::Basis::new(pin(10), SimTimeNs(0), pin(11), pin(12), Q::ONE)
}

fn certificate(schedule: &Schedule, projection: &Projection) -> report::PlanCertificate {
    report::batch(
        schedule.problem(),
        projection,
        schedule.steps(),
        basis(),
        &mut Budget::new(100_000),
    )
    .unwrap()
}

fn stock_mark(problem: Digest32, stock: &str, quantity: i128, value: i128) -> CloseMarkRef {
    CloseMarkRef {
        receipt: pin(7),
        problem,
        stocks: [(
            stock.into(),
            MarkLine {
                quantity: n(quantity),
                value: n(value),
            },
        )]
        .into(),
    }
}

fn product_mark(problem: Digest32, quantity: i128, value: i128) -> CloseMarkRef {
    stock_mark(problem, "rundown", quantity, value)
}

fn raw_mark(problem: Digest32, quantity: i128, value: i128) -> CloseMarkRef {
    let mut mark = stock_mark(problem, "raw.0", quantity, value);
    mark.receipt = pin(8);
    mark
}

#[test]
fn cargo_close_values_unsold_output_without_repeating_invoices_fees_or_sales() {
    let (campaign, input) = refinery();
    let schedule = input.compile(&campaign).unwrap();
    let plan = batch(&schedule);
    let ledger = schedule.replay(plan.executed().primal()).unwrap();
    assert_eq!(
        (ledger.invoices, ledger.fees, ledger.contribution),
        (n(10), n(2), n(478))
    );
    assert_eq!(ledger.visits.last().unwrap().closing, [Q::ZERO]);
    assert_eq!(ledger.operating.products.terminal_value, n(400));
    let digest = schedule.problem().digest();
    let products = product_mark(digest, 150, 400);
    let raw = raw_mark(digest, 0, 0);
    let bridge = exact()
        .landing(
            &schedule,
            digest,
            plan.executed().primal(),
            Some(&products),
            Some(&raw),
        )
        .unwrap();
    assert_eq!(bridge.problem(), digest);
    assert_eq!(
        (bridge.planning(), bridge.mismatch()),
        (n(400), Some(Q::ZERO))
    );
    assert_eq!(bridge.products().lines()[0].quantity, n(150));
    assert_eq!(bridge.raw().lines()[0].quantity, Q::ZERO);
    assert_eq!(bridge.refusal_code(), None);

    let closed = certificate(&schedule, &plan)
        .close_landing(&schedule, exact(), Some(&products), Some(&raw))
        .unwrap();
    assert_eq!(closed.value(), n(478));
    assert_eq!(
        closed.require_close().unwrap().evaluator,
        Some(products.receipt)
    );
    let terminal = closed.require_landing_close().unwrap();
    assert_eq!(terminal.raw.evaluator, Some(raw.receipt));
    assert_eq!(
        (terminal.planning, terminal.mismatch),
        (n(400), Some(Q::ZERO))
    );
    closed.require_projection().unwrap();
    closed.require_optimal().unwrap();
    // The batch certificate identity includes the execution grid; evaluator
    // marks bind the complete original-unit landing problem.
    assert_ne!(closed.frame().problem, products.problem);
}

#[test]
fn extension_liquidates_only_the_landed_plans_remaining_product() {
    let (campaign, input) = refinery();
    let schedule = input.compile(&campaign).unwrap();
    let plan = batch(&schedule);
    let bridge = exact()
        .landing(
            &schedule,
            schedule.problem().digest(),
            plan.executed().primal(),
            None,
            None,
        )
        .unwrap();
    let mut next = Period {
        edition: pin(20),
        receipts: vec![Q::ZERO],
        holding_cost: vec![Q::ZERO],
        channels: vec![sale("reachable", 100, 5), sale("disposal", 100, -2)],
    };
    let problem = bridge.products().extension(&next).unwrap();
    let Outcome::Optimal(run) = Reference.solve(&problem, &mut Budget::new(10_000)).unwrap() else {
        panic!("finite product liquidation")
    };
    assert_eq!(run.lower(), n(400));
    assert_eq!(
        bridge
            .products()
            .check_extension(&next, run.problem(), run.primal()),
        Ok(Q::ZERO)
    );

    next.channels[0].capacity = n(99);
    let problem = bridge.products().extension(&next).unwrap();
    let Outcome::Optimal(run) = Reference.solve(&problem, &mut Budget::new(10_000)).unwrap() else {
        panic!("finite disposal")
    };
    assert_eq!(run.lower(), n(393));
    assert_eq!(
        bridge
            .products()
            .check_extension(&next, run.problem(), run.primal()),
        Err(BridgeError::HorizonDrift(n(-7)))
    );
    next.receipts[0] = Q::ONE;
    assert_eq!(
        bridge.products().extension(&next),
        Err(BridgeError::ExtraReceipts)
    );
}

#[test]
fn missing_or_inflated_marks_preserve_the_separate_optimization_proof() {
    let (campaign, input) = refinery();
    let schedule = input.compile(&campaign).unwrap();
    let numerical = certificate(&schedule, &batch(&schedule));
    let digest = schedule.problem().digest();
    let raw = raw_mark(digest, 0, 0);
    let missing = numerical
        .clone()
        .close_landing(&schedule, exact(), None, Some(&raw))
        .unwrap();
    missing.require_optimal().unwrap();
    assert_eq!(missing.terminal().unwrap().mismatch, None);
    assert_eq!(missing.require_close(), Err(CertificateError::MissingClose));
    assert_eq!(
        missing.require_landing_close(),
        Err(CertificateError::MissingClose)
    );

    let inflated = product_mark(digest, 150, 750);
    let wrong = numerical
        .close_landing(&schedule, exact(), Some(&inflated), Some(&raw))
        .unwrap();
    assert_eq!(wrong.terminal().unwrap().mismatch, Some(n(-350)));
    assert_eq!(wrong.landing_terminal().unwrap().mismatch, Some(n(-350)));
    assert_eq!(wrong.require_close().unwrap_err().refusal_code(), Some(716));
    wrong.require_optimal().unwrap();
}

#[test]
fn landing_close_rejects_stale_schedules_foreign_marks_and_incomplete_stock_maps() {
    let (campaign, mut input) = refinery();
    let schedule = input.compile(&campaign).unwrap();
    let plan = batch(&schedule);
    let digest = schedule.problem().digest();
    let raw = raw_mark(digest, 0, 0);
    let close = |mark: &CloseMarkRef| {
        exact().landing(
            &schedule,
            digest,
            plan.executed().primal(),
            Some(mark),
            Some(&raw),
        )
    };
    let foreign = product_mark(schedule.plant().problem().digest(), 150, 400);
    assert!(matches!(close(&foreign), Err(BridgeError::WrongProblem)));
    assert!(matches!(
        close(&product_mark(digest, 149, 400)),
        Err(BridgeError::WrongQuantity(0))
    ));
    let mut incomplete = product_mark(digest, 150, 400);
    incomplete.stocks.clear();
    assert!(matches!(close(&incomplete), Err(BridgeError::WrongStocks)));
    let mut extra = product_mark(digest, 150, 400);
    extra.stocks.insert(
        "raw.0".into(),
        MarkLine {
            quantity: Q::ZERO,
            value: Q::ZERO,
        },
    );
    assert!(matches!(close(&extra), Err(BridgeError::WrongStocks)));

    let numerical = certificate(&schedule, &plan);
    let products = product_mark(digest, 150, 400);
    input.cargoes[0].invoice = n(11);
    let changed = input.compile(&campaign).unwrap();
    assert!(matches!(
        numerical
            .clone()
            .close_landing(&changed, exact(), Some(&products), Some(&raw)),
        Err(CertificateError::Terminal(BridgeError::WrongProblem))
    ));
    input.cargoes[0].invoice = n(10);
    input.slots[0].high_water = false;
    let closed_tide = input.compile(&campaign).unwrap();
    assert!(matches!(
        numerical.close_landing(&closed_tide, exact(), Some(&products), Some(&raw)),
        Err(CertificateError::Terminal(BridgeError::WrongProblem))
    ));
}

#[test]
fn terminal_close_checks_batch_execution_and_does_not_close_a_capped_search_gap() {
    let (mut campaign, input) = refinery();
    let operation = &mut campaign.operations[0];
    operation.limits = vec![("hydrogen".into(), Q::ONE)];
    let modes = &mut operation.feeds[0].pools[0];
    modes[0].loads = vec![n(2)];
    modes.push(Mode {
        name: "mild".into(),
        physical: pin(6),
        net: n(-6),
        loads: vec![Q::ZERO],
        outputs: vec![n(160)],
    });
    let schedule = input.compile(&campaign).unwrap();
    let outcome = project_bounded(
        schedule.problem(),
        schedule.steps(),
        2,
        &mut Budget::new(100_000),
    )
    .unwrap();
    assert!(matches!(&outcome, BatchOutcome::Feasible(_)));
    assert_eq!(
        (outcome.executed().lower(), outcome.upper()),
        (n(472), n(475))
    );
    let digest = schedule.problem().digest();
    assert!(matches!(
        exact().landing(&schedule, digest, outcome.continuous().primal(), None, None),
        Err(BridgeError::Landing(LandingError::InvalidWitness))
    ));
    let products = product_mark(digest, 150, 400);
    let raw = raw_mark(digest, 0, 0);
    let closed = report::batch_bounded(
        schedule.problem(),
        &outcome,
        schedule.steps(),
        basis(),
        &mut Budget::new(100_000),
    )
    .unwrap()
    .close_landing(&schedule, exact(), Some(&products), Some(&raw))
    .unwrap();
    closed.require_close().unwrap();
    closed.require_projection().unwrap();
    assert_eq!(
        closed.require_optimal(),
        Err(CertificateError::OptimalityUnproved)
    );

    // Feasibility alone permits a suboptimal split across decreasing product
    // tiers. The bridge independently checks the intended continuation value.
    let mut wrong_tiers = outcome.executed().primal().to_vec();
    let terminal = &schedule.plant().blend().terminal[0];
    wrong_tiers[terminal[0]] = n(50);
    wrong_tiers[terminal[1]] = n(100);
    schedule.replay(&wrong_tiers).unwrap();
    assert!(matches!(
        exact().landing(&schedule, digest, &wrong_tiers, None, None),
        Err(BridgeError::IncorrectContinuation(0))
    ));
}

#[test]
fn an_equal_objective_does_not_make_another_terminal_inventory_match_the_mark() {
    let (mut campaign, input) = refinery();
    campaign.blend.components[0].terminal = vec![Outlet {
        capacity: n(200),
        netback: n(5),
    }];
    campaign.blend.periods[0].channels = vec![sale("today", 160, 5)];
    let schedule = input.compile(&campaign).unwrap();
    let plan = batch(&schedule);
    let indices = &schedule.plant().blend().periods[0];
    let terminal = schedule.plant().blend().terminal[0][0];
    let mut sold = plan.executed().primal().to_vec();
    sold[indices.sales[0]] = n(160);
    sold[indices.flows[0][0]] = n(160);
    sold[indices.stock[0]] = Q::ZERO;
    sold[terminal] = Q::ZERO;
    let mut retained = sold.clone();
    retained[indices.sales[0]] = Q::ZERO;
    retained[indices.flows[0][0]] = Q::ZERO;
    retained[indices.stock[0]] = n(160);
    retained[terminal] = n(160);
    assert_eq!(schedule.replay(&sold).unwrap().contribution, n(788));
    assert_eq!(schedule.replay(&retained).unwrap().contribution, n(788));

    let digest = schedule.problem().digest();
    let raw = raw_mark(digest, 0, 0);
    let empty = product_mark(digest, 0, 0);
    assert_eq!(
        exact()
            .landing(&schedule, digest, &sold, Some(&empty), Some(&raw))
            .unwrap()
            .refusal_code(),
        None
    );
    assert!(matches!(
        exact().landing(&schedule, digest, &retained, Some(&empty), Some(&raw)),
        Err(BridgeError::WrongQuantity(0))
    ));
    let full = product_mark(digest, 160, 800);
    assert_eq!(
        exact()
            .landing(&schedule, digest, &retained, Some(&full), Some(&raw))
            .unwrap()
            .refusal_code(),
        None
    );
}

#[test]
fn mixed_raw_and_product_close_requires_both_marks_and_checks_each_dimension() {
    let (mut campaign, mut input) = refinery();
    // Component names cannot be used as a shared namespace with raw tanks.
    campaign.blend.components[0].name = "raw.0".into();
    input.tanks[0].opening = Q::ONE;
    input.tanks[0].capacity = n(2);
    let curves = vec![Continuation {
        edition: pin(30),
        outlets: vec![Outlet {
            capacity: Q::ONE,
            netback: n(7),
        }],
    }];
    let schedule = input.compile_with_terminal(&campaign, &curves).unwrap();
    let plan = batch(&schedule);
    let digest = schedule.problem().digest();
    let ledger = schedule.replay(plan.executed().primal()).unwrap();
    assert_eq!(ledger.contribution, n(485));
    assert_eq!(
        (
            ledger.operating.products.terminal_value,
            ledger.raw_terminal_value
        ),
        (n(400), n(7))
    );
    let products = stock_mark(digest, "raw.0", 150, 400);
    let raw = raw_mark(digest, 1, 7);
    let numerical = certificate(&schedule, &plan);
    let missing_raw = numerical
        .clone()
        .close_landing(&schedule, exact(), Some(&products), None)
        .unwrap();
    assert_eq!(missing_raw.terminal().unwrap().refusal, None);
    assert_eq!(missing_raw.landing_terminal().unwrap().raw.mismatch, None);
    assert_eq!(
        missing_raw.require_close(),
        Err(CertificateError::MissingClose)
    );
    assert_eq!(
        missing_raw.require_landing_close(),
        Err(CertificateError::MissingClose)
    );
    missing_raw.require_optimal().unwrap();
    let missing_product = numerical
        .clone()
        .close_landing(&schedule, exact(), None, Some(&raw))
        .unwrap();
    assert_eq!(
        missing_product.require_close(),
        Err(CertificateError::MissingClose)
    );

    let policy = Policy::declare(Some(Q::ONE), Some(Q::ZERO)).unwrap();
    let compare = |product_value, raw_value| {
        numerical
            .clone()
            .close_landing(
                &schedule,
                policy,
                Some(&stock_mark(digest, "raw.0", 150, product_value)),
                Some(&raw_mark(digest, 1, raw_value)),
            )
            .unwrap()
    };
    let offset = compare(402, 5);
    let report = offset.landing_terminal().unwrap();
    assert_eq!(
        (
            report.products.mismatch,
            report.raw.mismatch,
            report.mismatch
        ),
        (Some(n(-2)), Some(n(2)), Some(Q::ZERO))
    );
    assert_eq!(offset.require_close(), Err(CertificateError::MissingClose));
    // Individual dimensions within tolerance can still accumulate too much.
    let aggregate = compare(399, 6);
    let report = aggregate.landing_terminal().unwrap();
    assert_eq!(
        (report.products.refusal, report.raw.refusal, report.mismatch),
        (None, None, Some(n(2)))
    );
    assert_eq!(
        aggregate.require_close(),
        Err(CertificateError::MissingClose)
    );
    compare(399, 8).require_landing_close().unwrap();

    let closed = numerical
        .clone()
        .close_landing(&schedule, exact(), Some(&products), Some(&raw))
        .unwrap();
    let report = closed.require_landing_close().unwrap();
    assert_eq!(report.products.stocks[0].stock, report.raw.stocks[0].stock);
    assert_eq!(
        (
            report.products.stocks[0].quantity,
            report.raw.stocks[0].quantity
        ),
        (n(150), Q::ONE)
    );
    assert_eq!((report.planning, report.mismatch), (n(407), Some(Q::ZERO)));
    closed.require_close().unwrap();
    closed.require_optimal().unwrap();
    // A product-only builder cannot replace the landing scope with a smaller
    // model, even though the product stock names and values still agree.
    assert!(matches!(
        closed.close_campaign(&campaign, exact(), Some(&products)),
        Err(CertificateError::Terminal(BridgeError::WrongProblem))
    ));
    let wrong_quantity = raw_mark(digest, 150, 7);
    assert!(matches!(
        numerical
            .clone()
            .close_landing(&schedule, exact(), Some(&products), Some(&wrong_quantity)),
        Err(CertificateError::Terminal(BridgeError::WrongQuantity(0)))
    ));
    let foreign_raw = raw_mark(schedule.plant().problem().digest(), 1, 7);
    assert!(matches!(
        numerical.close_landing(&schedule, exact(), Some(&products), Some(&foreign_raw)),
        Err(CertificateError::Terminal(BridgeError::WrongProblem))
    ));
}

#[test]
fn even_empty_raw_tanks_need_their_complete_close_map() {
    let (campaign, input) = refinery();
    let schedule = input.compile(&campaign).unwrap();
    let plan = batch(&schedule);
    let digest = schedule.problem().digest();
    let products = product_mark(digest, 150, 400);
    let missing = certificate(&schedule, &plan)
        .close_landing(&schedule, exact(), Some(&products), None)
        .unwrap();
    assert_eq!(missing.require_close(), Err(CertificateError::MissingClose));
    let mut incomplete = raw_mark(digest, 0, 0);
    incomplete.stocks.clear();
    assert!(matches!(
        exact().landing(
            &schedule,
            digest,
            plan.executed().primal(),
            Some(&products),
            Some(&incomplete)
        ),
        Err(BridgeError::WrongStocks)
    ));
}
