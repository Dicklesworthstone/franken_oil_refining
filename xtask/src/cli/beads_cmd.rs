//! `beads import` (BD-036.1): the plan's beads as issues of the tracker in a folder. `forl-vv` says what is missing there, and this file has `br`
//! write it. Built with the feature `vv`.

use super::gates_cmd::{Stop, end, text};
use super::vv_cmd::fault_json;
use super::{opt, print_json, root_of, validate_flags};
use crate::roster::utc;
use forl_types::Digest32;
use forl_vv::import::{Change, Draft, Edge, Issue, Tracker, import, verify};
use forl_vv::plan;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const PLAN: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md";

/// The tracker below `folder`, through the command `br`.
struct Br {
    folder: PathBuf,
    /// It reads, and only prints what it would write.
    dry: bool,
    journal: Option<File>,
    lock: Option<File>,
}

impl Br {
    fn ask(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let mut br = Command::new("br");
        // These would send it to another tracker, or give its answers another form.
        let others = std::env::vars_os().map(|(name, _)| name);
        let prefixes = ["BEADS_", "BD_", "BR_"];
        for name in others.filter(|n| prefixes.iter().any(|p| n.to_string_lossy().starts_with(p))) {
            br.env_remove(name);
        }
        let out = br
            .args(args)
            .args(["--lock-timeout", "30000"])
            .env("RUST_LOG", "error")
            .current_dir(&self.folder)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("br does not start: {e}"))?;
        if out.status.success() {
            return Ok(out.stdout);
        }
        let why = String::from_utf8_lossy(&out.stderr);
        let what = args.iter().take(2).copied().collect::<Vec<_>>().join(" ");
        Err(format!("br {what} ({}): {}", out.status, why.trim()))
    }

    fn json(&self, args: &[&str]) -> Result<Value, String> {
        serde_json::from_slice(&self.ask(args)?).map_err(|e| format!("br {}: {e}", args[0]))
    }

    /// One write, with its line in the journal: a run that ends here shows how far it came.
    fn write(&mut self, about: &str, args: &[&str]) -> Result<String, String> {
        let done = match self.dry {
            true => Ok(format!("({about})")),
            false => self
                .ask(&[args, &["--no-auto-flush"]].concat())
                .map(|out| String::from_utf8_lossy(&out).trim().to_owned()),
        };
        let exit = if done.is_ok() { 0 } else { 5 };
        let line = json!({"kind": "write", "verb": args[0], "about": about, "dry": self.dry, "exit": exit,
                          "answer": done.as_ref().ok(), "error": done.as_ref().err()});
        match &mut self.journal {
            Some(file) => writeln!(file, "{line}").map_err(|e| format!("the journal: {e}"))?,
            None if self.dry => print_json(&line),
            None => {}
        }
        done
    }
}

fn issue(v: &Value) -> Option<Issue> {
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
    let mut edges = BTreeSet::new();
    for to in v["dependencies"].as_array().into_iter().flatten() {
        let edge = match to["dependency_type"].as_str()? {
            "blocks" => Edge::Blocks,
            "parent-child" => Edge::ParentChild,
            _ => continue,
        };
        edges.insert((edge, to["id"].as_str()?.to_owned()));
    }
    let labels = v["labels"].as_array().into_iter().flatten();
    Some(Issue {
        id: v["id"].as_str()?.to_owned(),
        reference: v["external_ref"].as_str().map(str::to_owned),
        title: text("title"),
        priority: u8::try_from(v["priority"].as_u64()?).ok()?,
        status: v["status"].as_str()?.to_owned(),
        labels: labels
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        description: text("description"),
        acceptance: text("acceptance_criteria"),
        edges,
    })
}

impl Tracker for Br {
    /// An advisory lock on a file beside the database. It goes when this process ends, however it ends.
    fn hold(&mut self) -> Result<(), String> {
        let elsewhere = self.folder.join(".beads/redirect");
        if elsewhere.exists() {
            let what = "sends br to another tracker, which the lock here does not keep";
            return Err(format!("{} {what}", elsewhere.display()));
        }
        if self.dry {
            return Ok(());
        }
        let path = self.folder.join(".beads/import.lock");
        let broken = |e: std::io::Error| format!("{}: {e}", path.display());
        let open = File::options()
            .read(true)
            .append(true)
            .create(true)
            .open(&path);
        let mut file = open.map_err(broken)?;
        if file.try_lock().is_err() {
            let mut holder = String::new();
            file.read_to_string(&mut holder).map_err(broken)?;
            return Err(format!("another import is at work: {}", holder.trim()));
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let since = utc(now.map_or(0, |t| t.as_secs()));
        file.set_len(0)
            .and_then(|()| file.rewind())
            .map_err(broken)?;
        writeln!(file, "process {} since {since}", std::process::id()).map_err(broken)?;
        self.lock = Some(file);
        Ok(())
    }

    fn issues(&mut self) -> Result<Vec<Issue>, String> {
        let list = self.json(&["list", "--json", "--all", "--limit", "0"])?;
        let ids = list["issues"].as_array().or(list.as_array());
        let ids: Option<Vec<&str>> =
            ids.map(|all| all.iter().filter_map(|i| i["id"].as_str()).collect());
        let ids = ids.ok_or("br list: no list of issues")?;
        // Only `show` has the edges.
        let mut out = Vec::new();
        for some in ids.chunks(50) {
            let shown = self.json(&[&["show"], some, &["--json"]].concat())?;
            for v in shown.as_array().into_iter().flatten() {
                out.push(issue(v).ok_or_else(|| format!("br show: {} lacks a field", v["id"]))?);
            }
        }
        match out.len() == ids.len() {
            true => Ok(out),
            false => Err(format!("br show: {} issues of {}", out.len(), ids.len())),
        }
    }

    fn create(&mut self, new: &Draft, edges: &BTreeSet<(Edge, String)>) -> Result<String, String> {
        let deps: Vec<String> = edges
            .iter()
            .map(|(e, to)| format!("{}:{to}", e.as_str()))
            .collect();
        let labels: Vec<&str> = new.labels.iter().map(String::as_str).collect();
        let (deps, labels, priority) = (deps.join(","), labels.join(","), new.priority.to_string());
        let mut args = vec![
            "create", "--silent", "--title", &new.title, "--type", new.kind,
        ];
        args.extend(["--priority", &priority, "--slug", &new.reference]);
        args.extend([
            "--external-ref",
            &new.reference,
            "--description",
            &new.description,
        ]);
        args.extend(["--acceptance-criteria", &new.acceptance]);
        args.extend(["--status", if new.held { "deferred" } else { "open" }]);
        for (flag, list) in [("--labels", &labels), ("--deps", &deps)] {
            if !list.is_empty() {
                args.extend([flag, list]);
            }
        }
        self.write(&new.reference, &args)
    }

    fn update(&mut self, issue: &Issue, change: &Change) -> Result<(), String> {
        let priority = change.priority.map(|p| p.to_string());
        let (description, acceptance) = change.card.clone().unzip();
        let mut args = vec!["update", &issue.id];
        for (flag, value) in [
            ("--title", &change.title),
            ("--priority", &priority),
            ("--description", &description),
            ("--acceptance-criteria", &acceptance),
        ] {
            args.extend(value.iter().flat_map(|v| [flag, v.as_str()]));
        }
        args.extend(
            change
                .labels
                .iter()
                .flat_map(|l| ["--add-label", l.as_str()]),
        );
        if change.hold {
            args.extend(["--status", "deferred"]);
        }
        if change.card.is_some() {
            // `br` keeps a text from shrinking below half its length. This one is an older card of an import.
            args.push("--force");
        }
        let about = issue.reference.as_ref().unwrap_or(&issue.id);
        self.write(about, &args).map(drop)
    }

    fn connect(&mut self, id: &str, edge: Edge, to: &str) -> Result<(), String> {
        let about = format!("{id} -> {to}");
        self.write(&about, &["dep", "add", id, to, "--type", edge.as_str()])
            .map(drop)
    }
}

pub(super) fn beads_import(args: &[String]) -> i32 {
    let known = ["--root", "--plan", "--tracker", "--journal"];
    if let Err(code) = validate_flags("beads import", args, &known, &["--dry-run"]) {
        return code;
    }
    let run = || -> Result<i32, Stop> {
        let path = opt(args, "--plan").map_or_else(|| root_of(args).join(PLAN), PathBuf::from);
        let words = text(&path)?;
        let plan = plan::read(&words).map_err(|e| {
            (
                2,
                format!("{}, line {}: {}", path.display(), e.line, e.what),
            )
        })?;
        let faults = plan.check();
        if !faults.is_empty() {
            faults.iter().for_each(|f| print_json(&fault_json(f)));
            return Err((
                8,
                format!("{} findings, and nothing was written", faults.len()),
            ));
        }
        let dry = args.iter().any(|a| a == "--dry-run");
        let mut summary = json!({"kind": "summary", "rule": "beads import", "dry": dry, "exit": 0,
            "plan": Digest32::of_content(words.as_bytes()).to_string(), "records": plan.digest().to_string(),
            "packages": plan.packages.len(), "beads": plan.beads.len(), "ready": plan.ready(),
            "edges": plan.beads.iter().map(|b| b.deps.len()).sum::<usize>()});
        let Some(folder) = opt(args, "--tracker").map(PathBuf::from) else {
            print_json(&summary);
            return match dry {
                true => Ok(0),
                false => Err((2, "--tracker names the folder that holds .beads".into())),
            };
        };
        let journal =
            opt(args, "--journal").map(|p| File::options().append(true).create(true).open(p));
        let journal = journal
            .transpose()
            .map_err(|e| (5, format!("the journal: {e}")))?;
        let lock = None;
        let mut br = Br {
            folder,
            dry,
            journal,
            lock,
        };
        let stopped = |s: forl_vv::import::Stop| (s.exit, s.what);
        let report = import(&plan, &mut br).map_err(stopped)?;
        let named = report.drift.iter().chain(&report.replaced);
        named.for_each(|f| print_json(&fault_json(f)));
        summary["created"] = json!(report.created);
        summary["updated"] = json!(report.updated);
        summary["connected"] = json!(report.connected);
        summary["drift"] = json!(report.drift.len());
        summary["replaced"] = json!(report.replaced.len());
        if !dry {
            let state = verify(&plan, &mut br).map_err(stopped)?;
            br.ask(&["sync", "--flush-only"]).map_err(|e| (5, e))?;
            summary["tracker"] = json!({"issues": state.issues, "edges": state.edges,
                "ids": state.ids.to_string(), "edge_set": state.edge_set.to_string()});
        }
        print_json(&summary);
        Ok(0)
    };
    end("beads import", run())
}
