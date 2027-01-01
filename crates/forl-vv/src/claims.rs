//! The claim rows of `forl-claims.json` against the registers (§65), and the state that a row's evidence gives it.
//!
//! [`check`] holds that every gate due by [`ROWS_PHASE`] has a row, and that no row speaks of a crate or a gate of a later
//! phase (§65.4 lint 6). It also holds that a row binds registered gates of its own kind, each with a planted defect and an
//! honest control, that a run it cites is a run of that gate, that an oracle it names is registered, and that it claims no more
//! than its weakest crate allows.
//! [`state`] says what a row may be cited as today, by §65.3's table and by the oracles that it rests on. The lints over changes between two commits are BD-088's.

use crate::{Fault, oracles};
use forl_registry::Milestone;
use forl_registry::lgate;
use forl_registry::schemas::{
    ClaimGate, ClaimRow, CratesRows, GatePhase, GatePredicate, GateRow, GateRunRows, GateVerdict,
    GatesRows, ImplStatus, MilestonesRows, OraclesRows, RunRecord,
};
use forl_types::{DeterminismClass, HostScope};
use std::collections::{BTreeMap, BTreeSet};

/// Rows are written for the gates due by this phase. The bead that brings the next phase's rows raises it.
pub const ROWS_PHASE: Milestone = Milestone::M0;

/// The most that has been shown of a crate: how far its results repeat, and across which hosts.
pub type Ceiling = (DeterminismClass, HostScope);

/// A crate of which nothing has been shown.
const NOTHING_SHOWN: Ceiling = (DeterminismClass::C4Uncontrolled, HostScope::OneHost);

/// The registers that the rows are held against.
#[derive(Clone, Copy, Debug)]
pub struct Registers<'a> {
    pub gates: &'a GatesRows,
    pub runs: &'a GateRunRows,
    pub crates: &'a CratesRows,
    pub milestones: &'a MilestonesRows,
    pub oracles: &'a OraclesRows,
    /// What has been shown, by crate or by foundation (an `[[upstream]]` row). One that is missing here has shown nothing.
    pub ceilings: &'a BTreeMap<String, Ceiling>,
}

/// The phase that creates each crate.
fn created(milestones: &MilestonesRows) -> BTreeMap<&str, Milestone> {
    let rows = milestones.milestones.values();
    rows.flat_map(|m| m.creates.iter().map(move |c| (c.as_str(), m.id)))
        .collect()
}

/// What an arm reads before it can run at all (§66.1): `NotApplicable` when its crate comes after `phase`, `Pending` when the
/// crate belongs to the phase and is not there yet, and `None` when it can run.
pub fn before_the_run(
    milestones: &MilestonesRows,
    krate: &str,
    phase: Milestone,
    installed: &BTreeSet<String>,
) -> Option<GateVerdict> {
    match created(milestones).get(krate) {
        Some(m) if m.reached(phase) => (!installed.contains(krate)).then_some(GateVerdict::Pending),
        _ => Some(GateVerdict::NotApplicable),
    }
}

impl Registers<'_> {
    /// The weakest ceiling among the crates and everything they depend on: late edges of the rows' phase, foundations, and
    /// for a crate that may depend on any other, all of them.
    fn ceiling(&self, owners: &[String]) -> (Ceiling, String) {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut open: Vec<&str> = owners.iter().map(String::as_str).collect();
        while let Some(name) = open.pop() {
            if !seen.insert(name) {
                continue;
            }
            if let Some(row) = self.crates.crates.get(name) {
                open.extend(row.deps.iter().chain(&row.upstream).map(String::as_str));
                if row.any_deps {
                    open.extend(self.crates.crates.keys().map(String::as_str));
                }
                let due = |p: &str| Milestone::parse(p).is_some_and(|m| m.reached(ROWS_PHASE));
                let late = row.late_deps.iter().filter(|d| due(&d.phase));
                open.extend(late.map(|d| d.to.as_str()));
            }
        }
        let mut least = (
            (DeterminismClass::C0ExactCrossIsa, HostScope::CrossIsa),
            [String::new(), String::new()],
        );
        for name in seen {
            let (class, scope) = self.ceilings.get(name).copied().unwrap_or(NOTHING_SHOWN);
            if class as u8 > least.0.0 as u8 {
                (least.0.0, least.1[0]) = (class, name.to_string());
            }
            if (scope as u8) < least.0.1 as u8 {
                (least.0.1, least.1[1]) = (scope, name.to_string());
            }
        }
        (least.0, least.1.join(" and "))
    }

    /// The run that a row cites for a gate, if it came to its end and is one of this gate and arm under today's predicate.
    fn cited(&self, id: &str, g: &ClaimGate) -> Option<&RunRecord> {
        let run = &self.runs.get(g.run?)?.run;
        let today = self.gates.predicate_digest(id)?;
        let fits = run.gate == id && run.arm == g.arm && run.predicate == Some(today);
        (fits && run.finished.is_some()).then_some(run)
    }

    /// The gate that a row binds, its phase, and what is wrong with the binding.
    fn binding(&self, row: &ClaimRow, g: &ClaimGate, out: &mut Vec<Fault>) -> Option<&GateRow> {
        let key = row.key();
        let aliases = lgate::aliases(self.gates);
        let Some(id) = lgate::resolve(self.gates, &aliases, &g.gate) else {
            let what = format!("{} is no row of the gate register", g.gate);
            out.push(Fault::new("claims/unknown-gate", &key, what));
            return None;
        };
        let gate = &self.gates.gates[&id];
        let phase = match &g.arm {
            None => gate.phase,
            Some(arm) => match gate.arms.get(arm) {
                Some(b) => b.phase,
                None => {
                    let what = format!("{id} has no arm {arm}");
                    out.push(Fault::new("claims/unknown-gate", &key, what));
                    return None;
                }
            },
        };
        if phase.ordinal() > GatePhase::Exit(ROWS_PHASE).ordinal() {
            let what = format!(
                "{id} is due at {}, and rows are written up to {}",
                phase.as_str(),
                ROWS_PHASE.as_str()
            );
            out.push(Fault::new("claims/early-row", &key, what));
        }
        if matches!(gate.predicate, GatePredicate::CitedOnly { .. }) {
            let what = format!("{id} has no predicate yet, so it can hold no claim");
            out.push(Fault::new("claims/no-predicate", &key, what));
        }
        if gate.planted_honest.is_none() && (g.planted.is_none() || g.honest.is_none()) {
            let what = format!(
                "neither the row nor the register names {id}'s planted defect and honest control"
            );
            out.push(Fault::new("claims/one-sided", &key, what));
        }
        if let Some(digest) = g.run
            && self.cited(&id, g).is_none()
        {
            let what = format!(
                "blake3:{digest} is no finished run of {id}{} under today's predicate",
                g.arm.as_ref().map_or(String::new(), |a| format!(":{a}"))
            );
            out.push(Fault::new("claims/run", &key, what));
        }
        Some(gate)
    }
}

/// The oracles among a row's references: `ORC-07`, or `ORC-23.1` for a part.
fn named(row: &ClaimRow) -> impl Iterator<Item = &String> {
    row.corpus_refs.iter().filter(|r| r.starts_with("ORC-"))
}

/// Every fault of the rows and of the oracles' receipts, and every gate due by [`ROWS_PHASE`] that has a predicate and no row.
pub fn check(rows: &[ClaimRow], on: Registers<'_>) -> Vec<Fault> {
    let mut out = oracles::receipts(on.oracles, on.gates, on.runs);
    let created = created(on.milestones);
    let mut bound: BTreeSet<(&str, Option<&str>)> = BTreeSet::new();
    for row in rows {
        let key = row.key();
        for owner in &row.owner_crates {
            match created.get(owner.as_str()) {
                None => out.push(Fault::new(
                    "claims/unknown-crate",
                    &key,
                    format!("no milestone creates {owner}"),
                )),
                Some(m) if !m.reached(ROWS_PHASE) => out.push(Fault::new(
                    "claims/early-row",
                    &key,
                    format!(
                        "{owner} arrives with {}, and rows are written up to {}",
                        m.as_str(),
                        ROWS_PHASE.as_str()
                    ),
                )),
                Some(_) => {}
            }
        }
        // A row that another has replaced says nothing any more, so it holds no gate.
        let replaced = row.superseded_by;
        if let Some(by) = replaced.filter(|d| rows.iter().all(|r| r.digest != *d)) {
            let what = format!("is superseded by blake3:{by}, which is no row of the file");
            out.push(Fault::new("claims/superseded", &key, what));
        }
        for id in named(row).filter(|id| !on.oracles.oracles.contains_key(*id)) {
            let what = format!("rests on {id}, which is no row of the oracle register");
            out.push(Fault::new("claims/unknown-oracle", &key, what));
        }
        let mut of_claims: BTreeSet<&str> = BTreeSet::new();
        let mut evidence = false;
        for g in &row.gates {
            let Some(gate) = on.binding(row, g, &mut out) else {
                continue;
            };
            if replaced.is_none() {
                bound.insert((&gate.id, g.arm.as_deref()));
            }
            if let Some(kind) = gate.claim_kind.as_deref() {
                of_claims.insert(kind);
                evidence |= row.mandatory_gates.contains(&g.gate);
            }
            let there = |c: &str| created.get(c).is_some_and(|m| m.reached(ROWS_PHASE));
            for krate in gate.owner_crates().filter(|c| there(c)) {
                if !row.owner_crates.iter().any(|o| o == krate) {
                    let what = format!(
                        "{} is {krate}'s too, and the row does not own up to it",
                        gate.id
                    );
                    out.push(Fault::new("claims/owner", &key, what));
                }
            }
        }
        // Control gates may stand beside a claim gate. Alone they hold a row that states no number.
        let own: BTreeSet<&str> = row.kind_name().into_iter().collect();
        if !own.is_empty() && !evidence {
            let what = "states a number, and only control gates have to pass for it (§64.2)";
            out.push(Fault::new("claims/control-only", &key, what));
        }
        if of_claims != own {
            out.push(Fault::new(
                "claims/two-kinds",
                &key,
                format!("the row's kind is {own:?}, and its gates judge {of_claims:?}"),
            ));
        }
        let ((class, scope), weakest) = on.ceiling(&row.owner_crates);
        if (row.determinism as u8) < class as u8 || row.host_scope as u8 > scope as u8 {
            out.push(Fault::new(
                "claims/ceiling",
                &key,
                format!(
                    "claims {:?} on {}, and {weakest} has shown no more than {class:?} on {}",
                    row.determinism,
                    row.host_scope.as_str(),
                    scope.as_str()
                ),
            ));
        }
    }
    for gate in on.gates.gates.values() {
        if matches!(gate.predicate, GatePredicate::CitedOnly { .. }) {
            continue; // held: there is nothing yet that a row could say
        }
        let mut due = Vec::new();
        if gate.arms.is_empty() || !gate.index.is_empty() {
            due.push((None, gate.phase));
        }
        due.extend(gate.arms.iter().map(|(a, b)| (Some(a.as_str()), b.phase)));
        for (arm, phase) in due {
            let now = phase.ordinal() <= GatePhase::Exit(ROWS_PHASE).ordinal();
            if now && !bound.contains(&(gate.id.as_str(), arm)) {
                let name = arm.map_or(gate.id.clone(), |a| format!("{}:{a}", gate.id));
                let what = format!("due at {}, and no claim row binds it", phase.as_str());
                out.push(Fault::new("claims/no-row", &name, what));
            }
        }
    }
    out
}

/// What a row may be cited as today. Each arm of each mandatory gate counts with the runs that the row cites: the gate's own,
/// and the one in which its planted defect was tried. A row that cites none is `Ungated`, and so is one that rests on an oracle
/// against which no code runs at any gate that must pass. A gate that may be missing shows nothing.
pub fn state(row: &ClaimRow, on: Registers<'_>) -> GateState {
    let aliases = lgate::aliases(on.gates);
    let shown = |g: &ClaimGate| {
        let id = lgate::resolve(on.gates, &aliases, &g.gate);
        let run = id.and_then(|id| on.cited(&id, g));
        let tried = g.liveness.and_then(|d| on.runs.get(d)?.run.verdict);
        Shown {
            verdict: run.and_then(|r| r.verdict),
            live: tried.map(|v| v == GateVerdict::Pass),
            escaped: false,
        }
    };
    let mandatory = || {
        let gates = row.gates.iter();
        gates.filter(|g| row.mandatory_gates.contains(&g.gate))
    };
    let shown: Vec<Shown> = mandatory().map(shown).collect();
    let compared = |id: &String| {
        let Some(oracle) = on.oracles.oracles.get(id) else {
            return false;
        };
        mandatory().any(|g| {
            let gate = lgate::resolve(on.gates, &aliases, &g.gate);
            gate.is_some_and(|gate| oracles::runs_at(oracle, &gate, g.arm.as_deref()).is_ok())
        })
    };
    match GateState::derive(row.implementation, &shown) {
        GateState::Green | GateState::Indeterminate if !named(row).all(compared) => {
            GateState::Ungated
        }
        found => found,
    }
}

/// What is on record for one mandatory gate of a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The verdict of a run that covers the row.
    pub verdict: Option<GateVerdict>,
    /// Whether the planted defect was caught and the honest control passed. `None` when nobody has tried.
    pub live: Option<bool>,
    /// A defect got past this gate, and the repaired gate has not yet caught it. No register holds this yet.
    pub escaped: bool,
}

/// What a row may be cited as. It is worked out and never written down (§65.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateState {
    Ungated,
    Green,
    Refused,
    Revoked,
    Indeterminate,
}

impl GateState {
    pub fn derive(implementation: ImplStatus, gates: &[Shown]) -> Self {
        let any = |f: fn(&Shown) -> bool| gates.iter().any(f);
        if any(|g| g.escaped) {
            Self::Revoked
        } else if any(|g| g.verdict == Some(GateVerdict::Fail) || g.live == Some(false)) {
            Self::Refused
        } else if any(|g| {
            !matches!(
                g.verdict,
                Some(GateVerdict::Pass | GateVerdict::Indeterminate)
            )
        }) || gates.is_empty()
        {
            Self::Ungated
        } else if any(|g| g.verdict == Some(GateVerdict::Indeterminate) || g.live.is_none()) {
            Self::Indeterminate
        } else if implementation == ImplStatus::Implemented {
            Self::Green
        } else {
            Self::Ungated
        }
    }
}
