//! What a run may say about an oracle (BD-093; plan §54.7, §64.7).
//!
//! The rows are `forl-registry`'s ([`Oracles`](forl_registry::schemas::Oracles)). At one gate only the source of an answer is
//! checked, and at another code runs against it; the row says which. A check of the source runs no code, so it settles no
//! comparison, however well it went.

use crate::Fault;
use crate::runs::{GateRunRef, Wanted, cite, mismatch};
use forl_registry::schemas::{
    GateRunRows, GateVerdict, GatesRows, OracleAdmission, OracleRow, OracleScope, OracleStatus,
    OraclesRows,
};
use forl_types::{Digest32, Refusal};

/// Whether code may be compared with the oracle at this gate and arm. The error says why not.
pub fn runs_at(row: &OracleRow, gate: &str, arm: Option<&str>) -> Result<(), String> {
    let at = arm.map_or(gate.to_string(), |a| format!("{gate}:{a}"));
    let id = &row.id;
    match row.admission(gate, arm).map(|a| a.scope) {
        None => Err(format!("{id} is not used at {at}")),
        Some(OracleScope::SourceOnly) => Err(format!(
            "at {at} only the source of {id} is checked, and no code runs"
        )),
        Some(OracleScope::Executable) if row.status != OracleStatus::Executable => Err(format!(
            "{id} is {:?}, so there is no answer yet to compare with at {at}",
            row.status
        )),
        Some(OracleScope::Executable) => Ok(()),
    }
}

/// Whether this run settles a comparison of code with the oracle. If it does not, the refusal is 601
/// `gate_run_scope_mismatch`.
pub fn settles(row: &OracleRow, wanted: &Wanted, run: &GateRunRef) -> Result<(), Box<Refusal>> {
    // A run that covers what was asked for is one of the same gate and arm, so asking for the run's is enough.
    runs_at(row, &run.gate, run.arm.as_deref()).map_err(mismatch)?;
    wanted.covered_by(run)
}

/// Why the run with this digest does not back the use of an oracle.
fn unbacked(
    row: &OracleRow,
    a: &OracleAdmission,
    digest: Digest32,
    gates: &GatesRows,
    runs: &GateRunRows,
) -> Option<String> {
    let Some(on_file) = runs.get(digest) else {
        return Some("no such run is on file".into());
    };
    let (Some(run), Some(predicate)) = (cite(&on_file.run), gates.predicate_digest(&a.gate)) else {
        return Some("the run or the gate has no predicate".into());
    };
    if on_file.run.verdict != Some(GateVerdict::Pass) {
        return Some("the run did not pass".into());
    }
    // The receipt says nothing of its own about these, so they are the run's.
    let wanted = Wanted {
        gate: a.gate.clone(),
        predicate,
        arm: a.arm.clone(),
        scope: run.scope,
        configuration: run.configuration,
        revision: run.revision.clone(),
        ended: (run.started, run.finished.unwrap_or(run.started)),
    };
    let settled = match a.scope {
        OracleScope::SourceOnly => wanted.covered_by(&run),
        OracleScope::Executable => settles(row, &wanted, &run),
    };
    settled.err().map(|refusal| refusal.to_string())
}

/// Every receipt in the register that no run on file backs: it has to have passed at this very gate and arm, under today's predicate. The run
/// of an arm that only checks the source, offered for a comparison, reads 601 `gate_run_scope_mismatch`.
pub fn receipts(oracles: &OraclesRows, gates: &GatesRows, runs: &GateRunRows) -> Vec<Fault> {
    let mut out = Vec::new();
    for row in oracles.oracles.values() {
        for a in &row.admissions {
            let Some(receipt) = &a.receipt else { continue };
            if let Some(why) = unbacked(row, a, receipt.digest, gates, runs) {
                let arm = a.arm.as_ref().map_or(String::new(), |a| format!(":{a}"));
                let what = format!("{} at {}{arm}: {why}", receipt.id, a.gate);
                out.push(Fault::new("oracles/unbacked-receipt", &row.id, what));
            }
        }
    }
    out
}
