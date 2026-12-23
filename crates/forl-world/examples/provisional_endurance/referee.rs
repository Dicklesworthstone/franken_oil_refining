//! The rules of the season, written down a second time and apart from the code that applies them.
//!
//! The referee says of every move, before it is made, what must become of it. If the season answers anything else, the run stops: a move that
//! breaks a rule may not run, and one that breaks none may not be refused. So each refusal has a reason here, and not only a code.
//!
//! It keeps its own list of orders and of what each instant's moves have taken. Of the world it is told no more than whether tanks 3 and 4 hold
//! anything, and whether a seat was woken for a notice only.
use super::season::{DAY_NS, FULL_RATE, HOUR_NS, planner};
use super::{Case, FIRST_DAYS, Order, What, odd_order};
use forl_gym_contract::observation_types::{SeatId, SimTimeNs};
use std::collections::{BTreeMap, BTreeSet};

/// What must become of a move, or what became of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Runs,
    /// Another move of the same instant took the tank or the unit first.
    Loses,
    /// The planted jam: it is admitted, and then it cannot run.
    Breaks,
    Refused(u16),
}

/// What a move takes: a tank, by its number, or the unit.
type Taken = Option<u8>;
const UNIT: Taken = None;

pub struct Referee {
    end: SimTimeNs,
    closed: BTreeSet<i64>,
    /// The numbers of all orders so far. None may come twice, and the season has room for so many.
    used: BTreeSet<u32>,
    room: usize,
    /// The order in force, and when it ends.
    order: Option<(u32, SimTimeNs)>,
    at: SimTimeNs,
    holds: [bool; 2],
    taken: BTreeSet<Taken>,
    made: BTreeMap<SeatId, usize>,
}

type Fault = (u16, &'static str);

impl Referee {
    pub fn new(case: &Case, room: usize) -> Self {
        Self {
            // A shorter season ends early for whoever looks at it, and not for its clocks.
            end: SimTimeNs(case.days.max(FIRST_DAYS) * DAY_NS),
            closed: case.closed.iter().copied().collect(),
            used: BTreeSet::new(),
            room,
            order: None,
            at: SimTimeNs(0),
            holds: [false; 2],
            taken: BTreeSet::new(),
            made: BTreeMap::new(),
        }
    }
    /// A new instant. `holds` says whether tanks 3 and 4 hold anything. Until its moves are over only a move can change that, and it takes the tank.
    pub fn begin(&mut self, at: SimTimeNs, holds: [bool; 2]) {
        (self.at, self.holds) = (at, holds);
        self.taken.clear();
        self.made.clear();
        // An order ends before anybody moves.
        self.order = self.order.filter(|(_, ends)| *ends > at);
    }

    /// What a seat's port must refuse, before the world hears of the move.
    pub fn port(&self, seat: &SeatId, waiting: usize, what: &What) -> Option<Fault> {
        if waiting >= moves(seat) { Some(OVER) } else { card(what) }
    }

    /// What must become of a move, and why. It counts as made. `notice` says that the seat was woken for a notice only.
    pub fn judge(&mut self, seat: &SeatId, notice: bool, what: &What) -> (Fate, &'static str) {
        if let Some((code, why)) = card(what).or(unknown(what)).or(self.uncounted(seat, what)) {
            return (Fate::Refused(code), why);
        }
        if *what == What::Jam && self.fault(seat, notice, what).is_none() && !self.taken.contains(&UNIT) {
            return (Fate::Breaks, "the planted jam is admitted, and then it cannot run");
        }
        *self.made.entry(seat.clone()).or_default() += 1;
        if let Some((code, why)) = self.fault(seat, notice, what) {
            return (Fate::Refused(code), why);
        }
        let takes = match what {
            What::Abstain | What::WakeMe => return (Fate::Runs, ""),
            What::Ship(tank, _) | What::Lift(tank, _) => Some(*tank),
            _ => UNIT,
        };
        if self.taken.contains(&takes) {
            return (Fate::Loses, "another move of the same instant took the tank or the unit");
        }
        if let Some(why) = self.impossible(what) {
            return (Fate::Refused(702), why);
        }
        self.taken.insert(takes);
        if let Some(order) = ordered(what) {
            self.used.insert(order.number);
            self.order = Some((order.number, ends(&order, self.at)));
        } else if matches!(what, What::Revoke(_)) {
            self.order = None;
        }
        (Fate::Runs, "")
    }

    /// Refused before it counts as one of the wake's moves.
    fn uncounted(&self, seat: &SeatId, what: &What) -> Option<Fault> {
        if self.made.get(seat).is_some_and(|made| *made >= moves(seat)) {
            return Some(OVER);
        }
        match what {
            What::Odd(8) => Some((902, "a seat can ask for its own clocks only")),
            What::WakeMe if *seat != planner() => Some((902, "a seat can ask for its own clocks only")),
            What::WakeMe if self.at.0 + HOUR_NS > self.end.0 => Some((702, "the season ends before that clock ticks again")),
            _ => None,
        }
    }

    /// Refused whatever the others do.
    fn fault(&self, seat: &SeatId, notice: bool, what: &What) -> Option<Fault> {
        let boss = *seat == planner();
        let own = match what {
            What::Abstain | What::WakeMe => return None,
            _ if notice => return Some((702, "a wake that brings only a notice takes only an abstention")),
            What::Rate(_) | What::Mode(_) | What::Jam => boss,
            // Both may send residue away.
            What::Ship(4, _) => true,
            What::Ship(..) | What::Lift(..) => !boss,
            _ => return self.order_fault(boss, what),
        };
        if own { None } else { Some((703, "another role decides this")) }
    }

    /// The planner alone gives orders, for the unit and one at a time. Of several faults the first counts.
    fn order_fault(&self, boss: bool, what: &What) -> Option<Fault> {
        let in_force = self.order.map(|(number, _)| number);
        match what {
            What::Revoke(old) | What::Replace(old, _) if in_force != Some(*old) => return Some((702, "no order of that number is in force")),
            What::Revoke(_) | What::Replace(..) => {}
            _ if in_force.is_some() => return Some((702, "another order is in force")),
            _ => {}
        }
        if !boss || *what == What::Odd(11) {
            return Some((702, "the order is another seat's"));
        }
        let order = ordered(what)?;
        let known = [FULL_RATE / 2, FULL_RATE].contains(&order.rate);
        if self.used.contains(&order.number) {
            Some((702, "the order's number was used before"))
        } else if self.used.len() >= self.room {
            Some((702, "the book of orders is full"))
        } else if *what == What::Odd(10) {
            Some((702, "the order has other limits than the unit"))
        } else if !known {
            Some((702, "an order may only ask for half rate or full rate"))
        } else if ends(&order, self.at) <= self.at {
            Some((711, "the order ends before it begins"))
        } else {
            None
        }
    }

    /// What the plant cannot do.
    fn impossible(&self, what: &What) -> Option<&'static str> {
        match what {
            What::Rate(rate) if *rate > 2 * FULL_RATE => Some("the unit cannot run that fast"),
            What::Ship(tank, _) | What::Lift(tank, _) if !(3..=4).contains(tank) => Some("there is no such tank to take from"),
            What::Ship(_, quarters) if !(1..=4).contains(quarters) => Some("a ship takes one to four quarters"),
            What::Ship(tank, _) if !self.holds[usize::from(*tank) - 3] => Some("the tank is empty"),
            What::Lift(..) if self.closed.contains(&(self.at.0 / DAY_NS)) => Some("there is no barge on that day"),
            _ => None,
        }
    }
}

const OVER: Fault = (702, "the seat has used up the moves of this wake");

fn moves(seat: &SeatId) -> usize {
    if *seat == planner() { 2 } else { 3 }
}

/// What is wrong with a card by itself.
fn card(what: &What) -> Option<Fault> {
    match what {
        What::Odd(0) => Some((703, "a seat speaks for itself only")),
        What::Odd(1) => Some((702, "a card is good for its own wake only")),
        What::Odd(2) => Some((510, "a move may cite only what its seat was told")),
        _ => None,
    }
}

/// What this world does not have.
fn unknown(what: &What) -> Option<Fault> {
    match what {
        What::Odd(3) => Some((902, "the plant has no such verb")),
        What::Odd(4) | What::Mode(2..) => Some((902, "the plant has this verb, but not with these arguments")),
        What::Odd(5..=7) => Some((902, "the contract has this move, and this world does not")),
        What::Odd(9) => Some((902, "a seat can ask to be woken by a clock only")),
        _ => None,
    }
}

/// The order that a move brings.
fn ordered(what: &What) -> Option<Order> {
    match what {
        What::Install(order) | What::Replace(_, order) => Some(*order),
        // The one without any rule is legal: it always falls back.
        What::Odd(kind) => odd_order(*kind),
        _ => None,
    }
}

fn ends(order: &Order, at: SimTimeNs) -> SimTimeNs {
    SimTimeNs(at.0.saturating_add(order.hours.saturating_mul(HOUR_NS)))
}
