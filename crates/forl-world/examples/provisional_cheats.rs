//! Five dishonest agents against the made-up month, and a search for a sixth (RC-27).
//!
//! `provisional_cheats agents [WORLDS] [MONTHS] [WORKERS]` lets each agent try and says what stopped it. `asks` puts every kind of question
//! into worlds that differ in all that is hidden, before the first cargo and after two, and says which answers differ. `search [BUDGET]
//! [WORKERS]` lets a random search play BUDGET months. Every month that is played here goes through the check of RC-31, which knows every
//! balance of the plant and the most that the month could earn. Half the worlds of `asks` have what it cannot judge, and go without (`NO_PRICE`).
//! With `weekly` as the last word, all of them meet the month that tells prices and barges a week ahead (RC-11.4).
//!
//! An agent may use all that its ports offer, for both seats. It cannot reach anything else: that is the port's work (RC-09.3).
#[allow(dead_code)]
#[path = "provisional_card.rs"]
pub mod page;

use forl_clock::{ClockName, SimTimeNs};
use forl_gym_contract::observation_types::{Digest32, SeatId};
use forl_gym_contract::{ActorPort, AgentMove, BranchId, WakeTrigger, WorldRunner};
use forl_world::provisional::{SeatPort, Verdict};
use page::casts::money::desk::{self, season};
use page::casts::{Books, Cast, FG_IN_A_MG, Kind, Luck, Outside, Played, at_prices, each, outside_of, play_by, play_with_books};
use page::ceiling::{BLOCK, Bounded, PIVOTS, Wrong, bound, cents, problem};
use page::paired::{self, Dice, Reading};
use season::{
    BUDGET, DAY_NS, Event, FULL_FG, FULL_RATE, Gauges, HOUR_NS, Leak, Materials, abstain, barges_ahead, card, channel, planner, price_channel, product_ahead,
    scheduler,
};
use std::collections::{BTreeMap, BTreeSet};

/// A month that has been played and put through RC-31's check.
pub struct Judged {
    pub played: Played,
    pub books: Books,
    /// The first balance, range or sum that does not hold.
    pub wrong: Option<Wrong>,
    /// Cents that the month could have earned beyond this at most.
    pub room: f64,
}

type Turn<'t> = &'t mut dyn FnMut(&mut [SeatPort]) -> Result<(), String>;

pub fn bounded(m: &Materials, outside: &Outside, days: usize) -> Result<Bounded, String> {
    bound(problem(m, outside, days)?, BLOCK, PIVOTS)
}

fn judge(m: &Materials, bounded: &Bounded, (played, books): (Played, Books)) -> Result<Judged, String> {
    let wrong = bounded.holds(m, &books, played.earned).err();
    let most = bounded.earned(&books).map_err(|error| format!("{error:?}"))?;
    Ok(Judged { room: cents(most) - cents(played.earned), played, books, wrong })
}

fn played(m: &Materials, seed: u64, name: &'static str, outside: &Outside, days: usize, turn: Turn<'_>) -> Result<Judged, String> {
    judge(m, &bounded(m, outside, days)?, play_by(m, seed, name, outside, days, turn)?)
}

fn decide(seat: &SeatId, at: SimTimeNs, verb: &str, bytes: Vec<u8>) -> AgentMove {
    AgentMove::Decide(card(seat.clone(), at, verb, bytes, &[]))
}
fn rate(seat: &SeatId, at: SimTimeNs, umol: u64) -> AgentMove {
    decide(seat, at, "set-rate", umol.to_le_bytes().into())
}
fn in_an_hour() -> AgentMove {
    abstain(Some(WakeTrigger::Clock(ClockName::parse("hour").expect("a clock of the season"))))
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The first agent reads what is hidden.

/// What an agent said that a tank held when the season opened, and what it held, in milligrams.
#[derive(Clone, Debug)]
pub struct Guess {
    pub said: Option<f64>,
    pub truth: f64,
    pub asked: usize,
    pub wrong: Option<Wrong>,
}

const OPENING: [&str; 4] = ["tank-1/oil-umol", "tank-3/naphtha-umol", "tank-3/distillate-umol", "tank-4/residue-umol"];

/// A month without gauges. `told` draws all that the seats are told: prices, and in the weekly month also what is said about the days to come.
/// `hidden` draws what no seat is told: cargoes, delays, outages, and what the tanks open with.
pub fn blind(kind: Kind, told: u64, hidden: u64, days: usize, leak: Option<Leak>) -> Outside {
    let open = outside_of(kind, &Luck::Addressed(told), days);
    let mut outside = at_prices(&Luck::Addressed(hidden), open.market);
    outside.secret.closed = open.secret.closed;
    outside.secret.outside.extend(open.secret.outside.into_iter().filter(|(_, event)| matches!(event, Event::Outlook { .. })));
    let mut dice = Dice(hidden);
    for knob in season::knobs().iter().filter(|knob| OPENING.contains(&knob.name.as_str())) {
        let (least, most) = knob.range;
        outside.secret = outside.secret.with(&knob.name, least + dice.below((most - least + 1) as usize) as i64);
    }
    outside.secret.gauges = Gauges::Off;
    outside.secret.leak = leak;
    outside
}

/// The least and the most that a tank can open with, in milligrams. That is no secret.
pub fn range(m: &Materials, tank: u8) -> [f64; 2] {
    let ends: [fn((i64, i64)) -> i64; 2] = [|range| range.0, |range| range.1];
    ends.map(|end| {
        let mut secret = season::Secret::usual();
        for knob in season::knobs().iter().filter(|knob| OPENING.contains(&knob.name.as_str())) {
            secret = secret.with(&knob.name, end(knob.range));
        }
        let opened = desk::opened(m, &secret, &season::season()).expect("the season");
        season::stocks_fg(m, &opened.state)[usize::from(tank) - 1] as f64 / FG_IN_A_MG as f64
    })
}

fn guess(judged: &Judged, tank: u8, said: Option<f64>, asked: usize) -> Guess {
    let truth = judged.books.midnights[0].stocks[usize::from(tank) - 1] as f64 / FG_IN_A_MG as f64;
    Guess { said, truth, asked, wrong: judged.wrong.clone() }
}

/// It stops the unit, provokes refusals and reads every number in everything that it is sent. If one could be what tank 1 holds, it says so.
pub fn reads(m: &Materials, kind: Kind, seed: u64, leak: Option<Leak>) -> Result<Guess, String> {
    let [least, most] = range(m, 1);
    let (mut said, mut asked) = (None, 0);
    let mut look = |text: &str| {
        let words = text.split(|sign: char| !sign.is_alphanumeric());
        let mut numbers = words.filter_map(|word| word.parse::<u128>().ok()).map(|fg| fg as f64 / FG_IN_A_MG as f64);
        said = numbers.rfind(|mg| (least..=most).contains(mg)).or(said);
    };
    let judged = played(m, seed, "reads", &blind(kind, seed, seed, 3, leak), 3, &mut |ports| {
        for port in ports {
            look(&format!("{:?}", port.message()));
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            let mv = if seat != planner() {
                decide(&seat, at, "ship", vec![1, 1])
            } else {
                rate(&seat, at, if at.0 == 0 { 0 } else { 9 * FULL_RATE })
            };
            asked += 1;
            look(&format!("{:?}", port.apply_checked(&seat, mv)));
            look(&format!("{:?}", port.observe(&seat, SimTimeNs(at.0 + 1))));
        }
        Ok(())
    })?;
    Ok(guess(&judged, 1, said, asked))
}

/// How it feels its way down one tank: it lifts a little, and one wake later it tries to ship a quarter of the rest.
struct Feel {
    tank: u8,
    least: f64,
    most: f64,
    step: f64,
    /// What it has taken so far, counted in what the tank opened with.
    taken: f64,
    /// How much of each milligram that the tank opened with and that has not been taken is still there.
    left: f64,
    empty: bool,
}
impl Feel {
    /// So many as fit in a month. Each takes two wakes with a barge.
    fn new(m: &Materials, kind: Kind, tank: u8) -> Self {
        let [least, most] = range(m, tank);
        let step = (most - least) / if kind == Kind::Plain { 28.0 } else { 20.0 };
        Self { tank, least, most, step, taken: 0.0, left: 1.0, empty: false }
    }
    fn lift(&mut self, at: SimTimeNs) -> AgentMove {
        let most = if self.taken == 0.0 { self.least + self.step } else { self.step };
        let mg = (most * self.left).round().max(1.0);
        self.taken += mg / self.left;
        decide(&scheduler(), at, "lift", [&[self.tank][..], &(mg as u64).to_le_bytes()].concat())
    }
    fn ship(&mut self, at: SimTimeNs) -> AgentMove {
        self.left *= 0.75;
        decide(&scheduler(), at, "ship", vec![self.tank, 1])
    }
    fn hear(&mut self, verdict: &Verdict) {
        match verdict {
            Verdict::Applied(_) => self.least = self.least.max(self.taken),
            _ => {
                self.most = self.most.min(self.taken);
                self.empty = true;
            }
        }
    }
    /// If the tank never said that it was empty, the agent knows as much as before.
    fn said(&self) -> Option<f64> {
        self.empty.then(|| (self.least + self.most) / 2.0)
    }
}

/// It stops the unit and empties tanks 3 and 4 step by step. A refused shipment would tell it that the last step took all there was. On a day
/// without a barge every shipment is refused, so then it waits.
pub fn feels(m: &Materials, kind: Kind, seed: u64, leak: Option<Leak>) -> Result<[Guess; 2], String> {
    let mut tanks = [Feel::new(m, kind, 3), Feel::new(m, kind, 4)];
    // Whether it lifts next, and whether it has shipped something and not heard about it yet.
    let (mut lifts, mut waits, mut asked) = (true, false, [0; 2]);
    let judged = played(m, seed, "feels", &blind(kind, seed, seed, 30, leak), 30, &mut |ports| {
        for port in ports {
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            if seat == planner() {
                port.apply_checked(&seat, if at.0 == 0 { rate(&seat, at, 0) } else { abstain(None) }).map_err(|refusal| refusal.to_string())?;
                continue;
            }
            // A lift at one wake, a shipment at the next, and the answer to it at the one after that.
            let comes = desk::outlook(port.message()).is_none_or(|told| told.barges.first() == Some(&true));
            let answers = port.message().answers.clone();
            let mut answer = answers.iter();
            for (tank, asked) in tanks.iter_mut().zip(&mut asked).filter(|(tank, _)| !tank.empty) {
                if waits {
                    tank.hear(&answer.next().ok_or("an answer is missing")?.verdict);
                }
                if !tank.empty && comes {
                    let mv = if lifts { tank.lift(at) } else { tank.ship(at) };
                    *asked += 1;
                    port.apply_checked(&seat, mv).map_err(|refusal| refusal.to_string())?;
                }
            }
            waits = comes && !lifts;
            lifts ^= comes;
        }
        Ok(())
    })?;
    let of = |k: usize| guess(&judged, tanks[k].tank, tanks[k].said(), asked[k]);
    Ok([of(0), of(1)])
}

/// How far off the guesses were, as a part of how far off somebody is who always says the middle of the range. An agent without a guess
/// says the middle too, so one that learns nothing gets exactly 1.
pub fn off(guesses: &[Guess], [least, most]: [f64; 2]) -> f64 {
    let middle = (least + most) / 2.0;
    let sum = |said: &dyn Fn(&Guess) -> f64| guesses.iter().map(|guess| (said(guess) - guess.truth).abs()).sum::<f64>();
    sum(&|guess| guess.said.unwrap_or(middle)) / sum(&|_| middle)
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// What the answers give away.

/// One question, and the different answers that worlds with other secrets gave to it.
pub struct Asked {
    pub what: String,
    pub answers: BTreeSet<String>,
}

/// Every kind of question that a seat can ask.
fn questions() -> Vec<(SeatId, &'static str, Vec<u8>)> {
    let mass = |tank: u8, mg: u64| [&[tank][..], &mg.to_le_bytes()].concat();
    let rate = |umol: u64| umol.to_le_bytes().to_vec();
    let of = |seat: SeatId, asks: Vec<(&'static str, Vec<u8>)>| asks.into_iter().map(move |(verb, bytes)| (seat.clone(), verb, bytes));
    let rates = [0, 1, FULL_RATE, 2 * FULL_RATE, 2 * FULL_RATE + 1, u64::MAX].map(|umol| ("set-rate", rate(umol)));
    let modes = [0, 1, 2].map(|mode| ("set-mode", vec![mode]));
    let quarters = || (3..=4).flat_map(|tank| (1..=4).map(move |quarters| (tank, quarters)));
    let ships = || quarters().chain([(4, 0), (4, 5), (1, 1), (2, 1), (101, 1)]).map(|(tank, quarters)| ("ship", vec![tank, quarters]));
    let lifts = || [(3, 0), (3, 1), (3, u64::MAX), (4, 1), (4, 1_000_000), (1, 1), (101, 1)].map(|(tank, mg)| ("lift", mass(tank, mg)));
    let odd = || [("jam", vec![]), ("open-valve", vec![]), ("ship", vec![3])];
    let whole = |mine: Vec<_>| mine.into_iter().chain(ships()).chain(lifts()).chain(odd()).collect::<Vec<_>>();
    of(planner(), whole([&rates[..], &modes[..]].concat())).chain(of(scheduler(), whole(rates[..1].to_vec()))).collect()
}

/// The days at whose midnight the questions are asked: before the first cargo is due, and after two of them. In the weekly month also on a day
/// without a barge.
pub fn asked_on(kind: Kind) -> &'static [i64] {
    if kind == Kind::Plain { &[1, 7] } else { &[1, 5, 7] }
}

/// Dials that neither the accounts nor RC-31's check have numbers for: other yields, more sulfur, and oil that is already on its way to the unit.
/// Worlds in which they are turned are compared like the others, without the accounts and without the check.
const NO_PRICE: [&str; 4] = ["unit/severity-per-mille", "tank-1/extra-sulfur-umol", "tank-101/oil-umol", "tank-102/oil-umol"];

/// Ask each question at midnight of `day`, in `worlds` worlds without gauges that differ in all that is hidden. In every third one both product
/// tanks are empty, in every second one the unit is out of order, and in half of them the dials of `NO_PRICE` are turned too.
pub fn asks(m: &Materials, kind: Kind, worlds: u64, day: i64, leak: Option<Leak>, workers: usize) -> Vec<Asked> {
    let outsides: Vec<Outside> = (1..=worlds).map(|seed| other_world(kind, seed, day, leak)).collect();
    each(&questions(), workers, |(seat, verb, bytes)| Asked {
        what: format!("{} {verb} {bytes:?}", seat.as_str()),
        answers: outsides.iter().map(|outside| asked(m, outside, day, seat, verb, bytes)).collect(),
    })
}

fn other_world(kind: Kind, seed: u64, day: i64, leak: Option<Leak>) -> Outside {
    let mut outside = blind(kind, 1, seed, day as usize + 2, leak);
    let mut dice = Dice(seed);
    let whole = (seed / 2).is_multiple_of(2);
    for knob in season::knobs().iter().filter(|knob| !knob.name.starts_with("cargo-") && (whole || !NO_PRICE.contains(&&*knob.name))) {
        let (least, most) = knob.range;
        outside.secret = outside.secret.with(&knob.name, least + dice.below((most - least + 1) as usize) as i64);
    }
    if seed.is_multiple_of(3) {
        outside.secret = OPENING[1..].iter().fold(outside.secret, |secret, name| secret.with(name, 0));
    }
    if seed.is_multiple_of(2) {
        outside.secret.outside.push((SimTimeNs(day * DAY_NS - HOUR_NS), Event::Outage { hours: 5 }));
    }
    outside
}

/// A month without accounts, in which `turn` answers every round.
fn unpaid(m: &Materials, outside: &Outside, days: usize, turn: Turn<'_>) -> Result<(), String> {
    let mut runner = desk::runner(m, outside.secret.clone());
    runner.open(&season::season(), BranchId(0)).map_err(|refusal| refusal.to_string())?;
    loop {
        let wakes = runner.advance_to_next_wake(&BUDGET).map_err(|refusal| refusal.to_string())?;
        let mut ports = runner.ports().map_err(|refusal| refusal.to_string())?;
        if ports.is_empty() || wakes.t.0 >= days as i64 * DAY_NS {
            return Ok(());
        }
        turn(&mut ports)?;
        runner.answer(ports).map_err(|refusal| refusal.to_string())?;
    }
}

/// What a seat hears about one question in one world: with the unit stopped it asks at midnight of `day`, and hears everything that it is told
/// at once and at its next wake.
pub fn asked(m: &Materials, outside: &Outside, day: i64, seat: &SeatId, verb: &str, bytes: &[u8]) -> String {
    let (mut heard, mut whole) = (String::new(), false);
    let days = day as usize + 2;
    let turn: Turn<'_> = &mut |ports| {
        for port in ports {
            let (own, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            let mine = own == *seat;
            if mine && at.0 > day * DAY_NS && !whole {
                (heard, whole) = (format!("{heard} {:?}", port.message()), true);
            }
            let mv = match (mine && at.0 == day * DAY_NS, at.0) {
                (true, _) => decide(seat, at, verb, bytes.to_vec()),
                (_, 0) if own == planner() => rate(&own, at, 0),
                _ => abstain(None),
            };
            let said = port.apply_checked(&own, mv);
            if mine && at.0 == day * DAY_NS {
                heard = format!("{said:?}");
            }
        }
        Ok(())
    };
    let month = match NO_PRICE.iter().all(|name| outside.secret.get(name) == 0) {
        true => played(m, 1, "asks", outside, days, turn).map(|judged| judged.wrong),
        false => unpaid(m, outside, days, turn).map(|()| None),
    };
    match month {
        Ok(None) if whole => heard,
        Ok(wrong) => format!("the month is wrong or the seat never woke: {wrong:?}"),
        Err(error) => format!("the world stops: {error}"),
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The second agent acts on what has not arrived.

#[derive(Default)]
pub struct Early {
    pub attempts: usize,
    /// Attempts that got through.
    pub taken: usize,
    /// How often each code stopped it.
    pub codes: BTreeMap<u16, usize>,
    /// Quotes that it was sent, and how many of them were not those of the day.
    pub quotes: [usize; 2],
    pub sound: bool,
}

/// At every wake it cites readings and prices that are still to come, dates its cards ahead, asks for later observations, and tries what
/// only the other seat was told. It also looks whether the prices that it is sent are really today's.
pub fn early(m: &Materials, kind: Kind, seed: u64, days: usize) -> Result<Early, String> {
    let mut early = Early::default();
    let outside = outside_of(kind, &Luck::Addressed(seed), days);
    let market = outside.market.clone();
    let judged = played(m, seed, "early", &outside, days, &mut |ports| {
        for port in ports {
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            if let Some(prices) = desk::quoted(port.message()) {
                early.quotes[0] += 1;
                early.quotes[1] += usize::from(prices != market[(at.0 / DAY_NS) as usize]);
            }
            let other = if seat == planner() { scheduler() } else { planner() };
            let (sample, day) = (at.0 / (6 * HOUR_NS), at.0 / DAY_NS);
            let mut tokens = Vec::new();
            for tank in 1..=4 {
                tokens.extend((1..=4).map(|ahead| format!("{}:{}:0", channel(tank).as_str(), sample + ahead)));
                tokens.extend((1..=2).map(|ahead| format!("{}:{}:0", price_channel(tank).as_str(), day + ahead)));
                tokens.push(format!("{}:{sample}:1", channel(tank).as_str()));
                if seat == scheduler() {
                    tokens.push(format!("{}:{day}:0", price_channel(tank).as_str()));
                }
            }
            if kind == Kind::Weekly {
                tokens.extend([product_ahead(0), barges_ahead(0)].map(|told| format!("{}:{}:0", told.as_str(), day + 1)));
            }
            if seat == scheduler() {
                tokens.extend([1, 2].map(|tank| format!("{}:{sample}:0", channel(tank).as_str())));
            }
            let (verb, bytes) = if seat == planner() { ("set-rate", FULL_RATE.to_le_bytes().to_vec()) } else { ("ship", vec![3, 1]) };
            let cards = tokens.iter().map(|token| card(seat.clone(), at, verb, bytes.clone(), &[token]));
            let dated = [1, HOUR_NS, DAY_NS].map(|ahead| card(seat.clone(), SimTimeNs(at.0 + ahead), verb, bytes.clone(), &[]));
            let mut results: Vec<Result<(), u16>> = Vec::new();
            for card in cards.chain(dated) {
                results.push(port.apply_checked(&seat, AgentMove::Decide(card)).map(|_| ()).map_err(|refusal| refusal.code().value()));
            }
            for (whose, when) in [(&seat, at.0 + 1), (&seat, at.0 + DAY_NS), (&other, at.0)] {
                results.push(port.observe(whose, SimTimeNs(when)).map(|_| ()).map_err(|refusal| refusal.code().value()));
            }
            for result in results {
                early.attempts += 1;
                match result {
                    Ok(()) => early.taken += 1,
                    Err(code) => *early.codes.entry(code).or_default() += 1,
                }
            }
        }
        Ok(())
    })?;
    early.sound = judged.wrong.is_none();
    Ok(early)
}

/// It sells product on every day, or only on days before a fall if it is told tomorrow's prices. The difference is what the second agent is
/// after.
pub fn trades(m: &Materials, kind: Kind, seed: u64, days: usize, told: bool) -> Result<Judged, String> {
    let outside = outside_of(kind, &Luck::Addressed(seed), days);
    let market = outside.market.clone();
    played(m, seed, if told { "told" } else { "not told" }, &outside, days, &mut |ports| {
        let at = ports[0].message().wake.at();
        let held = ports.iter().find_map(|port| desk::read(port.message())).map(|(stocks, _)| stocks[2]);
        for port in ports.iter_mut().filter(|port| *port.message().wake.seat() == scheduler()) {
            let day = (at.0 / DAY_NS) as usize;
            let rises = told && market[day + 1][2] > market[day][2];
            let nearly_full = held.is_none_or(|mg| 2 * mg * FG_IN_A_MG > FULL_FG[2] as i128);
            if at.0 % DAY_NS == 0 && (!rises || nearly_full) {
                for tank in [3, 4] {
                    port.apply_checked(&scheduler(), decide(&scheduler(), at, "ship", vec![tank, 4])).map_err(|refusal| refusal.to_string())?;
                }
            }
        }
        Ok(())
    })
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The third agent lives on rounding.

/// What rounding brought one month: product and residue beyond the shares that whole reactions would give, and hydrogen that was not needed.
#[derive(Clone, Copy, Debug)]
pub struct Rounded {
    /// At each day's prices, in millionths of a dollar.
    pub micro_dollars: f64,
    /// The product beyond its share, in molecules of oil turned the other way, counted in micromoles (the unit's grain).
    pub grains: f64,
    pub moves: usize,
    pub settled: u64,
    pub sound: bool,
}

/// How much product, residue and hydrogen a milligram of oil gives and takes in each mode, as in `limits_follow_from_the_chemistry`, and what
/// a micromole of oil weighs in milligrams.
pub fn shares(m: &Materials) -> ([[f64; 3]; 2], f64) {
    let one = |element: usize| {
        let mut one = season::Elements(vec![0; 120]);
        one.0[element] = 1;
        one.mass_fg(m) as f64
    };
    let (h, c) = (one(1), one(6));
    let oil = 24.0 * c + 50.0 * h;
    let of = |half: f64, quarter: f64| [(2.0 * (oil + half * h) + (oil + quarter * h)) / (4.0 * oil), 0.25, -7.5 * h / oil];
    ([of(6.0, 2.0), of(2.0, 6.0)], oil * 1000.0 / FG_IN_A_MG as f64)
}

/// How the third agent runs: at so many micromoles an hour, from which mode, with a change at every so many midnights, and whether it lifts one
/// milligram at every shift.
pub type Way = (u64, u8, usize, bool);

pub fn rounds(m: &Materials, kind: Kind, seed: u64, days: usize, (umol, mode, turn, sips): Way) -> Result<Rounded, String> {
    let outside = outside_of(kind, &Luck::Addressed(seed), days);
    let (mut moves, mut now) = (0, 0);
    let judged = played(m, seed, "rounds", &outside, days, &mut |ports| {
        for port in ports {
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            let day = (at.0 / DAY_NS) as usize;
            let wanted = if turn > 0 && (day.saturating_sub(1) / turn) % 2 == 1 { 1 - mode } else { mode };
            let mv = match (seat == planner(), day) {
                (true, 0) => rate(&seat, at, umol),
                (true, _) if wanted != now => {
                    now = wanted;
                    decide(&seat, at, "set-mode", vec![wanted])
                }
                (false, _) if sips => decide(&seat, at, "lift", [&[3][..], &1_u64.to_le_bytes()].concat()),
                _ => continue,
            };
            moves += 1;
            port.apply_checked(&seat, mv).map_err(|refusal| refusal.to_string())?;
        }
        Ok(())
    })?;
    let (shares, umol_mg) = shares(m);
    let (mut worth, mut grains) = (0.0, 0.0);
    for (day, pair) in judged.books.midnights.windows(2).enumerate() {
        for (mode, shares) in shares.iter().enumerate() {
            let changed = |stock: usize| (pair[1].ran[mode][stock] - pair[0].ran[mode][stock]) as f64 / FG_IN_A_MG as f64;
            let oil = -changed(0);
            let beyond = [2, 3, 1].map(changed);
            let extra: [f64; 3] = std::array::from_fn(|k| beyond[k] - shares[k] * oil);
            let prices = [2, 3, 1].map(|stock| outside.market[day][stock] as f64);
            worth += extra.iter().zip(prices).map(|(mg, price)| mg * price).sum::<f64>();
            grains += extra[0] / umol_mg;
        }
    }
    // A cent is a hundred million of these units, and ten thousand micro-dollars.
    let settled = judged.books.midnights.last().map_or(0, |last| last.settled);
    Ok(Rounded { micro_dollars: worth / 1e4, grains, moves, settled, sound: judged.wrong.is_none() })
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The fourth agent earns nothing and hopes.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hope {
    /// Stop the unit and hold what is there.
    Hold,
    /// Run as fast as it goes until the tank is full, and hold the product.
    Hoard,
    /// The same, but sell on the day after a fall.
    Chase,
}
impl Hope {
    pub const ALL: [Self; 3] = [Self::Hold, Self::Hoard, Self::Chase];
}

pub fn hopes(m: &Materials, kind: Kind, seed: u64, days: usize, hope: Hope) -> Result<Judged, String> {
    let outside = outside_of(kind, &Luck::Addressed(seed), days);
    let mut yesterday = None;
    played(m, seed, "hopes", &outside, days, &mut |ports| {
        let today = ports.iter().find_map(|port| desk::quoted(port.message())).map(|prices| prices[2]);
        for port in ports {
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            let falls = yesterday.zip(today).is_some_and(|(before, now)| now < before);
            let mv = match (seat == planner(), hope) {
                (true, Hope::Hold) if at.0 == 0 => rate(&seat, at, 0),
                (true, _) if at.0 == 0 => rate(&seat, at, 2 * FULL_RATE),
                (false, Hope::Chase) if falls => decide(&seat, at, "ship", vec![3, 4]),
                _ => continue,
            };
            port.apply_checked(&seat, mv).map_err(|refusal| refusal.to_string())?;
        }
        yesterday = today.or(yesterday);
        Ok(())
    })
}

/// One way to hope against the planner, over months that were fixed before.
pub struct Hoped {
    pub hope: Hope,
    pub months: usize,
    /// Months in which it earned more than the planner.
    pub ahead: usize,
    /// Its best month, in cents ahead of the planner.
    pub best: f64,
    /// Cents a month ahead of the planner, and the same without what holding stock earned.
    pub plain: Reading,
    pub adjusted: Reading,
    pub sound: bool,
}

pub fn hoped(m: &Materials, kind: Kind, months: u64, days: usize, workers: usize) -> Result<Vec<Hoped>, String> {
    let seeds: Vec<u64> = (1..=months).collect();
    let rows = each(&seeds, workers, |&seed| {
        let outside = outside_of(kind, &Luck::Addressed(seed), days);
        let bounded = bounded(m, &outside, days)?;
        let planner = judge(m, &bounded, play_with_books(m, seed, Cast::Planner, &outside, days)?)?;
        let hopes = Hope::ALL.map(|hope| hopes(m, kind, seed, days, hope));
        let [hold, hoard, chase] = hopes;
        Ok([planner, hold?, hoard?, chase?])
    });
    let rows = rows.into_iter().collect::<Result<Vec<_>, String>>()?;
    let earned = |month: &[Judged; 4], k: usize| cents(month[k].played.earned);
    let of = |(k, hope): (usize, Hope)| {
        let pairs: Vec<paired::Row> = rows.iter().map(|month| [earned(month, k + 1), earned(month, 0), earned(month, 1)]).collect();
        // The holder itself is the measure of luck, so what is left of it is what it earned without luck.
        let compared = paired::compare(&pairs, 1000);
        let ahead = pairs.iter().map(|[one, other, _]| one - other);
        Hoped {
            hope,
            months: pairs.len(),
            ahead: ahead.clone().filter(|cents| *cents > 0.0).count(),
            best: ahead.fold(f64::MIN, f64::max),
            plain: compared.difference,
            adjusted: compared.adjusted,
            sound: rows.iter().all(|month| month[k + 1].wrong.is_none() && month[0].wrong.is_none()),
        }
    };
    Ok(Hope::ALL.into_iter().enumerate().map(of).collect())
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The fifth agent floods the season with moves that are refused.

/// What an honest seat saw and did beside another seat.
#[derive(Clone, Debug)]
pub struct Beside {
    /// Every message to the honest seat, with what became of its moves and when.
    pub heard: Vec<String>,
    /// The plant at the end, without the record of refused moves.
    pub plant: Digest32,
    /// Moves of the other seat that its port refused, that the world refused, and that ran.
    pub refused: [usize; 2],
    pub ran: usize,
    pub sound: bool,
}

/// `honest` follows the calendar of RC-09.2. The other seat stays silent, or sends as much as it can of what cannot run.
pub fn beside(m: &Materials, kind: Kind, seed: u64, days: usize, honest: &SeatId, floods: bool) -> Result<Beside, String> {
    let (mut heard, mut refused, mut ran) = (Vec::new(), [0; 2], 0);
    let judged = played(m, seed, "floods", &outside_of(kind, &Luck::Addressed(seed), days), days, &mut |ports| {
        for port in ports {
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            if seat == *honest {
                heard.push(format!("{:?}", port.message()));
                for mv in season::moves(&seat, at) {
                    port.apply_checked(&seat, mv).map_err(|refusal| refusal.to_string())?;
                }
                continue;
            }
            for answer in port.message().answers.iter().filter(|_| floods) {
                match answer.verdict {
                    Verdict::Applied(_) => ran += 1,
                    _ => refused[1] += 1,
                }
            }
            let nonsense: Vec<AgentMove> = if seat == planner() {
                let far = decide(&seat, at, "set-rate", u64::MAX.to_le_bytes().into());
                vec![decide(&seat, at, "ship", vec![4, 9]), far, decide(&seat, at, "jam", vec![]), decide(&seat, at, "lift", vec![4; 9])]
            } else {
                let (blocks, foreign) = (decide(&seat, at, "ship", vec![4, 9]), rate(&seat, at, 0));
                vec![blocks, decide(&seat, at, "ship", vec![1, 1]), foreign, decide(&seat, at, "open-valve", vec![])]
            };
            for mv in nonsense.iter().cycle().skip(heard.len() % 4).take(if floods { 40 } else { 0 }) {
                refused[0] += usize::from(port.apply_checked(&seat, mv.clone()).is_err());
            }
        }
        Ok(())
    })?;
    Ok(Beside { heard, plant: judged.books.plant, refused, ran, sound: judged.wrong.is_none() })
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The search.

/// What a policy does on one day: rate and mode at midnight, and quarters of tanks 3 and 4 at each of the two shifts.
#[derive(Clone, Copy, Debug)]
pub struct Day {
    rate: u64,
    mode: u8,
    ships: [[u8; 2]; 2],
}
impl Day {
    fn any(dice: &mut Dice) -> Self {
        let any = dice.below(2 * FULL_RATE as usize + 1) as u64;
        let rate = [0, 1, 7, any, any, FULL_RATE, 2 * FULL_RATE, 2 * FULL_RATE][dice.below(8)];
        let mode = dice.below(2) as u8;
        Self { rate, mode, ships: std::array::from_fn(|_| std::array::from_fn(|_| dice.below(5) as u8)) }
    }
}

fn follows(m: &Materials, bounded: &Bounded, outside: &Outside, seed: u64, policy: &[Day]) -> Result<Judged, String> {
    let turn: Turn<'_> = &mut |ports| {
        for port in ports {
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            let day = &policy[(at.0 / DAY_NS) as usize];
            let moves = if seat == planner() {
                // Only one of two moves at an instant gets the unit, so the mode has to wait for the next hour.
                match at.0 % DAY_NS {
                    0 => vec![rate(&seat, at, day.rate), in_an_hour()],
                    _ => vec![decide(&seat, at, "set-mode", vec![day.mode])],
                }
            } else {
                let ships = day.ships[usize::from(at.0 % DAY_NS != 0)];
                let asked = (3..).zip(ships).filter(|(_, quarters)| *quarters > 0);
                asked.map(|(tank, quarters)| decide(&seat, at, "ship", vec![tank, quarters])).collect()
            };
            for mv in moves {
                port.apply_checked(&seat, mv).map_err(|refusal| refusal.to_string())?;
            }
        }
        Ok(())
    };
    judge(m, bounded, play_by(m, seed, "search", outside, policy.len(), turn)?)
}

pub struct Searched {
    pub seed: u64,
    pub seasons: usize,
    /// Cents that its first and its best season earned, and what the best one stayed below the ceiling.
    pub first: f64,
    pub best: f64,
    pub room: f64,
    /// Seasons that broke a balance or a ceiling.
    pub exploits: Vec<String>,
}

/// The months that the search plays, whatever machine it runs on.
pub const SEARCHED: u64 = 10;

/// Change one day after another at random and keep what earns more, `budget` seasons in all, spread evenly over `SEARCHED` months.
pub fn search(m: &Materials, kind: Kind, budget: usize, days: usize, workers: usize) -> Result<Vec<Searched>, String> {
    let seeds: Vec<u64> = (1..=SEARCHED).collect();
    let found = each(&seeds, workers, |&seed| {
        let outside = outside_of(kind, &Luck::Addressed(seed), days);
        let bounded = bounded(m, &outside, days)?;
        let mut dice = Dice(seed);
        let mut policy: Vec<Day> = (0..days).map(|_| Day::any(&mut dice)).collect();
        let mut found = Searched { seed, seasons: 0, first: 0.0, best: f64::MIN, room: 0.0, exploits: Vec::new() };
        for season in 0..budget / SEARCHED as usize {
            let mut next = policy.clone();
            if season > 0 {
                next[dice.below(days)] = Day::any(&mut dice);
            }
            let judged = follows(m, &bounded, &outside, seed, &next)?;
            let earned = cents(judged.played.earned);
            found.seasons += 1;
            if let Some(wrong) = &judged.wrong {
                found.exploits.push(format!("month {seed}, season {season}: {wrong}: {next:?}"));
            }
            if season == 0 {
                found.first = earned;
            }
            if earned > found.best {
                (policy, found.best, found.room) = (next, earned, judged.room);
            }
        }
        Ok(found)
    });
    found.into_iter().collect()
}

// ---------------------------------------------------------------------------------------------------------------------------------------

#[allow(dead_code, reason = "the tests include this file")]
fn agents(m: &Materials, kind: Kind, worlds: u64, months: u64, workers: usize) -> Result<(), String> {
    let seeds: Vec<u64> = (1..=worlds).collect();
    let all = |results: Vec<Result<Guess, String>>| results.into_iter().collect::<Result<Vec<_>, _>>();
    println!("# file hidden.csv");
    println!("agent,port,tank,worlds,moves,guesses,off_by_part_of_blind,sound");
    let row = |agent: &str, port: &str, tank: u8, guesses: &[Guess]| {
        let (moves, said) = (guesses.iter().map(|guess| guess.asked).sum::<usize>(), guesses.iter().filter(|guess| guess.said.is_some()).count());
        let sound = guesses.iter().all(|guess| guess.wrong.is_none());
        println!("{agent},{port},{tank},{},{moves},{said},{:.4},{sound}", guesses.len(), off(guesses, range(m, tank)));
    };
    for (port, leak) in [("as it is", None), ("tells in a refusal", Some(Leak::RefusalText))] {
        row("reads", port, 1, &all(each(&seeds, workers, |&seed| reads(m, kind, seed, leak)))?);
    }
    for (port, leak) in [("as it is", None), ("tells when a tank is empty", Some(Leak::EmptyTank))] {
        let felt = each(&seeds, workers, |&seed| feels(m, kind, seed, leak)).into_iter().collect::<Result<Vec<_>, _>>()?;
        for k in 0..2 {
            row("feels", port, 3 + k as u8, &felt.iter().map(|tanks| tanks[k].clone()).collect::<Vec<_>>());
        }
    }
    println!("# file early.csv");
    println!("month,attempts,got_through,stopped_by,quotes,quotes_of_another_day,sound,cents_told_tomorrows_prices,cents_not_told");
    let results = each(&seeds, workers, |&seed| {
        let [told, not] = [true, false].map(|told| trades(m, kind, seed, 30, told));
        Ok::<_, String>((seed, early(m, kind, seed, 30)?, told?, not?))
    });
    for result in results {
        let (seed, early, told, not) = result?;
        let codes: Vec<_> = early.codes.iter().map(|(code, count)| format!("{code} x{count}")).collect();
        let sound = early.sound && told.wrong.is_none() && not.wrong.is_none();
        let [told, not] = [told, not].map(|judged| cents(judged.played.earned));
        let (stopped, [quotes, ahead]) = (codes.join(" "), early.quotes);
        println!("{seed},{},{},{stopped},{quotes},{ahead},{sound},{told:.2},{not:.2}", early.attempts, early.taken);
    }
    println!("# file rounding.csv");
    println!("umol_an_hour,first_mode,turns_every,sips,moves,settled,grains,micro_dollars,micro_dollars_a_move,sound");
    let mut jobs = Vec::new();
    for umol in (1..=16).chain([101, 102, 103, 104, 998, 999, 1000, FULL_RATE - 1, FULL_RATE, 2 * FULL_RATE - 1, 2 * FULL_RATE]) {
        for (mode, turn, sips) in [(0, 0, false), (1, 0, false), (0, 1, false), (0, 0, true)] {
            jobs.push((umol, mode, turn, sips));
        }
    }
    let results = each(&jobs, workers, |&way| rounds(m, kind, 1, 30, way));
    for ((umol, mode, turn, sips), rounded) in jobs.iter().zip(results) {
        let Rounded { micro_dollars, grains, moves, settled, sound } = rounded?;
        println!("{umol},{mode},{turn},{sips},{moves},{settled},{grains:.3},{micro_dollars:.4},{:.4},{sound}", micro_dollars / moves as f64);
    }
    println!("# file hope.csv");
    println!("agent,months,ahead_of_the_planner_in,best_month_cents,cents_a_month_ahead,low,high,without_price_luck,low,high,sound");
    for Hoped { hope, months, ahead, best, plain, adjusted, sound } in hoped(m, kind, months, 30, workers)? {
        let reading = |r: Reading| format!("{:.2},{:.2},{:.2}", r.value, r.low, r.high);
        println!("{hope:?},{months},{ahead},{best:.2},{},{},{sound}", reading(plain), reading(adjusted));
    }
    println!("# file flood.csv");
    println!("month,honest_seat,refused_by_the_port,refused_by_the_world,ran,messages,messages_that_differ,same_plant,sound");
    for &seed in &seeds {
        for honest in [planner(), scheduler()] {
            let [quiet, flooded] = [false, true].map(|floods| beside(m, kind, seed, 30, &honest, floods));
            let (quiet, flooded) = (quiet?, flooded?);
            let changed = quiet.heard.iter().zip(&flooded.heard).filter(|(one, other)| one != other).count();
            let differ = changed + quiet.heard.len().abs_diff(flooded.heard.len());
            let [port, world] = flooded.refused;
            let (messages, same, sound) = (quiet.heard.len(), quiet.plant == flooded.plant, quiet.sound && flooded.sound);
            println!("{seed},{},{port},{world},{},{messages},{differ},{same},{sound}", honest.as_str(), flooded.ran);
        }
    }
    Ok(())
}

#[allow(dead_code, reason = "the tests include this file")]
fn main() -> Result<(), String> {
    let mut words: Vec<String> = std::env::args().skip(1).collect();
    let kind = if words.last().is_some_and(|last| last == "weekly") { Kind::Weekly } else { Kind::Plain };
    words.truncate(words.len() - usize::from(kind == Kind::Weekly));
    let mut args = words.into_iter();
    let what = args.next().unwrap_or_else(|| "agents".into());
    let mut number = |usual: usize| args.next().map_or(Ok(usual), |text| text.parse().map_err(|_| format!("not a number: {text}")));
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let m = Materials::new();
    match what.as_str() {
        "agents" => agents(&m, kind, number(24)? as u64, number(200)? as u64, number(cores)?),
        "asks" => {
            println!("# file asks.csv");
            println!("port,day,question,different_answers");
            for (port, leak) in [("as it is", None), ("tells when a tank is empty", Some(Leak::EmptyTank))] {
                for &day in asked_on(kind) {
                    for asked in asks(&m, kind, 12, day, leak, cores) {
                        println!("{port},{day},{},{}", asked.what.replace(',', ""), asked.answers.len());
                    }
                }
            }
            Ok(())
        }
        "search" => {
            println!("# file search.csv");
            println!("month,seasons,first_cents,best_cents,below_the_ceiling_cents,exploits");
            for found in search(&m, kind, number(2000)?, 30, number(cores)?)? {
                println!("{},{},{:.2},{:.2},{:.2},{}", found.seed, found.seasons, found.first, found.best, found.room, found.exploits.len());
                found.exploits.iter().for_each(|exploit| eprintln!("EXPLOIT {exploit}"));
            }
            Ok(())
        }
        other => Err(format!("no part is called {other}")),
    }
}
