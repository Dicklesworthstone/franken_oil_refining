//! What a parcel of another crude may cost (RC-47, a first slice of BD-191 on the whole refinery).
//!
//! The same weeks are planned twice in exact fractions: with the parcel, which costs nothing here, and without it. What the plan with the parcel earns
//! more is the most that the refinery can pay for it, delivered. `forl_flowsheet::slate::bid` makes a price for a barrel of it, with bounds, from
//! the proven bounds of the two plans. What was bought before stands in both.
//!
//! A step of a plan is two days. In it the refinery runs, the jetty loads and ships land in any order, so a tank may be fuller for some hours than
//! it is at the end. A parcel that lands on the second day of a step counts from the next one, so that nobody runs oil that is still at sea. It lies in a
//! tank of its own, and what is left of it after the last day is worth nothing.
//!
//! The planner chooses among [`Way`]s: hours of the whole refinery that somebody has settled, each with one mixture and one setting. It never plans with
//! a mixture between two of them. It may run the one for some hours and then the other.
//!
//! Prices are known for all the days, as a trader takes them from a curve. So the worth of a parcel is what it is worth if that curve comes true.

use super::ahead::ships;
use super::hours::{Hour, Works};
use super::outside::quoted;
use super::plant::{CRUDE, FG_PER_TON, FIRST_HOURS, Outside, SHIP_HOURS, STOCKS, makes_fg};
use forl_flowsheet::network::Digest32;
use forl_flowsheet::slate::bid::{Bid, BidError, Freight, Terms, price_bounds};
use forl_opt::SolveError;
use forl_opt::check::{Certificate, CheckError};
use forl_opt::horizon::{Failure, solve};
use forl_plan::horizon::{Activity, Day, Horizon, Offer, Stock, Window, Yield, Yields};
use forl_plan::{Arithmetic, Q};

/// Days in a step of the plan.
pub const STEP_DAYS: usize = 2;
/// Behind the tanks of the month: the parcels' own.
const PARCELS: usize = STOCKS.len();
/// Everything that a [`Way`] does is counted for a kilogram of the usual crude, and a yield is a whole number of so many parts of it, rounded down. In one month
/// of five or so the exact fractions outgrow 128 bits with the first of these, so [`finest`] goes on to the next. The last moves a price by three cents a barrel
/// at most (43 months, planned in Python, whose integers have no end).
pub const PARTS: [i128; 3] = [MILLION, 100_000, 10_000];
const MILLION: i128 = 1_000_000;
const PIVOTS: u64 = 40_000;
/// Money is counted in thousandths of a cent, so the price of a kilogram is that of a ton in cents.
const MICRO_USD: i128 = 10;
/// A worth is printed in whole millionths of a cent for a ton, rounded down.
const WORTHS: i128 = 1_000_000;

/// An hour of the whole refinery that somebody has settled.
#[derive(Clone, Debug)]
pub struct Way {
    /// Letters, digits, hyphens and strokes.
    pub name: String,
    /// Thousandths of the oil's weight that come from the parcel.
    pub heavy: u16,
    /// What it makes for each tank, kg. Nothing for the crude's.
    pub makes_kg: [i128; STOCKS.len()],
}

impl Way {
    pub fn of(works: &Works, hour: &Hour, heavy: u16) -> Self {
        let makes_kg = std::array::from_fn(|stock| match stock {
            CRUDE => 0,
            _ => kg(makes_fg(works, hour, stock)),
        });
        Self {
            name: format!("{heavy}-{}", hour.setting),
            heavy,
            makes_kg,
        }
    }

    /// Thousandths of the oil that are the usual crude.
    fn usual(&self) -> i128 {
        1000 - i128::from(self.heavy)
    }

    /// What goes to a tank for a kilogram of the usual crude, in millionths, where it is a whole number of `parts`.
    fn millionths(&self, stock: usize, hour_kg: i128, parts: i128) -> i128 {
        let whole = (self.makes_kg[stock] * parts * 1000).div_euclid(hour_kg * self.usual());
        whole * (MILLION / parts)
    }
}

/// Rounded down.
fn kg(fg: u128) -> i128 {
    (fg / (FG_PER_TON as u128 / 1000)) as i128
}

/// The weeks for which the parcel is on offer.
#[derive(Clone, Debug)]
pub struct Weeks {
    pub ways: Vec<Way>,
    /// Oil that the refinery takes in an hour, kg, whichever it is.
    pub hour_kg: i128,
    /// The most that the jetty loads of each product in a day, kg.
    pub jetty_kg: [i128; STOCKS.len()],
    pub room_kg: [i128; STOCKS.len()],
    pub opening_kg: [i128; STOCKS.len()],
    /// Cents for a ton, day by day.
    pub prices: Vec<[i128; STOCKS.len()]>,
    /// What a ton in each tank is worth after the last day, cents.
    pub ends: [i128; STOCKS.len()],
    /// Ships with the usual crude, bought and paid: the day, from 0, and kg.
    pub ships: Vec<(usize, i128)>,
    /// Hours of a day in which the refinery cannot run.
    pub stands: Vec<(usize, i128)>,
    /// Parcels that were bought before.
    pub committed: Vec<Parcel>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parcel {
    /// The day on which it lands, from 0.
    pub day: usize,
    pub kg: i128,
}

impl Parcel {
    /// The first day of the first step in which all of it can be run, and its kg.
    fn lands(&self) -> (usize, i128) {
        (self.day.next_multiple_of(STEP_DAYS), self.kg)
    }
}

/// The weeks, planned.
#[derive(Clone, Debug)]
pub struct Planned {
    /// One of [`PARTS`].
    pub parts: i128,
    pub window: Window,
    pub certificate: Certificate,
    /// What each stock brings, thousandths of a cent: its sales, and what the tank is worth at the end.
    pub brings: [Q; STOCKS.len()],
    /// What was sold of each product, kg.
    pub sold_kg: [Q; STOCKS.len()],
    /// Steps at whose end the tank was full, and steps in which the jetty loaded all it can.
    pub full: [usize; STOCKS.len()],
    pub loaded: [usize; STOCKS.len()],
    /// Steps in which the refinery ran without a pause.
    pub ran: usize,
    /// What is left of the parcels, kg.
    pub left_kg: Q,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unpriced {
    /// The days or a parcel do not fit the weeks.
    Weeks,
    /// The weeks cannot be planned, so there is no value: the reason of the solver.
    Unplanned(String),
    Bid(BidError),
    Arithmetic(Arithmetic),
}

impl From<Arithmetic> for Unpriced {
    fn from(error: Arithmetic) -> Self {
        Self::Arithmetic(error)
    }
}

impl std::fmt::Display for Unpriced {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Weeks => write!(f, "the parcel or the days do not fit the weeks"),
            Self::Unplanned(why) => write!(f, "no plan has room for this: {why}"),
            Self::Bid(why) => write!(f, "no price for a barrel: {why:?}"),
            Self::Arithmetic(why) => write!(f, "the fractions grew too large: {why:?}"),
        }
    }
}

/// An answer with the first of [`PARTS`] whose fractions stay small enough, or why there is none. `answer` is told which of them, and has to use it for every
/// plan that it compares.
pub fn finest<T>(answer: impl Fn(usize) -> Result<T, Unpriced>) -> Result<T, Unpriced> {
    let mut last = Unpriced::Weeks;
    for at in 0..PARTS.len() {
        match answer(at) {
            Err(why @ Unpriced::Arithmetic(_)) => last = why,
            found => return found,
        }
    }
    Err(last)
}

impl Weeks {
    /// A month of the game: its tanks and jetty, its ships, and its prices, which are all known here.
    pub fn of(works: &Works, outside: &Outside, ways: Vec<Way>) -> Self {
        let usual = works.usual();
        let hour_kg = kg(works.mass_fg(&usual.crude().inventory));
        let sized = |hours: [u32; STOCKS.len()]| {
            std::array::from_fn(|stock| match stock {
                CRUDE => hour_kg * i128::from(hours[CRUDE]),
                _ => kg(makes_fg(works, &usual, stock) * u128::from(hours[stock])),
            })
        };
        let first = |crude: u32, others: u32| {
            std::array::from_fn(|stock| if stock == CRUDE { crude } else { others })
        };
        let days = outside.prices.len() - 1;
        let prices = outside.prices[..days].iter();
        let late = ships(outside).map(|(day, _)| (day, hour_kg * i128::from(SHIP_HOURS)));
        Self {
            ways,
            hour_kg,
            jetty_kg: sized(first(0, works.size.jetty)),
            room_kg: sized(works.size.room),
            opening_kg: sized(first(SHIP_HOURS, FIRST_HOURS)),
            prices: prices.map(|day| day.map(i128::from)).collect(),
            ends: outside.closing().map(i128::from),
            ships: late.collect(),
            stands: vec![],
            committed: vec![],
        }
    }

    /// The same weeks where every ton of a product brings so many cents less, as gasoline does that owes certificates.
    pub fn less(&self, stock: usize, cents: i128) -> Self {
        let mut weeks = self.clone();
        for prices in weeks.prices.iter_mut().chain([&mut weeks.ends]) {
            prices[stock] -= cents;
        }
        weeks
    }

    fn steps(&self) -> usize {
        self.prices.len() / STEP_DAYS
    }

    fn activities(&self, parts: i128) -> Result<Vec<Activity>, Unpriced> {
        let sale = |stock: usize| Activity {
            name: format!("sell-{}", STOCKS[stock].name),
            feed: Some(stock),
            besides: vec![],
            lead: 0,
            loads: vec![],
            yields: vec![],
        };
        let run = |way: &Way| {
            if way.heavy >= 1000 {
                return Err(Unpriced::Weeks);
            }
            // For each kilogram of the usual crude so much oil goes in, and so much of it is the parcel's.
            let all = Q::new(1000, way.usual())?;
            let parcel = all.sub(Q::ONE)?;
            let mut lost = all;
            let mut yields = Vec::new();
            for stock in 1..STOCKS.len() {
                let made = Q::new(way.millionths(stock, self.hour_kg, parts), MILLION)?;
                lost = lost.sub(made)?;
                yields.push(Yield::exact(stock, made));
            }
            if lost < Q::ZERO {
                return Err(Unpriced::Weeks);
            }
            yields.push(Yield {
                stock: None,
                ..Yield::exact(CRUDE, lost)
            });
            Ok(Activity {
                name: format!("run-{}", way.name),
                feed: Some(CRUDE),
                besides: match way.heavy {
                    0 => vec![],
                    _ => vec![(PARCELS, parcel)],
                },
                loads: vec![(0, all)],
                yields,
                ..sale(CRUDE)
            })
        };
        let runs = self.ways.iter().map(run);
        let sales = (1..STOCKS.len()).map(|stock| Ok(sale(stock)));
        runs.chain(sales).collect()
    }

    fn horizon(&self, parcels: &[Parcel], parts: i128) -> Result<Horizon, Unpriced> {
        let steps = self.steps();
        let fits = |day: usize, amount: i128| day < steps * STEP_DAYS && amount >= 0;
        let landing: Vec<_> = parcels.iter().map(Parcel::lands).collect();
        let mut known = self.ships.iter().chain(&self.stands).chain(&landing);
        if steps == 0
            || self.hour_kg <= 0
            || !self.prices.len().is_multiple_of(STEP_DAYS)
            || !known.all(|&(day, amount)| fits(day, amount))
        {
            return Err(Unpriced::Weeks);
        }
        let within = |step: usize, list: &[(usize, i128)]| -> i128 {
            let here = list.iter().filter(|(day, _)| day / STEP_DAYS == step);
            here.map(|(_, amount)| amount).sum()
        };
        let hours = (24 * STEP_DAYS) as i128;
        let days = (0..steps).map(|step| {
            let prices = self.price(step);
            let runs = self.ways.iter().map(|_| Offer {
                maximum: Some(hours * self.hour_kg),
                profit: 0,
            });
            let sales = (1..STOCKS.len()).map(|stock| Offer {
                maximum: Some(self.jetty_kg[stock] * STEP_DAYS as i128),
                profit: prices[stock],
            });
            let stands = within(step, &self.stands).min(hours);
            Day {
                limits: vec![(hours - stands) * self.hour_kg],
                arrivals: vec![
                    (CRUDE, within(step, &self.ships)),
                    (PARCELS, within(step, &landing)),
                ],
                offers: runs.chain(sales).collect(),
                marks: [&prices[..], &[0]].concat(),
            }
        });
        let days = days.collect();
        let tank = |name: &str, maximum| Stock {
            name: name.into(),
            minimum: 0,
            maximum,
        };
        let tanks = STOCKS
            .iter()
            .zip(self.room_kg)
            .map(|(stock, room)| tank(stock.name, room));
        let own = parcels.iter().map(|parcel| parcel.kg).sum();
        Ok(Horizon {
            context: Digest32::of("forl.refinery-month.crude.v1", &[]),
            units: vec!["refinery".into()],
            stocks: tanks.chain([tank("parcels", own)]).collect(),
            activities: self.activities(parts)?,
            days,
            opening: [&self.opening_kg[..], &[0]].concat(),
            closing: [&self.ends[..], &[0]].concat(),
            overnight: false,
        })
    }

    /// Cents for a ton in a step: the mean of its days, rounded down.
    fn price(&self, step: usize) -> [i128; STOCKS.len()] {
        let days = &self.prices[step * STEP_DAYS..(step + 1) * STEP_DAYS];
        std::array::from_fn(|stock| {
            let sum: i128 = days.iter().map(|day| day[stock]).sum();
            sum.div_euclid(STEP_DAYS as i128)
        })
    }

    /// The best plan with these parcels, by a proof. `parts` is one of [`PARTS`].
    pub fn plan(&self, parcels: &[Parcel], parts: i128) -> Result<Planned, Unpriced> {
        let horizon = self.horizon(parcels, parts)?;
        let steps = horizon.days.len();
        let window = horizon
            .compile(0..steps, None, &horizon.closing, Yields::Nominal(MILLION))
            .map_err(|why| Unpriced::Unplanned(format!("{why:?}")))?;
        let (attempt, certificate) = solve(&window, PIVOTS);
        let failed = || match &attempt.failed {
            Some(Failure::Solver(
                SolveError::Arithmetic(why) | SolveError::Check(CheckError::Arithmetic(why)),
            )) => Unpriced::Arithmetic(*why),
            other => Unpriced::Unplanned(format!("{other:?}")),
        };
        let certificate = certificate.ok_or_else(failed)?;
        let mut told = Planned {
            parts,
            brings: [Q::ZERO; STOCKS.len()],
            sold_kg: [Q::ZERO; STOCKS.len()],
            full: [0; STOCKS.len()],
            loaded: [0; STOCKS.len()],
            ran: 0,
            left_kg: Q::ZERO,
            window,
            certificate,
        };
        let point = told.certificate.primal().to_vec();
        for (step, day) in horizon.days.iter().enumerate() {
            let moves = told.window.moves(&point, step).expect("a day of the plan");
            let held = told.window.closing(&point, step);
            let held = held.expect("a day of the plan").to_vec();
            let (runs, sales) = moves.split_at(self.ways.len());
            let mut took = Q::ZERO;
            for (amount, activity) in runs.iter().zip(&horizon.activities) {
                took = took.add(amount.mul(activity.loads[0].1)?)?;
            }
            told.ran += usize::from(took == Q::integer(day.limits[0]));
            for stock in 1..STOCKS.len() {
                let (sold, offer) = (sales[stock - 1], day.offers[runs.len() + stock - 1]);
                told.sold_kg[stock] = told.sold_kg[stock].add(sold)?;
                let cash = sold.mul(Q::integer(offer.profit))?;
                told.brings[stock] = told.brings[stock].add(cash)?;
                told.loaded[stock] += usize::from(offer.maximum.map(Q::integer) == Some(sold));
            }
            for stock in 0..STOCKS.len() {
                told.full[stock] += usize::from(held[stock] == Q::integer(self.room_kg[stock]));
            }
            if step + 1 == steps {
                for stock in 0..STOCKS.len() {
                    let worth = held[stock].mul(Q::integer(self.ends[stock]))?;
                    told.brings[stock] = told.brings[stock].add(worth)?;
                }
                told.left_kg = held[PARCELS];
            }
        }
        Ok(told)
    }
}

/// What a parcel may cost.
#[derive(Clone, Debug)]
pub struct Card {
    pub without: Planned,
    pub with: Planned,
    /// Per barrel, delivered: the least and the most that the two proofs leave open.
    pub bid: Bid,
}

/// Plan the weeks with the parcel and without it. `micro_bbl` is its volume in millionths of a barrel.
pub fn card(weeks: &Weeks, parcel: Parcel, micro_bbl: i128) -> Result<Card, Unpriced> {
    let parcels = [&weeks.committed[..], &[parcel]].concat();
    finest(|at| {
        let without = weeks.plan(&weeks.committed, PARTS[at])?;
        let with = weeks.plan(&parcels, PARTS[at])?;
        let bid = bid(&without, &with, micro_bbl)?;
        Ok(Card { without, with, bid })
    })
}

/// What the plan with the parcel earns more, for a barrel of it.
pub fn bid(without: &Planned, with: &Planned, micro_bbl: i128) -> Result<Bid, Unpriced> {
    let bounds = |plan: &Planned| -> Result<[i128; 2], Unpriced> {
        let micro = |money: Q| money.mul(Q::integer(MICRO_USD));
        let most = plan.certificate.upper();
        let most = most.ok_or_else(|| Unpriced::Unplanned("no finite bound".into()))?;
        let least = micro(plan.certificate.lower())?.floor();
        Ok([least, micro(most)?.ceil()])
    };
    let terms = Terms {
        quantity_micro_bbl: micro_bbl,
        quote_micro_usd_per_bbl: 0,
        freight: Freight::Delivered,
        risk_micro_usd: 0,
        tick_micro_usd_per_bbl: 10_000,
    };
    price_bounds(bounds(without)?, bounds(with)?, terms).map_err(Unpriced::Bid)
}

/// What so much oil fills, in millionths of a barrel: 42 US gallons at 60 °F, where water weighs 999.016 kg/m³.
pub fn micro_bbl(kg: i128, specific_gravity: f64) -> i128 {
    let kg_a_barrel = specific_gravity * 999.016 * 0.158_987_294_928;
    (kg as f64 / kg_a_barrel * 1e6).round() as i128
}

impl Card {
    /// What the parcel changes in what each stock brings, thousandths of a cent. The first is the usual crude that it leaves in the tank. Together they
    /// are what the plan with the parcel earns more.
    pub fn terms(&self) -> Result<[Q; STOCKS.len()], Arithmetic> {
        let mut terms = [Q::ZERO; STOCKS.len()];
        for (stock, term) in terms.iter_mut().enumerate() {
            *term = self.with.brings[stock].sub(self.without.brings[stock])?;
        }
        Ok(terms)
    }
}

pub fn list(items: impl IntoIterator<Item = impl ToString>) -> String {
    let items: Vec<_> = items.into_iter().map(|item| item.to_string()).collect();
    format!("[{}]", items.join(","))
}

/// A fraction as Python reads it.
fn exact(amount: &Q) -> String {
    format!("\"{}/{}\"", amount.num(), amount.den())
}

impl Planned {
    /// What was done in each step, and what a ton in each tank is worth at its end.
    fn told(&self) -> String {
        let point = self.certificate.primal();
        let moves = self.window.days().map(|step| {
            let moves = self.window.moves(point, step).expect("a day of the plan");
            list(moves.iter().map(exact))
        });
        // The solver's own order: the refinery's hours first, and then one row for each stock.
        let rows = self.certificate.dual().chunks(PARCELS + 2);
        let worths = rows.map(|step| {
            let worths = step[1..].iter().map(|worth| {
                let worth = worth.mul(Q::integer(WORTHS)).expect("a small worth");
                worth.floor()
            });
            list(worths)
        });
        format!("{{\"moves\":{},\"worths\":{}}}", list(moves), list(worths))
    }
}

/// A card in one line: what its prices are, whether they decide, and all that `scripts/verify/check_card.py` needs to find its value and its terms again without FORL.
///
/// Masses are kilograms and prices cents for a ton, so a kilogram times a price is thousandths of a cent.
pub fn told(
    prices: &str,
    decides: bool,
    weeks: &Weeks,
    parcel: Parcel,
    gravity: f64,
    card: &Card,
) -> Result<String, Arithmetic> {
    let ways = weeks.ways.iter().map(|way| {
        let made =
            (1..STOCKS.len()).map(|stock| way.millionths(stock, weeks.hour_kg, card.with.parts));
        let (name, heavy) = (quoted(&way.name), way.heavy);
        let made = list(made);
        format!("{{\"way\":{name},\"heavy\":{heavy},\"millionths\":{made}}}")
    });
    let pairs = |pairs: &[(usize, i128)]| {
        let each = pairs.iter();
        list(each.map(|(day, amount)| format!("[{day},{amount}]")))
    };
    let bought = weeks.committed.iter().map(|one| (one.day, one.kg));
    let terms = card.terms()?;
    let terms = terms.iter().zip(&STOCKS).map(|(term, stock)| {
        // Down to a hundredth of a cent.
        let hundredths = term.div(Q::integer(10))?.floor();
        let dollars = hundredths as f64 / 1e4;
        Ok(format!("{}:{dollars:.4}", quoted(stock.name)))
    });
    let terms = terms.collect::<Result<Vec<_>, Arithmetic>>()?;
    let bounds = card.bid.p_star_bounds().map(|rate| {
        let (above, below) = rate.as_ratio();
        format!("{:.6}", above as f64 / below as f64 / 1e6)
    });
    let named = |steps: &[usize; STOCKS.len()]| {
        let some = steps.iter().zip(&STOCKS).filter(|(steps, _)| **steps > 0);
        let some = some.map(|(steps, stock)| format!("{}:{steps}", quoted(stock.name)));
        format!("{{{}}}", some.collect::<Vec<_>>().join(","))
    };
    let binds = [&card.without, &card.with].map(|plan| {
        format!(
            "{{\"steps_that_ran_through\":{},\"tank_full_at_the_end_of_steps\":{},\"jetty_loaded_all_it_can_in_steps\":{}}}",
            plan.ran,
            named(&plan.full),
            named(&plan.loaded)
        )
    });
    let left = card.with.left_kg;
    let parts = [
        format!("\"prices_are\":{}", quoted(prices)),
        format!("\"decides\":{decides}"),
        format!("\"parcel\":[{},{}]", parcel.day, parcel.kg),
        format!("\"specific_gravity\":{gravity}"),
        format!("\"micro_bbl\":{}", micro_bbl(parcel.kg, gravity)),
        format!("\"usd_a_barrel\":{}", list(bounds)),
        format!("\"terms_usd\":{{{}}}", terms.join(",")),
        format!("\"left_of_the_parcels_kg\":{}", exact(&left)),
        format!("\"binds\":{}", list(binds)),
        format!("\"step_days\":{STEP_DAYS}"),
        format!("\"hour_kg\":{}", weeks.hour_kg),
        format!("\"parts\":{}", card.with.parts),
        format!("\"ways\":{}", list(ways)),
        format!("\"room_kg\":{}", list(weeks.room_kg)),
        format!("\"opens_kg\":{}", list(weeks.opening_kg)),
        format!("\"jetty_kg\":{}", list(weeks.jetty_kg)),
        format!("\"prices\":{}", list(weeks.prices.iter().map(list))),
        format!("\"ends\":{}", list(weeks.ends)),
        format!("\"ships\":{}", pairs(&weeks.ships)),
        format!("\"stands\":{}", pairs(&weeks.stands)),
        format!("\"bought\":{}", pairs(&bought.collect::<Vec<_>>())),
        format!("\"without\":{}", card.without.told()),
        format!("\"with\":{}", card.with.told()),
    ];
    Ok(format!("{{{}}}", parts.join(",")))
}
