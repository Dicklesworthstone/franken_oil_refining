//! `xtask check-libm`: L-8 determinism lint (plan §60.5, §61.5, §64.5 RG5-01; BD-090).
//!
//! Scans every module tagged `C0` or `C1` (via `@forl-determinism: C0|C1` or `--tags FILE`)
//! AND every K-layer crate (`registries/crates.toml` `layer == "K"`, which §60.2 mandates are
//! C0 or C1) in non-test source code:
//! - **`L-8/libm`**: forbids platform transcendental libm calls (`exp`, `exp2`, `exp_m1`, `ln`,
//!   `ln_1p`, `log`, `log2`, `log10`, `powf`, `powi`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`,
//!   `atan2`, `sin_cos`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `cbrt`, `hypot`,
//!   `libm::*`). Explicitly permits IEEE-exact `sqrt`, explicit `mul_add`, and deterministic
//!   helpers routed through `fs_math::det::*` or `forl_qty::det::*`.
//! - **`L-8/hashmap`**: forbids `HashMap` / `HashSet` (including aliased imports) in C0/C1 paths
//!   where iteration order can leak into outputs (`BTreeMap` / `BTreeSet` pass cleanly).
//!
//! Exits strictly per §69.7 with NO `FORL-REF` code printed (605 stays BD-090's claim refusal):
//! - `0`: clean;
//! - `8`: one or more L-8 findings;
//! - `2`: malformed registry, manifest, tag, or Rust source;
//! - `5`: unreadable root, registry, tags file, or source file;
//! - `6`: ambiguous crate match or conflicting module tags.

use crate::check_claims::{collect_rust_files_strict, discover_crates};
use crate::deps_lint::{self, Registry};
use crate::deps_source::attrs_mark_test;
use crate::det_tags::{
    DetClassTag, TagManifest, collect_scope_aliases, flatten_use_tree, resolve_file_tag,
    resolve_qself_path, tag_from_attrs,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use syn::visit::{self, Visit};
use syn::{Block, ExprCall, ExprMethodCall, ExprPath, File, ItemMod, ItemUse, TypePath};

pub const SCHEMA: &str = "forl.check_libm.v1";

/// Platform transcendental methods banned on floats in C0/C1 modules (§61.5; BD-090).
/// IEEE-exact `sqrt` and explicit `mul_add` are intentionally NOT in this list.
const BANNED_TRANSCENDENTALS: &[&str] = &[
    "exp", "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10", "powf", "powi", "sin", "cos",
    "tan", "asin", "acos", "atan", "atan2", "sin_cos", "sinh", "cosh", "tanh", "asinh", "acosh",
    "atanh", "cbrt", "hypot", "gamma", "ln_gamma", "erf", "erfc",
];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LibmFinding {
    pub rule: String,
    pub krate: String,
    pub file: String,
    pub line: usize,
    pub symbol: String,
    pub tag: String,
    pub detail: String,
}

impl LibmFinding {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "finding",
            "rule": self.rule,
            "crate": self.krate,
            "file": self.file,
            "line": self.line,
            "symbol": self.symbol,
            "tag": self.tag,
            "detail": self.detail,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TaggedModule {
    pub krate: String,
    pub file: String,
    pub tag: String,
}

#[derive(Clone, Debug)]
pub struct LibmReport {
    pub crates_checked: Vec<String>,
    pub tagged_modules: Vec<TaggedModule>,
    pub findings: Vec<LibmFinding>,
}

fn is_allowed_det_path(resolved: &[String]) -> bool {
    // `fs_math::det::...` or `forl_qty::det::...`
    resolved.len() >= 2
        && matches!(resolved[0].as_str(), "fs_math" | "forl_qty")
        && resolved[1] == "det"
}

fn is_banned_ufcs_libm(resolved: &[String]) -> bool {
    if is_allowed_det_path(resolved) {
        return false;
    }
    if resolved.first().map(String::as_str) == Some("libm") {
        return true;
    }
    // e.g. `f64::exp`, `f32::powi`, `core::f64::...::exp`, `std::f64::...::ln`
    if resolved.len() >= 2 {
        let last = resolved.last().map(String::as_str).unwrap_or("");
        let prev = resolved[resolved.len() - 2].as_str();
        if matches!(prev, "f64" | "f32") && BANNED_TRANSCENDENTALS.contains(&last) {
            return true;
        }
    }
    false
}

fn is_hashmap_or_set_path(resolved: &[String]) -> bool {
    let Some(last) = resolved.last().map(String::as_str) else {
        return false;
    };
    if !matches!(last, "HashMap" | "HashSet") {
        return false;
    }
    // Allow if someone explicitly defines a different type? No: in Rust std/hashbrown
    // `HashMap`/`HashSet` (unqualified or under `std::collections` / `hashbrown`) are non-deterministic.
    true
}

struct LibmScanner<'a> {
    krate: &'a str,
    layer: &'a str,
    rel_file: &'a str,
    active_tag: Option<String>,
    aliases: BTreeMap<String, Vec<String>>,
    tagged_submods: Vec<TaggedModule>,
    findings: Vec<LibmFinding>,
    error: Option<(i32, String)>,
}

impl LibmScanner<'_> {
    fn push(&mut self, rule: &str, line: usize, symbol: String, detail: String) {
        let Some(tag) = self.active_tag.clone() else {
            return;
        };
        self.findings.push(LibmFinding {
            rule: rule.into(),
            krate: self.krate.into(),
            file: self.rel_file.into(),
            line,
            symbol,
            tag,
            detail,
        });
    }

    fn check_path_segments(&mut self, resolved: &[String], line: usize) {
        if self.active_tag.is_none() {
            return;
        }
        if is_banned_ufcs_libm(resolved) {
            let sym = resolved.join("::");
            self.push(
                "L-8/libm",
                line,
                sym.clone(),
                format!(
                    "platform transcendental `{sym}` is forbidden in C0/C1 code; use `fs_math::det::*` (L-8)"
                ),
            );
        } else if is_hashmap_or_set_path(resolved) {
            let sym = resolved.join("::");
            self.push(
                "L-8/hashmap",
                line,
                sym.clone(),
                format!(
                    "`{sym}` is forbidden in C0/C1 code because hash iteration order is non-deterministic; use `BTreeMap`/`BTreeSet` (L-8)"
                ),
            );
        }
    }
}

impl<'ast> Visit<'ast> for LibmScanner<'_> {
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
        let prev_tag = self.active_tag.clone();
        let prev_aliases = self.aliases.clone();
        if let Some((_, items)) = &node.content {
            collect_scope_aliases(items, &mut self.aliases);
        }
        if let Some(tag) = mod_tag {
            if self.layer == "K" && !tag.is_c0_or_c1() {
                self.error = Some((
                    2,
                    format!(
                        "malformed determinism tag in {ctx}: K crate `{}` cannot tag submodule as {} (K crates must be C0 or C1 per §60.2)",
                        self.krate,
                        tag.as_str()
                    ),
                ));
                return;
            }
            if tag.is_c0_or_c1() {
                self.active_tag = Some(tag.as_str().into());
                self.tagged_submods.push(TaggedModule {
                    krate: self.krate.into(),
                    file: ctx,
                    tag: tag.as_str().into(),
                });
            } else {
                self.active_tag = None;
            }
        }
        visit::visit_item_mod(self, node);
        self.active_tag = prev_tag;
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
            self.check_path_segments(&resolved, line);
        }
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_fn(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_impl(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_impl_item_fn(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_enum(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_trait(self, node);
    }

    fn visit_item_type(&mut self, node: &'ast syn::ItemType) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_type(self, node);
    }

    fn visit_item_const(&mut self, node: &'ast syn::ItemConst) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_const(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        if self.error.is_some() || attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_static(self, node);
    }

    fn visit_type_path(&mut self, node: &'ast TypePath) {
        if self.error.is_some() {
            return;
        }
        let (resolved, line) = resolve_qself_path(node.qself.as_ref(), &node.path, &self.aliases);
        self.check_path_segments(&resolved, line);
        visit::visit_type_path(self, node);
    }

    fn visit_expr_path(&mut self, node: &'ast ExprPath) {
        if self.error.is_some() {
            return;
        }
        let (resolved, line) = resolve_qself_path(node.qself.as_ref(), &node.path, &self.aliases);
        self.check_path_segments(&resolved, line);
        visit::visit_expr_path(self, node);
    }

    fn visit_expr_call(&mut self, node: &'ast ExprCall) {
        if self.error.is_some() {
            return;
        }
        // Check `libm::exp(x)` / `f64::exp(x)` via `visit_expr_path`; also skip `fs_math::det::*`.
        visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        if self.error.is_some() {
            return;
        }
        if self.active_tag.is_some() {
            let method = node.method.to_string();
            if BANNED_TRANSCENDENTALS.contains(&method.as_str()) {
                let line = node.method.span().start().line;
                self.push(
                    "L-8/libm",
                    line,
                    format!(".{method}()"),
                    format!(
                        "platform libm method `.{method}()` is forbidden in C0/C1 code; use `fs_math::det::*` (L-8)"
                    ),
                );
            }
        }
        visit::visit_expr_method_call(self, node);
    }
}

#[derive(Clone, Debug)]
pub struct FileScanResult {
    pub findings: Vec<LibmFinding>,
    pub file_tag: Option<String>,
    pub submod_tags: Vec<TaggedModule>,
}

/// Scan a single Rust source file for L-8 (`check-libm`).
pub fn scan_source_file(
    krate: &str,
    layer: &str,
    rel_file: &str,
    source: &str,
    manifest: &TagManifest,
) -> Result<FileScanResult, (i32, String)> {
    let ast = syn::parse_file(source)
        .map_err(|e| (2, format!("malformed Rust source {rel_file}: {e}")))?;
    let file_tag = resolve_file_tag(rel_file, source, &ast, manifest)?;

    // §60.2: every K crate is C0 or C1; a K module cannot escape L-8 by untagging or tagging C2+.
    let active_tag = if layer == "K" {
        match file_tag {
            Some(DetClassTag::C0) => Some("C0".into()),
            Some(DetClassTag::C1) => Some("C1".into()),
            Some(other) => {
                return Err((
                    2,
                    format!(
                        "malformed determinism tag in {rel_file}: K crate `{krate}` cannot be tagged {} (K crates must be C0 or C1 per §60.2)",
                        other.as_str()
                    ),
                ));
            }
            None => Some("K (C0/C1)".into()),
        }
    } else {
        file_tag
            .filter(|t| t.is_c0_or_c1())
            .map(|t| t.as_str().into())
    };

    let mut scanner = LibmScanner {
        krate,
        layer,
        rel_file,
        active_tag: active_tag.clone(),
        aliases: BTreeMap::new(),
        tagged_submods: Vec::new(),
        findings: Vec::new(),
        error: None,
    };
    scanner.visit_file(&ast);
    if let Some(err) = scanner.error {
        return Err(err);
    }
    scanner.findings.sort();
    scanner.findings.dedup();
    Ok(FileScanResult {
        findings: scanner.findings,
        file_tag: active_tag,
        submod_tags: scanner.tagged_submods,
    })
}

/// Run `xtask check-libm` over `root`.
pub fn check_workspace(
    root: &Path,
    registry_path: &Path,
    tags_path: Option<&Path>,
    filter_crate: Option<&str>,
) -> Result<LibmReport, (i32, String)> {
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
    }

    let mut crates_checked = Vec::new();
    let mut tagged_modules = Vec::new();
    let mut findings = Vec::new();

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
        crates_checked.push(name.clone());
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
            let mut scanned = scan_source_file(name, &row.layer, &rel, &text, &manifest)?;
            if let Some(tag) = scanned.file_tag {
                tagged_modules.push(TaggedModule {
                    krate: name.clone(),
                    file: rel,
                    tag,
                });
            }
            tagged_modules.append(&mut scanned.submod_tags);
            findings.append(&mut scanned.findings);
        }
    }

    tagged_modules.sort();
    findings.sort();
    findings.dedup();
    Ok(LibmReport {
        crates_checked,
        tagged_modules,
        findings,
    })
}
