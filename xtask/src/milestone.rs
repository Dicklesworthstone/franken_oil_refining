//! `xtask lint milestone`: per-milestone closure (plan §60.4, §70.2 rules 1–4, §70.12, FE-02; bead BD-024).
//!
//! Inputs:
//! - `registries/milestones.toml`: for each milestone (WK0, M0, M1, M2-PILOT, M2-PUBLIC, M3–M6) its §70.2 ordinal, the
//!   crates it creates and the features it enables, plus feature couplings;
//! - `registries/crates.toml` (BD-023): each crate's first phase, its late edges and its features with their phases;
//! - the workspace's own manifests, read with `cargo metadata --no-deps` (declared dependencies, `optional`,
//!   requested features, and each member's `[features]` table).
//!
//! Checks, each printing a stable rule id:
//! 1. the cross-check of the two registries: every crate created at the milestone of its first phase, exactly once
//!    (both M2 branches for an `M2` crate); every feature enabled at the milestone of its phase; no feature before its
//!    crate exists; every coupling satisfied (`milestone/crate-*`, `milestone/feature-*`, `milestone/coupling`);
//! 2. the closure of each milestone m: the workspace members created up to m, with the features enabled up to m (plus
//!    each member's `default` set). A normal or build edge from the closure to a FORL crate created after m fails
//!    unless it is optional and no enabled feature turns it on (`milestone/closure-edge`). A feature of a later
//!    milestone requested by any edge (dev edges included, which is how the `vv-mN` sets are checked), by a default
//!    set or by another enabled feature fails (`milestone/feature-edge`);
//! 3. with `--build`, the WK0 isolated build: `cargo build --locked` of exactly the WK0 crate set on the actual code.
//!    Any FORL crate it compiles outside WK0 is a finding (`milestone/wk0-build-closure`), and so is a failed build
//!    (`milestone/wk0-build-failed`). The build's receipt is printed as a `wk0_build` line.
//!
//! The M2 branches are exclusive: M2-PILOT's closure leaves out M2-PUBLIC's row and the reverse; M3 and later include
//! both. Exits follow §69.7: 0 clean, 8 any finding, 2 malformed input, 5 unreadable input. No `FORL-REF` code.

use crate::deps_lint::Registry;
use crate::receipt::blake3_hex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

pub const SCHEMA: &str = "forl.milestones.v1";

/// §70.2 rule 1: the milestones and their ordinals. The file must list exactly these.
pub const ORDINALS: [(&str, u32); 9] = [
    ("WK0", 0),
    ("M0", 1),
    ("M1", 2),
    ("M2-PILOT", 3),
    ("M2-PUBLIC", 3),
    ("M3", 4),
    ("M4", 5),
    ("M5", 6),
    ("M6", 7),
];

/// A `crate/feature` pair.
pub type Feat = (String, String);

#[derive(Debug, Clone)]
pub struct Milestone {
    pub id: String,
    pub ordinal: u32,
    pub branch_of: Option<String>,
    pub creates: Vec<String>,
    pub features: Vec<Feat>,
}

impl Milestone {
    /// The phase label `registries/crates.toml` uses for this milestone: its branch (`M2`) or its id.
    pub fn phase_label(&self) -> &str {
        self.branch_of.as_deref().unwrap_or(&self.id)
    }
}

#[derive(Debug, Clone)]
pub struct Coupling {
    pub when: Feat,
    pub requires: Vec<Feat>,
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct Milestones {
    pub current: String,
    pub milestones: Vec<Milestone>,
    pub couplings: Vec<Coupling>,
}

fn feat_of(s: &str, ctx: &str) -> Result<Feat, String> {
    match s.split_once('/') {
        Some((c, f)) if !c.is_empty() && !f.is_empty() && !f.contains('/') => {
            Ok((c.to_string(), f.to_string()))
        }
        _ => Err(format!("{ctx}: `{s}` is not a `crate/feature` pair")),
    }
}

fn strs(t: &toml::Value, k: &str, ctx: &str) -> Result<Vec<String>, String> {
    t.get(k)
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("{ctx}: `{k}` must be a list of strings"))?
        .iter()
        .map(|x| {
            x.as_str()
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.trim().to_string())
                .ok_or_else(|| format!("{ctx}: `{k}` must hold non-empty strings"))
        })
        .collect()
}

fn keys_in(t: &toml::Value, allowed: &[&str], ctx: &str) -> Result<(), String> {
    let tb = t.as_table().ok_or(format!("{ctx} must be a table"))?;
    for k in tb.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("{ctx}: unknown key `{k}`"));
        }
    }
    Ok(())
}

/// Parse `registries/milestones.toml`. Every error is malformed input (exit 2).
pub fn parse(text: &str) -> Result<Milestones, String> {
    let doc: toml::Value =
        toml::from_str(text).map_err(|e| format!("milestones.toml does not parse: {e}"))?;
    keys_in(
        &doc,
        &[
            "schema",
            "plan_sections",
            "current",
            "milestone",
            "coupling",
        ],
        "milestones.toml",
    )?;
    if doc.get("schema").and_then(|v| v.as_str()) != Some(SCHEMA) {
        return Err(format!("milestones.toml: `schema` must be \"{SCHEMA}\""));
    }
    let current = doc
        .get("current")
        .and_then(|v| v.as_str())
        .ok_or("milestones.toml: `current` must be a milestone id")?
        .to_string();
    let rows = doc
        .get("milestone")
        .and_then(|v| v.as_array())
        .ok_or("milestones.toml: `[[milestone]]` rows are missing")?;
    let mut milestones = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let ctx = format!("milestones.toml [[milestone]] #{}", i + 1);
        keys_in(
            r,
            &["id", "ordinal", "branch_of", "creates", "features"],
            &ctx,
        )?;
        let id = r
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or(format!("{ctx}: `id` must be a string"))?
            .to_string();
        let ordinal = r
            .get("ordinal")
            .and_then(|v| v.as_integer())
            .and_then(|n| u32::try_from(n).ok())
            .ok_or(format!("{ctx}: `ordinal` must be a non-negative integer"))?;
        let branch_of = match r.get("branch_of") {
            None => None,
            Some(v) => Some(
                v.as_str()
                    .filter(|s| !s.is_empty())
                    .ok_or(format!("{ctx}: `branch_of` must be a string"))?
                    .to_string(),
            ),
        };
        let features = strs(r, "features", &ctx)?
            .iter()
            .map(|s| feat_of(s, &ctx))
            .collect::<Result<Vec<_>, _>>()?;
        milestones.push(Milestone {
            id,
            ordinal,
            branch_of,
            creates: strs(r, "creates", &ctx)?,
            features,
        });
    }
    // §70.2 rule 1: exactly the nine milestones, each at its ordinal.
    let got: BTreeMap<&str, u32> = milestones
        .iter()
        .map(|m| (m.id.as_str(), m.ordinal))
        .collect();
    if got.len() != milestones.len() {
        return Err("milestones.toml: a milestone id is listed twice".into());
    }
    let want: BTreeMap<&str, u32> = ORDINALS.iter().copied().collect();
    if got != want {
        return Err(format!(
            "milestones.toml: the milestones and ordinals must be exactly §70.2 rule 1's {want:?}, not {got:?}"
        ));
    }
    for m in &milestones {
        let branch = m.id.starts_with("M2-");
        if branch != (m.branch_of.as_deref() == Some("M2")) {
            return Err(format!(
                "milestones.toml: `{}` must {}carry `branch_of = \"M2\"`",
                m.id,
                if branch { "" } else { "not " }
            ));
        }
    }
    if !got.contains_key(current.as_str()) {
        return Err(format!(
            "milestones.toml: `current = \"{current}\"` is not a milestone"
        ));
    }
    let mut couplings = Vec::new();
    if let Some(cs) = doc.get("coupling") {
        let cs = cs
            .as_array()
            .ok_or("milestones.toml: `coupling` must be an array of tables")?;
        for (i, c) in cs.iter().enumerate() {
            let ctx = format!("milestones.toml [[coupling]] #{}", i + 1);
            keys_in(c, &["when", "requires", "source"], &ctx)?;
            let when = feat_of(
                c.get("when")
                    .and_then(|v| v.as_str())
                    .ok_or(format!("{ctx}: `when` must be a string"))?,
                &ctx,
            )?;
            let requires = strs(c, "requires", &ctx)?
                .iter()
                .map(|s| feat_of(s, &ctx))
                .collect::<Result<Vec<_>, _>>()?;
            if requires.is_empty() {
                return Err(format!("{ctx}: `requires` is empty"));
            }
            let source = c
                .get("source")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .ok_or(format!("{ctx}: `source` must be a non-empty string"))?
                .to_string();
            couplings.push(Coupling {
                when,
                requires,
                source,
            });
        }
    }
    milestones.sort_by(|a, b| a.ordinal.cmp(&b.ordinal).then(a.id.cmp(&b.id)));
    Ok(Milestones {
        current,
        milestones,
        couplings,
    })
}

impl Milestones {
    pub fn get(&self, id: &str) -> Option<&Milestone> {
        self.milestones.iter().find(|m| m.id == id)
    }

    /// The milestones in `id`'s closure: every one at a lower ordinal, and `id` itself. At an M2 branch the other
    /// branch is left out; from M3 on, both are in.
    pub fn chain(&self, id: &str) -> Vec<&Milestone> {
        let Some(m) = self.get(id) else {
            return Vec::new();
        };
        self.milestones
            .iter()
            .filter(|x| x.ordinal < m.ordinal || x.id == m.id)
            .collect()
    }

    pub fn crates_upto(&self, id: &str) -> BTreeSet<String> {
        self.chain(id)
            .iter()
            .flat_map(|m| m.creates.iter().cloned())
            .collect()
    }

    pub fn features_upto(&self, id: &str) -> BTreeSet<Feat> {
        self.chain(id)
            .iter()
            .flat_map(|m| m.features.iter().cloned())
            .collect()
    }

    /// Every crate any milestone creates.
    pub fn all_crates(&self) -> BTreeSet<String> {
        self.milestones
            .iter()
            .flat_map(|m| m.creates.iter().cloned())
            .collect()
    }

    /// Every feature any milestone enables, with the milestones that enable it.
    pub fn all_features(&self) -> BTreeMap<Feat, Vec<String>> {
        let mut out: BTreeMap<Feat, Vec<String>> = BTreeMap::new();
        for m in &self.milestones {
            for f in &m.features {
                out.entry(f.clone()).or_default().push(m.id.clone());
            }
        }
        out
    }

    /// The milestones that create `krate`.
    pub fn created_at(&self, krate: &str) -> Vec<String> {
        self.milestones
            .iter()
            .filter(|m| m.creates.iter().any(|c| c == krate))
            .map(|m| m.id.clone())
            .collect()
    }

    /// The milestone ids a `crates.toml` phase label stands for: `M2` is both branches, anything else itself.
    pub fn ids_for_phase(&self, phase: &str) -> BTreeSet<String> {
        let branches: BTreeSet<String> = self
            .milestones
            .iter()
            .filter(|m| m.branch_of.as_deref() == Some(phase))
            .map(|m| m.id.clone())
            .collect();
        if branches.is_empty() {
            BTreeSet::from([phase.to_string()])
        } else {
            branches
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Findings
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub rule: String,
    pub milestone: String,
    pub from: String,
    pub to: String,
    pub feature: String,
    pub phase: String,
    pub detail: String,
}

impl Finding {
    fn new(rule: &str, milestone: &str, detail: String) -> Self {
        Finding {
            rule: rule.to_string(),
            milestone: milestone.to_string(),
            from: String::new(),
            to: String::new(),
            feature: String::new(),
            phase: String::new(),
            detail,
        }
    }

    pub fn to_json(&self) -> Value {
        let mut v = json!({"kind": "finding", "rule": self.rule, "milestone": self.milestone, "detail": self.detail});
        for (k, x) in [
            ("from", &self.from),
            ("to", &self.to),
            ("feature", &self.feature),
            ("phase", &self.phase),
        ] {
            if !x.is_empty() {
                v[k] = json!(x);
            }
        }
        v
    }
}

fn set_str(s: &BTreeSet<String>) -> String {
    s.iter().cloned().collect::<Vec<_>>().join(", ")
}

/// Check `milestones.toml` against `crates.toml`.
pub fn crosscheck(ms: &Milestones, reg: &Registry) -> Vec<Finding> {
    let mut out = Vec::new();
    let all = ms.all_crates();
    for c in &all {
        if !reg.crates.contains_key(c) {
            out.push(Finding::new(
                "milestone/crate-unknown",
                &ms.created_at(c).join(", "),
                format!("{c} is created by a milestone but has no row in registries/crates.toml"),
            ));
        }
    }
    for m in &ms.milestones {
        let mut seen = BTreeSet::new();
        for c in &m.creates {
            if !seen.insert(c) {
                out.push(Finding::new(
                    "milestone/crate-twice",
                    &m.id,
                    format!("{c} is listed twice in {}", m.id),
                ));
            }
        }
    }
    for (name, row) in &reg.crates {
        let at: BTreeSet<String> = ms.created_at(name).into_iter().collect();
        let want = ms.ids_for_phase(&row.first);
        if at.is_empty() {
            let mut f = Finding::new(
                "milestone/crate-missing",
                &set_str(&want),
                format!(
                    "{name} (first phase {}) is created by no milestone",
                    row.first
                ),
            );
            f.to = name.clone();
            f.phase = row.first.clone();
            out.push(f);
        } else if at != want {
            let mut f = Finding::new(
                "milestone/crate-phase",
                &set_str(&at),
                format!(
                    "{name} is created at {} but registries/crates.toml gives first phase {} ({})",
                    set_str(&at),
                    row.first,
                    set_str(&want)
                ),
            );
            f.to = name.clone();
            f.phase = row.first.clone();
            out.push(f);
        }
    }
    // Features.
    let mut reg_feats: BTreeMap<Feat, String> = BTreeMap::new();
    for (name, row) in &reg.crates {
        for f in &row.features {
            reg_feats.insert((name.clone(), f.name.clone()), f.phase.clone());
        }
    }
    let enabled = ms.all_features();
    for ((c, f), at) in &enabled {
        let at_set: BTreeSet<String> = at.iter().cloned().collect();
        if at.len() != at_set.len() {
            out.push(Finding::new(
                "milestone/feature-twice",
                &set_str(&at_set),
                format!("{c}/{f} is listed twice in one milestone"),
            ));
        }
        match reg_feats.get(&(c.clone(), f.clone())) {
            None => {
                let mut x = Finding::new(
                    "milestone/feature-unknown",
                    &set_str(&at_set),
                    format!(
                        "{c}/{f} is enabled at {} but registries/crates.toml declares no such feature",
                        set_str(&at_set)
                    ),
                );
                x.to = c.clone();
                x.feature = f.clone();
                out.push(x);
            }
            Some(phase) => {
                let want = ms.ids_for_phase(phase);
                if at_set != want {
                    let mut x = Finding::new(
                        "milestone/feature-phase",
                        &set_str(&at_set),
                        format!(
                            "{c}/{f} is enabled at {} but registries/crates.toml gives phase {phase} ({})",
                            set_str(&at_set),
                            set_str(&want)
                        ),
                    );
                    x.to = c.clone();
                    x.feature = f.clone();
                    x.phase = phase.clone();
                    out.push(x);
                }
            }
        }
    }
    for ((c, f), phase) in &reg_feats {
        if !enabled.contains_key(&(c.clone(), f.clone())) {
            let mut x = Finding::new(
                "milestone/feature-missing",
                &set_str(&ms.ids_for_phase(phase)),
                format!("{c}/{f} (phase {phase}) is enabled by no milestone"),
            );
            x.to = c.clone();
            x.feature = f.clone();
            x.phase = phase.clone();
            out.push(x);
        }
    }
    // A feature never comes before its crate; couplings hold in every closure.
    for m in &ms.milestones {
        let crates = ms.crates_upto(&m.id);
        let feats = ms.features_upto(&m.id);
        for (c, f) in &m.features {
            if !crates.contains(c) {
                let mut x = Finding::new(
                    "milestone/feature-before-crate",
                    &m.id,
                    format!(
                        "{c}/{f} is enabled at {} but {c} is created at {}",
                        m.id,
                        ms.created_at(c).join(", ")
                    ),
                );
                x.to = c.clone();
                x.feature = f.clone();
                out.push(x);
            }
        }
        for cp in &ms.couplings {
            if !feats.contains(&cp.when) {
                continue;
            }
            for r in &cp.requires {
                if !feats.contains(r) {
                    let mut x = Finding::new(
                        "milestone/coupling",
                        &m.id,
                        format!(
                            "{}/{} is enabled by {} without {}/{} ({})",
                            cp.when.0, cp.when.1, m.id, r.0, r.1, cp.source
                        ),
                    );
                    x.to = r.0.clone();
                    x.feature = r.1.clone();
                    out.push(x);
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// The workspace's declared manifests
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct DeclDep {
    /// The package name (a rename does not change it).
    pub name: String,
    /// The name the manifest's `[features]` entries use for it: the rename, or the package name.
    pub key: String,
    /// `normal`, `build` or `dev`.
    pub kind: String,
    pub optional: bool,
    pub features: Vec<String>,
    pub default_features: bool,
}

#[derive(Debug, Clone)]
pub struct WsPkg {
    pub name: String,
    pub deps: Vec<DeclDep>,
    pub features: BTreeMap<String, Vec<String>>,
}

/// The workspace members from `cargo metadata --no-deps` output. Malformed output is exit 2.
pub fn members_from_metadata(meta: &Value) -> Result<Vec<WsPkg>, String> {
    let members: BTreeSet<&str> = meta["workspace_members"]
        .as_array()
        .ok_or("cargo metadata output has no `workspace_members`")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let mut out = Vec::new();
    for p in meta["packages"]
        .as_array()
        .ok_or("cargo metadata output has no `packages`")?
    {
        let id = p["id"].as_str().ok_or("a package has no `id`")?;
        if !members.contains(id) {
            continue;
        }
        let name = p["name"]
            .as_str()
            .ok_or("a package has no `name`")?
            .to_string();
        let mut deps = Vec::new();
        for d in p["dependencies"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(&[])
        {
            let dn = d["name"]
                .as_str()
                .ok_or("a dependency has no `name`")?
                .to_string();
            let key = d["rename"].as_str().unwrap_or(&dn).to_string();
            deps.push(DeclDep {
                name: dn,
                key,
                kind: d["kind"].as_str().unwrap_or("normal").to_string(),
                optional: d["optional"].as_bool().unwrap_or(false),
                features: d["features"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default(),
                default_features: d["uses_default_features"].as_bool().unwrap_or(true),
            });
        }
        let mut features = BTreeMap::new();
        if let Some(fs) = p["features"].as_object() {
            for (k, v) in fs {
                let list: Vec<String> = v
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                features.insert(k.clone(), list);
            }
        }
        out.push(WsPkg {
            name,
            deps,
            features,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// One step of a member's enabled-feature set: the feature and how it was turned on.
fn enabled_features(
    p: &WsPkg,
    seeds: &BTreeMap<String, String>,
    with_default: bool,
) -> (BTreeMap<String, String>, BTreeSet<String>) {
    // own feature -> why it is on; and the dependency keys whose `dep:`/`key/feat` entries enable them.
    let mut on: BTreeMap<String, String> = BTreeMap::new();
    let mut stack: Vec<(String, String)> = Vec::new();
    if with_default && p.features.contains_key("default") {
        stack.push(("default".into(), "the default set".into()));
    }
    for (s, why) in seeds {
        stack.push((s.clone(), why.clone()));
    }
    let mut dep_on: BTreeSet<String> = BTreeSet::new();
    while let Some((f, why)) = stack.pop() {
        if on.contains_key(&f) {
            continue;
        }
        let Some(list) = p.features.get(&f) else {
            // A feature the milestone names but the manifest does not declare (yet): nothing to turn on. A feature
            // name equal to an optional dependency's key is that dependency's implicit feature.
            if p.deps.iter().any(|d| d.optional && d.key == f) {
                on.insert(f.clone(), why);
                dep_on.insert(f);
            }
            continue;
        };
        on.insert(f.clone(), why);
        for e in list {
            if let Some(k) = e.strip_prefix("dep:") {
                dep_on.insert(k.to_string());
            } else if let Some((k, _)) = e.split_once('/') {
                if !k.ends_with('?') {
                    dep_on.insert(k.to_string());
                }
            } else {
                stack.push((e.clone(), format!("turned on by `{f}`")));
            }
        }
    }
    (on, dep_on)
}

/// The closure check of one workspace at every milestone.
pub fn check_closure(ms: &Milestones, reg: &Registry, members: &[WsPkg]) -> Vec<Finding> {
    let mut out = Vec::new();
    let forl = ms.all_crates();
    let all_feats = ms.all_features();
    let first_of = |c: &str| ms.created_at(c).join(", ");
    let by_name: BTreeMap<&str, &WsPkg> = members.iter().map(|p| (p.name.as_str(), p)).collect();
    for m in &ms.milestones {
        let crates = ms.crates_upto(&m.id);
        let feats = ms.features_upto(&m.id);
        for p in members.iter().filter(|p| crates.contains(&p.name)) {
            let seeds: BTreeMap<String, String> = feats
                .iter()
                .filter(|(c, _)| *c == p.name)
                .map(|(_, f)| (f.clone(), "enabled at this milestone".to_string()))
                .collect();
            let (on, dep_on) = enabled_features(p, &seeds, true);
            // The member's own features of a later milestone, turned on by `default` or by another feature.
            for (f, why) in &on {
                let key = (p.name.clone(), f.clone());
                if all_feats.contains_key(&key) && !feats.contains(&key) {
                    let mut x = Finding::new(
                        "milestone/feature-edge",
                        &m.id,
                        format!(
                            "{}/{f} is on at {} ({why}) but is enabled at {}",
                            p.name,
                            m.id,
                            all_feats[&key].join(", ")
                        ),
                    );
                    x.from = p.name.clone();
                    x.to = p.name.clone();
                    x.feature = f.clone();
                    x.phase = all_feats[&key].join(", ");
                    out.push(x);
                }
            }
            for d in &p.deps {
                let active = !d.optional || dep_on.contains(&d.key);
                if !active {
                    continue;
                }
                // The edge itself: a normal or build edge to a FORL crate created after this milestone.
                if d.kind != "dev" && forl.contains(&d.name) && !crates.contains(&d.name) {
                    let gate = reg.crates.get(&p.name).and_then(|r| {
                        r.late_deps
                            .iter()
                            .find(|l| l.to == d.name)
                            .map(|l| (l.feature.clone(), l.phase.clone()))
                    });
                    let how = if d.optional {
                        let by: Vec<&String> = on
                            .iter()
                            .filter(|(f, _)| {
                                p.features.get(*f).is_some_and(|l| {
                                    l.iter().any(|e| {
                                        e == &format!("dep:{}", d.key)
                                            || e.split_once('/').is_some_and(|(k, _)| k == d.key)
                                    })
                                }) || **f == d.key
                            })
                            .map(|(f, _)| f)
                            .collect();
                        format!(
                            "the optional edge is turned on by {}",
                            by.iter()
                                .map(|f| format!("`{f}`"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    } else {
                        "the edge is unconditional".to_string()
                    };
                    let gated = match &gate {
                        Some((f, ph)) => {
                            format!("; registries/crates.toml gates it behind `{f}` ({ph})")
                        }
                        None => String::new(),
                    };
                    let mut x = Finding::new(
                        "milestone/closure-edge",
                        &m.id,
                        format!(
                            "{} → {}: {} is created at {}, after {}; {how}{gated}",
                            p.name,
                            d.name,
                            d.name,
                            first_of(&d.name),
                            m.id
                        ),
                    );
                    x.from = p.name.clone();
                    x.to = d.name.clone();
                    if let Some((f, ph)) = gate {
                        x.feature = f;
                        x.phase = ph;
                    }
                    out.push(x);
                }
                // Features this edge requests on the dependency (dev edges included: the `vv-mN` sets).
                let mut requested: BTreeMap<String, String> = BTreeMap::new();
                for f in &d.features {
                    requested.insert(f.clone(), format!("{}'s manifest entry", p.name));
                }
                for f in on.keys() {
                    for e in p.features.get(f).map(Vec::as_slice).unwrap_or(&[]) {
                        if let Some((k, x)) = e.split_once('/')
                            && k.trim_end_matches('?') == d.key
                        {
                            requested.insert(x.to_string(), format!("{}'s feature `{f}`", p.name));
                        }
                    }
                }
                // A requested feature turns on further features of the dependency when it is a workspace member.
                if let Some(dp) = by_name.get(d.name.as_str()) {
                    let (implied, _) = enabled_features(dp, &requested, false);
                    for (f, why) in implied {
                        // `why` is "turned on by `g`", where `g` is a feature of the dependency.
                        let via = why
                            .strip_prefix("turned on by ")
                            .unwrap_or(&why)
                            .to_string();
                        requested.entry(f).or_insert_with(|| {
                            format!("{}'s feature {via}, which this edge turns on", d.name)
                        });
                    }
                }
                for (f, why) in requested {
                    let key = (d.name.clone(), f.clone());
                    if all_feats.contains_key(&key) && !feats.contains(&key) {
                        let mut x = Finding::new(
                            "milestone/feature-edge",
                            &m.id,
                            format!(
                                "{} → {}/{f} ({} edge, requested by {why}) at {}, but {}/{f} is enabled at {}",
                                p.name,
                                d.name,
                                d.kind,
                                m.id,
                                d.name,
                                all_feats[&key].join(", ")
                            ),
                        );
                        x.from = p.name.clone();
                        x.to = d.name.clone();
                        x.feature = f.clone();
                        x.phase = all_feats[&key].join(", ");
                        out.push(x);
                    }
                }
            }
        }
    }
    out
}

/// FORL-named workspace members (`forl-*`, `xtask`) that no milestone creates.
pub fn unknown_members(ms: &Milestones, members: &[WsPkg]) -> Vec<Finding> {
    let forl = ms.all_crates();
    members
        .iter()
        .filter(|p| (p.name.starts_with("forl-") || p.name == "xtask") && !forl.contains(&p.name))
        .map(|p| {
            let mut x = Finding::new(
                "milestone/member-unknown",
                "",
                format!(
                    "workspace member {} is created by no milestone (registries/milestones.toml)",
                    p.name
                ),
            );
            x.from = p.name.clone();
            x
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------------
// Driver
// ---------------------------------------------------------------------------------------------------------------------

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// `cargo metadata --no-deps` for the workspace at `root`: the declared manifests, nothing resolved.
pub fn metadata_no_deps(root: &Path) -> Result<Value, (i32, String)> {
    let manifest = root.join("Cargo.toml");
    std::fs::read(&manifest).map_err(|e| {
        (
            5,
            format!("unreadable manifest {}: {e}", manifest.display()),
        )
    })?;
    let out = Command::new(cargo())
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--manifest-path",
        ])
        .arg(&manifest)
        .output()
        .map_err(|e| (5, format!("cannot run cargo metadata: {e}")))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let code = if msg.contains("failed to read") || msg.contains("No such file") {
            5
        } else {
            2
        };
        return Err((code, format!("cargo metadata failed: {msg}")));
    }
    serde_json::from_slice(&out.stdout)
        .map_err(|e| (2, format!("cargo metadata output is not JSON: {e}")))
}

/// The package name in a cargo package id: `…#name@1.0.0`, or `…/name#1.0.0` when the URL ends in the name.
pub fn name_of_package_id(id: &str) -> String {
    let (url, frag) = id.rsplit_once('#').unwrap_or((id, ""));
    if let Some((name, _)) = frag.split_once('@') {
        return name.to_string();
    }
    url.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string()
}

/// The WK0 isolated build: `cargo build --locked -p <each WK0 crate present>` at `root`. Returns the receipt line and
/// its findings.
pub fn wk0_build(ms: &Milestones, root: &Path, members: &[WsPkg]) -> (Value, Vec<Finding>) {
    let wk0: Vec<String> = ms.get("WK0").map(|m| m.creates.clone()).unwrap_or_default();
    let present: Vec<&String> = wk0
        .iter()
        .filter(|c| members.iter().any(|p| &p.name == *c))
        .collect();
    let absent: Vec<&String> = wk0.iter().filter(|c| !present.contains(c)).collect();
    if present.is_empty() {
        // `cargo build` with no `-p` would build the whole workspace: refuse a vacuous WK0 build.
        let receipt = json!({"kind": "wk0_build", "command": Value::Null, "exit": Value::Null, "absent": absent,
                             "forl_crates_built": [], "packages_built": 0});
        let f = Finding::new(
            "milestone/wk0-build-empty",
            "WK0",
            "no WK0 crate is a member of this workspace, so the WK0 isolated build has nothing to build".to_string(),
        );
        return (receipt, vec![f]);
    }
    let mut cmd = Command::new(cargo());
    cmd.args([
        "build",
        "--locked",
        "--message-format=json-render-diagnostics",
    ])
    .arg("--manifest-path")
    .arg(root.join("Cargo.toml"));
    for c in &present {
        cmd.args(["-p", c.as_str()]);
    }
    let started = std::time::Instant::now();
    let out = cmd.output();
    let mut findings = Vec::new();
    let forl = ms.all_crates();
    let wk0_set: BTreeSet<&String> = wk0.iter().collect();
    let (exit, built, tail) = match out {
        Ok(o) => {
            let mut built: BTreeSet<String> = BTreeSet::new();
            for l in String::from_utf8_lossy(&o.stdout).lines() {
                if let Ok(v) = serde_json::from_str::<Value>(l)
                    && v["reason"] == "compiler-artifact"
                    && let Some(id) = v["package_id"].as_str()
                {
                    built.insert(name_of_package_id(id));
                }
            }
            let err = String::from_utf8_lossy(&o.stderr);
            let tail: Vec<String> = err
                .lines()
                .rev()
                .take(15)
                .map(str::to_string)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            (o.status.code().unwrap_or(-1), built, tail)
        }
        Err(e) => (
            -1,
            BTreeSet::new(),
            vec![format!("cannot run cargo build: {e}")],
        ),
    };
    let forl_built: Vec<&String> = built.iter().filter(|n| forl.contains(*n)).collect();
    if exit != 0 {
        findings.push(Finding::new(
            "milestone/wk0-build-failed",
            "WK0",
            format!(
                "cargo build of the WK0 set exited {exit}: {}",
                tail.join(" | ")
            ),
        ));
    }
    for n in &forl_built {
        if !wk0_set.contains(n) {
            let mut x = Finding::new(
                "milestone/wk0-build-closure",
                "WK0",
                format!(
                    "the WK0 isolated build compiled {n}, which {} creates",
                    ms.created_at(n).join(", ")
                ),
            );
            x.to = n.to_string();
            findings.push(x);
        }
    }
    let lock = std::fs::read(root.join("Cargo.lock"))
        .map(|b| blake3_hex(&b))
        .unwrap_or_default();
    let receipt = json!({
        "kind": "wk0_build",
        "command": format!("cargo build --locked {}", present.iter().map(|c| format!("-p {c}")).collect::<Vec<_>>().join(" ")),
        "exit": exit,
        "forl_crates_built": forl_built,
        "packages_built": built.len(),
        "absent": absent,
        "cargo_lock_blake3": lock,
        "duration_s": started.elapsed().as_secs(),
        "stderr_tail": if exit == 0 { Vec::new() } else { tail },
    });
    (receipt, findings)
}

#[derive(Debug, Default)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub build: Option<Value>,
    pub summary: Vec<Value>,
}

impl Report {
    pub fn exit_code(&self) -> i32 {
        if self.findings.is_empty() { 0 } else { 8 }
    }

    pub fn to_jsonl(&self, current: &str) -> String {
        let mut fs = self.findings.clone();
        fs.sort();
        fs.dedup();
        let mut out = String::new();
        for f in &fs {
            out.push_str(&f.to_json().to_string());
            out.push('\n');
        }
        if let Some(b) = &self.build {
            out.push_str(&b.to_string());
            out.push('\n');
        }
        let mut by_rule: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &fs {
            *by_rule.entry(f.rule.as_str()).or_default() += 1;
        }
        let summary = json!({
            "kind": "summary", "tool": "xtask lint milestone", "current": current, "findings": fs.len(),
            "by_rule": by_rule, "milestones": self.summary, "exit": self.exit_code(),
        });
        out.push_str(&summary.to_string());
        out.push('\n');
        out
    }
}

fn read_text(path: &Path, what: &str) -> Result<String, (i32, String)> {
    let b = std::fs::read(path)
        .map_err(|e| (5, format!("unreadable {what} {}: {e}", path.display())))?;
    String::from_utf8(b).map_err(|_| (2, format!("{what} {} is not UTF-8", path.display())))
}

/// Read and parse both registries. Errors carry their §69.7 exit.
pub fn load(registry: &Path, milestones: &Path) -> Result<(Registry, Milestones), (i32, String)> {
    let reg = crate::deps_lint::parse_registry(&read_text(registry, "registry")?)
        .map_err(|e| (e.exit_code(), e.message().to_string()))?;
    let ms = parse(&read_text(milestones, "milestones")?).map_err(|e| (2, e))?;
    Ok((reg, ms))
}

/// The whole lint.
pub fn lint(
    root: &Path,
    registry: &Path,
    milestones: &Path,
    build: bool,
) -> Result<(Report, Milestones), (i32, String)> {
    let (reg, ms) = load(registry, milestones)?;
    let meta = metadata_no_deps(root)?;
    let members = members_from_metadata(&meta).map_err(|e| (2, e))?;
    let mut rep = Report::default();
    rep.findings.extend(crosscheck(&ms, &reg));
    rep.findings.extend(unknown_members(&ms, &members));
    rep.findings.extend(check_closure(&ms, &reg, &members));
    for m in &ms.milestones {
        let crates = ms.crates_upto(&m.id);
        let in_ws: Vec<&String> = members
            .iter()
            .map(|p| &p.name)
            .filter(|n| crates.contains(*n))
            .collect();
        rep.summary.push(json!({
            "milestone": m.id, "ordinal": m.ordinal, "closure_crates": crates.len(),
            "closure_features": ms.features_upto(&m.id).len(), "workspace_members_in_closure": in_ws,
        }));
    }
    if build {
        let (receipt, fs) = wk0_build(&ms, root, &members);
        rep.build = Some(receipt);
        rep.findings.extend(fs);
    }
    Ok((rep, ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_id_names() {
        assert_eq!(
            name_of_package_id("path+file:///w/crates/forl-types#0.0.0"),
            "forl-types"
        );
        assert_eq!(
            name_of_package_id("path+file:///w/crates/types#forl-types@0.0.0"),
            "forl-types"
        );
        assert_eq!(
            name_of_package_id(
                "registry+https://github.com/rust-lang/crates.io-index#blake3@1.8.2"
            ),
            "blake3"
        );
    }

    #[test]
    fn chains_keep_the_branches_apart() {
        let ms = parse(
            &std::fs::read_to_string(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../registries/milestones.toml"
            ))
            .unwrap(),
        )
        .unwrap();
        let ids = |m: &str| -> Vec<String> { ms.chain(m).iter().map(|x| x.id.clone()).collect() };
        assert_eq!(ids("M2-PILOT"), ["WK0", "M0", "M1", "M2-PILOT"]);
        assert_eq!(ids("M2-PUBLIC"), ["WK0", "M0", "M1", "M2-PUBLIC"]);
        assert_eq!(
            ids("M3"),
            ["WK0", "M0", "M1", "M2-PILOT", "M2-PUBLIC", "M3"]
        );
        assert!(
            ms.features_upto("M2-PILOT")
                .contains(&("forl-recon".into(), "rcn0-parity".into()))
        );
        assert!(
            !ms.features_upto("M2-PUBLIC")
                .contains(&("forl-recon".into(), "rcn0-parity".into()))
        );
        assert_eq!(
            ms.ids_for_phase("M2"),
            BTreeSet::from(["M2-PILOT".to_string(), "M2-PUBLIC".to_string()])
        );
        assert_eq!(
            ms.ids_for_phase("M2-PILOT"),
            BTreeSet::from(["M2-PILOT".to_string()])
        );
        assert_eq!(ms.crates_upto("WK0").len(), 6);
        assert_eq!(ms.all_crates().len(), 75);
    }

    #[test]
    fn schema_is_strict() {
        let live = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../registries/milestones.toml"
        ))
        .unwrap();
        assert!(parse(&live).is_ok());
        assert!(parse(&live.replace("ordinal = 7", "ordinal = 8")).is_err());
        assert!(parse(&live.replace("current = \"WK0\"", "current = \"M9\"")).is_err());
        assert!(parse(&live.replacen("branch_of = \"M2\"\n", "", 1)).is_err());
        assert!(parse(&live.replace("\"forl-vv/vv-m0\"", "\"forl-vv\"")).is_err());
        assert!(parse(&live.replace("forl.milestones.v1", "forl.milestones.v0")).is_err());
    }
}
