//! `check-forl-claims` (BD-086) and `select-closure` (BD-281): they read the files, and `forl-vv` judges them. Built with the
//! feature `vv`.

use super::gates_cmd::{Files, Stop, bytes, end, load, refused, text};
use super::{multi, opt, print_json, validate_flags};
use crate::gate_lint::{check, finding_json};
use forl_registry::RegistrySchema;
use forl_registry::schemas::{
    Crates, GateRunRows, GateRuns, GateVerdict, GatesRows, Oracles, RunRecord, admit_oracles,
    read_claims,
};
use forl_types::Digest32;
use forl_vv::claims::{self, GateState, Registers};
use forl_vv::lpred;
use forl_vv::selection::{self, Evidence};
use forl_vv::{Fault, odds, runs};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// A finding of the other registry lints as a line of JSON.
pub(super) fn fault_json(f: &Fault) -> Value {
    json!({"kind": "finding", "lint_id": f.lint_id, "row": f.row, "detail": f.detail})
}

/// `--import FILE=DIGEST`: take the records that the file of runs lacks to its end. Bytes that differ from the digest are 505,
/// and a statistical gate whose chances nobody declared is 715. The file only grows, so nothing that L-PRED refuses goes in.
fn import(
    files: &Files<'_>,
    gates: &GatesRows,
    on_file: &GateRunRows,
    path: &Path,
) -> Result<i32, Stop> {
    let stop = |source: &str, code: u16, subcase: &str, exit: i32, detail: String| {
        print_json(
            &json!({"kind": "refused", "code": code, "subcase": subcase, "row": source, "detail": detail}),
        );
        Err((exit, format!("{source}: {detail}")))
    };
    let mut records = Vec::new();
    for named in multi(files.args, "--import") {
        let (source, digest) = named
            .rsplit_once('=')
            .and_then(|(s, d)| Some((s, d.parse::<Digest32>().ok()?)))
            .ok_or((2, format!("--import {named}: want FILE=BLAKE3")))?;
        let record = bytes(source, &files.root.join(source))?;
        let found = Digest32::of_content(&record);
        if found != digest {
            let what = format!("wanted {digest}, found {found}");
            return stop(source, 505, "digest_mismatch", 8, what);
        }
        let record = String::from_utf8(record).map_err(|e| (2, format!("{source}: {e}")))?;
        let gate = RunRecord::read(&record).ok().map(|r| r.gate);
        let row = gate.and_then(|g| gates.gates.get(&g));
        if let Some(Err(r)) = row.map(|row| odds::may_run(row, odds::declared(&record))) {
            let (code, exit) = (r.code().value(), i32::from(r.exit().value()));
            return stop(
                source,
                code,
                r.subcase().unwrap_or_default(),
                exit,
                r.what().into(),
            );
        }
        records.push((source.to_string(), record));
    }
    let more = runs::additions(on_file, &records).map_err(|e| (2, e))?;
    let whole = text(path)? + &more;
    let after = GateRuns::parse(whole.as_bytes()).map_err(|e| refused(&e))?;
    let faults = lpred::runs(gates, &after);
    if !faults.is_empty() {
        faults.iter().for_each(|f| print_json(&fault_json(f)));
        return Err((8, "nothing was taken in".into()));
    }
    if !more.is_empty() {
        std::fs::write(path, whole).map_err(|e| (5, format!("{}: {e}", path.display())))?;
    }
    print_json(
        &json!({"kind": "summary", "rule": "import", "runs_before": on_file.runs.len(),
                "runs_after": after.runs.len(), "exit": 0}),
    );
    Ok(0)
}

/// L-GATE, L-PRED and the claim rows: the claims, the runs on file and the beads against the registers. Exit 8 on any finding.
pub(super) fn check_forl_claims(args: &[String]) -> i32 {
    let known = [
        "--root",
        "--gates",
        "--claims",
        "--runs",
        "--issues",
        "--before",
        "--import",
        "--oracles",
    ];
    if let Err(code) = validate_flags("check-forl-claims", args, &known, &["--json"]) {
        return code;
    }
    let run = || {
        let files = Files::new(args);
        let (gates, milestones) = files.gates()?;
        let runs_file = files.at("--runs", "registries/gate_runs.toml");
        let on_file = load::<GateRuns>(&runs_file)?;
        if args.iter().any(|a| a == "--import") {
            return import(&files, &gates, &on_file, &runs_file);
        }
        let rows = bytes("forl-claims", &files.at("--claims", "forl-claims.json"))?;
        let rows = read_claims(&rows).map_err(|e| refused(&e))?;
        let crates = load::<Crates>(&files.root.join("registries/crates.toml"))?;
        let oracles = load::<Oracles>(&files.at("--oracles", "registries/oracles.toml"))?;
        admit_oracles(&oracles, &milestones).map_err(|e| refused(&e))?;
        let on = Registers {
            gates: &gates,
            runs: &on_file,
            crates: &crates,
            milestones: &milestones,
            oracles: &oracles,
            ceilings: &BTreeMap::new(),
        };
        let mut faults = claims::check(&rows, on);
        faults.extend(odds::check(&gates));
        faults.extend(lpred::runs(&gates, &on_file));
        faults.extend(lpred::oracles(&gates, &oracles));
        if let Some(before) = opt(args, "--before") {
            let before = load::<GateRuns>(Path::new(&before))?;
            faults.extend(runs::lost(&before, &on_file).into_iter().map(|row| Fault {
                lint_id: "gate_runs/append-only",
                row: row.source.clone(),
                detail: "this run stood in the file and is gone or changed".into(),
            }));
        }
        let issues = files.issues()?;
        let producers = check(
            &gates,
            &crate::close_lint::parse_issues(&issues)?,
            milestones.current,
            false,
        );
        for f in producers.findings.iter().filter(|f| f.due) {
            print_json(&finding_json(f));
        }
        let beads = lpred::beads(&issues).map_err(|e| (2, e))?;
        let copies = lpred::acceptance(&gates, &beads);
        faults.extend(copies.faults);
        let schedules = lpred::schedules(&oracles, &beads);
        faults.extend(schedules.faults);
        if args.iter().any(|a| a == "--json") {
            for row in &rows {
                let bound: Vec<String> = row
                    .gates
                    .iter()
                    .map(|g| {
                        g.arm
                            .as_ref()
                            .map_or(g.gate.clone(), |a| format!("{}:{a}", g.gate))
                    })
                    .collect();
                print_json(
                    &json!({"kind": "row", "row": row.key(), "gates": bound, "owners": row.owner_crates,
                            "state": format!("{:?}", claims::state(row, on))}),
                );
            }
        }
        for f in &faults {
            print_json(&fault_json(f));
        }
        let findings = faults.len() + producers.due();
        let code = if findings == 0 { 0 } else { 8 };
        print_json(
            &json!({"kind": "summary", "rule": "G-VV-RGR-01", "rows": rows.len(), "runs": on_file.runs.len(),
                    "green": rows.iter().filter(|r| claims::state(r, on) == GateState::Green).count(),
                    "copies_judged": copies.judged, "own_words": copies.unjudged.len(),
                    "oracles": oracles.oracles.len(), "schedules_judged": schedules.judged, "schedules_passed_over": schedules.passed_over,
                    "findings": findings, "exit": code}),
        );
        Ok(code)
    };
    end("check-forl-claims", run())
}

/// Decide which core closure FORL builds on, and write the records beside the hosts' own. Exit 0 for a pass, 6 while a host has
/// not shown everything, 8 for a failure. A slice that may not be admitted is 8 too, and nothing is written.
pub(super) fn select_closure(args: &[String]) -> i32 {
    let known = [
        "--root",
        "--evidence",
        "--lock",
        "--dispositions",
        "--gates",
    ];
    if let Err(code) = validate_flags("select-closure", args, &known, &[]) {
        return code;
    }
    let run = || {
        let files = Files::new(args);
        let (gates, _) = files.gates()?;
        let folder = files.at("--evidence", "evidence/BD-281");
        let lock = text(&files.at("--lock", crate::stack_lock::FILE))?;
        let dispositions = files.at("--dispositions", "evidence/BD-040/disposition.jsonl");
        let mut runs = BTreeMap::new();
        for host in selection::HOSTS {
            let there = ["gate.jsonl", "clauses.jsonl"].map(|f| folder.join(host).join(f));
            let there = there.iter().filter(|f| f.is_file()).map(|f| text(f));
            runs.insert(host.to_string(), there.collect::<Result<Vec<_>, _>>()?);
        }
        let selected = selection::select(Evidence {
            lock: &lock,
            dispositions: &text(&dispositions)?,
            runs: &runs,
        })
        .map_err(|e| (2, e))?;
        for f in &selected.faults {
            print_json(&fault_json(f));
        }
        let verdict = selected.verdict();
        let code = match verdict {
            _ if !selected.faults.is_empty() => 8,
            GateVerdict::Pass => 0,
            GateVerdict::Pending => 6,
            _ => 8,
        };
        if selected.faults.is_empty() {
            for (file, record) in selected.records(&gates).map_err(|e| (2, e))? {
                let to = folder.join(file);
                std::fs::write(&to, record).map_err(|e| (5, format!("{}: {e}", to.display())))?;
            }
        }
        print_json(
            &json!({"kind": "summary", "rule": "G-SUB-RESOLVE", "verdict": format!("{verdict:?}"),
                    "path": selected.route.as_str(), "exit": code}),
        );
        Ok(code)
    };
    end("select-closure", run())
}
