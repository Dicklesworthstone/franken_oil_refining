//! The plan's beads as records (BD-036.1; plan §72.2, §72.6, §72.7).
//!
//! §72.7 has a heading, a paragraph and a table for each work package. §72.2 rule 6 has a table of triggers, and §72.6 the beads that are ready
//! on day one. [`read`] takes the plan's text apart. A line that is not what its section promises is an error with its number: nothing
//! stands in for a field that is missing. [`Plan::check`] then holds the records against each other. An import that fails in one of the two
//! has written nothing.

use crate::Fault;
use forl_registry::schemas::{GatePhase, is_arm, is_gate_key};
use forl_types::{Digest32, DigestEncoder};
use std::collections::{BTreeMap, BTreeSet};

const BEADS: &str = "| Bead | P | Title | Depends on | Acceptance (test) | Log |";
const TRIGGERS: &str = "| Bead | Trigger | Trigger producer | Decided by | Until decided |";
const DAY_ONE: &str = "| Bead | P | Title | WP |";

/// What the plan's text has wrong, and in which line. Line 0 is no line in particular.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanError {
    pub line: usize,
    pub what: String,
}

type R<T> = Result<T, PlanError>;

fn fail<T>(line: usize, what: impl Into<String>) -> R<T> {
    let what = what.into();
    Err(PlanError { line, what })
}

/// What holds a conditional bead (§72.2 rule 6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trigger {
    pub trigger: String,
    pub producers: Vec<String>,
    pub decided_by: String,
    pub until_decided: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeadRecord {
    pub bead: String,
    /// Without the marks for exempt and conditional beads.
    pub title: String,
    pub priority: u8,
    pub phase: GatePhase,
    pub package: String,
    /// None is written as a dash, and is an empty list here.
    pub deps: Vec<String>,
    /// Without the sentences that name the gates and the kills.
    pub acceptance: String,
    /// Each a gate's key, or `KEY:arm`.
    pub gates: Vec<String>,
    pub kills: Vec<String>,
    pub logs: Vec<String>,
    pub exempt: Option<String>,
    pub trigger: Option<Trigger>,
    /// Of its row as the plan has it.
    pub row: Digest32,
}

impl BeadRecord {
    /// Whether it is split before work starts (§72.2 rule 7).
    pub fn is_epic(&self) -> bool {
        self.title.starts_with("EPIC")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageRecord {
    pub package: String,
    pub name: String,
    pub phase: GatePhase,
    pub codenames: Vec<String>,
    /// The paragraph's words. Some owners are no crates.
    pub owners: String,
    pub crates: BTreeSet<String>,
    pub gates: String,
    /// Which packages come before it. This describes the beads' edges and is none itself (FE-41).
    pub after: Vec<String>,
    pub sections: String,
    /// Of its heading and its paragraph.
    pub row: Digest32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub packages: Vec<PackageRecord>,
    /// In the plan's order.
    pub beads: Vec<BeadRecord>,
    /// §72.6.
    pub day_one: Vec<String>,
}

fn is_bead(text: &str) -> bool {
    let number = text.strip_prefix("BD-").unwrap_or_default();
    number.len() == 3 && number.bytes().all(|b| b.is_ascii_digit())
}

/// A list of beads, or the dash that stands for none.
fn beads(line: usize, cell: &str) -> R<Vec<String>> {
    if cell == "—" {
        return Ok(Vec::new());
    }
    let beads: Vec<String> = cell.split(", ").map(str::to_owned).collect();
    match beads.iter().find(|b| !is_bead(b)) {
        Some(other) => fail(line, format!("{other:?} is no bead")),
        None => Ok(beads),
    }
}

fn phase(line: usize, text: &str) -> R<GatePhase> {
    GatePhase::parse(text).map_or_else(|| fail(line, format!("{text:?} is no phase")), Ok)
}

/// The lines of a section with their numbers.
fn section<'a>(plan: &[&'a str], number: &str) -> R<Vec<(usize, &'a str)>> {
    let heading = format!("### {number} ");
    let mut found = (0..plan.len()).filter(|&at| plan[at].starts_with(&heading));
    let Some(at) = found.next() else {
        return fail(0, format!("the plan has no section {number}"));
    };
    if let Some(again) = found.next() {
        return fail(again + 1, format!("section {number} is there twice"));
    }
    let above = |line: &str| ["# ", "## ", "### "].iter().any(|h| line.starts_with(h));
    let lines = (at + 1..plan.len()).map(|n| (n + 1, plan[n]));
    Ok(lines.take_while(|(_, line)| !above(line)).collect())
}

/// The rows of the one table in these lines, each with as many cells as its header.
fn table<'a>(lines: &[(usize, &'a str)], header: &str) -> R<Vec<(usize, &'a str, Vec<String>)>> {
    let first = lines.first().map_or(0, |(line, _)| *line);
    let mut table = lines.iter().filter(|(_, line)| line.starts_with('|'));
    let columns = header.matches('|').count() - 1;
    let ruled = |line: &str| line == format!("|{}", "---|".repeat(columns));
    let begins = table.next().is_some_and(|(_, line)| *line == header);
    if !begins || !table.next().is_some_and(|(_, line)| ruled(line)) {
        return fail(first, format!("the table does not begin with {header:?}"));
    }
    let row = |&(at, line): &(usize, &'a str)| Ok((at, line, cells(at, line, columns)?));
    table.map(row).collect()
}

/// A bar ends a cell unless a backslash stands before it. A row with an empty cell has lost something.
fn cells(at: usize, line: &str, columns: usize) -> R<Vec<String>> {
    let mut cells = vec![String::new()];
    let mut rest = line.chars().peekable();
    while let Some(c) = rest.next() {
        let escaped = c == '\\' && rest.peek() == Some(&'|');
        match (c, cells.last_mut()) {
            ('|', _) => cells.push(String::new()),
            (_, Some(cell)) if escaped => cell.extend(rest.next()),
            (_, Some(cell)) => cell.push(c),
            (_, None) => {}
        }
    }
    // Nothing stands before the first bar and behind the last one.
    let cells: Vec<String> = cells.iter().map(|c| c.trim().to_owned()).collect();
    match cells.as_slice() {
        [before, inner @ .., behind] if before.is_empty() && behind.is_empty() => {
            if inner.len() != columns {
                return fail(at, format!("{} cells, not {columns}", inner.len()));
            }
            match inner.iter().position(String::is_empty) {
                Some(empty) => fail(at, format!("cell {} is empty", empty + 1)),
                None => Ok(inner.to_vec()),
            }
        }
        _ => fail(at, "the row does not begin and end with a bar"),
    }
}

/// `Title *(exempt: outreach; conditional: pilot-signed)*`: the title and what each mark says.
fn marks(line: usize, cell: &str) -> R<(String, Option<String>, Option<String>)> {
    let Some((title, marks)) = cell.strip_suffix(")*").and_then(|c| c.rsplit_once(" *(")) else {
        return Ok((cell.to_owned(), None, None));
    };
    let (mut exempt, mut conditional) = (None, None);
    for mark in marks.split("; ") {
        let (kind, value) = mark.split_once(": ").unwrap_or((mark, ""));
        let place = match kind {
            "exempt" => &mut exempt,
            "conditional" => &mut conditional,
            _ => return fail(line, format!("{mark:?} is no mark of a title")),
        };
        if value.is_empty() || place.replace(value.to_owned()).is_some() {
            return fail(
                line,
                format!("the mark {kind} is twice there or says nothing"),
            );
        }
    }
    Ok((title.to_owned(), exempt, conditional))
}

/// The acceptance, its gates and its kills. The generator writes the last two behind the acceptance (§72.2 rule 2), and a review may have put more
/// words behind those.
fn acceptance(line: usize, cell: &str) -> R<(String, Vec<String>, Vec<String>)> {
    let (mut text, mut kills, mut gates) = (cell, Vec::new(), Vec::new());
    let decides = |text: &str| text.strip_suffix(" (§67.2 trigger).")?.rfind(" Decides ");
    while let Some(at) = decides(text) {
        let kill = &text[at + " Decides ".len()..text.len() - " (§67.2 trigger).".len()];
        if !kill.starts_with("KILL-") || !is_gate_key(kill) {
            return fail(line, format!("{kill:?} is no kill"));
        }
        kills.insert(0, kill.to_owned());
        text = &text[..at];
    }
    let produces = text
        .rsplit_once(" Produces ")
        .and_then(|(before, rest)| Some((before, rest.split_once(" predicate).")?)));
    let Some((before, (list, after))) = produces else {
        return Ok((text.to_owned(), gates, kills));
    };
    for item in list.split(" predicate), ") {
        let name = item.split_once(" (§").map_or(item, |(name, _)| name);
        let (gate, arm) = name
            .split_once(':')
            .map_or((name, None), |(g, a)| (g, Some(a)));
        if name == item || !is_gate_key(gate) || !arm.is_none_or(is_arm) {
            return fail(line, format!("{item:?} is no gate with its section"));
        }
        gates.push(name.to_owned());
    }
    Ok((format!("{before}{after}"), gates, kills))
}

/// `#### WP-M0-01 · Name (M0; Codename, Codename)` and the paragraph below it.
fn package(line: usize, heading: &str, paragraph: &str) -> R<PackageRecord> {
    let parts = || {
        let (id, rest) = heading.split_once(" · ")?;
        let (name, rest) = rest.strip_suffix(')')?.rsplit_once(" (")?;
        let (when, codenames) = rest.split_once("; ")?;
        let rest = paragraph.strip_prefix("Owner crates: ")?;
        let (owners, rest) = rest.split_once(". Gates: ")?;
        let (gates, rest) = rest.split_once(" Prerequisite WPs: ")?;
        let (after, sections) = rest.strip_suffix('.')?.split_once(". Plan sections: ")?;
        Some((id, name, when, codenames, owners, gates, after, sections))
    };
    let Some((id, name, when, codenames, owners, gates, after, sections)) = parts() else {
        return fail(
            line,
            "the package's heading or its paragraph has another form",
        );
    };
    let is_package = |text: &str| text.starts_with("WP-") && is_gate_key(text);
    let after: Vec<String> = match after {
        "none" => Vec::new(),
        list => list.split(", ").map(str::to_owned).collect(),
    };
    if let Some(other) = after
        .iter()
        .map(String::as_str)
        .chain([id])
        .find(|p| !is_package(p))
    {
        return fail(line, format!("{other:?} is no work package"));
    }
    let words = owners.split(|c: char| !c.is_ascii_alphanumeric() && c != '-');
    let crates = words.filter(|w| *w == "xtask" || w.starts_with("forl-"));
    Ok(PackageRecord {
        package: id.to_owned(),
        name: name.to_owned(),
        phase: phase(line, when)?,
        codenames: codenames.split(", ").map(str::to_owned).collect(),
        crates: crates.map(str::to_owned).collect(),
        owners: owners.to_owned(),
        gates: gates.trim_end_matches('.').to_owned(),
        after,
        sections: sections.to_owned(),
        row: Digest32::of_content(format!("{heading}\n{paragraph}").as_bytes()),
    })
}

/// The table of §72.2 rule 6, by bead.
fn triggers(plan: &[&str]) -> R<BTreeMap<String, (usize, Trigger)>> {
    let mut all = BTreeMap::new();
    for (line, _, cells) in table(&section(plan, "72.2")?, TRIGGERS)? {
        let Ok([bead, trigger, producers, decided_by, until_decided]) =
            <[String; 5]>::try_from(cells)
        else {
            return fail(line, "five cells");
        };
        let new = Trigger {
            trigger: trigger.trim_matches('`').to_owned(),
            producers: beads(line, &producers)?,
            decided_by,
            until_decided,
        };
        if !is_bead(&bead) || new.producers.is_empty() {
            return fail(line, "the row names no bead, or nobody who decides");
        }
        if all.insert(bead.clone(), (line, new)).is_some() {
            return fail(line, format!("{bead} has a trigger already"));
        }
    }
    Ok(all)
}

/// Takes the plan's text apart.
pub fn read(text: &str) -> R<Plan> {
    let plan: Vec<&str> = text.lines().collect();
    let mut triggers = triggers(&plan)?;
    let mut day_one = Vec::new();
    for (line, _, cells) in table(&section(&plan, "72.6")?, DAY_ONE)? {
        day_one.extend(beads(line, &cells[0])?);
    }
    let lines = section(&plan, "72.7")?;
    let starts: Vec<usize> = (0..lines.len())
        .filter(|&at| lines[at].1.starts_with("#### "))
        .collect();
    let mut out = Plan {
        packages: Vec::new(),
        beads: Vec::new(),
        day_one,
    };
    if let Some((line, _)) = lines[..starts.first().copied().unwrap_or(lines.len())]
        .iter()
        .find(|(_, text)| text.starts_with('|'))
    {
        return fail(*line, "a table before the first work package");
    }
    for (n, &start) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(lines.len());
        let (line, heading) = lines[start];
        let body = &lines[start + 1..end];
        let paragraph = body.iter().map(|(_, text)| *text);
        let paragraph = paragraph.take_while(|text| !text.starts_with('|'));
        let paragraph: Vec<&str> = paragraph.filter(|text| !text.is_empty()).collect();
        let package = package(
            line,
            heading.trim_start_matches("#### "),
            &paragraph.join(" "),
        )?;
        for (line, row, cells) in table(body, BEADS)? {
            let Ok([bead, priority, title, deps, accepts, logs]) = <[String; 6]>::try_from(cells)
            else {
                return fail(line, "six cells");
            };
            let priority: u8 = match priority.parse() {
                Ok(p @ 0..=4) => p,
                _ => return fail(line, format!("{priority:?} is no priority")),
            };
            if !is_bead(&bead) {
                return fail(line, format!("{bead:?} is no bead"));
            }
            let (title, exempt, conditional) = marks(line, &title)?;
            let (acceptance, gates, kills) = acceptance(line, &accepts)?;
            let trigger = triggers.remove(&bead).map(|(_, trigger)| trigger);
            if conditional.as_deref() != trigger.as_ref().map(|t| t.trigger.as_str()) {
                let what = format!("{bead}'s mark and §72.2 rule 6 name different triggers");
                return fail(line, what);
            }
            out.beads.push(BeadRecord {
                bead,
                title,
                priority,
                phase: package.phase,
                package: package.package.clone(),
                deps: beads(line, &deps)?,
                acceptance,
                gates,
                kills,
                logs: logs.split_whitespace().map(str::to_owned).collect(),
                exempt,
                trigger,
                row: Digest32::of_content(row.as_bytes()),
            });
        }
        out.packages.push(package);
    }
    match triggers.into_iter().next() {
        Some((bead, (line, _))) => fail(line, format!("§72.7 has no {bead}")),
        None => Ok(out),
    }
}

impl Plan {
    /// The beads that wait for nothing and that no trigger holds.
    pub fn ready(&self) -> BTreeSet<&str> {
        let free = |b: &&BeadRecord| b.deps.is_empty() && b.trigger.is_none();
        self.beads
            .iter()
            .filter(free)
            .map(|b| b.bead.as_str())
            .collect()
    }

    /// Everything that the records have wrong about each other. An import writes nothing while there is anything.
    pub fn check(&self) -> Vec<Fault> {
        let mut out = Vec::new();
        let mut seen: BTreeMap<&str, GatePhase> = BTreeMap::new();
        let all: BTreeSet<&str> = self.beads.iter().map(|b| b.bead.as_str()).collect();
        let packages: BTreeSet<&str> = self.packages.iter().map(|p| p.package.as_str()).collect();
        if packages.len() != self.packages.len() {
            out.push(Fault::new(
                "beads/twice",
                "§72.7",
                "a package is twice there",
            ));
        }
        for p in &self.packages {
            for other in p.after.iter().filter(|o| !packages.contains(o.as_str())) {
                let what = format!("it comes after {other}, which is not there");
                out.push(Fault::new("beads/unknown-package", &p.package, what));
            }
        }
        for b in &self.beads {
            let producers = b.trigger.iter().flat_map(|t| &t.producers);
            for dep in b.deps.iter().chain(producers) {
                let (rule, what) = match seen.get(dep.as_str()) {
                    None if !all.contains(dep.as_str()) => ("beads/unknown", "is not there"),
                    None => ("beads/order", "is listed later"),
                    Some(p) if p.ordinal() > b.phase.ordinal() => {
                        ("beads/phase", "belongs to a later phase")
                    }
                    Some(_) => continue,
                };
                let what = format!("it waits for {dep}, which {what}");
                out.push(Fault::new(rule, &b.bead, what));
            }
            if seen.insert(&b.bead, b.phase).is_some() {
                out.push(Fault::new("beads/twice", &b.bead, "it is twice there"));
            }
        }
        let listed: BTreeSet<&str> = self.day_one.iter().map(String::as_str).collect();
        for b in self.ready().symmetric_difference(&listed) {
            let what = match listed.contains(b) {
                true => "§72.6 has it, and it waits for something",
                false => "it waits for nothing, and §72.6 lacks it",
            };
            out.push(Fault::new("beads/day-one", b, what));
        }
        out
    }

    /// Of every record, by the text that it was read from.
    pub fn digest(&self) -> Digest32 {
        let mut all = DigestEncoder::new("forl.plan-beads.v1");
        for p in &self.packages {
            all.field(p.row.as_bytes());
        }
        for b in &self.beads {
            all.field(b.row.as_bytes());
            if let Some(t) = &b.trigger {
                for text in [&t.trigger, &t.decided_by, &t.until_decided] {
                    all.field(text.as_bytes());
                }
                all.field(t.producers.join(" ").as_bytes());
            }
        }
        all.field(self.day_one.join(" ").as_bytes());
        all.digest()
    }
}
