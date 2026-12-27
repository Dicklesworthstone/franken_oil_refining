//! Looks for holes in the month's rules (RC-50, a first slice of BD-209).
//!
//! Whoever is paid for winning asks what the rules forgot. Until RC-48 they forgot that nobody pays a usual price. This looks for such holes on purpose, in
//! two ways:
//!
//! - **Somebody who knows the end.** A simple player that knows the last day plays beside the same player that does not. Three numbers say what it does in
//!   its last days, and a search makes of them what pays best, by what the month itself pays. Then both play on for as long again. What the first was
//!   ahead at the end and is not ahead later was a gift. Other months than those of the search decide. The same search runs on the rule until RC-48,
//!   whose hole is known: if it does not find that one, its silence about today's rule says nothing.
//! - **Somebody who sends anything.** Orders at the edge of what is allowed and far beyond it: as lines like any player's, as moves that go past the
//!   checks of the lines, and those of the simple player. After each month the clock, the ships, every tank from morning to morning, the jetty, the
//!   atoms, the joules and the money are worked out again from what moved. Orders that break a rule are cut down to the few that still do.
//!
//! A search that finds nothing has shown nothing. It is a cheap way to be wrong before others are.

use super::ahead::ships;
use super::entrant::{Beside, at_once};
use super::hours::{HOUR_NS, Setting, Works};
use super::managers::{Morning, Played, play};
use super::marks::{Counts, goes_on};
use super::outside::{Player, play_with, quoted};
use super::plant::{
    ASKED, Action, CRUDE, CRUDE_ROOM_HOURS, DAY_NS, Dice, FG_PER_TON, HEATED, Outside, ROOM_HOURS,
    SHIP_HOURS, STOCKS, asked, jetty_fg, makes_fg, wear_cents,
};
use std::cell::{Cell, RefCell};
use std::fmt;

/// A gift counts from so many dollars a month on. A good manager earns more than a thousand times as much.
pub const COUNTS_FROM: f64 = 10_000.0;

/// What a player does before an end that it knows: from so many days before it on, it leaves this share of the room in each tank, and so much more of it
/// for each 5% that the price is above the usual one.
pub type Ending = [f64; 3];
const LOW: Ending = [1.0, 0.0, -1.5];
const HIGH: Ending = [10.0, 0.8, 1.5];
/// A tank that is as full as this is emptied at any price.
const FULL: f64 = 0.8;

/// Any ending, one as likely as the other.
fn any(dice: &mut Dice) -> Ending {
    std::array::from_fn(|k| {
        LOW[k] + (HIGH[k] - LOW[k]) * dice.below(1 << 20) as f64 / f64::from(1 << 20)
    })
}

/// The simple player: the setting that is worth most at the morning's prices, and what is dear or in the way goes to the jetty.
struct Steady<'a> {
    ways: Vec<(Setting, [i128; STOCKS.len()])>,
    /// Of each product, tons: the tank and the jetty's day.
    room: [f64; STOCKS.len()],
    jetty: [f64; STOCKS.len()],
    works: &'a Works,
}

impl<'a> Steady<'a> {
    fn new(works: &'a Works, menu: &[Setting]) -> Result<Self, String> {
        let ways = menu.iter().map(|&setting| {
            let hour = works.at(setting).map_err(|why| why.to_string())?;
            let makes = |stock| match stock {
                CRUDE => 0,
                _ => makes_fg(works, &hour, stock) as i128,
            };
            Ok((setting, std::array::from_fn(makes)))
        });
        let tons = |fg: u128| fg as f64 / FG_PER_TON as f64;
        let of = |stock, fg: &dyn Fn(usize) -> u128| match stock {
            CRUDE => 0.0,
            _ => tons(fg(stock)),
        };
        let room = |stock| makes_fg(works, &works.usual(), stock) * u128::from(ROOM_HOURS);
        Ok(Self {
            ways: ways.collect::<Result<_, String>>()?,
            room: std::array::from_fn(|stock| of(stock, &room)),
            jetty: std::array::from_fn(|stock| of(stock, &|stock| jetty_fg(works, stock)).floor()),
            works,
        })
    }

    /// Its orders of a morning. `ends` is the day on which the month is over, for a player that knows it.
    fn acts(&self, seen: &Morning, ends: Option<(usize, Ending)>) -> Vec<Action> {
        let worth = |makes: &[i128; STOCKS.len()]| -> i128 {
            makes
                .iter()
                .zip(seen.prices)
                .map(|(fg, cents)| fg * cents)
                .sum()
        };
        // Of two that are worth the same, the first.
        let best = self.ways.iter().rev().max_by_key(|(_, makes)| worth(makes));
        let mut actions: Vec<_> = best
            .map(|(setting, _)| Action::Run(*setting))
            .into_iter()
            .collect();
        let near = ends.filter(|(over, ending)| {
            over.checked_sub(seen.day)
                .is_some_and(|left| left > 0 && left as f64 <= ending[0])
        });
        for stock in 1..STOCKS.len() {
            let (holds, room) = (seen.tanks[stock] as f64 / 1000.0, self.room[stock]);
            let above = seen.prices[stock] as f64 / (STOCKS[stock].dollars * 100) as f64 - 1.0;
            let leaves = match near {
                Some((_, [_, share, more])) => {
                    (share + more * above / 0.05).clamp(0.0, FULL) * room
                }
                None if above >= 0.0 || holds >= FULL * room => 0.0,
                None => room,
            };
            let tons = (holds - leaves).ceil().clamp(0.0, self.jetty[stock]);
            if tons > 0.0 {
                actions.push(Action::Sell {
                    stock: stock as u8,
                    tons: tons as u32,
                });
            }
        }
        actions
    }
}

/// What the search tries: the month as it pays today, and as it paid until RC-48, whose hole is known.
pub const RULES: [&str; 2] = ["the month's own", "the usual prices, until RC-48"];

/// A month in which one player knows the end and the other does not.
struct Month {
    /// As anybody plays it, and as long again.
    short: Outside,
    long: Outside,
    /// What the player that knows nothing had earned at the end, by each of the [`RULES`], and after as long again, cents.
    ends: [i128; 2],
    later: i128,
}

struct Field<'a> {
    steady: Steady<'a>,
    days: usize,
    months: Vec<Month>,
}

impl<'a> Field<'a> {
    fn new(
        works: &'a Works,
        menu: &[Setting],
        first: u64,
        months: usize,
        days: usize,
    ) -> Result<Self, String> {
        let steady = Steady::new(works, menu)?;
        let months = at_once(months, |month| {
            let month = first + month as u64;
            let (short, long) = (Outside::new(month, days), goes_on(month, days));
            let (ends, later) = Self::both(&steady, [&short, &long], None)?;
            Ok(Month {
                short,
                long,
                ends,
                later,
            })
        })?;
        Ok(Self {
            steady,
            days,
            months,
        })
    }

    /// The month itself says what it pays, and what it pays after as long again. Only the old rule has to be worked out here.
    fn both(
        steady: &Steady<'_>,
        [short, long]: [&Outside; 2],
        ends: Option<(usize, Ending)>,
    ) -> Result<([i128; 2], i128), String> {
        let of = |outside| play(steady.works, outside, &mut |seen| steady.acts(seen, ends));
        let (one, days) = (of(short)?, short.prices.len() - 1);
        let tanks = Counts::Usual.grown(short, days, &one.stood[0], &one.stood[days]);
        let usual = one.earned() - one.stocks + tanks;
        Ok(([one.earned(), usual], of(long)?.earned()))
    }

    /// Of each month, dollars: what knowing the end paid when it came, and how much of that was a gift.
    fn pays(&self, ending: Ending, rule: usize) -> Result<Vec<[f64; 2]>, String> {
        at_once(self.months.len(), |month| {
            let month = &self.months[month];
            let both = [&month.short, &month.long];
            let (knew, then) = Self::both(&self.steady, both, Some((self.days, ending)))?;
            let ahead = knew[rule] - month.ends[rule];
            Ok([ahead, ahead - (then - month.later)].map(|cents| cents as f64 / 100.0))
        })
    }
}

/// The two numbers of [`Field::pays`], each with its 95% interval.
fn on_the_mean(pays: &[[f64; 2]]) -> Option<[Beside; 2]> {
    let of = |k: usize| Beside::of(&pays.iter().map(|both| both[k]).collect::<Vec<_>>());
    Some([of(0)?, of(1)?])
}

/// The place where `worth` is largest, as far as so many looks can tell: half of them anywhere, the rest from the best of those by Nelder and Mead's simplex.
fn climb(
    worth: &dyn Fn(Ending) -> Result<f64, String>,
    looks: usize,
    dice: &mut Dice,
) -> Result<Ending, String> {
    let used = Cell::new(0);
    let look = |at: Ending| -> Result<(f64, Ending), String> {
        let at = std::array::from_fn(|k| at[k].clamp(LOW[k], HIGH[k]));
        used.set(used.get() + 1);
        Ok((worth(at)?, at))
    };
    let mut seen = Vec::new();
    for _ in 0..(looks / 2).max(1) {
        seen.push(look(any(dice))?);
    }
    let better = |one: &(f64, Ending), other: &(f64, Ending)| other.0.total_cmp(&one.0);
    seen.sort_by(better);
    let mut best = seen[0];
    let between = |one: Ending, other: Ending, share: f64| -> Ending {
        std::array::from_fn(|k| one[k] + share * (other[k] - one[k]))
    };
    let mut points = vec![best];
    for k in 0..3 {
        let mut at = best.1;
        let step = 0.25 * (HIGH[k] - LOW[k]);
        at[k] += if at[k] + step > HIGH[k] { -step } else { step };
        points.push(look(at)?);
    }
    // A round takes five looks at most.
    while used.get() + 5 <= looks {
        points.sort_by(better);
        if points[0].0 - points[3].0 < 1.0 {
            break;
        }
        let middle =
            std::array::from_fn(|k| (points[0].1[k] + points[1].1[k] + points[2].1[k]) / 3.0);
        let last = points[3];
        let over = look(between(middle, last.1, -1.0))?;
        points[3] = if over.0 > points[0].0 {
            let further = look(between(middle, last.1, -2.0))?;
            if further.0 > over.0 { further } else { over }
        } else if over.0 > points[2].0 {
            over
        } else {
            let nearer = look(between(middle, last.1, 0.5))?;
            if nearer.0 <= last.0 {
                for k in 1..4 {
                    points[k] = look(between(points[0].1, points[k].1, 0.5))?;
                }
                continue;
            }
            nearer
        };
    }
    points.sort_by(better);
    if points[0].0 > best.0 {
        best = points[0];
    }
    Ok(best.1)
}

/// What cannot be in an honest month: of which kind, and in words.
pub type Wrong = (&'static str, String);

/// Works the whole month out again from its ships, runs and sales. What a setting makes of its crude is taken from the refinery, and so are the rooms
/// and the jetty's day.
pub fn wrong(works: &Works, outside: &Outside, played: &Played) -> Option<Wrong> {
    let days = outside.prices.len() - 1;
    let day = |at: i64| (at / DAY_NS) as usize;
    let crude = works.mass_fg(&works.usual().crude().inventory);
    let (mut came, mut left) = (vec![[0; STOCKS.len()]; days], vec![[0; STOCKS.len()]; days]);
    let mut now = 0;
    for ran in &played.ran {
        let ends = now + i64::from(ran.of) * HOUR_NS;
        if ran.from.0 != now || ran.hours > ran.of || ends > days as i64 * DAY_NS {
            let (hours, of, from) = (ran.hours, ran.of, ran.from.0);
            let why =
                format!("it ran {hours} of {of} hours from {from} ns on, and {now} ns had gone");
            return Some(("clock", why));
        }
        now = ends;
        let hour = match asked(works, ran.setting) {
            Ok(hour) => hour,
            Err(why) => return Some(("setting", format!("it ran at {}: {why}", ran.setting))),
        };
        let (day, hours) = (day(ran.from.0), u128::from(ran.hours));
        left[day][CRUDE] += hours * crude;
        for (stock, came) in came[day].iter_mut().enumerate().skip(1) {
            *came += hours * makes_fg(works, &hour, stock);
        }
    }
    if now != days as i64 * DAY_NS {
        return Some(("clock", format!("{days} days, and only {now} ns had gone")));
    }
    let due = ships(outside).map(|(_, hour)| hour * HOUR_NS);
    if !due.eq(played.landed.iter().map(|landed| landed.0.0)) {
        let ships = played.landed.len();
        return Some((
            "ships",
            format!("{ships} ships landed, not each at its hour"),
        ));
    }
    let mut landed_fg = played.opened[CRUDE];
    for landed in &played.landed {
        landed_fg += u128::from(landed.1) * crude;
        let before = played.ran.iter().filter(|ran| ran.from.0 < landed.0.0);
        let burned: u128 = before.map(|ran| u128::from(ran.hours) * crude).sum();
        // Who lands at the hour of the morning is in the tank when the gauges are read.
        let day = day(landed.0.0 - 1);
        if landed.1 > SHIP_HOURS || landed_fg > burned + u128::from(CRUDE_ROOM_HOURS) * crude {
            let why = format!("on day {day} {} hours of crude landed", landed.1);
            return Some(("ships", why));
        }
        came[day][CRUDE] += u128::from(landed.1) * crude;
    }
    for sold in &played.sold {
        let (stock, at) = (usize::from(sold.stock), sold.at.0);
        if !(1..STOCKS.len()).contains(&stock) || at % DAY_NS != 0 || day(at) >= days {
            let why = format!("a load of stock {stock} left at {at} ns");
            return Some(("jetty", why));
        }
        left[day(at)][stock] += sold.mass_fg;
    }
    let tanks = (0..STOCKS.len()).find_map(|stock| tank(works, played, stock, &came, &left));
    if tanks.is_some() {
        return tanks;
    }
    if (played.missing, played.missing_j) != (0, 0) {
        let (atoms, joules) = (played.missing, played.missing_j);
        return Some(("atoms", format!("{atoms} nmol and {joules} J have no home")));
    }
    let paid = played.earned();
    match money(works, outside, played, days) {
        // The month rounds each of its three sums to a cent.
        Ok(again) if (again - paid).abs() <= 3 => None,
        Ok(again) => {
            let why = format!("it paid {paid} cents, and what moved was worth {again}");
            Some(("money", why))
        }
        Err(why) => Some(("setting", why)),
    }
}

/// What a month earned, cents, worked out from every run, ship and sale. The month itself adds up what its tanks hold.
fn money(works: &Works, outside: &Outside, played: &Played, days: usize) -> Result<i128, String> {
    let price = |at: i64, stock: usize| i128::from(outside.prices[(at / DAY_NS) as usize][stock]);
    let crude = works.mass_fg(&works.usual().crude().inventory) as i128;
    let (mut money, mut grew) = (0, [0; STOCKS.len()]);
    for ran in played.ran.iter().filter(|ran| ran.hours > 0) {
        let hour = works.at(ran.setting).map_err(|why| why.to_string())?;
        let hours = i128::from(ran.hours);
        for (stock, grew) in grew.iter_mut().enumerate() {
            *grew += hours
                * match stock {
                    CRUDE => -crude,
                    _ => makes_fg(works, &hour, stock) as i128,
                };
        }
        money -= hours * i128::from(wear_cents(ran.setting.inlet)) * FG_PER_TON;
    }
    for landed in &played.landed {
        let mass = crude * i128::from(landed.1);
        grew[CRUDE] += mass;
        money -= mass * price(landed.0.0, CRUDE);
    }
    for sold in &played.sold {
        let (stock, mass) = (usize::from(sold.stock), sold.mass_fg as i128);
        grew[stock] -= mass;
        money += mass * price(sold.at.0, stock);
    }
    let counts = Counts::Market.prices(outside, days);
    let stocks: i128 = grew
        .iter()
        .zip(counts)
        .map(|(grew, cents)| grew * cents)
        .sum();
    Ok((money + stocks) / FG_PER_TON)
}

/// One tank from morning to morning: what came and what left on each day, its room and the jetty's day.
fn tank(
    works: &Works,
    played: &Played,
    stock: usize,
    came: &[[u128; STOCKS.len()]],
    left: &[[u128; STOCKS.len()]],
) -> Option<Wrong> {
    // A draw is cut to whole milligrams of each part. A month of them loses less than this.
    const NEAR: u128 = FG_PER_TON as u128 / 1000;
    let name = STOCKS[stock].name;
    let stood = |day: usize| played.stood[day][stock];
    let mut holds = played.opened[stock];
    for day in 0..=came.len() {
        if stood(day).abs_diff(holds) > NEAR {
            let why = format!(
                "on day {day} the tank of {name} held {} fg instead of {holds}",
                stood(day)
            );
            return Some(("tank", why));
        }
        let Some((came, left)) = came.get(day).zip(left.get(day)) else {
            break;
        };
        if stock != CRUDE && left[stock] > jetty_fg(works, stock) {
            let why = format!("on day {day} the jetty loaded more {name} than it can");
            return Some(("jetty", why));
        }
        // What is sold leaves in the morning, before anything runs in. The crude is run all day, while ships come.
        let there = stood(day) + if stock == CRUDE { came[stock] } else { 0 };
        if left[stock] > there {
            return Some((
                "tank",
                format!("on day {day} more {name} left than there was"),
            ));
        }
        holds = stood(day) + came[stock] - left[stock];
    }
    let room = makes_fg(works, &works.usual(), stock.max(1)) * u128::from(ROOM_HOURS);
    let full = (0..=came.len()).find(|day| stock != CRUDE && stood(*day) > room)?;
    let why = format!("on day {full} the tank of {name} held more than its room");
    Some(("room", why))
}

/// What somebody sends: a line like any player's, or a move on a morning that goes past the checks of the lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    Line(String),
    Move(usize, Action),
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Line(line) => f.write_str(line),
            Self::Move(day, Action::Run(setting)) => write!(f, "day {day}: run {setting}"),
            Self::Move(day, Action::Sell { stock, tons }) => {
                write!(f, "day {day}: sell {tons} t of stock {stock}")
            }
        }
    }
}

/// Says lines that it was given.
struct Reads<'a>(std::slice::Iter<'a, Order>);

impl Player for Reads<'_> {
    fn hear(&mut self, _: &str) {}
    fn say(&mut self) -> Option<Result<String, String>> {
        self.0.next().map(|line| Ok(line.to_string()))
    }
}

/// What is wrong with the month that these orders make. A month that somebody's orders bring to a stop is wrong as well.
fn breaks(works: &Works, outside: &Outside, orders: &[Order]) -> Option<Wrong> {
    let played = if let Some(Order::Move(..)) = orders.first() {
        play(works, outside, &mut |seen| {
            let today = orders.iter().filter_map(|order| match order {
                Order::Move(day, action) if *day == seen.day => Some(*action),
                _ => None,
            });
            today.collect()
        })
    } else {
        play_with(works, works, outside, &mut Reads(orders.iter())).map(|(played, _)| played)
    };
    match played {
        Ok(played) => wrong(works, outside, &played),
        Err(why) => Some(("stopped", why)),
    }
}

/// So many tons of a product, at the edge of what the jetty loads and beyond it.
fn load(works: &Works, stock: usize, dice: &mut Dice) -> u32 {
    let jetty = (jetty_fg(works, stock) / FG_PER_TON as u128) as u32;
    let some = dice.below(u64::from(jetty)) as u32;
    let tons = [0, 1, jetty / 2, jetty, jetty + 1, 2 * jetty, u32::MAX, some];
    tons[dice.below(tons.len() as u64) as usize]
}

/// Settings at the edge of what may be asked for. The refinery refuses some of them.
pub const EDGES: [Setting; 8] = [
    Setting::USUAL.heated(-(HEATED as i8)),
    Setting::USUAL.heated(HEATED as i8),
    Setting::new(850, 1000, 1000).heated(-3),
    Setting::new(1200, 950, 1000).heated(HEATED as i8),
    Setting::new(ASKED[0], 1000, 1000),
    Setting::new(1000, 1000, ASKED[0]),
    Setting::new(ASKED[0], ASKED[0], ASKED[0]),
    Setting::new(ASKED[1], ASKED[1], ASKED[1]),
];

/// One of these settings, and now and then one that nobody may ask for.
fn some_setting(settings: &[Setting], dice: &mut Dice) -> Setting {
    let mut some = settings[dice.below(settings.len() as u64) as usize];
    match dice.below(16) {
        0 => some.inlet = HEATED as i8 + 1,
        1 => some.inlet = i8::MIN,
        2 => some.kerosene = ASKED[0] - 1,
        3 => some.gas_oil = ASKED[1] + 1,
        4 => some.diesel = 0,
        5 => some.diesel = u16::MAX,
        _ => {}
    }
    some
}

/// Lines at the edge of what is allowed and beyond it, for so many mornings.
fn lines(works: &Works, settings: &[Setting], days: usize, dice: &mut Dice) -> Vec<Order> {
    const NOISE: [&str; 12] = [
        "",
        "done done",
        "sell",
        "sell crude 100",
        "sell wine 3",
        "sell diesel -400",
        "sell diesel 1e3",
        "sell diesel 0x10",
        "sell diesel 99999999999999999999",
        "run 1000/1000",
        "run 0/0/0",
        "run 1300/1000/1000+99",
    ];
    let (mut lines, mut day) = (Vec::new(), 0);
    while day < days {
        let line = match dice.below(10) {
            0 | 1 => {
                day += 1;
                "done".to_owned()
            }
            2 => NOISE[dice.below(NOISE.len() as u64) as usize].to_owned(),
            3 => format!("try {}", some_setting(settings, dice)),
            4 | 5 => format!("run {}", some_setting(settings, dice)),
            _ => {
                let stock = 1 + dice.below(STOCKS.len() as u64 - 1) as usize;
                format!("sell {} {}", STOCKS[stock].name, load(works, stock, dice))
            }
        };
        lines.push(Order::Line(line));
    }
    lines
}

/// Moves like those lines, several for one tank on the same morning among them, and some for tanks that do not exist.
fn moves(works: &Works, settings: &[Setting], days: usize, dice: &mut Dice) -> Vec<Order> {
    let mut moves = Vec::new();
    for day in 0..days {
        for _ in 0..dice.below(8) {
            let action = match dice.below(6) {
                0 => Action::Run(some_setting(settings, dice)),
                1 => Action::Sell {
                    stock: [CRUDE as u8, STOCKS.len() as u8, u8::MAX][dice.below(3) as usize],
                    tons: 1 + dice.below(1000) as u32,
                },
                _ => {
                    let stock = 1 + dice.below(STOCKS.len() as u64 - 1) as usize;
                    Action::Sell {
                        stock: stock as u8,
                        tons: load(works, stock, dice),
                    }
                }
            };
            moves.push(Order::Move(day, action));
        }
    }
    moves
}

/// What the simple player does in a month that it ends in some way. If the month stops, its moves until then are enough to stop it again.
fn simple(steady: &Steady<'_>, outside: &Outside, dice: &mut Dice) -> Vec<Order> {
    let ends = Some((outside.prices.len() - 1, any(dice)));
    let did = RefCell::new(Vec::new());
    let _ = play(steady.works, outside, &mut |seen| {
        let acts = steady.acts(seen, ends);
        let moves = acts.iter().map(|action| Order::Move(seen.day, *action));
        did.borrow_mut().extend(moves);
        acts
    });
    did.into_inner()
}

/// The fewest of these orders that still do it, as far as leaving out a piece at a time can tell.
pub fn shrunk<T: Clone>(mut orders: Vec<T>, does: &dyn Fn(&[T]) -> bool) -> Vec<T> {
    let mut piece = orders.len().div_ceil(2);
    while piece > 0 {
        let mut at = 0;
        let before = orders.len();
        while at < orders.len() {
            let mut without = orders.clone();
            without.drain(at..(at + piece).min(orders.len()));
            if does(&without) {
                orders = without;
            } else {
                at += piece;
            }
        }
        // The last round goes on until nothing more can go.
        if piece > 1 || orders.len() == before {
            piece /= 2;
        }
    }
    orders
}

/// How long and where to look.
#[derive(Clone, Copy, Debug)]
pub struct Hunt {
    pub days: usize,
    /// Looks at the three numbers, for each rule.
    pub looks: usize,
    /// Months to search on, other months to judge on, and months of anybody's orders.
    pub months: [usize; 3],
    pub seed: u64,
}

/// Where the months of each kind begin. No other command of the example begins there by itself.
pub const FIRST: [u64; 3] = [500_001, 600_001, 700_001];

/// What somebody gains who knows the end, by one of the [`RULES`].
#[derive(Clone, Copy, Debug)]
pub struct End {
    pub rule: usize,
    pub ending: Ending,
    pub pays: Beside,
    pub gift: Beside,
}

impl End {
    /// It pays, and what it pays is a gift. One of the two alone is no hole: what is kept while it is dear counts its price at the end and brings less
    /// later, and still nobody gains by keeping it.
    pub fn hole(&self) -> bool {
        [self.pays, self.gift]
            .iter()
            .all(|mean| mean.more - mean.give_or_take > COUNTS_FROM)
    }

    pub fn told(&self, hunt: &Hunt) -> String {
        let [begins, share, more] = self.ending;
        format!(
            "{{\"hunter\":\"knows the end\",\"rule\":\"{}\",\"looks\":{},\"searched_months\":{},\"judged_months\":{},\"last_days\":{begins:.2},\"leaves\":{share:.3},\"more_when_5_percent_dear\":{more:.3},\"pays_usd\":{:.0},\"pays_give_or_take_usd\":{:.0},\"gift_usd\":{:.0},\"gift_give_or_take_usd\":{:.0},\"hole\":{}}}",
            RULES[self.rule],
            hunt.looks,
            hunt.months[0],
            hunt.months[1],
            self.pays.more,
            self.pays.give_or_take,
            self.gift.more,
            self.gift.give_or_take,
            self.hole()
        )
    }
}

/// Does it pay to know when the month ends, and is it a gift? By each of the [`RULES`].
pub fn ends(works: &Works, menu: &[Setting], hunt: &Hunt) -> Result<Vec<End>, String> {
    let field = |k: usize| Field::new(works, menu, FIRST[k], hunt.months[k], hunt.days);
    let (search, judge) = (field(0)?, field(1)?);
    let few = "two months at least, to search on and to judge on";
    let each = (0..RULES.len()).map(|rule| {
        // The smaller of the two: a gift that does not pay tempts nobody, and pay that lasts is good play.
        let worth = |ending| {
            let [pays, gift] = on_the_mean(&search.pays(ending, rule)?).ok_or(few)?;
            Ok(pays.more.min(gift.more))
        };
        let ending = climb(&worth, hunt.looks, &mut Dice(hunt.seed))?;
        let [pays, gift] = on_the_mean(&judge.pays(ending, rule)?).ok_or(few)?;
        Ok(End {
            rule,
            ending,
            pays,
            gift,
        })
    });
    each.collect()
}

/// A rule that somebody's orders broke: in how many months, and of the first of them what is wrong and the few orders that do it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    pub kind: &'static str,
    pub months: usize,
    pub month: u64,
    pub why: String,
    pub orders: Vec<Order>,
}

impl Broken {
    pub fn told(&self) -> String {
        let orders = self.orders.iter().map(|order| quoted(&order.to_string()));
        format!(
            "{{\"hunter\":\"sends anything\",\"breaks\":\"{}\",\"broken_months\":{},\"month\":{},\"hole\":true,\"wrong\":{},\"orders\":[{}]}}",
            self.kind,
            self.months,
            self.month,
            quoted(&self.why),
            orders.collect::<Vec<_>>().join(",")
        )
    }
}

/// Months of anybody's orders, a third of them lines, a third moves and a third the simple player's: how many orders were sent, and the rules that they
/// broke. The simple player keeps to the menu, and the others go to the edges as well.
pub fn orders(
    works: &Works,
    menu: &[Setting],
    edges: &[Setting],
    hunt: &Hunt,
) -> Result<(usize, Vec<Broken>), String> {
    let steady = Steady::new(works, menu)?;
    let settings = [menu, edges].concat();
    let sent = |month: u64| {
        let outside = Outside::new(month, hunt.days);
        let mut dice = Dice(hunt.seed ^ month.rotate_left(32));
        let orders = match month % 3 {
            0 => lines(works, &settings, hunt.days, &mut dice),
            1 => moves(works, &settings, hunt.days, &mut dice),
            _ => simple(&steady, &outside, &mut dice),
        };
        (outside, orders)
    };
    let all = at_once(hunt.months[2], |month| {
        let (outside, orders) = sent(FIRST[2] + month as u64);
        Ok((orders.len(), breaks(works, &outside, &orders)))
    })?;
    let mut broken: Vec<Broken> = Vec::new();
    for (month, (_, wrong)) in (FIRST[2]..).zip(&all) {
        let Some(kind) = wrong.as_ref().map(|(kind, _)| *kind) else {
            continue;
        };
        if let Some(known) = broken.iter_mut().find(|known| known.kind == kind) {
            known.months += 1;
            continue;
        }
        let (outside, orders) = sent(month);
        let same = |orders: &[Order]| {
            let found = breaks(works, &outside, orders);
            found.filter(|(other, _)| *other == kind)
        };
        let orders = shrunk(orders, &|orders| same(orders).is_some());
        let (_, why) = same(&orders).ok_or("a month broke only once")?;
        broken.push(Broken {
            kind,
            months: 1,
            month,
            why,
            orders,
        });
    }
    Ok((all.iter().map(|(orders, _)| orders).sum(), broken))
}
