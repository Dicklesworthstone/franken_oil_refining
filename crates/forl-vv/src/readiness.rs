//! What has to be on record before something may start or close (FE-41, §71.1). A closed bead is no such record.

use forl_registry::schemas::{GateRunRows, GateVerdict, GatesRows};
use forl_types::{Digest32, UtcInstant};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiptPredicate {
    AllOf(Vec<ReceiptTerm>),
    AnyOf(Vec<ReceiptTerm>),
    /// Recorded, and never in the way.
    Observe(String),
    /// Counts only once the named trigger has fired.
    When(String, Box<ReceiptPredicate>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiptTerm {
    Run {
        gate: String,
        arm: Option<String>,
        verdict: GateVerdict,
    },
    Nested(ReceiptPredicate),
}

/// The runs and triggers that a predicate is held against.
#[derive(Clone, Copy, Debug)]
pub struct OnRecord<'a> {
    pub gates: &'a GatesRows,
    pub runs: &'a GateRunRows,
    pub fired: &'a BTreeSet<String>,
}

impl OnRecord<'_> {
    /// What the gate's arm reads now, or `None` when no run of today's predicate is on file.
    ///
    /// Every setting (scope and configuration) in which it was ever run counts with the run that ended last. One that failed
    /// fails the gate, and a pass elsewhere or at a later commit does not hide it. Settings that differ in anything else
    /// leave the gate pending. A setting that is no longer used, such as an old toolchain, is let go by a later run on file that
    /// reads `NotApplicable` for it. Which settings a gate needs is for its predicate to say, and is not known here.
    pub fn verdict(&self, gate: &str, arm: Option<&str>) -> Option<GateVerdict> {
        let predicate = self.gates.predicate_digest(gate)?;
        let mut latest: BTreeMap<(Digest32, Digest32), (UtcInstant, GateVerdict)> = BTreeMap::new();
        for run in self.runs.runs.iter().map(|r| &r.run) {
            if run.gate != gate || run.arm.as_deref() != arm || run.predicate != Some(predicate) {
                continue;
            }
            // A run without an end or a verdict has settled nothing, unless it had failed by then.
            let settled = run.finished.is_some() || run.verdict == Some(GateVerdict::Fail);
            let verdict = run.verdict.filter(|_| settled);
            let found = (
                run.finished.unwrap_or(run.started),
                verdict.unwrap_or(GateVerdict::Pending),
            );
            let last = latest
                .entry((run.scope, run.configuration))
                .or_insert(found);
            // Of two that ended at once, the later row counts.
            if last.0 <= found.0 {
                *last = found;
            }
        }
        let mut read: BTreeSet<GateVerdict> = latest.into_values().map(|(_, v)| v).collect();
        if read.len() > 1 {
            read.remove(&GateVerdict::NotApplicable);
        }
        if read.contains(&GateVerdict::Fail) {
            return Some(GateVerdict::Fail);
        }
        let first = read.pop_first()?;
        Some(if read.is_empty() {
            first
        } else {
            GateVerdict::Pending
        })
    }
}

impl ReceiptPredicate {
    pub fn holds(&self, on: OnRecord<'_>) -> bool {
        match self {
            // An empty list asks for nothing, which is never what a plan means by "all of these".
            Self::AllOf(terms) => !terms.is_empty() && terms.iter().all(|t| t.holds(on)),
            Self::AnyOf(terms) => terms.iter().any(|t| t.holds(on)),
            Self::Observe(_) => true,
            Self::When(trigger, then) => !on.fired.contains(trigger) || then.holds(on),
        }
    }
}

impl ReceiptTerm {
    fn holds(&self, on: OnRecord<'_>) -> bool {
        match self {
            Self::Run { gate, arm, verdict } => on.verdict(gate, arm.as_deref()) == Some(*verdict),
            Self::Nested(predicate) => predicate.holds(on),
        }
    }
}
