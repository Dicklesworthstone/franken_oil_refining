//! A policy for a finite scenario tree. The study owns proof and private
//! outcomes. An actor can query the decision table using just the current
//! time and released public observations. There is no branch selector.

use crate::lattice::{Projection, ProjectionError, project};
use forl_plan::scenario::{History, NonanticipativityCertificate, ScenarioError, SimTimeNs, Tree};
use forl_plan::{Arithmetic, Digest32, Q, WorkMeter};
use std::collections::BTreeMap;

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
        self.table.get(&time).ok_or(PolicyError::UnknownTime)?
            .get(&actual.at(time)).map(Vec::as_slice).ok_or(PolicyError::UnknownHistory)
    }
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
        tree: &'a Tree, steps: &[(usize, Q)], node_limit: u64, meter: &mut dyn WorkMeter,
    ) -> Result<Self, PolicyError> {
        let mut expanded = Vec::new();
        for branch in 0..tree.scenarios().len() {
            for &(j, step) in steps {
                let index = tree.index(branch, j).ok_or(PolicyError::UnknownColumn(j))?;
                expanded.push((index, step));
            }
        }
        expanded.sort_unstable_by_key(|&(index, _)| index);
        let projection = project(tree.problem(), &expanded, node_limit, meter)
            .map_err(PolicyError::Projection)?;
        let primal = projection.executed().primal();
        let information = tree.replay(primal).map_err(PolicyError::Scenario)?;
        if information.expected() != projection.executed().lower() {
            return Err(PolicyError::InconsistentPlan);
        }
        let mut table = Table::new();
        for (branch, s) in tree.scenarios().iter().enumerate() {
            let mut actions = BTreeMap::<SimTimeNs, Vec<Action>>::new();
            for (j, d) in tree.decisions().iter().enumerate() {
                let index = tree.index(branch, j).ok_or(PolicyError::UnknownColumn(j))?;
                actions.entry(d.time()).or_default().push(Action {
                    column: j, name: s.problem.variables()[j].name.clone(), amount: primal[index],
                });
            }
            for (time, group) in actions {
                let public = s.history.at(time);
                let retained = table.entry(time).or_default().entry(public).or_insert_with(|| group.clone());
                if retained != &group { return Err(PolicyError::InconsistentPlan); }
            }
        }
        Ok(Self {
            tree, steps: expanded, projection, information, dispatch: Dispatch { table },
        })
    }

    pub fn dispatch(&self) -> &Dispatch { &self.dispatch }
    pub fn projection(&self) -> &Projection { &self.projection }
    pub fn information(&self) -> &NonanticipativityCertificate { &self.information }
    pub fn expanded_steps(&self) -> &[(usize, Q)] { &self.steps }

    /// Incremental expected value of observing a finer signal under the
    /// same finite law. Charge the quoted, unconditional fee exactly once.
    pub fn advantage(&self, baseline: &Self, fee: Q) -> Result<Q, PolicyError> {
        if fee < Q::ZERO { return Err(PolicyError::NegativeFee); }
        if self.steps != baseline.steps || !self.tree.refines(baseline.tree) {
            return Err(PolicyError::Incomparable);
        }
        let gain = self.information.expected().sub(baseline.information.expected())
            .map_err(PolicyError::Arithmetic)?;
        if gain < Q::ZERO { return Err(PolicyError::InconsistentPlan); }
        gain.sub(fee).map_err(PolicyError::Arithmetic)
    }
}
