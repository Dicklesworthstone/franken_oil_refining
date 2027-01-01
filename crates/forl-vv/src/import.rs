//! The plan's beads as issues of a tracker (BD-036.1; plan §72.4).
//!
//! [`import`] makes one issue for each record of a [`Plan`] and then adds the edges that are missing. An issue is found by its external
//! reference, `BD-nnn`, so a second import changes nothing, and one that broke off goes on where it stopped. The tracker is behind the
//! trait [`Tracker`]: this module starts no process.
//!
//! What stands in the tracker beyond the plan stays there and is reported. A closed issue is never written to. The description and the
//! acceptance are only replaced while the issue still has the card that an import wrote. The title and the priority are the plan's, and each
//! one that is replaced is named with what it was.
//!
//! The tracker is read once, under its lock. A create of a reference that somebody made since, without the lock, has to fail: in `br` a
//! reference stands once, and that import ends with exit 5.

use crate::Fault;
use crate::plan::{BeadRecord, PackageRecord, Plan};
use forl_types::{Digest32, DigestEncoder};
use std::collections::{BTreeMap, BTreeSet};

/// Every description that an import writes ends with this line. One that somebody wrote does not have it.
pub const CARD: &str =
    "_Card of `xtask beads import`: a description that somebody writes replaces it._";

/// The labels that come from the plan. Others are nobody's business here.
const OWNED: [&str; 8] = [
    "phase:",
    "wp:",
    "crate:",
    "exempt:",
    "conditional:",
    "gate:",
    "kill:",
    "log:",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Edge {
    /// The issue waits for the other one.
    Blocks,
    /// The issue is a part of the other one.
    ParentChild,
}

impl Edge {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Blocks => "blocks",
            Self::ParentChild => "parent-child",
        }
    }
}

/// An issue as the tracker has it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Issue {
    pub id: String,
    /// The external reference. Not every issue has one.
    pub reference: Option<String>,
    pub title: String,
    pub priority: u8,
    pub status: String,
    pub labels: BTreeSet<String>,
    pub description: String,
    pub acceptance: String,
    /// To issues by their id.
    pub edges: BTreeSet<(Edge, String)>,
}

/// An issue as the plan wants it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub reference: String,
    /// `epic` or `task`.
    pub kind: &'static str,
    pub title: String,
    pub priority: u8,
    pub labels: BTreeSet<String>,
    pub description: String,
    pub acceptance: String,
    /// It waits for its trigger, so it is made as a deferred issue.
    pub held: bool,
    /// To references.
    pub edges: BTreeSet<(Edge, String)>,
    /// The program, a phase or a work package. It is made once and then left alone.
    pub container: bool,
}

/// What an issue lacks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub title: Option<String>,
    pub priority: Option<u8>,
    pub labels: BTreeSet<String>,
    /// A new description and a new acceptance.
    pub card: Option<(String, String)>,
    /// The plan has made it conditional since, so it is deferred.
    pub hold: bool,
}

/// Where the issues are. Every error ends the import.
pub trait Tracker {
    /// Keeps every other import out until this value is dropped. The error says who is in.
    fn hold(&mut self) -> Result<(), String>;
    fn issues(&mut self) -> Result<Vec<Issue>, String>;
    /// Makes the issue with its edges, which go to ids, and returns its id.
    fn create(&mut self, new: &Draft, edges: &BTreeSet<(Edge, String)>) -> Result<String, String>;
    fn update(&mut self, issue: &Issue, change: &Change) -> Result<(), String>;
    fn connect(&mut self, id: &str, edge: Edge, to: &str) -> Result<(), String>;
}

/// Why an import ended early, with the exit that §60.9 has for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub exit: i32,
    pub what: String,
}

fn stop<T>(exit: i32, what: impl Into<String>) -> Result<T, Stop> {
    let what = what.into();
    Err(Stop { exit, what })
}

/// The tracker or its command did not do what it was told.
fn broken(what: String) -> Stop {
    Stop { exit: 5, what }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub created: usize,
    pub updated: usize,
    pub connected: usize,
    /// Titles and priorities that were others before.
    pub replaced: Vec<Fault>,
    /// What the tracker has beyond the plan, and what was not written to a closed issue.
    pub drift: Vec<Fault>,
}

/// The issues for the program, its phases, its packages and its beads. Each comes after everything that its edges go to.
pub fn drafts(plan: &Plan) -> Vec<Draft> {
    let container = |reference: &str, title: String, text: String, parent: Option<String>| Draft {
        reference: reference.to_owned(),
        kind: "epic",
        title,
        priority: 0,
        labels: BTreeSet::new(),
        description: format!("{text}\n\n{CARD}\n"),
        acceptance: "- [ ] Every issue below it is closed with evidence.".into(),
        held: false,
        edges: parent.into_iter().map(|p| (Edge::ParentChild, p)).collect(),
        container: true,
    };
    let program = "PLAN-FORL";
    let mut out = vec![container(
        program,
        "FrankenOilRefining".into(),
        "The program: every phase of the plan.".into(),
        None,
    )];
    let mut phases = BTreeSet::new();
    for p in &plan.packages {
        let phase = format!("PHASE-{}", p.phase.as_str());
        if phases.insert(phase.clone()) {
            let title = format!("Phase {}", p.phase.as_str());
            let mut new = container(&phase, title.clone(), title, Some(program.into()));
            new.labels.insert(format!("phase:{}", p.phase.as_str()));
            out.push(new);
        }
    }
    let packages: BTreeMap<&str, &PackageRecord> = plan
        .packages
        .iter()
        .map(|p| (p.package.as_str(), p))
        .collect();
    for p in &plan.packages {
        let after = if p.after.is_empty() {
            "none".into()
        } else {
            p.after.join(", ")
        };
        let text = format!(
            "{} · {} ({}; {}).\n\nOwner crates: {}. Gates: {}. Plan sections: {}.\nIt comes after: {after}. That describes the beads' edges and \
             holds nothing up.",
            p.package,
            p.name,
            p.phase.as_str(),
            p.codenames.join(", "),
            p.owners,
            p.gates,
            p.sections
        );
        let title = format!("{} {}", p.package, p.name);
        let parent = format!("PHASE-{}", p.phase.as_str());
        let mut new = container(&p.package, title, text, Some(parent));
        new.labels = package_labels(p);
        out.push(new);
    }
    let of = |b: &BeadRecord| packages.get(b.package.as_str()).map(|p| bead(b, p));
    out.extend(plan.beads.iter().filter_map(of));
    out
}

fn package_labels(p: &PackageRecord) -> BTreeSet<String> {
    let crates = p.crates.iter().map(|c| format!("crate:{c}"));
    let place = [
        format!("phase:{}", p.phase.as_str()),
        format!("wp:{}", p.package),
    ];
    crates.chain(place).collect()
}

fn bead(b: &BeadRecord, p: &PackageRecord) -> Draft {
    let mut labels = package_labels(p);
    let mut label = |kind: &str, values: &[String]| {
        labels.extend(values.iter().map(|v| format!("{kind}:{v}")));
    };
    label("gate", &b.gates);
    label("kill", &b.kills);
    label("log", &b.logs);
    label("exempt", b.exempt.as_slice());
    let mut waits: BTreeSet<&String> = b.deps.iter().collect();
    let mut card = format!(
        "# {} · {}\n\nPhase {}, {} ({}). Owner crates: {}. Plan sections: {}.\n",
        b.bead,
        b.title,
        b.phase.as_str(),
        p.package,
        p.name,
        p.owners,
        p.sections
    );
    if let Some(t) = &b.trigger {
        label("conditional", std::slice::from_ref(&t.trigger));
        waits.extend(&t.producers);
        card += &format!(
            "\nHeld until `{}` is decided, by {}: {}. Until then: {}.\n",
            t.trigger,
            t.producers.join(", "),
            t.decided_by,
            t.until_decided
        );
    }
    let mut acceptance = format!("- [ ] {}", b.acceptance);
    for (verb, names) in [("Produces", &b.gates), ("Decides", &b.kills)] {
        for name in names {
            acceptance += &format!("\n- [ ] {verb} {name}.");
        }
    }
    let waits = waits.into_iter().map(|dep| (Edge::Blocks, dep.clone()));
    Draft {
        reference: b.bead.clone(),
        kind: if b.is_epic() { "epic" } else { "task" },
        title: format!("{} {}", b.bead, b.title),
        priority: b.priority,
        labels,
        description: format!("{card}\n{CARD}\n"),
        acceptance,
        held: b.trigger.is_some(),
        edges: waits
            .chain([(Edge::ParentChild, b.package.clone())])
            .collect(),
        container: false,
    }
}

/// The issues by their reference. Two with the same one are never chosen between.
fn by_reference(issues: &[Issue]) -> Result<BTreeMap<String, String>, Stop> {
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    for issue in issues {
        let Some(reference) = &issue.reference else {
            continue;
        };
        if let Some(other) = ids.insert(reference.clone(), issue.id.clone()) {
            let what = format!(
                "{reference} is the reference of {other} and of {}",
                issue.id
            );
            return stop(6, what);
        }
    }
    Ok(ids)
}

/// An epic that was split: its children, and the last of them, which has the epic's acceptance (§72.2 rule 7).
struct Split {
    last: String,
    children: BTreeSet<String>,
}

/// The split epics by the id of the epic. The children of `BD-nnn` are `BD-nnn.1` and so on.
fn splits(plan: &Plan, ids: &BTreeMap<String, String>) -> BTreeMap<String, Split> {
    // Another bead may have parts too. They stand side by side, and it keeps its own acceptance.
    let epics = plan.beads.iter().filter(|b| b.is_epic());
    let epics: BTreeSet<&str> = epics.map(|b| b.bead.as_str()).collect();
    let mut parts: BTreeMap<&str, BTreeMap<u32, &String>> = BTreeMap::new();
    for (reference, id) in ids {
        let parts_of = reference.split_once('.');
        let Some((epic, part)) = parts_of.filter(|(epic, _)| epics.contains(epic)) else {
            continue;
        };
        if let Some((epic, part)) = ids.get(epic).zip(part.parse().ok()) {
            parts.entry(epic).or_default().insert(part, id);
        }
    }
    let split = |(epic, parts): (&str, BTreeMap<u32, &String>)| {
        let last = (*parts.last_key_value()?.1).clone();
        let children = parts.into_values().cloned().collect();
        Some((epic.to_owned(), Split { last, children }))
    };
    parts.into_iter().filter_map(split).collect()
}

type Edges = BTreeMap<String, BTreeSet<(Edge, String)>>;

/// Every issue that this one waits for, directly or through others.
fn ahead(edges: &Edges, id: &str) -> BTreeSet<String> {
    let (mut found, mut open) = (BTreeSet::new(), vec![id.to_owned()]);
    while let Some(id) = open.pop() {
        for (edge, to) in edges.get(&id).into_iter().flatten() {
            if *edge == Edge::Blocks && found.insert(to.clone()) {
                open.push(to.clone());
            }
        }
    }
    found
}

/// Whoever waits for a split epic waits for its last child, so that one has to wait for every other child.
fn cover(splits: &BTreeMap<String, Split>, edges: &Edges) -> Result<(), Stop> {
    for split in splits.values() {
        let ahead = ahead(edges, &split.last);
        let missed = |child: &&String| **child != split.last && !ahead.contains(*child);
        if let Some(child) = split.children.iter().find(missed) {
            let what = format!(
                "{} is a last child and does not wait for {child}",
                split.last
            );
            return stop(8, what);
        }
    }
    Ok(())
}

/// What the issue lacks of its draft.
fn change(new: &Draft, issue: &Issue) -> Change {
    let mut change = Change::default();
    if new.container {
        return change;
    }
    change.title = (new.title != issue.title).then(|| new.title.clone());
    change.priority = (new.priority != issue.priority).then_some(new.priority);
    change.labels = new.labels.difference(&issue.labels).cloned().collect();
    // Once it had the label, whoever opened it knew what was decided.
    let conditional = issue.labels.iter().any(|l| l.starts_with("conditional:"));
    change.hold = new.held && issue.status == "open" && !conditional;
    // Somebody may have ticked an item.
    let same = new.description == issue.description
        && new.acceptance == issue.acceptance.replace("- [x] ", "- [ ] ");
    if issue.description.contains(CARD) && !same {
        change.card = Some((new.description.clone(), new.acceptance.clone()));
    }
    change
}

/// The edges of a draft, to ids.
fn wanted(new: &Draft, ids: &BTreeMap<String, String>) -> Result<BTreeSet<(Edge, String)>, Stop> {
    let to = |(edge, reference): &(Edge, String)| match ids.get(reference) {
        Some(id) => Ok((*edge, id.clone())),
        None => stop(
            8,
            format!(
                "{} waits for {reference}, which has no issue",
                new.reference
            ),
        ),
    };
    new.edges.iter().map(to).collect()
}

/// Makes the tracker have what the plan has. The caller has asked [`Plan::check`] first.
pub fn import(plan: &Plan, tracker: &mut impl Tracker) -> Result<Report, Stop> {
    tracker.hold().map_err(broken)?;
    let issues = tracker.issues().map_err(broken)?;
    let mut ids = by_reference(&issues)?;
    let splits = splits(plan, &ids);
    let mut edges: Edges = issues
        .iter()
        .map(|i| (i.id.clone(), i.edges.clone()))
        .collect();
    cover(&splits, &edges)?;
    let issues: BTreeMap<&str, &Issue> = issues.iter().map(|i| (i.id.as_str(), i)).collect();
    let closed = |id: &str| issues.get(id).is_some_and(|i| i.status == "closed");
    let mut report = Report::default();

    // The first pass: an issue for each draft. A new one has its edges from the start, so nobody is offered work whose producers are missing.
    let drafts = drafts(plan);
    let mut plans: Edges = BTreeMap::new();
    for new in &drafts {
        let wanted = wanted(new, &ids)?;
        let id = match ids
            .get(&new.reference)
            .and_then(|id| issues.get(id.as_str()))
        {
            Some(issue) => {
                let change = change(new, issue);
                if change != Change::default() {
                    if closed(&issue.id) {
                        let what = "it is closed, and the plan's row has changed since";
                        report
                            .drift
                            .push(Fault::new("beads/closed", &new.reference, what));
                    } else {
                        tracker.update(issue, &change).map_err(broken)?;
                        report.updated += 1;
                        let title = change
                            .title
                            .map(|_| format!("its title was {:?}", issue.title));
                        let priority = change
                            .priority
                            .map(|_| format!("its priority was {}", issue.priority));
                        for what in title.into_iter().chain(priority) {
                            report.replaced.push(Fault::new(
                                "beads/replaced",
                                &new.reference,
                                what,
                            ));
                        }
                    }
                }
                let ours = |label: &&String| OWNED.iter().any(|o| label.starts_with(o));
                for label in issue.labels.difference(&new.labels).filter(ours) {
                    if !new.container {
                        let what = format!("the plan does not give it the label {label}");
                        report
                            .drift
                            .push(Fault::new("beads/label", &new.reference, what));
                    }
                }
                issue.id.clone()
            }
            None => {
                let id = tracker.create(new, &wanted).map_err(broken)?;
                if id.is_empty() || edges.contains_key(&id) {
                    let what = format!("{} was made with the id {id:?}", new.reference);
                    return stop(5, what);
                }
                report.created += 1;
                edges.insert(id.clone(), wanted.clone());
                ids.insert(new.reference.clone(), id.clone());
                id
            }
        };
        plans.insert(id, wanted);
    }

    // The second pass: the edges that are missing. A closed issue and its edges are history.
    let references: BTreeMap<&str, &str> = ids
        .iter()
        .map(|(r, id)| (id.as_str(), r.as_str()))
        .collect();
    let name = |id: &str| references.get(id).copied().unwrap_or(id).to_owned();
    for (id, present) in &edges {
        let plans = plans.get(id);
        let mut wanted = plans.cloned().unwrap_or_default();
        let waits = wanted
            .union(present)
            .filter(|(edge, _)| *edge == Edge::Blocks);
        let last = waits.filter_map(|(_, to)| splits.get(to));
        let last = last.filter(|split| !split.children.contains(id));
        let last: Vec<String> = last.map(|split| split.last.clone()).collect();
        wanted.extend(last.into_iter().map(|last| (Edge::Blocks, last)));
        for (edge, to) in wanted.difference(present) {
            if closed(id) {
                let what = format!("it is closed without its edge to {}", name(to));
                report
                    .drift
                    .push(Fault::new("beads/closed", &name(id), what));
            } else {
                tracker.connect(id, *edge, to).map_err(broken)?;
                report.connected += 1;
            }
        }
        // Edges that rulings added stand in the tracker only (§72.2), so they are named and left alone.
        if plans.is_some() {
            for (_, to) in present
                .difference(&wanted)
                .filter(|(edge, _)| *edge == Edge::Blocks)
            {
                let what = format!(
                    "it waits for {}, which the plan's row does not say",
                    name(to)
                );
                report
                    .drift
                    .push(Fault::new("beads/beyond-the-plan", &name(id), what));
            }
        }
    }
    Ok(report)
}

/// What is in the tracker after an import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub issues: usize,
    pub edges: usize,
    /// Of every reference with its id.
    pub ids: Digest32,
    /// Of every edge between two references.
    pub edge_set: Digest32,
}

/// Reads the tracker again: every draft has one issue and all its edges, and every issue that waits for a split epic waits for its last child.
/// Anything else is exit 8. Only closed issues may lack an edge.
pub fn verify(plan: &Plan, tracker: &mut impl Tracker) -> Result<State, Stop> {
    let issues = tracker.issues().map_err(broken)?;
    let ids = by_reference(&issues)?;
    let edges: Edges = issues
        .iter()
        .map(|i| (i.id.clone(), i.edges.clone()))
        .collect();
    let splits = splits(plan, &ids);
    cover(&splits, &edges)?;
    let open: BTreeSet<&str> = issues
        .iter()
        .filter(|i| i.status != "closed")
        .map(|i| i.id.as_str())
        .collect();
    for new in &drafts(plan) {
        let Some(id) = ids.get(&new.reference) else {
            return stop(8, format!("{} has no issue", new.reference));
        };
        let wanted = wanted(new, &ids)?;
        let lost = wanted.iter().find(|edge| !edges[id].contains(*edge));
        if let Some((_, to)) = lost.filter(|_| open.contains(id.as_str())) {
            return stop(8, format!("{} lacks its edge to {to}", new.reference));
        }
    }
    let mut map = DigestEncoder::new("forl.bead-ids.v1");
    for (reference, id) in &ids {
        map.field(reference.as_bytes());
        map.field(id.as_bytes());
    }
    let names: BTreeMap<&String, &String> = ids.iter().map(|(r, id)| (id, r)).collect();
    let mut pairs = BTreeSet::new();
    for (from, to) in &edges {
        for (edge, to) in to {
            if let Some(split) = splits.get(to).filter(|_| *edge == Edge::Blocks) {
                let last = (Edge::Blocks, split.last.clone());
                let whole = split.children.contains(from) || edges[from].contains(&last);
                if !whole && open.contains(from.as_str()) {
                    let what = format!("{from} waits for {to} and not for its last child");
                    return stop(8, what);
                }
            }
            if let Some((from, to)) = names.get(from).zip(names.get(to)) {
                pairs.insert((*from, *edge, *to));
            }
        }
    }
    let mut set = DigestEncoder::new("forl.bead-edges.v1");
    for (from, edge, to) in &pairs {
        for text in [from.as_str(), edge.as_str(), to.as_str()] {
            set.field(text.as_bytes());
        }
    }
    Ok(State {
        issues: ids.len(),
        edges: pairs.len(),
        ids: map.digest(),
        edge_set: set.digest(),
    })
}
