//! Plan the next days of a small plant, and bound its whole season (RC-32).
//!
//! Both use the exact solver on `forl_plan::horizon` windows. Exact fractions
//! can overflow and a search can run out of its budget, so a plan falls back
//! to fewer days and a ceiling to smaller blocks. Both report the attempts
//! that failed, and neither ever falls back to floating point.

use crate::check::Certificate;
use crate::{Budget, MAX_CELLS, Outcome, Reference, SolveError, table};
use forl_plan::{Q, Solve};
use forl_plan::horizon::{Horizon, HorizonError, Window, Yields};
use std::collections::BTreeMap;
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

/// Solve one window within `pivots`. The certificate is the checker's own.
pub fn solve(window: &Window, pivots: u64) -> (Attempt, Option<Certificate>) {
    let mut budget = Budget::new(pivots);
    let outcome = Reference.solve(window.problem(), &mut budget);
    let (failed, certificate) = match outcome {
        Ok(Outcome::Optimal(certificate)) => (None, Some(certificate)),
        Ok(Outcome::Infeasible { dual, .. }) => {
            let rows = window.problem().rows().iter().zip(dual);
            let against = rows.filter(|(_, price)| *price != Q::ZERO);
            let names = against.map(|(row, _)| row.name.clone()).collect();
            (Some(Failure::Infeasible(names)), None)
        }
        Ok(Outcome::Unbounded { .. }) => (Some(Failure::Unbounded), None),
        Err(e) => (Some(Failure::Solver(e)), None),
    };
    let attempt = Attempt {
        days: window.days(),
        columns: window.problem().variables().len(),
        rows: window.problem().rows().len(),
        pivots: budget.used(),
        failed,
    };
    (attempt, certificate)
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
    let days = days.min(horizon.days.len());
    sized(horizon, days, Yields::PLANNER, false)?;
    let mut attempts = Vec::new();
    for end in (1..=days).rev() {
        let window = horizon.compile(0..end, None, horizon.marks(end), Yields::PLANNER)?;
        let (attempt, certificate) = solve(&window, pivots);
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

/// What the stocks are worth at the start of day `cut`: the multipliers of
/// their balances in a plan for the days around it, or that day's market.
pub fn cut_prices(horizon: &Horizon, cut: usize, pivots: u64) -> Result<Vec<i128>, HorizonError> {
    let start = cut.saturating_sub(AROUND_A_CUT);
    let end = (cut + AROUND_A_CUT).min(horizon.days.len());
    let opening = (start > 0).then(|| horizon.marks(start));
    let window = horizon.compile(start..end, opening, horizon.marks(end), Yields::PLANNER)?;
    let values = solve(&window, pivots)
        .1
        .and_then(|certificate| window.values(certificate.dual(), cut.checked_sub(1)?));
    Ok(values.unwrap_or_else(|| horizon.marks(cut).to_vec()))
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
    mut prices: impl FnMut(usize) -> Result<Vec<i128>, HorizonError>,
) -> Result<Ceiling, Refusal> {
    let season = horizon.days.len();
    let days = days.clamp(1, season.max(1));
    sized(horizon, days, yields, true)?;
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
        let (attempt, certificate) = solve(&window, pivots);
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
