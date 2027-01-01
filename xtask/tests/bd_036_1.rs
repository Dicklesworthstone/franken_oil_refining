//! BD-036.1: `xtask beads import` (plan §72.4). The plan's text becomes records, the records are held against each other, and a tracker gets one
//! issue for each of them with all their edges.
//!
//! The tracker here is a list in memory. It can break off after any number of writes, before or after the last one is done, and unlike `br` it
//! takes two issues with one reference, so that what the lock is for can be seen. `scripts/e2e/bd_036_1_parse_import.sh` does the same with
//! `br` and a database.

use forl_vv::import::{
    CARD, Change, Draft, Edge, Issue, State, Stop, Tracker, drafts, import, verify,
};
use forl_vv::plan::{Plan, read};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const SMALL: &str = include_str!("../../tests/fixtures/bd_036_1/plan.md");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn small() -> Plan {
    read(SMALL).unwrap_or_else(|e| panic!("line {}: {}", e.line, e.what))
}

fn whole() -> Plan {
    let file = repo().join("COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md");
    let text = std::fs::read_to_string(file).expect("the plan");
    read(&text).unwrap_or_else(|e| panic!("line {}: {}", e.line, e.what))
}

/// The small plan with one text replaced, which stands there once.
fn edited(old: &str, new: &str) -> String {
    assert_eq!(SMALL.matches(old).count(), 1, "{old:?}");
    SMALL.replace(old, new)
}

/// The rules that the small plan breaks after an edit.
fn broken(old: &str, new: &str) -> Vec<(&'static str, String)> {
    let plan = read(&edited(old, new)).expect("it still reads");
    let faults = plan.check().into_iter();
    faults.map(|f| (f.lint_id, f.row)).collect()
}

/// What `read` says of the small plan after an edit.
fn refused(old: &str, new: &str) -> String {
    let error = read(&edited(old, new)).expect_err(new);
    assert!(error.line > 0, "{error:?} names no line");
    error.what
}

/// What several importers share.
#[derive(Clone, Default)]
struct Shared {
    issues: Rc<RefCell<Vec<Issue>>>,
    holder: Rc<RefCell<Option<&'static str>>>,
}

struct Memory {
    shared: Shared,
    name: &'static str,
    locks: bool,
    holds: bool,
    /// This many writes are left before one breaks off. The last one may have been done, with only its answer lost.
    left: Option<(usize, bool)>,
    writes: usize,
    /// What every create answers in place of the new id.
    answers: Option<&'static str>,
    /// Runs once, between the first reading and the first write.
    between: Option<Box<dyn FnOnce()>>,
}

impl Memory {
    fn new(shared: &Shared, name: &'static str) -> Self {
        Self {
            shared: shared.clone(),
            name,
            locks: true,
            holds: false,
            left: None,
            writes: 0,
            answers: None,
            between: None,
        }
    }

    /// One write, unless the importer breaks off here.
    fn write<T>(&mut self, act: impl FnOnce(&mut Vec<Issue>) -> T) -> Result<T, String> {
        match &mut self.left {
            Some((0, false)) => return Err("broken off".into()),
            Some((0, true)) => {
                act(&mut self.shared.issues.borrow_mut());
                return Err("broken off, and the answer is lost".into());
            }
            Some((left, _)) => *left -= 1,
            None => {}
        }
        self.writes += 1;
        Ok(act(&mut self.shared.issues.borrow_mut()))
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        if self.holds {
            self.shared.holder.replace(None);
        }
    }
}

fn find<'a>(issues: &'a mut [Issue], id: &str) -> &'a mut Issue {
    issues
        .iter_mut()
        .find(|i| i.id == id)
        .expect("an issue with this id")
}

impl Tracker for Memory {
    fn hold(&mut self) -> Result<(), String> {
        let holder = *self.shared.holder.borrow();
        match holder {
            Some(other) if self.locks => Err(format!("{other} is at work")),
            _ => {
                self.shared.holder.replace(Some(self.name));
                self.holds = true;
                Ok(())
            }
        }
    }

    fn issues(&mut self) -> Result<Vec<Issue>, String> {
        let now = self.shared.issues.borrow().clone();
        if let Some(between) = self.between.take() {
            between();
        }
        Ok(now)
    }

    fn create(&mut self, new: &Draft, edges: &BTreeSet<(Edge, String)>) -> Result<String, String> {
        let answers = self.answers;
        self.write(|issues| {
            for (_, to) in edges {
                find(issues, to);
            }
            let id = format!("t-{}", issues.len());
            issues.push(Issue {
                id: id.clone(),
                reference: Some(new.reference.clone()),
                title: new.title.clone(),
                priority: new.priority,
                status: if new.held { "deferred" } else { "open" }.into(),
                labels: new.labels.clone(),
                description: new.description.clone(),
                acceptance: new.acceptance.clone(),
                edges: edges.clone(),
            });
            answers.map_or(id, str::to_owned)
        })
    }

    fn update(&mut self, issue: &Issue, change: &Change) -> Result<(), String> {
        self.write(|issues| {
            let issue = find(issues, &issue.id);
            issue.title = change.title.clone().unwrap_or(issue.title.clone());
            issue.priority = change.priority.unwrap_or(issue.priority);
            issue.labels.extend(change.labels.iter().cloned());
            if change.hold {
                issue.status = "deferred".into();
            }
            if let Some((description, acceptance)) = change.card.clone() {
                (issue.description, issue.acceptance) = (description, acceptance);
            }
        })
    }

    fn connect(&mut self, id: &str, edge: Edge, to: &str) -> Result<(), String> {
        self.write(|issues| {
            find(issues, to);
            let new = find(issues, id).edges.insert((edge, to.to_owned()));
            assert!(new, "{id} has its edge to {to} already");
        })
    }
}

fn imported(plan: &Plan) -> Shared {
    let shared = Shared::default();
    let mut tracker = Memory::new(&shared, "first");
    let report = import(plan, &mut tracker).expect("an import into an empty tracker");
    assert_eq!(report.created, drafts(plan).len());
    assert_eq!(
        (report.updated, report.connected, report.drift.len()),
        (0, 0, 0)
    );
    shared
}

/// How many writes, and each finding with its row.
type Written = (usize, Vec<(&'static str, String)>);

/// Imports again and says what that wrote and what it reported.
fn again(plan: &Plan, shared: &Shared) -> Result<Written, Stop> {
    let mut tracker = Memory::new(shared, "again");
    let report = import(plan, &mut tracker)?;
    let drift = report.drift.into_iter().map(|f| (f.lint_id, f.row));
    Ok((tracker.writes, drift.collect()))
}

fn state(plan: &Plan, shared: &Shared) -> Result<State, Stop> {
    verify(plan, &mut Memory::new(shared, "reader"))
}

/// Changes the issue with this reference by hand.
fn by_hand(shared: &Shared, reference: &str, act: impl FnOnce(&mut Issue)) -> String {
    let mut issues = shared.issues.borrow_mut();
    let issue = issues
        .iter_mut()
        .find(|i| i.reference.as_deref() == Some(reference));
    let issue = issue.expect("an issue with this reference");
    act(issue);
    issue.id.clone()
}

/// Whether this issue waits for that one.
fn waits(shared: &Shared, reference: &str, to: &str) -> bool {
    let to = by_hand(shared, to, |_| {});
    let mut found = false;
    by_hand(shared, reference, |i| {
        found = i.edges.contains(&(Edge::Blocks, to))
    });
    found
}

/// Splits an epic by hand: `n` children, of which the last waits for all others but `forgotten`.
fn split(shared: &Shared, epic: &str, n: usize, forgotten: Option<usize>) {
    let parent = by_hand(shared, epic, |_| {});
    let mut others = Vec::new();
    for part in 1..=n {
        let mut issues = shared.issues.borrow_mut();
        let id = format!("t-{}", issues.len());
        let mut edges = BTreeSet::from([(Edge::ParentChild, parent.clone())]);
        if part == n {
            let kept = others.iter().filter(|(p, _)| Some(*p) != forgotten);
            edges.extend(kept.map(|(_, id): &(usize, String)| (Edge::Blocks, id.clone())));
        }
        others.push((part, id.clone()));
        issues.push(Issue {
            id,
            reference: Some(format!("{epic}.{part}")),
            status: "open".into(),
            edges,
            ..Issue::default()
        });
    }
}

#[test]
fn parse_wp_header() {
    let plan = small();
    let p = &plan.packages[1];
    assert_eq!(
        (p.package.as_str(), p.name.as_str()),
        ("WP-WK0-02", "Workspace skeleton")
    );
    assert_eq!(p.phase.as_str(), "WK0");
    assert_eq!(p.codenames, ["Piperack", "Crosscheck"]);
    assert_eq!(p.owners, "forl-types, forl-registry, xtask");
    assert!(p.crates.iter().eq(["forl-registry", "forl-types", "xtask"]));
    assert_eq!(p.gates, "G-WS-01, FS leaf-closure receipt (BD-003)");
    assert_eq!(p.after, ["WP-WK0-01"]);
    assert_eq!(p.sections, "§59.2–§59.3, §60.5");
    // A paragraph over two lines, a name with a bracket, an owner that is no crate, and a feature behind a crate's name.
    let first = &plan.packages[0];
    assert_eq!(first.name, "Owner packet (and pilot)");
    assert!(first.after.is_empty());
    assert_eq!(first.gates, "G-DATA-SNAP-00; registered arms in §70.17");
    assert!(first.crates.iter().eq(["xtask"]));
    assert!(plan.packages[2].crates.iter().eq(["forl-store", "forl-vv"]));
    // Each part of the form is asked for.
    for (old, new) in [
        ("(M0; Flange)", "(M0)"),
        ("(M0; Flange)", "(M9; Flange)"),
        (" · Store and pilot", " Store and pilot"),
        ("Gates: M0 exit record. ", ""),
        (
            "WP-WK0-01, WP-WK0-02. Plan",
            "WP-WK0-01, the skeleton. Plan",
        ),
        (" Plan sections: §58.", ""),
    ] {
        refused(old, new);
    }
}

#[test]
fn parse_empty_deps() {
    let plan = small();
    assert!(plan.beads[0].deps.is_empty());
    assert_eq!(
        plan.beads[0].acceptance,
        "The packet is delivered; `a | b` stays one cell."
    );
    assert_eq!(plan.beads[6].deps, ["BD-005", "BD-003"]);
    // A cell that lost its dash is no empty list, and a row that lost the cell is no row.
    let row = "Pilot packet *(exempt: outreach)* | — | The";
    assert_eq!(
        refused(row, "Pilot packet *(exempt: outreach)* |  | The"),
        "cell 4 is empty"
    );
    assert_eq!(
        refused(row, "Pilot packet *(exempt: outreach)* | The"),
        "5 cells, not 6"
    );
    let one = "`a \\| b` stays";
    assert_eq!(refused(one, "`a | b` stays"), "7 cells, not 6");
    assert!(refused("| BD-005, BD-003 |", "| BD-005; BD-003 |").contains("is no bead"));
    assert!(
        refused(
            "| BD-002 | 1 | Pilot packet *(exempt: outreach)* | — ",
            "| BD-002 | P1 | Pilot packet | — "
        )
        .contains("priority")
    );
}

#[test]
fn parse_title_markers() {
    let plan = small();
    let b = &plan.beads[5];
    assert_eq!(b.title, "Pilot reads");
    assert_eq!(b.exempt.as_deref(), Some("outreach"));
    assert_eq!(
        b.trigger.as_ref().map(|t| t.trigger.as_str()),
        Some("pilot-signed")
    );
    let drafts = drafts(&plan);
    let labels = |reference: &str| {
        let draft = drafts.iter().find(|d| d.reference == reference);
        draft
            .expect(reference)
            .labels
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        labels("BD-006"),
        [
            "conditional:pilot-signed",
            "crate:forl-store",
            "crate:forl-vv",
            "exempt:outreach",
            "log:e2e",
            "phase:M0",
            "wp:WP-M0-01"
        ]
    );
    assert_eq!(
        labels("BD-003"),
        [
            "crate:forl-registry",
            "crate:forl-types",
            "crate:xtask",
            "gate:G-DATA-SNAP-00:00a",
            "gate:G-WS-01",
            "log:e2e",
            "log:gate",
            "phase:WK0",
            "wp:WP-WK0-02"
        ]
    );
    // The gates and the kills leave the acceptance, and nothing else does.
    assert_eq!(plan.beads[2].acceptance, "It builds on both hosts.");
    assert_eq!(plan.beads[3].acceptance, "The slice runs remotely.");
    assert_eq!(plan.beads[3].kills, ["KILL-FLG-01", "KILL-VV-COST"]);
    assert!(refused("*(conditional: leaf-failed)*", "*(maybe: leaf-failed)*").contains("no mark"));
    assert!(refused("Produces G-WS-01 (§66.2", "Produces a build (§66.2").contains("no gate"));
    // A review put a sentence behind the gates, as in three rows of the plan.
    let more = read(&edited(
        "00a (§66.3 predicate).",
        "00a (§66.3 predicate). It stays small.",
    ));
    let more = &more.expect("a plan").beads[2];
    assert_eq!(more.acceptance, "It builds on both hosts. It stays small.");
    assert_eq!(more.gates, plan.beads[2].gates);
    assert!(refused("Decides KILL-FLG-01 (", "Decides the kill (").contains("no kill"));
}

#[test]
fn parse_trigger_table() {
    let plan = small();
    let t = plan.beads[5].trigger.as_ref().expect("a trigger");
    assert_eq!(t.producers, ["BD-002", "BD-003"]);
    assert_eq!(t.decided_by, "the sponsor's decision");
    assert_eq!(t.until_decided, "held; not offered");
    // The mark and the table are two places for one fact.
    assert!(refused("`leaf-failed`", "`leaf-broken`").contains("different triggers"));
    assert!(refused(" *(conditional: leaf-failed)*", "").contains("different triggers"));
    let row = "| BD-004 | `leaf-failed` |";
    assert!(refused(row, "| BD-009 | `leaf-failed` |").contains("different triggers"));
    assert!(refused(row, "| BD-006 | `leaf-failed` |").contains("already"));
    // The plan has 16.
    let whole = whole();
    let held = whole.beads.iter().filter(|b| b.trigger.is_some()).count();
    assert_eq!(held, 16);
}

/// The plan's tables were written from the generator's source, and so was `beads_export.json`, by another program. The two agree in every field
/// but for the acceptance of a few rows, which a review changed in the plan alone.
#[test]
fn the_records_are_those_of_the_generators_export() {
    let text = std::fs::read_to_string(repo().join("planning/beads_conversion/beads_export.json"));
    let export: Value = serde_json::from_str(&text.expect("the export")).expect("JSON");
    let plan = whole();
    assert!(plan.check().is_empty(), "{:?}", plan.check());
    let rows = export["beads"].as_array().expect("beads");
    assert_eq!(plan.beads.len(), rows.len());
    let words = |v: &Value| -> Vec<String> {
        let all = v.as_array().into_iter().flatten().filter_map(Value::as_str);
        all.map(str::to_owned).collect()
    };
    let mut reworded = Vec::new();
    for (b, row) in plan.beads.iter().zip(rows) {
        let text = |k: &str| row[k].as_str();
        assert_eq!(Some(b.bead.as_str()), text("bd"));
        let id = &b.bead;
        assert_eq!(Some(b.title.as_str()), text("title"), "{id}");
        assert_eq!(Some(b.package.as_str()), text("wp"), "{id}");
        assert_eq!(Some(b.phase.as_str()), text("phase"), "{id}");
        assert_eq!(Some(u64::from(b.priority)), row["pri"].as_u64(), "{id}");
        assert_eq!(b.exempt.as_deref(), text("exempt"), "{id}");
        assert_eq!(
            b.trigger.as_ref().map(|t| t.trigger.as_str()),
            text("cond"),
            "{id}"
        );
        let producers = b.trigger.as_ref().map(|t| t.producers.clone());
        assert_eq!(
            producers.unwrap_or_default(),
            words(&row["trigger"]["producers"]),
            "{id}"
        );
        assert_eq!(b.deps, words(&row["deps"]), "{id}");
        assert_eq!(b.gates, words(&row["gates"]), "{id}");
        assert_eq!(b.kills, words(&row["kills"]), "{id}");
        assert_eq!(b.logs, words(&row["logs"]), "{id}");
        if Some(b.acceptance.as_str()) != text("acceptance") {
            reworded.push(id);
        }
    }
    assert!(reworded.len() <= 20, "{reworded:?}");
    let packages = export["wps"].as_array().expect("packages");
    assert_eq!(plan.packages.len(), packages.len());
    for (p, row) in plan.packages.iter().zip(packages) {
        let text = |k: &str| row[k].as_str().unwrap_or_default();
        let ours = [
            &p.package,
            &p.name,
            &p.owners,
            &p.sections,
            &p.codenames.join(", "),
        ];
        assert_eq!(
            ours,
            [
                text("id"),
                text("name"),
                text("crates"),
                text("home"),
                text("codenames")
            ]
        );
        // One package names a bead by the generator's key.
        let gates = text("gates").trim_end_matches('.');
        let gates = gates.replace("⟦fsleaf⟧", "BD-028");
        assert_eq!(p.gates, gates, "{}", p.package);
    }
}

#[test]
fn ready_set_equals_72_6() {
    let plan = whole();
    let listed: BTreeSet<&str> = plan.day_one.iter().map(String::as_str).collect();
    assert_eq!(plan.ready(), listed);
    assert_eq!(listed.len(), 18);
}

#[test]
fn validate_unknown_edge() {
    let faults = broken("| BD-005, BD-003 |", "| BD-005, BD-999 |");
    assert_eq!(faults, [("beads/unknown", "BD-007".to_owned())]);
    let faults = broken("| BD-002, BD-003 | the", "| BD-002, BD-998 | the");
    assert_eq!(faults, [("beads/unknown", "BD-006".to_owned())]);
    let faults = broken("WP-WK0-01, WP-WK0-02. Plan", "WP-WK0-01, WP-WK0-09. Plan");
    assert_eq!(faults, [("beads/unknown-package", "WP-M0-01".to_owned())]);
}

#[test]
fn validate_duplicate_id() {
    let faults = broken("| BD-007 | 0 | M0 exit", "| BD-005 | 0 | M0 exit");
    assert!(
        faults.contains(&("beads/twice", "BD-005".to_owned())),
        "{faults:?}"
    );
    let plan = read(&edited("#### WP-M0-01 ·", "#### WP-WK0-01 ·")).expect("it still reads");
    assert!(plan.check().iter().any(|f| f.lint_id == "beads/twice"));
}

#[test]
fn validate_roots() {
    assert!(small().check().is_empty());
    let day_one = "| BD-002 | 1 | Pilot packet *(exempt: outreach)* | WP-WK0-01 |\n";
    assert_eq!(
        broken(day_one, ""),
        [("beads/day-one", "BD-002".to_owned())]
    );
    let more = format!("{day_one}| BD-003 | 0 | Workspace skeleton | WP-WK0-02 |\n");
    assert_eq!(
        broken(day_one, &more),
        [("beads/day-one", "BD-003".to_owned())]
    );
}

#[test]
fn validate_order() {
    let faults = broken("| BD-001 | It builds", "| BD-001, BD-005 | It builds");
    assert_eq!(faults, [("beads/order", "BD-003".to_owned())]);
    // BD-005 is listed before BD-007, and with the first package in M0 the second one waits for a later phase.
    let faults = broken("(WK0; Fenceline, Retain)", "(M0; Fenceline, Retain)");
    assert_eq!(faults, [("beads/phase", "BD-003".to_owned())]);
}

#[test]
fn pass1_idempotent() {
    for plan in [small(), whole()] {
        let shared = imported(&plan);
        let before = shared.issues.borrow().clone();
        assert_eq!(before.len(), drafts(&plan).len());
        let first = state(&plan, &shared).expect("everything is there");
        assert_eq!(again(&plan, &shared), Ok((0, Vec::new())));
        assert_eq!(*shared.issues.borrow(), before);
        assert_eq!(state(&plan, &shared), Ok(first));
    }
}

/// Only an epic hands its acceptance to its last child (§72.2 rule 7). The tracker has sixty beads with parts that stand side by side.
#[test]
fn only_an_epic_has_a_last_child() {
    let plan = small();
    let shared = imported(&plan);
    split(&shared, "BD-003", 2, Some(1));
    let before = shared.issues.borrow().clone();
    assert_eq!(again(&plan, &shared), Ok((0, Vec::new())));
    assert_eq!(*shared.issues.borrow(), before);
    state(&plan, &shared).expect("nobody has to wait for a part");
}

/// A bead that the plan makes conditional is held from then on. Whoever opens it once its trigger is decided keeps it open.
#[test]
fn a_new_condition_holds_the_bead() {
    let plan = small();
    let shared = imported(&plan);
    by_hand(&shared, "BD-004", |issue| {
        issue.status = "open".into();
        assert!(issue.labels.remove("conditional:leaf-failed"));
    });
    let status = || {
        let issues = shared.issues.borrow();
        let bead = |i: &&Issue| i.reference.as_deref() == Some("BD-004");
        issues.iter().find(bead).expect("the bead").status.clone()
    };
    assert_eq!(again(&plan, &shared), Ok((1, Vec::new())));
    assert_eq!(status(), "deferred");
    by_hand(&shared, "BD-004", |issue| issue.status = "open".into());
    assert_eq!(again(&plan, &shared), Ok((0, Vec::new())));
    assert_eq!(status(), "open");
}

/// The title and the priority are the plan's. What somebody else had put there is named, so that it can be put into the plan.
#[test]
fn what_the_plan_replaces_is_named() {
    let plan = small();
    let shared = imported(&plan);
    by_hand(&shared, "BD-003", |issue| {
        (issue.title, issue.priority) = ("BD-003 Another title".into(), 4);
    });
    let report = import(&plan, &mut Memory::new(&shared, "again")).expect("an import");
    let named = report.replaced.iter();
    let named = named.map(|f| (f.row.as_str(), f.detail.as_str()));
    let named: Vec<(&str, &str)> = named.collect();
    let wanted = [
        ("BD-003", "its title was \"BD-003 Another title\""),
        ("BD-003", "its priority was 4"),
    ];
    assert_eq!((named, report.updated), (wanted.to_vec(), 1));
}

/// Without an id of its own an issue cannot be found again, so the import goes no further.
#[test]
fn an_issue_without_an_id_of_its_own_ends_the_import() {
    for (answer, writes) in [("", 1), ("t-0", 2)] {
        let shared = Shared::default();
        let mut tracker = Memory::new(&shared, "first");
        tracker.answers = Some(answer);
        let stop = import(&small(), &mut tracker).expect_err(answer);
        assert_eq!((stop.exit, tracker.writes), (5, writes), "{}", stop.what);
        assert!(stop.what.contains(&format!("{answer:?}")), "{}", stop.what);
    }
}

#[test]
fn pass1_ambiguous() {
    let plan = small();
    let shared = imported(&plan);
    let mut twin = shared.issues.borrow()[5].clone();
    let reference = twin.reference.clone().expect("a reference");
    let first = std::mem::replace(&mut twin.id, "t-twin".into());
    shared.issues.borrow_mut().push(twin);
    let before = shared.issues.borrow().clone();
    let stop = again(&plan, &shared).expect_err("two issues with one reference");
    assert_eq!(stop.exit, 6);
    for name in [&reference, &first, "t-twin"] {
        assert!(stop.what.contains(name), "{}", stop.what);
    }
    assert_eq!(*shared.issues.borrow(), before);
}

/// The importer breaks off at every write, once before it is done and once after it. The next one goes on from there and ends where an import in one
/// go ends.
#[test]
fn interrupt_resume() {
    let mut plan = small();
    let whole = imported(&plan);
    split(&whole, "BD-005", 2, None);
    // The edge to the last child, a changed title and a new label are writes of the other two kinds.
    plan.beads[0].title += ", second edition";
    plan.beads[1].exempt = Some("forecast".into());
    let start = whole.issues.borrow().clone();
    again(&plan, &whole).expect("an import in one go");
    let end = state(&plan, &whole).expect("everything is there");
    let empty = Vec::new();
    // The label that the plan no longer gives stays, and each import says so.
    let old_label = vec![("beads/label", "BD-002".to_owned())];
    for (start, writes, told) in [
        (&start, 4, &old_label),
        (&empty, drafts(&plan).len(), &Vec::new()),
    ] {
        let mut breaks = 0;
        for lost in [false, true] {
            for left in 0.. {
                let shared = Shared::default();
                shared.issues.replace(start.clone());
                let mut tracker = Memory::new(&shared, "first");
                tracker.left = Some((left, lost));
                let first = import(&plan, &mut tracker);
                drop(tracker);
                let Err(stop) = first else {
                    assert_eq!(left, writes, "one break at each write");
                    break;
                };
                assert_eq!(stop.exit, 5, "{}", stop.what);
                breaks += 1;
                let done = left + usize::from(lost);
                assert_eq!(again(&plan, &shared), Ok((writes - done, told.clone())));
                let state = state(&plan, &shared).expect("everything is there");
                match start.is_empty() {
                    true => assert_eq!(state.issues, writes),
                    false => assert_eq!(state, end),
                }
            }
        }
        assert_eq!(breaks, 2 * writes);
    }
}

/// A second import begins while the first is between its reading and its first write.
#[test]
fn concurrent_imports_converge() {
    let run = |locks: bool| {
        let (plan, shared) = (small(), Shared::default());
        let second = Rc::new(RefCell::new(None));
        let mut first = Memory::new(&shared, "the first import");
        first.locks = locks;
        first.between = Some(Box::new({
            let (shared, second) = (shared.clone(), second.clone());
            move || {
                let mut tracker = Memory::new(&shared, "the second import");
                tracker.locks = locks;
                second.replace(Some(import(&small(), &mut tracker)));
            }
        }));
        let done = import(&plan, &mut first);
        drop(first);
        let second = second.take().expect("the second one ran");
        (plan, shared, done, second)
    };
    let (plan, shared, first, second) = run(true);
    assert_eq!(first.map(|r| r.created), Ok(drafts(&plan).len()));
    let stop = second.expect_err("the lock is taken");
    assert_eq!(
        (stop.exit, stop.what.as_str()),
        (5, "the first import is at work")
    );
    assert_eq!(again(&plan, &shared), Ok((0, Vec::new())));
    // Without the lock both make every issue.
    let (plan, shared, _, _) = run(false);
    assert_eq!(shared.issues.borrow().len(), 2 * drafts(&plan).len());
    assert_eq!(again(&plan, &shared).map_err(|s| s.exit), Err(6));
}

#[test]
fn conditional_held() {
    let plan = whole();
    let shared = imported(&plan);
    let issues = shared.issues.borrow();
    let held = issues.iter().filter(|i| i.status == "deferred");
    let held: BTreeSet<&str> = held.filter_map(|i| i.reference.as_deref()).collect();
    let conditional = plan.beads.iter().filter(|b| b.trigger.is_some());
    assert_eq!(held, conditional.map(|b| b.bead.as_str()).collect());
    let leaf = issues
        .iter()
        .find(|i| i.reference.as_deref() == Some("BD-040"));
    let leaf = leaf.expect("BD-040");
    assert!(leaf.labels.contains("conditional:leaf-closure-failed"));
    // What the tracker would offer: open, no container, and nothing to wait for.
    let free = |i: &&Issue| i.status == "open" && i.edges.iter().all(|(e, _)| *e != Edge::Blocks);
    let offered = issues
        .iter()
        .filter(free)
        .filter_map(|i| i.reference.as_deref());
    let offered: BTreeSet<&str> = offered.filter(|r| r.starts_with("BD-")).collect();
    assert_eq!(offered, plan.ready());
    drop(issues);
    // Once a trigger is decided, somebody opens the bead. An import does not close it again.
    by_hand(&shared, "BD-040", |i| i.status = "open".into());
    assert_eq!(again(&plan, &shared), Ok((0, Vec::new())));
}

#[test]
fn packages_hold_nothing_up() {
    let plan = small();
    for d in drafts(&plan) {
        for (edge, to) in &d.edges {
            let bead = |r: &str| r.starts_with("BD-");
            assert_eq!(
                *edge == Edge::Blocks,
                bead(&d.reference) && bead(to),
                "{} {to}",
                d.reference
            );
        }
    }
    let shared = imported(&plan);
    let parent = by_hand(&shared, "WP-M0-01", |_| {});
    by_hand(&shared, "BD-006", |i| {
        assert!(i.edges.contains(&(Edge::ParentChild, parent)))
    });
    let mut text = String::new();
    by_hand(&shared, "WP-M0-01", |i| text = i.description.clone());
    assert!(
        text.contains("It comes after: WP-WK0-01, WP-WK0-02."),
        "{text}"
    );
}

#[test]
fn last_child_edges_derived() {
    let plan = whole();
    let shared = imported(&plan);
    split(&shared, "BD-249", 4, None);
    let consumers = plan
        .beads
        .iter()
        .filter(|b| b.deps.iter().any(|d| d == "BD-249"));
    let consumers: Vec<&str> = consumers.map(|b| b.bead.as_str()).collect();
    assert!(consumers.contains(&"BD-259"));
    // A bead that a ruling added waits for the epic too, though no row of the plan says so.
    let epic = by_hand(&shared, "BD-249", |_| {});
    shared.issues.borrow_mut().push(Issue {
        id: "t-ruled".into(),
        reference: Some("RC-99".into()),
        status: "open".into(),
        edges: BTreeSet::from([(Edge::Blocks, epic)]),
        ..Issue::default()
    });
    assert_eq!(state(&plan, &shared).map_err(|s| s.exit), Err(8));
    assert_eq!(again(&plan, &shared), Ok((consumers.len() + 1, Vec::new())));
    for reference in consumers.iter().copied().chain(["RC-99"]) {
        assert!(waits(&shared, reference, "BD-249.4"), "{reference}");
    }
    assert!(!waits(&shared, "BD-249.2", "BD-249.4"));
    let whole = state(&plan, &shared).expect("everything is there");
    assert_eq!(again(&plan, &shared), Ok((0, Vec::new())));
    // One that got lost comes back once.
    let last = by_hand(&shared, "BD-249.4", |_| {});
    by_hand(&shared, "BD-259", |i| {
        assert!(i.edges.remove(&(Edge::Blocks, last)))
    });
    assert_eq!(again(&plan, &shared), Ok((1, Vec::new())));
    assert_eq!(state(&plan, &shared), Ok(whole));
}

#[test]
fn a_last_child_covers_the_others() {
    let plan = small();
    let shared = imported(&plan);
    split(&shared, "BD-005", 3, Some(2));
    let before = shared.issues.borrow().clone();
    let stop = again(&plan, &shared).expect_err("one child is forgotten");
    assert_eq!(stop.exit, 8);
    assert_eq!(*shared.issues.borrow(), before);
    // Through another child is enough.
    let second = by_hand(&shared, "BD-005.2", |_| {});
    by_hand(&shared, "BD-005.1", |i| {
        assert!(i.edges.insert((Edge::Blocks, second)))
    });
    assert_eq!(again(&plan, &shared), Ok((2, Vec::new())));
    assert!(waits(&shared, "BD-007", "BD-005.3") && waits(&shared, "BD-006", "BD-005.3"));
}

#[test]
fn what_people_wrote_stays() {
    let plan = small();
    let shared = imported(&plan);
    by_hand(&shared, "BD-003", |i| {
        i.description = "What the bead is for, at length.".into();
        i.acceptance = "- [ ] Three items instead of one.".into();
        i.labels.insert("urgent".into());
        i.labels.insert("log:study".into());
        i.edges.insert((Edge::Blocks, "t-0".into()));
    });
    by_hand(&shared, "BD-001", |i| {
        i.acceptance = i.acceptance.replace("- [ ] ", "- [x] ")
    });
    let before = shared.issues.borrow().clone();
    let drift = vec![
        ("beads/label", "BD-003".to_owned()),
        ("beads/beyond-the-plan", "BD-003".to_owned()),
    ];
    assert_eq!(again(&plan, &shared), Ok((0, drift)));
    assert_eq!(*shared.issues.borrow(), before);
}

#[test]
fn a_changed_row_reaches_its_issue() {
    let mut plan = small();
    let shared = imported(&plan);
    by_hand(&shared, "BD-003", |i| {
        i.description = "Somebody's own words.".into()
    });
    by_hand(&shared, "BD-001", |i| i.status = "closed".into());
    for b in &mut plan.beads[..3] {
        b.title += " II";
        b.priority = 3;
        b.acceptance = "Something else.".into();
    }
    plan.beads[2].deps.push("BD-002".into());
    // Two updates and one edge. The closed one is history.
    assert_eq!(
        again(&plan, &shared),
        Ok((3, vec![("beads/closed", "BD-001".to_owned())]))
    );
    by_hand(&shared, "BD-001", |i| {
        assert_eq!(i.title, "BD-001 Owner packet")
    });
    by_hand(&shared, "BD-002", |i| {
        assert_eq!(
            (i.title.as_str(), i.priority),
            ("BD-002 Pilot packet II", 3)
        );
        assert!(i.acceptance.contains("Something else.") && i.description.contains(CARD));
    });
    by_hand(&shared, "BD-003", |i| {
        assert_eq!(
            (i.title.as_str(), i.priority),
            ("BD-003 Workspace skeleton II", 3)
        );
        assert!(i.acceptance.contains("both hosts"));
        assert_eq!(i.description, "Somebody's own words.");
    });
    assert!(waits(&shared, "BD-003", "BD-002"));
}

#[test]
fn the_record_set_has_one_digest() {
    let first = small().digest();
    assert_eq!(small().digest(), first);
    for (old, new) in [
        ("It builds on both hosts.", "It builds on one host."),
        ("the sponsor's decision", "nobody's decision"),
        ("Plan sections: §58.", "Plan sections: §57."),
        (
            "| BD-002 | 1 | Pilot packet *(exempt: outreach)* | WP-WK0-01 |\n",
            "",
        ),
    ] {
        assert_ne!(read(&edited(old, new)).expect(new).digest(), first, "{new}");
    }
    // Words between the tables are no part of it.
    assert_eq!(
        read(&edited("declare a trigger.", "wait."))
            .expect("a plan")
            .digest(),
        first
    );
}

#[test]
fn a_plan_without_its_tables_is_refused() {
    for (old, new, line) in [
        ("### 72.6 Day-one", "### 72.8 Day-one", 0),
        ("## 73. What comes after", "### 72.6 What comes after", 54),
        (
            "| Bead | P | Title | WP |",
            "| Bead | P | Title | Package |",
            17,
        ),
    ] {
        let error = read(&edited(old, new)).expect_err(new);
        assert_eq!(error.line, line, "{error:?}");
    }
    // A row outside its package's table would be lost.
    let stray = "#### WP-M0-01 · Store and pilot (M0; Flange)\n";
    let row = "| BD-008 | 0 | Stray | — | It is read. | e2e |\n";
    refused(stray, &format!("{stray}{row}"));
}

#[cfg(feature = "vv")]
mod command {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::process::{Child, Command, Output, Stdio};
    use std::time::{Duration, Instant};

    fn work(name: &str) -> PathBuf {
        let folder = format!("bd_036_1-{}-{name}", std::process::id());
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(folder);
        std::fs::create_dir_all(folder.join(".beads")).expect("a folder");
        folder
    }

    fn beads_import(args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
        command
            .args(["beads", "import"])
            .args(args)
            .current_dir(repo());
        command.output().expect("xtask runs")
    }

    fn exit(out: &Output) -> i32 {
        out.status.code().expect("an exit code")
    }

    #[test]
    fn a_dry_run_counts_the_plan() {
        let out = beads_import(&["--dry-run"]);
        assert_eq!(exit(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
        let summary: Value = serde_json::from_slice(&out.stdout).expect("one line of JSON");
        let plan = whole();
        assert_eq!(summary["beads"], plan.beads.len());
        assert_eq!(summary["packages"], plan.packages.len());
        assert_eq!(summary["records"], plan.digest().to_string());
        // Where to write is never guessed.
        assert_eq!(exit(&beads_import(&[])), 2);
    }

    #[test]
    fn each_failure_has_its_exit_and_writes_nothing() {
        let folder = work("faults");
        let tracker = folder.to_str().expect("a path");
        for (name, text, code, says) in [
            ("form.md", edited("(M0; Flange)", "(M0)"), 2, "another form"),
            (
                "edge.md",
                edited("| BD-005, BD-003 |", "| BD-999 |"),
                8,
                "nothing was written",
            ),
        ] {
            let plan = folder.join(name);
            std::fs::write(&plan, text).expect("a plan");
            let plan = plan.to_str().expect("a path");
            let out = beads_import(&["--plan", plan, "--tracker", tracker]);
            let why = String::from_utf8_lossy(&out.stderr);
            assert_eq!(exit(&out), code, "{why}");
            assert!(why.contains(says), "{why}");
        }
        assert_eq!(
            exit(&beads_import(&["--plan", "no-such-plan.md", "--dry-run"])),
            5
        );
        assert!(!folder.join(".beads/import.lock").exists());
    }

    /// The lock lasts until the import ends. `br` is a script here that stands still until it may go on, and the variable that would send it to another
    /// tracker does not reach it.
    #[test]
    fn the_lock_lasts_as_long_as_the_import() {
        let folder = work("two");
        let bin = folder.join("bin");
        std::fs::create_dir_all(&bin).expect("a folder");
        let script = "#!/bin/sh\necho \"${BEADS_DIR-none}\" > inside.new\nmv inside.new inside\nn=0\n\
            while [ ! -e go ] && [ $n -lt 400 ]; do sleep 0.05; n=$((n + 1)); done\nexit 3\n";
        std::fs::write(bin.join("br"), script).expect("the script");
        let all = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(bin.join("br"), all).expect("it may run");
        let path = std::env::var("PATH").unwrap_or_default();
        let path = format!("{}:{path}", bin.display());
        let start = || -> Child {
            let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
            command.args(["beads", "import", "--tracker"]).arg(&folder);
            command
                .env("PATH", &path)
                .env("BEADS_DIR", "/another/tracker");
            command.current_dir(repo()).stdin(Stdio::null());
            command.stdout(Stdio::piped()).stderr(Stdio::piped());
            command.spawn().expect("xtask runs")
        };
        let end = |child: Child| {
            let out = child.wait_with_output().expect("it ends");
            let why = String::from_utf8_lossy(&out.stderr).into_owned();
            (exit(&out), why)
        };
        let first = start();
        let began = Instant::now();
        while !folder.join("inside").exists() {
            assert!(began.elapsed() < Duration::from_secs(60), "no br yet");
            std::thread::sleep(Duration::from_millis(20));
        }
        let holder = format!("another import is at work: process {} since", first.id());
        let (code, why) = end(start());
        assert!(code == 5 && why.contains(&holder), "{code}: {why}");
        std::fs::write(folder.join("go"), "").expect("go on");
        let (code, why) = end(first);
        assert!(code == 5 && why.contains("br list"), "{code}: {why}");
        let inside = std::fs::read_to_string(folder.join("inside")).expect("what br had");
        assert_eq!(inside, "none\n");
    }

    #[test]
    fn a_tracker_that_points_elsewhere_is_refused() {
        let folder = work("redirect");
        std::fs::write(folder.join(".beads/redirect"), "../another").expect("a redirect");
        let out = beads_import(&["--tracker", folder.to_str().expect("a path")]);
        let why = String::from_utf8_lossy(&out.stderr);
        assert!(exit(&out) == 5 && why.contains("redirect"), "{why}");
    }

    #[test]
    fn a_second_import_names_the_first() {
        let folder = work("lock");
        let mut lock = File::create(folder.join(".beads/import.lock")).expect("the lock");
        lock.lock().expect("nobody has it");
        write!(lock, "process 1 since 2026-12-31T00:00:00Z").expect("who has it");
        let out = beads_import(&["--tracker", folder.to_str().expect("a path")]);
        let why = String::from_utf8_lossy(&out.stderr);
        assert_eq!(exit(&out), 5, "{why}");
        assert!(
            why.contains("process 1 since 2026-12-31T00:00:00Z"),
            "{why}"
        );
    }
}
