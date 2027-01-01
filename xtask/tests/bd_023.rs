//! BD-023 tests: `registries/crates.toml` and `xtask lint deps` (L-1, L-2, L-4). Run:
//! `cargo test -p xtask --test bd_023`.
//!
//! - **Fixtures.** The fixture workspaces under `tests/fixtures/bd_023/{planted,honest}/` are written by
//!   `make_fixtures.py`, and `cases.json` holds each one's expected exit and findings.
//!   - Every case is copied to a fresh directory under `CARGO_TARGET_TMPDIR` before linting, because `cargo metadata`
//!     writes a `Cargo.lock`. The committed tree is never modified.
//! - **No mocks.** Every fixture runs the real `xtask` binary over a real `cargo metadata`.
//! - **Property test.** It drives the library's graph check over generated workspace models; it is the only test
//!   that skips cargo.
//! - **Logs.** Each test prints JSON log lines (`bead`, `test`, `step`, `exit`, `detail`), so a failure can be
//!   diagnosed from the output alone.

use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use xtask::deps_lint::{
    self, CrateRow, DeclDep, DepKind, Member, Options, Registry, Report, Workspace,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .to_path_buf()
}

fn fixtures() -> PathBuf {
    root().join("tests/fixtures/bd_023")
}

fn log(test: &str, step: &str, exit: Option<i32>, detail: Value) {
    println!(
        "{}",
        json!({"bead": "BD-023", "test": test, "step": step, "exit": exit, "detail": detail})
    );
}

static N: AtomicUsize = AtomicUsize::new(0);

/// A fresh, empty work directory for this test process.
fn work_dir(tag: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let d = base.join(format!(
        "bd_023-{}-{}-{tag}",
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
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn of_kind<'a>(lines: &'a [Value], kind: &str) -> Vec<&'a Value> {
    lines.iter().filter(|v| v["kind"] == kind).collect()
}

/// Lint a copy of fixture `dir` (relative to `tests/fixtures/bd_023`) with the given registry.
fn lint_fixture(dir: &str, registry: Option<&str>, extra: &[&str]) -> (Output, PathBuf) {
    let w = work_dir(&dir.replace('/', "_"));
    let ws = w.join("ws");
    copy_tree(&fixtures().join(dir), &ws);
    let reg = registry
        .map(|r| fixtures().join(r))
        .unwrap_or_else(|| root().join("registries/crates.toml"));
    let (ws_s, reg_s) = (
        ws.to_string_lossy().to_string(),
        reg.to_string_lossy().to_string(),
    );
    let mut args = vec![
        "lint",
        "deps",
        "--root",
        ws_s.as_str(),
        "--registry",
        reg_s.as_str(),
    ];
    args.extend_from_slice(extra);
    let o = xtask(&args, &w);
    (o, ws)
}

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(fixtures().join("cases.json")).expect("cases.json");
    let v: Value = serde_json::from_str(&text).expect("cases.json parses");
    v["cases"].as_array().cloned().expect("cases array")
}

/// Run one `cases.json` case: the exit must match, and every expected finding must be present.
fn run_case(name: &str) {
    let all = cases();
    let c = all
        .iter()
        .find(|c| c["case"] == name)
        .unwrap_or_else(|| panic!("case {name} missing from cases.json"));
    let (o, _) = lint_fixture(c["dir"].as_str().expect("dir"), c["registry"].as_str(), &[]);
    let lines = jsonl(&o);
    let findings = of_kind(&lines, "finding");
    let code = o.status.code();
    log(
        name,
        "lint",
        code,
        json!({"findings": findings, "stderr": String::from_utf8_lossy(&o.stderr).lines().take(12).collect::<Vec<_>>()}),
    );
    assert_eq!(code, c["exit"].as_i64().map(|x| x as i32), "{name}: exit");
    for want in c["findings"].as_array().expect("findings") {
        let hit = findings.iter().any(|f| {
            f["lint"] == want["lint"]
                && f["subcase"] == want["subcase"]
                && f["crate"] == want["crate"]
                && (want
                    .get("edge_to")
                    .is_none_or(|e| e == "" || f["edge_to"] == *e))
                && (want.get("file").is_none_or(|p| f["file"] == *p))
        });
        assert!(hit, "{name}: expected finding {want} not in {findings:?}");
    }
    if c["exit"] == 0 {
        assert!(
            findings.is_empty(),
            "{name}: an honest control produced findings: {findings:?}"
        );
    }
}

macro_rules! fixture_tests {
    ($($name:ident),* $(,)?) => {
        const FIXTURE_TESTS: &[&str] = &[$(stringify!($name)),*];
        $(#[test] fn $name() { run_case(stringify!($name)); })*
    };
}

fixture_tests!(
    k_to_e_planted,
    same_layer_cycle_planted,
    undeclared_same_layer_planted,
    m0_to_m1_without_feature_planted,
    m0_to_m1_with_feature_honest,
    contract_to_lab_planted,
    lab_to_e_and_v_planted,
    confinement_planted,
    confinement_honest,
    fs_qty_confinement_planted,
    fs_qty_confinement_honest,
    fs_qty_path_planted,
    c0_exact_planted,
    c0_exact_honest,
    sole_impl_planted,
    sole_impl_honest,
    dev_only_asupersync_planted,
    dev_only_fs_qty_planted,
    edge_not_in_crate_table_planted,
    surface_to_gym_contract_honest,
    late_edge_without_feature_planted,
    late_edge_with_feature_honest,
    dev_edge_forbidden_planted,
    dev_edge_allowed_honest,
    dev_edge_cycle_planted,
    dev_edge_honest,
    dev_edges_listed_separately,
    island_member_planted,
    source_only_mutation_planted,
    s0_honest,
    l2_std_net_planted,
    l2_process_planted,
    l2_env_var_planted,
    l2_use_alias_planted,
    l2_include_bytes_honest,
    l2_closure_io_planted,
    l2_second_digest32_planted,
    l2_second_codec_trait_planted,
    codec_impl_honest,
);

#[test]
fn every_case_has_a_test() {
    let names: BTreeSet<String> = cases()
        .iter()
        .map(|c| c["case"].as_str().expect("case").to_string())
        .collect();
    let tested: BTreeSet<String> = FIXTURE_TESTS.iter().map(|s| s.to_string()).collect();
    log(
        "every_case_has_a_test",
        "compare",
        None,
        json!({"cases": names.len(), "tests": tested.len()}),
    );
    assert_eq!(
        names, tested,
        "cases.json and the fixture tests must list the same cases"
    );
}

#[test]
fn honest_current_graph() {
    let o = xtask(&["lint", "deps"], &root());
    let lines = jsonl(&o);
    let header = of_kind(&lines, "header");
    let edges = of_kind(&lines, "edge");
    log(
        "honest_current_graph",
        "lint",
        o.status.code(),
        json!({"header": header, "edges": edges.len(), "findings": of_kind(&lines, "finding"),
               "advisories": of_kind(&lines, "advisory")}),
    );
    assert_eq!(
        o.status.code(),
        Some(0),
        "the live workspace must pass: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    let has = |a: &str, b: &str| edges.iter().any(|e| e["from"] == a && e["to"] == b);
    assert!(
        has("forl-store", "forl-runtime")
            && has("forl-src", "forl-store")
            && has("forl-registry", "forl-types")
    );
    assert_eq!(header[0]["registry_rows"], 75);
    // the receipt schema tag in xtask is reported as an advisory (its home is forl-wire from M0), never a finding
    assert!(
        of_kind(&lines, "advisory")
            .iter()
            .any(|a| a["tag"] == "forl.receipt.v1" && a["crate"] == "xtask")
    );
}

#[test]
fn only_l2_on_one_crate() {
    let o = xtask(
        &["lint", "deps", "--only", "L-2", "--crate", "forl-types"],
        &root(),
    );
    let lines = jsonl(&o);
    log(
        "only_l2_on_one_crate",
        "lint",
        o.status.code(),
        json!({"header": of_kind(&lines, "header")}),
    );
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(of_kind(&lines, "header")[0]["only"], json!(["L-2"]));
    let (bad, _) = lint_fixture(
        "planted/l2_std_net_planted",
        None,
        &["--only", "L-2", "--crate", "forl-types"],
    );
    assert_eq!(bad.status.code(), Some(8));
}

#[test]
fn source_only_mutation_changes_the_snapshot_digest() {
    let (honest, _) = lint_fixture("honest/s0_honest", None, &[]);
    let (planted, _) = lint_fixture("planted/source_only_mutation_planted", None, &[]);
    let h = jsonl(&honest);
    let p = jsonl(&planted);
    let (hh, ph) = (
        of_kind(&h, "header")[0].clone(),
        of_kind(&p, "header")[0].clone(),
    );
    log(
        "source_only_mutation",
        "compare",
        planted.status.code(),
        json!({"honest": hh, "planted": ph}),
    );
    assert_eq!(
        hh["metadata_blake3"], ph["metadata_blake3"],
        "manifests are identical"
    );
    assert_ne!(
        hh["source_snapshot_blake3"], ph["source_snapshot_blake3"],
        "the source changed"
    );
    let f = of_kind(&p, "finding");
    assert!(f.iter().any(|f| f["lint"] == "L-2"
        && f["line"] == 4
        && f["file"] == "crates/forl-registry/src/lib.rs"));
}

#[test]
fn checkout_root_invariance() {
    for case in [
        "honest/dev_edge_honest",
        "planted/dev_edge_cycle_planted",
        "honest/s0_honest",
    ] {
        let (a, _) = lint_fixture(case, None, &[]);
        let (b, _) = lint_fixture(case, None, &[]);
        log(
            "checkout_root_invariance",
            case,
            a.status.code(),
            json!({"bytes": a.stdout.len()}),
        );
        assert_eq!(a.status.code(), b.status.code());
        assert_eq!(
            a.stdout, b.stdout,
            "{case}: reports differ across checkout roots"
        );
        let text = String::from_utf8_lossy(&a.stdout);
        assert!(
            !text.contains(env!("CARGO_TARGET_TMPDIR")),
            "{case}: the report carries an absolute path"
        );
    }
}

#[test]
fn dev_edges_section_is_separate() {
    let (o, _) = lint_fixture("honest/dev_edges_listed_separately", None, &[]);
    let lines = jsonl(&o);
    let edges = of_kind(&lines, "edge");
    let dev = of_kind(&lines, "dev_edge");
    log(
        "dev_edges_listed_separately",
        "sections",
        o.status.code(),
        json!({"edges": edges, "dev_edges": dev}),
    );
    assert_eq!(o.status.code(), Some(0));
    assert!(
        edges
            .iter()
            .any(|e| e["from"] == "forl-src" && e["to"] == "forl-types")
    );
    assert!(
        dev.iter()
            .any(|e| e["from"] == "forl-src" && e["to"] == "forl-types")
    );
    // forl-registry is not in forl-src's §60.3 cell: as a dev edge it neither satisfies nor breaches the table check
    assert!(
        dev.iter()
            .any(|e| e["from"] == "forl-src" && e["to"] == "forl-registry")
    );
    assert!(!edges.iter().any(|e| e["to"] == "forl-registry"));
    let pos = |k: &str| lines.iter().position(|v| v["kind"] == k);
    assert!(
        pos("section") > pos("edge") && pos("dev_edge") > pos("section"),
        "dev edges follow the edges section"
    );
}

fn read_registry() -> (Registry, String) {
    let text = std::fs::read_to_string(root().join("registries/crates.toml")).expect("registry");
    (
        deps_lint::parse_registry(&text).expect("registry parses"),
        text,
    )
}

#[test]
fn registry_row_count_and_wk0_members() {
    let (reg, _) = read_registry();
    log(
        "registry_rows",
        "count",
        None,
        json!({"rows": reg.crates.len()}),
    );
    assert_eq!(
        reg.crates.len(),
        75,
        "§60.3: 75 crates with dispatch-{{…}} as five"
    );
    for m in [
        "forl-types",
        "forl-registry",
        "forl-runtime",
        "forl-store",
        "forl-src",
        "xtask",
    ] {
        assert_eq!(reg.crates[m].first, "WK0", "{m}");
    }
    assert_eq!(
        reg.open_own_09,
        ["forl-gym-contract", "forl-basis", "forl-opt"],
        "OPEN-OWN-09 policy recorded"
    );
}

#[test]
fn confinement_table_complete() {
    let (reg, _) = read_registry();
    // §60.5 L-4 (INV-OWN-01): upstream row -> sole importer; FA is subprocess-only (no crate edge at all)
    let want = [
        ("fs-thermochem", "forl-thermo-bridge", true),
        ("fs-qty", "forl-qty", true),
        ("fsqlite", "forl-store", true),
        ("asupersync", "forl-runtime", true),
        ("franken_accounting", "forl-fa-bridge", false),
        ("fs-matdb", "forl-matdb", true),
        ("fastmcp", "forl-mcp", true),
        ("ftui", "forl-tui", true),
        ("frankensearch", "forl-search-worker", true),
    ];
    for (up, importer, link) in want {
        let u = reg
            .upstreams
            .iter()
            .find(|u| u.name == up)
            .unwrap_or_else(|| panic!("L-4 row `{up}` missing"));
        log(
            "confinement_table_complete",
            up,
            None,
            json!({"sole_importer": u.sole_importer, "link": u.link}),
        );
        assert_eq!(u.sole_importer.as_deref(), Some(importer), "{up}");
        assert_eq!(u.link, link, "{up}");
    }
    // a registry with a confinement row removed no longer has it: the check above would fail on it
    let (_, text) = read_registry();
    let cut = text.replacen("sole_importer = \"forl-thermo-bridge\"\n", "", 1);
    let reg2 = deps_lint::parse_registry(&cut).expect("still parses");
    assert!(
        reg2.upstreams
            .iter()
            .any(|u| u.name == "fs-thermochem" && u.sole_importer.is_none())
    );
}

#[test]
fn deps_transcription_complete() {
    let (reg, text) = read_registry();
    let mech_path = fixtures().join("sec_60_3_deps.toml");
    let mech = std::fs::read_to_string(&mech_path).expect("sec_60_3_deps.toml");
    // the pinned transcription is of the current plan: its section digest matches the plan text
    let plan =
        std::fs::read_to_string(root().join("COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md"))
            .expect("plan");
    let start = plan.find("### 60.3 The crate table").expect("§60.3");
    let end = start + plan[start..].find("### 60.4 ").expect("§60.4");
    let digest = blake3::hash(&plan.as_bytes()[start..end])
        .to_hex()
        .to_string();
    let pinned: toml::Table = mech.parse().expect("toml");
    log(
        "deps_transcription_complete",
        "digest",
        None,
        json!({"plan": digest, "pinned": pinned["section_blake3"]}),
    );
    assert_eq!(
        pinned["section_blake3"].as_str(),
        Some(digest.as_str()),
        "§60.3 changed: rerun extract_sec_60_3.py"
    );
    let diffs = deps_lint::transcription_diff(&reg, &mech).expect("compare");
    log(
        "deps_transcription_complete",
        "diff",
        None,
        json!({"differences": diffs}),
    );
    assert!(diffs.is_empty(), "{diffs:?}");
    // planted: drop one edge and add one
    let dropped = text.replacen(
        "deps = [\"forl-plan\", \"forl-runtime\"]\nupstream = [\"fsci-opt\"",
        "deps = [\"forl-plan\"]\nupstream = [\"fsci-opt\"",
        1,
    );
    assert_ne!(dropped, text);
    let d =
        deps_lint::transcription_diff(&deps_lint::parse_registry(&dropped).expect("parses"), &mech)
            .expect("cmp");
    assert!(
        d.iter()
            .any(|x| x.contains("forl-opt") && x.contains("forl-runtime")),
        "{d:?}"
    );
    let added = text.replacen(
        "name = \"forl-render\"\nlayer = \"U\"\ncodename = \"Sightglass\"\nfirst = \"M1\"\nkloc_m6 = \"3-6\"\ndeps = [\"forl-surface\"]",
        "name = \"forl-render\"\nlayer = \"U\"\ncodename = \"Sightglass\"\nfirst = \"M1\"\nkloc_m6 = \"3-6\"\ndeps = [\"forl-surface\", \"forl-wire\"]",
        1,
    );
    assert_ne!(added, text);
    let d =
        deps_lint::transcription_diff(&deps_lint::parse_registry(&added).expect("parses"), &mech)
            .expect("cmp");
    assert!(
        d.iter()
            .any(|x| x.contains("forl-render") && x.contains("extra")),
        "{d:?}"
    );
    // the CLI agrees
    let o = xtask(&["lint", "deps-transcription"], &root());
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
}

fn registry_variant(tag: &str, text: &str) -> PathBuf {
    let d = work_dir(tag);
    let p = d.join("crates.toml");
    std::fs::write(&p, text).expect("write registry variant");
    p
}

#[test]
fn exit_codes_and_registry_schema() {
    let (_, text) = read_registry();
    let run = |reg: &Path| {
        let r = reg.to_string_lossy().to_string();
        xtask(&["lint", "deps", "--registry", r.as_str()], &root())
    };
    // malformed: an unknown layer -> 2
    let p = registry_variant(
        "unknown_layer",
        &text.replacen("layer = \"S0\"", "layer = \"S9\"", 1),
    );
    let o = run(&p);
    log(
        "exit_codes",
        "unknown_layer",
        o.status.code(),
        json!(String::from_utf8_lossy(&o.stderr)),
    );
    assert_eq!(o.status.code(), Some(2));
    // malformed: an unknown phase, a feature earlier than its crate, a K row without a tier -> 2
    for (tag, from, to) in [
        ("unknown_phase", "first = \"WK0\"", "first = \"M9\""),
        (
            "feature_before_first",
            // forl-claim's first phase is M0; a WK0 feature on it is earlier than the crate
            "{ name = \"data-fitness\", phase = \"M2\" }",
            "{ name = \"data-fitness\", phase = \"WK0\" }",
        ),
        (
            "k_without_tier",
            "layer = \"K\"\ntier = \"K0\"\n",
            "layer = \"K\"\n",
        ),
        (
            "same_layer_mismatch",
            "same_layer = [{ to = \"forl-opt\", declared = \"E->E\" }]\n",
            "\n",
        ),
    ] {
        let v = text.replacen(from, to, 1);
        assert_ne!(v, text, "{tag}: the substitution applied");
        let o = run(&registry_variant(tag, &v));
        log(
            "exit_codes",
            tag,
            o.status.code(),
            json!(String::from_utf8_lossy(&o.stderr)),
        );
        assert_eq!(o.status.code(), Some(2), "{tag}");
    }
    // a duplicate (identical) row -> 2; two different rows with one name -> 6
    let row = "[[crate]]\nname = \"forl-wire\"\nlayer = \"S0\"\ncodename = \"Flange\"\nfirst = \"M0\"\nkloc_m6 = \"2-4\"\ndeps = [\"forl-types\"]\n";
    assert!(text.contains(row));
    let o = run(&registry_variant("duplicate", &format!("{text}\n{row}")));
    assert_eq!(o.status.code(), Some(2), "duplicate row");
    let o = run(&registry_variant(
        "ambiguous",
        &format!("{text}\n{}", row.replace("2-4", "3-5")),
    ));
    log(
        "exit_codes",
        "ambiguous",
        o.status.code(),
        json!(String::from_utf8_lossy(&o.stderr)),
    );
    assert_eq!(o.status.code(), Some(6), "a crate name matching two rows");
    // unreadable -> 5
    let missing = work_dir("missing").join("no-such-registry.toml");
    assert_eq!(run(&missing).status.code(), Some(5), "unreadable registry");
    // not TOML -> 2
    assert_eq!(
        run(&registry_variant("not_toml", "[[crate]\nname="))
            .status
            .code(),
        Some(2)
    );
    // a finding -> 8
    let (o, _) = lint_fixture("planted/k_to_e_planted", None, &[]);
    assert_eq!(o.status.code(), Some(8));
    // a workspace crate with no row -> 2
    let w = work_dir("no_row");
    std::fs::create_dir_all(w.join("crates/forl-nowhere/src")).expect("mkdir");
    std::fs::write(
        w.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/forl-nowhere\"]\n",
    )
    .expect("w");
    std::fs::write(
        w.join("crates/forl-nowhere/Cargo.toml"),
        "[package]\nname = \"forl-nowhere\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n",
    )
    .expect("w");
    std::fs::write(w.join("crates/forl-nowhere/src/lib.rs"), "//! x\n").expect("w");
    let ws = w.to_string_lossy().to_string();
    let reg = root()
        .join("registries/crates.toml")
        .to_string_lossy()
        .to_string();
    let o = xtask(
        &[
            "lint",
            "deps",
            "--root",
            ws.as_str(),
            "--registry",
            reg.as_str(),
        ],
        &w,
    );
    log(
        "exit_codes",
        "no_row",
        o.status.code(),
        json!(String::from_utf8_lossy(&o.stderr)),
    );
    assert_eq!(o.status.code(), Some(2));
    // no FORL-REF code is ever printed
    assert!(!String::from_utf8_lossy(&o.stdout).contains("FORL-REF"));
}

// ---------------------------------------------------------------------------------------------------------------------
// Property test: random layered DAGs pass; one upward edge always fails; edge order never changes the verdict.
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
        (self.next() % n as u64) as usize
    }
}

fn base_registry() -> Registry {
    let (mut reg, _) = read_registry();
    reg.crates.clear();
    reg.dev_rules.clear();
    reg.planner_root = None;
    reg
}

/// A random registry + workspace whose edges obey §60.2, the K tier order and the declared same-layer rule.
fn random_world(rng: &mut Rng, n: usize) -> (Registry, Workspace) {
    let mut reg = base_registry();
    let layers = ["S0", "S1", "K", "E", "V", "U"];
    let mut rows: Vec<CrateRow> = Vec::new();
    for i in 0..n {
        let layer = layers[rng.below(layers.len())];
        rows.push(CrateRow {
            name: format!("forl-p{i}"),
            layer: layer.to_string(),
            tier: (layer == "K").then(|| format!("K{}", rng.below(5))),
            first: "M0".into(),
            deps: Vec::new(),
            late_deps: Vec::new(),
            same_layer: Vec::new(),
            features: Vec::new(),
            upstream: Vec::new(),
            island: None,
            any_deps: false,
        });
    }
    // edges only from a later index to an earlier one (acyclic), and only where the rules allow
    for a in 0..n {
        for b in 0..a {
            if rng.below(3) != 0 {
                continue;
            }
            let (ra, rb) = (&rows[a], &rows[b]);
            if !reg.may_depend(&ra.layer, &rb.layer) {
                continue;
            }
            if ra.layer == "K" && rb.layer == "K" && rb.tier > ra.tier {
                continue;
            }
            let same = ra.layer == rb.layer && (ra.layer == "K" || ra.layer == "E");
            let label = if ra.layer == "K" {
                format!(
                    "{}->{}",
                    ra.tier.clone().unwrap_or_default(),
                    rb.tier.clone().unwrap_or_default()
                )
            } else {
                format!("{0}->{0}", ra.layer)
            };
            let bn = rb.name.clone();
            rows[a].deps.push(bn.clone());
            if same {
                rows[a].same_layer.push((bn, label));
            }
        }
    }
    let mut ws = Workspace::default();
    for r in &rows {
        ws.members.insert(
            r.name.clone(),
            Member {
                name: r.name.clone(),
                key: format!("{}@0.0.0 (path)", r.name),
                deps: r
                    .deps
                    .iter()
                    .map(|d| DeclDep {
                        name: d.clone(),
                        kind: DepKind::Normal,
                        optional: false,
                        enabled_by: vec![],
                        target: None,
                    })
                    .collect(),
                ..Default::default()
            },
        );
    }
    for r in rows {
        reg.crates.insert(r.name.clone(), r);
    }
    (reg, ws)
}

fn graph_findings(reg: &Registry, ws: &Workspace) -> Vec<(String, String, String, String)> {
    let mut rep = Report::default();
    deps_lint::check_graph(
        reg,
        ws,
        &Options {
            only: vec!["L-1".into()],
            krate: None,
        },
        &mut rep,
    )
    .expect("check");
    let mut f: Vec<_> = rep
        .findings
        .into_iter()
        .map(|f| (f.lint, f.subcase, f.krate, f.target))
        .collect();
    f.sort();
    f
}

#[test]
fn property_layered_dags() {
    let mut rng = Rng(0x00F0_12C0_DE02_3BD0);
    let mut upward_checked = 0;
    for round in 0..200 {
        let n = 4 + rng.below(10);
        let (reg, mut ws) = random_world(&mut rng, n);
        let honest = graph_findings(&reg, &ws);
        assert!(
            honest.is_empty(),
            "round {round}: a rule-abiding DAG failed: {honest:?}"
        );
        // metamorphic: permuting each crate's edge order never changes the verdict
        for m in ws.members.values_mut() {
            m.deps.reverse();
        }
        assert_eq!(
            graph_findings(&reg, &ws),
            honest,
            "round {round}: edge order changed the verdict"
        );
        // insert one edge to a layer the source may not depend on
        let names: Vec<String> = reg.crates.keys().cloned().collect();
        let pairs: Vec<(String, String)> = names
            .iter()
            .flat_map(|a| names.iter().map(move |b| (a.clone(), b.clone())))
            .filter(|(a, b)| a != b && !reg.may_depend(&reg.crates[a].layer, &reg.crates[b].layer))
            .collect();
        if pairs.is_empty() {
            continue;
        }
        let (a, b) = pairs[rng.below(pairs.len())].clone();
        ws.members.get_mut(&a).expect("member").deps.push(DeclDep {
            name: b.clone(),
            kind: DepKind::Normal,
            optional: false,
            enabled_by: vec![],
            target: None,
        });
        let bad = graph_findings(&reg, &ws);
        assert!(
            bad.iter()
                .any(|f| f.1 == "layer_upward" && f.2 == a && f.3 == b),
            "round {round}: upward edge {a} -> {b} not caught: {bad:?}"
        );
        upward_checked += 1;
    }
    log(
        "property_layered_dags",
        "rounds",
        None,
        json!({"rounds": 200, "upward_edges_checked": upward_checked}),
    );
    assert!(upward_checked > 100);
}

#[test]
fn registry_late_edges_match_section_60_4() {
    // the late edges the bead names, with their features and phases
    let (reg, _) = read_registry();
    let want: BTreeMap<(&str, &str), (&str, &str)> = BTreeMap::from([
        (("forl-calib", "forl-src"), ("data-fitness", "M2")),
        (("forl-calib", "forl-gym-contract"), ("data-fitness", "M2")),
        (("forl-world", "forl-treasury"), ("books", "M3")),
        (("forl-matdb", "forl-assay"), ("assay", "M1")),
        (("forl-surface", "forl-compile"), ("compile", "M3")),
        (
            ("forl-warrantd", "forl-dispatch-etrm-file"),
            ("etrm-file", "M5"),
        ),
    ]);
    for ((a, b), (f, p)) in want {
        let l = reg.crates[a]
            .late_deps
            .iter()
            .find(|l| l.to == b)
            .unwrap_or_else(|| panic!("{a} -> {b}"));
        assert_eq!((l.feature.as_str(), l.phase.as_str()), (f, p), "{a} -> {b}");
    }
    // the declared same-tier K edges of §60.3
    for (a, b, label) in [
        ("forl-plan", "forl-unitops", "K3->K3"),
        ("forl-plan", "forl-tankage", "K3->K2"),
        ("forl-unitops", "forl-balance", "K3->K2"),
        ("forl-contract", "forl-rulebook", "K1->K1"),
    ] {
        assert!(
            reg.crates[a]
                .same_layer
                .iter()
                .any(|(t, l)| t == b && l == label),
            "{a} -> {b} {label}"
        );
    }
    assert!(
        deps_lint::same_layer_cycles(&reg).is_empty(),
        "the real declared same-layer graph is acyclic"
    );
}
