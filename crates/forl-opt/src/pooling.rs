//! Bound the cost of one homogeneous pool by partitioning its possible
//! compositions. Every fixed recipe is feasible for the nonlinear mixing
//! rule. On each covering interval, allowing different outlets to choose
//! different ratios inside that interval gives an LP upper bound. A gap
//! between these two values remains open, even on a fine grid.
//!
//! This study covers a continuous plant LP. Whole-parcel and event-time
//! constraints require separate execution checks.

use crate::check::{self, CheckError};
use crate::{Outcome, Reference, SolveError};
pub use forl_plan::pool::Pool;
use forl_plan::pool::PoolError;
use forl_plan::production::Compiled;
use forl_plan::{Arithmetic, Digest32, Problem, Q, Solve, Stop, WorkMeter, WorkUnits};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    Pool(PoolError),
    Check(CheckError),
    Arithmetic(Arithmetic),
    Solve(SolveError),
    Stopped(Stop),
    InvalidGrid,
    /// No feasible point on this grid. Intermediate ratios may still work.
    NoGridPoint,
    InvalidProof,
}

impl From<PoolError> for Error {
    fn from(e: PoolError) -> Self {
        Self::Pool(e)
    }
}
impl From<CheckError> for Error {
    fn from(e: CheckError) -> Self {
        Self::Check(e)
    }
}
impl From<Arithmetic> for Error {
    fn from(e: Arithmetic) -> Self {
        Self::Arithmetic(e)
    }
}

fn ratio(index: u32, divisions: u32) -> Result<Q, Error> {
    Ok(Q::new(i128::from(index), i128::from(divisions))?)
}

/// point[0], interval[0,1], point[1], interval[1,2], ..., point[n].
/// Each entry carries the original-unit witness for precisely that region.
#[derive(Clone, Debug)]
pub struct Study {
    plant: Digest32,
    pool: Pool,
    divisions: u32,
    unrestricted: Outcome,
    regions: Vec<Outcome>,
    best: u32,
    fraction: Q,
    primal: Vec<Q>,
    lower: Q,
    upper: Q,
    segregated: Q,
}

fn witness(p: &Problem, out: &Outcome, meter: &mut dyn WorkMeter) -> Result<Option<Q>, Error> {
    meter.charge(WorkUnits(1)).map_err(Error::Stopped)?;
    match out {
        Outcome::Optimal(c) if c.optimal() => {
            if check::check(p, c.primal(), c.dual())? != *c {
                return Err(Error::InvalidProof);
            }
            Ok(Some(c.lower()))
        }
        Outcome::Infeasible { problem, dual } if *problem == p.digest() => {
            check::farkas(p, dual)?;
            Ok(None)
        }
        _ => Err(Error::InvalidProof),
    }
}

impl Study {
    /// Best usable fixed recipe found on this grid.
    pub fn lower(&self) -> Q {
        self.lower
    }
    /// Bound over the entire continuum of homogeneous compositions.
    pub fn upper(&self) -> Q {
        self.upper
    }
    /// Allow arbitrary channel-specific ratios at the same pool throughput.
    pub fn segregated(&self) -> Q {
        self.segregated
    }
    pub fn fraction(&self) -> Q {
        self.fraction
    }
    pub fn primal(&self) -> &[Q] {
        &self.primal
    }

    /// Reconstruct all regions without invoking the solver. Check the
    /// winning mixture again by mass and reconcile its original cash flows.
    pub fn verify(
        &self,
        plant: &Compiled,
        pool: Pool,
        meter: &mut dyn WorkMeter,
    ) -> Result<(), Error> {
        let n = self.divisions;
        if n == 0
            || plant.problem().digest() != self.plant
            || self.pool != pool
            || self.best > n
            || self.fraction != ratio(self.best, n)?
            || self.regions.len() as u64 != 2 * u64::from(n) + 1
        {
            return Err(Error::InvalidProof);
        }
        let free = pool.restrict(plant, Q::ZERO, Q::ONE)?;
        if witness(&free, &self.unrestricted, meter)? != Some(self.segregated) {
            return Err(Error::InvalidProof);
        }
        let mut high = None;
        for (i, result) in self.regions.iter().enumerate() {
            let first = ratio((i / 2) as u32, n)?;
            let last = ratio(i.div_ceil(2) as u32, n)?;
            let p = pool.restrict(plant, first, last)?;
            let value = witness(&p, result, meter)?;
            if first == last {
                if value.is_some_and(|x| x > self.lower) {
                    return Err(Error::InvalidProof);
                }
                if first == self.fraction {
                    let Outcome::Optimal(c) = result else {
                        return Err(Error::InvalidProof);
                    };
                    if c.primal() != self.primal.as_slice() || c.lower() != self.lower {
                        return Err(Error::InvalidProof);
                    }
                }
            } else {
                high = high.max(value);
            }
        }
        if high != Some(self.upper) || self.lower > self.upper || self.upper > self.segregated {
            return Err(Error::InvalidProof);
        }
        pool.throughput(plant, self.fraction, &self.primal)?;
        let zero = vec![Q::ZERO; plant.problem().rows().len()];
        check::inspect(plant.problem(), &self.primal, &zero)?;
        let cash = plant
            .account(self.plant, &self.primal)
            .map_err(|_| Error::InvalidProof)?;
        if cash.contribution != self.lower {
            return Err(Error::InvalidProof);
        }
        Ok(())
    }
}

pub fn optimize(
    plant: &Compiled,
    pool: Pool,
    divisions: u32,
    meter: &mut dyn WorkMeter,
) -> Result<Study, Error> {
    if divisions == 0 {
        return Err(Error::InvalidGrid);
    }
    let solve = |a: Q, b: Q, work: &mut dyn WorkMeter| -> Result<Outcome, Error> {
        let p = pool.restrict(plant, a, b)?;
        Reference.solve(&p, work).map_err(Error::Solve)
    };
    let unrestricted = solve(Q::ZERO, Q::ONE, meter)?;
    let segregated = match &unrestricted {
        Outcome::Optimal(c) => c.lower(),
        Outcome::Infeasible { .. } => return Err(Error::NoGridPoint),
        Outcome::Unbounded { .. } => return Err(Error::InvalidProof),
    };
    let mut regions = Vec::new();
    let mut winner = None;
    let mut upper = None;
    for i in 0..=divisions {
        let f = ratio(i, divisions)?;
        let fixed = solve(f, f, meter)?;
        if let Outcome::Optimal(c) = &fixed
            && winner
                .as_ref()
                .is_none_or(|&(value, _, _)| c.lower() > value)
        {
            winner = Some((c.lower(), i, c.primal().to_vec()));
        }
        regions.push(fixed);
        if i < divisions {
            let relaxed = solve(f, ratio(i + 1, divisions)?, meter)?;
            if let Outcome::Optimal(c) = &relaxed {
                upper = upper.max(Some(c.lower()));
            }
            regions.push(relaxed);
        }
    }
    let (lower, best, primal) = winner.ok_or(Error::NoGridPoint)?;
    let study = Study {
        plant: plant.problem().digest(),
        pool,
        divisions,
        unrestricted,
        regions,
        best,
        fraction: ratio(best, divisions)?,
        primal,
        lower,
        upper: upper.ok_or(Error::InvalidProof)?,
        segregated,
    };
    study.verify(plant, pool, meter)?;
    Ok(study)
}
