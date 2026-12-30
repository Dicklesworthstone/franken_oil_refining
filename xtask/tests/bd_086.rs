//! BD-086 (partial): `registries/gates.toml`, the gate register transcribed from plan §64.5/§66 and the §70.17 index by
//! `scripts/gates/gen_gates.py`, loaded through forl-registry's typed schema (`schemas::Gates`).
//!
//! - The live register loads: every row's `predicate_digest` is recomputed here, in Rust, as the BLAKE3 of its text,
//!   so the Python generator and forl-types agree on all 239 registered digests or the load refuses.
//! - xtask's GateRunRef reader (`roster::registered_predicate_digest`) returns the typed row's digest, and
//!   `xtask lint gate-ref` accepts the registered G-WS-01 digest and refuses a stale one.
//! - Each load lint refuses its planted defect with 902 `registry_load_rejected` and its own lint id, through the
//!   library and through `xtask lint registries`.
//!
//! What green does not prove: that the plan's predicate texts are right, or that a §66.9 summary matches the Part it
//! summarises (its row says `predicate_authority = "summary"`). The forl-vv types, `gate_runs.toml`, L-GATE and
//! L-PRED are still BD-086's open scope.

use forl_registry::schemas::{
    CountedRule, GatePhase, GatePredicate, Gates, OperatingCharacteristic,
};
use forl_registry::{Milestone, REGISTRY_LOAD_REJECTED, RegistrySchema, load};
use forl_types::Digest32;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn live() -> String {
    std::fs::read_to_string(repo().join("registries/gates.toml")).expect("registries/gates.toml")
}

static N: AtomicUsize = AtomicUsize::new(0);

fn work_dir(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "bd_086-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&d).expect("create work dir");
    d
}

fn xtask(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("run xtask")
}

/// The `[[gate]]` block of `id` in the register's text: (start, end).
fn block(text: &str, id: &str) -> (usize, usize) {
    let start = text
        .find(&format!("[[gate]]\nid = \"{id}\"\n"))
        .unwrap_or_else(|| panic!("no block for {id}"));
    let end = text[start + 8..]
        .find("\n[[")
        .map(|i| start + 8 + i + 1)
        .unwrap_or(text.len());
    (start, end)
}

/// The register with `old` replaced by `new` inside `id`'s block (exactly once there).
fn edit(id: &str, old: &str, new: &str) -> String {
    let text = live();
    let (a, b) = block(&text, id);
    assert_eq!(
        text[a..b].matches(old).count(),
        1,
        "{id}: {old:?} occurs once in its block"
    );
    format!(
        "{}{}{}",
        &text[..a],
        text[a..b].replacen(old, new, 1),
        &text[b..]
    )
}

/// A planted register refuses with 902 `registry_load_rejected` under `lint`.
fn refuses(planted: &str, lint: &str) {
    let e = load("gates", Milestone::Wk0, planted.as_bytes())
        .expect_err(&format!("the planted register must refuse under {lint}"));
    assert_eq!(e.lint_id(), lint, "{e}");
    let r = e
        .refusal()
        .expect("a load error is a 902")
        .expect("catalogue");
    assert_eq!(r.code().value(), 902);
    assert_eq!(r.subcase(), Some(REGISTRY_LOAD_REJECTED));
}

#[test]
fn the_live_register_loads_with_every_digest_recomputed() {
    let rows = Gates::parse(live().as_bytes()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rows.gates.len(), 252);
    let registered: Vec<_> = rows
        .gates
        .values()
        .filter_map(|g| match &g.predicate {
            GatePredicate::Registered { text, digest, .. } => Some((text, digest)),
            GatePredicate::CitedOnly { .. } => None,
        })
        .collect();
    assert_eq!(registered.len(), 239, "252 rows less 13 cited-only");
    for (text, digest) in &registered {
        assert_eq!(Digest32::of_content(text.as_bytes()), **digest);
    }
    // The pinned vector (also in scripts/gates/test_gen_gates.py), and G-WS-01's digest, which BD-024's tests computed
    // by hand from the same text.
    assert_eq!(
        Digest32::of_content(b"forl").to_string(),
        "b5246870cbb1ae43c934c21f3b5faacbe6d4f33ae2cfcd3680d741ac2fed4823"
    );
    assert_eq!(
        rows.predicate_digest("G-WS-01")
            .map(|d| d.to_string())
            .as_deref(),
        Some("f925e61211bc59a77da171afef8e6b3cc58af363fba105e99b1e193d39b951a0")
    );
    let snap = &rows.gates["G-DATA-SNAP-00"];
    assert_eq!(snap.phase, GatePhase::Exit(Milestone::Wk0));
    assert_eq!(snap.kind, Some('D'));
    assert_eq!(
        snap.claim_kind, None,
        "a data-acquisition gate is a control gate"
    );
    assert_eq!(
        snap.arms.keys().map(String::as_str).collect::<Vec<_>>(),
        ["00a", "00b"]
    );
    assert_eq!(snap.arms["00b"].producers, ["BD-038"]);
    assert_eq!(rows.predicate_digest("G-DISC"), None, "cited only");
    assert_eq!(rows.predicate_digest("PD-08"), None, "index-only key");
    assert_eq!(
        rows.gates["G-SP-03a"].claim_kind.as_deref(),
        Some("Performance")
    );
    assert_eq!(
        rows.gates["G-VV-RG2-01"].phase,
        GatePhase::Exit(Milestone::M0)
    );
    assert_eq!(rows.gates["G-VV-RG1-03"].phase, GatePhase::M2Shared);
    let arms: usize = rows.gates.values().map(|g| g.arms.len()).sum();
    assert_eq!(
        arms, 126,
        "the 125 arms of §70.17's index table and §70.7's prose arm"
    );
    // §70.7 registers G-GYM-01:M2 in prose, since its producer is a `br` child the generated index does not list.
    let gym = &rows.gates["G-GYM-01"].arms["M2"];
    assert_eq!(gym.phase, GatePhase::M2Shared);
    assert_eq!(gym.producers, ["BD-344.1"]);
    assert!(
        gym.source
            .as_deref()
            .is_some_and(|s| s.starts_with("§70.7"))
    );
    assert_eq!(
        snap.arms["00b"].source, None,
        "an index-table arm names no source"
    );
}

#[test]
fn the_xtask_reader_agrees_with_the_typed_row() {
    let rows = Gates::parse(live().as_bytes()).unwrap_or_else(|e| panic!("{e}"));
    let gates = repo().join("registries/gates.toml");
    for id in ["G-WS-01", "G-DATA-SNAP-00", "G-VV-RGR-01", "GRD-PUB-03"] {
        let read = xtask::roster::registered_predicate_digest(&gates, id)
            .unwrap_or_else(|(c, m)| panic!("{id}: exit {c}: {m}"));
        assert_eq!(
            read,
            rows.predicate_digest(id).map(|d| d.to_string()),
            "{id}"
        );
    }
    // A cited-only row registers no digest: the typed row says so, and the reader refuses rather than return one.
    assert_eq!(rows.predicate_digest("G-DISC"), None);
    assert_eq!(
        xtask::roster::registered_predicate_digest(&gates, "G-DISC").map_err(|(c, _)| c),
        Err(2)
    );
    let w = work_dir("gate_ref");
    let check = |digest: &str| {
        let p = w.join(format!("ref-{}.json", &digest[..8]));
        std::fs::write(
            &p,
            format!("{{\"gate\": \"G-WS-01\", \"predicate_digest\": \"{digest}\"}}"),
        )
        .unwrap();
        xtask(
            &[
                "lint",
                "gate-ref",
                &p.display().to_string(),
                "--gates",
                &gates.display().to_string(),
            ],
            &w,
        )
        .status
        .code()
    };
    let registered = rows.predicate_digest("G-WS-01").unwrap().to_string();
    assert_eq!(check(&registered), Some(0), "the registered digest");
    let stale = Digest32::of_content(b"Workspace lints (down-only edges)").to_string();
    assert_eq!(check(&stale), Some(8), "a stale digest");
}

/// BD-086 P1 (S2 G05-Q1): a typed-parse or invariant rejection of `gates.toml` is 902 `registry_load_rejected`, exit
/// 5 at load, naming file, row and lint id; the CI lint reports the same lint id (`the_ci_lint_names_the_same_lint_id`).
#[test]
fn a_rejected_register_is_902_exit_5_naming_file_row_and_lint() {
    let e = load(
        "gates",
        Milestone::Wk0,
        edit("G-WS-01", "Workspace lints:", "Workspace lint:").as_bytes(),
    )
    .expect_err("a drifted predicate text");
    let r = e.refusal().expect("a 902").expect("catalogue");
    assert_eq!(r.code().value(), 902);
    assert_eq!(r.subcase(), Some(REGISTRY_LOAD_REJECTED));
    assert_eq!(r.exit().value(), 5);
    assert_eq!(e.file(), "registries/gates.toml");
    assert_eq!(e.row, "G-WS-01");
    assert_eq!(e.lint_id(), "gates/predicate-digest");
}

#[test]
fn a_hand_edited_digest_or_text_refuses() {
    let rows = Gates::parse(live().as_bytes()).unwrap();
    let d = rows.predicate_digest("G-WS-01").unwrap().to_string();
    refuses(
        &edit("G-WS-01", &d, &"0".repeat(64)),
        "gates/predicate-digest",
    );
    refuses(
        &edit("G-WS-01", "Workspace lints:", "Workspace lint:"),
        "gates/predicate-digest",
    );
    refuses(
        &edit("G-WS-01", &d, &d.to_uppercase()),
        "registry/bad-value",
    );
}

/// §66.1: a gate that decides by chance says how often it is wrong, or that its study says so.
#[test]
fn a_statistical_row_says_how_often_it_is_wrong() {
    let with = |members: &str| {
        let kind = "kind = \"I\"\n";
        edit("G-WS-01", kind, &format!("{kind}{members}"))
    };
    let oc = |members: &str| {
        let rows = Gates::parse(with(members).as_bytes()).unwrap_or_else(|e| panic!("{e}"));
        rows.gates["G-WS-01"].oc
    };
    assert_eq!(oc(""), None, "a row that is not marked has none");
    assert_eq!(
        oc("statistical = true\noc = { study_decl = true }\n"),
        Some(OperatingCharacteristic::InStudyDecl)
    );
    // §64.10's example: 1,000 trials with at most 38 alarms.
    let rule = "statistical = true\noc = { trials = 1000, at_most = 38, p_good = 0.025, pass_at_good = 0.9949, \
                p_bad = 0.05, pass_at_bad = 0.0433 }\n";
    assert_eq!(
        oc(rule),
        Some(OperatingCharacteristic::Counted(CountedRule {
            trials: 1000,
            at_least: 0,
            at_most: 38,
            good: (250, 9949),
            bad: Some((500, 433)),
        }))
    );
    refuses(&with("statistical = true\n"), "gates/oc-undeclared");
    refuses(
        &with(&rule.replace("at_most = 38", "at_most = 1001")),
        "gates/oc",
    );
    refuses(
        &with(&rule.replace("0.0433", "1.0433")),
        "registry/bad-value",
    );
    // Chances on a row that is not marked would be read by nobody.
    refuses(
        &with(&rule.replace("statistical = true\n", "")),
        "registry/unknown-field",
    );
}

#[test]
fn rows_kinds_and_claim_kinds() {
    let text = live();
    let (a, b) = block(&text, "G-WS-01");
    refuses(&format!("{text}\n{}", &text[a..b]), "gates/duplicate-id");
    refuses(
        &edit("G-M0-CROSSWALK", "kind = \"K\"", "kind = \"Q\""),
        "registry/bad-value",
    );
    refuses(
        &edit("G-M0-CROSSWALK", "claim_kind = \"KnownAnswers\"\n", ""),
        "gates/claim-kind",
    );
    refuses(
        &edit(
            "G-WS-01",
            "kind = \"I\"\n",
            "kind = \"I\"\nclaim_kind = \"KnownAnswers\"\n",
        ),
        "gates/claim-kind",
    );
    refuses(
        &edit(
            "G-M0-CROSSWALK",
            "claim_kind = \"KnownAnswers\"",
            "claim_kind = \"Parity\"",
        ),
        "gates/claim-kind",
    );
    refuses(
        &edit(
            "G-WS-01",
            "phase = \"WK0\"\nphase_text",
            "phase = \"M2′\"\nphase_text",
        ),
        "registry/bad-value",
    );
    refuses(
        &edit(
            "G-WS-01",
            "owner = \"xtask\"",
            "owner = \"xtask\"\nowners = \"xtask\"",
        ),
        "registry/unknown-field",
    );
}

#[test]
fn predicates_homes_and_counts() {
    refuses(
        &edit(
            "G-DISC",
            "cited_only = true\n",
            &format!(
                "cited_only = true\npredicate_digest = \"{}\"\n",
                "0".repeat(64)
            ),
        ),
        "gates/predicate",
    );
    refuses(
        &edit("G-WS-01", "predicate_home = \"§60.5\"\n", ""),
        "gates/summary-home",
    );
    refuses(
        &live().replacen("gate_count = 252", "gate_count = 251", 1),
        "gates/gate-count",
    );
    refuses(
        &edit(
            "G-Q001",
            "aliases = [\"GATE-Q001\"]",
            "aliases = [\"G-WS-01\"]",
        ),
        "gates/alias",
    );
}

#[test]
fn arms_and_producers() {
    refuses(
        &edit(
            "G-DATA-SNAP-00",
            "  { arm = \"00b\",",
            "  { arm = \"00a\", phase = \"WK0\", producers = [\"BD-013\"], disposition = \"Pass\" },\n  { arm = \"00b\",",
        ),
        "gates/duplicate-arm",
    );
    refuses(
        &edit("G-DATA-SNAP-00", "arm = \"00b\"", "arm = \"00 b\""),
        "registry/bad-id",
    );
    refuses(
        &edit(
            "G-WS-01",
            "producers = [\"BD-024\"]",
            "producers = [\"BD-24\"]",
        ),
        "registry/bad-id",
    );
}

#[test]
fn the_ci_lint_names_the_same_lint_id() {
    let w = work_dir("lint_registries");
    let planted = w.join("gates.toml");
    std::fs::write(
        &planted,
        edit("G-WS-01", "Workspace lints:", "Workspace lint:"),
    )
    .unwrap();
    let o = xtask(
        &[
            "lint",
            "registries",
            "--root",
            &repo().display().to_string(),
            "--installed",
            "WK0",
            "--file",
            &format!("gates={}", planted.display()),
        ],
        &w,
    );
    let out = String::from_utf8_lossy(&o.stdout);
    assert_eq!(
        o.status.code(),
        Some(8),
        "{out}\n{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let rec: serde_json::Value =
        serde_json::from_str(out.lines().next().expect("one record")).unwrap();
    assert_eq!(rec["verdict"], "rejected");
    assert_eq!(rec["lint_id"], "gates/predicate-digest");
    assert_eq!(rec["row"], "G-WS-01");
    let o = xtask(
        &[
            "lint",
            "registries",
            "--root",
            &repo().display().to_string(),
            "--installed",
            "WK0",
            "--file",
            &format!("gates={}", repo().join("registries/gates.toml").display()),
        ],
        &w,
    );
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
}
