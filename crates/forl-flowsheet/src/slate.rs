//! Finite route selection under shared physical capacities (§13.10, BD-122).
//!
//! Each block represents one lot or pool which must be routed exactly once.
//! A route carries the incremental period value and actual nonnegative unit
//! loads evaluated upstream. Costs may exceed revenue. There is no implicit
//! free disposal option. The exact search is restricted to the supplied menu,
//! without interpolation, a market price model, or a continuous LP claim.

pub mod bid;
pub mod netback;
pub mod portfolio;
pub mod procurement;
pub mod relief;
pub mod valuation;

use crate::network::{Digest32, Encoder, Stop, UnitId, WorkMeter, WorkUnits};
use forl_unitops::slate::CrudeParcel;
use std::collections::{BTreeMap, BTreeSet};

/// Period-integrated resource use. No ratios or heterogeneous dual prices
/// enter the objective. Amine is circulating active solvent, sulfur is S atoms.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Resource {
    HydrogenNmol,
    SulfurNmol,
    AmineNmol,
    CokerFeedFg,
    FuelOilFg,
    FccFeedFg,
}

impl Resource {
    pub fn name(self) -> &'static str {
        match self {
            Self::HydrogenNmol => "hydrogen-nmol",
            Self::SulfurNmol => "sru-sulfur-nmol",
            Self::AmineNmol => "amine-nmol",
            Self::CokerFeedFg => "coker-feed-fg",
            Self::FuelOilFg => "fuel-oil-sales-fg",
            Self::FccFeedFg => "fcc-feed-fg",
        }
    }
}

pub type Loads = BTreeMap<Resource, i128>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Route {
    pub name: String,
    /// Identity of the assay, cut and split used for this physical result.
    pub parcel: Digest32,
    /// Process receipt or other material disposition identity.
    pub physical: Digest32,
    pub value_micro_usd: i128,
    pub loads: Loads,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Limits {
    pub site: UnitId,
    pub capacity: Loads,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteBook {
    parcel: Digest32,
    revision: Digest32,
    prices: Digest32,
    blocks: Vec<Vec<Route>>,
    digest: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlatePlan {
    pub choices: Vec<usize>,
    pub used: Loads,
    pub value_micro_usd: i128,
    pub evaluated: u64,
    pub pruned: u64,
    problem: Digest32,
    digest: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlanError {
    InvalidRoutes,
    InvalidLimits,
    MissingCapacity(Resource),
    StaleParcel,
    StalePlan,
    NoFeasible,
    Overflow,
    Stopped(Stop),
}

fn encode_loads(bytes: &mut Encoder, loads: &Loads) {
    bytes.field(&(loads.len() as u64).to_le_bytes());
    for (&key, &value) in loads {
        bytes.field(key.name().as_bytes());
        bytes.field(&value.to_le_bytes());
    }
}

impl Limits {
    pub fn digest(&self) -> Digest32 {
        let mut e = Encoder::new();
        e.field(self.site.as_str().as_bytes());
        encode_loads(&mut e, &self.capacity);
        Digest32::of("forl.slate.limits.v1", &e.into_bytes())
    }
}

impl SlatePlan {
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn problem(&self) -> Digest32 {
        self.problem
    }

    fn identity(&self) -> Digest32 {
        let mut e = Encoder::new();
        e.field(self.problem.as_bytes());
        e.field(&self.value_micro_usd.to_le_bytes());
        encode_loads(&mut e, &self.used);
        e.field(&self.evaluated.to_le_bytes());
        e.field(&self.pruned.to_le_bytes());
        for &i in &self.choices {
            e.field(&(i as u64).to_le_bytes());
        }
        Digest32::of("forl.slate.selection.v1", &e.into_bytes())
    }
}

impl RouteBook {
    pub fn new(
        parcel: &CrudeParcel,
        prices: Digest32,
        blocks: Vec<Vec<Route>>,
    ) -> Result<Self, PlanError> {
        if blocks.is_empty() {
            return Err(PlanError::InvalidRoutes);
        }
        let mut e = Encoder::new();
        e.field(parcel.digest().as_bytes());
        e.field(prices.as_bytes());
        e.field(&(blocks.len() as u64).to_le_bytes());
        for block in &blocks {
            if block.is_empty() {
                return Err(PlanError::InvalidRoutes);
            }
            e.field(&(block.len() as u64).to_le_bytes());
            let mut names = BTreeSet::new();
            for route in block {
                if route.parcel != parcel.digest() {
                    return Err(PlanError::StaleParcel);
                }
                if route.name.trim().is_empty()
                    || !names.insert(&route.name)
                    || route.loads.values().any(|&x| x < 0)
                {
                    return Err(PlanError::InvalidRoutes);
                }
                e.field(route.name.as_bytes());
                e.field(route.physical.as_bytes());
                e.field(&route.value_micro_usd.to_le_bytes());
                encode_loads(&mut e, &route.loads);
            }
        }
        Ok(Self {
            parcel: parcel.digest(),
            revision: parcel.revision_digest(),
            prices,
            blocks,
            digest: Digest32::of("forl.slate.route-book.v1", &e.into_bytes()),
        })
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn parcel(&self) -> Digest32 {
        self.parcel
    }
    pub fn revision(&self) -> Digest32 {
        self.revision
    }
    pub fn prices(&self) -> Digest32 {
        self.prices
    }
    pub fn blocks(&self) -> &[Vec<Route>] {
        &self.blocks
    }

    fn search(&self) -> Search<'_> {
        Search {
            digest: self.digest,
            blocks: self.blocks.iter().map(Vec::as_slice).collect(),
        }
    }

    /// Reconstruct objective, material usage and slack directly from selected
    /// routes. This checks provenance and primal feasibility, not optimality.
    pub fn check(
        &self,
        parcel: &CrudeParcel,
        limits: &Limits,
        plan: &SlatePlan,
    ) -> Result<Loads, PlanError> {
        if parcel.digest() != self.parcel {
            return Err(PlanError::StaleParcel);
        }
        self.search().check(limits, plan)
    }

    /// Exact depth-first branch and bound. The sum of the best remaining
    /// route values ignoring all capacity constraints is an admissible upper
    /// bound. Ties retain the lexicographically first route index vector.
    /// Charge every route visited, even if it is pruned. A stopped run never
    /// returns the incumbent as a completed optimum.
    pub fn solve(
        &self,
        limits: &Limits,
        meter: &mut dyn WorkMeter,
    ) -> Result<SlatePlan, PlanError> {
        self.search().solve(limits, meter)
    }
}

/// Only immutable route slices enter the search. Single-parcel and joint
/// problems share the same objective, capacity checks and metering.
struct Search<'a> {
    digest: Digest32,
    blocks: Vec<&'a [Route]>,
}

impl Search<'_> {
    fn problem(&self, limits: &Limits) -> Result<Digest32, PlanError> {
        if limits.capacity.values().any(|&x| x < 0) {
            return Err(PlanError::InvalidLimits);
        }
        for route in self.blocks.iter().copied().flatten() {
            for row in route.loads.keys() {
                if !limits.capacity.contains_key(row) {
                    return Err(PlanError::MissingCapacity(*row));
                }
            }
        }
        let mut e = Encoder::new();
        e.field(self.digest.as_bytes());
        e.field(limits.digest().as_bytes());
        Ok(Digest32::of("forl.slate.problem.v1", &e.into_bytes()))
    }

    fn check(&self, limits: &Limits, plan: &SlatePlan) -> Result<Loads, PlanError> {
        if self.problem(limits)? != plan.problem
            || plan.identity() != plan.digest
            || plan.choices.len() != self.blocks.len()
        {
            return Err(PlanError::StalePlan);
        }
        let mut slack = limits.capacity.clone();
        let mut value = 0i128;
        for (block, &i) in self.blocks.iter().zip(&plan.choices) {
            let route = block.get(i).ok_or(PlanError::StalePlan)?;
            value = value
                .checked_add(route.value_micro_usd)
                .ok_or(PlanError::Overflow)?;
            for (row, &amount) in &route.loads {
                let left = slack.get_mut(row).ok_or(PlanError::MissingCapacity(*row))?;
                if amount > *left {
                    return Err(PlanError::StalePlan);
                }
                *left -= amount;
            }
        }
        if value != plan.value_micro_usd
            || plan.used.len() != slack.len()
            || slack
                .iter()
                .any(|(r, &s)| plan.used.get(r).copied() != Some(limits.capacity[r] - s))
        {
            return Err(PlanError::StalePlan);
        }
        Ok(slack)
    }

    fn solve(&self, limits: &Limits, meter: &mut dyn WorkMeter) -> Result<SlatePlan, PlanError> {
        use PlanError::*;
        let problem = self.problem(limits)?;
        let n = self.blocks.len();
        let mut upper = vec![0i128; n + 1];
        for i in (0..n).rev() {
            let best = self.blocks[i]
                .iter()
                .map(|r| r.value_micro_usd)
                .max()
                .ok_or(InvalidRoutes)?;
            upper[i] = upper[i + 1].checked_add(best).ok_or(Overflow)?;
        }
        let mut used: Loads = limits.capacity.keys().map(|&row| (row, 0)).collect();
        let mut value = 0i128;
        let mut choices: Vec<usize> = Vec::with_capacity(n);
        let mut next = vec![0usize; n];
        let mut winner: Option<(i128, Vec<usize>, Loads)> = None;
        let (mut evaluated, mut pruned) = (0u64, 0u64);
        loop {
            let depth = choices.len();
            if depth == n || next[depth] == self.blocks[depth].len() {
                if depth == n {
                    winner = Some((value, choices.clone(), used.clone()));
                } else {
                    next[depth] = 0;
                }
                let Some(index) = choices.pop() else { break };
                let previous = &self.blocks[choices.len()][index];
                value = value
                    .checked_sub(previous.value_micro_usd)
                    .ok_or(Overflow)?;
                for (row, &amount) in &previous.loads {
                    *used.get_mut(row).ok_or(MissingCapacity(*row))? -= amount;
                }
                continue;
            }
            meter.charge(WorkUnits(1)).map_err(Stopped)?;
            evaluated = evaluated.checked_add(1).ok_or(Overflow)?;
            let index = next[depth];
            next[depth] += 1;
            let route = &self.blocks[depth][index];
            if route
                .loads
                .iter()
                .any(|(r, &x)| x > limits.capacity[r] - used[r])
            {
                pruned += 1;
                continue;
            }
            let candidate = value.checked_add(route.value_micro_usd).ok_or(Overflow)?;
            let bound = candidate.checked_add(upper[depth + 1]).ok_or(Overflow)?;
            if winner.as_ref().is_some_and(|(best, _, _)| bound <= *best) {
                pruned += 1;
                continue;
            }
            value = candidate;
            for (row, &amount) in &route.loads {
                *used.get_mut(row).ok_or(MissingCapacity(*row))? += amount;
            }
            choices.push(index);
        }
        let (value_micro_usd, choices, used) = winner.ok_or(NoFeasible)?;
        let mut plan = SlatePlan {
            choices,
            used,
            value_micro_usd,
            evaluated,
            pruned,
            problem,
            digest: problem,
        };
        plan.digest = plan.identity();
        Ok(plan)
    }
}
