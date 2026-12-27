//! Plan the next days of a small plant, and bound its whole season (RC-32).
//!
//! Both use the exact solver on `forl_plan::horizon` windows. Exact fractions
//! can overflow and a search can run out of its budget, so a plan falls back
//! to fewer days and a ceiling to smaller blocks. Both report the attempts
//! that failed, and neither ever falls back to floating point.
//!
//! A tower can run in more ways than one table holds. [`Among`] solves with a
//! few of them and brings in others only where they pay. Its answer is checked
//! against the problem that has them all.

use crate::check::{Certificate, CheckError, check};
use crate::{Budget, MAX_CELLS, Outcome, Reference, SolveError, table};
use forl_plan::horizon::{Horizon, HorizonError, Window, Yields};
use forl_plan::{Problem, Q, Row, Solve};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// Days on each side of a cut in the problem that prices its stocks.
const AROUND_A_CUT: usize = 5;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Failure {
    Solver(SolveError),
    /// The rows that cannot all hold, by the solver's proof.
    Infeasible(Vec<String>),
    Unbounded,
}

#[derive(Clone, Debug)]
pub struct Attempt {
    pub days: Range<usize>,
    pub columns: usize,
    pub rows: usize,
    pub pivots: u64,
    pub failed: Option<Failure>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Refusal {
    Horizon(HorizonError),
    /// The table for so many days would pass the solver's limit.
    TooLong {
        days: usize,
        cells: Option<usize>,
        largest: usize,
    },
    /// One day alone has no finite bound, so the season has no ceiling.
    NoBound {
        day: usize,
        failure: Failure,
    },
}

impl From<HorizonError> for Refusal {
    fn from(e: HorizonError) -> Self {
        Self::Horizon(e)
    }
}

/// Activities that stand in for one another, such as the settings of one
/// tower. A window is solved with the first of them alone. The prices of that
/// answer say what a unit of each of the others would add on each day, and
/// the one that adds most comes in, until none adds anything. The rows never
/// change, so the last prices prove the answer for all the activities.
#[derive(Clone, Copy, Debug)]
pub struct Among<'a> {
    /// By their numbers in the horizon. With fewer than two, every column is
    /// there from the start.
    pub choices: &'a [usize],
    pub pivots: u64,
}

impl Among<'_> {
    /// Solve one window within the pivots. The certificate is the checker's
    /// own, for the whole window. The attempt has the columns of the last
    /// table and the pivots of all of them.
    pub fn solve(&self, window: &Window) -> (Attempt, Option<Certificate>) {
        let problem = window.problem();
        let others = |day| {
            let others = self.choices.iter().skip(1);
            others.filter_map(move |&choice| window.column(day, choice))
        };
        let mut out: BTreeSet<_> = window.days().flat_map(others).collect();
        let mut budget = Budget::new(self.pivots);
        let (outcome, columns) = loop {
            let kept: Vec<_> = (0..problem.variables().len())
                .filter(|j| !out.contains(j))
                .collect();
            if out.is_empty() {
                break (Reference.solve(problem, &mut budget), kept.len());
            }
            let found = match Reference.solve(&part(problem, &kept), &mut budget) {
                Ok(Outcome::Optimal(found)) => whole(problem, &kept, &found),
                // It may take one of the others to make it feasible.
                Ok(Outcome::Infeasible { .. }) => {
                    out.clear();
                    continue;
                }
                other => break (other, kept.len()),
            };
            let certificate = match found {
                Ok(certificate) => certificate,
                Err(e) => break (Err(e.into()), kept.len()),
            };
            let adds = |j: usize| {
                let column = &problem.variables()[j];
                let open = column.upper.is_none_or(|most| column.lower < most);
                let adds = certificate.reduced_costs()[j];
                (out.contains(&j) && open && adds > Q::ZERO).then_some((adds, Reverse(j)))
            };
            let best = |day| others(day).filter_map(adds).max();
            let joins: Vec<_> = window.days().filter_map(best).collect();
            if joins.is_empty() {
                break (Ok(Outcome::Optimal(certificate)), kept.len());
            }
            for (_, Reverse(j)) in joins {
                out.remove(&j);
            }
        };
        let (failed, certificate) = match outcome {
            Ok(Outcome::Optimal(certificate)) => (None, Some(certificate)),
            Ok(Outcome::Infeasible { dual, .. }) => {
                let rows = problem.rows().iter().zip(dual);
                let against = rows.filter(|(_, price)| *price != Q::ZERO);
                let names = against.map(|(row, _)| row.name.clone()).collect();
                (Some(Failure::Infeasible(names)), None)
            }
            Ok(Outcome::Unbounded { .. }) => (Some(Failure::Unbounded), None),
            Err(e) => (Some(Failure::Solver(e)), None),
        };
        let attempt = Attempt {
            days: window.days(),
            columns,
            rows: problem.rows().len(),
            pivots: budget.used(),
            failed,
        };
        (attempt, certificate)
    }

    /// [`plan`] among these activities. A window that is too large fails like
    /// any other attempt.
    pub fn plan(&self, horizon: &Horizon, days: usize) -> Result<Planned, Refusal> {
        let days = days.min(horizon.days.len());
        let mut attempts = Vec::new();
        for end in (1..=days).rev() {
            let window = horizon.compile(0..end, None, horizon.marks(end), Yields::PLANNER)?;
            let (attempt, certificate) = self.solve(&window);
            attempts.push(attempt);
            if let Some(certificate) = certificate {
                let plan = Some((window, certificate));
                return Ok(Planned { plan, attempts });
            }
        }
        Ok(Planned {
            plan: None,
            attempts,
        })
    }

    /// [`cut_prices`] among these activities.
    pub fn cut_prices(&self, horizon: &Horizon, cut: usize) -> Result<Vec<i128>, HorizonError> {
        let start = cut.saturating_sub(AROUND_A_CUT);
        let end = (cut + AROUND_A_CUT).min(horizon.days.len());
        let opening = (start > 0).then(|| horizon.marks(start));
        let window = horizon.compile(start..end, opening, horizon.marks(end), Yields::PLANNER)?;
        let values = self
            .solve(&window)
            .1
            .and_then(|certificate| window.values(certificate.dual(), cut.checked_sub(1)?));
        Ok(values.unwrap_or_else(|| horizon.marks(cut).to_vec()))
    }

    /// [`ceiling`] over all these activities. A block that is too large is
    /// cut in two like any other that does not solve.
    pub fn ceiling(
        &self,
        horizon: &Horizon,
        days: usize,
        yields: Yields,
        mut prices: impl FnMut(usize) -> Result<Vec<i128>, HorizonError>,
    ) -> Result<Ceiling, Refusal> {
        let season = horizon.days.len();
        let days = days.clamp(1, season.max(1));
        let mut cuts = BTreeMap::new();
        let mut blocks = Vec::new();
        let mut split = Vec::new();
        let mut bound = 0i128;
        // The next block is on top.
        let mut waiting: Vec<_> = (0..season)
            .step_by(days)
            .map(|start| start..(start + days).min(season))
            .rev()
            .collect();
        while let Some(block) = waiting.pop() {
            for cut in [block.start, block.end] {
                if cut > 0 && cut < season && !cuts.contains_key(&cut) {
                    cuts.insert(cut, prices(cut)?);
                }
            }
            let opening = cuts.get(&block.start).map(Vec::as_slice);
            let closing = cuts.get(&block.end).unwrap_or(&horizon.closing);
            let window = horizon.compile(block.clone(), opening, closing, yields)?;
            let (attempt, certificate) = self.solve(&window);
            // Each bound is rounded up, so that the sum stays a whole number.
            let upper = certificate
                .as_ref()
                .and_then(|certificate| bound.checked_add(certificate.upper()?.ceil()));
            match (certificate, upper) {
                (Some(certificate), Some(upper)) => {
                    bound = upper;
                    blocks.push(Block {
                        attempt,
                        certificate,
                    });
                }
                _ if block.len() > 1 => {
                    split.push(attempt);
                    let middle = block.start.midpoint(block.end);
                    waiting.push(middle..block.end);
                    waiting.push(block.start..middle);
                }
                _ => {
                    return Err(Refusal::NoBound {
                        day: block.start,
                        failure: attempt.failed.unwrap_or(Failure::Unbounded),
                    });
                }
            }
        }
        Ok(Ceiling {
            bound,
            blocks,
            cuts,
            split,
        })
    }
}

/// Solve one window within `pivots`. The certificate is the checker's own.
pub fn solve(window: &Window, pivots: u64) -> (Attempt, Option<Certificate>) {
    whole_table(pivots).solve(window)
}

fn whole_table(pivots: u64) -> Among<'static> {
    let choices = &[];
    Among { choices, pivots }
}

/// The problem with these columns alone.
fn part(problem: &Problem, kept: &[usize]) -> Problem {
    let place: BTreeMap<_, _> = kept
        .iter()
        .enumerate()
        .map(|(new, &old)| (old, new))
        .collect();
    let rows = problem.rows().iter().map(|row| {
        let terms = row.terms.iter();
        let terms = terms.filter_map(|(j, n)| Some((*place.get(j)?, *n)));
        Row {
            terms: terms.collect(),
            ..row.clone()
        }
    });
    let columns = kept.iter().map(|&j| problem.variables()[j].clone());
    Problem::new(problem.context(), columns.collect(), rows.collect())
        .expect("fewer columns of a valid problem")
}

/// A part's answer for the whole problem, whose other columns stay at their
/// lower bounds. The rows are the same, and so are their prices.
fn whole(
    problem: &Problem,
    kept: &[usize],
    found: &Certificate,
) -> Result<Certificate, CheckError> {
    let mut primal: Vec<_> = problem.variables().iter().map(|v| v.lower).collect();
    for (&j, &amount) in kept.iter().zip(found.primal()) {
        primal[j] = amount;
    }
    check(problem, &primal, found.dual())
}

/// Refuse a window that the solver would, before it is called.
fn sized(horizon: &Horizon, days: usize, yields: Yields, priced: bool) -> Result<(), Refusal> {
    let cells = |days: usize| -> Result<Option<usize>, HorizonError> {
        let closing = horizon.marks(days);
        let opening = priced.then_some(horizon.opening.as_slice());
        let window = horizon.compile(0..days, opening, closing, yields)?;
        Ok(table(window.problem()).2)
    };
    let fits = |cells: Option<usize>| cells.is_some_and(|cells| cells <= MAX_CELLS);
    let asked = cells(days)?;
    if fits(asked) {
        return Ok(());
    }
    let (mut largest, mut over) = (0, days);
    while over - largest > 1 {
        let middle = largest.midpoint(over);
        if fits(cells(middle)?) {
            largest = middle;
        } else {
            over = middle;
        }
    }
    Err(Refusal::TooLong {
        days,
        cells: asked,
        largest,
    })
}

#[derive(Clone, Debug)]
pub struct Planned {
    /// None if not even one day solved: act on standing orders.
    pub plan: Option<(Window, Certificate)>,
    pub attempts: Vec<Attempt>,
}

/// The best plan for the next `days` days from the stock on hand. After a
/// failed attempt it looks one day less far ahead.
pub fn plan(horizon: &Horizon, days: usize, pivots: u64) -> Result<Planned, Refusal> {
    sized(
        horizon,
        days.min(horizon.days.len()),
        Yields::PLANNER,
        false,
    )?;
    whole_table(pivots).plan(horizon, days)
}

/// What the stocks are worth at the start of day `cut`: the multipliers of
/// their balances in a plan for the days around it, or that day's market.
pub fn cut_prices(horizon: &Horizon, cut: usize, pivots: u64) -> Result<Vec<i128>, HorizonError> {
    whole_table(pivots).cut_prices(horizon, cut)
}

#[derive(Clone, Debug)]
pub struct Block {
    pub attempt: Attempt,
    pub certificate: Certificate,
}

#[derive(Clone, Debug)]
pub struct Ceiling {
    /// No plan for the season earns more, in whole price units. It counts
    /// cash and the closing stock. The opening stock is not subtracted.
    pub bound: i128,
    pub blocks: Vec<Block>,
    /// Stock prices used, by the day that starts with them.
    pub cuts: BTreeMap<usize, Vec<i128>>,
    /// Blocks that did not solve and were cut in two.
    pub split: Vec<Attempt>,
}

/// A ceiling for the whole season from blocks of `days` days. The prices at
/// the cuts can be anything: they decide how tight it is, not if it holds.
pub fn ceiling(
    horizon: &Horizon,
    days: usize,
    pivots: u64,
    yields: Yields,
    prices: impl FnMut(usize) -> Result<Vec<i128>, HorizonError>,
) -> Result<Ceiling, Refusal> {
    let block = days.clamp(1, horizon.days.len().max(1));
    sized(horizon, block, yields, true)?;
    whole_table(pivots).ceiling(horizon, days, yields, prices)
}
