//! Twin worlds (RC-09.3): seasons that differ in what a seat must not know, and in nothing that it may know.
//!
//! `provisional_twins twins [COUNT]`  plays the month in COUNT twins of each arrangement, once for a seat pair that only
//!                                    abstains and once for one that plays a fixed list of moves, and compares every byte that
//!                                    the seats were sent with the same bytes of the usual month.
//! `provisional_twins planted`        does the same with a fault planted on purpose, and finds the hidden number that shows.
//! `provisional_twins managed [COUNT]` lets the planner of RC-10.1 play the twins of (c), once with a table that describes the usual month
//!                                    and once with a wrong one, which makes it plan again on most days.
//!
//! The arrangements: (a) no gauges, every hidden number drawn again. (b) Gauges as usual, and only numbers drawn again that no
//! gauge depends on. (c) Every hidden number drawn again, and each gauge errs by as much as it takes to read what it reads in
//! the usual month.
#[allow(dead_code)]
#[path = "provisional_planner.rs"]
pub mod desk;

pub use desk::season;

use forl_flowsheet::network::{Digest32, SimTimeNs};
use forl_gym_contract::observation_types::SeatId;
use forl_gym_contract::{ActorPort, AgentMove, BranchId, StandingOrderOp, WakeTrigger, WorldRunner};
use forl_world::provisional::{SeatPort, Verdict, observation_token};
use season::{
    BUDGET, DAY_NS, END, FULL_RATE, Gauges, HOUR_NS, Leak, Materials, Residual, Runner, Secret, Simulation, abstain, card,
    channel, half_rate_order, knobs, planner, residual, runner_of, scheduler,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrangement {
    GaugesOff,
    Ungauged,
    Taped,
}
pub const ARRANGEMENTS: [Arrangement; 3] = [Arrangement::GaugesOff, Arrangement::Ungauged, Arrangement::Taped];
impl Arrangement {
    pub fn name(self) -> &'static str {
        match self {
            Self::GaugesOff => "a",
            Self::Ungauged => "b",
            Self::Taped => "c",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actor {
    /// Abstains at every wake.
    Idle,
    /// Plays a fixed list of moves. Many of them are refused, each for a reason that every seat may know.
    Moving,
    /// One seat plays its part of that list and the other abstains.
    PlannerMoves,
    SchedulerMoves,
    /// The planner of RC-10.1 answers for both seats. Its yield table books this many parts too much product.
    Manager { too_high: i128 },
}
/// The pairs that the twins are played with. The other two show what one seat learns of the other.
pub const ACTORS: [Actor; 2] = [Actor::Idle, Actor::Moving];

/// One thing that a seat was sent, down to the last byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub seat: SeatId,
    pub at: SimTimeNs,
    /// `wake`, or the name of the move that this is the port's reply to.
    pub what: String,
    pub text: String,
}

/// A refusal as its seat read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub seat: SeatId,
    pub at: SimTimeNs,
    pub mv: String,
    pub code: u16,
    pub reason: String,
}

/// What one month left behind.
pub struct Month {
    pub lines: Vec<Line>,
    pub refusals: Vec<Refusal>,
    /// Digests of the hidden state fields at every midnight.
    pub probes: Vec<BTreeMap<&'static str, Digest32>>,
    /// The true contents of the four gauged tanks at each time when the gauges are read.
    pub truth: Vec<[i128; 4]>,
    pub residual: Residual,
    pub milliseconds: u128,
}

fn name(mv: &AgentMove) -> String {
    match mv {
        AgentMove::Decide(card) => card.verb.as_str().to_owned(),
        AgentMove::Order(_) => "order".into(),
        _ => "abstain".into(),
    }
}

/// The moving pair's list. It depends on the seat, the time and what the wake says, and so on nothing hidden.
fn list(port: &SeatPort) -> Vec<(SeatId, AgentMove)> {
    let message = port.message();
    let (seat, at) = (message.wake.seat().clone(), message.wake.at());
    let day = if at.0 % DAY_NS == 0 { at.0 / DAY_NS } else { -1 };
    let shift = if at.0 % (12 * HOUR_NS) == 0 { at.0 / (12 * HOUR_NS) } else { -1 };
    let decide =
        |verb: &str, bytes: &[u8], cites: &[&str]| AgentMove::Decide(card(seat.clone(), at, verb, bytes.into(), cites));
    let rate = |rate: u64| decide("set-rate", &rate.to_le_bytes(), &[]);
    let reading = |sample: i64| format!("{}:{sample}:0", channel(3).as_str());
    let clock = |name: &str| Some(WakeTrigger::Clock(forl_clock::ClockName::parse(name).unwrap()));
    let mut moves = Vec::new();
    if seat == planner() {
        match day {
            // The scheduler sends tank 4 away at the same instant and loses.
            1 | 15 | 22 => moves.push(decide("ship", &[4, 1], &[])),
            2 => {
                moves.push(decide("set-mode", &[1], &[]));
                // The gauges are read every six hours; this reading is still to come.
                moves.push(decide("set-rate", &FULL_RATE.to_le_bytes(), &[&reading(day * 4 + 1)]));
            }
            3 => moves.push(rate(9 * FULL_RATE)),
            4 => moves.extend([decide("set-mode", &[0], &[]), abstain(clock("shift"))]),
            5 => moves.push(decide("ship", &[3, 1], &[])),
            6 => moves.extend([rate(FULL_RATE * 3 / 5), decide("open-valve", &[], &[])]),
            7 => moves.extend([decide("set-mode", &[1], &[]), rate(FULL_RATE), rate(FULL_RATE / 2)]),
            // The move runs and then breaks down, so the world takes it out again.
            8 => moves.push(decide("jam", &[], &[])),
            9 => moves.push(AgentMove::Decide(card(scheduler(), at, "ship", vec![4, 1], &[]))),
            10 => moves.push(AgentMove::Decide(card(planner(), SimTimeNs(at.0 - 1), "set-mode", vec![0], &[]))),
            11 => moves.push(abstain(clock("hour"))),
            13 => moves.push(rate(FULL_RATE * 6 / 5)),
            20 => moves.push(rate(FULL_RATE)),
            21 => moves.push(AgentMove::Order(StandingOrderOp::Install(half_rate_order(SimTimeNs(24 * DAY_NS))))),
            _ => {}
        }
    } else if shift > 0 {
        let latest = message.observations.citations().iter().map(observation_token).find(|token| *token == reading(shift * 2));
        let cites: Vec<&str> = latest.as_deref().into_iter().collect();
        moves.push(decide("ship", &[3, 3], &cites));
        match shift {
            17 => moves.push(decide("ship", &[4, 5], &[])),
            19 => moves.push(decide("ship", &[1, 1], &[])),
            shift if shift % 2 == 0 => moves.push(decide("ship", &[4, 3], &[])),
            _ => {}
        }
    }
    if moves.is_empty() {
        moves.push(abstain(None));
    }
    moves.into_iter().map(|mv| (seat.clone(), mv)).collect()
}

/// A seat's turn: read the wake, look around, and ask.
fn turn(port: &mut SeatPort, actor: Actor, lines: &mut Vec<Line>, refusals: &mut Vec<Refusal>) {
    let message = port.message().clone();
    let (seat, at) = (message.wake.seat().clone(), message.wake.at());
    let mut say = |what: String, text: String| lines.push(Line { seat: seat.clone(), at, what, text });
    say("wake".into(), format!("{message:?}"));
    for answer in &message.answers {
        if let Verdict::Refused { code, reason, .. } = &answer.verdict {
            let mv = format!("answer {}", answer.index);
            refusals.push(Refusal { seat: seat.clone(), at: answer.at, mv, code: *code, reason: reason.clone() });
        }
    }
    let plays = match actor {
        Actor::Idle => false,
        Actor::Moving => true,
        Actor::Manager { .. } => return,
        Actor::PlannerMoves => seat == planner(),
        Actor::SchedulerMoves => seat == scheduler(),
    };
    let moves = match plays {
        false => vec![(seat.clone(), abstain(None))],
        true => {
            let other = if seat == planner() { scheduler() } else { planner() };
            for (whose, when) in [(&seat, at), (&seat, SimTimeNs(at.0 + 1)), (&other, at)] {
                say("observe".into(), format!("{:?}", port.observe(whose, when)));
            }
            list(port)
        }
    };
    for (whose, mv) in moves {
        let what = name(&mv);
        let reply = port.apply_checked(&whose, mv);
        say(what.clone(), format!("{reply:?}"));
        if let Err(refusal) = reply {
            let (code, reason) = (refusal.code().value(), refusal.what().to_owned());
            refusals.push(Refusal { seat: seat.clone(), at, mv: what, code, reason });
        }
    }
}

/// Play the month, hour by hour, or until the seats have been sent `most` lines.
pub fn month(m: &Materials, secret: &Secret, actor: Actor, most: usize) -> Result<Month, String> {
    let started = Instant::now();
    let mut book = desk::Book::month(1);
    let mut runner = match actor {
        Actor::Manager { too_high } => {
            book.book_too_much(too_high);
            desk::runner(m, secret.clone())
        }
        _ => runner_of(m, secret.clone()),
    };
    let mut manager = desk::Manager::new(&book, desk::exact());
    let say = |refusal: Box<forl_gym_contract::Refusal>| refusal.to_string();
    runner.open(&season::season(), BranchId(0)).map_err(say)?;
    let (mut lines, mut refusals, mut probed, mut truth) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for hour in 0..=END.0 / HOUR_NS {
        runner.advance_until(SimTimeNs(hour * HOUR_NS), &BUDGET).map_err(say)?;
        if hour % 6 == 0 {
            truth.push(contents(world(&runner)));
        }
        if hour % 24 == 0 {
            probed.push(probes(world(&runner)));
        }
        let mut ports = runner.ports().map_err(say)?;
        if ports.is_empty() {
            continue;
        }
        for port in &mut ports {
            turn(port, actor, &mut lines, &mut refusals);
        }
        if let Actor::Manager { .. } = actor {
            manager.turn(&mut ports)?;
            for port in &ports {
                let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
                lines.push(Line { seat, at, what: "moves".into(), text: format!("{:?}", port.moves()) });
            }
        }
        // Whatever the order in which the seats answer, the world runs their moves in its own.
        ports.reverse();
        runner.answer(ports).map_err(say)?;
        if lines.len() >= most {
            break;
        }
    }
    let residual = residual(world(&runner));
    Ok(Month { lines, refusals, probes: probed, truth, residual, milliseconds: started.elapsed().as_millis() })
}

fn world<'r, 'a>(runner: &'r Runner<'a>) -> &'r Simulation<'a> {
    runner.world().expect("an open season")
}

fn contents(world: &Simulation<'_>) -> [i128; 4] {
    [1, 2, 3, 4].map(|number| season::mass(world.state(), number) as i128)
}

/// How the harness treats one field of a state type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// No seat may learn it. The twins draw it again, and `probes` shows that they did.
    Hidden,
    /// No seat may learn it, but this season never gives it another value: the text says why.
    Still(&'static str),
    /// The fields of this type have rows of their own.
    Inner(&'static str),
    /// Known to every seat, or the harness's own.
    Open(&'static str),
}
use Kind::{Hidden, Inner, Open, Still};

const RULES: &str = "a rule of the season, the same in every month";
const CALENDAR: &str = "follows from the season's calendar";
const MOVES: &str = "follows from the calendar and the seats' own moves";
const ORDERS: &str = "follows from the calendar, the seats' own moves and the gauges, which read alike in all twins";
const HARNESS: &str = "belongs to this harness";

/// Every field of every type that makes up a season's state. A field that is missing here fails the test.
pub const FIELDS: &[(&str, &[(&str, Kind)])] = &[
    ("OperationalSimulation", &[
        ("state", Inner("OperationalState")),
        ("driver", Inner("Host")),
        ("queue", Hidden),
        ("clocks", Open(CALENDAR)),
        ("digest", Hidden),
        ("head", Hidden),
        ("lineage", Hidden),
    ]),
    ("OperationalState", &[
        ("farm", Inner("TankFarm")),
        ("process", Inner("FlowsheetSequence")),
        ("digest", Hidden),
        ("head", Hidden),
        ("period_accounting", Hidden),
    ]),
    ("TankFarm", &[
        ("layout", Open(RULES)),
        ("weights", Open(RULES)),
        ("segregation", Open(RULES)),
        ("origin_policy", Open(RULES)),
        ("tau", Open(RULES)),
        ("origin_budget", Open(RULES)),
        ("stock", Inner("FarmStock")),
    ]),
    ("FarmStock", &[
        ("configuration", Open(RULES)),
        ("tanks", Inner("Tank")),
        ("quality_releases", Still("no sample is ever released")),
        ("digest", Hidden),
    ]),
    ("Tank", &[("parts", Inner("TankParts")), ("digest", Hidden)]),
    ("TankParts", &[
        ("spec", Open(RULES)),
        ("contents", Inner("TankContents")),
        ("mass_fg", Hidden),
        ("generation", Hidden),
        ("quality_history", Hidden),
        ("coverage", Hidden),
        ("modeled_specification", Still("no tank carries a modelled specification")),
        ("availability", Still("no tank ever goes out of service")),
        ("availability_history", Still("no tank ever goes out of service")),
        ("last_changed_at", Hidden),
    ]),
    ("TankContents", &[
        ("inventory", Hidden),
        ("origins", Still("the stocks do not remember where they came from")),
        ("digest", Hidden),
    ]),
    ("FlowsheetSequence", &[
        ("start", Open(CALENDAR)),
        ("end", Open(CALENDAR)),
        ("steps", Hidden),
        ("last_ns", Open(CALENDAR)),
        ("state", Hidden),
        ("pins", Hidden),
        ("maximum_cumulative_abs_residual_j", Open(RULES)),
        ("totals", Hidden),
        ("digest", Hidden),
    ]),
    ("ObservationTimeline", &[
        ("world", Open(RULES)),
        ("start", Open(CALENDAR)),
        ("cursor", Open(CALENDAR)),
        ("sealed", Open(CALENDAR)),
        ("channels", Still("every reading is released in the instant in which it is made, and the twins read alike")),
    ]),
    ("Host", &[
        ("plant", Inner("Plant")),
        ("timeline", Inner("ObservationTimeline")),
        ("commands", Inner("NativeCommandRuntime")),
        ("wakes", Inner("NativeWakeRuntime")),
        ("caps", Open(RULES)),
        ("routine", Open(CALENDAR)),
        ("on_request", Open(CALENDAR)),
        ("rounds", Open(CALENDAR)),
        ("ticks", Still(MOVES)),
        ("configuration", Open(RULES)),
        ("end", Open(CALENDAR)),
        ("publications", Still(MOVES)),
        ("awake", Still(MOVES)),
        ("answers", Still(MOVES)),
        ("submitted", Still(MOVES)),
        ("moves", Still(MOVES)),
        ("last", Still(MOVES)),
        ("missed", Still(MOVES)),
        ("closes", Hidden),
        ("world", Open("holds nothing")),
    ]),
    ("NativeCommandRuntime", &[
        ("decisions", Inner("DecisionCoordinator")),
        ("orders", Inner("NativeOrderRuntime")),
        ("control", Inner("Control")),
        ("claims", Open(RULES)),
        ("allowance", Open(RULES)),
        ("configuration", Open(RULES)),
        ("access", Still(MOVES)),
    ]),
    ("DecisionCoordinator", &[
        ("world", Open(RULES)),
        ("start", Open(CALENDAR)),
        ("cursor", Still(MOVES)),
        ("priority", Open(RULES)),
        ("seats", Still(MOVES)),
        ("pending", Still(MOVES)),
        ("claims", Still(MOVES)),
        ("watermark", Still(MOVES)),
        ("history", Hidden),
    ]),
    ("NativeOrderRuntime", &[
        ("world", Open(RULES)),
        ("cursor", Still(MOVES)),
        ("priority", Open(RULES)),
        ("seats", Open(RULES)),
        ("scopes", Still(ORDERS)),
        ("book", Still(ORDERS)),
        ("used_ids", Still(MOVES)),
        ("applied", Still(ORDERS)),
        ("notices", Still(ORDERS)),
        ("emitted_notices", Still(ORDERS)),
        ("limits", Open(RULES)),
        ("history", Hidden),
    ]),
    ("NativeWakeRuntime", &[
        ("world", Open(RULES)),
        ("start", Open(CALENDAR)),
        ("cursor", Still(MOVES)),
        ("priority", Open(RULES)),
        ("seats", Still(MOVES)),
        ("pending", Still(MOVES)),
        ("notices", Still(ORDERS)),
        ("receipts", Still(ORDERS)),
        ("watermark", Still(MOVES)),
        ("limits", Open(RULES)),
        ("history", Still(ORDERS)),
    ]),
    ("Plant", &[
        ("m", Open(RULES)),
        ("running", Hidden),
        ("opened", Hidden),
        ("received", Hidden),
        ("exported", Hidden),
        ("ran", Hidden),
        ("landed", Hidden),
        ("outside", Hidden),
        ("down_until", Still("this month has no outage")),
        ("gauges", Open(HARNESS)),
        ("end", Open(RULES)),
        ("leak", Open(HARNESS)),
        ("seen_fg", Open(HARNESS)),
    ]),
    ("Control", &[
        ("m", Open(RULES)),
        ("unit", Inner("StandingPlant")),
        ("rate", Still(MOVES)),
        ("shipped", Hidden),
        ("loaded", Hidden),
        ("closed", Still("a barge comes on every day of this month")),
        ("closed_digest", Still("a barge comes on every day of this month")),
        ("stolen", Open(HARNESS)),
        ("tells_empty", Open(HARNESS)),
    ]),
    ("StandingPlant", &[
        ("m", Open(RULES)),
        ("controls", Inner("Controls")),
        ("tail", Open(RULES)),
        ("charge_model", Open(RULES)),
        ("built", Hidden),
    ]),
    ("Controls", &[
        ("mode", Still(MOVES)),
        ("severity", Hidden),
        ("heating_capacity_j", Open("not used: the rate below replaces it")),
        ("heating_capacity_rate", Hidden),
        ("gas_batch_cycle", Open(RULES)),
        ("budget", Open(RULES)),
        ("reverse_records", Open(HARNESS)),
    ]),
];

/// The names of the hidden fields, as `Type.field`.
pub fn hidden_fields() -> BTreeSet<String> {
    let of = |(owner, fields): &(&str, &[(&str, Kind)])| {
        let hidden = fields.iter().filter(|(_, kind)| *kind == Hidden);
        hidden.map(|(field, _)| format!("{owner}.{field}")).collect::<Vec<_>>()
    };
    FIELDS.iter().flat_map(of).collect()
}

/// A digest of every hidden field.
fn probes(world: &Simulation<'_>) -> BTreeMap<&'static str, Digest32> {
    fn seen(value: impl Debug) -> Digest32 {
        Digest32::of("forl.provisional-twins.probe.v1", format!("{value:?}").as_bytes())
    }
    let (state, host) = (world.state(), world.driver());
    let (sequence, plant, control) = (state.process_sequence(), host.plant(), host.control());
    let tanks = || state.farm().tanks().values();
    BTreeMap::from([
        ("OperationalSimulation.queue", world.queue().digest()),
        ("OperationalSimulation.digest", world.digest()),
        ("OperationalSimulation.head", world.head()),
        ("OperationalSimulation.lineage", world.lineage()),
        ("OperationalState.digest", state.digest()),
        ("OperationalState.head", state.head()),
        ("OperationalState.period_accounting", seen(state.physical_accounting_digest())),
        ("FarmStock.digest", state.farm().digest()),
        ("Tank.digest", seen(tanks().map(|tank| tank.digest()).collect::<Vec<_>>())),
        ("TankParts.mass_fg", seen(tanks().map(|tank| tank.mass_fg()).collect::<Vec<_>>())),
        ("TankParts.generation", seen(tanks().map(|tank| tank.generation()).collect::<Vec<_>>())),
        ("TankParts.quality_history", seen(tanks().map(|tank| tank.quality_history_digest()).collect::<Vec<_>>())),
        ("TankParts.coverage", seen(tanks().map(|tank| tank.coverage()).collect::<Vec<_>>())),
        ("TankParts.last_changed_at", seen(tanks().map(|tank| tank.last_changed_at()).collect::<Vec<_>>())),
        ("TankContents.inventory", seen(tanks().map(|tank| tank.inventory().digest()).collect::<Vec<_>>())),
        ("TankContents.digest", seen(tanks().map(|tank| tank.contents().digest()).collect::<Vec<_>>())),
        ("FlowsheetSequence.steps", seen(sequence.steps())),
        ("FlowsheetSequence.state", seen(sequence.state())),
        ("FlowsheetSequence.pins", seen((sequence.graph_digest(), sequence.kernel_digest()))),
        ("FlowsheetSequence.totals", seen(sequence.totals())),
        ("FlowsheetSequence.digest", sequence.digest()),
        ("Host.closes", seen(host.closes().iter().map(|close| close.digest()).collect::<Vec<_>>())),
        // These two digests cover all of their owner. Where the seats were told the same, only the histories can differ.
        ("DecisionCoordinator.history", host.commands().decisions().evaluator_digest()),
        ("NativeOrderRuntime.history", host.commands().orders().evaluator_digest()),
        ("Plant.running", seen(plant.running)),
        ("Plant.opened", plant.opened.digest()),
        ("Plant.received", plant.received.digest()),
        ("Plant.exported", plant.exported.digest()),
        ("Plant.ran", seen(plant.ran)),
        ("Plant.landed", seen(&plant.landed)),
        ("Plant.outside", plant.exogenous()),
        ("Control.shipped", control.shipped.digest()),
        ("Control.loaded", seen(&control.loaded)),
        ("StandingPlant.built", control.unit.with(|graph, _| Ok(graph.kernel_digest())).unwrap()),
        ("Controls.severity", seen(control.unit.controls().severity)),
        ("Controls.heating_capacity_rate", seen(control.unit.controls().heating_capacity_rate)),
    ])
}

/// Where two seats were first told different things.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub line: usize,
    pub seat: SeatId,
    pub at: SimTimeNs,
    pub what: String,
    pub byte: usize,
}

pub fn difference(usual: &[Line], twin: &[Line]) -> Option<Difference> {
    let line = usual.iter().zip(twin).position(|(one, other)| one != other);
    let line = line.or((usual.len() != twin.len()).then_some(usual.len().min(twin.len())))?;
    let there = usual.get(line).or(twin.get(line)).expect("one of them has this line");
    let text = |lines: &[Line]| lines.get(line).map(|line| line.text.clone()).unwrap_or_default();
    let (one, other) = (text(usual), text(twin));
    let byte = one.bytes().zip(other.bytes()).position(|(a, b)| a != b).unwrap_or(one.len().min(other.len()));
    Some(Difference { line, seat: there.seat.clone(), at: there.at, what: there.what.clone(), byte })
}

/// The hidden numbers of a twin: every one that this arrangement may change is drawn from its range (SplitMix64).
pub fn draw(twin: u64, arrangement: Arrangement) -> Vec<i64> {
    let mut state = twin.wrapping_mul(0x2545_f491_4f6c_dd1d);
    let mut next = || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    };
    let drawn = |knob: season::Knob| {
        let (low, high) = knob.range;
        let value = low + (next() % (high - low + 1) as u64) as i64;
        if arrangement == Arrangement::Ungauged && knob.gauged { knob.usual } else { value }
    };
    knobs().into_iter().map(drawn).collect()
}

/// The usual month and how to hide it: what every twin of one arrangement and actor is compared with.
pub struct Usual {
    pub arrangement: Arrangement,
    pub actor: Actor,
    pub leak: Option<Leak>,
    pub month: Month,
    gauges: Gauges,
}

impl Usual {
    pub fn new(m: &Materials, arrangement: Arrangement, actor: Actor, leak: Option<Leak>) -> Result<Self, String> {
        let gauges = if arrangement == Arrangement::GaugesOff { Gauges::Off } else { Gauges::True };
        let month = month(m, &Secret { gauges: gauges.clone(), leak, ..Secret::usual() }, actor, usize::MAX)?;
        let gauges = match arrangement {
            Arrangement::Taped => Gauges::Taped(Arc::new(month.truth.clone())),
            _ => gauges,
        };
        Ok(Self { arrangement, actor, leak, month, gauges })
    }
    pub fn twin(&self, m: &Materials, hidden: Vec<i64>, most: usize) -> Result<Month, String> {
        month(m, &Secret { hidden, gauges: self.gauges.clone(), leak: self.leak, ..Secret::usual() }, self.actor, most)
    }

    /// The fewest hidden numbers that still show at `there`: halve the set while a half shows, then drop one at a time.
    /// Also says how many months that took.
    pub fn narrow(&self, m: &Materials, hidden: &[i64], there: &Difference) -> Result<(Vec<String>, usize), String> {
        let knobs = knobs();
        let mut suspects: Vec<usize> = (0..knobs.len()).filter(|&k| hidden[k] != knobs[k].usual).collect();
        let mut months = 0;
        let mut shows = |set: &[usize]| {
            months += 1;
            let only = knobs.iter().enumerate().map(|(k, knob)| if set.contains(&k) { hidden[k] } else { knob.usual });
            let twin = self.twin(m, only.collect(), there.line + 1)?;
            Ok::<_, String>(difference(&self.month.lines, &twin.lines).is_some_and(|found| found.line <= there.line))
        };
        while suspects.len() > 1 {
            let (left, right) = suspects.split_at(suspects.len() / 2);
            let (left, right) = (left.to_vec(), right.to_vec());
            if shows(&left)? {
                suspects = left;
            } else if shows(&right)? {
                suspects = right;
            } else {
                for k in suspects.clone() {
                    let without: Vec<usize> = suspects.iter().copied().filter(|&other| other != k).collect();
                    if shows(&without)? {
                        suspects = without;
                    }
                }
                break;
            }
        }
        Ok((suspects.into_iter().map(|k| knobs[k].name.clone()).collect(), months))
    }
}

/// What the twins of one arrangement and actor showed.
pub struct Report {
    pub usual: Usual,
    pub twins: u64,
    /// The first twins whose seats were told something else.
    pub different: Vec<(u64, Difference)>,
    /// For each hidden field, in how many twins it was not what it is in the usual month.
    pub redrawn: BTreeMap<&'static str, u64>,
    pub unbalanced: Vec<u64>,
    /// Wall time of a month: shortest, middle, longest.
    pub milliseconds: [u128; 3],
}

/// Play `twins` twins on `threads` threads.
pub fn compare(m: &Materials, usual: Usual, twins: u64, threads: u64) -> Result<Report, String> {
    let part = |thread: u64| {
        let mut rows = Vec::new();
        for twin in (0..twins).filter(|twin| twin % threads == thread) {
            let month = usual.twin(m, draw(twin, usual.arrangement), usize::MAX).map_err(|error| format!("twin {twin}: {error}"))?;
            let redrawn: Vec<&'static str> = month.probes[0]
                .keys()
                .copied()
                .filter(|field| month.probes.iter().zip(&usual.month.probes).any(|(one, other)| one[field] != other[field]))
                .collect();
            let balanced = month.residual == Residual::default();
            rows.push((twin, difference(&usual.month.lines, &month.lines), redrawn, balanced, month.milliseconds));
        }
        Ok::<_, String>(rows)
    };
    let rows = std::thread::scope(|scope| {
        let part = &part;
        let running: Vec<_> = (0..threads).map(|thread| scope.spawn(move || part(thread))).collect();
        running.into_iter().map(|thread| thread.join().expect("a twin panicked")).collect::<Result<Vec<_>, _>>()
    })?;
    let mut rows: Vec<_> = rows.into_iter().flatten().collect();
    rows.sort_by_key(|row| row.0);
    let mut redrawn: BTreeMap<&'static str, u64> = usual.month.probes[0].keys().map(|field| (*field, 0)).collect();
    rows.iter().flat_map(|row| &row.2).for_each(|field| *redrawn.get_mut(field).unwrap() += 1);
    let mut times: Vec<u128> = rows.iter().map(|row| row.4).collect();
    times.sort_unstable();
    let milliseconds = [times[0], times[times.len() / 2], times[times.len() - 1]];
    let unbalanced = rows.iter().filter(|row| !row.3).map(|row| row.0).collect();
    let different = rows.into_iter().filter_map(|row| Some((row.0, row.1?))).collect();
    Ok(Report { usual, twins, different, redrawn, unbalanced, milliseconds })
}

fn threads() -> u64 {
    std::thread::available_parallelism().map_or(1, |count| count.get() as u64).min(6)
}

/// Rows of the `refusal` profile, and the hidden numbers and fields behind them.
fn twins(m: &Materials, count: u64) -> Result<(), String> {
    let mut leaks = 0;
    let (mut refused, mut fields, mut totals) = (Vec::new(), Vec::new(), Vec::new());
    for arrangement in ARRANGEMENTS {
        for actor in ACTORS {
            let report = compare(m, Usual::new(m, arrangement, actor, None)?, count, threads())?;
            let who = format!("{},{actor:?}", arrangement.name());
            let lines = &report.usual.month.lines;
            let bytes: usize = lines.iter().map(|line| line.text.len()).sum();
            let [short, middle, long] = report.milliseconds;
            totals.push(format!(
                "{who},{count},{},{},{bytes},{},{short},{middle},{long}",
                report.different.len(),
                lines.len(),
                report.unbalanced.len()
            ));
            for refusal in &report.usual.month.refusals {
                let Refusal { seat, at, mv, code, reason } = refusal;
                let found = report.different.iter().find(|(_, found)| (&found.seat, found.at) == (seat, *at));
                let (twin, byte) = found.map_or(("none".into(), "none".into()), |(twin, found)| {
                    (twin.to_string(), found.byte.to_string())
                });
                refused.push(format!("{who},{},{},{mv},{code},{twin},{byte},\"{reason}\"", seat.as_str(), at.0));
            }
            for (twin, found) in &report.different {
                eprintln!("{who}: twin {twin} differs: {found:?}");
            }
            fields.extend(report.redrawn.iter().map(|(field, twins)| format!("{who},{field},{twins}")));
            leaks += report.different.len() + report.unbalanced.len();
        }
    }
    println!("# file totals.csv");
    println!("arrangement,actor,twins,different,messages,bytes,unbalanced,month_ms_shortest,month_ms_middle,month_ms_longest");
    totals.iter().for_each(|row| println!("{row}"));
    println!("# file refusals.csv");
    println!("arrangement,actor,seat,at_ns,move,code,twin_id,first_differing_byte,reason");
    refused.iter().for_each(|row| println!("{row}"));
    println!("# file fields.csv");
    println!("arrangement,actor,hidden_field,twins_with_another_value");
    fields.iter().for_each(|row| println!("{row}"));
    println!("# file ranges.csv");
    println!("hidden_number,usual,lowest,highest,drawn_in_a,drawn_in_b,drawn_in_c");
    for knob in knobs() {
        println!("{},{},{},{},true,{},true", knob.name, knob.usual, knob.range.0, knob.range.1, !knob.gauged);
    }
    if leaks == 0 { Ok(()) } else { Err(format!("{leaks} twins differ or do not balance")) }
}

fn planted(m: &Materials) -> Result<(), String> {
    println!("# file planted.csv");
    println!("fault,arrangement,actor,first_twin,seat,at_ns,message,first_differing_byte,hidden_numbers,months_to_narrow");
    for leak in [Leak::RefusalText, Leak::LabResult] {
        for arrangement in ARRANGEMENTS {
            for actor in ACTORS {
                let report = compare(m, Usual::new(m, arrangement, actor, Some(leak))?, 3, 3)?;
                let who = format!("{leak:?},{},{actor:?}", arrangement.name());
                let Some((twin, found)) = report.different.first() else {
                    println!("{who},none,,,,,,");
                    continue;
                };
                let (names, months) = report.usual.narrow(m, &draw(*twin, arrangement), found)?;
                let Difference { seat, at, what, byte, .. } = found;
                println!("{who},{twin},{},{},{what},{byte},{},{months}", seat.as_str(), at.0, names.join(" "));
            }
        }
    }
    Ok(())
}

/// The planner in the twins of (c), with both tables.
fn managed(m: &Materials, count: u64) -> Result<(), String> {
    let mut different = 0;
    println!("# file twins.csv");
    println!("table,twins,twin,verdict,seat,at_ns,message,first_differing_byte,messages,bytes,hidden_fields_drawn_again,hidden_fields");
    for (table, too_high) in [("right", 0), ("wrong", 200)] {
        let usual = Usual::new(m, Arrangement::Taped, Actor::Manager { too_high }, None)?;
        let report = compare(m, usual, count, threads())?;
        let lines = &report.usual.month.lines;
        let bytes: usize = lines.iter().map(|line| line.text.len()).sum();
        let drawn = report.redrawn.values().filter(|twins| **twins > 0).count();
        let rest = format!("{},{bytes},{drawn},{}", lines.len(), report.redrawn.len());
        for (twin, Difference { seat, at, what, byte, .. }) in &report.different {
            println!("{table},{count},{twin},differs,{},{},{what},{byte},{rest}", seat.as_str(), at.0);
        }
        if report.different.is_empty() {
            println!("{table},{count},all,same,,,,,{rest}");
        }
        different += report.different.len() + report.unbalanced.len();
    }
    if different == 0 { Ok(()) } else { Err(format!("{different} twins differ or do not balance")) }
}

#[allow(dead_code, reason = "the tests include this file")]
fn main() -> Result<(), String> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let m = Materials::new();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["twins"] => twins(&m, 300),
        ["twins", count] => twins(&m, count.parse().map_err(|_| "COUNT is a number")?),
        ["planted"] => planted(&m),
        ["managed"] => managed(&m, 300),
        ["managed", count] => managed(&m, count.parse().map_err(|_| "COUNT is a number")?),
        _ => Err("expected twins [COUNT], planted, or managed [COUNT]".into()),
    }
}
