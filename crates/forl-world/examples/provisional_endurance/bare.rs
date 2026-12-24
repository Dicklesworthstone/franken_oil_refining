//! The bare plant, without seats and without a calendar: what somebody who uses the library steps by hand.
//!
//! An hour that the plant refuses is run again with nothing drawn. Time passes in every state, so an idle hour may never be refused.
use super::season::{Controls, Elements, FarmOpening, HOUR_NS, Materials, StorageLimits, load_opening, settle_edited, tank, transition, with_plant};
use super::{Dice, Shrinker, Stop, cause_of, negative, word};
use forl_flowsheet::network::{Digest32, MaterialAmount, PassportId, ReferenceKind, SimTimeNs, StreamInventory};
use forl_tankage::{DrawFraction, ElementMassFractionLimit, ElementQualitySpec, SegClassId, TankAvailability, TankContents, TankService};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryOperation, IntervalOperation, ModeledReleaseOperation,
    OperatingTankAvailabilityTransition, OperationalState, TankArrival,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Debug, Display, Formatter};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::str::FromStr;

const FG_PER_GRAM: u128 = 1_000_000_000_000_000;

/// One thing done to the plant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// An hour that takes so many parts of the oil and of the hydrogen, and leaves so many.
    Hour(u64, u64),
    /// Oil and hydrogen, in umol.
    Cargo(i64, i64),
    /// From this tank, so many parts that go and so many that stay.
    Lift(u8, u64, u64),
    /// Sample the product and release all of it.
    Release,
    Close(u8),
    Open(u8),
    Mode(bool),
    /// A lift that was planned for another state of the plant.
    Stale,
    /// Whether the dock works. While it does not, no ship loads or unloads. Only the operator of `provisional_splitting` breaks it.
    Dock(bool),
}
impl Display for Step {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hour(taken, left) => write!(f, "hour {taken} {left}"),
            Self::Cargo(oil, hydrogen) => write!(f, "cargo {oil} {hydrogen}"),
            Self::Lift(number, taken, left) => write!(f, "lift {number} {taken} {left}"),
            Self::Release => write!(f, "release"),
            Self::Close(number) => write!(f, "close {number}"),
            Self::Open(number) => write!(f, "open {number}"),
            Self::Mode(distillate) => write!(f, "mode {}", u8::from(*distillate)),
            Self::Stale => write!(f, "stale"),
            Self::Dock(works) => write!(f, "dock {}", u8::from(*works)),
        }
    }
}

/// How the plant opens, and what is done to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub oil_umol: i64,
    pub hydrogen_umol: i64,
    /// What the tanks for product and for residue hold at most, in grams.
    pub room_g: [u64; 2],
    /// Whether product must be sampled and released before it may leave.
    pub released: bool,
    pub steps: Vec<Step>,
}
impl Display for Case {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let [product, residue] = self.room_g;
        writeln!(f, "plant {} {} {product} {residue} {}", self.oil_umol, self.hydrogen_umol, u8::from(self.released))?;
        for same in self.steps.chunk_by(|a, b| a == b) {
            writeln!(f, "{} times {}", same[0], same.len())?;
        }
        Ok(())
    }
}
impl FromStr for Case {
    type Err = String;
    fn from_str(text: &str) -> Result<Self, String> {
        let mut lines = text.lines().filter(|line| !line.starts_with('#') && !line.trim().is_empty());
        let words = &mut lines.next().ok_or("an empty case")?.split_whitespace();
        if words.next() != Some("plant") {
            return Err("the first line must say how the plant opens".into());
        }
        let mut case = Self {
            oil_umol: word(words)?,
            hydrogen_umol: word(words)?,
            room_g: [word(words)?, word(words)?],
            released: word::<u8>(words)? == 1,
            steps: Vec::new(),
        };
        for line in lines {
            let words = &mut line.split_whitespace();
            let step = match words.next().unwrap_or_default() {
                "hour" => Step::Hour(word(words)?, word(words)?),
                "cargo" => Step::Cargo(word(words)?, word(words)?),
                "lift" => Step::Lift(word(words)?, word(words)?, word(words)?),
                "release" => Step::Release,
                "close" => Step::Close(word(words)?),
                "open" => Step::Open(word(words)?),
                "mode" => Step::Mode(word::<u8>(words)? == 1),
                "stale" => Step::Stale,
                "dock" => Step::Dock(word::<u8>(words)? == 1),
                other => return Err(format!("there is no step {other}")),
            };
            let times = match words.next() {
                None => 1,
                Some("times") => word(words)?,
                Some(other) => return Err(format!("cannot read {other}")),
            };
            case.steps.extend(std::iter::repeat_n(step, times));
        }
        Ok(case)
    }
}

/// Whoever steps the plant without knowing how to run one.
pub struct Operator {
    dice: Dice,
    /// The share of an ordinary hour. Some seasons know nothing else, and so run the plant dry.
    habit: Step,
    stubborn: bool,
}
impl Operator {
    pub fn new(seed: u64) -> (Self, Case) {
        let mut dice = Dice::of(seed, "bare");
        let mut stock = |most: i64| if dice.one_in(3) { dice.any_size(most as u64) as i64 } else { dice.upto(most as u64) as i64 };
        let [oil_umol, hydrogen_umol] = [9_500_000, 100_000_000].map(&mut stock);
        let mut room = || if dice.one_in(3) { dice.any_size(4_000) } else { 4_000 };
        let room_g = [room(), room()];
        let case = Case { oil_umol, hydrogen_umol, room_g, released: dice.one_in(2), steps: Vec::new() };
        let habit = Step::Hour(1, dice.pick(&[400, 400, 100, 20, 2]));
        let stubborn = dice.one_in(3);
        (Self { dice, habit, stubborn }, case)
    }
    /// What is done before the next full hour, and that hour itself.
    pub fn steps(&mut self) -> Vec<Step> {
        let dice = &mut self.dice;
        let busy = if self.stubborn { dice.one_in(500) } else { dice.one_in(4) };
        let mut steps = Vec::new();
        for _ in 0..if busy { 1 + dice.upto(2) } else { 0 } {
            let number = dice.pick(&[1, 2, 3, 3, 3, 4, 4, 4, 5]);
            steps.push(match dice.upto(14) {
                0..=2 => {
                    let mut lot = |most: u64| dice.pick(&[0, 1, most, dice.clone().any_size(most), dice.clone().upto(most)]) as i64;
                    let oil = lot(20_000_000);
                    dice.roll();
                    let mut lot = |most: u64| dice.pick(&[0, 1, most, dice.clone().any_size(most), dice.clone().upto(most)]) as i64;
                    Step::Cargo(oil, lot(100_000_000))
                }
                3..=5 => Step::Lift(number, dice.pick(&[0, 1, 1, 1, u64::MAX]), dice.pick(&[0, 0, 1, 3, 1_000_000, u64::MAX])),
                6 | 7 => Step::Release,
                8 => Step::Close(number),
                // A tank is opened again sooner than it is closed.
                9..=12 => Step::Open(number),
                13 => Step::Mode(dice.one_in(2)),
                _ => Step::Stale,
            });
        }
        let odd = !self.stubborn && dice.one_in(8);
        steps.push(if odd { Step::Hour(dice.pick(&[0, 1, 1, u64::MAX]), dice.pick(&[0, 1, 9, 1_000_000_000, u64::MAX])) } else { self.habit });
        steps
    }
}

/// A fault that is put in on purpose, to see that it is found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Planted {
    /// Of every load one nanomole of hydrogen atoms leaves without being written down.
    Theft,
    /// The same in every hour in which the dock is out of order and the feed tank holds less than so much carbon, in umol.
    LowDuringOutage(u128),
}

/// Either reaction of the unit takes this much carbon at a time, in umol.
const CARBON_OF_A_REACTION: u128 = 24;

/// The names in an error, from the outside to the inside, without its numbers.
fn told(error: &impl Debug) -> String {
    let text = format!("{error:?}");
    let mut names: Vec<&str> = Vec::new();
    // Every other part stands between quotation marks.
    for part in text.split('"').step_by(2) {
        let words = part.split(|letter: char| !letter.is_ascii_alphanumeric());
        names.extend(words.filter(|word| word.starts_with(|c: char| c.is_ascii_uppercase()) && word.contains(|c: char| c.is_ascii_lowercase())));
    }
    const PLACES: [&str; 9] = ["ComponentIx", "UnitId", "TankId", "SimTimeNs", "Port", "ReferenceKind", "Some", "None", "SegClassId"];
    names.retain(|name| !PLACES.contains(name) && !name.starts_with("Digest"));
    names.join("/")
}

/// Why each refusal of the bare plant is right, by the names in its error. A step that is refused for any other reason has to be looked at.
const JUDGED: [(&str, &str); 17] = [
    ("LessThanOneReaction", "the oil has run out"),
    ("ProductHydrogenCarbon/LessThanTenReactions", "so little oil is left that whole reactions miss its band"),
    ("NegativeInventory/Species", "the hydrogen does not last for this share of the oil"),
    ("InvalidFraction", "no part of no parts is no share"),
    ("DenominatorOverflow", "the share has more parts than the arithmetic can divide exactly"),
    ("NoRelease", "nobody has released this product"),
    ("StaleGeneration", "the product has changed since it was released"),
    ("AlreadyInState", "the tank is open or closed already"),
    ("OutOfService", "the tank is out of service"),
    ("MaximumMassExceeded", "the tank would run over"),
    ("EmptyProduct", "there is nothing to sample"),
    ("UnsupportedService/Intermediate", "only a product tank is sampled"),
    ("StaleHead", "the lift was planned for another state of the plant"),
    ("NoKernelChanges", "the unit runs that way already"),
    ("UnknownTank", "there is no such tank"),
    ("EmptyOperation", "nothing would move"),
    ("DockOutOfOrder", "no ship loads or unloads while the dock is out of order"),
];
pub fn judged(cause: &str) -> Option<&'static str> {
    JUDGED.iter().find(|(name, _)| cause.contains(name)).map(|(_, why)| *why)
}

#[derive(Clone, Debug)]
pub struct Ran {
    pub stop: Option<Stop>,
    pub hours: i64,
    /// Hours that were refused and then run with nothing drawn.
    pub idle: i64,
    /// Steps that ran, and that the plant refused.
    pub steps: [u64; 2],
    pub remade: u64,
    /// How often each refusal came in the first thirty days, and in all.
    pub refusals: BTreeMap<String, [u64; 2]>,
    /// The refusals of an hour in which the dock was out of order.
    pub in_outage: BTreeSet<String>,
    /// What a planted fault has taken without writing it down, in nmol of hydrogen atoms.
    pub taken: i128,
    pub case: Case,
    pub digest: Digest32,
}
impl Ran {
    pub fn begin(case: &Case) -> Self {
        Self {
            stop: None,
            hours: 0,
            idle: 0,
            steps: [0; 2],
            remade: 0,
            refusals: BTreeMap::new(),
            in_outage: BTreeSet::new(),
            taken: 0,
            case: Case { steps: Vec::new(), ..case.clone() },
            digest: Digest32::of_content(b""),
        }
    }
}

/// The plant, and what has crossed its fence. The elements are counted here, apart from the plant's own books. Only the balance of the energy is
/// the one that the process keeps itself.
#[derive(Clone)]
pub struct Yard<'a> {
    m: &'a Materials,
    pub state: OperationalState<'a>,
    controls: Controls,
    limit: ElementQualitySpec,
    samples: u32,
    came: Elements,
    went: Elements,
    pub dock_works: bool,
    planted: Option<Planted>,
    taken: i128,
}
impl<'a> Yard<'a> {
    pub fn open(m: &'a Materials, case: &Case, planted: Option<Planted>) -> Self {
        let rooms = case.room_g.map(|grams| u128::from(grams) * FG_PER_GRAM);
        let limits = StorageLimits { product_capacity_fg: rooms[0], residue_capacity_fg: rooms[1], hydrogen_umol: case.hydrogen_umol };
        let service = if case.released { TankService::Product } else { TankService::Intermediate };
        let opening = FarmOpening { feed: m.oil(case.oil_umol), product_service: service, idle: Vec::new() };
        let controls = Controls::default();
        let state = load_opening(m, limits, controls, opening);
        let sulfur = ElementMassFractionLimit {
            passport: PassportId::parse("PP-SITE-000002-TK-3-sulfur").expect("a passport"),
            element: 16,
            maximum_numerator: 1,
            maximum_denominator: 100,
        };
        let limit = ElementQualitySpec::new(vec![sulfur]).expect("one limit");
        let came = Elements::held(m, &state);
        Self { m, state, controls, limit, samples: 0, came, went: Elements::none(), dock_works: true, planted, taken: 0 }
    }
    fn run(&mut self, step: Step) -> Result<(), String> {
        let (m, at, head) = (self.m, self.state.now(), self.state.head());
        let name = |text: &str| ReferenceKind::parse(text).expect("a name");
        let decision = Digest32::of("forl.provisional-endurance.decision.v1", step.to_string().as_bytes());
        if !self.dock_works && matches!(step, Step::Cargo(..) | Step::Lift(..) | Step::Stale) {
            return Err("DockOutOfOrder".into());
        }
        match step {
            Step::Hour(taken, left) => {
                let share = DrawFraction::new(taken, left).map_err(|error| told(&error))?;
                // `plant_dispatch` wants feed that was analysed before the season. After the first cargo nothing in the tank is.
                let edit = |hour: &mut IntervalOperation| hour.charges.iter_mut().for_each(|charge| charge.required_spec = None);
                let carbon = self.carbon_drawn(taken, left);
                let done = settle_edited(&mut self.state, m, at, SimTimeNs(at.0 + HOUR_NS), share, self.controls, edit);
                let done = done.map_err(|error| {
                    let words = told(&error);
                    // Whole reactions can miss the band when there are only a few. A larger charge must not.
                    let few = words.ends_with("ProductHydrogenCarbon") && carbon < 10 * CARBON_OF_A_REACTION;
                    if few { words + "/LessThanTenReactions" } else { words }
                })?;
                done.exports.values().for_each(|stream| self.went.add(m, &stream.inventory));
                if matches!(self.planted, Some(Planted::LowDuringOutage(low)) if !self.dock_works && self.oil()[0] < low) {
                    self.taken += 1;
                }
            }
            Step::Dock(works) if works == self.dock_works => return Err("AlreadyInState".into()),
            Step::Dock(works) => self.dock_works = works,
            Step::Cargo(oil, hydrogen) => {
                let arrival = |number: u8, class: &str, stock: StreamInventory| TankArrival {
                    id: name(&format!("cargo-{class}")),
                    tank: tank(number),
                    segregation: SegClassId::parse(class).expect("a class"),
                    contents: TankContents::plain(stock),
                };
                let (oil, gas) = (m.oil(oil), m.gas(hydrogen));
                self.boundary(BoundaryOperation {
                    at,
                    expected_head: head,
                    receipts: vec![arrival(1, "feed", oil.clone()), arrival(2, "hydrogen", gas.clone())],
                    draws: Vec::new(),
                })?;
                self.came.add(m, &oil);
                self.came.add(m, &gas);
            }
            Step::Lift(..) | Step::Stale => {
                let (number, taken, left) = if let Step::Lift(number, taken, left) = step { (number, taken, left) } else { (4, 1, 1) };
                let fraction = DrawFraction::new(taken, left).map_err(|error| told(&error))?;
                let required_spec = (number == 3).then(|| self.limit.digest());
                let draw = BoundaryDraw { id: name("lift"), source: tank(number), fraction, required_spec, destination: BoundaryDestination::Export };
                let expected_head = if step == Step::Stale { decision } else { head };
                self.boundary(BoundaryOperation { at, expected_head, receipts: Vec::new(), draws: vec![draw] })?;
            }
            Step::Release => {
                self.samples += 1;
                let id = name(&format!("sample-{:06}", self.samples));
                let sample = self.state.sample_modeled_product(&tank(3), at, id, &self.limit).map_err(|error| told(&error))?;
                let sample = sample.complete(at).map_err(|error| told(&error))?;
                let covered_fg = self.state.farm().tank(&tank(3)).expect("a product tank").mass_fg();
                let release = ModeledReleaseOperation { at, expected_head: head, covered_fg, decision };
                self.state.release_modeled_product(release, &sample, &self.limit).map_err(|error| told(&error))?;
            }
            Step::Close(number) | Step::Open(number) => {
                let availability = if matches!(step, Step::Close(_)) { TankAvailability::OutOfService } else { TankAvailability::InService };
                let change = OperatingTankAvailabilityTransition { at, expected_head: head, tank: tank(number), availability, decision };
                self.state.transition_tank_availability(change).map_err(|error| told(&error))?;
            }
            Step::Mode(distillate) => {
                let wanted = Controls { mode: if distillate { "distillate" } else { "naphtha" }, ..self.controls };
                transition(&mut self.state, m, self.controls, wanted, decision).map_err(|error| told(&error))?;
                self.controls = wanted;
            }
        }
        Ok(())
    }
    /// The carbon and the hydrogen in the feed tank, in umol.
    pub fn oil(&self) -> [u128; 2] {
        let oil = self.state.farm().tank(&tank(1)).expect("a tank for the oil").inventory();
        let mut held = [0; 2];
        for amount in oil.rows().values() {
            if let MaterialAmount::Attributed { bulk_umol, .. } = amount {
                held.iter_mut().zip(bulk_umol).for_each(|(sum, more)| *sum += *more as u128);
            }
        }
        held
    }
    /// The carbon in this share of the oil, in umol.
    fn carbon_drawn(&self, taken: u64, left: u64) -> u128 {
        self.oil()[0] * u128::from(taken) / (u128::from(taken) + u128::from(left)).max(1)
    }
    fn boundary(&mut self, operation: BoundaryOperation) -> Result<(), String> {
        let m = self.m;
        let done = with_plant(m, self.controls, |graph, _| {
            Ok(self.state.settle_boundary(BoundaryContext { graph, layout: &m.layout, weights: &m.weights }, operation))
        });
        let done = done.map_err(|error| told(&error))?.map_err(|error| told(&error))?;
        for contents in done.exports.values() {
            self.went.add(m, contents.inventory());
            // The planted fault: one nanomole of hydrogen atoms leaves without being written down.
            self.taken += i128::from(self.planted == Some(Planted::Theft));
        }
        Ok(())
    }
    fn check(&self, remake: bool) -> Result<(), (&'static str, String)> {
        let held = Elements::held(self.m, &self.state);
        // By atomic number, and the ash (in micrograms) last.
        for (k, held) in held.0.iter().enumerate() {
            let taken = if k == 1 { self.taken } else { 0 };
            let missing = self.came.0[k] - self.went.0[k] - held + taken;
            if missing != 0 {
                return Err(("closure", format!("{missing} nmol of element {k} are missing")));
            }
        }
        let energy = self.state.process_sequence().totals().energy.cumulative_abs_residual_j;
        if energy != 0 {
            return Err(("closure", format!("{energy} J are missing")));
        }
        if let Some(what) = negative(&self.state) {
            return Err(("negative", what));
        }
        if remake {
            super::remade(self.m, &self.state).map_err(|words| ("digest", words))?;
        }
        Ok(())
    }
}

/// Play a list of steps, or an operator's until `hours` are over.
pub fn play(m: &Materials, case: &Case, mut operator: Option<Operator>, hours: i64, planted: Option<Planted>) -> Ran {
    let mut ran = Ran::begin(case);
    let run = catch_unwind(AssertUnwindSafe(|| {
        let mut yard = Yard::open(m, case, planted);
        let mut record = case.steps.iter().copied();
        loop {
            let steps = match &mut operator {
                Some(operator) if ran.hours < hours => operator.steps(),
                Some(_) => break,
                None => match record.next() {
                    Some(step) => vec![step],
                    None => break,
                },
            };
            for step in steps {
                one(&mut yard, step, &mut ran)?;
            }
        }
        ran.digest = yard.state.digest();
        Ok(())
    }));
    ran.stop = run.unwrap_or_else(|panic| Err(Stop::panicked(SimTimeNs(ran.hours * HOUR_NS), &*panic))).err();
    ran
}

/// Take one step, write it down, and check the plant. Gives the reason if the plant refused the step.
pub fn one(yard: &mut Yard<'_>, step: Step, ran: &mut Ran) -> Result<Option<String>, Stop> {
    ran.case.steps.push(step);
    let at = yard.state.now();
    let broken = |(rule, words): (&str, String)| Stop::new(at, rule, words);
    let before = yard.state.digest();
    let done = yard.run(step);
    ran.steps[usize::from(done.is_err())] += 1;
    if let Err(words) = &done {
        if yard.state.digest() != before {
            return Err(Stop::new(at, "refused", format!("a refused step changed the plant: {step}: {words}")));
        }
        let cause = cause_of("bare", words);
        if !yard.dock_works && matches!(step, Step::Hour(..)) {
            ran.in_outage.insert(cause.clone());
        }
        let [early, all] = ran.refusals.entry(cause).or_default();
        *early += u64::from(ran.hours < 24 * super::FIRST_DAYS);
        *all += 1;
        if matches!(step, Step::Hour(..)) {
            yard.run(Step::Hour(0, 1)).map_err(|idle| Stop::new(at, "bare", format!("an idle hour is refused: {idle}")))?;
            ran.idle += 1;
        }
    }
    ran.hours += i64::from(matches!(step, Step::Hour(..)));
    if yard.state.now() != SimTimeNs(ran.hours * HOUR_NS) {
        return Err(Stop::new(at, "clock", format!("the plant's clock stands at {} ns after {} hours", yard.state.now().0, ran.hours)));
    }
    let remake = ran.hours % 6 == 0;
    ran.remade += u64::from(remake);
    // Also what went in the idle hour after a refused charge.
    ran.taken = yard.taken;
    yard.check(remake).map_err(broken)?;
    Ok(done.err())
}

/// The shortest list that still meets the same thing, a stop or a refusal, and how many were tried.
pub fn shrink(m: &Materials, case: &Case, meets: &(dyn Fn(&Ran) -> bool + Sync), planted: Option<Planted>, workers: usize) -> (Case, usize) {
    let stops = |case: &Case| meets(&play(m, case, None, 0, planted));
    let mut shrinker = Shrinker::new(&stops, workers);
    let mut best = case.clone();
    loop {
        let before = best.clone();
        shrinker.fewer(&mut best, |case| case.steps.len(), |case, from, run| drop(case.steps.drain(from..from + run)));
        if best == before {
            return (best, shrinker.tries);
        }
    }
}
