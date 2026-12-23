//! RC-19: the short form of the endurance runs. `scripts/e2e/rc_19_endurance.sh` plays the years.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_endurance.rs"]
mod endurance;

use endurance::casts::each;
use endurance::season::{Leak, Materials};
use endurance::{Case, Ran, Rules, What, Who, bare, judged, play, season_of, shrink, sum};
use forl_world::provisional::Caps;

const RUNS: u64 = 1_000;
const DAYS: i64 = 1;

fn random(m: &Materials, seed: u64, rules: Rules) -> Ran {
    let (case, who) = season_of("random", seed, rules.days).unwrap();
    play(m, &case, who, rules)
}

/// A thousand seasons in which both seats do whatever comes to mind, and nothing gives way: the books close to the last grain, no stock is
/// negative, a refused move changes nothing, every digest can be made again, and each refusal has a known reason.
#[test]
fn a_thousand_random_seasons_break_nothing() {
    let m = Materials::new();
    let seeds: Vec<u64> = (1..=RUNS).collect();
    let runs = each(&seeds, 16, |&seed| {
        let ran = random(&m, seed, Rules::year(DAYS));
        // The record says everything that is needed to play the season again.
        let read: Case = ran.case.to_string().parse().unwrap();
        assert_eq!(read, ran.case);
        let again = (seed % 8 == 0).then(|| play(&m, &read, Who::Record, Rules::year(DAYS)).digest);
        (ran, again)
    });
    let mut moves = [0; 2];
    for (seed, (ran, again)) in seeds.iter().zip(&runs) {
        assert_eq!(ran.stop, None, "seed {seed}:\n{}", ran.case);
        assert_eq!(ran.tally.hours, 24 * DAYS);
        assert!(again.is_none_or(|digest| digest == ran.digest), "seed {seed} does not come back");
        for cause in ran.tally.refusals.keys() {
            assert!(judged(cause).is_some(), "seed {seed}: nobody has judged the refusal {cause}");
        }
        [0, 1].iter().for_each(|&k| moves[k] += ran.tally.moves[k]);
    }
    // Half of what it tries is illegal, and both kinds of season are played.
    assert!(moves.iter().all(|&count| count > 2 * RUNS), "{moves:?}");
    assert!([true, false].iter().all(|&rounds| runs.iter().filter(|(ran, _)| ran.case.rounds == rounds).count() > 400));
}

/// The same for the plant alone. An hour that it refuses must still pass.
#[test]
fn a_thousand_random_plants_break_nothing() {
    let m = Materials::new();
    let seeds: Vec<u64> = (1..=RUNS).collect();
    let runs = each(&seeds, 16, |&seed| {
        let (operator, case) = bare::Operator::new(seed);
        bare::play(&m, &case, Some(operator), 24 * DAYS, false)
    });
    for (seed, ran) in seeds.iter().zip(&runs) {
        assert_eq!(ran.stop, None, "seed {seed}:\n{}", ran.case);
        assert_eq!(ran.hours, 24 * DAYS);
        assert_eq!(ran.case.to_string().parse(), Ok(ran.case.clone()));
        for cause in ran.refusals.keys() {
            assert!(judged(cause).is_some(), "seed {seed}: nobody has judged the refusal {cause}");
        }
    }
    let dry = runs.iter().filter(|ran| ran.refusals.keys().any(|cause| cause.ends_with("LessThanOneReaction"))).count();
    assert!(dry > 20, "only {dry} plants ran out of oil");
}

/// Of every load one nanomole leaves without being written down. That is found, and the shortest way to it is a single load.
#[test]
fn the_theft_of_one_grain_is_found() {
    let m = Materials::new();
    let thief = Rules { leak: Some(Leak::Grain), ..Rules::year(DAYS) };
    let (seed, ran) = (1..=40).map(|seed| (seed, random(&m, seed, thief))).find(|(_, ran)| ran.stop.is_some()).expect("a theft within forty seasons");
    let stop = ran.stop.unwrap();
    assert!(stop.cause.starts_with("closure"), "{}", stop.cause);
    let (short, _) = shrink(&m, &ran.case, &stop.cause, thief, 8);
    assert!(matches!(short.moves[..], [(_, _, What::Ship(..) | What::Lift(..))]), "seed {seed}:\n{short}");
    assert!(short.outside.is_empty() && short.closed.is_empty(), "{short}");
    assert_eq!(play(&m, &short, Who::Record, thief).stop.unwrap().cause, stop.cause);
    assert_eq!(play(&m, &short, Who::Record, Rules::year(DAYS)).stop, None);

    let stolen = |seed| {
        let (operator, case) = bare::Operator::new(seed);
        bare::play(&m, &case, Some(operator), 24 * DAYS, true)
    };
    let ran = (1..=40).map(stolen).find(|ran| ran.stop.is_some()).expect("a theft within forty plants");
    let cause = ran.stop.unwrap().cause;
    let (short, _) = bare::shrink(&m, &ran.case, &cause, true, 8);
    assert!(cause.starts_with("closure") && matches!(short.steps[..], [bare::Step::Lift(..)]), "{cause}\n{short}");
    assert_eq!(bare::play(&m, &short, None, 0, false).stop, None);
}

/// Every book says how full it was. With exactly that much room the season runs as before. With room for one entry less in one book it stops, and
/// the stop names the book. Only a full book of orders does not stop it: the next order is refused.
#[test]
fn a_low_cap_is_a_stop_at_that_cap_by_name() {
    let m = Materials::new();
    let roomy = Rules { caps: Caps::NONE, ..Rules::year(10) };
    let busy = |ran: &Ran| ran.filled.orders > 1 && ran.filled.order_notices > 1 && ran.filled.wake_notices > 1;
    let some = |first: u64| each(&(first..first + 16).collect::<Vec<_>>(), 16, |&seed| random(&m, seed, roomy));
    let free = (1..=200).step_by(16).flat_map(some).find(busy).expect("a season that uses every book");
    let used = free.filled;
    println!("{used:?}");
    let with = |caps| play(&m, &free.case, Who::Record, Rules { caps, ..roomy });
    let exact = with(used);
    // The reasons may differ: an order that would have lost to an earlier move of the same instant is now refused for want of room.
    assert_eq!((exact.stop, exact.tally.moves, exact.filled), (None, free.tally.moves, used));
    for (caps, name) in [
        (Caps { order_receipts: used.order_receipts - 1, ..used }, ["Order", "(ReceiptCapacity)"]),
        (Caps { order_notices: used.order_notices - 1, ..used }, ["Order", "(NoticeCapacity)"]),
        (Caps { wakes_ahead: used.wakes_ahead - 1, ..used }, ["Wake", "(PendingCapacity)"]),
        (Caps { wake_notices: used.wake_notices - 1, ..used }, ["Wake", "(NoticeCapacity)"]),
        (Caps { wake_receipts: used.wake_receipts - 1, ..used }, ["Wake", "(ReceiptCapacity)"]),
    ] {
        let stop = with(caps).stop.unwrap_or_else(|| panic!("no stop at {name:?}"));
        assert!(name.iter().all(|part| stop.words.contains(part)), "{name:?}: {}", stop.words);
    }
    let full = with(Caps { orders: used.orders - 1, ..used });
    assert_eq!((full.stop, full.filled.orders), (None, used.orders - 1));
    assert!(full.tally.moves[1] > free.tally.moves[1], "{:?}", full.tally.moves);
}

/// Every season and every plant that ever stopped for a wrong reason, cut down to what it takes. None of them stops any more.
#[test]
fn the_stored_cases_do_not_stop() {
    let m = Materials::new();
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/endurance");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        if name == "less_than_one_reaction" {
            // The hour is refused, for the right reason, and time passes.
            let ran = bare::play(&m, &text.parse().unwrap(), None, 0, false);
            assert_eq!((ran.stop, ran.hours, ran.steps), (None, 1, [0, 1]));
            assert!(ran.refusals.keys().all(|cause| cause.ends_with("LessThanOneReaction")), "{:?}", ran.refusals);
        } else {
            let case: Case = text.parse().unwrap();
            let ran = play(&m, &case, Who::Record, Rules::year(case.days));
            assert_eq!((ran.stop, ran.tally.hours), (None, 24 * case.days), "{name}");
            assert_eq!(ran.tally.refusals.len(), 0, "{name}: {:?}", ran.tally.refusals);
        }
        names.push(name);
    }
    names.sort();
    assert_eq!(names, ["full_tanks", "less_than_one_reaction", "same_mode"]);
}

/// The summary does not pass over a stop, a digest that did not come back, or a refusal that nobody has judged.
#[test]
fn the_summary_fails_when_it_should() {
    let season = "season\trandom\t16\t365\t8760\t10\t2\t1460\tabc\t-1\t\n";
    let known = "refusal\trandom\t16\t1\t2\t703: another role decides this\n";
    let again = "again\trandom\t16\tsame\n";
    let good = [season, known, again].concat();
    let (words, fine) = sum(&good);
    assert!(fine && words.contains("random: 1 seasons, 1.00 years"), "{words}");
    // One season more, and it meets what the first one met and something of its own. A reason that only comes after a month does not count.
    let more = [
        season.replace("\t16\t", "\t17\t"),
        known.replace("\t16\t", "\t17\t"),
        known.replace("\t16\t1", "\t17\t1").replace("another role decides this", "this plant has no verb"),
        known.replace("\t16\t1", "\t17\t0").replace("another role decides this", "this world has nothing for the move"),
    ];
    let (words, fine) = sum(&[good.clone(), more.concat()].concat());
    assert!(fine && words.contains("2 runs met 2 reasons for a refusal, 1 of them in one run only: 1/2 = 0.5000"), "{words}");
    assert!(words.contains("2 runs met 0 causes of a stop, 0 of them in one run only: 0/2 = 0.0000"), "{words}");
    for bad in [
        good.replace("\t-1\t\n", "\t600\tclosure: the books do not close\n"),
        good.replace("another role decides this", "because"),
        good.replace("same", "DIFFERENT"),
    ] {
        assert!(!sum(&bad).1, "{}", sum(&bad).0);
    }
}
