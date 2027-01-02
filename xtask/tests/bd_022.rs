//! BD-022 tests: the close-reason policy and `xtask lint close-reasons`. Run: `cargo test -p xtask --test bd_022`.
//!
//! - **Fixtures.** `tests/fixtures/bd_022/make_fixtures.py` writes them; `cases.json` holds each case's expected exit,
//!   findings (rule key and subcase), diagnostics and gate-bearing rows.
//!   - Each case directory holds a `br`-style export (`issues.jsonl`) and the files of one or two commits (`tree/`,
//!     `later/`). The test builds a real git repository from them in a fresh directory under `CARGO_TARGET_TMPDIR`
//!     and lints it at the case's bead (`--bead`), so a case's blockers are context, not subjects.
//!   - The committed tree is never modified.
//! - **No mocks.** Every case runs the real `xtask` binary over a real git repository.
//! - **Property tests.** They drive the library's reason check over generated reasons, and the binary over permuted
//!   exports.
//! - **The RGR rule.** `shared_rules_with_rgr` holds the lint to `rgr_08_rule.json`: the plan's §64.5 G-VV-RGR-08
//!   row and §60.9 601 row, with verdicts that Python's `re` computed over the plan's own regex. It plays the part of
//!   BD-325.2's RGR lane until that lane exists.
//! - **Logs.** Each test prints JSON log lines (`bead`, `test`, `step`, `exit`, `detail`), so a failure can be
//!   diagnosed from the output alone.

#[path = "support/scratch.rs"]
mod scratch;

use scratch::Scratch;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use xtask::close_lint::{self, Policy, RULE_KEYS};
use xtask::receipt::blake3_hex;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .to_path_buf()
}

fn fixtures() -> PathBuf {
    root().join("tests/fixtures/bd_022")
}

fn log(test: &str, step: &str, exit: Option<i32>, detail: Value) {
    println!(
        "{}",
        json!({"bead": "BD-022", "test": test, "step": step, "exit": exit, "detail": detail})
    );
}

/// Numbers the exports that a test writes.
static N: AtomicUsize = AtomicUsize::new(0);

/// A repository in a folder of its own, which goes with it.
struct Repo {
    _folder: Scratch,
    repo: PathBuf,
}

impl Repo {
    fn new(tag: &str) -> Self {
        let folder = Scratch::in_target(&format!("bd_022-{tag}"));
        let repo = folder.join("repo");
        Self {
            _folder: folder,
            repo,
        }
    }
}

impl std::ops::Deref for Repo {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.repo
    }
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for e in std::fs::read_dir(from).expect("read fixture dir") {
        let e = e.expect("entry");
        let dst = to.join(e.file_name());
        if e.file_type().expect("file type").is_dir() {
            copy_tree(&e.path(), &dst);
        } else {
            let bytes = std::fs::read(e.path()).expect("read fixture file");
            std::fs::write(&dst, bytes).expect("write fixture file");
        }
    }
}

/// Run git in `dir` with a fixed identity and date, isolated from the user's and system's git configuration.
fn git(dir: &Path, args: &[&str], date: &str) {
    let out = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=BD-022 fixture",
            "-c",
            "user.email=fixture@invalid",
        ])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .env("GIT_AUTHOR_DATE", date)
        .env("GIT_COMMITTER_DATE", date)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[derive(Debug, Clone)]
struct Case {
    name: String,
    dir: PathBuf,
    kind: String,
    bead: String,
    expect_exit: i32,
    findings: Vec<(String, String)>,
    diagnostics: Vec<String>,
    gate_bearing: usize,
    later: bool,
}

fn cases() -> Vec<Case> {
    let text = std::fs::read_to_string(fixtures().join("cases.json")).expect("read cases.json");
    let v: Value = serde_json::from_str(&text).expect("cases.json is JSON");
    let s = |c: &Value, k: &str| c[k].as_str().expect("string field").to_string();
    v["cases"]
        .as_array()
        .expect("cases array")
        .iter()
        .map(|c| Case {
            name: s(c, "case"),
            dir: fixtures().join(s(c, "dir")),
            kind: s(c, "kind"),
            bead: s(c, "bead"),
            expect_exit: i32::try_from(c["expect_exit"].as_i64().expect("exit"))
                .expect("small exit"),
            findings: c["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .map(|f| {
                    (
                        f[0].as_str().expect("rule").into(),
                        f[1].as_str().expect("subcase").into(),
                    )
                })
                .collect(),
            diagnostics: c["diagnostics"]
                .as_array()
                .expect("diagnostics")
                .iter()
                .map(|d| d.as_str().expect("diagnostic key").to_string())
                .collect(),
            gate_bearing: usize::try_from(c["gate_bearing"].as_u64().expect("count"))
                .expect("small"),
            later: c["later"].as_bool().expect("later flag"),
        })
        .collect()
}

fn case(name: &str) -> Case {
    cases()
        .into_iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("no fixture case {name} in cases.json"))
}

/// The case's repository: its `tree/` committed, then its `later/` committed on top.
fn build_repo(c: &Case) -> Repo {
    let repo = Repo::new(&c.name);
    copy_tree(&c.dir.join("tree"), &repo);
    git(&repo, &["init", "-q", "-b", "main"], "2026-06-30T12:00:00Z");
    git(&repo, &["add", "-A"], "2026-06-30T12:00:00Z");
    git(
        &repo,
        &["commit", "-q", "-m", "fixture: tree"],
        "2026-06-30T12:00:00Z",
    );
    if c.later {
        copy_tree(&c.dir.join("later"), &repo);
        // Clear the index stat cache before re-adding so same-size/same-mtime fixture overwrites
        // (e.g., macOS APFS fast commits or preserved mtimes) always re-hash from disk.
        git(
            &repo,
            &["rm", "-r", "--cached", "-q", "."],
            "2026-07-01T08:59:00Z",
        );
        git(&repo, &["add", "-A"], "2026-07-01T08:59:00Z");
        git(
            &repo,
            &["commit", "-q", "-m", "fixture: later"],
            "2026-07-01T08:59:00Z",
        );
    }
    repo
}

struct Run {
    exit: i32,
    lines: Vec<Value>,
    stdout: String,
    stderr: String,
}

impl Run {
    fn kind(&self, k: &str) -> Vec<&Value> {
        self.lines.iter().filter(|l| l["kind"] == k).collect()
    }

    fn findings(&self) -> Vec<(String, String)> {
        let mut f: Vec<(String, String)> = self
            .kind("finding")
            .iter()
            .map(|l| {
                (
                    l["rule"].as_str().unwrap_or("?").into(),
                    l["subcase"].as_str().unwrap_or("?").into(),
                )
            })
            .collect();
        f.sort();
        f
    }

    fn diagnostics(&self) -> Vec<String> {
        let mut d: Vec<String> = self
            .kind("diagnostic")
            .iter()
            .map(|l| l["key"].as_str().unwrap_or("?").to_string())
            .collect();
        d.sort();
        d
    }

    /// The report without the header's input digests (which name the input files' bytes).
    fn verdict_lines(&self) -> Vec<Value> {
        let mut out = self.lines.clone();
        if let Some(h) = out.first_mut().and_then(Value::as_object_mut) {
            h.remove("inputs");
        }
        out
    }
}

/// Run `xtask lint close-reasons` over `repo` with the given export, policy and re-verification rows.
fn lint(repo: &Path, issues: &Path, policy: &Path, reverify: &Path, bead: Option<&str>) -> Run {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
    cmd.args(["lint", "close-reasons", "--root"])
        .arg(repo)
        .arg("--issues")
        .arg(issues)
        .arg("--policy")
        .arg(policy)
        .arg("--reverify")
        .arg(reverify)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE");
    if let Some(b) = bead {
        cmd.args(["--bead", b]);
    }
    let out = cmd.output().expect("run xtask");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let lines = stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            serde_json::from_str(l).unwrap_or_else(|e| panic!("report line is not JSON ({e}): {l}"))
        })
        .collect();
    Run {
        exit: out.status.code().unwrap_or(-1),
        lines,
        stdout,
        stderr: String::from_utf8_lossy(&out.stderr).into(),
    }
}

fn run_case_with(c: &Case, repo: &Path, issues: &Path) -> Run {
    lint(
        repo,
        issues,
        &fixtures().join("policy.toml"),
        &c.dir.join("reverify.jsonl"),
        Some(&c.bead),
    )
}

/// Build the case's repository, lint it, and hold the report to cases.json.
fn check_case(name: &str) -> Run {
    let c = case(name);
    let repo = build_repo(&c);
    let r = run_case_with(&c, &repo, &c.dir.join("issues.jsonl"));
    assert_report(name, &c, &r);
    r
}

fn assert_report(test: &str, c: &Case, r: &Run) {
    log(
        test,
        &c.name,
        Some(r.exit),
        json!({"kind": c.kind, "bead": c.bead, "findings": r.findings(), "diagnostics": r.diagnostics(),
            "stderr": r.stderr.lines().take(8).collect::<Vec<_>>()}),
    );
    let mut want = c.findings.clone();
    want.sort();
    assert_eq!(
        r.exit, c.expect_exit,
        "{}: exit; stderr: {}",
        c.name, r.stderr
    );
    assert_eq!(r.findings(), want, "{}: findings", c.name);
    let mut diags = c.diagnostics.clone();
    diags.sort();
    assert_eq!(r.diagnostics(), diags, "{}: diagnostics", c.name);
    assert_eq!(
        r.kind("gate_bearing_close").len(),
        c.gate_bearing,
        "{}: gate-bearing rows",
        c.name
    );
    // the report's frame: a header first, a summary last, one close row for the case's bead
    let header = r.lines.first().expect("a header line");
    assert_eq!(header["kind"], "header");
    assert_eq!(header["schema"], close_lint::SCHEMA);
    assert_eq!(header["only_bead"], c.bead.as_str());
    let summary = r.lines.last().expect("a summary line");
    assert_eq!(summary["kind"], "summary");
    assert_eq!(summary["exit"], r.exit);
    let closes = r.kind("close");
    assert_eq!(closes.len(), 1, "{}: one close row", c.name);
    let rule_findings = r
        .kind("finding")
        .iter()
        .filter(|f| f["bead"] != "-")
        .count();
    assert_eq!(
        closes[0]["verdict"],
        if rule_findings == 0 { "pass" } else { "fail" },
        "{}: close verdict",
        c.name
    );
    // every finding is diagnosable from the log alone: bead, issue, close commit, rule, offending field
    for f in r.kind("finding") {
        for k in [
            "bead",
            "issue",
            "close_commit",
            "rule",
            "subcase",
            "field",
            "detail",
        ] {
            assert!(
                f[k].as_str().is_some_and(|s| !s.is_empty()),
                "{}: finding lacks {k}: {f}",
                c.name
            );
        }
        assert!(
            RULE_KEYS.contains(&f["rule"].as_str().unwrap_or("?")),
            "{}: unknown rule key in {f}",
            c.name
        );
        assert!(
            f["bead"] == c.bead.as_str() || f["rule"] == "ledger_chain_broken",
            "{}: finding names {f}",
            c.name
        );
    }
    assert!(
        !r.stdout.contains("FORL-REF") && !r.stderr.contains("FORL-REF"),
        "{}: a FORL-REF code was printed",
        c.name
    );
}

fn policy_at(path: &Path) -> Policy {
    close_lint::parse_policy(&std::fs::read_to_string(path).expect("read policy"))
        .expect("policy parses")
}

fn live_policy() -> Policy {
    policy_at(&root().join("registries/close_policy.toml"))
}

/// Rewrite the case's bead's close reason in its export, written to a work file.
fn with_reason(c: &Case, reason: &str, dir: &Path) -> PathBuf {
    let text = std::fs::read_to_string(c.dir.join("issues.jsonl")).expect("read export");
    let mut out = String::new();
    for l in text.lines() {
        let mut v: Value = serde_json::from_str(l).expect("export line");
        if v["external_ref"] == c.bead.as_str() {
            v["close_reason"] = json!(reason);
        }
        out.push_str(&v.to_string());
        out.push('\n');
    }
    let p = dir.join(format!("issues-{}.jsonl", N.fetch_add(1, Ordering::SeqCst)));
    std::fs::write(&p, out).expect("write export");
    p
}

// ---------------------------------------------------------------------------------------------------------------------
// One test per fixture case (the names are the bead's test plan). `every_case_has_a_test` holds this list to cases.json.
// ---------------------------------------------------------------------------------------------------------------------

macro_rules! case_tests {
    ($($name:ident),* $(,)?) => {
        const CASE_TESTS: &[&str] = &[$(stringify!($name)),*];
        $( #[test] fn $name() { check_case(stringify!($name)); } )*
    };
}

case_tests!(
    honest_close,
    close_then_blocker_reopened_honest,
    archive_route_honest,
    human_route_honest,
    refusal_specified_honest,
    pre_lint_close_reverified,
    gate_bearing_close_listed_apart,
    override_target_honest,
    not_triggered_conditional_honest,
    short_reason_planted,
    no_prefix_planted,
    missing_evidence_path_planted,
    missing_test_name_planted,
    missing_digest_planted,
    digest_from_other_command_planted,
    stale_digest_planted,
    test_target_missing_planted,
    default_target_missing_planted,
    open_blocker_planted,
    open_close_then_blocker_closed_planted,
    close_receipt_mismatch_planted,
    archive_route_unverified_planted,
    refusal_as_capability_planted,
    pre_lint_close_digest_drift_planted,
    not_triggered_unconditional_planted,
    person_named_planted,
    other_bead_path_planted,
    human_route_unverified_planted,
    ledger_chain_broken_planted,
    check_not_passing_planted,
    test_not_passing_planted,
    pre_lint_unregistered_planted,
    receipt_after_close_planted,
    evidence_unresolved_planted,
    pre_lint_unverified_planted,
    crate_not_owner_planted,
);

/// The planted bulk close "done", and its variants: each fails `generic_reason`.
#[test]
fn generic_done_planted() {
    let c = case("generic_done_planted");
    check_case(&c.name);
    let repo = build_repo(&c);
    let dir = repo.parent().expect("work dir").to_path_buf();
    for reason in [
        "Fixed.",
        "works",
        "implemented",
        "It is done.",
        "  DONE!!  ",
        "fixed, done and works",
    ] {
        let r = run_case_with(&c, &repo, &with_reason(&c, reason, &dir));
        log(
            "generic_done_planted",
            reason,
            Some(r.exit),
            json!({"findings": r.findings()}),
        );
        assert_eq!(r.exit, 8, "{reason:?}");
        assert_eq!(
            r.findings(),
            vec![("generic_reason".to_string(), "generic_word".to_string())],
            "{reason:?}"
        );
    }
}

/// No receipt, or a cited receipt digest that is not the receipt's: both are `close_receipt_missing` (fail-closed).
#[test]
fn close_receipt_missing_planted() {
    check_case("close_receipt_missing_planted");
    check_case("close_receipt_mismatch_planted");
}

#[test]
fn every_case_has_a_test() {
    let named: BTreeSet<&str> = CASE_TESTS
        .iter()
        .copied()
        .chain(["generic_done_planted", "close_receipt_missing_planted"])
        .collect();
    let all = cases();
    let fixtures: BTreeSet<&str> = all.iter().map(|c| c.name.as_str()).collect();
    log(
        "every_case_has_a_test",
        "compare",
        None,
        json!({"fixtures": fixtures.len(), "tests": named.len()}),
    );
    assert_eq!(
        named, fixtures,
        "a fixture case without a test, or a test without a fixture case"
    );
}

/// Each rule key is planted at least once, each planted case raises a finding, and no honest case does.
#[test]
fn every_rule_key_is_planted() {
    let all = cases();
    let planted: BTreeSet<&str> = all
        .iter()
        .filter(|c| c.kind == "planted")
        .flat_map(|c| c.findings.iter().map(|f| f.0.as_str()))
        .collect();
    let missing: Vec<&&str> = RULE_KEYS
        .iter()
        .filter(|k| !planted.contains(**k))
        .collect();
    log(
        "every_rule_key_is_planted",
        "coverage",
        None,
        json!({"rule_keys": RULE_KEYS.len(), "missing": missing}),
    );
    assert!(
        missing.is_empty(),
        "rule keys with no planted case: {missing:?}"
    );
    for c in &all {
        match c.kind.as_str() {
            "planted" => assert!(
                !c.findings.is_empty() && c.expect_exit == 8,
                "{}: a planted case must fail",
                c.name
            ),
            "honest" => assert!(
                c.findings.is_empty() && c.expect_exit == 0,
                "{}: an honest case must pass",
                c.name
            ),
            k => panic!("{}: unknown kind {k}", c.name),
        }
        for (rule, _) in &c.findings {
            assert!(
                RULE_KEYS.contains(&rule.as_str()),
                "{}: {rule} is not a rule key",
                c.name
            );
        }
    }
}

/// The fixture policy's reason and evidence rules are the live policy's (make_fixtures.py copies them).
#[test]
fn fixture_policy_shares_live_rules() {
    let (live, fx) = (live_policy(), policy_at(&fixtures().join("policy.toml")));
    log(
        "fixture_policy_shares_live_rules",
        "compare",
        None,
        json!({"live_epoch": live.epoch, "fixture_epoch": fx.epoch}),
    );
    assert_eq!(
        (
            &live.min_chars,
            &live.reference_regex,
            &live.prefixes,
            &live.generic,
            &live.filler
        ),
        (
            &fx.min_chars,
            &fx.reference_regex,
            &fx.prefixes,
            &fx.generic,
            &fx.filler
        ),
        "the [reason] tables differ: rerun tests/fixtures/bd_022/make_fixtures.py"
    );
    assert_eq!(
        (
            &live.receipt_file,
            &live.receipt_schema,
            &live.ledger,
            &live.test_header,
            &live.crate_dirs,
            &live.roles
        ),
        (
            &fx.receipt_file,
            &fx.receipt_schema,
            &fx.ledger,
            &fx.test_header,
            &fx.crate_dirs,
            &fx.roles
        ),
        "the [evidence] tables differ: rerun tests/fixtures/bd_022/make_fixtures.py"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Exits (§69.7): 8 a finding, 5 unreadable, 2 malformed, 6 ambiguous, 0 clean; never a FORL-REF code.
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn exit_codes_69_7() {
    let honest = case("honest_close");
    let repo = build_repo(&honest);
    let w = repo.parent().expect("work dir").to_path_buf();
    let policy = fixtures().join("policy.toml");
    let reverify = w.join("no-reverify.jsonl");
    let issues = honest.dir.join("issues.jsonl");
    let mut runs: Vec<(&str, i32, Run)> = Vec::new();

    runs.push((
        "clean",
        0,
        lint(&repo, &issues, &policy, &reverify, Some(&honest.bead)),
    ));
    let done = with_reason(&honest, "done", &w);
    runs.push((
        "finding",
        8,
        lint(&repo, &done, &policy, &reverify, Some(&honest.bead)),
    ));
    runs.push((
        "unreadable_export",
        5,
        lint(&repo, &w.join("absent.jsonl"), &policy, &reverify, None),
    ));
    runs.push((
        "unreadable_policy",
        5,
        lint(&repo, &issues, &w.join("absent.toml"), &reverify, None),
    ));
    let bad = w.join("malformed.jsonl");
    std::fs::write(
        &bad,
        "{\"id\": \"fx-1\", \"status\": \"closed\"}\nnot json\n",
    )
    .expect("write");
    runs.push((
        "malformed_export",
        2,
        lint(&repo, &bad, &policy, &reverify, None),
    ));
    let no_id = w.join("no-id.jsonl");
    std::fs::write(&no_id, "{\"status\": \"closed\"}\n").expect("write");
    runs.push((
        "export_row_without_id",
        2,
        lint(&repo, &no_id, &policy, &reverify, None),
    ));
    let bad_policy = w.join("malformed.toml");
    std::fs::write(&bad_policy, "schema = \"forl.close_policy.v0\"\n").expect("write");
    runs.push((
        "malformed_policy",
        2,
        lint(&repo, &issues, &bad_policy, &reverify, None),
    ));
    let bad_rows = w.join("malformed-reverify.jsonl");
    std::fs::write(
        &bad_rows,
        "{\"schema\": \"another.schema.v1\", \"bead\": \"BD-906\"}\n",
    )
    .expect("write");
    runs.push((
        "malformed_reverify",
        2,
        lint(&repo, &issues, &policy, &bad_rows, None),
    ));
    // ambiguous: one bead ref on two closed issues; one issue id with two different rows
    let text = std::fs::read_to_string(&issues).expect("read export");
    let first = text.lines().next().expect("a row");
    let mut twin: Value = serde_json::from_str(first).expect("row");
    twin["id"] = json!("fx-bd901-twin");
    let amb = w.join("ambiguous.jsonl");
    std::fs::write(&amb, format!("{text}{twin}\n")).expect("write");
    runs.push((
        "ambiguous_bead",
        6,
        lint(&repo, &amb, &policy, &reverify, None),
    ));
    let mut changed: Value = serde_json::from_str(first).expect("row");
    changed["title"] = json!("the same id with another title");
    let amb2 = w.join("ambiguous-id.jsonl");
    std::fs::write(&amb2, format!("{text}{changed}\n")).expect("write");
    runs.push((
        "ambiguous_id",
        6,
        lint(&repo, &amb2, &policy, &reverify, None),
    ));
    // an exact duplicate row is the same issue, not an ambiguity
    let dup = w.join("duplicate.jsonl");
    std::fs::write(&dup, format!("{text}{first}\n")).expect("write");
    runs.push((
        "exact_duplicate_row",
        0,
        lint(&repo, &dup, &policy, &reverify, Some(&honest.bead)),
    ));

    for (name, want, r) in &runs {
        log(
            "exit_codes_69_7",
            name,
            Some(r.exit),
            json!({"want": want, "stderr": r.stderr.lines().next()}),
        );
        assert_eq!(r.exit, *want, "{name}: stderr {}", r.stderr);
        assert!(
            !r.stdout.contains("FORL-REF") && !r.stderr.contains("FORL-REF"),
            "{name}: a FORL-REF code"
        );
        if *want == 0 || *want == 8 {
            assert_eq!(
                r.lines.last().expect("summary")["exit"],
                *want,
                "{name}: summary exit"
            );
        } else {
            assert!(r.stdout.is_empty(), "{name}: no report on a refused run");
            assert!(
                r.stderr.contains("lint close-reasons"),
                "{name}: the refusal names the lint"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The RGR rule (§64.5 G-VV-RGR-08 close-reason arm; 601 close_reason_malformed, BD-325.2)
// ---------------------------------------------------------------------------------------------------------------------

fn rgr_rule() -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(fixtures().join("rgr_08_rule.json")).expect("read"),
    )
    .expect("JSON")
}

/// (reason, recorded verdict) pairs: every post-epoch fixture reason, then the edge reasons.
fn recorded_forms(rule: &Value) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    for k in ["fixture_reasons", "edge_reasons"] {
        for r in rule[k].as_array().expect("reasons") {
            out.push((
                r["reason"].as_str().expect("reason").into(),
                r["form"].as_str().map(str::to_string),
            ));
        }
    }
    out
}

fn disagreements(policy: &Policy, rule: &Value) -> Vec<String> {
    recorded_forms(rule)
        .into_iter()
        .filter(|(reason, want)| {
            close_lint::reason_form(policy, reason).map(str::to_string) != *want
        })
        .map(|(reason, want)| {
            format!(
                "{reason:?}: lint {:?}, rule {want:?}",
                close_lint::reason_form(policy, &reason)
            )
        })
        .collect()
}

#[test]
fn shared_rules_with_rgr() {
    let rule = rgr_rule();
    let live = live_policy();
    // the recorded rows are what make_fixtures.py quoted from the plan
    for k in ["g_vv_rgr_08", "rgr_601", "bd_022_acceptance"] {
        let src = &rule["sources"][k];
        let row = src["row"].as_str().expect("row text");
        assert_eq!(
            blake3_hex(row.as_bytes()),
            src["blake3"].as_str().expect("digest"),
            "{k}: row digest"
        );
    }
    assert!(
        rule["sources"]["g_vv_rgr_08"]["row"]
            .as_str()
            .is_some_and(|r| r.contains("≥ 20 characters"))
    );
    assert!(
        rule["sources"]["rgr_601"]["row"]
            .as_str()
            .is_some_and(|r| r.contains("601 green_without_live_evidence"))
    );
    // the live policy states the plan's predicate
    assert_eq!(
        live.min_chars as u64,
        rule["min_chars"].as_u64().expect("min_chars")
    );
    assert_eq!(
        live.reference_regex,
        rule["reference_regex"].as_str().expect("regex")
    );
    let generic: Vec<String> =
        serde_json::from_value(rule["generic_words"].clone()).expect("words");
    assert_eq!(live.generic, generic);
    let filler: Vec<String> =
        serde_json::from_value(rule["filler_words_from_policy"].clone()).expect("words");
    assert_eq!(
        live.filler, filler,
        "the filler list changed: rerun make_fixtures.py"
    );
    // the lint's reason verdict agrees with the recorded rule on every fixture and edge reason
    let d = disagreements(&live, &rule);
    log(
        "shared_rules_with_rgr",
        "reason_form",
        None,
        json!({"reasons": recorded_forms(&rule).len(), "disagree": d}),
    );
    assert!(
        d.is_empty(),
        "the lint and the recorded §64.5 rule disagree: {d:#?}"
    );
    // the 601 verdict (form plus the evidence triple) agrees with the binary's findings on every fixture close
    for r in rule["fixture_reasons"].as_array().expect("fixture reasons") {
        let c = case(r["case"].as_str().expect("case"));
        let rgr_rules: BTreeSet<&str> = c
            .findings
            .iter()
            .map(|f| f.0.as_str())
            .filter(|k| ["generic_reason", "evidence_missing"].contains(k))
            .collect();
        let lint_verdict = if rgr_rules.is_empty() { "pass" } else { "fail" };
        assert_eq!(
            lint_verdict,
            r["rgr_601"].as_str().expect("verdict"),
            "{}: 601 verdict",
            c.name
        );
    }
    // a planted drift in the lint's table is caught
    let mut drifts: Vec<(&str, Policy)> = Vec::new();
    let mut p = live.clone();
    p.min_chars = 19;
    drifts.push(("min_chars 19", p));
    let mut p = live.clone();
    p.generic.retain(|w| w != "works");
    drifts.push(("generic without works", p));
    let mut p = live.clone();
    p.prefixes.retain(|w| w != "ci");
    drifts.push(("prefixes without ci", p));
    let mut p = live.clone();
    p.filler.push("tested".into());
    drifts.push(("filler with tested", p));
    let mut p = live.clone();
    p.filler.retain(|w| w != "it");
    drifts.push(("filler without it", p));
    for (name, p) in &drifts {
        let d = disagreements(p, &rule);
        log(
            "shared_rules_with_rgr",
            name,
            None,
            json!({"disagreements": d.len()}),
        );
        assert!(!d.is_empty(), "the planted drift {name} went unnoticed");
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Properties
// ---------------------------------------------------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).expect("fits")
    }

    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }
}

/// A reason drawn from the generic deny list (and filler), with random case, spacing and punctuation.
fn generic_reason(rng: &mut Rng, p: &Policy) -> String {
    let seps = [" ", "  ", "\t", ", ", "! ", ". ", "... ", "\n", " - ", "; "];
    let marks = ["", ".", "!", "!!", "?", "...", "\"", "'", "(", ")", "*"];
    let mut words = vec![p.generic[rng.below(p.generic.len())].clone()];
    for _ in 0..rng.below(5) {
        let w = if rng.below(2) == 0 {
            rng.pick(&p.generic)
        } else {
            rng.pick(&p.filler)
        };
        words.insert(rng.below(words.len() + 1), w.clone());
    }
    let cased: Vec<String> = words
        .iter()
        .map(|w| {
            w.chars()
                .map(|c| {
                    if rng.below(3) == 0 {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    }
                })
                .collect()
        })
        .collect();
    let mut s = rng.pick(&marks).to_string();
    for (i, w) in cased.iter().enumerate() {
        if i > 0 {
            s.push_str(rng.pick(&seps));
        }
        s.push_str(w);
    }
    s.push_str(rng.pick(&marks));
    s
}

#[test]
fn property_generic_reasons_always_fail() {
    let p = live_policy();
    let mut rng = Rng(0x0BD0_2200_C105_E5ED);
    let reasons: Vec<String> = (0..2000).map(|_| generic_reason(&mut rng, &p)).collect();
    for r in &reasons {
        assert_eq!(
            close_lint::reason_form(&p, r),
            Some("generic_word"),
            "{r:?}"
        );
    }
    // and through the binary, on a sample
    let c = case("generic_done_planted");
    let repo = build_repo(&c);
    let dir = repo.parent().expect("work dir").to_path_buf();
    for r in reasons.iter().step_by(80) {
        let run = run_case_with(&c, &repo, &with_reason(&c, r, &dir));
        assert_eq!(
            (run.exit, run.findings()),
            (8, vec![("generic_reason".into(), "generic_word".into())]),
            "{r:?}"
        );
    }
    log(
        "property_generic_reasons_always_fail",
        "done",
        None,
        json!({"reasons": reasons.len(), "binary_runs": 25}),
    );
}

/// Permuting the export's rows never changes a verdict, for any case.
#[test]
fn property_record_order_does_not_change_verdict() {
    let mut rng = Rng(0x0BD0_2201_0DE5_0DE5);
    let mut permuted = 0;
    for c in cases() {
        let text = std::fs::read_to_string(c.dir.join("issues.jsonl")).expect("read export");
        let rows: Vec<&str> = text.lines().collect();
        if rows.len() < 2 {
            continue;
        }
        let repo = build_repo(&c);
        let base = run_case_with(&c, &repo, &c.dir.join("issues.jsonl"));
        for k in 0..3 {
            let mut shuffled = rows.clone();
            for i in (1..shuffled.len()).rev() {
                let j = rng.below(i + 1);
                shuffled.swap(i, j);
            }
            let p = repo
                .parent()
                .expect("work dir")
                .join(format!("perm-{k}.jsonl"));
            std::fs::write(&p, shuffled.join("\n") + "\n").expect("write permutation");
            let r = run_case_with(&c, &repo, &p);
            assert_eq!(r.exit, base.exit, "{}: permutation {k}", c.name);
            assert_eq!(
                r.verdict_lines(),
                base.verdict_lines(),
                "{}: permutation {k}",
                c.name
            );
            permuted += 1;
        }
    }
    log(
        "property_record_order_does_not_change_verdict",
        "done",
        None,
        json!({"permuted_runs": permuted}),
    );
    assert!(permuted >= 30, "too few cases had more than one row");
}

/// The same inputs give the same report, byte for byte (a pure function of the close records and the repository).
#[test]
fn report_is_deterministic() {
    let c = case("close_then_blocker_reopened_honest");
    let repo = build_repo(&c);
    let a = run_case_with(&c, &repo, &c.dir.join("issues.jsonl"));
    let b = run_case_with(&c, &repo, &c.dir.join("issues.jsonl"));
    log(
        "report_is_deterministic",
        "compare",
        Some(a.exit),
        json!({"lines": a.lines.len()}),
    );
    assert_eq!(a.stdout, b.stdout);
}

/// A bead that was closed, reopened and closed again is judged at the commit of the receipt it cites, not at the first
/// receipt. Without the second commit, the same close reason fails.
#[test]
fn a_reopened_bead_is_judged_by_its_last_close() {
    let c = case("honest_close");
    let repo = Repo::new("reopened");
    copy_tree(&c.dir.join("tree"), &repo);
    let receipt = repo.join(format!("evidence/{}/close_receipt.json", c.bead));
    let honest = std::fs::read(&receipt).expect("the honest receipt");
    std::fs::write(&receipt, "{\"withdrawn\": true}\n").expect("write the withdrawn receipt");
    let commit = |message: &str, date: &str| {
        git(&repo, &["add", "-A"], date);
        git(&repo, &["commit", "-q", "-m", message], date);
    };
    git(&repo, &["init", "-q", "-b", "main"], "2026-06-30T12:00:00Z");
    commit("fixture: withdrawn close", "2026-06-30T12:00:00Z");
    let export = c.dir.join("issues.jsonl");
    let first = run_case_with(&c, &repo, &export);
    std::fs::write(&receipt, honest).expect("write the honest receipt");
    commit("fixture: last close", "2026-06-30T13:00:00Z");
    let last = run_case_with(&c, &repo, &export);
    log(
        "a_reopened_bead_is_judged_by_its_last_close",
        "done",
        Some(last.exit),
        json!({"first": first.findings(), "last": last.findings()}),
    );
    assert_eq!(
        first.findings(),
        [("open_blocker".into(), "close_receipt_missing".into())]
    );
    assert_eq!((last.exit, last.findings()), (0, Vec::new()));
}

/// Without `--bead`, every closed issue in the export is checked: the blockers' own closes are findings too.
#[test]
fn unscoped_run_checks_every_close() {
    let c = case("honest_close");
    let repo = build_repo(&c);
    let r = lint(
        &repo,
        &c.dir.join("issues.jsonl"),
        &fixtures().join("policy.toml"),
        &c.dir.join("reverify.jsonl"),
        None,
    );
    let beads: BTreeMap<String, String> = r
        .kind("close")
        .iter()
        .map(|l| {
            (
                l["bead"].as_str().unwrap_or("?").into(),
                l["verdict"].as_str().unwrap_or("?").into(),
            )
        })
        .collect();
    log(
        "unscoped_run_checks_every_close",
        "closes",
        Some(r.exit),
        json!(beads),
    );
    assert_eq!(beads.get("BD-901").map(String::as_str), Some("pass"));
    assert_eq!(
        beads.get("BD-801").map(String::as_str),
        Some("fail"),
        "the blocker's own reasonless close is checked"
    );
    assert_eq!(r.exit, 8);
}
