//! Plan against actual: what a season earned, and why that is not what was
//! planned (RC-10.2).
//!
//! contribution = sales - purchases + closing stock - opening stock
//!
//! Stock counts at one value for each stock and grade, fixed before the
//! season. So a manager who empties the tanks at that value gains nothing.
//!
//! Five causes separate the plan from the season: price, yield, volume,
//! timing and quality. Each can be taken from the plan or from the season,
//! which gives 32 contributions. The share of a cause depends on what was
//! changed before it, so every share comes with its range over all 120 orders.

use crate::{Arithmetic, Q};
use std::collections::VecDeque;

/// The causes, in the order in which `Part::in_order` changes them.
pub const CAUSES: [&str; 5] = ["price", "yield", "volume", "timing", "quality"];
const PRICE: usize = 0;
const YIELD: usize = 1;
const VOLUME: usize = 2;
const TIMING: usize = 3;
const QUALITY: usize = 4;
const ALL: usize = (1 << CAUSES.len()) - 1;

/// Money for one unit of mass: on specification, and off it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Line {
    pub good: i128,
    pub off: i128,
}

impl Line {
    /// One price for both grades.
    pub const fn flat(price: i128) -> Self {
        Self {
            good: price,
            off: price,
        }
    }
    const fn of(self, good: bool) -> i128 {
        if good { self.good } else { self.off }
    }
}

/// A frozen price table. A stock without a line refuses the season.
#[derive(Clone, Debug)]
pub struct Prices {
    /// By day and stock.
    pub trade: Vec<Vec<Option<Line>>>,
    pub opening: Vec<Option<Line>>,
    pub closing: Vec<Option<Line>>,
}

/// A mass that was bought (positive) or sold (negative).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Trade {
    pub day: usize,
    pub stock: usize,
    pub mass: i128,
    pub good: bool,
}

/// All that ran in one way: the feed, and by how much each unit of it
/// changes every stock. The feed's own stock changes by -1.
#[derive(Clone, Debug)]
pub struct Run {
    pub feed: i128,
    pub change: Vec<Q>,
}

impl Run {
    /// A run that was measured: by how much it changed each stock in all.
    /// Without feed there is no part of it to state, so nothing may change.
    pub fn measured(feed: i128, changed: &[i128]) -> Result<Self, GapError> {
        if feed == 0
            && let Some(stock) = changed.iter().position(|&mass| mass != 0)
        {
            return Err(GapError::NoFeed(stock));
        }
        let part = |&mass: &i128| match feed {
            0 => Ok(Q::ZERO),
            _ => Q::new(mass, feed),
        };
        Ok(Self {
            feed,
            change: changed.iter().map(part).collect::<Result<_, _>>()?,
        })
    }
}

/// What happened, or what was planned to happen.
#[derive(Clone, Debug)]
pub struct Season {
    pub opening: Vec<i128>,
    pub trades: Vec<Trade>,
    /// The same ways to run in the plan and in the season.
    pub runs: Vec<Run>,
    /// Whether each stock is on specification at the start and at the end.
    pub good: [Vec<bool>; 2],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GapError {
    /// The plan and the season do not have the same stocks or runs.
    Shape,
    /// No value line for this stock.
    NoValue(usize),
    /// This stock changed in a run without any feed.
    NoFeed(usize),
    /// A day without a price table.
    NoPrice { day: usize },
    /// A denominator past the declared size.
    TooLarge(i128),
    Arithmetic(Arithmetic),
}

impl From<Arithmetic> for GapError {
    fn from(error: Arithmetic) -> Self {
        Self::Arithmetic(error)
    }
}

/// What one cause did to the contribution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Part {
    pub cause: &'static str,
    /// With every cause before it in `CAUSES` already changed.
    pub in_order: Q,
    /// The mean over all orders.
    pub shapley: Q,
    /// The least and the most over all orders.
    pub range: (Q, Q),
}

impl Part {
    /// Even the sign depends on the order.
    pub fn order_dependent(&self) -> bool {
        self.range.0 < Q::ZERO && self.range.1 > Q::ZERO
    }
}

#[derive(Clone, Debug)]
pub struct Account {
    pub planned: Q,
    pub realised: Q,
    pub parts: Vec<Part>,
    pub largest_denominator: i128,
}

impl Account {
    pub fn gap(&self) -> Result<Q, Arithmetic> {
        self.realised.sub(self.planned)
    }
}

/// A mass as planned and as it happened. The first unit sold fills the first
/// unit planned, so a sale that is late stays one sale with two days. What
/// one side lacks has no mass there, and takes the other's day and grade.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Match {
    pub stock: usize,
    pub mass: [i128; 2],
    pub day: [usize; 2],
    pub good: [bool; 2],
}

fn matches(planned: &[Trade], actual: &[Trade], stocks: usize) -> Vec<Match> {
    let mut found = Vec::new();
    for (stock, sign) in (0..stocks).flat_map(|stock| [(stock, 1), (stock, -1)]) {
        let [mut plan, mut real] = [planned, actual].map(|trades| {
            let own = |trade: &&Trade| trade.stock == stock && trade.mass.signum() == sign;
            let mut own: Vec<_> = trades.iter().filter(own).copied().collect();
            own.sort_by_key(|trade| trade.day);
            VecDeque::from(own)
        });
        while let Some(either) = plan.front().or(real.front()).copied() {
            let (p, a) = (plan.front().copied(), real.front().copied());
            let mass = match (p, a) {
                (Some(p), Some(a)) => p.mass.abs().min(a.mass.abs()) * sign,
                _ => either.mass,
            };
            found.push(Match {
                stock,
                mass: [p, a].map(|side| side.map_or(0, |_| mass)),
                day: [p, a].map(|side| side.unwrap_or(either).day),
                good: [p, a].map(|side| side.unwrap_or(either).good),
            });
            for side in [&mut plan, &mut real] {
                if let Some(front) = side.front_mut() {
                    front.mass -= mass;
                    if front.mass == 0 {
                        side.pop_front();
                    }
                }
            }
        }
    }
    found
}

/// The plan and the season side by side.
struct Pair<'a> {
    prices: [&'a Prices; 2],
    seasons: [&'a Season; 2],
    trades: Vec<Match>,
}

impl Pair<'_> {
    /// The contribution when the causes in the set `actual` are as they
    /// happened and the others as planned.
    fn contribution(&self, actual: usize) -> Result<Q, GapError> {
        let side = |cause: usize| (actual >> cause) & 1;
        let prices = self.prices[side(PRICE)];
        let (volume, yields, quality) = (side(VOLUME), side(YIELD), side(QUALITY));
        let line = |lines: &[Option<Line>], stock: usize| {
            lines
                .get(stock)
                .copied()
                .flatten()
                .ok_or(GapError::NoValue(stock))
        };
        let opening = &self.seasons[volume].opening;
        let mut held: Vec<Q> = opening.iter().map(|&mass| Q::integer(mass)).collect();
        let mut money = Q::ZERO;
        let mut earn = |mass: Q, price: i128| -> Result<(), Arithmetic> {
            money = money.add(mass.mul(Q::integer(price))?)?;
            Ok(())
        };
        for trade in &self.trades {
            let (day, mass) = (trade.day[side(TIMING)], Q::integer(trade.mass[volume]));
            let table = prices.trade.get(day).ok_or(GapError::NoPrice { day })?;
            let price = line(table, trade.stock)?.of(trade.good[quality]);
            earn(mass.neg()?, price)?;
            held[trade.stock] = held[trade.stock].add(mass)?;
        }
        for (r, run) in self.seasons[volume].runs.iter().enumerate() {
            // Nobody knows the yields of what never ran, so it keeps the others.
            let known = match self.seasons[yields].runs[r].feed {
                0 => 1 - yields,
                _ => yields,
            };
            let change = &self.seasons[known].runs[r].change;
            for (stock, &part) in held.iter_mut().zip(change) {
                *stock = stock.add(part.mul(Q::integer(run.feed))?)?;
            }
        }
        let good = &self.seasons[quality].good;
        for (stock, &left) in held.iter().enumerate() {
            earn(left, line(&prices.closing, stock)?.of(good[1][stock]))?;
            let before = Q::integer(-opening[stock]);
            earn(before, line(&prices.opening, stock)?.of(good[0][stock]))?;
        }
        Ok(money)
    }
}

impl Season {
    fn fits(&self, stocks: usize, runs: usize) -> bool {
        let good = self.good.iter().all(|good| good.len() == stocks);
        let run = |run: &Run| run.change.len() == stocks && run.feed >= 0;
        good && self.opening.len() == stocks
            && self.runs.len() == runs
            && self.runs.iter().all(run)
            && self.trades.iter().all(|trade| trade.stock < stocks)
    }

    /// What is left of each stock.
    pub fn closing(&self) -> Result<Vec<Q>, Arithmetic> {
        let mut held: Vec<Q> = self.opening.iter().map(|&mass| Q::integer(mass)).collect();
        for trade in &self.trades {
            held[trade.stock] = held[trade.stock].add(Q::integer(trade.mass))?;
        }
        for run in &self.runs {
            for (stock, part) in held.iter_mut().zip(&run.change) {
                *stock = stock.add(part.mul(Q::integer(run.feed))?)?;
            }
        }
        Ok(held)
    }

    /// What this season is worth at these prices.
    pub fn contribution(&self, prices: &Prices) -> Result<Q, GapError> {
        if !self.fits(self.opening.len(), self.runs.len()) {
            return Err(GapError::Shape);
        }
        let trades = matches(&self.trades, &self.trades, self.opening.len());
        Pair {
            prices: [prices; 2],
            seasons: [self; 2],
            trades,
        }
        .contribution(0)
    }
}

/// How the planned trades and the ones that happened belong together.
pub fn matched(planned: &Season, actual: &Season) -> Vec<Match> {
    matches(&planned.trades, &actual.trades, planned.opening.len())
}

/// Split the gap between a plan and a season into its five causes. Refuses
/// if a denominator grows past `largest`.
pub fn account(
    planned: (&Season, &Prices),
    actual: (&Season, &Prices),
    largest: i128,
) -> Result<Account, GapError> {
    let (stocks, runs) = (planned.0.opening.len(), planned.0.runs.len());
    if !planned.0.fits(stocks, runs) || !actual.0.fits(stocks, runs) {
        return Err(GapError::Shape);
    }
    let pair = Pair {
        prices: [planned.1, actual.1],
        seasons: [planned.0, actual.0],
        trades: matched(planned.0, actual.0),
    };
    let mut seen = 1;
    let mut small = |q: Q| {
        seen = seen.max(q.den());
        if q.den() > largest {
            return Err(GapError::TooLarge(q.den()));
        }
        Ok(q)
    };
    let worth = (0..=ALL)
        .map(|set| small(pair.contribution(set)?))
        .collect::<Result<Vec<_>, _>>()?;
    let mut parts = Vec::new();
    for (k, cause) in CAUSES.into_iter().enumerate() {
        let changes = |set: usize| worth[set | 1 << k].sub(worth[set]);
        let before = (1 << k) - 1;
        let mut shapley = Q::ZERO;
        let mut range: Option<(Q, Q)> = None;
        for set in (0..=ALL).filter(|set| set & 1 << k == 0) {
            let change = changes(set)?;
            // Of the 120 orders, so many change exactly this set first.
            let orders = [24, 6, 4, 6, 24][set.count_ones() as usize];
            shapley = shapley.add(change.mul(Q::new(orders, 120)?)?)?;
            range = Some(range.map_or((change, change), |(low, high)| {
                (low.min(change), high.max(change))
            }));
        }
        parts.push(Part {
            cause,
            in_order: changes(before)?,
            shapley: small(shapley)?,
            range: range.unwrap_or((Q::ZERO, Q::ZERO)),
        });
    }
    Ok(Account {
        planned: worth[0],
        realised: worth[ALL],
        parts,
        largest_denominator: seen,
    })
}
