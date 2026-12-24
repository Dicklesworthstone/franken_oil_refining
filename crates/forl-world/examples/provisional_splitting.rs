//! Rare stops, reached on purpose (RC-30).
//!
//! Plain runs hardly ever meet what happens once in 100,000 seasons. Splitting goes there in stages. It runs many copies of the plant, keeps those
//! that come nearer to the event than a first level, starts as many copies again from what it kept, and so on until the event. The product of the
//! shares that were kept is the chance of the event within a season. On average that is right with any levels that were fixed beforehand. Good
//! levels only make it steadier. A pilot chooses them, and the runs that count start afresh.
//!
//! `provisional_splitting chain REPEATS` tries it on a tank whose chance of running empty is known exactly.
//! `provisional_splitting pilot EVENT COPIES REPEATS` chooses the levels and prints them as a row.
//! `provisional_splitting repeat EVENT FIRST LAST COPIES LEVELS MOST` estimates once for each number, with at most MOST steps each, one row each.
//! `provisional_splitting plain EVENT FIRST LAST` plays whole seasons without splitting.
//! `provisional_splitting sum FILE...` reads such rows and says what came out for each event. It fails if anything broke on the way.
//! `provisional_splitting case EVENT REPEAT WAY COPIES LEVELS WORKERS` prints a short list of steps that still leads to the event, from the copy that WAY
//! names. No step can be left out of it.
//! EVENT is `empty-feed`, `full-product`, `hydrogen-to-carbon` or `planted-fault`.
//!
//! The plant is the bare one of `provisional_endurance`, and every step is checked as it is there. A chance that is found here belongs to
//! this made-up operator and to nothing else.
#[allow(dead_code)]
#[path = "provisional_endurance.rs"]
pub mod endurance;

use endurance::bare::{self, Case, Planted, Ran, Step, Yard, one};
use endurance::season::{FULL_RATE, HOUR_NS, Materials, mass};
use endurance::{Dice, Stop};
use forl_gym_contract::observation_types::{Digest32, SimTimeNs};
use std::collections::BTreeMap;
use std::fmt::{Display, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::str::FromStr;

/// Something that takes steps by luck, and that can be copied.
pub trait Walk: Clone {
    fn step(&mut self, dice: &mut Dice);
    /// How near the event is, and [`THERE`] when it has happened. This only ranks the states: with a poor ranking the answer is less steady, not wrong.
    fn nearness(&self) -> i128;
    fn over(&self) -> bool;
    /// Something broke that is not the event.
    fn broke(&self) -> bool {
        false
    }
}
pub const THERE: i128 = i128::MAX;

/// The levels, from the first to [`THERE`], and how many copies start at each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub levels: Vec<i128>,
    pub copies: u32,
}

/// Where a copy gets its luck.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Luck {
    OfItsOwn,
    /// A planted fault: a copy goes on with the numbers of the one it was copied from, and so do all its sisters.
    OfItsParent,
}

/// The luck of one copy. Its address is the event, the repeat, the level and the copy, so any copy can be played again alone.
fn luck(event: &str, repeat: u64, level: usize, copy: impl Display) -> Dice {
    Dice::of(repeat, &format!("splitting/{event}/{level}/{copy}"))
}

/// A copy that got somewhere, with the numbers of the copies that led there, one for each level.
pub struct Copied<W> {
    pub walk: W,
    pub way: Vec<u32>,
    dice: Dice,
}

/// One estimate, independent of all others.
pub struct Repeat<W> {
    /// How many copies reached each level. The last number is zero if none did.
    pub kept: Vec<u32>,
    pub steps: u64,
    pub there: Vec<Copied<W>>,
    pub broken: Vec<Copied<W>>,
}
pub fn chance(kept: &[u32], copies: u32) -> f64 {
    kept.iter().map(|&kept| f64::from(kept) / f64::from(copies)).product()
}

/// Estimate once. Gives nothing if that takes more than `most` steps.
pub fn repeat<W: Walk>(start: &W, event: &str, number: u64, plan: &Plan, most: u64, from: Luck) -> Option<Repeat<W>> {
    let mut done = Repeat { kept: Vec::new(), steps: 0, there: Vec::new(), broken: Vec::new() };
    let mut parents = vec![Copied { walk: start.clone(), way: Vec::new(), dice: luck(event, number, 0, "start") }];
    for (place, &level) in plan.levels.iter().enumerate() {
        // Every parent gets as many copies as the others or one more, and luck decides who gets one more.
        let shift = luck(event, number, place, "parents").upto(parents.len() as u64 - 1) as usize;
        let mut reached = Vec::new();
        for copy in 0..plan.copies {
            let parent = &parents[(copy as usize + shift) % parents.len()];
            let dice = if from == Luck::OfItsParent && place > 0 { parent.dice.clone() } else { luck(event, number, place, copy) };
            let mut next = Copied { walk: parent.walk.clone(), way: [&parent.way[..], &[copy]].concat(), dice };
            while next.walk.nearness() < level && !next.walk.over() {
                if done.steps == most {
                    return None;
                }
                next.walk.step(&mut next.dice);
                done.steps += 1;
            }
            if next.walk.nearness() >= level {
                reached.push(next);
            } else if next.walk.broke() {
                done.broken.push(next);
            }
        }
        done.kept.push(reached.len() as u32);
        parents = reached;
        if parents.is_empty() {
            return Some(done);
        }
    }
    done.there = parents;
    Some(done)
}

/// Play one copy again, alone, from the numbers of the copies that led to it.
pub fn replay<W: Walk>(start: &W, event: &str, number: u64, levels: &[i128], way: &[u32]) -> W {
    let mut walk = start.clone();
    for (place, (copy, level)) in way.iter().zip(levels).enumerate() {
        let mut dice = luck(event, number, place, copy);
        while walk.nearness() < *level && !walk.over() {
            walk.step(&mut dice);
        }
    }
    walk
}

/// What a pilot run found.
pub struct Pilot<W> {
    /// The levels, up to the event or as far as it came.
    pub plan: Plan,
    pub there: bool,
    /// About how many steps one repeat will take, and how many the pilot itself took.
    pub steps_a_repeat: u64,
    pub steps: u64,
    pub broken: Vec<Copied<W>>,
}

/// Choose levels that a fifth of the copies reach. All copies first run to the end, which shows how near each came. Then they run again, to the new
/// level only, and are the parents of the next stage.
pub fn pilot<W: Walk>(start: &W, event: &str, copies: u32) -> Pilot<W> {
    let name = format!("pilot of {event}");
    let mut found = Pilot { plan: Plan { levels: Vec::new(), copies }, there: false, steps_a_repeat: 0, steps: 0, broken: Vec::new() };
    let mut parents = vec![start.clone()];
    let mut last = start.nearness();
    while !found.there && !parents.is_empty() {
        let place = found.plan.levels.len();
        let mut nearest = Vec::new();
        for copy in 0..copies {
            let mut one = Copied { walk: parents[copy as usize % parents.len()].clone(), way: vec![copy], dice: luck(&name, 0, place, copy) };
            let mut best = one.walk.nearness();
            while best < THERE && !one.walk.over() {
                one.walk.step(&mut one.dice);
                found.steps += 1;
                best = best.max(one.walk.nearness());
            }
            if best < THERE && one.walk.broke() {
                found.broken.push(one);
            }
            nearest.push(best);
        }
        nearest.sort_unstable_by(|a, b| b.cmp(a));
        let fifth = nearest[copies as usize / 5];
        // If that is no progress, take the least that is.
        let Some(level) = (if fifth > last { Some(fifth) } else { nearest.iter().rev().copied().find(|&best| best > last) }) else { break };
        let mut reached = Vec::new();
        for copy in 0..copies {
            let (mut walk, mut dice) = (parents[copy as usize % parents.len()].clone(), luck(&name, 0, place, copy));
            while walk.nearness() < level && !walk.over() {
                walk.step(&mut dice);
                found.steps_a_repeat += 1;
            }
            if walk.nearness() >= level {
                reached.push(walk);
            }
        }
        found.plan.levels.push(level);
        found.there = level == THERE;
        (parents, last) = (reached, level);
    }
    found.steps += found.steps_a_repeat;
    found
}

/// The known case: a tank of [`Tank::ROOM`] units that opens full. A unit leaves each day, and on one day in three a ship brings five.
#[derive(Clone, Debug)]
pub struct Tank {
    pub held: usize,
    pub day: u32,
}
impl Tank {
    pub const ROOM: usize = 50;
    const SHIP: usize = 5;
    const ONE_IN: u64 = 3;
    pub const DAYS: u32 = 365;
    pub fn full() -> Self {
        Self { held: Self::ROOM, day: 0 }
    }
    /// The chance of running empty within the year, from the chain itself: the chances of all levels, carried from day to day.
    pub fn exact() -> f64 {
        let ship = 1.0 / Self::ONE_IN as f64;
        let mut chances = [0.0; Self::ROOM + 1];
        chances[Self::ROOM] = 1.0;
        for _ in 0..Self::DAYS {
            let mut next = [0.0; Self::ROOM + 1];
            next[0] = chances[0];
            for held in 1..=Self::ROOM {
                next[held - 1] += chances[held] * (1.0 - ship);
                next[(held - 1 + Self::SHIP).min(Self::ROOM)] += chances[held] * ship;
            }
            chances = next;
        }
        chances[0]
    }
}
impl Walk for Tank {
    fn step(&mut self, dice: &mut Dice) {
        self.day += 1;
        self.held -= 1;
        if dice.one_in(Self::ONE_IN) {
            self.held = (self.held + Self::SHIP).min(Self::ROOM);
        }
    }
    fn nearness(&self) -> i128 {
        if self.held == 0 { THERE } else { -(self.held as i128) }
    }
    fn over(&self) -> bool {
        self.day == Self::DAYS
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The feed gives out: a charge, which is then an eighth of what is left, holds less than one reaction.
    EmptyFeed,
    /// The product tank is full while the dock is out of order.
    FullProduct,
    /// So little is charged that the product misses its band of hydrogen to carbon.
    HydrogenToCarbon,
    /// One nanomole of hydrogen atoms goes missing in an hour with a nearly empty feed tank and a dock that is out of order.
    PlantedFault,
}
impl Event {
    pub const ALL: [Self; 4] = [Self::EmptyFeed, Self::FullProduct, Self::HydrogenToCarbon, Self::PlantedFault];
    pub fn name(self) -> &'static str {
        ["empty-feed", "full-product", "hydrogen-to-carbon", "planted-fault"][self as usize]
    }
    /// Whether it has happened in a run.
    pub fn met(self, ran: &Ran) -> bool {
        match self {
            Self::EmptyFeed => ran.refusals.keys().any(|cause| cause.ends_with("LessThanOneReaction")),
            Self::HydrogenToCarbon => ran.refusals.keys().any(|cause| cause.ends_with("LessThanTenReactions")),
            // Both tanks are emptied together, and the product tank is the first to fill.
            Self::FullProduct => ran.in_outage.iter().any(|cause| cause.contains("MaximumMassExceeded")),
            // The books have to miss exactly what was taken.
            Self::PlantedFault => ran.taken > 0 && ran.stop.as_ref().is_some_and(|stop| stop.words == format!("{} nmol of element 1 are missing", ran.taken)),
        }
    }
}
impl FromStr for Event {
    type Err = String;
    fn from_str(text: &str) -> Result<Self, String> {
        Self::ALL.into_iter().find(|event| event.name() == text).ok_or(format!("there is no event {text}"))
    }
}

/// A season, in days. A step is an hour.
pub const DAYS: i64 = 30;
/// The operator's luck. In one hour out of so many the dock breaks down, and in one out of so many it is mended.
const BREAKS: u64 = 240;
const MENDED: u64 = 8;
/// While the dock works, a ship with oil and hydrogen comes in one hour out of so many, and as often one that takes all product and all residue.
const SHIPS: u64 = 8;
/// The most oil that a ship brings, in umol: what the unit takes in a day.
const LOAD: u64 = 24 * FULL_RATE;
/// The operator takes no more oil than makes four days' feed. That fits into the tank.
const ENOUGH: u64 = 4 * LOAD;
/// The product tank holds so many grams.
const PRODUCT_ROOM_G: u64 = 2_500;
/// The unit takes [`FULL_RATE`] an hour. From eight hours of feed downwards it takes an eighth of what is left.
const LOW_HOURS: u64 = 8;
/// Each micromole of fresh oil holds so many of carbon, and so many of hydrogen. Either reaction takes one.
const CARBON: u128 = 24;
const HYDROGEN: u128 = 50;
/// The planted fault needs a feed tank with less carbon than this, in umol: a thousandth of an hour's feed.
const NEARLY_EMPTY: u128 = CARBON * FULL_RATE as u128 / 1_000;

/// The bare plant with its operator.
#[derive(Clone)]
pub struct Plant<'a> {
    pub yard: Yard<'a>,
    pub ran: Ran,
    event: Event,
    /// Which events have happened.
    pub met: [bool; 4],
    /// A stop that nobody planted, or a refusal that nobody has judged.
    pub broke: Option<Stop>,
}
impl<'a> Plant<'a> {
    pub fn opening() -> Case {
        let oil_umol = 3 * LOAD as i64;
        Case { oil_umol, hydrogen_umol: oil_umol * 15 / 4, room_g: [PRODUCT_ROOM_G, 4_000], released: true, steps: Vec::new() }
    }
    pub fn planted(event: Event) -> Option<Planted> {
        (event == Event::PlantedFault).then_some(Planted::LowDuringOutage(NEARLY_EMPTY))
    }
    pub fn open(m: &'a Materials, event: Event) -> Self {
        let case = Self::opening();
        let plant = Self { yard: Yard::open(m, &case, Self::planted(event)), ran: Ran::begin(&case), event, met: [false; 4], broke: None };
        assert_eq!(plant.oil() as i64, case.oil_umol, "the oil holds another share of carbon");
        plant
    }
    pub fn digest(&self) -> Digest32 {
        self.yard.state.digest()
    }
    /// The oil in the feed tank, in umol, without what is left of the last whole one.
    fn oil(&self) -> u64 {
        (self.yard.oil()[0] / CARBON) as u64
    }
    fn hour(&self) -> Step {
        let held = self.oil();
        if held >= LOW_HOURS * FULL_RATE { Step::Hour(FULL_RATE, held - FULL_RATE) } else { Step::Hour(1, LOW_HOURS - 1) }
    }
    /// Take a step, and see whether it was an event.
    pub fn take(&mut self, step: Step) {
        if self.over() {
            return;
        }
        let at = SimTimeNs(self.ran.hours * HOUR_NS);
        let (yard, ran) = (&mut self.yard, &mut self.ran);
        match catch_unwind(AssertUnwindSafe(|| one(yard, step, ran))).unwrap_or_else(|panic| Err(Stop::panicked(at, &*panic))) {
            Ok(None) => {}
            Ok(Some(words)) => {
                if bare::judged(&words).is_none() {
                    self.broke = Some(Stop::new(at, "not judged", words.clone()));
                }
                for event in Event::ALL {
                    self.met[event as usize] |= event.met(&self.ran);
                }
            }
            Err(stop) => {
                self.ran.stop = Some(stop);
                self.met[Event::PlantedFault as usize] = Event::PlantedFault.met(&self.ran);
                if !self.met[Event::PlantedFault as usize] {
                    self.broke = self.ran.stop.clone();
                }
            }
        }
    }
}
impl Walk for Plant<'_> {
    fn step(&mut self, dice: &mut Dice) {
        if dice.one_in(if self.yard.dock_works { BREAKS } else { MENDED }) {
            self.take(Step::Dock(!self.yard.dock_works));
        }
        if self.yard.dock_works {
            if dice.one_in(SHIPS) {
                let oil = dice.upto(LOAD).min(ENOUGH.saturating_sub(self.oil())) as i64;
                if oil > 0 {
                    self.take(Step::Cargo(oil, oil * 15 / 4));
                }
            }
            if dice.one_in(SHIPS) {
                // The product is sampled and released before each lift.
                for step in [Step::Release, Step::Lift(3, 1, 0), Step::Lift(4, 1, 0)] {
                    self.take(step);
                }
            }
        }
        self.take(self.hour());
    }
    fn nearness(&self) -> i128 {
        if self.met[self.event as usize] {
            return THERE;
        }
        let [carbon, hydrogen] = self.yard.oil();
        match self.event {
            Event::EmptyFeed => -(carbon as i128),
            // First the tank has to be so empty that a charge holds less than ten reactions. From then on each charge rounds, and what is left can
            // hold ever more hydrogen for its carbon than fresh oil does. That counts, in millionths, until a charge holds less than one.
            Event::HydrogenToCarbon => match carbon / (CARBON * u128::from(LOW_HOURS)) {
                0 => 0,
                1..10 => 1 + ((hydrogen * CARBON) as i128 - (carbon * HYDROGEN) as i128).max(0) * 1_000_000 / (carbon * HYDROGEN) as i128,
                _ => -(carbon as i128),
            },
            // First the dock has to fail, and then each femtogram of product counts.
            Event::FullProduct if self.yard.dock_works => -1,
            Event::FullProduct => mass(&self.yard.state, 3) as i128,
            // First the oil has to go, and then the dock has to fail.
            Event::PlantedFault if carbon < NEARLY_EMPTY => 0,
            Event::PlantedFault => -(carbon as i128),
        }
    }
    fn over(&self) -> bool {
        self.ran.hours == 24 * DAYS || self.ran.stop.is_some() || self.broke.is_some()
    }
    fn broke(&self) -> bool {
        self.broke.is_some()
    }
}

/// The most steps that one event may cost, pilot and all.
pub const CAP: u64 = 50_000_000;
/// The fewest repeats that make an estimate.
pub const REPEATS: usize = 20;

/// What came out for an event.
#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    /// The chance in a season, and its standard error from the spread between the repeats.
    Estimate { chance: f64, error: f64 },
    /// All copies of the pilot died before the event. That is no proof that it cannot happen.
    NotReached { deepest: i128 },
    /// By the pilot it would take so many steps, and so it was not begun.
    OverTheCap { asked: u64 },
    /// So many repeats were finished, and not all. Those that were cut are the long ones, so the others alone would mislead.
    CutShort { finished: usize },
}

/// The mean of independent estimates and its standard error.
pub fn mean(chances: &[f64]) -> Verdict {
    let count = chances.len() as f64;
    let chance = chances.iter().sum::<f64>() / count;
    let spread = chances.iter().map(|one| (one - chance).powi(2)).sum::<f64>() / (count - 1.0);
    Verdict::Estimate { chance, error: (spread / count).sqrt() }
}
/// 95 in 100 such intervals hold the chance, if the mean is near to normal. The factor is Student's for 20 repeats, and a little wide for more.
/// The repeats of a rare event are lopsided: most lie below its chance and a few far above. Then fewer than 95 in 100 hold it, and those that
/// miss it mostly lie too low.
pub fn interval(chance: f64, error: f64) -> [f64; 2] {
    [(chance - 2.093 * error).max(0.0), chance + 2.093 * error]
}
/// How many times as many steps plain runs would need for the same error. `season` is the steps of one plain run.
pub fn gain(chance: f64, error: f64, season: f64, steps: u64) -> f64 {
    chance * (1.0 - chance) / error.powi(2) * season / steps as f64
}

/// The rows of one event.
#[derive(Default)]
struct Rows {
    /// Repeats, copies, and what a repeat should take.
    plan: Option<[u64; 3]>,
    deepest: i128,
    pilot_steps: u64,
    steps: u64,
    chances: BTreeMap<u64, Option<f64>>,
    broken: Vec<String>,
    /// Seasons without splitting, those that met the event, and their steps.
    plain: [u64; 3],
}
impl Rows {
    fn verdict(&self) -> Verdict {
        let Some([repeats, _, steps]) = self.plan else { return Verdict::NotReached { deepest: self.deepest } };
        let asked = self.pilot_steps + repeats * steps;
        if asked > CAP {
            return Verdict::OverTheCap { asked };
        }
        let whole: Vec<f64> = (1..=repeats).filter_map(|number| self.chances.get(&number).copied().flatten()).collect();
        if whole.len() < REPEATS || whole.len() < repeats as usize {
            return Verdict::CutShort { finished: whole.len() };
        }
        mean(&whole)
    }
}

/// What the rows say.
pub struct Summary {
    pub table: String,
    pub verdicts: BTreeMap<String, Verdict>,
    /// Nothing broke that nobody planted, and there were rows at all.
    pub fine: bool,
}

/// Read the rows. One that cannot be read is an error.
pub fn sum(text: &str) -> Result<Summary, String> {
    let mut events: BTreeMap<String, Rows> = BTreeMap::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split('\t').collect();
        let number = |text: &str| text.parse::<u64>().map_err(|_| format!("cannot read {line}"));
        let rows = events.entry((*words.get(1).ok_or("an empty row")?).to_owned()).or_default();
        match words[..] {
            ["plan", _, repeats, copies, _, a_repeat, pilot] => {
                rows.plan = Some([number(repeats)?, number(copies)?, number(a_repeat)?]);
                rows.pilot_steps = number(pilot)?;
            }
            ["stuck", _, deepest, pilot] => {
                rows.deepest = deepest.parse().map_err(|_| format!("cannot read {line}"))?;
                rows.pilot_steps = number(pilot)?;
            }
            ["repeat", _, which, copies, kept, steps, _] => {
                let kept: Vec<u32> = kept.split(',').map(|kept| kept.parse().map_err(|_| format!("cannot read {line}"))).collect::<Result<_, _>>()?;
                rows.steps += number(steps)?;
                rows.chances.insert(number(which)?, Some(chance(&kept, number(copies)? as u32)));
            }
            ["cut", _, which, steps] => {
                rows.steps += number(steps)?;
                rows.chances.insert(number(which)?, None);
            }
            ["plain", _, seasons, times, steps] => {
                for (sum, more) in rows.plain.iter_mut().zip([seasons, times, steps]) {
                    *sum += number(more)?;
                }
            }
            ["broke", _, which, way, words] => rows.broken.push(format!("repeat {which}, copy {way}: {words}")),
            _ => return Err(format!("cannot read {line}")),
        }
    }
    let mut table = String::from("event,verdict,chance,low,high,relative_error,repeats,copies,steps,gain,plain_seasons,plain_times,plain_steps\n");
    let (mut verdicts, mut fine) = (BTreeMap::new(), !events.is_empty());
    for (event, rows) in events {
        let verdict = rows.verdict();
        let steps = rows.pilot_steps + rows.steps;
        let told = match verdict {
            Verdict::Estimate { chance, error } => {
                let [low, high] = interval(chance, error);
                let gain = gain(chance, error, 24.0 * DAYS as f64, steps);
                Some((format!("estimate,{chance:.3e},{low:.3e},{high:.3e},{:.3}", error / chance), format!("{gain:.0}")))
            }
            Verdict::NotReached { deepest } => Some((format!("not reached beyond {deepest},,,,"), String::new())),
            Verdict::OverTheCap { asked } => Some((format!("over the cap: asks for {asked} steps,,,,"), String::new())),
            Verdict::CutShort { finished } => Some((format!("cut short after {finished} repeats,,,,"), String::new())),
        };
        let (told, gain) = told.expect("a verdict");
        let [repeats, copies, _] = rows.plan.unwrap_or_default();
        let [seasons, times, plain] = rows.plain;
        writeln!(table, "{event},{told},{repeats},{copies},{steps},{gain},{seasons},{times},{plain}").expect("text");
        for what in &rows.broken {
            fine = false;
            writeln!(table, "# {event} broke: {what}").expect("text");
        }
        verdicts.insert(event, verdict);
    }
    Ok(Summary { table, verdicts, fine })
}

fn joined<T: Display>(list: &[T]) -> String {
    list.iter().map(T::to_string).collect::<Vec<_>>().join(",")
}
fn list<T: FromStr>(text: &str) -> Result<Vec<T>, String> {
    text.split(',').map(|one| one.parse().map_err(|_| format!("cannot read {one}"))).collect()
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |text: &str| text.parse::<u64>().map_err(|_| format!("not a number: {text}"));
    let m = Materials::new();
    std::panic::set_hook(Box::new(|_| {}));
    let broke = |event: &str, which: &str, copies: &[Copied<Plant<'_>>]| {
        for copy in copies {
            let stop = copy.walk.broke.as_ref().expect("what broke");
            println!("broke\t{event}\t{which}\t{}\t{}", joined(&copy.way), stop.words.replace(['\n', '\t'], " "));
        }
    };
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["chain", repeats] => {
            let found = pilot(&Tank::full(), "chain", 100);
            let mut steps = found.steps;
            let chances: Vec<f64> = (1..=number(repeats)?)
                .map(|which| {
                    let done = repeat(&Tank::full(), "chain", which, &found.plan, u64::MAX, Luck::OfItsOwn).expect("no limit");
                    steps += done.steps;
                    chance(&done.kept, found.plan.copies)
                })
                .collect();
            let Verdict::Estimate { chance, error } = mean(&chances) else { unreachable!("a mean is an estimate") };
            let gain = gain(chance, error, f64::from(Tank::DAYS), steps);
            println!("exact,mean,standard_error,errors_apart,repeats,levels,steps,gain");
            let apart = (chance - Tank::exact()) / error;
            println!("{:.4e},{chance:.4e},{error:.1e},{apart:.2},{repeats},{},{steps},{gain:.0}", Tank::exact(), found.plan.levels.len());
            Ok(())
        }
        ["pilot", event, copies, repeats] => {
            let kind: Event = event.parse()?;
            let found = pilot(&Plant::open(&m, kind), event, number(copies)? as u32);
            broke(event, "pilot", &found.broken);
            if found.there {
                println!("plan\t{event}\t{repeats}\t{copies}\t{}\t{}\t{}", joined(&found.plan.levels), found.steps_a_repeat, found.steps);
            } else {
                let deepest = found.plan.levels.last().copied().unwrap_or(Plant::open(&m, kind).nearness());
                println!("stuck\t{event}\t{deepest}\t{}", found.steps);
            }
            Ok(())
        }
        ["repeat", event, first, last, copies, levels, most] => {
            let start = Plant::open(&m, event.parse()?);
            let plan = Plan { levels: list(levels)?, copies: number(copies)? as u32 };
            for which in number(first)?..=number(last)? {
                match repeat(&start, event, which, &plan, number(most)?, Luck::OfItsOwn) {
                    None => println!("cut\t{event}\t{which}\t{most}"),
                    Some(done) => {
                        broke(event, &which.to_string(), &done.broken);
                        let way = done.there.first().map_or("-".into(), |copy| joined(&copy.way));
                        println!("repeat\t{event}\t{which}\t{copies}\t{}\t{}\t{way}", joined(&done.kept), done.steps);
                    }
                }
            }
            Ok(())
        }
        ["plain", event, first, last] => {
            let kind: Event = event.parse()?;
            let start = Plant::open(&m, kind);
            let (first, last) = (number(first)?, number(last)?);
            let (mut met, mut steps) = ([0u64; 4], 0);
            for which in first..=last {
                let (mut plant, mut dice) = (start.clone(), Dice::of(which, "splitting/plain"));
                while !plant.over() {
                    plant.step(&mut dice);
                    steps += 1;
                }
                met.iter_mut().zip(plant.met).for_each(|(sum, met)| *sum += u64::from(met));
                if let Some(stop) = plant.broke {
                    println!("broke\t{event}\tplain\t{which}\t{}", stop.words.replace(['\n', '\t'], " "));
                }
            }
            // The plant without a planted fault meets all three others in the same seasons.
            for other in Event::ALL.iter().filter(|other| **other == kind || kind != Event::PlantedFault && **other != Event::PlantedFault) {
                println!("plain\t{}\t{}\t{}\t{steps}", other.name(), last - first + 1, met[*other as usize]);
            }
            Ok(())
        }
        ["sum", ref files @ ..] if !files.is_empty() => {
            let texts: Result<Vec<_>, _> = files.iter().map(std::fs::read_to_string).collect();
            let Summary { table, fine, .. } = sum(&texts.map_err(|error| error.to_string())?.concat())?;
            print!("{table}");
            if fine { Ok(()) } else { Err("something broke that nobody planted or judged".into()) }
        }
        ["case", event, which, way, copies, levels, workers] => {
            let kind: Event = event.parse()?;
            let levels: Vec<i128> = list(levels)?;
            let plant = replay(&Plant::open(&m, kind), event, number(which)?, &levels, &list(way)?);
            if plant.nearness() < THERE {
                return Err(format!("copy {way} of repeat {which} does not lead to {event}"));
            }
            let (case, tries) = bare::shrink(&m, &plant.ran.case, &|ran| kind.met(ran), Plant::planted(kind), number(workers)? as usize);
            println!("# {event}");
            println!("# repeat {which}, copies {way} of {copies}, {} steps shortened in {tries} tries\n{case}", plant.ran.case.steps.len());
            Ok(())
        }
        _ => Err("usage: provisional_splitting chain REPEATS | pilot EVENT COPIES REPEATS | repeat EVENT FIRST LAST COPIES LEVELS MOST | \
                  plain EVENT FIRST LAST | sum FILE... | case EVENT REPEAT WAY COPIES LEVELS WORKERS"
            .into()),
    }
}
