//! Typed §58.4 region tree, capability rows, and `Cx::restrict` narrowing (BD-033).
//!
//! Capability order follows `asupersync::cx::CapSet<SPAWN, TIME, RANDOM, IO, REMOTE>`.
//! Two invariants are enforced structurally and by [`validate_region_rows`]:
//! - `RANDOM` is granted **only** in [`RegionRow::ScenarioVault`] (§58.4).
//! - `TIME` is absent in [`RegionRow::PlantStep`] and [`RegionRow::Scoring`] (INV-TIME-06).

use asupersync::cx::{CapSet, Cx, cap};
use std::fmt;

/// Typed `CapSet` rows matching §58.4 verbatim (`<SPAWN, TIME, RANDOM, IO, REMOTE>`).
pub type StoreCaps = CapSet<false, true, false, true, false>;
pub type ScenarioVaultCaps = CapSet<false, false, true, true, false>;
pub type PlantStepCaps = CapSet<true, false, false, false, false>;
pub type AgentSessionCaps = CapSet<false, false, false, true, false>;
pub type ScoringCaps = CapSet<false, false, false, false, false>;
pub type SolverCaps = CapSet<true, false, false, false, false>;
pub type WorkerBridgeCaps = CapSet<false, true, false, true, false>;
pub type FinanceBridgeCaps = CapSet<false, true, false, true, false>;
pub type OperationsCaps = CapSet<true, true, false, true, false>;

/// Supervision strategy for a region (§58.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupervisionPolicy {
    RestForOne,
    OneForOne,
    Leaf,
}

/// Runtime capability bits mirroring `CapSet<SPAWN, TIME, RANDOM, IO, REMOTE>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionCaps {
    pub spawn: bool,
    pub time: bool,
    pub random: bool,
    pub io: bool,
    pub remote: bool,
}

impl RegionCaps {
    pub const fn new(spawn: bool, time: bool, random: bool, io: bool, remote: bool) -> Self {
        Self {
            spawn,
            time,
            random,
            io,
            remote,
        }
    }
}

/// Every named region in the FORL process tree (§58.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RegionRow {
    ForlProcess,
    Store,
    ScenarioVault,
    Arena,
    Episode,
    PlantStep,
    AgentSession,
    Scoring,
    Solver,
    WorkerBridge,
    FinanceBridge,
    Operations,
}

impl RegionRow {
    pub const fn name(self) -> &'static str {
        match self {
            Self::ForlProcess => "ForlProcessRegion",
            Self::Store => "StoreRegion",
            Self::ScenarioVault => "ScenarioVaultRegion",
            Self::Arena => "ArenaRegion",
            Self::Episode => "EpisodeRegion",
            Self::PlantStep => "PlantStepRegion",
            Self::AgentSession => "AgentSessionRegion",
            Self::Scoring => "ScoringRegion",
            Self::Solver => "SolverRegion",
            Self::WorkerBridge => "WorkerBridgeRegion",
            Self::FinanceBridge => "FinanceBridgeRegion",
            Self::Operations => "OperationsRegion",
        }
    }

    pub const fn spec(self) -> &'static RegionSpec {
        let mut i = 0;
        while i < REGION_ROWS.len() {
            if REGION_ROWS[i].row as u8 == self as u8 {
                return &REGION_ROWS[i];
            }
            i += 1;
        }
        unreachable!()
    }
}

/// One row of the §58.4 region table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionSpec {
    pub row: RegionRow,
    pub parent: Option<RegionRow>,
    pub supervision: SupervisionPolicy,
    pub caps: RegionCaps,
    pub obligations: &'static [&'static str],
}

/// Authoritative §58.4 region tree table.
pub const REGION_ROWS: &[RegionSpec] = &[
    RegionSpec {
        row: RegionRow::ForlProcess,
        parent: None,
        supervision: SupervisionPolicy::RestForOne,
        caps: RegionCaps::new(true, true, false, true, false),
        obligations: &[],
    },
    RegionSpec {
        row: RegionRow::Store,
        parent: Some(RegionRow::ForlProcess),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(false, true, false, true, false),
        obligations: &[],
    },
    RegionSpec {
        row: RegionRow::ScenarioVault,
        parent: Some(RegionRow::ForlProcess),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(false, false, true, true, false),
        obligations: &[],
    },
    RegionSpec {
        row: RegionRow::Arena,
        parent: Some(RegionRow::ForlProcess),
        supervision: SupervisionPolicy::OneForOne,
        caps: RegionCaps::new(true, true, false, true, false),
        obligations: &[],
    },
    RegionSpec {
        row: RegionRow::Episode,
        parent: Some(RegionRow::Arena),
        supervision: SupervisionPolicy::OneForOne,
        caps: RegionCaps::new(true, false, false, true, false),
        obligations: &["OB-EPISODE"],
    },
    RegionSpec {
        row: RegionRow::PlantStep,
        parent: Some(RegionRow::Episode),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(true, false, false, false, false),
        obligations: &["OB-SEAL"],
    },
    RegionSpec {
        row: RegionRow::AgentSession,
        parent: Some(RegionRow::Episode),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(false, false, false, true, false),
        obligations: &["OB-ACTION"],
    },
    RegionSpec {
        row: RegionRow::Scoring,
        parent: Some(RegionRow::Episode),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(false, false, false, false, false),
        obligations: &[],
    },
    RegionSpec {
        row: RegionRow::Solver,
        parent: Some(RegionRow::ForlProcess),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(true, false, false, false, false),
        obligations: &[],
    },
    RegionSpec {
        row: RegionRow::WorkerBridge,
        parent: Some(RegionRow::ForlProcess),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(false, true, false, true, false),
        obligations: &[],
    },
    RegionSpec {
        row: RegionRow::FinanceBridge,
        parent: Some(RegionRow::ForlProcess),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(false, true, false, true, false),
        obligations: &["OB-POST"],
    },
    RegionSpec {
        row: RegionRow::Operations,
        parent: Some(RegionRow::ForlProcess),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(true, true, false, true, false),
        obligations: &["OB-NOMINATION"],
    },
];

/// Violation detected by [`validate_region_rows`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegionRowViolation {
    pub row: RegionRow,
    pub rule: &'static str,
    pub detail: String,
}

impl fmt::Display for RegionRowViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}): {}", self.row.name(), self.rule, self.detail)
    }
}

/// Verify the §58.4 region-row invariants:
/// - `RANDOM` is granted only in `ScenarioVaultRegion`;
/// - `TIME` is absent in `PlantStepRegion` and `ScoringRegion` (INV-TIME-06);
/// - `REMOTE` is absent across all in-process WK0/M0/M1 regions;
/// - `ForlProcessRegion` uses `RestForOne`; `ArenaRegion`/`EpisodeRegion` use `OneForOne`.
pub fn validate_region_rows(rows: &[RegionSpec]) -> Result<(), Vec<RegionRowViolation>> {
    let mut violations = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut vault_seen = false;
    let mut root_seen = false;
    for spec in rows {
        if !seen.insert(spec.row) {
            violations.push(RegionRowViolation {
                row: spec.row,
                rule: "DUPLICATE-ROW",
                detail: format!("{} declared more than once", spec.row.name()),
            });
        }
        if spec.row == RegionRow::ForlProcess {
            root_seen = true;
            if spec.supervision != SupervisionPolicy::RestForOne {
                violations.push(RegionRowViolation {
                    row: spec.row,
                    rule: "ROOT-SUPERVISION",
                    detail: "ForlProcessRegion must use rest_for_one supervision".into(),
                });
            }
        }
        if matches!(spec.row, RegionRow::Arena | RegionRow::Episode)
            && spec.supervision != SupervisionPolicy::OneForOne
        {
            violations.push(RegionRowViolation {
                row: spec.row,
                rule: "ARENA-EPISODE-SUPERVISION",
                detail: format!(
                    "{} must use one_for_one supervision (§58.4)",
                    spec.row.name()
                ),
            });
        }
        if spec.row == RegionRow::ScenarioVault {
            vault_seen = true;
            if !spec.caps.random {
                violations.push(RegionRowViolation {
                    row: spec.row,
                    rule: "VAULT-RANDOM",
                    detail: "ScenarioVaultRegion must declare RANDOM = 1".into(),
                });
            }
        } else if spec.caps.random {
            violations.push(RegionRowViolation {
                row: spec.row,
                rule: "RANDOM-CONFINEMENT",
                detail: format!(
                    "{} declares RANDOM = 1; only ScenarioVaultRegion may carry RANDOM (§58.4)",
                    spec.row.name()
                ),
            });
        }
        if matches!(spec.row, RegionRow::PlantStep | RegionRow::Scoring) && spec.caps.time {
            violations.push(RegionRowViolation {
                row: spec.row,
                rule: "INV-TIME-06",
                detail: format!("{} must not carry TIME capability", spec.row.name()),
            });
        }
        if spec.caps.remote {
            violations.push(RegionRowViolation {
                row: spec.row,
                rule: "REMOTE-ABSENT",
                detail: format!("{} must not carry REMOTE capability", spec.row.name()),
            });
        }
    }
    if !root_seen {
        violations.push(RegionRowViolation {
            row: RegionRow::ForlProcess,
            rule: "ROOT-MISSING",
            detail: "ForlProcessRegion is missing from region table".into(),
        });
    }
    if !vault_seen {
        violations.push(RegionRowViolation {
            row: RegionRow::ScenarioVault,
            rule: "VAULT-MISSING",
            detail: "ScenarioVaultRegion is missing from region table".into(),
        });
    }
    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations)
    }
}

/// Narrow a full-capability context to the typed capability set of each §58.4 region via `Cx::restrict`.
pub fn restrict_store<Caps>(cx: &Cx<Caps>) -> Cx<StoreCaps>
where
    StoreCaps: cap::SubsetOf<Caps>,
{
    cx.restrict::<StoreCaps>()
}

pub fn restrict_scenario_vault<Caps>(cx: &Cx<Caps>) -> Cx<ScenarioVaultCaps>
where
    ScenarioVaultCaps: cap::SubsetOf<Caps>,
{
    cx.restrict::<ScenarioVaultCaps>()
}

pub fn restrict_plant_step<Caps>(cx: &Cx<Caps>) -> Cx<PlantStepCaps>
where
    PlantStepCaps: cap::SubsetOf<Caps>,
{
    cx.restrict::<PlantStepCaps>()
}

pub fn restrict_agent_session<Caps>(cx: &Cx<Caps>) -> Cx<AgentSessionCaps>
where
    AgentSessionCaps: cap::SubsetOf<Caps>,
{
    cx.restrict::<AgentSessionCaps>()
}

pub fn restrict_scoring<Caps>(cx: &Cx<Caps>) -> Cx<ScoringCaps>
where
    ScoringCaps: cap::SubsetOf<Caps>,
{
    cx.restrict::<ScoringCaps>()
}

pub fn restrict_solver<Caps>(cx: &Cx<Caps>) -> Cx<SolverCaps>
where
    SolverCaps: cap::SubsetOf<Caps>,
{
    cx.restrict::<SolverCaps>()
}

pub fn restrict_worker_bridge<Caps>(cx: &Cx<Caps>) -> Cx<WorkerBridgeCaps>
where
    WorkerBridgeCaps: cap::SubsetOf<Caps>,
{
    cx.restrict::<WorkerBridgeCaps>()
}

pub fn restrict_finance_bridge<Caps>(cx: &Cx<Caps>) -> Cx<FinanceBridgeCaps>
where
    FinanceBridgeCaps: cap::SubsetOf<Caps>,
{
    cx.restrict::<FinanceBridgeCaps>()
}

pub fn restrict_operations<Caps>(cx: &Cx<Caps>) -> Cx<OperationsCaps>
where
    OperationsCaps: cap::SubsetOf<Caps>,
{
    cx.restrict::<OperationsCaps>()
}
