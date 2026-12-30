//! BD-079: `registries/decision_classes.toml` and `registries/human_acts.toml` load as typed rows, and every planted
//! fixture refuses 902 `registry_load_rejected` (exit 5) under its named lint id. Run:
//! `cargo test -p forl-registry --test bd_079 -- --nocapture`.
//!
//! Fixtures are `tests/fixtures/bd_079/`, written by `scripts/registry/plant_authority.py` (`--check` reports drift):
//! each is a shipped registry with one stated edit, and `manifest.toml` declares its registry, expectation
//! (`registry_load_refusal` or `typed_parse_ok`), lint id and row. A `decision_classes` fixture loads beside the
//! shipped `human_acts.toml`, a `human_acts` fixture beside the shipped `decision_classes.toml`, through
//! `load_authority`, so a cross-file rule fires as it does for the real pair. S0 tests read no files (L-2): every
//! fixture is `include_bytes!`, and `fixture_table_matches_the_manifest` keeps the table and the manifest equal.
//!
//! Each fixture outcome prints one JSONL line to stdout: `BD079-AUTHORITY {...}` for a load, `BD079-REFUSAL {...}` for
//! a refusal, which the e2e script collects into `evidence/BD-079/`.

use forl_registry::schemas::{
    ActJurisdiction, Authority, AutonomyLevel, Ceiling, CeilingBasis, ClassLane, ClassSelector,
    ClassStatus, ControlId, DecisionClasses, Delegation, HumanActs, Jurisdiction, LegalBand,
    PackageId, RowLabel, SevRule, check_authority, load_authority,
};
use forl_registry::toml::{self, Value};
use forl_registry::{ErrorKind, Milestone, RegistryError, RegistrySchema};
use forl_types::{Digest32, FixKind, RefusalClass};
use std::collections::{BTreeMap, BTreeSet};

const CLASSES: &[u8] = include_bytes!("../../../registries/decision_classes.toml");
const ACTS: &[u8] = include_bytes!("../../../registries/human_acts.toml");
const MANIFEST: &[u8] = include_bytes!("../../../tests/fixtures/bd_079/manifest.toml");

macro_rules! fixtures {
    ($($f:literal),* $(,)?) => {
        &[$(($f, include_bytes!(concat!("../../../tests/fixtures/bd_079/", $f)))),*]
    };
}

const FIXTURES: &[(&str, &[u8])] = fixtures![
    "planted/ca_federal_a3.toml",
    "planted/ca_provinces_a4.toml",
    "planted/ca_federal_lane_e.toml",
    "planted/spot_worstcase_no_horizon.toml",
    "planted/spot_worstcase_no_reversal.toml",
    "planted/class_duplicate_id.toml",
    "planted/class_jurisdiction_out_of_grammar.toml",
    "planted/class_jurisdiction_missing.toml",
    "planted/band_a_ceiling.toml",
    "planted/class_unknown_act.toml",
    "planted/act_outside_jurisdiction.toml",
    "planted/sec_cert_site_policy.toml",
    "planted/sec_cert_designee.toml",
    "planted/ni52109_site_policy.toml",
    "planted/ni52109_designee.toml",
    "planted/board_resolution_site_policy.toml",
    "planted/board_resolution_designee.toml",
    "planted/act_unknown_class.toml",
    "planted/act_unknown_selector.toml",
    "planted/act_jurisdiction_out_of_grammar.toml",
    "planted/act_duplicate_id.toml",
    "planted/sis_gym_verb.toml",
    "planted/sis_real_verb.toml",
    "planted/reg_real_verb.toml",
    "planted/pra_above_a0.toml",
    "planted/b4_unamended_ceilings.toml",
    "honest/ca_federal_a2_p.toml",
    "honest/act_promotions.toml",
];

/// §44.6's 27 class rows, in plan order.
const CLASS_IDS: [&str; 27] = [
    "DC-SIS",
    "DC-REG",
    "DC-APC",
    "DC-OPS",
    "DC-BLEND",
    "DC-TANK",
    "DC-SCHED",
    "DC-LAB",
    "DC-DQ",
    "DC-FCST",
    "DC-NOM",
    "DC-NOM-AFFIDAVIT",
    "DC-SPOT",
    "DC-HEDGE",
    "DC-RIN-TRADE",
    "DC-RIN-RETIRE",
    "DC-WO",
    "DC-DEFER",
    "DC-CRUDE",
    "DC-CAT-TA-TIME",
    "DC-CAT-TA",
    "DC-MOC",
    "DC-ENV-REPORT",
    "DC-FIN-CLOSE",
    "DC-CAPEX",
    "DC-ROSTER",
    "DC-PRA",
];

/// §44.7's role column: the acts with no delegation (the three by rule, and the six P1 S2 G03-I26 binds to `none`)
/// and the three designee chains. Every other act is `site_policy`.
const NONE_ACTS: [&str; 18] = [
    "HA-SEC-CERT",
    "HA-NI52109-CERT",
    "HA-BOARD-RESOLUTION",
    "HA-GHGRP-CERT",
    "HA-RFS-COMPLIANCE",
    "HA-LCFS-CFR-REPORT",
    "HA-GRANT-SIGN",
    "HA-RATIFY",
    "HA-STOP-WORK",
    "HA-OWNER-RULING",
    "HA-COUNSEL-REVIEW",
    "HA-TOKEN-PRESENT",
    "HA-ROW-REATTEST",
    "HA-SUSPENSION-RELEASE",
    "HA-SOD-WITNESS",
    "HA-POLICY-ACTIVATE",
    "HA-REGULATED-SIGN",
    "HA-SANCTIONS-REVIEW",
];
const DESIGNEE_ACTS: [(&str, &str); 3] = [
    ("HA-TITLEV-ACC", "70.2"),
    ("HA-MOOC-CERT", "(t)(5)"),
    ("HA-NOM-AFFIDAVIT", "carrier rule"),
];

const WHY: &str = "correct the row; the payload names file, row and lint id";

struct Entry {
    file: String,
    registry: String,
    expect: String,
    rule: Option<String>,
    row: String,
}

fn manifest() -> Vec<Entry> {
    let t = toml::parse(MANIFEST).expect("manifest.toml parses");
    let Some(Value::Array(rows)) = t.get("fixture") else {
        panic!("manifest.toml has [[fixture]] rows")
    };
    let s = |r: &BTreeMap<String, Value>, k: &str| match r.get(k) {
        Some(Value::String(v)) => Some(v.clone()),
        _ => None,
    };
    rows.iter()
        .map(|v| {
            let Value::Table(r) = v else {
                panic!("a fixture row is a table")
            };
            Entry {
                file: s(r, "file").expect("file"),
                registry: s(r, "registry").expect("registry"),
                expect: s(r, "expect").expect("expect"),
                rule: s(r, "rule"),
                row: s(r, "row").expect("row"),
            }
        })
        .collect()
}

fn bytes_of(file: &str) -> &'static [u8] {
    FIXTURES
        .iter()
        .find(|(f, _)| *f == file)
        .unwrap_or_else(|| panic!("{file} is not in the fixture table"))
        .1
}

fn entry(file: &str) -> Entry {
    manifest()
        .into_iter()
        .find(|e| e.file == file)
        .unwrap_or_else(|| panic!("{file} is not in the manifest"))
}

/// The fixture paired with the other shipped registry.
fn load_entry(e: &Entry) -> Result<Authority, RegistryError> {
    let b = bytes_of(&e.file);
    match e.registry.as_str() {
        "decision_classes" => load_authority(b, ACTS),
        "human_acts" => load_authority(CLASSES, b),
        other => panic!("{}: unknown registry {other}", e.file),
    }
}

fn shipped() -> Authority {
    load_authority(CLASSES, ACTS).expect("the shipped registries load")
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// The refusal must be 902 `registry_load_rejected`, Substrate, exit 5, raised by forl-registry with `Fix::None` and
/// the fixed `why`, and its diagnostic must name the file, the row and the lint id. Prints the BD079-REFUSAL line.
fn assert_902(file: &str, e: &RegistryError, rule: &str, row: &str) {
    assert_eq!(e.lint_id(), rule, "{file}: lint id ({e})");
    assert_eq!(e.row, row, "{file}: row ({e})");
    assert!(
        !e.file().is_empty() && e.file().starts_with("registries/"),
        "{file}: file {}",
        e.file()
    );
    let r = match e.refusal() {
        Some(Ok(r)) => r,
        Some(Err(c)) => panic!("{file}: the 902 catalogue lookup failed: {c:?}"),
        None => panic!("{file}: {e} has no refusal (NotInstalled)"),
    };
    assert_eq!(r.code().value(), 902, "{file}");
    assert_eq!(r.key(), "input_schema_unsupported", "{file}");
    assert_eq!(r.subcase(), Some("registry_load_rejected"), "{file}");
    assert_eq!(r.class(), RefusalClass::Substrate, "{file}");
    assert_eq!(r.exit().value(), 5, "{file}");
    assert_eq!(r.raised_by(), "forl-registry", "{file}");
    assert_eq!(r.fix(), &FixKind::None { why: WHY }, "{file}");
    for part in [e.file().as_str(), row, rule] {
        assert!(
            r.what().contains(part),
            "{file}: the diagnostic {:?} does not name {part}",
            r.what()
        );
    }
    println!(
        "BD079-REFUSAL {{\"fixture\":{},\"input_blake3\":\"{}\",\"code\":\"FORL-REF-902\",\"key\":\"{}\",\"class\":\"Substrate\",\"exit\":{},\"owner\":\"{}\",\"raised_by\":\"{}\",\"fix\":{{\"kind\":\"None\",\"why\":{}}},\"subcase\":\"registry_load_rejected\",\"lint_id\":{},\"file\":{},\"row\":{},\"path\":{},\"what\":{}}}",
        json_str(file),
        Digest32::of_content(bytes_of_any(file)),
        r.key(),
        r.exit().value(),
        r.owner(),
        r.raised_by(),
        json_str(WHY),
        json_str(e.lint_id()),
        json_str(&e.file()),
        json_str(&e.row),
        json_str(&e.path),
        json_str(r.what()),
    );
}

fn bytes_of_any(file: &str) -> &'static [u8] {
    match file {
        "registries/decision_classes.toml" => CLASSES,
        "registries/human_acts.toml" => ACTS,
        f => bytes_of(f),
    }
}

fn print_loaded(file: &str, a: &Authority) {
    println!(
        "BD079-AUTHORITY {{\"fixture\":{},\"input_blake3\":\"{}\",\"outcome\":\"loaded\",\"classes\":{},\"acts\":{},\"classes_epoch\":\"{}\",\"acts_epoch\":\"{}\"}}",
        json_str(file),
        Digest32::of_content(bytes_of_any(file)),
        a.classes.classes.len(),
        a.acts.acts.len(),
        a.classes_epoch,
        a.acts_epoch,
    );
}

fn refuses(file: &str) -> RegistryError {
    let e = entry(file);
    let err = load_entry(&e).expect_err(&format!("{file} must refuse"));
    assert_902(
        file,
        &err,
        e.rule.as_deref().expect("a refusal fixture names its rule"),
        &e.row,
    );
    err
}

#[test]
fn fixture_table_matches_the_manifest() {
    let m: BTreeSet<String> = manifest().into_iter().map(|e| e.file).collect();
    let t: BTreeSet<String> = FIXTURES.iter().map(|(f, _)| f.to_string()).collect();
    assert_eq!(
        m, t,
        "every manifest fixture is include_bytes!'d here, and nothing else"
    );
    for e in manifest() {
        assert!(
            matches!(
                e.expect.as_str(),
                "registry_load_refusal" | "typed_parse_ok"
            ),
            "{}: expect {:?}",
            e.file,
            e.expect
        );
        assert_eq!(
            e.rule.is_some(),
            e.expect == "registry_load_refusal",
            "{}: a refusal names its rule",
            e.file
        );
        assert!(
            !e.file.starts_with("honest/") || e.expect == "typed_parse_ok",
            "{}: an honest fixture loads",
            e.file
        );
    }
}

#[test]
fn loads_shipped_decision_classes() {
    let rows = DecisionClasses::parse(CLASSES).expect("decision_classes.toml parses");
    let ids: Vec<&str> = rows.classes.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, CLASS_IDS, "every §44.6 row, in plan order");
    let pra = rows.get("DC-PRA").unwrap();
    assert_eq!(pra.status, ClassStatus::Proposed);
    assert_eq!(pra.ceiling, Ceiling::Barred);
    assert_eq!(pra.ceiling.max_level(), AutonomyLevel::A0);
    assert_eq!(pra.verbs_real.as_deref(), Some(&[][..]));
    assert_eq!(pra.verbs_gym.as_deref(), Some(&[][..]));
    for id in ["DC-SIS", "DC-REG"] {
        let c = rows.get(id).unwrap();
        assert_eq!(c.ceiling, Ceiling::None, "{id}: Band A, no agent path");
        assert_eq!(c.bands, [LegalBand::A]);
        assert_eq!(
            c.verbs_real.as_deref(),
            Some(&[][..]),
            "{id}: no real-lane verb"
        );
        assert!(
            c.jurisdictions.iter().all(|r| r.cap == Ceiling::None),
            "{id}: no jurisdiction admits a level"
        );
    }
    assert_eq!(
        rows.get("DC-SIS").unwrap().verbs_gym.as_deref(),
        Some(&[][..]),
        "DC-SIS: no gym verb"
    );
    for c in &rows.classes {
        let js: Vec<Jurisdiction> = c.jurisdictions.iter().map(|r| r.j).collect();
        assert_eq!(
            js,
            Jurisdiction::ALL,
            "{}: US-federal, US-CA, CA-federal, CA-provinces",
            c.id
        );
        for r in c.jurisdictions.iter().filter(|r| r.j.is_canadian()) {
            assert!(
                r.cap.max_level() <= AutonomyLevel::A2 && r.lane != ClassLane::E,
                "{} {:?}",
                c.id,
                r.j
            );
            assert_eq!(
                r.label,
                RowLabel::Unverified,
                "{} {:?}: Canadian rows are [U] (FE-14)",
                c.id,
                r.j
            );
        }
    }
    // Classes capped at A1 stay at A1 (§44.6); the REV1 commercial classes sit at A2 (DR-X5-2).
    for id in ["DC-APC", "DC-MOC", "DC-DEFER", "DC-CAPEX"] {
        assert_eq!(
            rows.get(id).unwrap().ceiling.max_level(),
            AutonomyLevel::A1,
            "{id}"
        );
    }
    for id in ["DC-NOM", "DC-SPOT", "DC-HEDGE", "DC-RIN-TRADE"] {
        let c = rows.get(id).unwrap();
        assert_eq!(c.ceiling.max_level(), AutonomyLevel::A2, "{id}");
        assert!(
            c.b4_ceiling.is_some(),
            "{id}: the B4 value is kept for BD-080's liveness fixture"
        );
    }
    assert_eq!(
        rows.get("DC-SCHED").unwrap().ceiling,
        Ceiling::BySev {
            sev1: AutonomyLevel::A3,
            sev2: AutonomyLevel::A2
        }
    );
    assert_eq!(
        rows.get("DC-CRUDE").unwrap().ceiling,
        Ceiling::Level {
            level: AutonomyLevel::A2,
            permanent: true
        }
    );
    assert_eq!(
        rows.get("DC-FIN-CLOSE").unwrap().ceiling,
        Ceiling::FaProfile
    );
    assert_eq!(rows.get("DC-OPS").unwrap().refusals, [402]);
    let spot = rows.get("DC-SPOT").unwrap();
    assert!(
        matches!(&spot.sev_rule, SevRule::WorstCase { consequence_horizon, reversal_model }
        if !consequence_horizon.is_empty() && !reversal_model.is_empty())
    );
    assert!(
        rows.classes
            .iter()
            .filter(|c| c.id != "DC-SPOT")
            .all(|c| c.sev_rule == SevRule::Fixed),
        "only DC-SPOT is sized by L_wc"
    );
    // The NOT-INSTALLED contract: an M0 registry before M0 yields no rows.
    for name in ["decision_classes", "human_acts"] {
        let b = if name == "decision_classes" {
            CLASSES
        } else {
            ACTS
        };
        let e = forl_registry::load(name, Milestone::Wk0, b).expect_err("not installed at WK0");
        assert!(
            matches!(e.kind, ErrorKind::NotInstalled { .. }),
            "{name}: {e}"
        );
        assert!(e.refusal().is_none(), "NotInstalled is never a 902");
        assert_eq!(
            forl_registry::load(name, Milestone::M0, b).unwrap(),
            if name == "human_acts" { 36 } else { 27 },
            "{name} at M0"
        );
    }
}

/// Each class row keeps the plan's cell as `text` beside the value that the loader uses. The rows whose typed value says something else than the cell.
fn typed_unlike_the_cell(classes: &str) -> Vec<String> {
    let table = toml::parse(classes.as_bytes()).expect("it parses");
    let Some(Value::Array(rows)) = table.get("class") else {
        panic!("[[class]] rows")
    };
    let mut unlike = Vec::new();
    for row in rows {
        let Value::Table(row) = row else {
            panic!("a class row is a table")
        };
        let said = |field: &str, key: &str| {
            let Some(Value::Table(field)) = row.get(field) else {
                panic!("{field}")
            };
            match field.get(key) {
                Some(Value::String(said)) => said.clone(),
                _ => String::new(),
            }
        };
        let digits = |field: &str| {
            let cell = said(field, "text");
            cell.chars()
                .filter_map(|c| c.to_digit(10))
                .collect::<Vec<_>>()
        };
        let mut check = |field: &str, holds: bool| {
            if !holds {
                let Some(Value::String(id)) = row.get("id") else {
                    panic!("a class has an id")
                };
                unlike.push(format!("{id} {field}"));
            }
        };
        // The worst case: the least reversible of the cell, and the most severe.
        let rev = match digits("rev").iter().min() {
            Some(least) => format!("REV{least}"),
            None => said("rev", "text").to_lowercase().replace(' ', "_"),
        };
        check("rev", said("rev", "worst") == rev);
        let sev = digits("sev").into_iter().max().expect("a severity");
        check("sev", said("sev", "worst") == format!("SEV{sev}"));
        let cell = said("band", "text");
        let letters = cell
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| ["A", "B", "C"].contains(word));
        let Some(Value::Array(bands)) = row.get("bands") else {
            panic!("bands")
        };
        let bands = bands.iter().map(|band| match band {
            Value::String(band) => band.as_str(),
            _ => "",
        });
        check("band", letters.eq(bands));
        let (cell, lane) = (said("lane", "text"), said("lane", "lane"));
        let none = cell.starts_with('—') && lane == "none";
        check("lane", none || cell == lane);
        let of = |key: &str| said("ceiling", key);
        let words = match of("kind").as_str() {
            "none" => "none — ".into(),
            "barred" => "**A0 (barred)**".into(),
            "draft" => "A2-draft".into(),
            "fa_profile" => "FA agent profile".into(),
            "level" => of("level"),
            "range" => format!("{}–{}", of("low"), of("high")),
            "by_sev" => format!("{} for SEV1 instances, {} for SEV2", of("sev1"), of("sev2")),
            other => panic!("a ceiling of kind {other}"),
        };
        let cell = of("text");
        let rest = cell.strip_prefix(&words);
        check(
            "ceiling",
            rest.is_some_and(|rest| words.ends_with(' ') || !rest.starts_with(['–', '-'])),
        );
    }
    unlike
}

#[test]
fn typed_values_say_what_the_plans_cells_say() {
    let shipped = std::str::from_utf8(CLASSES).unwrap();
    assert_eq!(typed_unlike_the_cell(shipped), Vec::<String>::new());
    // One wrong value of each kind, which the loader takes and only this test finds.
    let planted = [
        ("DC-ROSTER ceiling", r#"level = "A1""#, r#"level = "A2""#),
        ("DC-ROSTER rev", r#"worst = "REV2""#, r#"worst = "REV3""#),
        ("DC-ROSTER sev", r#"worst = "SEV3""#, r#"worst = "SEV1""#),
        ("DC-ROSTER band", r#"["B", "C"]"#, r#"["C"]"#),
        ("DC-APC lane", r#"lane = "P""#, r#"lane = "E""#),
        ("DC-CAT-TA ceiling", r#"high = "A2""#, r#"high = "A3""#),
    ];
    for (unlike, right, wrong) in planted {
        let id = unlike.split(' ').next().unwrap();
        let at = shipped.find(&format!("\nid = \"{id}\"\n")).unwrap();
        let (before, row) = shipped.split_at(at);
        assert!(row.contains(right), "{unlike}");
        let changed = format!("{before}{}", row.replacen(right, wrong, 1));
        assert_eq!(typed_unlike_the_cell(&changed), [unlike]);
        println!("told {unlike}: found");
    }
}

#[test]
fn loads_shipped_human_acts() {
    let rows = HumanActs::parse(ACTS).expect("human_acts.toml parses");
    assert_eq!(rows.acts.len(), 36);
    let ids: BTreeSet<&str> = rows.acts.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids.len(), 36, "36 distinct act ids");
    for a in &rows.acts {
        if NONE_ACTS.contains(&a.id.as_str()) {
            assert_eq!(a.delegation, Delegation::None, "{}", a.id);
        } else if let Some((_, rule)) = DESIGNEE_ACTS.iter().find(|(id, _)| *id == a.id) {
            assert!(
                matches!(&a.delegation, Delegation::Designee { rule: r, .. } if r.as_str() == *rule),
                "{}: {:?}",
                a.id,
                a.delegation
            );
        } else {
            assert_eq!(a.delegation, Delegation::SitePolicy, "{}", a.id);
        }
    }
    for id in NONE_ACTS
        .iter()
        .chain(DESIGNEE_ACTS.iter().map(|(id, _)| id))
    {
        assert!(ids.contains(id), "{id} is a §44.7 row");
    }
    assert_eq!(rows.get("HA-APPROVER-BUDGET").unwrap().refusals, [311]);
    assert_eq!(
        rows.get("HA-APPROVER-BUDGET").unwrap().classes,
        [ClassSelector::EveryA2]
    );
}

#[test]
fn shipped_registries_load_with_zero_errors() {
    let a = shipped();
    let b = shipped();
    assert_eq!(a, b, "the load is deterministic");
    assert_ne!(a.classes_epoch, a.acts_epoch);
    check_authority(&a.classes, &a.acts).expect("the cross-file rules hold");
    print_loaded("registries/decision_classes.toml", &a);
    print_loaded("registries/human_acts.toml", &a);
    // One line per row (§72.3 `authority` profile). At load no token or effect exists, so both digests are null; a
    // human act is named by role, never by person.
    for c in &a.classes.classes {
        let acts: Vec<String> = a
            .acts_for(&c.id, Jurisdiction::UsFederal)
            .iter()
            .map(|x| {
                format!(
                    "{{\"act\":{},\"role\":{}}}",
                    json_str(&x.id),
                    json_str(&x.role)
                )
            })
            .collect();
        println!(
            "BD079-AUTHORITY {{\"row\":{},\"kind\":\"class\",\"lane\":\"{:?}\",\"ceiling\":{},\"token_digest\":null,\"effect_digest\":null,\"outcome\":\"loaded\",\"human_acts_us_federal\":[{}]}}",
            json_str(&c.id),
            c.lane,
            json_str(&c.ceiling_text),
            acts.join(",")
        );
    }
    for x in &a.acts.acts {
        let d = match x.delegation {
            Delegation::None => "none",
            Delegation::Designee { .. } => "designee",
            Delegation::SitePolicy => "site_policy",
        };
        println!(
            "BD079-AUTHORITY {{\"row\":{},\"kind\":\"act\",\"role\":{},\"delegation\":\"{d}\",\"outcome\":\"loaded\"}}",
            json_str(&x.id),
            json_str(&x.role)
        );
    }
}

#[test]
fn band_a_planted_fixtures_shipped() {
    let shipped = shipped();
    for (file, id, check) in [
        ("planted/sis_gym_verb.toml", "DC-SIS", "gym"),
        ("planted/sis_real_verb.toml", "DC-SIS", "real"),
        ("planted/reg_real_verb.toml", "DC-REG", "real"),
    ] {
        let e = entry(file);
        assert_eq!(
            e.expect, "typed_parse_ok",
            "{file}: INV-WAR-12 is BD-080's check (X2 finding 106)"
        );
        let a = load_entry(&e).unwrap_or_else(|err| panic!("{file}: {err}"));
        let c = a.classes.get(id).unwrap();
        let verbs = if check == "gym" {
            &c.verbs_gym
        } else {
            &c.verbs_real
        };
        assert!(
            verbs.as_ref().is_some_and(|v| !v.is_empty()),
            "{file}: {id} carries a {check} verb"
        );
        assert_ne!(
            a.classes_epoch, shipped.classes_epoch,
            "{file}: the epoch moves with the rows"
        );
        print_loaded(file, &a);
    }
    let e = entry("planted/pra_above_a0.toml");
    let a = load_entry(&e).expect("a DC-PRA above A0 is well-formed");
    assert_eq!(
        shipped.classes.get("DC-PRA").unwrap().ceiling,
        Ceiling::Barred
    );
    assert_eq!(
        a.classes.get("DC-PRA").unwrap().ceiling.max_level(),
        AutonomyLevel::A1
    );
    print_loaded(&e.file, &a);
    let e = entry("planted/b4_unamended_ceilings.toml");
    let a = load_entry(&e).expect("the B4-unamended table is well-formed");
    for (id, lv) in [
        ("DC-NOM", AutonomyLevel::A3),
        ("DC-SPOT", AutonomyLevel::A4),
        ("DC-HEDGE", AutonomyLevel::A3),
        ("DC-RIN-TRADE", AutonomyLevel::A3),
    ] {
        assert_eq!(a.classes.get(id).unwrap().ceiling.max_level(), lv, "{id}");
    }
    print_loaded(&e.file, &a);
}

fn delegation_refused(act: &str, stem: &str) {
    for kind in ["site_policy", "designee"] {
        let file = format!("planted/{stem}_{kind}.toml");
        let err = refuses(&file);
        assert_eq!(err.lint_id(), "human_acts/delegation-forbidden");
        assert_eq!(err.row, act);
        assert_eq!(err.path, format!("act[{}].delegation", act_index(act)));
    }
}

fn act_index(act: &str) -> usize {
    HumanActs::parse(ACTS)
        .unwrap()
        .acts
        .iter()
        .position(|a| a.id == act)
        .unwrap()
}

#[test]
fn sec_cert_delegation_refused() {
    delegation_refused("HA-SEC-CERT", "sec_cert");
}

#[test]
fn ni52109_delegation_refused() {
    delegation_refused("HA-NI52109-CERT", "ni52109");
}

#[test]
fn board_resolution_delegation_refused() {
    delegation_refused("HA-BOARD-RESOLUTION", "board_resolution");
}

#[test]
fn load_failure_code_uniform() {
    let (mut refused, mut loaded) = (0, 0);
    for e in manifest() {
        match e.expect.as_str() {
            "registry_load_refusal" => {
                let err = load_entry(&e).expect_err(&format!("{} must refuse", e.file));
                assert!(
                    matches!(err.kind, ErrorKind::Invariant { .. }),
                    "{}: a named rule, not {:?}",
                    e.file,
                    err.kind
                );
                assert_902(&e.file, &err, e.rule.as_deref().unwrap(), &e.row);
                refused += 1;
            }
            _ => {
                let a = load_entry(&e).unwrap_or_else(|err| panic!("{}: {err}", e.file));
                print_loaded(&e.file, &a);
                loaded += 1;
            }
        }
    }
    assert_eq!(
        (refused, loaded),
        (21, 7),
        "21 planted refusals; 5 typed_parse_ok planted and 2 honest fixtures"
    );
}

#[test]
fn canadian_above_a2p_refused() {
    for file in [
        "planted/ca_federal_a3.toml",
        "planted/ca_provinces_a4.toml",
        "planted/ca_federal_lane_e.toml",
    ] {
        assert_eq!(
            refuses(file).lint_id(),
            "decision_classes/canadian-above-a2p"
        );
    }
    let a = load_entry(&entry("honest/ca_federal_a2_p.toml")).expect("A2 + P loads");
    let r = a
        .classes
        .get("DC-APC")
        .unwrap()
        .jurisdiction(Jurisdiction::CaFederal)
        .unwrap();
    assert_eq!(
        (r.cap, r.lane),
        (
            Ceiling::Level {
                level: AutonomyLevel::A2,
                permanent: false
            },
            ClassLane::P
        )
    );
}

#[test]
fn act_names_unknown_class_refused() {
    let err = refuses("planted/act_unknown_class.toml");
    assert_eq!(err.lint_id(), "human_acts/unknown-class");
    assert!(err.detail.contains("DC-NOPE"), "{err}");
    let a =
        load_entry(&entry("honest/act_promotions.toml")).expect("the selector promotions loads");
    assert_eq!(
        a.acts.get("HA-PSSR").unwrap().classes,
        [ClassSelector::Promotions]
    );
    assert_eq!(
        refuses("planted/act_unknown_selector.toml").lint_id(),
        "human_acts/unknown-selector"
    );
    assert_eq!(
        refuses("planted/class_unknown_act.toml").lint_id(),
        "decision_classes/unknown-act"
    );
}

#[test]
fn worstcase_without_horizon_refused() {
    for (file, missing) in [
        (
            "planted/spot_worstcase_no_horizon.toml",
            "consequence_horizon",
        ),
        ("planted/spot_worstcase_no_reversal.toml", "reversal_model"),
    ] {
        let err = refuses(file);
        assert_eq!(err.lint_id(), "decision_classes/worst-case-unspecified");
        assert!(
            err.path.ends_with(&format!("sev.{missing}")),
            "{file}: path {}",
            err.path
        );
    }
}

#[test]
fn california_moc_floor() {
    let a = shipped();
    let moc = a.classes.get("DC-MOC").unwrap();
    let ca = moc.jurisdiction(Jurisdiction::UsCa).unwrap();
    assert!(
        ca.acts.iter().any(|x| x == "HA-MOC-APPROVE") && ca.acts.iter().any(|x| x == "HA-PSSR")
    );
    assert_eq!(
        (ca.label, ca.basis),
        (RowLabel::Fact, CeilingBasis::LegalFact),
        "8 CCR 5189.1(n): a legal floor"
    );
    let pk: Vec<(PackageId, bool)> = ca
        .packages
        .iter()
        .map(|p| (p.id, p.when.is_some()))
        .collect();
    assert_eq!(
        pk,
        [
            (PackageId::MoocT, false),
            (PackageId::MocN, false),
            (PackageId::DmrHcaN3, true),
            (PackageId::HfS5, true)
        ],
        "MOOC (t) and MOC (n) always; DMR/HCA (n)(3) and HF (s)(5) on a Major Change"
    );
    assert!(ca.packages[2].when.as_deref().unwrap().contains("hazard"));
    assert!(ca.note.as_deref().unwrap().contains("5189.1(n)(4)"));
    let us = moc.jurisdiction(Jurisdiction::UsFederal).unwrap();
    assert_eq!(
        (us.label, us.basis),
        (RowLabel::Design, CeilingBasis::Prudence),
        "1910.119(l): a prudence floor"
    );
    assert!(us.packages.is_empty());
    let roster = a
        .classes
        .get("DC-ROSTER")
        .unwrap()
        .jurisdiction(Jurisdiction::UsCa)
        .unwrap();
    assert!(roster.acts.iter().any(|x| x == "HA-MOOC-CERT"));
    assert!(roster.packages.iter().any(|p| p.id == PackageId::MoocT));
    assert!(
        a.acts_for("DC-MOC", Jurisdiction::UsCa)
            .iter()
            .any(|x| x.id == "HA-STOP-WORK"),
        "(q)(5)(A) in California"
    );
}

#[test]
fn designee_chains() {
    let a = shipped();
    let d = |id: &str| match &a.acts.get(id).unwrap().delegation {
        Delegation::Designee { rule, conditions } => (rule.clone(), conditions.clone()),
        other => panic!("{id}: {other:?}"),
    };
    let (rule, cond) = d("HA-TITLEV-ACC");
    assert_eq!(rule, "70.2");
    for part in ["> 250 persons", "> $25M sales", "advance approval"] {
        assert!(cond.contains(part), "HA-TITLEV-ACC: {cond}");
    }
    assert_eq!(d("HA-MOOC-CERT").0, "(t)(5)");
    assert_eq!(d("HA-NOM-AFFIDAVIT").0, "carrier rule");
    for id in ["HA-SEC-CERT", "HA-NI52109-CERT", "HA-BOARD-RESOLUTION"] {
        assert_eq!(a.acts.get(id).unwrap().delegation, Delegation::None, "{id}");
    }
}

#[test]
fn controls_present() {
    let a = shipped();
    let has = |class: &str, id: ControlId| {
        a.classes
            .get(class)
            .unwrap()
            .controls
            .iter()
            .any(|c| c.id == id)
    };
    for id in [
        ControlId::Tag50AtsOperator,
        ControlId::PositionAggregation,
        ControlId::BonaFideHedgeStatus,
    ] {
        assert!(has("DC-HEDGE", id), "DC-HEDGE {id:?}");
    }
    let spot = a.classes.get("DC-SPOT").unwrap();
    let tag50 = spot
        .controls
        .iter()
        .find(|c| c.id == ControlId::Tag50AtsOperator)
        .expect("DC-SPOT Tag 50");
    assert!(
        tag50.scope.as_deref().unwrap().contains("futures"),
        "futures legs of DC-SPOT"
    );
    assert!(has("DC-SPOT", ControlId::PositionAggregation));
    let agg = &a
        .classes
        .get("DC-HEDGE")
        .unwrap()
        .controls
        .iter()
        .find(|c| c.id == ControlId::PositionAggregation)
        .unwrap()
        .mechanism;
    assert!(
        agg.contains("150.2") && agg.contains("150.4(a)(2)"),
        "{agg}"
    );
    assert!(has("DC-NOM", ControlId::VerifiedReceiptCapacity));
    let guard = a
        .classes
        .get("DC-CAPEX")
        .unwrap()
        .controls
        .iter()
        .find(|c| c.id == ControlId::OrdinaryCourseGuard)
        .expect("C106");
    assert!(
        guard.mechanism.contains("clean-team"),
        "{}",
        guard.mechanism
    );
    assert!(has("DC-PRA", ControlId::PraBarred));
    assert!(
        has("DC-RIN-TRADE", ControlId::RinUsageRules)
            && has("DC-RIN-RETIRE", ControlId::RinUsageRules)
    );
    let aff = a.classes.get("DC-NOM-AFFIDAVIT").unwrap();
    assert_eq!(
        (aff.bands.as_slice(), aff.ceiling),
        (&[LegalBand::B][..], Ceiling::Draft),
        "C108's Band B split"
    );
    assert!(aff.acts.iter().any(|x| x == "HA-NOM-AFFIDAVIT"));
    for c in a
        .classes
        .classes
        .iter()
        .filter(|c| c.bands.contains(&LegalBand::B))
    {
        assert!(
            c.controls
                .iter()
                .any(|x| x.id == ControlId::ObligationRegister),
            "{}: IW-24",
            c.id
        );
    }
}

#[test]
fn registry_load_rejected_902() {
    for file in [
        "planted/act_unknown_class.toml",
        "planted/class_jurisdiction_out_of_grammar.toml",
        "planted/act_jurisdiction_out_of_grammar.toml",
        "planted/ca_federal_a3.toml",
        "planted/band_a_ceiling.toml",
    ] {
        let err = refuses(file);
        let what = err.refusal().unwrap().unwrap().what().to_string();
        assert!(what.contains(err.lint_id()), "{file}: {what}");
    }
}

#[test]
fn per_carrier_requires_everywhere() {
    let a = shipped();
    let aff = a.acts.get("HA-NOM-AFFIDAVIT").unwrap();
    assert_eq!(aff.jurisdiction, [ActJurisdiction::PerCarrier]);
    for j in Jurisdiction::ALL {
        assert!(aff.applies_in(j), "{j:?}");
        assert!(
            a.acts_for("DC-NOM-AFFIDAVIT", j)
                .iter()
                .any(|x| x.id == "HA-NOM-AFFIDAVIT"),
            "{j:?}"
        );
    }
    // The exact selectors stay exact.
    let mooc = a.acts.get("HA-MOOC-CERT").unwrap();
    assert!(mooc.applies_in(Jurisdiction::UsCa) && !mooc.applies_in(Jurisdiction::UsFederal));
    assert!(
        !a.acts_for("DC-ROSTER", Jurisdiction::UsFederal)
            .iter()
            .any(|x| x.id == "HA-MOOC-CERT")
    );
    let sec = a.acts.get("HA-SEC-CERT").unwrap();
    assert!(
        sec.applies_in(Jurisdiction::UsCa) && !sec.applies_in(Jurisdiction::CaFederal),
        "US = federal + states"
    );
}

/// splitmix64, so the property tests need no dependency and a failure reproduces from its index.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// One arbitrary mutation: flip, overwrite, delete, duplicate or insert bytes, or swap two lines.
fn mutate(r: &mut Rng, src: &[u8]) -> Vec<u8> {
    let mut b = src.to_vec();
    for _ in 0..1 + r.below(3) {
        let n = b.len();
        let i = r.below(n);
        match r.below(6) {
            0 => b[i] ^= 1 << r.below(8),
            1 => b[i] = (r.next() & 0xFF) as u8,
            2 => {
                let len = r.below(64).min(n - i);
                b.drain(i..i + len);
            }
            3 => {
                let len = r.below(256).min(n - i);
                let chunk = b[i..i + len].to_vec();
                let at = r.below(b.len());
                let tail = b.split_off(at);
                b.extend(chunk);
                b.extend(tail);
            }
            4 => {
                let tokens: [&[u8]; 8] = [
                    b"\"",
                    b"[",
                    b"]]\n[[class]]\n",
                    b"=",
                    b"\n",
                    b"\\",
                    b"{",
                    b"\xff",
                ];
                let t = tokens[r.below(tokens.len())];
                let tail = b.split_off(i);
                b.extend_from_slice(t);
                b.extend(tail);
            }
            _ => {
                let mut lines: Vec<&[u8]> = src.split(|c| *c == b'\n').collect();
                let (x, y) = (r.below(lines.len()), r.below(lines.len()));
                lines.swap(x, y);
                b = lines.join(&b'\n');
            }
        }
        if b.is_empty() {
            break;
        }
    }
    b
}

#[test]
fn fuzz_ten_thousand_mutations_per_registry() {
    let mut r = Rng(0xB0_79);
    for (name, src) in [("decision_classes", CLASSES), ("human_acts", ACTS)] {
        let mut kinds: BTreeMap<&'static str, usize> = BTreeMap::new();
        for i in 0..10_000 {
            let b = mutate(&mut r, src);
            let out = if name == "decision_classes" {
                load_authority(&b, ACTS).map(|_| ())
            } else {
                load_authority(CLASSES, &b).map(|_| ())
            };
            let lint = match out {
                Ok(()) => "ok",
                Err(e) => {
                    match e.refusal() {
                        Some(Ok(x)) => assert!(
                            x.code().value() == 902 && x.exit().value() == 5,
                            "{name} #{i}: {e}"
                        ),
                        other => panic!("{name} #{i}: {e} escaped 902: {other:?}"),
                    }
                    e.lint_id()
                }
            };
            *kinds.entry(lint).or_default() += 1;
        }
        let counts: Vec<String> = kinds
            .iter()
            .map(|(k, v)| format!("{}:{v}", json_str(k)))
            .collect();
        println!(
            "BD079-FUZZ {{\"registry\":\"{name}\",\"inputs\":10000,\"panics\":0,\"outcomes\":{{{}}}}}",
            counts.join(",")
        );
    }
}

/// Free text with the characters a TOML writer must escape.
fn text(r: &mut Rng) -> String {
    const POOL: [&str; 12] = [
        "a", "Z", " ", "\"", "\\", "\n", "\t", "é", "→", "§", "'", "\u{7f}",
    ];
    let mut s = String::from("t");
    for _ in 0..r.below(24) {
        s.push_str(POOL[r.below(POOL.len())]);
    }
    s
}

/// parse(render(rows)) == rows: 10⁴ documents built from the shipped ones by permuting rows and rewriting free-text
/// cells over an escape-heavy alphabet, rendered by forl-registry's canonical writer (which sorts keys, so the shipped
/// key order is not the rendered one). Row order is kept; key order never matters.
#[test]
fn round_trip_ten_thousand_generated_registries() {
    let mut r = Rng(0x79_0B);
    let base_c = toml::parse(CLASSES).unwrap();
    let base_a = toml::parse(ACTS).unwrap();
    for i in 0..10_000 {
        let (mut c, mut a) = (base_c.clone(), base_a.clone());
        let (rows_key, doc, text_keys): (&str, &mut BTreeMap<String, Value>, &[&str]) =
            if i % 2 == 0 {
                (
                    "class",
                    &mut c,
                    &["decision", "on_demotion", "controls_text", "test_lane"],
                )
            } else {
                ("act", &mut a, &["act", "rule", "role", "role_text"])
            };
        let Some(Value::Array(rows)) = doc.get_mut(rows_key) else {
            panic!()
        };
        for k in (1..rows.len()).rev() {
            rows.swap(k, r.below(k + 1));
        }
        let mut want: Vec<(String, String, String)> = Vec::new();
        for row in rows.iter_mut() {
            let Value::Table(t) = row else { panic!() };
            let key = text_keys[r.below(text_keys.len())];
            let s = text(&mut r);
            t.insert(key.to_string(), Value::String(s.clone()));
            let Some(Value::String(id)) = t.get("id") else {
                panic!()
            };
            want.push((id.clone(), key.to_string(), s));
        }
        let rendered = toml::render(doc);
        let got: Vec<(String, String)> = if rows_key == "class" {
            let rows =
                DecisionClasses::parse(rendered.as_bytes()).unwrap_or_else(|e| panic!("#{i}: {e}"));
            assert_eq!(
                rows,
                DecisionClasses::parse(
                    toml::render(&toml::parse(rendered.as_bytes()).unwrap()).as_bytes()
                )
                .unwrap()
            );
            rows.classes
                .iter()
                .zip(&want)
                .map(|(c, (_, k, _))| {
                    let v = match k.as_str() {
                        "decision" => &c.decision,
                        "on_demotion" => &c.on_demotion,
                        "controls_text" => &c.controls_text,
                        _ => &c.test_lane,
                    };
                    (c.id.clone(), v.clone())
                })
                .collect()
        } else {
            let rows =
                HumanActs::parse(rendered.as_bytes()).unwrap_or_else(|e| panic!("#{i}: {e}"));
            rows.acts
                .iter()
                .zip(&want)
                .map(|(x, (_, k, _))| {
                    let v = match k.as_str() {
                        "act" => &x.act,
                        "rule" => &x.rule,
                        "role" => &x.role,
                        _ => &x.role_text,
                    };
                    (x.id.clone(), v.clone())
                })
                .collect()
        };
        let want: Vec<(String, String)> = want.into_iter().map(|(id, _, s)| (id, s)).collect();
        assert_eq!(
            got, want,
            "#{i}: rows keep file order and every rewritten cell reads back"
        );
    }
    // Key order never moves the epoch; row order does.
    let canon = toml::render(&base_c);
    let a = load_authority(canon.as_bytes(), ACTS).unwrap();
    assert_eq!(
        a.classes_epoch,
        shipped().classes_epoch,
        "the epoch is the canonical document's digest"
    );
    let mut swapped = base_c.clone();
    let Some(Value::Array(rows)) = swapped.get_mut("class") else {
        panic!()
    };
    rows.swap(0, 1);
    let b = load_authority(toml::render(&swapped).as_bytes(), ACTS).unwrap();
    assert_ne!(b.classes_epoch, a.classes_epoch);
    assert_eq!(b.classes.classes[0].id, "DC-REG");
}
