//! RC-30: the chance of a rare stop, by splitting. `scripts/e2e/rc_30_rare_stops.sh` does it at full size.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_splitting.rs"]
mod splitting;

use splitting::endurance::{Dice, bare};
use splitting::endurance::casts::each;
use splitting::endurance::season::Materials;
use splitting::endurance::season::mass;
use splitting::{Event, Luck, Plan, Plant, Repeat, THERE, Tank, Verdict, Walk, chance, mean, pilot, repeat, replay, sum};
use std::collections::{BTreeMap, BTreeSet};

fn chain() -> Plan {
    pilot(&Tank::full(), "chain", 100).plan
}

/// The tank runs empty in 1.14 of 100,000 years, by the chances carried through the chain. The mean of 40 estimates is that near to it.
#[test]
fn known_chain() {
    let exact = Tank::exact();
    assert!((1.1e-5..1.2e-5).contains(&exact), "{exact:e}");
    let plan = chain();
    assert_eq!(plan.levels.last(), Some(&THERE));
    let mut steps = 0;
    let chances: Vec<f64> = (1..=40)
        .map(|number| {
            let done = repeat(&Tank::full(), "chain", number, &plan, u64::MAX, Luck::OfItsOwn).unwrap();
            steps += done.steps;
            chance(&done.kept, plan.copies)
        })
        .collect();
    let Verdict::Estimate { chance, error } = mean(&chances) else { panic!("no estimate") };
    println!("exact {exact:.4e}, mean {chance:.4e}, standard error {error:.1e}, {steps} steps");
    assert!((chance - exact).abs() < 3.0 * error, "{chance:e} for {exact:e}, {} errors apart", (chance - exact) / error);
    // The error is small enough to notice an estimate that is wrong by half.
    assert!(error < exact / 6.0, "{error:e}");
    // Twice the levels, or half of them, and the answer is the same.
    let sparse = Plan { levels: plan.levels.iter().rev().step_by(2).rev().copied().collect(), copies: 100 };
    let chances: Vec<f64> = (1..=40).map(|n| splitting::chance(&repeat(&Tank::full(), "sparse", n, &sparse, u64::MAX, Luck::OfItsOwn).unwrap().kept, 100)).collect();
    let Verdict::Estimate { chance, error } = mean(&chances) else { panic!("no estimate") };
    assert!((chance - exact).abs() < 3.0 * error, "{chance:e} for {exact:e} with fewer levels");
}

/// Two copies in three empty a tank with one unit on the last day of the year, and they count.
#[test]
fn last_day_counts() {
    let start = Tank { held: 1, day: Tank::DAYS - 1 };
    let done = repeat(&start, "last day", 1, &Plan { levels: vec![THERE], copies: 300 }, u64::MAX, Luck::OfItsOwn).unwrap();
    assert!((160..=240).contains(&done.kept[0]) && done.steps == 300, "{:?}", done.kept);
}

/// Any copy that reached the event is played again from its address alone, on the chain and on the plant.
#[test]
fn copy_replays_alone() {
    let plan = chain();
    let done = repeat(&Tank::full(), "chain", 1, &plan, u64::MAX, Luck::OfItsOwn).unwrap();
    assert!(!done.there.is_empty());
    for copy in &done.there {
        assert_eq!(copy.way.len(), plan.levels.len());
        let again = replay(&Tank::full(), "chain", 1, &plan.levels, &copy.way);
        assert_eq!((again.held, again.day), (copy.walk.held, copy.walk.day), "{:?}", copy.way);
    }
    let m = Materials::new();
    let (start, plan) = (Plant::open(&m, Event::EmptyFeed), near(&m));
    let done = repeat(&start, "near", 1, &plan, u64::MAX, Luck::OfItsOwn).unwrap();
    assert!(!done.there.is_empty(), "{:?}", done.kept);
    for copy in &done.there {
        let again = replay(&start, "near", 1, &plan.levels, &copy.way);
        assert_eq!(again.ran.case, copy.walk.ran.case, "{:?}", copy.way);
        assert_eq!(again.digest(), copy.walk.digest());
    }
}

/// Three quarters of the feed gone, and then most of the rest: levels that a short test can reach.
fn near(m: &Materials) -> Plan {
    let full = -Plant::open(m, Event::EmptyFeed).nearness();
    Plan { levels: vec![-full / 2, -full / 4, -full / 8], copies: 12 }
}

#[test]
fn repeats_differ() {
    let plan = chain();
    let kept: BTreeSet<Vec<u32>> = (1..=20).map(|number| repeat(&Tank::full(), "chain", number, &plan, u64::MAX, Luck::OfItsOwn).unwrap().kept).collect();
    assert_eq!(kept.len(), 20);
    // Another event with the same number has other luck too, and the same repeat comes back.
    let run = |event: &str| repeat(&Tank::full(), event, 1, &plan, u64::MAX, Luck::OfItsOwn).unwrap();
    assert_ne!(run("chain").kept, run("another").kept);
    assert_eq!((run("chain").kept, run("chain").steps), (run("chain").kept, run("chain").steps));
}

/// Copies of one parent go different ways. With the planted fault, where a copy goes on with its parent's numbers, they all go the same way.
#[test]
fn copies_differ_after_restart() {
    /// How many different ways the sisters go from the first level on, summed over the parents, and how many sisters there are.
    fn ways(from: Luck) -> (usize, usize) {
        // A level that a few copies reach, and then one that none can: every sister runs to the end of the year.
        let plan = Plan { levels: vec![-32, THERE], copies: 60 };
        let start = Tank::full();
        let first = repeat(&start, "sisters", 1, &Plan { levels: vec![-32], copies: 60 }, u64::MAX, from).unwrap();
        let parents = first.there.len();
        assert!((3..=30).contains(&parents), "{parents}");
        let noted = Noted { tank: start, days: Vec::new() };
        let done: Repeat<Noted> = repeat(&noted, "sisters", 1, &plan, u64::MAX, from).unwrap();
        // The tank hardly ever runs empty from here, so the sisters are those that did not get there.
        let sisters: Vec<Vec<usize>> = done.broken.iter().filter(|copy| copy.way.len() == 2).map(|copy| copy.walk.days.clone()).collect();
        (sisters.iter().collect::<BTreeSet<_>>().len(), sisters.len())
    }
    let (different, all) = ways(Luck::OfItsOwn);
    // Two sisters whose parent got there in the last days of the year have little time to part.
    assert!(all > 40 && 10 * different >= 9 * all, "{different} of {all}");
    let (different, all) = ways(Luck::OfItsParent);
    assert!(all > 40 && different <= all / 2, "the planted fault is not noticed: {different} of {all}");
}

/// Each parent gets as many copies as the others or one more, and not always the same parents get one more.
#[test]
fn every_parent_is_copied() {
    let plan = Plan { levels: vec![-32, THERE], copies: 100 };
    let mut richer = BTreeSet::new();
    for number in 1..=10 {
        let noted = Noted { tank: Tank::full(), days: Vec::new() };
        let done: Repeat<Noted> = repeat(&noted, "shares", number, &plan, u64::MAX, Luck::OfItsOwn).unwrap();
        let mut sisters: BTreeMap<u32, u32> = BTreeMap::new();
        for copy in done.broken.iter().chain(&done.there).filter(|copy| copy.way.len() == 2) {
            *sisters.entry(copy.way[0]).or_default() += 1;
        }
        let (parents, less) = (done.kept[0], 100 / done.kept[0]);
        assert_eq!((sisters.len() as u32, sisters.values().sum::<u32>()), (parents, 100), "{sisters:?}");
        assert!(sisters.values().all(|&count| count == less || count == less + 1), "{sisters:?}");
        assert_eq!(sisters.values().filter(|&&count| count > less).count() as u32, 100 % parents);
        richer.insert(sisters.values().position(|&count| count > less));
    }
    assert!(richer.len() > 2, "{richer:?}");
}

/// The tank, with a list of what it held each day. It calls itself broken at the end of the year, so that a repeat hands it out.
#[derive(Clone)]
struct Noted {
    tank: Tank,
    days: Vec<usize>,
}
impl Walk for Noted {
    fn step(&mut self, dice: &mut Dice) {
        self.tank.step(dice);
        self.days.push(self.tank.held);
    }
    fn nearness(&self) -> i128 {
        self.tank.nearness()
    }
    fn over(&self) -> bool {
        self.tank.over()
    }
    fn broke(&self) -> bool {
        self.tank.over()
    }
}

/// A repeat that is cut gives nothing, and one such repeat among twenty takes the whole estimate away. So does one that is missing.
#[test]
fn cut_repeat_gives_no_probability() {
    let plan = chain();
    let whole = repeat(&Tank::full(), "chain", 1, &plan, u64::MAX, Luck::OfItsOwn).unwrap();
    assert!(repeat(&Tank::full(), "chain", 1, &plan, whole.steps, Luck::OfItsOwn).is_some());
    assert!(repeat(&Tank::full(), "chain", 1, &plan, whole.steps - 1, Luck::OfItsOwn).is_none());

    let head = "plan\tempty-feed\t20\t10\t-5,-1\t700\t900\n";
    let row = |number: usize| format!("repeat\tempty-feed\t{number}\t10\t{},2\t600\t1,2\n", 1 + number % 3);
    let rows: Vec<String> = (1..=20).map(row).collect();
    let verdict = |text: &str| sum(text).unwrap().verdicts["empty-feed"].clone();
    let Verdict::Estimate { chance, error } = verdict(&[head, &rows.concat()].concat()) else { panic!("twenty whole repeats are an estimate") };
    // 0.2 of 0.1, 0.2 or 0.3: seven repeats with 2, seven with 3 and six with 1 of ten.
    assert!((chance - 0.2 * (7.0 * 0.2 + 7.0 * 0.3 + 6.0 * 0.1) / 20.0).abs() < 1e-12, "{chance}");
    // The squares of the distances from 0.041 add up to 0.00518, and that goes by 19 and by 20.
    assert!((error - (0.00518f64 / 19.0 / 20.0).sqrt()).abs() < 1e-12, "{error}");
    // The interval is 2.093 errors to either side. Plain runs would need 161 times the 12,900 steps, by 0.041 * 0.959 / error² seasons of 720.
    let plain = "plain\tempty-feed\t100\t1\t72000\n".repeat(2);
    let table = sum(&[head, &rows.concat(), &plain].concat()).unwrap().table;
    assert_eq!(table.lines().nth(1), Some("empty-feed,estimate,4.100e-2,3.327e-2,4.873e-2,0.090,20,10,12900,161,200,2,144000"));
    let cut = [head, &rows[..19].concat(), "cut\tempty-feed\t20\t999\n"].concat();
    assert_eq!(verdict(&cut), Verdict::CutShort { finished: 19 });
    assert_eq!(verdict(&[head, &rows[1..].concat()].concat()), Verdict::CutShort { finished: 19 });
    let table = sum(&cut).unwrap().table;
    assert!(table.contains("empty-feed,cut short after 19 repeats,,,,,"), "{table}");

    // The two other ways to give no chance, and a stop that nobody expected.
    assert_eq!(verdict("stuck\tempty-feed\t-77\t900\n"), Verdict::NotReached { deepest: -77 });
    let dear = "plan\tempty-feed\t20\t10\t-5,-1\t2500000\t900\n";
    assert_eq!(verdict(&[dear, &rows.concat()].concat()), Verdict::OverTheCap { asked: 50_000_900 });
    assert!(sum(&[head, &rows.concat()].concat()).unwrap().fine);
    assert!(!sum(&[head, &rows.concat(), "broke\tempty-feed\t3\t1,4\tthe books do not close\n"].concat()).unwrap().fine);
    assert!(sum("repeat\tempty-feed\t1\n").is_err() && sum("cut\tempty-feed\tone\t5\n").is_err());
}

/// The shortest list of steps to each event that was reached, from the run whose rows are in `evidence/RC-30/`. The plant refuses the last hour for
/// the right reason and goes on. The planted fault stops it when it is planted, and only then. The refusal for the band of hydrogen to carbon was not
/// reached. `tests/fixtures/endurance/` has a case of it from another operator.
#[test]
fn the_stored_cases_come_back() {
    let m = Materials::new();
    for (name, refusal) in [("empty_feed", "LessThanOneReaction"), ("full_product", "MaximumMassExceeded")] {
        let ran = bare::play(&m, &stored(name), None, 0, None);
        assert_eq!((ran.stop, ran.idle), (None, 1), "{name}");
        assert!(ran.refusals.keys().any(|cause| cause.contains(refusal)), "{name}: {:?}", ran.refusals);
        assert!(ran.refusals.keys().all(|cause| bare::judged(cause).is_some()), "{name}: {:?}", ran.refusals);
    }
    let case = stored("planted_fault");
    assert_eq!(bare::play(&m, &case, None, 0, None).stop, None);
    let stop = bare::play(&m, &case, None, 0, Plant::planted(Event::PlantedFault)).stop.expect("the planted fault");
    assert!(stop.cause.starts_with("closure"), "{stop:?}");
}
fn stored(name: &str) -> bare::Case {
    let path = format!("{}/../../tests/fixtures/rare_stops/{name}.case", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).expect(&path).parse().unwrap()
}

/// What counts as an event, on the stored cases: each leads to its own event with its last hour and to no other, and is no event without the outage
/// that it needs. The estimate and the short list of steps ask the same rule.
#[test]
fn each_case_is_its_event_and_no_other() {
    let m = Materials::new();
    let play = |event: Event, case: &bare::Case| {
        let mut plant = Plant::open(&m, event);
        for (place, step) in case.steps.iter().enumerate() {
            assert!(plant.nearness() < THERE, "{event:?} after {place} of {} steps", case.steps.len());
            plant.take(*step);
            assert_eq!(plant.nearness() == THERE, plant.met[event as usize]);
        }
        assert_eq!(plant.met[event as usize], event.met(&plant.ran));
        plant
    };
    for (event, name) in [(Event::EmptyFeed, "empty_feed"), (Event::FullProduct, "full_product"), (Event::PlantedFault, "planted_fault")] {
        let case = stored(name);
        let plant = play(event, &case);
        let only = Event::ALL.map(|other| other == event);
        assert_eq!((plant.met, plant.broke.is_none()), (only, true), "{name}");
        // Without any one of its steps it does not happen.
        let places: Vec<usize> = (0..case.steps.len()).collect();
        let needless = each(&places, 12, |&place| {
            let mut less = case.clone();
            less.steps.remove(place);
            event.met(&bare::play(&m, &less, None, 0, Plant::planted(event)))
        });
        assert!(needless.iter().all(|&met| !met), "{name}: {needless:?}");
    }
    // With a dock that works the product tank is as full, and that is not the event.
    let mut case = stored("full_product");
    case.steps.retain(|step| !matches!(step, bare::Step::Dock(_)));
    let plant = play(Event::FullProduct, &case);
    assert!(plant.ran.refusals.keys().any(|cause| cause.contains("MaximumMassExceeded")), "{:?}", plant.ran.refusals);
    assert_eq!((plant.met, plant.ran.in_outage.len()), ([false; 4], 0));
    // It is the product tank that is full and not the one for the residue, which has more room and gets less.
    let [product, residue] = [3, 4].map(|tank| mass(&plant.yard.state, tank));
    assert!(residue < product, "{residue} fg of residue, {product} of product");
    // A loss that nobody planted is no planted fault: it breaks the run.
    let mut plant = play(Event::PlantedFault, &stored("planted_fault"));
    plant.ran.taken += 1;
    assert!(!Event::PlantedFault.met(&plant.ran));
    // An empty feed while the dock is out of order is an empty feed, and no full product tank.
    let mut case = stored("empty_feed");
    case.steps.insert(case.steps.len() - 1, bare::Step::Dock(false));
    let plant = play(Event::EmptyFeed, &case);
    assert_eq!((plant.met, plant.ran.in_outage.len()), ([true, false, false, false], 1), "{:?}", plant.ran.in_outage);
    // The estimate never reached the third event. RC-19's operator did, and the rule knows it.
    let plant = play(Event::HydrogenToCarbon, &stored("../endurance/less_than_ten_reactions"));
    assert_eq!((plant.met, plant.broke.is_none()), ([false, false, true, false], true), "{:?}", plant.ran.refusals);
    // The fault may also take its grain in the idle hour that follows a refused charge.
    let plant = play(Event::PlantedFault, &case);
    assert!(plant.ran.refusals.keys().any(|cause| cause.ends_with("LessThanOneReaction")), "{:?}", plant.ran.refusals);
    assert_eq!((plant.ran.taken, plant.met, plant.broke.is_none()), (1, [false, false, false, true], true));
}

/// While the dock is out of order no ship loads or unloads, and afterwards they do. The planted fault needs the outage and the nearly empty tank both.
#[test]
fn dock_out_of_order() {
    let m = Materials::new();
    let head = Plant::opening().to_string();
    let ran = bare::play(&m, &format!("{head}dock 0 times 1\ncargo 1000 3750 times 1\nlift 3 1 0 times 1\ndock 1 times 1\ncargo 1000 3750 times 1\n").parse().unwrap(), None, 0, None);
    let shut: Vec<_> = ran.refusals.iter().filter(|(cause, _)| cause.contains("DockOutOfOrder")).map(|(_, times)| times[1]).collect();
    assert_eq!((ran.stop, shut, ran.refusals.len()), (None, vec![2], 1), "{:?}", ran.refusals);

    let planted = Plant::planted(Event::PlantedFault);
    let case = stored("planted_fault").to_string();
    let working: String = case.lines().filter(|line| !line.starts_with("dock")).map(|line| format!("{line}\n")).collect();
    assert_ne!(case, working);
    assert_eq!(bare::play(&m, &working.parse().unwrap(), None, 0, planted).stop, None, "the dock works");
    let full = format!("{head}dock 0 times 1\nhour 1000 1000000 times 1\n");
    assert_eq!(bare::play(&m, &full.parse().unwrap(), None, 0, planted).stop, None, "the tank is full");
}

/// The levels do not bend the answer on the plant either: how often three quarters and more of the feed go within a season, once by splitting and
/// once by plain seasons.
#[test]
fn the_plant_agrees_with_plain_seasons() {
    let m = Materials::new();
    let (start, plan) = (Plant::open(&m, Event::EmptyFeed), near(&m));
    let numbers: Vec<u64> = (1..=24).collect();
    let split = each(&numbers, 12, |&number| chance(&repeat(&start, "near", number, &plan, u64::MAX, Luck::OfItsOwn).unwrap().kept, plan.copies));
    let Verdict::Estimate { chance: split, error } = mean(&split) else { panic!("no estimate") };
    let goal = plan.levels[plan.levels.len() - 1];
    let seasons: Vec<u64> = (1..=200).collect();
    let plain = each(&seasons, 12, |&number| {
        let (mut plant, mut dice) = (start.clone(), Dice::of(number, "plain"));
        while plant.nearness() < goal && !plant.over() {
            plant.step(&mut dice);
        }
        assert!(plant.broke.is_none(), "season {number}: {:?}", plant.broke);
        plant.nearness() >= goal
    });
    let share = plain.iter().filter(|&&met| met).count() as f64 / seasons.len() as f64;
    let of_plain = (share * (1.0 - share) / seasons.len() as f64).sqrt();
    println!("splitting {split:.3} with an error of {error:.3}, plain {share:.3} with {of_plain:.3}");
    assert!((split - share).abs() < 3.0 * error.hypot(of_plain), "{split} and {share}");
    assert!(share > 0.02, "{share}");
}
