//! How long a horizon the exact solver can handle, and how tight a season's ceiling is (RC-32).
//!
//! `horizon windows SEEDS` solves 5, 7 and 10 days of each generated season with both kinds of yield.
//! `horizon season SEEDS`  bounds 30 days with blocks of five, and plays the same 30 days with a five-day plan that knows
//!                         the prices in advance.
//!
//! One JSON row for each solve or season, then a table. The plant, its yields and its prices are made up, so the times and
//! the overflows mean something and the money does not.

#[path = "../tests/rc_32_horizon/plant.rs"]
mod plant;

use forl_opt::horizon::{Failure, ceiling, cut_prices, solve};
use forl_opt::{SolveError, table};
use forl_plan::horizon::Yields;
use plant::{play, season};
use std::time::Instant;

const PIVOTS: u64 = 100_000;

fn main() {
    let words: Vec<_> = std::env::args().skip(1).collect();
    let seeds = words.get(1).and_then(|n| n.parse().ok()).unwrap_or(200);
    match words.first().map(String::as_str) {
        Some("windows") => windows(seeds),
        Some("season") => seasons(seeds),
        _ => eprintln!("usage: horizon windows|season [SEEDS]"),
    }
}

/// The value below which `share` percent of the sorted values lie.
fn at(sorted: &[f64], share: usize) -> f64 {
    sorted
        .get((sorted.len() * share / 100).min(sorted.len().saturating_sub(1)))
        .copied()
        .unwrap_or(f64::NAN)
}

fn windows(seeds: u64) {
    let mut lines = Vec::new();
    for (kind, yields) in [("planner", Yields::PLANNER), ("ceiling", Yields::CEILING)] {
        for days in [5, 7, 10] {
            let (mut times, mut overflows, mut size) = (Vec::new(), 0, (0, 0));
            for seed in 0..seeds {
                let horizon = season(seed, days, 0);
                let window = horizon
                    .compile(0..days, None, &horizon.closing, yields)
                    .unwrap();
                let start = Instant::now();
                let (attempt, certificate) = solve(&window, PIVOTS);
                let ms = start.elapsed().as_secs_f64() * 1e3;
                let overflow = matches!(
                    attempt.failed,
                    Some(Failure::Solver(SolveError::Arithmetic(_)))
                );
                let bound = certificate
                    .and_then(|c| c.upper())
                    .map(|bound| bound.ceil());
                assert!(overflow || bound.is_some(), "{attempt:?}");
                size = (attempt.columns, attempt.rows);
                println!(
                    r#"{{"kind":"window","yields":"{kind}","seed":{seed},"days":{days},"columns":{},"rows":{},"cells":{},"pivots":{},"ms":{ms:.3},"overflow":{overflow},"bound":{}}}"#,
                    attempt.columns,
                    attempt.rows,
                    table(window.problem()).2.unwrap(),
                    attempt.pivots,
                    bound.map_or("null".into(), |bound| bound.to_string()),
                );
                if overflow {
                    overflows += 1;
                } else {
                    times.push(ms);
                }
            }
            times.sort_by(f64::total_cmp);
            lines.push(format!(
                "| {kind} | {days} | {} | {} | {:.1} | {:.1} | {overflows} of {seeds} |",
                size.0,
                size.1,
                at(&times, 50),
                at(&times, 95),
            ));
        }
    }
    println!("| Yields | Days | Columns | Rows | Median, ms | 95th percentile | Overflows |");
    println!("|---|---|---|---|---|---|---|");
    println!("{}", lines.join("\n"));
}

fn seasons(seeds: u64) {
    let (mut times, mut gaps, mut cut_gaps) = (Vec::new(), Vec::new(), Vec::new());
    let (mut split, mut idle_days) = (0, 0);
    for seed in 0..seeds {
        let horizon = season(seed, 30, 0);
        let start = Instant::now();
        let prices = |cut| cut_prices(&horizon, cut, PIVOTS);
        let bounded = ceiling(&horizon, 5, PIVOTS, Yields::CEILING, prices).unwrap();
        let seconds = start.elapsed().as_secs_f64();
        // With the yields that the plant really has, what is left of the gap comes from the cuts and the short plans.
        let known = ceiling(&horizon, 5, PIVOTS, Yields::PLANNER, prices).unwrap();
        let (played, idle) = play(&horizon, 5, PIVOTS);
        // Both count the opening stock. What was earned leaves it out, at its market price on the first day.
        let opening: i128 = horizon
            .opening
            .iter()
            .zip(horizon.marks(0))
            .map(|(held, price)| held * price)
            .sum();
        assert!(played <= bounded.bound && played > opening, "seed {seed}");
        let above = |bound: i128| (bound - played) as f64 / (played - opening) as f64 * 100.0;
        let (gap, cut_gap) = (above(bounded.bound), above(known.bound));
        println!(
            r#"{{"kind":"season","seed":{seed},"days":30,"blocks":{},"split":{},"seconds":{seconds:.3},"opening":{opening},"bound":{},"played":{played},"idle_days":{idle},"gap_pct":{gap:.2},"known_yields_gap_pct":{cut_gap:.2}}}"#,
            bounded.blocks.len(),
            bounded.split.len(),
            bounded.bound,
        );
        split += bounded.split.len();
        idle_days += idle;
        times.push(seconds);
        gaps.push(gap);
        cut_gaps.push(cut_gap);
    }
    times.sort_by(f64::total_cmp);
    gaps.sort_by(f64::total_cmp);
    cut_gaps.sort_by(f64::total_cmp);
    println!(
        "| Seasons | Ceiling, median s | Slowest | Above the played season, median | Widest | The same with known yields | Blocks split | Days without a plan |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    println!(
        "| {seeds} | {:.2} | {:.2} | {:.1}% | {:.1}% | {:.1}% | {split} | {idle_days} |",
        at(&times, 50),
        at(&times, 100),
        at(&gaps, 50),
        at(&gaps, 100),
        at(&cut_gaps, 50),
    );
}
