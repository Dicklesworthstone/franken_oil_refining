//! BD-093: the oracle register, what a run may say about an oracle, and what the beads say of ORC-18.
//!
//! The rules are held against the repository's own `registries/oracles.toml`, each with a planted fault beside an honest case.
//! `tests/fixtures/bd_093/recompute.py --check` works the answers out again; `scripts/e2e/bd_093_oracle_registry.sh` runs it.
//!
//! What green does not prove: that any code gives these answers. No comparison runs here (BD-325, BD-206).

use forl_registry::schemas::{
    ClaimRow, Crates, GatePredicate, GateRunRows, GateRuns, Gates, GatesRows, ImplStatus,
    Milestones, OracleBucket, OracleCase, OracleNumber, OracleScope, OracleStatus, OracleTolerance,
    Oracles, OraclesRows, RunRecord, admit_oracles, read_claims,
};
use forl_registry::{RegistryError, RegistrySchema};
use forl_types::{Digest32, UtcInstant};
use forl_vv::claims::{GateState, Registers, check, state};
use forl_vv::lpred::{self, Bead};
use forl_vv::oracles::{receipts, settles};
use forl_vv::runs::{GateRunRef, Wanted, additions, cite};
use std::collections::{BTreeMap, BTreeSet};

const ORACLES: &str = include_str!("../../../registries/oracles.toml");
const GATES: &str = include_str!("../../../registries/gates.toml");
const RUNS: &str = include_str!("../../../registries/gate_runs.toml");
const CRATES: &str = include_str!("../../../registries/crates.toml");
const MILESTONES: &str = include_str!("../../../registries/milestones.toml");
const CLAIMS: &str = include_str!("../../../forl-claims.json");
/// The five rows of the plan's table in §64.7, word for word. The end-to-end script compares them with the plan.
const PLAN_TABLE: &str = include_str!("../../../tests/fixtures/bd_093/plan_64_7.md");

fn parse(text: &str) -> Result<OraclesRows, RegistryError> {
    Oracles::parse(text.as_bytes())
}

fn oracles() -> OraclesRows {
    parse(ORACLES).unwrap_or_else(|e| panic!("{e}"))
}

fn gates() -> GatesRows {
    Gates::parse(GATES.as_bytes()).expect("the gate register")
}

/// The register with each pair replaced once inside the row of one oracle, and `end` added to that row.
fn planted(id: &str, pairs: &[(&str, &str)], end: &str) -> String {
    let from = ORACLES.find(&format!("id = \"{id}\"\n")).expect(id);
    let to = ORACLES[from..].find("\n[[oracle]]");
    let to = to.map_or(ORACLES.len(), |n| from + n);
    let mut row = ORACLES[from..to].to_string();
    for (old, new) in pairs {
        assert_eq!(row.matches(old).count(), 1, "{id}: {old:?}");
        row = row.replacen(old, new, 1);
    }
    format!("{}{row}{end}{}", &ORACLES[..from], &ORACLES[to..])
}

/// The planted register is refused for this row by this rule: 902 `registry_load_rejected`, exit 5.
fn refused(text: &str, id: &str, rule: &str) {
    let e = parse(text).expect_err(rule);
    assert_eq!((e.lint_id(), e.row.as_str()), (rule, id), "{e}");
    let refusal = e.refusal().expect("a refusal").expect("a registered one");
    assert_eq!(
        (refusal.code().value(), refusal.subcase()),
        (902, Some("registry_load_rejected"))
    );
    assert_eq!(refusal.exit().value(), 5);
}

const TWO_CHECKS: &str = r#"checks = [
  { how = "looked up", against = "the paper", by = "one reader" },
  { how = "worked out", against = "exact fractions", by = "another reader" },
]"#;

/// Two people have read two texts.
fn two_texts() -> String {
    TWO_CHECKS.replace("worked out", "looked up")
}

/// ORC-18 as it reads once two people have looked its values up and a case stands here, with more changes to its row.
fn orc18_verified_with(more: &[(&str, &str)]) -> OraclesRows {
    let checks = two_texts();
    let mut pairs = vec![
        ("status = \"Estimated\"", "status = \"Executable\""),
        ("checks = []", checks.as_str()),
        ("open = ", "note = "),
    ];
    pairs.extend(more);
    let case = "\n[[oracle.case]]\nproperty = \"The pressures agree within 2%.\"\n";
    let text = planted("ORC-18", &pairs, case);
    parse(&text).unwrap_or_else(|e| panic!("{e}"))
}

fn orc18_verified() -> OraclesRows {
    orc18_verified_with(&[])
}

#[test]
fn oracles_toml_loads_honest() {
    let rows = oracles();
    let milestones = Milestones::parse(MILESTONES.as_bytes()).expect("the milestones");
    admit_oracles(&rows, &milestones).unwrap_or_else(|e| panic!("{e}"));
    let faults = lpred::oracles(&gates(), &rows);
    assert!(faults.is_empty(), "{faults:#?}");
    for row in rows.oracles.values() {
        assert!(!row.crates.is_empty(), "{}", row.id);
        // Whatever is not ready says what is missing.
        let ready = row.status == OracleStatus::Executable;
        assert_ne!(ready, row.open.is_some(), "{}", row.id);
        // Nothing has been run yet.
        assert!(row.admissions.iter().all(|a| a.receipt.is_none()));
    }
}

/// `01–08, 10, 26 (API …)` as numbers.
fn plan_ids(cell: &str) -> BTreeSet<u8> {
    let mut depth = 0;
    let bare: String = cell
        .chars()
        .filter(|c| {
            depth += i32::from(*c == '(') - i32::from(*c == ')');
            depth == 0 && *c != ')'
        })
        .collect();
    let number = |s: &str| s.trim().parse::<u8>().expect("an oracle's number");
    let ranges = bare.split(',').map(|part| match part.split_once('–') {
        Some((from, to)) => number(from)..=number(to),
        None => number(part)..=number(part),
    });
    ranges.flatten().collect()
}

#[test]
fn all_39_ids_present_with_subcases() {
    let rows = oracles();
    let mut buckets: BTreeMap<OracleBucket, BTreeSet<u8>> = BTreeMap::new();
    let mut parts: BTreeMap<&str, usize> = BTreeMap::new();
    for row in rows.oracles.values() {
        let number = row.whole()["ORC-".len()..].parse().expect("two digits");
        buckets.entry(row.bucket).or_default().insert(number);
        *parts.entry(row.whole()).or_default() += usize::from(row.id != row.whole());
    }
    assert_eq!(parts.len(), 39);
    parts.retain(|_, n| *n > 0);
    assert_eq!(
        parts,
        BTreeMap::from([("ORC-23", 2), ("ORC-26", 2), ("ORC-38", 2)])
    );
    // The plan's table and the register name the same oracles, bucket by bucket.
    let table: Vec<(usize, BTreeSet<u8>)> = PLAN_TABLE
        .lines()
        .map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            (cells[2].parse().expect("a count"), plan_ids(cells[3]))
        })
        .collect();
    assert_eq!(
        table.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        [22, 1, 5, 6, 5]
    );
    assert_eq!(table.len(), OracleBucket::ALL.len());
    for ((name, bucket), (count, ids)) in OracleBucket::ALL.iter().zip(table) {
        assert_eq!(ids.len(), count, "{name}");
        assert_eq!(buckets[bucket], ids, "{name}");
    }
    // An oracle is there as a whole or in parts, and once.
    let again = |id: &str| {
        let row = ORACLES
            .split("\n[[oracle]]")
            .find(|r| r.contains(&format!("id = \"{id}\"\n")));
        row.expect(id).to_string()
    };
    let twice = format!("{ORACLES}\n[[oracle]]{}", again("ORC-10"));
    refused(&twice, "ORC-10", "oracles/duplicate-id");
    let whole = again("ORC-23.2").replacen("ORC-23.2", "ORC-23", 1);
    let whole = format!("{ORACLES}\n[[oracle]]{whole}");
    refused(&whole, "ORC-23", "oracles/duplicate-id");
}

const M1_ARM: &str =
    "{ gate = \"G-SUB-THERMO\", arm = \"M1\", phase = \"M1\", scope = \"SourceOnly\" },";

#[test]
fn planted_dual_scope_row_refused() {
    let both = format!("{M1_ARM}\n  {}", M1_ARM.replace("SourceOnly", "Executable"));
    let text = planted("ORC-18", &[(M1_ARM, &both)], "");
    refused(&text, "ORC-18", "oracles/dual-scope");
}

#[test]
fn duplicate_admission_per_arm_refused() {
    let twice = format!("{M1_ARM}\n  {M1_ARM}");
    let text = planted("ORC-18", &[(M1_ARM, &twice)], "");
    refused(&text, "ORC-18", "oracles/duplicate-admission");
    // The same phase at another gate is another use.
    let other = format!("{M1_ARM}\n  {}", M1_ARM.replace("G-SUB-THERMO", "G-PS-06"));
    parse(&planted("ORC-18", &[(M1_ARM, &other)], "")).unwrap_or_else(|e| panic!("{e}"));
}

/// A run of this gate and arm as its producer writes it, under today's predicate.
fn record(gate: &str, arm: &str) -> String {
    let predicate = gates().predicate_digest(gate).expect("a predicate");
    let (input, revision) = (Digest32::of_content(b"input"), "a".repeat(40));
    format!(
        "{{\"gate\": \"{gate}\", \"arm\": \"{arm}\", \"predicate_digest\": \"{predicate}\", \"scope\": \"direct\", \
         \"configuration\": \"aarch64\", \"inputs\": [\"{input}\"], \"window\": {{\"started_utc\": \"2027-01-04T10:00:00Z\", \
         \"finished_utc\": \"2027-01-04T10:05:00Z\"}}, \"revision\": \"{revision}\", \"verdict\": \"pass\"}}\n"
    )
}

fn run(gate: &str, arm: &str) -> GateRunRef {
    let read = RunRecord::read(&record(gate, arm)).expect("a record");
    cite(&read).expect("bound to a predicate")
}

/// What a claim asks for that this very run covers.
fn asking_for(run: &GateRunRef) -> Wanted {
    let day = |text| UtcInstant::parse(text).expect(text);
    Wanted {
        gate: run.gate.clone(),
        predicate: run.predicate,
        arm: run.arm.clone(),
        scope: run.scope,
        configuration: run.configuration,
        revision: run.revision.clone(),
        ended: (day("2027-01-01T00:00:00Z"), day("2027-02-01T00:00:00Z")),
    }
}

#[test]
fn source_only_receipt_for_executable_refuses_601_gate_run_scope_mismatch() {
    let rows = orc18_verified();
    let row = &rows.oracles["ORC-18"];
    let (m1, m2) = (run("G-SUB-THERMO", "M1"), run("G-SUB-THERMO", "M2"));
    settles(row, &asking_for(&m2), &m2).expect("T-8's own run");
    let no = |row, wanted: &Wanted, run: &GateRunRef, says: &str| {
        let refusal = settles(row, wanted, run).expect_err(says);
        assert_eq!(
            (refusal.code().value(), refusal.subcase()),
            (601, Some("gate_run_scope_mismatch"))
        );
        assert_eq!(refusal.exit().value(), 8);
        assert!(refusal.what().contains(says), "{}", refusal.what());
    };
    // The run that checked the source is offered for the comparison.
    no(row, &asking_for(&m2), &m1, "only the source of ORC-18");
    // It does not even settle a comparison at its own arm, where it covers all that was asked for.
    asking_for(&m1).covered_by(&m1).expect("the same run");
    no(row, &asking_for(&m1), &m1, "only the source of ORC-18");
    // A gate that does not use the oracle, and a run that ended too late.
    let elsewhere = run("G-PS-06", "M1");
    no(row, &asking_for(&elsewhere), &elsewhere, "is not used at");
    let day = |text| UtcInstant::parse(text).expect(text);
    let late = Wanted {
        ended: (day("2026-01-01T00:00:00Z"), day("2026-02-01T00:00:00Z")),
        ..asking_for(&m2)
    };
    no(row, &late, &m2, "window");
    // Today nobody has checked ORC-18, so nothing settles it at M2 either.
    let today = oracles();
    let row = &today.oracles["ORC-18"];
    no(row, &asking_for(&m2), &m2, "ORC-18 is Estimated");
}

#[test]
fn orc18_schedule_m0_m1_source_verified_m2_executable() {
    let rows = oracles();
    let uses = rows.oracles["ORC-18"].admissions.iter();
    let uses: BTreeSet<_> = uses
        .map(|a| {
            let arm = a.arm.as_deref().expect("an arm");
            let runs = a.scope == OracleScope::Executable;
            (a.gate.as_str(), arm, a.phase.as_str(), runs)
        })
        .collect();
    assert_eq!(
        uses,
        BTreeSet::from([
            ("G-VV-RG2-01", "M0", "M0", false),
            ("G-VV-RG2-01", "M1", "M1", false),
            ("G-SUB-THERMO", "M1", "M1", false),
            ("G-SUB-THERMO", "M2", "M2", true),
        ])
    );
}

/// A finished row whose one gate has passed at this arm, its planted defect tried as well.
fn claim(gate: &str, arm: &str, on_file: &GateRunRows, rests_on: &[&str]) -> ClaimRow {
    let mut row = read_claims(CLAIMS.as_bytes())
        .expect("the claims")
        .remove(0);
    let digest = Digest32::of_content(record(gate, arm).as_bytes());
    assert!(on_file.get(digest).is_some());
    row.gates.truncate(1);
    row.gates[0].gate = gate.into();
    row.gates[0].arm = Some(arm.into());
    row.gates[0].run = Some(digest);
    row.gates[0].liveness = Some(digest);
    row.mandatory_gates = vec![gate.into()];
    row.implementation = ImplStatus::Implemented;
    row.corpus_refs = rests_on.iter().map(|r| r.to_string()).collect();
    row
}

#[test]
fn orc18_dependent_claim_withheld_through_m1() {
    let (gates, today, verified) = (gates(), oracles(), orc18_verified());
    let crates = Crates::parse(CRATES.as_bytes()).expect("the crates");
    let milestones = Milestones::parse(MILESTONES.as_bytes()).expect("the milestones");
    let arms = [
        ("G-SUB-THERMO", "M1"),
        ("G-SUB-THERMO", "M2"),
        ("G-VV-RG2-01", "M0"),
    ];
    let runs = arms.map(|(g, a)| (format!("evidence/BD-900/{g}-{a}.json"), record(g, a)));
    let on_file = GateRuns::parse(RUNS.as_bytes()).expect("the runs");
    let text = RUNS.to_string() + &additions(&on_file, &runs).expect("records that read");
    let on_file = GateRuns::parse(text.as_bytes()).expect("the runs");
    let ceilings = BTreeMap::new();
    let on = |oracles| Registers {
        gates: &gates,
        runs: &on_file,
        crates: &crates,
        milestones: &milestones,
        oracles,
        ceilings: &ceilings,
    };
    let read = |gate, arm, rests_on: &[&str], oracles| {
        state(&claim(gate, arm, &on_file, rests_on), on(oracles))
    };
    // The gate passed, so a row that names no oracle is green, and so is one whose oracle may be compared there.
    let green = GateState::Green;
    assert_eq!(read("G-SUB-THERMO", "M1", &[], &today), green);
    assert_eq!(read("G-VV-RG2-01", "M0", &["ORC-07"], &today), green);
    // What rests on PR78 stays withheld through M1, also when the source has been checked.
    let held = GateState::Ungated;
    assert_eq!(read("G-SUB-THERMO", "M1", &["ORC-18"], &today), held);
    assert_eq!(read("G-SUB-THERMO", "M1", &["ORC-18"], &verified), held);
    // At M2 it waits for the check, and then the comparison counts.
    assert_eq!(read("G-SUB-THERMO", "M2", &["ORC-18"], &today), held);
    assert_eq!(read("G-SUB-THERMO", "M2", &["ORC-18"], &verified), green);
    // Nor does it read Indeterminate, which would say that only the planted defect is still to be tried.
    let untried = |rests_on: &[&str]| {
        let mut row = claim("G-SUB-THERMO", "M1", &on_file, rests_on);
        row.gates[0].liveness = None;
        state(&row, on(&today))
    };
    assert_eq!(untried(&[]), GateState::Indeterminate);
    assert_eq!(untried(&["ORC-18"]), held);
    // A gate that need not pass shows nothing, also when the oracle could be compared there.
    let optional = |arm: &str| {
        let mut row = claim("G-VV-RG2-01", "M0", &on_file, &["ORC-18"]);
        let other = claim("G-SUB-THERMO", arm, &on_file, &[]).gates.remove(0);
        row.gates.push(other);
        row
    };
    let mut row = optional("M2");
    assert_eq!(state(&row, on(&verified)), held);
    row.mandatory_gates.push("G-SUB-THERMO".into());
    assert_eq!(state(&row, on(&verified)), green);
    // One oracle that cannot be compared is enough, and so is a register that did not load.
    let two = ["ORC-07", "ORC-18"];
    assert_eq!(read("G-VV-RG2-01", "M0", &two, &verified), held);
    let none = OraclesRows::default();
    assert_eq!(read("G-VV-RG2-01", "M0", &["ORC-07"], &none), held);
    // A row may not name an oracle that is not there. Other references are left alone.
    let faults = |rests_on: &[&str]| {
        let row = claim("G-VV-RG2-01", "M0", &on_file, rests_on);
        let faults = check(&[row], on(&today));
        let unknown = faults
            .iter()
            .filter(|f| f.lint_id == "claims/unknown-oracle");
        unknown.count()
    };
    assert_eq!(faults(&["ORC-07", "refining/water.tsv"]), 0);
    assert_eq!(faults(&["ORC-07", "ORC-40", "ORC-23"]), 2);
}

/// The runs on file, and one more for each of these gates and arms.
fn on_file_with(records: &[String]) -> GateRunRows {
    let named = records.iter().enumerate();
    let runs: Vec<_> = named
        .map(|(n, r)| (format!("evidence/BD-900/run-{n}.json"), r.clone()))
        .collect();
    let on_file = GateRuns::parse(RUNS.as_bytes()).expect("the runs");
    let text = RUNS.to_string() + &additions(&on_file, &runs).expect("records that read");
    GateRuns::parse(text.as_bytes()).expect("the runs")
}

#[test]
fn a_receipt_needs_a_run_on_file() {
    let gates = gates();
    let failed = record("G-SUB-THERMO", "M2").replace("\"pass\"", "\"fail\"");
    let (m1, m2) = (record("G-SUB-THERMO", "M1"), record("G-SUB-THERMO", "M2"));
    let on_file = on_file_with(&[m1.clone(), m2.clone(), failed.clone()]);
    let faults = |at: &str, record: &str| {
        let digest = Digest32::of_content(record.as_bytes());
        let old = format!("arm = \"{at}\", phase = \"{at}\", scope");
        let old = format!("gate = \"G-SUB-THERMO\", {old}");
        let receipt =
            format!("receipt = {{ id = \"run-1\", digest = \"blake3:{digest}\" }}, scope");
        let rows = orc18_verified_with(&[(&old, &old.replace("scope", &receipt))]);
        let faults = receipts(&rows, &gates, &on_file);
        assert!(faults.iter().all(|f| f.row == "ORC-18"), "{faults:#?}");
        let mut faults = faults.into_iter();
        let first = faults.next().map(|f| (f.lint_id, f.detail));
        assert!(faults.next().is_none());
        first
    };
    // The check of the source has its run, and so has the comparison.
    assert_eq!(faults("M1", &m1), None);
    assert_eq!(faults("M2", &m2), None);
    let off = |at: &str, record: &str, says: &str| {
        let (rule, detail) = faults(at, record).expect(says);
        assert_eq!(rule, "oracles/unbacked-receipt");
        assert!(detail.contains(says), "{detail}");
    };
    // The run that only checked the source is offered for the comparison, and the other way round.
    off("M2", &m1, "601/gate_run_scope_mismatch");
    off("M2", &m1, "only the source of ORC-18 is checked");
    off("M1", &m2, "601/gate_run_scope_mismatch");
    off("M2", &failed, "did not pass");
    off("M2", "nobody ran this", "no such run");
    // The claims are not checked without them.
    let digest = Digest32::of_content(b"nobody ran this");
    let old = "arm = \"M2\", phase = \"M2\", scope";
    let new = format!(
        "arm = \"M2\", phase = \"M2\", receipt = {{ id = \"run-1\", digest = \"blake3:{digest}\" }}, scope"
    );
    let rows = orc18_verified_with(&[(old, &new)]);
    let crates = Crates::parse(CRATES.as_bytes()).expect("the crates");
    let milestones = Milestones::parse(MILESTONES.as_bytes()).expect("the milestones");
    let on = Registers {
        gates: &gates,
        runs: &on_file,
        crates: &crates,
        milestones: &milestones,
        oracles: &rows,
        ceilings: &BTreeMap::new(),
    };
    let found = check(&[], on);
    let ours = found.iter().filter(|f| f.lint_id.starts_with("oracles/"));
    assert_eq!(ours.count(), 1);
}

/// The oracles that a text names: `ORC-07`, `O-36`, and the lists `ORC-01..04`, `ORC-05/06` and `ORC-10, -12`.
fn named_in(text: &str) -> BTreeSet<u8> {
    let two = |s: &str| {
        let digits = s.get(..2)?;
        let plain = digits.bytes().all(|b| b.is_ascii_digit());
        plain.then(|| digits.parse::<u8>().ok()).flatten()
    };
    let mut found = BTreeSet::new();
    let marks = ["ORC-", "O-"].into_iter();
    for (at, mark) in marks.flat_map(|m| text.match_indices(m)) {
        let inside = |c: char| c.is_ascii_alphanumeric() || c == '-';
        let mut rest = &text[at + mark.len()..];
        let Some(mut last) = two(rest).filter(|_| !text[..at].ends_with(inside)) else {
            continue;
        };
        found.insert(last);
        rest = &rest[2..];
        while let Some((range, after)) = [("..", true), ("/", false), (", -", false)]
            .into_iter()
            .find_map(|(mark, range)| Some((range, rest.strip_prefix(mark)?)))
        {
            let Some(next) = two(after) else { break };
            found.extend(if range { last..=next } else { next..=next });
            (last, rest) = (next, &after[2..]);
        }
    }
    found
}

#[test]
fn a_gate_that_names_an_oracle_stands_in_its_row() {
    let list = "ORC-01..04 (1e-9), ORC-05/06/16, O-36 and ORC-10, -12; not G-ORC-20 or O-3";
    assert_eq!(
        named_in(list),
        BTreeSet::from([1, 2, 3, 4, 5, 6, 10, 12, 16, 36])
    );
    let rows = oracles();
    let admits = |gate: &str, number: u8| {
        let id = format!("ORC-{number:02}");
        let parts = rows.oracles.values().filter(|r| r.whole() == id);
        parts.flat_map(|r| &r.admissions).any(|a| a.gate == gate)
    };
    // The first points to G-VV-RG2-01, and the second gives three oracles as examples of what a source alone does not settle.
    let elsewhere = ["G-M1-ORACLES", "G-VV-RGO-03"];
    let (mut judged, mut missing) = (0, Vec::new());
    for gate in gates().gates.values() {
        let GatePredicate::Registered { text, .. } = &gate.predicate else {
            continue;
        };
        if elsewhere.contains(&gate.id.as_str()) {
            continue;
        }
        for number in named_in(text).union(&named_in(&gate.phase_text)) {
            judged += 1;
            if !admits(&gate.id, *number) {
                missing.push(format!("{} names ORC-{number:02}", gate.id));
            }
        }
    }
    assert!(judged > 30, "{judged}");
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn unregistered_arm_refused() {
    let gates = gates();
    let faults = |old: &str, new: &str| {
        let text = planted("ORC-18", &[(old, new)], "");
        let rows = parse(&text).unwrap_or_else(|e| panic!("{e}"));
        let faults = lpred::oracles(&gates, &rows);
        assert!(faults.iter().all(|f| f.row == "ORC-18"), "{faults:#?}");
        faults.iter().map(|f| f.lint_id).collect::<Vec<_>>()
    };
    let arm = |arm: &str| M1_ARM.replace("arm = \"M1\"", arm);
    assert_eq!(
        faults(M1_ARM, &arm("arm = \"M9\"")),
        ["lpred/unregistered-arm"]
    );
    // The gate has arms, so a use has to name one.
    let none = M1_ARM.replace(" arm = \"M1\",", "");
    assert_eq!(faults(M1_ARM, &none), ["lpred/unregistered-arm"]);
    let gate = M1_ARM.replace("G-SUB-THERMO", "G-SUB-NOBODY");
    assert_eq!(faults(M1_ARM, &gate), ["lpred/unregistered-gate"]);
    let phase = M1_ARM.replace("phase = \"M1\"", "phase = \"M3\"");
    assert_eq!(faults(M1_ARM, &phase), ["lpred/other-phase"]);
}

#[test]
fn unarmed_admission_none_loads_and_no_vv_edge() {
    let rows = oracles();
    let unarmed = |a: &&forl_registry::schemas::OracleAdmission| a.arm.is_none();
    let steam = &rows.oracles["ORC-01"];
    let use_of_it = steam.admissions.iter().find(unarmed).expect("G-EMS-01");
    assert_eq!(use_of_it.gate, "G-EMS-01");
    assert!(gates().gates["G-EMS-01"].arms.is_empty());
    // An arm of its own invention is refused by L-PRED.
    let text = planted(
        "ORC-01",
        &[("gate = \"G-EMS-01\",", "gate = \"G-EMS-01\", arm = \"M1\",")],
        "",
    );
    let faults = lpred::oracles(&gates(), &parse(&text).expect("it loads"));
    assert_eq!(faults.len(), 1, "{faults:#?}");
    assert_eq!(faults[0].lint_id, "lpred/unregistered-arm");
    let manifest = include_str!("../../forl-registry/Cargo.toml");
    assert!(!manifest.contains("forl-vv"));
}

#[test]
fn prereq_not_in_phase_manifest_refused() {
    let milestones = Milestones::parse(MILESTONES.as_bytes()).expect("the milestones");
    let admitted = |id: &str, old: &str, new: &str| {
        let rows = parse(&planted(id, &[(old, new)], "")).unwrap_or_else(|e| panic!("{e}"));
        admit_oracles(&rows, &milestones)
    };
    // forl-stream is there at M0 and forl-assay at M1, and ORC-07 is compared at M0.
    let own = "crates = [\"forl-qty\"]";
    admitted("ORC-07", own, "crates = [\"forl-stream\"]").expect("an M0 crate");
    let early = [
        "crates = [\"forl-assay\"]",
        "crates = [\"forl-qty\", \"forl-assay\"]",
        "crates = [\"forl-nobody\"]",
    ];
    for crates in early {
        let e = admitted("ORC-07", own, crates).expect_err(crates);
        assert_eq!(
            (e.lint_id(), e.row.as_str()),
            ("oracles/before-its-crate", "ORC-07")
        );
        assert_eq!(e.refusal().expect("one").expect("902").code().value(), 902);
    }
    // A row without a crate would pass here at any phase, so it does not load.
    refused(
        &planted("ORC-07", &[(own, "crates = []")], ""),
        "ORC-07",
        "oracles/no-crate",
    );
    // A check of the source runs no code: ORC-18 is looked up at M0, before its crate is there.
    let row = &oracles().oracles["ORC-18"];
    assert_eq!(row.crates, ["forl-thermo-bridge"]);
    let e = admitted(
        "ORC-18",
        "arm = \"M0\", phase = \"M0\", scope = \"SourceOnly\"",
        "arm = \"M0\", phase = \"M0\", scope = \"Executable\"",
    );
    assert_eq!(
        e.expect_err("code at M0").lint_id(),
        "oracles/before-its-crate"
    );
}

/// What three beads say of ORC-18, and what they must not say.
#[test]
fn o18_text_of_the_beads_matches_the_record() {
    let rows = oracles();
    let judge = |text: &str| {
        let bead = Bead {
            bead: "BD-900".into(),
            text: text.into(),
            ..Bead::default()
        };
        let found = lpred::schedules(&rows, &[bead]);
        assert!(
            found
                .faults
                .iter()
                .all(|f| f.lint_id == "lpred/other-schedule")
        );
        (found.judged, found.faults.len(), found.passed_over)
    };
    let honest = [
        // BD-110, broken over lines as it is there.
        (
            "- ORC-18 (PR78 against NIST) is\n  `SourceVerified` through M1 — at M0 (BD-093) and at this M1 arm — and `Executable` only\n  at G-SUB-THERMO's M2 arm (BD-285, T-8). A source-only receipt never does.",
            (2, 0, 0),
        ),
        // BD-326
        (
            "ORC-18 is `SourceVerified`, not `Executable` before G-SUB-THERMO's M2 arm.",
            (1, 0, 0),
        ),
        (
            "O-18 becomes `Executable` only at the M2 arm (T-8)",
            (1, 0, 0),
        ),
        ("ORC-18 is not `Executable` at M1.", (1, 0, 0)),
        // BD-326.2
        (
            "ORC-18 is set to `SourceVerified` and not to `Executable` before G-SUB-THERMO's M2 arm",
            (1, 0, 0),
        ),
        (
            "ORC-23 is `Executable` at the M1 arm; ORC-15 is `Executable` at M4.",
            (2, 0, 0),
        ),
    ];
    for (text, found) in honest {
        assert_eq!(judge(text), found, "{text}");
    }
    let divergent = [
        "ORC-18 is `Executable` at G-SUB-THERMO's M1 arm.",
        "- O-18 is `SourceVerified` through M2.",
        "ORC-18 is not `Executable` at M2.",
        "ORC-40 is `Executable` at M1.",
        "ORC-18 is `Executable` before G-SUB-THERMO's M2 arm.",
        "ORC-18 is `Executable` at G-VV-RG2-01's M2 arm.",
    ];
    for text in divergent {
        assert_eq!(judge(text), (1, 1, 0), "{text}");
    }
    // What nobody can compare is not counted as agreement.
    assert_eq!(
        judge("The gate fails if ORC-18 is `Executable` at M1."),
        (0, 0, 1)
    );
    assert_eq!(
        judge("ORC-09, -11 and -18 are `Executable` at M1."),
        (0, 0, 1)
    );
    assert_eq!(judge("ORC-18 is `Executable` here."), (0, 0, 1));
    assert_eq!(judge("At M1, ORC-18 is `Executable`."), (0, 0, 1));
    // A sentence without either word says nothing about a schedule.
    assert_eq!(judge("The gate fails if ORC-18 is off."), (0, 0, 0));
}

#[test]
fn orc09_11_13_18_37_estimated_until_two_source() {
    let rows = oracles();
    let of_m0_m1 = rows
        .oracles
        .values()
        .filter(|r| r.bucket == OracleBucket::M0M1);
    let ids: Vec<&str> = of_m0_m1.clone().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["ORC-09", "ORC-11", "ORC-13", "ORC-18", "ORC-37"]);
    assert!(
        of_m0_m1
            .clone()
            .all(|r| r.status == OracleStatus::Estimated)
    );
    let estimated = "status = \"Estimated\"";
    let verified = "status = \"SourceVerified\"";
    for id in ids {
        refused(
            &planted(id, &[(estimated, verified)], ""),
            id,
            "oracles/unchecked",
        );
    }
    // Haverly has one source and an open question. Its answers are exact, so somebody else may work them out where a second text is missing.
    let from = ORACLES.find("id = \"ORC-13\"\n").expect("ORC-13");
    let checks = &ORACLES[from + ORACLES[from..].find("checks = [").expect("its checks")..];
    let checks = &checks[..checks.find("\n]").expect("their end") + 2];
    let question = ORACLES[from..].lines().find(|l| l.starts_with("open = "));
    let question = question.expect("its open question");
    let with = |now: &str, left: &str| {
        let pairs = [(estimated, verified), (checks, now), (question, left)];
        planted("ORC-13", &pairs, "")
    };
    parse(&with(TWO_CHECKS, "")).unwrap_or_else(|e| panic!("{e}"));
    let same_reader = TWO_CHECKS.replace("another reader", "one reader");
    let same_text = TWO_CHECKS.replace("exact fractions", "the paper");
    let nothing_read = TWO_CHECKS.replace("looked up", "worked out");
    for now in [&same_reader, &same_text, &nothing_read] {
        refused(&with(now, ""), "ORC-13", "oracles/unchecked");
    }
    refused(&with(TWO_CHECKS, question), "ORC-13", "oracles/unchecked");
    // The constants of Refutas were fitted to data. Working its equation out again is no second source for them; another text is.
    let from = ORACLES.find("id = \"ORC-37\"\n").expect("ORC-37");
    let checks = &ORACLES[from + ORACLES[from..].find("checks = [").expect("its checks")..];
    let checks = &checks[..checks.find("\n]").expect("their end") + 2];
    let with = |now: &str| {
        let pairs = [(estimated, verified), (checks, now), ("open = ", "note = ")];
        planted("ORC-37", &pairs, "")
    };
    for now in [TWO_CHECKS, "checks = []"] {
        refused(&with(now), "ORC-37", "oracles/unchecked");
    }
    parse(&with(&two_texts())).unwrap_or_else(|e| panic!("{e}"));
    // One check is enough where the plan calls an oracle ready, and none is not.
    let from = "checks = [{ how = \"looked up\", against = \"IAPWS R7-97(2012), Table 5\", by = \"RR6\" }]";
    refused(
        &planted("ORC-01", &[(from, "checks = []")], ""),
        "ORC-01",
        "oracles/unchecked",
    );
}

#[test]
fn an_executable_row_can_be_run() {
    let status = ("status = \"SourceVerified\"", "status = \"Executable\"");
    let rule = "oracles/nothing-to-run";
    refused(&planted("ORC-15", &[status], ""), "ORC-15", rule);
    let case = "\n[[oracle.case]]\nproperty = \"The costs are the paper's.\"\n";
    refused(&planted("ORC-15", &[status], case), "ORC-15", rule);
    let closed = [status, ("open = ", "note = ")];
    refused(&planted("ORC-15", &closed, ""), "ORC-15", rule);
    parse(&planted("ORC-15", &closed, case)).unwrap_or_else(|e| panic!("{e}"));
    // A receipt needs a row that far.
    let digest = Digest32::of_content(b"run");
    let receipt = format!("receipt = {{ id = \"run-1\", digest = \"blake3:{digest}\" }}, ");
    let gate = "gate = \"G-M4-SCHED\", phase = \"M4\", ";
    let early = planted("ORC-15", &[(gate, &format!("{gate}{receipt}"))], "");
    refused(&early, "ORC-15", "oracles/receipt");
    let run = planted(
        "ORC-07",
        &[(
            "arm = \"M0\", phase = \"M0\", ",
            &format!("arm = \"M0\", phase = \"M0\", {receipt}"),
        )],
        "",
    );
    let rows = parse(&run).unwrap_or_else(|e| panic!("{e}"));
    let used = rows.oracles["ORC-07"].admission("G-VV-RG2-01", Some("M0"));
    assert_eq!(
        used.and_then(|a| a.receipt.as_ref()).map(|r| r.digest),
        Some(digest)
    );
    // The phase is that of the first gate.
    let late = [("phase = \"M0\"\nstatus", "phase = \"M1\"\nstatus")];
    refused(&planted("ORC-07", &late, ""), "ORC-07", "oracles/phase");
}

#[test]
fn orc09_two_vectors() {
    let rows = oracles();
    let answers: Vec<f64> = rows.oracles["ORC-09"]
        .cases
        .iter()
        .map(|case| match case {
            OracleCase::Answers {
                inputs,
                answers,
                within,
                ..
            } => {
                assert_eq!(inputs.len(), 4);
                assert_eq!(*within, OracleTolerance::Absolute(1e-3));
                answers["cci"].numbers[0].value()
            }
            OracleCase::Property(p) => panic!("{p}"),
        })
        .collect();
    assert_eq!(answers, [45.2, 51.727]);
    // An answer without the inputs that it belongs to, and inputs without an answer.
    let inputs = "inputs = { density = \"0.84 g/mL\", t10 = \"220 degC\", t50 = \"270 degC\", t90 = \"330 degC\" }\n";
    refused(
        &planted("ORC-09", &[(inputs, "")], ""),
        "ORC-09",
        "oracles/no-input",
    );
    refused(
        &planted("ORC-09", &[(inputs, "inputs = {}\n")], ""),
        "ORC-09",
        "oracles/no-input",
    );
    let answer = "answers = { cci = \"51.727\" }\n";
    refused(
        &planted("ORC-09", &[(answer, "")], ""),
        "ORC-09",
        "oracles/no-input",
    );
}

/// A tolerance that the printed digits cannot carry is the reader's own guess.
#[test]
fn no_tolerance_is_narrower_than_the_answer() {
    let rule = "oracles/tolerance";
    // The vapour pressure of water is printed to nine digits.
    let printed = [("within = \"as printed\"", "within = \"1e-9 relative\"")];
    refused(&planted("ORC-04", &printed, ""), "ORC-04", rule);
    let wide = [("within = \"as printed\"", "within = \"5e-9 relative\"")];
    parse(&planted("ORC-04", &wide, "")).unwrap_or_else(|e| panic!("{e}"));
    // Nobody worked it out, so its digits are not all there is.
    let exact = [("within = \"as printed\"", "within = \"exact\"")];
    refused(&planted("ORC-04", &exact, ""), "ORC-04", rule);
    // RR6 prints seven digits of the vapour fraction and asks for 1e-9.
    let short = [("\"0.203841896106\"", "\"0.2038419\"")];
    refused(&planted("ORC-16", &short, ""), "ORC-16", rule);
    // A fraction is exact, but a relative tolerance of nothing is nothing.
    let zero = [("within = \"1e-6\"", "within = \"1e-6 relative\"")];
    refused(&planted("ORC-14", &zero, ""), "ORC-14", rule);
    for word in [
        "\"-0.1\"",
        "\"0\"",
        "\"about 1\"",
        "\"1e-3 percent\"",
        "\"\"",
    ] {
        let text = planted(
            "ORC-05",
            &[("within = \"0.1\"", &format!("within = {word}"))],
            "",
        );
        let e = parse(&text).expect_err(word);
        assert_eq!(
            (e.lint_id(), e.path.as_str()),
            ("registry/bad-value", "oracle[4].case[0].within")
        );
    }
    let around =
        |text: &str, within: OracleTolerance| within.around(OracleNumber::parse(text).expect(text));
    assert_eq!(around("2.638", OracleTolerance::AsPrinted), Some(0.0005));
    assert_eq!(around("0.3922e-2", OracleTolerance::AsPrinted), Some(5e-7));
    assert_eq!(around("99903", OracleTolerance::AsPrinted), Some(0.5));
    assert_eq!(around("1/3", OracleTolerance::AsPrinted), None);
    assert_eq!(around("-0.5", OracleTolerance::Relative(0.2)), Some(0.1));
}

#[test]
fn a_number_is_read_as_it_is_printed() {
    let value = |text: &str| OracleNumber::parse(text).map(OracleNumber::value);
    assert_eq!(value("0.100215168e-2"), Some(0.00100215168));
    assert_eq!(value("24948000/29"), Some(24_948_000.0 / 29.0));
    assert_eq!(value("-0.791"), Some(-0.791));
    assert_eq!(value("437"), Some(437.0));
    let none = [
        "",
        "-",
        ".5",
        "5.",
        "1/0",
        "1/-2",
        "a",
        "1e",
        "1e999",
        "1,000",
        "0x10",
        "+1",
        "--1",
        "NaN",
        "inf",
        "1 ",
        "1.2.3",
        "123456789012345678901234567890123",
    ];
    for text in none {
        assert_eq!(OracleNumber::parse(text), None, "{text:?}");
    }
    // A quantity is its numbers and then its unit.
    let rows = oracles();
    let OracleCase::Answers { inputs, .. } = &rows.oracles["ORC-05"].cases[0] else {
        panic!("ORC-05 has answers");
    };
    assert_eq!(
        (inputs["d86"].numbers.len(), inputs["d86"].unit.as_str()),
        (7, "degF")
    );
    let text = planted("ORC-06", &[("p = \"40 mmHg\"", "p = \"mmHg 40\"")], "");
    let e = parse(&text).expect_err("no number first");
    assert_eq!(
        (e.lint_id(), e.row.as_str()),
        ("registry/bad-value", "ORC-06")
    );
}
