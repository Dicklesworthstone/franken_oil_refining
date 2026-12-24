//! L-GATE, the registry form (BD-086; §71.2 rule 4; R2-cc_3-01): every canonical gate or phase arm in
//! `registries/gates.toml` against the `gate:` labels of the `br` export.
//!
//! §71.2 rule 4: "L-GATE (BD-086) checks every canonical gate or phase arm against a phase-eligible producer in `gate=`
//! or a named scoped disposition … Cited-only rows remain fail-closed." The checks, each a finding with its own lint
//! id:
//! - `gate/unresolved-label`: a bead's `gate:KEY[:ARM]` names no row and no alias (always due);
//! - `gate/unregistered-arm`: the key resolves, but the arm is not registered on its row (always due);
//! - `gate/no-producer`: a target (a row, or one of its arms) that no bead carries;
//! - `gate/late-producer`: carried only by beads whose earliest phase is after the target's;
//! - `gate/one-producer`: carried by more than one phase-eligible bead, after an epic is folded into its own child
//!   (`BD-264` with `BD-264.4`, §71.2 rule 5);
//! - `gate/producer-label`: a producer the register names for a target (§70.17's index) does not carry its label;
//! - `gate/bead-phase`: a carrying bead has no `phase:` label the register's phase grammar reads.
//!
//! A pointer row (`pointer_to`, §66.9's "*Pointer to G-…*") is covered through the row it points at. A row has a row
//! target when it has no arms or has an arm-less index binding; each arm is its own target. A coverage finding is due
//! when its target's phase is at or before the installed milestone; `--all-phases` makes every finding due.
//!
//! What a clean run does not prove: that a producer's work satisfies the predicate (that is the gate's own run and
//! its `GateRunRef`), or L-PRED's binding of acceptance text to the registered predicate (not built yet).

use crate::close_lint::Issue;
use forl_registry::Milestone;
use forl_registry::schemas::{GatePhase, GatePredicate, GatesRows};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// One finding; `due` decides whether it fails the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub lint_id: &'static str,
    pub gate: String,
    pub arm: Option<String>,
    pub beads: Vec<String>,
    pub due: bool,
    pub detail: String,
}

impl Finding {
    pub fn to_json(&self) -> Value {
        json!({"kind": "finding", "rule": "L-GATE", "lint_id": self.lint_id, "gate": self.gate, "arm": self.arm,
               "beads": self.beads, "due": self.due, "detail": self.detail})
    }
}

/// The run: targets checked, how each was covered, the cited-only rows held fail-closed, and the findings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub targets: usize,
    pub covered: usize,
    pub via_pointer: usize,
    pub folded_epics: usize,
    pub held: Vec<String>,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn due(&self) -> usize {
        self.findings.iter().filter(|f| f.due).count()
    }
}

#[derive(Clone, Debug)]
struct Carrier {
    bead: String,
    phase: Option<GatePhase>,
}

/// The canonical id a label key names: a row, an exact alias, or `GATE-<X>` read as `G-<X>` (ADR-006, §66.1).
pub(crate) fn resolve(
    rows: &GatesRows,
    aliases: &BTreeMap<&str, &str>,
    key: &str,
) -> Option<String> {
    if rows.gates.contains_key(key) {
        return Some(key.to_string());
    }
    if let Some(c) = aliases.get(key) {
        return Some((*c).to_string());
    }
    key.strip_prefix("GATE-")
        .map(|rest| format!("G-{rest}"))
        .filter(|g| rows.gates.contains_key(g))
}

/// A bead's earliest phase among its `phase:` labels.
fn bead_phase(issue: &Issue) -> Option<GatePhase> {
    issue
        .labels
        .iter()
        .filter_map(|l| l.strip_prefix("phase:"))
        .filter_map(GatePhase::parse)
        .min_by_key(|p| p.ordinal())
}

/// Drop a carrier whose own child also carries the label: the child is the producer, the epic only aggregates it.
fn fold_epics(carriers: &[Carrier]) -> (Vec<Carrier>, usize) {
    let kept: Vec<Carrier> = carriers
        .iter()
        .filter(|c| {
            !carriers
                .iter()
                .any(|o| o.bead.starts_with(&format!("{}.", c.bead)))
        })
        .cloned()
        .collect();
    let folded = carriers.len() - kept.len();
    (kept, folded)
}

/// Run L-GATE over a parsed register and the `br` issues. `installed` is the current milestone; `all_phases` makes
/// every coverage finding due.
pub fn check(rows: &GatesRows, issues: &[Issue], installed: Milestone, all_phases: bool) -> Report {
    let due_at = GatePhase::Exit(installed).ordinal();
    let is_due = |p: GatePhase| all_phases || p.ordinal() <= due_at;
    let aliases: BTreeMap<&str, &str> = rows
        .gates
        .values()
        .flat_map(|r| r.aliases.iter().map(move |a| (a.as_str(), r.id.as_str())))
        .collect();
    let mut report = Report::default();
    let mut carried: BTreeMap<(String, Option<String>), Vec<Carrier>> = BTreeMap::new();
    let mut by_bead: BTreeMap<&str, &Issue> = BTreeMap::new();
    for issue in issues.iter().filter(|i| !i.bead.is_empty()) {
        by_bead.insert(issue.bead.as_str(), issue);
        let phase = bead_phase(issue);
        for label in issue.labels.iter().filter_map(|l| l.strip_prefix("gate:")) {
            let (key, arm) = match label.split_once(':') {
                Some((k, a)) => (k, Some(a.to_string())),
                None => (label, None),
            };
            let Some(id) = resolve(rows, &aliases, key) else {
                report.findings.push(Finding {
                    lint_id: "gate/unresolved-label",
                    gate: key.to_string(),
                    arm,
                    beads: vec![issue.bead.clone()],
                    due: true,
                    detail: format!(
                        "{} carries `gate:{label}`, and {key} is neither a row nor an alias of registries/gates.toml",
                        issue.bead
                    ),
                });
                continue;
            };
            if let Some(a) = &arm
                && !rows.gates[&id].arms.contains_key(a)
            {
                report.findings.push(Finding {
                    lint_id: "gate/unregistered-arm",
                    gate: id.clone(),
                    arm: arm.clone(),
                    beads: vec![issue.bead.clone()],
                    due: true,
                    detail: format!(
                        "{} carries `gate:{label}`; {id} registers the arms [{}]",
                        issue.bead,
                        rows.gates[&id]
                            .arms
                            .keys()
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                });
                continue;
            }
            carried.entry((id, arm)).or_default().push(Carrier {
                bead: issue.bead.clone(),
                phase,
            });
        }
    }
    let carried_ids: BTreeSet<&str> = carried.keys().map(|(g, _)| g.as_str()).collect();
    for row in rows.gates.values() {
        if matches!(row.predicate, GatePredicate::CitedOnly { .. }) {
            report.held.push(row.id.clone());
        }
        let mut targets: Vec<(Option<&String>, GatePhase, Vec<&String>)> = Vec::new();
        if row.arms.is_empty() || !row.index.is_empty() {
            let producers = row.index.iter().flat_map(|b| &b.producers).collect();
            targets.push((None, row.phase, producers));
        }
        for (arm, b) in &row.arms {
            targets.push((Some(arm), b.phase, b.producers.iter().collect()));
        }
        for (arm, phase, producers) in targets {
            report.targets += 1;
            let due = is_due(phase);
            let key = (row.id.clone(), arm.cloned());
            let carriers = carried.get(&key).cloned().unwrap_or_default();
            let finding = |lint_id, beads: Vec<String>, detail: String| Finding {
                lint_id,
                gate: row.id.clone(),
                arm: arm.cloned(),
                beads,
                due,
                detail,
            };
            let target = match arm {
                Some(a) => format!("{}:{a}", row.id),
                None => row.id.clone(),
            };
            for p in &producers {
                if !carriers.iter().any(|c| &&c.bead == p) {
                    report.findings.push(finding(
                        "gate/producer-label",
                        vec![(*p).clone()],
                        format!(
                            "§70.17 names {p} as {target}'s producer, but {p} does not carry `gate:{target}`{}",
                            if by_bead.contains_key(p.as_str()) {
                                ""
                            } else {
                                " (no issue has that bead id)"
                            }
                        ),
                    ));
                }
            }
            if carriers.is_empty() {
                match &row.pointer_to {
                    Some(p) if carried_ids.contains(p.as_str()) => {
                        report.via_pointer += 1;
                        report.covered += 1;
                    }
                    _ => report.findings.push(finding(
                        "gate/no-producer",
                        producers.iter().map(|p| (*p).clone()).collect(),
                        format!(
                            "no bead carries `gate:{target}` (phase {}){}",
                            phase.as_str(),
                            match &row.pointer_to {
                                Some(p) =>
                                    format!(", and its pointer target {p} has no producer either"),
                                None => String::new(),
                            }
                        ),
                    )),
                }
                continue;
            }
            for c in carriers.iter().filter(|c| c.phase.is_none()) {
                report.findings.push(finding(
                    "gate/bead-phase",
                    vec![c.bead.clone()],
                    format!(
                        "{} carries `gate:{target}` but has no readable `phase:` label",
                        c.bead
                    ),
                ));
            }
            let (kept, folded) = fold_epics(&carriers);
            report.folded_epics += folded;
            let eligible: Vec<&Carrier> = kept
                .iter()
                .filter(|c| c.phase.is_some_and(|p| p.ordinal() <= phase.ordinal()))
                .collect();
            match eligible.len() {
                0 => report.findings.push(finding(
                    "gate/late-producer",
                    kept.iter().map(|c| c.bead.clone()).collect(),
                    format!(
                        "{target} is due at {}; its carriers start later: {}",
                        phase.as_str(),
                        kept.iter()
                            .map(|c| format!(
                                "{} ({})",
                                c.bead,
                                c.phase.map_or("no phase", GatePhase::as_str)
                            ))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                )),
                1 => report.covered += 1,
                _ => report.findings.push(finding(
                    "gate/one-producer",
                    eligible.iter().map(|c| c.bead.clone()).collect(),
                    format!(
                        "{target} has {} phase-eligible producers; exactly one carries a gate (§71.2 rule 4)",
                        eligible.len()
                    ),
                )),
            }
        }
    }
    report
}
