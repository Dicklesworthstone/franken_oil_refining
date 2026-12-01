//! The FrankenSim leaf-closure receipt (BD-028; plan §59.2–§59.3, FE-08).
//!
//! `scripts/e2e/bd_028_fsleaf.sh` runs `cargo +nightly-2026-08-31 test -p <crate>` once for each listed FrankenSim
//! crate, at one candidate revision, on one native host. It writes one run row per crate (`forl.fsleaf.run.v1`, built
//! by [`build_row`] from the crate's log). From those rows and the checkout facts, [`build_manifest`] makes the
//! per-host **leaf manifest** (`forl.fsleaf.manifest.v1`): the 40-hex revision, the FrankenSim constellation heads,
//! the crate list split into arms, every row, each arm's verdict and the host verdict. [`build_receipt`] makes the
//! host's `forl.receipt.v1` record, which binds the manifest by digest. [`combine`] joins the manifests of both ISAs
//! into the **closure** (`forl.fsleaf.closure.v1`), one verdict per candidate.
//!
//! [`check_manifest`], [`check_receipt`] and [`check_closure`] are the verifier (`xtask receipt verify-fsleaf`).
//! They recompute every verdict from the rows and never trust a stated one.
//!
//! Rules (BD-028 "Design and contracts"):
//! - a row passes only when `cargo test` exits 0, ran at least one test binary and reported 0 failed tests. A row from
//!   `cargo check`, or one without test counts, is refused; it never reads as a pass;
//! - `core_hash_leaf` passes only when the `fs-blake3` row passes **and** at least one test whose name contains
//!   `vector` passed. It is always reported as its own arm (§59.2 names no hash fallback);
//! - an arm passes only when every crate in it passes. A host passes only when every arm passes, so a failure in
//!   only a dev pin or only `fs-eproc` is still a Fail, with its arm named;
//! - a candidate's closure passes only when both ISAs pass at the same revision, with the same constellation and the
//!   same `Cargo.lock`;
//! - the revision is the full 40-hex commit read from the checkout. A checkout (FrankenSim or a constellation
//!   sibling) that is dirty or writable, or whose commit does not start with the candidate's pinned prefix, is refused;
//! - the job budget is the §58.5 `JobBudgetDecl` with every field declared ([`job_budget_decl`]); `retries` is one
//!   attempt, so a test that passes only on a retry cannot produce a Pass.
//!
//! `transcript_or_input_root` of a BD-028 receipt is BLAKE3 of `forl.fsleaf.input_root.v1\n`, then
//! `fs_commit <sha>\n`, then `constellation <lib> <git_head>\n` per sibling sorted by name, then `crate <name>\n` per
//! listed crate sorted by name. Git commits identify content, so these lines name every source the run read.
//!
//! Exits (§69.7, no `FORL-REF` code): 0 well formed (Pass or Fail); 8 refused (a finding or digest mismatch, including
//! a dirty or writable tree); 2 malformed, or a job budget without cores, memory or wall (the 919
//! `job_budget_undeclared` meaning); 5 an input missing or unreadable. Exit 4 is not used (§60.9 gives it to
//! `work_budget_exhausted`).

use crate::receipt;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const RUN_SCHEMA: &str = "forl.fsleaf.run.v1";
pub const MANIFEST_SCHEMA: &str = "forl.fsleaf.manifest.v1";
pub const CLOSURE_SCHEMA: &str = "forl.fsleaf.closure.v1";
pub const BEAD: &str = "BD-028";
pub const CHANNEL: &str = "nightly-2026-08-31";
/// The FS revision §59.2 and FD-06 print. Candidate A is this commit, resolved to 40 hex.
pub const PLAN_PIN_PREFIX: &str = "f2cc89fb85";
/// The ISAs a closure needs, as the first component of the host triple.
pub const ISAS: &[&str] = &["aarch64", "x86_64"];

/// The arms, reported separately and never folded into one green (§72.2 rule 2).
pub const ARMS: &[(&str, &[&str])] = &[
    ("core_hash_leaf", &["fs-blake3"]),
    ("direct", &["fs-blake3", "fs-math", "fs-ivl"]),
    (
        "transitive_core",
        &["fs-qty", "fs-evidence", "fs-matdb", "fs-thermochem"],
    ),
    ("runtime_pin", &["fs-eproc"]),
    (
        "dev_pins",
        &["fs-casebook", "fs-detaudit", "fs-mms", "fs-vvreg", "fs-voi"],
    ),
];

/// The 13 listed crates, sorted.
pub fn crates() -> BTreeSet<&'static str> {
    ARMS.iter().flat_map(|(_, c)| c.iter().copied()).collect()
}

/// The commands a row may come from. `--locked` is allowed: it keeps FrankenSim's own resolution and fails instead of
/// rewriting a lockfile in the read-only checkout.
pub fn expected_commands(krate: &str) -> [String; 2] {
    let base = format!("cargo +{CHANNEL} test -p {krate}");
    [base.clone(), format!("{base} --locked")]
}

/// One refusal: the §69.7 exit, a stable key and a human detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub exit: i32,
    pub key: &'static str,
    pub detail: String,
}

fn p(exit: i32, key: &'static str, detail: impl Into<String>) -> Problem {
    Problem {
        exit,
        key,
        detail: detail.into(),
    }
}

/// The exit for a set of problems: 0 when there are none; 2 if any is malformed; else 5 if an input is missing;
/// else 8.
pub fn exit_of(problems: &[Problem]) -> i32 {
    if problems.is_empty() {
        0
    } else if problems.iter().any(|q| q.exit == 2) {
        2
    } else if problems.iter().any(|q| q.exit == 5) {
        5
    } else {
        8
    }
}

pub fn is_hex40(s: &str) -> bool {
    receipt::is_hex(s, 40)
}

/// The ISA of a host triple (`aarch64-unknown-linux-gnu` → `aarch64`).
pub fn isa_of(triple: &str) -> &str {
    triple.split('-').next().unwrap_or("")
}

/// The canonical form of a record: one line of sorted-key JSON and a newline. Digests are taken over these bytes.
pub fn line(v: &Value) -> String {
    format!("{v}\n")
}

pub fn digest(v: &Value) -> String {
    receipt::blake3_hex(line(v).as_bytes())
}

// ---------------------------------------------------------------------------------------------------------------
// Run rows

/// Test counts summed over every `test result:` line of a `cargo test` log.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub passed: u64,
    pub failed: u64,
    pub ignored: u64,
    /// Test binaries that reported a result (unit tests, integration tests and doc-tests each count).
    pub test_binaries: u64,
    /// Tests whose name contains `vector` and that passed (the `core_hash_leaf` evidence).
    pub vector_tests_passed: u64,
}

fn count_before(line: &str, word: &str) -> Option<u64> {
    let i = line.find(&format!(" {word}"))?;
    line[..i].rsplit([' ', '.', ';']).next()?.parse().ok()
}

/// Parses the libtest summary lines of a `cargo test` log. A log without any (a build failure, or `cargo check`
/// output) yields zero binaries.
pub fn parse_counts(log: &str) -> Counts {
    let mut c = Counts::default();
    for raw in log.lines() {
        let l = raw.trim();
        if let Some(rest) = l.strip_prefix("test result: ") {
            c.test_binaries += 1;
            c.passed += count_before(rest, "passed").unwrap_or(0);
            c.failed += count_before(rest, "failed").unwrap_or(0);
            c.ignored += count_before(rest, "ignored").unwrap_or(0);
        } else if let Some(name) = l
            .strip_prefix("test ")
            .and_then(|r| r.strip_suffix(" ... ok"))
            && name.contains("vector")
        {
            c.vector_tests_passed += 1;
        }
    }
    c
}

/// What the script knows about one crate run.
#[derive(Clone, Debug)]
pub struct RowInput {
    pub krate: String,
    pub fs_commit: String,
    pub triple: String,
    pub command: String,
    pub exit: i64,
    pub duration_s: u64,
    pub log: String,
    pub rustc_vv: String,
    pub fs_lock: String,
}

pub fn build_row(r: &RowInput) -> Value {
    let c = parse_counts(&r.log);
    json!({
        "schema": RUN_SCHEMA,
        "bead": BEAD,
        "crate": r.krate,
        "fs_commit": r.fs_commit,
        "triple": r.triple,
        "command": r.command,
        "exit": r.exit,
        "passed": c.passed,
        "failed": c.failed,
        "ignored": c.ignored,
        "test_binaries": c.test_binaries,
        "vector_tests_passed": c.vector_tests_passed,
        "duration_s": r.duration_s,
        "log_blake3": receipt::blake3_hex(r.log.as_bytes()),
        "rustc_vv_blake3": receipt::blake3_hex(r.rustc_vv.as_bytes()),
        "fs_lock_blake3": receipt::blake3_hex(r.fs_lock.as_bytes()),
    })
}

fn row_passes(r: &Value) -> bool {
    r["exit"].as_i64() == Some(0)
        && r["failed"].as_u64() == Some(0)
        && r["test_binaries"].as_u64().is_some_and(|n| n >= 1)
}

fn hash_leaf_passes(r: &Value) -> bool {
    row_passes(r) && r["vector_tests_passed"].as_u64().is_some_and(|n| n >= 1)
}

fn check_row(r: &Value, ctx: &str) -> Vec<Problem> {
    let mut out = Vec::new();
    if r["schema"] != RUN_SCHEMA {
        out.push(p(
            2,
            "malformed",
            format!("{ctx}: schema is not {RUN_SCHEMA}"),
        ));
        return out;
    }
    let krate = r["crate"].as_str().unwrap_or("");
    if r["exit"].as_i64().is_none() {
        out.push(p(
            2,
            "malformed",
            format!("{ctx}: `exit` is not an integer"),
        ));
    }
    for k in [
        "passed",
        "failed",
        "ignored",
        "test_binaries",
        "vector_tests_passed",
    ] {
        if r[k].as_u64().is_none() {
            out.push(p(
                8,
                "not_a_test_run",
                format!(
                    "{ctx}: `{k}` is missing; a row without test counts (for example from `cargo check`) never reads as a pass"
                ),
            ));
        }
    }
    let cmd = r["command"].as_str().unwrap_or("");
    if !expected_commands(krate).iter().any(|c| c == cmd) {
        out.push(p(
            8,
            "not_a_test_run",
            format!(
                "{ctx}: command {cmd:?} is not `cargo +{CHANNEL} test -p {krate}`; `cargo check` is never qualification (§59.6)"
            ),
        ));
    }
    if r["exit"].as_i64() == Some(0) && r["test_binaries"].as_u64() == Some(0) {
        out.push(p(
            8,
            "not_a_test_run",
            format!("{ctx}: exit 0 but no test binary reported a result"),
        ));
    }
    for k in ["log_blake3", "rustc_vv_blake3", "fs_lock_blake3"] {
        if !r[k].as_str().is_some_and(|s| receipt::is_hex(s, 64)) {
            out.push(p(2, "malformed", format!("{ctx}: `{k}` is not 64 hex")));
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Job budget (§58.5 `JobBudgetDecl`, P1 ruling S1 G02-44)

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

/// The §58.5 `JobBudgetDecl` field set, plus BD-021's `mem_gb` and `wall_min`, which `forl.receipt.v1` validation
/// reads. `work` counts one unit per `cargo test` run. The script polls no cancellation probe (`poll_quota` 0, an
/// explicit zero) and never retries (`retries.max_attempts` 1).
pub fn job_budget_decl(cores: u64, mem_gb: f64, wall_min: f64, scratch_gb: f64) -> Value {
    json!({
        "cores": cores,
        "mem_gb": mem_gb,
        "wall_min": wall_min,
        "mem_bytes": (mem_gb * GIB).round() as u64,
        "wall_ns": (wall_min * 60.0e9).round() as u64,
        "work": crates().len() as u64,
        "poll_quota": 0,
        "priority": 0,
        "retries": {"max_attempts": 1},
        "scratch": {"build_ssd_bytes": (scratch_gb * GIB).round() as u64, "big_scratch_bytes": 0},
    })
}

/// Checks a declared budget: the eight `JobBudgetDecl` fields with their widths, a positive envelope, the two
/// spellings of memory and wall in agreement, and one attempt.
pub fn check_job_budget(b: &Value, at: &str) -> Vec<Problem> {
    let mut out = Vec::new();
    let positive = |k: &str| b[k].as_u64().is_some_and(|n| n > 0);
    if !(positive("cores")
        && positive("mem_bytes")
        && positive("wall_ns")
        && b["mem_gb"].as_f64().is_some_and(|m| m > 0.0)
        && b["wall_min"].as_f64().is_some_and(|w| w > 0.0))
    {
        out.push(p(
            2,
            "job_budget_undeclared",
            format!("919 job_budget_undeclared: `{at}` lacks positive cores, memory or wall"),
        ));
        return out;
    }
    let within = |k: &str, max: u64| b[k].as_u64().is_some_and(|n| n <= max);
    let attempts_ok = b["retries"]["max_attempts"]
        .as_u64()
        .is_some_and(|n| (1..=u64::from(u32::MAX)).contains(&n));
    let fields_ok = within("cores", u64::from(u16::MAX))
        && b["work"].as_u64().is_some()
        && within("poll_quota", u64::from(u32::MAX))
        && within("priority", u64::from(u8::MAX))
        && attempts_ok
        && b["scratch"]["build_ssd_bytes"].as_u64().is_some()
        && b["scratch"]["big_scratch_bytes"].as_u64().is_some();
    if !fields_ok {
        out.push(p(
            2,
            "job_budget_undeclared",
            format!(
                "919 job_budget_undeclared: `{at}` must declare every JobBudgetDecl field (cores, mem_bytes, wall_ns, work, poll_quota, priority, retries, scratch)"
            ),
        ));
        return out;
    }
    let again = job_budget_decl(
        b["cores"].as_u64().unwrap_or(0),
        b["mem_gb"].as_f64().unwrap_or(0.0),
        b["wall_min"].as_f64().unwrap_or(0.0),
        0.0,
    );
    if b["mem_bytes"] != again["mem_bytes"] || b["wall_ns"] != again["wall_ns"] {
        out.push(p(
            8,
            "job_budget_inconsistent",
            format!("`{at}`: mem_bytes or wall_ns disagrees with mem_gb or wall_min"),
        ));
    }
    if b["retries"]["max_attempts"] != 1 {
        out.push(p(
            8,
            "retries_declared",
            format!(
                "`{at}` allows retries; a test that passes only on a retry makes the receipt non-reproducible"
            ),
        ));
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Manifest

/// One checkout's facts, read from git by `xtask receipt fsleaf-checkout`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckoutFacts {
    pub commit: String,
    pub tree_clean: bool,
    pub sources_readonly: bool,
}

pub fn facts_json(f: &CheckoutFacts) -> Value {
    json!({"commit": f.commit, "tree_clean": f.tree_clean, "sources_readonly": f.sources_readonly})
}

pub fn facts_from_json(v: &Value) -> Option<CheckoutFacts> {
    Some(CheckoutFacts {
        commit: v["commit"].as_str()?.to_string(),
        tree_clean: v["tree_clean"].as_bool()?,
        sources_readonly: v["sources_readonly"].as_bool()?,
    })
}

/// What the e2e script knows about the run, beside the rows.
#[derive(Clone, Debug)]
pub struct ManifestInput {
    pub label: String,
    pub pin_prefix: Option<String>,
    pub reason: String,
    pub fs: CheckoutFacts,
    /// FrankenSim's `constellation.lock` pins, by library: the pinned head and the sibling checkout's facts.
    pub constellation: BTreeMap<String, (String, CheckoutFacts)>,
    pub triple: String,
    pub host_scope: String,
    pub host_label: String,
    pub forl_commit: String,
    pub job_budget: Value,
    pub scratch_used_bytes: u64,
    pub rows: Vec<Value>,
}

/// Arm verdicts and the failing list from rows keyed by crate. A crate with no row fails every arm it is in.
fn arm_verdicts(rows: &BTreeMap<String, Value>) -> (BTreeMap<String, String>, Vec<Value>) {
    let mut verdicts = BTreeMap::new();
    let mut failing = Vec::new();
    for (arm, _) in ARMS {
        verdicts.insert(arm.to_string(), "pass".to_string());
    }
    for c in crates() {
        let r = rows.get(c);
        let crate_ok = r.is_some_and(row_passes);
        let leaf_ok = c != "fs-blake3" || r.is_some_and(hash_leaf_passes);
        if crate_ok && leaf_ok {
            continue;
        }
        let arms: Vec<&str> = ARMS
            .iter()
            .filter(|(a, m)| m.contains(&c) && (!crate_ok || *a == "core_hash_leaf"))
            .map(|(a, _)| *a)
            .collect();
        for a in &arms {
            verdicts.insert(a.to_string(), "fail".to_string());
        }
        failing.push(json!({
            "crate": c,
            "arms": arms,
            "exit": r.map_or(Value::Null, |r| r["exit"].clone()),
            "failed": r.map_or(Value::Null, |r| r["failed"].clone()),
        }));
    }
    (verdicts, failing)
}

fn verdict_of(arms: &BTreeMap<String, String>) -> &'static str {
    if arms.values().all(|x| x == "pass") {
        "pass"
    } else {
        "fail"
    }
}

/// The per-host manifest. Rows are sorted by crate, so their input order never changes the result.
pub fn build_manifest(m: &ManifestInput) -> Value {
    let mut rows: Vec<Value> = m.rows.clone();
    rows.sort_by_key(|v| (v["crate"].as_str().unwrap_or("").to_string(), v.to_string()));
    let keyed: BTreeMap<String, Value> = rows
        .iter()
        .map(|r| (r["crate"].as_str().unwrap_or("").to_string(), r.clone()))
        .collect();
    let (verdicts, failing) = arm_verdicts(&keyed);
    let arms: BTreeMap<&str, &[&str]> = ARMS.iter().copied().collect();
    let constellation: BTreeMap<&String, Value> = m
        .constellation
        .iter()
        .map(|(lib, (pin, f))| (lib, json!({"pinned": pin, "checkout": facts_json(f)})))
        .collect();
    let verdict = verdict_of(&verdicts);
    json!({
        "schema": MANIFEST_SCHEMA,
        "bead": BEAD,
        "channel": CHANNEL,
        "candidate": {"label": m.label, "fs_commit": m.fs.commit, "pin_prefix": m.pin_prefix, "reason": m.reason},
        "checkout": facts_json(&m.fs),
        "constellation": constellation,
        "host": {"triple": m.triple, "scope": m.host_scope, "label": m.host_label},
        "forl_commit": m.forl_commit,
        "job_budget": m.job_budget,
        "scratch_used_bytes": m.scratch_used_bytes,
        "arms": arms,
        "rows": rows,
        "arm_verdicts": verdicts,
        "verdict": verdict,
        "failing": failing,
    })
}

fn check_facts(f: &Value, what: &str, want_commit: Option<&str>, out: &mut Vec<Problem>) {
    let commit = f["commit"].as_str().unwrap_or("");
    if !is_hex40(commit) {
        out.push(p(
            8,
            "revision_not_40_hex",
            format!(
                "{what}: revision {commit:?} is not the full 40-hex commit (an abbreviated pin is refused)"
            ),
        ));
    }
    if let Some(w) = want_commit
        && commit != w
    {
        out.push(p(
            8,
            "revision_mismatch",
            format!("{what}: the checkout is at {commit}, not the pinned {w}"),
        ));
    }
    if f["tree_clean"] != true {
        out.push(p(
            8,
            "tree_dirty",
            format!("{what}: the checkout is dirty, so it does not match its commit"),
        ));
    }
    if f["sources_readonly"] != true {
        out.push(p(
            8,
            "sources_writable",
            format!("{what}: the sources are writable; the run requires read-only sources"),
        ));
    }
}

/// The verifier for one manifest. Every stated verdict is recomputed from the rows.
pub fn check_manifest(v: &Value) -> Vec<Problem> {
    let mut out = Vec::new();
    if v["schema"] != MANIFEST_SCHEMA || v["bead"] != BEAD {
        out.push(p(
            2,
            "malformed",
            format!("not a {MANIFEST_SCHEMA} record of {BEAD}"),
        ));
        return out;
    }
    out.extend(check_job_budget(&v["job_budget"], "job_budget"));
    if v["channel"] != CHANNEL {
        out.push(p(
            8,
            "channel_mismatch",
            format!("channel {} is not {CHANNEL}", v["channel"]),
        ));
    }
    let commit = v["candidate"]["fs_commit"].as_str().unwrap_or("");
    if v["checkout"]["commit"].as_str() != Some(commit) {
        out.push(p(
            8,
            "revision_mismatch",
            "the candidate revision is not the revision read from the checkout",
        ));
    }
    check_facts(&v["checkout"], "FrankenSim", None, &mut out);
    if let Some(prefix) = v["candidate"]["pin_prefix"].as_str()
        && !commit.starts_with(prefix)
    {
        out.push(p(
            8,
            "revision_prefix_mismatch",
            format!("resolved commit {commit} does not start with the pinned prefix {prefix}"),
        ));
    }
    if v["candidate"]["label"].as_str().is_none_or(str::is_empty)
        || v["candidate"]["reason"].as_str().is_none_or(str::is_empty)
    {
        out.push(p(
            2,
            "malformed",
            "the candidate needs a label and a recorded reason",
        ));
    }
    match v["constellation"].as_object() {
        Some(c) => {
            for (lib, e) in c {
                let pin = e["pinned"].as_str().unwrap_or("");
                if !is_hex40(pin) {
                    out.push(p(
                        8,
                        "revision_not_40_hex",
                        format!("constellation {lib}: pinned head {pin:?} is not 40 hex"),
                    ));
                }
                check_facts(
                    &e["checkout"],
                    &format!("constellation {lib}"),
                    Some(pin),
                    &mut out,
                );
            }
        }
        None => out.push(p(2, "malformed", "`constellation` is not an object")),
    }
    if !v["forl_commit"].as_str().is_some_and(is_hex40) {
        out.push(p(2, "malformed", "`forl_commit` is not 40 hex"));
    }
    match (
        v["scratch_used_bytes"].as_u64(),
        v["job_budget"]["scratch"]["build_ssd_bytes"].as_u64(),
    ) {
        (Some(used), Some(quota)) if used > quota => out.push(p(
            8,
            "scratch_quota_exceeded",
            format!("the run wrote {used} bytes under $BUILD_SSD; its declared quota is {quota}"),
        )),
        (None, _) => out.push(p(2, "malformed", "`scratch_used_bytes` is not a count")),
        _ => {}
    }
    if v["host"]["scope"] != "native" {
        out.push(p(
            8,
            "host_not_native",
            format!("host scope {} is not native", v["host"]["scope"]),
        ));
    }
    let triple = v["host"]["triple"].as_str().unwrap_or("");
    if !ISAS.contains(&isa_of(triple)) {
        out.push(p(
            2,
            "malformed",
            format!("host triple {triple:?} is not aarch64 or x86_64"),
        ));
    }
    // The arms are exactly §59.2's split, never merged.
    let want: BTreeMap<String, Value> = ARMS
        .iter()
        .map(|(a, c)| (a.to_string(), json!(c)))
        .collect();
    match v["arms"].as_object() {
        Some(arms) => {
            if !arms.contains_key("core_hash_leaf") {
                out.push(p(
                    8,
                    "core_hash_leaf_missing",
                    "the core_hash_leaf arm (fs-blake3 and its vectors) is not reported on its own",
                ));
            }
            let got: BTreeMap<String, Value> =
                arms.iter().map(|(k, x)| (k.clone(), x.clone())).collect();
            if got != want {
                out.push(p(
                    8,
                    "arms_not_split",
                    "the arms are not §59.2's split (core_hash_leaf, direct, transitive_core, runtime_pin, dev_pins)",
                ));
            }
        }
        None => out.push(p(2, "malformed", "`arms` is not an object")),
    }
    let Some(rows) = v["rows"].as_array() else {
        out.push(p(2, "malformed", "`rows` is not an array"));
        return out;
    };
    let mut by_crate: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        let ctx = format!("row {} ({})", i + 1, r["crate"].as_str().unwrap_or("?"));
        out.extend(check_row(r, &ctx));
        if r["fs_commit"].as_str() != Some(commit) || r["triple"].as_str() != Some(triple) {
            out.push(p(
                8,
                "row_inconsistent",
                format!("{ctx}: its revision or host differs from the manifest's"),
            ));
        }
        by_crate
            .entry(r["crate"].as_str().unwrap_or("").to_string())
            .or_default()
            .push(r);
    }
    let listed = crates();
    for c in &listed {
        if !by_crate.contains_key(*c) {
            out.push(p(
                8,
                "crate_missing",
                format!(
                    "listed crate {c} has no run row (a crate absent at the revision is a Fail row, never omitted)"
                ),
            ));
        }
    }
    for (c, rs) in &by_crate {
        if !listed.contains(c.as_str()) {
            out.push(p(
                8,
                "crate_extra",
                format!("{c} is not a listed crate; no substitute crate is admitted"),
            ));
        }
        if rs.len() > 1 {
            let outcomes: BTreeSet<bool> = rs.iter().map(|r| row_passes(r)).collect();
            let key = if outcomes.len() > 1 {
                "not_reproducible"
            } else {
                "duplicate_run"
            };
            out.push(p(
                8,
                key,
                format!(
                    "{c} has {} run rows; one run per crate, ISA and candidate",
                    rs.len()
                ),
            ));
        }
    }
    for key in ["rustc_vv_blake3", "fs_lock_blake3"] {
        let vals: BTreeSet<&str> = rows.iter().filter_map(|r| r[key].as_str()).collect();
        if vals.len() > 1 {
            out.push(p(
                8,
                "row_inconsistent",
                format!("the rows disagree on `{key}`: one toolchain and one lockfile per run"),
            ));
        }
    }
    let single: BTreeMap<String, Value> = by_crate
        .iter()
        .filter(|(_, rs)| rs.len() == 1)
        .map(|(c, rs)| (c.clone(), rs[0].clone()))
        .collect();
    let (verdicts, failing) = arm_verdicts(&single);
    if v["arm_verdicts"] != json!(verdicts) {
        out.push(p(
            8,
            "verdict_mismatch",
            format!(
                "stated arm verdicts {} differ from the rows' {}",
                v["arm_verdicts"],
                json!(verdicts)
            ),
        ));
    }
    let overall = verdict_of(&verdicts);
    if v["verdict"] != overall {
        out.push(p(
            8,
            "verdict_mismatch",
            format!(
                "stated verdict {} differs from the rows' {overall}",
                v["verdict"]
            ),
        ));
    }
    if v["failing"] != json!(failing) {
        out.push(p(
            8,
            "verdict_mismatch",
            "the `failing` list differs from the rows",
        ));
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Receipt (`forl.receipt.v1`, §62.6)

/// The BD-028 input root (module docs).
pub fn input_root(manifest: &Value) -> String {
    let mut s = String::from("forl.fsleaf.input_root.v1\n");
    s.push_str(&format!(
        "fs_commit {}\n",
        manifest["candidate"]["fs_commit"].as_str().unwrap_or("")
    ));
    for (lib, e) in manifest["constellation"].as_object().into_iter().flatten() {
        s.push_str(&format!(
            "constellation {lib} {}\n",
            e["pinned"].as_str().unwrap_or("")
        ));
    }
    for c in crates() {
        s.push_str(&format!("crate {c}\n"));
    }
    receipt::blake3_hex(s.as_bytes())
}

/// The FrankenSim files every BD-028 receipt digests as inputs.
pub const FS_INPUTS: &[&str] = &[
    "Cargo.lock",
    "Cargo.toml",
    "rust-toolchain.toml",
    "constellation.lock",
];

/// What a receipt digests, beside the manifest.
#[derive(Clone, Debug)]
pub struct ReceiptInput {
    pub ts_utc: String,
    pub rustc_vv: String,
    pub cargo_v: String,
    pub verified_by: String,
    pub job_manifest_blake3: String,
    /// The [`FS_INPUTS`] files of the FrankenSim checkout, by name.
    pub fs_files: BTreeMap<String, String>,
    pub rows_blake3: String,
}

/// The host's `forl.receipt.v1` record. It binds the manifest by digest and carries the per-arm results.
pub fn build_receipt(manifest: &Value, r: &ReceiptInput) -> Result<Value, String> {
    for k in FS_INPUTS {
        if !r.fs_files.contains_key(*k) {
            return Err(format!("FrankenSim's {k} is required"));
        }
    }
    let inputs: BTreeMap<String, String> = r
        .fs_files
        .iter()
        .map(|(k, v)| (k.clone(), receipt::blake3_hex(v.as_bytes())))
        .collect();
    let mut artifacts = BTreeMap::new();
    artifacts.insert("fsleaf_manifest".to_string(), digest(manifest));
    artifacts.insert("fsleaf_runs".to_string(), r.rows_blake3.clone());
    let b = &manifest["job_budget"];
    let failing_arms: Vec<String> = manifest["arm_verdicts"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, v)| *v == "fail")
        .map(|(k, _)| k.clone())
        .collect();
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    let spec = receipt::ReceiptSpec {
        bead: BEAD.into(),
        ts_utc: r.ts_utc.clone(),
        rustc_vv: r.rustc_vv.clone(),
        cargo_v: r.cargo_v.trim_end().to_string(),
        channel: CHANNEL.into(),
        profile: "test".into(),
        source_commit: s(&manifest["candidate"]["fs_commit"]),
        job_manifest: r.job_manifest_blake3.clone(),
        cargo_lock: r.fs_files["Cargo.lock"].clone(),
        host_scope: s(&manifest["host"]["scope"]),
        host_label: s(&manifest["host"]["label"]),
        result: s(&manifest["verdict"]),
        failed_step: (!failing_arms.is_empty())
            .then(|| format!("arms: {}", failing_arms.join(", "))),
        verified_by: r.verified_by.clone(),
        cores: b["cores"].as_u64().unwrap_or(0),
        mem_gb: b["mem_gb"].as_f64().unwrap_or(0.0),
        wall_min: b["wall_min"].as_f64().unwrap_or(0.0),
        inputs,
        artifacts,
        input_root: input_root(manifest),
        notes: vec![
            format!(
                "candidate {}: {}",
                s(&manifest["candidate"]["label"]),
                s(&manifest["candidate"]["reason"])
            ),
            format!(
                "forl_commit {} (the script and verifier revision)",
                s(&manifest["forl_commit"])
            ),
            "records that the receipt exists; it is not a toolchain qualification (that is BD-281's scoped GateRunRef)"
                .into(),
        ],
    };
    let mut v = receipt::build(&spec)?;
    v["job_budget"] = b.clone();
    v["run"]["job_budget"] = b.clone();
    v["fsleaf"] = json!({
        "candidate": manifest["candidate"]["label"],
        "fs_commit": manifest["candidate"]["fs_commit"],
        "arm_verdicts": manifest["arm_verdicts"],
        "core_hash_leaf": manifest["arm_verdicts"]["core_hash_leaf"],
        "verdict": manifest["verdict"],
        "failing": manifest["failing"],
    });
    Ok(v)
}

/// The verifier for one BD-028 receipt against the manifest it names. `manifests` maps manifest digests to manifests.
pub fn check_receipt(r: &Value, manifests: &BTreeMap<String, Value>) -> Vec<Problem> {
    let mut out: Vec<Problem> = receipt::validate(r)
        .into_iter()
        .map(|m| p(8, "receipt_invalid", m))
        .collect();
    if r["bead"] != BEAD || r["profile"] != "test" || r["toolchain"]["channel"] != CHANNEL {
        out.push(p(
            8,
            "receipt_invalid",
            format!("a BD-028 receipt has bead {BEAD}, profile test and channel {CHANNEL}"),
        ));
    }
    out.extend(check_job_budget(&r["job_budget"], "job_budget"));
    for k in FS_INPUTS {
        if r["inputs"][*k].as_str().is_none() {
            out.push(p(
                8,
                "receipt_invalid",
                format!("`inputs` must digest FrankenSim's `{k}`"),
            ));
        }
    }
    let Some(md) = r["outputs"]["fsleaf_manifest"].as_str() else {
        out.push(p(
            8,
            "receipt_invalid",
            "`outputs.fsleaf_manifest` is missing",
        ));
        return out;
    };
    let Some(m) = manifests.get(md) else {
        out.push(p(
            5,
            "manifest_missing",
            format!("no supplied manifest has the digest {md} that the receipt names"),
        ));
        return out;
    };
    let rows: Vec<&Value> = m["rows"].as_array().into_iter().flatten().collect();
    let rustc_digest = r["rustc_version"]
        .as_str()
        .map(|t| receipt::blake3_hex(t.as_bytes()));
    let fs = &r["fsleaf"];
    let checks = [
        (
            r["run"]["source_commit"] == m["candidate"]["fs_commit"],
            "source commit",
        ),
        (r["target_triple"] == m["host"]["triple"], "target triple"),
        (
            rows.iter()
                .all(|row| row["fs_lock_blake3"] == r["lockfile_blake3"]),
            "lockfile digest",
        ),
        (
            rows.iter()
                .all(|row| row["rustc_vv_blake3"].as_str() == rustc_digest.as_deref()),
            "rustc -Vv digest",
        ),
        (r["run"]["result"]["status"] == m["verdict"], "verdict"),
        (r["job_budget"] == m["job_budget"], "job budget"),
        (
            r["transcript_or_input_root"].as_str() == Some(input_root(m).as_str()),
            "input root",
        ),
        (
            fs["arm_verdicts"] == m["arm_verdicts"]
                && fs["verdict"] == m["verdict"]
                && fs["failing"] == m["failing"]
                && fs["core_hash_leaf"] == m["arm_verdicts"]["core_hash_leaf"]
                && fs["fs_commit"] == m["candidate"]["fs_commit"]
                && fs["candidate"] == m["candidate"]["label"],
            "per-arm results",
        ),
    ];
    for (ok, what) in checks {
        if !ok {
            out.push(p(
                8,
                "receipt_manifest_mismatch",
                format!("the receipt's {what} differs from its manifest's"),
            ));
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Closure

fn distinct(ms: &BTreeMap<&str, &Value>, f: impl Fn(&Value) -> Value) -> usize {
    ms.values()
        .map(|m| f(m).to_string())
        .collect::<BTreeSet<_>>()
        .len()
}

/// Joins per-host manifests into the closure, one verdict per candidate.
pub fn combine(manifests: &[Value]) -> Result<Value, Vec<Problem>> {
    let mut problems = Vec::new();
    for (i, m) in manifests.iter().enumerate() {
        for q in check_manifest(m) {
            problems.push(Problem {
                detail: format!("manifest {}: {}", i + 1, q.detail),
                ..q
            });
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut by_label: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for m in manifests {
        by_label
            .entry(m["candidate"]["label"].as_str().unwrap_or("").to_string())
            .or_default()
            .push(m);
    }
    let mut seen_commits: BTreeMap<String, String> = BTreeMap::new();
    let mut candidates = Vec::new();
    for (label, ms) in &by_label {
        let commits: BTreeSet<&str> = ms
            .iter()
            .filter_map(|m| m["candidate"]["fs_commit"].as_str())
            .collect();
        if commits.len() > 1 {
            problems.push(p(
                8,
                "candidate_revision_conflict",
                format!(
                    "candidate {label} names {} revisions; a different revision is its own candidate, never merged into another's arm",
                    commits.len()
                ),
            ));
            continue;
        }
        let commit = commits.iter().next().copied().unwrap_or("").to_string();
        if let Some(other) = seen_commits.insert(commit.clone(), label.clone()) {
            problems.push(p(
                8,
                "candidate_revision_conflict",
                format!(
                    "candidates {other} and {label} are the same revision {commit}; record one candidate and note the equality"
                ),
            ));
            continue;
        }
        let mut isas: BTreeMap<&str, &Value> = BTreeMap::new();
        for m in ms {
            let isa = isa_of(m["host"]["triple"].as_str().unwrap_or(""));
            if isas.insert(isa, m).is_some() {
                problems.push(p(
                    8,
                    "duplicate_run",
                    format!("candidate {label} has two {isa} manifests"),
                ));
            }
        }
        let missing: Vec<&str> = ISAS
            .iter()
            .copied()
            .filter(|i| !isas.contains_key(i))
            .collect();
        if !missing.is_empty() {
            problems.push(p(
                8,
                "one_isa_closure",
                format!(
                    "candidate {label} lacks a manifest for {missing:?}; the closure needs native aarch64 and x86_64"
                ),
            ));
            continue;
        }
        if distinct(&isas, |m| m["rows"][0]["fs_lock_blake3"].clone()) > 1 {
            problems.push(p(
                8,
                "lockfile_mismatch",
                format!(
                    "candidate {label}: the ISAs resolved different Cargo.lock files (a non-reproducible resolution)"
                ),
            ));
            continue;
        }
        if distinct(&isas, |m| m["constellation"].clone()) > 1
            || distinct(&isas, |m| m["candidate"]["pin_prefix"].clone()) > 1
        {
            problems.push(p(
                8,
                "candidate_revision_conflict",
                format!(
                    "candidate {label}: the ISAs name different constellation heads or pinned prefixes"
                ),
            ));
            continue;
        }
        let mut arm_verdicts: BTreeMap<String, String> = BTreeMap::new();
        for (arm, _) in ARMS {
            let ok = isas.values().all(|m| m["arm_verdicts"][*arm] == "pass");
            arm_verdicts.insert(arm.to_string(), if ok { "pass" } else { "fail" }.into());
        }
        let mut failing = Vec::new();
        for (isa, m) in &isas {
            for f in m["failing"].as_array().into_iter().flatten() {
                let mut f = f.clone();
                f["isa"] = json!(isa);
                failing.push(f);
            }
        }
        let first = isas.values().next().copied().unwrap_or(&Value::Null);
        let pins: BTreeMap<String, Value> = first["constellation"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, e)| (k.clone(), e["pinned"].clone()))
            .collect();
        let digests: BTreeMap<String, String> = isas
            .iter()
            .map(|(i, m)| (i.to_string(), digest(m)))
            .collect();
        let verdict = verdict_of(&arm_verdicts);
        candidates.push(json!({
            "label": label,
            "fs_commit": commit,
            "pin_prefix": first["candidate"]["pin_prefix"],
            "reason": first["candidate"]["reason"],
            "constellation": pins,
            "fs_lock_blake3": first["rows"][0]["fs_lock_blake3"],
            "manifests": digests,
            "core_hash_leaf": arm_verdicts["core_hash_leaf"],
            "arm_verdicts": arm_verdicts,
            "verdict": verdict,
            "failing": failing,
        }));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut ms: Vec<Value> = manifests.to_vec();
    ms.sort_by_key(|m| {
        (
            m["candidate"]["label"].as_str().unwrap_or("").to_string(),
            m["host"]["triple"].as_str().unwrap_or("").to_string(),
        )
    });
    Ok(json!({
        "schema": CLOSURE_SCHEMA,
        "bead": BEAD,
        "channel": CHANNEL,
        "candidates": candidates,
        "manifests": ms,
        "note": "records that the receipt exists; it is not a toolchain qualification (that is BD-281's scoped GateRunRef)",
    }))
}

/// The verifier for a closure: it re-combines the embedded manifests and compares every stated verdict.
pub fn check_closure(v: &Value) -> Vec<Problem> {
    if v["schema"] != CLOSURE_SCHEMA || v["bead"] != BEAD {
        return vec![p(
            2,
            "malformed",
            format!("not a {CLOSURE_SCHEMA} record of {BEAD}"),
        )];
    }
    let Some(ms) = v["manifests"].as_array() else {
        return vec![p(2, "malformed", "`manifests` is not an array")];
    };
    match combine(ms) {
        Err(problems) => problems,
        Ok(again) if again["candidates"] == v["candidates"] => Vec::new(),
        Ok(_) => vec![p(
            8,
            "verdict_mismatch",
            "the stated candidate verdicts differ from the embedded manifests",
        )],
    }
}

/// Verifies a set of records of any BD-028 kind: `(record index, problem)`. Receipts are checked against the
/// manifests among `records`.
pub fn check_all(records: &[Value]) -> Vec<(usize, Problem)> {
    let manifests: BTreeMap<String, Value> = records
        .iter()
        .filter(|v| v["schema"] == MANIFEST_SCHEMA)
        .map(|v| (digest(v), v.clone()))
        .collect();
    let mut out = Vec::new();
    for (i, v) in records.iter().enumerate() {
        let problems = match v["schema"].as_str() {
            Some(MANIFEST_SCHEMA) => check_manifest(v),
            Some(CLOSURE_SCHEMA) => check_closure(v),
            Some(receipt::SCHEMA) => check_receipt(v, &manifests),
            _ => vec![p(
                2,
                "malformed",
                format!(
                    "schema is not {MANIFEST_SCHEMA}, {CLOSURE_SCHEMA} or {}",
                    receipt::SCHEMA
                ),
            )],
        };
        out.extend(problems.into_iter().map(|q| (i, q)));
    }
    out
}

/// A short summary of a record for the verifier's report.
pub fn summary(v: &Value) -> Value {
    match v["schema"].as_str() {
        Some(MANIFEST_SCHEMA) => json!({
            "kind": "manifest", "candidate": v["candidate"]["label"], "fs_commit": v["candidate"]["fs_commit"],
            "triple": v["host"]["triple"], "verdict": v["verdict"], "arm_verdicts": v["arm_verdicts"],
            "digest": digest(v),
        }),
        Some(CLOSURE_SCHEMA) => {
            let cands: Vec<Value> = v["candidates"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| {
                    json!({
                        "label": c["label"], "fs_commit": c["fs_commit"], "verdict": c["verdict"],
                        "core_hash_leaf": c["core_hash_leaf"], "arm_verdicts": c["arm_verdicts"],
                    })
                })
                .collect();
            json!({"kind": "closure", "candidates": cands, "digest": digest(v)})
        }
        Some(receipt::SCHEMA) => json!({
            "kind": "receipt", "triple": v["target_triple"], "fs_commit": v["run"]["source_commit"],
            "verdict": v["run"]["result"]["status"], "fsleaf_manifest": v["outputs"]["fsleaf_manifest"],
            "digest": digest(v),
        }),
        _ => Value::Null,
    }
}
