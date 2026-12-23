//! A generated plant with three crudes, for the tests and the study of RC-32. Its yields and prices are made up.
//!
//! A unit of stock is a kilogram, and a price unit is a hundredth of a cent.

#![allow(dead_code, reason = "the tests and the example each use a part")]

use forl_opt::horizon::plan;
use forl_plan::horizon::{Activity, Day, Horizon, Offer, Stock, Yield};
use forl_plan::{Digest32, Q};

/// Steps of a yield. A run in whole multiples of this makes whole kilograms.
pub const STEP: i128 = 10_000;

/// SplitMix64, so that a seed gives the same season on every host.
pub struct Seeded(pub u64);

impl Seeded {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// A whole number from `low` to `high`, both included.
    pub fn from(&mut self, low: i128, high: i128) -> i128 {
        low + i128::from(self.next()) % (high - low + 1)
    }
}

/// How far a true yield can be from the best estimate, in steps.
const SPREAD: i128 = 100;

const STOCKS: [(&str, i128); 7] = [
    ("light-crude", 4_000_000),
    ("medium-crude", 4_000_000),
    ("heavy-crude", 4_000_000),
    ("residue", 1_500_000),
    ("gasoline", 3_000_000),
    ("diesel", 3_000_000),
    ("fuel", 2_000_000),
];
const RESIDUE: usize = 3;
const GASOLINE: usize = 4;
const DIESEL: usize = 5;
const FUEL: usize = 6;

/// Feed, unit, and the steps that go to residue, gasoline, diesel and fuel. The rest is lost.
const RUNS: [(&str, usize, Option<usize>, [i128; 4]); 6] = [
    ("distill-light", 0, Some(0), [2_600, 3_600, 3_500, 0]),
    ("distill-medium", 1, Some(0), [3_900, 2_700, 3_100, 0]),
    ("distill-heavy", 2, Some(0), [5_300, 1_800, 2_600, 0]),
    ("crack", RESIDUE, Some(1), [0, 4_500, 2_500, 1_500]),
    ("coke", RESIDUE, Some(1), [0, 1_600, 4_300, 1_200]),
    ("blend-down", RESIDUE, None, [0, 0, 0, 10_000]),
];

pub fn steps(n: i128) -> Q {
    Q::new(n, STEP).unwrap()
}

/// A season with a random walk of prices, some outages, and a cargo that is already on its way.
pub fn season(seed: u64, days: usize, lead: usize) -> Horizon {
    let mut dice = Seeded(seed);
    let mut activities = Vec::new();
    for (crude, (name, _)) in STOCKS.iter().enumerate().take(RESIDUE) {
        activities.push(Activity {
            name: format!("buy-{name}"),
            feed: None,
            besides: vec![],
            lead,
            loads: vec![],
            yields: vec![Yield::exact(crude, Q::ONE)],
        });
    }
    for (name, feed, unit, table) in RUNS {
        let mut left = STEP;
        let mut yields = Vec::new();
        for (kind, &share) in table.iter().enumerate() {
            if share == 0 {
                continue;
            }
            if share == STEP {
                yields.push(Yield::exact(RESIDUE + kind, Q::ONE));
                left = 0;
                continue;
            }
            let share = share + dice.from(-99, 99);
            left -= share;
            yields.push(Yield {
                stock: Some(RESIDUE + kind),
                low: steps(share - SPREAD),
                nominal: steps(share),
                high: steps(share + SPREAD),
            });
        }
        if left > 0 {
            yields.push(Yield {
                stock: None,
                low: steps((left - SPREAD).max(0)),
                nominal: steps(left),
                high: steps(left + SPREAD),
            });
        }
        activities.push(Activity {
            name: name.into(),
            feed: Some(feed),
            besides: vec![],
            lead: 0,
            loads: unit.map(|unit| (unit, Q::ONE)).into_iter().collect(),
            yields,
        });
    }
    for product in [GASOLINE, DIESEL, FUEL] {
        activities.push(Activity {
            name: format!("sell-{}", STOCKS[product].0),
            feed: Some(product),
            besides: vec![],
            lead: 0,
            loads: vec![],
            yields: vec![],
        });
    }
    // Hundredths of a cent for a kilogram. Residue trades at the price of fuel.
    let mut price = [4_900, 4_600, 4_200, 0, 6_400, 6_200, 3_600];
    let mut table = Vec::new();
    for t in 0..days {
        for p in &mut price {
            *p += *p * dice.from(-20, 20) / 1_000;
        }
        price[RESIDUE] = price[FUEL];
        let offer = |maximum, profit| Offer { maximum, profit };
        // An order that comes too late for the season earns nothing and is never placed.
        let mut offers: Vec<_> = (0..3).map(|i| offer(Some(2_000_000), -price[i])).collect();
        offers.extend(RUNS.map(|run| offer(None, if run.2.is_some() { -60 } else { 0 })));
        offers.extend([
            offer(Some(800_000), price[GASOLINE]),
            offer(Some(900_000), price[DIESEL]),
            offer(Some(600_000), price[FUEL]),
        ]);
        let outage = dice.from(0, 9) == 0;
        table.push(Day {
            limits: vec![1_300_000, if outage { 0 } else { 400_000 }],
            arrivals: if t < lead {
                vec![(t % 3, 500_000)]
            } else {
                vec![]
            },
            offers,
            marks: price.to_vec(),
        });
    }
    Horizon {
        context: Digest32::of("forl.opt.rc-32.season", &seed.to_le_bytes()),
        units: vec!["distillation".into(), "conversion".into()],
        stocks: STOCKS
            .map(|(name, maximum)| Stock {
                name: name.into(),
                minimum: 100_000,
                maximum,
            })
            .into(),
        activities,
        opening: STOCKS
            .map(|(_, maximum)| dice.from(200_000, maximum / 2))
            .into(),
        closing: price.to_vec(),
        overnight: false,
        days: table,
    }
}

/// The same season with yields that are known exactly.
pub fn exactly(mut horizon: Horizon) -> Horizon {
    for y in horizon.activities.iter_mut().flat_map(|a| &mut a.yields) {
        (y.low, y.high) = (y.nominal, y.nominal);
    }
    horizon
}

/// Play the season one day at a time, with the best plan for the next `look` days of prices known in advance. Every move is
/// rounded down to whole units that the plant can run, so the result is a season that can really be had.
/// Returns its cash plus closing stock, and the number of days on which no plan was found.
pub fn play(horizon: &Horizon, look: usize, pivots: u64) -> (i128, usize) {
    // The most that rounding down can move a stock in a day.
    const MARGIN: i128 = 40_000;
    let mut left = horizon.clone();
    for stock in &mut left.stocks {
        stock.minimum += MARGIN;
        stock.maximum -= MARGIN;
    }
    let (mut cash, mut idle) = (0, 0);
    for day in &horizon.days {
        let planned = plan(&left, look, pivots).unwrap();
        let moves = planned
            .plan
            .map(|(window, certificate)| window.moves(certificate.primal(), 0).unwrap());
        idle += usize::from(moves.is_none());
        let mut used = vec![0; day.limits.len()];
        for (a, activity) in horizon.activities.iter().enumerate() {
            assert_eq!(activity.lead, 0, "a played season has no delays");
            let step = if activity.feed.is_some() && !activity.yields.is_empty() {
                STEP
            } else {
                1
            };
            let amount = moves.as_ref().map_or(0, |m| m[a].floor() / step * step);
            assert!(day.offers[a].maximum.is_none_or(|most| amount <= most));
            cash += amount * day.offers[a].profit;
            if let Some(feed) = activity.feed {
                left.opening[feed] -= amount;
            }
            for &(unit, _) in &activity.loads {
                used[unit] += amount;
            }
            for y in &activity.yields {
                let made = y.nominal.mul(Q::integer(amount)).unwrap();
                assert_eq!(made.den(), 1);
                if let Some(stock) = y.stock {
                    left.opening[stock] += made.num();
                }
            }
        }
        for &(stock, amount) in &day.arrivals {
            left.opening[stock] += amount;
        }
        assert!(
            used.iter()
                .zip(&day.limits)
                .all(|(used, limit)| used <= limit)
        );
        for (stock, &held) in horizon.stocks.iter().zip(&left.opening) {
            assert!(
                (stock.minimum..=stock.maximum).contains(&held),
                "{}: {held}",
                stock.name
            );
        }
        left.days.remove(0);
    }
    let stock: i128 = left
        .opening
        .iter()
        .zip(&horizon.closing)
        .map(|(n, p)| n * p)
        .sum();
    (cash + stock, idle)
}
