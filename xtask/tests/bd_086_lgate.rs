//! BD-086 (partial): L-GATE's registry form, `xtask lint gates` (`xtask::gate_lint`), over `registries/gates.toml` and
//! the `br` export's `gate:` labels (§71.2 rule 4).
//!
//! - The live tracker: every gate and arm has one phase-eligible producer, or is a pointer row, and every label
//!   resolves (`--all-phases`, exit 0).
//! - An honest graph rebuilt from the register's own producers is clean; each planted defect from the bead's e2e
//!   steps (the `INV-RT-03` row deleted, an M0 producer mapping removed) and each other rule fails with its lint id,
//!   naming the gate, arm and beads.
//! - L-PRED's GateRunRef half (`xtask lint gate-ref`): a run naming an arm its gate does not register fails (exit 8,
//!   the bead's e2e step 7 "append a run with an unregistered arm"); a registered arm or a null arm passes.
//!
//! What green does not prove: that a producer's work meets the predicate, or L-PRED's acceptance-text half (an
//! acceptance's copied conflicting threshold), which is not built.

use forl_registry::schemas::{GatePhase, Gates, GatesRows};
use forl_registry::{Milestone, RegistrySchema};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use xtask::close_lint::Issue;
use xtask::gate_lint::{Finding, Report, check};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn live_text() -> String {
    std::fs::read_to_string(repo().join("registries/gates.toml")).expect("registries/gates.toml")
}

fn register(text: &str) -> GatesRows {
    Gates::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{e}"))
}

static N: AtomicUsize = AtomicUsize::new(0);

fn work_dir(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "bd_086_lgate-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&d).expect("create work dir");
    d
}

fn xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(repo())
        .output()
        .expect("run xtask")
}

/// The tracker export: `$FORL_BD024_ISSUES` (relative to the repository root), else `.beads/issues.jsonl`, as BD-024's
/// tests read it (an rch worker gets no `.beads/`).
fn live_issues() -> PathBuf {
    match std::env::var("FORL_BD024_ISSUES") {
        Ok(p) => repo().join(p),
        Err(_) => repo().join(".beads/issues.jsonl"),
    }
}

fn issue(bead: &str, phase: Option<&str>, labels: &[String]) -> Issue {
    let mut l: Vec<String> = labels.to_vec();
    if let Some(p) = phase {
        l.push(format!("phase:{p}"));
    }
    Issue {
        id: format!("syn-{bead}"),
        bead: bead.to_string(),
        status: "open".to_string(),
        closed_at: None,
        close_reason: None,
        labels: l,
        blocks: Vec::new(),
    }
}

/// An honest graph from the register itself: each named producer carries the label of every target it produces and
/// is phased at the earliest of them. Pointer rows get no carrier (they are covered through their target).
fn honest(rows: &GatesRows) -> Vec<Issue> {
    let mut beads: BTreeMap<String, (GatePhase, Vec<String>)> = BTreeMap::new();
    let mut add = |bead: &String, label: String, phase: GatePhase| {
        let e = beads.entry(bead.clone()).or_insert((phase, Vec::new()));
        if phase.ordinal() < e.0.ordinal() {
            e.0 = phase;
        }
        e.1.push(label);
    };
    for row in rows.gates.values() {
        for b in &row.index {
            for p in &b.producers {
                add(p, format!("gate:{}", row.id), b.phase);
            }
        }
        for (arm, b) in &row.arms {
            for p in &b.producers {
                add(p, format!("gate:{}:{arm}", row.id), b.phase);
            }
        }
    }
    beads
        .iter()
        .map(|(b, (p, labels))| issue(b, Some(p.as_str()), labels))
        .collect()
}

/// The number of targets L-GATE checks, counted from the typed rows: a row target when a row has no arms or has an
/// arm-less binding, plus one per arm.
fn targets(rows: &GatesRows) -> usize {
    rows.gates
        .values()
        .map(|r| usize::from(r.arms.is_empty() || !r.index.is_empty()) + r.arms.len())
        .sum()
}

fn run(rows: &GatesRows, issues: &[Issue]) -> Report {
    check(rows, issues, Milestone::Wk0, true)
}

fn only<'a>(r: &'a Report, lint_id: &str) -> Vec<&'a Finding> {
    r.findings.iter().filter(|f| f.lint_id == lint_id).collect()
}

/// `graph` with `bead`'s labels changed by `f`.
fn with(graph: &[Issue], bead: &str, f: impl Fn(&mut Issue)) -> Vec<Issue> {
    let mut g = graph.to_vec();
    let i = g
        .iter_mut()
        .find(|i| i.bead == bead)
        .unwrap_or_else(|| panic!("no {bead} in the graph"));
    f(i);
    g
}

#[test]
fn the_live_tracker_has_one_producer_per_gate_and_arm() {
    let issues = live_issues();
    let o = xtask(&[
        "lint",
        "gates",
        "--root",
        &repo().display().to_string(),
        "--issues",
        &issues.display().to_string(),
        "--all-phases",
    ]);
    let out = String::from_utf8_lossy(&o.stdout);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{out}\n{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let summary: serde_json::Value =
        serde_json::from_str(out.lines().last().expect("a summary")).expect("JSON");
    let rows = register(&live_text());
    assert_eq!(summary["rule"], "L-GATE");
    assert_eq!(summary["findings"], 0);
    assert_eq!(summary["targets"], targets(&rows));
    assert_eq!(summary["covered"], targets(&rows));
    assert!(summary["via_pointer"].as_u64().unwrap() >= 1, "{summary}");
    assert_eq!(
        summary["held"].as_array().unwrap().len(),
        13,
        "cited-only rows"
    );
}

#[test]
fn an_honest_graph_from_the_register_is_clean() {
    let rows = register(&live_text());
    let r = run(&rows, &honest(&rows));
    assert_eq!(r.findings, Vec::<Finding>::new());
    assert_eq!(r.targets, targets(&rows));
    assert_eq!(r.covered, r.targets);
    assert_eq!(
        r.via_pointer, 5,
        "G-INTEG-04, G-M1-GYM-POWER, G-M1-ORACLES, G-PS-05, G-SP-02"
    );
    assert!(r.held.contains(&"INV-RT-03".to_string()) && r.held.contains(&"G-DISC".to_string()));
}

/// The bead's e2e step 7: delete the `INV-RT-03` row → L-GATE fails naming the §70.17 key and its producer BD-042.
#[test]
fn a_deleted_index_key_row_names_the_key_and_its_producer() {
    let text = live_text();
    let start = text
        .find("[[gate]]\nid = \"INV-RT-03\"\n")
        .expect("INV-RT-03 row");
    let end = start + 8 + text[start + 8..].find("\n[[").expect("next table") + 1;
    let gone = format!("{}{}", &text[..start], &text[end..]).replacen(
        "gate_count = 252",
        "gate_count = 251",
        1,
    );
    let honest_graph = honest(&register(&text));
    let r = run(&register(&gone), &honest_graph);
    let f = only(&r, "gate/unresolved-label");
    assert_eq!(f.len(), 1, "{:#?}", r.findings);
    assert_eq!(
        (f[0].gate.as_str(), f[0].beads.as_slice()),
        ("INV-RT-03", &["BD-042".to_string()][..])
    );
    assert!(f[0].due);
    assert_eq!(r.findings.len(), 1, "{:#?}", r.findings);
}

/// The bead's e2e step 3: remove one M0 producer mapping → L-GATE fails naming the arm.
#[test]
fn a_removed_m0_producer_label_names_the_arm() {
    let rows = register(&live_text());
    let g = with(&honest(&rows), "BD-295", |i| {
        i.labels.retain(|l| l != "gate:G-RT-01:M0")
    });
    let r = run(&rows, &g);
    let none = only(&r, "gate/no-producer");
    assert_eq!(none.len(), 1, "{:#?}", r.findings);
    assert_eq!(
        (none[0].gate.as_str(), none[0].arm.as_deref()),
        ("G-RT-01", Some("M0"))
    );
    let label = only(&r, "gate/producer-label");
    assert_eq!(label.len(), 1);
    assert_eq!(label[0].beads, ["BD-295"]);
    // Due at M0, so a WK0 run reports it without failing; at M0 it fails.
    let at_wk0 = check(&rows, &g, Milestone::Wk0, false);
    assert!(!at_wk0.findings.is_empty() && at_wk0.due() == 0);
    assert_eq!(check(&rows, &g, Milestone::M0, false).due(), 2);
}

#[test]
fn a_late_producer_a_second_producer_and_a_folded_epic() {
    let rows = register(&live_text());
    let base = honest(&rows);
    // BD-024 produces G-WS-01 at WK0; phased M1 it is late.
    let late = with(&base, "BD-024", |i| {
        i.labels.retain(|l| !l.starts_with("phase:"));
        i.labels.push("phase:M1".into());
    });
    let r = run(&rows, &late);
    let f = only(&r, "gate/late-producer");
    assert!(
        f.iter()
            .any(|f| f.gate == "G-WS-01" && f.beads == ["BD-024"]),
        "{:#?}",
        r.findings
    );
    // An unrelated bead also carrying G-WS-01 makes two producers.
    let mut two = base.clone();
    two.push(issue("BD-999", Some("WK0"), &["gate:G-WS-01".to_string()]));
    let r = run(&rows, &two);
    let f = only(&r, "gate/one-producer");
    assert_eq!(f.len(), 1, "{:#?}", r.findings);
    assert_eq!(f[0].beads, ["BD-024", "BD-999"]);
    // BD-024's own child carrying it too folds the epic into the child: still one producer, no finding beyond the
    // register naming BD-024 (which still carries the label).
    let mut child = base.clone();
    child.push(issue(
        "BD-024.1",
        Some("WK0"),
        &["gate:G-WS-01".to_string()],
    ));
    let r = run(&rows, &child);
    assert_eq!(r.findings, Vec::<Finding>::new());
    assert_eq!(r.folded_epics, 1);
}

#[test]
fn labels_resolve_through_aliases_and_registered_arms_only() {
    let rows = register(&live_text());
    let base = honest(&rows);
    // GATE-Q001 is G-Q001's exact alias: BD-187's child carrying it resolves to G-Q001, and the epic BD-187 (G-Q001's
    // registered producer) folds into it.
    let mut alias = base.clone();
    alias.push(issue(
        "BD-187.1",
        Some("M1"),
        &["gate:GATE-Q001".to_string()],
    ));
    let r = run(&rows, &alias);
    assert_eq!(r.findings, Vec::<Finding>::new());
    assert_eq!(r.folded_epics, 1);
    // GATE-<X> reads as G-<X> without a listed alias (ADR-006): an unrelated bead carrying GATE-WS-01 is G-WS-01's
    // second producer, not an unresolved label.
    let mut rule = base.clone();
    rule.push(issue(
        "BD-998",
        Some("WK0"),
        &["gate:GATE-WS-01".to_string()],
    ));
    let r = run(&rows, &rule);
    assert!(
        only(&r, "gate/unresolved-label").is_empty(),
        "{:#?}",
        r.findings
    );
    assert_eq!(only(&r, "gate/one-producer")[0].beads, ["BD-024", "BD-998"]);
    // An unregistered arm and an unknown key.
    let bad = with(&base, "BD-038", |i| {
        i.labels.push("gate:G-DATA-SNAP-00:00c".into());
        i.labels.push("gate:G-NOPE-01".into());
    });
    let r = run(&rows, &bad);
    let arm = only(&r, "gate/unregistered-arm");
    assert_eq!(arm.len(), 1, "{:#?}", r.findings);
    assert_eq!(
        (arm[0].gate.as_str(), arm[0].arm.as_deref()),
        ("G-DATA-SNAP-00", Some("00c"))
    );
    assert!(arm[0].detail.contains("[00a, 00b]"), "{}", arm[0].detail);
    let key = only(&r, "gate/unresolved-label");
    assert_eq!(
        (key[0].gate.as_str(), key[0].beads.as_slice()),
        ("G-NOPE-01", &["BD-038".to_string()][..])
    );
    // Both are due at any milestone.
    assert_eq!(check(&rows, &bad, Milestone::Wk0, false).due(), 2);
}

#[test]
fn a_pointer_row_is_covered_only_through_its_target() {
    let rows = register(&live_text());
    // G-SP-02 points at G-VV-RG2-01; with G-VV-RG2-01's producers gone, both fail.
    let g: Vec<Issue> = honest(&rows)
        .into_iter()
        .map(|mut i| {
            i.labels.retain(|l| !l.starts_with("gate:G-VV-RG2-01"));
            i
        })
        .collect();
    let r = run(&rows, &g);
    let none: Vec<_> = only(&r, "gate/no-producer")
        .iter()
        .map(|f| (f.gate.clone(), f.arm.clone()))
        .collect();
    for (gate, arm) in [
        ("G-VV-RG2-01", Some("M0")),
        ("G-VV-RG2-01", Some("M1")),
        ("G-SP-02", None),
        ("G-M1-ORACLES", None),
    ] {
        assert!(
            none.contains(&(gate.to_string(), arm.map(String::from))),
            "{gate} {arm:?} in {none:?}"
        );
    }
    let sp02 = only(&r, "gate/no-producer")
        .into_iter()
        .find(|f| f.gate == "G-SP-02")
        .unwrap();
    assert!(
        sp02.detail.contains("pointer target G-VV-RG2-01"),
        "{}",
        sp02.detail
    );
}

#[test]
fn a_carrier_without_a_phase_label() {
    let rows = register(&live_text());
    let g = with(&honest(&rows), "BD-024", |i| {
        i.labels.retain(|l| !l.starts_with("phase:"))
    });
    let r = run(&rows, &g);
    assert_eq!(only(&r, "gate/bead-phase").len(), 1, "{:#?}", r.findings);
    assert!(
        only(&r, "gate/late-producer")
            .iter()
            .any(|f| f.gate == "G-WS-01")
    );
}

#[test]
fn the_cli_exits_8_on_a_due_finding_and_5_on_a_refused_register() {
    let w = work_dir("cli");
    let rows = register(&live_text());
    let g = with(&honest(&rows), "BD-024", |i| {
        i.labels.retain(|l| l != "gate:G-WS-01")
    });
    let jsonl: String = g
        .iter()
        .map(|i| {
            format!(
                "{}\n",
                serde_json::json!({"id": i.id, "title": format!("{} synthetic", i.bead), "status": i.status,
                                   "external_ref": i.bead, "labels": i.labels})
            )
        })
        .collect();
    let issues = w.join("issues.jsonl");
    std::fs::write(&issues, jsonl).unwrap();
    let o = xtask(&[
        "lint",
        "gates",
        "--root",
        &repo().display().to_string(),
        "--issues",
        &issues.display().to_string(),
        "--installed",
        "WK0",
    ]);
    let out = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code(), Some(8), "{out}");
    let lines: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(
        lines.iter().any(|v| v["lint_id"] == "gate/no-producer"
            && v["gate"] == "G-WS-01"
            && v["due"] == true)
    );
    let planted = w.join("gates.toml");
    std::fs::write(
        &planted,
        live_text().replacen("Workspace lints:", "Workspace lint:", 1),
    )
    .unwrap();
    let o = xtask(&[
        "lint",
        "gates",
        "--root",
        &repo().display().to_string(),
        "--issues",
        &issues.display().to_string(),
        "--gates",
        &planted.display().to_string(),
        "--installed",
        "WK0",
    ]);
    let out = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code(), Some(5), "{out}");
    let summary: serde_json::Value = serde_json::from_str(out.lines().last().unwrap()).unwrap();
    assert_eq!(summary["lint_id"], "gates/predicate-digest");
    assert_eq!(summary["row"], "G-WS-01");
}

/// L-PRED's GateRunRef half (BD-086 P2; e2e step 7): the arm must be null or registered on the gate's row.
#[test]
fn a_gate_run_ref_with_an_unregistered_arm_fails() {
    let w = work_dir("arm");
    let rows = register(&live_text());
    let gates = repo().join("registries/gates.toml");
    let snap = rows.predicate_digest("G-DATA-SNAP-00").unwrap().to_string();
    let ws = rows.predicate_digest("G-WS-01").unwrap().to_string();
    let case = |name: &str, gate: &str, arm: serde_json::Value, digest: &str| {
        let p = w.join(format!("{name}.json"));
        std::fs::write(
            &p,
            serde_json::json!({"gate": gate, "arm": arm, "predicate_digest": digest}).to_string(),
        )
        .unwrap();
        let o = xtask(&[
            "lint",
            "gate-ref",
            &p.display().to_string(),
            "--gates",
            &gates.display().to_string(),
        ]);
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    assert_eq!(
        case("00a", "G-DATA-SNAP-00", "00a".into(), &snap).0,
        Some(0)
    );
    assert_eq!(
        case("00b", "G-DATA-SNAP-00", "00b".into(), &snap).0,
        Some(0)
    );
    assert_eq!(
        case("null", "G-DATA-SNAP-00", serde_json::Value::Null, &snap).0,
        Some(0)
    );
    assert_eq!(
        case("ws", "G-WS-01", serde_json::Value::Null, &ws).0,
        Some(0)
    );
    let (code, err) = case("00c", "G-DATA-SNAP-00", "00c".into(), &snap);
    assert_eq!(code, Some(8), "{err}");
    assert!(
        err.contains(
            "arm 00c is not registered on the G-DATA-SNAP-00 row (registered: [00a, 00b])"
        ),
        "{err}"
    );
    // A per-ISA label is not an arm: it goes in `configuration` or `scope`.
    let (code, err) = case("isa", "G-WS-01", "x86_64".into(), &ws);
    assert_eq!(code, Some(8), "{err}");
    assert!(err.contains("registered: []"), "{err}");
    assert_eq!(case("num", "G-DATA-SNAP-00", 7.into(), &snap).0, Some(2));
    // The digest check still runs on a registered arm.
    assert_eq!(
        case("stale", "G-DATA-SNAP-00", "00a".into(), &ws).0,
        Some(8)
    );
}
