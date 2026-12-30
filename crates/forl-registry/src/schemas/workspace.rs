//! The workspace registries: `crates.toml` (BD-023), `milestones.toml` (BD-024), `deps_allowlist.toml` (BD-025) and
//! `close_policy.toml` (BD-022). `xtask lint deps`, `lint milestone` and `lint close-reasons` read their rows from here.

use crate::ids::IdKind;
use crate::read::{Obj, R, document, invariant, is_utc_instant};
use crate::{ErrorKind, Milestone, RegistrySchema};
use std::collections::{BTreeMap, BTreeSet};

fn crate_name(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

// ---------------------------------------------------------------------------------------------------------------------
// crates.toml
// ---------------------------------------------------------------------------------------------------------------------

/// The crate table's schema (§60.3).
pub struct Crates;

/// A §60.2 layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    S0,
    S1,
    K,
    E,
    T,
    U,
    V,
}

impl Layer {
    pub const ALL: [Layer; 7] = [
        Layer::S0,
        Layer::S1,
        Layer::K,
        Layer::E,
        Layer::V,
        Layer::U,
        Layer::T,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Layer::S0 => "S0",
            Layer::S1 => "S1",
            Layer::K => "K",
            Layer::E => "E",
            Layer::V => "V",
            Layer::U => "U",
            Layer::T => "T",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Formats {
    pub codec_home: String,
    pub codec_trait_patterns: Vec<String>,
    pub digest_home: String,
    pub digest_type: String,
    pub receipt_schema_home: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    pub crates: Vec<String>,
    pub default: String,
    pub effect: String,
    pub ruling: String,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevRule {
    pub id: String,
    pub text: String,
    pub target: Option<String>,
    pub targets: Option<Vec<String>>,
    pub allowed_from: Option<Vec<String>>,
    pub allowed_layers: Option<Vec<String>>,
    pub forbidden_from: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feature {
    pub name: String,
    pub phase: String,
    pub blocked_by: Option<String>,
    pub note: Option<String>,
    pub spelling: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LateDep {
    pub to: String,
    pub feature: String,
    pub phase: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SameLayer {
    pub to: String,
    pub declared: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateRow {
    pub name: String,
    pub layer: Layer,
    pub codename: String,
    /// The phase that creates the crate (a `phases.order` entry or an M2 branch).
    pub first: String,
    pub kloc_m6: String,
    pub deps: Vec<String>,
    pub any_deps: bool,
    pub features: Vec<Feature>,
    pub island: Option<String>,
    pub kind: Option<String>,
    pub late_deps: Vec<LateDep>,
    pub note: Option<String>,
    pub policy: Option<String>,
    pub same_layer: Vec<SameLayer>,
    pub tier: Option<String>,
    pub upstream: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upstream {
    pub name: String,
    pub pin: String,
    pub io: bool,
    pub crates: Vec<String>,
    pub confinement: Option<String>,
    pub sole_importer: Option<String>,
    pub link: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CratesRows {
    pub plan_sections: String,
    pub layers: BTreeMap<String, Vec<String>>,
    pub phase_order: Vec<String>,
    pub phase_branches: BTreeMap<String, String>,
    pub tier_order: Vec<String>,
    pub formats: Formats,
    pub policies: BTreeMap<String, Policy>,
    pub planner_root: String,
    pub dev_rules: Vec<DevRule>,
    pub crates: BTreeMap<String, CrateRow>,
    pub upstream: BTreeMap<String, Upstream>,
}

const CRATES: &str = "crates";

/// What a same-layer edge is declared between: K rows by their tiers, E rows by their layer.
fn rung(row: &CrateRow) -> &str {
    row.tier.as_deref().unwrap_or(row.layer.as_str())
}

/// The rules that take more than one row: every name has a row, and every same-layer edge of K and E is declared.
fn check_rows(rows: &CratesRows) -> R<()> {
    let bad = |rule, row: &str, path: &str, detail: String| {
        Err(invariant(CRATES, rule, row, path, detail))
    };
    for l in Layer::ALL {
        if rows.layers.get(l.as_str()).is_none_or(Vec::is_empty) {
            let why = "the layers that this one may depend on are missing";
            return bad("crates/layers", l.as_str(), "layers", why.into());
        }
    }
    let mut named = rows
        .layers
        .iter()
        .flat_map(|(l, may)| may.iter().chain([l]));
    if let Some(l) = named.find(|l| Layer::ALL.iter().all(|k| k.as_str() != l.as_str())) {
        return bad(
            "crates/layers",
            l,
            "layers",
            format!("{l:?} is not a layer"),
        );
    }
    for (branch, base) in &rows.phase_branches {
        if !rows.phase_order.contains(base) {
            let why = format!("{base:?} is not in phases.order");
            return bad("crates/branch-unknown", branch, "phases.branches", why);
        }
    }
    let unknown = |name: &String| !rows.crates.contains_key(name);
    for row in rows.crates.values() {
        let edges = || row.deps.iter().chain(row.late_deps.iter().map(|l| &l.to));
        let mut all = edges().chain(row.same_layer.iter().map(|s| &s.to));
        if let Some(to) = all.find(|to| unknown(to)) {
            let why = format!("{to} is not a crate in the table");
            return bad("crates/edge-unknown", &row.name, "deps", why);
        }
        if let Some(u) = row
            .upstream
            .iter()
            .find(|u| !rows.upstream.contains_key(*u))
        {
            let why = format!("{u} is not an upstream in the table");
            return bad("crates/upstream-unknown", &row.name, "upstream", why);
        }
        let want: BTreeSet<(&str, String)> = edges()
            .map(|to| &rows.crates[to])
            .filter(|to| to.layer == row.layer && matches!(row.layer, Layer::K | Layer::E))
            .map(|to| (to.name.as_str(), format!("{}->{}", rung(row), rung(to))))
            .collect();
        let declared: BTreeSet<(&str, String)> = row
            .same_layer
            .iter()
            .map(|s| (s.to.as_str(), s.declared.clone()))
            .collect();
        if want != declared {
            let why = format!("declared {declared:?}, but the rows say {want:?} (§60.2)");
            return bad("crates/same-layer", &row.name, "same_layer", why);
        }
    }
    // Whose package it is decides who may import it (L-4), so no package may have two owners.
    let mut owner = BTreeMap::new();
    for u in rows.upstream.values() {
        for package in &u.crates {
            if let Some(other) = owner.insert(package, &u.name) {
                let why = format!("{package} is a package of {other} already");
                return bad("crates/package-twice", &u.name, "crates", why);
            }
        }
        if let Some(c) = u.sole_importer.as_ref().filter(|c| unknown(c)) {
            let why = format!("{c} is not a crate in the table");
            return bad("crates/importer-unknown", &u.name, "sole_importer", why);
        }
    }
    if unknown(&rows.planner_root) {
        let why = format!("{} is not a crate in the table", rows.planner_root);
        return bad("crates/rule-unknown", "-", "dev_rules.planner_root", why);
    }
    for r in &rows.dev_rules {
        let lists = r.targets.iter().chain(&r.allowed_from).flatten();
        if let Some(c) = r.target.iter().chain(lists).find(|c| unknown(c)) {
            let why = format!("{c} is not a crate in the table");
            return bad("crates/rule-unknown", &r.id, "dev_rules.rule", why);
        }
    }
    Ok(())
}

impl RegistrySchema for Crates {
    const NAME: &'static str = CRATES;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-023";
    type Rows = CratesRows;

    fn count(rows: &CratesRows) -> usize {
        rows.crates.len()
    }

    fn parse(bytes: &[u8]) -> R<CratesRows> {
        let t = document(CRATES, bytes)?;
        let mut root = Obj::root(CRATES, &t);
        root.schema("schema", "forl.crates.v1")?;
        let plan_sections = root.text("plan_sections")?;
        let layers = root.map_strs("layers")?;
        let mut ph = root.table("phases")?;
        let phase_order = ph.strs("order")?;
        let phase_branches = ph.map_str("branches")?;
        ph.finish()?;
        let mut ti = root.table("tiers")?;
        let tier_order = ti.strs("order")?;
        if tier_order.is_empty() {
            return ti.fail(ErrorKind::BadValue, "order", "it names no tier");
        }
        ti.finish()?;
        let mut f = root.table("formats")?;
        let formats = Formats {
            codec_home: f.text("codec_home")?,
            codec_trait_patterns: f.strs("codec_trait_patterns")?,
            digest_home: f.text("digest_home")?,
            digest_type: f.text("digest_type")?,
            receipt_schema_home: f.text("receipt_schema_home")?,
        };
        f.finish()?;
        let mut policies = BTreeMap::new();
        let mut pol = root.table("policy")?;
        let names: Vec<String> = pol.raw().keys().cloned().collect();
        for n in names {
            let mut p = pol.table(&n)?;
            policies.insert(
                n,
                Policy {
                    crates: p.strs("crates")?,
                    default: p.text("default")?,
                    effect: p.text("effect")?,
                    ruling: p.id("ruling", IdKind::Open)?,
                    status: p.text("status")?,
                },
            );
            p.finish()?;
        }
        pol.finish()?;
        let mut dr = root.table("dev_rules")?;
        let planner_root = dr.text("planner_root")?;
        let mut dev_rules = Vec::new();
        for mut r in dr.tables("rule")? {
            dev_rules.push(DevRule {
                id: r.text("id")?,
                text: r.text("text")?,
                target: r.opt_str("target")?,
                targets: r.opt_strs("targets")?,
                allowed_from: r.opt_strs("allowed_from")?,
                allowed_layers: r.opt_strs("allowed_layers")?,
                forbidden_from: r.opt_str("forbidden_from")?,
            });
            if let Some(from) = dev_rules.last().and_then(|r| r.forbidden_from.as_deref())
                && from != "planner_side"
            {
                let why = format!("{from:?} is not a side of the crate graph");
                return r.fail(ErrorKind::BadValue, "forbidden_from", why);
            }
            r.finish()?;
        }
        dr.finish()?;
        // A phase's place in the order; an M2 branch stands where M2 does.
        let place = |phase: &str| {
            let base = phase_branches.get(phase).map_or(phase, String::as_str);
            phase_order.iter().position(|p| p == base)
        };
        let tiers: BTreeSet<&str> = tier_order.iter().map(String::as_str).collect();
        let mut crates = BTreeMap::new();
        for mut o in root.tables("crate")? {
            let name = o.text("name")?;
            o.set_row(name.clone());
            if !crate_name(&name) {
                return o.fail(
                    ErrorKind::BadValue,
                    "name",
                    format!("{name:?} is not a crate name"),
                );
            }
            let layer = o.pick("layer", &Layer::ALL.map(|l| (l.as_str(), l)))?;
            let codename = o.text("codename")?;
            let first = o.str("first")?;
            if place(&first).is_none() {
                return o.fail(
                    ErrorKind::BadValue,
                    "first",
                    format!("{first:?} is not in phases.order or a branch"),
                );
            }
            let kloc_m6 = o.text("kloc_m6")?;
            let deps = o.strs("deps")?;
            let any_deps = o.opt_bool("any_deps")?.unwrap_or(false);
            let mut features = Vec::new();
            for mut fo in o.opt_tables("features")? {
                let feat = Feature {
                    name: fo.text("name")?,
                    phase: fo.str("phase")?,
                    blocked_by: fo.opt_str("blocked_by")?,
                    note: fo.opt_str("note")?,
                    spelling: fo.opt_str("spelling")?,
                };
                if place(&feat.phase).is_none() {
                    return fo.fail(
                        ErrorKind::BadValue,
                        "phase",
                        format!("{:?} is not a phase", feat.phase),
                    );
                }
                if place(&feat.phase) < place(&first) {
                    return Err(fo.invariant(
                        "crates/feature-early",
                        "phase",
                        format!(
                            "{} is of {}, but its crate begins at {first}",
                            feat.name, feat.phase
                        ),
                    ));
                }
                if features.iter().any(|f: &Feature| f.name == feat.name) {
                    let why = format!("a second row for {}", feat.name);
                    return Err(fo.invariant("crates/duplicate-feature", "name", why));
                }
                fo.finish()?;
                features.push(feat);
            }
            let mut late_deps = Vec::new();
            for mut lo in o.opt_tables("late_deps")? {
                let l = LateDep {
                    to: lo.text("to")?,
                    feature: lo.text("feature")?,
                    phase: lo.str("phase")?,
                };
                if !features
                    .iter()
                    .any(|f| f.name == l.feature && f.phase == l.phase)
                {
                    return Err(lo.invariant(
                        "crates/late-feature",
                        "feature",
                        format!("the row has no feature {} of {}", l.feature, l.phase),
                    ));
                }
                lo.finish()?;
                late_deps.push(l);
            }
            let mut same_layer = Vec::new();
            for mut so in o.opt_tables("same_layer")? {
                same_layer.push(SameLayer {
                    to: so.text("to")?,
                    declared: so.text("declared")?,
                });
                so.finish()?;
            }
            let tier = o.opt_str("tier")?;
            if let Some(tr) = &tier
                && !tiers.contains(tr.as_str())
            {
                return o.fail(
                    ErrorKind::BadValue,
                    "tier",
                    format!("{tr:?} is not in tiers.order"),
                );
            }
            if tier.is_some() != (layer == Layer::K) {
                return Err(o.invariant(
                    "crates/tier",
                    "tier",
                    "a K row has a tier, and no other row has one",
                ));
            }
            let row = CrateRow {
                name: name.clone(),
                layer,
                codename,
                first,
                kloc_m6,
                deps,
                any_deps,
                features,
                island: o.opt_str("island")?,
                kind: o.opt_str("kind")?,
                late_deps,
                note: o.opt_str("note")?,
                policy: o.opt_str("policy")?,
                same_layer,
                tier,
                upstream: o.opt_strs("upstream")?.unwrap_or_default(),
            };
            o.finish()?;
            // The same row twice is a slip. Two rows that differ leave open which one holds.
            if let Some(other) = crates.get(&name) {
                let (rule, why) = if *other == row {
                    ("crates/duplicate-crate", "the same row again")
                } else {
                    ("crates/ambiguous-crate", "another row for this crate")
                };
                return Err(invariant(CRATES, rule, &name, "name", why));
            }
            crates.insert(name, row);
        }
        let mut upstream = BTreeMap::new();
        for mut o in root.tables("upstream")? {
            let name = o.text("name")?;
            o.set_row(name.clone());
            let u = Upstream {
                name: name.clone(),
                pin: o.text("pin")?,
                io: o.bool("io")?,
                crates: o.opt_strs("crates")?.unwrap_or_default(),
                confinement: o.opt_str("confinement")?,
                sole_importer: o.opt_str("sole_importer")?,
                link: o.opt_bool("link")?,
            };
            o.finish()?;
            if upstream.insert(name.clone(), u).is_some() {
                return Err(invariant(
                    CRATES,
                    "crates/duplicate-upstream",
                    &name,
                    "name",
                    "a second row for this upstream",
                ));
            }
        }
        root.finish()?;
        let rows = CratesRows {
            plan_sections,
            layers,
            phase_order,
            phase_branches,
            tier_order,
            formats,
            policies,
            planner_root,
            dev_rules,
            crates,
            upstream,
        };
        check_rows(&rows)?;
        Ok(rows)
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// milestones.toml
// ---------------------------------------------------------------------------------------------------------------------

/// The milestone manifests' schema (§60.4).
pub struct Milestones;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MilestoneRow {
    pub id: Milestone,
    pub ordinal: u8,
    pub creates: Vec<String>,
    /// `(crate, feature)` pairs.
    pub features: Vec<(String, String)>,
    pub branch_of: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coupling {
    /// The `(crate, feature)` pair that asks for the others.
    pub when: (String, String),
    pub requires: Vec<(String, String)>,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MilestonesRows {
    pub current: Milestone,
    pub plan_sections: String,
    pub milestones: BTreeMap<Milestone, MilestoneRow>,
    pub couplings: Vec<Coupling>,
}

const MILESTONES: &str = "milestones";

fn milestone(o: &mut Obj<'_>, k: &str) -> R<Milestone> {
    let s = o.str(k)?;
    match Milestone::parse(&s) {
        Some(m) => Ok(m),
        None => o.fail(ErrorKind::BadValue, k, format!("{s:?} is not a milestone")),
    }
}

fn crate_feature(o: &Obj<'_>, k: &str, s: &str) -> R<(String, String)> {
    let stray = |c: char| c == '/' || c.is_whitespace();
    match s.split_once('/') {
        Some((c, f)) if crate_name(c) && !f.is_empty() && !f.contains(stray) => {
            Ok((c.to_string(), f.to_string()))
        }
        _ => o.fail(
            ErrorKind::BadValue,
            k,
            format!("{s:?} is not crate/feature"),
        ),
    }
}

impl RegistrySchema for Milestones {
    const NAME: &'static str = MILESTONES;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-024";
    type Rows = MilestonesRows;

    fn count(rows: &MilestonesRows) -> usize {
        rows.milestones.len()
    }

    fn parse(bytes: &[u8]) -> R<MilestonesRows> {
        let t = document(MILESTONES, bytes)?;
        let mut root = Obj::root(MILESTONES, &t);
        root.schema("schema", "forl.milestones.v1")?;
        let current = milestone(&mut root, "current")?;
        let plan_sections = root.text("plan_sections")?;
        let mut milestones = BTreeMap::new();
        for mut o in root.tables("milestone")? {
            let id = milestone(&mut o, "id")?;
            o.set_row(id.as_str());
            let ordinal: u8 = o.uint("ordinal")?;
            if ordinal != id.ordinal() {
                return Err(o.invariant(
                    "milestones/ordinal",
                    "ordinal",
                    format!("{} has §70.2 ordinal {}", id.as_str(), id.ordinal()),
                ));
            }
            let creates = o.strs("creates")?;
            if let Some(c) = creates.iter().find(|c| !crate_name(c)) {
                return o.fail(
                    ErrorKind::BadValue,
                    "creates",
                    format!("{c:?} is not a crate name"),
                );
            }
            let features = o
                .strs("features")?
                .iter()
                .map(|s| crate_feature(&o, "features", s))
                .collect::<R<Vec<_>>>()?;
            let branch_of = o.opt_str("branch_of")?;
            let want = matches!(id, Milestone::M2Pilot | Milestone::M2Public).then_some("M2");
            if branch_of.as_deref() != want {
                return Err(o.invariant(
                    "milestones/branch",
                    "branch_of",
                    "the two M2 milestones are branches of M2, and no other milestone is a branch",
                ));
            }
            o.finish()?;
            if milestones
                .insert(
                    id,
                    MilestoneRow {
                        id,
                        ordinal,
                        creates,
                        features,
                        branch_of,
                    },
                )
                .is_some()
            {
                return Err(invariant(
                    MILESTONES,
                    "milestones/duplicate",
                    id.as_str(),
                    "id",
                    "a second row for this milestone",
                ));
            }
        }
        if let Some(m) = Milestone::ALL.iter().find(|m| !milestones.contains_key(m)) {
            return Err(invariant(
                MILESTONES,
                "milestones/missing",
                m.as_str(),
                "milestone",
                "every milestone has a row",
            ));
        }
        let mut couplings = Vec::new();
        for mut o in root.opt_tables("coupling")? {
            let when = o.text("when")?;
            let requires = o.strs("requires")?;
            if requires.is_empty() {
                return o.fail(ErrorKind::BadValue, "requires", "it asks for nothing");
            }
            let c = Coupling {
                when: crate_feature(&o, "when", &when)?,
                requires: requires
                    .iter()
                    .map(|s| crate_feature(&o, "requires", s))
                    .collect::<R<Vec<_>>>()?,
                source: o.text("source")?,
            };
            o.finish()?;
            couplings.push(c);
        }
        root.finish()?;
        Ok(MilestonesRows {
            current,
            plan_sections,
            milestones,
            couplings,
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// deps_allowlist.toml
// ---------------------------------------------------------------------------------------------------------------------

/// The third-party dependency allowlist's schema (BD-025; FE-17, §63.8).
pub struct DepsAllowlist;

/// One admitted non-suite crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allow {
    pub name: String,
    /// The exact version, `=x.y.z`.
    pub pin: String,
    pub reason: String,
    /// The owner ruling that admits it (OPEN-OWN-17 solver crates).
    pub ruling: Option<String>,
    pub provenance: Option<String>,
}

/// A transitive `chrono`/`time` path the allowlist admits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeFoundation {
    pub krate: String,
    pub via: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepsAllowlistRows {
    pub allow: BTreeMap<String, Allow>,
    pub time_foundation: Vec<TimeFoundation>,
}

const DEPS: &str = "deps_allowlist";

fn exact_pin(s: &str) -> bool {
    let Some(v) = s.strip_prefix('=') else {
        return false;
    };
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

impl RegistrySchema for DepsAllowlist {
    const NAME: &'static str = DEPS;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-025";
    type Rows = DepsAllowlistRows;

    fn count(rows: &DepsAllowlistRows) -> usize {
        rows.allow.len() + rows.time_foundation.len()
    }

    fn parse(bytes: &[u8]) -> R<DepsAllowlistRows> {
        let t = document(DEPS, bytes)?;
        let mut root = Obj::root(DEPS, &t);
        let mut allow = BTreeMap::new();
        for mut o in root.opt_tables("allow")? {
            let name = o.text("name")?;
            o.set_row(name.clone());
            if !crate_name(&name) {
                return o.fail(
                    ErrorKind::BadValue,
                    "name",
                    format!("{name:?} is not a package name"),
                );
            }
            let pin = o.str("pin")?;
            if !exact_pin(&pin) {
                return o.fail(
                    ErrorKind::BadValue,
                    "pin",
                    format!("{pin:?} is not an exact =x.y.z pin"),
                );
            }
            let a = Allow {
                name: name.clone(),
                pin,
                reason: o.text("reason")?,
                ruling: o.opt_id("ruling", IdKind::Open)?,
                provenance: o.opt_str("provenance")?,
            };
            o.finish()?;
            if allow.insert(name.clone(), a).is_some() {
                return Err(invariant(
                    DEPS,
                    "deps_allowlist/duplicate",
                    &name,
                    "name",
                    "a second row for this crate",
                ));
            }
        }
        let mut time_foundation = Vec::new();
        for mut o in root.opt_tables("time_foundation")? {
            let krate = o
                .pick("crate", &[("chrono", "chrono"), ("time", "time")])?
                .to_string();
            o.set_row(krate.clone());
            time_foundation.push(TimeFoundation {
                krate,
                via: o.text("via")?,
                reason: o.text("reason")?,
            });
            o.finish()?;
        }
        root.finish()?;
        Ok(DepsAllowlistRows {
            allow,
            time_foundation,
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// close_policy.toml
// ---------------------------------------------------------------------------------------------------------------------

/// The close lint's policy schema (BD-022).
pub struct ClosePolicy;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseEvidence {
    pub crate_dirs: Vec<String>,
    pub receipt_file: String,
    pub receipt_ledger: String,
    pub receipt_schema: String,
    pub roles: Vec<String>,
    pub test_record_header: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReasonRule {
    pub filler_words: Vec<String>,
    pub generic_words: Vec<String>,
    pub min_chars: u32,
    pub reference_prefixes: Vec<String>,
    pub reference_regex: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseCheck {
    pub name: String,
    pub labels: Vec<String>,
    pub record_check: String,
    pub route: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreLint {
    pub bead: String,
    pub commands: Vec<Vec<String>>,
    pub expect_exit: Vec<i64>,
    pub record: String,
    pub env: BTreeMap<String, String>,
    pub output: Option<String>,
    pub overlay: Vec<String>,
    pub overlay_commit: Option<String>,
    pub rows: Option<u32>,
    pub volatile: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosePolicyRows {
    pub lint_epoch_utc: String,
    pub refusal_specified: Vec<String>,
    pub evidence: CloseEvidence,
    pub reason: ReasonRule,
    pub checks: BTreeMap<String, CloseCheck>,
    /// Rule 4 exceptions (`[[target_override]]`): a bead whose acceptance names a test target other than its
    /// `bd_nnn`, mapped to the `<crate>/<target>` names it may cite. `xtask lint close-reasons` reads the same rows.
    pub target_overrides: BTreeMap<String, Vec<String>>,
    pub pre_lint: Vec<PreLint>,
}

const CLOSE: &str = "close_policy";

impl RegistrySchema for ClosePolicy {
    const NAME: &'static str = CLOSE;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-022";
    type Rows = ClosePolicyRows;

    fn count(rows: &ClosePolicyRows) -> usize {
        rows.checks.len() + rows.pre_lint.len()
    }

    fn parse(bytes: &[u8]) -> R<ClosePolicyRows> {
        let t = document(CLOSE, bytes)?;
        let mut root = Obj::root(CLOSE, &t);
        root.schema("schema", "forl.close_policy.v1")?;
        let lint_epoch_utc = root.str("lint_epoch_utc")?;
        if !is_utc_instant(&lint_epoch_utc) {
            return root.fail(
                ErrorKind::BadValue,
                "lint_epoch_utc",
                format!("{lint_epoch_utc:?} is not YYYY-MM-DDTHH:MM:SSZ"),
            );
        }
        let refusal_specified = root.ids("refusal_specified", IdKind::Bead)?;
        let mut e = root.table("evidence")?;
        let evidence = CloseEvidence {
            crate_dirs: e.strs("crate_dirs")?,
            receipt_file: e.text("receipt_file")?,
            receipt_ledger: e.text("receipt_ledger")?,
            receipt_schema: e.text("receipt_schema")?,
            roles: e.strs("roles")?,
            test_record_header: e.text("test_record_header")?,
        };
        e.finish()?;
        let mut r = root.table("reason")?;
        let reason = ReasonRule {
            filler_words: r.strs("filler_words")?,
            generic_words: r.strs("generic_words")?,
            min_chars: r.uint("min_chars")?,
            reference_prefixes: r.strs("reference_prefixes")?,
            reference_regex: r.text("reference_regex")?,
        };
        let derived = format!(r"\b({}):\S+", reason.reference_prefixes.join("|"));
        if reason.reference_regex != derived {
            return Err(r.invariant(
                "close_policy/regex-prefixes",
                "reference_regex",
                format!("the prefixes make {derived}"),
            ));
        }
        r.finish()?;
        let mut checks = BTreeMap::new();
        for mut o in root.tables("check")? {
            let name = o.text("name")?;
            o.set_row(name.clone());
            let c = CloseCheck {
                name: name.clone(),
                labels: o.strs("labels")?,
                record_check: o.text("record_check")?,
                route: o
                    .pick("route", &["archive", "human", "receipt"].map(|r| (r, r)))?
                    .to_string(),
            };
            o.finish()?;
            if checks.insert(name.clone(), c).is_some() {
                return Err(invariant(
                    CLOSE,
                    "close_policy/duplicate-check",
                    &name,
                    "name",
                    "a second check with this name",
                ));
            }
        }
        let mut target_overrides = BTreeMap::new();
        let overrides = if root.has("target_override") {
            root.tables("target_override")?
        } else {
            Vec::new()
        };
        for mut o in overrides {
            let bead = o.id("bead", IdKind::ClosableBead)?;
            o.set_row(bead.clone());
            let tests = o.strs("tests")?;
            if tests.is_empty()
                || tests.iter().any(|t| {
                    let mut parts = t.split('/');
                    let (krate, target) = (parts.next(), parts.next());
                    parts.next().is_some()
                        || !krate.is_some_and(|k| !k.is_empty())
                        || !target.is_some_and(|x| !x.is_empty())
                })
            {
                return o.fail(
                    ErrorKind::BadValue,
                    "tests",
                    format!("{tests:?} is not a non-empty list of <crate>/<target> names"),
                );
            }
            o.finish()?;
            if target_overrides.insert(bead.clone(), tests).is_some() {
                return Err(invariant(
                    CLOSE,
                    "close_policy/duplicate-target-override",
                    &bead,
                    "bead",
                    "a second target_override for this bead",
                ));
            }
        }
        let mut pre_lint = Vec::new();
        for mut o in root.tables("pre_lint")? {
            let bead = o.id("bead", IdKind::Bead)?;
            o.set_row(bead.clone());
            let p = PreLint {
                bead,
                commands: o.str_lists("commands")?,
                expect_exit: o.ints("expect_exit")?,
                record: o.text("record")?,
                env: if o.has("env") {
                    o.map_str("env")?
                } else {
                    BTreeMap::new()
                },
                output: o.opt_str("output")?,
                overlay: o.opt_strs("overlay")?.unwrap_or_default(),
                overlay_commit: o.opt_str("overlay_commit")?,
                rows: o.opt_uint("rows")?,
                volatile: o.opt_strs("volatile")?.unwrap_or_default(),
            };
            if p.commands.is_empty() {
                return o.fail(ErrorKind::BadValue, "commands", "the row runs nothing");
            }
            if p.commands.len() != p.expect_exit.len() {
                return Err(o.invariant(
                    "close_policy/expect-exit-count",
                    "expect_exit",
                    "one expected exit per command",
                ));
            }
            o.finish()?;
            pre_lint.push(p);
        }
        root.finish()?;
        Ok(ClosePolicyRows {
            lint_epoch_utc,
            refusal_specified,
            evidence,
            reason,
            checks,
            target_overrides,
            pre_lint,
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// loc_budget.toml (BD-027; §60.8, G-VV-RGR-09, X2 #31, P1 ruling S1 G02-Q2)
// ---------------------------------------------------------------------------------------------------------------------

/// The LOC budget registry schema (BD-027).
pub struct LocBudget;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapCadence {
    pub slots_per_milestone: u32,
    pub slots: Vec<String>,
    pub schedule: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocCrateRow {
    pub name: String,
    pub planned_kloc: f64,
    pub ceiling_kloc: f64,
    pub by_phase: BTreeMap<String, f64>,
    pub charter: String,
    pub justification: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BudgetAmendment {
    pub id: String,
    pub krate: String,
    pub new_scope: String,
    pub gate_served: String,
    pub new_planned_kloc: f64,
    pub owner_approval_role: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocBudgetRows {
    pub counting_rule: String,
    pub ceremony_cap_pct: f64,
    pub ceremony_crates: Vec<String>,
    pub bead_size_max_kloc: f64,
    pub fixture_bytes_budget: u64,
    pub fixture_globs: Vec<String>,
    pub cap_cadence: CapCadence,
    pub crates: BTreeMap<String, LocCrateRow>,
    pub amendments: Vec<BudgetAmendment>,
}

const LOC_BUDGET: &str = "loc_budget";

fn valid_amend_id(s: &str) -> bool {
    let Some(num) = s.strip_prefix("BUDGET-AMEND-") else {
        return false;
    };
    num.len() == 3 && num.bytes().all(|b| b.is_ascii_digit())
}

impl RegistrySchema for LocBudget {
    const NAME: &'static str = LOC_BUDGET;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-027";
    type Rows = LocBudgetRows;

    fn count(rows: &LocBudgetRows) -> usize {
        rows.crates.len()
    }

    fn parse(bytes: &[u8]) -> R<LocBudgetRows> {
        let doc = document(LOC_BUDGET, bytes)?;
        let mut root = Obj::root(LOC_BUDGET, &doc);
        root.schema("schema", "forl.loc_budget.v1")?;
        let counting_rule = root.text("counting_rule")?;
        let ceremony_cap_pct = root.float("ceremony_cap_pct")?;
        if !(ceremony_cap_pct > 0.0 && ceremony_cap_pct <= 100.0) {
            return root.fail(
                ErrorKind::BadValue,
                "ceremony_cap_pct",
                "ceremony_cap_pct must lie in (0, 100]",
            );
        }
        let ceremony_crates = root.strs("ceremony_crates")?;
        let bead_size_max_kloc = root.float("bead_size_max_kloc")?;
        if bead_size_max_kloc <= 0.0 {
            return root.fail(
                ErrorKind::BadValue,
                "bead_size_max_kloc",
                "must be positive",
            );
        }
        let fixture_bytes_budget: u64 = root.uint("fixture_bytes_budget")?;
        let fixture_globs = root.strs("fixture_globs")?;

        let mut cad = root.table("cap_cadence")?;
        let slots_per_milestone: u32 = cad.uint("slots_per_milestone")?;
        let slots = cad.strs("slots")?;
        let schedule = cad.text("schedule")?;
        if slots_per_milestone == 0 || slots.len() != slots_per_milestone as usize {
            return Err(cad.invariant(
                "loc_budget/cap-cadence-slots",
                "slots",
                "cap_cadence must declare a positive slots_per_milestone matching slots.len()",
            ));
        }
        let unique_slots: BTreeSet<&str> = slots.iter().map(String::as_str).collect();
        if unique_slots.len() != slots.len() || slots.iter().any(|s| s.trim().is_empty()) {
            return Err(cad.invariant(
                "loc_budget/cap-cadence-unique",
                "slots",
                "cap_cadence slots must be non-empty and unique",
            ));
        }
        cad.finish()?;
        let cap_cadence = CapCadence {
            slots_per_milestone,
            slots,
            schedule,
        };

        let mut crates = BTreeMap::new();
        for mut c in root.tables("crate")? {
            let name = c.str("name")?;
            if !crate_name(&name) {
                return c.fail(
                    ErrorKind::BadValue,
                    "name",
                    format!("bad crate name {name:?}"),
                );
            }
            c.set_row(name.clone());
            let planned_kloc = c.float("planned_kloc")?;
            if planned_kloc <= 0.0 {
                return c.fail(ErrorKind::BadValue, "planned_kloc", "must be positive");
            }
            let ceiling_kloc = c.float("ceiling_kloc")?;
            if (ceiling_kloc - planned_kloc * 1.15).abs() > 1e-4 {
                return Err(c.invariant(
                    "loc_budget/ceiling-115",
                    "ceiling_kloc",
                    format!(
                        "ceiling_kloc ({ceiling_kloc}) must equal 1.15 * planned_kloc ({})",
                        planned_kloc * 1.15
                    ),
                ));
            }
            let mut bp_obj = c.table("by_phase")?;
            let bp_keys: Vec<String> = bp_obj.raw().keys().cloned().collect();
            let mut by_phase = BTreeMap::new();
            let mut sum = 0.0;
            for k in bp_keys {
                let v = bp_obj.float(&k)?;
                if v < 0.0 {
                    return bp_obj.fail(ErrorKind::BadValue, &k, "phase allocation must be >= 0");
                }
                sum += v;
                by_phase.insert(k, v);
            }
            bp_obj.finish()?;
            if by_phase.is_empty() || (sum - planned_kloc).abs() > 1e-4 {
                return Err(c.invariant(
                    "loc_budget/by-phase-sum",
                    "by_phase",
                    format!("sum(by_phase)={sum:.4} must equal planned_kloc={planned_kloc:.4}"),
                ));
            }
            let charter = c.text("charter")?;
            let justification = c.text("justification")?;
            c.finish()?;
            if crates
                .insert(
                    name.clone(),
                    LocCrateRow {
                        name: name.clone(),
                        planned_kloc,
                        ceiling_kloc,
                        by_phase,
                        charter,
                        justification,
                    },
                )
                .is_some()
            {
                return Err(invariant(
                    LOC_BUDGET,
                    "loc_budget/duplicate-crate",
                    &name,
                    "name",
                    "duplicate crate budget row",
                ));
            }
        }

        if crates.is_empty() {
            return Err(root.invariant(
                "loc_budget/empty",
                "crate",
                "loc_budget.toml must declare at least one crate row",
            ));
        }

        let mut amendments = Vec::new();
        let mut seen_amends = BTreeSet::new();
        for mut a in root.opt_tables("amendment")? {
            let id = a.text("id")?;
            a.set_row(id.clone());
            if !valid_amend_id(&id) {
                return a.fail(
                    ErrorKind::BadValue,
                    "id",
                    format!("expected BUDGET-AMEND-nnn, got {id:?}"),
                );
            }
            if !seen_amends.insert(id.clone()) {
                return Err(a.invariant(
                    "loc_budget/duplicate-amendment",
                    "id",
                    "BUDGET-AMEND-nnn number reused",
                ));
            }
            let krate = a.str("crate")?;
            if !crate_name(&krate) {
                return a.fail(
                    ErrorKind::BadValue,
                    "crate",
                    format!("bad crate name {krate:?}"),
                );
            }
            let new_scope = a.text("new_scope")?;
            let gate_served = a.text("gate_served")?;
            let new_planned_kloc = a.float("new_planned_kloc")?;
            if new_planned_kloc <= 0.0 {
                return a.fail(ErrorKind::BadValue, "new_planned_kloc", "must be positive");
            }
            let owner_approval_role = a.text("owner_approval_role")?;
            a.finish()?;
            amendments.push(BudgetAmendment {
                id,
                krate,
                new_scope,
                gate_served,
                new_planned_kloc,
                owner_approval_role,
            });
        }

        root.finish()?;
        Ok(LocBudgetRows {
            counting_rule,
            ceremony_cap_pct,
            ceremony_crates,
            bead_size_max_kloc,
            fixture_bytes_budget,
            fixture_globs,
            cap_cadence,
            crates,
            amendments,
        })
    }
}
