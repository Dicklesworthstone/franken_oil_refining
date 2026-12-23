//! Four casts on the same luck (RC-11.1).
//!
//! `provisional_casts casts [SEEDS] [DAYS] [WORKERS]` plays each of SEEDS (10) months once with each cast, DAYS (30) long, and prints one row
//! for each season. The result does not depend on WORKERS.
//!
//! Everything that comes from outside is drawn before a season opens: each cargo's lot and delay, the hours in which the unit is out of
//! order, and the prices. A draw has an address, namely the seed, what it is for, whose it is and which day or cargo it belongs to. So a cast
//! that asks more questions, or fewer, still meets the same storm. All of it is made up.
#[allow(dead_code)]
#[path = "provisional_money.rs"]
pub mod money;

use forl_gym_contract::observation_types::{Digest32, Encoder, SimTimeNs};
use forl_gym_contract::{ActorPort, AgentMove, BranchId, WorldRunner};
use forl_plan::Q;
use forl_plan::gap::Line;
use forl_world::provisional::SeatPort;
use money::desk::season::{self, BUDGET, CARGOES, DAY_NS, Event, HOUR_NS, Materials, Secret, abstain, card, planner};
use money::desk::{self, Book, Manager, Stocks, exact};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A price moves once a day by one of these, in fiftieths of its first value. They are equally likely and add up to nothing, so the best
/// guess for any later price is today's. Thirty steps down leave two fifths of the first price.
pub const STEPS: [i128; 2] = [1, -1];
pub const STEPS_IN_A_PRICE: i128 = 50;
/// Oil, hydrogen, product and residue. Every step is a whole number, and so are four fifths of the product's, which is what its off-grade
/// price moves by. Rounding would give that price a drift.
pub const FIRST_PRICES: Stocks = [4_600, 20_000, 6_500, 3_600];
/// On one day in ten the unit breaks down, for 6 to 24 hours.
const OUTAGE_ONE_IN: u64 = 10;
const OUTAGE_HOURS: (u64, u64) = (6, 24);

/// Where the draws come from.
pub enum Luck {
    /// The seed. Each draw follows from its address alone.
    Addressed(u64),
    /// A fault planted for the tests: one stream for everybody, in which a draw depends on how many came before.
    #[allow(dead_code, reason = "the tests plant it")]
    Stream(Cell<u64>),
}
impl Luck {
    fn draw(&self, source: &str, entity: u64, period: u64) -> u64 {
        let seed = match self {
            Self::Addressed(seed) => *seed,
            Self::Stream(count) => count.replace(count.get() + 1),
        };
        let mut out = Encoder::new();
        out.field(source.as_bytes());
        [seed, entity, period].iter().for_each(|n| out.field(&n.to_le_bytes()));
        let digest = Digest32::of("forl.provisional-casts.draw.v1", &out.into_bytes());
        u64::from_le_bytes(digest.as_bytes()[..8].try_into().expect("eight bytes"))
    }
    /// From `least` to `most`, both included.
    fn between(&self, (least, most): (u64, u64), source: &str, entity: u64, period: u64) -> u64 {
        least + self.draw(source, entity, period) % (most - least + 1)
    }
}

/// What a month brings from outside.
pub struct Outside {
    /// The prices of each midnight.
    pub market: Vec<Stocks>,
    pub secret: Secret,
}

/// The price list of a month. Each day's prices follow from those of the day before by one step of the table.
pub fn market(luck: &Luck, days: usize) -> Vec<Stocks> {
    let first = FIRST_PRICES;
    let mut market = vec![first];
    for day in 1..=days {
        let mut today = market[day - 1];
        for (stock, price) in today.iter_mut().enumerate() {
            let step = STEPS[(luck.draw("price", stock as u64, day as u64) % STEPS.len() as u64) as usize];
            *price += step * first[stock] / STEPS_IN_A_PRICE;
        }
        market.push(today);
    }
    market
}

pub fn outside(luck: &Luck, days: usize) -> Outside {
    at_prices(luck, market(luck, days))
}

/// The same month with a price list of the caller's own.
pub fn at_prices(luck: &Luck, market: Vec<Stocks>) -> Outside {
    let days = market.len() - 1;
    let mut secret = Secret::usual();
    let knobs = season::knobs();
    for cargo in 1..=CARGOES {
        for what in ["oil-umol", "hydrogen-umol", "delay-minutes"] {
            let name = format!("cargo-{cargo}/{what}");
            let (least, most) = knobs.iter().find(|knob| knob.name == name).expect("a knob of the season").range;
            let range = (least as u64, most as u64);
            secret = secret.with(&name, luck.between(range, what, cargo as u64, 0) as i64);
        }
    }
    let quotes = market.iter().enumerate().map(|(day, &prices)| (SimTimeNs(day as i64 * DAY_NS), Event::Quote { day: day as u64, prices }));
    let outages = (0..days as u64).filter(|&day| luck.draw("outage", 0, day) % OUTAGE_ONE_IN == 0).map(|day| {
        let hour = luck.between((0, 23), "outage-start", 0, day);
        let hours = luck.between(OUTAGE_HOURS, "outage-length", 0, day) as i64;
        (SimTimeNs(day as i64 * DAY_NS + hour as i64 * HOUR_NS), Event::Outage { hours })
    });
    secret.outside = quotes.chain(outages).collect();
    Outside { market, secret }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cast {
    /// Never moves.
    Idle,
    /// Moves by a calendar that was written before the month.
    Scripted,
    /// Plans again on every morning, from the gauges and the prices of that morning.
    Planner,
    /// Knows the opening and has one rule: stop the unit, sell nothing, and hope that prices rise. It earns what its stocks earn, which
    /// is nothing on average. RC-11.2 measures luck by it.
    Holder,
}
impl Cast {
    pub const ALL: [Self; 4] = [Self::Idle, Self::Scripted, Self::Planner, Self::Holder];
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Scripted => "scripted",
            Self::Planner => "planner",
            Self::Holder => "holder",
        }
    }
    /// The moves of a seat that needs no memory.
    fn moves(self, port: &SeatPort) -> Vec<AgentMove> {
        let (seat, at) = (port.message().wake.seat(), port.message().wake.at());
        match self {
            Self::Scripted => season::moves(seat, at),
            Self::Holder if at.0 == 0 && *seat == planner() => {
                vec![AgentMove::Decide(card(seat.clone(), at, "set-rate", 0_u64.to_le_bytes().into(), &[]))]
            }
            _ => vec![abstain(None)],
        }
    }
}

/// How a season ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Played {
    pub seed: u64,
    pub cast: &'static str,
    /// Of every cargo, outage and price, as the world itself wrote them down.
    pub exogenous: Digest32,
    /// Of the whole world at the end.
    pub season: Digest32,
    /// Sales less purchases, plus closing stock and less opening stock.
    pub earned: Q,
    /// What the stocks were worth at the start and at the end, each at the prices of its day.
    pub worth: [Q; 2],
    /// What its sales brought and what its cargoes cost, each at the prices of its day.
    pub sales: Q,
    pub cargoes: Q,
    /// The oil that it ran and what it sold of all stocks, in milligrams.
    pub ran: i128,
    pub sold: i128,
    pub days_closed: usize,
}

/// What the manager is told before a month: everything in the book but the prices to come. For them it holds today's.
pub fn blind_book() -> Book {
    let mut book = Book::month(0);
    book.prices.fill(FIRST_PRICES);
    book
}

pub fn play(m: &Materials, seed: u64, cast: Cast, outside: &Outside, days: usize) -> Result<Played, String> {
    let say = |refusal: Box<forl_gym_contract::Refusal>| format!("{} in seed {seed}: {refusal}", cast.name());
    let mut runner = desk::runner(m, outside.secret.clone());
    let mut manager = Manager::new(&blind_book(), exact());
    runner.open(&season::season(), BranchId(0)).map_err(say)?;
    let mut start = None;
    loop {
        let wakes = runner.advance_to_next_wake(&BUDGET).map_err(say)?;
        let world = runner.world().ok_or("no open season")?;
        start.get_or_insert_with(|| (season::stocks_fg(m, world.state()).map(money::weigh), season::on_grade(m, world.state())));
        let mut ports = runner.ports().map_err(say)?;
        if ports.is_empty() || wakes.t.0 >= days as i64 * DAY_NS {
            break;
        }
        if cast == Cast::Planner {
            manager.turn(&mut ports)?;
        } else {
            for port in &mut ports {
                let seat = port.message().wake.seat().clone();
                for mv in cast.moves(port) {
                    // A move that its own port refuses is the cast's loss and not a reason to stop.
                    let _ = port.apply_checked(&seat, mv);
                }
            }
        }
        runner.answer(ports).map_err(say)?;
    }
    let world = runner.world().ok_or("no open season")?;
    if world.state().now() != SimTimeNs(days as i64 * DAY_NS) {
        return Err(format!("{} in seed {seed} stopped at {} ns", cast.name(), world.state().now().0));
    }
    let (opening, good) = start.ok_or("no first wake")?;
    let season = money::actual(world, m, opening, good).map_err(|error| format!("{error:?}"))?;
    let prices = money::prices(&outside.market, days);
    let earned = season.contribution(&prices).map_err(|error| format!("{error:?}"))?;
    let worth = |held: &[Q], lines: &[Option<Line>], good: &[bool]| {
        held.iter().zip(lines).zip(good).try_fold(Q::ZERO, |sum, ((mass, line), &good)| {
            let line = line.ok_or("a stock without a price")?;
            let price = Q::integer(if good { line.good } else { line.off });
            mass.mul(price).and_then(|value| sum.add(value)).map_err(|_| "a sum is too large")
        })
    };
    let first: Vec<_> = season.opening.iter().map(|&mass| Q::integer(mass)).collect();
    let last = season.closing().map_err(|error| format!("{error:?}"))?;
    let worth = [worth(&first, &prices.opening, &season.good[0])?, worth(&last, &prices.closing, &season.good[1])?];
    let traded = |sign: i128| {
        season.trades.iter().filter(|trade| trade.mass.signum() == sign).try_fold(0_i128, |sum, trade| {
            let line = prices.trade[trade.day][trade.stock].ok_or("a stock without a price")?;
            let price = if trade.good { line.good } else { line.off };
            (sign * trade.mass).checked_mul(price).and_then(|money| sum.checked_add(money)).ok_or("a sum is too large")
        })
    };
    let [sales, cargoes] = [Q::integer(traded(-1)?), Q::integer(traded(1)?)];
    Ok(Played {
        seed,
        cast: cast.name(),
        exogenous: world.driver().plant().exogenous(),
        season: world.digest(),
        earned,
        worth,
        sales,
        cargoes,
        ran: season.runs.iter().map(|run| run.feed).sum(),
        sold: season.trades.iter().filter(|trade| trade.mass < 0).map(|trade| -trade.mass).sum(),
        days_closed: world.driver().closes().len(),
    })
}

/// Every cast in every seed's month, or the first reason why one of them stopped.
pub fn play_all(m: &Materials, seeds: &[u64], casts: &[Cast], days: usize, workers: usize) -> Result<Vec<Played>, String> {
    play_each(m, seeds, casts, days, workers).into_iter().collect()
}

/// Every cast in every seed's month, in the order of the seeds and of `casts`, whichever worker plays which.
pub fn play_each(m: &Materials, seeds: &[u64], casts: &[Cast], days: usize, workers: usize) -> Vec<Result<Played, String>> {
    let jobs: Vec<_> = seeds.iter().flat_map(|&seed| casts.iter().map(move |&cast| (seed, cast))).collect();
    let next = AtomicUsize::new(0);
    let mut played = std::thread::scope(|scope| {
        let work = || {
            let mut mine = Vec::new();
            loop {
                let job = next.fetch_add(1, Ordering::Relaxed);
                let Some(&(seed, cast)) = jobs.get(job) else { return mine };
                mine.push((job, play(m, seed, cast, &outside(&Luck::Addressed(seed), days), days)));
            }
        };
        let workers: Vec<_> = (0..workers.max(1)).map(|_| scope.spawn(work)).collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("a worker panicked")).collect::<Vec<_>>()
    });
    played.sort_by_key(|(job, _)| *job);
    played.into_iter().map(|(_, played)| played).collect()
}

#[allow(dead_code, reason = "the tests include this file")]
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("casts") {
        return Err("usage: provisional_casts casts [SEEDS] [DAYS] [WORKERS]".into());
    }
    let mut number = |usual: usize| args.next().map_or(Ok(usual), |text| text.parse().map_err(|_| format!("not a number: {text}")));
    let (seeds, days) = (number(10)?, number(30)?);
    let workers = number(std::thread::available_parallelism().map_or(1, usize::from).min(8))?;
    let m = Materials::new();
    let seeds: Vec<_> = (1..=seeds as u64).collect();
    println!("# file casts.csv");
    println!("seed,cast,days,exogenous_digest,season_digest,earned");
    for row in play_all(&m, &seeds, &Cast::ALL, days, workers)? {
        println!("{},{},{},{},{},{}", row.seed, row.cast, row.days_closed, row.exogenous, row.season, row.earned.round_even());
    }
    println!("# file outside.csv");
    println!("seed,at_h,what,first,second,third,fourth");
    for seed in seeds {
        let Outside { secret, .. } = outside(&Luck::Addressed(seed), days);
        for (at, event) in &secret.outside {
            let hour = at.0 / HOUR_NS;
            match event {
                Event::Quote { prices: [oil, hydrogen, product, residue], .. } => println!("{seed},{hour},prices,{oil},{hydrogen},{product},{residue}"),
                Event::Outage { hours } => println!("{seed},{hour},outage hours,{hours},,,"),
                _ => {}
            }
        }
        for cargo in 1..=CARGOES {
            let [oil, hydrogen, late] = ["oil-umol", "hydrogen-umol", "delay-minutes"].map(|what| secret.get(&format!("cargo-{cargo}/{what}")));
            println!("{seed},{},cargo umol and minutes late,{oil},{hydrogen},{late},", 72 * cargo);
        }
    }
    Ok(())
}
