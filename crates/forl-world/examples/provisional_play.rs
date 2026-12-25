//! The made-up month for a player from outside (RC-13.4): any program or person that can write a line and read one.
//!
//! `provisional_play [SEED] [DAYS] [SECONDS]` opens month SEED (1) for DAYS (30) and waits at most SECONDS (600) for each round of answers.
//! It writes one JSON object a line and reads one command a line. Each round begins with one line that holds the wakes of all seats, and each
//! command gets one line back:
//!
//!     planner-1@24 set-rate 120000        umol of oil an hour, 200000 at most
//!     planner-1@24 set-mode distillate    or naphtha
//!     planner-1@24 wake-next-hour         one more wake, out of the seat's stock of wakes
//!     scheduler-1@24 lift 3 500000        mg of product from tank 3; tank 4 holds residue
//!     scheduler-1@24 ship 3 2             quarters of what the tank holds
//!     scheduler-1@24 done                 this seat's answer is complete
//!     scheduler-1@24 again                tell me this wake once more; my moves of this wake are forgotten. Twice at most
//!     scheduler-1@24 silent               the seat gives no answer
//!
//! A command begins with the seat and the hour of its wake, so an answer that comes too late cannot slip into the next round. `cite=TOKEN`
//! behind a move names a reading that it rests on. The next round begins when every seat has answered. A seat that has not said `done` in
//! time has been silent; the month goes on, and the seat's next wake says so.
//!
//! At the end stand the money that was earned, what the casts earn in the same month, and what nobody can beat. The last line holds
//! the commands that play the same season again, without waiting. Everything in this month is made up.
#[allow(dead_code)]
#[path = "provisional_ceiling.rs"]
pub mod ceiling;

use ceiling::casts::money::STOCKS;
use ceiling::casts::money::desk::season::{CARGOES, FULL_RATE, HOUR_NS, Materials, abstain, card};
use ceiling::casts::{self, Cast, FG_IN_A_MG, FIRST_PRICES, Luck, Played, blind_book, outside};
use ceiling::{BLOCK, PIVOTS, bound, cents, problem};
use forl_clock::ClockName;
use forl_gym_contract::observation_types::{ChannelId, ChannelValue, KnowledgeState};
use forl_gym_contract::{ActorPort, AgentMove, ObsRef, Refusal, WakeTrigger};
use forl_plan::Q;
use forl_world::provisional::{Patience, Round, SeatPort, Verdict, observation_token};
use std::collections::BTreeSet;
use std::io::{BufRead, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

pub enum Heard {
    /// A line, and how many milliseconds after the start of the round it came.
    Line(String, u64),
    /// No line for so long since the start of the round.
    Nothing(u64),
    /// Nobody will ever say anything again.
    Gone,
}

/// The way to the player and back. It has the only clock.
pub trait Wire {
    fn say(&mut self, line: &str) -> Result<(), String>;
    /// A round begins now.
    fn start(&mut self);
    /// Wait for a line until the round is `limit_ms` old.
    fn hear(&mut self, limit_ms: u64) -> Heard;
}

/// The name under which a wake is answered: the seat and the hour.
pub fn address(port: &SeatPort) -> String {
    let wake = &port.message().wake;
    format!("{}@{}", wake.seat().as_str(), wake.at().0 / HOUR_NS)
}

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' | '\\' => out.extend(['\\', letter]),
            letter if letter < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(letter))),
            letter => out.push(letter),
        }
    }
    out + "\""
}
fn reply(kind: &str, to: &str, more: &str) -> String {
    format!("{{\"t\":\"{kind}\",\"to\":{}{more}}}", quoted(to))
}
fn refused(to: &str, refusal: &Refusal) -> String {
    reply("refused", to, &format!(",\"code\":{},\"why\":{}", refusal.code().value(), quoted(refusal.what())))
}
fn unknown(why: &str) -> String {
    format!("{{\"t\":\"unknown\",\"why\":{}}}", quoted(why))
}

/// A gauge's stock in milligrams, or a price in hundredths of a cent for a kilogram.
fn reading(port: &SeatPort, id: &ChannelId, value: &ChannelValue) -> String {
    let (unit, scale) = if id.as_str().starts_with("price-") { ("price", 1) } else { ("mg", FG_IN_A_MG) };
    let number = match &value.state {
        KnowledgeState::Known { value, .. } | KnowledgeState::Stale { value, .. } => {
            i128::try_from(value.den().get()).map_or("null".into(), |den| (value.num() / den / scale).to_string())
        }
        _ => "null".into(),
    };
    let taken = value.stamp.collected().map_or("null".into(), |at| (at.0 / HOUR_NS).to_string());
    let cite = port.message().observations.citations().iter().find(|cite| cite.channel == *id);
    let cite = cite.map_or("null".into(), |cite| quoted(&observation_token(cite)));
    format!("{}:{{\"{unit}\":{number},\"hour\":{taken},\"cite\":{cite}}}", quoted(id.as_str()))
}

/// Everything that a wake tells its seat.
fn wake(port: &SeatPort) -> String {
    let message = port.message();
    let readings: Vec<_> = message.observations.channels().iter().map(|(id, value)| reading(port, id, value)).collect();
    let last: Vec<_> = message.answers.iter().map(|answer| {
        let what = match &answer.verdict {
            Verdict::Applied(_) => "\"applied\"".to_owned(),
            Verdict::LostTo(winner) => format!("\"lost\",\"to\":{}", quoted(winner.seat.as_str())),
            Verdict::Refused { code, reason, .. } => format!("\"refused\",\"code\":{code},\"why\":{}", quoted(reason)),
            Verdict::TooLate => return "{\"result\":\"too late\"}".to_owned(),
        };
        format!("{{\"move\":{},\"result\":{what}}}", answer.index)
    }).collect();
    let more = format!(
        ",\"hour\":{},\"moves\":{},\"wakes_left\":{},\"readings\":{{{}}},\"last\":[{}]",
        message.wake.at().0 / HOUR_NS, message.max_moves, message.wakes_left, readings.join(","), last.join(","),
    );
    reply("wake", &address(port), &more)
}

/// What a player may know before the month begins: the same book that the planner of the casts gets, and how luck works.
fn season(seed: u64, days: usize, patience: Patience) -> String {
    let book = blind_book();
    let stocks: Vec<_> = (0..4).map(|k| {
        format!("{{\"tank\":{},\"what\":\"{}\",\"full_mg\":{},\"first_price\":{}}}", k + 1, STOCKS[k], book.full[k], FIRST_PRICES[k])
    }).collect();
    let modes: Vec<_> = ["naphtha", "distillate"].iter().zip(book.table).map(|(name, mode)| {
        format!("\"{name}\":{{\"hydrogen\":{},\"product\":{},\"residue\":{}}}", mode.hydrogen, mode.product, mode.residue)
    }).collect();
    let (_, [oil, hydrogen]) = book.cargoes[0];
    let words = [
        "One unit turns oil and hydrogen into product and residue. planner-1 wakes every day and sets its rate and mode.",
        "scheduler-1 wakes every twelve hours and sells from tanks 3 and 4. Both seats are yours.",
        "You earn what you sell, less what the cargoes cost, plus closing stock and less opening stock, all at the prices of the day.",
        "A price is in hundredths of a cent for a kilogram. Each moves once a day by a fiftieth of its first value, up or down with equal chances.",
        "Product of which less than 65% is one of the two cuts, naphtha or distillate, brings four fifths of its price.",
        "A cargo of oil and hydrogen lands every third day, up to ten hours late, and may be up to a third smaller than usual.",
        "What does not fit into the tanks is not taken.",
        "On one day in ten the unit breaks down for 6 to 24 hours. It also slows down or stops when tank 1 or 2 runs empty or tank 3 or 4 is full.",
        "The gauges are read every six hours. What became of your moves comes with the seat's next wake.",
    ];
    let words: Vec<_> = words.iter().map(|text| quoted(text)).collect();
    format!(
        "{{\"t\":\"season\",\"seed\":{seed},\"days\":{days},\"lane\":\"synthetic\",\"gate_eligible\":false,\"ms_a_round\":{},\"stocks\":[{}],\
         \"from_10000_mg_of_oil\":{{{}}},\"cargo_mg\":{{\"oil\":{oil},\"hydrogen\":{hydrogen}}},\"cargoes\":{CARGOES},\"usual_rate\":{FULL_RATE},\
         \"most_rate\":{},\"most_oil_mg_a_day\":{},\"rules\":[{}],\"commands\":[\"SEAT@HOUR set-rate UMOL_AN_HOUR\",\
         \"SEAT@HOUR set-mode naphtha|distillate\",\"SEAT@HOUR lift TANK MG\",\"SEAT@HOUR ship TANK QUARTERS\",\"SEAT@HOUR wake-next-hour\",\
         \"SEAT@HOUR done\",\"SEAT@HOUR again\",\"SEAT@HOUR silent\"]}}",
        patience.limit_ms(), stocks.join(","), modes.join(","), 2 * FULL_RATE, book.most_run, words.join(","),
    )
}

/// The move that a command means.
fn requested(port: &SeatPort, verb: &str, rest: &[&str]) -> Result<AgentMove, String> {
    let (cites, args): (Vec<&str>, Vec<&str>) = rest.iter().copied().partition(|word| word.starts_with("cite="));
    let cites: Vec<_> = cites.iter().map(|cite| &cite["cite=".len()..]).collect();
    if let Some(bad) = cites.iter().find(|cite| ObsRef::parse(cite).is_none()) {
        return Err(format!("{bad} is not the name of a reading"));
    }
    let number = |text: &str| text.parse::<u64>().map_err(|_| format!("{text} is not a whole number"));
    let small = |text: &str| text.parse::<u8>().map_err(|_| format!("{text} is not a small whole number"));
    let bytes = match (verb, &args[..]) {
        ("set-rate", [rate]) => number(rate)?.to_le_bytes().to_vec(),
        ("set-mode", ["naphtha"]) => vec![0],
        ("set-mode", ["distillate"]) => vec![1],
        ("lift", [tank, mass]) => [&[small(tank)?][..], &number(mass)?.to_le_bytes()].concat(),
        ("ship", [tank, quarters]) => vec![small(tank)?, small(quarters)?],
        ("wake-next-hour", []) => {
            let hour = ClockName::parse("hour").map_err(|error| format!("{error:?}"))?;
            return Ok(abstain(Some(WakeTrigger::Clock(hour))));
        }
        _ => return Err(format!("no command {verb} with {} arguments", args.len())),
    };
    let wake = &port.message().wake;
    Ok(AgentMove::Decide(card(wake.seat().clone(), wake.at(), verb, bytes, &cites)))
}

/// Both seats of a month, played over a wire.
pub struct Table<'w> {
    wire: &'w mut dyn Wire,
    patience: Patience,
    /// The wakes that are over.
    past: BTreeSet<String>,
    /// Every command that counted. They play the season again.
    heard: Vec<String>,
}
impl Table<'_> {
    fn expire(&mut self, round: &mut Round, after_ms: u64) {
        let waited: Vec<_> = round.waiting().map(address).collect();
        round.expire(after_ms);
        if round.waiting().next().is_none() {
            self.heard.extend(waited.iter().map(|to| format!("{to} silent")));
        }
    }

    fn command(&mut self, round: &mut Round, drafts: &mut [SeatPort], line: &str, after_ms: u64) -> String {
        let words: Vec<_> = line.split_whitespace().collect();
        let [to, verb, rest @ ..] = &words[..] else { return unknown("a command is SEAT@HOUR and a word") };
        let Some(draft) = drafts.iter_mut().find(|port| address(port) == *to) else {
            let why = if self.past.contains(*to) { "that wake is over, and the answer comes too late" } else { "no seat has such a wake now" };
            return reply("refused", to, &format!(",\"code\":702,\"why\":{}", quoted(why)));
        };
        let message = draft.message().clone();
        if !round.waiting().any(|port| *port.message() == message) {
            let refusal = round.receive(draft.clone(), after_ms).expect_err("this seat's round is over");
            return refused(to, &refusal);
        }
        let answer = match *verb {
            "done" => round.receive(draft.clone(), after_ms).map(|()| reply("done", to, "")),
            "again" => round.lost(&message, after_ms).map(|port| match port {
                Some(port) => {
                    *draft = port;
                    wake(draft)
                }
                None => reply("silent", to, ""),
            }),
            "silent" => {
                while let Ok(Some(_)) = round.lost(&message, after_ms) {}
                Ok(reply("silent", to, ""))
            }
            verb => match requested(draft, verb, rest) {
                Err(why) => return unknown(&why),
                Ok(mv) => draft.apply_checked(message.wake.seat(), mv).map(|receipt| reply("queued", to, &format!(",\"move\":{}", receipt.move_id))),
            },
        };
        match answer {
            Ok(answer) => {
                self.heard.push(words.join(" "));
                answer
            }
            Err(refusal) => refused(to, &refusal),
        }
    }

    pub fn turn(&mut self, ports: &mut [SeatPort]) -> Result<(), String> {
        let mut round = Round::new(ports.to_vec(), self.patience);
        let mut drafts = ports.to_vec();
        self.wire.start();
        let wakes: Vec<_> = drafts.iter().map(wake).collect();
        self.wire.say(&format!("{{\"t\":\"round\",\"wakes\":[{}]}}", wakes.join(",")))?;
        while round.waiting().next().is_some() {
            match self.wire.hear(self.patience.limit_ms()) {
                Heard::Line(line, after_ms) => {
                    self.expire(&mut round, after_ms);
                    let answer = self.command(&mut round, &mut drafts, &line, after_ms);
                    self.wire.say(&answer)?;
                }
                Heard::Nothing(after_ms) => self.expire(&mut round, after_ms),
                Heard::Gone => self.expire(&mut round, u64::MAX),
            }
        }
        self.past.extend(ports.iter().map(address));
        ports.clone_from_slice(&round.close().map_err(|refusal| refusal.to_string())?);
        Ok(())
    }
}

/// How a player's season ended.
pub struct Ended {
    pub played: Played,
    /// What nobody can earn more than in this month, or why that is not known.
    pub ceiling: Result<Q, String>,
    pub heard: Vec<String>,
}

pub fn serve(m: &Materials, seed: u64, days: usize, patience: Patience, wire: &mut dyn Wire) -> Result<Ended, String> {
    let outside = outside(&Luck::Addressed(seed), days);
    wire.say(&season(seed, days, patience))?;
    let mut table = Table { wire, patience, past: BTreeSet::new(), heard: Vec::new() };
    let (played, books) = casts::play_by(m, seed, "player", &outside, days, &mut |ports| table.turn(ports))?;
    let heard = table.heard;
    // The season must be one that the problem allows, or its ceiling says nothing about it.
    let ceiling = problem(m, &outside, days).and_then(|horizon| bound(horizon, BLOCK, PIVOTS)).and_then(|bounded| {
        bounded.holds(m, &books, played.earned).map_err(|wrong| wrong.to_string())?;
        bounded.earned(&books).map_err(|error| format!("{error:?}"))
    });
    Ok(Ended { played, ceiling, heard })
}

/// The player's season beside those of the casts, and the commands that play it again.
fn results(m: &Materials, seed: u64, days: usize, ended: &Ended) -> Result<[String; 2], String> {
    let outside = outside(&Luck::Addressed(seed), days);
    let earned = cents(ended.played.earned);
    let mut rows = Vec::new();
    for cast in Cast::ALL {
        rows.push((cast.name(), cents(casts::play(m, seed, cast, &outside, days)?.earned)));
    }
    let idle = rows[0].1;
    let ceiling = match &ended.ceiling {
        Ok(most) => format!("\"ceiling_cents\":{:.2},\"share_of_what_idle_left\":{:.4}", cents(*most), (earned - idle) / (cents(*most) - idle)),
        Err(why) => format!("\"ceiling_cents\":null,\"no_ceiling\":{}", quoted(why)),
    };
    let rows: Vec<_> = rows.iter().map(|(name, earned)| format!("\"{name}\":{earned:.2}")).collect();
    let end = format!(
        "{{\"t\":\"end\",\"seed\":{seed},\"days\":{},\"earned_cents\":{earned:.2},\"the_casts_cents\":{{{}}},{ceiling},\"season_digest\":\"{}\",\
         \"lane\":\"synthetic\",\"gate_eligible\":false}}",
        ended.played.days_closed, rows.join(","), ended.played.season,
    );
    let heard: Vec<_> = ended.heard.iter().map(|line| quoted(line)).collect();
    Ok([end, format!("{{\"t\":\"replay\",\"commands\":[{}]}}", heard.join(","))])
}

struct Pipe {
    lines: Receiver<String>,
    started: Instant,
}
impl Pipe {
    fn open() -> Self {
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in std::io::stdin().lock().lines() {
                let Ok(line) = line else { return };
                if send.send(line).is_err() {
                    return;
                }
            }
        });
        Self { lines, started: Instant::now() }
    }
    fn age(&self) -> u64 {
        u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}
impl Wire for Pipe {
    fn say(&mut self, line: &str) -> Result<(), String> {
        let mut out = std::io::stdout().lock();
        writeln!(out, "{line}").and_then(|()| out.flush()).map_err(|error| error.to_string())
    }
    fn start(&mut self) {
        self.started = Instant::now();
    }
    fn hear(&mut self, limit_ms: u64) -> Heard {
        let left = limit_ms.saturating_sub(self.age());
        if left == 0 {
            return Heard::Nothing(self.age());
        }
        match self.lines.recv_timeout(Duration::from_millis(left)) {
            Ok(line) => Heard::Line(line, self.age()),
            Err(RecvTimeoutError::Timeout) => Heard::Nothing(self.age()),
            Err(RecvTimeoutError::Disconnected) => Heard::Gone,
        }
    }
}

#[allow(dead_code, reason = "the tests include this file")]
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut number = |usual: u64| args.next().map_or(Ok(usual), |text| text.parse().map_err(|_| format!("not a number: {text}")));
    let (seed, days, seconds) = (number(1)?, number(30)?, number(600)?);
    let days = usize::try_from(days).ok().filter(|days| (1..=30).contains(days)).ok_or("a month has 1 to 30 days")?;
    let patience = Patience::new(seconds.saturating_mul(1000), Patience::MOST_REPEATS).map_err(|refusal| refusal.to_string())?;
    let m = Materials::new();
    let mut pipe = Pipe::open();
    let ended = serve(&m, seed, days, patience, &mut pipe)?;
    for line in results(&m, seed, days, &ended)? {
        pipe.say(&line)?;
    }
    Ok(())
}
