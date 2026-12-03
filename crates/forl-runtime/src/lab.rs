//! `asupersync::lab` deterministic harness, DPOR exploration campaigns, and X2 #34 coverage ratchet (§58.7; BD-033).
//!
//! No record emitted by this module contains AS wall time or a `trace_fingerprint` (INV-RT-04).

use asupersync::lab::{DporExplorer, ExplorationReport, ExplorerConfig, LabConfig, LabRuntime};
use forl_types::{Digest32, Encoder};
use std::collections::BTreeSet;
use std::fmt;

/// Pinned asupersync version recorded in coverage receipts (INV-RT-01).
pub const ASUPERSYNC_VERSION: &str = "0.7.0";

/// Domain tag for canonical explorer-configuration digests.
pub const EXPLORER_CONFIG_DOMAIN: &str = "forl.lab.explorer-config.v1";

/// Deterministic lab run configuration (§58.7).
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
    }
}

/// INV-RT-04-clean summary of one lab run (contains NO wall time and NO trace fingerprint).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForlLabReport {
    pub seed: u64,
    pub entropy_seed: u64,
    pub steps_total: u64,
    pub quiescent: bool,
    pub oracle_failures: Vec<String>,
    pub invariant_violations: Vec<String>,
}

impl ForlLabReport {
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.quiescent && self.oracle_failures.is_empty() && self.invariant_violations.is_empty()
    }
}

/// Run a single scenario under [`LabRuntime`] and inspect quiescence plus all 12 runtime-fed oracles.
pub fn run_lab_scenario<F>(config: ForlLabConfig, scenario: F) -> ForlLabReport
where
    F: FnOnce(&mut LabRuntime),
{
    let mut lab = LabRuntime::new(config.to_asupersync());
    scenario(&mut lab);
    let report = lab.run_until_quiescent_with_report();
    let mut oracle_failures: Vec<String> = report
        .oracle_report
        .entries
        .iter()
        .filter(|e| !e.passed)
        .map(|e| e.invariant.clone())
        .collect();
    oracle_failures.sort();
    let mut invariant_violations = report.invariant_violations;
    invariant_violations.sort();
    ForlLabReport {
        seed: config.seed,
        entropy_seed: config.entropy_seed,
        steps_total: report.steps_total,
        quiescent: report.quiescent,
        oracle_failures,
        invariant_violations,
    }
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
    pub oracle_violations: usize,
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
/// - On comparable receipts, a decline in `fixed_unique_classes` fails unless
///   `current.adr_override` names an ADR id.
/// - Changes in `rotating_unique_classes` are reported and never ratcheted.
pub fn check_coverage_ratchet(
    prior: &LabCoverageReceipt,
    current: &LabCoverageReceipt,
) -> Result<RatchetVerdict, CoverageRatchetError> {
    if current.oracle_violations > 0 {
        return Err(CoverageRatchetError::OracleViolations {
            count: current.oracle_violations,
        });
    }
    let comparable = prior.scenario == current.scenario
        && prior.asupersync_version == current.asupersync_version
        && prior.explorer_config_digest == current.explorer_config_digest;
    if !comparable {
        return Ok(RatchetVerdict::NewBaseline);
    }
    if current.fixed_unique_classes < prior.fixed_unique_classes {
        if let Some(adr) = current
            .adr_override
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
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

/// Run a DPOR exploration campaign over the fixed regression seeds, any prior failed seeds,
/// and the commit-seeded rotating window (§58.7).
pub fn run_dpor_campaign<F>(cfg: &DporCampaignConfig, test: F) -> LabCoverageReceipt
where
    F: Fn(&mut LabRuntime),
{
    let mut fixed_explorer = DporExplorer::new(
        ExplorerConfig::new(0, cfg.fixed_seed_count)
            .worker_count(cfg.worker_count)
            .max_steps(cfg.max_steps),
    );
    let fixed_report: ExplorationReport = fixed_explorer.explore(&test);

    let mut oracle_violations = fixed_report.violations.len();
    let mut extra_failed_runs = 0usize;
    let mut seen_failed = BTreeSet::new();
    for &seed in &cfg.failed_seeds {
        if seed < (cfg.fixed_seed_count as u64) || !seen_failed.insert(seed) {
            continue;
        }
        let mut single = DporExplorer::new(
            ExplorerConfig::new(seed, 1)
                .worker_count(cfg.worker_count)
                .max_steps(cfg.max_steps),
        );
        let r = single.explore(&test);
        oracle_violations += r.violations.len();
        extra_failed_runs += r.total_runs;
    }

    let (rotating_runs, rotating_unique_classes) = if cfg.rotating_seed_count > 0 {
        let mut rot = DporExplorer::new(
            ExplorerConfig::new(cfg.rotating_base_seed(), cfg.rotating_seed_count)
                .worker_count(cfg.worker_count)
                .max_steps(cfg.max_steps),
        );
        let r = rot.explore(&test);
        oracle_violations += r.violations.len();
        (r.total_runs, r.unique_classes)
    } else {
        (0, 0)
    };

    let top_unexplored_fixed = fixed_report.top_unexplored.iter().map(|u| u.seed).collect();

    LabCoverageReceipt {
        scenario: cfg.scenario.clone(),
        asupersync_version: ASUPERSYNC_VERSION.into(),
        explorer_config_digest: cfg.explorer_config_digest(),
        fixed_runs: fixed_report.total_runs + extra_failed_runs,
        fixed_unique_classes: fixed_report.unique_classes,
        rotating_runs,
        rotating_unique_classes,
        oracle_violations,
        top_unexplored_fixed,
        adr_override: None,
    }
}
