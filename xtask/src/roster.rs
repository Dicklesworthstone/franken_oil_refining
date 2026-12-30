//! The workspace-lint roster and `xtask lint all` (plan §60.5, §66.9 G-WS-01, §69.7, FE-41; bead BD-024).
//!
//! [`ROSTER`] is the one table that maps each lint the plan names to its command, its single owner bead, the phase it
//! comes online, the gate it feeds and its exit mapping. `xtask lint --list` prints it. `xtask lint all` runs every row
//! that is online: its phase has started (`registries/milestones.toml` `current`), and the `xtask` binary implements
//! its rule ([`crate::cli::IMPLEMENTED`]). Each command runs once, as a child process of this binary.
//!
//! Roster rules (BD-024):
//! 1. Each lint id has exactly one owner bead. A later bead may extend a command under its own rule id, but never forks
//!    it (`roster/duplicate-id`); every §60.5 id L-1…L-11 has a row (`roster/missing-60-5-id`).
//! 2. A row's owner status comes from the tracker's JSONL export. An owner closed while its rule is absent from the
//!    binary is a finding (`roster/owner-closed-command-absent`). An owner not yet closed is `pending`, never `pass`.
//! 3. `xtask lint all --gate G-WS-01` runs the rows whose "Feeds" cell names G-WS-01, and writes the `GateRunRef`.
//! 4. The aggregate exit is 5 if any command could not read its input, else 2 if any input was malformed, else 6 if any
//!    match was ambiguous, else 8 if any lint found a defect, else 0. An exit outside §69.7's set is never a pass: it
//!    counts as 2 and its raw code is logged.
//!
//! Exception codes (P3R-R1 ruling 1: the list is complete):
//! - Only rows owned by BD-038, BD-039, BD-092, BD-086 or BD-088 may name registered codes
//!   (`roster/exception-misplaced`).
//! - Each of those owners records its codes on one of its rows (`roster/exception-unrecorded`).
//! - In `lint all`, any other row whose command prints a FORL-REF code fails.

use crate::milestone;
use crate::receipt::blake3_hex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// One roster row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The lint id, as the plan writes it (`L-5`, `L-11 unsafe`, `milestone`).
    pub id: &'static str,
    pub rule: &'static str,
    /// The command as the plan names it.
    pub command: &'static str,
    /// The `xtask` argv that runs it, when the plan names a runnable command; `None` when it names none.
    pub argv: Option<&'static [&'static str]>,
    /// Finding rule-id prefixes this row owns inside a command that serves several rows.
    pub claims: &'static [&'static str],
    pub owner: &'static str,
    pub owner_note: &'static str,
    /// The phase the row comes online.
    pub online: &'static str,
    pub feeds: &'static str,
    /// `§69.7`, or `exception: …` for the four named exceptions (P3R-R1 ruling 1).
    pub exit: &'static str,
}

impl Row {
    pub fn feeds_gate(&self, gate: &str) -> bool {
        self.feeds
            .split([';', ','])
            .any(|f| f.trim() == gate || f.trim().starts_with(&format!("{gate} ")))
    }

    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id, "rule": self.rule, "command": self.command,
            "argv": self.argv.map(|a| a.to_vec()), "owner": self.owner, "owner_note": self.owner_note,
            "online": self.online, "feeds": self.feeds, "exit": self.exit,
        })
    }
}

#[allow(clippy::too_many_arguments)] // one positional argument per roster column keeps ROSTER a readable table
const fn row(
    id: &'static str,
    rule: &'static str,
    command: &'static str,
    argv: Option<&'static [&'static str]>,
    claims: &'static [&'static str],
    owner: &'static str,
    owner_note: &'static str,
    online: &'static str,
    feeds: &'static str,
    exit: &'static str,
) -> Row {
    Row {
        id,
        rule,
        command,
        argv,
        claims,
        owner,
        owner_note,
        online,
        feeds,
        exit,
    }
}

const DEPS: Option<&[&str]> = Some(&["lint", "deps"]);
const CHECK_DEPS: Option<&[&str]> = Some(&["check-deps"]);
const CHECK_CLAIMS: Option<&[&str]> = Some(&["check-claims"]);
const FORL_CLAIMS: Option<&[&str]> = Some(&["check-forl-claims"]);

/// The roster, transcribed from BD-024's table (§60.5, §57, §65.4, §69.7 and the P1–P3R rulings it cites).
pub const ROSTER: &[Row] = &[
    row(
        "L-1",
        "down-only; same-layer declared and acyclic; late edges behind features; §60.3 deps (edge_not_in_crate_table); dev edges (dev_edge_forbidden, dev_edge_cycle)",
        "xtask lint deps",
        DEPS,
        &["L-1"],
        "BD-023",
        "",
        "WK0",
        "G-WS-01 arm (a)",
        "§69.7",
    ),
    row(
        "L-2",
        "durable formats in S0; S0 performs no IO",
        "xtask lint deps",
        DEPS,
        &["L-2"],
        "BD-023",
        "P3 ruling",
        "WK0",
        "G-WS-01",
        "§69.7",
    ),
    row(
        "L-3",
        "no asupersync or Cx in a K closure; INV-RT-03; INV-TIME-06",
        "xtask check-caps",
        Some(&["check-caps"]),
        &[],
        "BD-042",
        "",
        "M0",
        "G-WS-01; INV-RT-03",
        "§69.7",
    ),
    row(
        "L-4",
        "INV-OWN-01 and INV-RT-02 confinement, crate edges",
        "xtask lint deps",
        DEPS,
        &["L-4"],
        "BD-023",
        "P1 G02-5",
        "WK0",
        "G-WS-01",
        "§69.7",
    ),
    row(
        "L-4 §56.1",
        "no fs_qty:: path outside forl-qty (direct path)",
        "xtask, per BD-043",
        None,
        &[],
        "BD-043",
        "",
        "M0",
        "G-SUB-RESOLVE:qty",
        "§69.7",
    ),
    row(
        "L-5",
        "bans",
        "xtask check-deps",
        CHECK_DEPS,
        &["L-5", "FE-17", "INV-WAR-5", "FD-08"],
        "BD-025",
        "",
        "WK0",
        "G-WS-01; INV-WAR-5 (BD-084)",
        "§69.7",
    ),
    row(
        "L-6",
        "no bare f64 for money or inventory in public K/E signatures (INV-QTY-05)",
        "xtask check-claims (rule L-6)",
        CHECK_CLAIMS,
        &["L-6"],
        "BD-043",
        "applied P3R-R1, request row 18; BD-043.3 creates the command; BD-046 descends from it",
        "M0",
        "G-WS-01; G-QTY-01 (BD-290)",
        "§69.7",
    ),
    row(
        "INV-RET-01",
        "public domain outputs are Claim<T>, ClaimRef or Refusal",
        "xtask check-claims (rule INV-RET-01)",
        CHECK_CLAIMS,
        &["INV-RET-01"],
        "BD-046",
        "extends BD-043's command (requested P3)",
        "M0",
        "G-RET-01 (BD-292)",
        "§69.7",
    ),
    row(
        "L-7",
        "lift provenance headers match registries/lifts.toml",
        "xtask lint (rule L-7)",
        None,
        &[],
        "BD-176.1",
        "",
        "M1",
        "G-WS-01; G-TIE-LIFT (BD-307)",
        "§69.7",
    ),
    row(
        "L-8",
        "check-libm; no HashMap iteration into an output",
        "xtask check-libm",
        Some(&["check-libm"]),
        &[],
        "BD-090",
        "",
        "M0",
        "G-WS-01; RG5 lints",
        "§69.7 (605 is BD-090's claim refusal)",
    ),
    row(
        "L-9",
        "module families vs each crate's CONTRACT.md charter",
        "xtask check-scope",
        Some(&["check-scope"]),
        &[],
        "BD-027",
        "P3 ruling; BD-129 adds the checker family at M1",
        "WK0",
        "G-WS-01",
        "§69.7",
    ),
    row(
        "L-10",
        "one package id per closure",
        "xtask check-deps",
        CHECK_DEPS,
        &["L-10"],
        "BD-025",
        "",
        "WK0",
        "G-WS-01; INT-AS-001 (BD-281)",
        "§69.7",
    ),
    row(
        "L-11 unsafe",
        "every forl-* crate declares #![forbid(unsafe_code)]",
        "xtask lint unsafe",
        Some(&["lint", "unsafe"]),
        &[],
        "BD-021",
        "P1 G02-6",
        "WK0",
        "G-WS-01",
        "§69.7",
    ),
    row(
        "L-11 admission",
        "unsafe/FFI inventory per FD row; §59.6 tuple",
        "xtask check-deps --inventory",
        Some(&["check-deps", "--inventory"]),
        &["L-11"],
        "BD-039",
        "",
        "M0",
        "G-SUB-RESOLVE (BD-281)",
        "exception: 901 (exit 8)",
    ),
    row(
        "ADR-010",
        "no forl-plannermodel -> forl-truth path",
        "xtask lint deps (extension)",
        DEPS,
        &["ADR-010"],
        "BD-147",
        "",
        "M1",
        "INV-OWN-03",
        "§69.7",
    ),
    row(
        "FE-35 sole impl",
        "ExactApportioner/RealizabilityOracle implemented only in forl-balance",
        "xtask (unnamed)",
        None,
        &[],
        "BD-376.2",
        "applied P3R-R1, request row 20",
        "M0",
        "",
        "§69.7",
    ),
    row(
        "JobBudgetDecl parity",
        "field parity with forl-runtime's JobBudget",
        "xtask check-budget-parity",
        Some(&["check-budget-parity"]),
        &[],
        "BD-045",
        "P1 G02-44",
        "M0",
        "",
        "§69.7",
    ),
    row(
        "INV-OWN-07",
        "refusal registry and generated catalogue",
        "xtask lint refusals",
        Some(&["lint", "refusals"]),
        &[],
        "BD-031",
        "BD-031 Guidance name",
        "WK0",
        "RG0 (BD-089)",
        "§69.7",
    ),
    // §60.9 902 `registry_load_rejected`: "the same check runs as a CI lint". §60.5 does not list it, so it feeds no
    // gate: a bare `lint all` runs it, `lint all --gate G-WS-01` does not.
    row(
        "registries",
        "typed registry load and load-time invariants",
        "xtask lint registries",
        Some(&["lint", "registries"]),
        &[],
        "BD-032",
        "§60.7, §60.9 registry_load_rejected (the CI lint of the loader's check)",
        "WK0",
        "",
        "§69.7",
    ),
    row(
        "milestone",
        "per-milestone closure",
        "xtask lint milestone",
        Some(&["lint", "milestone"]),
        &[],
        "BD-024",
        "",
        "WK0",
        "G-WS-01 arms (b), (c)",
        "§69.7",
    ),
    row(
        "close reasons",
        "typed close policy",
        "xtask lint close-reasons",
        Some(&["lint", "close-reasons"]),
        &[],
        "BD-022",
        "",
        "WK0",
        "G-VV-RGR-08; RG0 (BD-089)",
        "§69.7",
    ),
    row(
        "WIP",
        "allocation share",
        "xtask lint wip",
        Some(&["lint", "wip"]),
        &[],
        "BD-037",
        "",
        "WK0",
        "G-VV-RGR-08",
        "§69.7",
    ),
    row(
        "LOC",
        "budgets, bead size",
        "xtask loc",
        Some(&["loc"]),
        &[],
        "BD-027",
        "",
        "WK0",
        "G-VV-RGR-09; KILL-VV-CEREMONY (BD-212)",
        "§69.7",
    ),
    row(
        "bead pre-import",
        "L-GATE/L-PRED snapshot form, L-LOC, L-ANCESTRY, L-OWNER",
        "xtask beads lint",
        Some(&["beads", "lint"]),
        &[],
        "BD-036.2",
        "",
        "WK0",
        "",
        "§69.7",
    ),
    row(
        "L-GATE, L-PRED, §65.4 lint 6",
        "registry form",
        "xtask check-forl-claims",
        FORL_CLAIMS,
        &["L-GATE", "L-PRED", "lint-6"],
        "BD-086",
        "P1 G02-28; P2R R1-11",
        "M0",
        "G-VV-RGR-01",
        "exception: 601 subcases (forl-vv)",
    ),
    row(
        "§65.4 lints 1–5, 7; ratchet",
        "claims lint",
        "xtask check-forl-claims",
        FORL_CLAIMS,
        &[
            "lint-1", "lint-2", "lint-3", "lint-4", "lint-5", "lint-7", "ratchet",
        ],
        "BD-088",
        "",
        "M0",
        "G-VV-RGR-01, -05",
        "exception: 601 (lint 4), 602 (ratchet)",
    ),
    row(
        "licence",
        "Tier-C or licensed data into packs or exports",
        "xtask check-licence",
        Some(&["check-licence"]),
        &[],
        "BD-092",
        "P2R R1-54",
        "M0",
        "G-VV-RGR-09",
        "exception: 508/509/512 (exit 7)",
    ),
    row(
        "archive verify",
        "second-machine re-hash",
        "xtask archive verify",
        Some(&["archive", "verify"]),
        &[],
        "BD-038",
        "",
        "WK0",
        "G-DATA-SNAP-00:00b",
        "exception: 505, 506, 601; relays 902",
    ),
];

/// The §60.5 lint ids that must each have a row.
pub const SEC_60_5: [&str; 11] = [
    "L-1", "L-2", "L-3", "L-4", "L-5", "L-6", "L-7", "L-8", "L-9", "L-10", "L-11",
];

/// The owner beads whose rows may name a registered exception code (P3R-R1 ruling 1: the list is complete).
pub const EXCEPTION_OWNERS: [&str; 5] = ["BD-038", "BD-039", "BD-092", "BD-086", "BD-088"];

/// The canonical bytes of a roster: one JSON line per row, in table order.
pub fn roster_digest(rows: &[Row]) -> String {
    let mut s = String::new();
    for r in rows {
        s.push_str(&r.to_json().to_string());
        s.push('\n');
    }
    blake3_hex(s.as_bytes())
}

// ---------------------------------------------------------------------------------------------------------------------
// Owner status
// ---------------------------------------------------------------------------------------------------------------------

/// Bead code (`BD-025`, `BD-036.2`) → tracker status, from the `br` JSONL export. A code is the first word of a title.
pub fn owner_status(issues: &Path) -> Result<BTreeMap<String, String>, (i32, String)> {
    let text = std::fs::read_to_string(issues).map_err(|e| {
        (
            5,
            format!("unreadable tracker export {}: {e}", issues.display()),
        )
    })?;
    let mut out = BTreeMap::new();
    for (i, l) in text.lines().enumerate() {
        if l.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(l).map_err(|e| {
            (
                2,
                format!("{} line {}: not JSON: {e}", issues.display(), i + 1),
            )
        })?;
        let (Some(title), Some(status)) = (v["title"].as_str(), v["status"].as_str()) else {
            return Err((
                2,
                format!(
                    "{} line {}: an issue without a title or status",
                    issues.display(),
                    i + 1
                ),
            ));
        };
        let code = title.split_whitespace().next().unwrap_or("");
        if code.starts_with("BD-") {
            out.insert(code.to_string(), status.to_string());
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------
// lint_roster_one_owner
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RosterFinding {
    pub rule: String,
    pub id: String,
    pub detail: String,
}

impl RosterFinding {
    pub fn to_json(&self) -> Value {
        json!({"kind": "finding", "rule": self.rule, "id": self.id, "detail": self.detail})
    }
}

/// Is `row`'s rule implemented by this binary?
pub fn implemented(row: &Row, present: &[(&[&str], &str)]) -> bool {
    row.argv
        .is_some_and(|a| present.iter().any(|(argv, id)| *argv == a && *id == row.id))
}

/// The roster check: one owner per lint id, every §60.5 id present, no owner closed while its rule is absent, and
/// exception codes only on the named exception rows.
pub fn roster_findings(
    rows: &[Row],
    status: &BTreeMap<String, String>,
    present: &[(&[&str], &str)],
) -> Vec<RosterFinding> {
    let mut out = Vec::new();
    let mut by_id: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for r in rows {
        by_id.entry(r.id).or_default().push(r.owner);
    }
    for (id, owners) in &by_id {
        if owners.len() > 1 {
            out.push(RosterFinding {
                rule: "roster/duplicate-id".into(),
                id: id.to_string(),
                detail: format!(
                    "lint id {id} has {} rows (owners {}); one lint has one owner bead, and a later bead extends a \
                     command under its own rule id",
                    owners.len(),
                    owners.join(", ")
                ),
            });
        }
    }
    for s in SEC_60_5 {
        let has = rows
            .iter()
            .any(|r| r.id == s || r.id.starts_with(&format!("{s} ")));
        if !has {
            out.push(RosterFinding {
                rule: "roster/missing-60-5-id".into(),
                id: s.to_string(),
                detail: format!("§60.5 lint {s} has no roster row"),
            });
        }
    }
    for r in rows {
        if r.owner.is_empty() || !r.owner.starts_with("BD-") {
            out.push(RosterFinding {
                rule: "roster/no-owner".into(),
                id: r.id.to_string(),
                detail: format!("row {} names no owner bead", r.id),
            });
        }
        match status.get(r.owner).map(String::as_str) {
            Some("closed") if !implemented(r, present) => out.push(RosterFinding {
                rule: "roster/owner-closed-command-absent".into(),
                id: r.id.to_string(),
                detail: format!(
                    "{} is closed but this binary does not implement {} ({})",
                    r.owner, r.id, r.command
                ),
            }),
            None if !r.owner.is_empty() => out.push(RosterFinding {
                rule: "roster/owner-unknown".into(),
                id: r.id.to_string(),
                detail: format!("owner {} is not in the tracker export", r.owner),
            }),
            _ => {}
        }
        if r.exit.starts_with("exception") && !EXCEPTION_OWNERS.contains(&r.owner) {
            out.push(RosterFinding {
                rule: "roster/exception-misplaced".into(),
                id: r.id.to_string(),
                detail: format!(
                    "row {} (owner {}) names registered codes `{}`, but only BD-038, BD-039, BD-092, BD-086 and \
                     BD-088 are §69.7 exceptions (P3R-R1 ruling 1)",
                    r.id, r.owner, r.exit
                ),
            });
        }
    }
    // Each named exception carries its registered codes on one of its owner's rows.
    for owner in EXCEPTION_OWNERS {
        if !rows
            .iter()
            .any(|r| r.owner == owner && r.exit.starts_with("exception"))
        {
            out.push(RosterFinding {
                rule: "roster/exception-unrecorded".into(),
                id: owner.to_string(),
                detail: format!(
                    "{owner} is a named §69.7 exception (P3R-R1 ruling 1), but none of its rows records its \
                     registered codes in the exit column"
                ),
            });
        }
    }
    out.sort();
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// `xtask lint all`
// ---------------------------------------------------------------------------------------------------------------------

/// Rule 4. An exit outside §69.7's set is refused as 2.
pub fn aggregate(exits: &[i32]) -> i32 {
    let norm = |c: i32| match c {
        0 | 2 | 5 | 6 | 8 => c,
        _ => 2,
    };
    let codes: BTreeSet<i32> = exits.iter().map(|&c| norm(c)).collect();
    for c in [5, 2, 6, 8] {
        if codes.contains(&c) {
            return c;
        }
    }
    0
}

/// One run of one command.
#[derive(Debug, Clone)]
pub struct CommandRun {
    pub argv: Vec<String>,
    pub exit: i32,
    /// (rule or lint id, row id it was attributed to, or `None`).
    pub findings: Vec<(String, Option<String>)>,
    pub stdout_blake3: String,
    pub stderr_tail: Vec<String>,
    pub extra: Vec<Value>,
    /// The command printed a `FORL-REF` code (stdout or stderr).
    pub forl_ref: bool,
}

fn finding_ids(line: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let one = |v: &Value| -> Option<String> {
        v["lint"]
            .as_str()
            .or(v["rule"].as_str())
            .map(str::to_string)
    };
    if line["kind"] == "finding"
        && let Some(id) = one(line)
    {
        out.push(id);
    }
    if line["kind"].is_null()
        && let Some(fs) = line["findings"].as_array()
    {
        for f in fs {
            out.push(one(f).unwrap_or_default());
        }
    }
    out
}

/// The row a finding belongs to among the rows a command serves: the only row, or the row whose `claims` prefix
/// matches the finding's rule id. `None` when no row claims it.
/// Commands that take `--only <rule>` and serve more than one roster row.
const SELECTABLE: &[&[&str]] = &[&["check-claims"], &["lint", "deps"]];

/// When only some of the roster rows a selectable command serves are run (another gate owns the rest, or they are not
/// online yet), restrict the command to the selected rows' rules. Otherwise a finding of an unselected rule (for
/// example INV-RET-01, which feeds G-RET-01) would be credited to the one selected row (L-6) and fail the wrong gate.
pub fn only_args(argv: &[&str], selected: &[&Row]) -> Vec<String> {
    let serving = ROSTER.iter().filter(|r| r.argv == Some(argv)).count();
    if !SELECTABLE.contains(&argv) || selected.is_empty() || selected.len() >= serving {
        return Vec::new();
    }
    selected
        .iter()
        .flat_map(|r| r.claims.iter())
        .flat_map(|c| ["--only".to_string(), (*c).to_string()])
        .collect()
}

fn attribute(rule: &str, rows: &[&Row]) -> Option<String> {
    if rows.len() == 1 {
        return Some(rows[0].id.to_string());
    }
    let head = rule.split('/').next().unwrap_or(rule);
    rows.iter()
        .find(|r| r.claims.contains(&head))
        .map(|r| r.id.to_string())
}

#[derive(Debug, Clone)]
pub struct RowResult {
    pub row: Row,
    pub owner_status: String,
    pub phase_started: bool,
    pub implemented: bool,
    pub ran: bool,
    pub exit: Option<i32>,
    pub findings: usize,
    /// `pass`, `pending`, `fail` or `error`.
    pub verdict: String,
    pub why: String,
    /// The command printed a `FORL-REF` code although this row is not a named §69.7 exception.
    pub forl_ref: bool,
}

impl RowResult {
    /// A row runs when its command exists and either its phase has started or its owner has closed: a lint whose owner
    /// lands early joins the gate at once and never sits outside it until its phase (BD-024's binding reading, P3R-R1
    /// ruling 5: "every §60.5 lint whose owner bead has landed runs").
    pub fn online(&self) -> bool {
        self.implemented && (self.phase_started || self.owner_status == "closed")
    }

    pub fn to_json(&self) -> Value {
        json!({
            "kind": "row", "id": self.row.id, "owner": self.row.owner, "owner_status": self.owner_status,
            "command": self.row.command, "phase": self.row.online, "phase_started": self.phase_started,
            "implemented": self.implemented, "online": self.online(), "ran": self.ran, "exit": self.exit,
            "findings": self.findings, "verdict": self.verdict, "why": self.why, "feeds": self.row.feeds,
            "exit_mapping": self.row.exit, "forl_ref": self.forl_ref,
        })
    }
}

pub struct AllOptions {
    pub root: PathBuf,
    /// Stands in for `planning/` in `lint registries` (an rch worker gets none); passed through as its `--inputs`.
    pub inputs: Option<PathBuf>,
    pub issues: PathBuf,
    pub milestones: PathBuf,
    pub gates: PathBuf,
    pub gate: Option<String>,
    pub revision: Option<String>,
    pub exe: PathBuf,
}

pub struct AllReport {
    pub roster_findings: Vec<RosterFinding>,
    pub rows: Vec<RowResult>,
    pub runs: Vec<CommandRun>,
    pub exit: i32,
    pub gate_run_ref: Option<Value>,
}

/// The arguments `lint all` adds to a row's command: `--build` for `lint milestone`, for `lint registries` the
/// `--inputs` directory when one was given, and for the rows that read the tracker export (`lint close-reasons`,
/// `lint wip`) the export `lint all` itself reads. Without it they read `.beads/issues.jsonl` under `--root`, which an
/// rch worker never receives.
pub fn extra_args(argv: &[&str], inputs: Option<&Path>, issues: &Path) -> Vec<String> {
    match (argv, inputs) {
        (["lint", "milestone"], _) => vec!["--build".into()],
        (["lint", "registries"], Some(dir)) => vec!["--inputs".into(), dir.display().to_string()],
        (["lint", "close-reasons"] | ["lint", "wip"], _) => {
            vec!["--issues".into(), issues.display().to_string()]
        }
        _ => Vec::new(),
    }
}

/// Run `argv` through this binary with `--root` and capture its result.
fn run_command(exe: &Path, argv: &[&str], root: &Path, extra: &[&str]) -> CommandRun {
    let mut cmd = Command::new(exe);
    cmd.args(argv).arg("--root").arg(root).args(extra);
    let full: Vec<String> = argv
        .iter()
        .chain(["--root"].iter())
        .map(|s| s.to_string())
        .chain(std::iter::once(root.display().to_string()))
        .chain(extra.iter().map(|s| s.to_string()))
        .collect();
    match cmd.output() {
        Ok(o) => {
            let stdout = String::from_utf8_lossy(&o.stdout).to_string();
            let mut findings = Vec::new();
            let mut extra_lines = Vec::new();
            for l in stdout.lines() {
                if let Ok(v) = serde_json::from_str::<Value>(l) {
                    for id in finding_ids(&v) {
                        findings.push((id, None));
                    }
                    if v["kind"] == "wk0_build" {
                        extra_lines.push(v);
                    }
                }
            }
            let err = String::from_utf8_lossy(&o.stderr);
            let mut tail: Vec<String> = err.lines().rev().take(20).map(str::to_string).collect();
            tail.reverse();
            CommandRun {
                argv: full,
                exit: o.status.code().unwrap_or(-1),
                findings,
                stdout_blake3: blake3_hex(&o.stdout),
                stderr_tail: tail,
                extra: extra_lines,
                forl_ref: stdout.contains("FORL-REF") || err.contains("FORL-REF"),
            }
        }
        Err(e) => CommandRun {
            argv: full,
            exit: 5,
            findings: Vec::new(),
            stdout_blake3: String::new(),
            stderr_tail: vec![format!("cannot run {}: {e}", exe.display())],
            extra: Vec::new(),
            forl_ref: false,
        },
    }
}

fn file_digest(p: &Path) -> Value {
    match std::fs::read(p) {
        Ok(b) => json!(blake3_hex(&b)),
        Err(_) => Value::Null,
    }
}

/// The G-WS-01 predicate digest: the `predicate_digest` of the registered row in `registries/gates.toml` (BD-086).
/// `Ok(None)` when the registry does not exist yet. The row is found by `id` in any array of tables.
pub fn registered_predicate_digest(
    gates: &Path,
    gate: &str,
) -> Result<Option<String>, (i32, String)> {
    let text = match std::fs::read_to_string(gates) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err((5, format!("unreadable {}: {e}", gates.display()))),
    };
    let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| {
        (
            2,
            format!("{} is not TOML: {}", gates.display(), e.message()),
        )
    })?;
    let mut hits = Vec::new();
    for v in doc.values() {
        for t in v.as_array().map(Vec::as_slice).unwrap_or(&[]) {
            if t.get("id").and_then(|x| x.as_str()) == Some(gate) {
                hits.push(t);
            }
        }
    }
    match hits.as_slice() {
        [] => Err((2, format!("{} has no row for {gate}", gates.display()))),
        [t] => {
            let d = t
                .get("predicate_digest")
                .and_then(|x| x.as_str())
                .filter(|d| {
                    d.len() == 64 && d.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                })
                .ok_or((
                    2,
                    format!(
                        "{}: the {gate} row has no 64-hex `predicate_digest`",
                        gates.display()
                    ),
                ))?;
            Ok(Some(d.to_string()))
        }
        _ => Err((
            6,
            format!("{} has {} rows for {gate}", gates.display(), hits.len()),
        )),
    }
}

/// The arm ids registered on `gate`'s row of `registries/gates.toml` (its `arms` array; empty when it has none).
pub fn registered_arms(gates: &Path, gate: &str) -> Result<Vec<String>, (i32, String)> {
    let text = std::fs::read_to_string(gates)
        .map_err(|e| (5, format!("unreadable {}: {e}", gates.display())))?;
    let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| {
        (
            2,
            format!("{} is not TOML: {}", gates.display(), e.message()),
        )
    })?;
    let row = doc
        .get("gate")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .find(|r| r.get("id").and_then(|x| x.as_str()) == Some(gate))
        .ok_or((2, format!("{} has no row for {gate}", gates.display())))?;
    Ok(row
        .get("arms")
        .and_then(|a| a.as_array())
        .into_iter()
        .flatten()
        .filter_map(|a| a.get("arm").and_then(|x| x.as_str()).map(str::to_string))
        .collect())
}

/// Check a `GateRunRef` against the registered row (with the arm check, L-PRED's GateRunRef half, BD-086): its
/// predicate digest must match, and its `arm` must be null or an arm registered on the row (per-ISA and per-path detail
/// goes in `configuration` or `scope`, never in the arm; P2R ruling R1-13). Exit 0 on a match, 8 on a digest mismatch
/// or an unregistered arm (§69.7), 5 when the registry is absent or unreadable, 2 when either input is malformed.
pub fn verify_gate_run_ref(rref: &Value, gates: &Path) -> Result<(), (i32, String)> {
    let gate = rref["gate"]
        .as_str()
        .ok_or((2, "the GateRunRef has no `gate`".to_string()))?;
    let registered = registered_predicate_digest(gates, gate)?.ok_or((
        5,
        format!(
            "{} does not exist; a predicate digest can only be checked against the registered row (BD-086)",
            gates.display()
        ),
    ))?;
    match &rref["arm"] {
        Value::Null => {}
        Value::String(arm) => {
            let arms = registered_arms(gates, gate)?;
            if !arms.contains(arm) {
                return Err((
                    8,
                    format!(
                        "arm {arm} is not registered on the {gate} row (registered: [{}]); per-ISA or per-path \
                         detail goes in `configuration` or `scope`",
                        arms.join(", ")
                    ),
                ));
            }
        }
        other => {
            return Err((
                2,
                format!("the GateRunRef's arm is {other}, not a string or null"),
            ));
        }
    }
    match rref["predicate_digest"].as_str() {
        Some(d) if d == registered => Ok(()),
        Some(d) => Err((
            8,
            format!(
                "predicate digest {d} does not match the registered {gate} row's {registered} (a stale or inline \
                 predicate text is never hashed)"
            ),
        )),
        None => Err((
            8,
            format!(
                "the GateRunRef carries no predicate digest; the registered {gate} row's is {registered}"
            ),
        )),
    }
}

fn rustc_vv() -> String {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    Command::new(rustc)
        .arg("-vV")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

fn git_head(root: &Path) -> Option<String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    (o.status.success() && s.len() == 40).then_some(s)
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` for a Unix time.
pub fn utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Civil date from days since 1970-01-01 (H. Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn now() -> String {
    utc(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0))
}

/// `xtask lint all`.
pub fn lint_all(o: &AllOptions, present: &[(&[&str], &str)]) -> Result<AllReport, (i32, String)> {
    let started = now();
    let status = owner_status(&o.issues)?;
    let ms_text = std::fs::read_to_string(&o.milestones).map_err(|e| {
        (
            5,
            format!("unreadable milestones {}: {e}", o.milestones.display()),
        )
    })?;
    let ms = milestone::parse(&ms_text).map_err(|e| (2, e))?;
    let current = ms.get(&ms.current).map(|m| m.ordinal).ok_or((
        2,
        "milestones.toml: `current` is not a milestone".to_string(),
    ))?;
    let ordinal_of = |phase: &str| -> Option<u32> {
        ms.milestones
            .iter()
            .filter(|m| m.id == phase || m.branch_of.as_deref() == Some(phase))
            .map(|m| m.ordinal)
            .min()
    };
    if let Some(g) = &o.gate
        && !ROSTER.iter().any(|r| r.feeds_gate(g))
    {
        return Err((2, format!("no roster row feeds gate `{g}`")));
    }
    let roster_findings = roster_findings(ROSTER, &status, present);
    let selected: Vec<&Row> = ROSTER
        .iter()
        .filter(|r| o.gate.as_deref().is_none_or(|g| r.feeds_gate(g)))
        .collect();
    let mut results: Vec<RowResult> = Vec::new();
    for r in &selected {
        let phase_started = match ordinal_of(r.online) {
            Some(n) => n <= current,
            None => {
                return Err((
                    2,
                    format!("roster row {} names unknown phase {}", r.id, r.online),
                ));
            }
        };
        results.push(RowResult {
            row: (*r).clone(),
            owner_status: status
                .get(r.owner)
                .cloned()
                .unwrap_or_else(|| "unknown".into()),
            phase_started,
            implemented: implemented(r, present),
            ran: false,
            exit: None,
            findings: 0,
            verdict: String::new(),
            why: String::new(),
            forl_ref: false,
        });
    }
    // One run per distinct command among the online rows, in roster order.
    let mut runs: Vec<CommandRun> = Vec::new();
    let mut seen: Vec<&[&str]> = Vec::new();
    for res in results.iter().filter(|x| x.online()) {
        let argv = res.row.argv.unwrap_or(&[]);
        if seen.contains(&argv) {
            continue;
        }
        seen.push(argv);
        let rows_here: Vec<&Row> = results
            .iter()
            .filter(|x| x.online() && x.row.argv == Some(argv))
            .map(|x| &x.row)
            .collect();
        let mut extra = extra_args(argv, o.inputs.as_deref(), &o.issues);
        extra.extend(only_args(argv, &rows_here));
        let extra: Vec<&str> = extra.iter().map(String::as_str).collect();
        let mut run = run_command(&o.exe, argv, &o.root, &extra);
        for f in &mut run.findings {
            f.1 = attribute(&f.0, &rows_here);
        }
        runs.push(run);
    }
    for res in &mut results {
        if !res.online() {
            res.verdict = "pending".into();
            res.why = if res.implemented {
                format!(
                    "phase {} has not started (current {}) and owner {} is {}; it joins when either changes",
                    res.row.online, ms.current, res.row.owner, res.owner_status
                )
            } else if !res.phase_started {
                format!(
                    "phase {} has not started (current {})",
                    res.row.online, ms.current
                )
            } else {
                format!(
                    "this binary does not implement {} ({}); owner {} is {}",
                    res.row.id, res.row.command, res.row.owner, res.owner_status
                )
            };
            continue;
        }
        let Some(run) = runs.iter().find(|c| {
            res.row
                .argv
                .is_some_and(|a| c.argv.len() >= a.len() && c.argv[..a.len()] == *a)
        }) else {
            continue;
        };
        res.ran = true;
        res.exit = Some(run.exit);
        let mine = run
            .findings
            .iter()
            .filter(|(_, at)| at.as_deref() == Some(res.row.id))
            .count();
        let unattributed = run.findings.iter().filter(|(_, at)| at.is_none()).count();
        res.findings = mine;
        let norm = aggregate(&[run.exit]);
        (res.verdict, res.why) = match norm {
            5 | 2 | 6 => (
                "error".to_string(),
                format!("the command exited {} (raw {})", norm, run.exit),
            ),
            8 if mine > 0 || unattributed > 0 || run.findings.is_empty() => (
                "fail".to_string(),
                format!(
                    "{mine} finding(s) for this row{}",
                    if unattributed > 0 {
                        format!(", {unattributed} the command could not attribute")
                    } else if run.findings.is_empty() {
                        ", and the command exited 8 without a finding line it could parse"
                            .to_string()
                    } else {
                        String::new()
                    }
                ),
            ),
            _ if res.owner_status == "closed" => ("pass".to_string(), "clean".to_string()),
            _ => (
                "pending".to_string(),
                format!(
                    "clean, but owner {} is {}: an owner not yet closed is never a pass",
                    res.row.owner, res.owner_status
                ),
            ),
        };
    }
    // A row that is not a named §69.7 exception never prints a FORL-REF code (P3R-R1 ruling 1).
    let mut forl_ref_violation = false;
    for res in results.iter_mut().filter(|r| r.ran) {
        let printed = runs.iter().any(|c| {
            c.forl_ref
                && res
                    .row
                    .argv
                    .is_some_and(|a| c.argv.len() >= a.len() && c.argv[..a.len()] == *a)
        });
        if printed && !res.row.exit.starts_with("exception") {
            res.forl_ref = true;
            forl_ref_violation = true;
            if res.verdict != "error" {
                res.verdict = "fail".into();
            }
            res.why = format!(
                "{}; the command printed a FORL-REF code, which only the named §69.7 exceptions may",
                res.why
            );
        }
    }
    let mut exits: Vec<i32> = runs.iter().map(|r| r.exit).collect();
    if forl_ref_violation {
        exits.push(8);
    }
    if !roster_findings.is_empty() {
        exits.push(8);
    }
    let exit = aggregate(&exits);
    let finished = now();
    let gate_run_ref = match &o.gate {
        None => None,
        Some(g) => Some(gate_run_ref(
            o, g, &ms, &results, &runs, exit, &started, &finished,
        )?),
    };
    Ok(AllReport {
        roster_findings,
        rows: results,
        runs,
        exit,
        gate_run_ref,
    })
}

#[allow(clippy::too_many_arguments)]
fn gate_run_ref(
    o: &AllOptions,
    gate: &str,
    ms: &milestone::Milestones,
    rows: &[RowResult],
    runs: &[CommandRun],
    exit: i32,
    started: &str,
    finished: &str,
) -> Result<Value, (i32, String)> {
    let predicate = registered_predicate_digest(&o.gates, gate)?;
    let online: Vec<&str> = rows
        .iter()
        .filter(|r| r.online())
        .map(|r| r.row.id)
        .collect();
    // The registered predicate is "every §60.5 lint online at the milestone": a row that is not online (its phase has
    // not started, or its owner has not landed its command) is not due, so it never holds the verdict. An online row is
    // pending while its owner is open ("each from its owner bead's close"), and that does hold it.
    let pending: Vec<&str> = rows
        .iter()
        .filter(|r| r.online() && r.verdict == "pending")
        .map(|r| r.row.id)
        .collect();
    let not_due: Vec<&str> = rows
        .iter()
        .filter(|r| !r.online())
        .map(|r| r.row.id)
        .collect();
    let rel = |p: &str| o.root.join(p);
    let files = json!({
        "registries/crates.toml": file_digest(&rel("registries/crates.toml")),
        "registries/milestones.toml": file_digest(&o.milestones),
        "deny.toml": file_digest(&rel("deny.toml")),
        "registries/deps_allowlist.toml": file_digest(&rel("registries/deps_allowlist.toml")),
        "Cargo.lock": file_digest(&rel("Cargo.lock")),
        "rust-toolchain.toml": file_digest(&rel("rust-toolchain.toml")),
        "tracker_export": file_digest(&o.issues),
    });
    let rustc = rustc_vv();
    let mut configuration = json!({
        "roster_digest": roster_digest(ROSTER), "online": online, "milestone": ms.current, "files": files,
        "rustc_vv_blake3": blake3_hex(rustc.as_bytes()),
        "rustc": rustc.lines().next().unwrap_or(""),
    });
    configuration["digest"] = json!(blake3_hex(configuration.to_string().as_bytes()));
    let (scope_digest, scope_files) = crate::tree::source_digest(&o.root)
        .map_err(|e| (5, format!("source digest of {}: {e}", o.root.display())))?;
    let members: Vec<String> = milestone::metadata_no_deps(&o.root)
        .ok()
        .and_then(|m| milestone::members_from_metadata(&m).ok())
        .map(|ps| ps.into_iter().map(|p| p.name).collect())
        .unwrap_or_default();
    let inputs: Vec<Value> = runs
        .iter()
        .map(|r| {
            json!({"command": r.argv.join(" "), "exit": r.exit, "stdout_blake3": r.stdout_blake3,
                   "findings": r.findings.len(), "receipts": r.extra})
        })
        .collect();
    let verdict = match exit {
        8 => "fail",
        0 if predicate.is_some() && !online.is_empty() && pending.is_empty() => "pass",
        0 => "pending",
        _ => "error",
    };
    let revision = o.revision.clone().or_else(|| git_head(&o.root));
    Ok(json!({
        "kind": "gate_run_ref",
        "schema": "forl.gate_run_ref.v1",
        "gate": gate,
        "predicate_digest": predicate,
        "predicate_source": if predicate.is_some() {
            json!(o.gates.display().to_string())
        } else {
            json!(format!("pending: {} does not exist; the registered G-WS-01 row is BD-086's (M0), and an inline \
                           predicate text is never hashed", o.gates.display()))
        },
        "arm": Value::Null,
        "scope": {"workspace": "main", "source_digest": scope_digest, "source_files": scope_files,
                  "members": members},
        "configuration": configuration,
        "inputs": inputs,
        "window": {"started_utc": started, "finished_utc": finished},
        "revision": revision,
        "exit": exit,
        "verdict": verdict,
        "pending_rows": pending,
        "not_due_rows": not_due,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_formats() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc(1_796_083_200), "2026-12-01T00:00:00Z");
        assert_eq!(utc(1_796_083_200 + 86_399), "2026-12-01T23:59:59Z");
    }

    #[test]
    fn aggregate_follows_rule_4() {
        assert_eq!(aggregate(&[8, 5]), 5);
        assert_eq!(aggregate(&[8]), 8);
        assert_eq!(aggregate(&[0, 0]), 0);
        assert_eq!(aggregate(&[2, 6]), 2);
        assert_eq!(aggregate(&[6, 8]), 6);
        assert_eq!(aggregate(&[]), 0);
        assert_eq!(aggregate(&[0, 101]), 2);
        assert_eq!(aggregate(&[-1]), 2);
    }

    #[test]
    fn feeds_parse() {
        let l1 = ROSTER.iter().find(|r| r.id == "L-1").unwrap();
        assert!(l1.feeds_gate("G-WS-01"));
        let cr = ROSTER.iter().find(|r| r.id == "close reasons").unwrap();
        assert!(!cr.feeds_gate("G-WS-01"));
        assert!(cr.feeds_gate("G-VV-RGR-08"));
        let reg = ROSTER.iter().find(|r| r.id == "registries").unwrap();
        assert_eq!(reg.owner, "BD-032");
        assert!(
            !reg.feeds_gate("G-WS-01"),
            "§60.5 does not list the registry lint"
        );
    }

    #[test]
    fn only_args_restrict_a_shared_command_to_the_selected_rows() {
        let row = |id: &str| ROSTER.iter().find(|r| r.id == id).unwrap();
        let (l6, ret) = (row("L-6"), row("INV-RET-01"));
        assert_eq!(only_args(&["check-claims"], &[l6]), ["--only", "L-6"]);
        assert_eq!(
            only_args(&["check-claims"], &[ret]),
            ["--only", "INV-RET-01"]
        );
        assert!(only_args(&["check-claims"], &[l6, ret]).is_empty());
        let deps: Vec<&Row> = ROSTER
            .iter()
            .filter(|r| r.argv == Some(&["lint", "deps"][..]))
            .collect();
        assert!(deps.len() > 1, "lint deps serves several rows");
        assert!(only_args(&["lint", "deps"], &deps).is_empty());
        assert_eq!(
            only_args(&["lint", "deps"], &deps[..1]),
            ["--only", deps[0].claims[0]]
        );
        let cd: Vec<&Row> = ROSTER
            .iter()
            .filter(|r| r.argv == Some(&["check-deps"][..]))
            .collect();
        assert!(
            only_args(&["check-deps"], &cd[..1]).is_empty(),
            "check-deps takes no --only"
        );
    }

    #[test]
    fn extra_args_per_command() {
        let dir = Path::new("inputs/planning");
        let issues = Path::new("inputs/issues.jsonl");
        assert_eq!(
            extra_args(&["lint", "milestone"], Some(dir), issues),
            ["--build"]
        );
        assert_eq!(
            extra_args(&["lint", "registries"], Some(dir), issues),
            ["--inputs", "inputs/planning"]
        );
        assert!(extra_args(&["lint", "registries"], None, issues).is_empty());
        assert!(extra_args(&["lint", "deps"], Some(dir), issues).is_empty());
        for argv in [["lint", "close-reasons"], ["lint", "wip"]] {
            assert_eq!(
                extra_args(&argv, None, issues),
                ["--issues", "inputs/issues.jsonl"],
                "{argv:?} reads the tracker export lint all was given"
            );
        }
    }
}
