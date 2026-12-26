//! A month at the refinery from crude, with a manager who reads its tanks in the morning and says how it shall run.
//!
//! `refinery_month [MONTHS] [DAYS] [FIRST]` plays MONTHS (3) made-up months of DAYS (30), from month FIRST (1) on, with four simple managers, one
//! that plans ahead and one that cheats, and prints what each earned and, with a proof, what nobody could have passed (`most_usd`, `refinery_month/ahead.rs`).
//! `refinery_month play [MONTH] [DAYS]` plays month MONTH (1) with whoever reads and writes at the other end: `refinery_month/outside.rs` has the words.
//! At the end it prints what those managers earned in the same month. `refinery_month help` says how to play.
//! `refinery_month settings A B C ...` settles one hour under each setting KEROSENE/DIESEL/GASOIL in thousandths of the usual flows, 1000/950/1000 for
//! example, and prints what it makes or why the refinery refuses.
//!
//! The refinery is `crude_refinery.rs`: every hour is that example's, settled in full, with the two towers, the coker, the cracker, the gas plant, the
//! reformer, the hydrotreater, the hydrogen plant and its own fuel gas. It is at level 1: no plant has checked the whole. Ships, tanks, prices and the
//! jetty are invented, and so is every sum of money here.
#[allow(dead_code)]
#[path = "../../forl-flowsheet/examples/crude_refinery.rs"]
pub mod site;

#[path = "refinery_month/ahead.rs"]
pub mod ahead;
#[path = "refinery_month/hours.rs"]
pub mod hours;
#[path = "refinery_month/managers.rs"]
pub mod managers;
#[path = "refinery_month/outside.rs"]
pub mod outside;
#[path = "refinery_month/plant.rs"]
pub mod plant;

use ahead::Ceiling;
use hours::Works;
use managers::{MENU, Manager, Played, play_as};
use outside::{help, play_outside, quoted, setting, told};
use plant::{DAYS, Outside};
use std::io::Write;
use std::time::{Duration, Instant};

/// One line to whoever listens. Nobody has to listen to the end.
fn say(line: &str) -> Result<(), String> {
    writeln!(std::io::stdout(), "{line}").map_err(|error| error.to_string())
}

fn result(
    month: u64,
    manager: &str,
    played: &Played,
    ceiling: &Ceiling<'_>,
) -> Result<String, String> {
    let dollars = |cents: i128| cents / 100;
    // A ceiling is told in whole dollars that nobody passed either.
    let most = -(-ceiling.over(played)?.most).div_euclid(100);
    Ok([
        format!("{{\"month\":{month},\"manager\":{}", quoted(manager)),
        format!("\"earned_usd\":{}", dollars(played.earned())),
        format!("\"most_usd\":{most}"),
        format!("\"sales_usd\":{}", dollars(played.sales)),
        format!("\"crude_usd\":{}", dollars(played.crude)),
        format!("\"stocks_usd\":{}", dollars(played.stocks)),
        format!("\"hours\":{}", played.hours),
        format!("\"changes\":{}", played.changes),
        format!("\"least_power_left_mw\":{:.3}", played.least_left_w / 1e6),
        format!("\"missing_nmol\":{}", played.missing),
        format!("\"missing_j\":{}", played.missing_j),
        format!("\"refused\":{}", played.refused.len()),
        format!("\"world\":\"{}\"}}", played.world),
    ]
    .join(","))
}

/// FORL's own managers in one month. `took` gathers the time of each.
fn own(
    works: &Works,
    month: u64,
    outside: &Outside,
    ceiling: &Ceiling<'_>,
    took: &mut [Duration],
) -> Result<(), String> {
    for (manager, took) in Manager::ALL.into_iter().zip(took) {
        let start = Instant::now();
        let played = play_as(works, outside, manager)?;
        *took += start.elapsed();
        say(&result(month, manager.name(), &played, ceiling)?)?;
    }
    Ok(())
}

#[allow(dead_code)]
fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |place: usize, usual: u64| {
        args.get(place).map_or(Ok(usual), |text| {
            text.parse().map_err(|error| format!("{text}: {error}"))
        })
    };
    if let Some("help" | "--help" | "-h") = args.first().map(String::as_str) {
        return say(&format!("refinery_month play [MONTH] [DAYS]\n\n{}", help()));
    }
    let works = Works::new()?;
    match args.first().map(String::as_str) {
        Some("settings") => {
            let asked = args[1..]
                .iter()
                .map(|text| setting(text))
                .collect::<Result<Vec<_>, _>>()?;
            works.prepare(&asked);
            for setting in asked {
                let hour = works.at(setting);
                say(&told(
                    &works,
                    setting,
                    hour.as_deref().map_err(|why| &**why),
                ))?;
            }
        }
        Some("play") => {
            let (month, days) = (number(1, 1)?, number(2, DAYS as u64)?);
            let outside = Outside::new(month, days as usize);
            // Beside the lines that the player reads.
            eprintln!("{}\n", help());
            let played =
                play_outside(&works, &outside, std::io::stdin().lock(), std::io::stdout())?;
            works.prepare(&MENU);
            let ceiling = Ceiling::new(&works, &MENU, &outside)?;
            say(&result(month, "you", &played, &ceiling)?)?;
            let mut took = [Duration::ZERO; Manager::ALL.len()];
            own(&works, month, &outside, &ceiling, &mut took)?;
            // Whoever plays reads JSON to the end.
            return say("{\"lane\":\"synthetic\",\"gate_eligible\":false}");
        }
        _ => {
            let (months, days, first) = (number(0, 3)?, number(1, DAYS as u64)?, number(2, 1)?);
            let start = Instant::now();
            works.prepare(&MENU);
            eprintln!(
                "{} settings of the refinery settled in {:.1} s",
                MENU.len(),
                start.elapsed().as_secs_f64()
            );
            let (mut proving, mut took) = (Duration::ZERO, [Duration::ZERO; Manager::ALL.len()]);
            for month in first..first + months {
                let outside = Outside::new(month, days as usize);
                let start = Instant::now();
                let ceiling = Ceiling::new(&works, &MENU, &outside)?;
                proving += start.elapsed();
                own(&works, month, &outside, &ceiling, &mut took)?;
            }
            let each = |all: Duration| 1000.0 * all.as_secs_f64() / months.max(1) as f64;
            eprintln!(
                "a ceiling took {:.0} ms, and a month that is played by",
                each(proving)
            );
            for (manager, took) in Manager::ALL.into_iter().zip(took) {
                eprintln!("  {}: {:.0} ms", manager.name(), each(took));
            }
        }
    }
    say("lane=synthetic gate_eligible=false")
}
