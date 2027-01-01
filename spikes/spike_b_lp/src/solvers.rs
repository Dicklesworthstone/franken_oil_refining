//! Hand a problem to a solver, and time it from there until its status is back. What the solver wants as its input, dense rows
//! or a sparse matrix, is made beforehand. Whatever it makes of that itself is on its clock. Each solve starts from nothing.

use crate::check::Status;
use crate::family::{Case, ONE};
use fmine_lp::pdlp::{LpProblem, PdlpOptions, PdlpStatus};
use fmine_numerics::sparse::{Coo, Csr};
use fmine_units::Qty;
use fsci_opt::{LinprogMethod, LinprogOptions, linprog};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solver {
    /// `fsci-opt`: the primal simplex on a dense basis, which is its default.
    Simplex,
    /// `fsci-opt`: the interior point method, and the simplex from where it ends.
    Interior,
    /// `fmine-lp`: PDLP, which only multiplies by the matrix, until its own residuals are below this.
    FirstOrder { tolerance: f64 },
}

/// The ways in which the solvers are timed. The tolerance was chosen on problems outside the catalogue.
pub const TIMED: [(&str, Solver); 3] = [
    ("fsci-opt/simplex", Solver::Simplex),
    ("fsci-opt/interior", Solver::Interior),
    ("fmine-lp/pdlp", Solver::FirstOrder { tolerance: 1e-7 }),
];

/// A problem in thousands of barrels and of dollars, in the form that each solver takes.
pub struct Handed {
    cost: Vec<f64>,
    most: Vec<f64>,
    low: Vec<f64>,
    high: Vec<f64>,
    sparse: Csr,
    /// Rows with one limit, as `a x <= b`, and those with two equal ones.
    under: (Vec<Vec<f64>>, Vec<f64>),
    equal: (Vec<Vec<f64>>, Vec<f64>),
    bounds: Vec<(Option<f64>, Option<f64>)>,
}

impl Handed {
    #[must_use]
    pub fn new(case: &Case) -> Self {
        let one = f64::from(ONE);
        let (m, n) = (case.rows.len(), case.columns.len());
        let limit = |v: Option<i64>, none: f64| v.map_or(none, |v| v as f64 / one / 1000.0);
        let mut coo = Coo::new(m, n).expect("a small matrix");
        let mut dense = vec![vec![0.0; n]; m];
        for (j, column) in case.columns.iter().enumerate() {
            for &(i, part) in &column.parts {
                let part = part as f64 / one;
                coo.push(i, j, part).expect("inside the matrix");
                dense[i][j] = part;
            }
        }
        let low: Vec<f64> = case
            .rows
            .iter()
            .map(|r| limit(r.0, f64::NEG_INFINITY))
            .collect();
        let high: Vec<f64> = case
            .rows
            .iter()
            .map(|r| limit(r.1, f64::INFINITY))
            .collect();
        let (mut under, mut equal) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()));
        for ((row, &low), &high) in dense.into_iter().zip(&low).zip(&high) {
            if low == high {
                equal.0.push(row);
                equal.1.push(low);
            } else if high.is_finite() {
                assert!(low.is_infinite(), "a row with two different limits");
                under.0.push(row);
                under.1.push(high);
            } else {
                under.0.push(row.into_iter().map(|v| -v).collect());
                under.1.push(-low);
            }
        }
        let most = |c: &crate::family::Column| c.most.map(|v| v as f64 / 1000.0);
        Self {
            cost: case.columns.iter().map(|c| c.cost as f64 / 100.0).collect(),
            most: case
                .columns
                .iter()
                .map(|c| most(c).unwrap_or(f64::INFINITY))
                .collect(),
            low,
            high,
            sparse: coo.assemble(),
            under,
            equal,
            bounds: case.columns.iter().map(|c| (Some(0.0), most(c))).collect(),
        }
    }
}

/// What came back, and how long it took.
pub struct Answer {
    pub wall_ns: u64,
    pub status: Status,
    pub x: Vec<f64>,
    pub steps: u64,
}

#[must_use]
pub fn solve(solver: Solver, handed: &Handed) -> Answer {
    match solver {
        Solver::Simplex => dense(LinprogMethod::HighsDs, handed),
        Solver::Interior => dense(LinprogMethod::HighsIpm, handed),
        Solver::FirstOrder { tolerance } => first_order(tolerance, handed),
    }
}

fn since(began: Instant) -> u64 {
    u64::try_from(began.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

fn dense(method: LinprogMethod, handed: &Handed) -> Answer {
    let options = LinprogOptions {
        method,
        ..LinprogOptions::default()
    };
    let began = Instant::now();
    let got = linprog(
        &handed.cost,
        &handed.under.0,
        &handed.under.1,
        &handed.equal.0,
        &handed.equal.1,
        &handed.bounds,
        options,
    );
    let wall_ns = since(began);
    let Ok(got) = got else {
        return Answer {
            wall_ns,
            status: Status::Stopped,
            x: Vec::new(),
            steps: 0,
        };
    };
    let status = match got.status {
        0 => Status::Optimal,
        2 => Status::Infeasible,
        3 => Status::Unbounded,
        _ => Status::Stopped,
    };
    Answer {
        wall_ns,
        status,
        x: got.x,
        steps: (got.nit + got.crossover_nit) as u64,
    }
}

fn first_order(tolerance: f64, handed: &Handed) -> Answer {
    let options = PdlpOptions {
        tolerance: Qty::new(tolerance),
        threads: 1,
        ..PdlpOptions::default()
    };
    // The problem takes its vectors for good, so their copies are made before the clock starts.
    let (cost, low, high) = (handed.cost.clone(), handed.low.clone(), handed.high.clone());
    let (least, most) = (vec![0.0; handed.cost.len()], handed.most.clone());
    let began = Instant::now();
    let got = LpProblem::new(cost, &handed.sparse, low, high, least, most)
        .and_then(|problem| fmine_lp::pdlp::solve(&problem, &options));
    let wall_ns = since(began);
    let Ok(got) = got else {
        return Answer {
            wall_ns,
            status: Status::Stopped,
            x: Vec::new(),
            steps: 0,
        };
    };
    let status = match got.status() {
        PdlpStatus::Optimal => Status::Optimal,
        PdlpStatus::Infeasible => Status::Infeasible,
        PdlpStatus::Unbounded => Status::Unbounded,
        PdlpStatus::IterationLimit | PdlpStatus::Stopped => Status::Stopped,
    };
    Answer {
        wall_ns,
        status,
        x: got.x().iter().map(|v| v.value()).collect(),
        steps: got.progress().iterations,
    }
}
