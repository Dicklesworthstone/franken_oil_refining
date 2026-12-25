//! Years without stopping (RC-19).
//!
//! `provisional_endurance runs WHO FIRST LAST DAYS WORKERS` plays the seasons FIRST to LAST, each DAYS long, and prints the rows of each as it
//! ends. WHO is `random`, `idle`, `scripted`, `holder` or `planner`, or `bare` for the plant alone.
//! `provisional_endurance sum FILE...` reads such rows. It fails if a season stopped, if one did not come back the same, or if the bare plant
//! refused something for a reason that nobody has judged.
//! `provisional_endurance cost WHO SEED DAYS` says what an hour copies and digests in the first month and in the last one, part by part.
//! `provisional_endurance months WHO SEED DAYS` says it of each month as a whole, with the bytes that an hour allocates.
//! `provisional_endurance shrink WHO SEED DAYS WORKERS` plays one season. If it stops, it prints the shortest list of events and moves that
//! still stops it in the same way. `shrink bare SEED DAYS WORKERS WORDS` does it for a refusal whose reason has these words in it.
//! `provisional_endurance replay FILE` plays such a list.
//!
//! The random operator is not a refiner. It makes any move that the world's contract has, sensible or not, and likes the limits: nothing at all,
//! one grain, exactly what a tank holds, one grain more. Its luck is as bad: ships without a load, months without a ship, breakdowns on top of
//! breakdowns. After every hour the world is checked, and `referee.rs` says what must become of each move. Everything here is made up.
#[path = "provisional_endurance/bare.rs"]
pub mod bare;
#[allow(dead_code)]
#[path = "provisional_casts.rs"]
pub mod casts;
#[path = "provisional_endurance/referee.rs"]
pub mod referee;

use forl_clock::ClockName;
use forl_gym_contract::canon::Opaque;
use forl_gym_contract::observation_types::{Digest32, Rational, SeatId, SimTimeNs};
use forl_gym_contract::{
    ActorPort, AgentMove, BranchId, HandoffBody, HandoffId, HandoffKind, HandoffTarget, InfoPurchase, ObligationId, PlannerModelDelta, Refusal,
    StandingOrderId, StandingOrderOp, TypedHandoff, WakeTrigger, WorldRunner,
};
use forl_flowsheet::network::{MaterialAmount, StreamInventory};
use casts::money::desk;
pub use casts::money::desk::season;
use casts::{FIRST_PRICES, Luck, blind_book};
use forl_types::{HashedRecord, probe_digests};
use forl_world::OperationalState;
use forl_world::scheduling::OperationalDriver;
use forl_world::decisions::DecisionAdapter;
use forl_world::provisional::{Caps, Verdict, physical_state};
use referee::{Fate, Referee};
use season::{
    BUDGET, CARGOES, DAY_NS, Event, FULL_RATE, HOUR_NS, Leak, Materials, Residual, Secret, Simulation, Span, abstain, card, half_rate_order,
    knobs, mass, planner, residual, scheduler, set_point,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Display, Formatter};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::str::FromStr;
use std::time::{Duration, Instant};

pub const MINUTE_NS: i64 = HOUR_NS / 60;
/// The most oil and hydrogen (umol) that the dock takes from one ship.
const DOCK: [i64; 2] = [20_000_000, 100_000_000];
/// The first days that every season has in common, whenever it stops.
pub const FIRST_DAYS: i64 = 30;

/// Numbers from a seed (SplitMix64).
#[derive(Clone)]
pub struct Dice(u64);
impl Dice {
    pub fn of(seed: u64, what: &str) -> Self {
        let digest = Digest32::of("forl.provisional-endurance.dice.v1", format!("{seed}/{what}").as_bytes());
        Self(u64::from_le_bytes(digest.as_bytes()[..8].try_into().expect("eight bytes")))
    }
    pub fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }
    /// From 0 to `most`, both included.
    pub fn upto(&mut self, most: u64) -> u64 {
        match most.checked_add(1) {
            Some(sides) => self.roll() % sides,
            None => self.roll(),
        }
    }
    pub fn one_in(&mut self, times: u64) -> bool {
        self.upto(times - 1) == 0
    }
    fn pick<T: Clone>(&mut self, from: &[T]) -> T {
        from[self.upto(from.len() as u64 - 1) as usize].clone()
    }
    /// Small numbers as often as large ones: first how many digits, then which.
    fn any_size(&mut self, most: u64) -> u64 {
        let bits = self.upto(64 - u64::from(most.leading_zeros()));
        self.upto(if bits == 0 { 0 } else { u64::MAX >> (64 - bits) }).min(most)
    }
}

/// A move, as a season's record keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    Rate(u64),
    Mode(u8),
    Ship(u8, u8),
    Lift(u8, u64),
    /// Admitted, and then it cannot run.
    Jam,
    Install(Order),
    Replace(u32, Order),
    Revoke(u32),
    Abstain,
    /// Abstain, and ask to be woken at the next full hour.
    WakeMe,
    /// A move that is made out wrongly, or that this world has nothing for.
    Odd(u8),
}
pub const ODD: u8 = 13;
/// The last three of them are orders: one with foreign limits, one for the other seat, and one without any rule.
pub fn odd_order(kind: u8) -> Option<Order> {
    (10..ODD).contains(&kind).then(|| Order { number: 899_990 + u32::from(kind), at_least_fg: 0, rate: FULL_RATE, hours: 24, lead_hours: 1 })
}

/// "Run at `rate` while the product tank holds at least so much", for so many hours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub number: u32,
    pub at_least_fg: i64,
    pub rate: u64,
    pub hours: i64,
    pub lead_hours: i64,
}

impl Display for Order {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {} {} {}", self.number, self.at_least_fg, self.rate, self.hours, self.lead_hours)
    }
}
impl Display for What {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rate(rate) => write!(f, "rate {rate}"),
            Self::Mode(mode) => write!(f, "mode {mode}"),
            Self::Ship(tank, quarters) => write!(f, "ship {tank} {quarters}"),
            Self::Lift(tank, milligrams) => write!(f, "lift {tank} {milligrams}"),
            Self::Jam => write!(f, "jam"),
            Self::Install(order) => write!(f, "install {order}"),
            Self::Replace(old, order) => write!(f, "replace {old} {order}"),
            Self::Revoke(number) => write!(f, "revoke {number}"),
            Self::Abstain => write!(f, "abstain"),
            Self::WakeMe => write!(f, "wake-me"),
            Self::Odd(kind) => write!(f, "odd {kind}"),
        }
    }
}

/// The next word of a line, as a number or whatever else.
fn word<T: FromStr>(words: &mut std::str::SplitWhitespace<'_>) -> Result<T, String> {
    let text = words.next().ok_or("the line ends too early")?;
    text.parse().map_err(|_| format!("cannot read {text}"))
}
impl Order {
    fn read(words: &mut std::str::SplitWhitespace<'_>) -> Result<Self, String> {
        Ok(Self { number: word(words)?, at_least_fg: word(words)?, rate: word(words)?, hours: word(words)?, lead_hours: word(words)? })
    }
    fn standing(&self, at: SimTimeNs) -> forl_gym_contract::policy::StandingOrder {
        let id = StandingOrderId::parse(&format!("order-{}", self.number)).expect("an id");
        let mut order = half_rate_order(SimTimeNs(at.0.saturating_add(self.hours.saturating_mul(HOUR_NS))));
        order.escalate_when = vec![WakeTrigger::OrderExpiring { order: id.clone() }];
        order.id = id;
        order.rule.rules[0].guard.comparisons[0].rhs = Rational::from_int(self.at_least_fg.into());
        order.rule.rules[0].action = set_point(self.rate);
        order.renew_lead_ns.0 = self.lead_hours * HOUR_NS;
        order
    }
}
impl What {
    fn read(words: &mut std::str::SplitWhitespace<'_>) -> Result<Self, String> {
        Ok(match words.next().ok_or("a move is missing")? {
            "rate" => Self::Rate(word(words)?),
            "mode" => Self::Mode(word(words)?),
            "ship" => Self::Ship(word(words)?, word(words)?),
            "lift" => Self::Lift(word(words)?, word(words)?),
            "jam" => Self::Jam,
            "install" => Self::Install(Order::read(words)?),
            "replace" => Self::Replace(word(words)?, Order::read(words)?),
            "revoke" => Self::Revoke(word(words)?),
            "abstain" => Self::Abstain,
            "wake-me" => Self::WakeMe,
            "odd" => Self::Odd(word(words)?),
            other => return Err(format!("there is no move {other}")),
        })
    }

    /// The move of the contract that this stands for.
    pub fn to_move(&self, seat: &SeatId, at: SimTimeNs) -> AgentMove {
        let decide = |verb: &str, bytes: Vec<u8>| AgentMove::Decide(card(seat.clone(), at, verb, bytes, &[]));
        let rate = || FULL_RATE.to_le_bytes().to_vec();
        let nothing = || Opaque { schema: "forl.provisional-endurance.nothing".into(), version: 1, bytes: Vec::new() };
        let id = |number: &u32| StandingOrderId::parse(&format!("order-{number}")).expect("an id");
        match self {
            Self::Rate(rate) => decide("set-rate", rate.to_le_bytes().into()),
            Self::Mode(mode) => decide("set-mode", vec![*mode]),
            Self::Ship(tank, quarters) => decide("ship", vec![*tank, *quarters]),
            Self::Lift(tank, milligrams) => decide("lift", [&[*tank][..], &milligrams.to_le_bytes()].concat()),
            Self::Jam => decide("jam", Vec::new()),
            Self::Install(order) => AgentMove::Order(StandingOrderOp::Install(order.standing(at))),
            Self::Replace(old, order) => AgentMove::Order(StandingOrderOp::Replace { supersedes: id(old), next: order.standing(at) }),
            Self::Revoke(number) => AgentMove::Order(StandingOrderOp::Revoke { id: id(number), reason: "no longer wanted".into() }),
            Self::Abstain => abstain(None),
            Self::WakeMe => abstain(Some(WakeTrigger::Clock(ClockName::parse("hour").expect("a clock")))),
            Self::Odd(0) => {
                let other = if *seat == planner() { scheduler() } else { planner() };
                AgentMove::Decide(card(other, at, "set-rate", rate(), &[]))
            }
            Self::Odd(1) => AgentMove::Decide(card(seat.clone(), SimTimeNs(at.0 + 1), "set-rate", rate(), &[])),
            Self::Odd(2) => AgentMove::Decide(card(seat.clone(), at, "set-rate", rate(), &["tank-3-mass:999999:0"])),
            Self::Odd(3) => decide("set-fire", Vec::new()),
            Self::Odd(4) => decide("set-rate", vec![1, 2, 3]),
            Self::Odd(5) => AgentMove::Purchase(InfoPurchase(nothing())),
            Self::Odd(6) => AgentMove::ModelUpdate(PlannerModelDelta(nothing())),
            Self::Odd(7) => AgentMove::Handoff(TypedHandoff {
                id: HandoffId::parse("handoff-1").expect("an id"),
                kind: HandoffKind::PlanHandoff,
                from: seat.clone(),
                to: HandoffTarget::Seat(scheduler()),
                passports: Vec::new(),
                deadline: at,
                obligation: ObligationId::parse("obligation-1").expect("an id"),
                body: HandoffBody(nothing()),
            }),
            Self::Odd(8) => abstain(Some(WakeTrigger::Clock(ClockName::parse("never").expect("a clock")))),
            Self::Odd(9) => abstain(Some(WakeTrigger::OrderExpiring { order: id(&1) })),
            Self::Odd(kind) => {
                let mut order = odd_order(*kind).expect("an odd order").standing(at);
                match kind {
                    10 => order.limits.0 = Digest32::of_content(b"other limits"),
                    11 => order.seat = if *seat == planner() { scheduler() } else { planner() },
                    _ => order.rule.rules.clear(),
                }
                AgentMove::Order(StandingOrderOp::Install(order))
            }
        }
    }
}

/// A season from the outside and from the seats: everything that is needed to play it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub days: i64,
    /// Whether the seats of one instant hand in their moves together, as a harness has them do. Otherwise each move runs at once.
    pub rounds: bool,
    /// The hidden numbers that are not those of the usual month.
    pub hidden: BTreeMap<String, i64>,
    pub closed: Vec<i64>,
    /// By the minute in which they come.
    pub outside: Vec<(i64, Event)>,
    /// By the minute in which the seat was awake.
    pub moves: Vec<(i64, SeatId, What)>,
}

impl Display for Case {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "days {}", self.days)?;
        if self.rounds {
            writeln!(f, "rounds")?;
        }
        self.hidden.iter().try_for_each(|(name, value)| writeln!(f, "hidden {name} {value}"))?;
        self.closed.iter().try_for_each(|day| writeln!(f, "closed {day}"))?;
        for (minute, event) in &self.outside {
            match event {
                Event::Cargo { oil_umol, hydrogen_umol } => writeln!(f, "cargo {minute} {oil_umol} {hydrogen_umol}")?,
                Event::Outage { hours } => writeln!(f, "outage {minute} {hours}")?,
                Event::Quote { day, prices } => writeln!(f, "quote {minute} {day} {} {} {} {}", prices[0], prices[1], prices[2], prices[3])?,
                Event::Gauge(_) => unreachable!("the gauges read by their own clock"),
                Event::Outlook { .. } => unreachable!("none of these seasons tells anything ahead"),
            }
        }
        self.moves.iter().try_for_each(|(minute, seat, what)| writeln!(f, "move {minute} {} {what}", seat.as_str()))
    }
}
impl FromStr for Case {
    type Err = String;
    fn from_str(text: &str) -> Result<Self, String> {
        let mut case = Self { days: FIRST_DAYS, rounds: false, hidden: BTreeMap::new(), closed: Vec::new(), outside: Vec::new(), moves: Vec::new() };
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            let words = &mut line.split_whitespace();
            match words.next() {
                None => {}
                Some("days") => case.days = word(words)?,
                Some("rounds") => case.rounds = true,
                Some("quote") => {
                    let (minute, day) = (word(words)?, word(words)?);
                    case.outside.push((minute, Event::Quote { day, prices: [word(words)?, word(words)?, word(words)?, word(words)?] }));
                }
                Some("hidden") => {
                    case.hidden.insert(word(words)?, word(words)?);
                }
                Some("closed") => case.closed.push(word(words)?),
                Some("cargo") => {
                    let minute = word(words)?;
                    case.outside.push((minute, Event::Cargo { oil_umol: word(words)?, hydrogen_umol: word(words)? }));
                }
                Some("outage") => case.outside.push((word(words)?, Event::Outage { hours: word(words)? })),
                Some("move") => {
                    let (minute, seat) = (word(words)?, word::<String>(words)?);
                    let seat = SeatId::parse(&seat).map_err(|_| format!("{seat} is no seat"))?;
                    case.moves.push((minute, seat, What::read(words)?));
                }
                Some(other) => return Err(format!("cannot read a line that starts with {other}")),
            }
            if words.next().is_some() {
                return Err(format!("too much on the line: {line}"));
            }
        }
        Ok(case)
    }
}

impl Case {
    /// A season's luck. A third of the seasons have a drought: weeks in which no ship brings anything.
    pub fn storm(seed: u64, days: i64) -> Self {
        let mut dice = Dice::of(seed, "storm");
        let mut hidden = BTreeMap::new();
        for knob in knobs() {
            let (least, most) = knob.range;
            let drawn = least + dice.upto((most - least) as u64) as i64;
            // The stocks may also be next to nothing.
            let value = match knob.name.as_str() {
                "tank-1/oil-umol" | "tank-2/hydrogen-umol" if dice.one_in(4) => 1 + dice.any_size(most as u64) as i64,
                name if name.starts_with("cargo-") && !name.ends_with("minutes") && dice.one_in(4) => dice.any_size(most as u64) as i64,
                name if !name.starts_with("cargo-") && dice.one_in(4) => knob.usual,
                _ => drawn,
            };
            if value != knob.usual {
                hidden.insert(knob.name, value);
            }
        }
        let dry = dice.one_in(3).then(|| {
            let start = dice.upto(days as u64) as i64;
            start..start + 14 + dice.upto(60) as i64
        });
        let mut outside = Vec::new();
        let mut taken = BTreeSet::new();
        for day in FIRST_DAYS..days {
            if dice.one_in(3) && !dry.as_ref().is_some_and(|dry| dry.contains(&day)) {
                let minute = day * 24 * 60 + if dice.one_in(2) { 60 * dice.upto(23) } else { dice.upto(24 * 60 - 1) } as i64;
                if taken.insert(minute) {
                    let mut lot = |most: i64| match dice.upto(3) {
                        0 => dice.any_size(most as u64) as i64,
                        1 => most,
                        _ => dice.upto(most as u64) as i64,
                    };
                    let [oil_umol, hydrogen_umol] = DOCK.map(&mut lot);
                    outside.push((minute, Event::Cargo { oil_umol, hydrogen_umol }));
                }
            }
        }
        for day in (0..days).filter(|_| dice.one_in(10)).collect::<Vec<_>>() {
            let hours = if dice.one_in(8) { dice.upto(240) } else { dice.upto(24) } as i64;
            outside.push(((day * 24 + dice.upto(23) as i64) * 60, Event::Outage { hours }));
        }
        outside.sort_by_key(|(minute, _)| *minute);
        outside.dedup_by_key(|(minute, event)| (*minute, matches!(event, Event::Outage { .. })));
        let closed = (0..days).filter(|_| dice.one_in(7)).collect();
        Self { days, rounds: Dice::of(seed, "rounds").one_in(2), hidden, closed, outside, moves: Vec::new() }
    }

    /// The luck of `provisional_casts`, with a ship every third day until the end.
    pub fn market(seed: u64, days: i64) -> Self {
        let secret = casts::outside(&Luck::Addressed(seed), days as usize).secret;
        let hidden = knobs().into_iter().zip(&secret.hidden).filter(|(knob, value)| knob.usual != **value);
        let mut outside: Vec<_> = secret.outside.iter().map(|(at, event)| (at.0 / MINUTE_NS, event.clone())).collect();
        let mut dice = Dice::of(seed, "ships");
        for day in (3 * (CARGOES + 1)..days).step_by(3) {
            let [oil_umol, hydrogen_umol] = ["cargo-1/oil-umol", "cargo-1/hydrogen-umol"].map(|name| {
                let (least, most) = knobs().iter().find(|knob| knob.name == name).expect("a knob of the season").range;
                least + dice.upto((most - least) as u64) as i64
            });
            outside.push((day * 24 * 60, Event::Cargo { oil_umol, hydrogen_umol }));
        }
        Self { days, rounds: true, hidden: hidden.map(|(knob, value)| (knob.name, *value)).collect(), closed: Vec::new(), outside, moves: Vec::new() }
    }

    pub fn secret(&self, caps: Caps) -> Secret {
        let mut secret = Secret::usual();
        for (name, value) in &self.hidden {
            secret = secret.with(name, *value);
        }
        // Whoever asks may be awake at every hour.
        secret.span = Span { days: self.days.max(FIRST_DAYS), wakes: 24 * (self.days.max(FIRST_DAYS) as u32 + 1), caps };
        secret.closed.clone_from(&self.closed);
        let ahead = self.outside.iter().filter(|(minute, _)| *minute <= self.days * 24 * 60);
        secret.outside = ahead.map(|(minute, event)| (SimTimeNs(minute * MINUTE_NS), event.clone())).collect();
        secret
    }
}

/// Room for a season of so many days, from what its calendar can bring at most: two seats, each awake once an hour, and each time as many
/// orders as it has moves.
pub fn caps(days: i64) -> Caps {
    let hours = 24 * (days.max(FIRST_DAYS) as usize + 1);
    Caps {
        orders: 2 * hours,
        order_receipts: 6 * hours,
        order_notices: 6 * hours,
        wakes_ahead: 16,
        wake_notices: 6 * hours,
        wake_receipts: 16 * hours,
    }
}

/// How a season is played.
#[derive(Clone, Copy)]
pub struct Rules {
    pub caps: Caps,
    /// Whether the world is checked after every hour. Only a measurement of what an hour costs leaves that out.
    pub checked: bool,
    /// Look at so many days at most, although the season goes on.
    pub days: i64,
    /// A planted fault.
    pub leak: Option<Leak>,
}
impl Rules {
    pub fn year(days: i64) -> Self {
        Self { caps: caps(days), checked: true, days, leak: None }
    }
}

/// Who sits at the two seats.
pub enum Who {
    Idle,
    /// The calendar of `provisional_season`, month after month, without its standing order.
    Scripted,
    /// Stops the unit in the first hour, and that is all.
    Holder,
    /// The planner of `provisional_planner`.
    Planner(Box<desk::Manager>),
    Random(Box<Operator>),
    /// Whatever the case's own list says.
    Record,
}

#[derive(Clone)]
pub struct Operator {
    dice: Dice,
    orders: u32,
}
impl Operator {
    pub fn new(seed: u64) -> Self {
        Self { dice: Dice::of(seed, "operator"), orders: 0 }
    }
    fn order(&mut self, world: &Simulation<'_>) -> Order {
        let dice = &mut self.dice;
        self.orders += u32::from(!dice.one_in(8));
        let held = mass(world.state(), 3) as i64;
        let at_least_fg = dice.pick(&[0, 1, held, held.saturating_add(1), held.saturating_sub(1), i64::MAX, season::SLOW_DOWN_AT_FG as i64, -1]);
        let rate = dice.pick(&[FULL_RATE / 2, FULL_RATE, FULL_RATE, FULL_RATE / 4, 1, 0]);
        let hours = dice.pick(&[0, 1, 2, 12, 24, 24, 72, 720, 1_000_000]);
        Order { number: self.orders, at_least_fg, rate, hours, lead_hours: dice.pick(&[0, 1, 12, 48]) }
    }
    /// What the seat tries at this wake. It looks into the tanks, which no real seat can.
    pub fn moves(&mut self, seat: &SeatId, world: &Simulation<'_>) -> Vec<What> {
        let wanted = if self.dice.one_in(3) { 0 } else { 1 + self.dice.upto(3) };
        (0..wanted).map(|_| if self.dice.one_in(12) { self.stray(world) } else { self.usual(seat, world) }).collect()
    }
    fn usual(&mut self, seat: &SeatId, world: &Simulation<'_>) -> What {
        if *seat == planner() {
            return match self.dice.upto(9) {
                0..=3 => What::Rate(match self.dice.upto(3) {
                    0 => self.dice.pick(&[0, 1, 2, 3, FULL_RATE, 2 * FULL_RATE - 1, 2 * FULL_RATE, 2 * FULL_RATE + 1, u64::MAX]),
                    1 => self.dice.any_size(2 * FULL_RATE),
                    _ => self.dice.upto(2 * FULL_RATE),
                }),
                4 | 5 => What::Mode(self.dice.upto(1) as u8),
                6 | 7 => What::Install(self.order(world)),
                8 if self.orders > 0 => match self.dice.upto(2) {
                    0 => What::Revoke(self.dice.upto(self.orders.into()) as u32),
                    _ => What::Replace(self.orders, self.order(world)),
                },
                _ => What::WakeMe,
            };
        }
        let tank = 3 + self.dice.upto(1) as u8;
        match self.dice.upto(4) {
            0 | 1 => What::Ship(tank, 1 + self.dice.upto(3) as u8),
            2 => {
                // A lift is weighed out in milligrams, and a tank rarely holds a whole number of them.
                let held = (mass(world.state(), tank) / 1_000_000_000_000) as u64;
                What::Lift(tank, self.dice.pick(&[0, 1, held.saturating_sub(1), held, held + 1, u64::MAX]))
            }
            3 => What::Lift(tank, self.dice.any_size(4_000_000)),
            _ => What::Abstain,
        }
    }
    /// A move that nobody in this seat should make.
    fn stray(&mut self, world: &Simulation<'_>) -> What {
        match self.dice.upto(7) {
            0 => What::Jam,
            1 => What::Mode(self.dice.upto(255) as u8),
            2 => What::Ship(self.dice.upto(255) as u8, self.dice.upto(255) as u8),
            3 => What::Lift(self.dice.upto(6) as u8, self.dice.roll()),
            4 => What::Rate(self.dice.roll()),
            5 => What::Install(self.order(world)),
            _ => What::Odd(self.dice.upto(u64::from(ODD) - 1) as u8),
        }
    }
}

/// A code and its words without their numbers and digests: the same for everything of one kind.
pub fn cause_of(code: impl Display, words: &str) -> String {
    let told = words.split_once(" ns: ").map_or(words, |(_, rest)| rest);
    let mut cause = format!("{code}: ");
    for word in told.split_inclusive(|letter: char| !letter.is_ascii_alphanumeric()) {
        let bare = word.trim_end_matches(|letter: char| !letter.is_ascii_alphanumeric());
        let digest = bare.len() == 64 && bare.bytes().all(|byte| byte.is_ascii_hexdigit());
        for letter in if digest { &word[63..] } else { word }.chars() {
            if !letter.is_ascii_digit() && !(digest && letter.is_ascii_hexdigit()) {
                cause.push(if letter.is_control() { ' ' } else { letter });
            } else if !cause.ends_with('#') {
                cause.push('#');
            }
        }
    }
    cause.truncate(cause.floor_char_boundary(400));
    cause
}

/// Why a season did not reach its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub at_minute: i64,
    /// The same for every stop of the same kind: the code and the words without their numbers.
    pub cause: String,
    pub words: String,
}
impl Stop {
    pub fn new(at: SimTimeNs, code: impl Display, words: String) -> Self {
        Self { at_minute: at.0.div_euclid(MINUTE_NS), cause: cause_of(code, &words), words }
    }
    pub fn panicked(at: SimTimeNs, panic: &(dyn std::any::Any + Send)) -> Self {
        let words = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_owned()));
        Self::new(at, "panic", words.unwrap_or_default())
    }
    fn refused(at: SimTimeNs, refusal: &Refusal) -> Self {
        Self::new(at, refusal.code().value(), refusal.what().to_owned())
    }
}

/// What a season's checks and its clock found.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    pub hours: i64,
    /// Moves that ran, and that were refused.
    pub moves: [u64; 2],
    /// Times that the digests of the stocks, of the state and of the world were made again from what they stand for.
    pub remade: u64,
    /// Seconds for the hours, the moves and the checks, month by month.
    pub months: Vec<[f64; 3]>,
    /// How often each refusal came in the first thirty days, and in all.
    pub refusals: BTreeMap<String, [u64; 2]>,
}
impl Tally {
    fn refused(&mut self, at: SimTimeNs, cause: String) {
        self.moves[1] += 1;
        let [early, all] = self.refusals.entry(cause).or_default();
        *early += u64::from(at.0 < FIRST_DAYS * DAY_NS);
        *all += 1;
    }
}

pub struct Ran {
    pub stop: Option<Stop>,
    pub tally: Tally,
    /// What was played, as far as it got.
    pub case: Case,
    /// Which of its moves ran.
    pub moved: Vec<bool>,
    /// The most that each of the season's books held.
    pub filled: Caps,
    pub digest: Digest32,
    /// The plant at the end, apart from the list of what was refused.
    pub plant: Option<Physical>,
}
impl Ran {
    /// The same season without the moves that did not run.
    pub fn without_refused(&self) -> Case {
        let mut ran = self.moved.iter();
        let mut case = self.case.clone();
        case.moves.retain(|_| ran.next() == Some(&true));
        case
    }
    /// Compare what became of a move with what the rules say of it.
    fn settle(&mut self, referee: &mut Referee, notice: bool, place: usize, fate: Fate, words: &str) -> Result<(), Stop> {
        let (minute, seat, what) = &self.case.moves[place];
        let at = SimTimeNs(minute * MINUTE_NS);
        let (must, why) = referee.judge(seat, notice, what);
        if fate != must {
            let words = format!("{what} of {}: by the rules {must:?} {why}, and in the world {fate:?} {words}", seat.as_str());
            return Err(Stop::new(at, "rules", words));
        }
        self.moved[place] = fate == Fate::Runs;
        match fate {
            Fate::Runs => self.tally.moves[0] += 1,
            Fate::Loses => self.tally.refused(at, format!("lost: {why}")),
            Fate::Breaks => self.tally.refused(at, format!("broke: {why}")),
            Fate::Refused(code) => self.tally.refused(at, format!("{code}: {why}")),
        }
        Ok(())
    }
}

fn fuller(a: Caps, b: Caps) -> Caps {
    Caps {
        orders: a.orders.max(b.orders),
        order_receipts: a.order_receipts.max(b.order_receipts),
        order_notices: a.order_notices.max(b.order_notices),
        wakes_ahead: a.wakes_ahead.max(b.wakes_ahead),
        wake_notices: a.wake_notices.max(b.wake_notices),
        wake_receipts: a.wake_receipts.max(b.wake_receipts),
    }
}

/// Nothing may be less than nothing.
fn negative(state: &OperationalState<'_>) -> Option<String> {
    let short = |stock: &StreamInventory| {
        let row = stock.rows().iter().find(|(_, amount)| match amount {
            MaterialAmount::Species { umol, carry_nmol } => i128::from(*umol) * 1000 + i128::from(*carry_nmol) < 0,
            MaterialAmount::Attributed { bulk_umol, ash_ug } => bulk_umol.iter().chain([ash_ug]).any(|amount| *amount < 0),
        });
        let trace = stock.traces().iter().find(|(_, amount)| **amount < 0);
        row.map(|row| format!("{row:?}")).or(trace.map(|trace| format!("{trace:?}")))
    };
    let tanks = state.farm().tanks().iter().map(|(id, tank)| (format!("{id:?}"), tank.inventory()));
    let units = state.process().holdups.iter().flat_map(|(id, held)| held.iter().map(move |held| (format!("{id:?}"), &held.inventory)));
    tanks.chain(units).find_map(|(place, stock)| short(stock).map(|what| format!("{place} holds {what}")))
}

/// Make the digests of the stocks and of the state again from what they stand for. A stock remembers its digest, so each stock is made again from
/// its rows. Three digests are chains, which nothing in the present state gives back: the unit's hours, the releases of product and the tanks'
/// histories. So are the books' histories in the host. Only playing the season again makes those.
fn remade(m: &Materials, state: &OperationalState<'_>) -> Result<(), String> {
    let tanks = state.farm().tanks().values().map(|tank| tank.inventory());
    for stock in tanks.chain(state.process().holdups.values().flatten().map(|held| &held.inventory)) {
        let rows = stock.rows().iter().map(|(component, amount)| (*component, *amount));
        let traces = stock.traces().iter().map(|(trace, amount)| (*trace, *amount));
        let again = StreamInventory::new(&m.layout, rows, traces).map_err(|error| format!("a stock cannot be made again: {error:?}"))?;
        if again.digest() != stock.digest() {
            return Err("a stock's digest is not that of its rows".into());
        }
    }
    let again = OperationalState::new(state.farm().clone(), state.process_sequence().clone());
    let again = again.map_err(|error| format!("the state cannot be made again: {error:?}"))?;
    if again.digest() != state.digest() {
        return Err("the state's digest is not that of what it holds".into());
    }
    Ok(())
}

/// What a refused move must leave alone: the state with all its chains, the controls, and the season's own plant.
pub type Physical = (Digest32, Digest32, Digest32);
fn physical(world: &Simulation<'_>) -> Physical {
    let control = world.driver().control();
    (physical_state(world), DecisionAdapter::digest(control), forl_world::provisional::SyntheticPlant::digest(world.driver().plant()))
}

fn check(m: &Materials, world: &Simulation<'_>, remake: bool) -> Result<(), (&'static str, String)> {
    let left = residual(world);
    if left != Residual::default() {
        return Err(("closure", format!("the books do not close: {left:?}")));
    }
    if let Some(what) = negative(world.state()) {
        return Err(("negative", what));
    }
    if let Some((seat, at)) = world.driver().missed_wakes().first() {
        return Err(("missed", format!("{} was not woken at {} ns", seat.as_str(), at.0)));
    }
    if remake {
        remade(m, world.state()).map_err(|words| ("digest", words))?;
        world.fork().map_err(|error| ("digest", format!("the world's digest is not that of its parts: {error}")))?;
    }
    Ok(())
}

/// Play a season. Every hour is checked, and every sixth hour the digests are made again from what they stand for.
pub fn play(m: &Materials, case: &Case, who: Who, rules: Rules) -> Ran {
    play_to(m, case, who, rules, &mut |_, _, _| {})
}

/// What the world itself has used, without the checks and the notes of this program.
#[derive(Clone, Copy, Default)]
pub struct Spent {
    time: Duration,
    allocated: u64,
}

struct Since(Instant, u64);
impl Since {
    fn now() -> Self {
        let allocated = allocated();
        Self(Instant::now(), allocated)
    }
    fn add_to(&self, spent: &mut Spent) {
        spent.time += self.0.elapsed();
        spent.allocated += allocated() - self.1;
    }
}

/// The bytes that this process has asked for so far. Only a library that is loaded before it can count them, because this workspace has no
/// unsafe code: `scripts/e2e/rc_18_allocated.c` answers under this name. Without it the count stays at zero.
fn allocated() -> u64 {
    std::env::var("FORL_ALLOCATED_BYTES").map_or(0, |bytes| bytes.parse().expect("a number of bytes"))
}

/// What is shown after each hour: its number, what the passing of time and the answers to the seats have used, and the world.
type Each<'a> = &'a mut dyn FnMut(i64, [Spent; 2], &Simulation);

/// The same, and show the world as it is after each hour.
fn play_to(m: &Materials, case: &Case, who: Who, rules: Rules, each: Each<'_>) -> Ran {
    let mut ran = Ran {
        stop: None,
        tally: Tally::default(),
        case: Case { moves: Vec::new(), ..case.clone() },
        moved: Vec::new(),
        filled: Caps { orders: 0, order_receipts: 0, order_notices: 0, wakes_ahead: 0, wake_notices: 0, wake_receipts: 0 },
        digest: Digest32::of_content(b""),
        plant: None,
    };
    let run = catch_unwind(AssertUnwindSafe(|| hours(m, case, who, rules, &mut ran, each)));
    ran.stop = run.unwrap_or_else(|panic| Err(Stop::panicked(SimTimeNs(ran.tally.hours * HOUR_NS), &*panic))).err();
    ran
}

fn hours(m: &Materials, case: &Case, mut who: Who, rules: Rules, ran: &mut Ran, each: Each<'_>) -> Result<(), Stop> {
    let mut secret = case.secret(rules.caps);
    secret.leak = rules.leak;
    // The planner's standing orders have a scope of their own.
    let mut runner = if matches!(who, Who::Planner(_)) { desk::runner(m, secret) } else { season::runner_of(m, secret) };
    runner.open(&season::season(), BranchId(0)).map_err(|refusal| Stop::refused(SimTimeNs(0), &refusal))?;
    let mut record = case.moves.iter().peekable();
    let mut referee = Referee::new(case, rules.caps.orders);
    for hour in 0..=case.days.min(rules.days) * 24 {
        let at = SimTimeNs(hour * HOUR_NS);
        if hour % (24 * FIRST_DAYS) == 0 {
            ran.tally.months.push([0.0; 3]);
        }
        let mut took = [Spent::default(); 3];
        let begin = Since::now();
        let advanced = runner.advance_until(at, &BUDGET);
        begin.add_to(&mut took[0]);
        ran.tally.hours = hour;
        let world = runner.world().expect("an open season");
        let now = world.now();
        ran.filled = fuller(ran.filled, world.driver().filled());
        ran.digest = world.digest();
        advanced.map_err(|refusal| Stop::refused(now, &refusal))?;
        let broken = |(rule, words): (&str, String)| Stop::new(at, rule, words);
        let begin = Since::now();
        if rules.checked {
            check(m, world, hour % 6 == 0).map_err(broken)?;
            ran.tally.remade += u64::from(hour % 6 == 0);
        }
        begin.add_to(&mut took[2]);
        let minute = hour * 60;
        referee.begin(at);
        let mut ports = runner.ports().map_err(|refusal| Stop::refused(at, &refusal))?;
        // Who is awake, and whether for a notice only.
        let awake = ports.iter().map(|port| (port.message().wake.seat().clone(), !port.message().access.economic_allowed()));
        let awake: Vec<(SeatId, bool)> = awake.collect();
        if case.rounds && !awake.is_empty() {
            // The places in the record of the moves that wait at each port.
            let mut waiting: Vec<Vec<usize>> = Vec::new();
            if let Who::Planner(manager) = &mut who {
                manager.turn(&mut ports).map_err(|words| Stop::new(at, "planner", words))?;
            } else {
                for (port, (seat, _)) in ports.iter_mut().zip(&awake) {
                    let mut line = Vec::new();
                    for what in wanted(&mut who, &mut record, seat, runner.world().expect("an open season"), minute) {
                        ran.case.moves.push((minute, seat.clone(), what.clone()));
                        ran.moved.push(false);
                        let must = referee.port(seat, line.len(), &what);
                        let said = port.apply_checked(seat, what.to_move(seat, at)).map_err(|refusal| (refusal.code().value(), refusal.what().to_owned()));
                        match (must, said) {
                            (None, Ok(_)) => line.push(ran.case.moves.len() - 1),
                            (Some((code, why)), Err((said, _))) if said == code => ran.tally.refused(at, format!("{code}: {why}")),
                            (must, said) => {
                                let words = format!("{what} of {}: by the rules {must:?}, and at the port {said:?}", seat.as_str());
                                return Err(Stop::new(at, "rules", words));
                            }
                        }
                    }
                    waiting.push(line);
                }
            }
            let begin = Since::now();
            let before = rules.checked.then(|| physical(runner.world().expect("an open season")));
            begin.add_to(&mut took[2]);
            let begin = Since::now();
            runner.answer(ports).map_err(|refusal| Stop::refused(at, &refusal))?;
            begin.add_to(&mut took[1]);
            let begin = Since::now();
            let world = runner.world().expect("an open season");
            let already = ran.tally.moves[0];
            for (k, (seat, notice)) in awake.iter().enumerate() {
                let answers = world.driver().answers(seat);
                if waiting.get(k).is_some_and(|line| line.len() != answers.len()) {
                    return Err(Stop::new(at, "rules", format!("{} answers for the moves {:?} of {}", answers.len(), waiting[k], seat.as_str())));
                }
                for (place, answer) in answers.iter().enumerate() {
                    let (fate, words) = match &answer.verdict {
                        Verdict::Applied(_) => (Fate::Runs, String::new()),
                        Verdict::LostTo(_) => (Fate::Loses, String::new()),
                        // The seat learns no more than this, and the world goes on without the move.
                        Verdict::Refused { reason, .. } if reason == "the world could not run this move" => (Fate::Breaks, reason.clone()),
                        Verdict::Refused { code, reason, .. } => (Fate::Refused(*code), reason.clone()),
                        Verdict::TooLate => return Err(Stop::new(at, "rules", "a season without a time limit was late".into())),
                    };
                    match waiting.get(k) {
                        Some(line) => ran.settle(&mut referee, *notice, line[place], fate, &words)?,
                        // The planner's orders are not those that the referee knows. It has never been refused, and if it is, somebody must look.
                        None if fate == Fate::Runs => ran.tally.moves[0] += 1,
                        None => return Err(Stop::new(at, "rules", format!("the planner's move: {fate:?} {words}"))),
                    }
                }
            }
            // If some of them ran, only the season without the others can show what these did.
            if ran.tally.moves[0] == already && before.is_some_and(|before| physical(world) != before) {
                return Err(Stop::new(at, "refused", "a round in which no move ran changed the plant".into()));
            }
            begin.add_to(&mut took[2]);
        }
        for (seat, notice) in awake.iter().filter(|_| !case.rounds) {
            for what in wanted(&mut who, &mut record, seat, runner.world().expect("an open season"), minute) {
                ran.case.moves.push((minute, seat.clone(), what.clone()));
                ran.moved.push(false);
                let begin = Since::now();
                let before = rules.checked.then(|| physical(runner.world().expect("an open season")));
                begin.add_to(&mut took[2]);
                let begin = Since::now();
                let done = runner.apply_checked(seat, what.to_move(seat, at));
                begin.add_to(&mut took[1]);
                let begin = Since::now();
                let words = done.as_ref().err().map_or("", |refusal| refusal.what());
                let fate = match &done {
                    Ok(_) => Fate::Runs,
                    Err(_) if words.starts_with("the season stopped") => Fate::Breaks,
                    Err(_) if words.contains(": SameTickConflict {") => Fate::Loses,
                    Err(refusal) => Fate::Refused(refusal.code().value()),
                };
                ran.settle(&mut referee, *notice, ran.moved.len() - 1, fate, words)?;
                if fate != Fate::Runs && before.is_some_and(|before| physical(runner.world().expect("an open season")) != before) {
                    return Err(Stop::new(at, "refused", format!("a refused move changed the plant: {what}: {words}")));
                }
                begin.add_to(&mut took[2]);
            }
            if runner.world().expect("an open season").driver().unanswered() == Some(seat) {
                runner.apply_checked(seat, abstain(None)).map_err(|refusal| Stop::refused(at, &refusal))?;
            }
        }
        if rules.checked && took[1].time > Duration::ZERO {
            let begin = Since::now();
            check(m, runner.world().expect("an open season"), false).map_err(broken)?;
            begin.add_to(&mut took[2]);
        }
        ran.filled = fuller(ran.filled, runner.world().expect("an open season").driver().filled());
        for (sum, part) in ran.tally.months.last_mut().expect("a month").iter_mut().zip(took) {
            *sum += part.time.as_secs_f64();
        }
        each(hour, [took[0], took[1]], runner.world().expect("an open season"));
    }
    let world = runner.world().expect("an open season");
    ran.plant = Some(physical(world));
    if world.driver().closes().len() as i64 != case.days.min(rules.days) {
        return Err(Stop::new(world.now(), "closes", format!("{} days were closed", world.driver().closes().len())));
    }
    Ok(())
}

type Recorded<'a> = std::iter::Peekable<std::slice::Iter<'a, (i64, SeatId, What)>>;

/// What a seat tries at this wake.
fn wanted(who: &mut Who, record: &mut Recorded<'_>, seat: &SeatId, world: &Simulation<'_>, minute: i64) -> Vec<What> {
    match who {
        Who::Idle | Who::Planner(_) => Vec::new(),
        Who::Holder => if minute == 0 && *seat == planner() { vec![What::Rate(0)] } else { Vec::new() },
        Who::Scripted => {
            let month = SimTimeNs(minute * MINUTE_NS % (FIRST_DAYS * DAY_NS));
            season::moves(seat, month).iter().filter_map(script).collect()
        }
        Who::Random(operator) => operator.moves(seat, world),
        Who::Record => {
            let mut mine = Vec::new();
            while record.next_if(|(when, _, _)| *when < minute).is_some() {}
            while let Some((_, _, what)) = record.next_if(|(when, who, _)| *when == minute && who == seat) {
                mine.push(what.clone());
            }
            mine
        }
    }
}

/// The scripted moves in the words of a record. Its standing order has a date of its own and stays out.
fn script(mv: &AgentMove) -> Option<What> {
    let AgentMove::Decide(card) = mv else { return None };
    let bytes = &card.args.0.bytes;
    match card.verb.as_str() {
        "set-rate" => Some(What::Rate(u64::from_le_bytes(bytes[..].try_into().ok()?))),
        "set-mode" => Some(What::Mode(bytes[0])),
        "ship" => Some(What::Ship(bytes[0], bytes[1])),
        _ => None,
    }
}

/// The shortest season that still stops for the same cause: leave out whole days and close the gap, then moves, events and hidden numbers, first
/// in long runs and then one at a time, until nothing more can go. Also says how many seasons that took.
pub fn shrink(m: &Materials, case: &Case, cause: &str, rules: Rules, workers: usize) -> (Case, usize) {
    let stops = |case: &Case| play(m, case, Who::Record, rules).stop.is_some_and(|stop| stop.cause == cause);
    let mut shrinker = Shrinker::new(&stops, workers);
    let mut best = case.clone();
    loop {
        let before = best.clone();
        let Some(stop) = play(m, &best, Who::Record, rules).stop.filter(|stop| stop.cause == cause) else { return (best, shrinker.tries) };
        let last = stop.at_minute;
        let mut cut = best.clone();
        cut.days = cut.days.min(last.div_euclid(24 * 60) + 1).max(1);
        cut.moves.retain(|(when, _, _)| *when <= last);
        cut.outside.retain(|(when, _)| *when <= last);
        cut.closed.retain(|day| *day <= last / (24 * 60));
        if shrinker.first(&[cut.clone()]).is_some() {
            best = cut;
        }
        shrinker.fewer(&mut best, |case| case.days as usize, |case, from, run| case.without_days(from as i64, run as i64));
        shrinker.fewer(&mut best, |case| case.moves.len(), |case, from, run| drop(case.moves.drain(from..from + run)));
        shrinker.fewer(&mut best, |case| case.outside.len(), |case, from, run| drop(case.outside.drain(from..from + run)));
        shrinker.fewer(&mut best, |case| case.closed.len(), |case, from, run| drop(case.closed.drain(from..from + run)));
        shrinker.fewer(
            &mut best,
            |case| case.hidden.len(),
            |case, from, run| {
                let mut place = 0..;
                case.hidden.retain(|_, _| !(from..from + run).contains(&place.next().expect("a place")));
            },
        );
        if best == before {
            return (best, shrinker.tries);
        }
    }
}

impl Case {
    fn without_days(&mut self, from: i64, run: i64) {
        let (first, next) = (from * 24 * 60, (from + run) * 24 * 60);
        let gap = first..next;
        self.days = (self.days - run).max(1);
        self.moves.retain(|(when, _, _)| !gap.contains(when));
        self.outside.retain(|(when, _)| !gap.contains(when));
        self.closed.retain(|day| !(from..from + run).contains(day));
        let earlier = |when: &mut i64, next: i64, by: i64| *when -= if *when >= next { by } else { 0 };
        self.moves.iter_mut().for_each(|(when, _, _)| earlier(when, next, next - first));
        self.outside.iter_mut().for_each(|(when, _)| earlier(when, next, next - first));
        self.closed.iter_mut().for_each(|day| earlier(day, from + run, run));
    }
}

/// Tries shorter cases, several at once, and keeps whatever still stops.
pub struct Shrinker<'a, C> {
    stops: &'a (dyn Fn(&C) -> bool + Sync),
    workers: usize,
    pub tries: usize,
}
impl<'a, C: Clone + Sync> Shrinker<'a, C> {
    pub fn new(stops: &'a (dyn Fn(&C) -> bool + Sync), workers: usize) -> Self {
        Self { stops, workers, tries: 0 }
    }
    /// The first of these cases that stops. They all run at once.
    fn first(&mut self, cases: &[C]) -> Option<usize> {
        self.tries += cases.len();
        let stops = self.stops;
        std::thread::scope(|scope| {
            let running: Vec<_> = cases.iter().map(|case| scope.spawn(move || stops(case))).collect();
            let done: Vec<bool> = running.into_iter().map(|run| run.join().expect("a season catches its own panics")).collect();
            done.into_iter().position(|stops| stops)
        })
    }
    /// Leave out runs of whatever `count` counts.
    pub fn fewer(&mut self, best: &mut C, count: impl Fn(&C) -> usize, without: impl Fn(&mut C, usize, usize)) {
        let mut run = count(best);
        while run > 0 {
            let mut from = 0;
            while from < count(best) {
                let starts: Vec<usize> = (from..count(best)).step_by(run).take(self.workers.max(1)).collect();
                let shorter = |&start: &usize| {
                    let mut case = best.clone();
                    without(&mut case, start, run.min(count(best) - start));
                    case
                };
                let cases: Vec<C> = starts.iter().map(shorter).collect();
                match self.first(&cases) {
                    Some(place) => {
                        best.clone_from(&cases[place]);
                        from = starts[place];
                        // A day is never left out for good: a season has one at least.
                        if count(best) <= 1 {
                            return;
                        }
                    }
                    None => from = starts[starts.len() - 1] + run,
                }
            }
            run /= 2;
        }
    }
}

/// Digests made and bytes digested, by schema tag. They are the same on every computer.
type Digested = BTreeMap<&'static str, [u64; 2]>;

/// What a season digests in each stretch of so many days.
pub fn digested(m: &Materials, seed: u64, who: &str, days: i64, stretch: i64) -> Result<Vec<Digested>, String> {
    let stretches = Rc::new(RefCell::new(vec![Digested::new()]));
    let sink = Rc::clone(&stretches);
    let (case, who) = season_of(who, seed, days)?;
    let note = move |record: HashedRecord<'_>| {
        // A build with debug assertions makes whole histories again, to check their digests. That is no part of an hour's work.
        if cfg!(debug_assertions) && record.verification {
            return;
        }
        let mut stretches = sink.borrow_mut();
        let by_tag = stretches.last_mut().expect("the first one is there");
        let [made, bytes] = by_tag.entry(record.tag.unwrap_or("(content)")).or_default();
        *made += 1;
        *bytes += record.canonical.len() as u64;
    };
    let mut each = |hour: i64, _: [Spent; 2], _: &Simulation| {
        if hour > 0 && hour < days * 24 && hour % (stretch * 24) == 0 {
            stretches.borrow_mut().push(Digested::new());
        }
    };
    let ran = probe_digests(note, || play_to(m, &case, who, Rules { checked: false, ..Rules::year(days) }, &mut each));
    match ran.stop {
        Some(stop) => Err(stop.words),
        None => Ok(stretches.take()),
    }
}

/// What an hour costs in each month. Digests and bytes are the same on every computer, and the time is not.
fn months(m: &Materials, seed: u64, who: &str, days: i64) -> Result<(), String> {
    let (case, seats) = season_of(who, seed, days)?;
    let (mut hours, mut states) = (Vec::new(), Vec::new());
    let mut each = |hour: i64, [passing, answers]: [Spent; 2], world: &Simulation| {
        hours.push(Spent { time: passing.time + answers.time, allocated: passing.allocated + answers.allocated });
        if hour > 0 && (hour % (24 * FIRST_DAYS) == 0 || hour == 24 * days) {
            states.push(world.digest());
        }
    };
    let ran = play_to(m, &case, seats, Rules { checked: false, ..Rules::year(days) }, &mut each);
    if let Some(stop) = ran.stop {
        return Err(stop.words);
    }
    let digests = digested(m, seed, who, days, FIRST_DAYS)?;
    // A digest that does not agree with its history stops the program.
    let checked = if cfg!(debug_assertions) { "agrees" } else { "not made" };
    println!("month,digests_an_hour,hashed_bytes_an_hour,allocated_bytes_an_hour,allocated_bytes_in_the_largest_hour,microseconds_an_hour,full_check,state");
    // The first hour opens the season.
    for (month, (hours, digests)) in hours[1..].chunks(24 * FIRST_DAYS as usize).zip(digests).enumerate() {
        let mean = |sum: f64| sum / hours.len() as f64;
        let [made, bytes] = [0, 1].map(|k| mean(digests.values().map(|row| row[k]).sum::<u64>() as f64));
        let allocated = mean(hours.iter().map(|hour| hour.allocated).sum::<u64>() as f64);
        let largest = hours.iter().map(|hour| hour.allocated).max().unwrap_or(0);
        let time = mean(hours.iter().map(|hour| hour.time).sum::<Duration>().as_secs_f64() * 1e6);
        println!("{},{made:.1},{bytes:.0},{allocated:.0},{largest},{time:.0},{checked},{}", month + 1, states[month]);
    }
    Ok(())
}

/// Every settled instant works on copies of these parts, so that a refusal changes nothing. How long it takes to make a copy and to drop it after
/// so many days, and how long to make the host's digest: the middle of 101 tries, in microseconds. Then the season's seconds, month by month.
type Costs = (Vec<(&'static str, f64)>, Vec<[f64; 3]>);
fn copies(m: &Materials, seed: u64, who: &str, days: i64, all: i64) -> Result<Costs, String> {
    fn middle<T>(work: impl Fn() -> T) -> f64 {
        let once = |_| {
            let begin = Instant::now();
            drop(std::hint::black_box(work()));
            begin.elapsed()
        };
        let mut tries: Vec<Duration> = (0..101).map(once).collect();
        tries.sort();
        tries[50].as_secs_f64() * 1e6
    }
    let mut took = Vec::new();
    let mut each = |hour: i64, _: [Spent; 2], world: &Simulation| {
        if hour < days * 24 {
            return;
        }
        let host = world.driver();
        took = vec![
            ("copy the tanks and units", middle(|| world.state().clone())),
            ("copy the events", middle(|| world.queue().clone())),
            ("copy the host with all its books", middle(|| host.clone())),
            ("of that the season's plant", middle(|| host.plant().clone())),
            ("of that the season's controls", middle(|| host.control().clone())),
            ("make the host's digest", middle(|| OperationalDriver::digest(host))),
        ];
    };
    let (case, who) = season_of(who, seed, all)?;
    let ran = play_to(m, &case, who, Rules { checked: false, days, ..Rules::year(all) }, &mut each);
    ran.stop.map_or(Ok((took, ran.tally.months)), |stop| Err(stop.words))
}

/// What an hour costs in the first month and in the last one, part by part.
fn cost(m: &Materials, seed: u64, who: &str, days: i64) -> Result<(), String> {
    println!("part,microseconds_after_the_first_month,microseconds_at_the_end");
    let [early, late] = [FIRST_DAYS, days].map(|upto| copies(m, seed, who, upto, days));
    let ((early, _), (late, months)) = (early?, late?);
    for ((what, early), (_, late)) in early.into_iter().zip(late) {
        println!("{what},{early:.1},{late:.1}");
    }
    println!("\nwhole_hour,milliseconds_first_month,milliseconds_month_{}", days / FIRST_DAYS);
    let [first, last] = [0, (days / FIRST_DAYS) as usize - 1].map(|month| months[month].map(|seconds| seconds * 1e3 / (24 * FIRST_DAYS) as f64));
    println!("time passes,{:.2},{:.2}\nthe seats move,{:.2},{:.2}", first[0], last[0], first[1], last[1]);
    let digests = digested(m, seed, who, days, FIRST_DAYS)?;
    let (first, last) = (&digests[0], &digests[digests.len() - 1]);
    let hours = (24 * FIRST_DAYS) as f64;
    println!("\ntag,digests_an_hour_first_month,digests_an_hour_last_month,bytes_an_hour_first_month,bytes_an_hour_last_month");
    let mut sums = [0.0; 4];
    for tag in digests.iter().flat_map(|month| month.keys()).collect::<BTreeSet<_>>() {
        let of = |table: &Digested, k: usize| table.get(tag).map_or(0, |row| row[k]) as f64 / hours;
        let row = [of(first, 0), of(last, 0), of(first, 1), of(last, 1)];
        println!("{tag},{:.1},{:.1},{:.0},{:.0}", row[0], row[1], row[2], row[3]);
        sums.iter_mut().zip(row).for_each(|(sum, part)| *sum += part);
    }
    println!("all,{:.1},{:.1},{:.0},{:.0}", sums[0], sums[1], sums[2], sums[3]);
    Ok(())
}

/// A season's luck and who plays it.
pub fn season_of(who: &str, seed: u64, days: i64) -> Result<(Case, Who), String> {
    let who = match who {
        "idle" => Who::Idle,
        "scripted" => Who::Scripted,
        "random" => Who::Random(Box::new(Operator::new(seed))),
        "holder" => Who::Holder,
        "planner" => {
            let mut book = blind_book();
            book.prices = vec![FIRST_PRICES; days as usize + 1];
            let (_, usual) = book.cargoes[0];
            book.cargoes = (1..days as usize).filter(|day| day % 3 == 0).map(|day| (day, usual)).collect();
            Who::Planner(Box::new(desk::Manager::new(&book, desk::exact())))
        }
        other => return Err(format!("nobody is called {other}")),
    };
    // These two are RC-11's casts, and so is their luck.
    let case = if matches!(who, Who::Holder | Who::Planner(_)) { Case::market(seed, days) } else { Case::storm(seed, days) };
    Ok((case, who))
}

/// The rows of one season, for `sum`.
fn rows(who: &str, seed: u64, days: i64) -> Result<String, String> {
    use std::fmt::Write;
    let mut out = String::new();
    let mut write = |stop: Option<Stop>, hours: i64, [ran, refused]: [u64; 2], remade: u64, digest: Digest32, refusals: &BTreeMap<String, [u64; 2]>| {
        let (minute, cause) = stop.map_or((-1, String::new()), |stop| (stop.at_minute, stop.cause));
        let _ = writeln!(out, "season\t{who}\t{seed}\t{days}\t{hours}\t{ran}\t{refused}\t{remade}\t{digest}\t{minute}\t{cause}");
        for (cause, [early, all]) in refusals {
            let _ = writeln!(out, "refusal\t{who}\t{seed}\t{early}\t{all}\t{cause}");
        }
    };
    let m = Materials::new();
    if who == "bare" {
        let (operator, case) = bare::Operator::new(seed);
        let ran = bare::play(&m, &case, Some(operator), 24 * days, None);
        let judged = ran.refusals.into_iter().map(|(cause, times)| (format!("{cause} ({})", bare::judged(&cause).unwrap_or("NOT JUDGED")), times));
        write(ran.stop, ran.hours, ran.steps, ran.remade, ran.digest, &judged.collect());
        let _ = writeln!(out, "idle\t{who}\t{seed}\t{}", ran.idle);
        if seed.is_multiple_of(16) {
            let again = bare::play(&m, &ran.case, None, 0, None);
            let _ = writeln!(out, "again\t{who}\t{seed}\t{}", if again.digest == ran.digest { "same" } else { "DIFFERENT" });
        }
        return Ok(out);
    }
    let (case, seats) = season_of(who, seed, days)?;
    let ran = play(&m, &case, seats, Rules::year(days));
    write(ran.stop.clone(), ran.tally.hours, ran.tally.moves, ran.tally.remade, ran.digest, &ran.tally.refusals);
    let (most, room) = (ran.filled, caps(days));
    for (name, most, room) in [
        ("orders", most.orders, room.orders),
        ("order receipts", most.order_receipts, room.order_receipts),
        ("order notices", most.order_notices, room.order_notices),
        ("wakes ahead", most.wakes_ahead, room.wakes_ahead),
        ("wake notices", most.wake_notices, room.wake_notices),
        ("wake receipts", most.wake_receipts, room.wake_receipts),
    ] {
        let _ = writeln!(out, "book\t{who}\t{seed}\t{most}\t{room}\t{name}");
    }
    for (month, [hours, moves, checks]) in ran.tally.months.iter().enumerate() {
        let _ = writeln!(out, "month\t{who}\t{seed}\t{}\t{hours:.3}\t{moves:.3}\t{checks:.3}", month + 1);
    }
    // Where the seats of an instant move together, no single refusal can be looked at. So the season is played again without the moves that did
    // not run, and the plant must come out the same.
    if who == "random" && ran.case.rounds {
        let again = play(&m, &ran.without_refused(), Who::Record, Rules { checked: false, ..Rules::year(days) });
        let same = again.plant == ran.plant && again.tally.moves == [ran.tally.moves[0], 0];
        let _ = writeln!(out, "without\t{who}\t{seed}\t{}", if same { "same" } else { "DIFFERENT" });
    }
    // One random season in sixteen is played again from its own record, and one in five on a calendar. That makes the whole chain of digests again.
    if (who == "random" && seed.is_multiple_of(16)) || (who == "scripted" && seed.is_multiple_of(5)) {
        let again = play(&m, &ran.case, Who::Record, Rules { checked: false, ..Rules::year(days) });
        let _ = writeln!(out, "again\t{who}\t{seed}\t{}", if again.digest == ran.digest { "same" } else { "DIFFERENT" });
    }
    Ok(out)
}

/// Add up the rows of many seasons. The answer says whether everything in them is all right.
pub fn sum(text: &str) -> (String, bool) {
    use std::fmt::Write;
    let (mut out, mut fine) = (String::new(), true);
    let table: Vec<Vec<&str>> = text.lines().map(|line| line.split('\t').collect()).collect();
    let of = |kind: &'static str, who: &'static str| table.iter().filter(move |row| row[0] == kind && row.get(1) == Some(&who));
    let number = |text: &str| text.parse::<f64>().unwrap_or(f64::NAN);
    for who in ["random", "scripted", "idle", "planner", "holder", "bare"] {
        let seasons: Vec<_> = of("season", who).collect();
        if seasons.is_empty() {
            continue;
        }
        let total = |k: usize| seasons.iter().map(|row| number(row[k])).sum::<f64>();
        let _ = writeln!(
            out,
            "{who}: {} seasons, {:.2} years, {} hours checked, the digests made again {} times, {} moves ran and {} did not",
            seasons.len(),
            total(4) / 8760.0,
            total(4),
            total(7),
            total(5),
            total(6),
        );
        for (kind, how, what) in [("again", "from their records", "digest"), ("without", "without the moves that did not run", "plant")] {
            let again: Vec<_> = of(kind, who).collect();
            if !again.is_empty() {
                let same = again.iter().filter(|row| row[3] == "same").count();
                let _ = writeln!(out, "  played again {how}: {}, with the same {what} at the end: {same}", again.len());
                fine &= same == again.len();
            }
        }
        let idle: f64 = of("idle", who).map(|row| number(row[3])).sum();
        if idle > 0.0 {
            let _ = writeln!(out, "  hours that were refused and then passed idle: {idle}, {:.1}% of all", 100.0 * idle / total(4));
        }
        let mut stops: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        seasons.iter().filter(|row| !row[10].is_empty()).for_each(|row| stops.entry(row[10]).or_default().push(row[2]));
        fine &= stops.is_empty();
        let _ = writeln!(out, "  stops: {}", stops.values().map(Vec::len).sum::<usize>());
        for (cause, seeds) in &stops {
            let _ = writeln!(out, "    {} x {cause} (seeds {})", seeds.len(), seeds[..seeds.len().min(5)].join(", "));
        }
        // By cause: runs that met it in their first thirty days, runs that met it at all, and how often it came.
        let mut causes: BTreeMap<&str, [f64; 3]> = BTreeMap::new();
        for row in of("refusal", who) {
            let sums = causes.entry(row[5]).or_default();
            let (early, all) = (number(row[3]), number(row[4]));
            [f64::from(u8::from(early > 0.0)), 1.0, all].iter().zip(sums).for_each(|(more, sum)| *sum += more);
        }
        let _ = writeln!(out, "  refusals, by runs that met them in their first {FIRST_DAYS} days, runs that met them at all, and times:");
        for (cause, [early, runs, times]) in &causes {
            fine &= !cause.contains("NOT JUDGED");
            let _ = writeln!(out, "    {early} | {runs} | {times} | {cause}");
        }
        // How likely the next run is to stop for a cause that none has shown (Good-Turing). It cannot see what comes later than these days.
        let mut met: BTreeMap<&str, usize> = BTreeMap::new();
        let early = seasons.iter().filter(|row| !row[10].is_empty() && number(row[9]) < (FIRST_DAYS * 24 * 60) as f64);
        early.for_each(|row| *met.entry(row[10]).or_default() += 1);
        let refused: Vec<usize> = causes.values().map(|sums| sums[0] as usize).filter(|runs| *runs > 0).collect();
        for (what, runs) in [("causes of a stop", met.into_values().collect()), ("reasons for a refusal", refused)] {
            let once = runs.iter().filter(|runs| **runs == 1).count();
            let (met, all, ratio) = (runs.len(), seasons.len(), once as f64 / seasons.len() as f64);
            let _ = write!(out, "  the first {FIRST_DAYS} days of {all} runs met {met} {what}, {once} of them in one run only: ");
            let _ = writeln!(out, "{once}/{all} = {ratio:.4}");
        }
        let mut books: BTreeMap<&str, [f64; 2]> = BTreeMap::new();
        for row in of("book", who) {
            let [most, room] = books.entry(row[5]).or_default();
            (*most, *room) = (most.max(number(row[3])), room.max(number(row[4])));
        }
        for (name, [most, room]) in &books {
            let _ = writeln!(out, "  {name}: {most} of {room} at most, {:.1}%", 100.0 * most / room);
        }
        let mut months: BTreeMap<u32, [f64; 4]> = BTreeMap::new();
        for row in of("month", who) {
            let sums = months.entry(row[3].parse().unwrap_or(0)).or_default();
            [1.0, number(row[4]), number(row[5]), number(row[6])].iter().zip(sums).for_each(|(more, sum)| *sum += more);
        }
        for (month, [runs, hours, moves, checks]) in &months {
            // A thirteenth month has five days only.
            if *runs == seasons.len() as f64 && *month <= 12 {
                let [hours, moves, checks] = [hours, moves, checks].map(|sum| sum / runs);
                let _ = writeln!(out, "  month {month}: {hours:.2} s for the hours, {moves:.2} s for the moves, {checks:.2} s for the checks");
            }
        }
    }
    (out, fine)
}

#[allow(dead_code, reason = "the tests include this file")]
fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |text: &str| text.parse::<i64>().map_err(|_| format!("not a number: {text}"));
    let m = Materials::new();
    std::panic::set_hook(Box::new(|_| {}));
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["runs", who, first, last, days, workers] => {
            let (first, last, days) = (number(first)? as u64, number(last)? as u64, number(days)?);
            if who != "bare" {
                season_of(who, 0, days)?;
            }
            let next = std::sync::atomic::AtomicU64::new(first);
            std::thread::scope(|scope| {
                for _ in 0..number(workers).unwrap_or(1) {
                    scope.spawn(|| {
                        loop {
                            let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            if seed > last {
                                return;
                            }
                            print!("{}", rows(who, seed, days).expect("somebody"));
                        }
                    });
                }
            });
            Ok(())
        }
        ["sum", ref files @ ..] if !files.is_empty() => {
            let texts: Result<Vec<_>, _> = files.iter().map(std::fs::read_to_string).collect();
            let (table, fine) = sum(&texts.map_err(|error| error.to_string())?.concat());
            print!("{table}");
            if fine { Ok(()) } else { Err("a season stopped or did not come back the same, or a refusal has not been judged".into()) }
        }
        ["shrink", "bare", seed, days, workers, ref words @ ..] => {
            let (operator, case) = bare::Operator::new(number(seed)? as u64);
            let ran = bare::play(&m, &case, Some(operator), 24 * number(days)?, None);
            let looked_for = words.join(" ");
            let found = if looked_for.is_empty() { ran.stop.map(|stop| stop.cause) } else { ran.refusals.into_keys().find(|why| why.contains(&looked_for)) };
            let Some(cause) = found else {
                println!("# bare {seed}: nothing of the kind in {days} days");
                return Ok(());
            };
            let meets = |ran: &bare::Ran| ran.stop.as_ref().is_some_and(|stop| stop.cause == cause) || ran.refusals.contains_key(&cause);
            let (case, tries) = bare::shrink(&m, &ran.case, &meets, None, number(workers)? as usize);
            println!("# bare {seed}, shortened in {tries} tries\n# {cause}\n{case}");
            Ok(())
        }
        ["shrink", who, seed, days, workers] => {
            let (seed, days, workers) = (number(seed)? as u64, number(days)?, number(workers)? as usize);
            let (case, seats) = season_of(who, seed, days)?;
            let ran = play(&m, &case, seats, Rules::year(days));
            let Some(stop) = ran.stop else {
                println!("# {who} {seed}: no stop in {days} days");
                return Ok(());
            };
            let (case, tries) = shrink(&m, &ran.case, &stop.cause, Rules::year(days), workers);
            let again = play(&m, &case, Who::Record, Rules::year(days)).stop.ok_or("the short case does not stop")?;
            println!("# {who} {seed}, shortened in {tries} tries\n# {}\n{case}", again.words.replace('\n', " "));
            Ok(())
        }
        ["cost", who, seed, days] => cost(&m, number(seed)? as u64, who, number(days)?),
        ["months", who, seed, days] => months(&m, number(seed)? as u64, who, number(days)?),
        ["replay", file] => {
            let text = std::fs::read_to_string(file).map_err(|error| error.to_string())?;
            let (stop, refusals) = if text.lines().any(|line| line.starts_with("plant ")) {
                let ran = bare::play(&m, &text.parse()?, None, 0, None);
                ran.refusals.keys().filter(|cause| bare::judged(cause).is_none()).for_each(|cause| println!("NOT JUDGED: {cause}"));
                (ran.stop, ran.refusals)
            } else {
                let case: Case = text.parse()?;
                let ran = play(&m, &case, Who::Record, Rules::year(case.days));
                (ran.stop, ran.tally.refusals)
            };
            for (cause, [_, times]) in refusals {
                println!("{times} times: {cause}");
            }
            match stop {
                None => println!("no stop"),
                Some(stop) => println!("stopped at minute {}: {}", stop.at_minute, stop.words),
            }
            Ok(())
        }
        _ => Err("usage: provisional_endurance runs WHO FIRST LAST DAYS WORKERS | sum FILE... | cost WHO SEED DAYS | months WHO SEED DAYS | shrink WHO SEED DAYS WORKERS | \
                  shrink bare SEED DAYS WORKERS WORDS | replay FILE"
            .into()),
    }
}
