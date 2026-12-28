//! The refinery's month as a linear problem: a planner for the days ahead, and the most that a month had to give (RC-35).
//!
//! A day has two steps. In the morning the jetty loads what the tanks hold. Through the day the refinery runs, and a ship may land. Amounts are
//! kilograms, and an hour of crude is rounded up to whole ones. Money is thousandths of a cent, so the price of a kilogram is that of a ton in cents.
//!
//! **The planner** solves the next days exactly every morning (`forl_opt::horizon`) and does what the plan says for today. It knows what a player
//! knows: the tanks, today's prices, when ships are due. How fast a price drifts back to its usual one it has learned from other months.
//!
//! **The ceiling** knows every price and every ship. It is a proof, not an estimate: every month that can be played with the given settings is a
//! point of its problem, and `forl_opt::check` adds up multipliers that let no point earn more. The month that was played goes through the
//! same check, row by row, in exact fractions. Where the multipliers come from does not matter: bad ones make the ceiling loose, never wrong.
//!
//! **The heat.** A catalyst that is more or less active than the book's leaves as much sulfur as the book's does some kelvins hotter or colder. So one
//! number, those kelvins, is all that there is to learn, and one reading of the lab tells it: refiners follow the age of a catalyst in the same way. The
//! planner keeps the book's menu and its yields and shifts the inlet until the real catalyst does what the book's does at the usual inlet.
//!
//! The same planner with every price and ship in its hand is no player. It shows how much of the way to the ceiling is only what nobody can know.

use super::hours::{OPENS_AT, SULFUR_PPM, Setting, Works};
use super::managers::{Manager, Morning, Played};
use super::orders::{Gauge, Orders, Rest, Rule, When};
use super::plant::{
    Action, CRUDE, DAY_NS, DAYS, FG_PER_TON, FIRST_HOURS, HEATED, LATE_HOURS, Outside, SHIP_HOURS,
    SHIPS, STOCKS, jetty_fg, kilograms, makes_fg, room_fg, wear_cents,
};
use forl_flowsheet::network::Digest32;
use forl_opt::check::{Certificate, check};
use forl_opt::horizon::Among;
use forl_plan::Q;
use forl_plan::horizon::{Activity, Day, Horizon, Offer, Stock, Yield, Yields};
use std::collections::BTreeMap;

const FG_IN_A_KG: i128 = 1_000_000_000_000_000_000;
/// After the tanks: the crude that the refinery could have taken while it stood. Only so much can find no room when a ship comes.
const STOOD: usize = STOCKS.len();
/// Yields are rounded up to a millionth of the crude, so the problem makes at least what the refinery makes.
const GRID: i128 = 1_000_000;
/// Days that the planner looks ahead.
const LOOK: usize = 10;
/// Steps in one block of the ceiling. A plan across the cut between two blocks is as long as the planner's.
const BLOCK: usize = LOOK;
const PIVOTS: u64 = 20_000;
/// A longer list of settings than this comes into the solver's table one setting at a time, where it pays.
const TABLE: usize = 16;
/// The months from which the planner learned how prices move. Nobody plays them.
const EARLIER: std::ops::Range<u64> = 900_000..900_020;

/// The solver for a list of settings, by their places in it. A horizon's first activities are the runs.
fn among(runs: &[usize]) -> Among<'_> {
    let choices = if runs.len() > TABLE { runs } else { &[] };
    Among {
        choices,
        pivots: PIVOTS,
    }
}

/// The plan knows yields to a thousandth of the crude, and a long list has settings that lie closer together. Of those that make as much of every
/// stock as `like`, to such a step, this is the one whose hour is worth most by what it really makes. `makes` has a row for each setting and `worth`
/// a price for each stock, crude first. Among equals it is `like`, or the first.
pub fn finest(makes: &[Vec<i128>], crude: i128, like: usize, worth: &[i128]) -> usize {
    let near = |k: &usize| {
        let apart = makes[*k].iter().zip(&makes[like]);
        apart
            .map(|(a, b)| (a - b).abs())
            .all(|apart| 1000 * apart <= crude)
    };
    let brings = |k: usize| -> i128 {
        let made = makes[k].iter().zip(&worth[1..]);
        made.map(|(made, worth)| made * worth).sum()
    };
    let better = (0..makes.len()).filter(near);
    better.fold(like, |best, k| match brings(k) > brings(best) {
        true => k,
        false => best,
    })
}

fn up_to_a_kg(fg: u128) -> i128 {
    i128::try_from(fg.div_ceil(FG_IN_A_KG as u128)).expect("tanks are not that large")
}

/// One day as the problem sees it.
#[derive(Clone, Debug)]
struct Ahead {
    /// Cents for a ton.
    prices: [i128; STOCKS.len()],
    /// Hours of crude that land.
    ship: u32,
}

/// The parts of the problem that every day shares.
struct Plant<'a> {
    works: &'a Works,
    settings: &'a [Setting],
    /// Kilograms of crude in an hour.
    hour: i128,
}

impl<'a> Plant<'a> {
    fn new(works: &'a Works, settings: &'a [Setting]) -> Self {
        let hour = up_to_a_kg(works.mass_fg(&works.usual().crude().inventory));
        Self {
            works,
            settings,
            hour,
        }
    }

    /// What an hour of each setting makes of every stock but crude, fg.
    fn makes(&self) -> Result<Vec<Vec<i128>>, String> {
        let row = |setting: &Setting| {
            let hour = self.works.at(*setting).map_err(|why| why.to_string())?;
            let stocks = 1..STOCKS.len();
            Ok(stocks
                .map(|stock| makes_fg(self.works, &hour, stock) as i128)
                .collect())
        };
        self.settings.iter().map(row).collect()
    }

    /// The columns of a step: a run under each setting, a sale of each product, standing still, and crude that stays on its ship.
    fn activities(&self) -> Result<Vec<Activity>, String> {
        let one = |name: String, feed| Activity {
            name,
            feed,
            besides: vec![],
            lead: 0,
            loads: vec![],
            yields: vec![],
        };
        let run = |setting: &Setting| {
            let hour = self.works.at(*setting).map_err(|why| why.to_string())?;
            let mut lost = GRID;
            let mut yields = Vec::new();
            for stock in 1..STOCKS.len() {
                let made = makes_fg(self.works, &hour, stock) as i128;
                let share = -(-made * GRID).div_euclid(self.hour * FG_IN_A_KG);
                lost -= share;
                let share = Q::new(share, GRID).map_err(|why| format!("{why:?}"))?;
                yields.push(Yield::exact(stock, share));
            }
            let lost = Q::new(lost, GRID).map_err(|why| format!("{why:?}"))?;
            yields.push(Yield {
                stock: None,
                ..Yield::exact(0, lost)
            });
            let name = format!("run-{setting}").replace('/', "-");
            Ok(Activity {
                loads: vec![(0, Q::ONE)],
                yields,
                ..one(name, Some(CRUDE))
            })
        };
        let mut all = self
            .settings
            .iter()
            .map(run)
            .collect::<Result<Vec<_>, String>>()?;
        all.extend((1..STOCKS.len()).map(|k| one(format!("sell-{}", STOCKS[k].name), Some(k))));
        all.push(Activity {
            loads: vec![(0, Q::ONE)],
            yields: vec![Yield::exact(STOOD, Q::ONE)],
            ..one("stand".into(), None)
        });
        all.push(Activity {
            besides: vec![(STOOD, Q::ONE)],
            ..one("leave-on-the-ship".into(), Some(CRUDE))
        });
        Ok(all)
    }

    /// `room` is what each tank may hold at most, `opening` what it holds now, and `last` what a stock is worth after the last day.
    fn horizon(
        &self,
        days: &[Ahead],
        opening: [i128; STOCKS.len()],
        room: [i128; STOCKS.len()],
        stood: i128,
        last: [i128; STOCKS.len()],
    ) -> Result<Horizon, String> {
        let whole_day = 24 * self.hour;
        let worth = |prices: [i128; STOCKS.len()]| [&prices[..], &[0]].concat();
        let closed = Offer {
            maximum: Some(0),
            profit: 0,
        };
        let step = |day: &Ahead, loads: bool| {
            let ship = i128::from(day.ship) * self.hour;
            let open = |maximum, profit| Offer {
                maximum: Some(maximum),
                profit,
            };
            let mut offers = Vec::new();
            for setting in self.settings {
                // Rounded in the manager's favour, like all of this.
                let wear = (1000 * i128::from(wear_cents(setting.inlet))).div_euclid(self.hour);
                offers.push(if loads {
                    closed
                } else {
                    open(whole_day, -wear)
                });
            }
            for (stock, &price) in day.prices.iter().enumerate().skip(1) {
                let most = up_to_a_kg(jetty_fg(self.works, stock));
                offers.push(if loads { open(most, price) } else { closed });
            }
            if loads {
                offers.extend([closed, closed]);
            } else {
                offers.extend([open(whole_day, 0), open(ship, day.prices[CRUDE])]);
            }
            Day {
                limits: vec![if loads { 0 } else { whole_day }],
                arrivals: if loads || ship == 0 {
                    vec![]
                } else {
                    vec![(CRUDE, ship)]
                },
                offers,
                marks: worth(day.prices),
            }
        };
        let tanks = STOCKS.iter().zip(room).map(|(stock, room)| Stock {
            name: stock.name.into(),
            minimum: 0,
            maximum: room,
        });
        let idle = Stock {
            name: "stood".into(),
            minimum: 0,
            maximum: stood + days.len() as i128 * whole_day,
        };
        Ok(Horizon {
            context: Digest32::of("forl.refinery-month.ahead.v1", &[]),
            units: vec!["refinery".into()],
            stocks: tanks.chain([idle]).collect(),
            activities: self.activities()?,
            days: days
                .iter()
                .flat_map(|day| [step(day, true), step(day, false)])
                .collect(),
            opening: [&opening[..], &[stood]].concat(),
            closing: worth(last),
            overnight: false,
        })
    }

    /// Kilograms that a tank has room for, rounded up.
    fn room(&self, stock: usize) -> i128 {
        match stock {
            CRUDE => i128::from(self.works.size.room[CRUDE]) * self.hour,
            _ => up_to_a_kg(room_fg(self.works, stock)),
        }
    }
}

/// Cents for a ton in a middling month.
pub fn usual_prices() -> [i128; STOCKS.len()] {
    std::array::from_fn(|stock| i128::from(STOCKS[stock].dollars) * 100)
}

// ---------------------------------------------------------------------------------------------------------------------------
// The planner
// ---------------------------------------------------------------------------------------------------------------------------

/// How a planner minds the hydrotreater.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heat {
    /// It keeps the usual inlet.
    Book,
    /// Much hotter after a diesel with too much sulfur, and a little colder after one with much less than allowed. After a refusal it stays as it is
    /// if the lab likes that, and else it goes a little colder.
    Steps,
    /// As many kelvins as the lab's number says.
    Fits,
}
/// The steps of [`Heat::Steps`], K, and how little sulfur makes it go back. The way up is as long as the window is wide between a diesel with too much
/// sulfur and a refusal under the usual flows (`evidence/RC-37/result.md`), so one step is enough.
pub const HOTTER: i8 = 9;
pub const COLDER: i8 = 3;
const MUCH_LESS_PPM: i128 = 1700;

/// When a planner looks up. In between it does what its last plan said for the day. It also looks up after a refusal and where a plan ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Watch {
    /// So many mornings after its last look at the latest,
    pub every: usize,
    /// sooner if a price is further from what the plan expected than so many thousandths of that,
    pub price: Option<i128>,
    /// and sooner if a ship has come before or after the day that the plan took it to come.
    pub ships: bool,
}

impl Watch {
    pub const DAILY: Self = Self {
        every: 1,
        price: None,
        ships: false,
    };
}

/// What a plan says of one of its days.
struct Later {
    /// The morning's prices as it expects them, cents for a ton.
    prices: [i128; STOCKS.len()],
    /// The ships that have come by then.
    came: usize,
    actions: Vec<Action>,
    /// What a ton of each stock is worth to it if it stays in its tank this morning, cents.
    worth: Vec<i128>,
}

pub struct Planner<'a> {
    works: &'a Works,
    menu: &'a [Setting],
    days: usize,
    heat: Heat,
    watch: Watch,
    /// The morning of the last plan and what it said, from that morning on.
    plan: (usize, Vec<Later>),
    /// Today's inlet over the usual one, K.
    inlet: i8,
    /// What it asked for last, and all that the refinery has refused. It does not ask twice.
    asked: Option<Setting>,
    barred: Vec<Setting>,
    /// How much of a price's distance from the usual one is left a day later, in thousandths.
    left: i128,
    /// Ships that have come, and the crude that the tank held yesterday, kg.
    came: usize,
    before: Option<i128>,
    /// Every day of the month as it will be, if this planner cheats.
    knows: Option<Vec<Ahead>>,
    /// Mornings without a plan. It sold like the usual manager then.
    pub unplanned: usize,
    /// Mornings on which it made a plan or tried to.
    pub looked: usize,
}

impl<'a> Planner<'a> {
    /// A planner for a month of so many days, who has seen the prices of twenty other months.
    pub fn new(works: &'a Works, menu: &'a [Setting], days: usize) -> Self {
        let usual = usual_prices();
        let (mut both, mut first) = (0, 0);
        for month in EARLIER.map(|seed| Outside::new(seed, DAYS)) {
            for pair in month.prices.windows(2) {
                for stock in 0..STOCKS.len() {
                    let away = |day: usize| {
                        (i128::from(pair[day][stock]) - usual[stock]) * 100_000 / usual[stock]
                    };
                    both += away(0) * away(1);
                    first += away(0) * away(0);
                }
            }
        }
        Self {
            works,
            menu,
            days,
            heat: Heat::Book,
            watch: Watch::DAILY,
            plan: (0, Vec::new()),
            inlet: 0,
            asked: None,
            barred: Vec::new(),
            left: (1000 * both / first.max(1)).clamp(0, 1000),
            came: 0,
            before: None,
            knows: None,
            unplanned: 0,
            looked: 0,
        }
    }

    /// The same planner, looking up only as often as this.
    pub fn watching(self, watch: Watch) -> Self {
        Self { watch, ..self }
    }

    /// The same planner, minding the hydrotreater like this.
    pub fn minding(self, heat: Heat) -> Self {
        Self { heat, ..self }
    }

    /// The same planner, which has tried the real catalyst before the month begins: first as the month opens, then where that pointed to.
    pub fn told(mut self, works: &Works) -> Self {
        // With the book's own catalyst there is nothing to try.
        if works.opens == Setting::USUAL {
            return self;
        }
        self.heat = Heat::Fits;
        let mut tried = works.opens;
        for _ in 0..2 {
            let hour = works.at(tried).ok();
            let fits = hour.and_then(|hour| self.fits(tried, hour.sulfur_ppm));
            self.inlet = fits.unwrap_or(self.inlet);
            tried = Setting::USUAL.heated(self.inlet);
        }
        self
    }

    /// Today's inlet over the usual one, K.
    pub fn inlet(&self) -> i8 {
        self.inlet
    }

    /// The inlet at which the real catalyst leaves what the book's leaves at the usual one, after `set` left `ppm`.
    fn fits(&self, set: Setting, ppm: f64) -> Option<i8> {
        let book = |setting| self.works.at(setting).map(|hour| hour.sulfur_ppm).ok();
        let usual = book(Setting::USUAL)?;
        // In the logarithm the sulfur falls almost evenly with the heat.
        let each_kelvin =
            (book(Setting::USUAL.heated(OPENS_AT))? / usual).ln() / f64::from(-OPENS_AT);
        let too_cold = (ppm / book(set.heated(0))?).ln() / each_kelvin;
        let most = f64::from(HEATED);
        Some((f64::from(set.inlet) + too_cold).round().clamp(-most, most) as i8)
    }

    /// Before the first number of the lab the book is all that it has.
    fn minds(&mut self, seen: &Morning) {
        let Some(ppm) = seen.sulfur else { return };
        let most = HEATED as i8;
        match self.heat {
            Heat::Book => {}
            // Refused, and what still runs is no good either: colder than both.
            Heat::Steps
                if !seen.refused.is_empty()
                    && seen.set.inlet != self.inlet
                    && !(MUCH_LESS_PPM..=SULFUR_PPM as i128).contains(&ppm) =>
            {
                self.inlet = (self.inlet.min(seen.set.inlet) - COLDER).max(-most);
            }
            Heat::Steps if ppm > SULFUR_PPM as i128 => {
                self.inlet = (seen.set.inlet + HOTTER).min(most);
            }
            Heat::Steps if ppm < MUCH_LESS_PPM => {
                self.inlet = (seen.set.inlet - COLDER).max(-most);
            }
            Heat::Steps => self.inlet = seen.set.inlet,
            Heat::Fits => {
                self.inlet = self.fits(seen.set, ppm as f64).unwrap_or(self.inlet);
            }
        }
    }

    /// The same planner, told every price and every ship of this month.
    pub fn knowing(self, outside: &Outside) -> Self {
        Self {
            knows: Some(known(outside)),
            ..self
        }
    }

    pub fn left(&self) -> i128 {
        self.left
    }

    /// The prices of so many mornings from one on, as they drift back to the usual ones.
    fn drifts(
        &self,
        from: [i128; STOCKS.len()],
        mornings: usize,
    ) -> impl Iterator<Item = [i128; STOCKS.len()]> {
        let (usual, left) = (usual_prices(), self.left);
        let mut away: [i128; STOCKS.len()] =
            std::array::from_fn(|stock| 1000 * (from[stock] - usual[stock]));
        (0..mornings).map(move |_| {
            let prices = std::array::from_fn(|stock| usual[stock] + away[stock] / 1000);
            away.iter_mut().for_each(|away| *away = *away * left / 1000);
            prices
        })
    }

    /// The prices of the whole month as its first morning expects them, and of the morning after it.
    pub fn foresees(&self, first: [i64; STOCKS.len()]) -> Vec<[i64; STOCKS.len()]> {
        self.drifts(first.map(i128::from), self.days + 1)
            .map(|day| day.map(|cents| cents as i64))
            .collect()
    }

    /// The next days as this morning expects them. A ship is taken to come a day late, and one that is overdue tomorrow.
    fn expects(&self, seen: &Morning) -> Vec<Ahead> {
        let look = LOOK.min(self.days - seen.day);
        if let Some(days) = &self.knows {
            return days[seen.day..seen.day + look].to_vec();
        }
        let mut ahead: Vec<_> = self
            .drifts(seen.prices, look)
            .map(|prices| Ahead { prices, ship: 0 })
            .collect();
        let half = LATE_HOURS as usize / 2 / 24;
        for ship in self.came.. {
            let due = SHIPS[0] + SHIPS[1] * ship;
            let day = (due + half).max(seen.day + 1) - seen.day;
            // A ship due after the month does not come.
            if day >= look || due >= self.days {
                break;
            }
            ahead[day].ship += SHIP_HOURS;
        }
        ahead
    }

    pub fn acts(&mut self, seen: &Morning) -> Vec<Action> {
        let hour = Plant::new(self.works, self.menu).hour;
        let landed = self
            .before
            .map_or(0, |before| seen.tanks[CRUDE] - before + seen.ran * hour);
        if landed > hour {
            // More than one ship can come while it sleeps, and a ship that finds no room lands less.
            let ship = i128::from(SHIP_HOURS) * hour;
            self.came += ((landed + ship / 2) / ship).max(1) as usize;
        }
        self.before = Some(seen.tanks[CRUDE]);
        if !seen.refused.is_empty() {
            let refused = self.asked.filter(|asked| *asked != seen.set);
            self.barred.extend(refused);
        }
        self.minds(seen);
        let mut open: Vec<_> = self
            .menu
            .iter()
            .map(|setting| setting.heated(self.inlet))
            .filter(|setting| !self.barred.contains(setting))
            .collect();
        // When its flows are refused at this inlet it may also stay with what runs, unless that spoils the diesel.
        let good = seen.sulfur.is_none_or(|ppm| ppm <= SULFUR_PPM as i128);
        let flows = seen.set.heated(0);
        if open.is_empty() || (good && open.iter().all(|setting| setting.heated(0) != flows)) {
            open.push(seen.set);
        }
        let actions = self.sleeps(seen).unwrap_or_else(|| {
            self.looked += 1;
            self.plan = (seen.day, self.planned(&open, seen));
            self.plan.1.first().map_or_else(
                || {
                    self.unplanned += 1;
                    Manager::Usual.acts(self.works, seen)
                },
                |today| today.actions.clone(),
            )
        });
        self.asked = actions.iter().find_map(|action| match action {
            Action::Run(setting) => Some(*setting),
            Action::Sell { .. } => None,
        });
        actions
    }

    /// A planner that is awake: what it does this morning, and the orders that it leaves until it looks again. `gone` is what this morning's orders have
    /// already sent over the jetty, fg.
    pub fn leaves(&mut self, seen: &Morning, gone: &[u128; STOCKS.len()]) -> (Vec<Action>, Rest) {
        self.plan.1.clear();
        let mut actions = self.acts(seen);
        for action in &mut actions {
            if let Action::Sell { stock, tons } = action {
                let stock = usize::from(*stock);
                let most = jetty_fg(self.works, stock).saturating_sub(gone[stock]);
                *tons = (*tons).min((most / FG_PER_TON as u128) as u32);
            }
        }
        actions.retain(|action| !matches!(action, Action::Sell { tons: 0, .. }));
        let set = self.asked.unwrap_or(seen.set);
        let rest = Rest {
            mornings: self.watch.every,
            orders: self.orders(set),
        };
        (actions, rest)
    }

    /// Sell all that the jetty takes at a price that is no less than what a ton is worth to the last plan if it stays. And sell a day's make when the tank has no
    /// room for it, so that the refinery need not stop.
    fn orders(&self, set: Setting) -> Orders {
        let mut orders = Orders::default();
        let hour = self.works.at(set).ok();
        for stock in 1..STOCKS.len() {
            let later = self.plan.1.iter().skip(1);
            let rule = |tenths, gauge, number| Rule {
                tenths,
                when: vec![When {
                    gauge,
                    stock,
                    at_least: true,
                    number,
                }],
            };
            let rules = &mut orders.rules[stock];
            if let Some(worth) = later.map(|day| day.worth[stock]).max() {
                rules.push(rule(10, Gauge::Price, worth.max(0)));
            }
            if let Some(hour) = &hour {
                let made = 24 * makes_fg(self.works, hour, stock);
                let room = room_fg(self.works, stock).saturating_sub(made + made / 24);
                let tenths = (10 * made).div_ceil(jetty_fg(self.works, stock)).min(10) as u8;
                rules.push(rule(tenths, Gauge::Tank, kilograms(room)));
            }
        }
        orders
    }

    /// What the last plan said for this morning, if it reaches that far and nothing makes the planner look up.
    fn sleeps(&self, seen: &Morning) -> Option<Vec<Action>> {
        let (made, days) = &self.plan;
        let since = seen.day - made;
        let today = days.get(since)?;
        let far = |most: i128| {
            seen.prices
                .iter()
                .zip(&today.prices)
                .any(|(is, was)| (is - was).abs() * 1000 > most * was)
        };
        let looks = !seen.refused.is_empty()
            || self.watch.price.is_some_and(far)
            || (self.watch.ships && self.came != today.came);
        (!looks).then(|| today.actions.clone())
    }

    /// The plan from this morning on, for as many days as this planner may follow it. Without a plan it is empty.
    fn planned(&self, open: &[Setting], seen: &Morning) -> Vec<Later> {
        self.solved(open, seen).unwrap_or_default()
    }

    fn solved(&self, open: &[Setting], seen: &Morning) -> Option<Vec<Later>> {
        // It counts on the book's yields, which are those of the usual inlet.
        let flows: Vec<_> = open.iter().map(|setting| setting.heated(0)).collect();
        let plant = Plant::new(self.works, &flows);
        let ahead = self.expects(seen);
        let last = ahead.last()?.prices;
        // The refinery stands before a tank is quite full, because it runs whole hours.
        // And the plan counts yields to the nearest thousandth of the crude. Whoever sleeps does not see what that adds up to in a tank, and leaves room for it.
        let asleep = 24 * (self.watch.every.min(ahead.len()) as i128 - 1);
        let room = std::array::from_fn(|stock| {
            let free = match stock {
                CRUDE => 0,
                _ => {
                    let hour = plant.room(stock) / i128::from(self.works.size.room[stock]);
                    hour + asleep * plant.hour / 2000
                }
            };
            (plant.room(stock) - free).max(seen.tanks[stock])
        });
        let stood = seen.day as i128 * 24 * plant.hour;
        let horizon = plant.horizon(&ahead, seen.tanks, room, stood, last).ok()?;
        // The search begins with what runs already.
        let now = open.iter().position(|setting| *setting == seen.set);
        let mut runs: Vec<_> = (0..open.len()).collect();
        runs.swap(0, now.unwrap_or(0));
        let planned = among(&runs).plan(&horizon, horizon.days.len()).ok()?;
        let (window, certificate) = planned.plan?;
        let mut plan: Vec<Later> = Vec::new();
        for (since, then) in ahead.iter().enumerate().take(self.watch.every) {
            let steps = [2 * since, 2 * since + 1];
            let [Some(morning), Some(day)] =
                steps.map(|step| window.moves(certificate.primal(), step))
            else {
                break;
            };
            let mut actions = Vec::new();
            // The refinery takes one setting a day: the one that the plan runs longest.
            let longest = (0..open.len()).max_by_key(|&k| (day[k], std::cmp::Reverse(k)))?;
            if day[longest] > Q::ZERO {
                let run = if open.len() > TABLE {
                    let worth = window.values(certificate.dual(), steps[1])?;
                    finest(
                        &plant.makes().ok()?,
                        plant.hour * FG_IN_A_KG,
                        longest,
                        &worth,
                    )
                } else {
                    longest
                };
                actions.push(Action::Run(open[run]));
            }
            for stock in 1..STOCKS.len() {
                let most = jetty_fg(plant.works, stock) as i128 / FG_IN_A_KG / 1000;
                let tons = (morning[open.len() + stock - 1].ceil() + 999) / 1000;
                if tons > 0 {
                    actions.push(Action::Sell {
                        stock: stock as u8,
                        tons: tons.min(most) as u32,
                    });
                }
            }
            let landed: u32 = ahead[..since].iter().map(|day| day.ship).sum();
            plan.push(Later {
                prices: then.prices,
                came: self.came + (landed / SHIP_HOURS) as usize,
                actions,
                worth: window.values(certificate.dual(), steps[0])?,
            });
        }
        Some(plan)
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// The ceiling
// ---------------------------------------------------------------------------------------------------------------------------

/// The menu for a ceiling: the book's flows at the inlet that suits this refinery's catalyst, without those that it refuses there.
pub fn suited(book: &Works, works: &Works, menu: &[Setting]) -> Vec<Setting> {
    let inlet = Planner::new(book, menu, DAYS).told(works).inlet();
    let suited: Vec<_> = menu.iter().map(|setting| setting.heated(inlet)).collect();
    works.prepare(&suited);
    let runs = |setting: &Setting| works.at(*setting).is_ok();
    suited.into_iter().filter(runs).collect()
}

/// A month's multipliers: what a kilogram in each tank and an hour of the refinery are worth at every step.
pub struct Ceiling<'a> {
    works: &'a Works,
    menu: &'a [Setting],
    outside: &'a Outside,
    multipliers: Vec<Q>,
}

/// What a played month earned and what nobody could have passed, in cents, by one certificate.
pub struct Bounded {
    pub most: i128,
    /// What the problem counts for the played month. Its rounding is in the manager's favour, so this is a little more than was earned.
    pub counted: i128,
    pub certificate: Certificate,
}

impl<'a> Ceiling<'a> {
    pub fn new(
        works: &'a Works,
        menu: &'a [Setting],
        outside: &'a Outside,
    ) -> Result<Self, String> {
        let horizon = month(&Plant::new(works, menu), outside)?;
        let runs: Vec<_> = (0..menu.len()).collect();
        let among = among(&runs);
        let rounds = worths(&horizon, among);
        let found = rounds.iter().map(|worth| {
            among.ceiling(&horizon, BLOCK, Yields::PLANNER, |cut| {
                let known = worth.get(&cut).cloned();
                known.map_or_else(|| among.cut_prices(&horizon, cut), Ok)
            })
        });
        let found = found
            .collect::<Result<Vec<_>, _>>()
            .map_err(|refusal| format!("{refusal:?}"))?;
        // Every round proves a ceiling. The lowest is the best.
        let found = found.into_iter().min_by_key(|found| found.bound);
        let found = found.ok_or("no ceiling")?;
        let multipliers = found
            .blocks
            .iter()
            .flat_map(|block| block.certificate.dual())
            .map(|price| Q::integer(price.round_even()))
            .collect();
        Ok(Self {
            works,
            menu,
            outside,
            multipliers,
        })
    }

    /// The settings that a ceiling over this month counts with: the menu's and those that this manager ran.
    pub fn settings(&self, played: &Played) -> Vec<Setting> {
        let mut settings = self.menu.to_vec();
        settings.extend(played.ran.iter().map(|ran| ran.setting));
        settings.sort();
        settings.dedup();
        settings
    }

    /// What a ton in each tank is worth after a morning's sales and at the end of the day, day by day, in cents. Last what a ton of crude is worth that the
    /// refinery could have taken while it stood.
    pub fn worths(&self) -> impl Iterator<Item = Vec<i128>> {
        // A step has one row for the refinery's hours, and then one for each stock.
        let steps = self.multipliers.chunks(STOOD + 2);
        steps.map(|step| step[1..].iter().map(|worth| worth.floor()).collect())
    }

    /// The multipliers with every day's hours priced anew: at what the best of this problem's settings makes of a ton of crude, by the worths of that day and
    /// the exact yields. The solver works with yields on a grid of a thousandth. Its price for an hour can be too high, or so low that several settings
    /// lie above it, and either makes the ceiling looser than the worths are. No other price for the hours proves less by more than their rounding.
    fn with_exact_hours(&self, horizon: &Horizon) -> Result<Vec<Q>, forl_plan::Arithmetic> {
        let mut multipliers = self.multipliers.clone();
        let steps = multipliers.chunks_mut(horizon.stocks.len() + 1);
        for (step, day) in steps.zip(&horizon.days) {
            let (hours, worths) = step.split_first_mut().expect("a row for the hours");
            let mut best = Q::ZERO;
            for (activity, offer) in horizon.activities.iter().zip(&day.offers) {
                // Whatever takes hours takes one for an hour's crude. In the morning nothing runs.
                if activity.loads.is_empty() || offer.maximum == Some(0) {
                    continue;
                }
                let mut makes = Q::integer(offer.profit);
                if let Some(feed) = activity.feed {
                    makes = makes.sub(worths[feed])?;
                }
                for made in &activity.yields {
                    if let Some(stock) = made.stock {
                        makes = makes.add(made.nominal.mul(worths[stock])?)?;
                    }
                }
                best = best.max(makes);
            }
            *hours = Q::integer(best.ceil());
        }
        Ok(multipliers)
    }

    /// The most that anyone could have earned in this month with the menu's settings and those that this manager ran.
    pub fn over(&self, played: &Played) -> Result<Bounded, String> {
        let settings = self.settings(played);
        let plant = Plant::new(self.works, &settings);
        let horizon = month(&plant, self.outside)?;
        let window = horizon
            .compile(
                0..horizon.days.len(),
                None,
                &horizon.closing,
                Yields::Nominal(GRID),
            )
            .map_err(|why| format!("{why:?}"))?;
        let point = point(&plant, &horizon, played).map_err(|why| format!("{why:?}"))?;
        let multipliers = self.with_exact_hours(&horizon);
        let multipliers = multipliers.map_err(|why| format!("{why:?}"))?;
        let certificate =
            check(window.problem(), &point, &multipliers).map_err(|why| format!("{why:?}"))?;
        // Every ship is paid in full here, and what stays on it is paid back in the problem. What stood in the tanks at first counts as it does at the end.
        let closing = self.outside.closing().map(i128::from);
        let hour_fg = self.works.mass_fg(&self.works.usual().crude().inventory) as i128;
        let ships = ships(self.outside).map(|(day, _)| {
            i128::from(SHIP_HOURS) * hour_fg * i128::from(self.outside.prices[day][CRUDE])
        });
        let stocks = (0..STOCKS.len()).map(|stock| played.opened[stock] as i128 * closing[stock]);
        let paid = ships.chain(stocks).sum::<i128>() / FG_IN_A_KG;
        let cents = |thousandths: Q| {
            thousandths
                .sub(Q::integer(paid))
                .and_then(|rest| rest.div(Q::integer(1000)))
                .map(Q::ceil)
                .map_err(|why| format!("{why:?}"))
        };
        let counted = cents(certificate.lower())?;
        // A problem that counts a month for less than it earned has no place for it.
        if counted < played.earned() {
            return Err(format!(
                "counted {counted} cents of {} earned",
                played.earned()
            ));
        }
        Ok(Bounded {
            most: cents(certificate.upper().ok_or("no finite ceiling")?)?,
            counted,
            certificate,
        })
    }
}

/// What the stocks are worth at each cut between two blocks, by the step that starts with them: one answer after each of two rounds. A plan
/// across each cut tells it. On the way forward the plans hand on what the tanks hold, and on the way back what that is worth. A plan that
/// fails ends the search, and `cut_prices` stands in for what is missing: the ceiling gets looser and stays one.
fn worths(horizon: &Horizon, among: Among<'_>) -> Vec<BTreeMap<usize, Vec<i128>>> {
    let steps = horizon.days.len();
    let cuts: Vec<_> = (BLOCK..steps).step_by(BLOCK).collect();
    let mut opening = BTreeMap::from([(0, horizon.opening.clone())]);
    let mut worth = BTreeMap::new();
    let mut rounds = Vec::new();
    for _ in 0..2 {
        for (cut, forward) in cuts
            .iter()
            .map(|cut| (*cut, true))
            .chain(cuts.iter().rev().map(|cut| (*cut, false)))
        {
            let (from, to) = (cut - BLOCK, steps.min(cut + BLOCK));
            let rest = Horizon {
                opening: opening[&from].clone(),
                days: horizon.days[from..].to_vec(),
                ..horizon.clone()
            };
            let closing = worth.get(&to).map_or(rest.marks(to - from), Vec::as_slice);
            let told = rest
                .compile(0..to - from, None, closing, Yields::PLANNER)
                .ok()
                .and_then(|window| {
                    let certificate = among.solve(&window).1?;
                    let held = window.closing(certificate.primal(), BLOCK - 1)?;
                    let held = held.iter().map(|kg| kg.floor()).collect::<Vec<_>>();
                    Some((held, window.values(certificate.dual(), BLOCK - 1)?))
                });
            let Some((held, prices)) = told else {
                rounds.push(worth);
                return rounds;
            };
            if forward {
                opening.insert(cut, held);
            }
            worth.insert(cut, prices);
        }
        rounds.push(worth.clone());
    }
    rounds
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

/// Every day of a month with its prices and its ships.
fn known(outside: &Outside) -> Vec<Ahead> {
    let mut days: Vec<_> = outside.prices[..outside.prices.len() - 1]
        .iter()
        .map(|prices| Ahead {
            prices: prices.map(i128::from),
            ship: 0,
        })
        .collect();
    for (day, _) in ships(outside) {
        days[day].ship += SHIP_HOURS;
    }
    days
}

/// The whole month, with every price and every ship known.
fn month(plant: &Plant<'_>, outside: &Outside) -> Result<Horizon, String> {
    let days = known(outside);
    // Rounded up yields can make a little more than fits.
    let beyond = 1 + (days.len() as i128 * 24 * plant.hour) / GRID;
    let room = std::array::from_fn(|stock| plant.room(stock) + 1 + beyond);
    let opening = std::array::from_fn(|stock| opens(plant, stock));
    plant.horizon(&days, opening, room, 0, outside.closing().map(i128::from))
}

fn opens(plant: &Plant<'_>, stock: usize) -> i128 {
    match stock {
        CRUDE => i128::from(SHIP_HOURS) * plant.hour,
        _ => {
            up_to_a_kg(makes_fg(plant.works, &plant.works.usual(), stock) * u128::from(FIRST_HOURS))
        }
    }
}

/// The played month as a point of the problem: what ran, what was sold, what stayed on a ship, and what the tanks then held.
fn point(
    plant: &Plant<'_>,
    horizon: &Horizon,
    played: &Played,
) -> Result<Vec<Q>, forl_plan::Arithmetic> {
    let runs = plant.settings.len();
    let mut moves = vec![vec![Q::ZERO; horizon.activities.len()]; horizon.days.len()];
    let day = |ns: i64| (ns / DAY_NS) as usize;
    for ran in &played.ran {
        let step = &mut moves[2 * day(ran.from.0) + 1];
        let place = plant.settings.iter().position(|one| *one == ran.setting);
        let place = place.expect("its settings are in the list");
        step[place] = step[place].add(Q::integer(i128::from(ran.hours) * plant.hour))?;
        let stood = Q::integer(i128::from(ran.of - ran.hours) * plant.hour);
        step[runs + STOCKS.len() - 1] = step[runs + STOCKS.len() - 1].add(stood)?;
    }
    for sold in &played.sold {
        let place = runs + usize::from(sold.stock) - 1;
        let step = &mut moves[2 * day(sold.at.0)];
        step[place] = step[place].add(Q::new(sold.mass_fg as i128, FG_IN_A_KG)?)?;
    }
    for landed in &played.landed {
        let left = Q::integer(i128::from(SHIP_HOURS - landed.1) * plant.hour);
        let step = &mut moves[2 * day(landed.0.0) + 1];
        step[runs + STOCKS.len()] = step[runs + STOCKS.len()].add(left)?;
    }
    let mut held: Vec<_> = horizon.opening.iter().map(|&kg| Q::integer(kg)).collect();
    let mut point = Vec::new();
    for (moves, day) in moves.into_iter().zip(&horizon.days) {
        for &(stock, kg) in &day.arrivals {
            held[stock] = held[stock].add(Q::integer(kg))?;
        }
        for (amount, activity) in moves.iter().zip(&horizon.activities) {
            let draws = activity.feed.map(|feed| (feed, Q::ONE));
            for (stock, share) in draws.into_iter().chain(activity.besides.iter().copied()) {
                held[stock] = held[stock].sub(amount.mul(share)?)?;
            }
            for made in &activity.yields {
                if let Some(stock) = made.stock {
                    held[stock] = held[stock].add(amount.mul(made.nominal)?)?;
                }
            }
        }
        point.extend(moves);
        point.extend_from_slice(&held);
    }
    Ok(point)
}
