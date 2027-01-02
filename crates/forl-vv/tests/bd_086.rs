//! BD-086: the claim rows, the runs on record and the chances of the statistical gates, over the repository's own registers.
//!
//! Every rule has a planted fault beside an honest case. L-GATE is `forl-registry`'s, with its tests in `xtask/tests/bd_086_lgate.rs`, the gate
//! register's in `xtask/tests/bd_086.rs`, and the commands' in `xtask/tests/bd_086_claims.rs`.
//!
//! What green does not prove: that a gate named here was ever run, or that its planted defect was tried.

use forl_registry::schemas::{
    ClaimRow, Crates, CratesRows, GateRunRow, GateRunRows, GateRuns, GateVerdict, Gates, GatesRows,
    ImplStatus, Milestones, MilestonesRows, OperatingCharacteristic, OraclesRows, admit_gates,
    read_claims,
};
use forl_registry::{Milestone, RegistrySchema};
use forl_types::{DeterminismClass, Digest32, HostScope, UtcInstant};
use forl_vv::claims::{Ceiling, GateState, Registers, Shown, before_the_run, check, state};
use forl_vv::lpred::{self, Bead};
use forl_vv::readiness::{OnRecord, ReceiptPredicate, ReceiptTerm};
use forl_vv::runs::{GateRunRef, Wanted, additions, cite, lost};
use forl_vv::{Fault, odds};
use forl_wire::GitRev;
use std::collections::{BTreeMap, BTreeSet};

const GATES: &str = include_str!("../../../registries/gates.toml");
const RUNS: &str = include_str!("../../../registries/gate_runs.toml");
const CRATES: &str = include_str!("../../../registries/crates.toml");
const MILESTONES: &str = include_str!("../../../registries/milestones.toml");
const CLAIMS: &str = include_str!("../../../forl-claims.json");
const HONEST_ROW: &str = include_str!("../../../tests/fixtures/bd_086/honest_m0_row.json");
const M3_ROW: &str = include_str!("../../../tests/fixtures/bd_086/planted_m3_row.json");
/// Week 0's records, as their producer wrote them.
const WEEK_0: [(&str, &str); 4] = [
    (
        "evidence/BD-024/gate_run_ref.json",
        include_str!("../../../evidence/BD-024/gate_run_ref.json"),
    ),
    (
        "evidence/BD-024/gate_run_ref-e203fff.json",
        include_str!("../../../evidence/BD-024/gate_run_ref-e203fff.json"),
    ),
    (
        "evidence/BD-024/gate_run_ref-2e5d49c.json",
        include_str!("../../../evidence/BD-024/gate_run_ref-2e5d49c.json"),
    ),
    (
        "evidence/BD-024/gate_run_ref-25f1337.json",
        include_str!("../../../evidence/BD-024/gate_run_ref-25f1337.json"),
    ),
];

fn gates() -> GatesRows {
    Gates::parse(GATES.as_bytes()).expect("the gate register")
}

fn gate_runs(text: &str) -> GateRunRows {
    GateRuns::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{e}"))
}

struct Live {
    gates: GatesRows,
    runs: GateRunRows,
    crates: CratesRows,
    milestones: MilestonesRows,
    /// No row names an oracle yet, so none is needed here. `bd_093.rs` has the rules.
    oracles: OraclesRows,
    ceilings: BTreeMap<String, Ceiling>,
}

impl Live {
    fn new() -> Self {
        Self {
            gates: gates(),
            runs: gate_runs(RUNS),
            crates: Crates::parse(CRATES.as_bytes()).expect("the crate register"),
            milestones: Milestones::parse(MILESTONES.as_bytes()).expect("the milestones"),
            oracles: OraclesRows::default(),
            ceilings: BTreeMap::new(),
        }
    }

    fn on(&self) -> Registers<'_> {
        Registers {
            gates: &self.gates,
            runs: &self.runs,
            crates: &self.crates,
            milestones: &self.milestones,
            oracles: &self.oracles,
            ceilings: &self.ceilings,
        }
    }
}

fn claims() -> Vec<ClaimRow> {
    read_claims(CLAIMS.as_bytes()).unwrap_or_else(|e| panic!("{e}"))
}

fn ids(faults: &[Fault]) -> BTreeSet<&'static str> {
    faults.iter().map(|f| f.lint_id).collect()
}

/// The register with `old` replaced once inside the row of one gate.
fn edited(id: &str, old: &str, new: &str) -> String {
    let from = GATES.find(&format!("id = \"{id}\"\n")).expect(id);
    let to = GATES[from..]
        .find("\n[[gate]]")
        .map_or(GATES.len(), |n| from + n);
    let block = &GATES[from..to];
    assert!(block.contains(old), "{id} has no {old:?}");
    format!(
        "{}{}{}",
        &GATES[..from],
        block.replacen(old, new, 1),
        &GATES[to..]
    )
}

#[test]
fn claim_rows_cover_m0_gates() {
    let live = Live::new();
    let rows = claims();
    let faults = check(&rows, live.on());
    assert!(faults.is_empty(), "{faults:#?}");
    for row in &rows {
        assert_eq!(row.build, "M0", "{}", row.key());
        assert!(!row.owner_crates.is_empty() && !row.gates.is_empty());
        for g in &row.gates {
            let by_register = live.gates.gates[&g.gate].planted_honest.is_some();
            assert!(
                by_register || (g.planted.is_some() && g.honest.is_some()),
                "{}",
                g.gate
            );
            assert!(
                g.run.is_none() && g.liveness.is_none(),
                "{}: nothing was run yet",
                g.gate
            );
        }
    }
    // Each row is needed: without it, its gates have none.
    for n in 0..rows.len() {
        let mut fewer = rows.clone();
        let gone = fewer.remove(n);
        let faults = check(&fewer, live.on());
        assert_eq!(
            ids(&faults),
            BTreeSet::from(["claims/no-row"]),
            "{}",
            gone.key()
        );
        assert_eq!(faults.len(), gone.gates.len());
    }
}

#[test]
fn lint6_planted_m3_row_fails() {
    let live = Live::new();
    let with = |text: &str| {
        let mut rows = claims();
        rows.extend(read_claims(text.as_bytes()).unwrap_or_else(|e| panic!("{e}")));
        check(&rows, live.on())
    };
    assert_eq!(with(HONEST_ROW), Vec::new());
    let faults = with(M3_ROW);
    assert_eq!(
        ids(&faults),
        BTreeSet::from(["claims/early-row"]),
        "{faults:#?}"
    );
    assert!(faults[0].row.starts_with("treasury.") && faults[0].detail.contains("forl-treasury"));
}

#[test]
fn every_fault_of_a_row_has_its_name() {
    let mut live = Live::new();
    let today = live.gates.predicate_digest("G-SUB-RESOLVE");
    let today = today.expect("a predicate").to_string();
    let earlier = record(None, "direct", "aarch64", "pass", 'a').replace(&today, &"1".repeat(64));
    live.runs = gate_runs(&appended(&[earlier]));
    let base = claims();
    let at = |gate: &str| {
        base.iter()
            .position(|r| r.gates[0].gate == gate)
            .expect(gate)
    };
    let planted = |gate: &str, change: &dyn Fn(&mut ClaimRow)| {
        let mut rows = base.clone();
        change(&mut rows[at(gate)]);
        check(&rows, live.on())
    };
    let some = |f: Vec<Fault>, id: &str| assert!(ids(&f).contains(id), "{id}: {f:#?}");
    some(
        planted("G-QTY-01", &|r| r.owner_crates[0] = "forl-nobody".into()),
        "claims/unknown-crate",
    );
    some(
        planted("G-QTY-01", &|r| r.gates[0].gate = "G-QTY-99".into()),
        "claims/unknown-gate",
    );
    some(
        planted("G-QTY-01", &|r| r.gates[0].arm = Some("arm64".into())),
        "claims/unknown-gate",
    );
    some(
        planted("G-QTY-01", &|r| r.gates[0].gate = "INV-RT-03".into()),
        "claims/no-predicate",
    );
    some(
        planted("G-QTY-01", &|r| r.gates[0].honest = None),
        "claims/one-sided",
    );
    some(planted("G-QTY-01", &|r| r.kind = None), "claims/two-kinds");
    some(
        planted("G-QTY-01", &|r| {
            r.gates[0].run = Some(Digest32::from_bytes([1; 32]))
        }),
        "claims/run",
    );
    some(
        planted("G-QTY-01", &|r| {
            r.determinism = DeterminismClass::C1SameIsaWorkerInv
        }),
        "claims/ceiling",
    );
    some(
        planted("G-QTY-01", &|r| r.host_scope = HostScope::CrossIsa),
        "claims/ceiling",
    );
    // A run of the gate under today's predicate may be cited. One that names no predicate, one of an earlier predicate and one
    // of another gate may not.
    let [bare, bound, ..] = &live.runs.runs[..] else {
        panic!("week 0's runs")
    };
    let cites = |gate: &str, digest| planted(gate, &|r| r.gates[0].run = Some(digest));
    assert_eq!(cites("G-WS-01", bound.digest), Vec::new());
    // Nobody may cite a run that never came to its end.
    let mut open = Live::new();
    let last = bound.digest;
    let of = |r: &&mut GateRunRow| r.digest == last;
    open.runs
        .runs
        .iter_mut()
        .find(of)
        .expect("the run")
        .run
        .finished = None;
    let mut rows = base.clone();
    rows[at("G-WS-01")].gates[0].run = Some(last);
    some(check(&rows, open.on()), "claims/run");
    // A number needs a gate that judges it. Here the same gate stands there, and only a control gate has to pass.
    some(
        planted("G-QTY-01", &|r| {
            let mut control = base[at("G-WS-01")].gates[0].clone();
            control.run = None;
            r.gates.push(control);
            r.mandatory_gates = vec!["G-WS-01".into()];
        }),
        "claims/control-only",
    );
    // G-STORE-01 is forl-store's in the register.
    some(
        planted("G-STORE-01", &|r| {
            r.owner_crates = vec!["forl-types".into()]
        }),
        "claims/owner",
    );
    // A row that another one replaced holds no gate any more, and the other one has to be there.
    let by = base[at("G-QTY-01")].digest;
    let replaced = planted("G-STORE-01", &|r| r.superseded_by = Some(by));
    assert_eq!(
        ids(&replaced),
        BTreeSet::from(["claims/no-row"]),
        "{replaced:#?}"
    );
    some(
        planted("G-STORE-01", &|r| {
            r.superseded_by = Some(Digest32::from_bytes([1; 32]))
        }),
        "claims/superseded",
    );
    some(cites("G-WS-01", bare.digest), "claims/run");
    some(cites("G-QTY-01", bound.digest), "claims/run");
    let earlier = live.runs.runs.last().expect("the appended run").digest;
    some(cites("G-SUB-RESOLVE", earlier), "claims/run");
}

/// X2 finding 112: an owner that is exact on every processor cannot say so for a result that rests on a crate which is not.
#[test]
fn a_row_claims_no_more_than_the_weakest_crate_below_it() {
    let mut live = Live::new();
    let rows = claims();
    let n = rows
        .iter()
        .position(|r| r.gates[0].gate == "G-STORE-01")
        .expect("the store's row");
    let mut wanted = rows.clone();
    wanted[n].determinism = DeterminismClass::C0ExactCrossIsa;
    wanted[n].host_scope = HostScope::CrossIsa;
    let exact = (DeterminismClass::C0ExactCrossIsa, HostScope::CrossIsa);
    let all = live.crates.crates.keys().chain(live.crates.upstream.keys());
    live.ceilings = all.map(|name| (name.clone(), exact)).collect();
    assert_eq!(
        check(&wanted, live.on()),
        Vec::new(),
        "with every crate exact"
    );
    // forl-types is no owner of the row. It is below forl-store.
    assert_eq!(wanted[n].owner_crates, ["forl-store"]);
    for less in [
        (DeterminismClass::C1SameIsaWorkerInv, HostScope::CrossIsa),
        (exact.0, HostScope::OneHost),
    ] {
        live.ceilings.insert("forl-types".into(), less);
        let faults = check(&wanted, live.on());
        assert_eq!(
            ids(&faults),
            BTreeSet::from(["claims/ceiling"]),
            "{faults:#?}"
        );
        assert!(
            faults[0].detail.contains("forl-types"),
            "{}",
            faults[0].detail
        );
    }
    live.ceilings.insert("forl-types".into(), exact);
    // Nor does a foundation of which nothing is known, a crate that has no row, or any crate below one that may use all.
    let of = |live: &Live, row: &dyn Fn(&mut ClaimRow)| {
        let mut rows = wanted.clone();
        row(&mut rows[n]);
        let faults = check(&rows, live.on());
        let faults = faults.into_iter().filter(|f| f.lint_id == "claims/ceiling");
        faults.map(|f| f.detail).collect::<String>()
    };
    let foundation = live.ceilings.remove("fs-blake3").expect("a foundation");
    let said = of(&live, &|_| {});
    assert!(said.contains("fs-blake3"), "{said:?}");
    live.ceilings.insert("fs-blake3".into(), foundation);
    let said = of(&live, &|r| r.owner_crates.push("forl-nobody".into()));
    assert!(said.contains("forl-nobody"), "{said:?}");
    assert_eq!(of(&live, &|r| r.owner_crates.push("xtask".into())), "");
    live.ceilings.remove("forl-assay");
    assert_eq!(of(&live, &|_| {}), "");
    let said = of(&live, &|r| r.owner_crates.push("xtask".into()));
    assert!(said.contains("forl-assay"), "{said:?}");
}

/// What a row may be cited as follows from the runs that it cites, a failed one included.
#[test]
fn a_row_reads_what_its_runs_found() {
    let mut live = Live::new();
    let found = [("pass", 'a'), ("fail", 'b'), ("indeterminate", 'c')];
    let found =
        found.map(|(verdict, revision)| record(None, "direct", "aarch64", verdict, revision));
    let on_file = gate_runs(&appended(&found));
    let digest = |n: usize| Some(on_file.runs[on_file.runs.len() - 3 + n].digest);
    let (pass, fail, unclear) = (digest(0), digest(1), digest(2));
    live.runs = on_file.clone();
    let rows = claims();
    let row = rows.iter().find(|r| r.gates[0].gate == "G-SUB-RESOLVE");
    let read = |run, liveness, implementation| {
        let mut row = row.expect("the row").clone();
        row.gates[0].run = run;
        row.gates[0].liveness = liveness;
        row.implementation = implementation;
        row.gates.truncate(1);
        state(&row, live.on())
    };
    let done = ImplStatus::Implemented;
    assert_eq!(read(pass, pass, done), GateState::Green);
    assert_eq!(read(pass, pass, ImplStatus::Partial), GateState::Ungated);
    assert_eq!(read(fail, pass, done), GateState::Refused);
    assert_eq!(read(pass, fail, done), GateState::Refused);
    assert_eq!(read(unclear, pass, done), GateState::Indeterminate);
    assert_eq!(read(pass, None, done), GateState::Indeterminate);
    assert_eq!(read(None, pass, done), GateState::Ungated);
    // Nothing on main cites a run yet.
    assert!(
        rows.iter()
            .all(|r| state(r, live.on()) == GateState::Ungated)
    );
}

#[test]
fn state_derivation_table() {
    let pass = Shown {
        verdict: Some(GateVerdict::Pass),
        live: Some(true),
        escaped: false,
    };
    let with = |verdict| Shown {
        verdict: Some(verdict),
        ..pass
    };
    let done = ImplStatus::Implemented;
    let cases: [(ImplStatus, &[Shown], GateState); 13] = [
        (done, &[pass, pass], GateState::Green),
        (ImplStatus::Partial, &[pass], GateState::Ungated),
        (ImplStatus::Unimplemented, &[pass], GateState::Ungated),
        (done, &[], GateState::Ungated),
        (done, &[pass, Shown::default()], GateState::Ungated),
        (done, &[with(GateVerdict::Pending)], GateState::Ungated),
        (
            done,
            &[with(GateVerdict::NotApplicable)],
            GateState::Ungated,
        ),
        (done, &[with(GateVerdict::NotTriggered)], GateState::Ungated),
        (done, &[pass, with(GateVerdict::Fail)], GateState::Refused),
        (
            done,
            &[Shown {
                live: Some(false),
                ..pass
            }],
            GateState::Refused,
        ),
        (
            done,
            &[with(GateVerdict::Indeterminate)],
            GateState::Indeterminate,
        ),
        (
            done,
            &[Shown { live: None, ..pass }],
            GateState::Indeterminate,
        ),
        (
            done,
            &[Shown {
                escaped: true,
                ..pass
            }],
            GateState::Revoked,
        ),
    ];
    for (implementation, shown, want) in cases {
        assert_eq!(
            GateState::derive(implementation, shown),
            want,
            "{implementation:?} {shown:?}"
        );
    }
}

#[test]
fn inv_vv_06_not_applicable_vs_pending() {
    let live = Live::new();
    let built: BTreeSet<String> = ["forl-assay".to_string()].into();
    let at = |krate: &str, phase, built: &BTreeSet<String>| {
        before_the_run(&live.milestones, krate, phase, built)
    };
    assert_eq!(
        at("forl-assay", Milestone::M0, &built),
        Some(GateVerdict::NotApplicable)
    );
    assert_eq!(
        at("forl-assay", Milestone::M1, &BTreeSet::new()),
        Some(GateVerdict::Pending)
    );
    assert_eq!(at("forl-assay", Milestone::M1, &built), None);
    assert_eq!(
        at("forl-nobody", Milestone::M6, &built),
        Some(GateVerdict::NotApplicable)
    );
    for verdict in [GateVerdict::NotApplicable, GateVerdict::Pending] {
        let shown = Shown {
            verdict: Some(verdict),
            live: Some(true),
            escaped: false,
        };
        assert_eq!(
            GateState::derive(ImplStatus::Implemented, &[shown]),
            GateState::Ungated
        );
    }
}

#[test]
fn inv_vv_06_load_902() {
    let live = Live::new();
    admit_gates(&live.gates, &live.milestones).expect("the live register");
    // forl-calib comes with M1; a gate of its at M0 would test what is not there.
    let early = edited(
        "G-RET-06",
        "phase = \"M1\"\nphase_text = \"M1\"",
        "phase = \"M0\"\nphase_text = \"M0\"",
    );
    let early = Gates::parse(early.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
    let e = admit_gates(&early, &live.milestones).expect_err("G-RET-06 at M0");
    assert_eq!(
        (e.lint_id(), e.row.as_str()),
        ("gates/before-its-slice", "G-RET-06")
    );
    let refusal = e.refusal().expect("a refusal").expect("registered");
    assert_eq!(
        (refusal.code().value(), refusal.subcase()),
        (902, Some("registry_load_rejected"))
    );
}

#[test]
fn statistical_row_without_oc_refuses() {
    let rows = gates();
    assert_eq!(odds::check(&rows), Vec::new());
    let ret = &rows.gates["G-RET-06"];
    let Some(OperatingCharacteristic::Counted(rule)) = &ret.oc else {
        panic!("G-RET-06 counts alarms: {:?}", ret.oc);
    };
    assert!((odds::chance(rule, 250) - 0.9949).abs() < 6e-4);
    assert!((odds::chance(rule, 500) - 0.0433).abs() < 6e-4);
    // Without its chances the row does not load.
    let bare = edited("G-RET-06", "oc = {", "# oc = {");
    let e = Gates::parse(bare.as_bytes()).expect_err("no chances");
    assert_eq!(
        (e.lint_id(), e.row.as_str()),
        ("gates/oc-undeclared", "G-RET-06")
    );
    // One alarm more than the rule allows, one chance that the rule does not give, and a rule that passes bad subjects.
    let changed = |old: &str, new: &str| {
        let text = edited("G-RET-06", old, new);
        ids(&odds::check(
            &Gates::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{e}")),
        ))
    };
    assert!(changed("at_most = 38", "at_most = 39").contains("odds/not-the-rule"));
    assert!(
        changed("pass_at_good = 0.9949", "pass_at_good = 0.9849").contains("odds/not-the-rule")
    );
    assert!(changed("at_most = 38", "at_most = 60").contains("odds/redesign"));
}

/// A gate whose study has to declare the chances does not run before the study does.
#[test]
fn oc_undeclared_715() {
    let rows = gates();
    let ret = &rows.gates["G-RET-06"];
    let study = &rows.gates["G-M0-FIDELITY"];
    let refusal = odds::may_run(study, false).expect_err("nobody has declared them");
    assert_eq!(
        (
            refusal.code().value(),
            refusal.subcase(),
            refusal.exit().value()
        ),
        (715, Some("operating_characteristic_undeclared"), 3)
    );
    // The register gives this one no rate that it must fail.
    odds::may_run(&rows.gates["G-CVC-02"], false).expect_err("half declared");
    let run = record(None, "direct", "aarch64", "pass", 'a');
    assert!(!odds::declared(&run));
    let named = |what: &str| run.replacen('{', &format!("{{\"study_decl\": \"{what}\", "), 1);
    assert!(odds::declared(&named(&"5".repeat(64))));
    assert!(!odds::declared(&named("the study of March")));
    odds::may_run(study, true).expect("declared by the study");
    odds::may_run(ret, false).expect("declared in the register");
    odds::may_run(&rows.gates["G-QTY-01"], false).expect("not statistical");
}

#[test]
fn chances_agree_with_counting_every_outcome() {
    // Every outcome of twelve trials, one by one.
    let rows = gates();
    let Some(OperatingCharacteristic::Counted(mut rule)) = rows.gates["G-RET-06"].oc else {
        panic!("a counting rule");
    };
    rule.trials = 12;
    for (least, most) in [(0, 0), (0, 3), (4, 9), (12, 12), (0, 12)] {
        (rule.at_least, rule.at_most) = (least, most);
        for rate in [0_u16, 1, 2_500, 5_000, 9_999, 10_000] {
            let p = f64::from(rate) / 10_000.0;
            let sum: f64 = (0_u32..1 << 12)
                .map(u32::count_ones)
                .filter(|hits| (least..=most).contains(hits))
                .map(|hits| p.powi(hits as i32) * (1.0 - p).powi(12 - hits as i32))
                .sum();
            assert!(
                (odds::chance(&rule, rate) - sum).abs() < 1e-12,
                "{least}..={most} at {rate}"
            );
        }
    }
}

#[test]
fn lpred_planted_drift_fails() {
    let rows = gates();
    let bead = |label: &str, text: &str| Bead {
        bead: "BD-900".into(),
        labels: vec![label.into()],
        text: text.into(),
    };
    let run = |b: Bead| lpred::acceptance(&rows, &[b]);
    let clause = "so the gate accepts ≤ 38 alarms";
    let honest = run(bead(
        "gate:G-RET-06",
        &format!("The run counts, {clause}, and stops."),
    ));
    assert_eq!((honest.judged, honest.faults.len()), (1, 0), "{honest:?}");
    let drift = run(bead(
        "gate:G-RET-06",
        &format!("The run counts, {}, and stops.", clause.replace("38", "39")),
    ));
    assert_eq!(
        ids(&drift.faults),
        BTreeSet::from(["lpred/other-numbers"]),
        "{drift:?}"
    );
    let digest = rows
        .predicate_digest("G-RET-06")
        .expect("a predicate")
        .to_string();
    assert!(
        drift.faults[0].detail.contains("G-RET-06") && drift.faults[0].detail.contains(&digest)
    );
    // A bead's line in the tracker's export is read for both of its texts.
    let line = r#"{"external_ref": "BD-900", "labels": ["gate:G-RET-06"], "acceptance_criteria": "one", "description": "two"}"#;
    let read = lpred::beads(&format!("{line}\n\n")).expect("the export");
    assert_eq!(read, [bead("gate:G-RET-06", "one\ntwo")]);
    assert!(lpred::beads("{\"labels\": ").is_err());
    // The same said in other words is counted as not compared, and never as agreement.
    let own = run(bead("gate:G-RET-06", "At most thirty-nine alarms."));
    assert_eq!(
        (own.judged, own.unjudged.len(), own.faults.len()),
        (0, 1, 0)
    );
}

fn day(text: &str) -> UtcInstant {
    UtcInstant::parse(text).expect(text)
}

/// A record of a run of G-SUB-RESOLVE as a producer writes it.
fn record(
    arm: Option<&str>,
    scope: &str,
    configuration: &str,
    verdict: &str,
    revision: char,
) -> String {
    let predicate = gates()
        .predicate_digest("G-SUB-RESOLVE")
        .expect("a predicate");
    let arm = arm.map_or("null".to_string(), |a| format!("\"{a}\""));
    let input = Digest32::of_content(scope.as_bytes());
    let revision = revision.to_string().repeat(40);
    format!(
        "{{\"gate\": \"G-SUB-RESOLVE\", \"arm\": {arm}, \"predicate_digest\": \"{predicate}\", \"scope\": \"{scope}\", \
         \"configuration\": \"{configuration}\", \"inputs\": [\"{input}\"], \"window\": {{\"started_utc\": \"2027-01-04T10:00:00Z\", \
         \"finished_utc\": \"2027-01-04T10:05:00Z\"}}, \"revision\": \"{revision}\", \"verdict\": \"{verdict}\"}}\n"
    )
}

/// The live file with these records at its end.
fn appended(records: &[String]) -> String {
    let named: Vec<(String, String)> = records
        .iter()
        .enumerate()
        .map(|(n, r)| (format!("evidence/BD-900/run-{n}.json"), r.clone()))
        .collect();
    RUNS.to_string() + &additions(&gate_runs(RUNS), &named).expect("records that read")
}

#[test]
fn wk0_gaterunref_import_byte_identical() {
    let week_0: Vec<(String, String)> = WEEK_0.map(|(s, r)| (s.to_string(), r.to_string())).into();
    let empty = "schema_version = 1\n";
    let text =
        empty.to_string() + &additions(&gate_runs(empty), &week_0).expect("week 0's records read");
    let rows = gate_runs(&text);
    for (row, (source, record)) in rows.runs.iter().zip(WEEK_0) {
        assert_eq!((row.source.as_str(), row.record.as_str()), (source, record));
        assert_eq!(row.digest, Digest32::of_content(record.as_bytes()));
    }
    assert_eq!(
        additions(&rows, &week_0).expect("again"),
        "",
        "a second import adds nothing"
    );
    // The live file begins with those four.
    let live = gate_runs(RUNS);
    assert_eq!(lost(&rows, &live), Vec::<&_>::new());
    // One byte of a record changed on file.
    let flipped = RUNS.replacen("\"gate\": \"G-WS-01\"", "\"gate\": \"G-WS-02\"", 1);
    assert_ne!(flipped, RUNS);
    let e = GateRuns::parse(flipped.as_bytes()).expect_err("a changed record");
    assert_eq!(e.lint_id(), "gate_runs/record-digest");
    // Week 0 wrote its first record before the gate had a registered predicate, so it cannot be cited.
    assert!(cite(&live.runs[0].run).is_none());
    assert_eq!(
        live.runs.iter().filter(|r| cite(&r.run).is_some()).count(),
        3
    );
}

#[test]
fn gate_runs_append_only() {
    let before = gate_runs(RUNS);
    // Not triggered in one scope and triggered in another are two runs.
    let scoped = [
        record(None, "direct", "x86_64", "not_triggered", 'a'),
        record(None, "island", "x86_64", "pass", 'a'),
    ];
    let text = appended(&scoped);
    assert!(text.starts_with(RUNS));
    let after = gate_runs(&text);
    assert_eq!(after.runs.len(), before.runs.len() + 2);
    assert_eq!(lost(&before, &after), Vec::<&_>::new());
    assert_eq!(
        lost(&after, &before).len(),
        2,
        "taking runs away is noticed"
    );
    let mut swapped = after.clone();
    swapped.runs.swap(0, 1);
    assert_eq!(lost(&after, &swapped).len(), 2, "so is another order");
    let e = GateRuns::parse((text.clone() + &text[RUNS.len()..]).as_bytes()).expect_err("twice");
    assert_eq!(e.lint_id(), "gate_runs/duplicate");
}

#[test]
fn unregistered_arm_fails_lpred() {
    let rows = gates();
    assert_eq!(lpred::runs(&rows, &gate_runs(RUNS)), Vec::new());
    let honest = appended(&[
        record(None, "direct", "aarch64", "pass", 'a'),
        record(Some("qty"), "direct", "aarch64", "pass", 'a'),
    ]);
    assert_eq!(lpred::runs(&rows, &gate_runs(&honest)), Vec::new());
    let planted = gate_runs(&appended(&[record(
        Some("aarch64"),
        "direct",
        "aarch64",
        "pass",
        'a',
    )]));
    let faults = lpred::runs(&rows, &planted);
    assert_eq!(
        ids(&faults),
        BTreeSet::from(["lpred/unregistered-arm"]),
        "{faults:#?}"
    );
    let elsewhere =
        record(None, "direct", "aarch64", "pass", 'a').replace("G-SUB-RESOLVE", "G-SUB-NOBODY");
    let faults = lpred::runs(&rows, &gate_runs(&appended(&[elsewhere])));
    assert_eq!(
        ids(&faults),
        BTreeSet::from(["lpred/unregistered-gate"]),
        "{faults:#?}"
    );
}

#[test]
fn gate_run_scope_mismatch_per_field() {
    let on_file = gate_runs(&appended(&[record(
        Some("qty"),
        "direct",
        "aarch64",
        "pass",
        'a',
    )]));
    let run = cite(&on_file.runs.last().expect("a run").run).expect("bound to a predicate");
    let wanted = Wanted {
        gate: run.gate.clone(),
        predicate: run.predicate,
        arm: run.arm.clone(),
        scope: run.scope,
        configuration: run.configuration,
        revision: run.revision.clone(),
        ended: (day("2027-01-01T00:00:00Z"), day("2027-02-01T00:00:00Z")),
    };
    wanted.covered_by(&run).expect("the run that was asked for");
    let other = Digest32::from_bytes([7; 32]);
    let planted: [(&str, Wanted); 7] = [
        (
            "gate",
            Wanted {
                gate: "G-STORE-01".into(),
                ..wanted.clone()
            },
        ),
        (
            "predicate",
            Wanted {
                predicate: other,
                ..wanted.clone()
            },
        ),
        (
            "arm",
            Wanted {
                arm: None,
                ..wanted.clone()
            },
        ),
        (
            "scope",
            Wanted {
                scope: other,
                ..wanted.clone()
            },
        ),
        (
            "configuration",
            Wanted {
                configuration: other,
                ..wanted.clone()
            },
        ),
        (
            "revision",
            Wanted {
                revision: GitRev::parse(&"b".repeat(40)).expect("a commit"),
                ..wanted.clone()
            },
        ),
        (
            "window",
            Wanted {
                ended: (day("2027-02-01T00:00:00Z"), day("2027-03-01T00:00:00Z")),
                ..wanted.clone()
            },
        ),
    ];
    for (field, asked) in planted {
        let refusal = asked.covered_by(&run).expect_err(field);
        assert_eq!(
            (refusal.code().value(), refusal.subcase()),
            (601, Some("gate_run_scope_mismatch"))
        );
        assert!(
            refusal
                .to_string()
                .contains(&format!("claim: {field} differ")),
            "{refusal}"
        );
    }
    let under_way = GateRunRef {
        finished: None,
        ..run
    };
    let refusal = wanted.covered_by(&under_way).expect_err("no end");
    assert!(
        refusal.to_string().contains("claim: window differ"),
        "{refusal}"
    );
}

/// A stream of numbers from a fixed seed.
struct Draw(u64);

impl Draw {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// A random predicate and what it has to say, worked out beside it. Arm `qty` has a passing run, the gate without an arm has none.
fn draw(d: &mut Draw, depth: usize) -> (ReceiptPredicate, bool) {
    let terms = |d: &mut Draw| {
        let list: Vec<(ReceiptTerm, bool)> = (0..1 + d.below(3))
            .map(|_| {
                if depth > 0 && d.below(2) == 0 {
                    let (p, truth) = draw(d, depth - 1);
                    return (ReceiptTerm::Nested(p), truth);
                }
                let there = d.below(2) == 0;
                let arm = there.then(|| "qty".to_string());
                let term = ReceiptTerm::Run {
                    gate: "G-SUB-RESOLVE".into(),
                    arm,
                    verdict: GateVerdict::Pass,
                };
                (term, there)
            })
            .collect();
        let (terms, truths): (Vec<_>, Vec<_>) = list.into_iter().unzip();
        (terms, truths)
    };
    match d.below(4) {
        0 => {
            let (terms, truths) = terms(d);
            (ReceiptPredicate::AllOf(terms), !truths.contains(&false))
        }
        1 => {
            let (terms, truths) = terms(d);
            (ReceiptPredicate::AnyOf(terms), truths.contains(&true))
        }
        2 => (ReceiptPredicate::Observe("a note".into()), true),
        _ => {
            let (terms, truths) = terms(d);
            let fired = d.below(2) == 0;
            let trigger = if fired { "fired" } else { "quiet" };
            let then = ReceiptPredicate::AllOf(terms);
            (
                ReceiptPredicate::When(trigger.into(), Box::new(then)),
                !fired || !truths.contains(&false),
            )
        }
    }
}

#[test]
fn receipt_predicate_semantics() {
    let rows = gates();
    let runs = gate_runs(&appended(&[record(
        Some("qty"),
        "direct",
        "aarch64",
        "pass",
        'a',
    )]));
    let fired = BTreeSet::from(["fired".to_string()]);
    let on = OnRecord {
        gates: &rows,
        runs: &runs,
        fired: &fired,
    };
    let mut d = Draw(0x5eed_0086);
    let mut held = 0;
    for _ in 0..10_000 {
        let (predicate, want) = draw(&mut d, 3);
        assert_eq!(predicate.holds(on), want, "{predicate:?}");
        held += usize::from(want);
    }
    assert!(
        (2_000..8_000).contains(&held),
        "both answers are common: {held}"
    );
    assert!(
        !ReceiptPredicate::AllOf(Vec::new()).holds(on),
        "a list of nothing asks for nothing"
    );
}

#[test]
fn closed_bead_is_not_a_run() {
    let rows = gates();
    let none = BTreeSet::new();
    let reads = |records: &[String]| {
        let runs = gate_runs(&appended(records));
        let on = OnRecord {
            gates: &rows,
            runs: &runs,
            fired: &none,
        };
        on.verdict("G-SUB-RESOLVE", Some("qty"))
    };
    let has = |records: &[String]| reads(records) == Some(GateVerdict::Pass);
    let run = |configuration: &str, verdict: &str, revision| {
        record(Some("qty"), "direct", configuration, verdict, revision)
    };
    assert!(
        !has(&[]),
        "a producer's bead may be closed; no run is on file"
    );
    assert!(has(&[run("aarch64", "pass", 'a')]));
    assert!(
        !has(&[run("aarch64", "pass", 'a'), run("x86_64", "fail", 'a')]),
        "both processors have to agree"
    );
    assert!(has(&[
        run("x86_64", "fail", 'a'),
        run("aarch64", "pass", 'b'),
        run("x86_64", "pass", 'b')
    ]));
    let fail = Some(GateVerdict::Fail);
    assert_eq!(
        reads(&[run("aarch64", "pass", 'a'), run("x86_64", "fail", 'b')]),
        fail
    );
    // A failure is not hidden by a pass on the other processor, at a later commit or in another scope.
    let failed = run("x86_64", "fail", 'a');
    let other = record(Some("qty"), "island", "x86_64", "pass", 'b');
    assert_eq!(reads(&[failed.clone(), run("aarch64", "pass", 'b')]), fail);
    assert_eq!(reads(&[failed.clone(), other]), fail);
    // The run that ended last counts, wherever it stands in the file.
    let at = |record: &str, hour: &str| {
        let record = record.replace("T10:00:00Z", &format!("T{hour}:00:00Z"));
        record.replace("T10:05:00Z", &format!("T{hour}:05:00Z"))
    };
    let (early, late) = (at(&failed, "08"), at(&run("x86_64", "pass", 'b'), "12"));
    assert!(has(&[early.clone(), late.clone()]) && has(&[late.clone(), early]));
    assert_eq!(reads(&[late, at(&failed, "13")]), fail);
    // A run that has not ended is no pass. One that failed on the way is a failure.
    let under_way =
        |record: &str| record.replace(", \"finished_utc\": \"2027-01-04T10:05:00Z\"", "");
    let open = under_way(&run("x86_64", "pass", 'a'));
    assert_ne!(open, run("x86_64", "pass", 'a'));
    assert_eq!(reads(&[open]), Some(GateVerdict::Pending));
    assert_eq!(reads(&[under_way(&failed)]), fail);
    // A setting that is no longer used is let go by name.
    let gone = at(&run("x86_64", "not_applicable", 'c'), "14");
    let passed = run("aarch64", "pass", 'b');
    assert!(has(&[failed, gone.clone(), passed.clone()]));
    assert_eq!(reads(&[gone]), Some(GateVerdict::NotApplicable));
    let unclear = run("x86_64", "indeterminate", 'b');
    assert_eq!(reads(&[passed, unclear]), Some(GateVerdict::Pending));
    let stale = run("aarch64", "pass", 'a').replace(
        &rows
            .predicate_digest("G-SUB-RESOLVE")
            .expect("a predicate")
            .to_string(),
        &"1".repeat(64),
    );
    assert!(
        !has(&[stale]),
        "a run of another predicate is no run of this one"
    );
}

/// The crate that is built has the checks of M0 only. A later set is empty until its phase's bead fills it, as BD-141 and BD-158.3 did for M1,
/// and what it then holds is no part of a plain build.
#[test]
fn only_the_first_feature_set_is_built() {
    let manifest = include_str!("../Cargo.toml");
    let features = manifest.split("[features]\n").nth(1).expect("the features");
    let features = features.split("\n[").next().expect("the table");
    let named = features.lines().filter_map(|l| l.split_once(" = "));
    let sets: BTreeMap<&str, &str> = named.collect();
    let row = &Live::new().crates.crates["forl-vv"];
    assert_eq!(sets.len(), row.features.len(), "{sets:?}");
    let filled = BTreeMap::from([(
        "vv-m1",
        vec![
            "forl-balance",
            "forl-basis",
            "forl-claim",
            "forl-gym-contract",
            "forl-lab",
            "forl-runtime",
            "forl-store",
            "forl-stream",
            "forl-tankage",
            "forl-warrant",
        ],
    )]);
    // A set may also switch on what one of its crates builds from that phase on.
    let switched = BTreeMap::from([("vv-m1", vec!["forl-warrant/full"])]);
    for f in &row.features {
        let crates = filled.get(f.name.as_str()).cloned().unwrap_or_default();
        let named = crates
            .iter()
            .map(|c| format!("\"dep:{c}\""))
            .chain(
                switched
                    .get(f.name.as_str())
                    .into_iter()
                    .flatten()
                    .map(|s| format!("{s:?}")),
            )
            .collect::<Vec<_>>();
        let set = format!("[{}]", named.join(", "));
        assert_eq!(sets.get(f.name.as_str()), Some(&set.as_str()), "{}", f.name);
        for c in crates {
            let ways = ["workspace = true".into(), format!("path = \"../{c}\"")];
            let optional =
                |way| manifest.contains(&format!("\n{c} = {{ {way}, optional = true }}\n"));
            assert!(
                ways.into_iter().any(optional),
                "{c} is built without {}",
                f.name
            );
        }
    }
}

/// Claim files damaged at random are refused with a typed error or read, and never panic.
#[test]
fn ten_thousand_damaged_claim_files_do_not_panic() {
    let small = HONEST_ROW.trim().to_string();
    assert_eq!(
        read_claims(small.as_bytes()).expect("the honest row").len(),
        1
    );
    let mut d = Draw(0x0086_c1a1);
    let mut seen: BTreeMap<&'static str, usize> = BTreeMap::new();
    for _ in 0..10_000 {
        let mut bytes = small.clone().into_bytes();
        for _ in 0..1 + d.below(3) {
            let at = d.below(bytes.len());
            match d.below(5) {
                0 => bytes[at] = d.below(256) as u8,
                1 => bytes.truncate(at.max(1)),
                2 => drop(bytes.splice(at..at, *b"{\"rows\":[")),
                3 => drop(bytes.splice(at..(at + 9).min(bytes.len()), *b"9999999999999999999999")),
                _ => {
                    let to = (at + 1 + d.below(30)).min(bytes.len());
                    bytes.drain(at..to);
                    if bytes.is_empty() {
                        bytes.push(b'{');
                    }
                }
            }
        }
        let id = read_claims(&bytes).map_or_else(|e| e.lint_id(), |_| "read");
        *seen.entry(id).or_default() += 1;
    }
    for id in [
        "registry/syntax",
        "registry/unknown-field",
        "registry/bad-value",
    ] {
        assert!(seen.contains_key(id), "{id} never came: {seen:?}");
    }
}
