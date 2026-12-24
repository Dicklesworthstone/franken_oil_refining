//! `xtask lint goals` (RC-14): every goal, scenario, bet and anti-goal of the plan's Part I against `registries/goals.toml`, the `br` export
//! and `registries/gates.toml`.
//!
//! Each finding has its own lint id and names the row:
//! - `goals/missing-row`: the plan's Part I has an id that the register lacks;
//! - `goals/unknown-row`: the register has an id that the plan's Part I lacks;
//! - `goals/unknown-bead`: a row names a bead that the tracker lacks;
//! - `goals/unknown-gate`: a row names a gate, or an arm of one, that the gate register lacks;
//! - `goals/gate-without-bead`: no bead of the row carries the gate as its `gate:` label, so nobody in the row runs it;
//! - `goals/overclaimed`: the row claims more than the records show.
//!
//! The state that the records show is the highest of §1.8's four that applies:
//! - `scored`: the row names gates, and for each of them the newest run on record passes and carries the registered predicate's digest;
//! - `slice_landed`: a bead of the row is closed (its close-time evidence is `xtask lint close-reasons`' check) or carries `slice:landed`;
//! - `gated`: a gate of the row has a registered predicate; one that is cited only fails closed and does not count;
//! - `designed`: the rest.
//!
//! What a clean run does not prove: that a bead's work meets the goal, that its evidence is good, or that a gate still passes at this commit.

use crate::close_lint::Issue;
use crate::gate_lint::resolve;
use forl_registry::schemas::{GatePredicate, GatesRows, GoalState, GoalsRows};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The families of ids that the plan's Part I tables define.
const FAMILIES: [&str; 4] = ["GOAL", "NS", "BET", "ANTIGOAL"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub lint_id: &'static str,
    pub row: String,
    pub detail: String,
}

/// The id at the start of a table's first cell: `**GOAL-14** (new)` is GOAL-14. A cell that begins like an id and is none is an error, since a
/// goal that this cannot read must not pass for no goal.
fn id_of(cell: &str) -> Result<Option<String>, String> {
    let cell = cell.trim_start_matches(['*', '`', '~', ' ']);
    if !FAMILIES.iter().any(|family| {
        cell.strip_prefix(family)
            .is_some_and(|rest| rest.starts_with('-'))
    }) {
        return Ok(None);
    }
    let id: String = cell
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    if forl_registry::schemas::is_goal_id(&id) {
        Ok(Some(id))
    } else {
        Err(format!(
            "the plan's Part I has a row that begins with {cell:?}, and that is no id"
        ))
    }
}

/// One row as the records show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: String,
    pub statement: String,
    pub phase: &'static str,
    pub claimed: GoalState,
    pub derived: GoalState,
    /// Each bead with its tracker status; one that the tracker lacks has none.
    pub beads: Vec<(String, Option<String>)>,
    /// Each gate, and whether its newest run on record passes.
    pub gates: Vec<(String, bool)>,
    /// How many of these gates the plan only cites. They have no predicate and cannot pass yet.
    pub cited_only: usize,
    pub so_far: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub lines: Vec<Line>,
    pub findings: Vec<Finding>,
}

/// The ids of the plan's Part I tables: how the first cell of a row begins. A plan without Part I, or with a family missing from it, is
/// an error, so a plan that this cannot read never passes for one without goals.
pub fn plan_ids(plan: &str) -> Result<BTreeSet<String>, String> {
    let part = |line: &str, name: &str| {
        line.strip_prefix("# PART ")
            .and_then(|rest| rest.split_whitespace().next())
            .is_some_and(|word| word == name)
    };
    let ids: BTreeSet<String> = plan
        .lines()
        .skip_while(|line| !part(line, "I"))
        .take_while(|line| !part(line, "II"))
        .filter_map(|line| line.strip_prefix('|')?.split('|').next())
        .map(str::trim)
        .filter_map(|cell| id_of(cell).transpose())
        .collect::<Result<_, _>>()?;
    for family in FAMILIES {
        if !ids.iter().any(|id| {
            id.strip_prefix(family)
                .is_some_and(|rest| rest.starts_with('-'))
        }) {
            return Err(format!("the plan's Part I has no {family}- row"));
        }
    }
    Ok(ids)
}

/// The newest run among `runs` of each gate, as `GATE` or `GATE:ARM`: its verdict and when it ended. A run counts only if `xtask lint
/// gate-ref` accepts it, which ties it to the registered predicate and arm.
pub fn newest(runs: &[Value], gates: &Path) -> BTreeMap<String, (String, String)> {
    let mut newest: BTreeMap<String, (&str, &str)> = BTreeMap::new();
    for run in runs {
        let (Some(gate), Some(finished)) =
            (run["gate"].as_str(), run["window"]["finished_utc"].as_str())
        else {
            continue;
        };
        if run["kind"] != "gate_run_ref" || crate::roster::verify_gate_run_ref(run, gates).is_err()
        {
            continue;
        }
        let key = match run["arm"].as_str() {
            Some(arm) => format!("{gate}:{arm}"),
            None => gate.to_string(),
        };
        let run = (finished, run["verdict"].as_str().unwrap_or("none"));
        let last = newest.entry(key).or_insert(run);
        // At the same second a failure counts.
        if (run.0, run.1 != "pass") > (last.0, last.1 != "pass") {
            *last = run;
        }
    }
    newest
        .into_iter()
        .map(|(key, (finished, verdict))| (key, (verdict.to_string(), finished.to_string())))
        .collect()
}

/// The gates whose newest run passes.
pub fn passed(runs: &[Value], gates: &Path) -> BTreeSet<String> {
    newest(runs, gates)
        .into_iter()
        .filter(|(_, (verdict, _))| verdict == "pass")
        .map(|(key, _)| key)
        .collect()
}

pub fn check(
    goals: &GoalsRows,
    plan: &BTreeSet<String>,
    gates: &GatesRows,
    issues: &[Issue],
    passed: &BTreeSet<String>,
) -> Report {
    let mut report = Report::default();
    let mut find = |lint_id, row: &str, detail: String| {
        report.findings.push(Finding {
            lint_id,
            row: row.to_string(),
            detail,
        });
    };
    for id in plan {
        if !goals.goals.iter().any(|g| &g.id == id) {
            find(
                "goals/missing-row",
                id,
                format!("the plan's Part I has {id}, and registries/goals.toml has no row for it"),
            );
        }
    }
    let beads: BTreeMap<&str, &Issue> = issues
        .iter()
        .filter(|i| !i.bead.is_empty())
        .map(|i| (i.bead.as_str(), i))
        .collect();
    let aliases: BTreeMap<&str, &str> = gates
        .gates
        .values()
        .flat_map(|r| r.aliases.iter().map(move |a| (a.as_str(), r.id.as_str())))
        .collect();
    let carries = |issue: &Issue, wanted: &str| {
        issue
            .labels
            .iter()
            .filter_map(|l| l.strip_prefix("gate:"))
            .any(|label| {
                let (key, arm) = label
                    .split_once(':')
                    .map_or((label, None), |(k, a)| (k, Some(a)));
                resolve(gates, &aliases, key).is_some_and(|id| match arm {
                    Some(arm) => format!("{id}:{arm}") == wanted,
                    None => id == wanted,
                })
            })
    };
    for goal in &goals.goals {
        let id = goal.id.as_str();
        if !plan.contains(id) {
            find(
                "goals/unknown-row",
                id,
                format!("registries/goals.toml has {id}, and the plan's Part I does not"),
            );
        }
        let own: Vec<(&String, Option<&&Issue>)> = goal
            .beads
            .iter()
            .map(|b| (b, beads.get(b.as_str())))
            .collect();
        for (bead, _) in own.iter().filter(|(_, issue)| issue.is_none()) {
            find(
                "goals/unknown-bead",
                id,
                format!("{id} names {bead}, and the tracker has no such bead"),
            );
        }
        let (mut registered, mut cited_only) = (false, 0);
        for gate in &goal.gates {
            let (key, arm) = gate
                .split_once(':')
                .map_or((gate.as_str(), None), |(k, a)| (k, Some(a)));
            let row = gates
                .gates
                .get(key)
                .filter(|row| arm.is_none_or(|arm| row.arms.contains_key(arm)));
            let Some(row) = row else {
                find(
                    "goals/unknown-gate",
                    id,
                    format!("{id} names {gate}, and registries/gates.toml has no such gate or arm"),
                );
                continue;
            };
            let has_predicate = matches!(row.predicate, GatePredicate::Registered { .. });
            registered |= has_predicate;
            cited_only += usize::from(!has_predicate);
            if !own
                .iter()
                .any(|(_, issue)| issue.is_some_and(|i| carries(i, gate)))
            {
                find(
                    "goals/gate-without-bead",
                    id,
                    format!("{id} names {gate}, and none of its beads carries `gate:{gate}`"),
                );
            }
        }
        let landed = own.iter().any(|(_, issue)| {
            issue.is_some_and(|i| {
                i.status == "closed" || i.labels.iter().any(|l| l == "slice:landed")
            })
        });
        let derived = if !goal.gates.is_empty() && goal.gates.iter().all(|g| passed.contains(g)) {
            GoalState::Scored
        } else if landed {
            GoalState::SliceLanded
        } else if registered {
            GoalState::Gated
        } else {
            GoalState::Designed
        };
        if goal.state > derived {
            find(
                "goals/overclaimed",
                id,
                format!(
                    "{id} claims `{}`, and its records show `{}`",
                    goal.state.as_str(),
                    derived.as_str()
                ),
            );
        }
        report.lines.push(Line {
            id: goal.id.clone(),
            statement: goal.statement.clone(),
            phase: goal.phase.as_str(),
            claimed: goal.state,
            derived,
            beads: own
                .iter()
                .map(|(b, issue)| ((*b).clone(), issue.map(|i| i.status.clone())))
                .collect(),
            gates: goal
                .gates
                .iter()
                .map(|g| (g.clone(), passed.contains(g)))
                .collect(),
            cited_only,
            so_far: goal.so_far.clone(),
        });
    }
    report
}

impl Line {
    fn closed(&self) -> usize {
        self.beads
            .iter()
            .filter(|(_, status)| status.as_deref() == Some("closed"))
            .count()
    }

    fn to_json(&self, findings: &[Finding]) -> Value {
        let ids: Vec<&str> = findings
            .iter()
            .filter(|f| f.row == self.id)
            .map(|f| f.lint_id)
            .collect();
        json!({"kind": "goal", "row": self.id, "phase": self.phase, "claimed": self.claimed.as_str(), "state": self.derived.as_str(),
               "beads": self.beads.iter().map(|(b, s)| json!({"bead": b, "status": s})).collect::<Vec<_>>(),
               "gates": self.gates.iter().map(|(g, p)| json!({"gate": g, "passed": p})).collect::<Vec<_>>(),
               "verdict": if ids.is_empty() { "ok" } else { "finding" }, "findings": ids})
    }
}

impl Report {
    fn count(&self, state: GoalState) -> usize {
        self.lines.iter().filter(|l| l.derived == state).count()
    }

    /// The status table, for README and reports: the same bytes from the same records on every host.
    pub fn table(&self) -> String {
        let mut out = String::from(
            "| Id | What is asked for | First proof | State | Beads closed | Gates passed |\n|---|---|---|---|---|---|\n",
        );
        for line in &self.lines {
            let gates = if line.gates.is_empty() {
                "no gate".to_string()
            } else {
                let passed = line.gates.iter().filter(|(_, p)| *p).count();
                match line.cited_only {
                    0 => format!("{passed} of {}", line.gates.len()),
                    n => format!("{passed} of {}; {n} without a predicate", line.gates.len()),
                }
            };
            let state = match (line.derived, &line.so_far) {
                (GoalState::SliceLanded | GoalState::Scored, Some(said)) => {
                    format!("{}: {said}", line.derived.as_str().replace('_', " "))
                }
                (GoalState::SliceLanded, None) => "slice landed, not described yet".into(),
                _ => line.derived.as_str().to_string(),
            };
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} of {} | {gates} |\n",
                line.id,
                line.statement,
                line.phase,
                state,
                line.closed(),
                line.beads.len()
            ));
        }
        out.push_str(&format!(
            "\n{} rows: {} scored, {} with a slice landed, {} with a gate but no slice, {} with neither. No gate decides {} of them.\n",
            self.lines.len(),
            self.count(GoalState::Scored),
            self.count(GoalState::SliceLanded),
            self.count(GoalState::Gated),
            self.count(GoalState::Designed),
            self.lines.iter().filter(|l| l.gates.is_empty()).count()
        ));
        out
    }
}

/// The files that `xtask lint goals` reads.
pub struct Inputs {
    pub goals: PathBuf,
    pub gates: PathBuf,
    pub issues: PathBuf,
    pub plan: PathBuf,
    /// The folder whose `gate_run_ref*.json` files, at any depth, are the gate runs on record.
    pub runs: PathBuf,
}

/// Every `gate_run_ref*.json` below `folder`. One that is not JSON is an error; a folder that is not there holds no run.
pub fn runs_below(folder: &Path) -> Result<Vec<Value>, (i32, String)> {
    let mut found = Vec::new();
    let mut open = vec![folder.to_path_buf()];
    while let Some(dir) = open.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && dir == folder => break,
            Err(e) => return Err((5, format!("{}: {e}", dir.display()))),
        };
        for entry in entries {
            let entry = entry.map_err(|e| (5, format!("{}: {e}", dir.display())))?;
            let kind = entry
                .file_type()
                .map_err(|e| (5, format!("{}: {e}", entry.path().display())))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if kind.is_dir() {
                open.push(entry.path());
            } else if name.starts_with("gate_run_ref") && name.ends_with(".json") {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    found
        .iter()
        .map(|path| {
            let text = std::fs::read_to_string(path)
                .map_err(|e| (5, format!("{}: {e}", path.display())))?;
            serde_json::from_str(&text).map_err(|e| (2, format!("{}: {e}", path.display())))
        })
        .collect()
}

/// Read the files and check them.
pub fn read_and_check(inputs: &Inputs) -> Result<Report, (i32, String)> {
    use forl_registry::RegistrySchema;
    let text = |path: &Path| {
        std::fs::read_to_string(path)
            .map_err(|e| (5, format!("unreadable {}: {e}", path.display())))
    };
    let register = |name: &str, path: &Path| {
        forl_store::read_registry_file(name, path).map_err(|e| (5, e.to_string()))
    };
    let goals = forl_registry::schemas::Goals::parse(&register("goals", &inputs.goals)?)
        .map_err(|e| (5, e.diagnostic()))?;
    let gates = forl_registry::schemas::Gates::parse(&register("gates", &inputs.gates)?)
        .map_err(|e| (5, e.diagnostic()))?;
    let issues = crate::close_lint::parse_issues(&text(&inputs.issues)?)
        .map_err(|(code, e)| (code, format!("{}: {e}", inputs.issues.display())))?;
    let plan = plan_ids(&text(&inputs.plan)?)
        .map_err(|e| (2, format!("{}: {e}", inputs.plan.display())))?;
    let passed = passed(&runs_below(&inputs.runs)?, &inputs.gates);
    Ok(check(&goals, &plan, &gates, &issues, &passed))
}

/// Print the report and return the exit code: 0 clean, 8 a finding, 2 or 5 as [`read_and_check`] says. With `table`, standard output holds the
/// status table alone and the findings go to standard error.
pub fn run(inputs: &Inputs, table: bool) -> i32 {
    let report = match read_and_check(inputs) {
        Ok(report) => report,
        Err((code, msg)) => {
            eprintln!("xtask: lint goals: {msg}");
            return code;
        }
    };
    let code = if report.findings.is_empty() { 0 } else { 8 };
    for f in &report.findings {
        eprintln!("xtask: lint goals: {}: {}", f.lint_id, f.detail);
    }
    if table {
        print!("{}", report.table());
        return code;
    }
    for line in &report.lines {
        println!("{}", line.to_json(&report.findings));
    }
    for f in &report.findings {
        println!(
            "{}",
            json!({"kind": "finding", "lint_id": f.lint_id, "row": f.row, "detail": f.detail})
        );
    }
    println!(
        "{}",
        json!({"kind": "summary", "rows": report.lines.len(), "scored": report.count(GoalState::Scored),
               "slice_landed": report.count(GoalState::SliceLanded), "gated": report.count(GoalState::Gated),
               "designed": report.count(GoalState::Designed), "findings": report.findings.len(), "exit": code})
    );
    code
}
