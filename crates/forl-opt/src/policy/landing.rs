//! Bind causal policy branches to the physical schedules they actually run.
//!
//! Scenario ids select evidence for independent replay, never actor actions.
//! Actors still use `Dispatch::at` with only released public observations.

use super::{BoundedPolicy, Policy, PolicyError};
use forl_plan::landing::{self, Ledger, Schedule};
use forl_plan::scenario::{NonanticipativityCertificate, Tree};
use forl_plan::{Arithmetic, Digest32, Q, Stop, WorkMeter, WorkUnits};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LandingError {
    DuplicateScenario(Digest32),
    UnknownScenario(Digest32),
    MissingScenario(Digest32),
    StaleSchedule(Digest32),
    BatchGridMismatch(Digest32),
    ClockMismatch(Digest32),
    InvalidClocks {
        scenario: Digest32,
        error: landing::Error,
    },
    Policy(PolicyError),
    Replay {
        scenario: Digest32,
        error: landing::Error,
    },
    Stopped {
        scenario: Digest32,
        stop: Stop,
    },
    Arithmetic(Arithmetic),
    InconsistentAccounts,
}

impl From<Arithmetic> for LandingError {
    fn from(error: Arithmetic) -> Self {
        Self::Arithmetic(error)
    }
}

/// One physically replayed outcome under the original scenario law.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandingBranch {
    scenario: Digest32,
    probability: Q,
    ledger: Ledger,
}

impl LandingBranch {
    pub fn scenario(&self) -> Digest32 {
        self.scenario
    }
    pub fn probability(&self) -> Q {
        self.probability
    }
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }
}

/// All physical ledgers, in the tree's scenario order. `expected` is the
/// achieved policy contribution, not a claim that its optimum is known.
/// Original cargo invoices and landing fees remain in every branch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandingReplay {
    tree: Digest32,
    branches: Vec<LandingBranch>,
    expected: Q,
}

impl LandingReplay {
    pub fn tree(&self) -> Digest32 {
        self.tree
    }
    pub fn branches(&self) -> &[LandingBranch] {
        &self.branches
    }
    pub fn expected(&self) -> Q {
        self.expected
    }
}

// Admit every mapping before spending proof or physical replay work. In
// particular, the order of the supplied schedules carries no meaning.
fn bind<'a>(
    tree: &Tree,
    expanded: &[(usize, Q)],
    schedules: &[(Digest32, &'a Schedule)],
) -> Result<Vec<&'a Schedule>, LandingError> {
    let mut by_id = BTreeMap::new();
    for &(id, schedule) in schedules {
        if by_id.insert(id, schedule).is_some() {
            return Err(LandingError::DuplicateScenario(id));
        }
    }
    let known: BTreeMap<_, _> = tree.scenarios().iter().map(|s| (s.id, s)).collect();
    for &id in by_id.keys() {
        if !known.contains_key(&id) {
            return Err(LandingError::UnknownScenario(id));
        }
    }
    let width = tree.decisions().len();
    let mut ordered = Vec::with_capacity(tree.scenarios().len());
    for (branch, scenario) in tree.scenarios().iter().enumerate() {
        let schedule = *by_id
            .get(&scenario.id)
            .ok_or(LandingError::MissingScenario(scenario.id))?;
        if schedule.problem().digest() != scenario.problem.digest() {
            return Err(LandingError::StaleSchedule(scenario.id));
        }
        let start = branch * width;
        let first = expanded.partition_point(|&(j, _)| j < start);
        let end = expanded.partition_point(|&(j, _)| j < start + width);
        let declared: Vec<_> = expanded[first..end]
            .iter()
            .map(|&(j, step)| (j - start, step))
            .collect();
        let mut actual = schedule.steps().to_vec();
        actual.sort_unstable_by_key(|&(j, _)| j);
        if actual != declared {
            return Err(LandingError::BatchGridMismatch(scenario.id));
        }
        // Numerical equality alone does not bind when the plan acts. An
        // unload decided after its event could otherwise use a future tide
        // or assay release while replaying a perfectly feasible LP vector.
        let purchases: Vec<_> = schedule
            .purchases()
            .iter()
            .map(|&j| tree.decisions()[j].time())
            .collect();
        let clocks =
            schedule
                .decisions(&purchases)
                .map_err(|error| LandingError::InvalidClocks {
                    scenario: scenario.id,
                    error,
                })?;
        if clocks
            .iter()
            .zip(tree.decisions())
            .any(|(a, b)| a.time() != b.time())
        {
            return Err(LandingError::ClockMismatch(scenario.id));
        }
        ordered.push(schedule);
    }
    Ok(ordered)
}

fn replay(
    tree: &Tree,
    information: &NonanticipativityCertificate,
    primal: &[Q],
    schedules: Vec<&Schedule>,
    meter: &mut dyn WorkMeter,
) -> Result<LandingReplay, LandingError> {
    let width = tree.decisions().len();
    let mut branches = Vec::with_capacity(schedules.len());
    let mut expected = Q::ZERO;
    for (branch, (scenario, schedule)) in tree.scenarios().iter().zip(schedules).enumerate() {
        meter
            .charge(WorkUnits(1))
            .map_err(|stop| LandingError::Stopped {
                scenario: scenario.id,
                stop,
            })?;
        let start = branch * width;
        let x = primal
            .get(start..start + width)
            .ok_or(LandingError::InconsistentAccounts)?;
        let ledger = schedule.replay(x).map_err(|error| LandingError::Replay {
            scenario: scenario.id,
            error,
        })?;
        if information.realized().get(branch) != Some(&ledger.contribution) {
            return Err(LandingError::InconsistentAccounts);
        }
        expected = expected.add(scenario.probability.mul(ledger.contribution)?)?;
        branches.push(LandingBranch {
            scenario: scenario.id,
            probability: scenario.probability,
            ledger,
        });
    }
    if expected != information.expected() {
        return Err(LandingError::InconsistentAccounts);
    }
    Ok(LandingReplay {
        tree: tree.problem().digest(),
        branches,
        expected,
    })
}

impl Policy<'_> {
    /// Verify the causal policy and replay every branch's actual unloading,
    /// raw stocks, processing, product sales and cash flows. The supplied
    /// scenario-to-schedule mapping must be complete, unique and exact.
    /// Each physical replay consumes work in addition to proof verification.
    pub fn replay_landing(
        &self,
        schedules: &[(Digest32, &Schedule)],
        meter: &mut dyn WorkMeter,
    ) -> Result<LandingReplay, LandingError> {
        let schedules = bind(self.tree, &self.steps, schedules)?;
        self.verify(meter).map_err(LandingError::Policy)?;
        replay(
            self.tree,
            &self.information,
            self.projection.executed().primal(),
            schedules,
            meter,
        )
    }
}

impl BoundedPolicy<'_> {
    /// Replay the executable incumbent's physical and financial outcomes
    /// under the same complete scenario law and exact batch grid. A capped
    /// search keeps its original optimization interval; this replay never
    /// promotes feasible dispatches into an optimality claim.
    pub fn replay_landing(
        &self,
        schedules: &[(Digest32, &Schedule)],
        meter: &mut dyn WorkMeter,
    ) -> Result<LandingReplay, LandingError> {
        let schedules = bind(self.tree, &self.steps, schedules)?;
        self.verify(meter).map_err(LandingError::Policy)?;
        replay(
            self.tree,
            &self.information,
            self.outcome.executed().primal(),
            schedules,
            meter,
        )
    }
}
