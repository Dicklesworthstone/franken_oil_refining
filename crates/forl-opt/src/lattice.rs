//! Bounded batch decisions with continuous recourse (§26.2).
//!
//! Each designated column must be an integer multiple of its physical step.
//! Split a fractional optimum at adjacent multiples and solve both remaining
//! boxes, including all balance, storage, quality and timing rows. Continuous
//! columns can move again at every node. All claims concern the submitted
//! linear model and its explicitly declared batch sizes.

use crate::check::{self, Certificate, CheckError};
use crate::{Outcome, Reference, SolveError};
use forl_plan::{Digest32, Encoder, ModelError, Problem, Q, Solve as _, Stop, WorkMeter, WorkUnits};
use std::cmp::Reverse;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProjectionError {
    InvalidColumn(usize),
    DuplicateColumn(usize),
    InvalidStep(usize),
    MissingUpper(usize),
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
    fn from(e: forl_plan::Arithmetic) -> Self { Arithmetic(e) }
}
impl From<CheckError> for ProjectionError {
    fn from(e: CheckError) -> Self { Check(e) }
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
            if i > 0 && steps[i - 1].0 == j { return Err(DuplicateColumn(j)); }
            if step <= Q::ZERO { return Err(InvalidStep(j)); }
            let variable = original.variables().get(j).ok_or(InvalidColumn(j))?;
            initial.push((variable.lower, variable.upper.ok_or(MissingUpper(j))?));
        }
        Ok(Self { original, steps, initial })
    }

    fn model(&self, bounds: &Bounds) -> Result<Problem, ProjectionError> {
        let mut variables = self.original.variables().to_vec();
        for (&(j, _), &(low, high)) in self.steps.iter().zip(bounds) {
            variables[j].lower = low;
            variables[j].upper = Some(high);
        }
        Problem::new(self.original.context(), variables, self.original.rows().to_vec()).map_err(Model)
    }

    fn fractional(&self, primal: &[Q]) -> Result<Option<(usize, i128)>, ProjectionError> {
        for (i, &(j, step)) in self.steps.iter().enumerate() {
            let count = primal[j].div(step)?;
            if count.den() != 1 { return Ok(Some((i, count.floor()))); }
        }
        Ok(None)
    }

    fn children(&self, bounds: &Bounds, i: usize, floor: i128) -> Result<Vec<Bounds>, ProjectionError> {
        let &(_, step) = self.steps.get(i).ok_or(InvalidProof)?;
        let (low, high) = bounds[i];
        let left = step.mul(Q::integer(floor))?;
        let right = step.mul(Q::integer(floor.checked_add(1).ok_or(InvalidProof)?))?;
        if left >= high || right <= low { return Err(InvalidProof); }
        let mut children = Vec::new();
        for interval in [(low, left), (right, high)] {
            if interval.0 > interval.1 { continue; }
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

#[derive(Clone, Debug, Eq, PartialEq)]
enum Node {
    Split { slot: usize, floor: i128, first_child: usize },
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
    pub fn digest(&self) -> Digest32 { self.digest }
    pub fn continuous(&self) -> &Certificate { &self.continuous }
    /// Rechecked on the original rows. The upper bound here is still the
    /// continuous optimum, so its gap is the cost of executing in batches.
    pub fn executed(&self) -> &Certificate { &self.executed }
    pub fn loss(&self) -> Q { self.loss }
    pub fn nodes(&self) -> u64 { self.proof.len() as u64 }

    /// Recheck the original witnesses and the partition covering all
    /// possible integer decisions without calling a numerical solver.
    pub fn verify(
        &self, problem: &Problem, steps: &[(usize, Q)], meter: &mut dyn WorkMeter,
    ) -> Result<(), ProjectionError> {
        let grid = Grid::new(problem, steps)?;
        let root = &self.continuous;
        let primal = self.executed.primal();
        if grid.digest(primal) != self.digest || !root.optimal()
            || check::check(problem, root.primal(), root.dual())? != *root
            || check::check(problem, primal, root.dual())? != self.executed
            || grid.fractional(primal)?.is_some() || self.executed.gap() != Some(self.loss)
        {
            return Err(InvalidProof);
        }
        cover(&grid, &self.proof, Some(self.executed.lower()), meter)
    }
}

fn cover(
    grid: &Grid<'_>, proof: &[Node], incumbent: Option<Q>, meter: &mut dyn WorkMeter,
) -> Result<(), ProjectionError> {
    // Traverse in node number order. Every child must be reached exactly
    // once and both nonempty branches must be accounted for.
    let mut pending = BTreeMap::from([(0usize, grid.initial.clone())]);
    for (id, node) in proof.iter().enumerate() {
        meter.charge(WorkUnits(1)).map_err(Stopped)?;
        let bounds = pending.remove(&id).ok_or(InvalidProof)?;
        match node {
            Node::Split { slot, floor, first_child } => {
                // Derive both sides from the original batch size. Do not
                // reuse the solver's box enumeration when checking coverage.
                let &(_, step) = grid.steps.get(*slot).ok_or(InvalidProof)?;
                let (low, high) = bounds[*slot];
                let end = step.mul(Q::integer(*floor))?;
                let start = end.add(step)?;
                if end >= high || start <= low { return Err(InvalidProof); }
                let mut index = *first_child;
                for interval in [(low, end), (start, high)] {
                    if interval.0 > interval.1 { continue; }
                    let mut child = bounds.clone();
                    child[*slot] = interval;
                    if index <= id || pending.insert(index, child).is_some() { return Err(InvalidProof); }
                    index = index.checked_add(1).ok_or(InvalidProof)?;
                }
            }
            Node::Empty(dual) => check::farkas(&grid.model(&bounds)?, dual)?,
            Node::Bound(leaf) => {
                let lp = grid.model(&bounds)?;
                let checked = check::check(&lp, leaf.primal(), leaf.dual())?;
                let upper = checked.upper().ok_or(InvalidProof)?;
                if upper > incumbent.ok_or(InvalidProof)? { return Err(InvalidProof); }
            }
        }
    }
    if !pending.is_empty() { return Err(InvalidProof); }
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
        &mut self, grid: &Grid<'_>, bounds: Bounds, meter: &mut dyn WorkMeter,
    ) -> Result<(), ProjectionError> {
        let id = self.proof.len();
        if (id as u64) >= self.limit { return Err(NodeLimit); }
        meter.charge(WorkUnits(1)).map_err(Stopped)?;
        let lp = grid.model(&bounds)?;
        let node = match Reference.solve(&lp, meter).map_err(|e| match e {
            SolveError::Stopped(stop) => Stopped(stop),
            other => Solve(other),
        })? {
            Outcome::Infeasible { dual, .. } => Node::Empty(dual),
            Outcome::Unbounded { .. } => return Err(UnboundedRelaxation),
            Outcome::Optimal(cert) => {
                if !cert.optimal() { return Err(InvalidProof); }
                if self.incumbent.as_ref().is_none_or(|old| cert.lower() > old.lower()) {
                    if let Some((slot, floor)) = grid.fractional(cert.primal())? {
                        self.open.insert((Reverse(cert.lower()), id), (bounds, slot, floor));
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
/// limit includes the root. Exhaustion never returns an incumbent as optimal.
pub fn project(
    problem: &Problem, steps: &[(usize, Q)], node_limit: u64, meter: &mut dyn WorkMeter,
) -> Result<Projection, ProjectionError> {
    let grid = Grid::new(problem, steps)?;
    let mut search = Search {
        proof: Vec::new(), open: BTreeMap::new(), incumbent: None, limit: node_limit,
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
    while let Some(((Reverse(bound), id), (bounds, slot, floor))) = search.open.pop_first() {
        if search.incumbent.as_ref().is_some_and(|old| bound <= old.lower()) { break; }
        let first_child = search.proof.len();
        search.proof[id] = Node::Split { slot, floor, first_child };
        for child in grid.children(&bounds, slot, floor)? {
            search.visit(&grid, child, meter)?;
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
        continuous, executed, proof: search.proof,
    };
    projection.verify(problem, steps, meter)?;
    Ok(projection)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Budget;
    use forl_plan::{Row, Sense, Variable};

    #[test]
    fn a_missing_sibling_or_wrong_leaf_cannot_prove_coverage() {
        let p = Problem::new(Digest32::of("forl.lattice.test", b"fork"), vec![Variable {
            name: "lots".into(), lower: Q::ZERO, upper: Some(Q::integer(3)), profit: Q::ONE,
        }], vec![Row {
            name: "limit".into(), sense: Sense::AtMost, terms: vec![(0, Q::ONE)],
            rhs: Q::new(3, 2).unwrap(),
        }]).unwrap();
        let steps = [(0, Q::ONE)];
        let mut budget = Budget::new(1000);
        let mut plan = project(&p, &steps, 3, &mut budget).unwrap();
        let last = plan.proof.pop().unwrap();
        assert_eq!(plan.verify(&p, &steps, &mut budget), Err(InvalidProof));
        plan.proof.push(last);
        plan.proof.swap(1, 2);
        assert!(plan.verify(&p, &steps, &mut budget).is_err());
    }
}
