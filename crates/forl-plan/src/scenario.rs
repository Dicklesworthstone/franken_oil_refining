//! Finite weighted planning with information released over time (§26.2).
//!
//! Each branch keeps its own plant rows, limits and payoffs. The column
//! roster gives a common action vocabulary. At a given decision time,
//! branches that have seen the same observations must choose the same
//! action. A hidden objective coefficient never separates two histories.

use crate::{
    Arithmetic, Digest32, Encoder, ModelError, Problem, Q, Row, Sense, Variable, encode_q,
};
use forl_claim::filtration::partition;
pub use forl_claim::filtration::{History, InfoFiltrationId, InfoKey, SimTimeNs};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Scenario {
    pub id: Digest32,
    pub probability: Q,
    pub history: History,
    pub problem: Problem,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Decision {
    at: SimTimeNs,
    reads: BTreeSet<Digest32>,
}

impl Decision {
    pub fn at(at: SimTimeNs) -> Self {
        Self {
            at,
            reads: BTreeSet::new(),
        }
    }
    pub fn time(&self) -> SimTimeNs {
        self.at
    }

    /// An explicit condition requires an available release of this key in
    /// every branch. An ordinary decision needs no explicit condition and
    /// can adapt to all observations that have actually arrived by its time.
    pub fn read(mut self, key: Digest32) -> Self {
        self.reads.insert(key);
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScenarioError {
    Empty,
    ColumnMismatch(usize),
    DuplicateScenario(Digest32),
    InvalidProbability(usize),
    ProbabilitySum(Q),
    Unavailable {
        branch: usize,
        column: usize,
        key: Digest32,
    },
    UnequalActions {
        first: usize,
        second: usize,
        column: usize,
    },
    WrongLength,
    StaleRecord,
    Arithmetic(Arithmetic),
    Model(ModelError),
}

impl ScenarioError {
    pub fn refusal_code(&self) -> Option<u16> {
        matches!(self, Self::Unavailable { .. }).then_some(510)
    }

    pub fn subcase(&self) -> Option<&'static str> {
        self.refusal_code()
            .map(|_| "tree_conditioned_on_unavailable_info")
    }
}

impl From<Arithmetic> for ScenarioError {
    fn from(error: Arithmetic) -> Self {
        Self::Arithmetic(error)
    }
}

/// Branch-major deterministic equivalent. The original histories and
/// decision clocks are retained independently of the generated link rows.
#[derive(Clone, Debug)]
pub struct Tree {
    scenarios: Vec<Scenario>,
    decisions: Vec<Decision>,
    problem: Problem,
    partition: Digest32,
}

fn stages(decisions: &[Decision]) -> BTreeMap<SimTimeNs, Vec<usize>> {
    let mut stages = BTreeMap::<_, Vec<_>>::new();
    for (j, d) in decisions.iter().enumerate() {
        stages.entry(d.at).or_default().push(j);
    }
    stages
}

fn membership(e: &mut Encoder, scenario: &Scenario, time: SimTimeNs, anchor: usize) {
    e.field(scenario.id.as_bytes());
    e.field(&time.0.to_le_bytes());
    e.field(&(anchor as u64).to_le_bytes());
    let releases = scenario.history.released(time);
    e.field(&(releases.len() as u64).to_le_bytes());
    for key in releases {
        e.field(key.event().as_bytes());
    }
}

impl Tree {
    /// Supply one clock for every column, including later operating choices.
    /// Probabilities must already sum to one exactly.
    pub fn new(scenarios: Vec<Scenario>, decisions: Vec<Decision>) -> Result<Self, ScenarioError> {
        use ScenarioError::*;
        let first = scenarios.first().ok_or(Empty)?;
        let width = decisions.len();
        let mut ids = BTreeSet::new();
        let mut total = Q::ZERO;
        let mut e = Encoder::new();
        e.field(InfoFiltrationId::shared().0.as_bytes());
        e.field(&(scenarios.len() as u64).to_le_bytes());
        for (i, s) in scenarios.iter().enumerate() {
            if !ids.insert(s.id) {
                return Err(DuplicateScenario(s.id));
            }
            if s.probability <= Q::ZERO {
                return Err(InvalidProbability(i));
            }
            total = total.add(s.probability)?;
            let columns = s.problem.variables();
            if columns.len() != width
                || columns
                    .iter()
                    .zip(first.problem.variables())
                    .any(|(a, b)| a.name != b.name)
            {
                return Err(ColumnMismatch(i));
            }
            for (j, d) in decisions.iter().enumerate() {
                for &key in &d.reads {
                    if !s.history.visible(key, d.at) {
                        return Err(Unavailable {
                            branch: i,
                            column: j,
                            key,
                        });
                    }
                }
            }
            e.field(s.id.as_bytes());
            encode_q(&mut e, s.probability);
            e.field(s.problem.digest().as_bytes());
            e.field(s.history.digest().as_bytes());
        }
        if total != Q::ONE {
            return Err(ProbabilitySum(total));
        }
        e.field(&(width as u64).to_le_bytes());
        for d in &decisions {
            e.field(&d.at.0.to_le_bytes());
            e.field(&(d.reads.len() as u64).to_le_bytes());
            for key in &d.reads {
                e.field(key.as_bytes());
            }
        }
        let context = Digest32::of("forl.plan.scenarios.v1", &e.into_bytes());
        let size = scenarios.len().checked_mul(width).ok_or(WrongLength)?;
        let mut variables = Vec::with_capacity(size);
        let mut rows = Vec::new();
        for (i, s) in scenarios.iter().enumerate() {
            for v in s.problem.variables() {
                variables.push(Variable {
                    name: format!("branch/{i}/{}", v.name),
                    lower: v.lower,
                    upper: v.upper,
                    profit: s.probability.mul(v.profit)?,
                });
            }
            for row in s.problem.rows() {
                rows.push(Row {
                    name: format!("branch/{i}/{}", row.name),
                    sense: row.sense,
                    rhs: row.rhs,
                    terms: row.terms.iter().map(|&(j, a)| (i * width + j, a)).collect(),
                });
            }
        }
        let histories: Vec<_> = scenarios.iter().map(|s| &s.history).collect();
        let mut classes = Encoder::new();
        for (time, columns) in stages(&decisions) {
            let mut anchors = vec![0; scenarios.len()];
            for group in partition(&histories, time) {
                // A star enforces all pairwise equalities with k-1 rows.
                let anchor = group[0];
                for &i in &group {
                    anchors[i] = anchor;
                }
                for &i in &group[1..] {
                    for &j in &columns {
                        rows.push(Row {
                            name: format!("shared/{j}/{anchor}/{i}"),
                            sense: Sense::Equal,
                            rhs: Q::ZERO,
                            terms: vec![
                                (anchor * width + j, Q::ONE),
                                (i * width + j, Q::integer(-1)),
                            ],
                        });
                    }
                }
            }
            for (s, anchor) in scenarios.iter().zip(anchors) {
                membership(&mut classes, s, time, anchor);
            }
        }
        let partition = Digest32::of("forl.plan.partition.v1", &classes.into_bytes());
        let problem = Problem::new(context, variables, rows).map_err(Model)?;
        Ok(Self {
            scenarios,
            decisions,
            problem,
            partition,
        })
    }

    pub fn problem(&self) -> &Problem {
        &self.problem
    }
    pub fn partition(&self) -> Digest32 {
        self.partition
    }
    /// Trusted inputs for policy construction. Only the current public
    /// observation prefix should be passed to the action selector.
    pub fn scenarios(&self) -> &[Scenario] {
        &self.scenarios
    }
    pub fn decisions(&self) -> &[Decision] {
        &self.decisions
    }

    /// Check whether all actions feasible under the other information law
    /// remain available here. No change of price, plant, weight or decision
    /// clock may masquerade as the value of a better signal.
    pub fn refines(&self, other: &Self) -> bool {
        if self.decisions != other.decisions
            || self.scenarios.len() != other.scenarios.len()
            || self.scenarios.iter().zip(&other.scenarios).any(|(a, b)| {
                a.id != b.id
                    || a.probability != b.probability
                    || a.problem.digest() != b.problem.digest()
            })
        {
            return false;
        }
        for time in stages(&self.decisions).keys() {
            // Each finer class must project onto exactly one coarser class.
            let mut parents = BTreeMap::new();
            for (a, b) in self.scenarios.iter().zip(&other.scenarios) {
                let parent = b.history.at(*time);
                if *parents.entry(a.history.at(*time)).or_insert(parent) != parent {
                    return false;
                }
            }
        }
        true
    }

    /// Map a branch-local column to the deterministic equivalent, including
    /// for batch projection of the same control in every branch.
    pub fn index(&self, branch: usize, column: usize) -> Option<usize> {
        if branch >= self.scenarios.len() || column >= self.decisions.len() {
            return None;
        }
        Some(branch * self.decisions.len() + column)
    }

    /// Reconstruct the visible information independently of the compiled
    /// equalities. Check exact actions before computing any reported value.
    /// LP feasibility and objective bounds require the numerical checker.
    pub fn replay(&self, primal: &[Q]) -> Result<NonanticipativityCertificate, ScenarioError> {
        if primal.len() != self.problem.variables().len() {
            return Err(ScenarioError::WrongLength);
        }
        let width = self.decisions.len();
        let mut classes = Encoder::new();
        let mut out = Encoder::new();
        out.field(InfoFiltrationId::shared().0.as_bytes());
        out.field(self.problem.digest().as_bytes());
        out.field(&(self.scenarios.len() as u64).to_le_bytes());
        for s in &self.scenarios {
            out.field(s.id.as_bytes());
            out.field(s.history.digest().as_bytes());
        }
        let clocks = stages(&self.decisions);
        out.field(&(clocks.len() as u64).to_le_bytes());
        for (time, columns) in clocks {
            let mut representatives = BTreeMap::new();
            out.field(&time.0.to_le_bytes());
            for (i, s) in self.scenarios.iter().enumerate() {
                // Compare the actual released triples, independently of
                // the builder's class map and cached prefix digests.
                let releases = s.history.released(time);
                let visible: Vec<_> = releases
                    .iter()
                    .map(|k| (k.available(), k.key(), k.value()))
                    .collect();
                let first = *representatives.entry(visible).or_insert(i);
                membership(&mut classes, s, time, first);
                let mut actions = Encoder::new();
                for &j in &columns {
                    let x = primal[i * width + j];
                    if x != primal[first * width + j] {
                        return Err(ScenarioError::UnequalActions {
                            first,
                            second: i,
                            column: j,
                        });
                    }
                    actions.field(&(j as u64).to_le_bytes());
                    encode_q(&mut actions, x);
                }
                out.field(Digest32::of("forl.plan.actions.v1", &actions.into_bytes()).as_bytes());
                out.field(&(releases.len() as u64).to_le_bytes());
                for signal in releases {
                    out.field(signal.key().as_bytes());
                    out.field(signal.value().as_bytes());
                    out.field(&signal.available().0.to_le_bytes());
                    out.field(signal.event().as_bytes());
                }
            }
        }
        let mut realized = Vec::with_capacity(self.scenarios.len());
        let mut expected = Q::ZERO;
        for (s, x) in self.scenarios.iter().zip(primal.chunks_exact(width)) {
            let mut value = Q::ZERO;
            for (v, &quantity) in s.problem.variables().iter().zip(x) {
                value = value.add(v.profit.mul(quantity)?)?;
            }
            realized.push(value);
            expected = expected.add(s.probability.mul(value)?)?;
        }
        let partition = Digest32::of("forl.plan.partition.v1", &classes.into_bytes());
        if partition != self.partition {
            return Err(ScenarioError::StaleRecord);
        }
        out.field(partition.as_bytes());
        Ok(NonanticipativityCertificate {
            tree: self.problem.digest(),
            partition,
            expected,
            realized,
            record: out.into_bytes(),
        })
    }
}

/// Conditional on the supplied histories. Retains the release evidence
/// and action digests for replay against an independently admitted tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NonanticipativityCertificate {
    tree: Digest32,
    partition: Digest32,
    expected: Q,
    realized: Vec<Q>,
    record: Vec<u8>,
}

impl NonanticipativityCertificate {
    pub fn filtration(&self) -> InfoFiltrationId {
        InfoFiltrationId::shared()
    }
    pub fn tree(&self) -> Digest32 {
        self.tree
    }
    pub fn partition(&self) -> Digest32 {
        self.partition
    }
    pub fn expected(&self) -> Q {
        self.expected
    }
    pub fn realized(&self) -> &[Q] {
        &self.realized
    }
    pub fn export(&self) -> &[u8] {
        &self.record
    }

    pub fn verify(&self, admitted: &Tree, primal: &[Q]) -> Result<(), ScenarioError> {
        if admitted.replay(primal)? != *self {
            return Err(ScenarioError::StaleRecord);
        }
        Ok(())
    }
}
