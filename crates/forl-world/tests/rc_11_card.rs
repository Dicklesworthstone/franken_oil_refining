//! RC-11.2: the season card, its statistics, and the replay of any season on it.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_card.rs"]
mod card;

use card::casts::Cast;
use card::casts::money::desk::season::Materials;
use card::paired::{Dice, Row, adjusted, compare, mean, slope};
use card::{Study, replay};
use forl_plan::Q;
use std::sync::OnceLock;

/// A small study: six months of six days.
fn study() -> &'static Study {
    static STUDY: OnceLock<Study> = OnceLock::new();
    STUDY.get_or_init(|| Study::run(&Materials::new(), 6, 6, 8))
}

/// Exposure from a lopsided distribution with mean zero, a difference that follows it but not in a straight line, and noise. The true mean
/// difference is 0.3.
fn made_up(dice: &mut Dice, seeds: usize, bend: f64) -> Vec<Row> {
    let mut share = || (dice.roll() >> 11) as f64 / (1_u64 << 53) as f64;
    let mut row = || {
        let held = -(1.0 - share()).ln() - 1.0;
        let noise = (-2.0 * (1.0 - share()).ln()).sqrt() * (std::f64::consts::TAU * share()).cos();
        let difference = 0.3 + 1.7 * held + bend * (held * held - 1.0) + 0.5 * noise;
        // What both casts have in common cancels.
        let common = 5.0 * share();
        [common + difference, common, held]
    };
    (0..seeds).map(|_| row()).collect()
}

/// Every season on the card, played again from its row alone, ends in the digest that the row gives.
#[test]
fn replay_from_card() {
    let m = Materials::new();
    let table = study().table();
    let mut rows = table.lines();
    let head: Vec<_> = rows.next().unwrap().split(',').collect();
    assert_eq!(head[..4], ["seed", "cast", "days", "season_digest"]);
    let rows: Vec<Vec<_>> = rows.map(|row| row.split(',').collect()).collect();
    assert_eq!(rows.len(), 24);
    for row in &rows {
        let again = replay(&m, row[0].parse().unwrap(), row[1], row[2].parse().unwrap()).unwrap();
        assert_eq!(again.season.to_string(), row[3], "seed {}, {}", row[0], row[1]);
        assert!(study().json().contains(row[3]));
    }
    assert!(replay(&m, 1, "nobody", 6).is_err());
}

/// The slope of one half of the seeds serves the other half, so the adjusted mean is right on average even for ten seeds. A slope from the
/// same seeds would not be.
#[test]
fn split_half_no_bias() {
    let (mut dice, repeats) = (Dice(1), 40_000);
    let (mut split, mut same) = (Vec::new(), Vec::new());
    for _ in 0..repeats {
        let rows = made_up(&mut dice, 10, 1.0);
        split.push(mean(adjusted(&rows).into_iter()));
        let slope = slope(&rows);
        same.push(mean(rows.iter().map(|[one, other, held]| one - other - slope * held)));
    }
    let off = |means: &[f64]| {
        let centre = mean(means.iter().copied());
        let error = (means.iter().map(|value| (value - centre).powi(2)).sum::<f64>()).sqrt() / means.len() as f64;
        (centre - 0.3) / error
    };
    assert!(off(&split).abs() < 4.0, "{}", off(&split));
    assert!(off(&same) < -20.0, "the planted slope from the same seeds: {}", off(&same));
}

/// 2,000 made-up studies of 200 seeds, of which each knows the truth.
#[test]
fn intervals_cover_the_truth() {
    let repeats = 2_000;
    let covered = std::thread::scope(|scope| {
        let work = |part: u64| {
            move || {
                let mut covered = [0; 2];
                for study in 0..repeats / 8 {
                    let found = compare(&made_up(&mut Dice(part << 32 | study), 200, 0.3), 400);
                    for (count, reading) in covered.iter_mut().zip([found.difference, found.adjusted]) {
                        *count += u64::from(reading.low <= 0.3 && 0.3 <= reading.high);
                    }
                }
                covered
            }
        };
        let parts: Vec<_> = (0..8).map(|part| scope.spawn(work(part))).collect();
        parts.into_iter().map(|part| part.join().unwrap()).fold([0; 2], |sum, part| [sum[0] + part[0], sum[1] + part[1]])
    });
    for count in covered {
        assert!((repeats * 93 / 100..=repeats * 97 / 100).contains(&count), "{covered:?} of {repeats}");
    }
}

/// Two casts that share most of their luck, and one that shares all of it.
#[test]
fn the_factors_measure_luck() {
    let rows = made_up(&mut Dice(3), 400, 0.0);
    let found = compare(&rows, 400);
    // The common part has a variance of 25/12, and each side has it once. The difference has 1.7 squared and 0.25, and 0.25 without exposure.
    let (common, difference, noise) = (25.0 / 12.0, 1.7 * 1.7 + 0.25, 0.25);
    for (reading, truth) in [(found.pairing, (2.0 * common + difference) / difference), (found.exposure, difference / noise)] {
        assert!(reading.low < truth && truth < reading.high, "{reading:?} {truth}");
        assert!(reading.low < reading.value && reading.value < reading.high, "{reading:?}");
    }
    let same: Vec<Row> = rows.iter().map(|row| [row[0], row[0], row[2]]).collect();
    let none = compare(&same, 100);
    assert_eq!((none.difference.value, none.difference.low, none.difference.high), (0.0, 0.0, 0.0));
}

#[test]
fn card_has_lane_and_limits() {
    let card = study().card();
    assert!(card.lines().all(|line| line.len() == card.lines().next().unwrap().len() && line.ends_with("| gate_eligible=false")), "{card}");
    let first = card.lines().next().unwrap();
    assert!(first.contains("synthetic rehearsal") && first.contains(forl_world::provisional::LANE), "{first}");
    for wanted in ["6 months of 6 days", "fixed before the run", "no ceiling yet", "stock at start", "The holder is the foil", "The planner is ahead by", "replay SEED CAST 6"] {
        assert!(card.contains(wanted), "{wanted}\n{card}");
    }
    for cast in Cast::ALL {
        assert!(card.contains(cast.name()));
    }
    let json = study().json();
    assert!(json.contains("\"gate_eligible\":false") && json.contains("\"ceiling\":null") && json.contains("\"synthetic\":true"));
    assert!(!json.contains("NaN") && !json.contains("inf"), "{json}");
}

/// What a cast earned is exactly its sales less its cargoes, and what its stock gained. Idle and the holder sell nothing, and pay for the
/// cargoes that come all the same.
#[test]
fn the_parts_add_up_to_what_was_earned() {
    for played in study().whole().into_iter().flatten() {
        let gained = played.worth[1].sub(played.worth[0]).unwrap();
        assert_eq!(played.sales.sub(played.cargoes).unwrap().add(gained).unwrap(), played.earned, "{played:?}");
        assert!(played.cargoes > Q::ZERO, "{played:?}");
        assert_eq!(played.sales > Q::ZERO, ["planner", "scripted"].contains(&played.cast), "{played:?}");
    }
}

/// The card says so when hoping beats planning, and when the months do not tell.
#[test]
fn the_foil_may_win() {
    let with_the_planner_ahead_by = |cents: [i128; 6]| {
        let mut seasons = study().seasons.clone();
        for (month, ahead) in seasons.chunks_mut(4).zip(cents) {
            let held = month[3].as_ref().unwrap().earned;
            month[2].as_mut().unwrap().earned = held.add(Q::integer(ahead * 100_000_000)).unwrap();
        }
        let card = Study { seeds: study().seeds.clone(), days: 6, seasons }.card();
        card.lines().skip_while(|line| !line.starts_with("The holder is the foil")).nth(1).unwrap().to_owned()
    };
    for (ahead, says) in [([50, 51, 52, 53, 51, 50], "  No. "), ([-50, -51, -52, -53, -51, -50], "  YES. "), ([-3, 2, 1, -1, 3, -2], "  UNDECIDED. ")] {
        let line = with_the_planner_ahead_by(ahead);
        assert!(line.starts_with(says), "{line}");
    }
}

/// The rows add up to the numbers on the card.
#[test]
fn the_rows_give_the_card() {
    let (table, card) = (study().table(), study().card());
    let head: Vec<_> = table.lines().next().unwrap().split(',').collect();
    let rows: Vec<Vec<_>> = table.lines().skip(1).map(|row| row.split(',').collect()).collect();
    let number = |row: &[&str], k: usize| row[k].parse::<f64>().unwrap();
    for (k, cast) in Cast::ALL.into_iter().enumerate() {
        let of = |column: usize| mean(rows.iter().skip(k).step_by(4).map(|row| number(row, column)).collect::<Vec<_>>().into_iter());
        let line = card.lines().find(|line| line.starts_with(cast.name())).expect("a line for each cast");
        let printed: Vec<f64> = line.split_whitespace().skip(1).take(5).map(|word| word.parse().unwrap()).collect();
        for (printed, (what, column)) in printed.into_iter().zip([("earned", 5), ("sales", 8), ("cargoes", 9), ("opening", 6), ("closing", 7)]) {
            assert!(head[column].starts_with(what), "{what}");
            assert!((printed - of(column) / 1e8).abs() < 0.0051, "{cast:?}, {what}: {printed}");
        }
        if cast == Cast::Planner {
            assert_eq!((of(12), of(13)), (0.0, 0.0));
            continue;
        }
        let found = study().against(cast);
        assert!((of(12) - found.difference.value).abs() < 1e-3, "{cast:?}");
        assert!((of(12) - of(13) - found.adjusted.value).abs() < 1e-3, "{cast:?}");
    }
    for month in rows.chunks(4) {
        for row in month {
            let ahead = (number(&month[2], 5) - number(row, 5)) / 1e8;
            assert!((ahead - number(row, 12)).abs() < 1e-3, "{row:?}");
        }
    }
}

/// A season that stopped is named, and its month counts for no cast.
#[test]
fn an_incomplete_season_is_left_out() {
    let mut seasons = study().seasons.clone();
    seasons[4 * 2 + 1] = Err("the feed ran out".into());
    let broken = Study { seeds: study().seeds.clone(), days: 6, seasons };
    assert_eq!((study().whole().len(), broken.whole().len()), (6, 5));
    assert!(broken.whole().iter().all(|month| month[0].seed != 3));
    let card = broken.card();
    assert!(card.contains("INCOMPLETE and left out for all casts: month 3, scripted: the feed ran out"), "{card}");
    let table = broken.table();
    let left_out: Vec<_> = table.lines().filter(|row| row.starts_with("3,")).collect();
    assert!(left_out[1].ends_with(",the feed ran out") && left_out.iter().all(|row| row.contains(",,,")), "{left_out:?}");
    assert!(table.lines().all(|row| row.split(',').count() == 15), "{table}");
    assert!(broken.json().contains("\"seed\":3,\"cast\":\"scripted\",\"days\":6,\"complete\":false"));
    assert_ne!(broken.against(Cast::Holder).difference.value, study().against(Cast::Holder).difference.value);
}
