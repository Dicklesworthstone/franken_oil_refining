//! BD-027 acceptance tests for `xtask loc`, `registries/loc_budget.toml`, bead-size lint,
//! `CapHit` / `CeilingHit` receipts (X2 #31), P1 S1 G02-Q2 validation, and `xtask check-scope` (L-9).

use forl_registry::RegistrySchema;
use forl_registry::schemas::LocBudget;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use xtask::loc::count_rust_loc;

fn xtask_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_xtask"))
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask under repo root")
        .to_path_buf()
}

fn work_dir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("forl-bd027-{}-{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn run_xtask(args: &[&str]) -> Output {
    Command::new(xtask_bin())
        .args(args)
        .output()
        .expect("run xtask")
}

fn parse_jsonl(out: &Output) -> Vec<Value> {
    let s = String::from_utf8_lossy(&out.stdout);
    s.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad JSONL `{l}`: {e}")))
        .collect()
}

fn assert_no_forl_ref(out: &Output) {
    assert!(
        !String::from_utf8_lossy(&out.stdout).contains("FORL-REF"),
        "stdout must not contain FORL-REF"
    );
    assert!(
        !String::from_utf8_lossy(&out.stderr).contains("FORL-REF"),
        "stderr must not contain FORL-REF"
    );
}

fn rust_lines(n: usize) -> String {
    let mut s = String::new();
    for i in 0..n {
        s.push_str(&format!("pub const L_{i}: u64 = {i};\n"));
    }
    s
}

/// Write a minimal synthetic crates.toml covering the supplied `(name, layer, first, kloc_m6)` rows. The first of them
/// stands in for the planner's root.
fn write_min_crates_toml(path: &Path, rows: &[(&str, &str, &str, &str)]) {
    let mut s = String::from(
        r#"schema = "forl.crates.v1"
plan_sections = "§60.3"
upstream = []
[phases]
order = ["WK0", "M0", "M1", "M2", "M3", "M4", "M5", "M6"]
branches = { "M2-PILOT" = "M2", "M2-PUBLIC" = "M2" }
[layers]
S0 = ["S0"]
S1 = ["S0", "S1"]
K = ["S0", "K"]
E = ["S0", "S1", "K", "E"]
V = ["S0", "S1", "K", "E", "V"]
U = ["S0", "S1", "K", "E", "V", "U"]
T = ["S0", "S1", "K", "E", "V", "U", "T"]
[tiers]
order = ["K0", "K1", "K2", "K3", "K4"]
[policy]
[formats]
digest_type = "Digest32"
digest_home = "forl-types"
codec_home = "forl-types"
codec_trait_patterns = ["Canonical*"]
receipt_schema_home = "forl-wire"
[dev_rules]
rule = []
"#,
    );
    s.push_str(&format!("planner_root = \"{}\"\n", rows[0].0));
    for (name, layer, first, kloc) in rows {
        let tier = if *layer == "K" { "tier = \"K0\"\n" } else { "" };
        s.push_str(&format!(
            "\n[[crate]]\nname = \"{name}\"\nlayer = \"{layer}\"\n{tier}codename = \"Test\"\nfirst = \"{first}\"\nkloc_m6 = \"{kloc}\"\ndeps = []\n"
        ));
    }
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, s).unwrap();
}

fn write_crate_src(root: &Path, name: &str, src: &str) {
    let dir = if name == "xtask" {
        root.join("xtask")
    } else {
        root.join("crates").join(name)
    };
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
    )
    .unwrap();
    std::fs::write(dir.join("src/lib.rs"), src).unwrap();
}

fn base_budget_header(fix_budget: u64) -> String {
    format!(
        r#"schema = "forl.loc_budget.v1"
counting_rule = "rust-nonblank-noncomment-v1"
ceremony_cap_pct = 15.0
ceremony_crates = ["forl-vv", "xtask"]
bead_size_max_kloc = 3.0
fixture_bytes_budget = {fix_budget}
fixture_globs = ["tests/fixtures/**", "**/generated_fixtures/**"]

[cap_cadence]
slots_per_milestone = 2
slots = ["mid", "exit"]
schedule = "mid and exit"
"#
    )
}

#[test]
fn thresholds_79_80_100_ceiling_amendments_and_program_freeze() {
    let w = work_dir("thresholds");
    write_min_crates_toml(
        &w.join("registries/crates.toml"),
        &[("forl-alpha", "K", "M0", "0.5-2.0")],
    );
    let mk_budget = |amend: &str| {
        format!(
            r#"{}
[[crate]]
name = "forl-alpha"
planned_kloc = 1.0
ceiling_kloc = 1.15
by_phase = {{ M0 = 1.0 }}
charter = "crates/forl-alpha/CONTRACT.md"
justification = "synthetic 1.0 kLOC test budget inside 0.5-2.0"
{amend}
"#,
            base_budget_header(1024 * 1024)
        )
    };

    // 1. usage_79_honest -> no warning, exit 0.
    write_crate_src(&w, "forl-alpha", &rust_lines(790));
    std::fs::write(w.join("registries/loc_budget.toml"), mk_budget("")).unwrap();
    let o79 = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o79.status.code(), Some(0));
    assert_no_forl_ref(&o79);
    let r79 = parse_jsonl(&o79);
    assert!(
        r79.iter()
            .any(|v| v["kind"] == "crate_loc" && v["state"] == "ok")
    );
    assert!(!r79.iter().any(|v| v["kind"] == "warning"));

    // 2. usage_80_planted -> warning only, exit 0.
    write_crate_src(&w, "forl-alpha", &rust_lines(800));
    let o80 = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o80.status.code(), Some(0));
    let r80 = parse_jsonl(&o80);
    assert!(
        r80.iter()
            .any(|v| v["kind"] == "crate_loc" && v["state"] == "warn_80")
    );
    assert!(r80.iter().any(|v| v["kind"] == "warning"));

    // 3. usage_100_without_amend_planted -> exit 8.
    write_crate_src(&w, "forl-alpha", &rust_lines(1020));
    let o100 = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o100.status.code(), Some(8));
    assert_no_forl_ref(&o100);
    let r100 = parse_jsonl(&o100);
    assert!(
        r100.iter()
            .any(|v| v["kind"] == "finding" && v["rule"] == "loc/over-100-without-amend")
    );

    // 4. usage_100_with_amend_honest -> exit 0.
    let good_amend = r#"
[[amendment]]
id = "BUDGET-AMEND-001"
crate = "forl-alpha"
new_scope = "additional closure checks"
gate_served = "G-WS-01"
new_planned_kloc = 1.4
owner_approval_role = "project_owner"
"#;
    std::fs::write(w.join("registries/loc_budget.toml"), mk_budget(good_amend)).unwrap();
    let o100_ok = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o100_ok.status.code(), Some(0));

    // 5. ceiling_positive_delta_planted (115% and +LOC) -> exit 8 + CeilingHit.
    std::fs::write(w.join("registries/loc_budget.toml"), mk_budget("")).unwrap();
    write_crate_src(&w, "forl-alpha", &rust_lines(1160));
    let o_ceil_blk = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--delta",
        "forl-alpha=10",
        "--skip-bead-size",
    ]);
    assert_eq!(o_ceil_blk.status.code(), Some(8));
    let r_blk = parse_jsonl(&o_ceil_blk);
    assert!(
        r_blk
            .iter()
            .any(|v| v["kind"] == "finding" && v["rule"] == "loc/ceiling-exceeded")
    );
    assert!(r_blk.iter().any(|v| v["kind"] == "ceiling_hit"));

    // 6. ceiling_net_negative_honest (at ceiling with net LOC <= 0) -> exit 0 (program ceiling raised so only crate ceiling tested).
    let o_ceil_neg = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--delta",
        "forl-alpha=-5",
        "--program-ceiling-kloc",
        "5.0",
        "--skip-bead-size",
    ]);
    assert_eq!(o_ceil_neg.status.code(), Some(0));
    let r_neg = parse_jsonl(&o_ceil_neg);
    assert!(
        r_neg
            .iter()
            .any(|v| v["kind"] == "crate_loc" && v["state"] == "ceiling_net_negative_allowed")
    );

    // 7. ceiling_with_numbered_amend_honest -> exit 0.
    std::fs::write(w.join("registries/loc_budget.toml"), mk_budget(good_amend)).unwrap();
    let o_ceil_amend = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o_ceil_amend.status.code(), Some(0));

    // 8. amend_missing_fields_planted (missing gate_served) & duplicate BUDGET-AMEND-001 -> exit 8.
    let bad_amend = r#"
[[amendment]]
id = "BUDGET-AMEND-001"
crate = "forl-alpha"
new_scope = "more"
gate_served = ""
new_planned_kloc = 1.5
owner_approval_role = "project_owner"
"#;
    std::fs::write(w.join("registries/loc_budget.toml"), mk_budget(bad_amend)).unwrap();
    let o_bad_amend = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o_bad_amend.status.code(), Some(8));

    let dup_amend = format!("{good_amend}\n{good_amend}");
    std::fs::write(w.join("registries/loc_budget.toml"), mk_budget(&dup_amend)).unwrap();
    let o_dup_amend = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o_dup_amend.status.code(), Some(8));

    // 9. program_total_over_planted -> freeze report (exit 8).
    std::fs::write(w.join("registries/loc_budget.toml"), mk_budget(good_amend)).unwrap();
    let o_freeze = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--program-ceiling-kloc",
        "1.0",
        "--skip-bead-size",
    ]);
    assert_eq!(o_freeze.status.code(), Some(8));
    let r_frz = parse_jsonl(&o_freeze);
    assert!(
        r_frz
            .iter()
            .any(|v| v["kind"] == "finding" && v["rule"] == "loc/program-ceiling-freeze")
    );
}

#[test]
fn ceremony_cap_15pct_caphits_dedup_ceiling_hits_isolation_and_cadence_required() {
    let w = work_dir("ceremony");
    write_min_crates_toml(
        &w.join("registries/crates.toml"),
        &[
            ("forl-prod-a", "K", "M0", "1.0-5.0"),
            ("forl-prod-b", "K", "M0", "1.0-5.0"),
            ("forl-vv", "T", "M0", "cap"),
            ("xtask", "T", "WK0", "cap"),
        ],
    );
    let budget = format!(
        r#"{}
[[crate]]
name = "forl-prod-a"
planned_kloc = 1.0
ceiling_kloc = 1.15
by_phase = {{ M0 = 1.0 }}
charter = "crates/forl-prod-a/CONTRACT.md"
justification = "prod a"

[[crate]]
name = "forl-prod-b"
planned_kloc = 1.0
ceiling_kloc = 1.15
by_phase = {{ M0 = 1.0 }}
charter = "crates/forl-prod-b/CONTRACT.md"
justification = "prod b"

[[crate]]
name = "forl-vv"
planned_kloc = 2.0
ceiling_kloc = 2.3
by_phase = {{ M0 = 2.0 }}
charter = "crates/forl-vv/CONTRACT.md"
justification = "ceremony vv"

[[crate]]
name = "xtask"
planned_kloc = 2.0
ceiling_kloc = 2.3
by_phase = {{ WK0 = 2.0 }}
charter = "xtask/CONTRACT.md"
justification = "ceremony xtask"
"#,
        base_budget_header(1024 * 1024)
    );
    std::fs::write(w.join("registries/loc_budget.toml"), &budget).unwrap();
    let cap_file = w.join("cap_hits.jsonl");

    // 1. ceremony_15pct_honest / caphit_exactly_15_honest: 150 / 1000 = 15.0% exact -> pass, 0 CapHit!
    write_crate_src(&w, "forl-prod-a", &rust_lines(425));
    write_crate_src(&w, "forl-prod-b", &rust_lines(425));
    write_crate_src(&w, "forl-vv", &rust_lines(75));
    write_crate_src(&w, "xtask", &rust_lines(75));
    let o15 = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--milestone",
        "M1",
        "--slot",
        "mid",
        "--commit",
        "aaaa",
        "--cap-hits",
        cap_file.to_str().unwrap(),
        "--skip-bead-size",
    ]);
    assert_eq!(o15.status.code(), Some(0));
    assert!(!cap_file.exists(), "15.0% exact must emit zero CapHit");

    // 2. ceremony_16pct_planted + caphit_repeat_slot_honest: 154/1000 = 15.4% -> 1 CapHit for (M1, mid) even after 3 readings!
    write_crate_src(&w, "forl-prod-a", &rust_lines(423));
    write_crate_src(&w, "forl-prod-b", &rust_lines(423));
    write_crate_src(&w, "forl-vv", &rust_lines(77));
    write_crate_src(&w, "xtask", &rust_lines(77));
    for sha in ["c001", "c002", "c003"] {
        let o = run_xtask(&[
            "loc",
            "--root",
            w.to_str().unwrap(),
            "--milestone",
            "M1",
            "--slot",
            "mid",
            "--commit",
            sha,
            "--cap-hits",
            cap_file.to_str().unwrap(),
            "--skip-bead-size",
        ]);
        assert_eq!(o.status.code(), Some(8));
        let rows = parse_jsonl(&o);
        assert!(
            rows.iter()
                .any(|v| v["kind"] == "finding" && v["rule"] == "loc/ceremony-cap-exceeded")
        );
    }
    let lines_after_3: Vec<String> = std::fs::read_to_string(&cap_file)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(
        lines_after_3.len(),
        1,
        "3 readings of same slot must produce 1 CapHit"
    );

    // 3. caphit_two_scheduled_planted: second slot `exit` at 16% -> 2 distinct CapHits in M1.
    write_crate_src(&w, "forl-prod-a", &rust_lines(420));
    write_crate_src(&w, "forl-prod-b", &rust_lines(420));
    write_crate_src(&w, "forl-vv", &rust_lines(80));
    write_crate_src(&w, "xtask", &rust_lines(80));
    let o_exit = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--milestone",
        "M1",
        "--slot",
        "exit",
        "--commit",
        "c004",
        "--cap-hits",
        cap_file.to_str().unwrap(),
        "--skip-bead-size",
    ]);
    assert_eq!(o_exit.status.code(), Some(8));
    let hdr = parse_jsonl(&o_exit)
        .into_iter()
        .find(|v| v["kind"] == "header")
        .unwrap();
    assert_eq!(hdr["cap_hits_in_milestone"], 2);

    // 4. ceiling_hits_not_caphit_honest: two prod crates hit 115% ceiling while ceremony = 12% -> 2 CeilingHits, 0 CapHit.
    let cap_file2 = w.join("cap_hits_2.jsonl");
    let ceil_file = w.join("ceiling_hits.jsonl");
    write_crate_src(&w, "forl-prod-a", &rust_lines(1160));
    write_crate_src(&w, "forl-prod-b", &rust_lines(1160));
    write_crate_src(&w, "forl-vv", &rust_lines(150));
    write_crate_src(&w, "xtask", &rust_lines(150));
    let o_ch = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--milestone",
        "M1",
        "--slot",
        "mid",
        "--commit",
        "c005",
        "--cap-hits",
        cap_file2.to_str().unwrap(),
        "--ceiling-hits",
        ceil_file.to_str().unwrap(),
        "--skip-bead-size",
    ]);
    assert_eq!(o_ch.status.code(), Some(8));
    assert!(!cap_file2.exists(), "CeilingHits must never emit a CapHit");
    assert_eq!(
        std::fs::read_to_string(&ceil_file).unwrap().lines().count(),
        2
    );

    // 5. cap_cadence_missing_planted -> refused at load (exit 2).
    let no_cadence = budget.split("[cap_cadence]").next().unwrap().to_string()
        + "\n[[crate]]\nname = \"forl-prod-a\"\nplanned_kloc = 1.0\nceiling_kloc = 1.15\nby_phase = { M0 = 1.0 }\ncharter = \"c\"\njustification = \"j\"\n";
    let bad_path = w.join("no_cadence.toml");
    std::fs::write(&bad_path, no_cadence).unwrap();
    let o_nc = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--budget",
        bad_path.to_str().unwrap(),
        "--skip-bead-size",
    ]);
    assert_eq!(o_nc.status.code(), Some(2));
    assert_no_forl_ref(&o_nc);
}

#[test]
fn validation_g02_q2_bead_size_fixtures_and_counting_properties() {
    let w = work_dir("validation_and_beads");
    write_min_crates_toml(
        &w.join("registries/crates.toml"),
        &[("forl-big", "K", "M1", "10.0-14.0")],
    );
    write_crate_src(&w, "forl-big", &rust_lines(100));

    // P1 S1 G02-Q2: missing planned, missing justification, out-of-range, and by_phase mismatch all exit 8 BEFORE thresholds.
    let cases = [
        (
            "no_planned",
            "ceiling_kloc = 13.8\nby_phase = { M1 = 12.0 }\ncharter = \"c\"\njustification = \"j\"",
        ),
        (
            "no_just",
            "planned_kloc = 12.0\nceiling_kloc = 13.8\nby_phase = { M1 = 12.0 }\ncharter = \"c\"\njustification = \"\"",
        ),
        (
            "out_of_range",
            "planned_kloc = 20.0\nceiling_kloc = 23.0\nby_phase = { M1 = 20.0 }\ncharter = \"c\"\njustification = \"too high\"",
        ),
        (
            "by_phase_mismatch",
            "planned_kloc = 12.0\nceiling_kloc = 13.8\nby_phase = { M1 = 10.0 }\ncharter = \"c\"\njustification = \"bad sum\"",
        ),
    ];
    for (tag, body) in cases {
        let p = w.join(format!("{tag}.toml"));
        std::fs::write(
            &p,
            format!(
                "{}\n[[crate]]\nname = \"forl-big\"\n{body}\n",
                base_budget_header(1000)
            ),
        )
        .unwrap();
        let o = run_xtask(&[
            "loc",
            "--root",
            w.to_str().unwrap(),
            "--budget",
            p.to_str().unwrap(),
            "--skip-bead-size",
        ]);
        assert_eq!(o.status.code(), Some(8), "case `{tag}` must exit 8");
        assert_no_forl_ref(&o);
    }

    // Honest 12.0 kLOC budget for bead-size lint tests.
    let good_budget = format!(
        "{}\n[[crate]]\nname = \"forl-big\"\nplanned_kloc = 12.0\nceiling_kloc = 13.8\nby_phase = {{ M1 = 12.0 }}\ncharter = \"crates/forl-big/CONTRACT.md\"\njustification = \"valid 12 kLOC\"\n",
        base_budget_header(200)
    );
    std::fs::write(w.join("registries/loc_budget.toml"), &good_budget).unwrap();

    // twelve_kloc_single_bead_planted + epic_not_counted (1 task + 4 epics => denominator = 1 => 12/1 > 3 => exit 8).
    let iss_1 = w.join("issues_1.jsonl");
    std::fs::write(
        &iss_1,
        concat!(
            "{\"id\":\"b1\",\"external_ref\":\"BD-901\",\"title\":\"BD-901 task\",\"issue_type\":\"task\",\"labels\":[\"crate:forl-big\",\"phase:M1\"]}\n",
            "{\"id\":\"e1\",\"external_ref\":\"BD-900\",\"title\":\"EPIC 1\",\"issue_type\":\"epic\",\"labels\":[\"crate:forl-big\",\"phase:M1\"]}\n",
            "{\"id\":\"e2\",\"external_ref\":\"BD-902\",\"title\":\"EPIC 2\",\"issue_type\":\"epic\",\"labels\":[\"crate:forl-big\",\"phase:M1\"]}\n",
            "{\"id\":\"e3\",\"external_ref\":\"BD-903\",\"title\":\"EPIC 3\",\"issue_type\":\"epic\",\"labels\":[\"crate:forl-big\",\"phase:M1\"]}\n",
            "{\"id\":\"e4\",\"external_ref\":\"BD-904\",\"title\":\"EPIC 4\",\"issue_type\":\"epic\",\"labels\":[\"crate:forl-big\",\"phase:M1\"]}\n"
        ),
    )
    .unwrap();
    let o_1 = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--issues",
        iss_1.to_str().unwrap(),
    ]);
    assert_eq!(o_1.status.code(), Some(8));
    assert!(
        parse_jsonl(&o_1)
            .iter()
            .any(|v| v["kind"] == "finding" && v["rule"] == "loc/bead-size-exceeded")
    );

    // split_into_four_honest (12 / 4 = 3.0 <= 3.0 -> exit 0).
    let iss_4 = w.join("issues_4.jsonl");
    std::fs::write(
        &iss_4,
        concat!(
            "{\"id\":\"b1\",\"external_ref\":\"BD-901.1\",\"title\":\"slice 1\",\"issue_type\":\"task\",\"labels\":[\"crate:forl-big\",\"phase:M1\"]}\n",
            "{\"id\":\"b2\",\"external_ref\":\"BD-901.2\",\"title\":\"slice 2\",\"issue_type\":\"task\",\"labels\":[\"crate:forl-big\",\"phase:M1\"]}\n",
            "{\"id\":\"b3\",\"external_ref\":\"BD-901.3\",\"title\":\"slice 3\",\"issue_type\":\"task\",\"labels\":[\"crate:forl-big\",\"phase:M1\"]}\n",
            "{\"id\":\"b4\",\"external_ref\":\"BD-901.4\",\"title\":\"slice 4\",\"issue_type\":\"task\",\"labels\":[\"crate:forl-big\",\"phase:M1\"]}\n"
        ),
    )
    .unwrap();
    let o_4 = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--issues",
        iss_4.to_str().unwrap(),
    ]);
    assert_eq!(o_4.status.code(), Some(0));

    // bead_without_owned_crate_planted -> exit 8.
    let iss_nocrate = w.join("issues_nocrate.jsonl");
    std::fs::write(
        &iss_nocrate,
        format!(
            "{}{}",
            std::fs::read_to_string(&iss_4).unwrap(),
            "{\"id\":\"orphan\",\"external_ref\":\"BD-999\",\"title\":\"no crate\",\"issue_type\":\"task\",\"labels\":[\"phase:M1\"]}\n"
        ),
    )
    .unwrap();
    let o_nc = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--issues",
        iss_nocrate.to_str().unwrap(),
    ]);
    assert_eq!(o_nc.status.code(), Some(8));
    assert!(
        parse_jsonl(&o_nc)
            .iter()
            .any(|v| v["kind"] == "finding" && v["rule"] == "loc/bead-without-owned-crate")
    );

    // generated_fixtures_excluded: large fixture file under crates/forl-big/src/generated_fixtures/ does NOT inflate crate LOC,
    // but DOES count against fixture_bytes_budget (200 bytes -> fails loc/fixture-bytes-exceeded!).
    let fix_dir = w.join("crates/forl-big/src/generated_fixtures");
    std::fs::create_dir_all(&fix_dir).unwrap();
    std::fs::write(fix_dir.join("big.rs"), rust_lines(500)).unwrap();
    let o_fix = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--issues",
        iss_4.to_str().unwrap(),
    ]);
    assert_eq!(o_fix.status.code(), Some(8));
    let rows_fix = parse_jsonl(&o_fix);
    let crate_row = rows_fix
        .iter()
        .find(|v| v["kind"] == "crate_loc" && v["crate"] == "forl-big")
        .unwrap();
    assert_eq!(
        crate_row["counted_loc"], 100,
        "generated fixture must not add to crate LOC"
    );
    assert!(
        rows_fix
            .iter()
            .any(|v| v["kind"] == "finding" && v["rule"] == "loc/fixture-bytes-exceeded")
    );

    // Property: comment-only & blank-line changes never alter counted LOC; adding code is monotone.
    let base = "pub fn a() -> u64 {\n    let s = \"// inside string\";\n    s.len() as u64\n}\n";
    let base_n = count_rust_loc(base);
    assert_eq!(base_n, 4);
    let commented = format!(
        "// header comment\n\n/* outer /* nested */ comment */\n{base}\n   // trailing\n\n"
    );
    assert_eq!(count_rust_loc(&commented), base_n);
    let more = format!("{commented}pub fn b() -> u64 {{ 1 }}\n");
    assert!(count_rust_loc(&more) > base_n);
}

#[test]
fn check_scope_l9_forbid_imports_reexport_unmapped_ambiguous_malformed_and_live_workspace() {
    // 1. forl-opt fixture: checker forbids backend (BD-129 rule); direct import fails, backend->checker passes!
    let w = work_dir("scope_opt");
    let opt = w.join("crates/forl-opt");
    std::fs::create_dir_all(opt.join("src/checker")).unwrap();
    std::fs::create_dir_all(opt.join("src/backend")).unwrap();
    std::fs::write(
        opt.join("Cargo.toml"),
        "[package]\nname = \"forl-opt\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("CONTRACT.md"),
        "# forl-opt\n\n```charter\nfamilies = [\n  { name = \"root\", paths = [\"src/lib.rs\"] },\n  { name = \"checker\", paths = [\"src/checker/**\"], forbid_imports = [\"backend\"] },\n  { name = \"backend\", paths = [\"src/backend/**\"] },\n  { name = \"neutral\", paths = [\"src/neutral.rs\"] },\n]\n```\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/lib.rs"),
        "pub mod backend;\npub mod checker;\npub mod neutral;\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/backend/mod.rs"),
        "pub fn scale(x: f64) -> f64 { x }\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/checker/mod.rs"),
        "use crate::backend::scale;\npub fn verify(x: f64) -> f64 { scale(x) }\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/neutral.rs"),
        "pub fn id(x: f64) -> f64 { x }\n",
    )
    .unwrap();

    let o_dir = run_xtask(&["check-scope", "--root", w.to_str().unwrap()]);
    assert_eq!(o_dir.status.code(), Some(8));
    assert_no_forl_ref(&o_dir);
    let r_dir = parse_jsonl(&o_dir);
    assert!(r_dir.iter().any(|v| {
        v["kind"] == "finding"
            && v["rule"] == "L-9/forbidden-import"
            && v["from_family"] == "checker"
            && v["to_family"] == "backend"
    }));

    // 2. Reverse direction (backend -> checker, not forbidden) passes cleanly (exit 0)!
    std::fs::write(
        opt.join("src/checker/mod.rs"),
        "pub fn verify(x: f64) -> f64 { x }\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/backend/mod.rs"),
        "use crate::checker::verify;\npub fn scale(x: f64) -> f64 { verify(x) }\n",
    )
    .unwrap();
    let o_rev = run_xtask(&["check-scope", "--root", w.to_str().unwrap()]);
    assert_eq!(o_rev.status.code(), Some(0));

    // 3. scope_reexport_planted: checker reaches backend through neutral `pub use` -> exit 8!
    std::fs::write(
        opt.join("src/backend/mod.rs"),
        "pub fn scale(x: f64) -> f64 { x }\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/neutral.rs"),
        "pub use crate::backend::scale;\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/checker/mod.rs"),
        "use crate::neutral::scale;\npub fn verify(x: f64) -> f64 { scale(x) }\n",
    )
    .unwrap();
    let o_re = run_xtask(&["check-scope", "--root", w.to_str().unwrap()]);
    assert_eq!(o_re.status.code(), Some(8));
    assert!(parse_jsonl(&o_re).iter().any(|v| {
        v["kind"] == "finding"
            && v["rule"] == "L-9/forbidden-import"
            && v["from_family"] == "checker"
            && v["to_family"] == "backend"
    }));

    // 3b. Glob re-export (`pub use crate::backend::*;` in neutral) -> caught!
    //     Meanwhile a local variable `let backend = 1;` and sibling root glob item do NOT false-positive!
    std::fs::write(opt.join("src/neutral.rs"), "pub use crate::backend::*;\n").unwrap();
    let o_glob_re = run_xtask(&["check-scope", "--root", w.to_str().unwrap()]);
    assert_eq!(o_glob_re.status.code(), Some(8));
    assert!(parse_jsonl(&o_glob_re).iter().any(|v| {
        v["kind"] == "finding"
            && v["rule"] == "L-9/forbidden-import"
            && v["from_family"] == "checker"
            && v["to_family"] == "backend"
    }));
    std::fs::write(
        opt.join("src/neutral.rs"),
        "pub fn safe_helper(x: f64) -> f64 { x }\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/lib.rs"),
        "pub mod backend;\npub mod checker;\npub mod neutral;\npub use backend::*;\npub use neutral::*;\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/checker/mod.rs"),
        "use crate::safe_helper;\npub fn verify(x: f64) -> f64 { let backend = safe_helper(x); backend }\n",
    )
    .unwrap();
    let o_no_fp = run_xtask(&["check-scope", "--root", w.to_str().unwrap()]);
    assert_eq!(
        o_no_fp.status.code(),
        Some(0),
        "sibling glob item & local variable named `backend` must not false-positive:\n{}",
        String::from_utf8_lossy(&o_no_fp.stderr)
    );

    // 4. scope_unmapped_module_planted -> exit 8.
    std::fs::write(
        opt.join("src/checker/mod.rs"),
        "pub fn verify(x: f64) -> f64 { x }\n",
    )
    .unwrap();
    std::fs::write(opt.join("src/smuggled.rs"), "pub fn sneak() {}\n").unwrap();
    let o_unm = run_xtask(&["check-scope", "--root", w.to_str().unwrap()]);
    assert_eq!(o_unm.status.code(), Some(8));
    assert!(
        parse_jsonl(&o_unm)
            .iter()
            .any(|v| v["kind"] == "finding" && v["rule"] == "L-9/unmapped-module")
    );
    std::fs::remove_file(opt.join("src/smuggled.rs")).unwrap();

    // 5. scope_two_families_planted -> exit 6 (ambiguous).
    std::fs::write(
        opt.join("CONTRACT.md"),
        "# dup\n\n```charter\nfamilies = [\n  { name = \"a\", paths = [\"src/**/*.rs\"] },\n  { name = \"b\", paths = [\"src/lib.rs\"] },\n]\n```\n",
    )
    .unwrap();
    let o_amb = run_xtask(&["check-scope", "--root", w.to_str().unwrap()]);
    assert_eq!(o_amb.status.code(), Some(6));
    assert_no_forl_ref(&o_amb);

    // 6. scope_malformed_charter -> exit 2; missing CONTRACT.md -> exit 5.
    std::fs::write(
        opt.join("CONTRACT.md"),
        "# bad\n\n```charter\nnot = [toml\n```\n",
    )
    .unwrap();
    let o_bad = run_xtask(&["check-scope", "--root", w.to_str().unwrap()]);
    assert_eq!(o_bad.status.code(), Some(2));
    assert_no_forl_ref(&o_bad);

    std::fs::remove_file(opt.join("CONTRACT.md")).unwrap();
    let o_miss = run_xtask(&["check-scope", "--root", w.to_str().unwrap()]);
    assert_eq!(o_miss.status.code(), Some(5));
    assert!(
        String::from_utf8_lossy(&o_miss.stderr).contains("crates/forl-opt/CONTRACT.md"),
        "a crate without a contract is named: {}",
        String::from_utf8_lossy(&o_miss.stderr)
    );
    assert_no_forl_ref(&o_miss);

    // 7. scope_honest_wk0: live workspace passes `xtask check-scope` cleanly (exit 0)!
    let o_live = run_xtask(&["check-scope", "--root", repo_root().to_str().unwrap()]);
    assert_eq!(
        o_live.status.code(),
        Some(0),
        "live workspace check-scope failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&o_live.stdout),
        String::from_utf8_lossy(&o_live.stderr)
    );
    assert_no_forl_ref(&o_live);

    // 8. Live `registries/loc_budget.toml` parses cleanly through `forl_registry::schemas::LocBudget` (75 crates).
    let live_bytes = std::fs::read(repo_root().join("registries/loc_budget.toml")).unwrap();
    let parsed = LocBudget::parse(&live_bytes).expect("live registries/loc_budget.toml must parse");
    assert_eq!(parsed.crates.len(), 75);
}

#[test]
fn round4_hardening_char_literals_amend_warn_by_phase_block_scope_path_attr_and_schema_errors() {
    use forl_registry::ErrorKind;
    use xtask::check_scope::glob_match;

    // 1. count_rust_loc must NOT open a fake string literal on `'"'`, `b'"'`, `'\''`, lifetimes `'a`,
    //    or identifier suffixes before `"`, so following comments & blank lines are excluded accurately!
    let src_with_quote_char = concat!(
        "pub fn lexer<'a>(s: &'a str) -> bool {\n",
        "    let a = '\"';\n",
        "    let b = b'\"';\n",
        "    let c = '\\'';\n",
        "    let d = '\\u{00_00_22}';\n",
        "    // comment after char-quote must NOT be counted!\n",
        "\n",
        "    /* block comment after char-quote\n",
        "       spanning two lines */\n",
        "    let r = r#\"// not a comment\"#;\n",
        "    a == '\"' && b == b'\"' && c == '\\'' && d == '\"' && !r.is_empty() && !s.is_empty()\n",
        "}\n",
    );
    assert_eq!(
        count_rust_loc(src_with_quote_char),
        8,
        "char literals containing quotes must not swallow subsequent comments/blank lines"
    );

    // 2. LocBudget::parse emits ErrorKind::SchemaVersion on bad schema & rejects empty `crate = []`.
    let bad_schema = base_budget_header(100).replace("forl.loc_budget.v1", "forl.loc_budget.v99")
        + "\n[[crate]]\nname = \"x\"\nplanned_kloc = 1.0\nceiling_kloc = 1.15\nby_phase = { WK0 = 1.0 }\ncharter = \"c\"\njustification = \"j\"\n";
    let err_schema = LocBudget::parse(bad_schema.as_bytes()).unwrap_err();
    assert!(
        matches!(err_schema.kind, ErrorKind::SchemaVersion { .. }),
        "expected SchemaVersion, got {:?}",
        err_schema.kind
    );
    let missing_crates = base_budget_header(100);
    let err_missing = LocBudget::parse(missing_crates.as_bytes()).unwrap_err();
    assert!(
        matches!(err_missing.kind, ErrorKind::MissingField),
        "expected MissingField, got {:?}",
        err_missing.kind
    );
    let empty_crates = format!("crate = []\n{}", base_budget_header(100));
    let err_empty = LocBudget::parse(empty_crates.as_bytes()).unwrap_err();
    assert!(
        matches!(
            err_empty.kind,
            ErrorKind::Invariant {
                rule: "loc_budget/empty"
            }
        ),
        "expected loc_budget/empty, got {:?}",
        err_empty.kind
    );

    // 3. `loc` validation: unknown phase in `by_phase`, allocation before `first`, duplicate `crate:*` label
    //    on one bead not double-counting, amended crate still warning at >= 80% of new planned, and bad `--base` -> exit 5.
    let w = work_dir("r4_loc");
    write_min_crates_toml(
        &w.join("registries/crates.toml"),
        &[("forl-late", "K", "M2", "1.0-12.0")],
    );
    write_crate_src(&w, "forl-late", &rust_lines(100));

    let bad_phase = format!(
        "{}\n[[crate]]\nname = \"forl-late\"\nplanned_kloc = 2.0\nceiling_kloc = 2.3\nby_phase = {{ BOGUS = 2.0 }}\ncharter = \"c\"\njustification = \"j\"\n",
        base_budget_header(1024)
    );
    std::fs::write(w.join("registries/loc_budget.toml"), bad_phase).unwrap();
    let o_bp = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o_bp.status.code(), Some(8));
    assert!(
        parse_jsonl(&o_bp)
            .iter()
            .any(|v| v["rule"] == "loc/by-phase-unknown-phase")
    );

    let early_phase = format!(
        "{}\n[[crate]]\nname = \"forl-late\"\nplanned_kloc = 2.0\nceiling_kloc = 2.3\nby_phase = {{ M0 = 1.0, M2 = 1.0 }}\ncharter = \"c\"\njustification = \"j\"\n",
        base_budget_header(1024)
    );
    std::fs::write(w.join("registries/loc_budget.toml"), early_phase).unwrap();
    let o_ep = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o_ep.status.code(), Some(8));
    assert!(
        parse_jsonl(&o_ep)
            .iter()
            .any(|v| v["rule"] == "loc/by-phase-before-first")
    );

    // Duplicate `crate:forl-late` label on one bead must count as 1 owner (6.0/1 = 6.0 > 3.0 -> exit 8).
    let valid_6k = format!(
        "{}\n[[crate]]\nname = \"forl-late\"\nplanned_kloc = 6.0\nceiling_kloc = 6.9\nby_phase = {{ M2 = 6.0 }}\ncharter = \"c\"\njustification = \"j\"\n",
        base_budget_header(1024)
    );
    std::fs::write(w.join("registries/loc_budget.toml"), &valid_6k).unwrap();
    let dup_label_iss = w.join("dup_label.jsonl");
    std::fs::write(
        &dup_label_iss,
        "{\"id\":\"b1\",\"external_ref\":\"BD-700\",\"title\":\"dup labels\",\"issue_type\":\"task\",\"labels\":[\"crate:forl-late\",\"crate:forl-late\",\"phase:M2\"]}\n",
    )
    .unwrap();
    let o_dl = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--issues",
        dup_label_iss.to_str().unwrap(),
    ]);
    assert_eq!(o_dl.status.code(), Some(8));
    assert!(
        parse_jsonl(&o_dl)
            .iter()
            .any(|v| v["rule"] == "loc/bead-size-exceeded")
    );

    // Amended crate at 85% of new planned (e.g. planned 1.0 -> amended 1.5, counted 1280 = 85.3%) MUST emit a warning!
    let amended_budget = format!(
        "{}\n[[crate]]\nname = \"forl-late\"\nplanned_kloc = 1.0\nceiling_kloc = 1.15\nby_phase = {{ M2 = 1.0 }}\ncharter = \"c\"\njustification = \"j\"\n\n[[amendment]]\nid = \"BUDGET-AMEND-001\"\ncrate = \"forl-late\"\nnew_scope = \"expanded scope\"\ngate_served = \"G-WS-01\"\nnew_planned_kloc = 1.5\nowner_approval_role = \"project_owner\"\n",
        base_budget_header(1024)
    );
    std::fs::write(w.join("registries/loc_budget.toml"), amended_budget).unwrap();
    write_crate_src(&w, "forl-late", &rust_lines(1280));
    let o_aw = run_xtask(&["loc", "--root", w.to_str().unwrap(), "--skip-bead-size"]);
    assert_eq!(o_aw.status.code(), Some(0));
    assert!(
        parse_jsonl(&o_aw).iter().any(|v| v["kind"] == "warning"),
        "amended crate >= 80% of new planned must still emit warning"
    );

    // Non-existent `--base` must exit 5 (unreadable), never silently zero-delta.
    let o_base = run_xtask(&[
        "loc",
        "--root",
        w.to_str().unwrap(),
        "--base",
        w.join("does_not_exist").to_str().unwrap(),
        "--skip-bead-size",
    ]);
    assert_eq!(o_base.status.code(), Some(5));

    // 4. `check-scope`: `self::super::backend::scale`, `#[path = "../backend/mod.rs"] mod sneaky;`,
    //    function-local alias scoping (no leak to sibling fn), and polynomial `glob_match` on repeated `**`.
    assert!(!glob_match(
        "**/**/**/**/**/**/**/nope.rs",
        "a/b/c/d/e/f/g/h/i/j/k/l/m/n/o/p/q/r/s/t/u.rs"
    ));

    let ws = work_dir("r4_scope");
    let opt = ws.join("crates/forl-opt");
    std::fs::create_dir_all(opt.join("src/checker")).unwrap();
    std::fs::create_dir_all(opt.join("src/backend")).unwrap();
    std::fs::write(
        opt.join("Cargo.toml"),
        "[package]\nname = \"forl-opt\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("CONTRACT.md"),
        "# forl-opt\n\n```charter\nfamilies = [\n  { name = \"root\", paths = [\"src/lib.rs\"] },\n  { name = \"checker\", paths = [\"src/checker/**\"], forbid_imports = [\"backend\"] },\n  { name = \"backend\", paths = [\"src/backend/**\"] },\n  { name = \"neutral\", paths = [\"src/neutral.rs\"] },\n]\n```\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/lib.rs"),
        "pub mod backend;\npub mod checker;\npub mod neutral;\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/backend/mod.rs"),
        "pub fn scale(x: f64) -> f64 { x }\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/neutral.rs"),
        "pub fn id(x: f64) -> f64 { x }\n",
    )
    .unwrap();

    // 4a. `self::super::backend::scale` must be caught!
    std::fs::write(
        opt.join("src/checker/mod.rs"),
        "pub fn verify(x: f64) -> f64 { self::super::backend::scale(x) }\n",
    )
    .unwrap();
    let o_ss = run_xtask(&["check-scope", "--root", ws.to_str().unwrap()]);
    assert_eq!(o_ss.status.code(), Some(8));
    assert!(
        parse_jsonl(&o_ss)
            .iter()
            .any(|v| v["rule"] == "L-9/forbidden-import" && v["to_family"] == "backend")
    );

    // 4b. `#[path = "../backend/mod.rs"] mod sneaky;` directly in checker must be caught!
    std::fs::write(
        opt.join("src/checker/mod.rs"),
        "#[path = \"../backend/mod.rs\"]\nmod sneaky;\npub fn verify(x: f64) -> f64 { x }\n",
    )
    .unwrap();
    let o_pa = run_xtask(&["check-scope", "--root", ws.to_str().unwrap()]);
    assert_eq!(o_pa.status.code(), Some(8));
    assert!(
        parse_jsonl(&o_pa)
            .iter()
            .any(|v| v["rule"] == "L-9/forbidden-import" && v["to_family"] == "backend")
    );

    // 4c. Transitive `#[path = "backend/mod.rs"] pub mod sneaky;` through neutral must also be caught!
    std::fs::write(
        opt.join("src/neutral.rs"),
        "#[path = \"backend/mod.rs\"]\npub mod sneaky;\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/checker/mod.rs"),
        "use crate::neutral::sneaky::scale;\npub fn verify(x: f64) -> f64 { scale(x) }\n",
    )
    .unwrap();
    let o_pt = run_xtask(&["check-scope", "--root", ws.to_str().unwrap()]);
    assert_eq!(o_pt.status.code(), Some(8));
    assert!(
        parse_jsonl(&o_pt)
            .iter()
            .any(|v| v["rule"] == "L-9/forbidden-import" && v["to_family"] == "backend")
    );

    // 4d. Function-local `use crate::neutral as s;` inside `fn f1` must NOT leak into `fn f2`
    //     (where `s::scale` refers to local `mod s`, NOT `neutral::scale` which re-exports `backend::scale`!).
    std::fs::write(
        opt.join("src/neutral.rs"),
        "pub fn id(x: f64) -> f64 { x }\npub use crate::backend::scale;\n",
    )
    .unwrap();
    std::fs::write(
        opt.join("src/checker/mod.rs"),
        concat!(
            "pub fn f1(x: f64) -> f64 {\n",
            "    use crate::neutral as s;\n",
            "    s::id(x)\n",
            "}\n",
            "pub mod s {\n",
            "    pub fn scale(x: f64) -> f64 { x }\n",
            "}\n",
            "pub fn f2(x: f64) -> f64 {\n",
            "    s::scale(x)\n",
            "}\n",
        ),
    )
    .unwrap();
    let o_blk = run_xtask(&["check-scope", "--root", ws.to_str().unwrap()]);
    assert_eq!(
        o_blk.status.code(),
        Some(0),
        "function-local alias must not leak across sibling functions:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&o_blk.stdout),
        String::from_utf8_lossy(&o_blk.stderr)
    );
}

/// An amendment raises a crate's number and leaves its phases as they are. With its extra lines put into a phase, the plan's other rules have to hold
/// too: the range of §60.3, the sum of the phases, and at most 3 kLOC for each bead.
#[test]
fn amended_lines_keep_to_the_range_and_to_the_size_of_a_bead() {
    let repo = repo_root();
    let folder = work_dir("amended");
    let live: toml::Table = std::fs::read_to_string(repo.join("registries/loc_budget.toml"))
        .unwrap()
        .parse()
        .unwrap();
    // The rules that `loc` finds broken once each amendment stands in its crate's row, its extra lines in the phase that `place` gives.
    let folded = |tag: &str, leave: &[&str], place: &dyn Fn(&str, &toml::Table) -> String| {
        let mut budget = live.clone();
        let all = budget["amendment"].as_array().unwrap().clone();
        let (kept, moved): (Vec<_>, Vec<_>) = all
            .into_iter()
            .partition(|a| leave.contains(&a["crate"].as_str().unwrap()));
        assert!(!moved.is_empty());
        for amendment in &moved {
            let rows = budget["crate"].as_array_mut().unwrap();
            let row = rows
                .iter_mut()
                .find(|row| row["name"] == amendment["crate"])
                .and_then(toml::Value::as_table_mut)
                .unwrap();
            let new = amendment["new_planned_kloc"].as_float().unwrap();
            let extra = new - row["planned_kloc"].as_float().unwrap();
            assert!(extra > 0.0);
            let phases = row["by_phase"].as_table_mut().unwrap();
            let phase = place(amendment["crate"].as_str().unwrap(), phases);
            let before = phases.get(&phase).map_or(0.0, |v| v.as_float().unwrap());
            phases.insert(phase, (before + extra).into());
            row.insert("planned_kloc".into(), new.into());
            row.insert("ceiling_kloc".into(), (new * 1.15).into());
        }
        budget.insert("amendment".into(), kept.into());
        let file = folder.join(format!("{tag}.toml"));
        std::fs::write(&file, toml::to_string(&budget).unwrap()).unwrap();
        let out = run_xtask(&[
            "loc",
            "--root",
            repo.to_str().unwrap(),
            "--budget",
            file.to_str().unwrap(),
        ]);
        assert!(
            matches!(out.status.code(), Some(0 | 8)),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        parse_jsonl(&out)
            .iter()
            .filter(|row| row["kind"] == "finding")
            .map(|row| format!("{} {}", row["rule"].as_str().unwrap(), row["crate"]))
            .filter(|found| !found.starts_with("loc/over-100") && !found.starts_with("loc/ceiling"))
            .collect::<Vec<_>>()
    };
    let largest = |_: &str, phases: &toml::Table| {
        let size = |phase: &&String| phases[*phase].as_float().unwrap();
        let first = phases.keys().max_by(|a, b| size(a).total_cmp(&size(b)));
        first.unwrap().clone()
    };
    // The owner let forl-registry go past its range (ADR-030 F). Every other amendment stays inside.
    assert_eq!(
        folded("kept", &["forl-registry"], &largest),
        Vec::<String>::new()
    );
    assert_eq!(
        folded("range", &[], &largest),
        ["loc/planned-out-of-range \"forl-registry\""]
    );
    // Planted: xtask's extra lines in a phase in which no bead, or too few, would write them.
    let late = |name: &str, phases: &toml::Table| match name {
        "xtask" => "M6".to_owned(),
        _ => largest(name, phases),
    };
    let found = folded("late", &["forl-registry"], &late);
    assert!(
        found.len() == 1
            && found[0].starts_with("loc/bead-size-")
            && found[0].ends_with("\"xtask\""),
        "{found:?}"
    );
}
