//! Typed §58.4 region tree, capability rows, and the narrowing of a context to its region (BD-033).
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

    /// The bits of asupersync's own `CapMask`.
    const fn bits(self) -> u8 {
        self.spawn as u8
            | (self.time as u8) << 1
            | (self.random as u8) << 2
            | (self.io as u8) << 3
            | (self.remote as u8) << 4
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

mod sealed {
    pub trait Sealed {}
}

/// A region of §58.4 that a job can run in. Its type carries its capabilities: a job that uses its [`Cx`] for more than the row
/// grants does not compile. The regions above these only hold others.
///
/// The table is closed. Another crate cannot declare a region that has more than its row:
///
/// ```compile_fail,E0277
/// use forl_runtime::{JobRegion, RegionRow, cap};
/// struct Loose;
/// impl JobRegion for Loose {
///     type Caps = cap::All;
///     const ROW: RegionRow = RegionRow::PlantStep;
/// }
/// ```
pub trait JobRegion: sealed::Sealed + 'static {
    type Caps: cap::CapSetRuntimeMask + cap::SubsetOf<cap::All> + Send + Sync + 'static;
    const ROW: RegionRow;
}

macro_rules! job_regions {
    ($($region:ident: $caps:ty = $row:ident;)*) => {$(
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $region;

        impl sealed::Sealed for $region {}

        impl JobRegion for $region {
            type Caps = $caps;
            const ROW: RegionRow = RegionRow::$row;
        }

        const _: () = assert!(
            <$caps as cap::CapSetRuntimeMask>::MASK.bits() == RegionRow::$row.spec().caps.bits(),
            "the capability type of a region differs from its row in REGION_ROWS"
        );
    )*};
}

job_regions! {
    StoreRegion: StoreCaps = Store;
    ScenarioVaultRegion: ScenarioVaultCaps = ScenarioVault;
    PlantStepRegion: PlantStepCaps = PlantStep;
    AgentSessionRegion: AgentSessionCaps = AgentSession;
    ScoringRegion: ScoringCaps = Scoring;
    SolverRegion: SolverCaps = Solver;
    WorkerBridgeRegion: WorkerBridgeCaps = WorkerBridge;
    FinanceBridgeRegion: FinanceBridgeCaps = FinanceBridge;
    OperationsRegion: OperationsCaps = Operations;
}

/// `cx` with the capabilities of the region and no others, for whoever enters it (§58.4). The type loses them, and so does what
/// the context carries at run time and hands on to the tasks that it starts.
///
/// asupersync asks for what a context carries where a task is started or a timer or a driver is wanted. `Cx::now` and the
/// `random_` calls go by the type alone, so code in a region uses the context that it is given and not `Cx::current()`, whose
/// type grants everything.
///
/// The vault of scenarios draws random numbers:
///
/// ```
/// use forl_runtime::{Cx, ScenarioVaultRegion, enter};
/// fn draw(cx: &Cx) -> u64 {
///     enter(ScenarioVaultRegion, cx).random_u64()
/// }
/// ```
///
/// A step of the plant cannot:
///
/// ```compile_fail,E0277
/// use forl_runtime::{Cx, PlantStepRegion, enter};
/// fn draw(cx: &Cx) -> u64 {
///     enter(PlantStepRegion, cx).random_u64()
/// }
/// ```
///
/// Nor can it go on into a region that may do more than itself:
///
/// ```compile_fail,E0308
/// use forl_runtime::{Cx, PlantStepRegion, ScenarioVaultRegion, enter};
/// fn draw(cx: &Cx) -> u64 {
///     enter(ScenarioVaultRegion, &enter(PlantStepRegion, cx)).random_u64()
/// }
/// ```
pub fn enter<R, Caps>(_region: R, cx: &Cx<Caps>) -> Cx<R::Caps>
where
    R: JobRegion,
    R::Caps: cap::SubsetOf<Caps>,
{
    // asupersync narrows what a context carries only for those who look the current one up, so it is looked up.
    let _narrowed = cx.restrict::<R::Caps>().set_current_restricted();
    Cx::current()
        .expect("the line above installed a context")
        .restrict()
}
