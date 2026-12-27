//! A few days of a small plant as one linear problem (RC-32).
//!
//! Stocks are counted in whole units, money in whole price units. A column is
//! one activity on one day, or the stock at the end of a day. Only stocks
//! cross from one window to the next. A window starts from known stock, or
//! from stock that it buys at given prices.
//!
//! That is what bounds a season too long to solve at once. Cut it into
//! windows, and let each one sell its closing stock at the prices at which
//! the next one buys. In a true plan these payments cancel, whatever the
//! prices are, so the windows' separate best results add up to at least the
//! best season. A bad price makes this ceiling loose, never wrong.

use crate::{Arithmetic, Digest32, Encoder, ModelError, Problem, Q, Row, Sense, Variable};
use std::ops::Range;

#[derive(Clone, Debug)]
pub struct Stock {
    pub name: String,
    pub minimum: i128,
    pub maximum: i128,
}

/// What one unit of an activity yields, as a best estimate and as limits.
#[derive(Clone, Copy, Debug)]
pub struct Yield {
    /// None leaves the plant, as fuel or as loss.
    pub stock: Option<usize>,
    pub low: Q,
    pub nominal: Q,
    pub high: Q,
}

impl Yield {
    pub fn exact(stock: usize, amount: Q) -> Self {
        Self {
            stock: Some(stock),
            low: amount,
            nominal: amount,
            high: amount,
        }
    }
}

/// A run draws one unit of feed and splits it. A purchase has no feed, and a
/// sale has no yields.
#[derive(Clone, Debug)]
pub struct Activity {
    pub name: String,
    pub feed: Option<usize>,
    /// Drawn from other stocks for each unit of feed, as hydrogen is.
    pub besides: Vec<(usize, Q)>,
    /// Days from a purchase to its delivery.
    pub lead: usize,
    /// Capacity taken for each unit, by unit of the plant.
    pub loads: Vec<(usize, Q)>,
    pub yields: Vec<Yield>,
}

#[derive(Clone, Copy, Debug)]
pub struct Offer {
    pub maximum: Option<i128>,
    /// Earned for each unit. A cost is negative.
    pub profit: i128,
}

#[derive(Clone, Debug)]
pub struct Day {
    /// Capacity of each unit of the plant: zero in an outage.
    pub limits: Vec<i128>,
    /// Cargoes bought before the first day, by stock.
    pub arrivals: Vec<(usize, i128)>,
    /// One for each activity.
    pub offers: Vec<Offer>,
    /// Market price of each stock.
    pub marks: Vec<i128>,
}

#[derive(Clone, Debug)]
pub struct Horizon {
    /// Pins the plant's revision, the units and the price basis.
    pub context: Digest32,
    pub units: Vec<String>,
    pub stocks: Vec<Stock>,
    pub activities: Vec<Activity>,
    pub days: Vec<Day>,
    pub opening: Vec<i128>,
    /// What each stock is worth after the last day.
    pub closing: Vec<i128>,
    /// A day draws only on what the day before left above the minimum. What
    /// is made or lands in between has to wait.
    pub overnight: bool,
}

/// Which yields a problem uses, on a grid of one part in so many.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Yields {
    /// The best estimate, to the nearest step. The plant checks the moves, so
    /// a planner needs no bound.
    Nominal(i128),
    /// Any split within the limits, which are rounded outward.
    Limits(i128),
}

impl Yields {
    pub const PLANNER: Self = Self::Nominal(1000);
    pub const CEILING: Self = Self::Limits(1000);

    fn range(self, y: &Yield) -> Result<(Q, Q), Arithmetic> {
        let on = |q: Q, grid| q.mul(Q::integer(grid));
        Ok(match self {
            Self::Nominal(grid) => {
                let q = Q::new(on(y.nominal, grid)?.round_even(), grid)?;
                (q, q)
            }
            Self::Limits(grid) => (
                Q::new(on(y.low, grid)?.floor(), grid)?,
                Q::new(on(y.high, grid)?.ceil(), grid)?,
            ),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HorizonError {
    /// The days, or the prices at one of their ends, do not fit the horizon.
    Window,
    Grid,
    Stock(usize),
    Activity(usize),
    Day(usize),
    /// An order that earns money and arrives after the last day. Leaving it
    /// out would lower the ceiling.
    LateOrder {
        day: usize,
        activity: usize,
    },
    Arithmetic(Arithmetic),
    Model(ModelError),
}

impl From<Arithmetic> for HorizonError {
    fn from(e: Arithmetic) -> Self {
        Self::Arithmetic(e)
    }
}

/// The problem of some consecutive days, and where to find its answers.
#[derive(Clone, Debug)]
pub struct Window {
    problem: Problem,
    days: Range<usize>,
    /// By day of the order, then by activity. An order that arrives after
    /// the window has no column.
    moves: Vec<Vec<Option<usize>>>,
    /// First closing-stock column and first balance row of each day.
    stocks: Vec<(usize, usize)>,
    width: usize,
}

impl Window {
    pub fn problem(&self) -> &Problem {
        &self.problem
    }
    pub fn days(&self) -> Range<usize> {
        self.days.clone()
    }

    /// The column of an activity that is started on `day`.
    pub fn column(&self, day: usize, activity: usize) -> Option<usize> {
        let day = self.moves.get(day.checked_sub(self.days.start)?)?;
        day.get(activity).copied().flatten()
    }

    /// Amount of each activity started on `day`.
    pub fn moves(&self, primal: &[Q], day: usize) -> Option<Vec<Q>> {
        self.moves
            .get(day.checked_sub(self.days.start)?)?
            .iter()
            .map(|&column| column.map_or(Some(Q::ZERO), |j| primal.get(j).copied()))
            .collect()
    }

    /// Stock at the end of `day`.
    pub fn closing<'a>(&self, primal: &'a [Q], day: usize) -> Option<&'a [Q]> {
        let &(column, _) = self.stocks.get(day.checked_sub(self.days.start)?)?;
        primal.get(column..column + self.width)
    }

    /// What one more unit of each stock at the end of `day` is worth to the
    /// plan, in whole price units: the multipliers of its balance rows.
    pub fn values(&self, dual: &[Q], day: usize) -> Option<Vec<i128>> {
        let &(_, row) = self.stocks.get(day.checked_sub(self.days.start)?)?;
        let prices = dual.get(row..row + self.width)?;
        Some(prices.iter().map(|price| price.round_even()).collect())
    }
}

impl Activity {
    /// What one unit of feed draws in all.
    fn drawn(&self) -> Result<Q, Arithmetic> {
        self.besides
            .iter()
            .try_fold(Q::ONE, |sum, &(_, n)| sum.add(n))
    }
}

impl Horizon {
    /// Prices for the stock left when a window ends before day `end`.
    pub fn marks(&self, end: usize) -> &[i128] {
        self.days.get(end).map_or(&self.closing, |day| &day.marks)
    }

    fn validate(&self) -> Result<(), HorizonError> {
        use HorizonError::*;
        let stocks = self.stocks.len();
        if self.opening.len() != stocks || self.closing.len() != stocks {
            return Err(Window);
        }
        for (i, s) in self.stocks.iter().enumerate() {
            if s.minimum < 0 || s.maximum < s.minimum {
                return Err(Stock(i));
            }
        }
        for (a, activity) in self.activities.iter().enumerate() {
            let (mut low, mut high, mut fixed) = (Q::ZERO, Q::ZERO, true);
            for y in &activity.yields {
                let ordered = Q::ZERO <= y.low && y.low <= y.nominal && y.nominal <= y.high;
                if !ordered || y.stock.is_some_and(|i| i >= stocks) {
                    return Err(Activity(a));
                }
                (low, high) = (low.add(y.low)?, high.add(y.high)?);
                fixed &= y.low == y.high && y.stock.is_some();
            }
            let bad_load = |&(unit, load): &(usize, Q)| unit >= self.units.len() || load < Q::ZERO;
            let bad_draw = |&(i, n): &(usize, Q)| i >= stocks || n < Q::ZERO;
            let drawn = activity.drawn()?;
            let fits = match activity.feed {
                // A run neither makes nor loses mass.
                Some(feed) => {
                    let whole = activity.yields.is_empty() || (low <= drawn && drawn <= high);
                    let other = |&(i, _): &(usize, Q)| i != feed;
                    feed < stocks
                        && whole
                        && activity.lead == 0
                        && activity.besides.iter().all(other)
                        && !activity.besides.iter().any(bad_draw)
                }
                None => {
                    fixed
                        && activity.besides.is_empty()
                        && (activity.lead == 0 || activity.loads.is_empty())
                }
            };
            if !fits || activity.loads.iter().any(bad_load) {
                return Err(Activity(a));
            }
        }
        for (t, day) in self.days.iter().enumerate() {
            if day.limits.len() != self.units.len()
                || day.offers.len() != self.activities.len()
                || day.marks.len() != stocks
                || day.limits.iter().any(|&limit| limit < 0)
                || day.offers.iter().any(|o| o.maximum.is_some_and(|m| m < 0))
                || day.arrivals.iter().any(|&(i, n)| i >= stocks || n < 0)
            {
                return Err(Day(t));
            }
            for (a, (offer, activity)) in day.offers.iter().zip(&self.activities).enumerate() {
                if offer.profit > 0 && t + activity.lead >= self.days.len() {
                    return Err(LateOrder {
                        day: t,
                        activity: a,
                    });
                }
            }
        }
        Ok(())
    }

    /// The problem of `days`. Without prices for its opening stock it starts
    /// from the stock on hand, which only the first day can do. An order
    /// belongs to the window in which it arrives and is paid for there, so
    /// that no window has to know what another one ordered.
    pub fn compile(
        &self,
        days: Range<usize>,
        opening: Option<&[i128]>,
        closing: &[i128],
        yields: Yields,
    ) -> Result<Window, HorizonError> {
        self.validate()?;
        let width = self.stocks.len();
        if days.is_empty()
            || days.end > self.days.len()
            || closing.len() != width
            || opening.map_or(days.start != 0, |prices| prices.len() != width)
        {
            return Err(HorizonError::Window);
        }
        let (kind, grid) = match yields {
            Yields::Nominal(grid) => (0, grid),
            Yields::Limits(grid) => (1, grid),
        };
        if grid < 1 {
            return Err(HorizonError::Grid);
        }
        let minus = Q::integer(-1);
        let mut columns = Vec::new();
        let mut rows = Vec::new();
        let mut held = vec![None; width];
        for (i, price) in opening.into_iter().flatten().enumerate() {
            held[i] = Some(columns.len());
            columns.push(Variable {
                name: format!("opening.{}", self.stocks[i].name),
                lower: Q::integer(self.stocks[i].minimum),
                upper: Some(Q::integer(self.stocks[i].maximum)),
                profit: Q::integer(*price).neg()?,
            });
        }
        let mut moves = vec![vec![None; self.activities.len()]; days.len()];
        let mut stocks = Vec::with_capacity(days.len());
        for day in days.clone() {
            let limits = rows.len();
            for (unit, &limit) in self.units.iter().zip(&self.days[day].limits) {
                rows.push(Row {
                    name: format!("{day}.limit.{unit}"),
                    sense: Sense::AtMost,
                    terms: Vec::new(),
                    rhs: Q::integer(limit),
                });
            }
            let mut drawn = vec![Vec::new(); width];
            for (a, activity) in self.activities.iter().enumerate() {
                let Some(ordered) = day.checked_sub(activity.lead) else {
                    continue;
                };
                let offer = self.days[ordered].offers[a];
                let run = columns.len();
                columns.push(Variable {
                    name: format!("{ordered}.{}", activity.name),
                    lower: Q::ZERO,
                    upper: offer.maximum.map(Q::integer),
                    profit: Q::integer(offer.profit),
                });
                if let Some(ordered) = ordered.checked_sub(days.start) {
                    moves[ordered][a] = Some(run);
                }
                if let Some(feed) = activity.feed {
                    drawn[feed].push((run, Q::ONE));
                }
                for &(stock, amount) in &activity.besides {
                    drawn[stock].push((run, amount));
                }
                for &(unit, load) in &activity.loads {
                    rows[limits + unit].terms.push((run, load));
                }
                // The part of the feed that reaches a stock, and the limits
                // of the part that reaches none.
                let mut kept = Vec::new();
                let mut fixed = Q::ZERO;
                let mut lost = (Q::ZERO, Q::ZERO);
                for y in &activity.yields {
                    let (low, high) = yields.range(y)?;
                    let Some(stock) = y.stock else {
                        lost = (lost.0.add(low)?, lost.1.add(high)?);
                        continue;
                    };
                    if low == high {
                        fixed = fixed.add(low)?;
                        drawn[stock].push((run, low.neg()?));
                        continue;
                    }
                    let output = columns.len();
                    let name = format!("{day}.{}.{}", activity.name, self.stocks[stock].name);
                    for (side, terms) in [
                        ("low", vec![(run, low), (output, minus)]),
                        ("high", vec![(output, Q::ONE), (run, high.neg()?)]),
                    ] {
                        rows.push(Row {
                            name: format!("{name}.{side}"),
                            sense: Sense::AtMost,
                            terms,
                            rhs: Q::ZERO,
                        });
                    }
                    columns.push(Variable {
                        name,
                        lower: Q::ZERO,
                        upper: None,
                        profit: Q::ZERO,
                    });
                    drawn[stock].push((output, minus));
                    kept.push(output);
                }
                if kept.is_empty() {
                    continue;
                }
                // Mass: what is kept and what is lost add up to the feed.
                for (side, loss, sign) in [("most", lost.0, Q::ONE), ("least", lost.1, minus)] {
                    let share = fixed.add(loss)?.sub(activity.drawn()?)?;
                    let mut terms = vec![(run, share.mul(sign)?)];
                    terms.extend(kept.iter().map(|&output| (output, sign)));
                    rows.push(Row {
                        name: format!("{day}.{}.kept.{side}", activity.name),
                        sense: Sense::AtMost,
                        terms,
                        rhs: Q::ZERO,
                    });
                }
            }
            let overnight = if self.overnight { width } else { 0 };
            for (i, stock) in self.stocks.iter().enumerate().take(overnight) {
                // Only a draw has a positive term.
                let draws = drawn[i].iter().filter(|(_, n)| *n > Q::ZERO);
                let mut terms: Vec<_> = draws.copied().collect();
                let mut left = Q::integer(stock.minimum).neg()?;
                match held[i] {
                    Some(before) => terms.push((before, minus)),
                    None => left = left.add(Q::integer(self.opening[i]))?,
                }
                rows.push(Row {
                    name: format!("{day}.overnight.{}", stock.name),
                    sense: Sense::AtMost,
                    terms,
                    rhs: left,
                });
            }
            stocks.push((columns.len(), rows.len()));
            for (i, stock) in self.stocks.iter().enumerate() {
                let mut terms = std::mem::take(&mut drawn[i]);
                let mut rhs = Q::ZERO;
                for &(into, amount) in &self.days[day].arrivals {
                    if into == i {
                        rhs = rhs.add(Q::integer(amount))?;
                    }
                }
                match held[i] {
                    Some(before) => terms.push((before, minus)),
                    None => rhs = rhs.add(Q::integer(self.opening[i]))?,
                }
                held[i] = Some(columns.len());
                terms.push((columns.len(), Q::ONE));
                columns.push(Variable {
                    name: format!("{day}.stock.{}", stock.name),
                    lower: Q::integer(stock.minimum),
                    upper: Some(Q::integer(stock.maximum)),
                    profit: Q::integer(if day + 1 == days.end { closing[i] } else { 0 }),
                });
                rows.push(Row {
                    name: format!("{day}.balance.{}", stock.name),
                    sense: Sense::Equal,
                    terms,
                    rhs,
                });
            }
        }
        let mut pins = Encoder::new();
        pins.field(self.context.as_bytes());
        pins.field(&(days.start as u64).to_le_bytes());
        pins.field(&(days.end as u64).to_le_bytes());
        pins.field(&[kind]);
        pins.field(&grid.to_le_bytes());
        let context = Digest32::of("forl.plan.horizon.v1", &pins.into_bytes());
        Ok(Window {
            problem: Problem::new(context, columns, rows).map_err(HorizonError::Model)?,
            days,
            moves,
            stocks,
            width,
        })
    }
}
