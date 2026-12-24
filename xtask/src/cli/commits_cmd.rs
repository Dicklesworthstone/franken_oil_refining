//! `lint commits` (RC-13.1): see [`crate::commits`].

use super::{err, opt, print_json, root_of, validate_flags};
use crate::{commits, deps_lint};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;

pub(super) fn lint_commits(args: &[String]) -> i32 {
    let Some((range, flags)) = args
        .split_first()
        .filter(|(range, _)| !range.starts_with('-'))
    else {
        return err(
            "lint commits: which commits? RANGE as `git log` takes it, such as origin/main..HEAD",
        );
    };
    let known = ["--root", "--issues", "--registry"];
    if let Err(code) = validate_flags("lint commits", flags, &known, &[]) {
        return code;
    }
    let root = root_of(flags);
    let read = |flag: &str, default: &str| {
        let path = opt(flags, flag).map_or_else(|| root.join(default), PathBuf::from);
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let git = || {
        let done = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(commits::LOG)
            .args(["--end-of-options", range, "--"])
            .output()
            .map_err(|e| format!("git: {e}"))?;
        if !done.status.success() {
            return Err(String::from_utf8_lossy(&done.stderr).trim().to_owned());
        }
        Ok(String::from_utf8_lossy(&done.stdout).into_owned())
    };
    let texts = read("--issues", commits::LEDGER).and_then(|issues| {
        Ok((
            issues,
            read("--registry", "registries/crates.toml")?,
            git()?,
        ))
    });
    let (issues, registry, log) = match texts {
        Ok(texts) => texts,
        Err(error) => {
            eprintln!("xtask: lint commits: {error}");
            return 5;
        }
    };
    let registry = match deps_lint::parse_registry(&registry) {
        Ok(registry) => registry,
        Err(error) => {
            eprintln!("xtask: lint commits: {}", error.message());
            return error.exit_code();
        }
    };
    let phases: BTreeMap<_, _> = registry
        .crates
        .values()
        .map(|row| (row.name.clone(), row.first.clone()))
        .collect();
    let report = match (commits::read_log(&log), commits::read_beads(&issues)) {
        (Ok(commits), Ok(beads)) => commits::check(&commits, &beads, &phases),
        (Err(error), _) | (_, Err(error)) => return err(&format!("lint commits: {error}")),
    };
    report.rows.iter().for_each(print_json);
    for warning in &report.warnings {
        eprintln!("lint commits: warning: {warning}");
    }
    for finding in &report.findings {
        eprintln!("lint commits: {finding}");
    }
    if report.findings.is_empty() { 0 } else { 8 }
}
