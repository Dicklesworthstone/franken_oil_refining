//! `xtask lint deps`: L-1 (layer direction), L-2 (formats; no IO in S0) and L-4 (confinement) over
//! `registries/crates.toml` (plan §60.2–§60.5; bead BD-023).
//!
//! The lint is a pure function of three inputs, all digested in the report header:
//! - the registry bytes;
//! - the canonicalized `cargo metadata` JSON, with every path made repository-relative;
//! - the source snapshot: sorted (relative path, BLAKE3) pairs for every file the L-2 source pass reads.
//!
//! The same inputs give the same report on both ISAs and from any checkout root.
//!
//! Exits (§69.7; no `FORL-REF` code is printed):
//! - 0: clean;
//! - 8: a finding;
//! - 2: a malformed registry, or unparseable metadata or source;
//! - 5: an unreadable registry or manifest;
//! - 6: a crate name that matches two registry rows, or a name that resolves to two workspace packages.

use crate::deps_source;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The seven layers of §60.2, in order.
pub const LAYERS: &[&str] = &["S0", "S1", "K", "E", "V", "U", "T"];
/// The registry schema this lint reads.
pub const SCHEMA: &str = "forl.crates.v1";
/// The lint ids this module owns (BD-024 enters them in the workspace-lint roster).
pub const LINT_IDS: &[&str] = &["L-1", "L-2", "L-4"];

// ---------------------------------------------------------------------------------------------------------------------
// Registry
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LateDep {
    pub to: String,
    pub feature: String,
    pub phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feature {
    pub name: String,
    pub phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateRow {
    pub name: String,
    pub layer: String,
    pub tier: Option<String>,
    pub first: String,
    pub deps: Vec<String>,
    pub late_deps: Vec<LateDep>,
    /// (to, declared label), e.g. ("forl-unitops", "K3->K3").
    pub same_layer: Vec<(String, String)>,
    pub features: Vec<Feature>,
    pub upstream: Vec<String>,
    pub island: Option<String>,
    pub any_deps: bool,
}

#[derive(Debug, Clone)]
pub struct Upstream {
    pub name: String,
    pub crates: Vec<String>,
    pub io: bool,
    pub link: bool,
    pub sole_importer: Option<String>,
    pub confinement: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DevRule {
    pub id: String,
    pub targets: Vec<String>,
    pub allowed_from: Vec<String>,
    pub allowed_layers: Vec<String>,
    pub planner_side: bool,
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct Formats {
    pub digest_type: String,
    pub digest_home: String,
    pub codec_home: String,
    pub codec_trait_patterns: Vec<String>,
    pub receipt_schema_home: String,
}

#[derive(Debug, Clone, Default)]
pub struct Registry {
    pub phases: Vec<String>,
    pub branches: BTreeMap<String, String>,
    pub layers: BTreeMap<String, Vec<String>>,
    pub tiers: Vec<String>,
    pub crates: BTreeMap<String, CrateRow>,
    pub upstreams: Vec<Upstream>,
    pub dev_rules: Vec<DevRule>,
    pub planner_root: Option<String>,
    pub formats: Formats,
    pub open_own_09: Vec<String>,
}

/// Why a registry was refused: `Malformed` exits 2, `Ambiguous` exits 6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    Malformed(String),
    Ambiguous(String),
}

impl RegistryError {
    pub fn exit_code(&self) -> i32 {
        match self {
            RegistryError::Malformed(_) => 2,
            RegistryError::Ambiguous(_) => 6,
        }
    }
    pub fn message(&self) -> &str {
        match self {
            RegistryError::Malformed(m) | RegistryError::Ambiguous(m) => m,
        }
    }
}

fn bad(msg: impl Into<String>) -> RegistryError {
    RegistryError::Malformed(msg.into())
}

fn s_list(v: Option<&toml::Value>, at: &str) -> Result<Vec<String>, RegistryError> {
    match v {
        None => Ok(Vec::new()),
        Some(toml::Value::Array(a)) => a
            .iter()
            .map(|x| {
                x.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| bad(format!("{at}: expected a list of strings")))
            })
            .collect(),
        Some(_) => Err(bad(format!("{at}: expected a list of strings"))),
    }
}

fn s_req(t: &toml::Table, key: &str, at: &str) -> Result<String, RegistryError> {
    t.get(key)
        .and_then(toml::Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| bad(format!("{at}: missing string `{key}`")))
}

fn s_opt(t: &toml::Table, key: &str) -> Option<String> {
    t.get(key).and_then(toml::Value::as_str).map(str::to_string)
}

fn tables<'a>(v: Option<&'a toml::Value>, at: &str) -> Result<Vec<&'a toml::Table>, RegistryError> {
    match v {
        None => Ok(Vec::new()),
        Some(toml::Value::Array(a)) => a
            .iter()
            .map(|x| {
                x.as_table()
                    .ok_or_else(|| bad(format!("{at}: expected tables")))
            })
            .collect(),
        Some(_) => Err(bad(format!("{at}: expected an array of tables"))),
    }
}

impl Registry {
    /// The rank of a phase (`M2-PILOT` ranks with `M2`), or `None` for an unknown phase.
    pub fn rank(&self, phase: &str) -> Option<usize> {
        let base = self
            .branches
            .get(phase)
            .map(String::as_str)
            .unwrap_or(phase);
        self.phases.iter().position(|p| p == base)
    }

    pub fn tier_rank(&self, tier: &str) -> Option<usize> {
        self.tiers.iter().position(|t| t == tier)
    }

    pub fn may_depend(&self, from_layer: &str, to_layer: &str) -> bool {
        self.layers
            .get(from_layer)
            .is_some_and(|l| l.iter().any(|x| x == to_layer))
    }

    /// The upstream row a package name belongs to, if any.
    pub fn upstream_of(&self, package: &str) -> Option<&Upstream> {
        self.upstreams
            .iter()
            .find(|u| u.crates.iter().any(|c| c == package))
    }

    /// The planner side (ADR-010): `planner_root` and its registry `deps` closure (late edges excluded).
    pub fn planner_side(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let Some(root) = &self.planner_root else {
            return out;
        };
        let mut todo = vec![root.clone()];
        while let Some(c) = todo.pop() {
            if !out.insert(c.clone()) {
                continue;
            }
            if let Some(row) = self.crates.get(&c) {
                todo.extend(row.deps.iter().cloned());
            }
        }
        out
    }
}

/// Parse and validate `registries/crates.toml`.
pub fn parse_registry(text: &str) -> Result<Registry, RegistryError> {
    let doc: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| bad(format!("not TOML: {}", e.message())))?;
    let schema = s_req(&doc, "schema", "registry")?;
    if schema != SCHEMA {
        return Err(bad(format!("schema `{schema}`, expected `{SCHEMA}`")));
    }
    let mut reg = Registry::default();

    let phases = doc
        .get("phases")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| bad("missing [phases]"))?;
    reg.phases = s_list(phases.get("order"), "phases.order")?;
    if reg.phases.is_empty() {
        return Err(bad("phases.order is empty"));
    }
    if let Some(b) = phases.get("branches").and_then(toml::Value::as_table) {
        for (k, v) in b {
            let base = v
                .as_str()
                .ok_or_else(|| bad("phases.branches: expected strings"))?;
            if !reg.phases.iter().any(|p| p == base) {
                return Err(bad(format!(
                    "phases.branches: `{k}` names unknown phase `{base}`"
                )));
            }
            reg.branches.insert(k.clone(), base.to_string());
        }
    }

    let layers = doc
        .get("layers")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| bad("missing [layers]"))?;
    for l in LAYERS {
        let may = s_list(layers.get(*l), &format!("layers.{l}"))?;
        if may.is_empty() {
            return Err(bad(format!("layers.{l}: missing or empty")));
        }
        for m in &may {
            if !LAYERS.contains(&m.as_str()) {
                return Err(bad(format!("layers.{l}: unknown layer `{m}`")));
            }
        }
        reg.layers.insert((*l).to_string(), may);
    }
    for k in layers.keys() {
        if !LAYERS.contains(&k.as_str()) {
            return Err(bad(format!("[layers]: unknown layer `{k}`")));
        }
    }
    reg.tiers = s_list(
        doc.get("tiers")
            .and_then(toml::Value::as_table)
            .and_then(|t| t.get("order")),
        "tiers.order",
    )?;
    if reg.tiers.is_empty() {
        return Err(bad("tiers.order is empty"));
    }

    if let Some(p) = doc
        .get("policy")
        .and_then(toml::Value::as_table)
        .and_then(|t| t.get("open_own_09"))
        .and_then(toml::Value::as_table)
    {
        reg.open_own_09 = s_list(p.get("crates"), "policy.open_own_09.crates")?;
    }

    let f = doc
        .get("formats")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| bad("missing [formats]"))?;
    reg.formats = Formats {
        digest_type: s_req(f, "digest_type", "formats")?,
        digest_home: s_req(f, "digest_home", "formats")?,
        codec_home: s_req(f, "codec_home", "formats")?,
        codec_trait_patterns: s_list(
            f.get("codec_trait_patterns"),
            "formats.codec_trait_patterns",
        )?,
        receipt_schema_home: s_req(f, "receipt_schema_home", "formats")?,
    };

    for (i, u) in tables(doc.get("upstream"), "upstream")?
        .into_iter()
        .enumerate()
    {
        let at = format!("upstream[{i}]");
        let name = s_req(u, "name", &at)?;
        if reg.upstreams.iter().any(|x| x.name == name) {
            return Err(RegistryError::Ambiguous(format!(
                "upstream `{name}` has two rows"
            )));
        }
        reg.upstreams.push(Upstream {
            crates: s_list(u.get("crates"), &format!("{at}.crates"))?,
            io: u
                .get("io")
                .and_then(toml::Value::as_bool)
                .ok_or_else(|| bad(format!("{at}: missing bool `io`")))?,
            link: u.get("link").and_then(toml::Value::as_bool).unwrap_or(true),
            sole_importer: s_opt(u, "sole_importer"),
            confinement: s_opt(u, "confinement"),
            name,
        });
    }

    let mut seen_rows: BTreeMap<String, String> = BTreeMap::new();
    for (i, c) in tables(doc.get("crate"), "crate")?.into_iter().enumerate() {
        let at = format!("crate[{i}]");
        let name = s_req(c, "name", &at)?;
        let at = format!("crate `{name}`");
        let canon = toml::to_string(c).unwrap_or_default();
        if let Some(prev) = seen_rows.get(&name) {
            return Err(if *prev == canon {
                bad(format!("duplicate row for `{name}`"))
            } else {
                RegistryError::Ambiguous(format!("crate name `{name}` matches two rows"))
            });
        }
        seen_rows.insert(name.clone(), canon);
        let layer = s_req(c, "layer", &at)?;
        if !LAYERS.contains(&layer.as_str()) {
            return Err(bad(format!("{at}: unknown layer `{layer}`")));
        }
        let tier = s_opt(c, "tier");
        match (&tier, layer.as_str()) {
            (None, "K") => return Err(bad(format!("{at}: a K row needs a tier"))),
            (Some(t), "K") if reg.tier_rank(t).is_none() => {
                return Err(bad(format!("{at}: unknown tier `{t}`")));
            }
            (Some(t), l) if l != "K" => return Err(bad(format!("{at}: tier `{t}` on a {l} row"))),
            _ => {}
        }
        let first = s_req(c, "first", &at)?;
        let first_rank = reg
            .rank(&first)
            .ok_or_else(|| bad(format!("{at}: unknown phase `{first}`")))?;
        let mut features = Vec::new();
        for (j, ft) in tables(c.get("features"), &format!("{at}.features"))?
            .into_iter()
            .enumerate()
        {
            let fat = format!("{at}.features[{j}]");
            let fname = s_req(ft, "name", &fat)?;
            let phase = s_req(ft, "phase", &fat)?;
            let r = reg
                .rank(&phase)
                .ok_or_else(|| bad(format!("{fat}: unknown phase `{phase}`")))?;
            if r < first_rank {
                return Err(bad(format!(
                    "{at}: first phase {first} is later than feature `{fname}`'s phase {phase}"
                )));
            }
            features.push(Feature { name: fname, phase });
        }
        let mut late_deps = Vec::new();
        for (j, ld) in tables(c.get("late_deps"), &format!("{at}.late_deps"))?
            .into_iter()
            .enumerate()
        {
            let lat = format!("{at}.late_deps[{j}]");
            let to = s_req(ld, "to", &lat)?;
            let feature = s_req(ld, "feature", &lat)?;
            let phase = s_req(ld, "phase", &lat)?;
            match features.iter().find(|f| f.name == feature) {
                None => {
                    return Err(bad(format!(
                        "{lat}: feature `{feature}` is not in the row's features"
                    )));
                }
                Some(f) if f.phase != phase => {
                    return Err(bad(format!(
                        "{lat}: phase {phase} differs from feature `{feature}`'s {}",
                        f.phase
                    )));
                }
                _ => {}
            }
            late_deps.push(LateDep { to, feature, phase });
        }
        let mut same_layer = Vec::new();
        for (j, sl) in tables(c.get("same_layer"), &format!("{at}.same_layer"))?
            .into_iter()
            .enumerate()
        {
            let sat = format!("{at}.same_layer[{j}]");
            same_layer.push((s_req(sl, "to", &sat)?, s_req(sl, "declared", &sat)?));
        }
        let island = s_opt(c, "island");
        if let Some(isl) = &island
            && !crate::unsafe_lint::ISLANDS.contains(&isl.as_str())
            && !crate::unsafe_lint::ISLAND_PARENTS
                .iter()
                .any(|p| isl.starts_with(&format!("{p}/")))
        {
            return Err(bad(format!("{at}: unknown island `{isl}`")));
        }
        reg.crates.insert(
            name.clone(),
            CrateRow {
                deps: s_list(c.get("deps"), &format!("{at}.deps"))?,
                upstream: s_list(c.get("upstream"), &format!("{at}.upstream"))?,
                any_deps: c
                    .get("any_deps")
                    .and_then(toml::Value::as_bool)
                    .unwrap_or(false),
                name,
                layer,
                tier,
                first,
                late_deps,
                same_layer,
                features,
                island,
            },
        );
    }
    if reg.crates.is_empty() {
        return Err(bad("no [[crate]] rows"));
    }

    // Cross-row checks: every name resolves; same-layer declarations match the deps exactly.
    for row in reg.crates.values() {
        let at = format!("crate `{}`", row.name);
        let mut all: Vec<&str> = row.deps.iter().map(String::as_str).collect();
        all.extend(row.late_deps.iter().map(|l| l.to.as_str()));
        for d in &all {
            if !reg.crates.contains_key(*d) {
                return Err(bad(format!("{at}: dependency `{d}` has no row")));
            }
        }
        for u in &row.upstream {
            if !reg.upstreams.iter().any(|x| &x.name == u) {
                return Err(bad(format!("{at}: upstream `{u}` has no [[upstream]] row")));
            }
        }
        let same: BTreeSet<&str> = all
            .iter()
            .copied()
            .filter(|d| {
                (row.layer == "K" || row.layer == "E")
                    && reg.crates.get(*d).is_some_and(|r| r.layer == row.layer)
            })
            .collect();
        let declared: BTreeSet<&str> = row.same_layer.iter().map(|(t, _)| t.as_str()).collect();
        if same != declared {
            return Err(bad(format!(
                "{at}: same_layer {declared:?} differs from its same-layer deps {same:?} (§60.2: every K and E \
                 same-layer edge is declared)"
            )));
        }
        for (to, label) in &row.same_layer {
            let want = if row.layer == "K" {
                format!(
                    "{}->{}",
                    row.tier.as_deref().unwrap_or("?"),
                    reg.crates[to].tier.as_deref().unwrap_or("?")
                )
            } else {
                format!("{0}->{0}", row.layer)
            };
            if *label != want {
                return Err(bad(format!(
                    "{at}: same_layer `{to}` declared `{label}`, the rows say `{want}`"
                )));
            }
        }
    }
    for u in &reg.upstreams {
        if let Some(s) = &u.sole_importer
            && !reg.crates.contains_key(s)
        {
            return Err(bad(format!(
                "upstream `{}`: sole_importer `{s}` has no row",
                u.name
            )));
        }
    }

    if let Some(d) = doc.get("dev_rules").and_then(toml::Value::as_table) {
        reg.planner_root = s_opt(d, "planner_root");
        if let Some(r) = &reg.planner_root
            && !reg.crates.contains_key(r)
        {
            return Err(bad(format!("dev_rules.planner_root `{r}` has no row")));
        }
        for (i, r) in tables(d.get("rule"), "dev_rules.rule")?
            .into_iter()
            .enumerate()
        {
            let at = format!("dev_rules.rule[{i}]");
            let mut targets = s_list(r.get("targets"), &format!("{at}.targets"))?;
            if let Some(t) = s_opt(r, "target") {
                targets.push(t);
            }
            let planner_side = match s_opt(r, "forbidden_from").as_deref() {
                None => false,
                Some("planner_side") => true,
                Some(x) => return Err(bad(format!("{at}: unknown forbidden_from `{x}`"))),
            };
            if planner_side && reg.planner_root.is_none() {
                return Err(bad(format!(
                    "{at}: planner_side needs dev_rules.planner_root"
                )));
            }
            let rule = DevRule {
                id: s_req(r, "id", &at)?,
                allowed_from: s_list(r.get("allowed_from"), &format!("{at}.allowed_from"))?,
                allowed_layers: s_list(r.get("allowed_layers"), &format!("{at}.allowed_layers"))?,
                text: s_opt(r, "text").unwrap_or_default(),
                targets,
                planner_side,
            };
            for n in rule.targets.iter().chain(&rule.allowed_from) {
                if !reg.crates.contains_key(n) {
                    return Err(bad(format!("{at}: `{n}` has no row")));
                }
            }
            reg.dev_rules.push(rule);
        }
    }
    // A cycle in the declared same-layer graph is a finding (exit 8, `check_graph`), not a malformed registry.
    Ok(reg)
}

/// Cycles in the declared same-layer graph (each as a closed path), sorted.
pub fn same_layer_cycles(reg: &Registry) -> Vec<Vec<String>> {
    let graph: BTreeMap<&str, Vec<&str>> = reg
        .crates
        .values()
        .map(|r| {
            (
                r.name.as_str(),
                r.same_layer.iter().map(|(t, _)| t.as_str()).collect(),
            )
        })
        .collect();
    let mut out: BTreeSet<Vec<String>> = BTreeSet::new();
    // colour: 0 white, 1 on stack, 2 done
    let mut colour: BTreeMap<&str, u8> = BTreeMap::new();
    fn dfs<'a>(
        n: &'a str,
        g: &BTreeMap<&'a str, Vec<&'a str>>,
        colour: &mut BTreeMap<&'a str, u8>,
        stack: &mut Vec<&'a str>,
        out: &mut BTreeSet<Vec<String>>,
    ) {
        colour.insert(n, 1);
        stack.push(n);
        for &m in g.get(n).map(Vec::as_slice).unwrap_or(&[]) {
            match colour.get(m).copied().unwrap_or(0) {
                0 => dfs(m, g, colour, stack, out),
                1 => {
                    let pos = stack.iter().position(|x| *x == m).unwrap_or(0);
                    let mut cyc: Vec<String> = stack[pos..].iter().map(|s| s.to_string()).collect();
                    // rotate so the smallest name leads: one canonical spelling per cycle
                    let min = cyc
                        .iter()
                        .enumerate()
                        .min_by(|a, b| a.1.cmp(b.1))
                        .map(|x| x.0)
                        .unwrap_or(0);
                    cyc.rotate_left(min);
                    let lead = cyc[0].clone();
                    cyc.push(lead);
                    out.insert(cyc);
                }
                _ => {}
            }
        }
        stack.pop();
        colour.insert(n, 2);
    }
    let names: Vec<&str> = graph.keys().copied().collect();
    for n in names {
        if colour.get(n).copied().unwrap_or(0) == 0 {
            dfs(n, &graph, &mut colour, &mut Vec::new(), &mut out);
        }
    }
    out.into_iter().collect()
}

// ---------------------------------------------------------------------------------------------------------------------
// Workspace model (from `cargo metadata`)
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DepKind {
    Normal,
    Build,
    Dev,
}

impl DepKind {
    pub fn as_str(self) -> &'static str {
        match self {
            DepKind::Normal => "normal",
            DepKind::Build => "build",
            DepKind::Dev => "dev",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeclDep {
    /// The package name (not the rename).
    pub name: String,
    pub kind: DepKind,
    pub optional: bool,
    /// Features of the dependent that enable this optional dependency (transitively), sorted. `default` among them
    /// makes the dependency effectively unconditional.
    pub enabled_by: Vec<String>,
    pub target: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Member {
    pub name: String,
    /// Package directory, repository-relative ("" for the root).
    pub dir: String,
    pub deps: Vec<DeclDep>,
    pub features: BTreeMap<String, Vec<String>>,
    /// Test targets a dev dependency reaches: `lib (unit tests)`, `tests/<name>`, `benches/<name>`, `examples/<name>`.
    pub test_targets: Vec<String>,
    /// Package key in `packages`.
    pub key: String,
}

#[derive(Debug, Clone, Default)]
pub struct Workspace {
    pub root: PathBuf,
    pub members: BTreeMap<String, Member>,
    /// key → (name, version, source); key is `name@version (source)`, with path sources spelled `path`.
    pub packages: BTreeMap<String, (String, String, String)>,
    /// key → normal and build dependency keys (resolved, default features).
    pub resolve: BTreeMap<String, BTreeSet<String>>,
}

fn pkg_key(p: &Value) -> String {
    let src = p["source"].as_str().unwrap_or("path");
    format!(
        "{}@{} ({})",
        p["name"].as_str().unwrap_or_default(),
        p["version"].as_str().unwrap_or_default(),
        src
    )
}

/// The features of a package that enable dependency key `dep` (its rename or name), transitively.
fn enabling_features(features: &BTreeMap<String, Vec<String>>, dep: &str) -> Vec<String> {
    let direct = |vals: &[String]| {
        vals.iter()
            .any(|v| v == &format!("dep:{dep}") || v == dep || v.starts_with(&format!("{dep}/")))
    };
    let mut on: BTreeSet<String> = features
        .iter()
        .filter(|(_, v)| direct(v))
        .map(|(k, _)| k.clone())
        .collect();
    loop {
        let more: Vec<String> = features
            .iter()
            .filter(|(k, v)| !on.contains(*k) && v.iter().any(|x| on.contains(x)))
            .map(|(k, _)| k.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        on.extend(more);
    }
    on.into_iter().collect()
}

fn rel_path(root: &Path, p: &str) -> String {
    let pb = PathBuf::from(p);
    pb.strip_prefix(root)
        .map(|r| r.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| p.to_string())
}

/// Build the workspace model from `cargo metadata --format-version 1` output. Errors carry their exit code.
pub fn workspace_from_metadata(meta: &Value) -> Result<Workspace, (i32, String)> {
    let root = PathBuf::from(
        meta["workspace_root"]
            .as_str()
            .ok_or((2, "metadata has no workspace_root".to_string()))?,
    );
    let packages = meta["packages"]
        .as_array()
        .ok_or((2, "metadata has no packages".to_string()))?;
    let member_ids: BTreeSet<&str> = meta["workspace_members"]
        .as_array()
        .ok_or((2, "metadata has no workspace_members".to_string()))?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let mut ws = Workspace {
        root: root.clone(),
        ..Default::default()
    };
    let mut id_to_key: BTreeMap<String, String> = BTreeMap::new();
    for p in packages {
        let key = pkg_key(p);
        id_to_key.insert(
            p["id"].as_str().unwrap_or_default().to_string(),
            key.clone(),
        );
        ws.packages.insert(
            key.clone(),
            (
                p["name"].as_str().unwrap_or_default().to_string(),
                p["version"].as_str().unwrap_or_default().to_string(),
                p["source"].as_str().unwrap_or("path").to_string(),
            ),
        );
        if !member_ids.contains(p["id"].as_str().unwrap_or_default()) {
            continue;
        }
        let name = p["name"].as_str().unwrap_or_default().to_string();
        if ws.members.contains_key(&name) {
            return Err((
                6,
                format!("workspace package name `{name}` resolves to two packages"),
            ));
        }
        let features: BTreeMap<String, Vec<String>> = p["features"]
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(k, v)| {
                        (
                            k.clone(),
                            v.as_array()
                                .map(|a| {
                                    a.iter()
                                        .filter_map(|x| x.as_str().map(str::to_string))
                                        .collect()
                                })
                                .unwrap_or_default(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut deps = Vec::new();
        for d in p["dependencies"].as_array().cloned().unwrap_or_default() {
            let dname = d["name"].as_str().unwrap_or_default().to_string();
            let kind = match d["kind"].as_str() {
                None => DepKind::Normal,
                Some("build") => DepKind::Build,
                Some("dev") => DepKind::Dev,
                Some(k) => return Err((2, format!("`{name}`: unknown dependency kind `{k}`"))),
            };
            let optional = d["optional"].as_bool().unwrap_or(false);
            let dep_key = d["rename"].as_str().unwrap_or(&dname).to_string();
            deps.push(DeclDep {
                enabled_by: if optional {
                    enabling_features(&features, &dep_key)
                } else {
                    Vec::new()
                },
                name: dname,
                kind,
                optional,
                target: d["target"].as_str().map(str::to_string),
            });
        }
        deps.sort();
        deps.dedup();
        let manifest = p["manifest_path"].as_str().unwrap_or_default();
        let dir = rel_path(&root, manifest)
            .trim_end_matches("Cargo.toml")
            .trim_end_matches('/')
            .to_string();
        let mut test_targets = Vec::new();
        for t in p["targets"].as_array().cloned().unwrap_or_default() {
            let tname = t["name"].as_str().unwrap_or_default();
            for k in t["kind"].as_array().cloned().unwrap_or_default() {
                match k.as_str().unwrap_or_default() {
                    "lib" | "rlib" => test_targets.push("lib (unit tests)".to_string()),
                    "test" => test_targets.push(format!("tests/{tname}")),
                    "bench" => test_targets.push(format!("benches/{tname}")),
                    "example" => test_targets.push(format!("examples/{tname}")),
                    "bin" => test_targets.push(format!("bin {tname} (unit tests)")),
                    _ => {}
                }
            }
        }
        test_targets.sort();
        test_targets.dedup();
        ws.members.insert(
            name.clone(),
            Member {
                name,
                dir,
                deps,
                features,
                test_targets,
                key,
            },
        );
    }
    if let Some(nodes) = meta["resolve"]["nodes"].as_array() {
        for n in nodes {
            let Some(key) = id_to_key.get(n["id"].as_str().unwrap_or_default()) else {
                continue;
            };
            let mut out = BTreeSet::new();
            for d in n["deps"].as_array().cloned().unwrap_or_default() {
                let kinds = d["dep_kinds"].as_array().cloned().unwrap_or_default();
                let non_dev =
                    kinds.is_empty() || kinds.iter().any(|k| k["kind"].as_str() != Some("dev"));
                if non_dev && let Some(k) = id_to_key.get(d["pkg"].as_str().unwrap_or_default()) {
                    out.insert(k.clone());
                }
            }
            ws.resolve.insert(key.clone(), out);
        }
    } else {
        return Err((
            2,
            "metadata has no resolve graph (run without --no-deps)".to_string(),
        ));
    }
    Ok(ws)
}

/// The canonicalized metadata: names, versions, sources, declared edges and features, with no absolute path.
pub fn canonical_metadata(ws: &Workspace) -> Value {
    let members: Vec<Value> = ws
        .members
        .values()
        .map(|m| {
            json!({
                "name": m.name, "dir": m.dir, "features": m.features, "test_targets": m.test_targets,
                "deps": m.deps.iter().map(|d| json!({"name": d.name, "kind": d.kind.as_str(), "optional": d.optional,
                    "enabled_by": d.enabled_by, "target": d.target})).collect::<Vec<_>>(),
            })
        })
        .collect();
    let resolve: BTreeMap<&String, Vec<&String>> = ws
        .resolve
        .iter()
        .map(|(k, v)| (k, v.iter().collect()))
        .collect();
    json!({"members": members, "packages": ws.packages.keys().collect::<Vec<_>>(), "resolve": resolve})
}

// ---------------------------------------------------------------------------------------------------------------------
// Findings and the check
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub lint: String,
    pub subcase: String,
    pub krate: String,
    pub target: String,
    pub file: String,
    pub line: usize,
    pub detail: String,
}

impl Finding {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"kind": "finding", "lint": self.lint, "subcase": self.subcase, "crate": self.krate,
            "detail": self.detail});
        if !self.target.is_empty() {
            v["edge_to"] = json!(self.target);
        }
        if !self.file.is_empty() {
            v["file"] = json!(self.file);
            v["line"] = json!(self.line);
        }
        v
    }
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Lint ids to run (empty: all of `LINT_IDS`).
    pub only: Vec<String>,
    /// Restrict the checks to edges from, and sources of, one crate.
    pub krate: Option<String>,
}

impl Options {
    fn runs(&self, lint: &str) -> bool {
        self.only.is_empty() || self.only.iter().any(|o| o == lint)
    }
    fn covers(&self, krate: &str) -> bool {
        self.krate.as_deref().is_none_or(|k| k == krate)
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub header: Value,
    pub edges: Vec<Value>,
    pub dev_edges: Vec<Value>,
    pub upstream_edges: Vec<Value>,
    pub findings: Vec<Finding>,
    pub advisories: Vec<Value>,
}

impl Report {
    pub fn exit_code(&self) -> i32 {
        if self.findings.is_empty() { 0 } else { 8 }
    }

    /// The sorted JSONL report: header, normal and build edges, the `dev_edges` section, upstream edges, findings,
    /// advisories, summary.
    pub fn to_jsonl(&self) -> String {
        let mut out = String::new();
        let mut push = |v: &Value| {
            out.push_str(&v.to_string());
            out.push('\n');
        };
        push(&self.header);
        for e in &self.edges {
            push(e);
        }
        push(&json!({"kind": "section", "name": "dev_edges", "count": self.dev_edges.len()}));
        for e in &self.dev_edges {
            push(e);
        }
        for e in &self.upstream_edges {
            push(e);
        }
        for f in &self.findings {
            push(&f.to_json());
        }
        for a in &self.advisories {
            push(a);
        }
        push(
            &json!({"kind": "summary", "edges": self.edges.len(), "dev_edges": self.dev_edges.len(),
            "upstream_edges": self.upstream_edges.len(), "findings": self.findings.len(),
            "advisories": self.advisories.len(), "exit": self.exit_code()}),
        );
        out
    }
}

fn finding(lint: &str, subcase: &str, krate: &str, target: &str, detail: String) -> Finding {
    Finding {
        lint: lint.into(),
        subcase: subcase.into(),
        krate: krate.into(),
        target: target.into(),
        file: String::new(),
        line: 0,
        detail,
    }
}

/// Is `dep` behind a registered feature of `row` whose phase is at least `min_phase` (and never through `default`)?
fn behind_feature(
    reg: &Registry,
    row: &CrateRow,
    dep: &DeclDep,
    want: Option<&str>,
    min_rank: usize,
) -> bool {
    if !dep.optional || dep.enabled_by.iter().any(|f| f == "default") {
        return false;
    }
    dep.enabled_by.iter().any(|f| {
        want.is_none_or(|w| w == f)
            && row
                .features
                .iter()
                .any(|rf| &rf.name == f && reg.rank(&rf.phase).is_some_and(|r| r >= min_rank))
    })
}

/// A path from `from` to `to` over the members' normal and build edges (declared, optional included), if any.
fn member_path(ws: &Workspace, from: &str, to: &str) -> Option<Vec<String>> {
    let mut prev: BTreeMap<String, String> = BTreeMap::new();
    let mut seen = BTreeSet::from([from.to_string()]);
    let mut queue = std::collections::VecDeque::from([from.to_string()]);
    while let Some(n) = queue.pop_front() {
        if n == to {
            let mut path = vec![n.clone()];
            let mut cur = n;
            while let Some(p) = prev.get(&cur) {
                path.push(p.clone());
                cur = p.clone();
            }
            path.reverse();
            return Some(path);
        }
        if let Some(m) = ws.members.get(&n) {
            for d in &m.deps {
                if d.kind != DepKind::Dev
                    && ws.members.contains_key(&d.name)
                    && seen.insert(d.name.clone())
                {
                    prev.insert(d.name.clone(), n.clone());
                    queue.push_back(d.name.clone());
                }
            }
        }
    }
    None
}

/// Run L-1, L-4 and the graph half of L-2 over a workspace. Source halves come from [`deps_source`].
pub fn check_graph(
    reg: &Registry,
    ws: &Workspace,
    opts: &Options,
    report: &mut Report,
) -> Result<(), (i32, String)> {
    // Step 1: every workspace member has a row.
    for m in ws.members.keys() {
        if !reg.crates.contains_key(m) {
            return Err((
                2,
                format!("workspace crate `{m}` has no row in registries/crates.toml"),
            ));
        }
    }
    let planner = reg.planner_side();
    if opts.runs("L-1") && opts.krate.is_none() {
        for cyc in same_layer_cycles(reg) {
            report.findings.push(finding(
                "L-1",
                "same_layer_cycle",
                &cyc[0],
                &cyc[1],
                format!(
                    "declared same-layer edges form a cycle: {}",
                    cyc.join(" -> ")
                ),
            ));
        }
    }
    for (name, m) in &ws.members {
        let row = &reg.crates[name];
        if !opts.covers(name) {
            continue;
        }
        if opts.runs("L-1")
            && let Some(isl) = &row.island
        {
            report.findings.push(finding(
                "L-1",
                "island_in_main_workspace",
                name,
                "",
                format!("`{name}` belongs to the `{isl}` island and is never a main-workspace member (ADR-013)"),
            ));
        }
        for d in &m.deps {
            let to_row = reg.crates.get(&d.name);
            match (to_row, d.kind) {
                (Some(to), DepKind::Normal | DepKind::Build) => {
                    report.edges.push(json!({"kind": "edge", "from": name, "to": d.name, "dep_kind": d.kind.as_str(),
                        "optional": d.optional, "enabled_by": d.enabled_by, "target": d.target,
                        "from_layer": row.layer, "to_layer": to.layer, "from_tier": row.tier, "to_tier": to.tier,
                        "from_first": row.first, "to_first": to.first}));
                    if opts.runs("L-1") {
                        check_l1_edge(reg, row, to, d, report);
                    }
                }
                (Some(to), DepKind::Dev) => {
                    report.dev_edges.push(json!({"kind": "dev_edge", "from": name, "to": d.name,
                        "test_targets": m.test_targets, "from_layer": row.layer, "to_layer": to.layer}));
                    if opts.runs("L-1") {
                        check_dev_edge(reg, ws, &planner, row, to, m, report);
                    }
                }
                (None, kind) => {
                    let up = reg.upstream_of(&d.name);
                    let v = json!({"kind": if kind == DepKind::Dev { "dev_edge" } else { "upstream_edge" },
                        "from": name, "to": d.name, "dep_kind": kind.as_str(), "upstream": up.map(|u| &u.name),
                        "test_targets": if kind == DepKind::Dev { json!(m.test_targets) } else { Value::Null }});
                    if kind == DepKind::Dev {
                        report.dev_edges.push(v);
                    } else {
                        report.upstream_edges.push(v);
                    }
                    if opts.runs("L-4")
                        && let Some(u) = up
                    {
                        let breach =
                            !u.link || u.sole_importer.as_deref().is_some_and(|s| s != name);
                        if breach {
                            let what = if u.link {
                                format!(
                                    "only `{}` may name it",
                                    u.sole_importer.as_deref().unwrap_or("?")
                                )
                            } else {
                                "no FORL crate may take a crate edge on it (out of process)"
                                    .to_string()
                            };
                            let f = finding(
                                "L-4",
                                "confinement",
                                name,
                                &d.name,
                                format!(
                                    "{} dependency `{name}` -> `{}` breaches the L-4 row `{}`: {what}{}",
                                    kind.as_str(),
                                    d.name,
                                    u.confinement.as_deref().unwrap_or(&u.name),
                                    if kind == DepKind::Dev {
                                        format!("; test targets {}", m.test_targets.join(", "))
                                    } else {
                                        String::new()
                                    }
                                ),
                            );
                            report.findings.push(f);
                        }
                    }
                }
            }
        }
        if opts.runs("L-2") && row.layer == "S0" {
            check_l2_closure(reg, ws, row, m, report);
        }
    }
    Ok(())
}

fn check_l1_edge(reg: &Registry, row: &CrateRow, to: &CrateRow, d: &DeclDep, report: &mut Report) {
    let (a, b) = (row.name.as_str(), to.name.as_str());
    let ends = || {
        format!(
            "{a} ({} {} {}) -> {b} ({} {} {})",
            row.layer,
            row.tier.as_deref().unwrap_or("-"),
            row.first,
            to.layer,
            to.tier.as_deref().unwrap_or("-"),
            to.first
        )
    };
    if !reg.may_depend(&row.layer, &to.layer) {
        report.findings.push(finding(
            "L-1",
            "layer_upward",
            a,
            b,
            format!(
                "{}: layer {} may depend only on {:?} (§60.2)",
                ends(),
                row.layer,
                reg.layers[&row.layer]
            ),
        ));
    }
    if row.layer == to.layer && (row.layer == "K" || row.layer == "E") {
        if !row.same_layer.iter().any(|(t, _)| t == b) {
            report.findings.push(finding(
                "L-1",
                "same_layer_undeclared",
                a,
                b,
                format!(
                    "{}: a same-layer edge not declared in the row's same_layer (§60.2)",
                    ends()
                ),
            ));
        }
        if row.layer == "K"
            && let (Some(ta), Some(tb)) = (row.tier.as_deref(), to.tier.as_deref())
            && reg.tier_rank(tb) > reg.tier_rank(ta)
        {
            report.findings.push(finding(
                "L-1",
                "tier_upward",
                a,
                b,
                format!(
                    "{}: an upward K tier edge breaks the intended K order (§60.2; ADR-029)",
                    ends()
                ),
            ));
        }
    }
    let first_b = reg.rank(&to.first).unwrap_or(0);
    if first_b > reg.rank(&row.first).unwrap_or(0) && !behind_feature(reg, row, d, None, first_b) {
        report.findings.push(finding(
            "L-1",
            "late_edge_without_feature",
            a,
            b,
            format!(
                "{}: a later-phase edge must sit behind a registered feature of `{a}` whose phase is at least {} \
                 (§60.4); optional={}, enabled_by={:?}",
                ends(),
                to.first,
                d.optional,
                d.enabled_by
            ),
        ));
    }
    if row.any_deps {
        return;
    }
    if row.deps.iter().any(|x| x == b) {
        return;
    }
    match row.late_deps.iter().find(|l| l.to == b) {
        Some(l) => {
            let r = reg.rank(&l.phase).unwrap_or(0);
            if !behind_feature(reg, row, d, Some(&l.feature), r) {
                report.findings.push(finding(
                    "L-1",
                    "edge_not_in_crate_table",
                    a,
                    b,
                    format!(
                        "{}: §60.3 lists this edge only behind feature `{}` ({}); optional={}, enabled_by={:?}",
                        ends(),
                        l.feature,
                        l.phase,
                        d.optional,
                        d.enabled_by
                    ),
                ));
            }
        }
        None => report.findings.push(finding(
            "L-1",
            "edge_not_in_crate_table",
            a,
            b,
            format!(
                "{}: not in `{a}`'s §60.3 \"FORL deps\" cell; deps = {:?}",
                ends(),
                row.deps
            ),
        )),
    }
}

fn check_dev_edge(
    reg: &Registry,
    ws: &Workspace,
    planner: &BTreeSet<String>,
    row: &CrateRow,
    to: &CrateRow,
    m: &Member,
    report: &mut Report,
) {
    let (a, b) = (row.name.as_str(), to.name.as_str());
    let targets = m.test_targets.join(", ");
    for rule in &reg.dev_rules {
        if !rule.targets.iter().any(|t| t == b) || a == b {
            continue;
        }
        let breach = if rule.planner_side {
            planner.contains(a)
        } else {
            !rule.allowed_from.iter().any(|x| x == a) && !rule.allowed_layers.contains(&row.layer)
        };
        if breach {
            report.findings.push(finding(
                "L-1",
                "dev_edge_forbidden",
                a,
                b,
                format!(
                    "dev edge {a} -> {b} (test targets {targets}) breaches {}: {}; P3-L2 (2)(a). Fix (P3-L2 (3)): move \
                     the test to the dependent crate's own target or a forl-vv `vv-mN` feature, every case kept",
                    rule.id, rule.text
                ),
            ));
        }
    }
    if let Some(path) = member_path(ws, b, a) {
        report.findings.push(finding(
            "L-1",
            "dev_edge_cycle",
            a,
            b,
            format!(
                "dev edge {a} -> {b} (test targets {targets}) closes a cycle: {} (P3-L2 (2)(b): Cargo would build a \
                 second copy of `{a}`)",
                path.join(" -> ")
            ),
        ));
    }
}

fn check_l2_closure(
    reg: &Registry,
    ws: &Workspace,
    row: &CrateRow,
    m: &Member,
    report: &mut Report,
) {
    let a = row.name.as_str();
    // direct declared non-FORL deps (optional ones included) must be upstreams the row names
    for d in m.deps.iter().filter(|d| d.kind != DepKind::Dev) {
        if reg.crates.contains_key(&d.name) {
            let to = &reg.crates[&d.name];
            if to.layer != "S0" {
                report.findings.push(finding(
                    "L-2",
                    "closure_non_s0",
                    a,
                    &d.name,
                    format!(
                        "(a) S0 `{a}` depends on {} crate `{}`; S0 performs no IO (FE-02)",
                        to.layer, d.name
                    ),
                ));
            }
            continue;
        }
        let up = reg.upstream_of(&d.name);
        if let Some(u) = up
            && u.io
        {
            report.findings.push(finding(
                "L-2",
                "closure_io_upstream",
                a,
                &d.name,
                format!(
                    "(a) S0 `{a}` depends directly on `{}`, an upstream marked io = true",
                    d.name
                ),
            ));
        }
        if !up.is_some_and(|u| row.upstream.contains(&u.name)) {
            report.findings.push(finding(
                "L-2",
                "closure_upstream_not_named",
                a,
                &d.name,
                format!(
                    "(a) S0 `{a}` depends on `{}`, which its §60.3 row does not name as a pinned pure upstream \
                     (named: {:?})",
                    d.name, row.upstream
                ),
            ));
        }
    }
    // the resolved normal and build closure
    let mut seen = BTreeSet::new();
    let mut todo: Vec<String> = ws
        .resolve
        .get(&m.key)
        .map(|s| s.iter().cloned().collect())
        .unwrap_or_default();
    while let Some(k) = todo.pop() {
        if !seen.insert(k.clone()) {
            continue;
        }
        let name = ws.packages.get(&k).map(|p| p.0.clone()).unwrap_or_default();
        if let Some(r) = reg.crates.get(&name) {
            if r.layer != "S0" {
                report.findings.push(finding(
                    "L-2",
                    "closure_non_s0",
                    a,
                    &name,
                    format!(
                        "(a) {} crate `{name}` is in S0 `{a}`'s normal and build closure",
                        r.layer
                    ),
                ));
            }
        } else if let Some(u) = reg.upstream_of(&name)
            && u.io
        {
            report.findings.push(finding(
                "L-2",
                "closure_io_upstream",
                a,
                &name,
                format!(
                    "(a) `{name}` (upstream `{}`, io = true) is in S0 `{a}`'s closure",
                    u.name
                ),
            ));
        }
        if let Some(next) = ws.resolve.get(&k) {
            todo.extend(next.iter().cloned());
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Driver
// ---------------------------------------------------------------------------------------------------------------------

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// Run `cargo metadata` for the workspace at `root`. `--locked` when a lockfile exists (the lint never rewrites it);
/// `--offline` otherwise (fixture workspaces hold path dependencies only).
pub fn cargo_metadata(root: &Path) -> Result<Value, (i32, String)> {
    let manifest = root.join("Cargo.toml");
    if std::fs::metadata(&manifest).is_err() {
        return Err((5, format!("unreadable manifest {}", manifest.display())));
    }
    let lock = if root.join("Cargo.lock").is_file() {
        "--locked"
    } else {
        "--offline"
    };
    let out = Command::new(cargo())
        .args(["metadata", "--format-version", "1", lock, "--manifest-path"])
        .arg(&manifest)
        .output()
        .map_err(|e| (5, format!("cannot run cargo metadata: {e}")))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        // A manifest cargo cannot read is unreadable input (5); anything else it refuses is malformed (2).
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

/// The whole lint: read the registry, resolve the workspace, run the checks and the L-2 source pass.
pub fn lint(root: &Path, registry: &Path, opts: &Options) -> Result<Report, (i32, String)> {
    let bytes = std::fs::read(registry).map_err(|e| {
        (
            5,
            format!("unreadable registry {}: {e}", registry.display()),
        )
    })?;
    let text =
        String::from_utf8(bytes.clone()).map_err(|_| (2, "registry is not UTF-8".to_string()))?;
    let reg = parse_registry(&text).map_err(|e| (e.exit_code(), e.message().to_string()))?;
    let meta = cargo_metadata(root)?;
    let ws = workspace_from_metadata(&meta)?;
    lint_with(&reg, &bytes, &ws, opts)
}

/// The lint over already-loaded inputs (used by `lint` and by tests that build a workspace model directly).
pub fn lint_with(
    reg: &Registry,
    registry_bytes: &[u8],
    ws: &Workspace,
    opts: &Options,
) -> Result<Report, (i32, String)> {
    let mut report = Report::default();
    if let Some(k) = &opts.krate
        && !ws.members.contains_key(k)
    {
        return Err((2, format!("--crate `{k}` is not a workspace member")));
    }
    check_graph(reg, ws, opts, &mut report)?;

    // L-2 source halves: (b) IO paths in S0 sources; (c) format declarations outside S0. Advisories: domain tags.
    let mut snapshot: Vec<(String, String)> = Vec::new();
    for (name, m) in &ws.members {
        let row = &reg.crates[name];
        let files = crate::unsafe_lint::rust_files(&ws.root.join(&m.dir));
        for f in files {
            let rel = rel_path(&ws.root, &f.to_string_lossy());
            let src =
                std::fs::read(&f).map_err(|e| (5, format!("unreadable source {rel}: {e}")))?;
            snapshot.push((rel.clone(), crate::receipt::blake3_hex(&src)));
            if !opts.runs("L-2") || !opts.covers(name) {
                continue;
            }
            let text =
                String::from_utf8(src).map_err(|_| (2, format!("source {rel} is not UTF-8")))?;
            let in_test_dir = {
                let inner = rel.strip_prefix(&format!("{}/", m.dir)).unwrap_or(&rel);
                inner.starts_with("tests/") || inner.starts_with("benches/")
            };
            let scan = deps_source::scan(&text, in_test_dir, &reg.formats)
                .map_err(|e| (2, format!("source {rel} does not parse: {e}")))?;
            if row.layer == "S0" {
                for hit in scan.io {
                    report.findings.push(Finding {
                        lint: "L-2".into(),
                        subcase: "source_io_path".into(),
                        krate: name.clone(),
                        target: String::new(),
                        file: rel.clone(),
                        line: hit.line,
                        detail: format!(
                            "(b) S0 `{name}` uses `{}`{}; S0 performs no IO, file loading lives in S1/V (FE-02)",
                            hit.path,
                            if hit.in_test { " in test code" } else { "" }
                        ),
                    });
                }
            }
            for decl in scan.formats {
                let home = if decl.kind == "codec trait" {
                    &reg.formats.codec_home
                } else {
                    &reg.formats.digest_home
                };
                if name != home {
                    report.findings.push(Finding {
                        lint: "L-2".into(),
                        subcase: "format_declared_outside_s0".into(),
                        krate: name.clone(),
                        target: String::new(),
                        file: rel.clone(),
                        line: decl.line,
                        detail: format!(
                            "(c) {} crate `{name}` declares {} `{}`; durable formats live in S0 (`{home}`). Implement \
                             or use the S0 item instead",
                            row.layer, decl.kind, decl.item
                        ),
                    });
                }
            }
            if row.layer != "S0" {
                for tag in scan.domain_tags {
                    report.advisories.push(json!({"kind": "advisory", "lint": "L-2", "subcase": "domain_tag_outside_s0",
                        "crate": name, "file": rel, "line": tag.line, "tag": tag.item,
                        "detail": if tag.item == "forl.receipt.v1" {
                            format!("the receipt schema tag is declared in `{name}`; its home is `{}` (from M0)",
                                reg.formats.receipt_schema_home)
                        } else {
                            "a §62.3 domain tag declared as a code constant outside S0 (guidance, not a finding)".to_string()
                        }}));
                }
            }
        }
    }
    snapshot.sort();
    let snap_text: String = snapshot.iter().map(|(p, d)| format!("{p} {d}\n")).collect();
    let canon = canonical_metadata(ws);
    report.edges.sort_by_key(|v| v.to_string());
    report.dev_edges.sort_by_key(|v| v.to_string());
    report.upstream_edges.sort_by_key(|v| v.to_string());
    report.findings.sort();
    report.findings.dedup();
    report.advisories.sort_by_key(|v| v.to_string());
    report.header = json!({
        "kind": "header", "lint": "xtask lint deps", "bead": "BD-023", "lint_ids": LINT_IDS,
        "registry_blake3": crate::receipt::blake3_hex(registry_bytes),
        "registry_rows": reg.crates.len(),
        "metadata_blake3": crate::receipt::blake3_hex(canon.to_string().as_bytes()),
        "source_snapshot_blake3": crate::receipt::blake3_hex(format!("forl.lint_deps_sources.v1\n{snap_text}").as_bytes()),
        "source_files": snapshot.len(),
        "workspace_members": ws.members.keys().collect::<Vec<_>>(),
        "only": opts.only, "crate": opts.krate,
    });
    Ok(report)
}

// ---------------------------------------------------------------------------------------------------------------------
// The §60.3 transcription check (`deps_transcription_complete`)
// ---------------------------------------------------------------------------------------------------------------------

/// Compare the hand-transcribed registry with the mechanical transcription of §60.3
/// (`tests/fixtures/bd_023/sec_60_3_deps.toml`, written by `extract_sec_60_3.py`).
///
/// Per crate, three things must agree:
/// - the crate names in the "FORL deps" cell, against `deps` ∪ `late_deps`;
/// - the first phase;
/// - the layer.
///
/// The crate sets and the row count must agree too. Returns one line per difference, so an empty list means the two
/// transcriptions agree.
pub fn transcription_diff(reg: &Registry, mechanical: &str) -> Result<Vec<String>, String> {
    let doc: toml::Table = mechanical
        .parse()
        .map_err(|e: toml::de::Error| format!("not TOML: {}", e.message()))?;
    let count = doc
        .get("crate_count")
        .and_then(toml::Value::as_integer)
        .ok_or("no crate_count")?;
    let rows = doc
        .get("crate")
        .and_then(toml::Value::as_array)
        .ok_or("no [[crate]] rows")?;
    let mut out = Vec::new();
    if usize::try_from(count).ok() != Some(reg.crates.len()) {
        out.push(format!(
            "registry has {} rows, §60.3 has {count} crates",
            reg.crates.len()
        ));
    }
    let mut seen = BTreeSet::new();
    for r in rows {
        let t = r.as_table().ok_or("a [[crate]] row is not a table")?;
        let name = t
            .get("name")
            .and_then(toml::Value::as_str)
            .ok_or("a row has no name")?;
        seen.insert(name.to_string());
        let Some(row) = reg.crates.get(name) else {
            out.push(format!("`{name}`: in §60.3, no registry row"));
            continue;
        };
        let want: BTreeSet<String> = t
            .get("names")
            .and_then(toml::Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let mut have: BTreeSet<String> = row.deps.iter().cloned().collect();
        have.extend(row.late_deps.iter().map(|l| l.to.clone()));
        if want != have {
            let missing: Vec<&String> = want.difference(&have).collect();
            let extra: Vec<&String> = have.difference(&want).collect();
            out.push(format!(
                "`{name}`: deps differ from its §60.3 cell; missing {missing:?}, extra {extra:?}"
            ));
        }
        let first = t
            .get("first")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        if first != row.first {
            out.push(format!(
                "`{name}`: first phase {} in the registry, {first} in §60.3",
                row.first
            ));
        }
        let layer = t
            .get("layer_cell")
            .and_then(toml::Value::as_str)
            .and_then(|s| s.split_whitespace().next())
            .unwrap_or_default();
        if layer != row.layer {
            out.push(format!(
                "`{name}`: layer {} in the registry, {layer} in §60.3",
                row.layer
            ));
        }
    }
    for n in reg.crates.keys() {
        if !seen.contains(n) {
            out.push(format!("`{n}`: a registry row with no §60.3 crate"));
        }
    }
    Ok(out)
}
