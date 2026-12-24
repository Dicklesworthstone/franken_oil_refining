//! A late crude parcel can be carried into a real, finite follow-on campaign.
//! All quantities, prices and the one-for-one conversion are synthetic inputs;
//! this example supplies neither physical qualification nor an external close mark.
//! Run without arguments for invoice 350, or with 400 to decline the purchase.

use forl_opt::Budget;
use forl_opt::displacement::{Freight, Offer, PurchaseVerdict, evaluate_bounded};
use forl_opt::lattice::project;
use forl_plan::blend::{Blend, Channel, Component, Outlet, Period};
use forl_plan::landing::{Cargo, Continuation, SimTimeNs, Slot, Supply, Tank};
use forl_plan::production::{Campaign, Feed, Mode, Operation};
use forl_plan::terminal::Policy;
use forl_plan::{Digest32, Q};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn pin(name: &str) -> Digest32 {
    Digest32::of("forl.example.crude-carry", name.as_bytes())
}
fn day(value: i64) -> SimTimeNs {
    SimTimeNs(value * 86_400_000_000_000)
}
fn display(value: Q) -> String {
    if value.den() == 1 {
        value.num().to_string()
    } else {
        format!("{}/{}", value.num(), value.den())
    }
}

fn campaign(process: bool) -> Campaign {
    Campaign {
        paths: None,
        blend: Blend {
            context: pin(if process {
                "follow-on-conversion"
            } else {
                "idle-horizon"
            }),
            qualities: vec![],
            components: vec![Component {
                name: "synthetic-product".into(),
                quality: vec![],
                opening: n(0),
                capacity: n(200),
                terminal: vec![],
            }],
            periods: vec![Period {
                edition: pin(if process {
                    "day-20-sales"
                } else {
                    "day-10-idle"
                }),
                receipts: vec![n(0)],
                holding_cost: vec![n(0)],
                channels: if process {
                    vec![
                        Channel {
                            name: "sale".into(),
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
                    source: pin("crude-source"),
                    minimum: n(0),
                    maximum: n(200),
                    cost: n(0),
                    pools: vec![vec![Mode {
                        name: "one-for-one-conversion".into(),
                        physical: pin("uncalibrated-conversion"),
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

fn supply(opening: Q, at: SimTimeNs) -> Supply {
    Supply {
        slots: vec![Slot {
            at,
            berth: true,
            high_water: true,
        }],
        tanks: vec![Tank {
            source: pin("crude-source"),
            opening,
            capacity: n(200),
            step: n(50),
        }],
        cargoes: vec![],
    }
}

fn run(invoice: i128) -> Result<(), String> {
    let mut incoming = supply(n(0), day(10));
    incoming.cargoes.push(Cargo {
        id: pin("late-150-unit-cargo"),
        tank: 0,
        quantity: n(150),
        invoice: n(invoice),
        required: false,
        earliest: day(10),
        latest: day(10),
        high_water: false,
        fees: vec![n(10)],
    });
    let curves = [Continuation {
        edition: pin("finite-raw-outlets-v1"),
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
    }];
    let schedule = incoming
        .compile_with_terminal(&campaign(false), &curves)
        .map_err(|error| format!("initial horizon: {error:?}"))?;
    // The unloading charge is already in the schedule. Delivered freight
    // and zero additional risk avoid charging that cost a second time.
    let offer = Offer {
        column: schedule.purchases()[0],
        quantity: n(150),
        freight: Freight::Delivered,
        risk: n(0),
    };
    let mut meter = Budget::new(1_000_000);
    let value = evaluate_bounded(schedule.problem(), schedule.steps(), offer, 128, &mut meter)
        .map_err(|error| format!("paired cargo valuation: {error:?}"))?;
    // This independently verifies both bounded proofs, then reconstructs
    // arrivals, whole-batch movements and cash on the original invoice basis.
    let [without, with] = value
        .replay_landing(&schedule, &mut meter)
        .map_err(|error| format!("independent landing replays: {error:?}"))?;
    let [low, high] = value.p_star_bounds();
    let [gain_low, gain_high] = value.net_gain_bounds();
    println!(
        "lane=synthetic gate_eligible=false physical_qualification=false units=illustrative money=illustrative"
    );
    println!("cargo=150 batch=50 arrival_day=10 initial_horizon=idle invoice={invoice} unload=10");
    println!("future_outlets=100@5,100@-2 continuation=100*5+50*(-2)=400");
    println!(
        "P_star_per_unit=[{},{}] quote_per_unit={} net_gain=[{},{}] verdict={:?}",
        display(low),
        display(high),
        display(value.quote()),
        display(gain_low),
        display(gain_high),
        value.verdict()
    );
    if let Some(exact) = value.exact_p_star() {
        println!(
            "P_star_total_invoice={}",
            display(
                exact
                    .mul(n(150))
                    .map_err(|error| format!("parcel break-even: {error:?}"))?
            )
        );
    }
    for (name, ledger) in [("without", &without), ("with", &with)] {
        println!(
            "initial arm={name} operating={} invoice={} unload={} raw_continuation={} contribution={} closing_raw={}",
            display(ledger.operating.contribution),
            display(ledger.invoices),
            display(ledger.fees),
            display(ledger.raw_terminal_value),
            display(ledger.contribution),
            display(ledger.visits[0].closing[0])
        );
    }
    let selected = match value.verdict() {
        PurchaseVerdict::Profitable => "with (buy)",
        PurchaseVerdict::NotProfitable => "without (decline)",
        PurchaseVerdict::Unresolved => "unresolved; no certified purchase decision",
    };
    println!("selected_arm={selected}");

    // Follow-on runs are conditional on each arm, including the purchased
    // counterfactual if its invoice is too high to select it. These are actual
    // conversion/sales models with no new cargo or residual terminal credit.
    let policy = Policy::declare(Some(n(0)), Some(n(0)))
        .map_err(|error| format!("terminal tolerances: {error:?}"))?;
    let conversion = campaign(true);
    for (name, arm, ledger, expected) in [
        ("without", value.base(), &without, n(0)),
        ("with", value.with(), &with, n(400)),
    ] {
        // A self-generated planning value is not an independent close mark.
        let bridge = policy
            .landing_raw(
                &schedule,
                schedule.problem().digest(),
                arm.executed().primal(),
                None,
            )
            .map_err(|error| format!("{name} raw terminal bridge: {error:?}"))?;
        let next = supply(ledger.visits[0].closing[0], day(20));
        let extension = bridge
            .extension(&next, &conversion)
            .map_err(|error| format!("{name} follow-on model: {error:?}"))?;
        let executed = project(extension.problem(), extension.steps(), 128, &mut meter)
            .map_err(|error| format!("{name} follow-on solve: {error:?}"))?;
        executed
            .verify(extension.problem(), extension.steps(), &mut meter)
            .map_err(|error| format!("{name} follow-on proof: {error:?}"))?;
        let actual = extension
            .replay(executed.executed().primal())
            .map_err(|error| format!("{name} follow-on replay: {error:?}"))?;
        let drift = bridge
            .check_extension(
                &next,
                &conversion,
                extension.problem().digest(),
                executed.executed().primal(),
            )
            .map_err(|error| format!("{name} horizon check: {error:?}"))?;
        if actual.contribution != expected
            || actual.raw_terminal_value != n(0)
            || actual.visits[0].closing[0] != n(0)
        {
            return Err(format!(
                "{name} follow-on did not realize the declared finite disposition"
            ));
        }
        let sales = &actual.operating.products.sales[0];
        println!(
            "follow_on arm={name} day=20 withdrawn={} sold_at_5={} disposed_at_minus_2={} realized={} closing_raw={} terminal_credit={}",
            display(actual.visits[0].withdrawn[0]),
            display(sales[0].amount),
            display(sales[1].amount),
            display(actual.contribution),
            display(actual.visits[0].closing[0]),
            display(actual.raw_terminal_value)
        );
        println!(
            "horizon_check arm={name} passed=true planning={} realized={} drift={}",
            display(bridge.planning()),
            display(actual.contribution),
            display(drift)
        );
        println!(
            "close arm={name} mark=None qualified=false refusal={:?} reason=no_independent_close_mark",
            bridge.refusal_code()
        );
    }
    Ok(())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let invoice = args.next().map(|value| value.parse::<i64>()).transpose();
    let invoice = match invoice {
        Ok(value) if value.unwrap_or(350) >= 0 && args.next().is_none() => value.unwrap_or(350),
        _ => {
            eprintln!(
                "usage: crude_carry [nonnegative-integer-parcel-invoice] (default 350; try 400)"
            );
            std::process::exit(2);
        }
    };
    if let Err(error) = run(i128::from(invoice)) {
        eprintln!("crude carry example refused: {error}");
        std::process::exit(1);
    }
}
