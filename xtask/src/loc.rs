//! `xtask loc`: per-crate LOC budgets, overrun protocol, ceremony cap (G-VV-RGR-09),
//! `CapHit` / `CeilingHit` receipts (X2 #31), fixture-bytes budget, and bead-size lint (BD-027).
//!
//! Reads `registries/loc_budget.toml` via `forl_registry::schemas::LocBudget` and
//! `registries/crates.toml` via `forl_registry::schemas::Crates`.
//!
//! Exits strictly per §69.7 with NO `FORL-REF` code printed:
//! - `0`: clean (warnings allowed at 80%..100%);
//! - `8`: finding (validation failure under P1 S1 G02-Q2, at or above 100% without valid
//!   amendment, at or above ceiling without net-negative delta or covering amendment, program
//!   total freeze, ceremony share over 15%, fixture bytes exceeded, or bead-size over 3 kLOC/bead);
//! - `2`: malformed TOML/JSONL, missing `cap_cadence`, or bad CLI args;
//! - `5`: unreadable root, registry, issues file, or source file;
//! - `6`: ambiguous crate match or duplicate crate row.

use crate::check_claims::collect_rust_files_strict;
use crate::check_scope::{discover_workspace_crates, glob_match};
use forl_registry::schemas::{
    BudgetAmendment, Crates, CratesRows, LocBudget, LocBudgetRows, LocCrateRow,
};
use forl_registry::{ErrorKind, RegistrySchema};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const SCHEMA: &str = "forl.loc.v1";
pub const COUNTING_RULE: &str = "rust-nonblank-noncomment-v1";

/// Count non-blank, non-comment Rust source lines deterministically (`rust-nonblank-noncomment-v1`).
///
/// Pure function of the file text: handles `//` line comments, nested `/* ... */` block comments,
/// normal strings (`"..."`), raw strings (`r#"..."#`), and char literals so comment-only or
/// blank-line edits never change the count.
#[must_use]
pub fn count_rust_loc(src: &str) -> u64 {
    let bytes = src.as_bytes();
    let mut loc: u64 = 0;
    let mut i = 0usize;
    let mut block_depth: usize = 0;
    let mut line_has_code = false;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            if line_has_code {
                loc += 1;
                line_has_code = false;
            }
            i += 1;
            continue;
        }
        if block_depth > 0 {
            if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                block_depth += 1;
                i += 2;
            } else if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                block_depth -= 1;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        // Line comment `//` runs to newline.
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Block comment `/*` (nested in Rust).
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            block_depth = 1;
            i += 2;
            continue;
        }
        // Any other non-whitespace token marks this line as code!
        line_has_code = true;
        let at_word_start =
            i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');

        // Skip byte/char literals (`'"'`, `b'"'`, `'\''`, `'\u{...}'`) without breaking lifetimes (`'a`).
        if at_word_start
            && b == b'b'
            && i + 1 < bytes.len()
            && bytes[i + 1] == b'\''
            && let Some(end_idx) = skip_char_literal(bytes, i + 1)
        {
            i = end_idx;
            continue;
        }
        if b == b'\''
            && let Some(end_idx) = skip_char_literal(bytes, i)
        {
            i = end_idx;
            continue;
        }

        // Skip raw string literal `r###"..."###` / `br###"..."###` / `cr###"..."###` so embedded `//` or `/*` is not a comment.
        if at_word_start
            && (b == b'r'
                || ((b == b'b' || b == b'c') && i + 1 < bytes.len() && bytes[i + 1] == b'r'))
            && let Some(end_idx) = skip_raw_string(bytes, i, &mut loc, &mut line_has_code)
        {
            i = end_idx;
            continue;
        }
        // Skip normal / byte / C string literal (`"..."`, `b"..."`, `c"..."`; may span lines).
        if b == b'"'
            || (at_word_start
                && (b == b'b' || b == b'c')
                && i + 1 < bytes.len()
                && bytes[i + 1] == b'"')
        {
            i += if b == b'"' { 1 } else { 2 };
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    if bytes[i + 1] == b'\n' {
                        loc += 1;
                        line_has_code = true;
                    }
                    i += 2;
                    continue;
                }
                if bytes[i] == b'\n' {
                    loc += 1;
                    line_has_code = true;
                    i += 1;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    if line_has_code {
        loc += 1;
    }
    loc
}

/// Skip a Rust char literal starting at `bytes[start] == b'\''` (`'c'`, `'\''`, `'\x20'`, `'\u{1F600}'`),
/// returning `None` for lifetimes (`'a`, `'static`).
fn skip_char_literal(bytes: &[u8], start: usize) -> Option<usize> {
    if start >= bytes.len() || bytes[start] != b'\'' {
        return None;
    }
    if start + 2 < bytes.len() && bytes[start + 1] == b'\\' {
        // Escaped char literal: scan past `\\.` until closing `'` on the same line (bounded; allows `\u{00_1F_600}`).
        let mut j = start + 3;
        let limit = (start + 64).min(bytes.len());
        while j < limit && bytes[j] != b'\n' {
            if bytes[j] == b'\'' {
                return Some(j + 1);
            }
            j += 1;
        }
        return None;
    }
    // Single-codepoint char literal (ASCII or multi-byte UTF-8) closed by `'`.
    let rest = std::str::from_utf8(&bytes[start + 1..]).ok()?;
    let ch = rest.chars().next()?;
    if ch == '\n' || ch == '\'' {
        return None;
    }
    let after = start + 1 + ch.len_utf8();
    if after < bytes.len() && bytes[after] == b'\'' {
        Some(after + 1)
    } else {
        None
    }
}

fn skip_raw_string(
    bytes: &[u8],
    start: usize,
    loc: &mut u64,
    line_has_code: &mut bool,
) -> Option<usize> {
    let mut j = start;
    if bytes[j] == b'b' || bytes[j] == b'c' {
        j += 1;
    }
    if j >= bytes.len() || bytes[j] != b'r' {
        return None;
    }
    j += 1;
    let mut hashes = 0usize;
    while j < bytes.len() && bytes[j] == b'#' {
        hashes += 1;
        j += 1;
    }
    if j >= bytes.len() || bytes[j] != b'"' {
        return None;
    }
    j += 1;
    while j < bytes.len() {
        if bytes[j] == b'\n' {
            *loc += 1;
            *line_has_code = true;
            j += 1;
            continue;
        }
        if bytes[j] == b'"' {
            let mut k = 0;
            while k < hashes && j + 1 + k < bytes.len() && bytes[j + 1 + k] == b'#' {
                k += 1;
            }
            if k == hashes {
                return Some(j + 1 + hashes);
            }
        }
        j += 1;
    }
    Some(bytes.len())
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LocFinding {
    pub rule: String,
    pub krate: String,
    pub detail: String,
}

impl LocFinding {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "finding",
            "rule": self.rule,
            "crate": self.krate,
            "detail": self.detail,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CrateLocRow {
    pub krate: String,
    pub counted_loc: u64,
    pub planned_kloc: f64,
    pub effective_planned_kloc: f64,
    pub ceiling_kloc: f64,
    pub usage: f64,
    pub state: String,
    pub amendment_id: Option<String>,
    pub delta: Option<i64>,
}

impl CrateLocRow {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "crate_loc",
            "crate": self.krate,
            "counted_loc": self.counted_loc,
            "planned_kloc": self.planned_kloc,
            "effective_planned_kloc": (self.effective_planned_kloc * 10000.0).round() / 10000.0,
            "ceiling_kloc": (self.ceiling_kloc * 10000.0).round() / 10000.0,
            "usage": (self.usage * 10000.0).round() / 10000.0,
            "state": self.state,
            "amendment_id": self.amendment_id,
            "delta": self.delta,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CeilingHit {
    pub krate: String,
    pub milestone: String,
    pub commit: String,
    pub usage: f64,
}

impl CeilingHit {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "ceiling_hit",
            "crate": self.krate,
            "milestone": self.milestone,
            "commit": self.commit,
            "usage": (self.usage * 10000.0).round() / 10000.0,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CapHit {
    pub milestone: String,
    pub slot: String,
    pub commit: String,
    pub share: f64,
}

impl CapHit {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "cap_hit",
            "milestone": self.milestone,
            "slot": self.slot,
            "commit": self.commit,
            "share": (self.share * 10000.0).round() / 10000.0,
        })
    }
}

#[derive(Clone, Debug)]
pub struct LocOptions {
    pub root: PathBuf,
    pub budget_path: PathBuf,
    pub crates_path: PathBuf,
    pub issues_path: Option<PathBuf>,
    pub milestone: String,
    pub slot: Option<String>,
    pub commit: String,
    pub cap_hits_path: Option<PathBuf>,
    pub ceiling_hits_path: Option<PathBuf>,
    pub deltas: BTreeMap<String, i64>,
    pub base_root: Option<PathBuf>,
    pub program_ceiling_override_kloc: Option<f64>,
    pub skip_bead_size: bool,
}

#[derive(Clone, Debug)]
pub struct LocReport {
    pub counting_rule: String,
    pub total_loc: u64,
    pub ceremony_loc: u64,
    pub ceremony_share: f64,
    pub ceremony_cap_pct: f64,
    pub program_ceiling_kloc: f64,
    pub program_freeze: bool,
    pub fixture_bytes: u64,
    pub fixture_bytes_budget: u64,
    pub crate_rows: Vec<CrateLocRow>,
    pub ceiling_hits: Vec<CeilingHit>,
    pub cap_hit_emitted: Option<CapHit>,
    pub cap_hits_in_milestone: usize,
    pub warnings: Vec<String>,
    pub findings: Vec<LocFinding>,
}

fn parse_kloc_range(spec: &str) -> Result<Option<(f64, f64, bool)>, String> {
    let s = spec.trim();
    if s == "cap" {
        return Ok(None);
    }
    if let Some(hi) = s.strip_prefix("<=") {
        let max = hi
            .trim()
            .parse::<f64>()
            .map_err(|_| format!("invalid kloc_m6 `{s}`"))?;
        return Ok(Some((0.0, max, true)));
    }
    let Some((a, b)) = s.split_once('-') else {
        return Err(format!("invalid kloc_m6 `{s}`"));
    };
    let lo = a
        .trim()
        .parse::<f64>()
        .map_err(|_| format!("invalid kloc_m6 `{s}`"))?;
    let hi = b
        .trim()
        .parse::<f64>()
        .map_err(|_| format!("invalid kloc_m6 `{s}`"))?;
    Ok(Some((lo, hi, false)))
}

/// Map `forl_registry::RegistryError` from `LocBudget::parse` into §69.7 exit codes + findings
/// per P1 ruling S1 G02-Q2 (missing `planned_kloc`, missing `justification`, `by_phase` mismatch,
/// `ceiling_kloc` mismatch, or invalid amendment -> exit 8 finding before thresholds; missing
/// `cap_cadence` or syntax/type error -> exit 2; duplicate crate -> exit 6).
fn load_loc_budget(path: &Path) -> Result<Result<LocBudgetRows, Vec<LocFinding>>, (i32, String)> {
    let bytes =
        std::fs::read(path).map_err(|e| (5, format!("unreadable {}: {e}", path.display())))?;
    match LocBudget::parse(&bytes) {
        Ok(rows) => Ok(Ok(rows)),
        Err(err) => {
            if matches!(
                err.kind,
                ErrorKind::Invariant {
                    rule: "loc_budget/duplicate-crate"
                }
            ) {
                return Err((
                    6,
                    format!("{}: duplicate crate `{}`", path.display(), err.row),
                ));
            }
            let is_g02_q2_finding = err.path.ends_with(".planned_kloc")
                || err.path.ends_with(".justification")
                || err.path.ends_with(".ceiling_kloc")
                || err.path.contains(".by_phase")
                || err.path.starts_with("amendment[")
                || matches!(
                    err.kind,
                    ErrorKind::Invariant {
                        rule: "loc_budget/ceiling-115"
                            | "loc_budget/by-phase-sum"
                            | "loc_budget/duplicate-amendment"
                    }
                );
            if is_g02_q2_finding {
                Ok(Err(vec![LocFinding {
                    rule: "loc/budget-validation".into(),
                    krate: err.row.clone(),
                    detail: format!("{}: {} ({:?})", err.path, err.detail, err.kind),
                }]))
            } else {
                Err((2, format!("{}: {err}", path.display())))
            }
        }
    }
}

fn validate_against_crates(budget: &LocBudgetRows, crates: &CratesRows) -> Vec<LocFinding> {
    let mut findings = Vec::new();
    let phase_idx = |p: &str| -> Option<usize> {
        let norm = crates
            .phase_branches
            .get(p)
            .map(String::as_str)
            .unwrap_or(p);
        crates.phase_order.iter().position(|x| x == norm)
    };
    for (name, c_row) in &crates.crates {
        let Some(b_row) = budget.crates.get(name) else {
            findings.push(LocFinding {
                rule: "loc/missing-crate-row".into(),
                krate: name.clone(),
                detail: format!(
                    "crate `{name}` in registries/crates.toml has no row in loc_budget.toml"
                ),
            });
            continue;
        };
        let first_idx = phase_idx(&c_row.first);
        for (phase, &alloc) in &b_row.by_phase {
            match phase_idx(phase) {
                None => findings.push(LocFinding {
                    rule: "loc/by-phase-unknown-phase".into(),
                    krate: name.clone(),
                    detail: format!(
                        "crate `{name}` by_phase names unknown phase `{phase}` (not in crates.toml phases)"
                    ),
                }),
                Some(idx) if alloc > 0.0 && first_idx.is_some_and(|fi| idx < fi) => {
                    findings.push(LocFinding {
                        rule: "loc/by-phase-before-first".into(),
                        krate: name.clone(),
                        detail: format!(
                            "crate `{name}` allocates {alloc:.1} kLOC to `{phase}` before its first slice `{}`",
                            c_row.first
                        ),
                    });
                }
                Some(_) => {}
            }
        }
        match parse_kloc_range(&c_row.kloc_m6) {
            Ok(Some((lo, hi, open_lo))) => {
                let in_range = if open_lo {
                    b_row.planned_kloc > lo && b_row.planned_kloc <= hi
                } else {
                    b_row.planned_kloc >= lo && b_row.planned_kloc <= hi
                };
                if !in_range {
                    findings.push(LocFinding {
                        rule: "loc/planned-out-of-range".into(),
                        krate: name.clone(),
                        detail: format!(
                            "planned_kloc ({}) for `{name}` is outside §60.3 range `{}` (P1 ruling S1 G02-Q2)",
                            b_row.planned_kloc, c_row.kloc_m6
                        ),
                    });
                }
            }
            Ok(None) => {}
            Err(e) => findings.push(LocFinding {
                rule: "loc/invalid-range".into(),
                krate: name.clone(),
                detail: e,
            }),
        }
    }
    for name in budget.crates.keys() {
        if !crates.crates.contains_key(name) {
            findings.push(LocFinding {
                rule: "loc/unknown-crate-row".into(),
                krate: name.clone(),
                detail: format!(
                    "crate `{name}` in loc_budget.toml is not in registries/crates.toml"
                ),
            });
        }
    }
    for a in &budget.amendments {
        if !budget.crates.contains_key(&a.krate) {
            findings.push(LocFinding {
                rule: "loc/amendment-unknown-crate".into(),
                krate: a.krate.clone(),
                detail: format!("amendment `{}` names unknown crate `{}`", a.id, a.krate),
            });
        }
    }
    findings
}

fn is_fixture_path(rel: &str, globs: &[String]) -> bool {
    globs.iter().any(|g| glob_match(g, rel))
}

fn count_crate_loc_and_fixtures(
    root: &Path,
    crate_dir: &Path,
    fixture_globs: &[String],
) -> Result<(u64, u64), (i32, String)> {
    let src_dir = crate_dir.join("src");
    if !src_dir.is_dir() {
        return Err((5, format!("unreadable source dir {}", src_dir.display())));
    }
    let files = collect_rust_files_strict(&src_dir)?;
    let mut loc = 0u64;
    let mut fix_bytes = 0u64;
    for f in files {
        let rel = f
            .strip_prefix(root)
            .unwrap_or(&f)
            .to_string_lossy()
            .replace('\\', "/");
        if is_fixture_path(&rel, fixture_globs) {
            let meta = std::fs::metadata(&f)
                .map_err(|e| (5, format!("unreadable {}: {e}", f.display())))?;
            fix_bytes = fix_bytes.saturating_add(meta.len());
            continue;
        }
        let text = std::fs::read_to_string(&f)
            .map_err(|e| (5, format!("unreadable {}: {e}", f.display())))?;
        loc = loc.saturating_add(count_rust_loc(&text));
    }
    Ok((loc, fix_bytes))
}

fn walk_fixture_bytes(
    root: &Path,
    dir: &Path,
    fixture_globs: &[String],
    seen: &mut BTreeSet<PathBuf>,
) -> Result<u64, (i32, String)> {
    let mut total = 0u64;
    let entries =
        std::fs::read_dir(dir).map_err(|e| (5, format!("unreadable {}: {e}", dir.display())))?;
    for e in entries {
        let p = e
            .map_err(|err| (5, format!("unreadable {}: {err}", dir.display())))?
            .path();
        if p.is_dir() {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if matches!(name, ".git" | "target" | "node_modules") {
                continue;
            }
            total = total.saturating_add(walk_fixture_bytes(root, &p, fixture_globs, seen)?);
        } else if p.is_file() {
            let rel = p
                .strip_prefix(root)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            if is_fixture_path(&rel, fixture_globs) && seen.insert(p.clone()) {
                let meta = std::fs::metadata(&p)
                    .map_err(|err| (5, format!("unreadable {}: {err}", p.display())))?;
                total = total.saturating_add(meta.len());
            }
        }
    }
    Ok(total)
}

fn latest_amendment<'a>(
    amendments: &'a [BudgetAmendment],
    krate: &str,
) -> Option<&'a BudgetAmendment> {
    amendments
        .iter()
        .filter(|a| a.krate == krate)
        .max_by(|a, b| a.id.cmp(&b.id))
}

fn check_bead_sizes(
    issues_path: &Path,
    budget: &LocBudgetRows,
    crates: &CratesRows,
    findings: &mut Vec<LocFinding>,
) -> Result<(), (i32, String)> {
    let text = std::fs::read_to_string(issues_path)
        .map_err(|e| (5, format!("unreadable {}: {e}", issues_path.display())))?;
    let mut counts: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    let norm_phase = |p: &str| -> String {
        crates
            .phase_branches
            .get(p)
            .cloned()
            .unwrap_or_else(|| p.to_string())
    };
    for (idx, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(t).map_err(|e| {
            (
                2,
                format!(
                    "{} line {}: invalid JSON: {e}",
                    issues_path.display(),
                    idx + 1
                ),
            )
        })?;
        let issue_type = v["issue_type"].as_str().unwrap_or("task");
        let title = v["title"].as_str().unwrap_or("");
        if issue_type == "epic" || title.contains("EPIC") {
            continue;
        }
        let bid = v["external_ref"]
            .as_str()
            .or_else(|| v["id"].as_str())
            .unwrap_or("-")
            .to_string();
        let labels: Vec<&str> = v["labels"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let mut owned_crates: Vec<&str> = Vec::new();
        let mut phase: Option<String> = None;
        let mut is_non_code_rollup = false;
        for lbl in &labels {
            if let Some(c) = lbl.strip_prefix("crate:") {
                owned_crates.push(c);
            } else if let Some(p) = lbl.strip_prefix("phase:") {
                phase = Some(norm_phase(p));
            } else if lbl.starts_with("exit:")
                || *lbl == "log:perf"
                || *lbl == "log:study"
                || *lbl == "log:human"
            {
                is_non_code_rollup = true;
            }
        }
        if owned_crates.is_empty() {
            if !is_non_code_rollup {
                findings.push(LocFinding {
                    rule: "loc/bead-without-owned-crate".into(),
                    krate: "-".into(),
                    detail: format!(
                        "non-epic bead `{bid}` declares no owned crate (`crate:*` label)"
                    ),
                });
            }
            continue;
        }
        let Some(ph) = phase else {
            continue;
        };
        for c in owned_crates {
            if c == "forl-dispatch" {
                for m5 in [
                    "forl-dispatch-etrm-file",
                    "forl-dispatch-nomination-file",
                    "forl-dispatch-lims-req",
                    "forl-dispatch-cmms-req",
                ] {
                    counts
                        .entry((m5.to_string(), ph.clone()))
                        .or_default()
                        .insert(bid.clone());
                }
            } else {
                counts
                    .entry((c.to_string(), ph.clone()))
                    .or_default()
                    .insert(bid.clone());
            }
        }
    }

    for (name, row) in &budget.crates {
        for (phase, &alloc) in &row.by_phase {
            if alloc <= 0.0 {
                continue;
            }
            let ph = norm_phase(phase);
            let owners = counts.get(&(name.clone(), ph.clone()));
            let n = owners.map_or(0, BTreeSet::len);
            if n == 0 {
                findings.push(LocFinding {
                    rule: "loc/bead-size-zero-owners".into(),
                    krate: name.clone(),
                    detail: format!(
                        "crate `{name}` phase `{ph}` has non-zero allocation ({alloc:.1} kLOC) with 0 non-epic owning beads"
                    ),
                });
                continue;
            }
            let ratio = alloc / (n as f64);
            if ratio > budget.bead_size_max_kloc + 1e-9 {
                let sample: Vec<String> = owners.into_iter().flatten().take(5).cloned().collect();
                findings.push(LocFinding {
                    rule: "loc/bead-size-exceeded".into(),
                    krate: name.clone(),
                    detail: format!(
                        "crate `{name}` phase `{ph}` allocates {alloc:.1} kLOC across {n} non-epic bead(s) ({ratio:.2} > {:.1} kLOC/bead; candidates: {})",
                        budget.bead_size_max_kloc,
                        sample.join(", ")
                    ),
                });
            }
        }
    }
    Ok(())
}

fn load_existing_cap_hits(path: &Path) -> Result<Vec<CapHit>, (i32, String)> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err((5, format!("unreadable {}: {e}", path.display()))),
    };
    let mut out = Vec::new();
    for (idx, l) in text.lines().enumerate() {
        let t = l.trim();
        if t.is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(t).map_err(|e| {
            (
                2,
                format!(
                    "{} line {}: invalid CapHit JSON: {e}",
                    path.display(),
                    idx + 1
                ),
            )
        })?;
        let (Some(milestone), Some(slot), Some(commit), Some(share)) = (
            v["milestone"].as_str(),
            v["slot"].as_str(),
            v["commit"].as_str(),
            v["share"].as_f64(),
        ) else {
            return Err((
                2,
                format!(
                    "{} line {}: incomplete CapHit record",
                    path.display(),
                    idx + 1
                ),
            ));
        };
        out.push(CapHit {
            milestone: milestone.to_string(),
            slot: slot.to_string(),
            commit: commit.to_string(),
            share,
        });
    }
    Ok(out)
}

fn append_jsonl(path: &Path, line: &Value) -> Result<(), (i32, String)> {
    use std::io::Write;
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| (5, format!("cannot create {}: {e}", parent.display())))?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| (5, format!("cannot open {}: {e}", path.display())))?;
    writeln!(f, "{line}").map_err(|e| (5, format!("cannot write {}: {e}", path.display())))?;
    Ok(())
}

/// Evaluate `xtask loc` with the given [`LocOptions`].
pub fn run_loc(opts: &LocOptions) -> Result<LocReport, (i32, String)> {
    if !opts.root.is_dir() {
        return Err((5, format!("unreadable root {}", opts.root.display())));
    }
    let crates_bytes = std::fs::read(&opts.crates_path)
        .map_err(|e| (5, format!("unreadable {}: {e}", opts.crates_path.display())))?;
    let crates = Crates::parse(&crates_bytes)
        .map_err(|e| (2, format!("malformed {}: {e}", opts.crates_path.display())))?;

    // 1. Parse and validate `loc_budget.toml` BEFORE any threshold evaluation (P1 ruling S1 G02-Q2).
    let budget = match load_loc_budget(&opts.budget_path)? {
        Ok(b) => b,
        Err(mut validation_findings) => {
            validation_findings.sort();
            validation_findings.dedup();
            return Ok(LocReport {
                counting_rule: COUNTING_RULE.into(),
                total_loc: 0,
                ceremony_loc: 0,
                ceremony_share: 0.0,
                ceremony_cap_pct: 15.0,
                program_ceiling_kloc: 0.0,
                program_freeze: false,
                fixture_bytes: 0,
                fixture_bytes_budget: 0,
                crate_rows: Vec::new(),
                ceiling_hits: Vec::new(),
                cap_hit_emitted: None,
                cap_hits_in_milestone: 0,
                warnings: Vec::new(),
                findings: validation_findings,
            });
        }
    };

    if let Some(slot) = &opts.slot
        && !budget.cap_cadence.slots.iter().any(|s| s == slot)
    {
        return Err((
            2,
            format!(
                "slot `{slot}` is not declared in cap_cadence.slots ({:?})",
                budget.cap_cadence.slots
            ),
        ));
    }

    let mut pre_findings = validate_against_crates(&budget, &crates);
    if !pre_findings.is_empty() {
        pre_findings.sort();
        pre_findings.dedup();
        return Ok(LocReport {
            counting_rule: budget.counting_rule,
            total_loc: 0,
            ceremony_loc: 0,
            ceremony_share: 0.0,
            ceremony_cap_pct: budget.ceremony_cap_pct,
            program_ceiling_kloc: 0.0,
            program_freeze: false,
            fixture_bytes: 0,
            fixture_bytes_budget: budget.fixture_bytes_budget,
            crate_rows: Vec::new(),
            ceiling_hits: Vec::new(),
            cap_hit_emitted: None,
            cap_hits_in_milestone: 0,
            warnings: Vec::new(),
            findings: pre_findings,
        });
    }

    // 2. Discover crates present in `root` and count deterministic Rust LOC.
    let discovered = discover_workspace_crates(&opts.root)?;
    for (name, dirs) in &discovered {
        if dirs.len() > 1 {
            return Err((
                6,
                format!(
                    "ambiguous crate `{name}` matched {} directories",
                    dirs.len()
                ),
            ));
        }
    }
    let base_discovered = match &opts.base_root {
        Some(base) => {
            if !base.is_dir() {
                return Err((5, format!("unreadable --base {}", base.display())));
            }
            Some(discover_workspace_crates(base)?)
        }
        None => None,
    };

    let mut crate_rows = Vec::new();
    let mut ceiling_hits = Vec::new();
    let mut warnings = Vec::new();
    let mut findings = Vec::new();
    let mut total_loc: u64 = 0;
    let mut ceremony_loc: u64 = 0;
    let mut fixture_bytes: u64 = 0;
    let ceremony_set: BTreeSet<&str> = budget.ceremony_crates.iter().map(String::as_str).collect();

    for (name, dirs) in &discovered {
        let Some(row): Option<&LocCrateRow> = budget.crates.get(name) else {
            findings.push(LocFinding {
                rule: "loc/missing-crate-row".into(),
                krate: name.clone(),
                detail: format!("workspace crate `{name}` has no row in loc_budget.toml"),
            });
            continue;
        };
        let (counted, crate_fix_bytes) =
            count_crate_loc_and_fixtures(&opts.root, &dirs[0], &budget.fixture_globs)?;
        fixture_bytes = fixture_bytes.saturating_add(crate_fix_bytes);
        total_loc = total_loc.saturating_add(counted);
        if ceremony_set.contains(name.as_str()) {
            ceremony_loc = ceremony_loc.saturating_add(counted);
        }

        let delta = if let Some(&explicit) = opts.deltas.get(name) {
            Some(explicit)
        } else if let Some(base_map) = &base_discovered {
            let base_loc = match base_map.get(name) {
                Some(bdirs) => {
                    count_crate_loc_and_fixtures(
                        opts.base_root.as_ref().unwrap(),
                        &bdirs[0],
                        &budget.fixture_globs,
                    )?
                    .0
                }
                None => 0,
            };
            Some(counted as i64 - base_loc as i64)
        } else {
            None
        };

        let amend = latest_amendment(&budget.amendments, name);
        let orig_planned_lines = (row.planned_kloc * 1000.0).round() as u64;
        let orig_ceiling_lines = (row.ceiling_kloc * 1000.0).round() as u64;
        let eff_planned_kloc = amend
            .map(|a| a.new_planned_kloc)
            .unwrap_or(row.planned_kloc);
        let eff_ceiling_kloc = eff_planned_kloc * 1.15;
        let eff_planned_lines = (eff_planned_kloc * 1000.0).round() as u64;
        let eff_ceiling_lines = (eff_ceiling_kloc * 1000.0).round() as u64;
        let warn_lines = (eff_planned_lines * 80) / 100;
        let usage = if eff_planned_lines == 0 {
            0.0
        } else {
            counted as f64 / eff_planned_lines as f64
        };

        let state = if counted >= eff_ceiling_lines {
            let hit = CeilingHit {
                krate: name.clone(),
                milestone: opts.milestone.clone(),
                commit: opts.commit.clone(),
                usage,
            };
            if let Some(p) = &opts.ceiling_hits_path {
                append_jsonl(p, &hit.to_json())?;
            }
            ceiling_hits.push(hit);
            if delta.is_some_and(|d| d <= 0) {
                "ceiling_net_negative_allowed".to_string()
            } else {
                findings.push(LocFinding {
                    rule: "loc/ceiling-exceeded".into(),
                    krate: name.clone(),
                    detail: format!(
                        "crate `{name}` reached/exceeded ceiling ({counted} >= {eff_ceiling_lines} LOC, {:.1}%); merge blocked unless net LOC <= 0 or covered by BUDGET-AMEND-nnn (§60.8 item 4)",
                        usage * 100.0
                    ),
                });
                "ceiling_blocked".to_string()
            }
        } else if counted >= eff_planned_lines {
            findings.push(LocFinding {
                rule: "loc/over-100-without-amend".into(),
                krate: name.clone(),
                detail: format!(
                    "crate `{name}` reached/exceeded 100% of planned budget ({counted} >= {eff_planned_lines} LOC, {:.1}%) without a covering BUDGET-AMEND-nnn (§60.8 item 3)",
                    usage * 100.0
                ),
            });
            "over_100_blocked".to_string()
        } else {
            if counted >= warn_lines {
                warnings.push(format!(
                    "crate `{name}` at {:.1}% of planned LOC ({counted}/{eff_planned_lines})",
                    usage * 100.0
                ));
            }
            if counted >= orig_ceiling_lines && amend.is_some() {
                "amended_above_original_ceiling".to_string()
            } else if counted >= orig_planned_lines && amend.is_some() {
                "amended".to_string()
            } else if counted >= warn_lines {
                "warn_80".to_string()
            } else {
                "ok".to_string()
            }
        };

        crate_rows.push(CrateLocRow {
            krate: name.clone(),
            counted_loc: counted,
            planned_kloc: row.planned_kloc,
            effective_planned_kloc: eff_planned_kloc,
            ceiling_kloc: eff_ceiling_kloc,
            usage,
            state,
            amendment_id: amend.map(|a| a.id.clone()),
            delta,
        });
    }

    // 3. Generated fixtures bytes budget (separate from crate LOC).
    let mut seen_fix = BTreeSet::new();
    let root_fix =
        walk_fixture_bytes(&opts.root, &opts.root, &budget.fixture_globs, &mut seen_fix)?;
    fixture_bytes = fixture_bytes.max(root_fix);
    if fixture_bytes > budget.fixture_bytes_budget {
        findings.push(LocFinding {
            rule: "loc/fixture-bytes-exceeded".into(),
            krate: "-".into(),
            detail: format!(
                "generated fixture bytes ({fixture_bytes}) exceed fixture_bytes_budget ({})",
                budget.fixture_bytes_budget
            ),
        });
    }

    // 4. Program total freeze check (§60.8 item 5).
    let program_ceiling_kloc = opts.program_ceiling_override_kloc.unwrap_or_else(|| {
        budget
            .crates
            .values()
            .map(|r| {
                latest_amendment(&budget.amendments, &r.name)
                    .map(|a| a.new_planned_kloc * 1.15)
                    .unwrap_or(r.ceiling_kloc)
            })
            .sum()
    });
    let program_ceiling_lines = (program_ceiling_kloc * 1000.0).round() as u64;
    let program_freeze = total_loc > program_ceiling_lines;
    if program_freeze {
        findings.push(LocFinding {
            rule: "loc/program-ceiling-freeze".into(),
            krate: "-".into(),
            detail: format!(
                "freeze: new crates and frontier work — workspace LOC ({total_loc}) exceeds program ceiling ({program_ceiling_lines} LOC; §60.8 item 5)"
            ),
        });
    }

    // 5. Ceremony cap (`(forl-vv + xtask) / workspace <= 15%`, G-VV-RGR-09) + `CapHit` (X2 #31).
    let cap_bps = (budget.ceremony_cap_pct * 100.0).round() as u128; // 15.0% -> 1500 bps
    let ceremony_share = if total_loc == 0 {
        0.0
    } else {
        ceremony_loc as f64 / total_loc as f64
    };
    let ceremony_exceeded =
        total_loc > 0 && (ceremony_loc as u128) * 10_000 > (total_loc as u128) * cap_bps;
    if ceremony_exceeded {
        findings.push(LocFinding {
            rule: "loc/ceremony-cap-exceeded".into(),
            krate: "xtask+forl-vv".into(),
            detail: format!(
                "ceremony share {:.2}% ({ceremony_loc}/{total_loc} LOC) exceeds {:.1}% cap (G-VV-RGR-09)",
                ceremony_share * 100.0,
                budget.ceremony_cap_pct
            ),
        });
    }

    let mut prior_hits = match &opts.cap_hits_path {
        Some(p) => load_existing_cap_hits(p)?,
        None => Vec::new(),
    };
    let mut cap_hit_emitted = None;
    if ceremony_exceeded && let Some(slot) = &opts.slot {
        let already = prior_hits
            .iter()
            .any(|h| h.milestone == opts.milestone && h.slot == *slot);
        if !already {
            let hit = CapHit {
                milestone: opts.milestone.clone(),
                slot: slot.clone(),
                commit: opts.commit.clone(),
                share: ceremony_share,
            };
            if let Some(p) = &opts.cap_hits_path {
                append_jsonl(p, &hit.to_json())?;
            }
            prior_hits.push(hit.clone());
            cap_hit_emitted = Some(hit);
        }
    }
    let cap_hits_in_milestone = prior_hits
        .iter()
        .filter(|h| h.milestone == opts.milestone)
        .map(|h| h.slot.as_str())
        .collect::<BTreeSet<_>>()
        .len();

    // 6. Bead-size lint (<= 3 kLOC per owning non-epic bead).
    if !opts.skip_bead_size
        && let Some(issues) = &opts.issues_path
    {
        check_bead_sizes(issues, &budget, &crates, &mut findings)?;
    }

    findings.sort();
    findings.dedup();
    Ok(LocReport {
        counting_rule: budget.counting_rule,
        total_loc,
        ceremony_loc,
        ceremony_share,
        ceremony_cap_pct: budget.ceremony_cap_pct,
        program_ceiling_kloc,
        program_freeze,
        fixture_bytes,
        fixture_bytes_budget: budget.fixture_bytes_budget,
        crate_rows,
        ceiling_hits,
        cap_hit_emitted,
        cap_hits_in_milestone,
        warnings,
        findings,
    })
}
