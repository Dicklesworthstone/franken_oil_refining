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
    // 18 = the original 15 plus BD-029's three: forl-types' 511, 902 and 505 subcases raised from forl-store.
    assert_eq!(want_findings.len(), 18, "the fixture's marked findings");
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

/// BD-031: "The P3R raise sites are registered ...: 112 `grade_token_bare_name` (raiser `forl-types`) and xtask
/// `check-licence` for the 508 `check_licence_taint`, 509 `check_licence_no_fit` and 512 `check_licence_pack_refused`
/// subcases; a planted 112 from `forl-tankage` and a planted 508 from another xtask command fail INV-OWN-07". The live
/// registry scopes the three `check_licence_*` subcases to xtask's `check-licence` command. In the fixture
/// (`tests/fixtures/bd_031/commands`), forl-types raises 112, `check-licence` raises all three subcases (one from its
/// submodule `check_licence/walk.rs`), and `archive-verify` raises 506 `scratch_store_designated`, which names xtask
/// with no command: all pass. forl-tankage's 112 and `deps-lint`'s 508 are the two marked findings.
#[test]
fn p3r_raise_sites_admit_only_their_registered_raisers() {
    let dir = fixture("commands");
    let (code, report, err) = lint(&Inputs::at(dir.clone()));
    let (want_findings, want_notes) = markers(&dir);
    log(
        "p3r_raise_sites_admit_only_their_registered_raisers",
        "lint refusals (P3R raise sites)",
        code,
        json!({"findings": report["findings"], "notes": report["notes"], "stderr": err}),
    );
    assert_eq!(code, Some(8), "the planted sites exit 8; stderr {err}");
    assert_eq!(want_findings.len(), 2, "the fixture's two marked findings");
    assert!(want_notes.is_empty());
    assert_eq!(sites(&report["findings"]), want_findings, "findings");
    assert_eq!(report["notes"], json!([]));
    assert_eq!(
        report["crates"],
        json!(["forl-tankage", "forl-types", "xtask"])
    );
    assert_eq!(
        report["files"], 7,
        "two crate roots, xtask's lib.rs and its four command modules"
    );
    assert_eq!(report["sites"], 7);
    assert!(
        err.contains(
            "xtask (deps-lint) is not a registered raiser of 508/check_licence_taint \
             (registered: [\"xtask (check-licence)\"])"
        ),
        "{err}"
    );
    assert!(
        err.contains(
            "forl-tankage is not a registered raiser of 112/grade_token_bare_name \
             (registered: [\"forl-types\"])"
        ),
        "{err}"
    );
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
    assert_eq!(want.len(), 6, "the fixture's marked findings");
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

/// The live tree: every code and subcase the crates use is registered, every raise comes from a registered raiser
/// (§60.9 erratum E-WK0-03 registered the domain crates that detect closure, basis, validity, schema and reference
/// failures themselves), no alias or retired code is reissued, and the catalogue is fresh: INV-OWN-07 exits 0.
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
        findings.is_empty(),
        "INV-OWN-07 findings on the live tree: {rules:?}; stderr {err}"
    );
    assert_eq!(code, Some(0), "stderr {err}");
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

/// §60.9's text, read from `FORL_BD032_INPUTS` when that is set (an rch worker gets no `planning/`).
fn plan_part_ix() -> String {
    let rel = "plan_parts/12_partIX.md";
    let path = match std::env::var_os("FORL_BD032_INPUTS") {
        Some(inputs) => root().join(inputs).join(rel),
        None => root().join("planning").join(rel),
    };
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The crates a Raised-by cell names, without those it names only as not existing yet ("before forl-clock exists").
fn cell_crates(cell: &str) -> BTreeSet<String> {
    let mut text = String::new();
    for (i, part) in cell.split("before ").enumerate() {
        match part.split_once(" exists") {
            Some((name, rest)) if i > 0 && !name.contains(' ') => text.push_str(rest),
            _ => text.push_str(part),
        }
        text.push(' ');
    }
    text.split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
        .filter_map(|t| match t {
            "thermo-bridge" => Some("forl-thermo-bridge".to_owned()),
            "xtask" => Some(t.to_owned()),
            t if t.starts_with("forl-") && t.len() > 5 => Some(t.to_owned()),
            _ => None,
        })
        .collect()
}

/// Whether a registered fix is the remedy a §60.9 Fix cell names (its first backticked span, or "as row NNN").
fn fix_matches(cell: &str, fix: &forl_types::FixKind, own: bool) -> bool {
    use forl_types::FixKind;
    if cell.starts_with("as row") {
        return !own;
    }
    let Some(span) = cell.split('`').nth(1) else {
        return false;
    };
    let debug = format!("{fix:?}");
    if let Some(why) = span
        .strip_prefix("Fix::None { why: \"")
        .and_then(|s| s.strip_suffix("\" }"))
    {
        return matches!(fix, FixKind::None { why: w } if *w == why);
    }
    if span == "Fix::None { why }" {
        return matches!(fix, FixKind::None { .. });
    }
    if let Some(act) = span
        .strip_prefix("HumanAct(")
        .and_then(|s| s.strip_suffix(')'))
    {
        return matches!(fix, FixKind::HumanAct { act: a } if *a == act);
    }
    if let Some(field) = span
        .strip_prefix("SupplyInput { field: ")
        .and_then(|s| s.strip_suffix(" }"))
    {
        return matches!(fix, FixKind::SupplyInput { field: f } if *f == field);
    }
    if span == "SupplyInput" || span == "NarrowClaim" {
        return debug.starts_with(span);
    }
    // ReplanAfter and SourceBinaryInteraction are templates in the registry: their arguments (`{ winner, at }`,
    // `{ pair }`) bind at the surface, never in refusals.toml (its header; FixKind carries none).
    if let Some((name, _)) = span.split_once(" {")
        && matches!(name, "ReplanAfter" | "SourceBinaryInteraction")
    {
        return debug == name;
    }
    debug == span
}

/// The crates a Raised-by cell names for the `i`th of a row's `keys`. Two scopings narrow a crate to one key: "A (B for
/// the last)" gives B to the last key and A to the others, and "A; B for `k`" gives B to `k` and A to the others.
fn key_crates(cell: &str, keys: &[&str], i: usize) -> BTreeSet<String> {
    if let Some((base, scoped)) = cell.split_once(" (")
        && let Some(last) = scoped.strip_suffix(" for the last)")
    {
        return cell_crates(if i + 1 == keys.len() { last } else { base });
    }
    if cell.contains(" for `") {
        let (mut mine, mut rest) = (Vec::new(), Vec::new());
        for part in cell.split("; ") {
            match part.split_once(" for `") {
                Some((who, k)) if k.trim_end_matches('`') == keys[i] => mine.push(who),
                Some(_) => {}
                None => rest.push(part),
            }
        }
        return cell_crates(&if mine.is_empty() { rest } else { mine }.join(" "));
    }
    cell_crates(cell)
}

/// Check the rows of §60.9's subcase table (`Key (subcase) | Code (row key) | Class | Exit | Raised by | Home | Fix`):
/// each key is registered under its code with the table's class and exit, every crate its Raised-by cell names for
/// that key among its raisers, and the remedy its Fix cell names (one of them, where the cell offers "`A` or `B`").
/// Returns the keys checked and the mismatches.
fn check_subcase_rows(rows: &[&str], unregistered: &[&str]) -> (Vec<String>, Vec<String>) {
    let catalogue = forl_types::refusal_catalogue().expect("the generated catalogue validates");
    let (mut checked, mut wrong) = (Vec::new(), Vec::new());
    for line in rows {
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        assert_eq!(
            cells.len(),
            7,
            "a subcase-table row has seven cells: {line}"
        );
        let keys: Vec<&str> = cells[0]
            .split(" (alias")
            .next()
            .unwrap()
            .split('`')
            .skip(1)
            .step_by(2)
            .collect();
        let code: u16 = cells[1][..3].parse().expect("the row's code");
        for (i, key) in keys.iter().copied().enumerate() {
            if unregistered.contains(&key) {
                assert!(
                    catalogue
                        .row(code)
                        .is_none_or(|r| r.subcases.iter().all(|s| s.key != key)),
                    "{key} is now registered: drop it from UNREGISTERED"
                );
                continue;
            }
            checked.push(format!("{code}/{key}"));
            let Some(row) = catalogue.row(code) else {
                wrong.push(format!("{code}/{key}: no row {code}"));
                continue;
            };
            let Some(sub) = row.subcases.iter().find(|s| s.key == key) else {
                wrong.push(format!("{code}/{key}: not registered"));
                continue;
            };
            if format!("{:?}", row.class) != cells[2] {
                wrong.push(format!(
                    "{code}/{key}: class {:?}, §60.9 {}",
                    row.class, cells[2]
                ));
            }
            let exit = sub.exit.unwrap_or(row.exit);
            if exit.to_string() != cells[3].trim_matches('*') {
                wrong.push(format!("{code}/{key}: exit {exit}, §60.9 {}", cells[3]));
            }
            let raisers: BTreeSet<String> = sub
                .raised_by
                .unwrap_or(row.raised_by)
                .iter()
                .map(|s| s.to_string())
                .collect();
            let named = key_crates(cells[4], &keys, i);
            if named != raisers {
                wrong.push(format!(
                    "{code}/{key}: §60.9 names {named:?}, registered {raisers:?}"
                ));
            }
            let fix = sub.fix.unwrap_or(row.fix);
            if !cells[6]
                .split(" or ")
                .any(|alternative| fix_matches(alternative, &fix, sub.fix.is_some()))
            {
                wrong.push(format!("{code}/{key}: fix {fix:?}, §60.9 {}", cells[6]));
            }
        }
    }
    (checked, wrong)
}

/// §60.9's subcase table: (the EDR rows, before `extent_drives_species_negative`; the P1 rows, from it to the end).
fn subcase_table(plan: &str) -> (Vec<&str>, Vec<&str>) {
    let lines: Vec<&str> = plan.lines().collect();
    let header = lines
        .iter()
        .position(|l| l.starts_with("| Key (subcase) | Code (row key) |"))
        .expect("§60.9's subcase table");
    let rows: Vec<&str> = lines[header + 2..]
        .iter()
        .copied()
        .take_while(|l| l.starts_with("| "))
        .collect();
    let p1 = rows
        .iter()
        .position(|l| l.starts_with("| `extent_drives_species_negative`"))
        .expect("§60.9's P1 rows");
    (rows[..p1].to_vec(), rows[p1..].to_vec())
}

/// BD-031: "Every other §60.9 P1 row is registered with its raisers, exit and fix". Reads §60.9's P1 table, from the
/// `extent_drives_species_negative` row to the table's end, and requires each key under its code with the table's
/// class and exit, every crate its Raised-by cell names among its raisers, and the remedy its Fix cell names.
#[test]
fn every_section_60_9_p1_row_is_registered() {
    let plan = plan_part_ix();
    let (_, p1) = subcase_table(&plan);
    let (checked, wrong) = check_subcase_rows(&p1, &[]);
    log(
        "every_section_60_9_p1_row_is_registered",
        "plan",
        None,
        json!({"checked": checked.len(), "wrong": wrong}),
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(checked.len() >= 69, "{checked:?}");
    assert!(checked.iter().any(|k| k == "601/same_machine_rehash"));
}

/// BD-031 Scope: "the EDR subcase keys". The same checks over §60.9's EDR rows (the subcase table above the P1 rows).
#[test]
fn every_section_60_9_edr_key_is_registered() {
    let plan = plan_part_ix();
    let (edr, _) = subcase_table(&plan);
    let (checked, wrong) = check_subcase_rows(&edr, &[]);
    log(
        "every_section_60_9_edr_key_is_registered",
        "plan",
        None,
        json!({"rows": edr.len(), "checked": checked.len(), "wrong": wrong}),
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(edr.len() >= 28 && checked.len() >= 38, "{checked:?}");
}

/// BD-031 Scope: "every §60.9 row (codes 101–957 as listed …) expanded to one row per code". Reads §60.9's code table,
/// expands each Code cell ("101–103", "107, 108", "701–707, 709–714"), and requires every code to be a registered row,
/// a tombstone (503, 504, 507) or an alias source (`FORL-REF-604`, `-708`, `-811`). A registered row's key must appear
/// in the Key cell, its class must equal the Class cell, and its exit must be the one the row states for its key
/// ("key (N)" or "key (**N**)") or else the Exit cell's.
#[test]
fn every_section_60_9_code_is_registered() {
    let plan = plan_part_ix();
    let lines: Vec<&str> = plan.lines().collect();
    let header = lines
        .iter()
        .position(|l| l.starts_with("| Code | Key | Class | Exit | Owner |"))
        .expect("§60.9's code table");
    let catalogue = forl_types::refusal_catalogue().expect("the generated catalogue validates");
    let tombstones: BTreeSet<u16> = catalogue.tombstones().map(|t| t.code).collect();
    let aliased: BTreeSet<u16> = catalogue
        .aliases()
        .filter_map(|a| a.source.strip_prefix("FORL-REF-")?.parse().ok())
        .collect();
    let (mut codes, mut wrong) = (BTreeSet::new(), Vec::new());
    for line in lines[header + 2..]
        .iter()
        .take_while(|l| l.starts_with("| "))
    {
        // A cell may hold an escaped pipe (`\|corr\|` in 205's Key cell); it is text, not a separator.
        let cells: Vec<String> = line
            .replace("\\|", "¦")
            .trim()
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().replace('*', ""))
            .collect();
        let mut here = Vec::new();
        for part in cells[0].split(", ") {
            let (a, b) = part.split_once('–').unwrap_or((part, part));
            let (a, b): (u16, u16) = (
                a.trim()
                    .parse()
                    .unwrap_or_else(|_| panic!("code {part:?} in {line}")),
                b.trim()
                    .parse()
                    .unwrap_or_else(|_| panic!("code {part:?} in {line}")),
            );
            here.extend(a..=b);
        }
        let default_exit = cells[3].chars().next().and_then(|c| c.to_digit(10));
        for code in here {
            codes.insert(code);
            let Some(row) = catalogue.row(code) else {
                if !tombstones.contains(&code) && !aliased.contains(&code) {
                    wrong.push(format!("{code}: not registered, tombstoned or aliased"));
                }
                continue;
            };
            if !cells[1].contains(row.key) {
                wrong.push(format!("{code}: key {} not in §60.9's Key cell", row.key));
            }
            if format!("{:?}", row.class) != cells[2] {
                wrong.push(format!("{code}: class {:?}, §60.9 {}", row.class, cells[2]));
            }
            let stated = cells[1].find(&format!("{} (", row.key)).and_then(|at| {
                let rest = &cells[1][at + row.key.len() + 2..];
                let digit = rest.chars().next()?.to_digit(10)?;
                matches!(rest.chars().nth(1), Some(')' | ';')).then_some(digit)
            });
            match stated.or(default_exit) {
                Some(e) if u32::from(row.exit) != e => {
                    wrong.push(format!("{code}: exit {}, §60.9 {e}", row.exit));
                }
                None => wrong.push(format!("{code}: §60.9 states no exit for {}", row.key)),
                _ => {}
            }
        }
    }
    log(
        "every_section_60_9_code_is_registered",
        "plan",
        None,
        json!({"codes": codes.len(), "rows": catalogue.rows().count(), "wrong": wrong}),
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(
        codes.len(),
        catalogue.rows().count() + tombstones.len() + aliased.len(),
        "every registered row is a §60.9 code"
    );
}

/// The crates an Owner cell names outside parentheses, in order. A cell shortens some names ("store, matdb"): a word
/// counts when it, with or without `forl-`, is a crate the catalogue names.
fn owner_cell(cell: &str, known: &BTreeSet<&str>) -> Vec<String> {
    let mut depth = 0;
    let plain: String = cell
        .chars()
        .filter(|c| {
            depth += i32::from(*c == '(') - i32::from(*c == ')');
            depth == 0
        })
        .collect();
    let mut out: Vec<String> = Vec::new();
    for word in plain.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')) {
        let name = [word.to_owned(), format!("forl-{word}")]
            .into_iter()
            .find(|n| known.contains(n.as_str()) || n.starts_with("forl-") && n == word);
        if let Some(n) = name
            && !out.contains(&n)
        {
            out.push(n);
        }
    }
    out
}

/// BD-031: "`owner` is the registry owner (the first crate in the §60.9 Owner cell) and `raised_by` the ordered Owner
/// cell". A row that shares its cell with other codes has an owner the cell names, and every crate the cell names
/// raises one of them. The listed raisers and the one listed owner are outside the cell for the reason beside them.
#[test]
fn every_section_60_9_row_follows_its_owner_cell() {
    const OUTSIDE: [(u16, &str, &str); 4] = [
        (
            505,
            "xtask",
            "the archive verifier (§69.7; P3R-R1 ruling 1)",
        ),
        (
            506,
            "xtask",
            "the archive verifier (§69.7; P3R-R1 ruling 1)",
        ),
        (
            851,
            "forl-recon",
            "§27.7 raises it for a `blame_gap` residual",
        ),
        (
            915,
            "forl-wire",
            "§62.7's lock preflight lives in forl-wire (X2-E7)",
        ),
    ];
    // A crate that the cell limits to one subcase ("forl-claim (`registration`, …)") raises no other subcase of the
    // Key cell, except this one.
    const OUTSIDE_LIMIT: [(u16, &str, &str, &str); 1] = [(
        510,
        "observation",
        "forl-ingest",
        "a read whose every observed vintage arrives after the cutoff (§49.6; BD-062)",
    )];
    // The cell names the family owner first, then says that Market never raises 802 and forl-arena emits it.
    const OWNER: [(u16, &str); 1] = [(802, "forl-arena")];
    let catalogue = forl_types::refusal_catalogue().expect("the generated catalogue validates");
    let known: BTreeSet<&str> = catalogue
        .rows()
        .flat_map(|r| {
            r.raised_by
                .iter()
                .chain(r.subcases.iter().filter_map(|s| s.raised_by).flatten())
        })
        .copied()
        .collect();
    let plan = plan_part_ix();
    let (mut rows, mut used, mut wrong) = (0, BTreeSet::new(), Vec::new());
    let (mut limits, mut used_limit) = (0, BTreeSet::new());
    for line in plan
        .lines()
        .skip_while(|l| !l.starts_with("| Code | Key | Class | Exit | Owner |"))
        .skip(2)
        .take_while(|l| l.starts_with("| "))
    {
        let line = line.replace("\\|", "¦").replace('*', "");
        let cells: Vec<&str> = line.trim().trim_matches('|').split('|').collect();
        let mut codes: Vec<u16> = Vec::new();
        for part in cells[0].trim().split(", ") {
            let (a, b) = part.split_once('–').unwrap_or((part, part));
            codes.extend(a.parse::<u16>().unwrap()..=b.parse::<u16>().unwrap());
        }
        let here: Vec<_> = codes.iter().filter_map(|c| catalogue.row(*c)).collect();
        let named = owner_cell(cells[4], &known);
        let raises = |r: &forl_types::RefusalRow, k: &str| {
            r.raised_by.contains(&k)
                || r.subcases
                    .iter()
                    .any(|s| s.raised_by.is_some_and(|x| x.contains(&k)))
        };
        let limited: Vec<(&str, &str)> = cells[4]
            .match_indices(" (`")
            .filter_map(|(at, open)| {
                let name = cells[4][..at].rsplit([' ', ';', ',']).next()?;
                let key = cells[4][at + open.len()..].split('`').next()?;
                known.contains(name).then_some((name, key))
            })
            .collect();
        for r in &here {
            for s in &r.subcases {
                if !cells[1].contains(&format!("`{}`", s.key)) {
                    continue;
                }
                for k in s.raised_by.unwrap_or(r.raised_by) {
                    let only: Vec<&str> = limited
                        .iter()
                        .filter(|(n, key)| n == k && r.subcases.iter().any(|x| x.key == *key))
                        .map(|(_, key)| *key)
                        .collect();
                    if only.is_empty() {
                        continue;
                    }
                    limits += 1;
                    if only.contains(&s.key) {
                        continue;
                    }
                    if OUTSIDE_LIMIT
                        .iter()
                        .any(|(c, key, x, _)| (*c, *key, *x) == (r.code, s.key, *k))
                    {
                        used_limit.insert((r.code, s.key, *k));
                    } else {
                        wrong.push(format!(
                            "{}/{}: {k} raises it, §60.9 limits {k} to {only:?}",
                            r.code, s.key
                        ));
                    }
                }
            }
            rows += 1;
            let shared = here.len() > 1;
            let owner_ok = OWNER.contains(&(r.code, r.owner))
                || if shared {
                    named.iter().any(|n| n == r.owner)
                } else {
                    named.first().is_some_and(|n| n == r.owner)
                };
            if !owner_ok {
                wrong.push(format!(
                    "{}: owner {}, §60.9 names {named:?}",
                    r.code, r.owner
                ));
            }
            let mut in_cell: Vec<&str> = Vec::new();
            for k in r.raised_by {
                if named.iter().any(|n| n == k) {
                    in_cell.push(k);
                } else if OUTSIDE.iter().any(|(c, x, _)| (*c, *x) == (r.code, *k)) {
                    used.insert((r.code, *k));
                } else {
                    wrong.push(format!("{}: {k} raises it, §60.9 names {named:?}", r.code));
                }
            }
            let order: Vec<&str> = named
                .iter()
                .map(String::as_str)
                .filter(|n| r.raised_by.contains(n))
                .collect();
            if !shared && in_cell != order {
                wrong.push(format!("{}: order {in_cell:?}, §60.9 {order:?}", r.code));
            }
        }
        for n in &named {
            if !here.is_empty() && !here.iter().any(|r| raises(r, n)) {
                wrong.push(format!(
                    "{}: §60.9 names {n}, which raises none",
                    cells[0].trim()
                ));
            }
        }
    }
    log(
        "every_section_60_9_row_follows_its_owner_cell",
        "plan",
        None,
        json!({"rows": rows, "limits": limits, "outside": OUTSIDE, "outside_limit": OUTSIDE_LIMIT, "owner": OWNER,
            "wrong": wrong}),
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(
        rows,
        catalogue.rows().count(),
        "every registered row is compared"
    );
    assert_eq!(
        used.len(),
        OUTSIDE.len(),
        "an exception that nothing uses is dropped: {used:?}"
    );
    assert_eq!(
        used_limit.len(),
        OUTSIDE_LIMIT.len(),
        "an exception that nothing uses is dropped: {used_limit:?}"
    );
    assert!(limits > 0, "no Owner cell limits a crate to a subcase");
}

/// The test plan's raiser cases, as a source tree written for this run: the crates §60.9 registers pass, and the ones
/// that only relay the refusal fail at the line that raises it.
#[test]
fn only_registered_crates_raise_the_foundation_codes() {
    const CASES: [(&str, u16, Option<&str>, bool); 14] = [
        ("forl-store", 505, None, true),
        ("forl-matdb", 505, None, true),
        ("forl-src", 505, None, false),
        ("forl-types", 511, Some("strict_string_parse"), true),
        ("forl-claim", 511, Some("strict_string_parse"), false),
        ("forl-types", 902, Some("canonical_decode_rejected"), true),
        ("forl-qty", 902, Some("canonical_decode_rejected"), false),
        ("forl-types", 505, Some("derived_id_mismatch"), true),
        ("forl-qty", 505, Some("derived_id_mismatch"), false),
        ("forl-registry", 902, Some("registry_load_rejected"), true),
        ("forl-src", 902, Some("registry_load_rejected"), false),
        ("forl-tankage", 209, None, true),
        ("forl-public", 513, None, true),
        ("forl-arena", 605, None, true),
    ];
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bd_031_{}", std::process::id()));
    let mut want = BTreeSet::new();
    for krate in CASES.iter().map(|c| c.0).collect::<BTreeSet<_>>() {
        let mut text = String::from("use forl_types::Refusal;\n");
        for (_, code, sub, honest) in CASES.iter().filter(|c| c.0 == krate) {
            let line = text.lines().count() as u64 + 1;
            text += &format!(
                "pub fn f{line}() {{ let _ = Refusal::new({code}, {sub:?}, {krate:?}, String::new()); }}\n"
            );
            if !honest {
                let file = format!("crates/{krate}/src/lib.rs");
                want.insert((file, line, "unregistered_raiser".to_string()));
            }
        }
        let src = dir.join("crates").join(krate).join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("lib.rs"), text).unwrap();
        let manifest =
            format!("[package]\nname = {krate:?}\nversion = \"0.0.0\"\nedition = \"2024\"\n");
        std::fs::write(src.with_file_name("Cargo.toml"), manifest).unwrap();
    }
    let (code, report, err) = lint(&Inputs::at(dir));
    log(
        "only_registered_crates_raise_the_foundation_codes",
        "lint refusals (planted raisers)",
        code,
        json!({"cases": CASES, "findings": report["findings"], "stderr": err}),
    );
    assert_eq!(sites(&report["findings"]), want, "stderr {err}");
    assert_eq!(report["sites"], CASES.len());
    assert_eq!((want.len(), code), (5, Some(8)));
}
