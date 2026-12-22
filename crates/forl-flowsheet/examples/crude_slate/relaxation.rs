//! Independent LP bound and whole-lot check for a physical route book.
//! Fractions scale an already evaluated route's contribution and loads.
//! Such interpolation provides a planning bound only. A fraction of two
//! different processing modes need not describe a feasible plant run.

use forl_flowsheet::slate::{Limits, PlanError, RouteBook, SlatePlan};
use forl_opt::check::{CheckError, check};
use forl_opt::lattice::{Projection, ProjectionError, project};
use forl_plan::{Digest32, Encoder, ModelError, Problem, Q, Row, Sense, Variable, WorkMeter};
use forl_unitops::slate::CrudeParcel;
use std::collections::BTreeMap;

#[derive(Debug, Eq, PartialEq)]
pub enum BoundError {
    Plan(PlanError),
    Model(ModelError),
    Projection(ProjectionError),
    Check(CheckError),
    InconsistentSelection,
}

/// Columns follow block order then route order. The first rows force each
/// pool to be consumed exactly once. Subsequent rows are the site's shared
/// capacities in native units, in the same order as the capacity map.
pub fn formulate(book: &RouteBook, limits: &Limits) -> Result<Problem, BoundError> {
    if limits.capacity.values().any(|&value| value < 0) {
        return Err(BoundError::Plan(PlanError::InvalidLimits));
    }
    let mut caps: BTreeMap<_, _> = limits
        .capacity
        .iter()
        .map(|(&resource, &limit)| {
            (
                resource,
                Row {
                    name: resource.name().into(),
                    sense: Sense::AtMost,
                    rhs: Q::integer(limit),
                    terms: Vec::new(),
                },
            )
        })
        .collect();
    let mut columns = Vec::new();
    let mut rows = Vec::new();
    for (i, block) in book.blocks().iter().enumerate() {
        let mut balance = Row {
            name: format!("pool-{i}"),
            sense: Sense::Equal,
            rhs: Q::ONE,
            terms: Vec::with_capacity(block.len()),
        };
        for (j, route) in block.iter().enumerate() {
            let column = columns.len();
            columns.push(Variable {
                name: format!("pool-{i}/route-{j}"),
                lower: Q::ZERO,
                upper: Some(Q::ONE),
                profit: Q::integer(route.value_micro_usd),
            });
            balance.terms.push((column, Q::ONE));
            for (&resource, &amount) in &route.loads {
                let row = caps
                    .get_mut(&resource)
                    .ok_or(BoundError::Plan(PlanError::MissingCapacity(resource)))?;
                if amount != 0 {
                    row.terms.push((column, Q::integer(amount)));
                }
            }
        }
        rows.push(balance);
    }
    rows.extend(caps.into_values());
    let mut e = Encoder::new();
    e.field(book.digest().as_bytes());
    e.field(limits.digest().as_bytes());
    let context = Digest32::of("forl.slate.route-relaxation.v1", &e.into_bytes());
    Problem::new(context, columns, rows).map_err(BoundError::Model)
}

/// With a unit step on every column, each pool must pick one whole route.
pub fn steps(problem: &Problem) -> Vec<(usize, Q)> {
    (0..problem.variables().len())
        .map(|j| (j, Q::ONE))
        .collect()
}

/// Check the discrete search's own selections against the LP rows, then
/// require its objective to match the independently proved batch optimum.
/// Tied lots can take different routes in the two optimal solutions.
pub fn certify(
    parcel: &CrudeParcel,
    book: &RouteBook,
    limits: &Limits,
    plan: &SlatePlan,
    node_limit: u64,
    meter: &mut dyn WorkMeter,
) -> Result<Projection, BoundError> {
    let unused = book.check(parcel, limits, plan).map_err(BoundError::Plan)?;
    let problem = formulate(book, limits)?;
    let projection =
        project(&problem, &steps(&problem), node_limit, meter).map_err(BoundError::Projection)?;
    let primal: Vec<_> = book
        .blocks()
        .iter()
        .zip(&plan.choices)
        .flat_map(|(block, &chosen)| {
            (0..block.len()).map(move |j| if chosen == j { Q::ONE } else { Q::ZERO })
        })
        .collect();
    let witness =
        check(&problem, &primal, projection.continuous().dual()).map_err(BoundError::Check)?;
    let slacks = &witness.slack()[book.blocks().len()..];
    if witness.lower() != Q::integer(plan.value_micro_usd)
        || witness.lower() != projection.executed().lower()
        || witness.gap() != Some(projection.loss())
        || slacks
            .iter()
            .copied()
            .ne(unused.values().copied().map(Q::integer))
    {
        return Err(BoundError::InconsistentSelection);
    }
    Ok(projection)
}
