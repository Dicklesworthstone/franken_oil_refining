//! What a gate run binds, and how the file of runs grows (§66.1, FE-41).

use forl_registry::schemas::{GateRunRow, GateRunRows, RunRecord};
use forl_types::{Digest32, Refusal, UtcInstant};
use forl_wire::GitRev;

/// A gate run as receipts carry it. The wire format holds the plain data, and this crate says what it means.
pub use forl_wire::GateRunRefDto as GateRunRef;

/// The run as a receipt cites it. `None` for a record that binds no registered predicate.
pub fn cite(run: &RunRecord) -> Option<GateRunRef> {
    Some(GateRunRef {
        gate: run.gate.clone(),
        predicate: run.predicate?,
        arm: run.arm.clone(),
        scope: run.scope,
        configuration: run.configuration,
        inputs: run.inputs.clone(),
        started: run.started,
        finished: run.finished,
        revision: GitRev::parse(&run.revision)?,
    })
}

/// 601 `gate_run_scope_mismatch`: the run is about something else.
pub(crate) fn mismatch(what: String) -> Box<Refusal> {
    Box::new(
        Refusal::new(601, Some("gate_run_scope_mismatch"), "forl-vv", what)
            .expect("601 gate_run_scope_mismatch is registered for forl-vv"),
    )
}

/// What a claim needs its run to be about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub gate: String,
    pub predicate: Digest32,
    pub arm: Option<String>,
    pub scope: Digest32,
    pub configuration: Digest32,
    pub revision: GitRev,
    /// The run must have ended in this span.
    pub ended: (UtcInstant, UtcInstant),
}

impl Wanted {
    /// Whether the run covers the claim. If it does not, the refusal is 601 `gate_run_scope_mismatch` and names every field
    /// that differs.
    pub fn covered_by(&self, run: &GateRunRef) -> Result<(), Box<Refusal>> {
        let (from, to) = self.ended;
        let in_window = run.finished.is_some_and(|end| from <= end && end <= to);
        let fields = [
            ("gate", self.gate == run.gate),
            ("predicate", self.predicate == run.predicate),
            ("arm", self.arm == run.arm),
            ("scope", self.scope == run.scope),
            ("configuration", self.configuration == run.configuration),
            ("revision", self.revision == run.revision),
            ("window", in_window),
        ];
        let off: Vec<&str> = fields.iter().filter(|f| !f.1).map(|f| f.0).collect();
        if off.is_empty() {
            return Ok(());
        }
        Err(mismatch(format!(
            "the run of {} does not cover the claim: {} differ",
            run.gate,
            off.join(", ")
        )))
    }
}

/// The row that records a run, as text for the end of `gate_runs.toml`: the record stands in it byte for byte.
fn row_text(source: &str, record: &str) -> Result<String, String> {
    RunRecord::read(record).map_err(|(member, why)| format!("{source}: `{member}` {why}"))?;
    let plain = |c: char| c == '\n' || c == '\t' || !c.is_control();
    let quoted = source.contains(['"', '\\']) || !source.chars().all(|c| !c.is_control());
    if quoted || record.contains("'''") || record.ends_with('\'') || !record.chars().all(plain) {
        return Err(format!("{source}: cannot stand in the file as it is"));
    }
    let digest = Digest32::of_content(record.as_bytes());
    Ok(format!(
        "\n[[run]]\nsource = \"{source}\"\ndigest = \"blake3:{digest}\"\nrecord = '''\n{record}'''\n"
    ))
}

/// The rows for the records that the file does not hold yet, in the order given. A record that it holds already adds nothing,
/// so taking the same files in twice changes nothing.
pub fn additions(on_file: &GateRunRows, records: &[(String, String)]) -> Result<String, String> {
    let mut known: Vec<Digest32> = on_file.runs.iter().map(|r| r.digest).collect();
    let mut text = String::new();
    for (source, record) in records {
        let digest = Digest32::of_content(record.as_bytes());
        if !known.contains(&digest) {
            text.push_str(&row_text(source, record)?);
            known.push(digest);
        }
    }
    Ok(text)
}

/// The runs of `before` that `after` no longer holds in their place. The file only grows, so there must be none.
pub fn lost<'a>(before: &'a GateRunRows, after: &GateRunRows) -> Vec<&'a GateRunRow> {
    let pairs = before.runs.iter().enumerate();
    pairs
        .filter(|(i, row)| after.runs.get(*i) != Some(row))
        .map(|(_, row)| row)
        .collect()
}
