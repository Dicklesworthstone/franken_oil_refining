//! Bounded batch decisions with continuous recourse (§26.2).
//!
//! Each designated column must be an integer multiple of its physical step.
//! Split a fractional optimum at adjacent multiples and solve both remaining
//! boxes, including all balance, storage, quality and timing rows. Continuous
//! columns can move again at every node. All claims concern the submitted
//! linear model and its explicitly declared batch sizes.

use crate::check::{self, Certificate, CheckError};
use crate::{Outcome, Reference, SolveError};
use forl_plan::{
    Digest32, Encoder, ModelError, Problem, Q, Solve as _, Stop, WorkMeter, WorkUnits,
};
use std::cmp::Reverse;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProjectionError {
    InvalidColumn(usize),
    DuplicateColumn(usize),
    InvalidStep(usize),
    MissingUpper(usize),
    /// A supplied incumbent is not a whole multiple of this column's step.
    FractionalIncumbent(usize),
    Arithmetic(forl_plan::Arithmetic),
    Model(ModelError),
    Check(CheckError),
    Solve(SolveError),
    Stopped(Stop),
    NodeLimit,
    UnboundedRelaxation,
    Infeasible,
    InvalidProof,
}

use ProjectionError::*;

impl From<forl_plan::Arithmetic> for ProjectionError {
    fn from(e: forl_plan::Arithmetic) -> Self {
        Arithmetic(e)
    }
}
impl From<CheckError> for ProjectionError {
    fn from(e: CheckError) -> Self {
        Check(e)
    }
}

type Bounds = Vec<(Q, Q)>;

struct Grid<'a> {
    original: &'a Problem,
    steps: Vec<(usize, Q)>,
    initial: Bounds,
}

impl<'a> Grid<'a> {
    fn new(original: &'a Problem, steps: &[(usize, Q)]) -> Result<Self, ProjectionError> {
        let mut steps = steps.to_vec();
        steps.sort_unstable_by_key(|&(column, _)| column);
        let mut initial = Vec::with_capacity(steps.len());
        for (i, &(j, step)) in steps.iter().enumerate() {
            if i > 0 && steps[i - 1].0 == j {
                return Err(DuplicateColumn(j));
            }
            if step <= Q::ZERO {
                return Err(InvalidStep(j));
            }
            let variable = original.variables().get(j).ok_or(InvalidColumn(j))?;
            initial.push((variable.lower, variable.upper.ok_or(MissingUpper(j))?));
        }
        Ok(Self {
            original,
            steps,
            initial,
        })
    }

    fn model(&self, bounds: &Bounds) -> Result<Problem, ProjectionError> {
        let mut variables = self.original.variables().to_vec();
        for (&(j, _), &(low, high)) in self.steps.iter().zip(bounds) {
            variables[j].lower = low;
            variables[j].upper = Some(high);
        }
        Problem::new(
            self.original.context(),
            variables,
            self.original.rows().to_vec(),
        )
        .map_err(Model)
    }

    fn fractional(&self, primal: &[Q]) -> Result<Option<(usize, i128)>, ProjectionError> {
        for (i, &(j, step)) in self.steps.iter().enumerate() {
            let count = primal[j].div(step)?;
            if count.den() != 1 {
                return Ok(Some((i, count.floor())));
            }
        }
        Ok(None)
    }

    fn children(
        &self,
        bounds: &Bounds,
        i: usize,
        floor: i128,
    ) -> Result<Vec<Bounds>, ProjectionError> {
        let &(_, step) = self.steps.get(i).ok_or(InvalidProof)?;
        let (low, high) = bounds[i];
        let left = step.mul(Q::integer(floor))?;
        let right = step.mul(Q::integer(floor.checked_add(1).ok_or(InvalidProof)?))?;
        if left >= high || right <= low {
            return Err(InvalidProof);
        }
        let mut children = Vec::new();
        for interval in [(low, left), (right, high)] {
            if interval.0 > interval.1 {
                continue;
            }
            let mut child = bounds.clone();
            child[i] = interval;
            children.push(child);
        }
        Ok(children)
    }

    fn digest(&self, primal: &[Q]) -> Digest32 {
        let mut e = Encoder::new();
        e.field(self.original.digest().as_bytes());
        e.field(&(self.steps.len() as u64).to_le_bytes());
        for &(j, step) in &self.steps {
            e.field(&(j as u64).to_le_bytes());
            e.field(&step.num().to_le_bytes());
            e.field(&step.den().to_le_bytes());
        }
        for v in primal {
            e.field(&v.num().to_le_bytes());
            e.field(&v.den().to_le_bytes());
        }
        Digest32::of("forl.opt.batch-projection.v1", &e.into_bytes())
    }
}

#[allow(
    clippy::large_enum_variant,
    reason = "a proof holds few nodes, and most carry a certificate"
)]
#[derive(Clone, Debug, Eq, PartialEq)]
enum Node {
    Split {
        slot: usize,
        floor: i128,
        first_child: usize,
    },
    Empty(Vec<Q>),
    Bound(Certificate),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Projection {
    digest: Digest32,
    continuous: Certificate,
    executed: Certificate,
    loss: Q,
    proof: Vec<Node>,
}

impl Projection {
    /// Identifies the unmodified LP, the sorted physical steps and the
    /// selected flows, independently of search order.
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn continuous(&self) -> &Certificate {
        &self.continuous
    }
    /// Rechecked on the original rows. The upper bound here is still the
    /// continuous optimum, so its gap is the cost of executing in batches.
    pub fn executed(&self) -> &Certificate {
        &self.executed
    }
    pub fn loss(&self) -> Q {
        self.loss
    }
    pub fn nodes(&self) -> u64 {
        self.proof.len() as u64
    }

    /// Recheck the original witnesses and the partition covering all
    /// possible integer decisions without calling a numerical solver.
    pub fn verify(
        &self,
        problem: &Problem,
        steps: &[(usize, Q)],
        meter: &mut dyn WorkMeter,
    ) -> Result<(), ProjectionError> {
        let grid = Grid::new(problem, steps)?;
        let root = &self.continuous;
        let primal = self.executed.primal();
        if grid.digest(primal) != self.digest
            || !root.optimal()
            || check::check(problem, root.primal(), root.dual())? != *root
            || check::check(problem, primal, root.dual())? != self.executed
            || grid.fractional(primal)?.is_some()
            || self.executed.gap() != Some(self.loss)
        {
            return Err(InvalidProof);
        }
        cover(&grid, &self.proof, Some(self.executed.lower()), meter)
    }
}

/// An executable incumbent found or supplied to a node-limited search. Its upper bound is
/// the independently checked root LP optimum, not an unfinished tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeasibleProjection {
    digest: Digest32,
    continuous: Certificate,
    executed: Certificate,
    shortfall: Q,
    nodes: u64,
}

impl FeasibleProjection {
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn continuous(&self) -> &Certificate {
        &self.continuous
    }
    pub fn executed(&self) -> &Certificate {
        &self.executed
    }
    pub fn nodes(&self) -> u64 {
        self.nodes
    }
    /// Continuous-to-incumbent shortfall. This includes unresolved search
    /// loss and is not the proved minimum cost of enforcing batch sizes.
    pub fn shortfall(&self) -> Q {
        self.shortfall
    }

    /// Verify the LP bound and the incumbent on the original physical
    /// rows, then check every batch step. No partial tree is trusted.
    /// Work exhaustion during replay remains an error.
    pub fn verify(
        &self,
        problem: &Problem,
        steps: &[(usize, Q)],
        meter: &mut dyn WorkMeter,
    ) -> Result<(), ProjectionError> {
        let grid = Grid::new(problem, steps)?;
        meter.charge(WorkUnits(1)).map_err(Stopped)?;
        let root = &self.continuous;
        if self.nodes == 0
            || !root.optimal()
            || check::check(problem, root.primal(), root.dual())? != *root
        {
            return Err(InvalidProof);
        }
        meter.charge(WorkUnits(1)).map_err(Stopped)?;
        let primal = self.executed.primal();
        if check::check(problem, primal, root.dual())? != self.executed
            || grid.fractional(primal)?.is_some()
            || grid.digest(primal) != self.digest
            || self.executed.gap() != Some(self.shortfall)
        {
            return Err(InvalidProof);
        }
        Ok(())
    }
}

/// Both outcomes contain a checked executable plan. Only `Optimal` carries
/// completed branch coverage. A `Feasible` result stopped at the node cap;
/// its remaining gap is bounded by the root LP, rather than assumed zero.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BatchOutcome {
    Optimal(Projection),
    Feasible(FeasibleProjection),
}

impl BatchOutcome {
    pub fn digest(&self) -> Digest32 {
        match self {
            Self::Optimal(p) => p.digest(),
            Self::Feasible(p) => p.digest(),
        }
    }
    pub fn continuous(&self) -> &Certificate {
        match self {
            Self::Optimal(p) => p.continuous(),
            Self::Feasible(p) => p.continuous(),
        }
    }
    pub fn executed(&self) -> &Certificate {
        match self {
            Self::Optimal(p) => p.executed(),
            Self::Feasible(p) => p.executed(),
        }
    }
    /// A global upper bound on the declared batch model, in objective units.
    pub fn upper(&self) -> Q {
        match self {
            Self::Optimal(p) => p.executed().lower(),
            Self::Feasible(p) => p.continuous().lower(),
        }
    }
    pub fn nodes(&self) -> u64 {
        match self {
            Self::Optimal(p) => p.nodes(),
            Self::Feasible(p) => p.nodes(),
        }
    }
    pub fn shortfall(&self) -> Q {
        match self {
            Self::Optimal(p) => p.loss(),
            Self::Feasible(p) => p.shortfall(),
        }
    }
    pub fn verify(
        &self,
        problem: &Problem,
        steps: &[(usize, Q)],
        meter: &mut dyn WorkMeter,
    ) -> Result<(), ProjectionError> {
        match self {
            Self::Optimal(p) => p.verify(problem, steps, meter),
            Self::Feasible(p) => p.verify(problem, steps, meter),
        }
    }
}

fn cover(
    grid: &Grid<'_>,
    proof: &[Node],
    incumbent: Option<Q>,
    meter: &mut dyn WorkMeter,
) -> Result<(), ProjectionError> {
    // Traverse in node number order. Every child must be reached exactly
    // once and both nonempty branches must be accounted for.
    let mut pending = BTreeMap::from([(0usize, grid.initial.clone())]);
    for (id, node) in proof.iter().enumerate() {
        meter.charge(WorkUnits(1)).map_err(Stopped)?;
        let bounds = pending.remove(&id).ok_or(InvalidProof)?;
        match node {
            Node::Split {
                slot,
                floor,
                first_child,
            } => {
                // Derive both sides from the original batch size. Do not
                // reuse the solver's box enumeration when checking coverage.
                let &(_, step) = grid.steps.get(*slot).ok_or(InvalidProof)?;
                let (low, high) = bounds[*slot];
                let end = step.mul(Q::integer(*floor))?;
                let start = end.add(step)?;
                if end >= high || start <= low {
                    return Err(InvalidProof);
                }
                let mut index = *first_child;
                for interval in [(low, end), (start, high)] {
                    if interval.0 > interval.1 {
                        continue;
                    }
                    let mut child = bounds.clone();
                    child[*slot] = interval;
                    if index <= id || pending.insert(index, child).is_some() {
                        return Err(InvalidProof);
                    }
                    index = index.checked_add(1).ok_or(InvalidProof)?;
                }
            }
            Node::Empty(dual) => check::farkas(&grid.model(&bounds)?, dual)?,
            Node::Bound(leaf) => {
                let lp = grid.model(&bounds)?;
                let checked = check::check(&lp, leaf.primal(), leaf.dual())?;
                let upper = checked.upper().ok_or(InvalidProof)?;
                if upper > incumbent.ok_or(InvalidProof)? {
                    return Err(InvalidProof);
                }
            }
        }
    }
    if !pending.is_empty() {
        return Err(InvalidProof);
    }
    Ok(())
}

struct Search {
    proof: Vec<Node>,
    // Largest remaining LP bound first, earliest visited node on ties.
    open: BTreeMap<(Reverse<Q>, usize), (Bounds, usize, i128)>,
    incumbent: Option<Certificate>,
    limit: u64,
}

impl Search {
    fn visit(
        &mut self,
        grid: &Grid<'_>,
        bounds: Bounds,
        meter: &mut dyn WorkMeter,
    ) -> Result<(), ProjectionError> {
        let id = self.proof.len();
        if (id as u64) >= self.limit {
            return Err(NodeLimit);
        }
        meter.charge(WorkUnits(1)).map_err(Stopped)?;
        let lp = grid.model(&bounds)?;
        let node = match Reference.solve(&lp, meter).map_err(|e| match e {
            SolveError::Stopped(stop) => Stopped(stop),
            other => Solve(other),
        })? {
            Outcome::Infeasible { dual, .. } => Node::Empty(dual),
            Outcome::Unbounded { .. } => return Err(UnboundedRelaxation),
            Outcome::Optimal(cert) => {
                if !cert.optimal() {
                    return Err(InvalidProof);
                }
                if self
                    .incumbent
                    .as_ref()
                    .is_none_or(|old| cert.lower() > old.lower())
                {
                    if let Some((slot, floor)) = grid.fractional(cert.primal())? {
                        self.open
                            .insert((Reverse(cert.lower()), id), (bounds, slot, floor));
                    } else {
                        self.incumbent = Some(cert.clone());
                    }
                }
                Node::Bound(cert)
            }
        };
        self.proof.push(node);
        Ok(())
    }
}

/// Solve the exact bounded batch problem by best-bound branching. The node
/// limit includes the root. This strict API still requires a completed proof.
pub fn project(
    problem: &Problem,
    steps: &[(usize, Q)],
    node_limit: u64,
    meter: &mut dyn WorkMeter,
) -> Result<Projection, ProjectionError> {
    match search(problem, steps, node_limit, meter, false, None)? {
        BatchOutcome::Optimal(plan) => Ok(plan),
        BatchOutcome::Feasible(_) => Err(NodeLimit),
    }
}

/// Keep a checked executable incumbent when the node cap is reached. With no
/// incumbent the cap still returns `NodeLimit`. Cancellation, work exhaustion
/// and failed checks never return a successful partial result.
pub fn project_bounded(
    problem: &Problem,
    steps: &[(usize, Q)],
    node_limit: u64,
    meter: &mut dyn WorkMeter,
) -> Result<BatchOutcome, ProjectionError> {
    search(problem, steps, node_limit, meter, true, None)
}

/// Improve a supplied executable dispatch without losing it merely because
/// the branch-node cap is small. The incumbent is only a vector in the
/// current problem's original units: its old price, bound and feasibility
/// claims are neither accepted nor needed.
///
/// Exact box, row and lattice checks consume work before any search. The
/// original LP relaxation is then solved and certified even at a zero cap;
/// zero and one both request root-only work and report one visited node.
/// Higher caps include that root, as in `project_bounded`.
///
/// A capped result keeps the better checked incumbent and the certified root
/// bound. Only complete branch coverage, including a root bound met by an
/// executable witness, proves optimality. An invalid seed, work exhaustion
/// or cancellation is an error; none silently falls back to unchecked input.
pub fn project_bounded_seeded(
    problem: &Problem,
    steps: &[(usize, Q)],
    incumbent: &[Q],
    node_limit: u64,
    meter: &mut dyn WorkMeter,
) -> Result<BatchOutcome, ProjectionError> {
    search(problem, steps, node_limit, meter, true, Some(incumbent))
}

fn search(
    problem: &Problem,
    steps: &[(usize, Q)],
    node_limit: u64,
    meter: &mut dyn WorkMeter,
    allow_partial: bool,
    seed: Option<&[Q]>,
) -> Result<BatchOutcome, ProjectionError> {
    let grid = Grid::new(problem, steps)?;
    if let Some(primal) = seed {
        meter.charge(WorkUnits(1)).map_err(Stopped)?;
        // Shape and every original physical row are checked BEFORE the
        // lattice checker indexes the vector. No tolerance repairs a seed.
        check::inspect(problem, primal, &vec![Q::ZERO; problem.rows().len()])?;
        meter.charge(WorkUnits(1)).map_err(Stopped)?;
        if let Some((slot, _)) = grid.fractional(primal)? {
            return Err(FractionalIncumbent(grid.steps[slot].0));
        }
    }
    let mut search = Search {
        proof: Vec::new(),
        open: BTreeMap::new(),
        incumbent: None,
        limit: if seed.is_some() {
            node_limit.max(1)
        } else {
            node_limit
        },
    };
    search.visit(&grid, grid.initial.clone(), meter)?;
    let continuous = match &search.proof[0] {
        Node::Bound(c) => c.clone(),
        Node::Empty(dual) => {
            check::farkas(problem, dual)?;
            return Err(Infeasible);
        }
        Node::Split { .. } => return Err(InvalidProof),
    };
    if let Some(primal) = seed {
        meter.charge(WorkUnits(1)).map_err(Stopped)?;
        // Reprice on the current objective using the certified root dual.
        // A previously successful plan brings no trusted score or bound.
        let checked = check::check(problem, primal, continuous.dual())?;
        if search
            .incumbent
            .as_ref()
            .is_none_or(|old| checked.lower() > old.lower())
        {
            search.incumbent = Some(checked);
        }
    }
    while let Some(((Reverse(bound), id), (bounds, slot, floor))) = search.open.pop_first() {
        if search
            .incumbent
            .as_ref()
            .is_some_and(|old| bound <= old.lower())
        {
            break;
        }
        let first_child = search.proof.len();
        search.proof[id] = Node::Split {
            slot,
            floor,
            first_child,
        };
        for child in grid.children(&bounds, slot, floor)? {
            match search.visit(&grid, child, meter) {
                Ok(()) => {}
                Err(NodeLimit) if allow_partial => {
                    let best = search.incumbent.as_ref().ok_or(NodeLimit)?;
                    meter.charge(WorkUnits(1)).map_err(Stopped)?;
                    let executed = check::check(problem, best.primal(), continuous.dual())?;
                    let plan = FeasibleProjection {
                        digest: grid.digest(executed.primal()),
                        shortfall: continuous.lower().sub(executed.lower())?,
                        continuous,
                        executed,
                        nodes: search.proof.len() as u64,
                    };
                    // This split may have an unvisited sibling. Discard the
                    // partial tree and use only the original root LP bound.
                    plan.verify(problem, steps, meter)?;
                    return Ok(BatchOutcome::Feasible(plan));
                }
                Err(error) => return Err(error),
            }
        }
    }
    let Some(best) = search.incumbent else {
        cover(&grid, &search.proof, None, meter)?;
        return Err(Infeasible);
    };
    let executed = check::check(problem, best.primal(), continuous.dual())?;
    let projection = Projection {
        digest: grid.digest(executed.primal()),
        loss: continuous.lower().sub(executed.lower())?,
        continuous,
        executed,
        proof: search.proof,
    };
    projection.verify(problem, steps, meter)?;
    Ok(BatchOutcome::Optimal(projection))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Budget;
    use forl_plan::{Row, Sense, Variable};

    #[test]
    fn a_missing_sibling_or_wrong_leaf_cannot_prove_coverage() {
        let p = Problem::new(
            Digest32::of("forl.lattice.test", b"fork"),
            vec![Variable {
                name: "lots".into(),
                lower: Q::ZERO,
                upper: Some(Q::integer(3)),
                profit: Q::ONE,
            }],
            vec![Row {
                name: "limit".into(),
                sense: Sense::AtMost,
                terms: vec![(0, Q::ONE)],
                rhs: Q::new(3, 2).unwrap(),
            }],
        )
        .unwrap();
        let steps = [(0, Q::ONE)];
        let mut budget = Budget::new(1000);
        let mut plan = project(&p, &steps, 3, &mut budget).unwrap();
        let last = plan.proof.pop().unwrap();
        assert_eq!(plan.verify(&p, &steps, &mut budget), Err(InvalidProof));
        plan.proof.push(last);
        plan.proof.swap(1, 2);
        assert!(plan.verify(&p, &steps, &mut budget).is_err());
    }
    #[test]
    fn partial_replay_rejects_a_fractional_witness_even_with_a_matching_digest() {
        let p = Problem::new(
            Digest32::of("forl.lattice.test", b"partial"),
            vec![Variable {
                name: "lots".into(),
                lower: Q::ZERO,
                upper: Some(Q::integer(3)),
                profit: Q::ONE,
            }],
            vec![Row {
                name: "limit".into(),
                sense: Sense::AtMost,
                terms: vec![(0, Q::ONE)],
                rhs: Q::new(3, 2).unwrap(),
            }],
        )
        .unwrap();
        let steps = [(0, Q::ONE)];
        let BatchOutcome::Feasible(mut plan) =
            project_bounded(&p, &steps, 2, &mut Budget::new(1000)).unwrap()
        else {
            panic!("expected partial result")
        };
        let mut incorrect_loss = plan.clone();
        incorrect_loss.shortfall = Q::ZERO;
        assert_eq!(
            incorrect_loss.verify(&p, &steps, &mut Budget::new(100)),
            Err(InvalidProof)
        );
        plan.executed = plan.continuous.clone();
        plan.shortfall = Q::ZERO;
        plan.digest = Grid::new(&p, &steps)
            .unwrap()
            .digest(plan.executed.primal());
        assert_eq!(
            plan.verify(&p, &steps, &mut Budget::new(100)),
            Err(InvalidProof)
        );
    }
}
