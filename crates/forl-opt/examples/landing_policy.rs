//! Buy a whole cargo before learning whether its first unloading tide is open.
//! All inputs are illustrative. Run with release day 1 or 2 to compare the
//! executable value of an early public report with a report that arrives late.
#![forbid(unsafe_code)]

use forl_opt::Budget;
use forl_opt::lattice::BatchOutcome;
use forl_opt::policy::BoundedPolicy;
use forl_plan::blend::{Blend, Channel, Component, Period};
use forl_plan::landing::{Cargo, Schedule, Slot, Supply, Tank};
use forl_plan::production::{Campaign, Feed, Mode, Operation};
use forl_plan::scenario::{History, InfoKey, Scenario, SimTimeNs, Tree};
use forl_plan::{Digest32, Q};

const DAY_NS: i64 = 86_400_000_000_000;

fn day(value: i64) -> SimTimeNs {
    SimTimeNs(value * DAY_NS)
}
fn n(value: i128) -> Q {
    Q::integer(value)
}
fn pin(value: &str) -> Digest32 {
    Digest32::of("forl.example.landing-policy", value.as_bytes())
}
fn display(value: Q) -> String {
    if value.den() == 1 {
        value.num().to_string()
    } else {
        format!("{}/{}", value.num(), value.den())
    }
}
fn amounts(values: &[Q]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .copied()
            .map(display)
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn refinery() -> Campaign {
    Campaign {
        paths: None,
        blend: Blend {
            context: pin("two-day-unit-charge"),
            qualities: vec![],
            components: vec![Component {
                name: "saleable-oil".into(),
                quality: vec![],
                opening: n(0),
                capacity: n(1),
                terminal: vec![],
            }],
            periods: [120, 70]
                .iter()
                .enumerate()
                .map(|(i, &price)| Period {
                    edition: pin(if i == 0 {
                        "day-1-forward"
                    } else {
                        "day-2-forward"
                    }),
                    receipts: vec![n(0)],
                    holding_cost: vec![n(0)],
                    channels: vec![Channel {
                        name: "product".into(),
                        minimum: n(0),
                        capacity: n(1),
                        netback: n(price),
                        specs: vec![],
                    }],
                })
                .collect(),
        },
        operations: (0..2)
            .map(|_| Operation {
                limits: vec![("CDU-charges".into(), n(1))],
                feeds: vec![Feed {
                    name: "crude".into(),
                    source: pin("crude-assay"),
                    minimum: n(0),
                    maximum: n(1),
                    cost: n(0),
                    pools: vec![vec![Mode {
                        name: "distill".into(),
                        physical: pin("fixed-unit-yield"),
                        net: n(0),
                        loads: vec![n(1)],
                        outputs: vec![n(1)],
                    }]],
                }],
            })
            .collect(),
    }
}

fn schedule(plant: &Campaign, early_high_water: bool) -> Result<Schedule, String> {
    Supply {
        slots: vec![
            Slot {
                at: day(1),
                berth: true,
                high_water: early_high_water,
            },
            Slot {
                at: day(2),
                berth: true,
                high_water: true,
            },
        ],
        tanks: vec![Tank {
            source: pin("crude-assay"),
            opening: n(0),
            capacity: n(1),
            step: n(1),
        }],
        cargoes: vec![Cargo {
            id: pin("optional-cargo"),
            tank: 0,
            quantity: n(1),
            invoice: n(50),
            required: false,
            earliest: day(1),
            latest: day(2),
            high_water: true,
            fees: vec![n(0), n(5)],
        }],
    }
    .compile(plant)
    .map_err(|e| format!("landing inputs: {e:?}"))
}

fn run(release: i64) -> Result<(), String> {
    let plant = refinery();
    let high = schedule(&plant, true)?;
    let low = schedule(&plant, false)?;
    let probability = Q::new(1, 2).map_err(|e| format!("probability: {e:?}"))?;
    let branches = [
        (pin("high-tide-case"), "high-water", &high),
        (pin("low-tide-case"), "low-water", &low),
    ];
    let mut scenarios = Vec::new();
    for &(id, result, schedule) in &branches {
        let history = History::new(vec![InfoKey::market(
            pin("first-day-tide-bulletin"),
            pin(result),
            day(release),
        )])
        .map_err(|e| format!("public information: {e:?}"))?;
        scenarios.push(Scenario {
            id,
            probability,
            history,
            problem: schedule.problem().clone(),
        });
    }
    let decisions = high
        .decisions(&[day(0)])
        .map_err(|e| format!("decision clocks: {e:?}"))?;
    let tree = Tree::new(scenarios, decisions).map_err(|e| format!("scenario law: {e:?}"))?;
    let mut meter = Budget::new(100_000);
    let policy = BoundedPolicy::solve(&tree, high.steps(), 2048, &mut meter)
        .map_err(|e| format!("no checked policy: {e:?}"))?;
    let mapping: Vec<_> = branches
        .iter()
        .map(|&(id, _, schedule)| (id, schedule))
        .collect();
    let physical = policy
        .replay_landing(&mapping, &mut meter)
        .map_err(|e| format!("physical policy replay: {e:?}"))?;
    let initial = policy
        .dispatch()
        .at(day(0), &History::default())
        .map_err(|e| format!("booking dispatch: {e:?}"))?;
    let purchase = initial
        .iter()
        .find(|action| action.column == high.purchases()[0])
        .ok_or_else(|| "common cargo booking is absent".to_owned())?;

    println!("lane=synthetic gate_eligible=false uncalibrated=true report_release_day={release}");
    println!(
        "day=0 common_cargo_booking={} invoice_per_cargo=50",
        display(purchase.amount)
    );
    let [lower, upper] = policy.expected_bounds();
    println!(
        "expected_contribution={} optimum_interval=[{},{}] optimality_proved={}",
        display(physical.expected()),
        display(lower),
        display(upper),
        matches!(policy.outcome(), BatchOutcome::Optimal(_))
    );
    for (branch, (_, label, _)) in physical.branches().iter().zip(&branches) {
        let ledger = branch.ledger();
        println!(
            "branch={label} probability={} contribution={} invoices={} fees={}",
            display(branch.probability()),
            display(ledger.contribution),
            display(ledger.invoices),
            display(ledger.fees)
        );
        for visit in &ledger.visits {
            println!(
                "  day={} cargo={:?} peak={} withdrawn={} closing={}",
                visit.at.0 / DAY_NS,
                visit.cargo,
                amounts(&visit.peak),
                amounts(&visit.withdrawn),
                amounts(&visit.closing)
            );
        }
    }
    println!("work_units={}", meter.used());
    Ok(())
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let release = match args.as_slice() {
        [_] => 1,
        [_, value] if value == "1" => 1,
        [_, value] if value == "2" => 2,
        _ => {
            eprintln!("usage: landing_policy [report-release-day: 1|2]");
            std::process::exit(2);
        }
    };
    if let Err(error) = run(release) {
        eprintln!("{error}");
        std::process::exit(9);
    }
}
