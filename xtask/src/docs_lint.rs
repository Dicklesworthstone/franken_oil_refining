//! `xtask lint docs` (RC-15): README's status block says what the records say, and each repository path that README, CHANGELOG and AGENTS.md
//! name exists.
//!
//! - `docs/no-block`: README has no status block, or more than one;
//! - `docs/edited-block`: the block's text does not have the digest that its first line gives, so somebody changed it by hand;
//! - `docs/stale-block`: the block is as it was written, and the records have moved on since;
//! - `docs/missing-path`: a document names a path that is not there;
//! - `docs/arrived-path`: a path that a document announces for later is there now, so the text and [`ANNOUNCED`] have to change.
//!
//! `--write` puts a fresh block into README. The block names no commit, because a commit cannot contain its own hash.
//!
//! What a clean run does not prove: that any other sentence of the three files is true. A path counts if it is a link, or stands in backticks
//! and begins with a folder or file at the top of the repository. Code blocks are not read. The files have to be a clone's, since a worker of
//! `rch` does not get `planning/`.

use crate::close_lint::Issue;
use crate::goal_lint::Report;
use crate::receipt::blake3_hex;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const DOCS: [&str; 3] = ["README.md", "CHANGELOG.md", "AGENTS.md"];
const BEGIN: &str = "<!-- status:begin blake3:";
const END: &str = "<!-- status:end -->";
/// The paths that a document announces before they are there, and the bead that brings each.
pub const ANNOUNCED: [(&str, &str); 1] = [("registries/verbs.toml", "BD-196")];
/// Paths that a document names in order to say that they are not in this repository. `.gitignore` has both.
pub const OUTSIDE: [&str; 2] = ["crates/.DS_Store", "planning/brenner"];
const PHASES: [&str; 10] = [
    "WK0",
    "M0",
    "M1",
    "M2",
    "M2-PUBLIC",
    "M2-PILOT",
    "M3",
    "M4",
    "M5",
    "M6",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub lint_id: &'static str,
    pub file: String,
    pub detail: String,
}

/// The text between the block's markers. `runs` has the newest verdict of each gate and when it was reached.
pub fn body(issues: &[Issue], goals: &Report, runs: &BTreeMap<String, (String, String)>) -> String {
    let row = |name: &str, chosen: &dyn Fn(&Issue) -> bool| {
        let mut counts = [0usize; 4];
        for issue in issues.iter().filter(|i| chosen(i)) {
            counts[match issue.status.as_str() {
                "closed" => 0,
                "in_progress" => 1,
                "deferred" => 3,
                _ => 2,
            }] += 1;
        }
        let [closed, busy, open, deferred] = counts;
        format!("| {name} | {closed} | {busy} | {open} | {deferred} |\n")
    };
    let of_plan = |i: &Issue| i.bead.starts_with("BD-");
    let phase = |i: &Issue| {
        i.labels
            .iter()
            .find_map(|l| l.strip_prefix("phase:"))
            .unwrap_or("")
            .to_string()
    };
    let mut out = String::from(
        "Worked out from the tracker, `registries/goals.toml` and the gate runs on record by `xtask lint docs --write`. Do not edit it by hand.\n\n\
         | Work items (beads) | Closed | In progress | Open | Deferred |\n|---|---|---|---|---|\n",
    );
    for wanted in PHASES {
        out.push_str(&row(&format!("Plan, phase {wanted}"), &|i| {
            of_plan(i) && phase(i) == wanted
        }));
    }
    if issues
        .iter()
        .any(|i| of_plan(i) && !PHASES.contains(&phase(i).as_str()))
    {
        out.push_str(&row("Plan, no phase", &|i| {
            of_plan(i) && !PHASES.contains(&phase(i).as_str())
        }));
    }
    out.push_str(&row("Plan, all phases", &of_plan));
    out.push_str(&row("[Bridge plan](docs/delivery/bridge_plan.md)", &|i| {
        i.bead.starts_with("RC-")
    }));
    out.push_str("\nNewest run on record of each gate: ");
    if runs.is_empty() {
        out.push_str("none.\n");
    } else {
        let told: Vec<String> = runs
            .iter()
            .map(|(gate, (verdict, when))| format!("{gate} `{verdict}` ({when})"))
            .collect();
        out.push_str(&format!(
            "{}. No other gate has a run on record.\n",
            told.join(", ")
        ));
    }
    out.push_str("\n<details>\n<summary>How far each goal, scenario, bet and anti-goal of the plan has come</summary>\n\n");
    out.push_str(&goals.table());
    out.push_str("\n</details>\n");
    out
}

/// README around its block: what stands before it, the digest that the block gives, its text, and what stands after it.
fn cut(readme: &str) -> Option<[&str; 4]> {
    let (before, rest) = readme.split_once(BEGIN)?;
    let (digest, rest) = rest.split_once(" -->\n")?;
    let (body, after) = rest.split_once(END)?;
    (!rest.contains(BEGIN) && !after.contains(END)).then_some([before, digest, body, after])
}

/// README with `body` in its block.
pub fn with_block(readme: &str, body: &str) -> Option<String> {
    let [before, _, _, after] = cut(readme)?;
    Some(format!(
        "{before}{BEGIN}{} -->\n{body}{END}{after}",
        blake3_hex(body.as_bytes())
    ))
}

pub fn check_block(readme: &str, fresh: &str) -> Option<Finding> {
    let find = |lint_id, detail: String| {
        Some(Finding {
            lint_id,
            file: DOCS[0].to_string(),
            detail,
        })
    };
    let Some([_, digest, body, _]) = cut(readme) else {
        return find(
            "docs/no-block",
            format!("README needs one block from `{BEGIN}…` to `{END}`"),
        );
    };
    if digest != blake3_hex(body.as_bytes()) {
        return find(
            "docs/edited-block",
            "the status block was changed by hand; `xtask lint docs --write` makes it again".into(),
        );
    }
    if body == fresh {
        return None;
    }
    let differs = body
        .lines()
        .zip(fresh.lines())
        .find(|(old, new)| old != new);
    let told = differs.map_or("one of the two is longer".into(), |(old, new)| {
        format!("`{old}` is now `{new}`")
    });
    find(
        "docs/stale-block",
        format!("the records have moved on: {told}"),
    )
}

/// The repository paths that a document names. `top` has the names at the top of the repository.
pub fn paths(text: &str, top: &BTreeSet<String>) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut code = false;
    for line in text.lines() {
        if line.trim_start_matches(['>', ' ']).starts_with("```") {
            code = !code;
            continue;
        }
        if code {
            continue;
        }
        for rest in line.split("](").skip(1) {
            let target = rest.split([')', '#']).next().unwrap_or("");
            if !target.is_empty() && !target.contains(':') {
                found.insert(target.trim_end_matches('/').to_string());
            }
        }
        for word in line.split('`').skip(1).step_by(2) {
            let word = match word.rsplit_once(':') {
                Some((path, at)) if at.bytes().all(|b| b.is_ascii_digit() || b == b'-') => path,
                _ => word,
            }
            .trim_end_matches('/');
            let plain =
                !word.contains([' ', '<', '>', '…', '{', '}', '$', '~', '|', '=', '\\', ':']);
            if plain
                && word
                    .split('/')
                    .next()
                    .is_some_and(|first| top.contains(first))
            {
                found.insert(word.to_string());
            }
        }
    }
    found
}

/// Whether `path`, whose names may have a `*` in them, is below `root`.
pub fn exists(root: &Path, path: &str) -> bool {
    let (name, rest) = path
        .split_once('/')
        .map_or((path, None), |(name, rest)| (name, Some(rest)));
    let goes_on = |at: PathBuf| rest.map_or(at.exists(), |rest| exists(&at, rest));
    let Some((head, tail)) = name.split_once('*') else {
        return goes_on(root.join(name));
    };
    std::fs::read_dir(root).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let found = entry.file_name().to_string_lossy().into_owned();
            // Only the outer parts of the name are compared, if it has more than one `*`.
            found.len() + 1 >= name.len()
                && found.starts_with(head)
                && found.ends_with(tail.rsplit('*').next().unwrap_or(tail))
                && goes_on(entry.path())
        })
    })
}

/// Look at the paths of one document.
pub fn check_paths(root: &Path, file: &str, text: &str, top: &BTreeSet<String>) -> Vec<Finding> {
    paths(text, top)
        .into_iter()
        .filter(|path| !OUTSIDE.contains(&path.as_str()))
        .filter_map(|path| {
            let announced = ANNOUNCED.iter().find(|(name, _)| *name == path);
            let (lint_id, detail) = match (exists(root, &path), announced) {
                (false, None) => (
                    "docs/missing-path",
                    format!("{file} names {path}, and it is not there"),
                ),
                (true, Some((_, bead))) => (
                    "docs/arrived-path",
                    format!("{file} announces {path} for {bead}, and it is there now"),
                ),
                _ => return None,
            };
            Some(Finding {
                lint_id,
                file: file.to_string(),
                detail,
            })
        })
        .collect()
}

/// Check, or with `write` make the block again first. `docs` is the folder of the three documents and `root` the repository. Returns the exit code:
/// 0 clean, 8 a finding, 2 or 5 for an input that cannot be read.
pub fn run(root: &Path, docs: &Path, inputs: &crate::goal_lint::Inputs, write: bool) -> i32 {
    match look(root, docs, inputs, write) {
        Ok(findings) => {
            for f in &findings {
                eprintln!("xtask: lint docs: {}: {}", f.lint_id, f.detail);
                println!(
                    "{}",
                    json!({"kind": "finding", "lint_id": f.lint_id, "file": f.file, "detail": f.detail})
                );
            }
            let code = if findings.is_empty() { 0 } else { 8 };
            println!(
                "{}",
                json!({"kind": "summary", "documents": DOCS, "findings": findings.len(), "exit": code})
            );
            code
        }
        Err((code, told)) => {
            eprintln!("xtask: lint docs: {told}");
            code
        }
    }
}

fn look(
    root: &Path,
    docs: &Path,
    inputs: &crate::goal_lint::Inputs,
    write: bool,
) -> Result<Vec<Finding>, (i32, String)> {
    let read = |path: PathBuf| {
        std::fs::read_to_string(&path).map_err(|e| (5, format!("{}: {e}", path.display())))
    };
    let goals = crate::goal_lint::read_and_check(inputs)?;
    let issues = crate::close_lint::parse_issues(&read(inputs.issues.clone())?)?;
    let runs =
        crate::goal_lint::newest(&crate::goal_lint::runs_below(&inputs.runs)?, &inputs.gates);
    let fresh = body(&issues, &goals, &runs);
    let mut readme = read(docs.join(DOCS[0]))?;
    if write && let Some(new) = with_block(&readme, &fresh) {
        std::fs::write(docs.join(DOCS[0]), &new).map_err(|e| (5, format!("README.md: {e}")))?;
        readme = new;
    }
    let mut findings: Vec<Finding> = check_block(&readme, &fresh).into_iter().collect();
    let top = std::fs::read_dir(root)
        .map_err(|e| (5, format!("{}: {e}", root.display())))?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    for file in DOCS {
        findings.extend(check_paths(root, file, &read(docs.join(file))?, &top));
    }
    Ok(findings)
}
