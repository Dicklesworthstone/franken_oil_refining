//! `asupersync::lab` deterministic harness, DPOR exploration campaigns, and X2 #34 coverage ratchet (§58.7; BD-033).
//!
//! No record emitted by this module contains AS wall time or a `trace_fingerprint` (INV-RT-04). The clock of the lab is
//! virtual, so a time that one of its findings names is the same in every run of the seed.

use asupersync::lab::{
    DporExplorer, ExplorationReport, ExplorerConfig, LabConfig, LabRunReport, LabRuntime,
    ScheduleExplorer,
};
use asupersync::trace::ReplayEvent;
use asupersync::types::{CancelReason, RegionId, Severity};
use forl_types::{Digest32, Encoder};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Pinned asupersync version recorded in coverage receipts (INV-RT-01).
pub const ASUPERSYNC_VERSION: &str = "0.7.0";

/// Domain tag for canonical explorer-configuration digests.
pub const EXPLORER_CONFIG_DOMAIN: &str = "forl.lab.explorer-config.v1";

/// Said of a run that is too long to be recorded whole. Nobody knows then whether one of its tasks panicked.
const NOT_RECORDED: &str = "the recording of this run is not whole";

/// Deterministic lab run configuration (§58.7). asupersync's generators cannot start from 0 and take 1 for it, so the seeds 0 and 1
/// are one schedule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForlLabConfig {
    pub seed: u64,
    pub entropy_seed: u64,
    pub worker_count: usize,
    pub max_steps: u64,
}

impl ForlLabConfig {
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self {
            seed,
            entropy_seed: seed,
            worker_count: 2,
            max_steps: 10_000,
        }
    }

    #[must_use]
    pub const fn with_entropy_seed(mut self, entropy_seed: u64) -> Self {
        self.entropy_seed = entropy_seed;
        self
    }

    #[must_use]
    pub const fn with_worker_count(mut self, worker_count: usize) -> Self {
        self.worker_count = worker_count;
        self
    }

    #[must_use]
    pub const fn with_max_steps(mut self, max_steps: u64) -> Self {
        self.max_steps = max_steps;
        self
    }

    #[must_use]
    pub fn to_asupersync(self) -> LabConfig {
        LabConfig::new(self.seed)
            .entropy_seed(self.entropy_seed)
            .worker_count(self.worker_count)
            .max_steps(self.max_steps)
            .panic_on_leak(false)
            .panic_on_cancellation_violation(false)
            .with_default_replay_recording()
    }
}

/// INV-RT-04-clean summary of one lab run (contains NO wall time and NO trace fingerprint).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForlLabReport {
    pub seed: u64,
    pub entropy_seed: u64,
    pub steps_total: u64,
    pub quiescent: bool,
    /// Regions that are not closed at the end. A cancelled region closes; one whose tasks just finished stays open.
    pub open_regions: usize,
    /// Tasks that panicked. The lab catches a panic, and none of its oracles or invariants speaks of it.
    pub panicked_tasks: usize,
    pub oracle_failures: Vec<String>,
    pub invariant_violations: Vec<String>,
}

impl ForlLabReport {
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.quiescent
            && self.panicked_tasks == 0
            && self.oracle_failures.is_empty()
            && self.invariant_violations.is_empty()
    }
}

/// How many tasks of a run panicked, from the lab's own recording of it, which ends here. `None` if the recording is not whole.
fn panicked_tasks(lab: &mut LabRuntime) -> Option<usize> {
    let recording = lab.finish_replay_recording()?;
    let panicked = |event: &&ReplayEvent| matches!(event, ReplayEvent::TaskCompleted { outcome, .. } if *outcome == Severity::Panicked.as_u8());
    recording
        .status()
        .is_lossless_from_start()
        .then(|| recording.trace().events.iter().filter(panicked).count())
}

/// The oracles that a run fails, by name.
fn failed_oracles(report: &LabRunReport) -> Vec<String> {
    let mut failed: Vec<String> = report
        .oracle_report
        .entries
        .iter()
        .filter(|entry| !entry.passed)
        .map(|entry| entry.invariant.clone())
        .collect();
    failed.sort();
    failed
}

/// Run a single scenario under [`LabRuntime`] and inspect quiescence plus all 12 runtime-fed oracles.
pub fn run_lab_scenario<F>(config: ForlLabConfig, scenario: F) -> ForlLabReport
where
    F: FnOnce(&mut LabRuntime),
{
    let mut lab = LabRuntime::new(config.to_asupersync());
    scenario(&mut lab);
    let report = lab.run_until_quiescent_with_report();
    let oracle_failures = failed_oracles(&report);
    let mut invariant_violations = report.invariant_violations;
    let panicked_tasks = panicked_tasks(&mut lab).unwrap_or_else(|| {
        invariant_violations.push(NOT_RECORDED.into());
        0
    });
    invariant_violations.sort();
    ForlLabReport {
        seed: config.seed,
        entropy_seed: config.entropy_seed,
        steps_total: report.steps_total,
        quiescent: report.quiescent,
        open_regions: lab.state.live_region_count(),
        panicked_tasks,
        oracle_failures,
        invariant_violations,
    }
}

/// Cancel a region the way the runtime does (§58.6): every task in it and below it is told and gets its turn to clean up.
/// Gives the number of tasks told.
pub fn cancel_region(lab: &mut LabRuntime, region: RegionId, reason: &CancelReason) -> usize {
    let (tasks, wakes) = lab.state.cancel_request(region, reason, None).into_parts();
    let told = tasks.len();
    {
        let mut scheduler = lab.scheduler.lock();
        for (task, priority) in tasks {
            scheduler.schedule_cancel(task, priority);
        }
    }
    wakes.dispatch();
    told
}

/// Configuration for a fixed + failed + commit-rotating DPOR exploration campaign (§58.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DporCampaignConfig {
    pub scenario: String,
    pub fixed_seed_count: usize,
    pub failed_seeds: Vec<u64>,
    pub rotating_seed_count: usize,
    pub commit_digest: Digest32,
    pub worker_count: usize,
    pub max_steps: u64,
}

impl DporCampaignConfig {
    /// Canonical digest over the fixed-lane exploration parameters.
    ///
    /// Rotating commit digest and rotating count are excluded so runs on new commits
    /// remain comparable against prior fixed-lane coverage receipts (X2 #34).
    #[must_use]
    pub fn explorer_config_digest(&self) -> Digest32 {
        let mut enc = Encoder::new();
        enc.field(EXPLORER_CONFIG_DOMAIN.as_bytes());
        enc.field(self.scenario.as_bytes());
        enc.field(&(self.fixed_seed_count as u64).to_le_bytes());
        enc.field(&(self.worker_count as u64).to_le_bytes());
        enc.field(&self.max_steps.to_le_bytes());
        let mut sorted_failed = self.failed_seeds.clone();
        sorted_failed.sort_unstable();
        sorted_failed.dedup();
        let mut failed_enc = Encoder::new();
        for s in sorted_failed {
            failed_enc.field(&s.to_le_bytes());
        }
        enc.field(&failed_enc.into_bytes());
        Digest32::of(EXPLORER_CONFIG_DOMAIN, &enc.into_bytes())
    }

    /// Derive the deterministic rotating-window base seed from `commit_digest`.
    #[must_use]
    pub fn rotating_base_seed(&self) -> u64 {
        let b = self.commit_digest.as_bytes();
        let raw = u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
        // Offset away from fixed regression range 0..1_000_000.
        1_000_000u64.wrapping_add(raw)
    }
}

/// Coverage receipt emitted by a DPOR exploration campaign (§58.7; X2 #34).
///
/// Contains NO wall time and NO `trace_fingerprint` (INV-RT-04).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabCoverageReceipt {
    pub scenario: String,
    pub asupersync_version: String,
    pub explorer_config_digest: Digest32,
    pub fixed_runs: usize,
    pub fixed_unique_classes: usize,
    pub rotating_runs: usize,
    pub rotating_unique_classes: usize,
    /// How many findings `failures` has.
    pub oracle_violations: usize,
    /// Everything that was found, each with its seed: an oracle that failed, a broken invariant of the explorer, a task that
    /// panicked, a run that ended in a panic or was not recorded whole.
    pub failures: Vec<String>,
    pub top_unexplored_fixed: Vec<u64>,
    pub adr_override: Option<String>,
}

impl LabCoverageReceipt {
    /// Render deterministic JSON without needing `serde_json` in S1.
    #[must_use]
    pub fn to_json(&self) -> String {
        let unexplored = self
            .top_unexplored_fixed
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let failures: Vec<String> = self
            .failures
            .iter()
            .map(|failure| format!("\"{}\"", escape_json(failure)))
            .collect();
        let failures = failures.join(", ");
        let adr = match &self.adr_override {
            Some(id) => format!("\"{}\"", escape_json(id)),
            None => "null".into(),
        };
        format!(
            concat!(
                "{{\"scenario\":\"{}\",",
                "\"asupersync_version\":\"{}\",",
                "\"explorer_config_digest\":\"{}\",",
                "\"fixed_runs\":{},",
                "\"fixed_unique_classes\":{},",
                "\"rotating_runs\":{},",
                "\"rotating_unique_classes\":{},",
                "\"oracle_violations\":{},",
                "\"failures\":[{}],",
                "\"top_unexplored_fixed\":[{}],",
                "\"adr_override\":{}}}"
            ),
            escape_json(&self.scenario),
            escape_json(&self.asupersync_version),
            self.explorer_config_digest,
            self.fixed_runs,
            self.fixed_unique_classes,
            self.rotating_runs,
            self.rotating_unique_classes,
            self.oracle_violations,
            failures,
            unexplored,
            adr
        )
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

/// Outcome of the X2 #34 fixed-lane coverage ratchet check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RatchetVerdict {
    NewBaseline,
    Maintained,
    AcceptedDeclineWithAdr { adr: String },
}

/// Failure detected by [`check_coverage_ratchet`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoverageRatchetError {
    OracleViolations {
        count: usize,
    },
    FixedCoverageDeclined {
        scenario: String,
        prior: usize,
        current: usize,
    },
}

impl fmt::Display for CoverageRatchetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OracleViolations { count } => {
                write!(f, "lab exploration reported {count} oracle violation(s)")
            }
            Self::FixedCoverageDeclined {
                scenario,
                prior,
                current,
            } => write!(
                f,
                "fixed-lane unique trace-class count for {scenario:?} declined from {prior} to {current} without an ADR"
            ),
        }
    }
}

impl std::error::Error for CoverageRatchetError {}

/// Enforce the §58.7 / X2 #34 fixed-lane coverage ratchet.
///
/// - Any oracle violation fails immediately.
/// - Two receipts are comparable iff `scenario`, `asupersync_version`, and
///   `explorer_config_digest` are identical.
/// - Without a prior receipt, or with one that is not comparable, the current one is the new baseline.
/// - On comparable receipts, a decline in `fixed_unique_classes` fails unless
///   `current.adr_override` names an ADR id, such as `ADR-042`.
/// - Changes in `rotating_unique_classes` are reported and never ratcheted.
pub fn check_coverage_ratchet(
    prior: Option<&LabCoverageReceipt>,
    current: &LabCoverageReceipt,
) -> Result<RatchetVerdict, CoverageRatchetError> {
    if current.oracle_violations > 0 {
        return Err(CoverageRatchetError::OracleViolations {
            count: current.oracle_violations,
        });
    }
    let comparable = prior.filter(|prior| {
        prior.scenario == current.scenario
            && prior.asupersync_version == current.asupersync_version
            && prior.explorer_config_digest == current.explorer_config_digest
    });
    let Some(prior) = comparable else {
        return Ok(RatchetVerdict::NewBaseline);
    };
    if current.fixed_unique_classes < prior.fixed_unique_classes {
        if let Some(adr) = current
            .adr_override
            .as_deref()
            .filter(|id| names_an_adr(id))
        {
            return Ok(RatchetVerdict::AcceptedDeclineWithAdr {
                adr: adr.to_owned(),
            });
        }
        return Err(CoverageRatchetError::FixedCoverageDeclined {
            scenario: current.scenario.clone(),
            prior: prior.fixed_unique_classes,
            current: current.fixed_unique_classes,
        });
    }
    Ok(RatchetVerdict::Maintained)
}

/// Whether this is the id of an ADR, `ADR-` and at least three digits, and not just any words.
fn names_an_adr(id: &str) -> bool {
    id.strip_prefix("ADR-").is_some_and(|number| {
        number.len() >= 3 && number.bytes().all(|digit| digit.is_ascii_digit())
    })
}

/// Every seed of one lane, and what the runs of all of them found.
#[derive(Default)]
struct Lane {
    runs: usize,
    classes: BTreeSet<u64>,
    failures: Vec<String>,
    unexplored: Vec<u64>,
}

impl Lane {
    /// Run each seed of `base..base + count` by itself, then follow the reversals that DPOR derives from the first one, at most
    /// as many runs again. DPOR alone would stop after its first run when that run shows no race, and leave the others out.
    fn window<F>(&mut self, cfg: &DporCampaignConfig, base: u64, count: usize, test: &F)
    where
        F: Fn(&mut LabRuntime),
    {
        if count == 0 {
            return;
        }
        let explorer = |seed, runs| {
            ExplorerConfig::new(seed, runs)
                .worker_count(cfg.worker_count)
                .max_steps(cfg.max_steps)
        };
        let running = Cell::new(base);
        let found = RefCell::new(Vec::new());
        // The explorers check five invariants of their own. The oracles and the panics are asked here.
        let watched = |lab: &mut LabRuntime| {
            let seed = lab.config().seed;
            running.set(seed);
            test(lab);
            let mut found = found.borrow_mut();
            for oracle in failed_oracles(&lab.run_until_quiescent_with_report()) {
                found.push(format!("seed {seed}: {oracle}"));
            }
            match panicked_tasks(lab) {
                Some(0) => {}
                Some(tasks) => found.push(format!("seed {seed}: {tasks} panicked")),
                None => found.push(format!("seed {seed}: {NOT_RECORDED}")),
            }
        };
        for k in 0..count as u64 {
            let mut one = ScheduleExplorer::new(explorer(base.wrapping_add(k), 1));
            self.explore(&running, || one.explore(watched));
        }
        let mut dpor = DporExplorer::new(explorer(base, count));
        self.explore(&running, || dpor.explore(watched));
        self.failures.append(&mut found.into_inner());
    }

    /// The explorers' own labs panic over a promise that was dropped, and a scenario may panic itself. Such a panic would end the
    /// sweep without a word about the seed. DPOR cannot go on after it, but the other seeds have had their turn by then.
    fn explore(&mut self, running: &Cell<u64>, explore: impl FnOnce() -> ExplorationReport) {
        match catch_unwind(AssertUnwindSafe(explore)) {
            Ok(report) => self.add(report),
            Err(panic) => {
                let words = panic
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied())
                    .unwrap_or("no words");
                self.runs += 1;
                self.failures
                    .push(format!("seed {}: the run panicked: {words}", running.get()));
            }
        }
    }

    fn add(&mut self, report: ExplorationReport) {
        self.runs += report.total_runs;
        for found in &report.violations {
            for violation in &found.violations {
                self.failures
                    .push(format!("seed {}: {violation}", found.seed));
            }
        }
        self.classes
            .extend(report.runs.iter().map(|run| run.fingerprint));
        self.unexplored
            .extend(report.top_unexplored.iter().map(|u| u.seed));
    }
}

/// Run a DPOR exploration campaign over the fixed regression seeds, any prior failed seeds,
/// and the commit-seeded rotating window (§58.7).
pub fn run_dpor_campaign<F>(cfg: &DporCampaignConfig, test: F) -> LabCoverageReceipt
where
    F: Fn(&mut LabRuntime),
{
    let mut fixed = Lane::default();
    fixed.window(cfg, 0, cfg.fixed_seed_count, &test);
    let failed: BTreeSet<u64> = cfg.failed_seeds.iter().copied().collect();
    for seed in failed {
        if seed >= cfg.fixed_seed_count as u64 {
            fixed.window(cfg, seed, 1, &test);
        }
    }
    let mut rotating = Lane::default();
    let base = cfg.rotating_base_seed();
    rotating.window(cfg, base, cfg.rotating_seed_count, &test);
    let mut failures = fixed.failures;
    failures.append(&mut rotating.failures);

    LabCoverageReceipt {
        scenario: cfg.scenario.clone(),
        asupersync_version: ASUPERSYNC_VERSION.into(),
        explorer_config_digest: cfg.explorer_config_digest(),
        fixed_runs: fixed.runs,
        fixed_unique_classes: fixed.classes.len(),
        rotating_runs: rotating.runs,
        rotating_unique_classes: rotating.classes.len(),
        oracle_violations: failures.len(),
        failures,
        top_unexplored_fixed: fixed.unexplored,
        adr_override: None,
    }
}
