//! `xtask check-deps`: the L-5 bans, the L-10 one-package-id rule and the FE-17 allow-list (plan §60.5, §63.8,
//! §44.10 INV-WAR-5, §45.7; bead BD-025).
//!
//! Inputs:
//! - `deny.toml`: the native targets to resolve; which upstream rows of the crate registry are not FrankenSuite; the
//!   crate bans and feature bans, each with a rule id; and the L-10 crate patterns;
//! - `registries/deps_allowlist.toml`: the closed allow-list, with one pin and reason per non-suite crate that a
//!   production manifest names, plus the foundations that may carry `chrono` or `time` transitively;
//! - `registries/crates.toml` (BD-023): which members are production (every layer but T), which upstream crates are
//!   FrankenSuite crates, and the island workspaces.
//!
//! Each closure (the main workspace, then each island present on disk) is resolved once per target with
//! `cargo metadata --filter-platform`, so a dependency gated on another platform is not a production edge (tokio, for
//! one, sits behind `wasm-bindgen-futures`' emscripten-only edge in the unfiltered graph). The production closure is
//! every package reachable over normal and build edges from a production member. Dev edges and T members are reported
//! in the summary's `dev_non_suite` list and never count as production.
//!
//! Checks, each printing a stable rule id:
//! 1. crate bans (`L-5/…`, `INV-WAR-5/…`): a banned package anywhere in a production closure, matched by package
//!    name, so a renamed dependency (`rt = { package = "tokio" }`) is still caught;
//! 2. feature bans: a banned feature enabled on any resolved package, dev edges included;
//! 3. `chrono`/`time` (L-5): a direct dependency (`L-5/chrono-time-direct`); a transitive one, unless each production
//!    dependency it enters through has a `[[time_foundation]]` row (`L-5/chrono-time-transitive`); and a public item
//!    that names a `chrono` or `time` type (`L-5/chrono-time-public-api`). The last is a `syn` pass over the `src/`
//!    of every production member that can name one. It resolves `use` aliases and the member's extern crate names
//!    (renames included), and follows one level of re-export through a time foundation: the foundation's
//!    `pub use chrono::…` items and its `pub type` aliases. Its findings name the file, the line, the path as
//!    written and the `chrono`/`time` path it resolves to (`fs_evidence::Timestamp, which resolves to
//!    chrono::DateTime through fs-evidence 0.1.0`). It runs at every target and deduplicates;
//! 4. L-10: more than one package id for a name that `[one_id] crates` lists (`L-10/<name>`), and more than one
//!    revision among the `[one_id] one_revision` crates (`L-10/fs-revision`: one FrankenSim revision for every
//!    `fs-*`). A git revision is the repository and resolved commit. A path checkout is the directory above its
//!    `crates/` folder, or else the crate directory's parent;
//! 5. FE-17: a non-suite crate that a production manifest names without an `[[allow]]` row (`FE-17/unadmitted`), with
//!    a version other than the row's pin (`FE-17/pin-mismatch`), or an allow-list row whose reason is empty
//!    (`FE-17/empty-reason`);
//! 6. INV-SEC-01 (BD-083): a package that names `forl-signer` as a normal or build dependency (`INV-SEC-01/signer`), on
//!    any platform and behind any feature. This is read from the manifests of the closure with all features on: the
//!    resolved graph leaves out what the default features leave out, and gives no kind to a dependency without a library.
//!
//! Every finding carries its closure, target, crate, version, source and inverted path: the crate first, then each
//! importer up to the production member, as `cargo tree -i` prints it.
//!
//! Exits follow §69.7: 0 clean; 8 any finding; 2 a malformed policy, allow-list, registry or `cargo metadata`
//! output; 5 an unreadable manifest, lockfile, policy, allow-list or source file; 6 an allow-list name that matches
//! two packages in one production closure. No `FORL-REF` code is printed. The output is sorted JSONL and does not
//! depend on the checkout root or the host.

use crate::deps_lint::{self, Registry};
use crate::unsafe_lint::files;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::visit::Visit;

/// The crates L-5 keeps out of direct dependencies and public APIs.
pub const TIME_CRATES: [&str; 2] = ["chrono", "time"];

/// The crate that holds signing keys. It is a program of its own, and nothing may depend on it (INV-SEC-01, INV-WAR-7).
pub const SIGNER: &str = "forl-signer";

// ---------------------------------------------------------------------------------------------------------------------
// Policy and allow-list
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Ban {
    pub rule: String,
    pub patterns: Vec<String>,
    pub why: String,
}

#[derive(Debug, Clone)]
pub struct FeatureBan {
    pub rule: String,
    pub krate: String,
    pub features: Vec<String>,
    pub why: String,
}

#[derive(Debug, Clone, Default)]
pub struct Policy {
    pub targets: Vec<String>,
    /// Upstream rows of `registries/crates.toml` that are not FrankenSuite crates (Clarabel, the FD-21 signer).
    pub non_suite_upstreams: Vec<String>,
    pub bans: Vec<Ban>,
    pub feature_bans: Vec<FeatureBan>,
    pub one_id: Vec<String>,
    pub one_revision: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Allow {
    pub name: String,
    pub pin: String,
    pub reason: String,
    pub ruling: Option<String>,
    pub provenance: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TimeFoundation {
    pub krate: String,
    pub via: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct AllowList {
    pub allows: Vec<Allow>,
    pub time_foundations: Vec<TimeFoundation>,
}

/// Package names compare with `_` and `-` treated alike, as cargo does.
pub fn norm(name: &str) -> String {
    name.replace('_', "-")
}

/// A glob over package or feature names: `*` matches any run of characters.
pub fn glob(pattern: &str, name: &str) -> bool {
    let (p, n) = (norm(pattern), norm(name));
    let parts: Vec<&str> = p.split('*').collect();
    if parts.len() == 1 {
        return p == n;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if n.len() < first.len() + last.len() || !n.starts_with(first) || !n.ends_with(last) {
        return false;
    }
    let mut rest = &n[first.len()..n.len() - last.len()];
    for mid in &parts[1..parts.len() - 1] {
        match rest.find(mid) {
            Some(i) => rest = &rest[i + mid.len()..],
            None => return false,
        }
    }
    true
}

fn get_str(t: &toml::Value, k: &str, ctx: &str) -> Result<String, String> {
    t.get(k)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .ok_or_else(|| format!("{ctx}: `{k}` must be a string"))
}

fn str_field(t: &toml::Value, k: &str, ctx: &str) -> Result<String, String> {
    let s = get_str(t, k, ctx)?;
    if s.is_empty() {
        return Err(format!("{ctx}: `{k}` must not be empty"));
    }
    Ok(s)
}

fn opt_str(t: &toml::Value, k: &str, ctx: &str) -> Result<Option<String>, String> {
    match t.get(k) {
        None => Ok(None),
        Some(_) => str_field(t, k, ctx).map(Some),
    }
}

fn str_list(t: &toml::Value, k: &str, ctx: &str) -> Result<Vec<String>, String> {
    let a = t
        .get(k)
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("{ctx}: `{k}` must be a list of strings"))?;
    a.iter()
        .map(|x| {
            x.as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .ok_or_else(|| format!("{ctx}: `{k}` must hold non-empty strings"))
        })
        .collect()
}

fn tables<'a>(doc: &'a toml::Value, k: &str) -> Result<Vec<&'a toml::Value>, String> {
    match doc.get(k) {
        None => Ok(Vec::new()),
        Some(toml::Value::Array(a)) => a
            .iter()
            .map(|x| {
                if x.is_table() {
                    Ok(x)
                } else {
                    Err(format!("`[[{k}]]` entries must be tables"))
                }
            })
            .collect(),
        Some(_) => Err(format!("`{k}` must be an array of tables")),
    }
}

fn known_keys(t: &toml::Value, keys: &[&str], ctx: &str) -> Result<(), String> {
    match t.as_table() {
        Some(tb) => {
            for k in tb.keys() {
                if !keys.contains(&k.as_str()) {
                    return Err(format!("{ctx}: unknown key `{k}`"));
                }
            }
            Ok(())
        }
        None => Err(format!("{ctx} must be a table")),
    }
}

/// Parse `deny.toml` against the crate registry. Every error is malformed input (exit 2).
pub fn parse_policy(text: &str, reg: &Registry) -> Result<Policy, String> {
    let doc: toml::Value =
        toml::from_str(text).map_err(|e| format!("deny.toml does not parse: {e}"))?;
    known_keys(
        &doc,
        &["targets", "suite", "ban", "ban_feature", "one_id"],
        "deny.toml",
    )?;
    let targets = str_list(&doc, "targets", "deny.toml")?;
    if targets.is_empty() {
        return Err("deny.toml: `targets` is empty".into());
    }
    let suite = doc.get("suite").ok_or("deny.toml: `[suite]` is missing")?;
    known_keys(suite, &["non_suite_upstreams"], "deny.toml [suite]")?;
    let non_suite_upstreams = str_list(suite, "non_suite_upstreams", "deny.toml [suite]")?;
    for u in &non_suite_upstreams {
        if !reg.upstreams.iter().any(|x| &x.name == u) {
            return Err(format!(
                "deny.toml [suite]: `{u}` is not an upstream row of registries/crates.toml"
            ));
        }
    }
    let mut rules = BTreeSet::new();
    let mut bans = Vec::new();
    for (i, b) in tables(&doc, "ban")?.into_iter().enumerate() {
        let ctx = format!("deny.toml [[ban]] #{}", i + 1);
        known_keys(b, &["rule", "crates", "why"], &ctx)?;
        let rule = str_field(b, "rule", &ctx)?;
        let patterns = str_list(b, "crates", &ctx)?;
        if patterns.is_empty() {
            return Err(format!("{ctx}: `crates` is empty"));
        }
        if !rules.insert(rule.clone()) {
            return Err(format!("{ctx}: rule `{rule}` is listed twice"));
        }
        bans.push(Ban {
            rule,
            patterns,
            why: str_field(b, "why", &ctx)?,
        });
    }
    let mut feature_bans = Vec::new();
    for (i, b) in tables(&doc, "ban_feature")?.into_iter().enumerate() {
        let ctx = format!("deny.toml [[ban_feature]] #{}", i + 1);
        known_keys(b, &["rule", "crate", "features", "why"], &ctx)?;
        let rule = str_field(b, "rule", &ctx)?;
        let features = str_list(b, "features", &ctx)?;
        if features.is_empty() {
            return Err(format!("{ctx}: `features` is empty"));
        }
        if !rules.insert(rule.clone()) {
            return Err(format!("{ctx}: rule `{rule}` is listed twice"));
        }
        feature_bans.push(FeatureBan {
            rule,
            krate: str_field(b, "crate", &ctx)?,
            features,
            why: str_field(b, "why", &ctx)?,
        });
    }
    let one = doc
        .get("one_id")
        .ok_or("deny.toml: `[one_id]` is missing")?;
    known_keys(one, &["crates", "one_revision"], "deny.toml [one_id]")?;
    Ok(Policy {
        targets,
        non_suite_upstreams,
        bans,
        feature_bans,
        one_id: str_list(one, "crates", "deny.toml [one_id]")?,
        one_revision: str_list(one, "one_revision", "deny.toml [one_id]")?,
    })
}

/// Parse `registries/deps_allowlist.toml`. A missing key or a wrong type is malformed input (exit 2). A present but
/// empty `reason` parses, and the check reports it as the finding `FE-17/empty-reason`.
pub fn parse_allowlist(text: &str) -> Result<AllowList, String> {
    let doc: toml::Value =
        toml::from_str(text).map_err(|e| format!("the allow-list does not parse: {e}"))?;
    known_keys(&doc, &["allow", "time_foundation"], "allow-list")?;
    let mut allows: Vec<Allow> = Vec::new();
    for (i, a) in tables(&doc, "allow")?.into_iter().enumerate() {
        let ctx = format!("allow-list [[allow]] #{}", i + 1);
        known_keys(a, &["name", "pin", "reason", "ruling", "provenance"], &ctx)?;
        let name = norm(&str_field(a, "name", &ctx)?);
        let pin = str_field(a, "pin", &ctx)?;
        if !pin.starts_with('=') || pin.len() < 2 {
            return Err(format!(
                "{ctx}: `pin` must be an exact `=<version>` pin, not `{pin}`"
            ));
        }
        if allows.iter().any(|x| x.name == name) {
            return Err(format!("{ctx}: `{name}` is listed twice"));
        }
        allows.push(Allow {
            name,
            pin,
            reason: get_str(a, "reason", &ctx)?,
            ruling: opt_str(a, "ruling", &ctx)?,
            provenance: opt_str(a, "provenance", &ctx)?,
        });
    }
    let mut time_foundations = Vec::new();
    for (i, t) in tables(&doc, "time_foundation")?.into_iter().enumerate() {
        let ctx = format!("allow-list [[time_foundation]] #{}", i + 1);
        known_keys(t, &["crate", "via", "reason"], &ctx)?;
        let krate = norm(&str_field(t, "crate", &ctx)?);
        if !TIME_CRATES.contains(&krate.as_str()) {
            return Err(format!("{ctx}: `crate` must be one of {TIME_CRATES:?}"));
        }
        time_foundations.push(TimeFoundation {
            krate,
            via: norm(&str_field(t, "via", &ctx)?),
            reason: get_str(t, "reason", &ctx)?,
        });
    }
    Ok(AllowList {
        allows,
        time_foundations,
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// The resolved graph of one closure at one target
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Pkg {
    pub name: String,
    pub version: String,
    /// `crates.io`, the git URL with its resolved commit, or `path:<dir relative to the closure root>`.
    pub source: String,
    pub dir: PathBuf,
    pub member: bool,
    /// Its manifest names `forl-signer` as a normal or build dependency.
    pub names_signer: bool,
    /// The native library that it says it links, and whether it runs a build script.
    pub links: Option<String>,
    pub build: bool,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub to: String,
    /// The name the importer's code uses for the dependency (its extern crate name, renames applied).
    pub extern_name: String,
    pub normal_or_build: bool,
    pub dev: bool,
}

#[derive(Debug, Default)]
pub struct Graph {
    pub pkgs: BTreeMap<String, Pkg>,
    pub edges: BTreeMap<String, Vec<Edge>>,
    pub features: BTreeMap<String, Vec<String>>,
}

fn rel_to(root: &Path, dir: &Path) -> String {
    match dir.strip_prefix(root) {
        Ok(r) if r.as_os_str().is_empty() => ".".to_string(),
        Ok(r) => r.to_string_lossy().replace('\\', "/"),
        Err(_) => dir.to_string_lossy().replace('\\', "/"),
    }
}

fn norm_source(src: Option<&str>, root: &Path, dir: &Path) -> String {
    match src {
        None => format!("path:{}", rel_to(root, dir)),
        Some(s)
            if s.starts_with("registry+https://github.com/rust-lang/crates.io-index")
                || s.starts_with("sparse+https://index.crates.io/") =>
        {
            "crates.io".to_string()
        }
        Some(s) => s.to_string(),
    }
}

/// The revision a package comes from, for L-10's one-revision rule. Git: the repository and the resolved commit.
/// Path: the directory above `crates/` (a checkout's root) or else the crate directory's parent. Otherwise the source
/// and version.
pub fn revision_key(source: &str, version: &str) -> String {
    if let Some(rest) = source.strip_prefix("git+") {
        let (url, commit) = rest.split_once('#').unwrap_or((rest, ""));
        let repo = url.split('?').next().unwrap_or(url);
        return format!("git+{repo}#{commit}");
    }
    if let Some(dir) = source.strip_prefix("path:") {
        if let Some(i) = dir.rfind("/crates/") {
            return format!("path:{}", &dir[..i]);
        }
        let parent = dir.rsplit_once('/').map(|(p, _)| p).unwrap_or(".");
        return format!("path:{parent}");
    }
    format!("{source} {version}")
}

/// Build the graph from `cargo metadata --format-version 1` output. Malformed output is exit 2.
pub fn graph_from_metadata(meta: &Value, root: &Path) -> Result<Graph, String> {
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let members: BTreeSet<&str> = meta["workspace_members"]
        .as_array()
        .ok_or("cargo metadata output has no `workspace_members`")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let mut g = Graph::default();
    for p in meta["packages"]
        .as_array()
        .ok_or("cargo metadata output has no `packages`")?
    {
        let id = p["id"].as_str().ok_or("a package has no `id`")?;
        let name = p["name"].as_str().ok_or("a package has no `name`")?;
        let manifest = p["manifest_path"]
            .as_str()
            .ok_or("a package has no `manifest_path`")?;
        let dir = Path::new(manifest)
            .parent()
            .unwrap_or(Path::new(""))
            .to_path_buf();
        let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
        let mut declared = p["dependencies"].as_array().into_iter().flatten();
        g.pkgs.insert(
            id.to_string(),
            Pkg {
                name: name.to_string(),
                version: p["version"].as_str().unwrap_or("").to_string(),
                source: norm_source(p["source"].as_str(), &root, &dir),
                dir,
                member: members.contains(id),
                names_signer: declared.any(|d| d["name"] == SIGNER && d["kind"] != "dev"),
                links: p["links"].as_str().map(str::to_string),
                build: p["targets"].to_string().contains("[\"custom-build\"]"),
            },
        );
    }
    let nodes = meta["resolve"]["nodes"]
        .as_array()
        .ok_or("cargo metadata output has no resolved graph (`resolve.nodes`)")?;
    for n in nodes {
        let id = n["id"]
            .as_str()
            .ok_or("a resolve node has no `id`")?
            .to_string();
        let mut out = Vec::new();
        for d in n["deps"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
            let to = d["pkg"]
                .as_str()
                .ok_or("a resolve edge has no `pkg`")?
                .to_string();
            let mut e = Edge {
                to,
                extern_name: d["name"].as_str().unwrap_or("").to_string(),
                normal_or_build: false,
                dev: false,
            };
            for k in d["dep_kinds"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
                match k["kind"].as_str() {
                    None | Some("build") => e.normal_or_build = true,
                    Some("dev") => e.dev = true,
                    Some(_) => {}
                }
            }
            out.push(e);
        }
        let feats = n["features"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        g.features.insert(id.clone(), feats);
        g.edges.insert(id, out);
    }
    for (from, es) in &g.edges {
        if !g.pkgs.contains_key(from) || es.iter().any(|e| !g.pkgs.contains_key(&e.to)) {
            return Err("cargo metadata output names a package it does not describe".into());
        }
    }
    Ok(g)
}

impl Graph {
    /// A finding about the package `id`, under a rule, in a closure, at a target.
    fn finding(
        &self,
        of: [&str; 3],
        id: &str,
        inverted_path: Vec<String>,
        detail: String,
    ) -> Finding {
        let p = &self.pkgs[id];
        let [rule, closure, target] = of.map(str::to_string);
        Finding {
            rule,
            closure,
            target,
            krate: p.name.clone(),
            version: p.version.clone(),
            source: p.source.clone(),
            file: String::new(),
            line: 0,
            inverted_path,
            detail,
        }
    }

    fn label(&self, id: &str) -> String {
        let p = &self.pkgs[id];
        format!("{} {}", p.name, p.version)
    }

    fn out(&self, id: &str) -> &[Edge] {
        self.edges.get(id).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Every package reachable from `roots` (over normal and build edges, plus dev edges when `dev`), each with its
    /// BFS parent for the path back.
    pub fn reach(&self, roots: &[String], dev: bool) -> BTreeMap<String, Option<String>> {
        let mut parent: BTreeMap<String, Option<String>> = BTreeMap::new();
        let mut q: VecDeque<String> = VecDeque::new();
        for r in roots {
            if parent.insert(r.clone(), None).is_none() {
                q.push_back(r.clone());
            }
        }
        while let Some(i) = q.pop_front() {
            for e in self.out(&i) {
                if (e.normal_or_build || (dev && e.dev)) && !parent.contains_key(&e.to) {
                    parent.insert(e.to.clone(), Some(i.clone()));
                    q.push_back(e.to.clone());
                }
            }
        }
        parent
    }

    /// The inverted path, as `cargo tree -i` prints it: `id` first, then each importer up to a root.
    pub fn inverted(&self, parent: &BTreeMap<String, Option<String>>, id: &str) -> Vec<String> {
        let mut out = vec![self.label(id)];
        let mut cur = parent.get(id).cloned().flatten();
        while let Some(p) = cur {
            out.push(self.label(&p));
            cur = parent.get(&p).cloned().flatten();
        }
        out
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Findings and the report
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub rule: String,
    pub closure: String,
    pub target: String,
    pub krate: String,
    pub version: String,
    pub source: String,
    pub file: String,
    pub line: usize,
    pub inverted_path: Vec<String>,
    pub detail: String,
}

impl Finding {
    pub fn to_json(&self) -> Value {
        let mut v = json!({
            "kind": "finding", "rule": self.rule, "closure": self.closure, "target": self.target,
            "crate": self.krate, "version": self.version, "source": self.source,
            "inverted_path": self.inverted_path, "detail": self.detail,
        });
        if !self.file.is_empty() {
            v["file"] = json!(self.file);
            v["line"] = json!(self.line);
        }
        v
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub closures: Vec<Value>,
    pub islands: Vec<Value>,
    /// (closure, target, member, crate): non-suite crates named on dev edges or by T members.
    pub dev: BTreeSet<(String, String, String, String)>,
    pub allow_rows: Vec<String>,
    pub allow_rows_used: BTreeSet<String>,
    /// What BD-039's options print before the summary.
    pub more: Vec<Value>,
}

impl Report {
    pub fn exit_code(&self) -> i32 {
        if self.findings.is_empty() { 0 } else { 8 }
    }

    pub fn sorted_findings(&self) -> Vec<Finding> {
        let mut fs = self.findings.clone();
        fs.sort();
        fs.dedup();
        fs
    }

    pub fn to_jsonl(&self) -> String {
        let fs = self.sorted_findings();
        let mut out = String::new();
        for f in &fs {
            out.push_str(&f.to_json().to_string());
            out.push('\n');
        }
        for v in &self.more {
            out.push_str(&format!("{v}\n"));
        }
        let unused: Vec<&String> = self
            .allow_rows
            .iter()
            .filter(|r| !self.allow_rows_used.contains(*r))
            .collect();
        let dev: Vec<Value> = self
            .dev
            .iter()
            .map(|(c, t, m, k)| json!({"closure": c, "target": t, "member": m, "crate": k}))
            .collect();
        let mut rules: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &fs {
            *rules.entry(f.rule.as_str()).or_default() += 1;
        }
        let summary = json!({
            "kind": "summary", "tool": "xtask check-deps", "findings": fs.len(), "by_rule": rules,
            "closures": self.closures, "islands": self.islands, "dev_non_suite": dev,
            "unused_allow_rows": unused, "exit": self.exit_code(),
        });
        out.push_str(&summary.to_string());
        out.push('\n');
        out
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The public-API pass for `chrono` and `time`
// ---------------------------------------------------------------------------------------------------------------------

/// What a time foundation re-exports from `chrono` or `time`: everything (a glob), or these names, each with the
/// `chrono`/`time` path it resolves to (`Timestamp` → `chrono::DateTime`).
#[derive(Debug, Clone)]
pub enum ReExports {
    All,
    Names(BTreeMap<String, String>),
}

/// What an extern crate name of the scanned crate stands for.
#[derive(Debug, Clone)]
pub enum Extern {
    /// `chrono` or `time` itself (the value is the package name).
    Time(String),
    /// An allow-listed time foundation (`label` is its `name version`), with what it re-exports.
    Foundation { label: String, re: ReExports },
}

fn flatten_use(
    prefix: &mut Vec<String>,
    tree: &syn::UseTree,
    out: &mut Vec<(String, Vec<String>)>,
) {
    match tree {
        syn::UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            flatten_use(prefix, &p.tree, out);
            prefix.pop();
        }
        syn::UseTree::Name(n) => {
            let id = n.ident.to_string();
            if id == "self" {
                if let Some(last) = prefix.last() {
                    out.push((last.clone(), prefix.clone()));
                }
            } else {
                let mut full = prefix.clone();
                full.push(id.clone());
                out.push((id, full));
            }
        }
        syn::UseTree::Rename(r) => {
            let mut full = prefix.clone();
            if r.ident != "self" {
                full.push(r.ident.to_string());
            }
            out.push((r.rename.to_string(), full));
        }
        syn::UseTree::Glob(_) => out.push(("*".to_string(), prefix.clone())),
        syn::UseTree::Group(g) => {
            for t in &g.items {
                flatten_use(prefix, t, out);
            }
        }
    }
}

/// `#[test]`, or a `cfg` that names `test` without `not`. A `cfg` with `not` anywhere (`cfg(not(test))`,
/// `cfg(all(test, not(miri)))`) is scanned: a missed ban is worse than a test-only item reported.
fn is_test_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        if a.path().is_ident("test") {
            return true;
        }
        if !a.path().is_ident("cfg") {
            return false;
        }
        match &a.meta {
            syn::Meta::List(l) => {
                let tokens = l.tokens.to_string();
                let words: Vec<&str> = tokens
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .collect();
                words.contains(&"test") && !words.contains(&"not")
            }
            _ => false,
        }
    })
}

fn is_pub(v: &syn::Visibility) -> bool {
    matches!(v, syn::Visibility::Public(_))
}

/// Every path inside a type, signature or impl header: its segments, whether it has a leading `::`, and its line.
#[derive(Default)]
struct PathCollector {
    paths: Vec<(Vec<String>, bool, usize)>,
}

impl<'ast> Visit<'ast> for PathCollector {
    fn visit_path(&mut self, p: &'ast syn::Path) {
        let segs: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
        let line = p
            .segments
            .first()
            .map(|s| s.ident.span().start().line)
            .unwrap_or(0);
        self.paths.push((segs, p.leading_colon.is_some(), line));
        syn::visit::visit_path(self, p);
    }
}

struct FileScan<'a> {
    aliases: BTreeMap<String, Vec<String>>,
    locals: BTreeSet<String>,
    externs: &'a BTreeMap<String, Extern>,
    hits: Vec<(usize, String)>,
}

impl FileScan<'_> {
    /// The path with a leading `use` alias expanded, and what its first segment stands for. `None` when the first
    /// segment is no extern name, or a local module or type of the same name shadows it (a leading `::` always names
    /// an extern).
    fn resolve(&self, segs: &[String], leading_colon: bool) -> Option<(Vec<String>, &Extern)> {
        let mut r = segs.to_vec();
        let mut expanded = false;
        if !leading_colon && let Some(full) = segs.first().and_then(|s| self.aliases.get(s)) {
            r = full.clone();
            r.extend_from_slice(&segs[1..]);
            expanded = true;
        }
        let first = r.first()?;
        if !leading_colon && !expanded && self.locals.contains(first) {
            return None;
        }
        let ext = self.externs.get(first)?;
        Some((r, ext))
    }

    /// The `chrono`/`time` path a path names, written with the package name (`ch::NaiveDate` → `chrono::NaiveDate`).
    fn time_path(&self, segs: &[String], leading_colon: bool) -> Option<String> {
        match self.resolve(segs, leading_colon)? {
            (r, Extern::Time(pkg)) => {
                let mut p = vec![pkg.clone()];
                p.extend_from_slice(&r[1..]);
                Some(p.join("::"))
            }
            _ => None,
        }
    }

    /// Whether a path names a `chrono` or `time` item, with a description that gives the path as written and, for a
    /// foundation's re-export, the path it resolves to and the foundation.
    fn hit(&self, segs: &[String], leading_colon: bool) -> Option<String> {
        let (r, ext) = self.resolve(segs, leading_colon)?;
        let written = r.join("::");
        match ext {
            Extern::Time(_) => {
                let to = self.time_path(segs, leading_colon)?;
                Some(if to == written {
                    to
                } else {
                    format!("{written}, which is {to}")
                })
            }
            Extern::Foundation {
                label,
                re: ReExports::All,
            } => Some(format!(
                "{written}, through a glob re-export of chrono or time by {label}"
            )),
            Extern::Foundation {
                label,
                re: ReExports::Names(n),
            } => {
                let to = n.get(r.get(1)?)?;
                let rest: String = r[2..].iter().map(|s| format!("::{s}")).collect();
                Some(format!(
                    "{written}, which resolves to {to}{rest} through {label}"
                ))
            }
        }
    }

    fn check(&mut self, c: PathCollector) {
        for (segs, lead, line) in c.paths {
            if let Some(h) = self.hit(&segs, lead) {
                self.hits.push((line, h));
            }
        }
    }

    fn sig(&mut self, s: &syn::Signature) {
        let mut c = PathCollector::default();
        c.visit_signature(s);
        self.check(c);
    }

    fn ty(&mut self, t: &syn::Type) {
        let mut c = PathCollector::default();
        c.visit_type(t);
        self.check(c);
    }

    /// Generic parameters, their bounds and defaults, and the where clause: `pub struct S<T: chrono::TimeZone>`.
    fn generics(&mut self, g: &syn::Generics) {
        let mut c = PathCollector::default();
        c.visit_generics(g);
        self.check(c);
    }

    fn items(&mut self, items: &[syn::Item]) {
        for item in items {
            match item {
                syn::Item::Fn(f) if is_pub(&f.vis) && !is_test_attr(&f.attrs) => self.sig(&f.sig),
                syn::Item::Struct(s) if is_pub(&s.vis) && !is_test_attr(&s.attrs) => {
                    self.generics(&s.generics);
                    for f in s.fields.iter().filter(|f| is_pub(&f.vis)) {
                        self.ty(&f.ty);
                    }
                }
                syn::Item::Enum(e) if is_pub(&e.vis) && !is_test_attr(&e.attrs) => {
                    self.generics(&e.generics);
                    for v in &e.variants {
                        for f in &v.fields {
                            self.ty(&f.ty);
                        }
                    }
                }
                syn::Item::Type(t) if is_pub(&t.vis) && !is_test_attr(&t.attrs) => {
                    self.generics(&t.generics);
                    self.ty(&t.ty);
                }
                syn::Item::Const(c) if is_pub(&c.vis) && !is_test_attr(&c.attrs) => self.ty(&c.ty),
                syn::Item::Static(s) if is_pub(&s.vis) && !is_test_attr(&s.attrs) => self.ty(&s.ty),
                syn::Item::Trait(t) if is_pub(&t.vis) && !is_test_attr(&t.attrs) => {
                    self.generics(&t.generics);
                    let mut c = PathCollector::default();
                    for b in &t.supertraits {
                        c.visit_type_param_bound(b);
                    }
                    self.check(c);
                    for ti in &t.items {
                        match ti {
                            syn::TraitItem::Fn(f) => self.sig(&f.sig),
                            syn::TraitItem::Const(k) => self.ty(&k.ty),
                            syn::TraitItem::Type(ty) => {
                                let mut c = PathCollector::default();
                                for b in &ty.bounds {
                                    c.visit_type_param_bound(b);
                                }
                                if let Some((_, d)) = &ty.default {
                                    c.visit_type(d);
                                }
                                self.check(c);
                            }
                            _ => {}
                        }
                    }
                }
                syn::Item::Impl(i) if !is_test_attr(&i.attrs) => {
                    if let Some((_, path, _)) = &i.trait_ {
                        // A trait impl is as public as its trait and self type: `impl From<chrono::NaiveDate> for
                        // Stamp` puts chrono in Stamp's API. Its header and every fn signature count.
                        let mut c = PathCollector::default();
                        c.visit_path(path);
                        c.visit_type(&i.self_ty);
                        self.check(c);
                        for ii in &i.items {
                            match ii {
                                syn::ImplItem::Fn(f) => self.sig(&f.sig),
                                syn::ImplItem::Type(t) => self.ty(&t.ty),
                                _ => {}
                            }
                        }
                    } else {
                        for ii in &i.items {
                            match ii {
                                syn::ImplItem::Fn(f) if is_pub(&f.vis) => self.sig(&f.sig),
                                syn::ImplItem::Const(k) if is_pub(&k.vis) => self.ty(&k.ty),
                                _ => {}
                            }
                        }
                    }
                }
                syn::Item::Use(u) if is_pub(&u.vis) && !is_test_attr(&u.attrs) => {
                    let mut flat = Vec::new();
                    flatten_use(&mut Vec::new(), &u.tree, &mut flat);
                    let line = u.use_token.span.start().line;
                    for (_, full) in flat {
                        if let Some(h) = self.hit(&full, u.leading_colon.is_some()) {
                            self.hits.push((line, format!("pub use {h}")));
                        }
                    }
                }
                // Conservative: an inline module's public items count whether or not the module itself is public.
                syn::Item::Mod(m) if !is_test_attr(&m.attrs) => {
                    if let Some((_, inner)) = &m.content {
                        self.items(inner);
                    }
                }
                _ => {}
            }
        }
    }
}

/// Local names a file binds that can stand for a path: `use` bindings (aliases) and declared modules and types.
fn collect_names(
    items: &[syn::Item],
    aliases: &mut BTreeMap<String, Vec<String>>,
    locals: &mut BTreeSet<String>,
) {
    for item in items {
        match item {
            syn::Item::Use(u) => {
                let mut flat = Vec::new();
                flatten_use(&mut Vec::new(), &u.tree, &mut flat);
                for (name, full) in flat {
                    // `use chrono;` binds a name to itself: nothing to expand.
                    if name != "*" && !(full.len() == 1 && full[0] == name) {
                        aliases.insert(name, full);
                    }
                }
            }
            syn::Item::Mod(m) => {
                locals.insert(m.ident.to_string());
                if let Some((_, inner)) = &m.content {
                    collect_names(inner, aliases, locals);
                }
            }
            syn::Item::Struct(s) => {
                locals.insert(s.ident.to_string());
            }
            syn::Item::Enum(e) => {
                locals.insert(e.ident.to_string());
            }
            syn::Item::Type(t) => {
                locals.insert(t.ident.to_string());
            }
            syn::Item::Trait(t) => {
                locals.insert(t.ident.to_string());
            }
            _ => {}
        }
    }
}

/// Scan one source file of a production member. `externs` maps the member's extern crate names to what they stand
/// for. Returns (line, detail) for each public mention of a `chrono` or `time` item.
pub fn scan_public_api(
    text: &str,
    externs: &BTreeMap<String, Extern>,
) -> Result<Vec<(usize, String)>, String> {
    let file = syn::parse_file(text).map_err(|e| format!("does not parse: {e}"))?;
    let mut aliases = BTreeMap::new();
    let mut locals = BTreeSet::new();
    collect_names(&file.items, &mut aliases, &mut locals);
    let mut s = FileScan {
        aliases,
        locals,
        externs,
        hits: Vec::new(),
    };
    s.items(&file.items);
    s.hits.sort();
    s.hits.dedup();
    Ok(s.hits)
}

/// What one source file of a time foundation re-exports from `chrono` or `time`: its `pub use` items and the
/// `pub type` aliases whose type names them. `externs` maps the foundation's own extern names for `chrono`/`time`.
pub fn foundation_reexports(
    text: &str,
    externs: &BTreeMap<String, Extern>,
) -> Result<Option<ReExports>, String> {
    let file = syn::parse_file(text).map_err(|e| format!("does not parse: {e}"))?;
    let mut probe = FileScan {
        aliases: BTreeMap::new(),
        locals: BTreeSet::new(),
        externs,
        hits: Vec::new(),
    };
    collect_names(&file.items, &mut probe.aliases, &mut probe.locals);
    let mut names = BTreeMap::new();
    let mut all = false;
    for item in &file.items {
        match item {
            syn::Item::Use(u) if is_pub(&u.vis) => {
                let mut flat = Vec::new();
                flatten_use(&mut Vec::new(), &u.tree, &mut flat);
                for (name, full) in flat {
                    if let Some(to) = probe.time_path(&full, u.leading_colon.is_some()) {
                        if name == "*" {
                            all = true;
                        } else {
                            names.insert(name, to);
                        }
                    }
                }
            }
            syn::Item::Type(t) if is_pub(&t.vis) => {
                let mut c = PathCollector::default();
                c.visit_type(&t.ty);
                if let Some(to) = c
                    .paths
                    .iter()
                    .find_map(|(segs, lead, _)| probe.time_path(segs, *lead))
                {
                    names.insert(t.ident.to_string(), to);
                }
            }
            _ => {}
        }
    }
    Ok(if all {
        Some(ReExports::All)
    } else if names.is_empty() {
        None
    } else {
        Some(ReExports::Names(names))
    })
}

fn read_source(f: &Path) -> Result<String, (i32, String)> {
    std::fs::read_to_string(f).map_err(|e| (5, format!("unreadable source {}: {e}", f.display())))
}

// ---------------------------------------------------------------------------------------------------------------------
// The checks over one closure at one target
// ---------------------------------------------------------------------------------------------------------------------

pub struct Inputs<'a> {
    pub reg: &'a Registry,
    pub policy: &'a Policy,
    pub allow: &'a AllowList,
}

impl Inputs<'_> {
    /// A member is production unless the registry places it in layer T. An unregistered member is production.
    pub fn production_member(&self, name: &str) -> bool {
        self.reg.crates.get(name).is_none_or(|c| c.layer != "T")
    }

    /// A FrankenSuite crate: listed by an upstream row of the registry that deny.toml does not mark non-suite.
    pub fn suite(&self, name: &str) -> bool {
        let n = norm(name);
        self.reg.upstreams.iter().any(|u| {
            !self.policy.non_suite_upstreams.contains(&u.name)
                && u.crates.iter().any(|c| norm(c) == n)
        })
    }
}

/// Check one resolved closure at one target. `source_pass` runs the public-API scan; `check` runs it at every
/// target, because a dependency can name chrono or time on one platform only. Its findings carry target `*` and
/// deduplicate across targets.
pub fn check_graph(
    inp: &Inputs,
    g: &Graph,
    closure: &str,
    target: &str,
    source_pass: bool,
    report: &mut Report,
) -> Result<(), (i32, String)> {
    let roots: Vec<String> = g
        .pkgs
        .iter()
        .filter(|(_, p)| p.member && inp.production_member(&p.name))
        .map(|(i, _)| i.clone())
        .collect();
    let prod = g.reach(&roots, false);
    let finding = |rule: &str, id: &str, inverted_path: Vec<String>, detail: String| {
        g.finding([rule, closure, target], id, inverted_path, detail)
    };

    // The allow-list may not match two packages in one production closure (exit 6).
    for a in &inp.allow.allows {
        let hits: Vec<&String> = prod
            .keys()
            .filter(|i| norm(&g.pkgs[*i].name) == a.name && !g.pkgs[*i].member)
            .collect();
        if hits.len() > 1 {
            let found: Vec<String> = hits.iter().map(|i| g.label(i)).collect();
            return Err((
                6,
                format!(
                    "allow-list row `{}` matches {} packages in closure {closure} ({target}): {}",
                    a.name,
                    hits.len(),
                    found.join(", ")
                ),
            ));
        }
    }

    // 1. Crate bans over the production closure.
    for id in prod.keys() {
        let p = &g.pkgs[id];
        if p.member {
            continue;
        }
        for b in &inp.policy.bans {
            if b.patterns.iter().any(|pat| glob(pat, &p.name)) {
                report
                    .findings
                    .push(finding(&b.rule, id, g.inverted(&prod, id), b.why.clone()));
            }
        }
    }

    // 2. Feature bans over every resolved package, dev edges included.
    let members: Vec<String> = g
        .pkgs
        .iter()
        .filter(|(_, p)| p.member)
        .map(|(i, _)| i.clone())
        .collect();
    let anywhere = g.reach(&members, true);
    for (id, feats) in &g.features {
        let p = &g.pkgs[id];
        for fb in &inp.policy.feature_bans {
            if norm(&fb.krate) != norm(&p.name) {
                continue;
            }
            let on: Vec<&str> = feats
                .iter()
                .filter(|f| fb.features.iter().any(|pat| glob(pat, f)))
                .map(String::as_str)
                .collect();
            if !on.is_empty() {
                let path = if prod.contains_key(id) {
                    g.inverted(&prod, id)
                } else {
                    g.inverted(&anywhere, id)
                };
                report.findings.push(finding(
                    &fb.rule,
                    id,
                    path,
                    format!("{}; enabled: {}", fb.why, on.join(", ")),
                ));
            }
        }
    }

    // Direct normal and build dependencies of production members: dep id -> the members that name it.
    let mut direct: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for r in &roots {
        for e in g.out(r) {
            if e.normal_or_build && !g.pkgs[&e.to].member {
                direct
                    .entry(e.to.clone())
                    .or_default()
                    .insert(g.pkgs[r].name.clone());
            }
        }
    }
    let member_label = |name: &str| -> String {
        g.pkgs
            .values()
            .find(|p| p.member && p.name == name)
            .map(|p| format!("{} {}", p.name, p.version))
            .unwrap_or_else(|| name.to_string())
    };

    // 3. chrono and time: a direct dependency, then a transitive one through an unlisted dependency.
    for (id, by) in &direct {
        if TIME_CRATES.contains(&norm(&g.pkgs[id].name).as_str()) {
            for m in by {
                report.findings.push(finding(
                    "L-5/chrono-time-direct",
                    id,
                    vec![g.label(id), member_label(m)],
                    format!(
                        "{m} names {} directly; L-5 bans chrono and time as direct dependencies",
                        g.pkgs[id].name
                    ),
                ));
            }
        }
    }
    for id in prod.keys() {
        let tname = norm(&g.pkgs[id].name);
        if g.pkgs[id].member || !TIME_CRATES.contains(&tname.as_str()) || direct.contains_key(id) {
            continue;
        }
        for (f, by) in &direct {
            let sub = g.reach(std::slice::from_ref(f), false);
            if !sub.contains_key(id) {
                continue;
            }
            let fname = norm(&g.pkgs[f].name);
            let listed = inp
                .allow
                .time_foundations
                .iter()
                .any(|t| t.krate == tname && t.via == fname);
            if !listed {
                let mut path = g.inverted(&sub, id);
                if let Some(m) = by.iter().next() {
                    path.push(member_label(m));
                }
                report.findings.push(finding(
                    "L-5/chrono-time-transitive",
                    id,
                    path,
                    format!(
                        "{tname} enters through {fname}, which has no [[time_foundation]] row for it"
                    ),
                ));
            }
        }
    }

    // 4. L-10: one package id per listed name, and one revision for the one-revision crates.
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut revisions: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in prod.keys() {
        let p = &g.pkgs[id];
        if p.member {
            continue;
        }
        if inp.policy.one_id.iter().any(|pat| glob(pat, &p.name)) {
            groups.entry(norm(&p.name)).or_default().push(id.clone());
        }
        if inp.policy.one_revision.iter().any(|pat| glob(pat, &p.name)) {
            revisions
                .entry(revision_key(&p.source, &p.version))
                .or_default()
                .push(id.clone());
        }
    }
    for (name, ids) in &groups {
        if ids.len() > 1 {
            let found: Vec<String> = ids
                .iter()
                .map(|i| format!("{} from {}", g.label(i), g.pkgs[i].source))
                .collect();
            report.findings.push(finding(
                &format!("L-10/{name}"),
                &ids[0],
                g.inverted(&prod, &ids[0]),
                format!(
                    "{} package ids for {name} in one closure: {}",
                    ids.len(),
                    found.join("; ")
                ),
            ));
        }
    }
    if let Some(first_ids) = revisions.values().next()
        && revisions.len() > 1
    {
        let listed: Vec<String> = revisions
            .iter()
            .map(|(k, ids)| {
                let l: Vec<String> = ids.iter().map(|i| g.label(i)).collect();
                format!("{k} ({})", l.join(", "))
            })
            .collect();
        let first = &first_ids[0];
        report.findings.push(finding(
            "L-10/fs-revision",
            first,
            g.inverted(&prod, first),
            format!(
                "{} revisions among the one-revision crates: {}",
                revisions.len(),
                listed.join("; ")
            ),
        ));
    }

    // 5. FE-17: every non-suite crate a production manifest names has an allow-list row with a matching pin.
    for (id, by) in &direct {
        let p = &g.pkgs[id];
        if inp.suite(&p.name) {
            continue;
        }
        let n = norm(&p.name);
        match inp.allow.allows.iter().find(|a| a.name == n) {
            None => {
                for m in by {
                    report.findings.push(finding(
                        "FE-17/unadmitted",
                        id,
                        vec![g.label(id), member_label(m)],
                        format!(
                            "{m} names the non-suite crate {} with no allow-list row",
                            p.name
                        ),
                    ));
                }
            }
            Some(a) => {
                report.allow_rows_used.insert(a.name.clone());
                if a.pin[1..] != p.version {
                    let m = by.iter().next().cloned().unwrap_or_default();
                    report.findings.push(finding(
                        "FE-17/pin-mismatch",
                        id,
                        vec![g.label(id), member_label(&m)],
                        format!(
                            "the allow-list pins {} {} but {} resolves",
                            p.name, a.pin, p.version
                        ),
                    ));
                }
            }
        }
    }

    // Dev and T: non-suite crates named on dev edges or by T members, reported apart from production.
    for (mid, m) in g.pkgs.iter().filter(|(_, p)| p.member) {
        let prod_member = inp.production_member(&m.name);
        for e in g.out(mid) {
            let t = &g.pkgs[&e.to];
            if t.member || inp.suite(&t.name) {
                continue;
            }
            if e.dev || !prod_member {
                report.dev.insert((
                    closure.to_string(),
                    target.to_string(),
                    m.name.clone(),
                    t.name.clone(),
                ));
            }
        }
    }

    if source_pass {
        public_api_pass(inp, g, closure, &roots, &prod, report)?;
    }

    report.closures.push(json!({
        "closure": closure, "target": target, "production_members": roots.len(),
        "production_packages": prod.len(), "resolved_packages": g.pkgs.len(),
    }));
    Ok(())
}

/// Nothing links the signer, T members included. `g` is a closure with all features on.
fn signer_pass(g: &Graph, closure: &str, target: &str, report: &mut Report) {
    for (id, p) in g.pkgs.iter().filter(|(_, p)| p.names_signer) {
        let why = "INV-SEC-01: whoever can call the signer can make its own authority";
        let detail = format!("{} depends on {SIGNER}; {why}", p.name);
        let of = ["INV-SEC-01/signer", closure, target];
        let path = vec![g.label(id)];
        report.findings.push(g.finding(of, id, path, detail));
    }
}

/// The extern names of `id`'s normal and build dependencies that stand for `chrono` or `time`.
fn time_externs(g: &Graph, id: &str) -> BTreeMap<String, Extern> {
    let mut m = BTreeMap::new();
    for e in g.out(id).iter().filter(|e| e.normal_or_build) {
        let n = norm(&g.pkgs[&e.to].name);
        if TIME_CRATES.contains(&n.as_str()) {
            m.insert(e.extern_name.clone(), Extern::Time(n));
        }
    }
    m
}

fn public_api_pass(
    inp: &Inputs,
    g: &Graph,
    closure: &str,
    roots: &[String],
    prod: &BTreeMap<String, Option<String>>,
    report: &mut Report,
) -> Result<(), (i32, String)> {
    // What each allow-listed time foundation in the closure re-exports.
    let mut reexports: BTreeMap<String, ReExports> = BTreeMap::new();
    for id in prod.keys() {
        let name = norm(&g.pkgs[id].name);
        if !inp.allow.time_foundations.iter().any(|t| t.via == name) {
            continue;
        }
        let externs = time_externs(g, id);
        for f in files(&g.pkgs[id].dir.join("src"), ".rs") {
            let re = foundation_reexports(&read_source(&f)?, &externs)
                .map_err(|e| (2, format!("foundation source {}: {e}", f.display())))?;
            let Some(re) = re else {
                continue;
            };
            let merged = match (reexports.remove(id), re) {
                (Some(ReExports::All), _) | (_, ReExports::All) => ReExports::All,
                (Some(ReExports::Names(mut have)), ReExports::Names(n)) => {
                    have.extend(n);
                    ReExports::Names(have)
                }
                (None, r) => r,
            };
            reexports.insert(id.clone(), merged);
        }
    }
    for r in roots {
        let p = &g.pkgs[r];
        let mut externs = time_externs(g, r);
        for e in g.out(r).iter().filter(|e| e.normal_or_build) {
            if let Some(re) = reexports.get(&e.to) {
                externs.insert(
                    e.extern_name.clone(),
                    Extern::Foundation {
                        label: g.label(&e.to),
                        re: re.clone(),
                    },
                );
            }
        }
        // A member with no extern name for chrono, time or a re-exporting foundation cannot name either.
        if externs.is_empty() {
            continue;
        }
        for f in files(&p.dir.join("src"), ".rs") {
            let hits = scan_public_api(&read_source(&f)?, &externs)
                .map_err(|e| (2, format!("source {}: {e}", f.display())))?;
            for (line, h) in hits {
                report.findings.push(Finding {
                    rule: "L-5/chrono-time-public-api".to_string(),
                    closure: closure.to_string(),
                    target: "*".to_string(),
                    krate: p.name.clone(),
                    version: p.version.clone(),
                    source: p.source.clone(),
                    file: rel_to(&p.dir, &f),
                    line,
                    inverted_path: vec![format!("{} {}", p.name, p.version)],
                    detail: format!("a public item names {h}"),
                });
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// Driver
// ---------------------------------------------------------------------------------------------------------------------

/// The `cargo` that runs this process, or else the one on the path.
pub(crate) fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// `cargo metadata` for the workspace at `root`, resolved for one target. `--locked` when a lockfile exists, which
/// must be readable (5 otherwise); `--offline` when none does (fixture workspaces hold path dependencies only).
pub fn metadata_for(root: &Path, target: &str) -> Result<Value, (i32, String)> {
    metadata_with(root, target, &[])
}

pub(crate) fn metadata_with(
    root: &Path,
    target: &str,
    more: &[&str],
) -> Result<Value, (i32, String)> {
    let manifest = root.join("Cargo.toml");
    std::fs::read(&manifest).map_err(|e| {
        (
            5,
            format!("unreadable manifest {}: {e}", manifest.display()),
        )
    })?;
    let lockfile = root.join("Cargo.lock");
    let lock = if lockfile.exists() {
        std::fs::read(&lockfile).map_err(|e| {
            (
                5,
                format!("unreadable lockfile {}: {e}", lockfile.display()),
            )
        })?;
        "--locked"
    } else {
        "--offline"
    };
    let out = Command::new(cargo())
        .args([
            "metadata",
            "--format-version",
            "1",
            lock,
            "--filter-platform",
            target,
            "--manifest-path",
        ])
        .arg(&manifest)
        .args(more)
        .output()
        .map_err(|e| (5, format!("cannot run cargo metadata: {e}")))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let code = if msg.contains("failed to read") || msg.contains("No such file") {
            5
        } else {
            2
        };
        return Err((code, format!("cargo metadata ({target}) failed: {msg}")));
    }
    serde_json::from_slice(&out.stdout)
        .map_err(|e| (2, format!("cargo metadata output is not JSON: {e}")))
}

pub(crate) fn read_text(path: &Path, what: &str) -> Result<String, (i32, String)> {
    let bytes = std::fs::read(path)
        .map_err(|e| (5, format!("unreadable {what} {}: {e}", path.display())))?;
    String::from_utf8(bytes).map_err(|_| (2, format!("{what} {} is not UTF-8", path.display())))
}

fn empty_reason(krate: &str, version: &str, detail: String) -> Finding {
    Finding {
        rule: "FE-17/empty-reason".to_string(),
        closure: "allow-list".to_string(),
        target: "*".to_string(),
        krate: krate.to_string(),
        version: version.to_string(),
        source: String::new(),
        file: String::new(),
        line: 0,
        inverted_path: Vec::new(),
        detail,
    }
}

/// The islands of the registry (§60.6), whether they are on disk or not.
fn islands(reg: &Registry) -> BTreeSet<&String> {
    let named = reg.crates.values().filter_map(|c| c.island.as_ref());
    named.collect()
}

/// The closures of the workspace at `root`: its own, and each island that is on disk.
pub fn closures(root: &Path, reg: &Registry) -> Vec<(String, PathBuf)> {
    let islands = islands(reg).into_iter().map(|d| (d.clone(), root.join(d)));
    let present = islands.filter(|(_, dir)| dir.join("Cargo.toml").is_file());
    let main = ("main".to_string(), root.to_path_buf());
    std::iter::once(main).chain(present).collect()
}

/// The whole check: read the inputs, resolve every closure at every target, run the checks.
pub fn check(
    root: &Path,
    registry: &Path,
    policy: &Path,
    allowlist: &Path,
) -> Result<Report, (i32, String)> {
    let reg = deps_lint::parse_registry(&read_text(registry, "registry")?)
        .map_err(|e| (e.exit_code(), e.message().to_string()))?;
    let pol = parse_policy(&read_text(policy, "policy")?, &reg).map_err(|e| (2, e))?;
    let allow = parse_allowlist(&read_text(allowlist, "allow-list")?).map_err(|e| (2, e))?;
    let inp = Inputs {
        reg: &reg,
        policy: &pol,
        allow: &allow,
    };
    let mut report = Report {
        allow_rows: allow.allows.iter().map(|a| a.name.clone()).collect(),
        ..Report::default()
    };
    for a in allow.allows.iter().filter(|a| a.reason.is_empty()) {
        let detail = format!("the allow-list row for {} has an empty reason", a.name);
        report.findings.push(empty_reason(&a.name, &a.pin, detail));
    }
    for t in allow
        .time_foundations
        .iter()
        .filter(|t| t.reason.is_empty())
    {
        let detail = format!(
            "the [[time_foundation]] row for {} via {} has an empty reason",
            t.krate, t.via
        );
        report.findings.push(empty_reason(&t.krate, "", detail));
    }
    let closures = closures(root, &reg);
    for dir in islands(&reg) {
        let present = closures.iter().any(|(label, _)| label == dir);
        report
            .islands
            .push(json!({"island": dir, "present": present}));
    }
    for (label, dir) in &closures {
        for t in &pol.targets {
            let meta = metadata_for(dir, t)?;
            let g = graph_from_metadata(&meta, dir).map_err(|e| (2, e))?;
            check_graph(&inp, &g, label, t, true, &mut report)?;
            let all = metadata_with(dir, t, &["--all-features"])?;
            let all = graph_from_metadata(&all, dir).map_err(|e| (2, e))?;
            signer_pass(&all, label, t, &mut report);
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time_externs_plain() -> BTreeMap<String, Extern> {
        let mut m = BTreeMap::new();
        m.insert("chrono".to_string(), Extern::Time("chrono".into()));
        m.insert("time".to_string(), Extern::Time("time".into()));
        m
    }

    #[test]
    fn globs() {
        assert!(glob("tokio", "tokio"));
        assert!(glob("arrow-*", "arrow-array"));
        assert!(!glob("arrow-*", "arrow"));
        assert!(glob("*modbus*", "tokio-modbus"));
        assert!(glob("*modbus*", "modbus"));
        assert!(glob("sdp*", "sdp-blas"));
        assert!(glob("coin_cbc", "coin-cbc"));
        assert!(!glob("ort", "sort"));
        assert!(glob("fs-*", "fs_qty"));
    }

    #[test]
    fn revision_keys() {
        let a = "git+https://github.com/o/frankensim.git?rev=abc#abc";
        let b = "git+https://github.com/o/frankensim.git?branch=main#abc";
        assert_eq!(revision_key(a, "0.0.1"), revision_key(b, "0.0.2"));
        assert_ne!(
            revision_key(a, "0.0.1"),
            revision_key(
                "git+https://github.com/o/frankensim.git?rev=def#def",
                "0.0.1"
            )
        );
        assert_eq!(revision_key("path:fs/crates/fs-qty", "0.1.0"), "path:fs");
        assert_eq!(revision_key("path:stubs/fs-qty", "0.1.0"), "path:stubs");
    }

    #[test]
    fn public_api_paths() {
        let f = time_externs_plain();
        let hits = |s: &str| scan_public_api(s, &f).unwrap();
        assert_eq!(hits("pub fn f() -> chrono::NaiveDate { todo!() }").len(), 1);
        assert_eq!(
            hits("use chrono::DateTime; pub fn f(x: DateTime<Utc>) {}").len(),
            1
        );
        assert_eq!(
            hits("pub struct S { pub at: ::time::OffsetDateTime }").len(),
            1
        );
        assert_eq!(hits("pub use chrono::Utc;").len(), 1);
        assert_eq!(hits("pub type Stamp = time::Date;").len(), 1);
        assert_eq!(
            hits("pub trait T { fn at(&self) -> chrono::NaiveTime; }").len(),
            1
        );
        assert_eq!(
            hits(
                "pub struct S; impl From<chrono::NaiveDate> for S { fn from(_: chrono::NaiveDate) -> S { S } }"
            )
            .len(),
            1
        );
        // Not public, test-only, std's time, a local `time` module or a crate path: no hit.
        assert!(hits("fn f() -> chrono::NaiveDate { todo!() }").is_empty());
        assert!(hits("pub struct S { at: chrono::NaiveDate }").is_empty());
        assert!(hits("#[cfg(test)] pub fn f() -> chrono::NaiveDate { todo!() }").is_empty());
        assert!(hits("#[test] pub fn f() -> chrono::NaiveDate { todo!() }").is_empty());
        // `cfg(not(test))` is production code.
        assert_eq!(
            hits("#[cfg(not(test))] pub fn f() -> chrono::NaiveDate { todo!() }").len(),
            1
        );
        // Bounds and where clauses of public declarations.
        assert_eq!(hits("pub struct S<T: chrono::TimeZone>(T);").len(), 1);
        assert_eq!(
            hits("pub enum E<T> where T: chrono::TimeZone { A(T) }").len(),
            1
        );
        assert_eq!(
            hits("pub trait Tr<T: time::ext::NumericalDuration> {}").len(),
            1
        );
        assert_eq!(hits("pub type A<T: chrono::TimeZone> = Vec<T>;").len(), 1);
        assert!(hits("struct S<T: chrono::TimeZone>(T);").is_empty());
        assert!(hits("pub fn f() -> std::time::Duration { todo!() }").is_empty());
        assert!(hits("use std::time::Instant; pub fn f() -> Instant { todo!() }").is_empty());
        assert!(
            hits("pub mod time { pub struct Tick; } pub fn f() -> time::Tick { todo!() }")
                .is_empty()
        );
        assert!(hits("use crate::time; pub fn f() -> time::Tick { todo!() }").is_empty());
        // No extern name for chrono or time: nothing can name them.
        let none = BTreeMap::new();
        assert!(
            scan_public_api("pub fn f() -> time::Tick { todo!() }", &none)
                .unwrap()
                .is_empty()
        );
        // A renamed dependency: `ch` stands for chrono, and the finding says so.
        let mut renamed = BTreeMap::new();
        renamed.insert("ch".to_string(), Extern::Time("chrono".into()));
        assert_eq!(
            scan_public_api("pub fn f() -> ch::NaiveDate { todo!() }", &renamed).unwrap(),
            vec![(1, "ch::NaiveDate, which is chrono::NaiveDate".to_string())]
        );
        // A renamed foundation import resolves through the rename too.
        let fr = foundation_reexports("pub use ch::NaiveTime as Clock;", &renamed)
            .unwrap()
            .unwrap();
        assert!(matches!(&fr, ReExports::Names(m) if m["Clock"] == "chrono::NaiveTime"));
    }

    #[test]
    fn foundation_reexports_are_followed() {
        let f = time_externs_plain();
        let re = foundation_reexports(
            "pub use chrono::DateTime as Timestamp; pub type Day = chrono::NaiveDate;",
            &f,
        )
        .unwrap()
        .unwrap();
        match &re {
            ReExports::Names(m) => {
                assert_eq!(m["Timestamp"], "chrono::DateTime");
                assert_eq!(m["Day"], "chrono::NaiveDate");
            }
            ReExports::All => panic!("named re-exports, not a glob"),
        }
        let mut ex = BTreeMap::new();
        ex.insert(
            "stamp".to_string(),
            Extern::Foundation {
                label: "stamp 0.1.0".into(),
                re,
            },
        );
        let n = |s: &str| scan_public_api(s, &ex).unwrap().len();
        // The finding gives the path as written, what it resolves to and the foundation.
        assert_eq!(
            scan_public_api("pub fn at() -> stamp::Timestamp<Utc> { todo!() }", &ex).unwrap(),
            vec![(
                1,
                "stamp::Timestamp, which resolves to chrono::DateTime through stamp 0.1.0"
                    .to_string()
            )]
        );
        assert_eq!(n("pub fn at() -> stamp::Timestamp { todo!() }"), 1);
        assert_eq!(n("pub fn at() -> stamp::Day { todo!() }"), 1);
        assert_eq!(n("pub fn at() -> stamp::Other { todo!() }"), 0);
        assert_eq!(n("fn at() -> stamp::Timestamp { todo!() }"), 0);
        assert!(
            foundation_reexports("pub use std::time::Duration;", &f)
                .unwrap()
                .is_none()
        );
        assert!(matches!(
            foundation_reexports("pub use time::*;", &f).unwrap(),
            Some(ReExports::All)
        ));
        assert!(
            foundation_reexports("mod time { pub struct T; } pub use self::time::*;", &f)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn policy_and_allowlist_schema() {
        let mut reg = Registry::default();
        reg.upstreams.push(deps_lint::Upstream {
            name: "clarabel".into(),
            crates: vec!["clarabel".into()],
            pin: "=1".into(),
            io: false,
            link: false,
            sole_importer: None,
            confinement: None,
        });
        let ok = "targets = [\"x86_64-unknown-linux-gnu\"]\n[suite]\nnon_suite_upstreams = [\"clarabel\"]\n\
                  [[ban]]\nrule = \"L-5/tokio\"\ncrates = [\"tokio\"]\nwhy = \"w\"\n\
                  [one_id]\ncrates = [\"asupersync\"]\none_revision = [\"fs-*\"]\n";
        assert!(parse_policy(ok, &reg).is_ok());
        assert!(parse_policy(&ok.replace("[\"clarabel\"]", "[\"nope\"]"), &reg).is_err());
        assert!(parse_policy(&ok.replace("why = \"w\"\n", ""), &reg).is_err());
        let twice = format!("{ok}[[ban]]\nrule = \"L-5/tokio\"\ncrates = [\"x\"]\nwhy = \"w\"\n");
        assert!(parse_policy(&twice, &reg).is_err());
        assert!(parse_policy(&ok.replace("[one_id]", "[one_idd]"), &reg).is_err());
        let row = "[[allow]]\nname = \"smallvec\"\npin = \"=1.16.6\"\nreason = \"r\"\n";
        assert!(parse_allowlist(row).is_ok());
        assert!(parse_allowlist(&row.replace("reason = \"r\"\n", "")).is_err());
        assert_eq!(
            parse_allowlist(&row.replace("\"r\"", "\"\""))
                .unwrap()
                .allows[0]
                .reason,
            ""
        );
        assert!(parse_allowlist(&row.replace("=1.16.6", "1.16.6")).is_err());
        assert!(parse_allowlist(&format!("{row}{row}")).is_err());
    }
}
