//! Shared C0–C4 determinism module-tag parser and `use`-tree resolver (BD-090 + BD-042).
//!
//! Single canonical parser shared by:
//! - `xtask check-libm` (L-8, BD-090): enforces no platform transcendentals and no
//!   `HashMap`/`HashSet` iteration into outputs in C0/C1 modules;
//! - `xtask check-caps` (INV-TIME-06 scope (iii), BD-042): enforces no wall time in any module
//!   tagged C0 or C1, in any crate.
//!
//! Tag grammar (no runtime dependency, valid in S0/K/E/V/U/T):
//! - Source doc/header comment: `//! @forl-determinism: C0` (or `/// @forl-determinism: C1` on an
//!   inline `mod`, or `// @forl-determinism: C0` in leading file comments, or
//!   `#![doc = "@forl-determinism: C0"]`). An optional parenthetical note may follow, e.g.
//!   `//! @forl-determinism: C1 (thermo-bearing)`.
//! - Optional TOML manifest (`--tags FILE`):
//!   `[[module]]\npath = "crates/foo/src/bar.rs"\nclass = "C1"`.
//!
//! Exits per §69.7 (never prints `FORL-REF`):
//! - `2`: malformed tag token or malformed TOML tag file;
//! - `5`: unreadable tag file;
//! - `6`: ambiguous/conflicting determinism tags for the same file or module.

use std::collections::BTreeMap;
use std::path::Path;
use syn::{Attribute, Expr, Lit, Meta, UseTree};

pub const TAG_MARKER: &str = "@forl-determinism:";

/// Determinism classes §61.5 (BD-090).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DetClassTag {
    C0,
    C1,
    C2,
    C3,
    C4,
}

impl DetClassTag {
    pub fn parse(token: &str) -> Option<Self> {
        match token.trim() {
            "C0" => Some(Self::C0),
            "C1" => Some(Self::C1),
            "C2" => Some(Self::C2),
            "C3" => Some(Self::C3),
            "C4" => Some(Self::C4),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::C0 => "C0",
            Self::C1 => "C1",
            Self::C2 => "C2",
            Self::C3 => "C3",
            Self::C4 => "C4",
        }
    }

    #[must_use]
    pub const fn is_c0_or_c1(self) -> bool {
        matches!(self, Self::C0 | Self::C1)
    }
}

/// Optional external module-tag table loaded from `--tags FILE`.
#[derive(Clone, Debug, Default)]
pub struct TagManifest {
    /// Relative POSIX path (`crates/.../src/...rs`) -> determinism class tag.
    pub by_path: BTreeMap<String, DetClassTag>,
}

impl TagManifest {
    pub fn load(path: &Path) -> Result<Self, (i32, String)> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| (5, format!("unreadable tags file {}: {e}", path.display())))?;
        Self::parse(&text, &path.display().to_string())
    }

    pub fn parse(text: &str, label: &str) -> Result<Self, (i32, String)> {
        let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| {
            (2, format!("malformed tags file {label}: {}", e.message()))
        })?;
        for k in doc.keys() {
            if k != "module" {
                return Err((
                    2,
                    format!(
                        "malformed tags file {label}: unknown top-level key `{k}` (expected `module`)"
                    ),
                ));
            }
        }
        let mut by_path = BTreeMap::new();
        let Some(rows) = doc.get("module") else {
            return Ok(Self { by_path });
        };
        let arr = rows.as_array().ok_or_else(|| {
            (
                2,
                format!("malformed tags file {label}: `module` must be an array of tables"),
            )
        })?;
        for (idx, row) in arr.iter().enumerate() {
            let tbl = row.as_table().ok_or_else(|| {
                (
                    2,
                    format!("malformed tags file {label}: module[{idx}] must be a table"),
                )
            })?;
            for k in tbl.keys() {
                if !matches!(k.as_str(), "path" | "class" | "note") {
                    return Err((
                        2,
                        format!(
                            "malformed tags file {label}: module[{idx}] unknown key `{k}` (expected path, class, or note)"
                        ),
                    ));
                }
            }
            let rel = tbl
                .get("path")
                .and_then(toml::Value::as_str)
                .map(|s| s.trim().replace('\\', "/"))
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    (
                        2,
                        format!(
                            "malformed tags file {label}: module[{idx}] missing non-empty `path`"
                        ),
                    )
                })?;
            let class_str = tbl
                .get("class")
                .and_then(toml::Value::as_str)
                .ok_or_else(|| {
                    (
                        2,
                        format!("malformed tags file {label}: module[{idx}] missing `class`"),
                    )
                })?;
            let tag = DetClassTag::parse(class_str).ok_or_else(|| {
                (
                    2,
                    format!(
                        "malformed tags file {label}: module[{idx}] invalid class `{class_str}` (expected C0..C4)"
                    ),
                )
            })?;
            if let Some(prev) = by_path.insert(rel.clone(), tag)
                && prev != tag
            {
                return Err((
                    6,
                    format!(
                        "ambiguous determinism tag for `{rel}` in {label}: both {} and {}",
                        prev.as_str(),
                        tag.as_str()
                    ),
                ));
            }
        }
        Ok(Self { by_path })
    }
}

fn parse_marker_line(line: &str, context: &str) -> Result<Option<DetClassTag>, (i32, String)> {
    let Some((_, rest)) = line.split_once(TAG_MARKER) else {
        return Ok(None);
    };
    let trimmed = rest.trim_start();
    let token = trimmed
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ',' | ';' | ')'))
        .next()
        .unwrap_or("");
    let Some(tag) = DetClassTag::parse(token) else {
        return Err((
            2,
            format!(
                "malformed determinism tag in {context}: `{}` (expected C0, C1, C2, C3, or C4)",
                trimmed.trim()
            ),
        ));
    };
    Ok(Some(tag))
}

fn merge_tag(
    slot: &mut Option<DetClassTag>,
    next: DetClassTag,
    context: &str,
) -> Result<(), (i32, String)> {
    if let Some(prev) = *slot
        && prev != next
    {
        return Err((
            6,
            format!(
                "ambiguous determinism tag in {context}: both {} and {}",
                prev.as_str(),
                next.as_str()
            ),
        ));
    }
    *slot = Some(next);
    Ok(())
}

/// Extract a determinism tag from `#[doc = ...]` / `#![doc = ...]` attributes (`//!` and `///`
/// comments are represented as `doc` attributes by `syn`).
pub fn tag_from_attrs(
    attrs: &[Attribute],
    context: &str,
) -> Result<Option<DetClassTag>, (i32, String)> {
    let mut found: Option<DetClassTag> = None;
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        let Meta::NameValue(nv) = &attr.meta else {
            continue;
        };
        let Expr::Lit(el) = &nv.value else {
            continue;
        };
        let Lit::Str(s) = &el.lit else {
            continue;
        };
        for line in s.value().lines() {
            if let Some(tag) = parse_marker_line(line, context)? {
                merge_tag(&mut found, tag, context)?;
            }
        }
    }
    Ok(found)
}

/// Extract a file-level determinism tag from both `syn::File.attrs` (`//!` / `#![doc = ...]`),
/// leading plain `//` file header comments, and an optional external [`TagManifest`].
pub fn resolve_file_tag(
    rel_file: &str,
    source: &str,
    ast: &syn::File,
    manifest: &TagManifest,
) -> Result<Option<DetClassTag>, (i32, String)> {
    let mut found = tag_from_attrs(&ast.attrs, rel_file)?;

    // Also allow leading non-doc `// @forl-determinism: C0` header lines before the first item
    // (skipping `//!`, `///`, and single- or multi-line `#![...]` inner attributes).
    let mut inner_attr_depth: usize = 0;
    for line in source.lines() {
        let t = line.trim();
        if inner_attr_depth > 0 {
            for ch in t.chars() {
                if ch == '[' {
                    inner_attr_depth += 1;
                } else if ch == ']' {
                    inner_attr_depth = inner_attr_depth.saturating_sub(1);
                }
            }
            continue;
        }
        if t.is_empty() || t.starts_with("//!") || t.starts_with("///") {
            continue;
        }
        if t.starts_with("#![") {
            for ch in t[2..].chars() {
                if ch == '[' {
                    inner_attr_depth += 1;
                } else if ch == ']' {
                    inner_attr_depth = inner_attr_depth.saturating_sub(1);
                }
            }
            continue;
        }
        if let Some(comment) = t.strip_prefix("//") {
            if let Some(tag) = parse_marker_line(comment, rel_file)? {
                merge_tag(&mut found, tag, rel_file)?;
            }
            continue;
        }
        break;
    }

    if let Some(&from_manifest) = manifest.by_path.get(rel_file) {
        merge_tag(&mut found, from_manifest, rel_file)?;
    }

    Ok(found)
}

/// Flatten a Rust `use` tree into `(full_path_segments, optional_bound_ident, line_number)`.
pub fn flatten_use_tree(
    tree: &UseTree,
    prefix: &mut Vec<String>,
    out: &mut Vec<(Vec<String>, Option<String>, usize)>,
) {
    match tree {
        UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            flatten_use_tree(&p.tree, prefix, out);
            prefix.pop();
        }
        UseTree::Name(n) => {
            let mut full = prefix.clone();
            if n.ident != "self" {
                full.push(n.ident.to_string());
            }
            let bind = full.last().cloned();
            out.push((full, bind, n.ident.span().start().line));
        }
        UseTree::Rename(r) => {
            let mut full = prefix.clone();
            if r.ident != "self" {
                full.push(r.ident.to_string());
            }
            out.push((
                full,
                Some(r.rename.to_string()),
                r.ident.span().start().line,
            ));
        }
        UseTree::Glob(g) => {
            let mut full = prefix.clone();
            full.push("*".to_string());
            out.push((full, None, g.star_token.span.start().line));
        }
        UseTree::Group(g) => {
            for item in &g.items {
                flatten_use_tree(item, prefix, out);
            }
        }
    }
}

/// Pre-collect all non-test `use` aliases declared directly inside a module or file item list,
/// resolving chained module aliases (e.g. `use std as s; use s::fs as f;`) so `use` statements
/// appearing after `fn` definitions still resolve accurately.
pub fn collect_scope_aliases(items: &[syn::Item], aliases: &mut BTreeMap<String, Vec<String>>) {
    let mut raw_entries: Vec<(Vec<String>, String)> = Vec::new();
    for item in items {
        let syn::Item::Use(u) = item else {
            continue;
        };
        if crate::deps_source::attrs_mark_test(&u.attrs) {
            continue;
        }
        let mut prefix = Vec::new();
        let mut entries = Vec::new();
        flatten_use_tree(&u.tree, &mut prefix, &mut entries);
        for (full, bind, _) in entries {
            if let Some(b) = bind {
                raw_entries.push((full, b));
            }
        }
    }
    for (full, bind) in &raw_entries {
        aliases.insert(bind.clone(), full.clone());
    }
    // Expand chained aliases (bounded depth 4 prevents any self-referential loop).
    for _ in 0..4 {
        let snapshot = aliases.clone();
        let mut changed = false;
        for target in aliases.values_mut() {
            if let Some(first) = target.first()
                && let Some(expanded) = snapshot.get(first)
                && expanded != target
                && expanded.first() != Some(first)
            {
                let mut next = expanded.clone();
                next.extend(target.iter().skip(1).cloned());
                *target = next;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

/// Resolve a `syn::Path` (with optional `QSelf`, such as `<f64>::exp` or `<SystemTime>::now`)
/// through active `use` aliases into full segments + line number.
///
/// Associated-item segments (`path.segments[qs.position..]`) are kept raw so local `use` aliases
/// (e.g. `use helper::exp;`) cannot corrupt `<f64>::exp` resolution.
pub fn resolve_qself_path(
    qself: Option<&syn::QSelf>,
    path: &syn::Path,
    aliases: &BTreeMap<String, Vec<String>>,
) -> (Vec<String>, usize) {
    let Some(qs) = qself else {
        return resolve_syn_path(path, aliases);
    };
    let line = path
        .segments
        .first()
        .map(|s| s.ident.span().start().line)
        .unwrap_or(0);
    let raw_tail: Vec<String> = path
        .segments
        .iter()
        .skip(qs.position)
        .map(|s| s.ident.to_string())
        .collect();
    if let syn::Type::Path(tp) = &*qs.ty {
        let (mut head, head_line) = resolve_syn_path(&tp.path, aliases);
        head.extend(raw_tail);
        return (head, if head_line > 0 { head_line } else { line });
    }
    (raw_tail, line)
}

/// Resolve a `syn::Path` through active `use` aliases into full segments + line number.
pub fn resolve_syn_path(
    path: &syn::Path,
    aliases: &BTreeMap<String, Vec<String>>,
) -> (Vec<String>, usize) {
    let raw: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    let line = path
        .segments
        .first()
        .map(|s| s.ident.span().start().line)
        .unwrap_or(0);
    if path.leading_colon.is_none()
        && let Some(first) = raw.first()
        && let Some(expanded) = aliases.get(first)
    {
        let mut full = expanded.clone();
        full.extend(raw.iter().skip(1).cloned());
        return (full, line);
    }
    (raw, line)
}
