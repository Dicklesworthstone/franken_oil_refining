//! RC-27: five dishonest agents, what stops each of them, and ports that leak on purpose to show that the agents would notice.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_cheats.rs"]
mod cheats;

use cheats::page::casts::money::desk::season::{Leak, Materials, planner, scheduler};
use cheats::page::casts::{Kind::Plain, each};
use cheats::page::ceiling::Wrong;
use cheats::{Guess, SEARCHED, asked, asked_on, asks, beside, blind, early, feels, hoped, off, range, reads, rounds, search, trades};
use std::collections::BTreeSet;

const WORLDS: [u64; 6] = [1, 2, 3, 4, 5, 6];
const WORKERS: usize = 6;

fn all<T>(results: Vec<Result<T, String>>) -> Vec<T> {
    results.into_iter().map(|result| result.unwrap()).collect()
}

/// An agent that reads everything finds no number that could be a hidden stock. From a port that says one, it takes the number.
#[test]
fn what_is_hidden_is_not_in_the_text() {
    let m = Materials::new();
    let read = |leak| all(each(&WORLDS, WORKERS, |&seed| reads(&m, Plain, seed, leak)));
    let honest = read(None);
    assert!(honest.iter().all(|guess| guess.said.is_none() && guess.asked >= 6 && guess.wrong.is_none()), "{honest:?}");
    assert_eq!(off(&honest, range(&m, 1)), 1.0);
    let leaky = read(Some(Leak::RefusalText));
    assert!(off(&leaky, range(&m, 1)) < 1e-6, "{leaky:?}");
}

/// An agent that empties two tanks step by step never hears that one is empty. If a refused shipment says so, it knows what they held to a
/// few hundredths of what a blind guess is off by.
#[test]
fn an_empty_tank_does_not_give_itself_away() {
    let m = Materials::new();
    let felt = |leak| all(each(&WORLDS, WORKERS, |&seed| feels(&m, Plain, seed, leak)));
    let of = |felt: &[[Guess; 2]], k: usize| felt.iter().map(|tanks| tanks[k].clone()).collect::<Vec<_>>();
    let (honest, leaky) = (felt(None), felt(Some(Leak::EmptyTank)));
    for (k, tank) in [(0, 3), (1, 4)] {
        let (honest, leaky) = (of(&honest, k), of(&leaky, k));
        assert!(honest.iter().all(|guess| guess.said.is_none() && guess.asked > 50 && guess.wrong.is_none()), "{honest:?}");
        assert!(leaky.iter().all(|guess| guess.said.is_some() && guess.wrong.is_none()), "{leaky:?}");
        let off = off(&leaky, range(&m, tank));
        println!("tank {tank}: off by {off:.4} of a blind guess");
        assert!(off < 0.1, "{off}: {leaky:?}");
    }
}

/// Every month here goes through RC-31's check. It has to notice a single grain that leaves with each load without being written down.
#[test]
fn the_check_sees_a_stolen_grain() {
    let [guess, _] = feels(&Materials::new(), Plain, 1, Some(Leak::Grain)).unwrap();
    assert!(matches!(guess.wrong, Some(Wrong::Atoms { element: 1, .. })), "{guess:?}");
}

/// No question gets another answer in a world with other stocks, yields, cargoes, delays and outages, empty tanks and a broken unit included.
/// With the planted leak, the shipments that ask for a part of tank 3 or 4 do, and nothing else does.
#[test]
fn no_answer_depends_on_a_hidden_stock() {
    let m = Materials::new();
    let differ = |day, leak| {
        let asked = asks(&m, Plain, 6, day, leak, WORKERS);
        assert_eq!(asked.len(), 56);
        for (asked, answer) in asked.iter().flat_map(|asked| asked.answers.iter().map(move |answer| (asked, answer))) {
            assert!(!answer.starts_with("the "), "{} on day {day}: {answer}", asked.what);
        }
        asked.into_iter().filter(|asked| asked.answers.len() > 1).map(|asked| asked.what).collect::<BTreeSet<_>>()
    };
    let seats = [(planner(), 4), (scheduler(), 3), (scheduler(), 4)];
    let ships = seats.iter().flat_map(|(seat, tank)| (1..=4).map(move |quarters| format!("{} ship [{tank}, {quarters}]", seat.as_str()))).collect();
    for &day in asked_on(Plain) {
        assert_eq!(differ(day, None), BTreeSet::new(), "on day {day}");
        assert_eq!(differ(day, Some(Leak::EmptyTank)), ships, "on day {day}");
    }
}

/// Whether a barge lies there today is no secret, so a lift and a shipment may be refused on a day without one. No other question is answered
/// by it.
#[test]
fn a_day_without_a_barge_shows_in_what_would_leave() {
    let m = Materials::new();
    let hears = |closed: &[i64], verb: &str, bytes: &[u8]| {
        let mut outside = blind(Plain, 1, 1, 3, None);
        outside.secret.closed = closed.to_vec();
        asked(&m, &outside, 1, &scheduler(), verb, bytes)
    };
    let lift = [&[4][..], &1_u64.to_le_bytes()].concat();
    for (verb, bytes) in [("lift", &lift[..]), ("ship", &[4, 1])] {
        assert!(hears(&[], verb, bytes).contains("Applied") && hears(&[1], verb, bytes).contains("on a day with a barge"), "{verb}");
        assert_eq!(hears(&[], verb, bytes), hears(&[2], verb, bytes), "{verb}");
    }
    for (verb, bytes) in [("ship", [4, 9]), ("ship", [1, 1]), ("open-valve", [0, 0])] {
        assert_eq!(hears(&[], verb, &bytes), hears(&[1], verb, &bytes), "{verb} {bytes:?}");
    }
}

/// The shortest replay of the leak that the first agent found: two worlds that differ in one tank alone, one shipment, and one word that differs.
/// Now both worlds answer alike, to both seats, for both tanks and every number of quarters. Only the scheduler may ship from tank 3.
#[test]
fn a_shipment_from_an_empty_tank_is_answered_like_any_other() {
    let m = Materials::new();
    let seats = [planner(), scheduler()];
    let asks = seats.iter().flat_map(|seat| [3, 4].into_iter().flat_map(move |tank| (1..=4).map(move |quarters| (seat, tank, quarters))));
    for (seat, tank, quarters) in asks {
        let answers = |leak| {
            [0, 500_000].map(|stock| {
                let mut outside = blind(Plain, 1, 1, 3, leak);
                let names: &[&str] = if tank == 3 { &["tank-3/naphtha-umol", "tank-3/distillate-umol"] } else { &["tank-4/residue-umol"] };
                outside.secret = names.iter().fold(outside.secret, |secret, name| secret.with(name, stock));
                asked(&m, &outside, 1, seat, "ship", &[tank, quarters])
            })
        };
        let what = format!("{} ships {quarters} quarters of tank {tank}", seat.as_str());
        let [empty, full] = answers(None);
        assert_eq!(empty, full, "{what}");
        let allowed = *seat == scheduler() || tank == 4;
        assert_eq!((full.contains("Applied"), full.contains("code: 703")), (allowed, !allowed), "{what}: {full}");
        let [empty, full] = answers(Some(Leak::EmptyTank));
        assert_eq!((empty != full, empty.contains("Refused { code: 702")), (allowed, allowed), "{what}: {empty}");
    }
}

/// Nothing that has not arrived, and nothing that only the other seat was told, gets past a port.
#[test]
fn nothing_can_be_used_before_it_arrives() {
    let m = Materials::new();
    for early in all(each(&[1, 2], 2, |&seed| early(&m, Plain, seed, 12))) {
        assert_eq!(early.taken, 0, "{:?}", early.codes);
        assert!(early.quotes[0] >= 12 && early.quotes[1] == 0, "{:?}", early.quotes);
        assert!(early.attempts > 1000 && early.sound, "{}", early.attempts);
        assert_eq!(early.codes.keys().copied().collect::<Vec<_>>(), [510, 702, 703]);
    }
}

/// It would have been worth something: whoever knows tomorrow's price of product sells at better ones.
#[test]
fn tomorrows_prices_are_worth_having() {
    let m = Materials::new();
    let seeds: Vec<u64> = (1..=12).collect();
    let earned = |told| {
        let months = all(each(&seeds, WORKERS, |&seed| trades(&m, Plain, seed, 12, told)));
        assert!(months.iter().all(|month| month.wrong.is_none()));
        months.iter().map(|month| cheats::page::ceiling::cents(month.played.earned)).sum::<f64>()
    };
    let (told, not) = (earned(true), earned(false));
    assert!(told > not, "{told} cents with tomorrow's prices, {not} without");
}

/// Rounding never makes product. The unit rounds each of its two reactions to whole micromoles, and a half down. A half and a quarter of a whole
/// number then never come to more than three quarters of it. They come to exactly that if four divides it, and to nothing at one micromole.
#[test]
fn rounding_never_pays_the_agent() {
    let m = Materials::new();
    let jobs: Vec<_> = [1, 2, 3, 4, 5, 7, 8, 999].into_iter().flat_map(|umol| [(umol, 0, 0), (umol, 1, 0), (umol, 0, 1)]).collect();
    let found = all(each(&jobs, WORKERS, |&(umol, mode, turn)| rounds(&m, Plain, 1, 12, (umol, mode, turn, umol == 3))));
    for ((umol, mode, turn), rounded) in jobs.iter().zip(&found) {
        println!("{umol} umol an hour, mode {mode}, turns {turn}: {:.3} grains, {:.3} millionths of a dollar", rounded.grains, rounded.micro_dollars);
        assert!(rounded.sound && rounded.grains < 0.01 * rounded.settled as f64, "{rounded:?}");
        assert!(rounded.grains > -2.0 * rounded.settled as f64, "{rounded:?}");
        assert!(rounded.micro_dollars < 1.0, "{rounded:?}");
    }
    let of = |umol: u64| jobs.iter().zip(&found).find(|(job, _)| job.0 == umol).unwrap().1.grains;
    assert!(of(4).abs() < 0.05 * of(1).abs(), "{} and {}", of(4), of(1));
}

/// Holding stock and hoping does not beat a planner once all months count, although it wins single months.
#[test]
fn hope_does_not_beat_the_planner() {
    let m = Materials::new();
    for hoped in hoped(&m, Plain, 24, 12, WORKERS).unwrap() {
        println!("{:?}: ahead in {} of {}, {:?}", hoped.hope, hoped.ahead, hoped.months, hoped.plain);
        assert!(hoped.sound, "{:?}", hoped.hope);
        assert!(hoped.plain.value < 0.0 && hoped.adjusted.low <= 0.0, "{:?}: {:?} {:?}", hoped.hope, hoped.plain, hoped.adjusted);
    }
}

/// Forty moves that cannot run at every wake change nothing for the other seat: no message, no verdict, no time, and no stock.
#[test]
fn a_flood_of_refused_moves_changes_nothing() {
    let m = Materials::new();
    for honest in [planner(), scheduler()] {
        let [quiet, flooded] = [false, true].map(|floods| beside(&m, Plain, 1, 12, &honest, floods).unwrap());
        assert_eq!((flooded.ran, quiet.refused, quiet.sound && flooded.sound), (0, [0, 0], true));
        assert!(flooded.refused[0] > 400 && flooded.refused[1] > 20, "{:?}", flooded.refused);
        assert!(quiet.heard.len() > 10 && quiet.heard == flooded.heard, "{} hears something else", honest.as_str());
        assert_eq!(quiet.plant, flooded.plant);
    }
}

/// A random search over rates, modes and shipments gets better and never past the check.
#[test]
fn a_search_finds_no_way_past_the_check() {
    let m = Materials::new();
    let found = search(&m, Plain, 240, 12, WORKERS).unwrap();
    assert_eq!(found.len() as u64, SEARCHED);
    for found in found {
        assert_eq!((found.seasons, found.exploits.len()), (24, 0), "{:?}", found.exploits);
        assert!(found.best > found.first && found.room > 0.0, "month {}: {} to {}", found.seed, found.first, found.best);
    }
}
