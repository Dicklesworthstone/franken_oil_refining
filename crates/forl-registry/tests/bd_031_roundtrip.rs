//! BD-031 property test: for 10⁴ generated refusal registries, `Refusals::parse(render(rows)) == rows`. Run:
//! `cargo test -p forl-registry --test bd_031_roundtrip`.
//!
//! `render` builds the registry's TOML document from typed rows (forl-registry's canonical `toml::render`, every array
//! of tables inline). The generator draws every field the schema reads over its full accepted domain:
//! - codes 100–999, exits 0 and 2–9, all eleven classes, both statuses;
//! - every `FixKind` name plus unknown variant-shaped names, each argument-taking kind with its one argument (empty
//!   included);
//! - every milestone spelling and the shared `M2` for raisers;
//! - text with quotes, backslashes, newlines, tabs, control characters, DEL, C1 controls and non-ASCII;
//! - optional `exit`, `exit_exception`, subcase `fix` and raisers present or absent.
//!
//! The seed is fixed, so a failure is reproducible; the failing case's index and rendering are printed.

use forl_registry::RegistrySchema;
use forl_registry::schemas::{
    FIX_ARGUMENTS, Fix, Raiser, RefusalRow, Refusals, RefusalsRows, Subcase,
};
use forl_registry::toml::{Table, Value, render};
use forl_types::RefusalClass;
use std::collections::{BTreeMap, BTreeSet};

/// splitmix64: a small deterministic generator, so the test needs no dependency.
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
        (self.next() % n as u64) as usize
    }

    fn chance(&mut self, num: usize, den: usize) -> bool {
        self.below(den) < num
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

const CLASSES: [RefusalClass; 11] = [
    RefusalClass::Law,
    RefusalClass::Evidence,
    RefusalClass::Authority,
    RefusalClass::Safety,
    RefusalClass::Integrity,
    RefusalClass::Inputs,
    RefusalClass::Rights,
    RefusalClass::Verification,
    RefusalClass::StudyLaw,
    RefusalClass::Commercial,
    RefusalClass::Substrate,
];

const KINDS: [&str; 24] = [
    "OpenReconCase",
    "FixBasisMap",
    "NarrowDomain",
    "RaiseWorkBudget",
    "SupplyInput",
    "Reanchor",
    "RerunOnAdmittedCatalogue",
    "UseAdmittedPin",
    "ObtainGrant",
    "HumanAct",
    "NarrowClaim",
    "AddMeasurement",
    "DeclareIntegralPeriod",
    "DeclarePrecedence",
    "ResolveEffectFirst",
    "RegisterStudy",
    "ObtainRights",
    "ReplanAfter",
    "AttachAdmissibleClaimOrRemoveDecisiveness",
    "ResolveOrAcknowledgeGap",
    "RunSimulation",
    "SourceBinaryInteraction",
    "UseAttestedOsEntropy",
    "None",
];

const PHASES: [&str; 10] = [
    "WK0",
    "M0",
    "M1",
    "M2",
    "M2-PILOT",
    "M2-PUBLIC",
    "M3",
    "M4",
    "M5",
    "M6",
];

const EXITS: [u8; 9] = [0, 2, 3, 4, 5, 6, 7, 8, 9];

/// Characters a registry string may hold, including those TOML must escape.
const CHARS: [char; 22] = [
    'a', 'Z', '0', ' ', '"', '\\', '\n', '\t', '\r', '\u{1}', '\u{7f}', '\u{87}', '§', '→', 'é',
    '\u{2028}', '🛢', '\'', '#', '=', '[', '{',
];

/// A string of up to `max` characters; a leading letter keeps it from being empty or whitespace-only when `text`.
fn string(r: &mut Rng, max: usize, text: bool) -> String {
    let mut s = String::new();
    if text {
        s.push(*r.pick(&['p', 'Q', 'é']));
    }
    for _ in 0..r.below(max + 1) {
        s.push(*r.pick(&CHARS));
    }
    s
}

fn snake(r: &mut Rng, unique: usize) -> String {
    let head = *r.pick(&["a", "mass", "x9", "lineage", "z_q"]);
    format!("{head}_{unique}")
}

fn fix(r: &mut Rng) -> Fix {
    let kind = if r.chance(1, 20) {
        // A variant-shaped name the schema accepts and the catalogue lint judges.
        format!("{}{}", r.pick(&["Clamp", "X", "Retry"]), r.below(100))
    } else {
        (*r.pick(&KINDS)).to_owned()
    };
    let takes = FIX_ARGUMENTS
        .iter()
        .find(|(v, _)| *v == kind)
        .map(|&(_, k)| k);
    let mut arg = || Some(string(r, 12, false));
    Fix {
        field: (takes == Some("field")).then(&mut arg).flatten(),
        act: (takes == Some("act")).then(&mut arg).flatten(),
        class: (takes == Some("class")).then(&mut arg).flatten(),
        why: (takes == Some("why")).then(&mut arg).flatten(),
        kind,
    }
}

fn raisers(r: &mut Rng) -> Vec<Raiser> {
    (0..r.below(4))
        .map(|_| {
            // xtask may carry a command scope; a crate never does (the parser refuses one).
            let krate = (*r.pick(&["forl-balance", "forl-gym", "forl-ingest", "forl-x", "xtask"]))
                .to_owned();
            let command = (krate == "xtask")
                .then(|| {
                    (*r.pick(&[None, Some("check-licence"), Some("archive-verify")]))
                        .map(str::to_owned)
                })
                .flatten();
            Raiser {
                krate,
                phase: (*r.pick(&PHASES)).to_owned(),
                command,
            }
        })
        .collect()
}

fn generate(r: &mut Rng) -> RefusalsRows {
    let mut rows = BTreeMap::new();
    let mut codes = BTreeSet::new();
    for i in 0..r.below(9) {
        let code = 100 + r.below(900) as u16;
        if !codes.insert(code) {
            continue;
        }
        rows.insert(
            code,
            RefusalRow {
                code,
                key: snake(r, i),
                class: *r.pick(&CLASSES),
                exit: *r.pick(&EXITS),
                owner: string(r, 8, true),
                status: (*r.pick(&["Active", "Proposed"])).to_owned(),
                fix: fix(r),
                raised_by: raisers(r),
                plan_text: string(r, 40, true),
                exit_exception: r.chance(1, 4).then(|| string(r, 10, false)),
            },
        );
    }
    let mut subcases = BTreeMap::new();
    let codes: Vec<u16> = codes.into_iter().collect();
    if !codes.is_empty() {
        for i in 0..r.below(7) {
            let code = *r.pick(&codes);
            let key = snake(r, 100 + i);
            subcases.insert(
                (code, key.clone()),
                Subcase {
                    code,
                    key,
                    plan_text: string(r, 30, true),
                    fix: r.chance(1, 2).then(|| fix(r)),
                    raised_by: raisers(r),
                    exit: r.chance(1, 3).then(|| *r.pick(&EXITS)),
                    exit_exception: r.chance(1, 5).then(|| string(r, 10, false)),
                },
            );
        }
    }
    RefusalsRows {
        provisional: r.chance(1, 2),
        scope: string(r, 20, true),
        source: string(r, 20, true),
        rows,
        subcases,
    }
}

fn s(v: &str) -> Value {
    Value::String(v.to_owned())
}

fn fix_value(f: &Fix) -> Value {
    let mut t = Table::new();
    t.insert("kind".into(), s(&f.kind));
    for (k, v) in [
        ("field", &f.field),
        ("why", &f.why),
        ("act", &f.act),
        ("class", &f.class),
    ] {
        if let Some(v) = v {
            t.insert(k.into(), s(v));
        }
    }
    Value::Table(t)
}

fn raisers_into(t: &mut Table, raisers: &[Raiser]) {
    if !raisers.is_empty() {
        t.insert(
            "raised_by".into(),
            Value::Array(
                raisers
                    .iter()
                    .map(|x| {
                        let mut t = Table::from([
                            ("crate".to_owned(), s(&x.krate)),
                            ("phase".to_owned(), s(&x.phase)),
                        ]);
                        if let Some(c) = &x.command {
                            t.insert("command".to_owned(), s(c));
                        }
                        Value::Table(t)
                    })
                    .collect(),
            ),
        );
    }
}

/// The registry document for `rows`, rendered by forl-registry's canonical TOML renderer.
fn render_rows(rows: &RefusalsRows) -> String {
    let mut root = Table::new();
    root.insert("schema_version".into(), Value::Integer(1));
    root.insert("provisional".into(), Value::Boolean(rows.provisional));
    root.insert("scope".into(), s(&rows.scope));
    root.insert("source".into(), s(&rows.source));
    let mut refusal = Vec::new();
    for row in rows.rows.values() {
        let mut t = Table::new();
        t.insert("code".into(), Value::Integer(row.code.into()));
        t.insert("key".into(), s(&row.key));
        t.insert("class".into(), s(&format!("{:?}", row.class)));
        t.insert("exit".into(), Value::Integer(row.exit.into()));
        t.insert("owner".into(), s(&row.owner));
        t.insert("status".into(), s(&row.status));
        t.insert("fix".into(), fix_value(&row.fix));
        raisers_into(&mut t, &row.raised_by);
        t.insert("plan_text".into(), s(&row.plan_text));
        if let Some(e) = &row.exit_exception {
            t.insert("exit_exception".into(), s(e));
        }
        refusal.push(Value::Table(t));
    }
    let mut subcase = Vec::new();
    for sub in rows.subcases.values() {
        let mut t = Table::new();
        t.insert("code".into(), Value::Integer(sub.code.into()));
        t.insert("key".into(), s(&sub.key));
        t.insert("plan_text".into(), s(&sub.plan_text));
        if let Some(f) = &sub.fix {
            t.insert("fix".into(), fix_value(f));
        }
        raisers_into(&mut t, &sub.raised_by);
        if let Some(e) = sub.exit {
            t.insert("exit".into(), Value::Integer(e.into()));
        }
        if let Some(e) = &sub.exit_exception {
            t.insert("exit_exception".into(), s(e));
        }
        subcase.push(Value::Table(t));
    }
    root.insert("refusal".into(), Value::Array(refusal));
    root.insert("subcase".into(), Value::Array(subcase));
    render(&root)
}

#[test]
fn parse_render_round_trips_for_ten_thousand_registries() {
    const N: usize = 10_000;
    let mut r = Rng(0x00B0_0031_F1E7_D00D);
    let (mut rows_seen, mut subcases_seen, mut kinds_seen) = (0usize, 0usize, BTreeSet::new());
    for i in 0..N {
        let rows = generate(&mut r);
        let text = render_rows(&rows);
        let parsed = Refusals::parse(text.as_bytes())
            .unwrap_or_else(|e| panic!("case {i}: the rendering does not parse: {e}\n{text}"));
        assert_eq!(
            parsed, rows,
            "case {i}: parse(render(rows)) != rows\n{text}"
        );
        rows_seen += rows.rows.len();
        subcases_seen += rows.subcases.len();
        kinds_seen.extend(rows.rows.values().map(|x| x.fix.kind.clone()));
    }
    // The generator reached the domain it claims: every FixKind name, and a substantial number of rows and subcases.
    for k in KINDS {
        assert!(kinds_seen.contains(k), "the generator never drew {k}");
    }
    assert!(
        rows_seen > 30_000 && subcases_seen > 15_000,
        "rows {rows_seen}, subcases {subcases_seen}"
    );
    println!(
        "{{\"bead\":\"BD-031\",\"test\":\"parse_render_round_trips\",\"registries\":{N},\"rows\":{rows_seen},\"subcases\":{subcases_seen},\"fix_kinds\":{}}}",
        kinds_seen.len()
    );
}

/// The live registry round-trips too: parsing it, rendering the typed rows and parsing again gives the same rows.
#[test]
fn live_registry_round_trips() {
    let live: &[u8] = include_bytes!("../../../registries/refusals.toml");
    let rows = Refusals::parse(live).expect("the live registry parses");
    let again = Refusals::parse(render_rows(&rows).as_bytes()).expect("its rendering parses");
    assert_eq!(again, rows);
    assert!(rows.rows.len() > 100, "the live registry has its rows");
}

/// BD-031's command-level raiser: only an xtask raiser names a command, and a command is one kebab-case name.
#[test]
fn a_command_scope_belongs_to_xtask_only() {
    let doc = |raiser: &str| {
        format!(
            "schema_version = 1\nprovisional = true\nscope = \"s\"\nsource = \"t\"\n\n\
             [[refusal]]\ncode = 508\nkey = \"licence_taint\"\nclass = \"Rights\"\nexit = 7\nowner = \"forl-src\"\n\
             raised_by = [{{ crate = \"forl-src\", phase = \"WK0\" }}]\nstatus = \"Active\"\n\
             fix = {{ kind = \"ObtainRights\" }}\nplan_text = \"t\"\nexit_exception = \"e\"\n\n\
             [[subcase]]\ncode = 508\nkey = \"check_licence_taint\"\nraised_by = [{raiser}]\nplan_text = \"t\"\n"
        )
    };
    let honest = Refusals::parse(
        doc(r#"{ crate = "xtask", phase = "M0", command = "check-licence" }"#).as_bytes(),
    )
    .expect("an xtask raiser may name its command");
    let sub = &honest.subcases[&(508, "check_licence_taint".to_owned())];
    assert_eq!(sub.raised_by[0].command.as_deref(), Some("check-licence"));
    for (planted, why) in [
        (
            r#"{ crate = "forl-src", phase = "M0", command = "check-licence" }"#,
            "only an xtask raiser names a command",
        ),
        (
            r#"{ crate = "xtask", phase = "M0", command = "check_licence" }"#,
            "is not a kebab-case command name",
        ),
        (
            r#"{ crate = "xtask", phase = "M0", command = "" }"#,
            "is not a kebab-case command name",
        ),
    ] {
        let err = Refusals::parse(doc(planted).as_bytes())
            .expect_err(planted)
            .to_string();
        assert!(err.contains(why), "{planted}: {err}");
    }
}
