//! RC-14: `xtask lint goals`, the goal register `registries/goals.toml` against the plan's Part I, the tracker and the gate register.
//!
//! What green does not prove: that a bead's work meets its goal, or that a statement in the register says what the plan's row means.

use forl_registry::RegistrySchema;
use forl_registry::schemas::{Gates, GatesRows, GoalState, Goals, GoalsRows};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use xtask::close_lint::{Issue, parse_issues};
use xtask::goal_lint::{Report, check, passed, plan_ids};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: impl AsRef<Path>) -> String {
    std::fs::read_to_string(repo().join(&path))
        .unwrap_or_else(|e| panic!("{}: {e}", path.as_ref().display()))
}

const PLAN: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md";

/// The tracker export: `$FORL_BD024_ISSUES` (relative to the repository root), else `.beads/issues.jsonl`, as BD-024's tests read it.
fn issues_path() -> String {
    std::env::var("FORL_BD024_ISSUES").unwrap_or_else(|_| ".beads/issues.jsonl".into())
}

struct Live {
    goals: GoalsRows,
    plan: BTreeSet<String>,
    gates: GatesRows,
    issues: Vec<Issue>,
}

fn live() -> Live {
    Live {
        goals: goals(&read("registries/goals.toml")),
        plan: plan_ids(&read(PLAN)).expect("the plan's Part I"),
        gates: Gates::parse(read("registries/gates.toml").as_bytes()).expect("gates.toml"),
        issues: parse_issues(&read(issues_path())).expect("the tracker export"),
    }
}

fn goals(text: &str) -> GoalsRows {
    Goals::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{e}"))
}

/// The findings as (lint id, row).
fn found(report: &Report) -> Vec<(&'static str, &str)> {
    report
        .findings
        .iter()
        .map(|f| (f.lint_id, f.row.as_str()))
        .collect()
}

static N: AtomicUsize = AtomicUsize::new(0);

fn work_dir(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "rc_14-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&d).expect("create work dir");
    d
}

fn xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["lint", "goals", "--issues", &issues_path()])
        .args(args)
        .current_dir(repo())
        .output()
        .expect("run xtask")
}

fn lines(output: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{l}: {e}")))
        .collect()
}

#[test]
fn every_id_of_the_plan_has_a_row_that_resolves() {
    let live = live();
    let report = check(
        &live.goals,
        &live.plan,
        &live.gates,
        &live.issues,
        &BTreeSet::new(),
    );
    assert_eq!(report.findings, [], "the live register");
    for (family, rows) in [("GOAL-", 13), ("NS-", 17), ("BET-", 21), ("ANTIGOAL-", 9)] {
        assert_eq!(
            live.plan.iter().filter(|id| id.starts_with(family)).count(),
            rows,
            "{family} in the plan"
        );
        assert_eq!(
            report
                .lines
                .iter()
                .filter(|l| l.id.starts_with(family))
                .count(),
            rows,
            "{family} in the register"
        );
    }
    let output = xtask(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let lines = lines(&output);
    assert_eq!(lines.len(), 61, "one line for each row, and the summary");
    assert_eq!(lines[60]["rows"], 60);
    // No gate that a row names has a passing run on record yet, so none may be shown as scored. The first one that is changes this line.
    assert_eq!(lines[60]["scored"], 0);
}

/// Take away each bead, and each gate or arm, that a row names: every time the lint names every row that named it.
#[test]
fn nothing_that_a_row_names_can_go_missing() {
    let live = live();
    let names = |of: fn(&forl_registry::schemas::GoalRow) -> &Vec<String>| -> BTreeSet<&String> {
        live.goals.goals.iter().flat_map(of).collect()
    };
    for bead in names(|g| &g.beads) {
        let left: Vec<Issue> = live
            .issues
            .iter()
            .filter(|i| &i.bead != bead)
            .cloned()
            .collect();
        let report = check(
            &live.goals,
            &live.plan,
            &live.gates,
            &left,
            &BTreeSet::new(),
        );
        for goal in live.goals.goals.iter().filter(|g| g.beads.contains(bead)) {
            assert!(
                found(&report).contains(&("goals/unknown-bead", &goal.id)),
                "{bead} gone, and {} is not named",
                goal.id
            );
        }
    }
    for gate in names(|g| &g.gates) {
        let mut left = live.gates.clone();
        match gate.split_once(':') {
            Some((key, arm)) => assert!(
                left.gates
                    .get_mut(key)
                    .is_some_and(|row| row.arms.remove(arm).is_some())
            ),
            None => assert!(left.gates.remove(gate).is_some()),
        }
        let report = check(
            &live.goals,
            &live.plan,
            &left,
            &live.issues,
            &BTreeSet::new(),
        );
        for goal in live.goals.goals.iter().filter(|g| g.gates.contains(gate)) {
            assert!(
                found(&report).contains(&("goals/unknown-gate", &goal.id)),
                "{gate} gone, and {} is not named",
                goal.id
            );
        }
    }
    for goal in &live.goals.goals {
        let mut fewer = live.goals.clone();
        fewer.goals.retain(|g| g.id != goal.id);
        let report = check(
            &fewer,
            &live.plan,
            &live.gates,
            &live.issues,
            &BTreeSet::new(),
        );
        assert_eq!(found(&report), [("goals/missing-row", goal.id.as_str())]);
    }
}

// ----- a small register of its own -----

const SMALL_PLAN: &str = "\
# PART 0 — BEFORE
| GOAL-77 | not in Part I |
# PART I — THESIS
| ID | Goal |
|---|---|
| GOAL-01 | one |
| NS-01 | two |
| BET-14a | three |
| ANTIGOAL-01 | four |
Text that names GOAL-55, and | GOAL-56 | in the middle of a line.
# PART II — AFTER
| GOAL-78 | not in Part I |
";

const SMALL: &str = r#"schema = "forl.goals.v1"
[[goal]]
id = "GOAL-01"
statement = "one"
beads = ["BD-901", "BD-902"]
gates = ["G-WS-01"]
phase = "M0"
state = "gated"
[[goal]]
id = "NS-01"
statement = "two"
beads = ["BD-901"]
no_gate = "a study"
phase = "M1"
state = "designed"
[[goal]]
id = "BET-14a"
statement = "three"
beads = ["RC-90"]
gates = ["G-SP-08:C0", "G-WS-01"]
phase = "M2-PILOT"
state = "slice_landed"
so_far = "a third of three"
[[goal]]
id = "ANTIGOAL-01"
statement = "four"
beads = ["BD-903"]
gates = ["MARKED-SEASON-CHECKS"]
phase = "M4"
state = "designed"
"#;

fn issue(bead: &str, status: &str, labels: &[&str]) -> Issue {
    Issue {
        id: format!("id-{bead}"),
        bead: bead.into(),
        status: status.into(),
        closed_at: None,
        close_reason: None,
        labels: labels.iter().map(|l| l.to_string()).collect(),
        blocks: vec![],
    }
}

fn small_issues() -> Vec<Issue> {
    vec![
        issue("BD-901", "open", &["phase:M0"]),
        // An alias of the gate counts, as `xtask lint gates` reads it.
        issue("BD-902", "open", &["gate:GATE-WS-01"]),
        issue("BD-903", "open", &["gate:MARKED-SEASON-CHECKS"]),
        issue("RC-90", "closed", &["gate:G-SP-08:C0", "gate:G-WS-01"]),
    ]
}

fn small(text: &str, issues: &[Issue], passed: &[&str]) -> Report {
    let gates = Gates::parse(read("registries/gates.toml").as_bytes()).expect("gates.toml");
    let passed = passed.iter().map(|p| p.to_string()).collect();
    check(
        &goals(text),
        &plan_ids(SMALL_PLAN).expect("the small plan"),
        &gates,
        issues,
        &passed,
    )
}

fn state(report: &Report, id: &str) -> GoalState {
    report
        .lines
        .iter()
        .find(|l| l.id == id)
        .unwrap_or_else(|| panic!("no {id}"))
        .derived
}

/// `text` with `old`, which it has once, replaced.
fn edit(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old:?} occurs once");
    text.replace(old, new)
}

#[test]
fn the_state_follows_from_the_records() {
    let honest = small(SMALL, &small_issues(), &[]);
    assert_eq!(honest.findings, []);
    assert_eq!(state(&honest, "GOAL-01"), GoalState::Gated);
    assert_eq!(state(&honest, "NS-01"), GoalState::Designed);
    assert_eq!(
        state(&honest, "BET-14a"),
        GoalState::SliceLanded,
        "its bead is closed"
    );
    assert_eq!(
        state(&honest, "ANTIGOAL-01"),
        GoalState::Designed,
        "a gate that is cited only has no predicate"
    );
    let mut labelled = small_issues();
    labelled[0].labels.push("slice:landed".into());
    let report = small(SMALL, &labelled, &[]);
    assert_eq!(state(&report, "GOAL-01"), GoalState::SliceLanded);
    assert_eq!(
        state(&report, "NS-01"),
        GoalState::SliceLanded,
        "a row without a gate can still have a slice"
    );
    // Work that has begun or waits has landed nothing.
    for status in ["in_progress", "blocked", "deferred"] {
        let mut begun = small_issues();
        for issue in &mut begun {
            issue.status = status.into();
        }
        let report = small(SMALL, &begun, &[]);
        assert_eq!(state(&report, "GOAL-01"), GoalState::Gated, "{status}");
        assert_eq!(state(&report, "NS-01"), GoalState::Designed, "{status}");
        assert_eq!(state(&report, "BET-14a"), GoalState::Gated, "{status}");
    }
    // Every gate must have passed, and a row without one is never scored.
    let report = small(SMALL, &small_issues(), &["G-WS-01"]);
    assert_eq!(state(&report, "GOAL-01"), GoalState::Scored);
    assert_eq!(
        state(&report, "BET-14a"),
        GoalState::SliceLanded,
        "one of its two gates has not passed"
    );
    assert_eq!(state(&report, "NS-01"), GoalState::Designed);
    // A row that claims less than it could is no finding.
    assert_eq!(report.findings, []);
}

#[test]
fn each_planted_defect_is_named_with_its_row() {
    let row = "[[goal]]\nid = \"GOAL-01\"\nstatement = \"one\"\nbeads = [\"BD-901\", \"BD-902\"]\ngates = [\"G-WS-01\"]\nphase = \"M0\"\nstate = \"gated\"\n";
    // The row ANTIGOAL-01 stays, and must not stand in for GOAL-01.
    let report = small(&edit(SMALL, row, ""), &small_issues(), &[]);
    assert_eq!(found(&report), [("goals/missing-row", "GOAL-01")]);
    let report = small(
        &edit(SMALL, "id = \"NS-01\"", "id = \"NS-02\""),
        &small_issues(),
        &[],
    );
    assert_eq!(
        found(&report),
        [
            ("goals/missing-row", "NS-01"),
            ("goals/unknown-row", "NS-02")
        ]
    );
    let report = small(
        &edit(
            SMALL,
            "\"BD-901\", \"BD-902\"",
            "\"BD-901\", \"BD-902\", \"BD-999\"",
        ),
        &small_issues(),
        &[],
    );
    assert_eq!(found(&report), [("goals/unknown-bead", "GOAL-01")]);
    assert!(report.findings[0].detail.contains("BD-999"));
    for gate in ["G-WS-99", "G-WS-01:M0", "G-SP-08:C9"] {
        let report = small(
            &edit(
                SMALL,
                "\"BD-902\"]\ngates = [\"G-WS-01\"]",
                &format!("\"BD-902\"]\ngates = [\"{gate}\"]"),
            ),
            &small_issues(),
            &[],
        );
        assert_eq!(
            found(&report)[0],
            ("goals/unknown-gate", "GOAL-01"),
            "{gate}"
        );
        assert!(report.findings[0].detail.contains(gate));
    }
    // The gate's own bead leaves the row, and later carries only another arm.
    let report = small(
        &edit(SMALL, "\"BD-901\", \"BD-902\"", "\"BD-901\""),
        &small_issues(),
        &[],
    );
    assert_eq!(found(&report), [("goals/gate-without-bead", "GOAL-01")]);
    let mut other = small_issues();
    other[3].labels = vec!["gate:G-SP-08".into(), "gate:G-WS-01".into()];
    assert_eq!(
        found(&small(SMALL, &other, &[])),
        [("goals/gate-without-bead", "BET-14a")]
    );
    // Nor does a bead with one arm of a gate carry the whole gate.
    let whole = edit(
        SMALL,
        "\"G-SP-08:C0\", \"G-WS-01\"",
        "\"G-SP-08\", \"G-WS-01\"",
    );
    assert_eq!(
        found(&small(&whole, &small_issues(), &[])),
        [("goals/gate-without-bead", "BET-14a")]
    );
    for claim in ["slice_landed", "scored"] {
        let claims = format!("phase = \"M0\"\nstate = \"{claim}\"\nso_far = \"all of it\"");
        let report = small(
            &edit(SMALL, "phase = \"M0\"\nstate = \"gated\"", &claims),
            &small_issues(),
            &[],
        );
        assert_eq!(found(&report), [("goals/overclaimed", "GOAL-01")]);
        assert_eq!(
            report.findings[0].detail,
            format!("GOAL-01 claims `{claim}`, and its records show `gated`")
        );
    }
}

#[test]
fn a_register_that_says_nothing_is_refused() {
    for (old, new, lint) in [
        ("beads = [\"BD-901\"]", "beads = []", "goals/no-bead"),
        ("no_gate = \"a study\"\n", "", "goals/gates-or-reason"),
        (
            "no_gate = \"a study\"",
            "gates = [\"G-WS-01\"]\nno_gate = \"a study\"",
            "goals/gates-or-reason",
        ),
        (
            "\"BD-901\", \"BD-902\"",
            "\"BD-901\", \"BD-901\"",
            "goals/named-twice",
        ),
        (
            "\"G-SP-08:C0\", \"G-WS-01\"",
            "\"G-WS-01\", \"G-WS-01\"",
            "goals/named-twice",
        ),
        ("id = \"NS-01\"", "id = \"GOAL-01\"", "goals/duplicate-id"),
        ("id = \"NS-01\"", "id = \"NS-1\"", "registry/bad-id"),
        ("id = \"NS-01\"", "id = \"NS-01a\"", "registry/bad-id"),
        ("id = \"BET-14a\"", "id = \"BET-14A\"", "registry/bad-id"),
        ("so_far = \"a third of three\"\n", "", "goals/so-far"),
        (
            "statement = \"four\"",
            "statement = \"four\"\nso_far = \"much\"",
            "goals/so-far",
        ),
        (
            "so_far = \"a third of three\"",
            "so_far = \"\"",
            "registry/missing-field",
        ),
        (
            "\"BD-901\", \"BD-902\"",
            "\"BD-901\", \"BD-9\"",
            "registry/bad-id",
        ),
        ("phase = \"M4\"", "phase = \"M9\"", "registry/bad-value"),
        (
            "state = \"gated\"",
            "state = \"done\"",
            "registry/bad-value",
        ),
        (
            "statement = \"four\"",
            "statement = \"\"",
            "registry/missing-field",
        ),
        (
            "statement = \"four\"",
            "statement = \"four\"\nowner = \"me\"",
            "registry/unknown-field",
        ),
    ] {
        let e = Goals::parse(edit(SMALL, old, new).as_bytes()).expect_err(new);
        assert_eq!(e.lint_id(), lint, "{new:?}: {e}");
    }
}

#[test]
fn a_plan_that_cannot_be_read_is_no_plan_without_goals() {
    let ids: Vec<String> = plan_ids(SMALL_PLAN)
        .expect("the small plan")
        .into_iter()
        .collect();
    assert_eq!(ids, ["ANTIGOAL-01", "BET-14a", "GOAL-01", "NS-01"]);
    // However the plan marks a row, its id is read: a new goal cannot hide behind its own marking.
    for (cell, id) in [
        ("GOAL-14 (new)", "GOAL-14"),
        ("**GOAL-14**", "GOAL-14"),
        ("`NS-18`(amended)", "NS-18"),
        ("BET-14c", "BET-14c"),
        ("ANTIGOAL-10, new", "ANTIGOAL-10"),
    ] {
        let more = plan_ids(&edit(
            SMALL_PLAN,
            "| GOAL-01 | one |",
            &format!("| GOAL-01 | one |\n| {cell} | five |"),
        ))
        .expect(cell);
        assert_eq!(
            (more.len(), more.contains(id)),
            (5, true),
            "{cell}: {more:?}"
        );
    }
    // One that begins like an id and is none stops the lint, and other families are other tables' business.
    for cell in ["GOAL-1", "GOAL-014", "BET-14AB", "NS-x"] {
        let e = plan_ids(&edit(
            SMALL_PLAN,
            "| GOAL-01 | one |",
            &format!("| GOAL-01 | one |\n| {cell} | five |"),
        ))
        .expect_err(cell);
        assert!(e.contains(cell), "{e}");
    }
    let other = edit(
        SMALL_PLAN,
        "| GOAL-01 | one |",
        "| GOAL-01 | one |\n| NONGOAL-01 | five |\n| Goals | six |",
    );
    assert_eq!(plan_ids(&other).expect("other rows").len(), 4);
    for (old, new) in [
        ("# PART I — THESIS", "# PART ONE"),
        ("| GOAL-01 |", "| GOAL 1 |"),
        ("| ANTIGOAL-01 |", "| anti |"),
    ] {
        let e = plan_ids(&edit(SMALL_PLAN, old, new)).expect_err(new);
        assert!(e.contains("row"), "{e}");
    }
}

fn run_of(gate: &str, arm: Value, digest: &str, verdict: &str, finished: &str) -> Value {
    json!({"kind": "gate_run_ref", "gate": gate, "arm": arm, "predicate_digest": digest, "verdict": verdict, "window": {"finished_utc": finished}})
}

/// `scored` needs a run on record: of that gate and arm, of the predicate as registered today, passing, and with no later one that fails.
#[test]
fn only_a_gate_run_makes_a_gate_passed() {
    let gates = repo().join("registries/gates.toml");
    let digest = |gate: &str| {
        xtask::roster::registered_predicate_digest(&gates, gate)
            .expect("the register")
            .expect("a digest")
    };
    let (ws, sp) = (digest("G-WS-01"), digest("G-SP-08"));
    let of = |runs: &[Value]| passed(runs, &gates).into_iter().collect::<Vec<_>>();
    let good = run_of("G-WS-01", Value::Null, &ws, "pass", "2026-12-24T10:00:00Z");
    assert_eq!(of(std::slice::from_ref(&good)), ["G-WS-01"]);
    assert_eq!(
        of(&[run_of(
            "G-SP-08",
            json!("C0"),
            &sp,
            "pass",
            "2026-12-24T10:00:00Z"
        )]),
        ["G-SP-08:C0"]
    );
    let none: [&str; 0] = [];
    for bad in [
        run_of(
            "G-WS-01",
            Value::Null,
            &ws,
            "pending",
            "2026-12-24T10:00:00Z",
        ),
        run_of("G-WS-01", Value::Null, &sp, "pass", "2026-12-24T10:00:00Z"),
        run_of("G-WS-01", json!("M9"), &ws, "pass", "2026-12-24T10:00:00Z"),
        run_of("G-WS-99", Value::Null, &ws, "pass", "2026-12-24T10:00:00Z"),
        json!({"kind": "note", "gate": "G-WS-01", "arm": null, "predicate_digest": ws, "verdict": "pass", "window": {"finished_utc": "x"}}),
        json!({"kind": "gate_run_ref", "gate": "G-WS-01", "arm": null, "predicate_digest": ws, "verdict": "pass"}),
    ] {
        assert_eq!(of(std::slice::from_ref(&bad)), none, "{bad}");
    }
    // The newest run decides, in whichever order the files come; at the same second a failure does.
    let later = |verdict, at| run_of("G-WS-01", Value::Null, &ws, verdict, at);
    for (verdict, at, wanted) in [
        ("fail", "2026-12-24T11:00:00Z", &none[..]),
        ("fail", "2026-12-24T10:00:00Z", &none[..]),
        ("fail", "2026-12-24T09:00:00Z", &["G-WS-01"][..]),
    ] {
        assert_eq!(of(&[good.clone(), later(verdict, at)]), wanted, "{at}");
        assert_eq!(
            of(&[later(verdict, at), good.clone()]),
            wanted,
            "{at}, the other way round"
        );
    }
}

#[test]
fn the_table_is_exactly_this() {
    let report = small(SMALL, &small_issues(), &["G-WS-01"]);
    assert_eq!(
        report.table(),
        "\
| Id | What is asked for | First proof | State | Beads closed | Gates passed |
|---|---|---|---|---|---|
| GOAL-01 | one | M0 | scored | 0 of 2 | 1 of 1 |
| NS-01 | two | M1 | designed | 0 of 1 | no gate |
| BET-14a | three | M2-PILOT | slice landed: a third of three | 1 of 1 | 1 of 2 |
| ANTIGOAL-01 | four | M4 | designed | 0 of 1 | 0 of 1; 1 without a predicate |

4 rows: 1 scored, 1 with a slice landed, 0 with a gate but no slice, 2 with neither. No gate decides 1 of them.
"
    );
    // A slice that landed since the row was written, and that nobody has described.
    let mut closed = small_issues();
    closed[1].status = "closed".into();
    let table = small(SMALL, &closed, &[]).table();
    assert!(
        table
            .contains("| GOAL-01 | one | M0 | slice landed, not described yet | 1 of 2 | 0 of 1 |"),
        "{table}"
    );
}

/// The command itself, on files: a run on record is found at any depth, and each input that is wrong has its own exit code.
#[test]
fn the_command_reads_its_files() {
    let dir = work_dir("files");
    let file = |name: &str, text: &str| {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
        std::fs::write(&path, text).expect("write");
        path.to_string_lossy().into_owned()
    };
    let tracker: String = small_issues()
        .iter()
        .map(|i| {
            format!(
                "{}\n",
                json!({"id": i.id, "external_ref": i.bead, "status": i.status, "labels": i.labels})
            )
        })
        .collect();
    let claims = edit(
        SMALL,
        "phase = \"M0\"\nstate = \"gated\"",
        "phase = \"M0\"\nstate = \"scored\"",
    );
    let (claims, plan, issues) = (
        file("goals.toml", &claims),
        file("plan.md", SMALL_PLAN),
        file("issues.jsonl", &tracker),
    );
    let empty = dir.join("no-runs").to_string_lossy().into_owned();
    let lint = |runs: &str, more: &[&str]| {
        let mut args = vec![
            "--goals", &claims, "--plan", &plan, "--runs", runs, "--issues", &issues,
        ];
        args.extend(more);
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["lint", "goals"])
            .args(args)
            .current_dir(repo())
            .output()
            .expect("run xtask")
    };
    let output = lint(&empty, &[]);
    assert_eq!(output.status.code(), Some(8));
    let said = lines(&output);
    assert_eq!(
        (
            said[0]["row"].as_str(),
            said[0]["verdict"].as_str(),
            said[0]["state"].as_str()
        ),
        (Some("GOAL-01"), Some("finding"), Some("gated"))
    );
    assert_eq!(said[4]["lint_id"], "goals/overclaimed");
    let digest = xtask::roster::registered_predicate_digest(
        &repo().join("registries/gates.toml"),
        "G-WS-01",
    )
    .expect("register")
    .expect("digest");
    file(
        "runs/deep/down/gate_run_ref-1.json",
        &run_of(
            "G-WS-01",
            Value::Null,
            &digest,
            "pass",
            "2026-12-24T10:00:00Z",
        )
        .to_string(),
    );
    let runs = dir.join("runs").to_string_lossy().into_owned();
    let output = lint(&runs, &[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // The table alone goes to standard output, with the same exit code.
    let output = lint(&empty, &["--table"]);
    assert_eq!(output.status.code(), Some(8));
    let table = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        table.starts_with("| Id |") && table.contains("No gate decides 1 of them."),
        "{table}"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("GOAL-01 claims `scored`"));

    file("bad/gate_run_ref.json", "{");
    let bad = dir.join("bad").to_string_lossy().into_owned();
    assert_eq!(
        lint(&bad, &[]).status.code(),
        Some(2),
        "a run that is not JSON"
    );
    assert_eq!(xtask(&["--plan", "no/such/plan.md"]).status.code(), Some(5));
    assert_eq!(
        xtask(&["--goals", "registries/gates.toml"]).status.code(),
        Some(5)
    );
    assert_eq!(
        xtask(&["--plan", "README.md"]).status.code(),
        Some(2),
        "a file without Part I"
    );
    assert_eq!(
        xtask(&["--tabel"]).status.code(),
        Some(2),
        "a flag that does not exist"
    );
}
