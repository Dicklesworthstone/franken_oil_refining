//! L-PRED (BD-086; §71.2 rule 4): what a bead or a run says of a gate is what the register says.
//!
//! - A run on file names a registered gate and a registered arm ([`runs`]). What differs by processor or by path belongs in
//!   its scope or configuration.
//! - A bead that carries a gate's label and copies a clause of its predicate copies the numbers too ([`acceptance`]): the
//!   clause's words with other numbers are a threshold of the bead's own.
//!
//! A bead that says the same in its own words cannot be compared this way. [`Copies::unjudged`] names those, so a clean run
//! claims nothing about them.

use crate::Fault;
use forl_registry::lgate::{self, Labelled};
use forl_registry::schemas::{GatePredicate, GateRunRows, GatesRows};
use forl_types::JsonValue;

/// A bead, its labels, and the text that states what it must do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bead {
    pub bead: String,
    pub labels: Vec<String>,
    pub text: String,
}

impl Labelled for Bead {
    fn bead(&self) -> &str {
        &self.bead
    }

    fn labels(&self) -> &[String] {
        &self.labels
    }
}

/// The tracker's beads, one JSON object a line, with the text that states what each must do.
pub fn beads(export: &str) -> Result<Vec<Bead>, String> {
    let lines = export.lines().enumerate();
    let lines = lines.filter(|(_, line)| !line.trim().is_empty());
    let read = |(n, line): (usize, &str)| {
        let bead = JsonValue::parse(line).map_err(|e| format!("issues line {}: {e}", n + 1))?;
        let text = |k: &str| bead.get(k).and_then(JsonValue::as_str).unwrap_or_default();
        let labels = match bead.get("labels") {
            Some(JsonValue::Array(labels)) => labels.as_slice(),
            _ => &[],
        };
        let labels = labels.iter().filter_map(JsonValue::as_str);
        Ok(Bead {
            bead: text("external_ref").to_string(),
            labels: labels.map(str::to_string).collect(),
            text: format!("{}\n{}", text("acceptance_criteria"), text("description")),
        })
    };
    lines.map(read).collect()
}

/// What became of every pair of a bead and a gate whose predicate has numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Copies {
    /// Pairs in which the bead copies at least one clause, numbers left aside.
    pub judged: usize,
    /// Pairs in which it copies none: `BEAD gate:KEY`.
    pub unjudged: Vec<String>,
    pub faults: Vec<Fault>,
}

/// Every run on file whose gate or arm the register does not have.
pub fn runs(gates: &GatesRows, on_file: &GateRunRows) -> Vec<Fault> {
    let mut out = Vec::new();
    for row in &on_file.runs {
        let Some(gate) = gates.gates.get(&row.run.gate) else {
            let what = format!("{} is no row of the register", row.run.gate);
            out.push(Fault::new("lpred/unregistered-gate", &row.source, what));
            continue;
        };
        if let Some(arm) = &row.run.arm
            && !gate.arms.contains_key(arm)
        {
            let known: Vec<&str> = gate.arms.keys().map(String::as_str).collect();
            let what = format!(
                "arm {arm} is not registered on {} (it has [{}]); what differs by processor or path goes in the scope or the configuration",
                gate.id,
                known.join(", ")
            );
            out.push(Fault::new("lpred/unregistered-arm", &row.source, what));
        }
    }
    out
}

const RAISED: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹⁻";
/// Stands for a number in a masked text. The loaders refuse control characters, so no text holds it.
const HOLE: char = '\u{1}';

/// The text on one line without `*` and backticks, a hole for every number, and the numbers in order.
fn mask(text: &str) -> (String, Vec<String>) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let line: Vec<char> = words
        .join(" ")
        .chars()
        .filter(|c| !matches!(c, '`' | '*'))
        .collect();
    let (mut out, mut numbers) = (String::new(), Vec::new());
    let mut at = 0;
    while at < line.len() {
        if !line[at].is_ascii_digit() {
            out.push(line[at]);
            at += 1;
            continue;
        }
        let from = at;
        let digit = |i: usize| line.get(i).is_some_and(char::is_ascii_digit);
        while digit(at) || (matches!(line.get(at), Some('.' | ',')) && digit(at + 1)) {
            at += 1;
        }
        while line.get(at).is_some_and(|c| RAISED.contains(*c)) {
            at += 1;
        }
        numbers.push(line[from..at].iter().collect());
        out.push(HOLE);
    }
    (out, numbers)
}

/// The masked clauses that hold a number, each with its numbers. Fewer than 14 letters are too few to be known again.
fn clauses(predicate: &str) -> Vec<(String, Vec<String>)> {
    let (masked, numbers) = mask(predicate);
    let mut left = numbers.into_iter();
    let mut out = Vec::new();
    for part in masked.split(['(', ')']) {
        for piece in split_clauses(part) {
            let holes = piece.matches(HOLE).count();
            let own: Vec<String> = left.by_ref().take(holes).collect();
            let clause = piece.trim_matches([' ', '.', ';', ',']);
            if holes > 0 && clause.chars().filter(|c| *c != HOLE).count() >= 14 {
                out.push((clause.to_string(), own));
            }
        }
    }
    out
}

/// Cut behind each `;`, `.`, `,` or `:` that a blank follows.
fn split_clauses(part: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    for (at, _) in part.match_indices(' ') {
        if part[from..at].ends_with([';', '.', ',', ':']) {
            out.push(&part[from..at]);
            from = at + 1;
        }
    }
    out.push(&part[from..]);
    out
}

/// Compare each bead's text with the predicates of the gates whose labels it carries.
pub fn acceptance(gates: &GatesRows, beads: &[Bead]) -> Copies {
    let aliases = lgate::aliases(gates);
    let mut out = Copies::default();
    for bead in beads {
        let mut said = None;
        for label in bead.labelled("gate:") {
            let key = label.split_once(':').map_or(label, |(key, _)| key);
            let Some(id) = lgate::resolve(gates, &aliases, key) else {
                continue; // L-GATE names it
            };
            let GatePredicate::Registered { text, digest, .. } = &gates.gates[&id].predicate else {
                continue;
            };
            let clauses = clauses(text);
            if clauses.is_empty() {
                continue;
            }
            let (masked, numbers) = said.get_or_insert_with(|| mask(&bead.text));
            let mut met = false;
            for (clause, want) in &clauses {
                let copies: Vec<&[String]> = masked
                    .match_indices(clause.as_str())
                    .map(|(at, _)| {
                        let first = masked[..at].matches(HOLE).count();
                        &numbers[first..first + want.len()]
                    })
                    .collect();
                met |= !copies.is_empty();
                if let Some(other) = copies.first()
                    && !copies.contains(&want.as_slice())
                {
                    let words = clause.replace(HOLE, "…");
                    let what = format!(
                        "copies \"{words}\" of {id} with [{}], and the register has [{}] (predicate {digest})",
                        other.join(", "),
                        want.join(", ")
                    );
                    out.faults
                        .push(Fault::new("lpred/other-numbers", &bead.bead, what));
                }
            }
            if met {
                out.judged += 1;
            } else {
                out.unjudged.push(format!("{} gate:{label}", bead.bead));
            }
        }
    }
    out
}
