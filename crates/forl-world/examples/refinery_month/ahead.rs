//! The refinery as the players of `forl-baselines` know it, and their planner and ceiling with this month's words.
//!
//! What a player knows of a refinery are its tanks, its jetty, when ships are due, what an hour of each setting makes and what a worn catalyst costs.
//! The planner itself, the proof of the ceiling and the simple managers are a library (RC-59). Here stands only what is this refinery's and this game's.

use super::hours::{OPENS_AT, SULFUR_PPM, Setting, Works};
use super::managers::{Morning, Played};
use super::orders::{Gauge, Orders, Rest, Rule, When};
use super::plant::{
    Action, CRUDE, DAY_NS, DAYS, FIRST_HOURS, HEATED, LATE_HOURS, Outside, SHIP_HOURS, SHIPS,
    STOCKS, asked, jetty_fg, makes_fg, room_fg, wear_cents,
};
use forl_baselines::terms::{self, Books, Future, Makes, Move, Site, Terms};
use forl_baselines::{ceiling, planner};
use std::ops::{Deref, DerefMut};

pub use forl_baselines::ceiling::Bounded;
pub use forl_baselines::planner::{COLDER, HOTTER, Heat, Watch, finest};

const N: usize = STOCKS.len();
/// So little sulfur in the diesel means that the inlet is hotter than it need be.
const MUCH_LESS_PPM: i128 = 1700;
/// Months whose prices the planner has seen before the first one that is played.
const EARLIER: std::ops::Range<u64> = 900_000..900_020;

impl terms::Setting for Setting {
    const USUAL: Self = Self::USUAL;
    fn heated(self, kelvins: i8) -> Self {
        self.heated(kelvins)
    }
    fn inlet(self) -> i8 {
        self.inlet
    }
}

impl Site<N> for Works {
    type Setting = Setting;
    fn terms(&self) -> &Terms<N> {
        self.terms.get_or_init(|| told(self))
    }
    fn makes(&self, setting: Setting) -> Result<Makes<N>, String> {
        let hour = asked(self, setting).map_err(|why| why.to_string())?;
        let made = |stock| match stock {
            CRUDE => 0,
            _ => makes_fg(self, &hour, stock),
        };
        Ok(Makes {
            fg: std::array::from_fn(made),
            ppm: hour.sulfur_ppm,
        })
    }
    fn wear_cents(&self, inlet: i8) -> i64 {
        wear_cents(inlet)
    }
}

/// What every player of the month is told of this refinery.
fn told(works: &Works) -> Terms<N> {
    let usual = works.usual();
    let feed_fg = works.mass_fg(&usual.crude().inventory);
    let product = |stock, fg: u128| if stock == CRUDE { 0 } else { fg };
    Terms {
        names: std::array::from_fn(|stock| STOCKS[stock].name),
        usual_cents: usual_prices(),
        feed_fg,
        jetty_fg: std::array::from_fn(|stock| product(stock, jetty_fg(works, stock))),
        room_fg: std::array::from_fn(|stock| room_fg(works, stock)),
        room_hours: works.size.room,
        opening_fg: std::array::from_fn(|stock| match stock {
            CRUDE => u128::from(SHIP_HOURS) * feed_fg,
            _ => u128::from(FIRST_HOURS) * makes_fg(works, &usual, stock),
        }),
        ships: terms::Ships {
            hours: SHIP_HOURS,
            first: SHIPS[0],
            every: SHIPS[1],
            late_hours: LATE_HOURS,
        },
        treater: terms::Treater {
            allowed_ppm: SULFUR_PPM as i128,
            much_less_ppm: MUCH_LESS_PPM,
            most_kelvins: HEATED as i8,
            also_known_at: OPENS_AT,
        },
        left: drifts_back(),
    }
}

/// Cents for a ton in a middling month.
pub fn usual_prices() -> [i128; N] {
    std::array::from_fn(|stock| i128::from(STOCKS[stock].dollars) * 100)
}

/// How much of a price's distance from the usual one is left a day later, in thousandths, as twenty other months showed it.
fn drifts_back() -> i128 {
    let usual = usual_prices();
    let (mut both, mut first) = (0, 0);
    for month in EARLIER.map(|seed| Outside::new(seed, DAYS)) {
        for pair in month.prices.windows(2) {
            for stock in 0..N {
                let away = |day: usize| {
                    (i128::from(pair[day][stock]) - usual[stock]) * 100_000 / usual[stock]
                };
                both += away(0) * away(1);
                first += away(0) * away(0);
            }
        }
    }
    (1000 * both / first.max(1)).clamp(0, 1000)
}

/// The day and the hour of the month at which each ship lands.
pub fn ships(outside: &Outside) -> impl Iterator<Item = (usize, i64)> {
    let days = outside.prices.len() - 1;
    let lands = |(number, late): (usize, &i64)| (SHIPS[0] + SHIPS[1] * number) as i64 * 24 + late;
    let hours = outside.late.iter().enumerate().map(lands);
    hours
        .filter(move |hour| *hour < days as i64 * 24)
        .map(|hour| (hour as usize / 24, hour))
}

/// The month as only a cheat knows it. The morning after the last day brings prices too, and nobody sells at them.
fn future(outside: &Outside) -> Future<N> {
    Future {
        prices: outside.prices[..outside.prices.len() - 1].to_vec(),
        lands: ships(outside).map(|(day, _)| day).collect(),
    }
}

/// The moves of a player from the library as moves of this month.
pub fn moves(moves: Vec<Move<Setting>>) -> Vec<Action> {
    let one = |one| match one {
        Move::Run(setting) => Action::Run(setting),
        Move::Sell { stock, tons } => Action::Sell { stock, tons },
    };
    moves.into_iter().map(one).collect()
}

/// The planner of `forl-baselines` at this refinery.
pub struct Planner<'a>(planner::Planner<'a, Works, N>);

impl<'a> Deref for Planner<'a> {
    type Target = planner::Planner<'a, Works, N>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Planner<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<'a> Planner<'a> {
    /// A planner for a month of so many days, who has seen the prices of twenty other months.
    pub fn new(works: &'a Works, menu: &'a [Setting], days: usize) -> Self {
        Self(planner::Planner::new(works, menu, days))
    }

    /// The same planner, looking up only as often as this.
    pub fn watching(self, watch: Watch) -> Self {
        Self(self.0.watching(watch))
    }

    /// The same planner, minding the hydrotreater like this.
    pub fn minding(self, heat: Heat) -> Self {
        Self(self.0.minding(heat))
    }

    /// The same planner, which has tried the real catalyst before the month begins.
    pub fn told(self, works: &Works) -> Self {
        Self(self.0.told(works, works.opens))
    }

    /// The same planner, told every price and every ship of this month.
    pub fn knowing(self, outside: &Outside) -> Self {
        Self(self.0.knowing(&future(outside)))
    }

    pub fn acts(&mut self, seen: &Morning) -> Vec<Action> {
        moves(self.0.acts(seen))
    }

    /// A planner that is awake: what it does this morning, and the orders that it leaves until it looks again. `gone` is what this morning's orders have
    /// already sent over the jetty, fg.
    pub fn leaves(&mut self, seen: &Morning, gone: &[u128; N]) -> (Vec<Action>, Rest) {
        let (does, standing) = self.0.leaves(seen, gone);
        let mut orders = Orders::default();
        for order in standing {
            let when = When {
                gauge: match order.gauge {
                    planner::Gauge::Price => Gauge::Price,
                    planner::Gauge::Tank => Gauge::Tank,
                },
                stock: order.stock,
                at_least: true,
                number: order.at_least,
            };
            orders.rules[order.stock].push(Rule {
                tenths: order.tenths,
                when: vec![when],
            });
        }
        let rest = Rest {
            mornings: self.0.rests(),
            orders,
        };
        (moves(does), rest)
    }
}

/// The menu for a ceiling: the book's flows at the inlet that suits this refinery's catalyst, without those that it refuses there.
pub fn suited(book: &Works, works: &Works, menu: &[Setting]) -> Vec<Setting> {
    // The library asks for one hour after the other. Here they are made at the same time.
    let inlet = Planner::new(book, menu, DAYS).told(works).inlet();
    let suited: Vec<_> = menu.iter().map(|setting| setting.heated(inlet)).collect();
    works.prepare(&suited);
    ceiling::suited(book, works, works.opens, menu)
}

/// The most that a month had to give (`forl_baselines::ceiling`).
pub struct Ceiling<'a>(ceiling::Ceiling<'a, Works, N>);

impl<'a> Ceiling<'a> {
    pub fn new(works: &'a Works, menu: &'a [Setting], outside: &Outside) -> Result<Self, String> {
        ceiling::Ceiling::new(works, menu, future(outside)).map(Self)
    }

    /// The settings that a ceiling over this month counts with: the menu's and those that this manager ran.
    pub fn settings(&self, played: &Played) -> Vec<Setting> {
        self.0.settings(&books(played))
    }

    /// See `forl_baselines::ceiling::Ceiling::worths`.
    pub fn worths(&self) -> impl Iterator<Item = Vec<i128>> {
        self.0.worths()
    }

    /// The most that anyone could have earned in this month with the menu's settings and those that this manager ran.
    pub fn over(&self, played: &Played) -> Result<Bounded, String> {
        self.0.over(&books(played))
    }
}

/// What a played month's books say, day by day.
fn books(played: &Played) -> Books<Setting, N> {
    let day = |ns: i64| (ns / DAY_NS) as usize;
    let ran = played.ran.iter().map(|ran| terms::Ran {
        day: day(ran.from.0),
        setting: ran.setting,
        hours: ran.hours,
        of: ran.of,
    });
    let sold = played.sold.iter();
    let landed = played.landed.iter();
    Books {
        earned: played.earned(),
        opened_fg: played.opened,
        ran: ran.collect(),
        sold: sold
            .map(|sold| (day(sold.at.0), usize::from(sold.stock), sold.mass_fg))
            .collect(),
        landed: landed.map(|ship| (day(ship.0.0), ship.1)).collect(),
    }
}
