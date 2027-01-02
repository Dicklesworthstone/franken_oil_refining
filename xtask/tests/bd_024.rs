//! BD-024 tests: `registries/milestones.toml`, `xtask lint milestone`, the workspace-lint roster and
//! `xtask lint all --gate G-WS-01`. Run: `cargo test -p xtask --test bd_024`.
//!
//! - **Fixtures.** The workspaces under `tests/fixtures/bd_024/{milestone,gate}/` are written by `make_fixtures.py`, and
//!   `cases.json` holds each one's expected exit and findings (an exact set for the milestone cases; the rows that must
//!   fail for the gate cases). Every case reads the live `registries/crates.toml` and `registries/milestones.toml`; a
//!   planted manifest is a named edit of the live one, applied here. Each case is copied to a fresh directory under
//!   `CARGO_TARGET_TMPDIR` first, because cargo writes a `Cargo.lock` and a build directory there.
//! - **No mocks.** Every case runs the real `xtask` binary over real `cargo metadata` and, for the build cases, a real
//!   `cargo build`. The WK0 isolated build of the live workspace builds the six WK0 crates alone.
//! - **Library tests.** The roster check, the exit aggregation and the closure property drive the library directly,
//!   because they test a rule over inputs (a modified roster, a tracker status map, generated manifests) that the live
//!   repository does not contain.
//! - **Logs.** Each test prints JSON log lines (`bead`, `test`, `step`, `exit`, `detail`).

use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use xtask::cli::IMPLEMENTED;
use xtask::milestone::{self, DeclDep, Milestones, WsPkg};
use xtask::roster::{self, ROSTER, Row};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .to_path_buf()
}

fn fixtures() -> PathBuf {
    root().join("tests/fixtures/bd_024")
}

fn live(p: &str) -> PathBuf {
    root().join(p)
}

/// The tracker export: `$FORL_BD024_ISSUES` (relative to the repository root), else `.beads/issues.jsonl`. rch never
/// sends `.beads/` to a worker, so a worker run copies the export to `.forl-rch-inputs/issues.jsonl` (gitignored) and
/// points this variable there, as BD-022's e2e does.
fn issues_path() -> PathBuf {
    match std::env::var("FORL_BD024_ISSUES") {
        Ok(p) if !p.is_empty() => root().join(p),
        _ => live(".beads/issues.jsonl"),
    }
}

fn log(test: &str, step: &str, exit: Option<i32>, detail: Value) {
    println!(
        "{}",
        json!({"bead": "BD-024", "test": test, "step": step, "exit": exit, "detail": detail})
    );
}

static N: AtomicUsize = AtomicUsize::new(0);

fn work_dir(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "bd_024-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&d).expect("create work dir");
    d
}

/// The target directory shared by the two live-workspace builds, so the second one is incremental.
fn live_target() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bd_024-live-target")
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for e in std::fs::read_dir(from).expect("read fixture dir") {
        let e = e.expect("entry");
        let p = e.path();
        let dst = to.join(e.file_name());
        if p.is_dir() {
            copy_tree(&p, &dst);
        } else {
            std::fs::copy(&p, &dst).expect("copy fixture file");
        }
    }
}

fn xtask_env(args: &[&str], cwd: &Path, target: Option<&Path>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.args(args).current_dir(cwd);
    if let Some(t) = target {
        c.env("CARGO_TARGET_DIR", t);
    }
    c.output().expect("run xtask")
}

fn xtask(args: &[&str], cwd: &Path) -> Output {
    xtask_env(args, cwd, None)
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

fn jsonl(o: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).expect("every stdout line is JSON"))
        .collect()
}

fn of_kind<'a>(lines: &'a [Value], kind: &str) -> Vec<&'a Value> {
    lines.iter().filter(|v| v["kind"] == kind).collect()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

fn no_forl_ref(o: &Output) {
    let all = format!("{}{}", String::from_utf8_lossy(&o.stdout), stderr(o));
    assert!(
        !all.contains("FORL-REF"),
        "the lint prints no FORL-REF code"
    );
}

fn cases() -> Value {
    let p = fixtures().join("cases.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("read cases.json"))
        .expect("cases.json is JSON")
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

/// The live `milestones.toml` with `edits` applied; each `old` string must occur exactly once.
fn edited_milestones(edits: &[Value], into: &Path) -> PathBuf {
    let mut text =
        std::fs::read_to_string(live("registries/milestones.toml")).expect("read live milestones");
    for e in edits {
        let (old, new) = (s(&e[0]), s(&e[1]));
        assert_eq!(
            text.matches(&old).count(),
            1,
            "edit target occurs exactly once in the live milestones.toml: {old:?}"
        );
        text = text.replacen(&old, &new, 1);
    }
    let p = into.join("milestones.toml");
    std::fs::write(&p, text).expect("write edited milestones");
    p
}

fn generate_lockfile(ws: &Path) {
    let o = Command::new(cargo())
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(ws.join("Cargo.toml"))
        .output()
        .expect("run cargo generate-lockfile");
    assert!(
        o.status.success(),
        "cargo generate-lockfile: {}",
        stderr(&o)
    );
}

type Tuple = (String, String, String, String, String);

fn finding_tuples(lines: &[Value]) -> BTreeSet<Tuple> {
    of_kind(lines, "finding")
        .iter()
        .map(|f| {
            assert!(
                !s(&f["detail"]).is_empty(),
                "every finding carries a detail: {f}"
            );
            (
                s(&f["rule"]),
                s(&f["milestone"]),
                s(&f["from"]),
                s(&f["to"]),
                s(&f["feature"]),
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------------
// Milestone fixture cases
// ---------------------------------------------------------------------------------------------------------------------

fn run_milestone_case(name: &str) {
    let all = cases();
    let c = &all["milestone"][name];
    assert!(c.is_object(), "cases.json has milestone case {name}");
    let w = work_dir(name);
    let ws = w.join("ws");
    copy_tree(&fixtures().join("milestone").join(name), &ws);
    let edits = c["milestones_edits"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let ms = if edits.is_empty() {
        live("registries/milestones.toml")
    } else {
        edited_milestones(&edits, &w)
    };
    let build = c["build"].as_bool().unwrap_or(false);
    if build {
        generate_lockfile(&ws);
    }
    let reg = live("registries/crates.toml");
    let (ws_s, reg_s, ms_s) = (
        ws.display().to_string(),
        reg.display().to_string(),
        ms.display().to_string(),
    );
    let mut args: Vec<&str> = vec![
        "lint",
        "milestone",
        "--root",
        ws_s.as_str(),
        "--registry",
        reg_s.as_str(),
        "--milestones",
        ms_s.as_str(),
    ];
    if build {
        args.push("--build");
    }
    let o = xtask_env(&args, &w, Some(&w.join("target")));
    let code = o.status.code();
    let lines = jsonl(&o);
    let got = finding_tuples(&lines);
    let want: BTreeSet<Tuple> = c["findings"]
        .as_array()
        .expect("findings list")
        .iter()
        .map(|f| (s(&f[0]), s(&f[1]), s(&f[2]), s(&f[3]), s(&f[4])))
        .collect();
    log(
        name,
        "lint milestone",
        code,
        json!({"kind": c["kind"], "findings": got.iter().map(|t| json!([t.0, t.1, t.2, t.3, t.4])).collect::<Vec<_>>(),
               "stderr": stderr(&o)}),
    );
    assert_eq!(
        code,
        c["exit"].as_i64().map(|x| x as i32),
        "{name}: exit; stderr: {}",
        stderr(&o)
    );
    assert_eq!(got, want, "{name}: the exact finding set");
    let summary = of_kind(&lines, "summary");
    assert_eq!(summary.len(), 1, "{name}: one summary line");
    assert_eq!(summary[0]["exit"], c["exit"], "{name}: summary exit");
    assert_eq!(
        summary[0]["findings"].as_u64(),
        Some(want.len() as u64),
        "{name}: summary count"
    );
    no_forl_ref(&o);
    if build {
        let b = of_kind(&lines, "wk0_build");
        assert_eq!(b.len(), 1, "{name}: one wk0_build receipt");
        assert!(
            s(&b[0]["command"]).starts_with("cargo build --locked -p "),
            "{name}: the receipt names the build command"
        );
        if c["exit"] == 0 {
            assert_eq!(b[0]["exit"], 0, "{name}: the WK0 build passed");
            let built: BTreeSet<String> = b[0]["forl_crates_built"]
                .as_array()
                .unwrap()
                .iter()
                .map(s)
                .collect();
            let wk0: BTreeSet<String> = [
                "forl-types",
                "forl-registry",
                "forl-runtime",
                "forl-store",
                "forl-src",
                "xtask",
            ]
            .map(String::from)
            .into();
            assert_eq!(built, wk0, "{name}: exactly the WK0 crates were compiled");
        }
    }
}

macro_rules! milestone_cases {
    ($($name:ident),* $(,)?) => {
        const MILESTONE_CASES: &[&str] = &[$(stringify!($name)),*];
        mod milestone_case {
            $(#[test] fn $name() { super::run_milestone_case(stringify!($name)); })*
        }
    };
}

milestone_cases!(
    matdb_assay_without_feature_planted,
    matdb_assay_with_feature_honest,
    matdb_assay_default_planted,
    warrantd_m5_adapter_planted_etrm_file,
    warrantd_m5_adapter_planted_nomination_file,
    warrantd_m5_adapter_planted_lims_req,
    warrantd_m5_adapter_planted_cmms_req,
    warrantd_m5_feature_honest,
    vv_m1_in_m0_planted,
    vv_m1_default_planted,
    vv_implied_m1_planted,
    vv_m0_honest,
    registry_crosscheck_planted,
    m2_public_requests_pilot_feature_planted,
    m2_branches_honest,
    m2_public_manifest_planted,
    m5_market_regional_missing_planted,
    m5_market_regional_honest,
    wk0_isolated_build_stub_honest,
    wk0_edge_to_m0_planted,
    member_unknown_planted,
);

// ---------------------------------------------------------------------------------------------------------------------
// G-WS-01 fixture cases (`xtask lint all --gate G-WS-01`)
// ---------------------------------------------------------------------------------------------------------------------

fn ids(v: &Value) -> BTreeSet<String> {
    v.as_array()
        .map(|a| a.iter().map(s).collect())
        .unwrap_or_default()
}

fn run_gate_case(name: &str) {
    let all = cases();
    let c = &all["gate"][name];
    assert!(c.is_object(), "cases.json has gate case {name}");
    let w = work_dir(name);
    let ws = gate_ws(name, c, &w);
    let (ws_s, issues) = (
        ws.display().to_string(),
        issues_path().display().to_string(),
    );
    run_gate_case_with(name, c, &w, &ws_s, &issues);
}

/// The stub workspace of gate case `name` under `w`: its fixture tree, the live registries (crates.toml with the
/// case's edits) and a generated lockfile.
fn gate_ws(name: &str, c: &Value, w: &Path) -> PathBuf {
    let ws = w.join("ws");
    copy_tree(&fixtures().join("gate").join(name), &ws);
    std::fs::create_dir_all(ws.join("registries")).unwrap();
    for f in [
        "registries/milestones.toml",
        "registries/deps_allowlist.toml",
        "deny.toml",
    ] {
        std::fs::copy(live(f), ws.join(f)).expect("copy a live registry");
    }
    if c["crates_toml"] == "directory" {
        std::fs::create_dir_all(ws.join("registries/crates.toml")).unwrap();
    } else {
        // The live registry, with the case's edits applied; each `old` string must occur exactly once.
        let mut text = std::fs::read_to_string(live("registries/crates.toml")).unwrap();
        for e in c["crates_toml_edits"].as_array().into_iter().flatten() {
            let (old, new) = (s(&e[0]), s(&e[1]));
            assert_eq!(
                text.matches(&old).count(),
                1,
                "{name}: edit target occurs exactly once in the live crates.toml: {old:?}"
            );
            text = text.replacen(&old, &new, 1);
        }
        std::fs::write(ws.join("registries/crates.toml"), text).unwrap();
    }
    generate_lockfile(&ws);
    // Ensure stub crates carry a valid L-9 CONTRACT.md charter so G-WS-01's check-scope runs cleanly.
    if let Ok(entries) = std::fs::read_dir(ws.join("crates")) {
        for e in entries.flatten() {
            let p = e.path();
            let contract = p.join("CONTRACT.md");
            if p.is_dir() && p.join("Cargo.toml").is_file() && !contract.exists() {
                std::fs::write(
                    &contract,
                    "# stub contract\n\n```charter\nfamilies = [{ name = \"core\", paths = [\"src/**/*.rs\"] }]\n```\n",
                )
                .unwrap();
            }
        }
    }
    ws
}

fn run_gate_case_with(name: &str, c: &Value, w: &Path, ws_s: &str, issues: &str) {
    let o = xtask_env(
        &[
            "lint", "all", "--gate", "G-WS-01", "--root", ws_s, "--issues", issues,
        ],
        w,
        Some(&w.join("target")),
    );
    let code = o.status.code();
    let lines = jsonl(&o);
    let summary = of_kind(&lines, "summary");
    assert_eq!(
        summary.len(),
        1,
        "{name}: one summary line; stderr {}",
        stderr(&o)
    );
    let (failed, errors) = (ids(&summary[0]["failed"]), ids(&summary[0]["errors"]));
    log(
        name,
        "lint all --gate G-WS-01",
        code,
        json!({"kind": c["kind"], "failed": failed, "errors": errors, "stderr": stderr(&o)}),
    );
    assert_eq!(
        code,
        c["exit"].as_i64().map(|x| x as i32),
        "{name}: exit; stderr: {}",
        stderr(&o)
    );
    assert_eq!(summary[0]["exit"], c["exit"], "{name}: summary exit");
    let (want_fail, want_err) = (ids(&c["fail_rows"]), ids(&c["error_rows"]));
    if c["kind"] == "honest" {
        assert!(
            failed.is_empty() && errors.is_empty(),
            "{name}: the honest stub fails no row: failed {failed:?}, errors {errors:?}"
        );
    }
    assert_eq!(
        failed, want_fail,
        "{name}: exactly the planted defect's rows fail"
    );
    assert_eq!(
        errors, want_err,
        "{name}: exactly these rows report an input error"
    );
    // Rule 2: a row whose owner is not closed is never a pass.
    for r in of_kind(&lines, "row") {
        if r["verdict"] == "pass" {
            assert_eq!(
                r["owner_status"], "closed",
                "{name}: only a closed owner passes: {r}"
            );
        }
        if r["verdict"] == "fail" || r["verdict"] == "error" {
            assert!(
                !s(&r["why"]).is_empty(),
                "{name}: a failing row says why: {r}"
            );
        }
    }
    let gr = of_kind(&lines, "gate_run_ref");
    assert_eq!(gr.len(), 1, "{name}: one GateRunRef");
    match c["exit"].as_i64() {
        Some(0) => assert_gate_verdict(&lines, gr[0], name),
        Some(8) => assert_eq!(gr[0]["verdict"], "fail", "{name}: GateRunRef verdict"),
        _ => assert_eq!(gr[0]["verdict"], "error", "{name}: GateRunRef verdict"),
    }
}

/// The G-WS-01 verdict of a clean (exit 0) run. The registered predicate is "every §60.5 lint online at the
/// milestone (each from its owner bead's close)". An online row whose owner is open holds the verdict at `pending`.
/// A row that is not online (its phase has not started, or its owner has not landed the command) is not due: it is
/// listed in `not_due_rows` and does not hold the verdict. Without a registered predicate digest there is no pass.
fn assert_gate_verdict(lines: &[Value], g: &Value, name: &str) {
    let rows = of_kind(lines, "row");
    let online_pending: Vec<String> = rows
        .iter()
        .filter(|r| r["online"] == true && r["verdict"] == "pending")
        .map(|r| s(&r["id"]))
        .collect();
    let not_due: Vec<String> = rows
        .iter()
        .filter(|r| r["online"] == false)
        .map(|r| s(&r["id"]))
        .collect();
    let ids = |v: &Value| -> Vec<String> { v.as_array().unwrap().iter().map(s).collect() };
    assert_eq!(
        ids(&g["pending_rows"]),
        online_pending,
        "{name}: pending_rows are the online rows still pending"
    );
    assert_eq!(
        ids(&g["not_due_rows"]),
        not_due,
        "{name}: not_due_rows are the rows not online"
    );
    let any_online = rows.iter().any(|r| r["online"] == true);
    let want = if online_pending.is_empty() && any_online && !g["predicate_digest"].is_null() {
        "pass"
    } else {
        "pending"
    };
    assert_eq!(g["verdict"], want, "{name}: GateRunRef verdict");
}

/// A copy of the tracker export with the named beads' statuses replaced; every named bead must be in the export.
fn tracker_with(w: &Path, tag: &str, set: &[(&str, &str)]) -> PathBuf {
    let text = std::fs::read_to_string(issues_path()).unwrap();
    let mut seen = BTreeSet::new();
    let mut out = String::new();
    for l in text.lines().filter(|l| !l.trim().is_empty()) {
        let mut v: Value = serde_json::from_str(l).unwrap();
        let code = v["title"]
            .as_str()
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        if let Some((_, st)) = set.iter().find(|(b, _)| *b == code) {
            v["status"] = json!(st);
            seen.insert(code);
        }
        out.push_str(&v.to_string());
        out.push('\n');
    }
    assert_eq!(
        seen.len(),
        set.len(),
        "every named bead is in the tracker export"
    );
    let p = w.join(format!("issues-{tag}.jsonl"));
    std::fs::write(&p, out).unwrap();
    p
}

/// G-WS-01 at WK0 passes once every owner of an online row is closed, while the later-phase lints are not due yet;
/// one open online owner holds it at pending. The honest stub with the registered gates.toml, and two trackers that
/// differ only in BD-025's status.
#[test]
fn gate_verdict_follows_online_owners() {
    let name = "gate_honest_stub";
    let all = cases();
    let c = &all["gate"][name];
    let w = work_dir("gate_verdict_online_owners");
    let ws = gate_ws(name, c, &w);
    std::fs::copy(
        live("registries/gates.toml"),
        ws.join("registries/gates.toml"),
    )
    .unwrap();
    let ws_s = ws.display().to_string();
    let owners = [
        ("BD-021", "closed"),
        ("BD-023", "closed"),
        ("BD-024", "closed"),
        ("BD-025", "closed"),
        ("BD-027", "closed"),
    ];
    let closed = tracker_with(&w, "all-closed", &owners);
    let mut one_open = owners;
    one_open[3] = ("BD-025", "open");
    let open = tracker_with(&w, "bd025-open", &one_open);
    let runs: [(&str, &PathBuf, &str, Vec<&str>); 2] = [
        ("all-closed", &closed, "pass", vec![]),
        ("bd025-open", &open, "pending", vec!["L-5", "L-10"]),
    ];
    for (tag, issues, want, want_pending) in runs {
        let issues_s = issues.display().to_string();
        let o = xtask_env(
            &[
                "lint", "all", "--gate", "G-WS-01", "--root", &ws_s, "--issues", &issues_s,
            ],
            &w,
            Some(&w.join("target")),
        );
        let lines = jsonl(&o);
        assert_eq!(o.status.code(), Some(0), "{tag}: stderr {}", stderr(&o));
        let gr = of_kind(&lines, "gate_run_ref");
        assert_eq!(gr.len(), 1, "{tag}: one GateRunRef");
        let g = gr[0];
        log(
            "gate_verdict_follows_online_owners",
            tag,
            o.status.code(),
            json!({"verdict": g["verdict"], "pending_rows": g["pending_rows"], "not_due_rows": g["not_due_rows"]}),
        );
        assert!(
            !g["predicate_digest"].is_null(),
            "{tag}: the registered digest"
        );
        assert_eq!(g["verdict"], want, "{tag}: GateRunRef verdict");
        let pending: Vec<String> = g["pending_rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(s)
            .collect();
        assert_eq!(pending, want_pending, "{tag}: pending_rows");
        let not_due: BTreeSet<String> = g["not_due_rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(s)
            .collect();
        for id in ["L-3", "L-6", "L-7", "L-8"] {
            assert!(
                not_due.contains(id),
                "{tag}: {id}, a later-phase lint, is not due at WK0: {not_due:?}"
            );
        }
        assert_gate_verdict(&lines, g, tag);
    }
    // A later lint whose owner closes early joins the gate at once and runs (P3R-R1 ruling 5): with BD-042 closed at
    // WK0, L-3 (`check-caps`, phase M0) is online and ran, and it is not parked in not_due_rows. A pass would then rest
    // on its run, never on its absence.
    let mut early = owners.to_vec();
    early.push(("BD-042", "closed"));
    let issues_s = tracker_with(&w, "bd042-closed", &early)
        .display()
        .to_string();
    let o = xtask_env(
        &[
            "lint", "all", "--gate", "G-WS-01", "--root", &ws_s, "--issues", &issues_s,
        ],
        &w,
        Some(&w.join("target")),
    );
    let lines = jsonl(&o);
    let rows = of_kind(&lines, "row");
    let l3 = rows.iter().find(|r| r["id"] == "L-3").expect("an L-3 row");
    log(
        "gate_verdict_follows_online_owners",
        "bd042-closed",
        o.status.code(),
        json!({"l3": l3, "stderr": stderr(&o)}),
    );
    assert_eq!(l3["implemented"], true, "check-caps exists in this binary");
    assert_eq!(l3["online"], true, "BD-042 closed: L-3 joins before M0");
    assert_eq!(l3["ran"], true, "an online row runs");
    let gr = of_kind(&lines, "gate_run_ref");
    assert_eq!(gr.len(), 1, "bd042-closed: one GateRunRef");
    let not_due: Vec<String> = gr[0]["not_due_rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(s)
        .collect();
    assert!(
        !not_due.contains(&"L-3".to_string()),
        "a landed lint is never parked as not due: {not_due:?}"
    );
    match o.status.code() {
        Some(0) => assert_gate_verdict(&lines, gr[0], "bd042-closed"),
        _ => assert_ne!(
            gr[0]["verdict"], "pass",
            "a failing or erroring landed lint never passes the gate"
        ),
    }
}

macro_rules! gate_cases {
    ($($name:ident),* $(,)?) => {
        const GATE_CASES: &[&str] = &[$(stringify!($name)),*];
        mod gate_case {
            $(#[test] fn $name() { super::run_gate_case(stringify!($name)); })*
        }
    };
}

gate_cases!(
    gate_honest_stub,
    gate_l5_banned_crate_planted,
    gate_l10_two_asupersync_planted,
    gate_l2_s0_fs_call_planted,
    gate_edge_not_in_table_planted,
    gate_l11_no_forbid_planted,
    gate_m0_m1_edge_planted,
    gate_k_to_e_edge_planted,
    gate_same_layer_cycle_planted,
    gate_unreadable_crates_toml,
);

#[test]
fn every_case_has_a_test() {
    let all = cases();
    for (family, listed) in [("milestone", MILESTONE_CASES), ("gate", GATE_CASES)] {
        let in_json: BTreeSet<String> = all[family].as_object().unwrap().keys().cloned().collect();
        let tested: BTreeSet<String> = listed.iter().map(|x| x.to_string()).collect();
        assert_eq!(
            in_json, tested,
            "{family}: cases.json and the test list agree"
        );
        for dir in std::fs::read_dir(fixtures().join(family)).unwrap() {
            let n = dir.unwrap().file_name().to_string_lossy().to_string();
            assert!(in_json.contains(&n), "{family}/{n} has a case row");
        }
    }
    let planted = all["milestone"]
        .as_object()
        .unwrap()
        .values()
        .filter(|c| c["kind"] == "planted")
        .count();
    let honest = all["milestone"]
        .as_object()
        .unwrap()
        .values()
        .filter(|c| c["kind"] == "honest")
        .count();
    log(
        "every_case_has_a_test",
        "count",
        None,
        json!({"planted": planted, "honest": honest}),
    );
    assert!(planted >= 10 && honest >= 6);
}

// ---------------------------------------------------------------------------------------------------------------------
// The live workspace
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn live_workspace_closure_is_clean() {
    let r = root();
    let o = xtask(
        &["lint", "milestone", "--root", &r.display().to_string()],
        &r,
    );
    let lines = jsonl(&o);
    log(
        "live_workspace_closure_is_clean",
        "lint milestone",
        o.status.code(),
        json!({"stderr": stderr(&o)}),
    );
    assert_eq!(o.status.code(), Some(0), "stderr: {}", stderr(&o));
    assert!(of_kind(&lines, "finding").is_empty());
    let summary = of_kind(&lines, "summary");
    let per: BTreeMap<String, u64> = summary[0]["milestones"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| (s(&m["milestone"]), m["closure_crates"].as_u64().unwrap()))
        .collect();
    // §60.4: 6, +16, +34, +5 (each branch), +6, +3, +5, +0 = 75.
    let want: BTreeMap<String, u64> = [
        ("WK0", 6),
        ("M0", 22),
        ("M1", 56),
        ("M2-PILOT", 61),
        ("M2-PUBLIC", 61),
        ("M3", 67),
        ("M4", 70),
        ("M5", 75),
        ("M6", 75),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(per, want, "closure sizes follow §60.4");
    no_forl_ref(&o);
}

#[test]
fn wk0_isolated_build_honest() {
    let r = root();
    let o = xtask_env(
        &[
            "lint",
            "milestone",
            "--root",
            &r.display().to_string(),
            "--build",
        ],
        &r,
        Some(&live_target()),
    );
    let lines = jsonl(&o);
    let b = of_kind(&lines, "wk0_build");
    log(
        "wk0_isolated_build_honest",
        "lint milestone --build",
        o.status.code(),
        json!({"receipt": b.first(), "stderr": stderr(&o)}),
    );
    assert_eq!(o.status.code(), Some(0), "stderr: {}", stderr(&o));
    assert_eq!(b.len(), 1);
    assert_eq!(b[0]["exit"], 0);
    let wk0: BTreeSet<String> = [
        "forl-registry",
        "forl-runtime",
        "forl-src",
        "forl-store",
        "forl-types",
        "xtask",
    ]
    .map(String::from)
    .into();
    assert_eq!(
        ids(&b[0]["forl_crates_built"]),
        wk0,
        "the WK0 build compiles exactly the six WK0 crates, and no M0/M1 crate of the workspace"
    );
    assert!(ids(&b[0]["absent"]).is_empty(), "every WK0 crate exists");
    assert_eq!(s(&b[0]["cargo_lock_blake3"]).len(), 64);
}

#[test]
fn g_ws_01_online_set_wk0() {
    let r = root();
    let w = work_dir("g_ws_01_live");
    let refp = w.join("gate_run_ref.json");
    let o = xtask_env(
        &[
            "lint",
            "all",
            "--gate",
            "G-WS-01",
            "--root",
            &r.display().to_string(),
            "--ref-out",
            &refp.display().to_string(),
            "--issues",
            &issues_path().display().to_string(),
        ],
        &r,
        Some(&live_target()),
    );
    let lines = jsonl(&o);
    let summary = of_kind(&lines, "summary");
    log(
        "g_ws_01_online_set_wk0",
        "lint all --gate G-WS-01",
        o.status.code(),
        json!({"summary": summary.first(), "stderr": stderr(&o)}),
    );
    assert_eq!(o.status.code(), Some(0), "stderr: {}", stderr(&o));
    let want: Vec<&str> = vec![
        "L-1",
        "L-2",
        "L-4",
        "L-5",
        "L-9",
        "L-10",
        "L-11 unsafe",
        "milestone",
    ];
    let online: Vec<String> = summary[0]["online"]
        .as_array()
        .unwrap()
        .iter()
        .map(s)
        .collect();
    // A later lint whose owner has already closed, and whose command exists, joins at once (P3R-R1 ruling 5).
    let want: Vec<String> = of_kind(&lines, "row")
        .iter()
        .filter(|r| {
            want.contains(&s(&r["id"]).as_str())
                || (r["implemented"] == true
                    && r["phase_started"] == false
                    && r["owner_status"] == "closed")
        })
        .map(|r| s(&r["id"]))
        .collect();
    assert_eq!(online, want, "at WK0 G-WS-01 runs exactly these rows");
    for row in of_kind(&lines, "row") {
        if row["verdict"] == "pass" {
            assert_eq!(
                row["owner_status"], "closed",
                "only a closed owner passes: {row}"
            );
        }
        assert_ne!(row["verdict"], "fail");
        assert_ne!(row["verdict"], "error");
    }
    // BD-025 (L-5, L-10) is not closed, so its rows read pending.
    for row in of_kind(&lines, "row")
        .iter()
        .filter(|r| r["id"] == "L-5" || r["id"] == "L-10")
    {
        if row["owner_status"] != "closed" {
            assert_eq!(row["verdict"], "pending", "{row}");
            assert_eq!(
                row["ran"], true,
                "an online row runs even while its owner is open"
            );
        }
    }
    let gr = of_kind(&lines, "gate_run_ref");
    assert_eq!(gr.len(), 1);
    let g = gr[0];
    assert_eq!(g["gate"], "G-WS-01");
    assert!(g["arm"].is_null(), "G-WS-01 carries arm: None");
    let cfg_online: Vec<String> = g["configuration"]["online"]
        .as_array()
        .unwrap()
        .iter()
        .map(s)
        .collect();
    assert_eq!(
        cfg_online, want,
        "the configuration names the online lint ids"
    );
    assert_eq!(
        s(&g["configuration"]["roster_digest"]),
        roster::roster_digest(ROSTER)
    );
    assert_eq!(s(&g["configuration"]["digest"]).len(), 64);
    assert_eq!(s(&g["scope"]["source_digest"]).len(), 64);
    let mut receipts: Vec<Value> = Vec::new();
    for i in g["inputs"].as_array().unwrap() {
        receipts.extend(i["receipts"].as_array().cloned().unwrap_or_default());
    }
    assert_eq!(
        receipts.len(),
        1,
        "the WK0 isolated-build receipt is an input"
    );
    assert_eq!(receipts[0]["exit"], 0);
    if !live("registries/gates.toml").exists() {
        assert!(
            g["predicate_digest"].is_null(),
            "with no registries/gates.toml the predicate digest is pending, never fabricated"
        );
        assert_eq!(g["verdict"], "pending");
    } else {
        // The register's own stored digest, read here rather than recomputed by the code under test.
        let reg: toml::Table = std::fs::read_to_string(live("registries/gates.toml"))
            .unwrap()
            .parse()
            .unwrap();
        let row = reg["gate"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["id"].as_str() == Some("G-WS-01"))
            .expect("registries/gates.toml has a G-WS-01 row");
        assert_eq!(
            s(&g["predicate_digest"]),
            row["predicate_digest"].as_str().unwrap(),
            "the GateRunRef carries the registered G-WS-01 predicate digest"
        );
    }
    assert_gate_verdict(&lines, g, "g_ws_01_online_set_wk0");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(&refp).unwrap()).unwrap();
    assert_eq!(&file, g, "--ref-out writes the same GateRunRef");
    no_forl_ref(&o);
}

#[test]
fn milestone_input_errors() {
    let r = root();
    let w = work_dir("input_errors");
    let rs = r.display().to_string();
    // Malformed: an ordinal off §70.2 rule 1.
    let bad = edited_milestones(&[json!(["ordinal = 7", "ordinal = 8"])], &w);
    let o = xtask(
        &[
            "lint",
            "milestone",
            "--root",
            &rs,
            "--milestones",
            &bad.display().to_string(),
        ],
        &r,
    );
    log(
        "milestone_input_errors",
        "malformed",
        o.status.code(),
        json!({"stderr": stderr(&o)}),
    );
    assert_eq!(o.status.code(), Some(2));
    // Unreadable: no such file.
    let missing = w.join("absent.toml").display().to_string();
    let o = xtask(
        &["lint", "milestone", "--root", &rs, "--milestones", &missing],
        &r,
    );
    log(
        "milestone_input_errors",
        "unreadable",
        o.status.code(),
        json!({"stderr": stderr(&o)}),
    );
    assert_eq!(o.status.code(), Some(5));
    // Unreadable registry: crates.toml is a directory.
    let o = xtask(
        &[
            "lint",
            "milestone",
            "--root",
            &rs,
            "--registry",
            &w.display().to_string(),
        ],
        &r,
    );
    assert_eq!(o.status.code(), Some(5));
}

// ---------------------------------------------------------------------------------------------------------------------
// The roster
// ---------------------------------------------------------------------------------------------------------------------

fn live_status() -> BTreeMap<String, String> {
    roster::owner_status(&issues_path()).expect("read the tracker export")
}

fn rules(fs: &[roster::RosterFinding]) -> BTreeSet<(String, String)> {
    fs.iter().map(|f| (f.rule.clone(), f.id.clone())).collect()
}

#[test]
fn lint_roster_one_owner() {
    let status = live_status();
    let honest = roster::roster_findings(ROSTER, &status, IMPLEMENTED);
    log(
        "lint_roster_one_owner",
        "honest",
        None,
        json!({"findings": honest.len()}),
    );
    assert!(honest.is_empty(), "the live roster is clean: {honest:?}");
    // Every §60.5 id has a row, and each id has one owner.
    for id in roster::SEC_60_5 {
        assert!(
            ROSTER
                .iter()
                .any(|r| r.id == id || r.id.starts_with(&format!("{id} "))),
            "{id}"
        );
    }
    // Planted: a second owner for L-5.
    let mut dup: Vec<Row> = ROSTER.to_vec();
    let mut second = ROSTER.iter().find(|r| r.id == "L-5").unwrap().clone();
    second.owner = "BD-039";
    dup.push(second);
    let f = roster::roster_findings(&dup, &status, IMPLEMENTED);
    log(
        "lint_roster_one_owner",
        "duplicate L-5",
        None,
        json!({"findings": f.len()}),
    );
    assert_eq!(
        rules(&f),
        BTreeSet::from([("roster/duplicate-id".to_string(), "L-5".to_string())])
    );
    // Planted: L-9 removed.
    let without: Vec<Row> = ROSTER.iter().filter(|r| r.id != "L-9").cloned().collect();
    let f = roster::roster_findings(&without, &status, IMPLEMENTED);
    assert_eq!(
        rules(&f),
        BTreeSet::from([("roster/missing-60-5-id".to_string(), "L-9".to_string())])
    );
}

#[test]
fn lint_roster_owner_closed_without_command() {
    let mut status = live_status();
    // The premise is set here, not read from the tracker: BD-025 has since closed for real.
    status.insert("BD-025".into(), "open".into());
    let no_check_deps: Vec<(&[&str], &str)> = IMPLEMENTED
        .iter()
        .filter(|(a, _)| *a != ["check-deps"])
        .copied()
        .collect();
    // BD-025 open: no finding, and the rows are pending (see g_ws_01_online_set_wk0 for the run).
    let open = roster::roster_findings(ROSTER, &status, &no_check_deps);
    assert!(
        open.is_empty(),
        "an open owner with an absent command is pending, not a finding: {open:?}"
    );
    // BD-025 closed and check-deps absent: L-5 and L-10 are findings.
    status.insert("BD-025".into(), "closed".into());
    let f = roster::roster_findings(ROSTER, &status, &no_check_deps);
    log(
        "lint_roster_owner_closed_without_command",
        "closed",
        None,
        json!({"findings": f.len()}),
    );
    assert_eq!(
        rules(&f),
        BTreeSet::from([
            (
                "roster/owner-closed-command-absent".to_string(),
                "L-10".to_string()
            ),
            (
                "roster/owner-closed-command-absent".to_string(),
                "L-5".to_string()
            ),
        ])
    );
    // BD-025 closed with check-deps present: clean.
    assert!(roster::roster_findings(ROSTER, &status, IMPLEMENTED).is_empty());
    // BD-176.1 closed with lint lifts present: clean too.
    status.insert("BD-176.1".into(), "closed".into());
    assert!(roster::roster_findings(ROSTER, &status, IMPLEMENTED).is_empty());
    // An unnamed command (`None` argv) can never be present: its owner closing is a finding.
    status.insert("BD-043".into(), "closed".into());
    let f = roster::roster_findings(ROSTER, &status, IMPLEMENTED);
    assert_eq!(
        rules(&f),
        BTreeSet::from([(
            "roster/owner-closed-command-absent".to_string(),
            "L-4 §56.1".to_string()
        )])
    );
}

#[test]
fn roster_exceptions_named() {
    let owners: BTreeSet<&str> = ROSTER
        .iter()
        .filter(|r| r.exit.starts_with("exception"))
        .map(|r| r.owner)
        .collect();
    assert_eq!(
        owners,
        roster::EXCEPTION_OWNERS
            .into_iter()
            .collect::<BTreeSet<_>>()
    );
    let mut planted: Vec<Row> = ROSTER.to_vec();
    planted.iter_mut().find(|r| r.id == "L-1").unwrap().exit = "exception: 777";
    let f = roster::roster_findings(&planted, &live_status(), IMPLEMENTED);
    assert_eq!(
        rules(&f),
        BTreeSet::from([("roster/exception-misplaced".to_string(), "L-1".to_string())])
    );
    // Planted: BD-039's L-11 admission row loses its 901 relay; BD-039 still owns a row, but none records the code.
    let mut planted: Vec<Row> = ROSTER.to_vec();
    planted
        .iter_mut()
        .find(|r| r.id == "L-11 admission")
        .unwrap()
        .exit = "§69.7";
    let f = roster::roster_findings(&planted, &live_status(), IMPLEMENTED);
    assert_eq!(
        rules(&f),
        BTreeSet::from([(
            "roster/exception-unrecorded".to_string(),
            "BD-039".to_string()
        )])
    );
}

#[test]
fn lint_list_prints_the_roster() {
    let r = root();
    let o = xtask(
        &[
            "lint",
            "--list",
            "--root",
            &r.display().to_string(),
            "--issues",
            &issues_path().display().to_string(),
        ],
        &r,
    );
    log(
        "lint_list_prints_the_roster",
        "lint --list",
        o.status.code(),
        json!({"stderr": stderr(&o)}),
    );
    assert_eq!(o.status.code(), Some(0), "stderr: {}", stderr(&o));
    let v: Value = serde_json::from_slice(&o.stdout).expect("one JSON object");
    assert_eq!(v["rows"].as_array().unwrap().len(), ROSTER.len());
    assert!(v["findings"].as_array().unwrap().is_empty());
    let mut seen = BTreeSet::new();
    for row in v["rows"].as_array().unwrap() {
        assert!(seen.insert(s(&row["id"])), "one row per lint id");
        assert!(s(&row["owner"]).starts_with("BD-"));
        assert!(row["owner_status"].is_string());
    }
}

#[test]
fn implemented_commands_dispatch() {
    let w = work_dir("dispatch");
    let nowhere = w.join("no-such-root").display().to_string();
    for (argv, id) in IMPLEMENTED {
        let mut args: Vec<&str> = argv.to_vec();
        args.extend(["--root", nowhere.as_str()]);
        let o = xtask(&args, &w);
        assert!(
            !stderr(&o).contains("unknown command"),
            "{id}: `xtask {}` is dispatched",
            argv.join(" ")
        );
    }
    let present: BTreeSet<&[&str]> = IMPLEMENTED.iter().map(|(a, _)| *a).collect();
    for r in ROSTER {
        let Some(a) = r.argv else { continue };
        if present.contains(&a) {
            continue;
        }
        let o = xtask(a, &w);
        assert!(
            stderr(&o).contains("unknown command"),
            "{}: `xtask {}` is not in this binary, so the row cannot be online",
            r.id,
            a.join(" ")
        );
    }
}

#[test]
fn lint_all_exit_aggregation() {
    // Rule 4: 5, then 2, then 6, then 8, else 0; an exit outside §69.7 is never a pass.
    for (exits, want) in [
        (vec![8, 5], 5),
        (vec![8], 8),
        (vec![0, 0], 0),
        (vec![2, 6], 2),
        (vec![6, 8, 0], 6),
        (vec![0, 101], 2),
        (vec![0, -1], 2),
        (vec![0, 7], 2),
    ] {
        assert_eq!(roster::aggregate(&exits), want, "{exits:?}");
    }
}

#[test]
fn gate_ref_stale_predicate_digest_planted() {
    // A test-local gates.toml row: BD-086 owns the real registry and its canonical predicate text. The check under
    // test is that a GateRunRef's digest must equal the registered row's `predicate_digest`.
    let current = "Workspace lints: every §60.5 lint online at the milestone (each from its owner bead's close), \
                   including L-1's down-only edges, declared same-layer edges, feature-gated late edges and §60.3 deps \
                   edges; `arm: None`";
    let stale =
        "Workspace lints (down-only edges, declared same-layer edges, feature-gated late edges)";
    let b3 = |t: &str| blake3::hash(t.as_bytes()).to_hex().to_string();
    let w = work_dir("gate_ref");
    let gates = w.join("gates.toml");
    std::fs::write(
        &gates,
        format!(
            "[[gate]]\nid = \"G-WS-01\"\nphase = \"WK0\"\nkind = \"I\"\npredicate_text = {}\npredicate_digest = \"{}\"\n",
            serde_json::to_string(current).unwrap(),
            b3(current)
        ),
    )
    .unwrap();
    let check = |digest: &str, gates: &Path| {
        let p = w.join(format!("ref-{}.json", &digest[..8]));
        std::fs::write(
            &p,
            json!({"gate": "G-WS-01", "predicate_digest": digest}).to_string(),
        )
        .unwrap();
        xtask(
            &[
                "lint",
                "gate-ref",
                &p.display().to_string(),
                "--gates",
                &gates.display().to_string(),
            ],
            &w,
        )
    };
    let o = check(&b3(stale), &gates);
    log(
        "gate_ref_stale_predicate_digest_planted",
        "stale",
        o.status.code(),
        json!({"stderr": stderr(&o)}),
    );
    assert_eq!(o.status.code(), Some(8), "the pre-E3 digest is rejected");
    let o = check(&b3(current), &gates);
    assert_eq!(
        o.status.code(),
        Some(0),
        "the registered digest is accepted: {}",
        stderr(&o)
    );
    let o = check(&b3(current), &w.join("absent-gates.toml"));
    assert_eq!(o.status.code(), Some(5), "no registry, no check");
}

// ---------------------------------------------------------------------------------------------------------------------
// Property: closure over generated manifests
// ---------------------------------------------------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn dep(name: &str, optional: bool) -> DeclDep {
    DeclDep {
        name: name.to_string(),
        key: name.to_string(),
        kind: "normal".into(),
        optional,
        features: Vec::new(),
        default_features: true,
    }
}

fn pkg(name: &str, deps: &[(&str, bool)]) -> WsPkg {
    WsPkg {
        name: name.to_string(),
        deps: deps.iter().map(|(d, optional)| dep(d, *optional)).collect(),
        features: BTreeMap::new(),
        asked: Vec::new(),
    }
}

fn ordinal_of(ms: &Milestones, krate: &str) -> u32 {
    ms.milestones
        .iter()
        .filter(|m| m.creates.iter().any(|c| c == krate))
        .map(|m| m.ordinal)
        .min()
        .unwrap()
}

#[test]
fn property_closure_edges() {
    let ms =
        milestone::parse(&std::fs::read_to_string(live("registries/milestones.toml")).unwrap())
            .unwrap();
    let reg = xtask::deps_lint::parse_registry(
        &std::fs::read_to_string(live("registries/crates.toml")).unwrap(),
    )
    .unwrap();
    let mut rng = Rng(0x00B0_0240);
    let (mut planted, mut gated) = (0, 0);
    for round in 0..400 {
        let m = &ms.milestones[rng.below(ms.milestones.len())];
        let closure: Vec<String> = ms.crates_upto(&m.id).into_iter().collect();
        // Up to 8 members drawn from the closure, with random edges among them.
        let k = 1 + rng.below(8.min(closure.len()));
        let mut members: Vec<String> = (0..k)
            .map(|_| closure[rng.below(closure.len())].clone())
            .collect();
        members.sort();
        members.dedup();
        let mut pkgs: Vec<WsPkg> = Vec::new();
        for a in &members {
            let deps: Vec<(&str, bool)> = members
                .iter()
                .filter(|b| *b != a && rng.below(3) == 0)
                .map(|b| (b.as_str(), false))
                .collect();
            pkgs.push(pkg(a, &deps));
        }
        let at_m = |fs: &[milestone::Finding]| fs.iter().filter(|f| f.milestone == m.id).count();
        let honest = milestone::check_closure(&ms, &reg, &pkgs);
        assert_eq!(
            at_m(&honest),
            0,
            "round {round}: edges inside {}'s closure pass at {}",
            m.id,
            m.id
        );
        // Edges that never point to a later crate pass at every milestone.
        let down: Vec<WsPkg> = pkgs
            .iter()
            .map(|p| {
                let mut q = p.clone();
                q.deps
                    .retain(|d| ordinal_of(&ms, &d.name) <= ordinal_of(&ms, &p.name));
                q
            })
            .collect();
        assert!(
            milestone::check_closure(&ms, &reg, &down).is_empty(),
            "round {round}: downward edges pass"
        );
        // One unconditional edge to a crate created after m always fails at m.
        let later: Vec<String> = ms
            .all_crates()
            .into_iter()
            .filter(|c| ordinal_of(&ms, c) > m.ordinal)
            .collect();
        if later.is_empty() {
            continue;
        }
        let to = later[rng.below(later.len())].clone();
        let from = members[rng.below(members.len())].clone();
        let mut with = down.clone();
        with.iter_mut()
            .find(|p| p.name == from)
            .unwrap()
            .deps
            .push(dep(&to, false));
        with.push(pkg(&to, &[]));
        let f = milestone::check_closure(&ms, &reg, &with);
        assert!(
            f.iter().any(|x| x.rule == "milestone/closure-edge"
                && x.milestone == m.id
                && x.from == from
                && x.to == to),
            "round {round}: {from} -> {to} fails at {}",
            m.id
        );
        planted += 1;
        // The same edge optional, with no feature turning it on, passes at m.
        let mut opt = with.clone();
        if let Some(d) = opt
            .iter_mut()
            .find(|p| p.name == from)
            .unwrap()
            .deps
            .iter_mut()
            .find(|d| d.name == to)
        {
            d.optional = true;
        }
        let f = milestone::check_closure(&ms, &reg, &opt);
        assert!(
            !f.iter()
                .any(|x| x.milestone == m.id && x.from == from && x.to == to),
            "round {round}: an optional edge with no enabled feature is not in the closure"
        );
        gated += 1;
    }
    log(
        "property_closure_edges",
        "rounds",
        None,
        json!({"planted": planted, "gated": gated}),
    );
    assert!(planted > 200);
}
