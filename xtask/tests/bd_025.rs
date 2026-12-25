//! BD-025 tests: `xtask check-deps` (L-5 bans, L-10 one package id, FE-17 allow-list). Run:
//! `cargo test -p xtask --test bd_025`.
//!
//! - **Fixtures.** The workspaces under `tests/fixtures/bd_025/{planted,honest}/` are written by `make_fixtures.py`, and
//!   `cases.json` holds each one's expected exit and its exact set of (rule, crate) findings. Every case is checked
//!   with the live `deny.toml` and `registries/crates.toml`, so each planted case tests the committed ban list itself.
//!   - Every case is copied to a fresh directory under `CARGO_TARGET_TMPDIR` first, because `cargo metadata` writes a
//!     `Cargo.lock`. The committed tree is never modified.
//! - **No mocks.** Every fixture runs the real `xtask` binary over a real `cargo metadata`.
//! - **Property test.** It drives the library's graph check over generated `cargo metadata` documents; it is the only
//!   test that skips cargo.
//! - **Logs.** Each test prints JSON log lines (`bead`, `test`, `step`, `exit`, `detail`), so a failure can be
//!   diagnosed from the output alone.

use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use xtask::check_deps::{self, AllowList, Inputs, Report};
use xtask::deps_lint;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .to_path_buf()
}

fn fixtures() -> PathBuf {
    root().join("tests/fixtures/bd_025")
}

fn log(test: &str, step: &str, exit: Option<i32>, detail: Value) {
    println!(
        "{}",
        json!({"bead": "BD-025", "test": test, "step": step, "exit": exit, "detail": detail})
    );
}

static N: AtomicUsize = AtomicUsize::new(0);

fn work_dir(tag: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let d = base.join(format!(
        "bd_025-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&d).expect("create work dir");
    d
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

fn xtask(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("run xtask")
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

fn no_forl_ref(o: &Output) {
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(
        !all.contains("FORL-REF"),
        "check-deps prints no FORL-REF code"
    );
}

/// Copy fixture `dir` to a fresh workspace; returns (work dir, workspace).
fn stage(dir: &str) -> (PathBuf, PathBuf) {
    let w = work_dir(&dir.replace('/', "_"));
    let ws = w.join("ws");
    copy_tree(&fixtures().join(dir), &ws);
    (w, ws)
}

/// Run `check-deps` on a staged workspace with the live policy and registry (or the given overrides).
fn check_ws(w: &Path, ws: &Path, policy: Option<&Path>, allowlist: Option<&Path>) -> Output {
    let reg = root().join("registries/crates.toml");
    let pol = policy
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root().join("deny.toml"));
    let allow = allowlist
        .map(Path::to_path_buf)
        .unwrap_or_else(|| ws.join("deps_allowlist.toml"));
    let s = |p: &Path| p.to_string_lossy().to_string();
    let (ws_s, reg_s, pol_s, allow_s) = (s(ws), s(&reg), s(&pol), s(&allow));
    xtask(
        &[
            "check-deps",
            "--root",
            &ws_s,
            "--registry",
            &reg_s,
            "--policy",
            &pol_s,
            "--allowlist",
            &allow_s,
        ],
        w,
    )
}

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(fixtures().join("cases.json")).expect("cases.json");
    let v: Value = serde_json::from_str(&text).expect("cases.json parses");
    v["cases"].as_array().cloned().expect("cases array")
}

fn case(name: &str) -> Value {
    cases()
        .into_iter()
        .find(|c| c["case"] == name)
        .unwrap_or_else(|| panic!("case {name} missing from cases.json"))
}

/// Run one `cases.json` case: the exit must match, and the (rule, crate) findings must be exactly the expected set.
fn run_case(name: &str) -> Vec<Value> {
    let c = case(name);
    let (w, ws) = stage(c["dir"].as_str().expect("dir"));
    let o = check_ws(&w, &ws, None, None);
    let lines = jsonl(&o);
    let code = o.status.code();
    let findings: Vec<Value> = of_kind(&lines, "finding").into_iter().cloned().collect();
    log(
        name,
        "check",
        code,
        json!({"findings": findings, "stderr": String::from_utf8_lossy(&o.stderr).lines().take(12).collect::<Vec<_>>()}),
    );
    no_forl_ref(&o);
    assert_eq!(code, c["exit"].as_i64().map(|x| x as i32), "{name}: exit");
    let got: BTreeSet<(String, String)> = findings
        .iter()
        .map(|f| {
            (
                f["rule"].as_str().unwrap_or("").to_string(),
                f["crate"].as_str().unwrap_or("").to_string(),
            )
        })
        .collect();
    let want: BTreeSet<(String, String)> = c["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|f| {
            (
                f["rule"].as_str().unwrap().to_string(),
                f["crate"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(got, want, "{name}: the (rule, crate) findings");
    for want in c["findings"].as_array().expect("findings") {
        if let Some(file) = want.get("file") {
            assert!(
                findings.iter().any(|f| f["rule"] == want["rule"]
                    && f["file"] == *file
                    && f["line"] == want["line"]),
                "{name}: no finding at {file}:{}",
                want["line"]
            );
        }
    }
    for f in &findings {
        if f["rule"] == "FE-17/empty-reason" {
            continue;
        }
        let path = f["inverted_path"].as_array().expect("inverted_path");
        let first = path.first().and_then(Value::as_str).unwrap_or("");
        assert!(
            first.starts_with(&format!("{} ", f["crate"].as_str().unwrap())),
            "{name}: the inverted path starts at the crate: {f}"
        );
        for k in ["closure", "target", "version", "source", "detail"] {
            assert!(f.get(k).is_some(), "{name}: finding lacks `{k}`: {f}");
        }
    }
    if code == Some(0) || code == Some(8) {
        let summary = of_kind(&lines, "summary");
        assert_eq!(summary.len(), 1, "{name}: one summary line");
        assert_eq!(summary[0]["exit"], json!(code), "{name}: summary exit");
    } else {
        let refusal = of_kind(&lines, "refusal");
        assert_eq!(refusal.len(), 1, "{name}: one refusal line");
        assert_eq!(refusal[0]["exit"], json!(code), "{name}: refusal exit");
    }
    lines
}

macro_rules! fixture_cases {
    ($($name:ident),* $(,)?) => {
        $( #[test] fn $name() { run_case(stringify!($name)); } )*
        const CASES: &[&str] = &[$(stringify!($name)),*];
    };
}

fixture_cases!(
    tokio_planted,
    hyper_planted,
    reqwest_planted,
    axum_planted,
    rusqlite_planted,
    sqlx_planted,
    arrow_planted,
    parquet_planted,
    polars_planted,
    petgraph_planted,
    ort_planted,
    fastembed_planted,
    highs_planted,
    opcua_planted,
    tokio_modbus_planted,
    banned_deep_planted,
    renamed_tokio_planted,
    banned_dev_only_honest,
    asupersync_sqlite_feature_planted,
    clarabel_sdp_planted,
    fnx_runtime_asupersync_integration_planted,
    chrono_direct_planted,
    chrono_transitive_allowlisted_honest,
    chrono_transitive_unlisted_planted,
    chrono_public_signature_via_foundation_planted,
    chrono_private_use_same_graph_honest,
    two_asupersync_ids_planted,
    two_fnx_classes_ids_planted,
    two_fs_qty_revs_planted,
    fs_mixed_revs_planted,
    fs_one_rev_honest,
    island_separate_closure_honest,
    open_own_17_allowlisted_pin_honest,
    unadmitted_non_suite_planted,
    clarabel_unadmitted_planted,
    pin_mismatch_planted,
    empty_reason_planted,
    scratch_clarabel_honest,
    ambiguous_allowlist_planted,
    allowlist_missing_reason_planted,
    honest_basic,
);

#[test]
fn every_case_has_a_test() {
    let listed: BTreeSet<String> = cases()
        .iter()
        .map(|c| c["case"].as_str().unwrap().to_string())
        .collect();
    let tested: BTreeSet<String> = CASES.iter().map(|s| s.to_string()).collect();
    assert_eq!(listed, tested, "cases.json and the test list differ");
}

#[test]
fn banned_deep_inverted_path() {
    let lines = run_case("banned_deep_planted");
    for f in of_kind(&lines, "finding") {
        assert_eq!(
            f["inverted_path"],
            json!([
                "tokio 0.1.0",
                "mid-b 0.1.0",
                "mid-a 0.1.0",
                "fs-math 0.1.0",
                "forl-src 0.0.0"
            ]),
            "the importer chain, as `cargo tree -i` prints it"
        );
        assert_eq!(f["source"], "path:stubs/tokio");
    }
    // One finding per declared target, and the targets are exactly deny.toml's.
    let targets: BTreeSet<&str> = of_kind(&lines, "finding")
        .iter()
        .map(|f| f["target"].as_str().unwrap())
        .collect();
    assert_eq!(
        targets,
        BTreeSet::from([
            "aarch64-apple-darwin",
            "aarch64-unknown-linux-gnu",
            "x86_64-unknown-linux-gnu"
        ])
    );
}

#[test]
fn public_api_finding_names_file_line_and_resolved_path() {
    // X2 #28: the member uses only the allow-listed transitive path, but its public signature returns the
    // foundation's re-export of `chrono::DateTime`. The finding names the file, the line and the resolved path.
    let lines = run_case("chrono_public_signature_via_foundation_planted");
    let api: Vec<&Value> = of_kind(&lines, "finding")
        .into_iter()
        .filter(|f| f["rule"] == "L-5/chrono-time-public-api")
        .collect();
    log(
        "public_api_finding_names_file_line_and_resolved_path",
        "finding",
        Some(8),
        json!(api),
    );
    assert_eq!(
        api.len(),
        1,
        "one finding: the source pass runs at every target and deduplicates"
    );
    let f = api[0];
    assert_eq!(f["crate"], "forl-src");
    assert_eq!(f["file"], "src/lib.rs");
    assert_eq!(f["line"], 3);
    assert_eq!(
        f["detail"],
        "a public item names fs_evidence::Timestamp, which resolves to chrono::DateTime through fs-evidence 0.1.0"
    );
    // The same graph with the type used privately passes (also its own fixture case).
    run_case("chrono_private_use_same_graph_honest");
}

#[test]
fn dev_and_t_reported_separately() {
    for name in ["scratch_clarabel_honest", "banned_dev_only_honest"] {
        let lines = run_case(name);
        let summary = of_kind(&lines, "summary")[0].clone();
        let dev: BTreeSet<(String, String)> = summary["dev_non_suite"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                (
                    d["member"].as_str().unwrap().to_string(),
                    d["crate"].as_str().unwrap().to_string(),
                )
            })
            .collect();
        let krate = if name.starts_with("scratch") {
            "clarabel"
        } else {
            "tokio"
        };
        log(
            name,
            "dev_non_suite",
            Some(0),
            json!(summary["dev_non_suite"]),
        );
        assert!(dev.contains(&("forl-src".to_string(), krate.to_string())));
        assert!(dev.contains(&("xtask".to_string(), krate.to_string())));
    }
}

#[test]
fn island_is_its_own_closure() {
    let lines = run_case("island_separate_closure_honest");
    let summary = of_kind(&lines, "summary")[0].clone();
    let closures: BTreeSet<&str> = summary["closures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["closure"].as_str().unwrap())
        .collect();
    assert_eq!(closures, BTreeSet::from(["main", "workers/search-worker"]));
    let present: Vec<&Value> = summary["islands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["present"] == true)
        .collect();
    assert_eq!(present.len(), 1);
    assert_eq!(present[0]["island"], "workers/search-worker");
}

#[test]
fn exit_codes() {
    // 8: a planted banned crate.
    let (w, ws) = stage("planted/tokio_planted");
    let o = check_ws(&w, &ws, None, None);
    log("exit_codes", "planted", o.status.code(), json!({}));
    assert_eq!(o.status.code(), Some(8));
    no_forl_ref(&o);

    // 2: a malformed deny.toml (a ban without its `why`).
    let (w, ws) = stage("honest/honest_basic");
    let live = std::fs::read_to_string(root().join("deny.toml")).unwrap();
    let bad = live.replacen(
        "why = \"L-5: async web stacks are banned; FORL's runtime is asupersync (§58)\"\n",
        "",
        1,
    );
    assert_ne!(bad, live, "the edit took");
    let bad_policy = w.join("deny-malformed.toml");
    std::fs::write(&bad_policy, bad).unwrap();
    let o = check_ws(&w, &ws, Some(&bad_policy), None);
    log(
        "exit_codes",
        "malformed_policy",
        o.status.code(),
        json!({"stdout": String::from_utf8_lossy(&o.stdout)}),
    );
    assert_eq!(o.status.code(), Some(2));
    no_forl_ref(&o);

    // 2: an allow-list row without `reason` (also a fixture case).
    run_case("allowlist_missing_reason_planted");

    // 5: an unreadable Cargo.lock (a directory in its place).
    let (w, ws) = stage("honest/honest_basic");
    std::fs::create_dir_all(ws.join("Cargo.lock")).unwrap();
    let o = check_ws(&w, &ws, None, None);
    log(
        "exit_codes",
        "unreadable_lock",
        o.status.code(),
        json!({"stdout": String::from_utf8_lossy(&o.stdout)}),
    );
    assert_eq!(o.status.code(), Some(5));
    no_forl_ref(&o);

    // 5: an allow-list that does not exist.
    let (w, ws) = stage("honest/honest_basic");
    let o = check_ws(&w, &ws, None, Some(&w.join("no-such-allowlist.toml")));
    log(
        "exit_codes",
        "unreadable_allowlist",
        o.status.code(),
        json!({}),
    );
    assert_eq!(o.status.code(), Some(5));
    no_forl_ref(&o);

    // 5: an unreadable manifest (no workspace at the root).
    let w = work_dir("empty");
    let o = check_ws(
        &w,
        &w.join("nothing-here"),
        None,
        Some(&root().join("registries/deps_allowlist.toml")),
    );
    assert_eq!(o.status.code(), Some(5));

    // 6: one allow-list name matching two packages in one closure (also a fixture case).
    run_case("ambiguous_allowlist_planted");
}

#[test]
fn reports_are_deterministic_and_root_independent() {
    let run = |name: &str| {
        let (w, ws) = stage(name);
        let o = check_ws(&w, &ws, None, None);
        String::from_utf8_lossy(&o.stdout).to_string()
    };
    for name in [
        "planted/banned_deep_planted",
        "honest/honest_basic",
        "planted/two_fs_qty_revs_planted",
    ] {
        let (a, b) = (run(name), run(name));
        assert_eq!(
            a, b,
            "{name}: two runs in two directories print the same bytes"
        );
        assert!(
            !a.contains("bd_025-"),
            "{name}: no work-directory path in the report"
        );
    }
}

/// BD-083, INV-SEC-01: whatever way a manifest names the signer, on any platform and behind any feature, `check-deps` says
/// who it is. The signer here has no library, like the real one: cargo links nothing then, and warns at most.
#[test]
fn nothing_depends_on_the_signer() {
    let holds = |name: &str, o: &Output, importer: Option<&str>| {
        let lines = jsonl(o);
        let findings = of_kind(&lines, "finding");
        log(
            "nothing_depends_on_the_signer",
            name,
            o.status.code(),
            json!({"findings": findings, "stderr": String::from_utf8_lossy(&o.stderr)}),
        );
        let said: BTreeSet<[&str; 3]> = findings
            .iter()
            .map(|f| ["rule", "crate", "target"].map(|key| f[key].as_str().unwrap_or("")))
            .collect();
        let targets = [
            "aarch64-apple-darwin",
            "aarch64-unknown-linux-gnu",
            "x86_64-unknown-linux-gnu",
        ];
        let want: BTreeSet<[&str; 3]> = importer
            .iter()
            .flat_map(|name| targets.map(|target| ["INV-SEC-01/signer", *name, target]))
            .collect();
        assert_eq!(said, want, "{name}");
        let exit = if importer.is_some() { 8 } else { 0 };
        assert_eq!(o.status.code(), Some(exit), "{name}");
    };
    let package = |folder: PathBuf, file: &str, code: &str, rest: &str| {
        let name = folder.file_name().expect("a name").to_string_lossy();
        let manifest = format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n{rest}\n"
        );
        std::fs::create_dir_all(folder.join("src")).expect("mkdir");
        std::fs::write(folder.join("src").join(file), code).expect("write");
        std::fs::write(folder.join("Cargo.toml"), manifest).expect("write");
    };
    let to = r#"path = "../forl-signer""#;
    let helper = r#"path = "../../../helper""#;
    for (name, section, caught) in [
        ("none", String::new(), false),
        (
            "plain",
            format!("[dependencies]\nforl-signer = {{ {to} }}"),
            true,
        ),
        (
            "build",
            format!("[build-dependencies]\nforl-signer = {{ {to} }}"),
            true,
        ),
        (
            "feature",
            format!(
                "[dependencies]\nforl-signer = {{ {to}, optional = true }}\n[features]\nsign = [\"dep:forl-signer\"]"
            ),
            true,
        ),
        (
            "platform",
            format!("[target.'cfg(windows)'.dependencies]\nforl-signer = {{ {to} }}"),
            true,
        ),
        (
            "renamed",
            format!("[dependencies]\nink = {{ {to}, package = \"forl-signer\" }}"),
            true,
        ),
        (
            "dev",
            format!("[dev-dependencies]\nforl-signer = {{ {to} }}"),
            false,
        ),
        // No member names the signer, but a package elsewhere does that a member's feature brings in.
        (
            "helper",
            format!(
                "[dependencies]\nhelper = {{ {helper}, optional = true }}\n[features]\nsign = [\"dep:helper\"]"
            ),
            true,
        ),
    ] {
        // A production crate, and one of layer T.
        for importer in ["forl-src", "xtask"] {
            let w = work_dir(&format!("signer-{name}-{importer}"));
            let ws = w.join("ws");
            for (member, file, code, rest) in [
                ("forl-signer", "main.rs", "fn main() {}\n", ""),
                ("forl-store", "lib.rs", "", ""),
                (importer, "lib.rs", "", section.as_str()),
            ] {
                package(ws.join("crates").join(member), file, code, rest);
            }
            let links = "[dependencies]\nforl-signer = { path = \"../ws/crates/forl-signer\" }";
            package(w.join("helper"), "lib.rs", "", links);
            let members = "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n";
            std::fs::write(ws.join("Cargo.toml"), members).expect("write");
            std::fs::write(ws.join("deps_allowlist.toml"), "").expect("write");

            let o = check_ws(&w, &ws, None, None);
            let named = if name == "helper" { name } else { importer };
            holds(&format!("{name}, {importer}"), &o, caught.then_some(named));
        }
    }
    // The two workspaces that BD-083 plants, where an agent's program links a signer that has a library.
    for (planted, importer) in [
        ("planted_agent_links_signer", "forl-cli"),
        ("planted_island_links_signer", "forl-fsim-worker"),
    ] {
        let w = work_dir(planted);
        let nothing = w.join("allow_nothing.toml");
        std::fs::write(&nothing, "").expect("write");
        let ws = root().join("tests/fixtures/bd_083").join(planted);
        holds(
            planted,
            &check_ws(&w, &ws, None, Some(&nothing)),
            Some(importer),
        );
    }
}

#[test]
fn honest_workspace() {
    let o = xtask(&["check-deps"], &root());
    let lines = jsonl(&o);
    let findings = of_kind(&lines, "finding");
    let summary = of_kind(&lines, "summary");
    log(
        "honest_workspace",
        "check",
        o.status.code(),
        json!({"findings": findings, "summary": summary, "stderr": String::from_utf8_lossy(&o.stderr).lines().take(20).collect::<Vec<_>>()}),
    );
    assert_eq!(o.status.code(), Some(0), "the live workspace is clean");
    assert!(findings.is_empty());
    // The rule about the signer finds it by this name, and would find nothing under another one.
    let signer = std::fs::read_to_string(root().join("crates/forl-signer/Cargo.toml"))
        .expect("the signer's manifest");
    assert!(signer.contains(&format!("name = \"{}\"\n", check_deps::SIGNER)));
    no_forl_ref(&o);
    let s = summary[0];
    assert_eq!(
        s["unused_allow_rows"],
        json!([]),
        "every allow-list row is used"
    );
    let closures = s["closures"].as_array().unwrap();
    assert_eq!(closures.len(), 3, "main, once per declared target");
    for c in closures {
        assert_eq!(c["closure"], "main");
        assert!(c["production_members"].as_u64().unwrap() >= 11);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Property: one banned crate added at any depth of a random honest graph yields exactly one ban finding naming it.
// ---------------------------------------------------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

fn pkg_id(name: &str, version: &str) -> String {
    format!("{name} {version} (synthetic)")
}

/// A `cargo metadata` document generated from `seed`: members `forl-src` (production) and `xtask` (T), then `n`
/// crates.io packages `dep-0..` with random normal edges (always from a lower to a higher index, so a DAG) and random
/// dev edges from the members. With `banned = Some((name, at))`, the same graph plus one package `name`, a normal
/// dependency of package index `at` (0 is `forl-src`, 2 + i is `dep-i`).
fn synthetic(seed: u64, n: usize, banned: Option<(&str, usize)>) -> Value {
    let mut rng = Rng(seed);
    let mut names: Vec<String> = vec!["forl-src".into(), "xtask".into()];
    names.extend((0..n).map(|i| format!("dep-{i}")));
    let total = names.len();
    let mut edges: Vec<Vec<(usize, bool)>> = vec![Vec::new(); total];
    for (i, out) in edges.iter_mut().enumerate() {
        for j in (i + 1).max(2)..total {
            if rng.below(4) == 0 {
                out.push((j, false));
            } else if i < 2 && rng.below(5) == 0 {
                out.push((j, true));
            }
        }
    }
    if let Some((b, at)) = banned {
        names.push(b.to_string());
        edges.push(Vec::new());
        edges[at].push((total, false));
    }
    let ver = |i: usize| if i < 2 { "0.0.0" } else { "1.0.0" };
    let ids: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(i, nm)| pkg_id(nm, ver(i)))
        .collect();
    let packages: Vec<Value> = names
        .iter()
        .enumerate()
        .map(|(i, nm)| {
            let source = if i < 2 { Value::Null } else { json!(CRATES_IO) };
            json!({"id": ids[i], "name": nm, "version": ver(i), "source": source,
                   "manifest_path": format!("/synthetic/{nm}/Cargo.toml")})
        })
        .collect();
    let nodes: Vec<Value> = edges
        .iter()
        .enumerate()
        .map(|(i, out)| {
            let deps: Vec<Value> = out
                .iter()
                .map(|(j, dev)| {
                    let kind = if *dev { json!("dev") } else { Value::Null };
                    json!({"name": names[*j].replace('-', "_"), "pkg": ids[*j],
                           "dep_kinds": [{"kind": kind, "target": null}]})
                })
                .collect();
            json!({"id": ids[i], "deps": deps, "features": []})
        })
        .collect();
    json!({"workspace_members": [ids[0], ids[1]], "packages": packages, "resolve": {"nodes": nodes}})
}

fn ban_findings(
    inp: &Inputs,
    meta: &Value,
    ban_rules: &BTreeSet<&str>,
) -> (check_deps::Graph, Report) {
    let g =
        check_deps::graph_from_metadata(meta, Path::new("/synthetic")).expect("synthetic metadata");
    let mut rep = Report::default();
    check_deps::check_graph(inp, &g, "main", "x86_64-unknown-linux-gnu", false, &mut rep)
        .expect("no refusal");
    rep.findings.retain(|f| ban_rules.contains(f.rule.as_str()));
    (g, rep)
}

#[test]
fn property_one_banned_crate_one_finding() {
    let reg_text = std::fs::read_to_string(root().join("registries/crates.toml")).unwrap();
    let reg = deps_lint::parse_registry(&reg_text).expect("live registry");
    let pol_text = std::fs::read_to_string(root().join("deny.toml")).unwrap();
    let policy = check_deps::parse_policy(&pol_text, &reg).expect("live deny.toml");
    let allow = AllowList::default();
    let inp = Inputs {
        reg: &reg,
        policy: &policy,
        allow: &allow,
    };
    let ban_rules: BTreeSet<&str> = policy.bans.iter().map(|b| b.rule.as_str()).collect();
    // Every literal crate name of the live ban list, with its rule.
    let literal: Vec<(&str, &str)> = policy
        .bans
        .iter()
        .flat_map(|b| {
            b.patterns
                .iter()
                .filter(|p| !p.contains('*'))
                .map(move |p| (p.as_str(), b.rule.as_str()))
        })
        .collect();
    let mut rng = Rng(0x5eed_0025);
    let mut depths: BTreeMap<usize, usize> = BTreeMap::new();
    for round in 0..400 {
        let seed = rng.next();
        let n = 1 + rng.below(12);
        let (g, honest) = ban_findings(&inp, &synthetic(seed, n, None), &ban_rules);
        assert!(
            honest.findings.is_empty(),
            "round {round}: the honest graph has a ban finding"
        );
        // Attach the banned crate below a random production package: forl-src itself or anything it reaches.
        let prod: Vec<String> = g
            .reach(&[pkg_id("forl-src", "0.0.0")], false)
            .into_keys()
            .collect();
        let attach = g.pkgs[&prod[rng.below(prod.len())]].name.clone();
        let at = match attach.strip_prefix("dep-") {
            Some(i) => 2 + i.parse::<usize>().unwrap(),
            None => 0,
        };
        let (banned, rule) = literal[rng.below(literal.len())];
        let (g2, rep) = ban_findings(&inp, &synthetic(seed, n, Some((banned, at))), &ban_rules);
        assert_eq!(
            rep.findings.len(),
            1,
            "round {round}: exactly one ban finding for {banned} below {attach}: {:?}",
            rep.findings
        );
        let f = &rep.findings[0];
        assert_eq!((f.krate.as_str(), f.rule.as_str()), (banned, rule));
        let path = &f.inverted_path;
        assert_eq!(path.first().unwrap(), &format!("{banned} 1.0.0"));
        assert_eq!(path.last().unwrap(), "forl-src 0.0.0");
        *depths.entry(path.len() - 1).or_default() += 1;
        // Every step of the inverted path is a real normal edge, importer to imported.
        let by_label: BTreeMap<String, String> = g2
            .pkgs
            .iter()
            .map(|(id, p)| (format!("{} {}", p.name, p.version), id.clone()))
            .collect();
        for pair in path.windows(2) {
            let (child, parent) = (&by_label[&pair[0]], &by_label[&pair[1]]);
            assert!(
                g2.edges[parent]
                    .iter()
                    .any(|e| &e.to == child && e.normal_or_build),
                "round {round}: {} does not import {}",
                pair[1],
                pair[0]
            );
        }
    }
    log(
        "property_one_banned_crate_one_finding",
        "rounds",
        Some(0),
        json!({"rounds": 400, "findings_by_depth": depths}),
    );
    assert!(
        depths.len() >= 3,
        "the generator reaches several depths: {depths:?}"
    );
}
