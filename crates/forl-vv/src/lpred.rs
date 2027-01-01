//! L-PRED (BD-086; §71.2 rule 4): what a bead or a run says of a gate is what the register says.
//!
//! - A run on file names a registered gate and a registered arm ([`runs`]). What differs by processor or by path belongs in
//!   its scope or configuration.
//! - A bead that carries a gate's label and copies a clause of its predicate copies the numbers too ([`acceptance`]): the
//!   clause's words with other numbers are a threshold of the bead's own.
//! - An oracle is used at a registered gate and arm, at its phase ([`oracles`]), and a bead that says when an oracle is
//!   `SourceVerified` or `Executable` says what the oracle's row says ([`schedules`]; EDR DL-07).
//!
//! A bead that says the same in its own words cannot be compared this way. [`Copies::unjudged`] names those, so a clean run
//! claims nothing about them.

use crate::Fault;
use forl_registry::lgate::{self, Labelled};
use forl_registry::schemas::{GatePredicate, GateRunRows, GatesRows, OracleScope, OraclesRows};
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

/// Every use of an oracle at a gate or an arm that the register does not have, or at another phase than the register's.
pub fn oracles(gates: &GatesRows, oracles: &OraclesRows) -> Vec<Fault> {
    let mut out = Vec::new();
    for row in oracles.oracles.values() {
        for a in &row.admissions {
            let Some(gate) = gates.gates.get(&a.gate) else {
                let what = format!("{} is no row of the register", a.gate);
                out.push(Fault::new("lpred/unregistered-gate", &row.id, what));
                continue;
            };
            let phase = match &a.arm {
                Some(arm) => gate.arms.get(arm).map(|b| b.phase),
                None if gate.arms.is_empty() || !gate.index.is_empty() => Some(gate.phase),
                None => None,
            };
            let at = a.arm.as_deref().unwrap_or("none");
            match phase {
                None => {
                    let known: Vec<&str> = gate.arms.keys().map(String::as_str).collect();
                    let what = format!("{} has the arms [{}], not {at}", gate.id, known.join(", "));
                    out.push(Fault::new("lpred/unregistered-arm", &row.id, what));
                }
                Some(due) if due.ordinal() != a.phase.ordinal() => {
                    let (due, said) = (due.as_str(), a.phase.as_str());
                    let what = format!("{} (arm {at}) is due at {due}, not at {said}", gate.id);
                    out.push(Fault::new("lpred/other-phase", &row.id, what));
                }
                Some(_) => {}
            }
        }
    }
    out
}

/// What the beads say of the phases at which an oracle is `SourceVerified` or `Executable`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Schedules {
    /// How often a bead names one oracle, one of the two words and a phase.
    pub judged: usize,
    /// Sentences with an oracle and one of the two words that nobody compares: they name no phase or several oracles, or speak of what must not
    /// be or of what another bead replaces.
    pub passed_over: usize,
    pub faults: Vec<Fault>,
}

/// Words of a sentence that states no schedule.
const OTHERWISE: [&str; 10] = [
    "if",
    "fail",
    "fails",
    "refuse",
    "refuses",
    "refused",
    "supersede",
    "supersedes",
    "superseded",
    "planted",
];

/// The sentences of a text. A list item, a heading, a quotation and an empty line each begin a new one.
fn sentences(text: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    for line in text.lines().map(str::trim) {
        let mark = ["- ", "* ", "> ", "#"].iter().any(|m| line.starts_with(m));
        if line.is_empty() || mark {
            parts.push(String::new());
        }
        if let Some(last) = parts.last_mut() {
            last.push_str(line);
            last.push(' ');
        }
    }
    let cut = parts.iter().flat_map(|p| p.split(';'));
    cut.flat_map(|p| p.split(". "))
        .map(str::to_string)
        .collect()
}

/// The number of the oracle that a word names: 18 for `ORC-18`, `O-18` and, in a list, `-18`.
fn oracle_number(word: &str) -> Option<&str> {
    let number = ["ORC-", "O-", "-"]
        .iter()
        .find_map(|p| word.strip_prefix(p));
    number.filter(|n| n.len() == 2 && n.bytes().all(|b| b.is_ascii_digit()))
}

/// `M2` for `M2` and for `M2-PILOT`.
fn phase_word(word: &str) -> Option<&str> {
    let (head, tail) = word.split_at_checked(2)?;
    let sound = matches!(head.as_bytes(), [b'M', b'0'..=b'6']);
    (sound && (tail.is_empty() || tail.starts_with('-'))).then_some(head)
}

/// Compare each sentence that names one oracle, `Executable` or `SourceVerified`, and a phase with the oracle's row. The first phase after the word
/// counts, and a gate between the two has to be one of the row's at that phase.
pub fn schedules(oracles: &OraclesRows, beads: &[Bead]) -> Schedules {
    let mut out = Schedules::default();
    let status = |w: &str| match w {
        "Executable" => Some(OracleScope::Executable),
        "SourceVerified" => Some(OracleScope::SourceOnly),
        _ => None,
    };
    for bead in beads {
        for sentence in sentences(&bead.text) {
            let words = sentence.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'));
            let words: Vec<&str> = words.filter(|w| !w.is_empty()).collect();
            let named: Vec<(usize, &str)> = words
                .iter()
                .enumerate()
                .filter_map(|(at, w)| Some((at, oracle_number(w)?)))
                .collect();
            let Some((first, number)) = named.first().copied() else {
                continue;
            };
            if !words.iter().any(|w| status(w).is_some()) {
                continue;
            }
            if named.iter().any(|(_, n)| *n != number)
                || words.iter().any(|w| OTHERWISE.contains(w))
            {
                out.passed_over += 1;
                continue;
            }
            let before = out.judged;
            let id = format!("ORC-{number}");
            let uses = || {
                let rows = oracles.oracles.values().filter(|r| r.whole() == id);
                rows.flat_map(|r| &r.admissions)
            };
            for at in first + 1..words.len() {
                let Some(scope) = status(words[at]) else {
                    continue;
                };
                let rest = &words[at + 1..];
                let end = rest.iter().position(|w| status(w).is_some());
                let rest = &rest[..end.unwrap_or(rest.len())];
                let Some(there) = rest.iter().position(|w| phase_word(w).is_some()) else {
                    continue;
                };
                let phase = phase_word(rest[there]).unwrap_or_default();
                // `before` turns the sense round: `not to Executable before M2` means `Executable at M2`.
                let lead = &rest[..there];
                let mut two = words[at.saturating_sub(2)..at].iter();
                let not = two.any(|w| matches!(*w, "not" | "never"));
                let denied = not != lead.contains(&"before");
                let gate = lead.iter().rev().find(|w| w.starts_with("G-"));
                let on_file = uses().any(|a| {
                    a.scope == scope
                        && phase_word(a.phase.as_str()) == Some(phase)
                        && gate.is_none_or(|g| *g == a.gate)
                });
                out.judged += 1;
                if on_file == denied {
                    let what = format!(
                        "{} at {phase} is not what the row of {id} says: {}",
                        words[at],
                        sentence.trim()
                    );
                    out.faults
                        .push(Fault::new("lpred/other-schedule", &bead.bead, what));
                }
            }
            out.passed_over += usize::from(out.judged == before);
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
