//! Synthetic two-period purchase, processing, inventory and sale decision.
//! One light lot is committed now. One heavy offer is available next period.
//! Independent receipts stay in separate tanks until their final blend.
//! All inputs are illustrative. The LP is a reference bound on fixed modes.
//!
//! numbers: invented
#[allow(dead_code)]
#[path = "crude_bids.rs"]
mod bids;

use bids::slate::{Grade, TARGET, grade, train};
use forl_flowsheet::slate::{Resource, netback::Netbacks};
use forl_opt::displacement::{Freight, Offer, Valuation, evaluate};
use forl_opt::{
    Budget,
    lattice::{Projection, project},
};
use forl_plan::blend::{Blend, Channel, Component, Period, Spec};
use forl_plan::landing::{Cargo, Ledger, Schedule, Slot, Supply, Tank};
use forl_plan::production::{Account, Campaign, Compiled, Feed, Mode, Operation};
use forl_plan::{Digest32, Q};

const KG: i128 = 1_000_000_000_000_000_000;
const MOL: i128 = 1_000_000_000;

fn n(i: i128) -> Q {
    Q::integer(i)
}
fn q(i: i128, d: i128) -> Q {
    Q::new(i, d).unwrap()
}
fn pin(tag: &str) -> Digest32 {
    Digest32::of("forl.integration.campaign.v1", tag.as_bytes())
}

// One source of measured volumes, assays and treatment costs. No oil is
// credited at the separator. Only the final blend earns a channel price.
fn treating(
    g: &Grade,
    mode: usize,
    stock: usize,
    strip: &Netbacks,
    label: &str,
) -> (Component, Mode) {
    let case = &g.treating[mode];
    let sample = case.parcel_oil(&g.parcel, TARGET).unwrap();
    // Working in mass fractions keeps the exact pivot products smaller.
    // Convert the specification once and never round an assay to ppbw.
    let concentration = |fg: i128| q(fg, sample.oil_fg);
    let component = Component {
        name: label.into(),
        opening: Q::ZERO,
        capacity: n(2),
        terminal: vec![],
        quality: vec![
            concentration(sample.sulfur_fg),
            concentration(sample.nitrogen_fg),
        ],
    };
    let offer = &g.book.blocks()[0][mode];
    let h2 = q(offer.loads[&Resource::HydrogenNmol], MOL);
    let mea = q(offer.loads[&Resource::AmineNmol], MOL);
    let sulfur = q(offer.loads[&Resource::SulfurNmol], MOL);
    let recovered = q(case.nmol("CLAUS", 1, train::SULFUR) * 32_000_000, KG);
    let deck = strip.deck();
    let net = recovered
        .mul(n(deck.recovered_sulfur))
        .unwrap()
        .sub(h2.mul(n(deck.hydrogen)).unwrap())
        .unwrap()
        .sub(mea.mul(n(deck.amine)).unwrap())
        .unwrap();
    let mut outputs = vec![Q::ZERO; 3];
    outputs[stock] = q(sample.oil_fg, KG);
    (
        component,
        Mode {
            name: label.into(),
            physical: offer.physical,
            net,
            outputs,
            loads: vec![h2, mea, sulfur, Q::ZERO, Q::ZERO],
        },
    )
}

fn operation(
    g: &Grade,
    strip: &Netbacks,
    overhead: Vec<Mode>,
    committed: bool,
    hydrogen: Q,
) -> Operation {
    let bottoms = strip
        .deck()
        .quote_bottoms(&g.parcel, &g.coker)
        .unwrap()
        .map(|quote| {
            let mut loads = vec![Q::ZERO; 5];
            for (i, key) in [(3, Resource::CokerFeedFg), (4, Resource::FuelOilFg)] {
                loads[i] = q(quote.route.loads.get(&key).copied().unwrap_or(0), KG);
            }
            Mode {
                name: quote.route.name,
                physical: quote.route.physical,
                loads,
                net: n(quote.route.value_micro_usd)
                    .add(q(quote.residual, KG))
                    .unwrap(),
                outputs: vec![Q::ZERO; 3],
            }
        });
    Operation {
        limits: vec![
            ("hydrogen-mol".into(), hydrogen),
            ("active-amine-mol".into(), q(1, 10)),
            ("sru-S-mol".into(), q(1, 2)),
            ("coker-feed-kg".into(), n(1)),
            ("fuel-oil-kg".into(), n(1)),
        ],
        feeds: vec![Feed {
            name: if committed {
                "light".into()
            } else {
                "heavy".into()
            },
            source: g.parcel.digest(),
            minimum: n(i128::from(committed)),
            maximum: Q::ONE,
            cost: n(if committed { 1_000_000 } else { 1_070_000 }),
            pools: vec![overhead, bottoms.to_vec()],
        }],
    }
}

fn period(strip: &Netbacks, carry: Q) -> Period {
    let deck = strip.deck();
    Period {
        edition: strip.digest(),
        receipts: vec![Q::ZERO; 3],
        holding_cost: vec![carry; 3],
        channels: vec![
            Channel {
                name: "premium".into(),
                capacity: n(3),
                minimum: Q::ZERO,
                netback: n(deck.treated_oil),
                specs: vec![
                    Spec::Max(q(i128::from(TARGET.sulfur_ppbw), 1_000_000_000)),
                    Spec::Max(q(i128::from(TARGET.nitrogen_ppbw), 1_000_000_000)),
                ],
            },
            Channel {
                name: "export".into(),
                capacity: n(3),
                minimum: Q::ZERO,
                netback: n(deck.downgraded_oil),
                specs: vec![Spec::Any; 2],
            },
        ],
    }
}

pub fn campaign(hydrogen: Q, carry: Q) -> Campaign {
    let light = grade(false);
    let heavy = grade(true);
    let early = bids::forward(0);
    let late = bids::forward(1);
    let (sweet, first) = treating(&light, 0, 0, &early, "light-lean");
    let (sour, lean) = treating(&heavy, 0, 1, &late, "heavy-lean");
    let (clean, deep) = treating(&heavy, 1, 2, &late, "heavy-deep");
    Campaign {
        paths: None,
        blend: Blend {
            context: pin("two-period-kg-mass-fraction-microUSD"),
            qualities: vec![
                "sulfur-mass-fraction".into(),
                "nitrogen-mass-fraction".into(),
            ],
            components: vec![sweet, sour, clean],
            periods: vec![period(&early, carry), period(&late, Q::ZERO)],
        },
        operations: vec![
            operation(&light, &early, vec![first], true, q(3, 2)),
            operation(&heavy, &late, vec![lean, deep], false, hydrogen),
        ],
    }
}

pub struct Study {
    pub model: Compiled,
    pub plan: Projection,
    pub bid: Valuation,
    pub cash: Account,
    pub steps: Vec<(usize, Q)>,
}

pub fn optimize(input: &Campaign) -> Study {
    let model = input.compile().unwrap();
    // Feed and every operating mode run in whole charges. Final oil
    // movements can be split continuously within the blend assumptions.
    let mut steps = Vec::new();
    for f in model.feeds().iter().flatten() {
        steps.push((f.rate, Q::ONE));
        for &j in f.modes.iter().flatten() {
            steps.push((j, Q::ONE));
        }
    }
    let mut budget = Budget::new(100_000);
    let plan = project(model.problem(), &steps, 2048, &mut budget).unwrap();
    let chosen = plan.executed();
    let cash = model.account(chosen.problem(), chosen.primal()).unwrap();
    assert_eq!(cash.contribution, chosen.lower());
    // Compare the two counterfactuals with the joint optimization at the
    // delivered quote. Buying the heavy charge can change earlier storage.
    let offer = Offer {
        column: model.feeds()[1][0].rate,
        quantity: Q::ONE,
        freight: Freight::Delivered,
        risk: Q::ZERO,
    };
    let bid = evaluate(model.problem(), &steps, offer, 2048, &mut budget).unwrap();
    let baseline = bid.base().executed().lower();
    assert_eq!(
        baseline.add(bid.net_gain().max(Q::ZERO)).unwrap(),
        cash.contribution
    );
    Study {
        model,
        plan,
        cash,
        bid,
        steps,
    }
}

/// Keep the same operating cards and prices, but make the purchase depend
/// on a berth booking. The incoming light lot needs the first service.
/// The heavy vessel may use either service if the tide permits.
pub fn landing_schedule(input: &Campaign, high_water: bool, fee: Q) -> Schedule {
    let mut plant = input.clone();
    let early = bids::forward(0).window();
    let late = bids::forward(1).window();
    let mut supply = Supply {
        slots: vec![
            Slot {
                at: early.start,
                berth: true,
                high_water: true,
            },
            Slot {
                at: late.start,
                berth: true,
                high_water,
            },
        ],
        tanks: vec![],
        cargoes: vec![],
    };
    for (i, period) in plant.operations.iter_mut().enumerate() {
        let feed = &mut period.feeds[0];
        supply.tanks.push(Tank {
            source: feed.source,
            opening: Q::ZERO,
            capacity: Q::ONE,
            step: Q::ONE,
        });
        supply.cargoes.push(Cargo {
            id: pin(if i == 0 {
                "light-booking"
            } else {
                "heavy-offer"
            }),
            tank: i,
            quantity: Q::ONE,
            invoice: feed.cost,
            required: i == 0,
            earliest: early.start,
            latest: if i == 0 { early.start } else { late.start },
            high_water: i == 1,
            fees: vec![Q::ZERO, fee],
        });
        feed.cost = Q::ZERO;
    }
    supply.compile(&plant).unwrap()
}

pub fn port(input: &Campaign, high_water: bool, fee: Q) -> Ledger {
    let schedule = landing_schedule(input, high_water, fee);
    let mut meter = Budget::new(100_000);
    let result = project(schedule.problem(), schedule.steps(), 2048, &mut meter).unwrap();
    let basis = forl_opt::report::Basis::new(
        schedule.problem().context(),
        bids::forward(0).window().as_of,
        pin("fixed-arrivals"),
        pin("microUSD"),
        Q::ONE,
    );
    let report = forl_opt::report::batch(
        schedule.problem(),
        &result,
        schedule.steps(),
        basis,
        &mut meter,
    )
    .unwrap();
    report.require_optimal().unwrap();
    let log = schedule
        .replay(report.proof().numerical().primal())
        .unwrap();
    assert_eq!(log.contribution, report.value());
    log
}

fn main() {
    println!("lane=synthetic gate_eligible=false uncalibrated=true money=microUSD product_mass=mg");
    for (label, h2, carry) in [
        ("limited", q(3, 2), n(10_000)),
        ("half-upgrade", n(2), n(10_000)),
        ("deep", q(5, 2), n(10_000)),
        ("expensive-storage", q(3, 2), n(500_000)),
    ] {
        let s = optimize(&campaign(h2, carry));
        let x = s.plan.executed().primal();
        let heavy = &s.model.feeds()[1][0];
        let mg = |v: Q| v.mul(n(1_000_000)).unwrap().round_even();
        println!(
            "{label} buy_heavy={} deep={} held={} late_premium={} late_export={} contribution={} fractional_gain={}",
            x[heavy.rate].num(),
            x[heavy.modes[0][1]].num(),
            mg(x[s.model.blend().periods[0].stock[0]]),
            mg(s.cash.products.sales[1][0].amount),
            mg(s.cash.products.sales[1][1].amount),
            s.cash.contribution.round_even(),
            s.plan.loss().round_even()
        );
        println!(
            "  delivered_quote={} break_even={} headroom={} highest_profitable_tick={}",
            s.bid.quote().round_even(),
            s.bid.p_star().round_even(),
            s.bid.headroom().round_even(),
            s.bid.price_to(Q::ZERO, Q::ZERO, Q::ONE).unwrap().num()
        );
    }
    let input = campaign(q(3, 2), n(10_000));
    for (label, high, fee) in [
        ("open", true, 0),
        ("low-water", false, 0),
        ("waiting-cost", true, 50_000),
    ] {
        let log = port(&input, high, n(fee));
        println!(
            "port={label} landed_heavy={} invoices={} fees={} contribution={}",
            log.visits[1].cargo == Some(1),
            log.invoices.round_even(),
            log.fees.round_even(),
            log.contribution.round_even()
        );
    }
}
