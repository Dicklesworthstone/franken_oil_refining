//! BD-031 route-resolution tests: §60.9's fix routes, checked phase-aware by `xtask lint fix-routes`. Run:
//! `cargo test -p xtask --test bd_031_routes`.
//!
//! - At WK0 `registries/verbs.toml` does not exist (BD-196 registers the verbs). The verb table here is the
//!   phase-tagged fixture `tests/fixtures/bd_031/routes/verbs.toml`, as BD-031 directs; BD-196 re-runs the check
//!   against the live registry. Green here does not show that any verb is installed.
//! - The route map is bound to §60.9's text: the enum, the routes paragraph and the preserved 705/713 routes are
//!   parsed from `planning/plan_parts/12_partIX.md` (or `$FORL_BD032_INPUTS/plan_parts/12_partIX.md`), and the
//!   variant list from the catalogue generator. A drift in either fails.
//! - The planted fixture marks each expected finding with `# PLANTED <rule>:`. The test requires the reported set
//!   to equal the marked set, so a missing finding and an extra one both fail.
//! - Each test prints a JSON log line (`bead`, `test`, `step`, `exit`, `detail`).

use forl_registry::RegistrySchema;
use forl_registry::schemas::{
    DecisionClasses, Fix, HumanActs, Raiser, RefusalRow, Refusals, RefusalsRows, Subcase,
};
use forl_types::RefusalClass;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use xtask::fix_routes::{self, ALL, ActTable, PRESERVED, Resolved, RouteClass, VerbTable};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .to_path_buf()
}

fn fixture(rel: &str) -> PathBuf {
    root().join("tests/fixtures/bd_031/routes").join(rel)
}

fn log(test: &str, step: &str, exit: Option<i32>, detail: Value) {
    println!(
        "{}",
        json!({"bead": "BD-031", "test": test, "step": step, "exit": exit, "detail": detail})
    );
}

fn plan_part_ix() -> String {
    let rel = "plan_parts/12_partIX.md";
    let path = match std::env::var_os("FORL_BD032_INPUTS") {
        Some(inputs) => root().join(inputs).join(rel),
        None => root().join("planning").join(rel),
    };
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The backticked spans of `text`, in order.
fn ticks(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

/// A verb token as a route names it: the verb words and its `--flags`, without flag values (`effect_prepare --class
/// DC-LAB` is `effect_prepare --class`).
fn verb_form(token: &str) -> String {
    let words: Vec<&str> = token.split_whitespace().collect();
    let split = words
        .iter()
        .position(|w| w.starts_with("--"))
        .unwrap_or(words.len());
    let mut out: Vec<&str> = words[..split].to_vec();
    out.extend(words[split..].iter().filter(|w| w.starts_with("--")));
    out.join(" ")
}

/// §60.9's `pub enum FixKind { ... }` variant names, in order: the identifiers at the enum's own brace depth.
fn plan_enum(plan: &str) -> Vec<String> {
    let start = plan
        .find("pub enum FixKind {")
        .expect("§60.9's FixKind enum")
        + "pub enum FixKind ".len();
    let body: String = plan[start..]
        .lines()
        .map(|l| l.split("//").next().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");
    let (mut depth, mut names, mut word) = (0usize, Vec::new(), String::new());
    for c in body.chars() {
        if depth == 1 && (c.is_ascii_alphanumeric() || c == '_') {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            names.push(std::mem::take(&mut word));
        }
        match c {
            '{' | '(' => depth += 1,
            '}' | ')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    names
}

/// The quoted names of a Python set or dict literal assigned to `name` in the catalogue generator.
fn generator_names(source: &str, name: &str) -> BTreeSet<String> {
    let start = source
        .find(&format!("{name} = {{"))
        .unwrap_or_else(|| panic!("generator's {name}"));
    let body = &source[start..start + source[start..].find('}').expect("closing brace")];
    body.split('"')
        .skip(1)
        .step_by(2)
        .enumerate()
        // A dict's keys are its even quoted spans; a set has no values.
        .filter(|(i, _)| name != "PARAMETER_FIXES" || i % 2 == 0)
        .map(|(_, s)| s.to_owned())
        .collect()
}

fn names_of(kinds: &[forl_types::FixKind]) -> Vec<String> {
    kinds.iter().map(|k| fix_routes::variant_name(*k)).collect()
}

#[test]
fn every_fix_kind_has_the_section_60_9_route_class() {
    let test = "every_fix_kind_has_the_section_60_9_route_class";
    let plan = plan_part_ix();

    // ALL is §60.9's enum, in order, and the generator's variant set.
    let all = names_of(&ALL);
    assert_eq!(
        all,
        plan_enum(&plan),
        "ALL must list §60.9's FixKind enum in order"
    );
    let generator = std::fs::read_to_string(root().join("scripts/registry/generate_refusals.py"))
        .expect("the catalogue generator");
    let mut generated = generator_names(&generator, "UNIT_FIXES");
    generated.extend(generator_names(&generator, "PARAMETER_FIXES"));
    assert_eq!(
        all.iter().cloned().collect::<BTreeSet<_>>(),
        generated,
        "ALL must equal the generator's UNIT_FIXES and PARAMETER_FIXES"
    );
    for (i, kind) in ALL.iter().enumerate() {
        assert_eq!(
            fix_routes::variant_of(&all[i]),
            Some(*kind),
            "variant_of inverts variant_name"
        );
    }

    // The routes paragraph.
    let start = plan
        .find("Every `FixKind` variant has a route")
        .expect("§60.9's route paragraph");
    let end = start
        + plan[start..]
            .find("INV-SG-7 fails on")
            .expect("the paragraph's INV-SG-7 sentence");
    // One space after every word, so the paragraph's last sentence also ends in ". ".
    let para: String = plan[start..end]
        .split_whitespace()
        .flat_map(|w| [w, " "])
        .collect();
    let between = |from: &str, to: &str| -> String {
        let a = para
            .find(from)
            .unwrap_or_else(|| panic!("{from:?} in §60.9"))
            + from.len();
        let b = a + para[a..]
            .find(to)
            .unwrap_or_else(|| panic!("{to:?} after {from:?}"));
        para[a..b].to_owned()
    };

    let mut expected: BTreeMap<String, RouteClass> = BTreeMap::new();
    let mut claim = |name: &str, class: RouteClass| {
        assert!(
            expected.insert(name.to_owned(), class).is_none(),
            "§60.9 routes {name} twice"
        );
    };
    // "Registered routes include `X` → ... `verb` ..., ..."
    let registered = between("Registered routes include ", ". Parameter retries cover");
    let arrows: Vec<usize> = registered.match_indices("` → ").map(|(i, _)| i).collect();
    let mut verb_routes: Vec<(String, Vec<String>)> = Vec::new();
    for (n, &at) in arrows.iter().enumerate() {
        let variant = registered[..at]
            .rsplit('`')
            .next()
            .expect("the routed variant")
            .to_owned();
        let segment_end = arrows
            .get(n + 1)
            .map(|&next| {
                registered[..next]
                    .rfind('`')
                    .expect("the next variant's opening tick")
            })
            .unwrap_or(registered.len());
        let verbs: Vec<String> = ticks(&registered[at + 1..segment_end])
            .into_iter()
            .map(verb_form)
            .collect();
        assert!(!verbs.is_empty(), "{variant} names a verb in §60.9");
        verb_routes.push((variant, verbs));
    }
    assert_eq!(
        verb_routes.len(),
        6,
        "§60.9 registers six verb routes: {verb_routes:?}"
    );
    for (variant, verbs) in &verb_routes {
        let kind = fix_routes::variant_of(variant)
            .unwrap_or_else(|| panic!("{variant} is a FixKind variant"));
        match fix_routes::route_class(kind) {
            RouteClass::Verb(ours) => assert_eq!(
                ours.iter().map(|v| v.to_string()).collect::<Vec<_>>(),
                *verbs,
                "{variant}'s verbs"
            ),
            other => panic!("{variant} routes to {other:?}, §60.9 to the verbs {verbs:?}"),
        }
    }
    let retries = between("Parameter retries cover ", ". `");
    let hosts = between(
        "ResolveOrAcknowledgeGap`. ",
        " are host or manifest remedies",
    );
    assert!(
        para.contains("a registered `HumanAct`"),
        "§60.9 routes HumanAct to a registered act"
    );
    assert!(
        para.contains("a host or manifest remedy with `Fix::None { why }`"),
        "§60.9 routes Fix::None as a host remedy"
    );
    for (variant, _) in &verb_routes {
        claim(variant, RouteClass::Verb(&[]));
    }
    for v in ticks(&retries) {
        claim(v, RouteClass::ParameterRetry);
    }
    for v in ticks(&hosts) {
        claim(v, RouteClass::HostRemedy);
    }
    claim("HumanAct", RouteClass::HumanAct);
    claim("None", RouteClass::HostRemedy);
    assert_eq!(
        expected.keys().cloned().collect::<BTreeSet<_>>(),
        all.iter().cloned().collect::<BTreeSet<_>>(),
        "§60.9's paragraph routes every variant exactly once"
    );
    for kind in ALL {
        let name = fix_routes::variant_name(kind);
        let ours = fix_routes::route_class(kind);
        let same = match (expected[&name], ours) {
            (RouteClass::Verb(_), RouteClass::Verb(_)) => true,
            (a, b) => a == b,
        };
        assert!(
            same,
            "{name}: §60.9 {:?}, route_class {ours:?}",
            expected[&name]
        );
    }

    // "Preserve 705 → `confirm_commit` and 713 → `entrant_register --training-cutoff`."
    let preserve = between("Preserve ", ". ");
    let mut preserved: Vec<(u16, String)> = Vec::new();
    for part in preserve.split(" and ") {
        let (code, target) = part.split_once(" → ").expect("a preserved route");
        preserved.push((
            code.trim().parse().expect("a preserved code"),
            ticks(target).first().expect("a preserved verb").to_string(),
        ));
    }
    assert_eq!(
        preserved,
        PRESERVED
            .iter()
            .map(|(c, t)| (*c, t.join(" | ")))
            .collect::<Vec<_>>(),
        "PRESERVED is §60.9's"
    );
    log(
        test,
        "routes",
        None,
        json!({"variants": all.len(), "verb_routes": verb_routes, "preserved": preserved}),
    );
}

/// `xtask lint fix-routes` on fixture files: (exit, routes by entry, findings as (entry, rule, detail)).
type Run = (i32, BTreeMap<String, String>, Vec<(String, String, String)>);

fn run(test: &str, rows: &Path, verbs: &Path) -> Run {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["lint", "fix-routes", "--root"])
        .arg(root())
        .arg("--refusals")
        .arg(rows)
        .arg("--verbs")
        .arg(verbs)
        .output()
        .expect("run xtask");
    let exit = o.status.code().expect("xtask exits with a code");
    let stdout = String::from_utf8_lossy(&o.stdout);
    let (mut routes, mut findings) = (BTreeMap::new(), Vec::new());
    for line in stdout.lines() {
        let v: Value = serde_json::from_str(line).expect("xtask prints JSON lines");
        let entry = match v["subcase"].as_str() {
            Some(s) => format!("{}.{s}", v["code"]),
            None => v["code"].to_string(),
        };
        match v["kind"].as_str() {
            Some("route") => {
                routes.insert(entry, v["route"].as_str().unwrap_or_default().to_owned());
            }
            Some("finding") => findings.push((
                entry,
                v["rule"].as_str().unwrap_or_default().to_owned(),
                v["detail"].as_str().unwrap_or_default().to_owned(),
            )),
            _ => {}
        }
    }
    log(
        test,
        "xtask lint fix-routes",
        Some(exit),
        json!({"rows": rows.display().to_string(), "verbs": verbs.display().to_string(),
               "routes": routes, "findings": findings, "stderr": String::from_utf8_lossy(&o.stderr)}),
    );
    (exit, routes, findings)
}

#[test]
fn honest_rows_resolve_every_route_class() {
    let (exit, routes, findings) = run(
        "honest_rows_resolve_every_route_class",
        &fixture("rows_honest.toml"),
        &fixture("verbs.toml"),
    );
    assert_eq!(findings, Vec::new(), "the honest rows have no findings");
    assert_eq!(exit, 0);
    let want: BTreeMap<String, String> = [
        ("101", "host: None"),
        ("201", "verb: effect_prepare --class"),
        ("304", "verb: grant sign"),
        ("304.freeze_without_ruling", "act: HA-OWNER-RULING"),
        ("405", "verb: plan_solve"),
        ("702", "retry: NarrowDomain"),
        ("702.same_tick_conflict", "verb: sitrep"),
        // §60.9's preserved routes, ahead of the rows' SupplyInput.
        ("705", "verb: confirm_commit"),
        ("705.lineage_mismatch", "verb: confirm_commit"),
        ("705.studydecl_not_frozen", "verb: study_declare"),
        ("713", "verb: entrant_register --training-cutoff"),
        ("832", "verb: investigate_open"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_owned(), b.to_owned()))
    .collect();
    assert_eq!(routes, want);
}

/// The planted fixture's `# PLANTED <rule>:` marks, as (entry, rule).
fn planted_marks(text: &str) -> BTreeSet<(String, String)> {
    let mut marks = BTreeSet::new();
    let mut pending: Option<String> = None;
    let mut block: Option<(bool, Option<u16>)> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("# PLANTED ") {
            pending = Some(rest.split(':').next().expect("a rule").to_owned());
        } else if line == "[[refusal]]" || line == "[[subcase]]" {
            block = pending.as_ref().map(|_| (line == "[[subcase]]", None));
        } else if let (Some(rule), Some((subcase, code))) = (pending.clone(), block.as_mut()) {
            if let Some(c) = line.strip_prefix("code = ") {
                *code = Some(c.parse().expect("a code"));
                if !*subcase {
                    marks.insert((c.to_owned(), rule.clone()));
                    pending = None;
                }
            } else if let Some(k) = line.strip_prefix("key = ")
                && *subcase
            {
                let c = code.expect("a subcase's code precedes its key");
                marks.insert((format!("{c}.{}", k.trim_matches('"')), rule.clone()));
                pending = None;
            }
        }
    }
    marks
}

#[test]
fn planted_routes_fail_exactly_as_marked() {
    let test = "planted_routes_fail_exactly_as_marked";
    let rows = fixture("rows_planted.toml");
    let marks = planted_marks(&std::fs::read_to_string(&rows).expect("planted rows"));
    assert_eq!(marks.len(), 4, "four planted entries: {marks:?}");
    let (exit, routes, findings) = run(test, &rows, &fixture("verbs.toml"));
    assert_eq!(exit, 8, "findings exit 8");
    let got: BTreeSet<(String, String)> = findings
        .iter()
        .map(|(e, r, _)| (e.clone(), r.clone()))
        .collect();
    assert_eq!(got, marks);
    let detail = |entry: &str| {
        findings
            .iter()
            .find(|(e, _, _)| e == entry)
            .map(|(_, _, d)| d.clone())
            .unwrap_or_default()
    };
    // An M1 verb offered for an M0 row.
    assert!(
        detail("201").contains("raised from M0:")
            && detail("201").contains("`effect_prepare` is installed only from M1"),
        "{}",
        detail("201")
    );
    // No simulate verb at M0: every candidate is named with its phase.
    for why in [
        "`plan_solve` is installed only from M1",
        "`whatif` is installed only from M2",
        "`sandbox_step` is installed only from M2",
    ] {
        assert!(detail("405").contains(why), "405: {why}");
        assert!(
            detail("406").contains(why),
            "406: the earliest raiser (M0) decides: {why}"
        );
    }
    // The controls resolve.
    assert_eq!(
        routes.get("304").map(String::as_str),
        Some("verb: grant sign")
    );
    assert_eq!(
        routes.get("713").map(String::as_str),
        Some("verb: entrant_register --training-cutoff")
    );
}

#[test]
fn a_preserved_route_needs_its_flag() {
    let test = "a_preserved_route_needs_its_flag";
    let (exit, routes, findings) = run(
        test,
        &fixture("rows_planted.toml"),
        &fixture("verbs_planted.toml"),
    );
    assert_eq!(exit, 8);
    assert!(!routes.contains_key("713"));
    let f713: Vec<_> = findings.iter().filter(|(e, _, _)| e == "713").collect();
    assert_eq!(f713.len(), 1);
    assert_eq!(f713[0].1, "route_unresolved");
    assert!(
        f713[0]
            .2
            .contains("`entrant_register` has no flag --training-cutoff"),
        "{}",
        f713[0].2
    );
    // The table differs from verbs.toml only in that flag, so every other outcome is unchanged.
    let (_, honest_routes, honest_findings) =
        run(test, &fixture("rows_planted.toml"), &fixture("verbs.toml"));
    assert_eq!(
        findings
            .iter()
            .filter(|(e, _, _)| e != "713")
            .collect::<Vec<_>>(),
        honest_findings.iter().collect::<Vec<_>>()
    );
    assert_eq!(
        routes,
        honest_routes
            .into_iter()
            .filter(|(e, _)| e != "713")
            .collect()
    );
}

#[test]
fn unreadable_and_malformed_inputs_refuse() {
    let test = "unreadable_and_malformed_inputs_refuse";
    let missing = fixture("no_such_table.toml");
    let (exit, routes, findings) = run(test, &fixture("rows_honest.toml"), &missing);
    assert_eq!(
        (exit, routes.len(), findings.len()),
        (5, 0, 0),
        "an unreadable table exits 5"
    );
    // A refusal registry is not a verb table: its keys are refused, not read as an empty table.
    let (exit, routes, findings) = run(
        test,
        &fixture("rows_honest.toml"),
        &fixture("rows_honest.toml"),
    );
    assert_eq!(
        (exit, routes.len(), findings.len()),
        (2, 0, 0),
        "a malformed table exits 2"
    );
    // A verb table is not a refusal registry.
    let (exit, _, _) = run(test, &fixture("verbs.toml"), &fixture("verbs.toml"));
    assert_eq!(exit, 2, "an unparseable registry exits 2");
}

#[test]
fn verb_table_rejects_malformed_rows() {
    for (text, why) in [
        ("[[verb]]\nname = \"a\"\nphase = \"M9\"\n", "unknown phase"),
        (
            "[[verb]]\nname = \"a\"\nphase = \"M0\"\n[[verb]]\nname = \"a\"\nphase = \"M1\"\n",
            "listed twice",
        ),
        (
            "[[verb]]\nname = \"a\"\nphase = \"M0\"\nflags = [\"class\"]\n",
            "`--name` string",
        ),
        ("[[verb]]\nphase = \"M0\"\n", "missing or empty `name`"),
        // Acts are human_acts.toml's; a verb table cannot add one.
        ("[[act]]\nname = \"x\"\n", "unknown key `act`"),
        ("verb = 1\n", "array of tables"),
        (
            "[[verbs]]\nname = \"a\"\nphase = \"M0\"\n",
            "unknown key `verbs`",
        ),
        (
            "[[verb]]\nname = \"a\"\nphase = \"M0\"\ncli = \"a\"\n",
            "unknown field `cli`",
        ),
    ] {
        let e = VerbTable::parse(text).expect_err(text);
        assert!(e.contains(why), "{text:?}: {e}");
    }
    assert!(VerbTable::parse("").is_ok(), "an empty table parses");
}

fn raiser(phase: &str) -> Raiser {
    Raiser {
        krate: "forl-test".into(),
        phase: phase.into(),
        command: None,
    }
}

fn fix(kind: &str) -> Fix {
    Fix {
        kind: kind.into(),
        field: None,
        why: None,
        act: None,
        class: None,
    }
}

fn row(code: u16, f: Fix, raised_by: Vec<Raiser>) -> RefusalRow {
    RefusalRow {
        code,
        key: format!("k{code}"),
        class: RefusalClass::Inputs,
        exit: 2,
        owner: "forl-test".into(),
        status: "Active".into(),
        fix: f,
        raised_by,
        plan_text: String::new(),
        exit_exception: None,
    }
}

/// Rules the registry parser cannot reach from TOML (it rejects an argument-less SupplyInput and an unknown phase)
/// are still enforced by the check itself, on rows built through forl-registry's public types.
#[test]
fn untyped_retries_unexplained_remedies_and_unknown_phases_fail() {
    let mut rows = RefusalsRows {
        provisional: true,
        scope: "test".into(),
        source: "test".into(),
        rows: BTreeMap::new(),
        subcases: BTreeMap::new(),
    };
    let blank = Fix {
        field: Some("  ".into()),
        ..fix("SupplyInput")
    };
    let typed = Fix {
        field: Some("bbl".into()),
        ..fix("SupplyInput")
    };
    for r in [
        row(601, fix("SupplyInput"), vec![raiser("M0")]),
        row(602, blank, vec![raiser("M0")]),
        row(603, fix("NarrowClaim"), vec![raiser("M0")]),
        row(604, fix("None"), vec![raiser("M0")]),
        row(605, fix("Clamp"), vec![raiser("M0")]),
        row(606, typed.clone(), vec![raiser("M7")]),
        row(607, typed.clone(), vec![]),
        row(608, fix("Reanchor"), vec![raiser("WK0")]),
        row(
            609,
            fix("RegisterStudy"),
            vec![raiser("M2-PILOT"), raiser("M1")],
        ),
    ] {
        rows.rows.insert(r.code, r);
    }
    // A subcase with no raisers of its own takes its row's (M1 here); one with its own takes those.
    for (code, key, raised_by) in [
        (609, "inherits", vec![]),
        (609, "own_m0", vec![raiser("M0")]),
    ] {
        rows.subcases.insert(
            (code, key.into()),
            Subcase {
                code,
                key: key.into(),
                plan_text: String::new(),
                fix: None,
                raised_by,
                exit: None,
                exit_exception: None,
            },
        );
    }
    let table = VerbTable::parse(&std::fs::read_to_string(fixture("verbs.toml")).expect("verbs"))
        .expect("table");
    let (resolved, findings) = fix_routes::check(&rows, &table, &ActTable::default());
    let got: BTreeSet<(u16, Option<String>, &str)> = findings
        .iter()
        .map(|f| (f.code, f.subcase.clone(), f.rule))
        .collect();
    let want: BTreeSet<(u16, Option<String>, &str)> = [
        (601, None, "untyped_retry"),
        (602, None, "untyped_retry"),
        (603, None, "untyped_retry"),
        (604, None, "host_remedy_unexplained"),
        (605, None, "fix_unrouted"),
        (606, None, "phase_unknown"),
        (607, None, "phase_unknown"),
        (609, Some("own_m0".to_owned()), "route_unresolved"),
    ]
    .into_iter()
    .collect();
    assert_eq!(got, want);
    let routes: BTreeMap<(u16, Option<String>), (String, String)> = resolved
        .into_iter()
        .map(|r| ((r.code, r.subcase), (r.phase, r.route)))
        .collect();
    assert_eq!(
        routes,
        [
            (
                (608, None),
                ("WK0".to_owned(), "retry: Reanchor".to_owned())
            ),
            (
                (609, None),
                ("M1".to_owned(), "verb: study_declare".to_owned())
            ),
            (
                (609, Some("inherits".to_owned())),
                ("M1".to_owned(), "verb: study_declare".to_owned())
            ),
        ]
        .into_iter()
        .collect()
    );
}

#[test]
fn a_remedy_act_resolves_by_id_or_text_with_its_question() {
    let bytes = std::fs::read(root().join("registries/human_acts.toml")).expect("human_acts");
    let mut rows = HumanActs::parse(&bytes).expect("human_acts parses");
    let acts = ActTable::new(&rows).expect("no two acts share a text");
    for (named, id) in [
        ("HA-MOC-APPROVE", Some("HA-MOC-APPROVE")),
        ("owner ruling", Some("HA-OWNER-RULING")),
        ("owner ruling OPEN-OWN-19", Some("HA-OWNER-RULING")),
        (
            "owner ruling OPEN-OWN-05 / OPEN-OWN-12",
            Some("HA-OWNER-RULING"),
        ),
        ("counsel review, OPEN-MKT-10", Some("HA-COUNSEL-REVIEW")),
        // Near misses and a question with no act stay unregistered.
        ("owner rulng OPEN-OWN-19", None),
        ("owner ruling soon", None),
        ("OPEN-OWN-19", None),
        ("", None),
    ] {
        assert_eq!(acts.resolve(named), id, "{named:?}");
    }
    let text = rows.acts[0].act.clone();
    rows.acts[1].act = text;
    let e = ActTable::new(&rows).expect_err("two acts with one text");
    assert!(e.contains("are both named"), "{e}");
}

/// The live registries: every human act resolves, and each refusal whose act is a `refusal remedies` row is listed by
/// that row. The open routes are exactly the remedies that M0 code can raise before their verb exists; ADR-030 leaves
/// them to the owner.
#[test]
fn live_remedies_resolve_except_the_five_open_ones() {
    use forl_registry::schemas::ClassSelector;
    let read = |rel: &str| std::fs::read(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let rows = Refusals::parse(&read("registries/refusals.toml")).expect("refusals parse");
    let act_rows = HumanActs::parse(&read("registries/human_acts.toml")).expect("human_acts parse");
    let acts = ActTable::new(&act_rows).expect("act table");
    let table = VerbTable::parse(&std::fs::read_to_string(fixture("verbs.toml")).expect("verbs"))
        .expect("verb table");
    let (resolved, findings) = fix_routes::check(&rows, &table, &acts);
    let open: Vec<(u16, Option<&str>, &str)> = findings
        .iter()
        .map(|f| (f.code, f.subcase.as_deref(), f.rule))
        .collect();
    assert_eq!(
        open,
        [
            (212, Some("transfer_validation_expired"), "route_unresolved"),
            (212, Some("transfer_validation_missing"), "route_unresolved"),
            (313, None, "route_unresolved"),
            (406, None, "route_unresolved"),
            (
                715,
                Some("operating_characteristic_undeclared"),
                "route_unresolved"
            ),
        ]
    );
    // BD-105: an assay that nobody has is bought by a lab request, which is a class of decision that the owner registered. Without the verb it is open.
    let assay = |found: &[Resolved]| {
        let of = |r: &&Resolved| (r.code, r.subcase.as_deref()) == (212, Some("assay_missing"));
        found.iter().find(of).map(|r| r.route.clone())
    };
    let route = assay(&resolved).expect("212 assay_missing resolves");
    assert_eq!(
        route,
        "retry: SupplyInput assay, bought by effect_prepare --class DC-LAB"
    );
    let classes = DecisionClasses::parse(&read("registries/decision_classes.toml")).unwrap();
    assert!(classes.get("DC-LAB").is_some());
    let text = std::fs::read_to_string(fixture("verbs.toml")).expect("verbs");
    for (from, to) in [
        ("flags = [\"--class\"]", ""),
        (
            "\"effect_prepare\"\nphase = \"M1\"",
            "\"effect_prepare\"\nphase = \"M2\"",
        ),
    ] {
        assert!(text.contains(from), "{from}");
        let without = VerbTable::parse(&text.replace(from, to)).expect("verb table");
        let (resolved, findings) = fix_routes::check(&rows, &without, &acts);
        assert_eq!(assay(&resolved), None);
        assert!(
            findings
                .iter()
                .any(|f| f.subcase.as_deref() == Some("assay_missing"))
        );
    }
    let mut used: BTreeMap<&str, BTreeSet<u16>> = BTreeMap::new();
    for r in &resolved {
        if let Some(id) = r.route.strip_prefix("act: ") {
            used.entry(id).or_default().insert(r.code);
        }
    }
    for a in &act_rows.acts {
        if a.classes == [ClassSelector::RefusalRemedies] {
            let listed: BTreeSet<u16> = a.refusals.iter().copied().collect();
            assert_eq!(used.get(a.id.as_str()), Some(&listed), "{}", a.id);
        }
    }
}
