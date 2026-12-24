//! `xtask lint commits RANGE` (RC-13.1): a commit names its bead, or says why it has none.
//!
//! - A message holds `BD-nnn` or `RC-nn` (`RC-33.41` too), or `no-bead: REASON`, anywhere. Merges are left out. A commit with neither is a
//!   finding, and so is an id that the tracker does not know.
//! - It warns when a commit works for closed beads only. The commit that closes one changes the tracker file, so it is left alone.
//! - It warns when a commit touches a crate that none of its beads lists.
//! - It counts the lines changed by the first phase of the crate that they are in, and by bead. Lines measure activity and not effort: they are
//!   a diagnostic and never a charge in `lint wip`.
//!
//! Exits per §69.7: `0` clean, warnings included; `2` bad usage or input; `5` unreadable; `8` finding.

use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// The tracker's export, which each closing commit changes.
pub const LEDGER: &str = ".beads/issues.jsonl";
/// The options of `git log` that [`read_log`] reads.
pub const LOG: [&str; 5] = [
    "log",
    "--no-merges",
    "--no-renames",
    "--numstat",
    "--format=%x01%H%x00%ct%x00%B%x00",
];
const NO_CRATE: &str = "outside the crates";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    /// Seconds since 1970.
    pub time: i64,
    pub message: String,
    /// Each file with its lines added and removed. A binary file has none.
    pub files: Vec<(String, u64)>,
}

impl Commit {
    fn title(&self) -> String {
        let subject = self.message.lines().next().unwrap_or("");
        format!("{:.10} \"{subject:.80}\"", self.hash)
    }

    fn crates(&self) -> BTreeSet<&str> {
        self.files
            .iter()
            .filter_map(|(path, _)| crate_of(path))
            .collect()
    }
}

fn crate_of(path: &str) -> Option<&str> {
    let mut parts = path.split('/');
    match parts.next()? {
        "xtask" => Some("xtask"),
        "crates" => parts.next(),
        _ => None,
    }
}

pub fn read_log(text: &str) -> Result<Vec<Commit>, String> {
    let commit = |record: &str| {
        let bad = || format!("cannot read this commit: {record:.80}");
        let [hash, time, message, files] = record.splitn(4, '\0').collect::<Vec<_>>()[..] else {
            return Err(bad());
        };
        let file = |line: &str| {
            let [added, removed, path] = line.splitn(3, '\t').collect::<Vec<_>>()[..] else {
                return Err(bad());
            };
            let count = |number: &str| match number {
                "-" => Ok(0),
                _ => number.parse::<u64>().map_err(|_| bad()),
            };
            Ok((path.to_owned(), count(added)? + count(removed)?))
        };
        Ok(Commit {
            hash: hash.to_owned(),
            time: time.parse().map_err(|_| bad())?,
            message: message.trim().to_owned(),
            files: files
                .lines()
                .filter(|line| !line.is_empty())
                .map(file)
                .collect::<Result<_, _>>()?,
        })
    };
    text.split('\u{1}').skip(1).map(commit).collect()
}

/// The beads that a message names, in its order and each once.
pub fn references(message: &str) -> Vec<String> {
    let digits =
        |text: &str| text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let part = |c: char| c.is_alphanumeric() || c == '_';
    let mut found = Vec::new();
    for (at, mark) in message
        .match_indices("BD-")
        .chain(message.match_indices("RC-"))
    {
        let rest = &message[at + mark.len()..];
        let mut end = digits(rest);
        while end > 0 && rest[end..].starts_with('.') && digits(&rest[end + 1..]) > 0 {
            end += 1 + digits(&rest[end + 1..]);
        }
        let inside = message[..at].ends_with(|c: char| part(c) || c == '-');
        if end > 0 && !inside && !rest[end..].starts_with(part) {
            found.push((at, format!("{mark}{}", &rest[..end])));
        }
    }
    found.sort();
    let mut seen = BTreeSet::new();
    found.retain(|(_, name)| seen.insert(name.clone()));
    found.into_iter().map(|(_, name)| name).collect()
}

/// The reason after `no-bead:`, up to the end of its line. No reason is none.
pub fn excuse(message: &str) -> Option<&str> {
    let (_, rest) = message.split_once("no-bead:")?;
    rest.lines()
        .next()
        .map(str::trim)
        .filter(|reason| !reason.is_empty())
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bead {
    /// When it was closed, in seconds since 1970, if it is closed.
    pub closed: Option<i64>,
    pub crates: BTreeSet<String>,
}

/// The beads of the tracker's export by their reference, `RC-13.1` or `BD-022`.
pub fn read_beads(text: &str) -> Result<BTreeMap<String, Bead>, String> {
    let mut beads = BTreeMap::new();
    for (at, line) in text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
    {
        let row: Value = serde_json::from_str(line).map_err(|e| format!("line {}: {e}", at + 1))?;
        let Some(name) = row["external_ref"].as_str() else {
            continue;
        };
        let closed = match row["status"].as_str() {
            Some("closed") => Some(
                row["closed_at"]
                    .as_str()
                    .and_then(crate::wip::unix_secs)
                    .ok_or(format!("line {}: {name} is closed at no time", at + 1))?,
            ),
            _ => None,
        };
        let labels = row["labels"].as_array().into_iter().flatten();
        let crates = labels
            .filter_map(|label| label.as_str()?.strip_prefix("crate:"))
            .map(str::to_owned)
            .collect();
        beads.insert(name.to_owned(), Bead { closed, crates });
    }
    Ok(beads)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// A row for each commit, one for each bead, and the summary.
    pub rows: Vec<Value>,
    pub findings: Vec<String>,
    pub warnings: Vec<String>,
}

/// `phases` gives the first phase of each crate, as `registries/crates.toml` has it.
pub fn check(
    commits: &[Commit],
    beads: &BTreeMap<String, Bead>,
    phases: &BTreeMap<String, String>,
) -> Report {
    let mut report = Report::default();
    let (mut without_bd, mut unlinked) = (0, 0);
    let mut by_phase: BTreeMap<&str, u64> = BTreeMap::new();
    let mut by_bead: BTreeMap<String, u64> = BTreeMap::new();
    for commit in commits {
        let (title, names) = (commit.title(), references(&commit.message));
        let excuse = excuse(&commit.message);
        without_bd += usize::from(!names.iter().any(|name| name.starts_with("BD-")));
        if names.is_empty() && excuse.is_none() {
            unlinked += 1;
            report.findings.push(format!(
                "{title} names no bead and gives no reason (`no-bead: REASON`)"
            ));
        }
        for name in names.iter().filter(|name| !beads.contains_key(*name)) {
            report.findings.push(format!(
                "{title} names {name}, which the tracker does not know"
            ));
        }

        let named: Vec<_> = names.iter().filter_map(|name| beads.get(name)).collect();
        let records = commit.files.iter().any(|(path, _)| path == LEDGER);
        let over = |bead: &&Bead| bead.closed.is_some_and(|closed| closed < commit.time);
        if !named.is_empty() && !records && named.iter().all(over) {
            report.warnings.push(format!(
                "{title} works for closed beads only: {}",
                names.join(", ")
            ));
        }
        let foreign: Vec<_> = commit
            .crates()
            .into_iter()
            .filter(|name| !named.iter().any(|bead| bead.crates.contains(*name)))
            .collect();
        if !named.is_empty() && !foreign.is_empty() {
            report.warnings.push(format!(
                "{title} touches {}, which {} does not list",
                foreign.join(", "),
                names.join(", ")
            ));
        }

        let mut here: BTreeMap<&str, u64> = BTreeMap::new();
        for (path, lines) in &commit.files {
            let phase = crate_of(path).and_then(|name| phases.get(name));
            *here
                .entry(phase.map_or(NO_CRATE, |phase| phase))
                .or_default() += lines;
        }
        let lines: u64 = here.values().sum();
        for (phase, lines) in &here {
            *by_phase.entry(phase).or_default() += lines;
        }
        let parts = names.len() as u64;
        for (at, name) in names.iter().enumerate() {
            *by_bead.entry(name.clone()).or_default() +=
                lines / parts + u64::from((at as u64) < lines % parts);
        }
        report.rows.push(json!({
            "kind": "commit", "commit": commit.hash, "beads": names, "no_bead": excuse, "crates": commit.crates(),
            "lines": lines, "lines_by_phase": here,
        }));
    }
    for (name, lines) in by_bead {
        report
            .rows
            .push(json!({"kind": "bead", "bead": name, "lines": lines}));
    }
    report.rows.push(json!({
        "kind": "summary", "schema": "forl.commits.v1", "commits": commits.len(), "without_bd": without_bd, "unlinked": unlinked,
        "findings": report.findings.len(), "warnings": report.warnings.len(), "lines_by_phase": by_phase,
        "lines_are": "diagnostic, not allocation; a commit that names several beads counts for them in equal parts",
    }));
    report
}
