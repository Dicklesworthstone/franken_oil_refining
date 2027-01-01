//! `lint gates` (BD-086), and how it and `check-forl-claims` read their files.

use super::{err, opt, print_json, root_of, validate_flags};
use crate::gate_lint::{check, finding_json};
use forl_registry::schemas::{Gates, GatesRows, Milestones, MilestonesRows, admit_gates};
use forl_registry::{Milestone, RegistryError, RegistrySchema};
use serde_json::json;
use std::path::{Path, PathBuf};

/// An exit code with the line that says why.
pub(super) type Stop = (i32, String);

pub(super) fn refused(error: &RegistryError) -> Stop {
    let line = json!({"kind": "refused", "code": 902, "subcase": "registry_load_rejected", "lint_id": error.lint_id(),
                      "row": error.row, "detail": error.detail});
    print_json(&line);
    (5, error.diagnostic())
}

pub(super) fn bytes(name: &str, path: &Path) -> Result<Vec<u8>, Stop> {
    forl_store::read_registry_file(name, path).map_err(|e| (5, e.to_string()))
}

pub(super) fn load<S: RegistrySchema>(path: &Path) -> Result<S::Rows, Stop> {
    S::parse(&bytes(S::NAME, path)?).map_err(|e| refused(&e))
}

pub(super) fn text(path: &Path) -> Result<String, Stop> {
    std::fs::read_to_string(path).map_err(|e| (5, format!("{}: {e}", path.display())))
}

/// The files that a command names, or their places below the root.
pub(super) struct Files<'a> {
    pub(super) args: &'a [String],
    pub(super) root: PathBuf,
}

impl<'a> Files<'a> {
    pub(super) fn new(args: &'a [String]) -> Self {
        Self {
            args,
            root: root_of(args),
        }
    }

    pub(super) fn at(&self, flag: &str, default: &str) -> PathBuf {
        opt(self.args, flag).map_or_else(|| self.root.join(default), PathBuf::from)
    }

    /// The gate register, held against the phases of its owner crates (INV-VV-06).
    pub(super) fn gates(&self) -> Result<(GatesRows, MilestonesRows), Stop> {
        let gates = load::<Gates>(&self.at("--gates", "registries/gates.toml"))?;
        let milestones = load::<Milestones>(&self.root.join("registries/milestones.toml"))?;
        admit_gates(&gates, &milestones).map_err(|e| refused(&e))?;
        Ok((gates, milestones))
    }

    pub(super) fn issues(&self) -> Result<String, Stop> {
        text(&self.at("--issues", ".beads/issues.jsonl"))
    }
}

pub(super) fn end(name: &str, done: Result<i32, Stop>) -> i32 {
    done.unwrap_or_else(|(code, why)| {
        eprintln!("xtask: {name}: {why}");
        code
    })
}

/// L-GATE over the register and the tracker. Exit 8 when a finding is due at the installed milestone.
pub(super) fn lint_gates(args: &[String]) -> i32 {
    let known = ["--root", "--gates", "--issues", "--installed"];
    if let Err(code) = validate_flags("lint gates", args, &known, &["--all-phases"]) {
        return code;
    }
    let installed = opt(args, "--installed").map(|p| Milestone::parse(&p).ok_or(p));
    if let Some(Err(p)) = &installed {
        return err(&format!("lint gates: {p:?} is not a milestone"));
    }
    let run = || {
        let files = Files::new(args);
        let (gates, milestones) = files.gates()?;
        let installed = installed.and_then(Result::ok).unwrap_or(milestones.current);
        let issues = crate::close_lint::parse_issues(&files.issues()?)?;
        let all_phases = args.iter().any(|a| a == "--all-phases");
        let report = check(&gates, &issues, installed, all_phases);
        for f in &report.findings {
            print_json(&finding_json(f));
        }
        let code = if report.due() > 0 { 8 } else { 0 };
        print_json(
            &json!({"kind": "summary", "rule": "L-GATE", "installed": installed.as_str(),
                    "all_phases": all_phases, "gates": gates.gates.len(), "targets": report.targets,
                    "covered": report.covered, "via_pointer": report.via_pointer,
                    "folded_epics": report.folded_epics, "held": report.held,
                    "findings": report.findings.len(), "due_findings": report.due(), "exit": code}),
        );
        Ok(code)
    };
    end("lint gates", run())
}
