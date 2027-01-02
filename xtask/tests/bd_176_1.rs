//! BD-176.1, lint L-7: the head of a lifted file and its row in `registries/lifts.toml` say the same.

#[path = "support/scratch.rs"]
mod scratch;

use scratch::Scratch;
use serde_json::Value;
use std::path::Path;
use std::process::Command;

const ROW: &str = "schema_version = 1\n[[lift]]\nfile = 'crates/a/src/lib.rs'\norigin = 'other@a99a6eccb5'\npath = 'src/it.rs'\nlicence = 'MIT'\nchanged = ['nothing']\ndigest = 'blake3:0000000000000000000000000000000000000000000000000000000000000000'\n";
const HEAD: &str = "//! Lifted from other@a99a6eccb5, `src/it.rs` (MIT). Changed: nothing.\n";

fn lint(root: &Path) -> (Option<i32>, Value, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["lint", "lifts", "--root"])
        .arg(root)
        .output()
        .unwrap();
    let (said, aside) = (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    );
    assert!(!(said.clone() + &aside).contains("FORL-REF"));
    (
        out.status.code(),
        serde_json::from_str(said.lines().last().unwrap()).unwrap(),
        aside,
    )
}

fn tree(tag: &str, registry: Option<&str>, file: Option<&str>) -> Scratch {
    let root = Scratch::new(&format!("bd176-{tag}"));
    std::fs::create_dir_all(root.join("registries")).unwrap();
    std::fs::create_dir_all(root.join("crates/a/src")).unwrap();
    if let Some(text) = registry {
        std::fs::write(root.join("registries/lifts.toml"), text).unwrap();
    }
    if let Some(text) = file {
        std::fs::write(root.join("crates/a/src/lib.rs"), text).unwrap();
    }
    root
}

#[test]
fn lint_l7_headers() {
    let live = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let (exit, report, aside) = lint(live);
    assert_eq!(exit, Some(0), "{report}\n{aside}");

    for (tag, head) in [
        ("none", "//! A file.\n"),
        ("other-rev", &HEAD.replace("a99a6eccb5", "7ccdef6200")),
        ("other-path", &HEAD.replace("it.rs", "that.rs")),
        ("other-licence", &HEAD.replace("MIT", "Apache-2.0")),
    ] {
        let root = tree(tag, Some(ROW), Some(head));
        let (exit, report, _) = lint(&root);
        assert_eq!(exit, Some(8), "{tag}: {report}");
        assert_eq!(report["findings"][0]["file"], "crates/a/src/lib.rs");
    }
    // A file that says so, and nobody wrote it down.
    let (exit, report, _) = lint(&tree("unknown", Some("schema_version = 1\n"), Some(HEAD)));
    assert_eq!(exit, Some(8), "{report}");
    // Nor does it help that another file has its row.
    let root = tree("unknown-too", Some(ROW), Some(HEAD));
    std::fs::write(root.join("crates/a/src/more.rs"), HEAD).unwrap();
    let (exit, report, _) = lint(&root);
    assert_eq!(exit, Some(8), "{report}");
    assert_eq!(report["findings"][0]["file"], "crates/a/src/more.rs");

    // Tests that stand in a file of their own are in the row of the file that they test, and their head says the same as its head.
    let row = format!("{ROW}tests = 'crates/a/tests/it.rs'\n");
    for (tag, head, told) in [
        ("tests", Some(HEAD.to_owned()), Some(0)),
        (
            "tests-other",
            Some(HEAD.replace("MIT", "Apache-2.0")),
            Some(8),
        ),
        ("tests-gone", None, Some(5)),
    ] {
        let root = tree(tag, Some(&row), Some(HEAD));
        std::fs::create_dir_all(root.join("crates/a/tests")).unwrap();
        if let Some(head) = head {
            std::fs::write(root.join("crates/a/tests/it.rs"), head).unwrap();
        }
        let (exit, report, _) = lint(&root);
        assert_eq!(exit, told, "{tag}: {report}");
    }
}

#[test]
fn lint_l7_exits_69_7() {
    let good = tree("good", Some(ROW), Some(HEAD));
    assert_eq!(lint(&good).0, Some(0));
    let without = |key: &str| {
        let lines = ROW.lines().filter(|line| !line.starts_with(key));
        lines.map(|line| format!("{line}\n")).collect::<String>()
    };
    for key in ["file", "origin", "path", "licence", "changed", "digest"] {
        let root = tree(key, Some(&without(key)), Some(HEAD));
        assert_eq!(lint(&root).0, Some(2), "a row without its {key}");
    }
    let second = ROW.replace("schema_version = 1\n", "");
    for (tag, registry, rule) in [
        ("no-pin", ROW.replace("@a99a6eccb5", ""), "lifts/pin"),
        (
            "no-commit",
            ROW.replace("a99a6eccb5", "the-newest-one"),
            "lifts/pin",
        ),
        ("twice", format!("{ROW}{second}"), "lifts/file"),
        (
            "no-change",
            format!("{ROW}[[lift.swap]]\nupstream = 'a'\nhere = 'a'\n"),
            "lifts/swap",
        ),
        (
            "more",
            format!("{ROW}note = 'x'\n"),
            "registry/unknown-field",
        ),
    ] {
        let (exit, report, aside) = lint(&tree(tag, Some(&registry), Some(HEAD)));
        assert_eq!(exit, Some(2), "{tag}: {report}");
        assert!(
            (report.to_string() + &aside).contains(rule),
            "{tag}: {report}\n{aside}"
        );
    }
    assert_eq!(
        lint(&tree("no-toml", Some("[[lift"), Some(HEAD))).0,
        Some(2)
    );
    assert_eq!(lint(&tree("no-file", Some(ROW), None)).0, Some(5));
    assert_eq!(lint(&tree("no-registry", None, Some(HEAD))).0, Some(5));
}

#[test]
fn lint_l7_roster_row() {
    let row = xtask::roster::ROSTER.iter().find(|row| row.id == "L-7");
    let row = row.expect("the roster has the lint");
    assert_eq!((row.owner, row.online), ("BD-176.1", "M1"));
    assert_eq!(row.argv, Some(&["lint", "lifts"][..]));
}
