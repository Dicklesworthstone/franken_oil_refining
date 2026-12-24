//! RC-15: `xtask lint docs`, README's status block against the records, and the paths that README, CHANGELOG and AGENTS.md name.
//!
//! The live README may be behind the tracker, so no test here asks whether its block is fresh. The nightly run does.

use forl_registry::schemas::GoalState;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use xtask::close_lint::Issue;
use xtask::docs_lint::{
    ANNOUNCED, DOCS, body, check_block, check_paths, exists, paths, with_block,
};
use xtask::goal_lint::{Line, Report};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn issue(bead: &str, status: &str, phase: &str) -> Issue {
    Issue {
        id: format!("id-{bead}"),
        bead: bead.into(),
        status: status.into(),
        closed_at: None,
        close_reason: None,
        labels: vec![format!("phase:{phase}")],
        blocks: vec![],
    }
}

fn issues() -> Vec<Issue> {
    vec![
        issue("BD-001", "closed", "WK0"),
        issue("BD-002", "in_progress", "WK0"),
        issue("BD-003", "open", "M2-PILOT"),
        issue("BD-004", "deferred", "M2-PILOT"),
        issue("BD-005", "blocked", "M2"),
        issue("RC-01", "closed", "M0"),
        issue("RC-02", "open", "M0"),
        issue("PHASE-M0", "open", "M0"),
    ]
}

fn goals() -> Report {
    let line = Line {
        id: "GOAL-01".into(),
        statement: "one".into(),
        phase: "M0",
        claimed: GoalState::Designed,
        derived: GoalState::SliceLanded,
        beads: vec![("BD-001".into(), Some("closed".into()))],
        gates: vec![],
        cited_only: 0,
        so_far: Some("a part of one".into()),
    };
    Report {
        lines: vec![line],
        findings: vec![],
    }
}

fn runs() -> BTreeMap<String, (String, String)> {
    BTreeMap::from([(
        "G-WS-01".to_string(),
        ("pass".to_string(), "2026-12-03T21:42:25Z".to_string()),
    )])
}

const README: &str = "before\n<!-- status:begin blake3:none -->\nold\n<!-- status:end -->\nafter\n";

fn lint(text: &str, fresh: &str) -> &'static str {
    check_block(text, fresh).map_or("clean", |f| f.lint_id)
}

#[test]
fn the_block_counts_what_the_tracker_has() {
    let text = body(&issues(), &goals(), &runs());
    for row in [
        "| Plan, phase WK0 | 1 | 1 | 0 | 0 |",
        "| Plan, phase M0 | 0 | 0 | 0 | 0 |",
        // The pilot's items are not those of M2, and one that is blocked is open.
        "| Plan, phase M2 | 0 | 0 | 1 | 0 |",
        "| Plan, phase M2-PILOT | 0 | 0 | 1 | 1 |",
        "| Plan, all phases | 1 | 1 | 2 | 1 |",
        "| [Bridge plan](docs/delivery/bridge_plan.md) | 1 | 0 | 1 | 0 |",
        "Newest run on record of each gate: G-WS-01 `pass` (2026-12-03T21:42:25Z). No other gate has a run on record.",
        "| GOAL-01 | one | M0 | slice landed: a part of one | 1 of 1 | no gate |",
    ] {
        assert!(text.lines().any(|line| line == row), "{row}\n{text}");
    }
    assert!(!text.contains("no phase"));
    let mut more = issues();
    more.push(issue("BD-006", "open", "M9"));
    assert!(body(&more, &goals(), &runs()).contains("| Plan, no phase | 0 | 0 | 1 | 0 |"));
    assert!(body(&issues(), &goals(), &BTreeMap::new()).contains("each gate: none.\n"));
}

#[test]
fn a_block_is_fresh_or_stale_or_edited() {
    let fresh = body(&issues(), &goals(), &runs());
    let readme = with_block(README, &fresh).expect("a block");
    assert!(
        readme.starts_with("before\n")
            && readme.ends_with("-->\nafter\n")
            && !readme.contains("old")
    );
    assert_eq!(lint(&readme, &fresh), "clean");
    assert_eq!(
        with_block(&readme, &fresh).as_deref(),
        Some(readme.as_str()),
        "making it again changes nothing"
    );

    // Closing one bead makes it stale, and the finding says what changed.
    let mut closed = issues();
    closed[2].status = "closed".into();
    let later = body(&closed, &goals(), &runs());
    let finding = check_block(&readme, &later).expect("stale");
    assert_eq!(finding.lint_id, "docs/stale-block");
    assert!(finding.detail.contains("`| Plan, phase M2-PILOT | 0 | 0 | 1 | 1 |` is now `| Plan, phase M2-PILOT | 1 | 0 | 0 | 1 |`"), "{}", finding.detail);

    // A count that somebody changed is no stale block, even if it happens to be right today.
    let edited = readme.replace(
        "| Plan, phase M2-PILOT | 0 | 0 | 1 | 1 |",
        "| Plan, phase M2-PILOT | 1 | 0 | 0 | 1 |",
    );
    assert_ne!(edited, readme);
    assert_eq!(lint(&edited, &fresh), "docs/edited-block");
    let right = readme.replace(&fresh, &later);
    assert_eq!(lint(&right, &later), "docs/edited-block");

    for broken in [
        "no block at all",
        "<!-- status:begin blake3:none -->\nno end",
        &format!("{readme}{readme}"),
        &format!("{readme}<!-- status:end -->"),
    ] {
        assert_eq!(lint(broken, &fresh), "docs/no-block", "{broken}");
        assert_eq!(with_block(broken, &fresh), None);
    }
}

#[test]
fn a_path_that_is_not_there_is_named() {
    let top: BTreeSet<String> = ["docs", "crates", "README.md", "registries", "xtask"]
        .map(String::from)
        .into();
    let text = "\
See [the plan](docs/plan.md#part), [a site](https://example.org/docs/x), [below](#below) and `docs/gone.md:12`, `crates/forl-*/src/`.\n\
> `xtask lint docs`, `docs/<name>.md`, `other/file.rs`, `$HOME/docs`, `README.md`, `docs/a.md:3-9`\n\
```text\n`docs/in_a_code_block.md`\n```\n\
> ```sh\n> [x](docs/in_a_quoted_code_block.md)\n> ```\n[last](docs/last/)\n";
    let found: Vec<String> = paths(text, &top).into_iter().collect();
    assert_eq!(
        found,
        [
            "README.md",
            "crates/forl-*/src",
            "docs/a.md",
            "docs/gone.md",
            "docs/last",
            "docs/plan.md"
        ]
    );

    let root = repo();
    for there in [
        "xtask/src/docs_lint.rs",
        "crates/forl-*/Cargo.toml",
        "crates/*",
        "registries/*_policy.toml",
        "docs",
    ] {
        assert!(exists(&root, there), "{there}");
    }
    for gone in [
        "xtask/src/no_such.rs",
        "crates/forl-*/no_such.toml",
        "registries/*_no_such.toml",
        "no_such/*",
        "README.md/x",
    ] {
        assert!(!exists(&root, gone), "{gone}");
    }
    let find = |text: &str| check_paths(&root, "AGENTS.md", text, &top);
    let (planned, bead) = ANNOUNCED[0];
    let findings = find(&format!(
        "`registries/no_such.toml`, `registries/crates.toml` and `{planned}`"
    ));
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(
        (findings[0].lint_id, findings[0].detail.as_str()),
        (
            "docs/missing-path",
            "AGENTS.md names registries/no_such.toml, and it is not there"
        )
    );
    // Once an announced path is there, the document that says it is coming is wrong.
    let dir =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("rc_15-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("registries")).expect("folder");
    std::fs::write(dir.join(planned), "").expect("file");
    let findings = check_paths(&dir, "AGENTS.md", &format!("`{planned}`"), &top);
    assert_eq!(findings[0].lint_id, "docs/arrived-path");
    assert!(findings[0].detail.contains(bead));
}

/// A gate is told with the verdict and the time of its newest run, in whichever order the files come.
#[test]
fn a_gate_has_the_verdict_and_the_time_of_its_newest_run() {
    let gates = repo().join("registries/gates.toml");
    let digest = xtask::roster::registered_predicate_digest(&gates, "G-WS-01")
        .expect("the register")
        .expect("a digest");
    let run = |verdict: &str, at: &str| serde_json::json!({"kind": "gate_run_ref", "gate": "G-WS-01", "arm": null, "predicate_digest": digest, "verdict": verdict, "window": {"finished_utc": at}});
    let mut runs = [
        run("fail", "2026-12-24T11:00:00Z"),
        run("pass", "2026-12-24T10:00:00Z"),
    ];
    let wanted = BTreeMap::from([(
        "G-WS-01".to_string(),
        ("fail".to_string(), "2026-12-24T11:00:00Z".to_string()),
    )]);
    assert_eq!(xtask::goal_lint::newest(&runs, &gates), wanted);
    runs.reverse();
    assert_eq!(xtask::goal_lint::newest(&runs, &gates), wanted);
}

/// The three documents as they are. A build host without `planning/` cannot check the paths below it.
#[test]
fn every_path_that_the_live_documents_name_is_there() {
    let root = repo();
    let top: BTreeSet<String> = std::fs::read_dir(&root)
        .expect("the repository")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let whole = root.join("planning").is_dir();
    for file in DOCS {
        let text = std::fs::read_to_string(root.join(file)).expect(file);
        let named = paths(&text, &top);
        assert!(named.len() > 10, "{file} names {} paths", named.len());
        let findings: Vec<_> = check_paths(&root, file, &text, &top)
            .into_iter()
            .filter(|f| whole || !f.detail.contains(" planning"))
            .collect();
        assert_eq!(findings, [], "{file}");
    }
    let readme = std::fs::read_to_string(root.join(DOCS[0])).expect("README.md");
    assert_ne!(lint(&readme, ""), "docs/no-block");
    assert_ne!(lint(&readme, ""), "docs/edited-block");
}
