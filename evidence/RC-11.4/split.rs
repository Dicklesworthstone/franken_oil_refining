//! Scratch: which decisions separate the rule from the ceiling in the weekly month. For each month, what perfect selling could have earned
//! with no more oil through the unit on any day than the rule (or the planner) ran on it. The rest of the way is running and buying.
//! The same once more in months whose prices take no steps, so that all that matters is told.
#[allow(dead_code)]
#[path = "provisional_card.rs"]
mod page;

use page::casts::money::desk::season::{self, DAY_NS, Event, Materials};
use page::casts::{Books, Cast, FG_IN_A_MG, FIRST_PRICES, Kind, Luck, Outside, WEEK, at_prices, each, outside_of, play_with_books};
use page::ceiling::{BLOCK, PIVOTS, bound, cents, problem};

const DAYS: usize = 30;

/// The weekly month without the daily steps of its prices.
fn calm(seed: u64) -> Outside {
    let told = outside_of(Kind::Weekly, &Luck::Addressed(seed), DAYS);
    let week = |day: usize| if day == DAYS { 0 } else { WEEK[day % 7] };
    let price = |day: usize| FIRST_PRICES[2] + week(day);
    let market = (0..=DAYS).map(|day| [FIRST_PRICES[0], FIRST_PRICES[1], price(day), FIRST_PRICES[3]]).collect();
    let mut outside = at_prices(&Luck::Addressed(seed), market);
    outside.secret.closed = told.secret.closed;
    outside.secret.outside.extend(told.secret.outside.into_iter().filter_map(|(at, event)| match event {
        Event::Outlook { day, barges, .. } => {
            let ahead = day as usize..=DAYS.min(day as usize + season::AHEAD);
            Some((at, Event::Outlook { day, product: ahead.map(price).collect(), barges }))
        }
        _ => None,
    }));
    assert_eq!(outside.market[0], FIRST_PRICES);
    let _ = DAY_NS;
    outside
}

/// The most that somebody could have earned who runs no more on any day than this season did.
fn sold_best(m: &Materials, month: &Outside, books: &Books) -> f64 {
    let mut horizon = problem(m, month, DAYS).unwrap();
    for (day, pair) in horizon.days.iter_mut().zip(books.midnights.windows(2)) {
        let ran: i128 = (0..2).map(|mode| pair[0].ran[mode][0] - pair[1].ran[mode][0]).sum();
        let ran = -(-ran).div_euclid(FG_IN_A_MG) + 1;
        day.limits[0] = day.limits[0].min(ran);
    }
    cents(bound(horizon, BLOCK, PIVOTS).unwrap().earned(books).unwrap())
}

fn main() {
    let args: Vec<u64> = std::env::args().skip(1).map(|text| text.parse().unwrap()).collect();
    let (from, count, workers) = (args[0], args[1], args[2] as usize);
    let m = Materials::new();
    let seeds: Vec<_> = (from..from + count).collect();
    for name in ["the weekly month", "without the steps"] {
        let rows = each(&seeds, workers, |&seed| {
            let month = if name == "the weekly month" { outside_of(Kind::Weekly, &Luck::Addressed(seed), DAYS) } else { calm(seed) };
            let of = |cast| play_with_books(&m, seed, cast, &month, DAYS).unwrap();
            let [(idle, books), (rule, ruled), (planner, planned)] = [Cast::Idle, Cast::Rule, Cast::Planner].map(of);
            let most = cents(bound(problem(&m, &month, DAYS).unwrap(), BLOCK, PIVOTS).unwrap().earned(&books).unwrap());
            [cents(idle.earned), cents(rule.earned), sold_best(&m, &month, &ruled), cents(planner.earned), sold_best(&m, &month, &planned), most]
        });
        let mean = |f: &dyn Fn(&[f64; 6]) -> f64| {
            let centre = rows.iter().map(f).sum::<f64>() / rows.len() as f64;
            let spread = (rows.iter().map(|row| (f(row) - centre).powi(2)).sum::<f64>() / (rows.len() as f64 - 1.0) / rows.len() as f64).sqrt();
            format!("{centre:.2} ± {spread:.2}")
        };
        println!("{name}, {count} months from {from}, cents a month");
        println!("  idle {}, ceiling {}", mean(&|row| row[0]), mean(&|row| row[5]));
        for (who, k) in [("rule", 1), ("planner", 3)] {
            let way = rows.iter().map(|row| row[k] - row[0]).sum::<f64>() / rows.iter().map(|row| row[5] - row[0]).sum::<f64>();
            println!("  {who}: {} ({:.1}% of the way)", mean(&|row| row[k]), 100.0 * way);
            println!("    missing by when it sold: {}", mean(&|row| row[k + 1] - row[k]));
            println!("    missing by when and how much it ran: {}", mean(&|row| row[5] - row[k + 1]));
        }
    }
}
