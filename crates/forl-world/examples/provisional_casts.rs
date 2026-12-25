//! Five casts on the same luck (RC-11.1, RC-11.3).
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

use forl_gym_contract::observation_types::{Digest32, Encoder, KnowledgeState, SimTimeNs};
use forl_gym_contract::{ActorPort, AgentMove, BranchId, WorldRunner};
use forl_plan::Q;
use forl_plan::gap::Line;
use forl_world::provisional::{SeatPort, WakeMessage, physical_state};
use money::desk::season::{self, BUDGET, CARGOES, DAY_NS, Elements, Event, FULL_RATE, HOUR_NS, Landed, Loaded, Materials, Secret, abstain, card, planner};
use money::desk::{self, Book, Manager, PARTS, Stocks, exact, outlook, quoted};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A price moves once a day by one of these, in fiftieths of its first value. They are equally likely and add up to nothing, so the best
/// guess for any later price is today's. Thirty steps down leave two fifths of the first price.
pub const STEPS: [i128; 2] = [1, -1];
pub const STEPS_IN_A_PRICE: i128 = 50;
/// Oil, hydrogen, product and residue. Every step is a whole number, and so are four fifths of the product's, which is what its off-grade
/// price moves by. Rounding would give that price a drift.
pub const FIRST_PRICES: Stocks = [4_600, 20_000, 6_500, 3_600];
pub const FG_IN_A_MG: i128 = 1_000_000_000_000;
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

/// What the product costs more or less than its price of the day by the day of the week, in the weekly month. The seven add up to nothing, and
/// four fifths of each is a whole number, like the steps.
pub const WEEK: [i128; 7] = [0, 510, 635, 280, -280, -635, -510];
/// In every ten days of the weekly month no barge comes on these.
pub const NO_BARGE: std::ops::RangeInclusive<usize> = 4..=6;

/// The two made-up months.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Nobody can foresee a price, and a barge comes every day.
    Plain,
    /// The price of the product has a weekly shape, and on three days of ten no barge comes. Everybody is told both a week ahead.
    Weekly,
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

/// A month of either kind. The two have the same cargoes and outages, and the same steps of the prices.
pub fn outside_of(kind: Kind, luck: &Luck, days: usize) -> Outside {
    let plain = market(luck, days);
    if kind == Kind::Plain {
        return at_prices(luck, plain);
    }
    // Nothing is added on the first day and at the close, so whoever only holds stock still earns nothing on average.
    let week = |day: usize| if day == days { 0 } else { WEEK[day % 7] };
    let comes = |day: usize| !NO_BARGE.contains(&(day % 10));
    let price = |walk: Stocks, day: usize| walk[2] + week(day);
    let market = plain.iter().enumerate().map(|(day, &walk)| [walk[0], walk[1], price(walk, day), walk[3]]).collect();
    let mut outside = at_prices(luck, market);
    outside.secret.closed = (0..days).filter(|&day| !comes(day)).map(|day| day as i64).collect();
    outside.secret.outside.extend(plain.iter().enumerate().map(|(day, &walk)| {
        let ahead = day..=days.min(day + season::AHEAD);
        let barges = ahead.clone().filter(|&later| later < days).map(comes).collect();
        let product = ahead.map(|later| price(walk, later)).collect();
        (SimTimeNs(day as i64 * DAY_NS), Event::Outlook { day: day as u64, product, barges })
    }));
    outside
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
    let outages = (0..days as u64).filter(|&day| luck.draw("outage", 0, day).is_multiple_of(OUTAGE_ONE_IN)).map(|day| {
        let hour = luck.between((0, 23), "outage-start", 0, day);
        let hours = luck.between(OUTAGE_HOURS, "outage-length", 0, day) as i64;
        (SimTimeNs(day as i64 * DAY_NS + hour as i64 * HOUR_NS), Event::Outage { hours })
    });
    secret.outside = quotes.chain(outages).collect();
    Outside { market, secret }
}

/// How the rule waits for a better price, in a month that tells prices ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patience {
    /// It waits for a barge that comes within so many days ...
    pub ahead: usize,
    /// ... if the product then brings more than today by more than so many hundredths of a cent for a kilogram.
    pub least: i128,
    /// It still sells so much that the unit can run for so many tenths of a day.
    pub room: i128,
}
impl Patience {
    /// Every setting that `provisional_card rules` tries.
    pub fn all() -> Vec<Self> {
        let of = |ahead| (0..=8).flat_map(move |steps| [0, 5].map(|room| Self { ahead, least: 130 * steps, room }));
        (1..=season::AHEAD).flat_map(of).collect()
    }
    /// The best of them on the months 1001 to 1100, on which nothing else is ever played.
    pub const CHOSEN: Self = Self { ahead: 5, least: 260, room: 0 };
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
    /// Runs the unit as fast as it goes on every day on which that pays at the prices of the morning, stops it on the others, and sells
    /// everything at every wake. It looks at nothing else. In a month that tells prices ahead it also waits, with the patience that served it
    /// best on other months. Whoever does not beat it has gained nothing by planning.
    Rule,
    /// The rule with a patience of the caller's own.
    Waits(Patience),
}
impl Cast {
    pub const ALL: [Self; 5] = [Self::Idle, Self::Scripted, Self::Planner, Self::Holder, Self::Rule];
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Scripted => "scripted",
            Self::Planner => "planner",
            Self::Holder => "holder",
            Self::Rule | Self::Waits(_) => "rule",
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
            Self::Rule => rule(Patience::CHOSEN, port),
            Self::Waits(patience) => rule(patience, port),
            _ => vec![abstain(None)],
        }
    }
}

/// What the rule does at a wake. Where nothing is told ahead, there is nothing to wait for.
fn rule(patience: Patience, port: &SeatPort) -> Vec<AgentMove> {
    let (seen, seat, at) = (port.message(), port.message().wake.seat(), port.message().wake.at());
    let decide = |verb, bytes| AgentMove::Decide(card(seat.clone(), at, verb, bytes, &[]));
    let told = outlook(seen);
    // The best price at which a barge takes the product, from today to as far as the rule looks.
    let best = told.as_ref().and_then(|told| {
        let days = told.product.iter().zip(&told.barges).take(1 + patience.ahead);
        days.filter(|(_, comes)| **comes).map(|(price, _)| *price).max()
    });
    if *seat == planner() {
        let prices = quoted(seen).map(|[oil, hydrogen, product, residue]| [oil, hydrogen, best.unwrap_or(product), residue]);
        let rate = if prices.is_some_and(|prices| pays(&prices)) { 2 * FULL_RATE } else { 0 };
        return vec![decide("set-rate", rate.to_le_bytes().into())];
    }
    let ship = |tank| decide("ship", vec![tank, 4]);
    let Some(told) = told else { return vec![ship(3), ship(4)] };
    if told.barges.first() != Some(&true) {
        return vec![abstain(None)];
    }
    if best.is_none_or(|best| best <= told.product[0] + patience.least) {
        return vec![ship(3), ship(4)];
    }
    let book = blind_book();
    let made = book.most_run * book.table[0].product / PARTS * patience.room / 10;
    let over = level(seen, 3).unwrap_or(0) - (book.full[2] - made);
    let lift = (over > 0).then(|| decide("lift", [&[3][..], &(over as u64).to_le_bytes()].concat()));
    lift.into_iter().chain([ship(4)]).collect()
}

/// The last reading of a tank, in milligrams.
fn level(seen: &WakeMessage, tank: u8) -> Option<i128> {
    let (_, value) = seen.observations.channels().iter().find(|(id, _)| *id == season::channel(tank))?;
    let KnowledgeState::Known { value, .. } = &value.state else { return None };
    Some(value.num() / i128::try_from(value.den().get()).ok()? / FG_IN_A_MG)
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

/// Whether what a day's oil becomes is worth more than the oil, by the table that everybody is told.
pub fn pays(prices: &Stocks) -> bool {
    let mode = blind_book().table[0];
    mode.product * prices[2] + mode.residue * prices[3] >= PARTS * prices[0] + mode.hydrogen * prices[1]
}

/// What the manager is told before a month: everything in the book but the prices to come. For them it holds today's.
pub fn blind_book() -> Book {
    let mut book = Book::month(0);
    book.prices.fill(FIRST_PRICES);
    book
}

/// What the plant's own books say at one midnight, before the moves of that midnight, in femtograms and in whole atoms.
#[derive(Clone)]
pub struct Midnight {
    /// Tanks 1 to 4, and the gas in the unit's buffer.
    pub stocks: [i128; 5],
    /// By how much the unit has changed them since the season opened, as naphtha and as distillate.
    pub ran: [[i128; 5]; 2],
    /// Everything that has come in, that has left as gas, that has been sold, and that is there.
    pub elements: [Elements; 4],
    /// How often the unit's work has been settled since the season opened.
    pub settled: u64,
}

/// The books of a whole month.
#[derive(Clone)]
pub struct Books {
    pub midnights: Vec<Midnight>,
    /// When each cargo landed, and how much oil and hydrogen (fg) of it fitted.
    pub landed: Vec<Landed>,
    pub loaded: Vec<Loaded>,
    /// Whether the product in the tank is on grade at the start and at the end.
    pub good: [bool; 2],
    /// The plant at the end, without the record of refused moves.
    pub plant: Digest32,
}

pub fn play(m: &Materials, seed: u64, cast: Cast, outside: &Outside, days: usize) -> Result<Played, String> {
    play_with_books(m, seed, cast, outside, days).map(|(played, _)| played)
}

pub fn play_with_books(m: &Materials, seed: u64, cast: Cast, outside: &Outside, days: usize) -> Result<(Played, Books), String> {
    // Everybody is told which of the two months it is.
    let book = if outside.secret.tells_ahead() { blind_book().told_ahead() } else { blind_book() };
    let mut manager = Manager::new(&book, exact());
    play_by(m, seed, cast.name(), outside, days, &mut |ports| {
        if cast == Cast::Planner {
            return manager.turn(ports);
        }
        for port in ports {
            let seat = port.message().wake.seat().clone();
            for mv in cast.moves(port) {
                // A move that its own port refuses is the cast's loss and not a reason to stop.
                let _ = port.apply_checked(&seat, mv);
            }
        }
        Ok(())
    })
}

/// A month in which `turn` answers every round.
pub fn play_by(
    m: &Materials,
    seed: u64,
    name: &'static str,
    outside: &Outside,
    days: usize,
    turn: &mut dyn FnMut(&mut [SeatPort]) -> Result<(), String>,
) -> Result<(Played, Books), String> {
    let say = |refusal: Box<forl_gym_contract::Refusal>| format!("{name} in seed {seed}: {refusal}");
    let mut runner = desk::runner(m, outside.secret.clone());
    runner.open(&season::season(), BranchId(0)).map_err(say)?;
    let mut start = None;
    let mut midnights = Vec::new();
    loop {
        let wakes = runner.advance_to_next_wake(&BUDGET).map_err(say)?;
        let world = runner.world().ok_or("no open season")?;
        start.get_or_insert_with(|| season::on_grade(m, world.state()));
        if wakes.t.0 == midnights.len() as i64 * DAY_NS {
            let (plant, control) = (world.driver().plant(), world.driver().control());
            let held = Elements::held(m, world.state());
            midnights.push(Midnight {
                stocks: season::stocks_fg(m, world.state()),
                ran: plant.ran,
                elements: [plant.received.clone(), plant.exported.clone(), control.shipped.clone(), held],
                settled: world.state().settled_intervals(),
            });
        }
        let mut ports = runner.ports().map_err(say)?;
        if ports.is_empty() || wakes.t.0 >= days as i64 * DAY_NS {
            break;
        }
        turn(&mut ports)?;
        runner.answer(ports).map_err(say)?;
    }
    let world = runner.world().ok_or("no open season")?;
    if world.state().now() != SimTimeNs(days as i64 * DAY_NS) {
        return Err(format!("{name} in seed {seed} stopped at {} ns", world.state().now().0));
    }
    if midnights.len() != days + 1 {
        return Err(format!("{name} in seed {seed} was seen at {} midnights", midnights.len()));
    }
    let good = start.ok_or("no first wake")?;
    // Settled to the femtogram, and written in milligrams like everything else here.
    let season = money::actual_by(|fg| fg, world, m, midnights[0].stocks, good).map_err(|error| format!("{error:?}"))?;
    let in_mg = |amount: Q| amount.div(Q::integer(FG_IN_A_MG)).map_err(|_| "a fraction is too large");
    let prices = money::prices(&outside.market, days);
    let earned = in_mg(season.contribution(&prices).map_err(|error| format!("{error:?}"))?)?;
    let worth = |held: &[Q], lines: &[Option<Line>], good: &[bool]| {
        held.iter().zip(lines).zip(good).try_fold(Q::ZERO, |sum, ((mass, line), &good)| {
            let line = line.ok_or("a stock without a price")?;
            let price = Q::integer(if good { line.good } else { line.off });
            mass.mul(price).and_then(|value| sum.add(value)).map_err(|_| "a sum is too large")
        })
    };
    let first: Vec<_> = season.opening.iter().map(|&mass| Q::integer(mass)).collect();
    let last = season.closing().map_err(|error| format!("{error:?}"))?;
    let worth = [in_mg(worth(&first, &prices.opening, &season.good[0])?)?, in_mg(worth(&last, &prices.closing, &season.good[1])?)?];
    let traded = |sign: i128| {
        season.trades.iter().filter(|trade| trade.mass.signum() == sign).try_fold(0_i128, |sum, trade| {
            let line = prices.trade[trade.day][trade.stock].ok_or("a stock without a price")?;
            let price = if trade.good { line.good } else { line.off };
            (sign * trade.mass).checked_mul(price).and_then(|money| sum.checked_add(money)).ok_or("a sum is too large")
        })
    };
    let [sales, cargoes] = [in_mg(Q::integer(traded(-1)?))?, in_mg(Q::integer(traded(1)?))?];
    let (plant, control) = (world.driver().plant(), world.driver().control());
    let good = [good, season::on_grade(m, world.state())];
    let books = Books { midnights, landed: plant.landed.values().copied().collect(), loaded: control.loaded.values().copied().collect(), good, plant: physical_state(world) };
    let played = Played {
        seed,
        cast: name,
        exogenous: world.driver().plant().exogenous(),
        season: world.digest(),
        earned,
        worth,
        sales,
        cargoes,
        ran: money::weigh(season.runs.iter().map(|run| run.feed).sum()),
        sold: money::weigh(season.trades.iter().filter(|trade| trade.mass < 0).map(|trade| -trade.mass).sum()),
        days_closed: world.driver().closes().len(),
    };
    Ok((played, books))
}

/// Every cast in every seed's month, or the first reason why one of them stopped.
pub fn play_all(m: &Materials, seeds: &[u64], casts: &[Cast], days: usize, workers: usize) -> Result<Vec<Played>, String> {
    play_each(m, seeds, casts, days, workers).into_iter().collect()
}

/// Every cast in every seed's month, in the order of the seeds and of `casts`, whichever worker plays which.
pub fn play_each(m: &Materials, seeds: &[u64], casts: &[Cast], days: usize, workers: usize) -> Vec<Result<Played, String>> {
    let jobs: Vec<_> = seeds.iter().flat_map(|&seed| casts.iter().map(move |&cast| (seed, cast))).collect();
    each(&jobs, workers, |&(seed, cast)| play(m, seed, cast, &outside(&Luck::Addressed(seed), days), days))
}

/// Do every job, on so many workers, and give the results in the order of the jobs.
pub fn each<Job: Sync, Done: Send>(jobs: &[Job], workers: usize, work: impl Fn(&Job) -> Done + Sync) -> Vec<Done> {
    let next = AtomicUsize::new(0);
    let mut done = std::thread::scope(|scope| {
        let (next, work) = (&next, &work);
        let worker = move || {
            let mut mine = Vec::new();
            loop {
                let job = next.fetch_add(1, Ordering::Relaxed);
                let Some(what) = jobs.get(job) else { return mine };
                mine.push((job, work(what)));
            }
        };
        let workers: Vec<_> = (0..workers.max(1)).map(|_| scope.spawn(worker)).collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("a worker panicked")).collect::<Vec<_>>()
    });
    done.sort_by_key(|(job, _)| *job);
    done.into_iter().map(|(_, done)| done).collect()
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
