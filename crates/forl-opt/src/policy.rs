//! A policy for a finite scenario tree. The study owns proof and private
//! outcomes. An actor can query the decision table using just the current
//! time and released public observations. There is no branch selector.

use crate::lattice::{
    BatchOutcome, Projection, ProjectionError, project, project_bounded, project_bounded_seeded,
};
use forl_plan::scenario::{History, NonanticipativityCertificate, ScenarioError, SimTimeNs, Tree};
use forl_plan::{Arithmetic, Digest32, Q, WorkMeter, WorkUnits};
use std::collections::BTreeMap;

mod landing;
pub use landing::{LandingBranch, LandingError, LandingReplay};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PolicyError {
    UnknownColumn(usize),
    UnknownTime,
    UnknownHistory,
    InconsistentPlan,
    Incomparable,
    NegativeFee,
    Arithmetic(Arithmetic),
    Scenario(ScenarioError),
    Projection(ProjectionError),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Action {
    pub column: usize,
    pub name: String,
    pub amount: Q,
}

type Table = BTreeMap<SimTimeNs, BTreeMap<Digest32, Vec<Action>>>;

/// Read-only action selector. No candidate action is returned if the
/// actual public history is outside the finite law used for planning.
pub struct Dispatch {
    table: Table,
}

impl Dispatch {
    pub fn at(&self, time: SimTimeNs, actual: &History) -> Result<&[Action], PolicyError> {
        self.table
            .get(&time)
            .ok_or(PolicyError::UnknownTime)?
            .get(&actual.at(time))
            .map(Vec::as_slice)
            .ok_or(PolicyError::UnknownHistory)
    }
}

fn expand_steps(tree: &Tree, steps: &[(usize, Q)]) -> Result<Vec<(usize, Q)>, PolicyError> {
    let mut expanded = Vec::new();
    for branch in 0..tree.scenarios().len() {
        for &(j, step) in steps {
            let index = tree.index(branch, j).ok_or(PolicyError::UnknownColumn(j))?;
            expanded.push((index, step));
        }
    }
    expanded.sort_unstable_by_key(|&(index, _)| index);
    Ok(expanded)
}

fn replay_dispatch(
    tree: &Tree,
    primal: &[Q],
    expected: Q,
) -> Result<(NonanticipativityCertificate, Dispatch), PolicyError> {
    let information = tree.replay(primal).map_err(PolicyError::Scenario)?;
    if information.expected() != expected {
        return Err(PolicyError::InconsistentPlan);
    }
    let mut table = Table::new();
    for (branch, s) in tree.scenarios().iter().enumerate() {
        let mut actions = BTreeMap::<SimTimeNs, Vec<Action>>::new();
        for (j, d) in tree.decisions().iter().enumerate() {
            let index = tree.index(branch, j).ok_or(PolicyError::UnknownColumn(j))?;
            actions.entry(d.time()).or_default().push(Action {
                column: j,
                name: s.problem.variables()[j].name.clone(),
                amount: primal[index],
            });
        }
        for (time, group) in actions {
            let public = s.history.at(time);
            let retained = table
                .entry(time)
                .or_default()
                .entry(public)
                .or_insert_with(|| group.clone());
            if retained != &group {
                return Err(PolicyError::InconsistentPlan);
            }
        }
    }
    Ok((information, Dispatch { table }))
}

fn comparable(
    tree: &Tree,
    steps: &[(usize, Q)],
    baseline: &Tree,
    baseline_steps: &[(usize, Q)],
    fee: Q,
) -> Result<(), PolicyError> {
    if fee < Q::ZERO {
        return Err(PolicyError::NegativeFee);
    }
    if steps != baseline_steps || !tree.refines(baseline) {
        return Err(PolicyError::Incomparable);
    }
    Ok(())
}

pub struct Policy<'a> {
    tree: &'a Tree,
    steps: Vec<(usize, Q)>,
    projection: Projection,
    information: NonanticipativityCertificate,
    dispatch: Dispatch,
}

impl<'a> Policy<'a> {
    /// Step indices are branch-local. All branches execute the same batch
    /// sizes. A branch's LP relaxation cannot earn executable profit.
    pub fn solve(
        tree: &'a Tree,
        steps: &[(usize, Q)],
        node_limit: u64,
        meter: &mut dyn WorkMeter,
    ) -> Result<Self, PolicyError> {
        let expanded = expand_steps(tree, steps)?;
        let projection = project(tree.problem(), &expanded, node_limit, meter)
            .map_err(PolicyError::Projection)?;
        meter
            .charge(WorkUnits(1))
            .map_err(|stop| PolicyError::Projection(ProjectionError::Stopped(stop)))?;
        let (information, dispatch) = replay_dispatch(
            tree,
            projection.executed().primal(),
            projection.executed().lower(),
        )?;
        Ok(Self {
            tree,
            steps: expanded,
            projection,
            information,
            dispatch,
        })
    }

    pub fn dispatch(&self) -> &Dispatch {
        &self.dispatch
    }
    pub fn projection(&self) -> &Projection {
        &self.projection
    }
    pub fn information(&self) -> &NonanticipativityCertificate {
        &self.information
    }
    pub fn expanded_steps(&self) -> &[(usize, Q)] {
        &self.steps
    }

    /// Replay both the complete batch proof and the history-only action
    /// table without re-solving. Physical schedule adapters use this same
    /// check before admitting any branch's landing or production accounts.
    pub fn verify(&self, meter: &mut dyn WorkMeter) -> Result<(), PolicyError> {
        self.projection
            .verify(self.tree.problem(), &self.steps, meter)
            .map_err(PolicyError::Projection)?;
        meter
            .charge(WorkUnits(1))
            .map_err(|stop| PolicyError::Projection(ProjectionError::Stopped(stop)))?;
        let (information, dispatch) = replay_dispatch(
            self.tree,
            self.projection.executed().primal(),
            self.projection.executed().lower(),
        )?;
        if information != self.information || dispatch.table != self.dispatch.table {
            return Err(PolicyError::InconsistentPlan);
        }
        Ok(())
    }

    /// Incremental expected value of observing a finer signal under the
    /// same finite law. Charge the quoted, unconditional fee exactly once.
    pub fn advantage(&self, baseline: &Self, fee: Q) -> Result<Q, PolicyError> {
        comparable(self.tree, &self.steps, baseline.tree, &baseline.steps, fee)?;
        let gain = self
            .information
            .expected()
            .sub(baseline.information.expected())
            .map_err(PolicyError::Arithmetic)?;
        if gain < Q::ZERO {
            return Err(PolicyError::InconsistentPlan);
        }
        gain.sub(fee).map_err(PolicyError::Arithmetic)
    }
}

/// An executable, nonanticipative policy with a certified interval for the
/// best expected value under the supplied finite law. A node cap may leave
/// optimality unproved; only checked incumbent actions reach the dispatcher.
pub struct BoundedPolicy<'a> {
    tree: &'a Tree,
    steps: Vec<(usize, Q)>,
    outcome: BatchOutcome,
    information: NonanticipativityCertificate,
    dispatch: Dispatch,
}

impl<'a> BoundedPolicy<'a> {
    /// Step indices are branch-local and apply equally in every scenario.
    /// A capped search needs an incumbent. Exhausted work or cancellation,
    /// including during independent replay, still returns an error.
    pub fn solve(
        tree: &'a Tree,
        steps: &[(usize, Q)],
        node_limit: u64,
        meter: &mut dyn WorkMeter,
    ) -> Result<Self, PolicyError> {
        let expanded = expand_steps(tree, steps)?;
        let outcome = project_bounded(tree.problem(), &expanded, node_limit, meter)
            .map_err(PolicyError::Projection)?;
        meter
            .charge(WorkUnits(1))
            .map_err(|stop| PolicyError::Projection(ProjectionError::Stopped(stop)))?;
        let (information, dispatch) = replay_dispatch(
            tree,
            outcome.executed().primal(),
            outcome.executed().lower(),
        )?;
        Ok(Self {
            tree,
            steps: expanded,
            outcome,
            information,
            dispatch,
        })
    }

    /// Recheck an incumbent under the current tree before any bounded search.
    /// The vector uses this tree's branch-major column order; callers can
    /// supply a previous policy's primal only after mapping it to that order.
    /// No previous objective, dual, batch proof or information receipt is
    /// reused. Current rows, execution steps and released histories all apply.
    ///
    /// A zero or one node cap permits the certified root relaxation needed
    /// to bound the checked incumbent. Exhausted work and cancellation still
    /// fail, including while replaying the seed or final action table.
    pub fn solve_seeded(
        tree: &'a Tree,
        steps: &[(usize, Q)],
        incumbent: &[Q],
        node_limit: u64,
        meter: &mut dyn WorkMeter,
    ) -> Result<Self, PolicyError> {
        let expanded = expand_steps(tree, steps)?;
        meter
            .charge(WorkUnits(1))
            .map_err(|stop| PolicyError::Projection(ProjectionError::Stopped(stop)))?;
        tree.replay(incumbent).map_err(PolicyError::Scenario)?;
        let outcome =
            project_bounded_seeded(tree.problem(), &expanded, incumbent, node_limit, meter)
                .map_err(PolicyError::Projection)?;
        meter
            .charge(WorkUnits(1))
            .map_err(|stop| PolicyError::Projection(ProjectionError::Stopped(stop)))?;
        let (information, dispatch) = replay_dispatch(
            tree,
            outcome.executed().primal(),
            outcome.executed().lower(),
        )?;
        Ok(Self {
            tree,
            steps: expanded,
            outcome,
            information,
            dispatch,
        })
    }

    pub fn dispatch(&self) -> &Dispatch {
        &self.dispatch
    }
    pub fn outcome(&self) -> &BatchOutcome {
        &self.outcome
    }
    pub fn information(&self) -> &NonanticipativityCertificate {
        &self.information
    }
    pub fn expanded_steps(&self) -> &[(usize, Q)] {
        &self.steps
    }

    /// Bounds on the optimum, not uncertainty about the incumbent's value.
    /// The latter is exactly `information().expected()` under this model.
    pub fn expected_bounds(&self) -> [Q; 2] {
        [self.information.expected(), self.outcome.upper()]
    }

    /// Replay both numerical evidence and the history-only action table.
    pub fn verify(&self, meter: &mut dyn WorkMeter) -> Result<(), PolicyError> {
        self.outcome
            .verify(self.tree.problem(), &self.steps, meter)
            .map_err(PolicyError::Projection)?;
        meter
            .charge(WorkUnits(1))
            .map_err(|stop| PolicyError::Projection(ProjectionError::Stopped(stop)))?;
        let (information, dispatch) = replay_dispatch(
            self.tree,
            self.outcome.executed().primal(),
            self.outcome.executed().lower(),
        )?;
        if information != self.information || dispatch.table != self.dispatch.table {
            return Err(PolicyError::InconsistentPlan);
        }
        Ok(())
    }

    /// Bounds on the incremental optimal expected value of a finer signal.
    /// Both solves must share the physical law, weights, clocks and batch
    /// sizes. Cross each incumbent with the other solve's certified upper
    /// bound, then charge the nonnegative unconditional fee exactly once.
    /// A negative lower bound is retained when the search is inconclusive.
    pub fn advantage_bounds(&self, baseline: &Self, fee: Q) -> Result<[Q; 2], PolicyError> {
        comparable(self.tree, &self.steps, baseline.tree, &baseline.steps, fee)?;
        let finer = self.expected_bounds();
        let coarser = baseline.expected_bounds();
        let lower = finer[0]
            .sub(coarser[1])
            .and_then(|v| v.sub(fee))
            .map_err(PolicyError::Arithmetic)?;
        let upper = finer[1]
            .sub(coarser[0])
            .and_then(|v| v.sub(fee))
            .map_err(PolicyError::Arithmetic)?;
        Ok([lower, upper])
    }
}
