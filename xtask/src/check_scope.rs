//! `xtask check-scope`: L-9 intra-crate module-family charter lint (plan §60.5, §60.8; BD-027).
//!
//! Reads the fenced `charter` TOML block from each workspace crate's `CONTRACT.md` and enforces:
//! 1. Every non-test module (`src/**/*.rs`) matches exactly one declared family (0 -> finding
//!    exit 8; >= 2 -> ambiguous exit 6).
//! 2. No `use` path, qualified path, or intra-crate `pub use` re-export chain crosses a family's
//!    `forbid_imports` boundary (finding exit 8 naming crate, module, family pair, and line).
//! 3. A declared family matching zero modules emits a warning (`L-9/empty-family`, exit 0).
//!
//! Exits strictly per §69.7 with NO `FORL-REF` code printed:
//! - `0`: clean; `8`: finding; `2`: malformed charter/source/args; `5`: unreadable `CONTRACT.md`
//!   or root/source; `6`: ambiguous module matching two families or duplicate crate name.

use crate::check_claims::collect_rust_files_strict;
use crate::deps_source::attrs_mark_test;
use crate::det_tags::{collect_scope_aliases, flatten_use_tree};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};
use syn::{Block, ExprPath, File, ItemMod, ItemTrait, ItemType, ItemUse, TypePath, Visibility};

pub const SCHEMA: &str = "forl.check_scope.v1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharterFamily {
    pub name: String,
    pub paths: Vec<String>,
    pub forbid_imports: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateCharter {
    pub families: Vec<CharterFamily>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScopeFinding {
    pub rule: String,
    pub krate: String,
    pub file: String,
    pub line: usize,
    pub from_family: String,
    pub to_family: String,
    pub detail: String,
}

impl ScopeFinding {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "finding",
            "rule": self.rule,
            "crate": self.krate,
            "file": self.file,
            "line": self.line,
            "from_family": self.from_family,
            "to_family": self.to_family,
            "detail": self.detail,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScopeWarning {
    pub rule: String,
    pub krate: String,
    pub family: String,
    pub detail: String,
}

impl ScopeWarning {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "warning",
            "rule": self.rule,
            "crate": self.krate,
            "family": self.family,
            "detail": self.detail,
        })
    }
}

#[derive(Clone, Debug)]
pub struct ScopeReport {
    pub crates_checked: Vec<String>,
    pub modules_checked: usize,
    pub warnings: Vec<ScopeWarning>,
    pub findings: Vec<ScopeFinding>,
}

/// Extract and parse the single fenced ```` ```charter ```` TOML block from a `CONTRACT.md`.
pub fn parse_contract_charter(markdown: &str, label: &str) -> Result<CrateCharter, (i32, String)> {
    let mut blocks: Vec<String> = Vec::new();
    let mut in_block = false;
    let mut cur = String::new();
    for line in markdown.lines() {
        let trimmed = line.trim();
        if !in_block {
            if let Some(info) = trimmed.strip_prefix("```") {
                let tag = info.trim();
                if tag == "charter" || tag == "toml charter" {
                    in_block = true;
                    cur.clear();
                }
            }
        } else if trimmed == "```" {
            blocks.push(cur.clone());
            in_block = false;
        } else {
            cur.push_str(line);
            cur.push('\n');
        }
    }
    if in_block {
        return Err((2, format!("malformed charter in {label}: unclosed fence")));
    }
    if blocks.len() != 1 {
        return Err((
            2,
            format!(
                "malformed charter in {label}: expected 1 fenced ```charter block, found {}",
                blocks.len()
            ),
        ));
    }
    parse_charter_toml(&blocks[0], label)
}

fn parse_charter_toml(text: &str, label: &str) -> Result<CrateCharter, (i32, String)> {
    let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| {
        (
            2,
            format!("malformed charter TOML in {label}: {}", e.message()),
        )
    })?;
    for k in doc.keys() {
        if !matches!(k.as_str(), "families" | "family") {
            return Err((
                2,
                format!("malformed charter in {label}: unknown top-level key `{k}`"),
            ));
        }
    }
    if doc.contains_key("families") && doc.contains_key("family") {
        return Err((
            2,
            format!("malformed charter in {label}: specify `families` or `[[family]]`, not both"),
        ));
    }
    let arr = doc
        .get("families")
        .or_else(|| doc.get("family"))
        .and_then(toml::Value::as_array)
        .ok_or_else(|| {
            (
                2,
                format!("malformed charter in {label}: missing `families` array of tables"),
            )
        })?;
    if arr.is_empty() {
        return Err((
            2,
            format!("malformed charter in {label}: `families` must not be empty"),
        ));
    }
    let mut families = Vec::with_capacity(arr.len());
    let mut names = BTreeSet::new();
    for (idx, item) in arr.iter().enumerate() {
        let tbl = item.as_table().ok_or_else(|| {
            (
                2,
                format!("malformed charter in {label}: families[{idx}] must be a table"),
            )
        })?;
        for k in tbl.keys() {
            if !matches!(k.as_str(), "name" | "paths" | "forbid_imports" | "note") {
                return Err((
                    2,
                    format!("malformed charter in {label}: families[{idx}] unknown key `{k}`"),
                ));
            }
        }
        let name = tbl
            .get("name")
            .and_then(toml::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                (
                    2,
                    format!("malformed charter in {label}: families[{idx}] missing `name`"),
                )
            })?
            .to_string();
        if !names.insert(name.clone()) {
            return Err((
                2,
                format!("malformed charter in {label}: duplicate family `{name}`"),
            ));
        }
        let paths_val = tbl
            .get("paths")
            .and_then(toml::Value::as_array)
            .ok_or_else(|| {
                (
                    2,
                    format!("malformed charter in {label}: family `{name}` missing `paths` array"),
                )
            })?;
        let mut paths = Vec::with_capacity(paths_val.len());
        for p in paths_val {
            let s = p
                .as_str()
                .map(|v| v.trim().replace('\\', "/"))
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    (
                        2,
                        format!("malformed charter in {label}: family `{name}` has non-string or empty path glob"),
                    )
                })?;
            paths.push(s);
        }
        if paths.is_empty() {
            return Err((
                2,
                format!("malformed charter in {label}: family `{name}` has empty `paths`"),
            ));
        }
        let mut forbid_imports = BTreeSet::new();
        if let Some(fv) = tbl.get("forbid_imports") {
            let farr = fv.as_array().ok_or_else(|| {
                (
                    2,
                    format!("malformed charter in {label}: family `{name}` `forbid_imports` must be an array"),
                )
            })?;
            for entry in farr {
                let s = entry
                    .as_str()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .ok_or_else(|| {
                        (
                            2,
                            format!("malformed charter in {label}: family `{name}` has invalid `forbid_imports` entry"),
                        )
                    })?;
                forbid_imports.insert(s.to_string());
            }
        }
        families.push(CharterFamily {
            name,
            paths,
            forbid_imports,
        });
    }
    for fam in &families {
        for target in &fam.forbid_imports {
            if !names.contains(target) {
                return Err((
                    2,
                    format!(
                        "malformed charter in {label}: family `{}` forbids unknown family `{target}`",
                        fam.name
                    ),
                ));
            }
        }
    }
    Ok(CrateCharter { families })
}

/// Simple deterministic `O(|p| * |t|)` glob matcher supporting `*` (single segment), `?`
/// (single non-`/` char), and `**` (zero or more path segments).
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.trim_start_matches("./").chars().collect();
    let t: Vec<char> = text.trim_start_matches("./").chars().collect();
    let cols = t.len() + 1;
    let mut memo = vec![0u8; (p.len() + 1) * cols];
    glob_memo(&p, &t, 0, 0, cols, &mut memo)
}

fn glob_memo(p: &[char], t: &[char], pi: usize, ti: usize, cols: usize, memo: &mut [u8]) -> bool {
    let idx = pi * cols + ti;
    if memo[idx] != 0 {
        return memo[idx] == 2;
    }
    let res = if pi == p.len() {
        ti == t.len()
    } else if pi + 1 < p.len() && p[pi] == '*' && p[pi + 1] == '*' {
        let mut next_pi = pi + 2;
        while next_pi < p.len() && p[next_pi] == '*' {
            next_pi += 1;
        }
        if next_pi < p.len() && p[next_pi] == '/' {
            let mut ok = glob_memo(p, t, next_pi + 1, ti, cols, memo);
            if !ok {
                for k in ti..t.len() {
                    if t[k] == '/' && glob_memo(p, t, next_pi + 1, k + 1, cols, memo) {
                        ok = true;
                        break;
                    }
                }
            }
            ok
        } else {
            let mut ok = false;
            for k in ti..=t.len() {
                if glob_memo(p, t, next_pi, k, cols, memo) {
                    ok = true;
                    break;
                }
            }
            ok
        }
    } else if p[pi] == '*' {
        let mut ok = false;
        let mut k = ti;
        loop {
            if glob_memo(p, t, pi + 1, k, cols, memo) {
                ok = true;
                break;
            }
            if k >= t.len() || t[k] == '/' {
                break;
            }
            k += 1;
        }
        ok
    } else if ti >= t.len() {
        false
    } else if p[pi] == '?' {
        t[ti] != '/' && glob_memo(p, t, pi + 1, ti + 1, cols, memo)
    } else {
        p[pi] == t[ti] && glob_memo(p, t, pi + 1, ti + 1, cols, memo)
    };
    memo[idx] = if res { 2 } else { 1 };
    res
}

fn family_matches_path(fam: &CharterFamily, crate_rel_path: &str) -> bool {
    let stripped = crate_rel_path
        .strip_prefix("src/")
        .unwrap_or(crate_rel_path);
    fam.paths.iter().any(|pat| {
        let norm_pat = pat.trim_start_matches("./");
        if norm_pat.starts_with("src/") {
            glob_match(norm_pat, crate_rel_path)
        } else {
            glob_match(norm_pat, stripped) || glob_match(norm_pat, crate_rel_path)
        }
    })
}

fn file_to_mod_path(crate_rel_path: &str) -> Vec<String> {
    let rel = crate_rel_path
        .strip_prefix("src/")
        .unwrap_or(crate_rel_path);
    let no_ext = rel.strip_suffix(".rs").unwrap_or(rel);
    if matches!(no_ext, "lib" | "main") {
        return Vec::new();
    }
    let mut parts: Vec<String> = no_ext.split('/').map(str::to_string).collect();
    if parts.last().map(String::as_str) == Some("mod") {
        parts.pop();
    }
    parts
}

/// Resolve a `#[path = "..."]` attribute value lexically relative to the declaring file's directory
/// (plus any enclosing inline `mod` names) into an intra-crate module path under `src/`.
fn resolve_attr_path(crate_rel: &str, inline_mods: &[String], raw: &str) -> Option<Vec<String>> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(parent) = Path::new(crate_rel).parent() {
        for seg in parent.to_string_lossy().replace('\\', "/").split('/') {
            if !seg.is_empty() && seg != "." {
                parts.push(seg.to_string());
            }
        }
    }
    parts.extend(inline_mods.iter().cloned());
    for seg in raw.replace('\\', "/").split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other.to_string()),
        }
    }
    let norm = parts.join("/");
    if !norm.starts_with("src/") {
        return None;
    }
    let target = file_to_mod_path(&norm);
    (!target.is_empty()).then_some(target)
}

/// Discover workspace crates under `crates/*` plus top-level `xtask/` (if present).
pub fn discover_workspace_crates(
    root: &Path,
) -> Result<BTreeMap<String, Vec<PathBuf>>, (i32, String)> {
    if !root.is_dir() {
        return Err((5, format!("unreadable root {}", root.display())));
    }
    let mut map: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let mut candidates = Vec::new();
    let crates_dir = root.join("crates");
    if crates_dir.is_dir() {
        let entries = std::fs::read_dir(&crates_dir)
            .map_err(|e| (5, format!("unreadable {}: {e}", crates_dir.display())))?;
        for e in entries {
            let p = e
                .map_err(|e| (5, format!("unreadable dir entry in crates/: {e}")))?
                .path();
            if p.is_dir() && p.join("Cargo.toml").is_file() {
                candidates.push(p);
            }
        }
    }
    let root_xtask = root.join("xtask");
    if root_xtask.is_dir() && root_xtask.join("Cargo.toml").is_file() {
        candidates.push(root_xtask);
    }
    candidates.sort();
    for dir in candidates {
        let manifest_path = dir.join("Cargo.toml");
        let text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| (5, format!("unreadable {}: {e}", manifest_path.display())))?;
        let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| {
            (
                2,
                format!("malformed {}: {}", manifest_path.display(), e.message()),
            )
        })?;
        let Some(name) = doc
            .get("package")
            .and_then(toml::Value::as_table)
            .and_then(|p| p.get("name"))
            .and_then(toml::Value::as_str)
        else {
            return Err((
                2,
                format!(
                    "malformed {}: missing [package].name",
                    manifest_path.display()
                ),
            ));
        };
        map.entry(name.to_string()).or_default().push(dir);
    }
    Ok(map)
}

#[derive(Clone, Debug)]
struct RawRef {
    file: String,
    line: usize,
    src_mod: Vec<String>,
    src_family: String,
    target_path: Vec<String>,
}

struct ScopeAstCollector<'a> {
    file: &'a str,
    crate_rel: &'a str,
    src_family: &'a str,
    cur_mod: Vec<String>,
    inline_mods: Vec<String>,
    top_mods: &'a BTreeSet<String>,
    aliases: BTreeMap<String, Vec<String>>,
    /// Top-level item names defined directly inside each module (for precise glob re-export resolution).
    defined_items: BTreeMap<Vec<String>, BTreeSet<String>>,
    /// `(reexporting_mod, exported_ident)` -> list of target intra-crate paths.
    reexports: BTreeMap<(Vec<String>, String), Vec<Vec<String>>>,
    /// `reexporting_mod` -> list of glob-reexported target module prefixes.
    glob_reexports: BTreeMap<Vec<String>, Vec<Vec<String>>>,
    refs: Vec<RawRef>,
}

impl ScopeAstCollector<'_> {
    fn record_defined_items(&mut self, items: &[syn::Item]) {
        let entry = self.defined_items.entry(self.cur_mod.clone()).or_default();
        for item in items {
            match item {
                syn::Item::Fn(x) if !attrs_mark_test(&x.attrs) => {
                    entry.insert(x.sig.ident.to_string());
                }
                syn::Item::Struct(x) if !attrs_mark_test(&x.attrs) => {
                    entry.insert(x.ident.to_string());
                }
                syn::Item::Enum(x) if !attrs_mark_test(&x.attrs) => {
                    entry.insert(x.ident.to_string());
                }
                syn::Item::Trait(x) if !attrs_mark_test(&x.attrs) => {
                    entry.insert(x.ident.to_string());
                }
                syn::Item::Type(x) if !attrs_mark_test(&x.attrs) => {
                    entry.insert(x.ident.to_string());
                }
                syn::Item::Const(x) if !attrs_mark_test(&x.attrs) => {
                    entry.insert(x.ident.to_string());
                }
                syn::Item::Static(x) if !attrs_mark_test(&x.attrs) => {
                    entry.insert(x.ident.to_string());
                }
                syn::Item::Mod(x) if !attrs_mark_test(&x.attrs) => {
                    entry.insert(x.ident.to_string());
                }
                syn::Item::Macro(x) if !attrs_mark_test(&x.attrs) => {
                    if let Some(id) = &x.ident {
                        entry.insert(id.to_string());
                    } else if let Some(proc_macro2::TokenTree::Ident(first)) =
                        x.mac.tokens.clone().into_iter().next()
                    {
                        entry.insert(first.to_string());
                    }
                }
                _ => {}
            }
        }
    }

    fn resolve_intra_crate(
        &self,
        segs: &[String],
        leading_colon: bool,
        in_use: bool,
    ) -> Option<Vec<String>> {
        if leading_colon || segs.is_empty() {
            return None;
        }
        let (expanded, was_aliased): (Vec<String>, bool) =
            if let Some(aliased) = self.aliases.get(&segs[0]) {
                if aliased.first() != Some(&segs[0]) {
                    let mut v = aliased.clone();
                    v.extend(segs.iter().skip(1).cloned());
                    (v, true)
                } else {
                    (segs.to_vec(), false)
                }
            } else {
                (segs.to_vec(), false)
            };
        match expanded[0].as_str() {
            "crate" => Some(expanded[1..].to_vec()),
            "self" | "super" => {
                let mut base = self.cur_mod.clone();
                let mut idx = 0;
                while idx < expanded.len() {
                    match expanded[idx].as_str() {
                        "self" => idx += 1,
                        "super" => {
                            if base.pop().is_none() {
                                return None;
                            }
                            idx += 1;
                        }
                        _ => break,
                    }
                }
                base.extend(expanded[idx..].iter().cloned());
                Some(base)
            }
            // Top-level sibling module paths without `crate::` are only legal at crate root
            // (in `use` or multi-segment paths), never bare single-ident local variables (`let cx = ...; cx`).
            first
                if self.top_mods.contains(first)
                    && (was_aliased
                        || (self.cur_mod.is_empty() && (in_use || segs.len() >= 2))) =>
            {
                Some(expanded)
            }
            _ => None,
        }
    }

    fn record_ref(&mut self, target: Vec<String>, line: usize) {
        if target.is_empty() {
            return;
        }
        self.refs.push(RawRef {
            file: self.file.into(),
            line,
            src_mod: self.cur_mod.clone(),
            src_family: self.src_family.into(),
            target_path: target,
        });
    }
}

impl<'ast> Visit<'ast> for ScopeAstCollector<'_> {
    fn visit_file(&mut self, node: &'ast File) {
        self.record_defined_items(&node.items);
        collect_scope_aliases(&node.items, &mut self.aliases);
        visit::visit_file(self, node);
    }

    fn visit_block(&mut self, node: &'ast Block) {
        let prev_aliases = self.aliases.clone();
        visit::visit_block(self, node);
        self.aliases = prev_aliases;
    }

    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        // Catch `#[path = "..."] mod sneaky;` smuggling another family's source file into this module.
        if node.content.is_none() {
            let is_reexport = !matches!(node.vis, Visibility::Inherited);
            for attr in &node.attrs {
                if attr.path().is_ident("path")
                    && let syn::Meta::NameValue(nv) = &attr.meta
                    && let syn::Expr::Lit(el) = &nv.value
                    && let syn::Lit::Str(s) = &el.lit
                    && let Some(target) =
                        resolve_attr_path(self.crate_rel, &self.inline_mods, &s.value())
                {
                    if is_reexport {
                        self.reexports
                            .entry((self.cur_mod.clone(), node.ident.to_string()))
                            .or_default()
                            .push(target.clone());
                    }
                    self.record_ref(target, node.ident.span().start().line);
                }
            }
            return;
        }
        if let Some((_, items)) = &node.content {
            let prev_aliases = self.aliases.clone();
            let mod_name = node.ident.to_string();
            self.cur_mod.push(mod_name.clone());
            self.inline_mods.push(mod_name);
            self.record_defined_items(items);
            collect_scope_aliases(items, &mut self.aliases);
            visit::visit_item_mod(self, node);
            self.inline_mods.pop();
            self.cur_mod.pop();
            self.aliases = prev_aliases;
        }
    }

    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_trait(self, node);
    }

    fn visit_item_type(&mut self, node: &'ast ItemType) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_type(self, node);
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_fn(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_impl(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_impl_item_fn(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_enum(self, node);
    }

    fn visit_item_const(&mut self, node: &'ast syn::ItemConst) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_const(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_static(self, node);
    }

    fn visit_item_use(&mut self, node: &'ast ItemUse) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        let is_reexport = !matches!(node.vis, Visibility::Inherited);
        let mut prefix = Vec::new();
        let mut entries = Vec::new();
        flatten_use_tree(&node.tree, &mut prefix, &mut entries);
        for (full, bind, line) in entries {
            let is_glob = full.last().map(String::as_str) == Some("*");
            let clean = if is_glob {
                &full[..full.len() - 1]
            } else {
                full.as_slice()
            };
            if let Some(target) =
                self.resolve_intra_crate(clean, node.leading_colon.is_some(), true)
            {
                if let Some(b) = &bind {
                    let mut aliased = vec!["crate".to_string()];
                    aliased.extend(target.iter().cloned());
                    self.aliases.insert(b.clone(), aliased);
                }
                if is_reexport {
                    if is_glob {
                        self.glob_reexports
                            .entry(self.cur_mod.clone())
                            .or_default()
                            .push(target.clone());
                    } else if let Some(b) = bind {
                        self.reexports
                            .entry((self.cur_mod.clone(), b))
                            .or_default()
                            .push(target.clone());
                    }
                }
                self.record_ref(target, line);
            }
        }
    }

    fn visit_expr_path(&mut self, node: &'ast ExprPath) {
        let segs: Vec<String> = node
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        let line = node
            .path
            .segments
            .first()
            .map(|s| s.ident.span().start().line)
            .unwrap_or(0);
        if let Some(target) =
            self.resolve_intra_crate(&segs, node.path.leading_colon.is_some(), false)
        {
            self.record_ref(target, line);
        }
        visit::visit_expr_path(self, node);
    }

    fn visit_type_path(&mut self, node: &'ast TypePath) {
        let segs: Vec<String> = node
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        let line = node
            .path
            .segments
            .first()
            .map(|s| s.ident.span().start().line)
            .unwrap_or(0);
        if let Some(target) =
            self.resolve_intra_crate(&segs, node.path.leading_colon.is_some(), false)
        {
            self.record_ref(target, line);
        }
        visit::visit_type_path(self, node);
    }
}

/// Check whether `module` defines or re-exports `item` (bounded depth to avoid cycles).
fn module_exports_item(
    module: &[String],
    item: &str,
    defined_items: &BTreeMap<Vec<String>, BTreeSet<String>>,
    reexports: &BTreeMap<(Vec<String>, String), Vec<Vec<String>>>,
    glob_reexports: &BTreeMap<Vec<String>, Vec<Vec<String>>>,
    depth: usize,
) -> bool {
    if depth > 6 {
        return false;
    }
    let m = module.to_vec();
    if defined_items.get(&m).is_some_and(|set| set.contains(item)) {
        return true;
    }
    if reexports.contains_key(&(m.clone(), item.to_string())) {
        return true;
    }
    if let Some(globs) = glob_reexports.get(&m) {
        for g in globs {
            if module_exports_item(g, item, defined_items, reexports, glob_reexports, depth + 1) {
                return true;
            }
        }
    }
    false
}

/// Resolve `target_path` (including transitive `pub use` re-export chains up to depth 8) into
/// every reached `(module_path, family_name)` pair.
fn resolve_target_families(
    target_path: &[String],
    mod_to_family: &BTreeMap<Vec<String>, String>,
    defined_items: &BTreeMap<Vec<String>, BTreeSet<String>>,
    reexports: &BTreeMap<(Vec<String>, String), Vec<Vec<String>>>,
    glob_reexports: &BTreeMap<Vec<String>, Vec<Vec<String>>>,
) -> BTreeSet<(Vec<String>, String)> {
    let mut out = BTreeSet::new();
    let mut visited: BTreeSet<Vec<String>> = BTreeSet::new();
    let mut queue: Vec<(Vec<String>, usize)> = vec![(target_path.to_vec(), 0)];

    while let Some((path, depth)) = queue.pop() {
        if depth > 8 || !visited.insert(path.clone()) {
            continue;
        }
        let mut longest: Option<Vec<String>> = None;
        for len in (0..=path.len()).rev() {
            let pref = path[..len].to_vec();
            if mod_to_family.contains_key(&pref) {
                longest = Some(pref);
                break;
            }
        }
        if let Some(ref m) = longest {
            if let Some(fam) = mod_to_family.get(m) {
                out.insert((m.clone(), fam.clone()));
            }
            if path.len() > m.len() {
                let item = &path[m.len()];
                if let Some(targets) = reexports.get(&(m.clone(), item.clone())) {
                    for t in targets {
                        let mut next = t.clone();
                        next.extend(path[m.len() + 1..].iter().cloned());
                        queue.push((next, depth + 1));
                    }
                }
            }
            if let Some(globs) = glob_reexports.get(m) {
                if path.len() == m.len() {
                    for g in globs {
                        queue.push((g.clone(), depth + 1));
                    }
                } else {
                    let item = &path[m.len()];
                    for g in globs {
                        if module_exports_item(g, item, defined_items, reexports, glob_reexports, 0)
                        {
                            let mut next = g.clone();
                            next.extend(path[m.len()..].iter().cloned());
                            queue.push((next, depth + 1));
                        }
                    }
                }
            }
        }
    }
    out
}

/// Check one crate directory against its `CONTRACT.md` charter.
pub fn check_crate(
    root: &Path,
    krate: &str,
    crate_dir: &Path,
    warnings: &mut Vec<ScopeWarning>,
    findings: &mut Vec<ScopeFinding>,
) -> Result<usize, (i32, String)> {
    let contract_path = crate_dir.join("CONTRACT.md");
    let contract_text = std::fs::read_to_string(&contract_path)
        .map_err(|e| (5, format!("unreadable {}: {e}", contract_path.display())))?;
    let charter = parse_contract_charter(&contract_text, &contract_path.display().to_string())?;

    let src_dir = crate_dir.join("src");
    if !src_dir.is_dir() {
        return Err((5, format!("unreadable source dir {}", src_dir.display())));
    }
    let files = collect_rust_files_strict(&src_dir)?;
    let mut mod_to_family: BTreeMap<Vec<String>, String> = BTreeMap::new();
    let mut family_counts: BTreeMap<String, usize> = charter
        .families
        .iter()
        .map(|f| (f.name.clone(), 0))
        .collect();
    let family_forbid: BTreeMap<String, BTreeSet<String>> = charter
        .families
        .iter()
        .map(|f| (f.name.clone(), f.forbid_imports.clone()))
        .collect();
    let mut parsed_files: Vec<(String, String, Vec<String>, String, File)> = Vec::new();
    let mut top_mods: BTreeSet<String> = BTreeSet::new();

    for f in &files {
        let crate_rel = f
            .strip_prefix(crate_dir)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        let repo_rel = f
            .strip_prefix(root)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        let matched: Vec<&str> = charter
            .families
            .iter()
            .filter(|fam| family_matches_path(fam, &crate_rel))
            .map(|fam| fam.name.as_str())
            .collect();
        match matched.as_slice() {
            [] => {
                findings.push(ScopeFinding {
                    rule: "L-9/unmapped-module".into(),
                    krate: krate.into(),
                    file: repo_rel,
                    line: 1,
                    from_family: "-".into(),
                    to_family: "-".into(),
                    detail: format!(
                        "module `{crate_rel}` in `{krate}` matches no family in CONTRACT.md charter"
                    ),
                });
                continue;
            }
            [only] => {
                *family_counts.entry((*only).to_string()).or_default() += 1;
                let mod_path = file_to_mod_path(&crate_rel);
                if let Some(first) = mod_path.first() {
                    top_mods.insert(first.clone());
                }
                mod_to_family.insert(mod_path.clone(), (*only).to_string());
                let src = std::fs::read_to_string(f)
                    .map_err(|e| (5, format!("unreadable {}: {e}", f.display())))?;
                let ast = syn::parse_file(&src)
                    .map_err(|e| (2, format!("malformed Rust source {repo_rel}: {e}")))?;
                parsed_files.push((repo_rel, crate_rel, mod_path, (*only).to_string(), ast));
            }
            many => {
                return Err((
                    6,
                    format!(
                        "ambiguous module `{crate_rel}` in `{krate}` matches multiple charter families: {}",
                        many.join(", ")
                    ),
                ));
            }
        }
    }

    for (fam, cnt) in &family_counts {
        if *cnt == 0 {
            warnings.push(ScopeWarning {
                rule: "L-9/empty-family".into(),
                krate: krate.into(),
                family: fam.clone(),
                detail: format!(
                    "charter family `{fam}` in `{krate}` matches zero modules (charter drift)"
                ),
            });
        }
    }

    let mut all_defined: BTreeMap<Vec<String>, BTreeSet<String>> = BTreeMap::new();
    let mut all_reexports: BTreeMap<(Vec<String>, String), Vec<Vec<String>>> = BTreeMap::new();
    let mut all_globs: BTreeMap<Vec<String>, Vec<Vec<String>>> = BTreeMap::new();
    let mut all_refs: Vec<RawRef> = Vec::new();

    for (repo_rel, crate_rel, mod_path, fam, ast) in &parsed_files {
        let mut col = ScopeAstCollector {
            file: repo_rel,
            crate_rel,
            src_family: fam,
            cur_mod: mod_path.clone(),
            inline_mods: Vec::new(),
            top_mods: &top_mods,
            aliases: BTreeMap::new(),
            defined_items: BTreeMap::new(),
            reexports: BTreeMap::new(),
            glob_reexports: BTreeMap::new(),
            refs: Vec::new(),
        };
        col.visit_file(ast);
        for (k, v) in col.defined_items {
            all_defined.entry(k).or_default().extend(v);
        }
        for (k, mut v) in col.reexports {
            all_reexports.entry(k).or_default().append(&mut v);
        }
        for (k, mut v) in col.glob_reexports {
            all_globs.entry(k).or_default().append(&mut v);
        }
        all_refs.append(&mut col.refs);
    }

    for r in all_refs {
        let Some(forbids) = family_forbid.get(&r.src_family) else {
            continue;
        };
        if forbids.is_empty() {
            continue;
        }
        let targets = resolve_target_families(
            &r.target_path,
            &mod_to_family,
            &all_defined,
            &all_reexports,
            &all_globs,
        );
        for (target_mod, target_fam) in targets {
            if forbids.contains(&target_fam) {
                let src_mod_str = if r.src_mod.is_empty() {
                    "crate".to_string()
                } else {
                    r.src_mod.join("::")
                };
                let dst_mod_str = if target_mod.is_empty() {
                    "crate".to_string()
                } else {
                    target_mod.join("::")
                };
                findings.push(ScopeFinding {
                    rule: "L-9/forbidden-import".into(),
                    krate: krate.into(),
                    file: r.file.clone(),
                    line: r.line,
                    from_family: r.src_family.clone(),
                    to_family: target_fam.clone(),
                    detail: format!(
                        "forbidden intra-crate import in `{krate}`: module `{src_mod_str}` (family `{}`) reaches `{dst_mod_str}` (family `{target_fam}`) via `crate::{}`",
                        r.src_family,
                        r.target_path.join("::")
                    ),
                });
            }
        }
    }

    Ok(files.len())
}

/// Run `xtask check-scope` over `root`.
pub fn check_workspace(
    root: &Path,
    filter_crate: Option<&str>,
) -> Result<ScopeReport, (i32, String)> {
    if !root.is_dir() {
        return Err((5, format!("unreadable root {}", root.display())));
    }
    let discovered = discover_workspace_crates(root)?;
    if let Some(target) = filter_crate {
        match discovered.get(target) {
            None => {
                return Err((
                    5,
                    format!("crate `{target}` not found under {}", root.display()),
                ));
            }
            Some(dirs) if dirs.len() > 1 => {
                return Err((
                    6,
                    format!(
                        "ambiguous crate `{target}` matched {} workspace directories",
                        dirs.len()
                    ),
                ));
            }
            Some(_) => {}
        }
    } else {
        for (name, dirs) in &discovered {
            if dirs.len() > 1 {
                return Err((
                    6,
                    format!(
                        "ambiguous crate `{name}` matched {} workspace directories",
                        dirs.len()
                    ),
                ));
            }
        }
    }

    let mut crates_checked = Vec::new();
    let mut modules_checked = 0usize;
    let mut warnings = Vec::new();
    let mut findings = Vec::new();

    for (name, dirs) in &discovered {
        if let Some(target) = filter_crate
            && name != target
        {
            continue;
        }
        crates_checked.push(name.clone());
        modules_checked += check_crate(root, name, &dirs[0], &mut warnings, &mut findings)?;
    }

    warnings.sort();
    warnings.dedup();
    findings.sort();
    findings.dedup();
    Ok(ScopeReport {
        crates_checked,
        modules_checked,
        warnings,
        findings,
    })
}
