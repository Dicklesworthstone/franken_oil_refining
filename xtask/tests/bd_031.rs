//! BD-031 tests: `xtask lint refusals`, the INV-OWN-07 refusal lint (plan §60.9). Run:
//! `cargo test -p xtask --test bd_031`.
//!
//! - Fixtures live under `tests/fixtures/bd_031/` and are never modified. The planted fixture marks each expected
//!   finding and note with a trailing `// FINDING <rule>` or `// NOTE <rule>`. The test requires the reported set to
//!   equal the marked set, so a missing finding and an extra one both fail.
//! - Every check runs the real `xtask` binary against the live `registries/refusals.toml`, `registries/aliases.toml`
//!   and generated catalogue; nothing is mocked.
//! - Each test prints a JSON log line (`bead`, `test`, `step`, `exit`, `detail`), so a failing run can be diagnosed
//!   from its output alone.

use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .to_path_buf()
}

fn fixture(rel: &str) -> PathBuf {
    root().join("tests/fixtures/bd_031").join(rel)
}

fn log(test: &str, step: &str, exit: Option<i32>, detail: Value) {
    println!(
        "{}",
        json!({"bead": "BD-031", "test": test, "step": step, "exit": exit, "detail": detail})
    );
}

/// The lint's inputs; each defaults to the live file.
struct Inputs {
    root: PathBuf,
    refusals: PathBuf,
    aliases: PathBuf,
    catalogue: PathBuf,
}

impl Inputs {
    fn at(root: PathBuf) -> Self {
        let live = self::root();
        Self {
            root,
            refusals: live.join("registries/refusals.toml"),
            aliases: live.join("registries/aliases.toml"),
            catalogue: live.join("crates/forl-types/src/refusal_catalogue_generated.rs"),
        }
    }
}

/// Run `xtask lint refusals`; return the exit, the JSON report and stderr.
fn lint(i: &Inputs) -> (Option<i32>, Value, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["lint", "refusals", "--root"])
        .arg(&i.root)
        .arg("--refusals")
        .arg(&i.refusals)
        .arg("--aliases")
        .arg(&i.aliases)
        .arg("--catalogue")
        .arg(&i.catalogue)
        .current_dir(root())
        .output()
        .expect("run xtask");
    let text = String::from_utf8_lossy(&o.stdout).to_string();
    let last = text
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with('{'))
        .unwrap_or("null");
    (
        o.status.code(),
        serde_json::from_str(last).unwrap_or(Value::Null),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

type Site = (String, u64, String);

fn sites(v: &Value) -> BTreeSet<Site> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|f| {
            (
                f["file"].as_str().unwrap_or_default().to_string(),
                f["line"].as_u64().unwrap_or_default(),
                f["rule"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

/// The `// FINDING <rule>` and `// NOTE <rule>` markers of every `.rs` file under `dir`, keyed by the path relative
/// to `dir` (the lint's `--root`). Comment-only lines are prose, not markers.
fn markers(dir: &Path) -> (BTreeSet<Site>, BTreeSet<Site>) {
    let (mut findings, mut notes) = (BTreeSet::new(), BTreeSet::new());
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d)
            .expect("read a fixture directory")
            .flatten()
        {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
                continue;
            }
            if p.extension().is_none_or(|x| x != "rs") {
                continue;
            }
            let rel = p.strip_prefix(dir).unwrap().display().to_string();
            let text = std::fs::read_to_string(&p).expect("read a fixture file");
            for (ix, line) in text.lines().enumerate() {
                if line.trim_start().starts_with("//") {
                    continue;
                }
                let Some((_, comment)) = line.split_once("// ") else {
                    continue;
                };
                let words: Vec<&str> = comment.split_whitespace().collect();
                for pair in words.windows(2) {
                    let site = (rel.clone(), ix as u64 + 1, pair[1].to_string());
                    match pair[0] {
                        "FINDING" => {
                            findings.insert(site);
                        }
                        "NOTE" => {
                            notes.insert(site);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    (findings, notes)
}

#[test]
fn planted_sites_are_reported_exactly() {
    let dir = fixture("planted");
    let (code, report, err) = lint(&Inputs::at(dir.clone()));
    let (want_findings, want_notes) = markers(&dir);
    let (got_findings, got_notes) = (sites(&report["findings"]), sites(&report["notes"]));
    log(
        "planted_sites_are_reported_exactly",
        "lint refusals (planted)",
        code,
        json!({"findings": report["findings"], "notes": report["notes"], "stderr": err}),
    );
    assert_eq!(code, Some(8), "a planted finding exits 8; stderr {err}");
    assert_eq!(report["exit"], 8);
    assert_eq!(want_findings.len(), 15, "the fixture's marked findings");
    assert_eq!(want_notes.len(), 2, "the fixture's marked notes");
    assert_eq!(got_findings, want_findings, "findings");
    assert_eq!(got_notes, want_notes, "notes");
    // Test-only code (an inline `#[cfg(test)]` module, a `#[test]` fn, an out-of-line test module and the module
    // it declares) is not read: one file, one crate.
    assert_eq!(report["files"], 1, "test-only modules are skipped");
    assert_eq!(report["crates"], json!(["forl-store"]));
    assert_eq!(report["catalogue"]["fresh"], true);
    for code in ["999", "998", "997", "996", "995"] {
        assert!(
            !report["findings"].to_string().contains(code),
            "{code} sits in test code or a doc comment"
        );
    }
    // stderr names each finding with its crate, file, line and rule.
    assert!(
        err.contains("forl-store crates/forl-store/src/lib.rs:"),
        "{err}"
    );
    assert!(err.contains("unregistered_code: 958 has no row"), "{err}");
}

#[test]
fn honest_tree_is_clean() {
    let (code, report, err) = lint(&Inputs::at(fixture("honest")));
    log(
        "honest_tree_is_clean",
        "lint refusals (honest)",
        code,
        json!({"report": report, "stderr": err}),
    );
    assert_eq!(code, Some(0), "stderr {err}");
    assert_eq!(report["findings"], json!([]));
    assert_eq!(report["notes"], json!([]));
    // Four Refusal::new calls (one through `self.refusal_code()`), four code-table regions and one FORL-REF literal.
    assert_eq!(report["sites"], 9);
}

#[test]
fn stale_catalogue_is_a_finding() {
    let mut i = Inputs::at(fixture("honest"));
    i.catalogue = fixture("stale_catalogue.rs");
    let (code, report, err) = lint(&i);
    log(
        "stale_catalogue_is_a_finding",
        "lint refusals --catalogue stale_catalogue.rs",
        code,
        json!({"report": report, "stderr": err}),
    );
    assert_eq!(code, Some(8), "stderr {err}");
    assert_eq!(report["catalogue"]["fresh"], false);
    let rules: Vec<(u64, String)> = sites(&report["findings"])
        .into_iter()
        .map(|(_, line, rule)| (line, rule))
        .collect();
    assert_eq!(
        rules,
        [
            (4, "catalogue_stale".to_string()),
            (5, "catalogue_stale".to_string())
        ],
        "both recorded digests are stale, at their header lines"
    );
    assert!(
        err.contains("run scripts/registry/generate_refusals.py"),
        "{err}"
    );
}

#[test]
fn unparseable_and_unreadable_inputs() {
    let (code, report, err) = lint(&Inputs::at(fixture("broken")));
    log(
        "unparseable_and_unreadable_inputs",
        "broken source",
        code,
        json!({"report": report}),
    );
    assert_eq!(code, Some(2), "an unparseable source exits 2; stderr {err}");
    assert_eq!(
        sites(&report["unparseable"])
            .into_iter()
            .map(|(f, _, r)| (f, r))
            .collect::<Vec<_>>(),
        [(
            "crates/forl-store/src/lib.rs".to_string(),
            "file_unparseable".to_string()
        )]
    );

    let mut i = Inputs::at(fixture("honest"));
    i.refusals = fixture("refusals_malformed.toml");
    let (code, report, err) = lint(&i);
    log(
        "unparseable_and_unreadable_inputs",
        "malformed registry",
        code,
        json!({"report": report}),
    );
    assert_eq!(code, Some(2), "a malformed registry exits 2; stderr {err}");
    assert_eq!(report["unparseable"][0]["rule"], "registry_unparseable");

    let mut i = Inputs::at(fixture("honest"));
    i.aliases = fixture("absent_aliases.toml");
    let (code, report, err) = lint(&i);
    log(
        "unparseable_and_unreadable_inputs",
        "absent registry",
        code,
        json!({"report": report}),
    );
    assert_eq!(
        code,
        Some(5),
        "an unreadable registry exits 5; stderr {err}"
    );
    assert_eq!(report["unreadable"][0]["rule"], "registry_unreadable");

    let mut i = Inputs::at(fixture("honest"));
    i.catalogue = fixture("absent_catalogue.rs");
    let (code, report, _) = lint(&i);
    assert_eq!(code, Some(5), "an unreadable catalogue exits 5");
    assert_eq!(report["unreadable"][0]["rule"], "catalogue_unreadable");
}

/// The registry rules: a fix that prescribes a clamp, and an exit outside its family rule without a listed
/// exception, are findings at their row's or subcase's header. A listed exception, and a word that only contains
/// `clamp`, are clean. The fixture marks each expected finding with a `# FINDING <rule>` line before the header.
/// The planted registry also leaves the live catalogue stale, and the honest tree's sites stay clean against it.
#[test]
fn registry_rules_are_reported_exactly() {
    const NAME: &str = "refusals_rules_planted.toml";
    let planted = fixture(NAME);
    let text = std::fs::read_to_string(&planted).expect("read the planted registry");
    let want: BTreeSet<(u64, String)> = text
        .lines()
        .enumerate()
        .filter_map(|(ix, l)| {
            l.strip_prefix("# FINDING ")
                .map(|rule| (ix as u64 + 2, rule.trim().to_string()))
        })
        .collect();
    let mut i = Inputs::at(fixture("honest"));
    i.refusals = planted;
    let (code, report, err) = lint(&i);
    let all = sites(&report["findings"]);
    let got: BTreeSet<(u64, String)> = all
        .iter()
        .filter(|(f, _, _)| f.ends_with(NAME))
        .map(|(_, l, r)| (*l, r.clone()))
        .collect();
    let rest: BTreeSet<&str> = all
        .iter()
        .filter(|(f, _, _)| !f.ends_with(NAME))
        .map(|(_, _, r)| r.as_str())
        .collect();
    log(
        "registry_rules_are_reported_exactly",
        "lint refusals (planted registry)",
        code,
        json!({"want": want, "got": got, "rest": rest}),
    );
    assert_eq!(want.len(), 5, "the fixture's marked findings");
    assert_eq!(got, want, "registry findings; stderr {err}");
    assert_eq!(
        rest,
        BTreeSet::from(["catalogue_stale"]),
        "only the catalogue is stale; the honest sites stay clean"
    );
    assert_eq!(code, Some(8), "stderr {err}");
    assert_eq!(report["catalogue"]["fresh"], false);
    assert_eq!(report["unparseable"], json!([]));
}

/// The live tree: every code and subcase the crates use is registered, no alias or retired code is reissued, and
/// the catalogue is fresh. The raiser findings stay open: the material crates raise codes from crates that §60.9's
/// Owner cells do not list (BD-031 comment of 2026-12-02), and resolving them needs the lead's ruling (extend the
/// Owner cells, or re-attribute in the crates). This test logs them and asserts that they are the only open kind.
#[test]
fn live_tree_registration_is_clean() {
    let (code, report, err) = lint(&Inputs::at(root()));
    let findings = sites(&report["findings"]);
    let rules: BTreeSet<&str> = findings.iter().map(|(_, _, r)| r.as_str()).collect();
    log(
        "live_tree_registration_is_clean",
        "lint refusals (live tree)",
        code,
        json!({"findings": findings.len(), "rules": rules, "note_counts": report["note_counts"],
               "sites": report["sites"], "files": report["files"]}),
    );
    assert!(
        rules.iter().all(|r| *r == "unregistered_raiser"),
        "only raiser findings are open on the live tree: {rules:?}; stderr {err}"
    );
    assert_eq!(
        code,
        Some(if findings.is_empty() { 0 } else { 8 }),
        "stderr {err}"
    );
    assert_eq!(report["catalogue"]["fresh"], true);
    assert_eq!(report["unparseable"], json!([]));
    assert_eq!(report["unreadable"], json!([]));
    let crates: BTreeSet<String> = report["crates"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c.as_str().map(str::to_string))
        .collect();
    for c in [
        "forl-types",
        "forl-store",
        "forl-balance",
        "forl-unitops",
        "xtask",
    ] {
        assert!(crates.contains(c), "{c} is linted: {crates:?}");
    }
}
