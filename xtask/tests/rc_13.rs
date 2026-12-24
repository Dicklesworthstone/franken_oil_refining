//! RC-13.1: a commit names its bead, or says why it has none.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use xtask::commits::{Bead, Commit, LEDGER, LOG, check, excuse, read_beads, read_log, references};
use xtask::wip::unix_secs;

const NOON: &str = "2026-12-20T12:00:00Z";
const ISSUES: &str = concat!(
    r#"{"id":"x.1","external_ref":"RC-33","status":"open","labels":["crate:forl-world","phase:WK0"]}"#,
    "\n\n",
    r#"{"id":"x.2","external_ref":"RC-33.4","status":"in_progress","labels":["crate:xtask"]}"#,
    "\n",
    r#"{"id":"x.3","external_ref":"BD-022","status":"closed","closed_at":"2026-12-20T12:00:00Z","labels":["crate:xtask"]}"#,
    "\n",
    r#"{"id":"x.4","status":"open","labels":[]}"#,
    "\n",
);

fn beads() -> BTreeMap<String, Bead> {
    read_beads(ISSUES).unwrap()
}

fn phases() -> BTreeMap<String, String> {
    [
        ("xtask", "WK0"),
        ("forl-world", "M1"),
        ("forl-stream", "M0"),
    ]
    .map(|(name, phase)| (name.to_owned(), phase.to_owned()))
    .into()
}

fn commit(message: &str, files: &[(&str, u64)]) -> Commit {
    Commit {
        hash: "0123456789abcdef0123456789abcdef01234567".into(),
        time: unix_secs(NOON).unwrap() + 60,
        message: message.into(),
        files: files
            .iter()
            .map(|(path, lines)| ((*path).to_owned(), *lines))
            .collect(),
    }
}

/// The findings and the warnings about one commit.
fn say(message: &str, files: &[(&str, u64)]) -> (Vec<String>, Vec<String>) {
    let report = check(&[commit(message, files)], &beads(), &phases());
    (report.findings, report.warnings)
}

#[test]
fn an_id_is_found_wherever_it_stands_and_nothing_else_is() {
    for (message, expected) in [
        (
            "Close the loop (RC-33.40, RC-33.41)",
            vec!["RC-33.40", "RC-33.41"],
        ),
        (
            "beads(BD-022): lint\n\nSee BD-008.2.",
            vec!["BD-022", "BD-008.2"],
        ),
        (
            "RC-18.4: once.\n\nRC-18.4 again, then BD-1",
            vec!["RC-18.4", "BD-1"],
        ),
        ("evidence/RC-19/NOTES.md", vec!["RC-19"]),
        ("All of RC-33.x, and RC-7.", vec!["RC-33", "RC-7"]),
        // Longer words, other marks, a mark without its number.
        ("ABD-022 XRC-1 SRC-RC-1 rc-1 BD-NNN RC-", vec![]),
        ("BD-22a RC-1_b", vec![]),
    ] {
        assert_eq!(references(message), expected, "{message}");
    }
}

#[test]
fn an_excuse_needs_its_reason() {
    assert_eq!(
        excuse("Fix a typo\n\nno-bead: a typo in a comment\nmore"),
        Some("a typo in a comment")
    );
    for message in [
        "Fix a typo",
        "no-bead:",
        "no-bead:   \nthe reason stands below",
        "no bead: typo",
    ] {
        assert_eq!(excuse(message), None, "{message:?}");
    }
}

#[test]
fn a_commit_without_a_bead_or_a_reason_is_a_finding() {
    let (findings, warnings) = say("Tidy up", &[("README.md", 3)]);
    assert_eq!((findings.len(), warnings.len()), (1, 0));
    assert!(
        findings[0].starts_with("0123456789 \"Tidy up\" names no bead"),
        "{findings:?}"
    );
    assert_eq!(say("Tidy up\n\nno-bead:", &[]).0.len(), 1);
    assert_eq!(
        say(
            "Tidy up\n\nno-bead: only spaces",
            &[("xtask/src/lib.rs", 1)]
        ),
        (vec![], vec![])
    );
    assert_eq!(
        say("Tidy up (RC-33)", &[("README.md", 3)]),
        (vec![], vec![])
    );
}

#[test]
fn an_unknown_id_is_a_finding_even_beside_a_known_one() {
    let (findings, _) = say("Tidy up (RC-33, RC-999)", &[]);
    assert_eq!(findings.len(), 1);
    assert!(
        findings[0].contains("names RC-999, which the tracker does not know"),
        "{findings:?}"
    );
    // An excuse is for a commit without a bead. It does not cover a wrong id.
    assert_eq!(say("Tidy up (RC-999)\n\nno-bead: none", &[]).0.len(), 1);
}

#[test]
fn a_closed_bead_is_a_warning_unless_the_commit_closes_it() {
    let work = [("xtask/src/lib.rs", 1)];
    let (findings, warnings) = say("More on BD-022", &work);
    assert_eq!((findings.len(), warnings.len()), (0, 1));
    assert!(
        warnings[0].contains("closed beads only: BD-022"),
        "{warnings:?}"
    );
    assert_eq!(
        say("Close BD-022", &[("xtask/src/lib.rs", 1), (LEDGER, 2)]).1,
        [""; 0]
    );
    assert_eq!(say("RC-33.4 after BD-022", &work).1, [""; 0]);
    // Work of the time before the close.
    let mut early = commit("Work on BD-022", &work);
    early.time = unix_secs(NOON).unwrap() - 1;
    assert_eq!(check(&[early], &beads(), &phases()).warnings, [""; 0]);
}

#[test]
fn a_crate_that_no_named_bead_lists_is_a_warning() {
    let files = [
        ("crates/forl-world/src/lib.rs", 5),
        ("crates/forl-stream/src/lib.rs", 5),
        ("xtask/src/lib.rs", 5),
    ];
    let (findings, warnings) = say("Work (RC-33)", &files);
    assert_eq!((findings.len(), warnings.len()), (0, 1));
    assert!(
        warnings[0].contains("touches forl-stream, xtask, which RC-33 does not list"),
        "{warnings:?}"
    );
    assert!(say("Work (RC-33, RC-33.4)", &files).1[0].contains("touches forl-stream, which"));
}

#[test]
fn lines_are_counted_by_the_phase_of_their_crate_and_split_between_beads() {
    let commits = [
        commit(
            "One (RC-33, RC-33.4)",
            &[("crates/forl-world/src/lib.rs", 7), ("docs/a.md", 4)],
        ),
        commit(
            "Two (RC-33.4)",
            &[("xtask/src/lib.rs", 3), ("crates/unknown/a.rs", 1)],
        ),
    ];
    let report = check(&commits, &beads(), &phases());
    let summary = report.rows.last().unwrap();
    assert_eq!(
        summary["lines_by_phase"],
        serde_json::json!({"M1": 7, "WK0": 3, "outside the crates": 5})
    );
    assert!(
        summary["lines_are"]
            .as_str()
            .unwrap()
            .starts_with("diagnostic, not allocation")
    );
    let lines = |name: &str| {
        let row = report
            .rows
            .iter()
            .find(|row| row["kind"] == "bead" && row["bead"] == name);
        row.unwrap()["lines"].as_u64().unwrap()
    };
    // Eleven lines in two parts: six and five. No line is lost.
    assert_eq!((lines("RC-33"), lines("RC-33.4")), (6, 5 + 4));
    assert_eq!(report.rows.len(), 2 + 2 + 1);
}

#[test]
fn a_log_that_does_not_read_is_refused() {
    for log in [
        "\u{1}abc\u{0}12",
        "\u{1}abc\u{0}soon\u{0}m\u{0}",
        "\u{1}a\u{0}1\u{0}m\u{0}\nx\t1\tf\n",
    ] {
        assert!(read_log(log).is_err(), "{log:?}");
    }
    let read = read_log("\u{1}abc\u{0}12\u{0}Title\n\nBody\n\u{0}\n\n3\t4\ta b.rs\n-\t-\tx.png\n")
        .unwrap();
    let files = vec![("a b.rs".to_owned(), 7), ("x.png".to_owned(), 0)];
    assert_eq!(
        (read[0].time, read[0].message.as_str(), &read[0].files),
        (12, "Title\n\nBody", &files)
    );
    assert!(read_beads("{\"external_ref\":\"BD-1\",\"status\":\"closed\"}").is_err());
}

/// The command, on a small repository with one good commit, one bad and a merge.
#[test]
fn the_command_reads_a_repository_and_leaves_merges_out() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rc_13-{}", std::process::id()));
    let git = |args: &[&str]| {
        let done = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            done.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&done.stderr)
        );
        String::from_utf8(done.stdout).unwrap().trim().to_owned()
    };
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let registry = concat!(env!("CARGO_MANIFEST_DIR"), "/../registries/crates.toml");
    write(LEDGER, ISSUES);
    write(
        "registries/crates.toml",
        &std::fs::read_to_string(registry).unwrap(),
    );
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.name", "Test"]);
    git(&["config", "user.email", "test@example.invalid"]);
    git(&["config", "commit.gpgsign", "false"]);
    let save = |message: &str| {
        git(&["add", "-A"]);
        git(&["commit", "-q", "--no-verify", "-m", message]);
        git(&["rev-parse", "HEAD"])
    };
    let first = save("Begin (RC-33)");
    write("crates/forl-world/src/lib.rs", "a\nb\n");
    let good = save("Work (RC-33)");
    git(&["checkout", "-q", "-b", "side", &first]);
    write("docs/a.md", "a\n");
    let bad = save("Tidy up");
    git(&["checkout", "-q", "main"]);
    git(&[
        "merge",
        "-q",
        "--no-ff",
        "--no-verify",
        "-m",
        "A merge without a bead",
        "side",
    ]);

    let run = |arguments: &[&str]| {
        let done = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["lint", "commits"])
            .args(arguments)
            .args(["--root", root.to_str().unwrap()])
            .output()
            .unwrap();
        let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
        (done.status.code(), text(done.stdout), text(done.stderr))
    };
    let (exit, rows, said) = run(&[&format!("{first}..main")]);
    assert_eq!(exit, Some(8), "{said}");
    assert!(
        said.contains(&bad[..10]) && !said.contains(&good[..10]),
        "{said}"
    );
    assert!(
        rows.contains("\"commits\":2") && rows.contains("\"unlinked\":1"),
        "{rows}"
    );
    assert_eq!(run(&[&format!("{first}..{good}")]).0, Some(0));
    assert_eq!(run(&["nowhere..main"]).0, Some(5));
    assert_eq!(run(&[]).0, Some(2));
    assert_eq!(run(&["main", "--what"]).0, Some(2));
    // LOG is what the command gives to git.
    let log = git(&[&LOG[..], &[&format!("{first}..main")]].concat());
    assert_eq!(read_log(&log).unwrap().len(), 2);
}
