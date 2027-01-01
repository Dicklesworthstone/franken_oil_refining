//! Is an answer right? This module shares nothing with a solver, and takes no number from one but the values of the columns.

use crate::family::{Case, ONE};

/// The largest part of a row's own size by which it may be broken (§61.2).
pub const ROW_TOLERANCE: f64 = 1e-6;
/// The largest part of the optimum by which an answer may be dearer or cheaper (§26.11, §61.2). No optimum of the family is near
/// zero, so the absolute tolerance of §26.11 has no use here.
pub const OBJECTIVE_TOLERANCE: f64 = 5e-4;

/// How a solver ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Optimal,
    Infeasible,
    Unbounded,
    /// It gave up, or answered with an error.
    Stopped,
}

/// What the check found in one answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Findings {
    /// The worst break of a row, as a part of the row's own size.
    pub row: f64,
    /// The same for the bounds of the columns.
    pub column: f64,
    /// How far the cost is from the optimum, as a part of it.
    pub objective: f64,
    pub valid: bool,
}

/// Looks at an answer to a problem whose exact optimum is `best`, in thousands of dollars. Every problem of the family has one,
/// so any other status than [`Status::Optimal`] is wrong.
#[must_use]
pub fn check(case: &Case, best: f64, status: Status, x: &[f64]) -> Findings {
    let nothing = Findings {
        row: f64::INFINITY,
        column: f64::INFINITY,
        objective: f64::INFINITY,
        valid: false,
    };
    if status != Status::Optimal
        || x.len() != case.columns.len()
        || x.iter().any(|v| !v.is_finite())
    {
        return nothing;
    }
    let one = f64::from(ONE);
    // A row's size: its limit, or what flows through it if that is more. A balance has a limit of zero and still a size.
    let mut level = vec![0.0; case.rows.len()];
    let mut size = vec![1.0_f64; case.rows.len()];
    let (mut cost, mut column) = (0.0, 0.0_f64);
    for (of, &value) in case.columns.iter().zip(x) {
        cost += of.cost as f64 / 100.0 * value;
        let most = of.most.map_or(f64::INFINITY, |most| most as f64 / 1000.0);
        column = column
            .max(-value)
            .max((value - most) / most.clamp(1.0, 1e300));
        for &(row, part) in &of.parts {
            let flow = part as f64 / one * value;
            level[row] += flow;
            size[row] = size[row].max(flow.abs());
        }
    }
    let mut row = 0.0_f64;
    for ((limits, level), size) in case.rows.iter().zip(level).zip(size) {
        for (limit, over) in [(limits.0, -1.0), (limits.1, 1.0)] {
            if let Some(limit) = limit {
                let limit = limit as f64 / one / 1000.0;
                row = row.max(over * (level - limit) / size.max(limit.abs()));
            }
        }
    }
    let objective = (cost - best).abs() / best.abs();
    Findings {
        row,
        column,
        objective,
        valid: row <= ROW_TOLERANCE && column <= ROW_TOLERANCE && objective <= OBJECTIVE_TOLERANCE,
    }
}
