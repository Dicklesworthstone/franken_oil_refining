//! A month at the refinery from crude, with a manager who reads its tanks in the morning and says how it shall run.
//!
//! `refinery_month [MONTHS] [DAYS] [FIRST]` plays MONTHS (3) made-up months of DAYS (30), from month FIRST (1) on, with four simple managers, one
//! that plans ahead and one that cheats, and prints what each earned and, with a proof, what nobody could have passed (`most_usd`, `ahead.rs`).
//! With `times` after the three numbers it also says on the error stream how long that took.
//! `refinery_month play [MONTH] [DAYS] [alone|ceiling]` plays month MONTH (1) with whoever reads and writes at the other end: `outside.rs` has the
//! words. At the end it prints what those managers earned in the same month, unless `alone` stands behind DAYS, or `ceiling` for the proof without them.
//! `refinery_month managers MONTH DAYS NAME...` plays the month with these managers and prints what each earned, without a ceiling, so that several programs
//! can share the work. `refinery_month help` says how to play,
//! and `refinery_month help enter` (or `sealed help enter`) what a program in a set has to know.
//! `refinery_month sealed [MONTHS] [DAYS] [FIRST]` and `refinery_month sealed play [MONTH] [DAYS]` do the same with a catalyst in the hydrotreater that
//! only the refinery knows (`truth.rs`), and `refinery_month sealed check SECRET` draws a catalyst again when its secret is told.
//! `refinery_month enter MONTHS DAYS [SECRET] -- PROGRAM [ARGUMENTS]` (or `sealed enter`) lets a program play a set of months that is fixed before it begins,
//! and says how much more or less than a rival it earned, and how sure that is: `entrant.rs`.
//! `refinery_month closes [MONTHS] [DAYS] [FIRST]` (or `sealed closes`) says for each month what the planner had expected to earn on the first morning, what it
//! did earn, and how much of the difference prices, yields, amounts and days made: `closes.rs`.
//! With `books` after the three numbers it also prints the trades and runs behind each line.
//! `refinery_month books [MONTHS] [DAYS] [FIRST] [entries]` (or `sealed books`) journals every ship, run and sale of a planned month once, in cents and
//! femtograms, and closes the books beside what the month says: `ledger.rs`. With `entries` it prints each one with its legs.
//! `refinery_month air [MONTHS] [DAYS] [FIRST]` (or `sealed air`) says how much carbon dioxide and sulfur dioxide each chimney gave off in a planned month:
//! `air.rs`.
//! `refinery_month rins [MONTHS] [DAYS] [FIRST] [YEAR]` (or `sealed rins`) says what the gasoline of a planned month owes under the renewable fuel law of the
//! United States for YEAR (2026), and what that costs: `rins.rs`.
//! `refinery_month certify [MONTHS] [DAYS] [FIRST] [LAB]` (or `sealed certify`) sends the diesel of a planned month through tanks that hold a day of it, and that
//! are sampled when they are full and released LAB (24) hours later. It says how many tanks that takes, which sales wait, and how much sulfur the limit still
//! allowed: `certify.rs`. Each cargo has a ticket, and its last line says what the tickets and the books that follow them add up to: `tickets.rs`.
//! `refinery_month marks [MONTHS] [DAYS] [FIRST]` empties the tanks on the mornings after each month and says how much the rule for its last day had counted that
//! nobody paid, and how much an older rule had: `marks.rs`.
//! `refinery_month history [FIRST] [LAST] [A B C ...]` says what the refinery would have earned at the prices that American refiners got and paid from year FIRST
//! (1983) to LAST (2022), at the planner's settings and at A B C, and what changing the setting with the prices was worth: `history.rs`.
//! `refinery_month wide [MONTHS] [DAYS] [FIRST]` lets the planner play each month twice, with its menu of eight settings and with every setting that was worked
//! out, such as those of a file behind `--hours`, and says what the longer list was worth: `wide.rs`.
//! `refinery_month crude [MONTH] [DAY] [HOURS]` says what a parcel of a heavier crude may cost that lands on day DAY (3, from 0) of month MONTH (1) and
//! would last the refinery HOURS (60) if it ran on nothing else: `crude.rs`. `refinery_month crude trial [PARCELS] [SEED] [FIRST] [LAST]`
//! draws PARCELS (3) cargos that are not what their papers say, and tells how many of those from FIRST to LAST (all) the range holds: `cargo.rs`.
//! `refinery_month tanks [MONTHS] [DAYS] [FIRST] [HOURS]` lets the planner play each month again with each tank larger by what the usual refinery makes
//! in so many HOURS (48), and with a faster jetty, and says what that was worth: `tanks.rs`.
//! `refinery_month wakes [MONTHS] [DAYS] [FIRST]` lets the planner play each month again while it looks up from its plan only every other morning, once a week,
//! or when something has happened, and says what that cost: `wakes.rs`.
//! `refinery_month casts [MONTHS] [DAYS] [FIRST]` plays each month with the five players that the plan measures every other one against, puts all of them
//! under one certificate, and says how much there is between the reference planner and one that knows everything: `casts.rs`.
//! `refinery_month foils [MONTHS] [DAYS] [FIRST]` plays each month with a cheat that sells its tanks empty before the close, and says whether the month's score
//! catches it: `foils.rs`.
//! `refinery_month [--hours FILE] --tanks gasoline=168,jetty=90 ...` begins any of these at a refinery whose tanks hold, and whose jetty loads in a day, what the
//! usual refinery makes in so many hours. The rules in words name the usual sizes, and the first line of a month names those that it has.
//! `refinery_month hunt [LOOKS] [SEED] [DAYS]` looks for holes in the rules: `hunt.rs`.
//! `refinery_month proof [MONTHS] [DAYS] [FIRST]` (or `sealed proof`) prints a planned month for somebody who does not trust FORL: `proof.rs`.
//! `refinery_month keep [A B C ...]` prints the settled hours of the planner's menu and of these settings, and `refinery_month --hours FILE ...` begins any of the
//! others from such a file, in a second and without settling any hour: `kept.rs`. Only a sealed month needs the refinery itself.
//! `refinery_month settings A B C ...` settles one hour under each setting KEROSENE/DIESEL/GASOIL in thousandths of the usual flows, 1000/950/1000 for
//! example, and prints what it makes or why the refinery refuses.
//!
//! The refinery is `crude_refinery.rs`: every hour is that example's, settled in full, with the two towers, the coker, the cracker, the gas plant, the
//! reformer, the hydrotreater, the hydrogen plant and its own fuel gas. It is at level 1: no plant has checked the whole. Ships, tanks, prices and the
//! jetty are invented, and so is every sum of money here but those of `history`, which are real prices at a made-up refinery.
pub use forl_archetype::site;

pub mod ahead;
pub mod air;
pub mod cargo;
pub mod casts;
pub mod certify;
pub mod closes;
pub mod crude;
pub mod entrant;
pub mod foils;
pub mod history;
pub mod hours;
pub mod hunt;
pub mod ledger;
pub mod luck;
pub mod managers;
pub mod marks;
pub mod orders;
pub mod outside;
pub mod plant;
pub mod proof;
pub mod rests;
pub mod rins;
pub mod tanks;
pub mod tickets;
pub mod truth;
pub mod wakes;
pub mod wide;

use ahead::{Ceiling, suited};
use entrant::{MINUTES_A_DAY, Set, at_once, enter};
use hours::{OPENS_AT, Setting, Works};
use managers::{MENU, Manager, Played, play_as};
use outside::{help, play_outside, quoted, sealed_help, setting, sleep_outside, told};
use plant::{DAYS, Outside};
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::Write;
use std::ops::Range;
use std::time::{Duration, Instant};
use truth::Hidden;

/// The rules call the program by the name of the example that it was first. Whoever starts it under another name reads that one.
fn named(name: &str, text: &str) -> String {
    text.replace("refinery_month", name)
}

/// One line to whoever listens. Nobody has to listen to the end.
fn say(line: &str) -> Result<(), String> {
    writeln!(std::io::stdout(), "{line}").map_err(|error| error.to_string())
}

fn result(
    month: u64,
    manager: &str,
    played: &Played,
    ceiling: Option<&Ceiling<'_>>,
) -> Result<String, String> {
    let dollars = |cents: i128| cents / 100;
    let most = match ceiling {
        Some(ceiling) => {
            // A ceiling is told in whole dollars that nobody passed either.
            let most = -(-ceiling.over(played)?.most).div_euclid(100);
            format!("\"most_usd\":{most},")
        }
        None => String::new(),
    };
    Ok([
        format!("{{\"month\":{month},\"manager\":{}", quoted(manager)),
        format!("\"earned_usd\":{}", dollars(played.earned())),
        format!("{most}\"sales_usd\":{}", dollars(played.sales)),
        format!("\"crude_usd\":{}", dollars(played.crude)),
        format!("\"stocks_usd\":{}", dollars(played.stocks)),
        format!("\"wear_usd\":{}", dollars(played.wear)),
        format!("\"held_usd\":{}", dollars(played.kept.held)),
        format!("\"luck_usd\":{}", dollars(played.kept.luck)),
        format!("\"hours\":{}", played.hours),
        format!("\"changes\":{}", played.changes),
        format!("\"least_power_left_mw\":{:.3}", played.least_left_w / 1e6),
        format!("\"missing_nmol\":{}", played.missing),
        format!("\"missing_j\":{}", played.missing_j),
        format!("\"refused\":{}", played.refused.len()),
        format!("\"unplanned\":{}", played.unplanned),
        format!("\"world\":\"{}\"}}", played.world),
    ]
    .join(","))
}

/// What FORL's own managers earned in one month, a line for each. `took` gathers the time of each.
fn own(
    [book, works]: [&Works; 2],
    managers: &[Manager],
    month: u64,
    outside: &Outside,
    ceiling: Option<&Ceiling<'_>>,
    took: &mut [Duration],
) -> Result<Vec<String>, String> {
    let each = managers.iter().zip(took).map(|(&manager, took)| {
        let start = Instant::now();
        let played = play_as(book, works, outside, manager)?;
        *took += start.elapsed();
        result(month, manager.name(), &played, ceiling)
    });
    each.collect()
}

/// What was hidden in a month.
fn revealed(month: u64, secret: u64) -> String {
    let hidden = Hidden::new(secret);
    format!(
        "{{\"month\":{month},\"secret\":\"{secret}\",\"catalyst\":{:.4},\"commitment\":\"{}\"}}",
        hidden.activity(),
        hidden.commitment()
    )
}

/// Months with a sealed catalyst each. The number of the month is its secret, so that anybody can play them again. Months with the same catalyst share
/// their settled hours.
fn sealed_months(book: &Works, months: Range<u64>, days: usize) -> Result<(), String> {
    let mut alike = BTreeMap::<u64, Vec<u64>>::new();
    for month in months {
        let catalyst = Hidden::new(month).activity().to_bits();
        alike.entry(catalyst).or_default().push(month);
    }
    let play = |months: &[u64]| -> Result<Vec<(u64, Vec<String>)>, String> {
        let works = Hidden::new(months[0]).works(book);
        let menu = suited(book, &works, &MENU);
        let each = months.iter().map(|&month| {
            let outside = Outside::new(month, days);
            let ceiling = Ceiling::new(&works, &menu, &outside)?;
            let took = &mut [Duration::ZERO; Manager::SEALED.len()];
            let mut lines = vec![revealed(month, month)];
            let both = [book, &works];
            lines.extend(own(
                both,
                &Manager::SEALED,
                month,
                &outside,
                Some(&ceiling),
                took,
            )?);
            Ok((month, lines))
        });
        each.collect()
    };
    let all = std::thread::scope(|scope| {
        let threads: Vec<_> = alike
            .values()
            .map(|months| scope.spawn(|| play(months)))
            .collect();
        let ended = threads
            .into_iter()
            .map(|thread| thread.join().expect("a month that ends"));
        ended.collect::<Result<Vec<_>, _>>()
    })?;
    let mut all = all.concat();
    all.sort();
    all.iter()
        .flat_map(|(_, lines)| lines)
        .try_for_each(|line| say(line))
}

/// The program `name` with these words behind it. It reads the file behind `--hours` and standard input, writes to standard output as it goes, and starts
/// the player that `enter` names.
pub fn call(name: &str, args: Vec<String>) -> Result<(), String> {
    call_on(name, args, None)
}

/// The same. If there is a `screen`, the lines of `play` go there, and whoever brought it says the rules.
pub fn call_on(
    name: &str,
    mut args: Vec<String>,
    screen: Option<&mut dyn Write>,
) -> Result<(), String> {
    let mut option = |name: &str| -> Result<Option<String>, String> {
        if args.first().is_none_or(|word| word != name) {
            return Ok(None);
        }
        let rest = args.split_off(2.min(args.len()));
        let value = args.pop().filter(|_| args.len() == 1);
        args = rest;
        value
            .map(Some)
            .ok_or(format!("{name} needs a word behind it"))
    };
    let file = option("--hours")?;
    let size = option("--tanks")?.map(|words| tanks::size(&words));
    let size = size.transpose()?.unwrap_or(plant::Size::USUAL);
    let text =
        file.map(|file| std::fs::read_to_string(&file).map_err(|error| format!("{file}: {error}")));
    let text = text.transpose()?;
    run(name, args, screen, || {
        let works = text.map_or_else(Works::new, |text| Works::kept(&text))?;
        Ok(match size == works.size {
            true => works,
            false => works.with_size(size),
        })
    })
}

/// The program, at a refinery that is asked for when there is something to play.
pub fn run(
    name: &str,
    mut args: Vec<String>,
    screen: Option<&mut dyn Write>,
    refinery: impl FnOnce() -> Result<Works, String>,
) -> Result<(), String> {
    let sealed = args.first().is_some_and(|word| word == "sealed");
    if sealed {
        args.remove(0);
    }
    let number = |place: usize, usual: u64| {
        args.get(place).map_or(Ok(usual), |text| {
            text.parse().map_err(|_| match place {
                0 => format!("there is no `{text}`"),
                _ => format!("{text} is no whole number"),
            })
        })
    };
    let length = |place: usize| -> Result<u64, String> {
        match number(place, DAYS as u64)? {
            0 => Err("a month has at least one day".into()),
            days => Ok(days),
        }
    };
    if let Some("help" | "--help" | "-h") = args.first().map(String::as_str) {
        if args.get(1).is_some_and(|word| word == "enter") {
            return say(&named(name, &entrant::rules(sealed)));
        }
        let told = format!(
            "refinery_month play [MONTH] [DAYS] [alone|ceiling]\nrefinery_month managers MONTH DAYS NAME...\nrefinery_month sealed play [MONTH] [DAYS]\nrefinery_month enter MONTHS DAYS [SECRET] -- PROGRAM [ARGUMENTS]\n\
             refinery_month sealed enter MONTHS DAYS [SECRET] -- PROGRAM [ARGUMENTS]\n\n{}\n\n{}\n\n{}",
            help(),
            sealed_help(),
            entrant::help()
        );
        return say(&named(name, &told));
    }
    if let (true, Some("check")) = (sealed, args.first().map(String::as_str)) {
        let secret = number(1, 0)?;
        return say(&revealed(0, secret));
    }
    let works = refinery()?;
    if sealed && !works.settles() {
        return Err("a sealed month settles its own hours, so it needs the refinery".into());
    }
    match args.first().map(String::as_str) {
        Some("keep") => {
            let asked = args[1..].iter().map(|text| setting(text));
            let asked = asked.collect::<Result<Vec<_>, _>>()?;
            works.prepare(&[&MENU[..], &asked].concat());
            let text = works.keep()?;
            return say(text.trim_end());
        }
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
        Some("closes") => {
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            works.prepare(&MENU);
            for month in first..first + months {
                let real = sealed.then(|| Hidden::new(month).works(&works));
                let runs = real.as_ref().unwrap_or(&works);
                let outside = Outside::new(month, days as usize);
                // With the book's own catalyst there is nothing to learn.
                let managers = [Manager::Plans, Manager::Learns];
                for &manager in &managers[..1 + usize::from(sealed)] {
                    let closed = closes::close(&works, runs, &outside, manager)?;
                    say(&closes::told(month, manager, &closed))?;
                    if args.get(4).is_some_and(|word| word == "books") {
                        for line in closes::books(month, manager, &closed) {
                            say(&line)?;
                        }
                    }
                }
            }
        }
        Some("books") => {
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            works.prepare(&MENU);
            let manager = if sealed {
                Manager::Learns
            } else {
                Manager::Plans
            };
            for month in first..first + months {
                let real = sealed.then(|| Hidden::new(month).works(&works));
                let runs = real.as_ref().unwrap_or(&works);
                let outside = Outside::new(month, days as usize);
                let played = play_as(&works, runs, &outside, manager)?;
                let books = ledger::journal(runs, &outside, &played)?;
                say(&ledger::told(month, manager.name(), &books, &played))?;
                if args.get(4).is_some_and(|word| word == "entries") {
                    for line in ledger::entries(month, &books) {
                        say(&line)?;
                    }
                }
            }
        }
        Some("air") => {
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            works.prepare(&MENU);
            let manager = if sealed {
                Manager::Learns
            } else {
                Manager::Plans
            };
            for month in first..first + months {
                let real = sealed.then(|| Hidden::new(month).works(&works));
                let runs = real.as_ref().unwrap_or(&works);
                let outside = Outside::new(month, days as usize);
                let played = play_as(&works, runs, &outside, manager)?;
                let up = air::month(runs, &played, days as usize)?;
                for line in air::told(month, manager.name(), runs, &played, &up)? {
                    say(&line)?;
                }
            }
        }
        Some("rins") => {
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            let law = rins::law(number(4, 2026)?)?;
            works.prepare(&MENU);
            let manager = if sealed {
                Manager::Learns
            } else {
                Manager::Plans
            };
            for month in first..first + months {
                let real = sealed.then(|| Hidden::new(month).works(&works));
                let runs = real.as_ref().unwrap_or(&works);
                let outside = Outside::new(month, days as usize);
                let played = play_as(&works, runs, &outside, manager)?;
                let owed = rins::month(runs, &played, &law)?;
                say(&rins::told(month, manager.name(), &law, &owed))?;
            }
        }
        Some("certify") => {
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            let lab = number(4, 24)?.try_into().map_err(|_| "a shorter wait")?;
            works.prepare(&MENU);
            let manager = if sealed {
                Manager::Learns
            } else {
                Manager::Plans
            };
            for month in first..first + months {
                let real = sealed.then(|| Hidden::new(month).works(&works));
                let runs = real.as_ref().unwrap_or(&works);
                let outside = Outside::new(month, days as usize);
                let played = play_as(&works, runs, &outside, manager)?;
                let [certified, at_once] =
                    [lab, 0].map(|lab| certify::needed(runs, &played, &outside, lab));
                let (certified, name) = (certified?, manager.name());
                for line in certify::told(month, name, lab, &certified, &at_once?) {
                    say(&line)?;
                }
                say(&tickets::told(month, name, &certified))?;
            }
        }
        Some("marks") => {
            if sealed {
                return Err(
                    "the end of a month is judged on the refinery that everybody knows".into(),
                );
            }
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            works.prepare(&MENU);
            let left = at_once(months as usize, |month| {
                marks::left(&works, &MENU, first + month as u64, days as usize)
            })?;
            for (month, left) in (first..).zip(&left) {
                say(&marks::told(month, left))?;
            }
            for line in marks::mean(&left) {
                say(&line)?;
            }
        }
        Some("wide") => {
            if sealed {
                return Err("the long list is of the refinery that everybody knows".into());
            }
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            works.prepare(&MENU);
            let list = wide::list(&works, &MENU);
            let wide = at_once(months as usize, |month| {
                wide::wide(&works, &MENU, &list, first + month as u64, days as usize)
            })?;
            for month in &wide {
                say(&wide::told(month))?;
            }
            if let Some(line) = wide::mean(&wide, MENU.len(), list.len()) {
                say(&line)?;
            }
        }
        Some("tanks") => {
            if sealed {
                return Err("tanks are built at the refinery that everybody knows".into());
            }
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            let hours = u32::try_from(number(4, 48)?).map_err(|error| error.to_string())?;
            works.prepare(&MENU);
            let sites = tanks::sites(&works, hours);
            let plays = at_once(months as usize, |month| {
                tanks::month(&sites, &MENU, first + month as u64, days as usize)
            })?;
            for line in tanks::told(&works, &sites, &plays, first, days) {
                say(&line)?;
            }
        }
        Some("wakes") => {
            if sealed {
                return Err("this planner takes the book's catalyst for the real one".into());
            }
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            works.prepare(&MENU);
            let habits = wakes::habits();
            let plays = at_once(months as usize, |month| {
                wakes::month(&works, &MENU, &habits, first + month as u64, days as usize)
            })?;
            for line in wakes::told(&habits, &plays, first, days) {
                say(&line)?;
            }
        }
        Some("casts") => {
            if sealed {
                return Err("these players take the book's catalyst for the real one".into());
            }
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            works.prepare(&MENU);
            let played = at_once(months as usize, |month| {
                casts::month(&works, &MENU, first + month as u64, days as usize)
            })?;
            for line in casts::told(&played, first, days)? {
                say(&line)?;
            }
        }
        Some("foils") => {
            if sealed {
                return Err("these players take the book's catalyst for the real one".into());
            }
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            works.prepare(&MENU);
            let played = at_once(months as usize, |month| {
                foils::month(&works, &MENU, first + month as u64, days as usize)
            })?;
            for line in foils::told(&played, first, days) {
                say(&line)?;
            }
        }
        Some("history") => {
            if sealed {
                return Err("the past is told of the refinery that everybody knows".into());
            }
            let year = |place: usize| -> Result<u16, String> {
                let year = number(place, history::YEARS[place - 1].into())?;
                u16::try_from(year).map_err(|error| format!("{year}: {error}"))
            };
            let past = history::months(year(1)?, year(2)?)?;
            let beside = args.iter().skip(3).map(|text| setting(text));
            works.prepare(&[&MENU[..], &beside.collect::<Result<Vec<_>, _>>()?].concat());
            let yields: Vec<_> = works
                .known()
                .iter()
                .map(|(setting, hour)| history::Yields::new(&works, *setting, hour))
                .collect();
            for line in history::told(&yields, &past)? {
                say(&line)?;
            }
        }
        Some("crude") => {
            if sealed {
                return Err("a parcel is priced on the refinery that everybody knows".into());
            }
            let lines = if args.get(1).is_some_and(|word| word == "trial") {
                let parcels = number(2, 3)?;
                let judged = [number(4, 1)?, number(5, parcels)?].map(|number| number as usize);
                cargo::trial(&works, parcels as usize, number(3, 1)?, judged)?
            } else {
                let lands = [number(2, 3)?, number(3, 60)?].map(|number| number as usize);
                cargo::month(&works, number(1, 1)?, lands)?
            };
            for line in lines {
                say(&line)?;
            }
        }
        Some("hunt") => {
            if sealed {
                return Err("the search plays the refinery that everybody knows".into());
            }
            let hunt = hunt::Hunt {
                looks: number(1, 300)?.max(10) as usize,
                seed: number(2, 1)?,
                days: length(3)? as usize,
                months: [100, 2000, 2000],
            };
            // Kept hours do not know the edges, and there every one of them would only be refused.
            works.prepare(&[&MENU[..], &hunt::EDGES].concat());
            let runs = hunt::EDGES.iter().filter(|edge| works.at(**edge).is_ok());
            let runs = runs.count();
            let (orders, broken) = hunt::orders(&works, &MENU, &hunt::EDGES, &hunt)?;
            for rule in &broken {
                say(&rule.told())?;
            }
            say(&format!(
                "{{\"hunter\":\"sends anything\",\"months\":{},\"orders\":{orders},\"edges_that_run\":{runs},\"rules_broken\":{}}}",
                hunt.months[2],
                broken.len()
            ))?;
            for end in hunt::ends(&works, &MENU, &hunt)? {
                say(&end.told(&hunt))?;
            }
        }
        Some("proof") => {
            let (months, days, first) = (number(1, 3)?, length(2)?, number(3, 1)?);
            works.prepare(&MENU);
            let manager = if sealed {
                Manager::Learns
            } else {
                Manager::Plans
            };
            for month in first..first + months {
                let real = sealed.then(|| Hidden::new(month).works(&works));
                let runs = real.as_ref().unwrap_or(&works);
                let menu = suited(&works, runs, &MENU);
                let outside = Outside::new(month, days as usize);
                let ceiling = Ceiling::new(runs, &menu, &outside)?;
                let played = play_as(&works, runs, &outside, manager)?;
                say(&proof::told(
                    month,
                    manager.name(),
                    runs,
                    &outside,
                    &ceiling,
                    &played,
                )?)?;
            }
        }
        Some("enter") => {
            let dashes = args.iter().position(|word| word == "--");
            let dashes = dashes.ok_or("the program to play stands behind --")?;
            let words = &args[1..dashes];
            let number = |place: usize| {
                let text = words
                    .get(place)
                    .ok_or("enter MONTHS DAYS [SECRET] -- PROGRAM")?;
                text.parse::<u64>()
                    .map_err(|error| format!("{text}: {error}"))
            };
            let secret = match words.len() {
                3 => number(2)?,
                // Nobody's before the end.
                _ => RandomState::new().build_hasher().finish(),
            };
            let days = number(1)?;
            if days == 0 {
                return Err("a month has at least one day".into());
            }
            let set = Set {
                sealed,
                months: number(0)? as usize,
                days: days as usize,
                secret,
                patience: Duration::from_secs(60 * MINUTES_A_DAY).saturating_mul(days as u32),
            };
            works.prepare(&MENU);
            if sealed {
                works.prepare(&[Setting::USUAL.heated(OPENS_AT)]);
            }
            enter(&works, set, &args[dashes + 1..], &mut say)?;
            return say("{\"lane\":\"synthetic\",\"gate_eligible\":false}");
        }
        Some("managers") if !sealed => {
            let (month, days) = (number(1, 1)?, length(2)?);
            let named = |name: &String| {
                let mut all = Manager::ALL.into_iter();
                all.find(|manager| manager.name() == name)
                    .ok_or_else(|| format!("nobody here is called {name}"))
            };
            let managers = args.get(3..).unwrap_or_default().iter().map(named);
            let managers = managers.collect::<Result<Vec<_>, _>>()?;
            let outside = Outside::new(month, days as usize);
            works.prepare(&MENU);
            let mut took = vec![Duration::ZERO; managers.len()];
            let both = [&works, &works];
            for line in own(both, &managers, month, &outside, None, &mut took)? {
                say(&line)?;
            }
            return say("{\"lane\":\"synthetic\",\"gate_eligible\":false}");
        }
        Some("orders") if args.get(1).is_some_and(|word| word == "trial") => {
            let (months, days, first) = (number(2, 3)?, length(3)?, number(4, 1)?);
            works.prepare(&MENU);
            let rests = rests::rests();
            let plays = at_once(months as usize, |month| {
                rests::month(&works, &MENU, &rests, first + month as u64, days as usize)
            })?;
            let habits: Vec<_> = rests.into_iter().map(|rests| rests.habit).collect();
            for line in wakes::told(&habits, &plays, first, days) {
                say(&line)?;
            }
        }
        Some("orders") => {
            let (month, days) = (number(1, 1)?, length(2)?);
            if sealed {
                return Err("a sealed month knows no standing orders yet".into());
            }
            let outside = Outside::new(month, days as usize);
            // Beside the lines that the player reads.
            eprintln!("{}\n\n{}\n", help(), orders::rules());
            let (hears, says) = (std::io::stdin().lock(), std::io::stdout());
            let played = sleep_outside(&works, &outside, hears, says)?;
            if args.get(3).is_some_and(|word| word == "alone") {
                say(&result(month, "you", &played, None)?)?;
            } else {
                works.prepare(&MENU);
                let ceiling = Ceiling::new(&works, &MENU, &outside)?;
                say(&result(month, "you", &played, Some(&ceiling))?)?;
            }
        }
        Some("play") => {
            let (month, days) = (number(1, 1)?, length(2)?);
            let outside = Outside::new(month, days as usize);
            let (mut out, brought) = (std::io::stdout(), screen.is_some());
            let says = screen.unwrap_or(&mut out);
            let say = |says: &mut dyn Write, line: &str| {
                writeln!(says, "{line}").map_err(|error| error.to_string())
            };
            // Beside the lines that the player reads.
            if !brought {
                eprintln!("{}\n", help());
            }
            // The system's own source of chance, so that the secret is nobody's before the end.
            let secret = RandomState::new().build_hasher().finish();
            let hidden = sealed.then(|| Hidden::new(secret));
            let real = hidden.as_ref().map(|hidden| hidden.works(&works));
            if let Some(hidden) = &hidden {
                if !brought {
                    eprintln!("{}\n", named(name, &sealed_help()));
                }
                // Settled before the first line, so that no pause between two lines depends on what is hidden.
                if let Some(real) = &real {
                    real.prepare(&[real.opens]);
                }
                say(
                    says,
                    &format!("{{\"commitment\":\"{}\"}}", hidden.commitment()),
                )?;
            }
            let runs = real.as_ref().unwrap_or(&works);
            let hears = std::io::stdin().lock();
            let played = play_outside(&works, runs, &outside, hears, &mut *says)?;
            if sealed {
                say(says, &revealed(month, secret))?;
            }
            if args.get(3).is_some_and(|word| word == "alone") {
                say(says, &result(month, "you", &played, None)?)?;
                return say(says, "{\"lane\":\"synthetic\",\"gate_eligible\":false}");
            }
            works.prepare(&MENU);
            let menu = suited(&works, runs, &MENU);
            let ceiling = Ceiling::new(runs, &menu, &outside)?;
            say(says, &result(month, "you", &played, Some(&ceiling))?)?;
            if args.get(3).is_some_and(|word| word == "ceiling") {
                return say(says, "{\"lane\":\"synthetic\",\"gate_eligible\":false}");
            }
            let managers = if sealed {
                Manager::SEALED
            } else {
                Manager::ALL
            };
            let mut took = [Duration::ZERO; Manager::ALL.len()];
            for line in own(
                [&works, runs],
                &managers,
                month,
                &outside,
                Some(&ceiling),
                &mut took,
            )? {
                say(says, &line)?;
            }
            // Whoever plays reads JSON to the end.
            return say(says, "{\"lane\":\"synthetic\",\"gate_eligible\":false}");
        }
        _ => {
            let (months, days, first) = (number(0, 3)?, length(1)?, number(2, 1)?);
            let times = args.get(3).is_some_and(|word| word == "times");
            let start = Instant::now();
            works.prepare(&MENU);
            if times {
                eprintln!(
                    "{} settings of the refinery settled in {:.1} s",
                    MENU.len(),
                    start.elapsed().as_secs_f64()
                );
            }
            if sealed {
                works.prepare(&[Setting::USUAL.heated(OPENS_AT)]);
                sealed_months(&works, first..first + months, days as usize)?;
                return say("lane=synthetic gate_eligible=false");
            }
            let (mut proving, mut took) = (Duration::ZERO, [Duration::ZERO; Manager::ALL.len()]);
            for month in first..first + months {
                let outside = Outside::new(month, days as usize);
                let start = Instant::now();
                let ceiling = Ceiling::new(&works, &MENU, &outside)?;
                proving += start.elapsed();
                for line in own(
                    [&works, &works],
                    &Manager::ALL,
                    month,
                    &outside,
                    Some(&ceiling),
                    &mut took,
                )? {
                    say(&line)?;
                }
            }
            if times {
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
    }
    say("lane=synthetic gate_eligible=false")
}
