//! `xtask lint close-reasons` (BD-022): the close-reason policy, checked over the tracker's close records.
//!
//! The lint reads three inputs:
//! - the `br` JSON export (`.beads/issues.jsonl`);
//! - the policy (`registries/close_policy.toml`);
//! - the repository, at each close's close commit.
//!
//! It checks every closed bead and writes a sorted JSONL report. It never treats a close as a gate pass (FE-41):
//! gate-bearing beads' closes are listed apart, as `gate_bearing_close` rows.
//!
//! Rules, each with a stable finding key (shared with forl-vv's RGR lane, 601 `close_reason_malformed`, BD-325.2):
//!
//! | Rule | Finding key(s) |
//! |---|---|
//! | 1 not generic, ≥ 20 characters, a reference matching `\b(test\|record\|ci\|decision\|commit):\S+` | `generic_reason` |
//! | 2 the evidence triple: a record under `evidence/<bead>/`, a test or registered check, a digest | `evidence_missing` |
//! | 3 resolvable at the close commit: the record exists, its BLAKE3 is the cited digest, it came from the cited command, and the test target exists and passed | `evidence_unresolved`, `digest_mismatch`, `digest_wrong_command`, `test_not_passing`, `test_target_missing`, `check_not_passing` |
//! | 4 the default `bd_nnn` target, unless a registered override or an exempt route applies | `default_target_missing` |
//! | 5 no open blocker, decided from the close-time receipt (never from the tracker's current edges) | `open_blocker`, `ledger_chain_broken` |
//! | 6 non-Rust routes: the check is registered and its record passes | `route_unverified` |
//! | 7 a refusal closes only a bead whose specified behaviour is that refusal | `refusal_as_capability` |
//! | 10 people appear by role | `person_named` |
//!
//! Closes made before `lint_epoch_utc` are pre-lint. Each is re-verified by re-running its registered check
//! (`scripts/beads/reverify_pre_lint.py`, P1 ruling S1 G01-4). Its finding keys are `pre_lint_unregistered`,
//! `pre_lint_unverified` and `pre_lint_digest_drift`.
//!
//! Exits (§69.7): 0 clean; 8 a finding; 2 malformed input; 5 unreadable input; 6 an ambiguous match (one issue id with
//! two different rows, or one bead ref on two closed issues). No `FORL-REF` code is printed.

use crate::receipt::blake3_hex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

pub const SCHEMA: &str = "forl.lint_close_reasons.v1";
pub const POLICY_SCHEMA: &str = "forl.close_policy.v1";
pub const REVERIFY_SCHEMA: &str = "forl.pre_lint_reverify.v1";

/// Every finding key the lint can raise (the rule table BD-325.2 shares).
pub const RULE_KEYS: &[&str] = &[
    "generic_reason",
    "evidence_missing",
    "evidence_unresolved",
    "digest_mismatch",
    "digest_wrong_command",
    "test_not_passing",
    "test_target_missing",
    "check_not_passing",
    "default_target_missing",
    "open_blocker",
    "ledger_chain_broken",
    "route_unverified",
    "refusal_as_capability",
    "person_named",
    "pre_lint_unregistered",
    "pre_lint_unverified",
    "pre_lint_digest_drift",
];

// ---------------------------------------------------------------------------------------------------------------------
// Policy
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckRoute {
    pub name: String,
    pub route: String,
    pub record_check: String,
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreLint {
    pub bead: String,
    pub record: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Policy {
    pub epoch: String,
    pub min_chars: usize,
    pub reference_regex: String,
    pub prefixes: Vec<String>,
    pub generic: Vec<String>,
    pub filler: Vec<String>,
    pub receipt_file: String,
    pub receipt_schema: String,
    pub ledger: String,
    pub test_header: String,
    pub crate_dirs: Vec<String>,
    pub roles: Vec<String>,
    pub checks: Vec<CheckRoute>,
    pub overrides: BTreeMap<String, Vec<String>>,
    pub refusal_specified: Vec<String>,
    pub pre_lint: Vec<PreLint>,
}

fn strs(v: Option<&toml::Value>, what: &str) -> Result<Vec<String>, String> {
    let a = v
        .and_then(toml::Value::as_array)
        .ok_or(format!("`{what}` is not an array"))?;
    a.iter()
        .map(|x| {
            x.as_str()
                .map(str::to_string)
                .ok_or(format!("`{what}` holds a non-string"))
        })
        .collect()
}

fn s(v: Option<&toml::Value>, what: &str) -> Result<String, String> {
    v.and_then(toml::Value::as_str)
        .map(str::to_string)
        .ok_or(format!("`{what}` is missing or not a string"))
}

/// Parse the policy. Any schema error is malformed input (exit 2).
pub fn parse_policy(text: &str) -> Result<Policy, String> {
    let doc: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| format!("not TOML: {}", e.message()))?;
    if doc.get("schema").and_then(toml::Value::as_str) != Some(POLICY_SCHEMA) {
        return Err(format!("schema is not {POLICY_SCHEMA}"));
    }
    let epoch = s(doc.get("lint_epoch_utc"), "lint_epoch_utc")?;
    utc_key(&epoch).ok_or(format!(
        "lint_epoch_utc `{epoch}` is not an RFC 3339 UTC time"
    ))?;
    let reason = doc
        .get("reason")
        .and_then(toml::Value::as_table)
        .ok_or("no [reason] table")?;
    let min_chars = reason
        .get("min_chars")
        .and_then(toml::Value::as_integer)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("reason.min_chars is not a non-negative integer")?;
    let prefixes = strs(
        reason.get("reference_prefixes"),
        "reason.reference_prefixes",
    )?;
    let reference_regex = s(reason.get("reference_regex"), "reason.reference_regex")?;
    let derived = format!(r"\b({}):\S+", prefixes.join("|"));
    if reference_regex != derived {
        return Err(format!(
            "reason.reference_regex `{reference_regex}` does not match reference_prefixes (`{derived}`)"
        ));
    }
    let ev = doc
        .get("evidence")
        .and_then(toml::Value::as_table)
        .ok_or("no [evidence] table")?;
    let mut checks = Vec::new();
    for c in doc
        .get("check")
        .and_then(toml::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        let t = c.as_table().ok_or("a [[check]] row is not a table")?;
        let route = s(t.get("route"), "check.route")?;
        if !["archive", "human", "receipt"].contains(&route.as_str()) {
            return Err(format!(
                "check route `{route}` is not archive, human or receipt"
            ));
        }
        checks.push(CheckRoute {
            name: s(t.get("name"), "check.name")?,
            route,
            record_check: s(t.get("record_check"), "check.record_check")?,
            labels: strs(t.get("labels"), "check.labels")?,
        });
    }
    let names: BTreeSet<&String> = checks.iter().map(|c| &c.name).collect();
    if names.len() != checks.len() {
        return Err("two [[check]] rows share a name".into());
    }
    let mut overrides = BTreeMap::new();
    for o in doc
        .get("target_override")
        .and_then(toml::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        let t = o
            .as_table()
            .ok_or("a [[target_override]] row is not a table")?;
        overrides.insert(
            s(t.get("bead"), "target_override.bead")?,
            strs(t.get("tests"), "target_override.tests")?,
        );
    }
    let mut pre_lint = Vec::new();
    for p in doc
        .get("pre_lint")
        .and_then(toml::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        let t = p.as_table().ok_or("a [[pre_lint]] row is not a table")?;
        let commands = t
            .get("commands")
            .and_then(toml::Value::as_array)
            .ok_or("pre_lint.commands missing")?;
        if commands.is_empty() {
            return Err("a [[pre_lint]] row has no commands".into());
        }
        pre_lint.push(PreLint {
            bead: s(t.get("bead"), "pre_lint.bead")?,
            record: s(t.get("record"), "pre_lint.record")?,
        });
    }
    Ok(Policy {
        epoch,
        min_chars,
        reference_regex,
        prefixes,
        generic: strs(reason.get("generic_words"), "reason.generic_words")?,
        filler: strs(reason.get("filler_words"), "reason.filler_words")?,
        receipt_file: s(ev.get("receipt_file"), "evidence.receipt_file")?,
        receipt_schema: s(ev.get("receipt_schema"), "evidence.receipt_schema")?,
        ledger: s(ev.get("receipt_ledger"), "evidence.receipt_ledger")?,
        test_header: s(ev.get("test_record_header"), "evidence.test_record_header")?,
        crate_dirs: strs(ev.get("crate_dirs"), "evidence.crate_dirs")?,
        roles: strs(ev.get("roles"), "evidence.roles")?,
        checks,
        overrides,
        refusal_specified: strs(doc.get("refusal_specified"), "refusal_specified")?,
        pre_lint,
    })
}

/// The comparable key of an RFC 3339 UTC time `YYYY-MM-DDTHH:MM:SS[.frac]Z`: (seconds text, nanoseconds).
pub fn utc_key(s: &str) -> Option<(String, u32)> {
    let body = s.strip_suffix('Z')?;
    let (secs, frac) = body.split_once('.').unwrap_or((body, ""));
    let b = secs.as_bytes();
    let shape = b.len() == 19
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            _ => c.is_ascii_digit(),
        });
    if !shape || frac.len() > 9 || !frac.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let nanos = if frac.is_empty() {
        0
    } else {
        format!("{frac:0<9}").parse().ok()?
    };
    Some((secs.to_string(), nanos))
}

// ---------------------------------------------------------------------------------------------------------------------
// The issue export
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Issue {
    pub id: String,
    pub bead: String,
    pub status: String,
    pub closed_at: Option<String>,
    pub close_reason: Option<String>,
    pub labels: Vec<String>,
    /// Issue ids this issue depends on with type `blocks`.
    pub blocks: Vec<String>,
}

/// Parse the `br` JSONL export: malformed is `Err((2, …))`, ambiguous `Err((6, …))`.
pub fn parse_issues(text: &str) -> Result<Vec<Issue>, (i32, String)> {
    let mut by_id: BTreeMap<String, (Issue, Value)> = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .map_err(|e| (2, format!("issues line {}: not JSON: {e}", n + 1)))?;
        let field = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        let id = field("id").ok_or((2, format!("issues line {}: no id", n + 1)))?;
        let status = field("status").ok_or((2, format!("issues line {}: no status", n + 1)))?;
        let labels = v
            .get("labels")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let mut blocks: Vec<String> = v
            .get("dependencies")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter(|d| d.get("type").and_then(Value::as_str) == Some("blocks"))
                    .filter_map(|d| {
                        d.get("depends_on_id")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    })
                    .collect()
            })
            .unwrap_or_default();
        blocks.sort();
        blocks.dedup();
        let issue = Issue {
            id: id.clone(),
            bead: field("external_ref").unwrap_or_default(),
            status,
            closed_at: field("closed_at"),
            close_reason: field("close_reason"),
            labels,
            blocks,
        };
        if let Some((_, prev)) = by_id.get(&id) {
            if *prev != v {
                return Err((
                    6,
                    format!("issue id `{id}` appears twice with different content"),
                ));
            }
            continue;
        }
        by_id.insert(id, (issue, v));
    }
    let issues: Vec<Issue> = by_id.into_values().map(|(i, _)| i).collect();
    let mut closed_refs: BTreeMap<&str, &str> = BTreeMap::new();
    for i in issues
        .iter()
        .filter(|i| i.status == "closed" && !i.bead.is_empty())
    {
        if let Some(other) = closed_refs.insert(&i.bead, &i.id) {
            return Err((
                6,
                format!(
                    "bead {} matches two closed issues ({other}, {})",
                    i.bead, i.id
                ),
            ));
        }
    }
    Ok(issues)
}

// ---------------------------------------------------------------------------------------------------------------------
// The close reason
// ---------------------------------------------------------------------------------------------------------------------

/// The typed tokens of a close reason.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reason {
    pub records: Vec<String>,
    pub tests: Vec<(String, String)>,
    pub checks: Vec<String>,
    pub digests: Vec<String>,
    pub receipts: Vec<String>,
    pub outcome: Option<String>,
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

pub fn parse_reason(reason: &str) -> Reason {
    let mut r = Reason::default();
    for raw in reason.split_whitespace() {
        let t = raw
            .trim_start_matches(['(', '[', '"', '\''])
            .trim_end_matches([',', ';', '.', ')', ']', '"', '\'', ':']);
        if let Some(p) = t.strip_prefix("record:") {
            r.records.push(p.to_string());
        } else if let Some(p) = t.strip_prefix("test:") {
            if let Some((c, tgt)) = p.split_once('/')
                && !c.is_empty()
                && !tgt.is_empty()
            {
                r.tests.push((c.to_string(), tgt.to_string()));
            }
        } else if let Some(p) = t.strip_prefix("check:") {
            r.checks.push(p.to_string());
        } else if let Some(p) = t.strip_prefix("receipt:blake3:") {
            if is_hex64(p) {
                r.receipts.push(p.to_string());
            }
        } else if let Some(p) = t.strip_prefix("blake3:") {
            if is_hex64(p) {
                r.digests.push(p.to_string());
            }
        } else if let Some(p) = t.strip_prefix("outcome:") {
            r.outcome = Some(p.to_string());
        }
    }
    r
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `\b(<prefixes>):\S+` without a regex engine: a prefix at a word boundary, a colon, then a non-space character.
pub fn has_reference(reason: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|p| {
        let pat = format!("{p}:");
        reason.match_indices(&pat).any(|(i, _)| {
            let before_ok = reason[..i].chars().next_back().is_none_or(|c| !is_word(c));
            let after = reason[i + pat.len()..].chars().next();
            before_ok && after.is_some_and(|c| !c.is_whitespace())
        })
    })
}

/// Rule 1. `None` when the reason's form passes, else the failing subcase.
pub fn reason_form(policy: &Policy, reason: &str) -> Option<&'static str> {
    let words: Vec<String> = reason
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    let generic = |w: &String| policy.generic.contains(w);
    if !words.is_empty()
        && words
            .iter()
            .all(|w| generic(w) || policy.filler.contains(w))
        && words.iter().any(generic)
    {
        return Some("generic_word");
    }
    if reason.chars().count() < policy.min_chars {
        return Some("too_short");
    }
    if !has_reference(reason, &policy.prefixes) {
        return Some("no_reference");
    }
    None
}

/// The default test target of a bead: `BD-023` -> `bd_023`, `BD-008.2` -> `bd_008_2`.
pub fn default_target(bead: &str) -> String {
    bead.to_lowercase().replace(['-', '.'], "_")
}

fn person_named(reason: &str) -> bool {
    let b: Vec<char> = reason.chars().collect();
    b.iter()
        .enumerate()
        .any(|(i, c)| *c == '@' && b.get(i + 1).is_some_and(|n| n.is_alphanumeric()))
}

// ---------------------------------------------------------------------------------------------------------------------
// The repository at a commit
// ---------------------------------------------------------------------------------------------------------------------

/// Read access to the repository (a git work tree) and its working-tree files.
pub struct Repo<'a> {
    pub root: &'a Path,
}

impl Repo<'_> {
    fn git(&self, args: &[&str]) -> Option<Vec<u8>> {
        let out = Command::new("git")
            .arg("-C")
            .arg(self.root)
            .args(args)
            .output()
            .ok()?;
        out.status.success().then_some(out.stdout)
    }

    /// The oldest commit that added `path`.
    pub fn adding_commit(&self, path: &str) -> Option<String> {
        let out = self.git(&["log", "--diff-filter=A", "--format=%H", "--", path])?;
        String::from_utf8(out)
            .ok()?
            .lines()
            .last()
            .map(str::to_string)
    }

    /// The oldest commit where `path` has one of the BLAKE3 `digests`.
    pub fn commit_holding(&self, path: &str, digests: &[String]) -> Option<String> {
        let out = String::from_utf8(self.git(&["log", "--format=%H", "--", path])?).ok()?;
        out.lines()
            .rev()
            .find(|c| {
                self.show(c, path)
                    .is_some_and(|b| digests.contains(&blake3_hex(&b)))
            })
            .map(str::to_string)
    }

    pub fn show(&self, commit: &str, path: &str) -> Option<Vec<u8>> {
        self.git(&["show", &format!("{commit}:{path}")])
    }

    pub fn exists_at(&self, commit: &str, path: &str) -> bool {
        self.git(&["cat-file", "-e", &format!("{commit}:{path}")])
            .is_some()
    }

    pub fn is_work_tree(&self) -> bool {
        self.git(&["rev-parse", "--is-inside-work-tree"])
            .is_some_and(|o| o.starts_with(b"true"))
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The report
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub bead: String,
    pub rule: String,
    pub subcase: String,
    pub issue: String,
    pub close_commit: String,
    pub field: String,
    pub detail: String,
}

impl Finding {
    pub fn to_json(&self) -> Value {
        json!({"kind": "finding", "rule": self.rule, "subcase": self.subcase, "bead": self.bead, "issue": self.issue,
            "close_commit": self.close_commit, "field": self.field, "detail": self.detail})
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub header: Value,
    pub closes: Vec<Value>,
    pub findings: Vec<Finding>,
    pub diagnostics: Vec<Value>,
    pub gate_bearing: Vec<Value>,
}

impl Report {
    pub fn exit_code(&self) -> i32 {
        if self.findings.is_empty() { 0 } else { 8 }
    }

    pub fn lines(&self) -> Vec<Value> {
        let mut out = vec![self.header.clone()];
        let mut closes = self.closes.clone();
        closes.sort_by_key(|v| v["bead"].as_str().unwrap_or_default().to_string());
        out.extend(closes);
        let mut f = self.findings.clone();
        f.sort();
        f.dedup();
        out.extend(f.iter().map(Finding::to_json));
        let mut d = self.diagnostics.clone();
        d.sort_by_key(|v| v.to_string());
        out.extend(d);
        let mut g = self.gate_bearing.clone();
        g.sort_by_key(|v| v.to_string());
        out.extend(g);
        out.push(
            json!({"kind": "summary", "closes": self.closes.len(), "findings": f.len(),
            "diagnostics": self.diagnostics.len(), "exit": self.exit_code()}),
        );
        out
    }
}

/// Canonical JSON (sorted keys, compact) for the ledger's row digests; matches Python's
/// `json.dumps(sort_keys=True, separators=(",", ":"), ensure_ascii=False)` on string and integer values.
pub fn canonical(v: &Value) -> String {
    match v {
        Value::Object(m) => {
            let sorted: BTreeMap<&String, &Value> = m.iter().collect();
            let parts: Vec<String> = sorted
                .iter()
                .map(|(k, v)| format!("{}:{}", Value::String((*k).clone()), canonical(v)))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(canonical).collect::<Vec<_>>().join(",")
        ),
        other => other.to_string(),
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The checks
// ---------------------------------------------------------------------------------------------------------------------

struct Ctx<'a> {
    policy: &'a Policy,
    repo: &'a Repo<'a>,
    status_of: BTreeMap<&'a str, &'a str>,
    ledger: Vec<Value>,
    reverify: BTreeMap<String, Value>,
}

/// Inputs beside the export and policy: the ledger and re-verification rows (both read from the working tree).
pub struct Inputs<'a> {
    pub issues: &'a [Issue],
    pub policy: &'a Policy,
    pub root: &'a Path,
    pub ledger_text: Option<String>,
    pub reverify_text: Option<String>,
    pub only_bead: Option<String>,
}

fn find(
    f: &mut Vec<Finding>,
    i: &Issue,
    rule: &str,
    sub: &str,
    commit: &str,
    field: &str,
    detail: String,
) {
    f.push(Finding {
        bead: i.bead.clone(),
        rule: rule.into(),
        subcase: sub.into(),
        issue: i.id.clone(),
        close_commit: commit.into(),
        field: field.into(),
        detail,
    });
}

/// Check the hash chain of the close-receipt ledger: `prev` links, `seq` order and each row's own digest.
fn check_ledger(rows: &[Value], f: &mut Vec<Finding>) {
    let mut prev = "genesis".to_string();
    for (n, row) in rows.iter().enumerate() {
        let mut body = row.clone();
        let claimed = body.as_object_mut().and_then(|m| m.remove("row_blake3"));
        let actual = blake3_hex(canonical(&body).as_bytes());
        let ok = claimed.as_ref().and_then(Value::as_str) == Some(actual.as_str())
            && row.get("prev").and_then(Value::as_str) == Some(prev.as_str())
            && row.get("seq").and_then(Value::as_u64) == Some(n as u64);
        if !ok {
            f.push(Finding {
                bead: "-".into(),
                rule: "ledger_chain_broken".into(),
                subcase: "row".into(),
                issue: "-".into(),
                close_commit: "-".into(),
                field: format!("evidence/close_receipts.jsonl row {n}"),
                detail: "the row's digest, prev link or seq does not follow the chain".into(),
            });
            return;
        }
        prev = actual;
    }
}

/// Rule 3 for a Rust close: the record came from `cargo test -p <crate> --test <target>` and every result line passed.
fn check_test_record(
    policy: &Policy,
    record: &[u8],
    krate: &str,
    target: &str,
) -> Result<(), (&'static str, String)> {
    let text = String::from_utf8_lossy(record);
    let want = format!(
        "{}cargo test -p {krate} --test {target}",
        policy.test_header
    );
    let first = text.lines().next().unwrap_or_default().trim_end();
    if first != want {
        return Err((
            "digest_wrong_command",
            format!("record header `{first}`, expected `{want}`"),
        ));
    }
    let results: Vec<&str> = text
        .lines()
        .filter(|l| l.trim_start().starts_with("test result:"))
        .collect();
    if results.is_empty() {
        return Err(("test_not_passing", "no `test result:` line".into()));
    }
    let mut passed = 0u64;
    for r in &results {
        let r = r.trim_start();
        if !r.starts_with("test result: ok.") {
            return Err(("test_not_passing", format!("`{r}`")));
        }
        let n = r
            .split(';')
            .next()
            .and_then(|p| p.split_whitespace().rev().nth(1))
            .and_then(|n| n.parse::<u64>().ok())
            .unwrap_or(0);
        passed += n;
    }
    if passed == 0 {
        return Err(("test_not_passing", "zero tests ran".into()));
    }
    Ok(())
}

fn check_post_epoch(
    cx: &Ctx,
    i: &Issue,
    reason: &str,
    f: &mut Vec<Finding>,
    d: &mut Vec<Value>,
) -> (String, String) {
    let p = cx.policy;
    let r = parse_reason(reason);
    // rule 2: the evidence triple
    let prefix = format!("evidence/{}/", i.bead);
    let own: Vec<&String> = r
        .records
        .iter()
        .filter(|x| x.starts_with(&prefix) && x.len() > prefix.len())
        .collect();
    let mut missing = false;
    if own.is_empty() {
        let sub = if r.records.is_empty() {
            "path"
        } else {
            "path_other_bead"
        };
        find(
            f,
            i,
            "evidence_missing",
            sub,
            "-",
            "record",
            format!("no record: under {prefix}"),
        );
        missing = true;
    }
    if r.tests.is_empty() && r.checks.is_empty() {
        find(
            f,
            i,
            "evidence_missing",
            "test",
            "-",
            "test",
            "no test:<crate>/<target> or check:<name>".into(),
        );
        missing = true;
    }
    if r.digests.is_empty() {
        find(
            f,
            i,
            "evidence_missing",
            "digest",
            "-",
            "digest",
            "no blake3:<64 hex> output digest".into(),
        );
        missing = true;
    }
    if missing {
        return ("-".into(), "-".into());
    }
    let record = own[0].clone();
    let route = if r.tests.is_empty() { "check" } else { "test" };
    // rule 7: refusal semantics
    match r.outcome.as_deref() {
        Some("refusal") if !p.refusal_specified.contains(&i.bead) => find(
            f,
            i,
            "refusal_as_capability",
            "refusal",
            "-",
            "outcome",
            "a refusal closes only a bead whose specified behaviour is that refusal".into(),
        ),
        Some("not-triggered") if !i.labels.iter().any(|l| l.starts_with("conditional:")) => find(
            f,
            i,
            "refusal_as_capability",
            "not_triggered_unconditional",
            "-",
            "outcome",
            "outcome:not-triggered on a bead without a conditional: label".into(),
        ),
        _ => {}
    }
    // the close commit: the first one that holds the cited receipt, so a bead that was reopened is judged by its last
    // close; else the commit that added the receipt, else the record
    let receipt_path = format!("{prefix}{}", p.receipt_file);
    let cited = cx.repo.commit_holding(&receipt_path, &r.receipts);
    let commit = match cited.or_else(|| cx.repo.adding_commit(&receipt_path)) {
        Some(c) => c,
        None => match cx.repo.adding_commit(&record) {
            Some(c) => {
                d.push(json!({"kind": "diagnostic", "bead": i.bead, "key": "close_commit_from_record",
                    "detail": "no close receipt was ever committed; the close commit is the record's"}));
                c
            }
            None => {
                let why = if cx.repo.is_work_tree() {
                    "neither the receipt nor the record was ever committed"
                } else {
                    "the root is not a git work tree"
                };
                find(
                    f,
                    i,
                    "evidence_unresolved",
                    "close_commit",
                    "-",
                    "record",
                    why.into(),
                );
                return (route.into(), "-".into());
            }
        },
    };
    let short: String = commit.chars().take(12).collect();
    // rule 3: the record at the close commit
    let Some(bytes) = cx.repo.show(&commit, &record) else {
        find(
            f,
            i,
            "evidence_unresolved",
            "record_absent",
            &short,
            "record",
            format!("{record} absent at the close commit"),
        );
        return (route.into(), short);
    };
    let actual = blake3_hex(&bytes);
    if !r.digests.contains(&actual) {
        find(
            f,
            i,
            "digest_mismatch",
            "record",
            &short,
            "digest",
            format!("cited {:?}, record {actual}", r.digests),
        );
    }
    if let Some((krate, target)) = r.tests.first() {
        if let Err((rule, detail)) = check_test_record(p, &bytes, krate, target) {
            find(f, i, rule, "record", &short, "record", detail);
        }
        let found = p.crate_dirs.iter().any(|pat| {
            cx.repo.exists_at(
                &commit,
                &format!("{}/tests/{target}.rs", pat.replace("{crate}", krate)),
            )
        });
        if !found {
            find(
                f,
                i,
                "test_target_missing",
                "target",
                &short,
                "test",
                format!("no {krate} test target `{target}`"),
            );
        }
        // rule 4: the default bd_nnn target in an owner crate, unless overridden
        let over = p
            .overrides
            .get(&i.bead)
            .is_some_and(|o| o.contains(&format!("{krate}/{target}")));
        if !over && *target != default_target(&i.bead) {
            find(
                f,
                i,
                "default_target_missing",
                "target",
                &short,
                "test",
                format!(
                    "test `{target}` is not the default `{}` and no override names it",
                    default_target(&i.bead)
                ),
            );
        }
        if !over && !i.labels.contains(&format!("crate:{krate}")) {
            find(
                f,
                i,
                "default_target_missing",
                "crate_not_owner",
                &short,
                "test",
                format!("`{krate}` is not one of the bead's owner crates"),
            );
        }
    } else {
        let name = &r.checks[0];
        match p.checks.iter().find(|c| &c.name == name) {
            None => find(
                f,
                i,
                "route_unverified",
                "unregistered",
                &short,
                "check",
                format!("check `{name}` is not registered in the policy"),
            ),
            Some(c) => {
                if !i.labels.iter().any(|l| c.labels.contains(l)) {
                    find(
                        f,
                        i,
                        "default_target_missing",
                        "not_exempt",
                        &short,
                        "check",
                        format!(
                            "the bead carries none of {:?}; it closes through its bd_nnn test",
                            c.labels
                        ),
                    );
                }
                match serde_json::from_slice::<Value>(&bytes) {
                    Err(e) => find(
                        f,
                        i,
                        "digest_wrong_command",
                        "record_not_json",
                        &short,
                        "record",
                        e.to_string(),
                    ),
                    Ok(v)
                        if v.get("check").and_then(Value::as_str)
                            != Some(c.record_check.as_str()) =>
                    {
                        find(
                            f,
                            i,
                            "digest_wrong_command",
                            "check_field",
                            &short,
                            "record",
                            format!(
                                "record check {:?}, expected `{}`",
                                v.get("check"),
                                c.record_check
                            ),
                        )
                    }
                    Ok(v) => {
                        if c.route == "human" && c.record_check == "human record" {
                            let role_ok = v
                                .get("role")
                                .and_then(Value::as_str)
                                .is_some_and(|r| p.roles.iter().any(|x| x == r));
                            let utc_ok = v
                                .get("utc")
                                .and_then(Value::as_str)
                                .and_then(utc_key)
                                .is_some();
                            let dig_ok = v
                                .get("artefact_digest")
                                .and_then(Value::as_str)
                                .is_some_and(is_hex64);
                            if !(role_ok && utc_ok && dig_ok) {
                                find(f, i, "route_unverified", "human_fields", &short, "record",
                                    "a human record needs a registered role, a UTC and a 64-hex artefact_digest".into());
                            }
                        } else {
                            let exit_ok = v.get("exit").and_then(Value::as_i64) == Some(0);
                            let problems_ok = v
                                .get("problems")
                                .is_none_or(|x| x.as_array().is_some_and(Vec::is_empty));
                            if !(exit_ok && problems_ok) {
                                find(
                                    f,
                                    i,
                                    "check_not_passing",
                                    "record",
                                    &short,
                                    "record",
                                    "the check record shows a nonzero exit or problems".into(),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    // rule 5: the close-time receipt
    let receipt = cx.repo.show(&commit, &receipt_path);
    let rd = receipt.as_deref().map(blake3_hex);
    match (&receipt, &rd) {
        (Some(bytes), Some(rd)) if r.receipts.contains(rd) => {
            let v: Value = serde_json::from_slice(bytes).unwrap_or(Value::Null);
            let blockers = v
                .get("blockers")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if v.get("schema").and_then(Value::as_str) != Some(p.receipt_schema.as_str())
                || v.get("bead").and_then(Value::as_str) != Some(i.bead.as_str())
                || v.get("issue").and_then(Value::as_str) != Some(i.id.as_str())
            {
                find(
                    f,
                    i,
                    "open_blocker",
                    "receipt_mismatch",
                    &short,
                    "receipt",
                    "the receipt names another bead or schema".into(),
                );
            }
            let rutc = v.get("utc").and_then(Value::as_str).and_then(utc_key);
            let cutc = i.closed_at.as_deref().and_then(utc_key);
            if rutc.is_none() || cutc.is_none() || rutc > cutc {
                find(
                    f,
                    i,
                    "open_blocker",
                    "receipt_after_close",
                    &short,
                    "receipt",
                    "the receipt UTC is not before the close".into(),
                );
            }
            let open: Vec<String> = blockers
                .iter()
                .filter(|b| b.get("status").and_then(Value::as_str) != Some("closed"))
                .map(|b| {
                    b.get("bead")
                        .and_then(Value::as_str)
                        .or(b.get("issue").and_then(Value::as_str))
                        .unwrap_or("?")
                        .to_string()
                })
                .collect();
            if !open.is_empty() {
                find(
                    f,
                    i,
                    "open_blocker",
                    "blocker_open",
                    &short,
                    "receipt",
                    format!("open at the close: {open:?}"),
                );
            }
            if !cx
                .ledger
                .iter()
                .any(|row| row.get("receipt_blake3").and_then(Value::as_str) == Some(rd.as_str()))
            {
                find(
                    f,
                    i,
                    "open_blocker",
                    "receipt_not_in_ledger",
                    &short,
                    "receipt",
                    format!("{rd} is not in the ledger"),
                );
            }
            // blocker issue -> its status in the receipt
            let at_close: BTreeMap<&str, &str> = blockers
                .iter()
                .filter_map(|b| {
                    let issue = b.get("issue").and_then(Value::as_str)?;
                    Some((
                        issue,
                        b.get("status").and_then(Value::as_str).unwrap_or("?"),
                    ))
                })
                .collect();
            for b in &i.blocks {
                let now_open = cx.status_of.get(b.as_str()).is_some_and(|s| *s != "closed");
                match at_close.get(b.as_str()) {
                    None => d.push(json!({"kind": "diagnostic", "bead": i.bead, "key": "blocker_not_in_receipt", "blocker": b,
                        "detail": "a blocking edge in the current export is not in the receipt (added after the close?)"})),
                    Some(&"closed") if now_open => d.push(json!({"kind": "diagnostic", "bead": i.bead,
                        "key": "blocker_reopened_after_close", "blocker": b,
                        "detail": "closed at the close (receipt), open now; the close stays valid"})),
                    _ => {}
                }
            }
        }
        _ => find(
            f,
            i,
            "open_blocker",
            "close_receipt_missing",
            &short,
            "receipt",
            "no close-time receipt at the close commit, or the cited receipt digest does not match"
                .into(),
        ),
    }
    (route.into(), short)
}

fn check_pre_epoch(cx: &Ctx, i: &Issue, reason: &str, f: &mut Vec<Finding>, d: &mut Vec<Value>) {
    let Some(row) = cx.policy.pre_lint.iter().find(|r| r.bead == i.bead) else {
        find(
            f,
            i,
            "pre_lint_unregistered",
            "row",
            "-",
            "policy",
            "a close before the lint epoch with no [[pre_lint]] row".into(),
        );
        return;
    };
    let Ok(bytes) = std::fs::read(cx.repo.root.join(&row.record)) else {
        find(
            f,
            i,
            "pre_lint_unverified",
            "record_absent",
            "-",
            "record",
            format!("{} unreadable", row.record),
        );
        return;
    };
    let actual = blake3_hex(&bytes);
    let cited = reason
        .split(|c: char| !c.is_ascii_hexdigit())
        .filter(|t| {
            t.len() >= 8
                && t.bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        })
        .any(|t| actual.starts_with(t));
    if !cited {
        d.push(json!({"kind": "diagnostic", "bead": i.bead, "key": "pre_lint_digest_not_cited", "record": row.record,
            "detail": "the close reason cites no prefix of the record's BLAKE3; the re-run decides"}));
    }
    match cx.reverify.get(&i.bead) {
        None => find(
            f,
            i,
            "pre_lint_unverified",
            "no_row",
            "-",
            "reverify",
            "no re-verification row (run scripts/beads/reverify_pre_lint.py)".into(),
        ),
        Some(v) if v.get("recorded_blake3").and_then(Value::as_str) != Some(actual.as_str()) => {
            find(
                f,
                i,
                "pre_lint_unverified",
                "stale_row",
                "-",
                "reverify",
                format!(
                    "the row re-verified another version of {} (record now {actual})",
                    row.record
                ),
            )
        }
        Some(v) => {
            let rec = v.get("recorded_norm_blake3").and_then(Value::as_str);
            let rep = v.get("reproduced_norm_blake3").and_then(Value::as_str);
            let verdict = v.get("verdict").and_then(Value::as_str).unwrap_or("?");
            if verdict != "reproduced" || rec.is_none() || rec != rep {
                find(
                    f,
                    i,
                    "pre_lint_digest_drift",
                    verdict,
                    "-",
                    "reverify",
                    v.get("detail")
                        .and_then(Value::as_str)
                        .unwrap_or("the re-run did not reproduce the record")
                        .into(),
                );
            }
        }
    }
    for b in &i.blocks {
        match cx.status_of.get(b.as_str()) {
            Some(s) if *s == "closed" => d.push(json!({"kind": "diagnostic", "bead": i.bead, "key": "pre_lint_blocker_unrecorded",
                "blocker": b, "detail": "no close-time receipt predates the lint; the blocker is closed now"})),
            _ => find(f, i, "open_blocker", "pre_lint_current_open", "-", "blocker", format!("blocker {b} is open now")),
        }
    }
}

/// Lint the parsed inputs. `Err` carries an exit code (2 malformed ledger or re-verification rows).
pub fn lint_with(inp: &Inputs) -> Result<Report, (i32, String)> {
    let p = inp.policy;
    let repo = Repo { root: inp.root };
    let parse_rows = |text: &Option<String>, what: &str| -> Result<Vec<Value>, (i32, String)> {
        let mut out = Vec::new();
        for (n, l) in text.as_deref().unwrap_or_default().lines().enumerate() {
            if !l.trim().is_empty() {
                out.push(
                    serde_json::from_str(l)
                        .map_err(|e| (2, format!("{what} line {}: {e}", n + 1)))?,
                );
            }
        }
        Ok(out)
    };
    let ledger = parse_rows(&inp.ledger_text, "receipt ledger")?;
    let mut reverify = BTreeMap::new();
    for v in parse_rows(&inp.reverify_text, "pre-lint re-verification")? {
        if v.get("schema").and_then(Value::as_str) != Some(REVERIFY_SCHEMA) {
            return Err((2, format!("a re-verification row is not {REVERIFY_SCHEMA}")));
        }
        let b = v
            .get("bead")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        reverify.insert(b, v);
    }
    let cx = Ctx {
        policy: p,
        repo: &repo,
        status_of: inp
            .issues
            .iter()
            .map(|i| (i.id.as_str(), i.status.as_str()))
            .collect(),
        ledger,
        reverify,
    };
    let mut rep = Report::default();
    check_ledger(&cx.ledger, &mut rep.findings);
    let epoch = utc_key(&p.epoch).ok_or((2, "bad epoch".to_string()))?;
    let mut pre = 0;
    for i in inp.issues.iter().filter(|i| i.status == "closed") {
        if inp.only_bead.as_ref().is_some_and(|b| *b != i.bead) {
            continue;
        }
        let reason = i.close_reason.clone().unwrap_or_default();
        let closed = i.closed_at.as_deref().and_then(utc_key);
        let before = rep.findings.len();
        if person_named(&reason) {
            find(
                &mut rep.findings,
                i,
                "person_named",
                "reason",
                "-",
                "close_reason",
                "the reason names a person (an @ handle or e-mail); people appear by role".into(),
            );
        }
        let (route, commit) = if closed.as_ref().is_some_and(|c| *c < epoch) {
            pre += 1;
            check_pre_epoch(&cx, i, &reason, &mut rep.findings, &mut rep.diagnostics);
            ("pre_lint".to_string(), "-".to_string())
        } else if let Some(sub) = reason_form(p, &reason) {
            find(
                &mut rep.findings,
                i,
                "generic_reason",
                sub,
                "-",
                "close_reason",
                format!("reason {reason:?}"),
            );
            ("-".to_string(), "-".to_string())
        } else {
            check_post_epoch(&cx, i, &reason, &mut rep.findings, &mut rep.diagnostics)
        };
        let gates: Vec<&str> = i
            .labels
            .iter()
            .filter_map(|l| l.strip_prefix("gate:"))
            .collect();
        if !gates.is_empty() {
            rep.gate_bearing.push(json!({"kind": "gate_bearing_close", "bead": i.bead, "gates": gates,
                "note": "a close records implementation only; it is not a GateRunRef and qualifies nothing (FE-41)"}));
        }
        let verdict = if rep.findings.len() == before {
            "pass"
        } else {
            "fail"
        };
        rep.closes.push(
            json!({"kind": "close", "bead": i.bead, "issue": i.id, "closed_at": i.closed_at,
            "route": route, "close_commit": commit, "verdict": verdict}),
        );
    }
    rep.header = json!({"kind": "header", "schema": SCHEMA, "policy_epoch": p.epoch, "closes": rep.closes.len(),
        "pre_lint_closes": pre, "only_bead": inp.only_bead, "rule_keys": RULE_KEYS});
    Ok(rep)
}

/// Read the inputs from disk and lint. `Err` carries the exit code: 5 unreadable, 2 malformed, 6 ambiguous.
pub fn lint(
    root: &Path,
    issues: &Path,
    policy: &Path,
    reverify: &Path,
    only: Option<String>,
) -> Result<(Report, Value), (i32, String)> {
    let read =
        |p: &Path| std::fs::read(p).map_err(|e| (5, format!("unreadable {}: {e}", p.display())));
    let issues_bytes = read(issues)?;
    let policy_bytes = read(policy)?;
    let pol = parse_policy(&String::from_utf8_lossy(&policy_bytes))
        .map_err(|e| (2, format!("policy: {e}")))?;
    let list = parse_issues(&String::from_utf8_lossy(&issues_bytes))?;
    let ledger_path = root.join(&pol.ledger);
    let ledger_text = std::fs::read_to_string(&ledger_path).ok();
    let reverify_text = std::fs::read_to_string(reverify).ok();
    let inputs = json!({"issues_blake3": blake3_hex(&issues_bytes), "policy_blake3": blake3_hex(&policy_bytes),
        "ledger_blake3": ledger_text.as_deref().map(|t| blake3_hex(t.as_bytes())),
        "reverify_blake3": reverify_text.as_deref().map(|t| blake3_hex(t.as_bytes()))});
    let rep = lint_with(&Inputs {
        issues: &list,
        policy: &pol,
        root,
        ledger_text,
        reverify_text,
        only_bead: only,
    })?;
    Ok((rep, inputs))
}
