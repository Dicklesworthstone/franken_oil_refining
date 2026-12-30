//! The planner that every other player is measured against: a linear plan of the days ahead, solved exactly every morning.
//!
//! It does what the plan says for today. It knows what a player knows: the tanks, today's prices, when ships are due, and how fast a price drifts back
//! to its usual one, as earlier months taught.
//!
//! **The heat.** A catalyst that is more or less active than the book's leaves as much sulfur as the book's does some kelvins hotter or colder. So one
//! number, those kelvins, is all that there is to learn, and one reading of the lab tells it: refiners follow the age of a catalyst in the same way. The
//! planner keeps the book's menu and its yields and shifts the inlet until the real catalyst does what the book's does at the usual inlet.
//!
//! The same planner with every price and ship in its hand is no player. It shows how much of the way to the ceiling is only what nobody can know.

use crate::cast::sells_all;
use crate::problem::{Ahead, Plant, TABLE, among};
use crate::terms::{FEED, FG_IN_A_KG, Future, Morning, Move, Setting, Site};
use forl_plan::Q;

/// Days that the planner looks ahead.
pub const LOOK: usize = 10;

/// How a planner minds the treater.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heat {
    /// It keeps the usual inlet.
    Book,
    /// Much hotter after a product with too much sulfur, and a little colder after one with much less than allowed. After a refusal it stays as it is
    /// if the lab likes that, and else it goes a little colder.
    Steps,
    /// As many kelvins as the lab's number says.
    Fits,
}
/// The steps of [`Heat::Steps`], K. The way up is as long as the window is wide between a product with too much sulfur and a refusal under the usual
/// flows (`evidence/RC-37/result.md`), so one step is enough.
pub const HOTTER: i8 = 9;
pub const COLDER: i8 = 3;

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

/// What a standing order goes by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gauge {
    /// Cents for a ton.
    Price,
    /// Kilograms in the tank.
    Tank,
}

/// An order for the mornings on which the planner sleeps: sell so many tenths of what the jetty takes if the gauge shows at least this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub stock: usize,
    pub tenths: u8,
    pub gauge: Gauge,
    pub at_least: i128,
}

/// What a plan says of one of its days.
struct Later<S, const N: usize> {
    /// The morning's prices as it expects them, cents for a ton.
    prices: [i128; N],
    /// The ships that have come by then.
    came: usize,
    actions: Vec<Move<S>>,
    /// What a ton of each stock is worth to it if it stays in its tank this morning, cents.
    worth: Vec<i128>,
}

pub struct Planner<'a, P: Site<N>, const N: usize> {
    site: &'a P,
    menu: &'a [P::Setting],
    days: usize,
    heat: Heat,
    watch: Watch,
    /// The morning of the last plan and what it said, from that morning on.
    plan: (usize, Vec<Later<P::Setting, N>>),
    /// Today's inlet over the usual one, K.
    inlet: i8,
    /// What it asked for last, and all that the plant has refused. It does not ask twice.
    asked: Option<P::Setting>,
    barred: Vec<P::Setting>,
    /// Ships that have come, and the feed that the tank held yesterday, kg.
    came: usize,
    before: Option<i128>,
    /// Every day of the month as it will be, if this planner cheats.
    knows: Option<Vec<Ahead<N>>>,
    /// Mornings without a plan. It sold like the usual player then.
    pub unplanned: usize,
    /// Mornings on which it made a plan or tried to.
    pub looked: usize,
}

impl<'a, P: Site<N>, const N: usize> Planner<'a, P, N> {
    /// A planner for a month of so many days.
    pub fn new(site: &'a P, menu: &'a [P::Setting], days: usize) -> Self {
        Self {
            site,
            menu,
            days,
            heat: Heat::Book,
            watch: Watch::DAILY,
            plan: (0, Vec::new()),
            inlet: 0,
            asked: None,
            barred: Vec::new(),
            came: 0,
            before: None,
            knows: None,
            unplanned: 0,
            looked: 0,
        }
    }

    /// The same planner, looking up only as often as this.
    #[must_use]
    pub fn watching(self, watch: Watch) -> Self {
        Self { watch, ..self }
    }

    /// The same planner, minding the treater like this.
    #[must_use]
    pub fn minding(self, heat: Heat) -> Self {
        Self { heat, ..self }
    }

    /// The same planner, which has tried the real plant before the month begins: first as the month opens, then where that pointed to.
    #[must_use]
    pub fn told(mut self, real: &P, opens: P::Setting) -> Self {
        // With the book's own catalyst there is nothing to try.
        if opens == P::Setting::USUAL {
            return self;
        }
        self.heat = Heat::Fits;
        let mut tried = opens;
        for _ in 0..2 {
            let hour = real.makes(tried).ok();
            let fits = hour.and_then(|hour| self.fits(tried, hour.ppm));
            self.inlet = fits.unwrap_or(self.inlet);
            tried = P::Setting::USUAL.heated(self.inlet);
        }
        self
    }

    /// Today's inlet over the usual one, K.
    pub fn inlet(&self) -> i8 {
        self.inlet
    }

    /// The inlet at which the real catalyst leaves what the book's leaves at the usual one, after `set` left `ppm`.
    fn fits(&self, set: P::Setting, ppm: f64) -> Option<i8> {
        let treater = self.site.terms().treater;
        let book = |setting| self.site.makes(setting).map(|hour| hour.ppm).ok();
        let usual = book(P::Setting::USUAL)?;
        let known = treater.also_known_at;
        // In the logarithm the sulfur falls almost evenly with the heat.
        let each_kelvin = (book(P::Setting::USUAL.heated(known))? / usual).ln() / f64::from(-known);
        let too_cold = (ppm / book(set.heated(0))?).ln() / each_kelvin;
        let most = f64::from(treater.most_kelvins);
        Some(
            (f64::from(set.inlet()) + too_cold)
                .round()
                .clamp(-most, most) as i8,
        )
    }

    /// Before the first number of the lab the book is all that it has.
    fn minds(&mut self, seen: &Morning<P::Setting, N>) {
        let Some(ppm) = seen.sulfur else { return };
        let treater = self.site.terms().treater;
        let (most, set) = (treater.most_kelvins, seen.set.inlet());
        match self.heat {
            Heat::Book => {}
            // Refused, and what still runs is no good either: colder than both.
            Heat::Steps
                if !seen.refused.is_empty()
                    && set != self.inlet
                    && !(treater.much_less_ppm..=treater.allowed_ppm).contains(&ppm) =>
            {
                self.inlet = (self.inlet.min(set) - COLDER).max(-most);
            }
            Heat::Steps if ppm > treater.allowed_ppm => self.inlet = (set + HOTTER).min(most),
            Heat::Steps if ppm < treater.much_less_ppm => self.inlet = (set - COLDER).max(-most),
            Heat::Steps => self.inlet = set,
            Heat::Fits => self.inlet = self.fits(seen.set, ppm as f64).unwrap_or(self.inlet),
        }
    }

    /// The same planner, told every price and every ship of this month.
    #[must_use]
    pub fn knowing(self, future: &Future<N>) -> Self {
        let knows = Some(known(future, self.site.terms().ships.hours));
        Self { knows, ..self }
    }

    /// The prices of so many mornings from one on, as they drift back to the usual ones.
    fn drifts(&self, from: [i128; N], mornings: usize) -> impl Iterator<Item = [i128; N]> {
        let (usual, left) = (self.site.terms().usual_cents, self.site.terms().left);
        let mut away: [i128; N] = std::array::from_fn(|stock| 1000 * (from[stock] - usual[stock]));
        (0..mornings).map(move |_| {
            let prices = std::array::from_fn(|stock| usual[stock] + away[stock] / 1000);
            away.iter_mut().for_each(|away| *away = *away * left / 1000);
            prices
        })
    }

    /// The prices of the whole month as its first morning expects them, and of the morning after it.
    pub fn foresees(&self, first: [i64; N]) -> Vec<[i64; N]> {
        self.drifts(first.map(i128::from), self.days + 1)
            .map(|day| day.map(|cents| cents as i64))
            .collect()
    }

    /// The next days as this morning expects them. A ship is taken to come half as late as it can, and one that is overdue tomorrow.
    fn expects(&self, seen: &Morning<P::Setting, N>) -> Vec<Ahead<N>> {
        let look = LOOK.min(self.days - seen.day);
        if let Some(days) = &self.knows {
            return days[seen.day..seen.day + look].to_vec();
        }
        let ships = self.site.terms().ships;
        let mut ahead: Vec<_> = self
            .drifts(seen.prices, look)
            .map(|prices| Ahead { prices, ship: 0 })
            .collect();
        let half = ships.late_hours as usize / 2 / 24;
        for ship in self.came.. {
            let due = ships.first + ships.every * ship;
            let day = (due + half).max(seen.day + 1) - seen.day;
            // A ship due after the month does not come.
            if day >= look || due >= self.days {
                break;
            }
            ahead[day].ship += ships.hours;
        }
        ahead
    }

    pub fn acts(&mut self, seen: &Morning<P::Setting, N>) -> Vec<Move<P::Setting>> {
        let hour = Plant::new(self.site, self.menu).hour;
        let landed = self
            .before
            .map_or(0, |before| seen.tanks[FEED] - before + seen.ran * hour);
        if landed > hour {
            // More than one ship can come while it sleeps, and a ship that finds no room lands less.
            let ship = i128::from(self.site.terms().ships.hours) * hour;
            self.came += ((landed + ship / 2) / ship).max(1) as usize;
        }
        self.before = Some(seen.tanks[FEED]);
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
        // When its flows are refused at this inlet it may also stay with what runs, unless that spoils the product.
        let allowed = self.site.terms().treater.allowed_ppm;
        let good = seen.sulfur.is_none_or(|ppm| ppm <= allowed);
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
                    sells_all(self.site, seen)
                },
                |today| today.actions.clone(),
            )
        });
        self.asked = actions.iter().find_map(|action| match action {
            Move::Run(setting) => Some(*setting),
            Move::Sell { .. } => None,
        });
        actions
    }

    /// A planner that is awake: what it does this morning, and the orders that it leaves until it looks again. `gone` is what this morning's orders have
    /// already sent over the jetty, fg.
    pub fn leaves(
        &mut self,
        seen: &Morning<P::Setting, N>,
        gone: &[u128; N],
    ) -> (Vec<Move<P::Setting>>, Vec<Standing>) {
        self.plan.1.clear();
        let mut actions = self.acts(seen);
        for action in &mut actions {
            if let Move::Sell { stock, tons } = action {
                let stock = usize::from(*stock);
                let most = self.site.terms().jetty_fg[stock].saturating_sub(gone[stock]);
                *tons = (*tons).min((most / FG_IN_A_KG as u128 / 1000) as u32);
            }
        }
        actions.retain(|action| !matches!(action, Move::Sell { tons: 0, .. }));
        let set = self.asked.unwrap_or(seen.set);
        (actions, self.orders(set))
    }

    /// The mornings after which it looks again at the latest.
    pub fn rests(&self) -> usize {
        self.watch.every
    }

    /// Sell all that the jetty takes at a price that is no less than what a ton is worth to the last plan if it stays. And sell a day's make when the tank has no
    /// room for it, so that the plant need not stop.
    fn orders(&self, set: P::Setting) -> Vec<Standing> {
        let mut orders = Vec::new();
        let terms = self.site.terms();
        let hour = self.site.makes(set).ok();
        for stock in 1..N {
            let later = self.plan.1.iter().skip(1);
            if let Some(worth) = later.map(|day| day.worth[stock]).max() {
                orders.push(Standing {
                    stock,
                    tenths: 10,
                    gauge: Gauge::Price,
                    at_least: worth.max(0),
                });
            }
            if let Some(hour) = &hour {
                let made = 24 * hour.fg[stock];
                let room = terms.room_fg[stock].saturating_sub(made + made / 24);
                orders.push(Standing {
                    stock,
                    tenths: (10 * made).div_ceil(terms.jetty_fg[stock]).min(10) as u8,
                    gauge: Gauge::Tank,
                    at_least: (room / FG_IN_A_KG as u128) as i128,
                });
            }
        }
        orders
    }

    /// What the last plan said for this morning, if it reaches that far and nothing makes the planner look up.
    fn sleeps(&self, seen: &Morning<P::Setting, N>) -> Option<Vec<Move<P::Setting>>> {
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
    fn planned(
        &self,
        open: &[P::Setting],
        seen: &Morning<P::Setting, N>,
    ) -> Vec<Later<P::Setting, N>> {
        self.solved(open, seen).unwrap_or_default()
    }

    fn solved(
        &self,
        open: &[P::Setting],
        seen: &Morning<P::Setting, N>,
    ) -> Option<Vec<Later<P::Setting, N>>> {
        // It counts on the book's yields, which are those of the usual inlet.
        let flows: Vec<_> = open.iter().map(|setting| setting.heated(0)).collect();
        let plant = Plant::new(self.site, &flows);
        let terms = self.site.terms();
        let ahead = self.expects(seen);
        let last = ahead.last()?.prices;
        // The plant stands before a tank is quite full, because it runs whole hours. And the plan counts yields to the nearest thousandth of the feed.
        // Whoever sleeps does not see what that adds up to in a tank, and leaves room for it.
        let asleep = 24 * (self.watch.every.min(ahead.len()) as i128 - 1);
        let room = std::array::from_fn(|stock| {
            let free = match stock {
                FEED => 0,
                _ => {
                    let hour = plant.room(stock) / i128::from(terms.room_hours[stock]);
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
        let mut plan: Vec<Later<_, N>> = Vec::new();
        for (since, then) in ahead.iter().enumerate().take(self.watch.every) {
            let steps = [2 * since, 2 * since + 1];
            let [Some(morning), Some(day)] =
                steps.map(|step| window.moves(certificate.primal(), step))
            else {
                break;
            };
            let mut actions = Vec::new();
            // The plant takes one setting a day: the one that the plan runs longest.
            let longest = (0..open.len()).max_by_key(|&k| (day[k], std::cmp::Reverse(k)))?;
            if day[longest] > Q::ZERO {
                let run = if open.len() > TABLE {
                    let worth = window.values(certificate.dual(), steps[1])?;
                    let feed = plant.hour * FG_IN_A_KG;
                    finest(&plant.makes().ok()?, feed, longest, &worth)
                } else {
                    longest
                };
                actions.push(Move::Run(open[run]));
            }
            for stock in 1..N {
                let most = terms.jetty_fg[stock] as i128 / FG_IN_A_KG / 1000;
                let tons = (morning[open.len() + stock - 1].ceil() + 999) / 1000;
                if tons > 0 {
                    actions.push(Move::Sell {
                        stock: stock as u8,
                        tons: tons.min(most) as u32,
                    });
                }
            }
            let landed: u32 = ahead[..since].iter().map(|day| day.ship).sum();
            plan.push(Later {
                prices: then.prices,
                came: self.came + (landed / terms.ships.hours) as usize,
                actions,
                worth: window.values(certificate.dual(), steps[0])?,
            });
        }
        Some(plan)
    }
}

/// The plan knows yields to a thousandth of the feed, and a long list has settings that lie closer together. Of those that make as much of every stock as
/// `like`, to such a step, this is the one whose hour is worth most by what it really makes. `makes` has a row for each setting and `worth` a price for
/// each stock, feed first. Among equals it is `like`, or the first.
#[must_use]
pub fn finest(makes: &[Vec<i128>], feed: i128, like: usize, worth: &[i128]) -> usize {
    let near = |k: &usize| {
        let apart = makes[*k].iter().zip(&makes[like]);
        apart
            .map(|(a, b)| (a - b).abs())
            .all(|apart| 1000 * apart <= feed)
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

/// Every day of a month with its prices and its ships.
pub(crate) fn known<const N: usize>(future: &Future<N>, ship_hours: u32) -> Vec<Ahead<N>> {
    let mut days: Vec<_> = future
        .prices
        .iter()
        .map(|prices| Ahead {
            prices: prices.map(i128::from),
            ship: 0,
        })
        .collect();
    for &day in &future.lands {
        days[day].ship += ship_hours;
    }
    days
}
