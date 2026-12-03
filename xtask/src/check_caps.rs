//! `xtask check-caps`: L-3 (INV-RT-03) and INV-TIME-06 capability & wall-time lint (BD-042).
//!
//! Enforces three rules from plan §57.5, §58.8, §60.2, §60.5:
//! - **`L-3`** (INV-RT-03):
//!   1. No K-layer crate has `asupersync` anywhere in its normal or build dependency closure
//!      across all admitted native targets (full transitive closure via `cargo metadata`; dev-only
//!      edges are reported separately).
//!   2. No K-layer crate imports `asupersync` or names `Cx` / `CpuCx` in non-test source or
//!      public signatures.
//! - **`L-3-E`** (X2 finding 56; §60.5 E-layer defence in depth):
//!   No E-layer crate (outside `forl-runtime`) uses direct `std::fs`, `std::net`, `std::process`,
//!   `std::thread::{spawn, Builder, scope}`, or direct `asupersync::*` spawn/IO primitives in
//!   non-test code. Permitted path: `forl-runtime` APIs.
//! - **`INV-TIME-06`** (§57.5):
//!   No runtime wall time (`Cx::now`, `asupersync::time`, `asupersync::types::Time`,
//!   `std::time::SystemTime`, `std::time::Instant`, `std::time::UNIX_EPOCH`, including `use`
//!   aliases) in:
//!   - `(i)` every K crate;
//!   - `(ii)` `forl-clock`;
//!   - `(iii)` every module tagged C0 or C1 by BD-090's `@forl-determinism:` tags, in any crate.
//!
//!   Wall time remains legal in `forl-runtime` supervision (outside C0/C1-tagged modules).
//!
//! Exits strictly per §69.7 with NO `FORL-REF` code printed:
//! - `0`: clean;
//! - `8`: one or more findings;
//! - `2`: malformed registry, manifest, tag, or metadata;
//! - `5`: unreadable root, registry, manifest, lockfile, or source file;
//! - `6`: ambiguous crate match (duplicate K crate in workspace or closure) or conflicting tags.

use crate::check_claims::{collect_rust_files_strict, discover_crates};
use crate::check_deps::{self, Graph, norm};
use crate::deps_lint::{self, Registry};
use crate::deps_source::attrs_mark_test;
use crate::det_tags::{
    DetClassTag, TagManifest, collect_scope_aliases, flatten_use_tree, resolve_file_tag,
    resolve_qself_path, tag_from_attrs,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use syn::visit::{self, Visit};
use syn::{
    Block, ExprMethodCall, ExprPath, File, ItemConst, ItemEnum, ItemFn, ItemImpl, ItemMod,
    ItemStatic, ItemStruct, ItemTrait, ItemType, ItemUse, TypePath, Visibility,
};

pub const SCHEMA: &str = "forl.check_caps.v1";

const DEFAULT_TARGETS: &[&str] = &["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"];

/// Selectable rule subset for `xtask check-caps --only ...`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CapRule {
    L3,
    L3E,
    InvTime06,
}

impl CapRule {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "L-3" | "l-3" | "L3" | "l3" => Some(Self::L3),
            "L-3-E" | "l-3-e" | "L3E" | "l3e" => Some(Self::L3E),
            "INV-TIME-06" | "inv-time-06" => Some(Self::InvTime06),
            _ => None,
        }
    }

    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::L3 => "L-3",
            Self::L3E => "L-3-E",
            Self::InvTime06 => "INV-TIME-06",
        }
    }
}

/// One `L-3`, `L-3-E`, or `INV-TIME-06` finding.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CapFinding {
    pub rule: String,
    pub krate: String,
    pub target: String,
    pub file: String,
    pub line: usize,
    pub symbol: String,
    pub scope: String,
    pub path: Vec<String>,
    pub detail: String,
}

impl CapFinding {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "finding",
            "rule": self.rule,
            "crate": self.krate,
            "target": self.target,
            "file": self.file,
            "line": self.line,
            "symbol": self.symbol,
            "scope": self.scope,
            "path": self.path,
            "detail": self.detail,
        })
    }
}

#[derive(Clone, Debug)]
pub struct CapsReport {
    pub k_crates_checked: Vec<String>,
    pub e_crates_checked: Vec<String>,
    pub targets_checked: Vec<String>,
    pub dev_asupersync: Vec<String>,
    pub untagged_e_modules: Vec<String>,
    pub findings: Vec<CapFinding>,
}

/// Check resolved dependency graph for K crates reaching `asupersync`.
///
/// - Normal and build edges reaching `asupersync` -> `L-3` finding with full path.
/// - Dev-only edges reaching `asupersync` -> recorded in `dev_asupersync` (reported separately).
/// - Duplicate package matching a K crate name in the closure -> exit 6.
pub fn check_graph_k_closure(
    graph: &Graph,
    reg: &Registry,
    target: &str,
    filter_crate: Option<&str>,
    dev_asupersync: &mut BTreeSet<String>,
    findings: &mut Vec<CapFinding>,
) -> Result<(), (i32, String)> {
    // Map workspace K members and check for ambiguous duplicate package IDs per K crate name.
    let mut k_member_ids: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (id, pkg) in &graph.pkgs {
        let Some(row) = reg.crates.get(&pkg.name) else {
            continue;
        };
        if row.layer != "K" {
            continue;
        }
        if let Some(target_crate) = filter_crate
            && pkg.name != target_crate
        {
            continue;
        }
        k_member_ids
            .entry(pkg.name.clone())
            .or_default()
            .push(id.clone());
    }

    for (name, ids) in &k_member_ids {
        if ids.len() > 1 {
            return Err((
                6,
                format!(
                    "ambiguous K crate `{name}` matched {} packages in closure ({target}): {}",
                    ids.len(),
                    ids.join(", ")
                ),
            ));
        }
        let start_id = &ids[0];
        if let Some(path) = bfs_to_asupersync(graph, start_id, false) {
            findings.push(CapFinding {
                rule: CapRule::L3.id().into(),
                krate: name.clone(),
                target: target.into(),
                file: format!("crates/{name}/Cargo.toml"),
                line: 0,
                symbol: "asupersync".into(),
                scope: "K normal/build closure".into(),
                path: path.clone(),
                detail: format!(
                    "K crate `{name}` reaches `asupersync` over normal/build edges on {target}: {}",
                    path.join(" -> ")
                ),
            });
        } else if let Some(dev_path) = bfs_to_asupersync(graph, start_id, true) {
            dev_asupersync.insert(format!("{name} ({target}): {}", dev_path.join(" -> ")));
        }
    }
    Ok(())
}

/// Shortest path (as crate names `[start, ..., "asupersync"]`) from `start_id` to any package
/// whose normalized name is `"asupersync"`. When `allow_dev_first_hop` is false, traverses only
/// `normal_or_build` edges.
fn bfs_to_asupersync(
    graph: &Graph,
    start_id: &str,
    allow_dev_first_hop: bool,
) -> Option<Vec<String>> {
    let mut visited: BTreeSet<&str> = BTreeSet::new();
    let mut queue: VecDeque<(&str, Vec<String>)> = VecDeque::new();
    let start_name = graph
        .pkgs
        .get(start_id)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| start_id.to_string());
    visited.insert(start_id);
    queue.push_back((start_id, vec![start_name]));

    while let Some((cur, path)) = queue.pop_front() {
        let is_start = cur == start_id;
        let Some(edges) = graph.edges.get(cur) else {
            continue;
        };
        for e in edges {
            let traverse = if is_start && allow_dev_first_hop {
                e.normal_or_build || e.dev
            } else {
                e.normal_or_build
            };
            if !traverse {
                continue;
            }
            let Some(next_pkg) = graph.pkgs.get(&e.to) else {
                continue;
            };
            let mut next_path = path.clone();
            next_path.push(next_pkg.name.clone());
            if norm(&next_pkg.name) == "asupersync" {
                return Some(next_path);
            }
            if visited.insert(e.to.as_str()) {
                queue.push_back((e.to.as_str(), next_path));
            }
        }
    }
    None
}

// -------------------------------------------------------------------------------------------------
// AST source scanner for L-3 (K Cx-free), L-3-E (E direct spawn/IO), and INV-TIME-06 (wall time)
// -------------------------------------------------------------------------------------------------

const FORBIDDEN_E_PREFIXES: &[&[&str]] = &[
    &["std", "fs"],
    &["std", "net"],
    &["std", "process"],
    &["std", "os", "*", "fs"],
    &["std", "thread", "spawn"],
    &["std", "thread", "Builder"],
    &["std", "thread", "scope"],
    &["asupersync"],
];

const FORBIDDEN_TIME_PREFIXES: &[&[&str]] = &[
    &["std", "time", "SystemTime"],
    &["std", "time", "Instant"],
    &["std", "time", "UNIX_EPOCH"],
    &["asupersync", "time"],
    &["asupersync", "types", "Time"],
    &["asupersync", "cx", "Cx", "now"],
];

fn matches_prefix(segs: &[String], pat: &[&str]) -> bool {
    segs.len() >= pat.len()
        && pat
            .iter()
            .zip(segs)
            .all(|(p, s)| *p == "*" || *p == s.as_str())
}

fn matches_glob(prefix: &[String], pat: &[&str]) -> bool {
    // e.g. `use std::time::*;` or `use std::fs::*;`
    let n = prefix.len().min(pat.len());
    n > 0
        && pat[..n]
            .iter()
            .zip(&prefix[..n])
            .all(|(p, s)| *p == "*" || *p == s.as_str())
}

fn is_cx_ident(s: &str) -> bool {
    matches!(s, "Cx" | "CpuCx")
}

struct AstCapsScanner<'a> {
    krate: &'a str,
    layer: &'a str,
    rel_file: &'a str,
    rules: &'a BTreeSet<CapRule>,
    /// Current INV-TIME-06 scope label, if active on this file or inline `mod`.
    time_scope: Option<String>,
    aliases: BTreeMap<String, Vec<String>>,
    /// Parameter / local names known to be a `Cx` or `CpuCx` inside the current function.
    cx_locals: BTreeSet<String>,
    /// True while visiting a public item's signature/fields (for K-layer Cx checks).
    in_pub_api: bool,
    findings: Vec<CapFinding>,
    error: Option<(i32, String)>,
}

impl AstCapsScanner<'_> {
    fn push_finding(
        &mut self,
        rule: CapRule,
        line: usize,
        symbol: String,
        scope: String,
        detail: String,
    ) {
        self.findings.push(CapFinding {
            rule: rule.id().into(),
            krate: self.krate.into(),
            target: "source".into(),
            file: self.rel_file.into(),
            line,
            symbol,
            scope,
            path: vec![self.krate.into()],
            detail,
        });
    }

    fn check_resolved_path(&mut self, resolved: &[String], line: usize, is_glob: bool) {
        let joined = resolved.join("::");

        // 1. L-3 (K crate): any reference to `asupersync` or `Cx`/`CpuCx` in K non-test code.
        if self.rules.contains(&CapRule::L3) && self.layer == "K" {
            if resolved.first().map(String::as_str) == Some("asupersync") {
                self.push_finding(
                    CapRule::L3,
                    line,
                    joined.clone(),
                    "K source".into(),
                    format!(
                        "K crate `{}` references `asupersync` ({joined})",
                        self.krate
                    ),
                );
            } else if resolved.iter().any(|s| is_cx_ident(s)) {
                let scope = if self.in_pub_api {
                    "K public signature"
                } else {
                    "K source"
                };
                self.push_finding(
                    CapRule::L3,
                    line,
                    joined.clone(),
                    scope.into(),
                    format!(
                        "K crate `{}` names runtime context `{joined}` (INV-RT-03)",
                        self.krate
                    ),
                );
            }
        }

        // 2. L-3-E (E crate other than forl-runtime): direct std::fs/net/process/thread::spawn/asupersync.
        if self.rules.contains(&CapRule::L3E) && self.layer == "E" && self.krate != "forl-runtime" {
            let trimmed_glob = if is_glob && resolved.last().map(String::as_str) == Some("*") {
                &resolved[..resolved.len() - 1]
            } else {
                resolved
            };
            for pat in FORBIDDEN_E_PREFIXES {
                let hit = if is_glob {
                    matches_glob(trimmed_glob, pat)
                } else {
                    matches_prefix(resolved, pat)
                };
                if hit {
                    self.push_finding(
                        CapRule::L3E,
                        line,
                        joined.clone(),
                        "E defence-in-depth".into(),
                        format!(
                            "E crate `{}` uses direct `{joined}` instead of `forl-runtime` API (L-3)",
                            self.krate
                        ),
                    );
                    break;
                }
            }
        }

        // 3. INV-TIME-06: wall time in scope (i) K crate, (ii) forl-clock, or (iii) C0/C1 module.
        if self.rules.contains(&CapRule::InvTime06)
            && let Some(scope) = self.time_scope.clone()
        {
            let trimmed_glob = if is_glob && resolved.last().map(String::as_str) == Some("*") {
                &resolved[..resolved.len() - 1]
            } else {
                resolved
            };
            let mut time_hit = false;
            for pat in FORBIDDEN_TIME_PREFIXES {
                if (is_glob && matches_glob(trimmed_glob, pat))
                    || (!is_glob && matches_prefix(resolved, pat))
                {
                    time_hit = true;
                    break;
                }
            }
            // Also catch qualified/aliased `SystemTime`, `Instant`, `UNIX_EPOCH`, or `*::Cx::now` / `*::CpuCx::now`.
            if !time_hit
                && !is_glob
                && (resolved
                    .iter()
                    .any(|s| matches!(s.as_str(), "SystemTime" | "Instant" | "UNIX_EPOCH"))
                    || resolved
                        .windows(2)
                        .any(|w| is_cx_ident(&w[0]) && w[1] == "now"))
            {
                time_hit = true;
            }
            if time_hit {
                self.push_finding(
                    CapRule::InvTime06,
                    line,
                    joined.clone(),
                    scope.clone(),
                    format!("wall-time symbol `{joined}` forbidden under INV-TIME-06 ({scope})"),
                );
            }
        }
    }

    fn collect_cx_params(&mut self, sig: &syn::Signature) {
        fn type_names_cx(ty: &syn::Type) -> bool {
            match ty {
                syn::Type::Path(tp) => tp
                    .path
                    .segments
                    .iter()
                    .any(|s| is_cx_ident(&s.ident.to_string())),
                syn::Type::Reference(r) => type_names_cx(&r.elem),
                syn::Type::Paren(p) => type_names_cx(&p.elem),
                syn::Type::Group(g) => type_names_cx(&g.elem),
                _ => false,
            }
        }
        for arg in &sig.inputs {
            let syn::FnArg::Typed(pt) = arg else {
                continue;
            };
            if type_names_cx(&pt.ty)
                && let syn::Pat::Ident(pi) = &*pt.pat
            {
                self.cx_locals.insert(pi.ident.to_string());
            }
        }
    }
}

impl<'ast> Visit<'ast> for AstCapsScanner<'_> {
    fn visit_file(&mut self, node: &'ast File) {
        collect_scope_aliases(&node.items, &mut self.aliases);
        visit::visit_file(self, node);
    }

    fn visit_block(&mut self, node: &'ast Block) {
        let prev_aliases = self.aliases.clone();
        visit::visit_block(self, node);
        self.aliases = prev_aliases;
    }

    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let ctx = format!("{}::{}", self.rel_file, node.ident);
        let mod_tag = match tag_from_attrs(&node.attrs, &ctx) {
            Ok(t) => t,
            Err(e) => {
                self.error = Some(e);
                return;
            }
        };
        let prev_scope = self.time_scope.clone();
        let prev_aliases = self.aliases.clone();
        if let Some((_, items)) = &node.content {
            collect_scope_aliases(items, &mut self.aliases);
        }
        if let Some(tag) = mod_tag
            && tag.is_c0_or_c1()
            && self.time_scope.is_none()
        {
            self.time_scope = Some(format!("(iii) {} tagged module", tag.as_str()));
        }
        visit::visit_item_mod(self, node);
        self.time_scope = prev_scope;
        self.aliases = prev_aliases;
    }

    fn visit_item_use(&mut self, node: &'ast ItemUse) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let mut prefix = Vec::new();
        let mut entries = Vec::new();
        flatten_use_tree(&node.tree, &mut prefix, &mut entries);
        for (full, bind, line) in entries {
            let is_glob = full.last().map(String::as_str) == Some("*");
            // Resolve leading segment through already-known aliases (e.g. `use std as s; use s::fs;`).
            let resolved = if node.leading_colon.is_none()
                && let Some(first) = full.first()
                && let Some(expanded) = self.aliases.get(first)
                && expanded.first() != Some(first)
            {
                let mut next = expanded.clone();
                next.extend(full.iter().skip(1).cloned());
                next
            } else {
                full
            };
            if let Some(b) = bind {
                self.aliases.insert(b, resolved.clone());
            }
            self.check_resolved_path(&resolved, line, is_glob);
        }
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let prev_pub = self.in_pub_api;
        let prev_cx = self.cx_locals.clone();
        self.in_pub_api = matches!(node.vis, Visibility::Public(_));
        self.collect_cx_params(&node.sig);
        visit::visit_signature(self, &node.sig);
        self.in_pub_api = false;
        visit::visit_block(self, &node.block);
        self.in_pub_api = prev_pub;
        self.cx_locals = prev_cx;
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_impl(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let prev_pub = self.in_pub_api;
        let prev_cx = self.cx_locals.clone();
        self.in_pub_api = matches!(node.vis, Visibility::Public(_));
        self.collect_cx_params(&node.sig);
        visit::visit_signature(self, &node.sig);
        self.in_pub_api = false;
        visit::visit_block(self, &node.block);
        self.in_pub_api = prev_pub;
        self.cx_locals = prev_cx;
    }

    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let prev_pub = self.in_pub_api;
        self.in_pub_api = matches!(node.vis, Visibility::Public(_));
        visit::visit_item_trait(self, node);
        self.in_pub_api = prev_pub;
    }

    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let prev_pub = self.in_pub_api;
        self.in_pub_api = matches!(node.vis, Visibility::Public(_));
        visit::visit_item_struct(self, node);
        self.in_pub_api = prev_pub;
    }

    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let prev_pub = self.in_pub_api;
        self.in_pub_api = matches!(node.vis, Visibility::Public(_));
        visit::visit_item_enum(self, node);
        self.in_pub_api = prev_pub;
    }

    fn visit_item_type(&mut self, node: &'ast ItemType) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let prev_pub = self.in_pub_api;
        self.in_pub_api = matches!(node.vis, Visibility::Public(_));
        visit::visit_item_type(self, node);
        self.in_pub_api = prev_pub;
    }

    fn visit_item_const(&mut self, node: &'ast ItemConst) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let prev_pub = self.in_pub_api;
        self.in_pub_api = matches!(node.vis, Visibility::Public(_));
        visit::visit_item_const(self, node);
        self.in_pub_api = prev_pub;
    }

    fn visit_item_static(&mut self, node: &'ast ItemStatic) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        let prev_pub = self.in_pub_api;
        self.in_pub_api = matches!(node.vis, Visibility::Public(_));
        visit::visit_item_static(self, node);
        self.in_pub_api = prev_pub;
    }

    fn visit_type_path(&mut self, node: &'ast TypePath) {
        if self.error.is_some() {
            return;
        }
        let (resolved, line) = resolve_qself_path(node.qself.as_ref(), &node.path, &self.aliases);
        self.check_resolved_path(&resolved, line, false);
        visit::visit_type_path(self, node);
    }

    fn visit_expr_path(&mut self, node: &'ast ExprPath) {
        if self.error.is_some() {
            return;
        }
        let (resolved, line) = resolve_qself_path(node.qself.as_ref(), &node.path, &self.aliases);
        self.check_resolved_path(&resolved, line, false);
        visit::visit_expr_path(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        if self.error.is_some() {
            return;
        }
        if self.rules.contains(&CapRule::InvTime06)
            && node.method == "now"
            && let Some(scope) = self.time_scope.clone()
        {
            // Flag `cx.now()`, `(&cx).now()`, `cpu_cx.now()`, `self.cx.now()`, or any local typed
            // as Cx/CpuCx, without false-positiving on episode-clock `state.now()` / `self.now()`.
            let mut recv_expr = &*node.receiver;
            loop {
                match recv_expr {
                    syn::Expr::Paren(ep) => recv_expr = &*ep.expr,
                    syn::Expr::Group(eg) => recv_expr = &*eg.expr,
                    syn::Expr::Reference(er) => recv_expr = &*er.expr,
                    _ => break,
                }
            }
            let receiver_hit: Option<String> = match recv_expr {
                syn::Expr::Path(ep) => ep.path.get_ident().and_then(|ident| {
                    let name = ident.to_string();
                    let low = name.to_ascii_lowercase();
                    if self.cx_locals.contains(&name) || low == "cx" || low.ends_with("_cx") {
                        Some(name)
                    } else {
                        None
                    }
                }),
                syn::Expr::Field(ef) => match &ef.member {
                    syn::Member::Named(ident) => {
                        let name = ident.to_string();
                        let low = name.to_ascii_lowercase();
                        if low == "cx" || low.ends_with("_cx") {
                            Some(format!("_.{name}"))
                        } else {
                            None
                        }
                    }
                    syn::Member::Unnamed(_) => None,
                },
                _ => None,
            };
            if let Some(recv) = receiver_hit {
                self.push_finding(
                    CapRule::InvTime06,
                    node.method.span().start().line,
                    format!("{recv}.now()"),
                    scope.clone(),
                    format!("wall-time call `{recv}.now()` forbidden under INV-TIME-06 ({scope})"),
                );
            }
        }
        visit::visit_expr_method_call(self, node);
    }
}

fn scope_for_file(krate: &str, layer: &str, file_tag: Option<DetClassTag>) -> Option<String> {
    if layer == "K" {
        Some("(i) K crate".into())
    } else if krate == "forl-clock" {
        Some("(ii) forl-clock".into())
    } else if let Some(tag) = file_tag
        && tag.is_c0_or_c1()
    {
        Some(format!("(iii) {} tagged module", tag.as_str()))
    } else {
        None
    }
}

/// Scan a single Rust source file for `L-3`, `L-3-E`, and `INV-TIME-06`.
pub fn scan_source_file(
    krate: &str,
    layer: &str,
    rel_file: &str,
    source: &str,
    rules: &BTreeSet<CapRule>,
    manifest: &TagManifest,
) -> Result<(Vec<CapFinding>, Option<DetClassTag>), (i32, String)> {
    let ast = syn::parse_file(source)
        .map_err(|e| (2, format!("malformed Rust source {rel_file}: {e}")))?;
    let file_tag = resolve_file_tag(rel_file, source, &ast, manifest)?;
    let time_scope = scope_for_file(krate, layer, file_tag);

    let mut scanner = AstCapsScanner {
        krate,
        layer,
        rel_file,
        rules,
        time_scope,
        aliases: BTreeMap::new(),
        cx_locals: BTreeSet::new(),
        in_pub_api: false,
        findings: Vec::new(),
        error: None,
    };
    scanner.visit_file(&ast);
    if let Some(err) = scanner.error {
        return Err(err);
    }
    scanner.findings.sort();
    scanner.findings.dedup();
    Ok((scanner.findings, file_tag))
}

/// Run `xtask check-caps` over `root`.
pub fn check_workspace(
    root: &Path,
    registry_path: &Path,
    tags_path: Option<&Path>,
    metadata_path: Option<&Path>,
    targets_override: &[String],
    only_rules: &[CapRule],
    filter_crate: Option<&str>,
) -> Result<CapsReport, (i32, String)> {
    if !root.is_dir() {
        return Err((5, format!("unreadable root {}", root.display())));
    }
    let reg_text = std::fs::read_to_string(registry_path)
        .map_err(|e| (5, format!("unreadable {}: {e}", registry_path.display())))?;
    let reg: Registry = deps_lint::parse_registry(&reg_text).map_err(|e| {
        (
            e.exit_code(),
            format!("{}: {}", registry_path.display(), e.message()),
        )
    })?;
    let manifest = match tags_path {
        Some(p) => TagManifest::load(p)?,
        None => TagManifest::default(),
    };
    let rules: BTreeSet<CapRule> = if only_rules.is_empty() {
        BTreeSet::from([CapRule::L3, CapRule::L3E, CapRule::InvTime06])
    } else {
        only_rules.iter().copied().collect()
    };

    let discovered = discover_crates(root)?;
    if let Some(target) = filter_crate {
        match discovered.get(target) {
            None => {
                return Err((
                    5,
                    format!("crate `{target}` not found under {}/crates", root.display()),
                ));
            }
            Some(paths) if paths.len() > 1 => {
                return Err((
                    6,
                    format!(
                        "ambiguous crate `{target}` matched {} workspace directories",
                        paths.len()
                    ),
                ));
            }
            Some(_) => {}
        }
    } else {
        for (name, paths) in &discovered {
            if paths.len() > 1 {
                return Err((
                    6,
                    format!(
                        "ambiguous crate `{name}` matched {} directories under crates/",
                        paths.len()
                    ),
                ));
            }
        }
    }

    let mut findings = Vec::new();
    let mut dev_asupersync = BTreeSet::new();
    let mut targets_checked = Vec::new();

    // 1. Closure check for L-3 (K crates must have zero normal/build paths to asupersync).
    if rules.contains(&CapRule::L3) {
        if let Some(meta_file) = metadata_path {
            let text = std::fs::read_to_string(meta_file).map_err(|e| {
                (
                    5,
                    format!("unreadable metadata {}: {e}", meta_file.display()),
                )
            })?;
            let meta: Value = serde_json::from_str(&text).map_err(|e| {
                (
                    2,
                    format!("malformed metadata {}: {e}", meta_file.display()),
                )
            })?;
            let graph = check_deps::graph_from_metadata(&meta, root).map_err(|e| {
                (
                    2,
                    format!("malformed metadata {}: {e}", meta_file.display()),
                )
            })?;
            let label = "provided-metadata";
            targets_checked.push(label.to_string());
            check_graph_k_closure(
                &graph,
                &reg,
                label,
                filter_crate,
                &mut dev_asupersync,
                &mut findings,
            )?;
        } else {
            let targets: Vec<String> = if !targets_override.is_empty() {
                targets_override.to_vec()
            } else {
                let deny_path = root.join("deny.toml");
                if deny_path.is_file() {
                    let deny_text = std::fs::read_to_string(&deny_path)
                        .map_err(|e| (5, format!("unreadable {}: {e}", deny_path.display())))?;
                    let pol = check_deps::parse_policy(&deny_text, &reg)
                        .map_err(|e| (2, format!("malformed {}: {e}", deny_path.display())))?;
                    if pol.targets.is_empty() {
                        DEFAULT_TARGETS.iter().map(|s| (*s).to_string()).collect()
                    } else {
                        pol.targets
                    }
                } else {
                    DEFAULT_TARGETS.iter().map(|s| (*s).to_string()).collect()
                }
            };
            for target in targets {
                let meta = check_deps::metadata_for(root, &target)?;
                let graph = check_deps::graph_from_metadata(&meta, root)
                    .map_err(|e| (2, format!("malformed cargo metadata ({target}): {e}")))?;
                targets_checked.push(target.clone());
                check_graph_k_closure(
                    &graph,
                    &reg,
                    &target,
                    filter_crate,
                    &mut dev_asupersync,
                    &mut findings,
                )?;
            }
        }
    }

    // 2. AST source scan over workspace crates (L-3 K source, L-3-E, INV-TIME-06 scopes i/ii/iii).
    let mut k_crates_checked = Vec::new();
    let mut e_crates_checked = Vec::new();
    let mut untagged_e_modules = Vec::new();

    for (name, paths) in &discovered {
        if let Some(target) = filter_crate
            && name != target
        {
            continue;
        }
        if paths.len() > 1 {
            return Err((
                6,
                format!(
                    "ambiguous crate `{name}` matched {} directories under crates/",
                    paths.len()
                ),
            ));
        }
        let Some(row) = reg.crates.get(name) else {
            continue;
        };
        if row.layer == "K" {
            k_crates_checked.push(name.clone());
        } else if row.layer == "E" {
            e_crates_checked.push(name.clone());
        }
        let src_dir = paths[0].join("src");
        if !src_dir.is_dir() {
            return Err((5, format!("unreadable source dir {}", src_dir.display())));
        }
        let files = collect_rust_files_strict(&src_dir)?;
        for f in files {
            let rel = f
                .strip_prefix(root)
                .unwrap_or(&f)
                .to_string_lossy()
                .replace('\\', "/");
            let text =
                std::fs::read_to_string(&f).map_err(|e| (5, format!("unreadable {rel}: {e}")))?;
            let (mut hits, file_tag) =
                scan_source_file(name, &row.layer, &rel, &text, &rules, &manifest)?;
            findings.append(&mut hits);
            if row.layer == "E" && name != "forl-clock" && file_tag.is_none() {
                untagged_e_modules.push(rel);
            }
        }
    }

    findings.sort();
    findings.dedup();
    untagged_e_modules.sort();
    Ok(CapsReport {
        k_crates_checked,
        e_crates_checked,
        targets_checked,
        dev_asupersync: dev_asupersync.into_iter().collect(),
        untagged_e_modules,
        findings,
    })
}
