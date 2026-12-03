//! `xtask check-claims`: L-6 (INV-QTY-05, BD-043.3) and INV-RET-01 (BD-046) AST signature lint.
//!
//! Single command serving both workspace-lint roster rows (P3R-R1 row 18, P3R-R2 row 19):
//! - **`L-6`** (BD-043 / BD-043.3): no public function in a K or E crate takes or returns a bare
//!   `f64`/`f32` for money or inventory (`INV-QTY-05`).
//! - **`INV-RET-01`** (BD-046): no public domain function in a K or E crate returns a bare
//!   `Quantity` outside `Claim<T>`, `ClaimRef`, or `Refusal`.
//!
//! Exits strictly per §69.7 with NO `FORL-REF` code printed:
//! - `0`: clean;
//! - `8`: one or more findings;
//! - `2`: malformed registry, Cargo manifest, or Rust source file;
//! - `5`: unreadable root, registry, or source file;
//! - `6`: ambiguous crate match (duplicate crate name in workspace or registry).

use crate::deps_lint::{self, Registry};
use crate::deps_source::attrs_mark_test;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};
use syn::{
    Expr, FnArg, GenericArgument, ImplItemFn, ItemFn, ItemImpl, ItemMod, ItemTrait, Lit, Pat,
    PathArguments, ReturnType, Signature, TraitItem, Type, TypeParamBound, Visibility,
};

pub const SCHEMA: &str = "forl.check_claims.v1";

/// One L-6 or INV-RET-01 finding.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub rule: String,
    pub krate: String,
    pub file: String,
    pub item: String,
    pub signature: String,
    pub detail: String,
}

impl Finding {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "finding",
            "rule": self.rule,
            "crate": self.krate,
            "file": self.file,
            "item": self.item,
            "signature": self.signature,
            "detail": self.detail,
        })
    }
}

/// Which rules to evaluate (`empty` = both `L-6` and `INV-RET-01`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    L6,
    InvRet01,
}

impl Rule {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "L-6" | "l-6" | "L6" | "l6" => Some(Self::L6),
            "INV-RET-01" | "inv-ret-01" => Some(Self::InvRet01),
            _ => None,
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::L6 => "L-6",
            Self::InvRet01 => "INV-RET-01",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CheckReport {
    pub crates_checked: Vec<String>,
    pub files_checked: usize,
    pub rules: Vec<String>,
    pub findings: Vec<Finding>,
}

/// Identifier tokens (underscore-delimited, case-insensitive) that denote money or inventory
/// quantities banned from bare `f64`/`f32` in public K/E signatures under INV-QTY-05 / L-6.
const MONEY_TOKENS: &[&str] = &[
    "money",
    "usd",
    "dollar",
    "dollars",
    "cent",
    "cents",
    "price",
    "cost",
    "revenue",
    "fee",
    "tariff",
    "pnl",
    "cash",
    "margin",
    "invoice",
    "settlement",
];

const INVENTORY_TOKENS: &[&str] = &[
    "inventory",
    "barrels",
    "barrel",
    "stock",
    "holdup",
    "ringal",
    "umol",
    "nmol",
];

fn has_money_or_inventory_token(ident: &str) -> Option<&'static str> {
    let low = ident.to_ascii_lowercase();
    for tok in low.split('_').filter(|t| !t.is_empty()) {
        if MONEY_TOKENS.contains(&tok) {
            return Some("money");
        }
        if INVENTORY_TOKENS.contains(&tok) {
            return Some("inventory");
        }
    }
    if low.contains("rin_gal")
        || low.contains("inventory_bbl")
        || low.contains("stock_bbl")
        || low.contains("tank_bbl")
        || low.contains("holdup_bbl")
    {
        return Some("inventory");
    }
    None
}

/// Types that legally wrap numeric quantities/money/inventory without being a bare float.
fn is_safe_l6_wrapper(ident: &str) -> bool {
    matches!(
        ident,
        "Money"
            | "UnitPrice"
            | "FxRate"
            | "Amount"
            | "ElementVec"
            | "StepDelta"
            | "Rational"
            | "RoundingEvent"
            | "RoundingRule"
            | "RinGal"
            | "Claim"
            | "ClaimRef"
            | "Quantity"
            | "StreamInventory"
            | "MaterialAmount"
    )
}

fn is_generic_value_param(ident: &str) -> bool {
    matches!(
        ident.to_ascii_lowercase().as_str(),
        "" | "v"
            | "x"
            | "n"
            | "val"
            | "value"
            | "amount"
            | "amt"
            | "qty"
            | "quantity"
            | "delta"
            | "raw"
    )
}

/// True if `ty` contains a bare `f64` or `f32` outside safe typed wrappers.
fn contains_bare_float(ty: &Type) -> bool {
    match ty {
        Type::Path(tp) => {
            let Some(last) = tp.path.segments.last() else {
                return false;
            };
            let name = last.ident.to_string();
            if name == "f64" || name == "f32" {
                return true;
            }
            if is_safe_l6_wrapper(&name) {
                return false;
            }
            path_args_match(&last.arguments, contains_bare_float)
        }
        Type::Reference(r) => contains_bare_float(&r.elem),
        Type::Slice(s) => contains_bare_float(&s.elem),
        Type::Array(a) => contains_bare_float(&a.elem),
        Type::Tuple(t) => t.elems.iter().any(contains_bare_float),
        Type::Group(g) => contains_bare_float(&g.elem),
        Type::Paren(p) => contains_bare_float(&p.elem),
        Type::ImplTrait(it) => bounds_match(&it.bounds, contains_bare_float),
        Type::TraitObject(to) => bounds_match(&to.bounds, contains_bare_float),
        _ => false,
    }
}

/// True if `ty` directly exposes a bare `Quantity` outside `Claim<...>`, `ClaimRef`, or `Refusal`.
fn contains_bare_quantity(ty: &Type) -> bool {
    match ty {
        Type::Path(tp) => {
            let Some(last) = tp.path.segments.last() else {
                return false;
            };
            let name = last.ident.to_string();
            if name == "Claim" || name == "ClaimRef" || name == "Refusal" {
                return false;
            }
            if name == "Quantity" {
                return true;
            }
            path_args_match(&last.arguments, contains_bare_quantity)
        }
        Type::Reference(r) => contains_bare_quantity(&r.elem),
        Type::Slice(s) => contains_bare_quantity(&s.elem),
        Type::Array(a) => contains_bare_quantity(&a.elem),
        Type::Tuple(t) => t.elems.iter().any(contains_bare_quantity),
        Type::Group(g) => contains_bare_quantity(&g.elem),
        Type::Paren(p) => contains_bare_quantity(&p.elem),
        Type::ImplTrait(it) => bounds_match(&it.bounds, contains_bare_quantity),
        Type::TraitObject(to) => bounds_match(&to.bounds, contains_bare_quantity),
        _ => false,
    }
}

fn path_args_match(args: &PathArguments, pred: fn(&Type) -> bool) -> bool {
    match args {
        PathArguments::AngleBracketed(ab) => ab.args.iter().any(|arg| match arg {
            GenericArgument::Type(t) => pred(t),
            GenericArgument::AssocType(a) => pred(&a.ty),
            _ => false,
        }),
        PathArguments::Parenthesized(p) => {
            p.inputs.iter().any(pred)
                || matches!(&p.output, ReturnType::Type(_, out_ty) if pred(out_ty))
        }
        PathArguments::None => false,
    }
}

fn bounds_match(
    bounds: &syn::punctuated::Punctuated<TypeParamBound, syn::token::Plus>,
    pred: fn(&Type) -> bool,
) -> bool {
    bounds.iter().any(|b| match b {
        TypeParamBound::Trait(tb) => tb
            .path
            .segments
            .iter()
            .any(|seg| path_args_match(&seg.arguments, pred)),
        _ => false,
    })
}

pub(crate) fn fmt_expr_compact(expr: &Expr) -> String {
    match expr {
        Expr::Lit(el) => match &el.lit {
            Lit::Int(i) => i.base10_digits().to_string(),
            Lit::Bool(b) => b.value.to_string(),
            Lit::Char(c) => format!("{:?}", c.value()),
            _ => "_".into(),
        },
        Expr::Path(ep) => ep
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"),
        Expr::Group(g) => fmt_expr_compact(&g.expr),
        Expr::Paren(p) => fmt_expr_compact(&p.expr),
        _ => "_".into(),
    }
}

pub(crate) fn fmt_type(ty: &Type) -> String {
    match ty {
        Type::Path(tp) => tp
            .path
            .segments
            .iter()
            .map(|seg| {
                let mut s = seg.ident.to_string();
                match &seg.arguments {
                    PathArguments::AngleBracketed(ab) => {
                        let args: Vec<String> = ab
                            .args
                            .iter()
                            .map(|a| match a {
                                GenericArgument::Type(t) => fmt_type(t),
                                GenericArgument::Lifetime(l) => format!("'{}", l.ident),
                                GenericArgument::Const(e) => fmt_expr_compact(e),
                                GenericArgument::AssocType(at) => {
                                    format!("{} = {}", at.ident, fmt_type(&at.ty))
                                }
                                _ => "_".into(),
                            })
                            .collect();
                        s.push('<');
                        s.push_str(&args.join(", "));
                        s.push('>');
                    }
                    PathArguments::Parenthesized(p) => {
                        let ins: Vec<String> = p.inputs.iter().map(fmt_type).collect();
                        s.push('(');
                        s.push_str(&ins.join(", "));
                        s.push(')');
                        if let ReturnType::Type(_, out_ty) = &p.output {
                            s.push_str(" -> ");
                            s.push_str(&fmt_type(out_ty));
                        }
                    }
                    PathArguments::None => {}
                }
                s
            })
            .collect::<Vec<_>>()
            .join("::"),
        Type::Reference(r) => {
            let mut s = String::from("&");
            if let Some(lt) = &r.lifetime {
                s.push('\'');
                s.push_str(&lt.ident.to_string());
                s.push(' ');
            }
            if r.mutability.is_some() {
                s.push_str("mut ");
            }
            s.push_str(&fmt_type(&r.elem));
            s
        }
        Type::Slice(s) => format!("[{}]", fmt_type(&s.elem)),
        Type::Array(a) => format!("[{}; {}]", fmt_type(&a.elem), fmt_expr_compact(&a.len)),
        Type::Tuple(t) => {
            let elems: Vec<String> = t.elems.iter().map(fmt_type).collect();
            format!("({})", elems.join(", "))
        }
        Type::Group(g) => fmt_type(&g.elem),
        Type::Paren(p) => format!("({})", fmt_type(&p.elem)),
        Type::Never(_) => "!".into(),
        Type::ImplTrait(_) => "impl _".into(),
        Type::TraitObject(_) => "dyn _".into(),
        _ => "_".into(),
    }
}

fn fmt_sig(sig: &Signature) -> String {
    let inputs: Vec<String> = sig
        .inputs
        .iter()
        .map(|arg| match arg {
            FnArg::Receiver(r) => match (&r.reference, &r.mutability) {
                (Some(_), Some(_)) => "&mut self".into(),
                (Some(_), None) => "&self".into(),
                (None, Some(_)) => "mut self".into(),
                (None, None) => "self".into(),
            },
            FnArg::Typed(pt) => {
                let p = pat_name(&pt.pat).unwrap_or_else(|| "_".into());
                format!("{p}: {}", fmt_type(&pt.ty))
            }
        })
        .collect();
    let ret = match &sig.output {
        ReturnType::Default => String::new(),
        ReturnType::Type(_, ty) => format!(" -> {}", fmt_type(ty)),
    };
    format!("fn {}({}){ret}", sig.ident, inputs.join(", "))
}

fn pat_name(pat: &Pat) -> Option<String> {
    match pat {
        Pat::Ident(id) => Some(id.ident.to_string()),
        Pat::Type(pt) => pat_name(&pt.pat),
        Pat::Reference(pr) => pat_name(&pr.pat),
        _ => None,
    }
}

struct FileScanner<'a> {
    krate: &'a str,
    rel_file: &'a str,
    rules: &'a BTreeSet<Rule>,
    impl_type: Option<String>,
    findings: Vec<Finding>,
}

impl FileScanner<'_> {
    fn check_pub_fn(&mut self, sig: &Signature) {
        let fn_name = sig.ident.to_string();
        let item = match &self.impl_type {
            Some(ty) => format!("{ty}::{fn_name}"),
            None => fn_name.clone(),
        };
        let sig_str = fmt_sig(sig);

        if self.rules.contains(&Rule::L6) {
            let fn_kind = has_money_or_inventory_token(&fn_name);
            for input in &sig.inputs {
                let FnArg::Typed(pt) = input else {
                    continue;
                };
                if !contains_bare_float(&pt.ty) {
                    continue;
                }
                let p_name = pat_name(&pt.pat).unwrap_or_default();
                let kind = has_money_or_inventory_token(&p_name).or_else(|| {
                    if is_generic_value_param(&p_name) {
                        fn_kind
                    } else {
                        None
                    }
                });
                if let Some(kind) = kind {
                    self.findings.push(Finding {
                        rule: Rule::L6.id().to_string(),
                        krate: self.krate.to_string(),
                        file: self.rel_file.to_string(),
                        item: item.clone(),
                        signature: sig_str.clone(),
                        detail: format!(
                            "public K/E parameter `{p_name}` uses bare float for {kind} (INV-QTY-05)"
                        ),
                    });
                }
            }
            if let ReturnType::Type(_, ret_ty) = &sig.output
                && contains_bare_float(ret_ty)
                && let Some(kind) = fn_kind
            {
                self.findings.push(Finding {
                    rule: Rule::L6.id().to_string(),
                    krate: self.krate.to_string(),
                    file: self.rel_file.to_string(),
                    item: item.clone(),
                    signature: sig_str.clone(),
                    detail: format!(
                        "public K/E function `{item}` returns bare float for {kind} (INV-QTY-05)"
                    ),
                });
            }
        }

        if self.rules.contains(&Rule::InvRet01)
            && let ReturnType::Type(_, ret_ty) = &sig.output
            && contains_bare_quantity(ret_ty)
        {
            self.findings.push(Finding {
                rule: Rule::InvRet01.id().to_string(),
                krate: self.krate.to_string(),
                file: self.rel_file.to_string(),
                item,
                signature: sig_str,
                detail: "public domain function returns bare Quantity instead of Claim<T>, ClaimRef, or Refusal (INV-RET-01)".to_string(),
            });
        }
    }
}

impl<'ast> Visit<'ast> for FileScanner<'_> {
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        visit::visit_item_mod(self, node);
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        if matches!(node.vis, Visibility::Public(_)) {
            self.check_pub_fn(&node.sig);
        }
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        // Skip trait impls (e.g. std::fmt::Display, Clone); check inherent public APIs.
        if node.trait_.is_some() {
            return;
        }
        let prev = self.impl_type.replace(fmt_type(&node.self_ty));
        for item in &node.items {
            if let syn::ImplItem::Fn(m) = item {
                self.visit_impl_item_fn(m);
            }
        }
        self.impl_type = prev;
    }

    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        if !matches!(node.vis, Visibility::Public(_)) {
            return;
        }
        let prev = self.impl_type.replace(node.ident.to_string());
        for item in &node.items {
            if let TraitItem::Fn(m) = item
                && !attrs_mark_test(&m.attrs)
            {
                self.check_pub_fn(&m.sig);
            }
        }
        self.impl_type = prev;
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        if attrs_mark_test(&node.attrs) {
            return;
        }
        if matches!(node.vis, Visibility::Public(_)) {
            self.check_pub_fn(&node.sig);
        }
    }
}

/// Strictly walk `dir` collecting all `.rs` files, returning exit 5 if any directory cannot be read.
pub(crate) fn collect_rust_files_strict(dir: &Path) -> Result<Vec<PathBuf>, (i32, String)> {
    let mut stack = vec![dir.to_path_buf()];
    let mut out = Vec::new();
    while let Some(d) = stack.pop() {
        let rd =
            std::fs::read_dir(&d).map_err(|e| (5, format!("unreadable {}: {e}", d.display())))?;
        for entry in rd {
            let entry =
                entry.map_err(|e| (5, format!("unreadable entry in {}: {e}", d.display())))?;
            let p = entry.path();
            let ft = entry
                .file_type()
                .map_err(|e| (5, format!("unreadable {}: {e}", p.display())))?;
            if ft.is_dir() {
                stack.push(p);
            } else if ft.is_file() && p.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(p);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Discover crate manifests under `<root>/crates/*/Cargo.toml`.
/// Returns `(package_name, crate_dir)` entries, refusing exit 6 on duplicate package names.
pub(crate) fn discover_crates(
    root: &Path,
) -> Result<BTreeMap<String, Vec<PathBuf>>, (i32, String)> {
    let crates_dir = root.join("crates");
    let rd = std::fs::read_dir(&crates_dir)
        .map_err(|e| (5, format!("unreadable {}: {e}", crates_dir.display())))?;
    let mut dirs = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| (5, format!("read {}: {e}", crates_dir.display())))?;
        let p = entry.path();
        if p.is_dir() && p.join("Cargo.toml").is_file() {
            dirs.push(p);
        }
    }
    dirs.sort();
    let mut out: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for dir in dirs {
        let manifest_path = dir.join("Cargo.toml");
        let text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| (5, format!("unreadable {}: {e}", manifest_path.display())))?;
        let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| {
            (
                2,
                format!("malformed {}: {}", manifest_path.display(), e.message()),
            )
        })?;
        let name = doc
            .get("package")
            .and_then(toml::Value::as_table)
            .and_then(|p| p.get("name"))
            .and_then(toml::Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                (
                    2,
                    format!(
                        "malformed {}: missing [package].name",
                        manifest_path.display()
                    ),
                )
            })?;
        out.entry(name.to_string()).or_default().push(dir);
    }
    Ok(out)
}

/// Scan a single Rust source text for `rules` (usable directly in unit tests).
pub fn scan_source(
    krate: &str,
    rel_file: &str,
    source: &str,
    rules: &BTreeSet<Rule>,
) -> Result<Vec<Finding>, (i32, String)> {
    let file = syn::parse_file(source)
        .map_err(|e| (2, format!("malformed Rust source {rel_file}: {e}")))?;
    let mut scanner = FileScanner {
        krate,
        rel_file,
        rules,
        impl_type: None,
        findings: Vec::new(),
    };
    scanner.visit_file(&file);
    scanner.findings.sort();
    Ok(scanner.findings)
}

/// Run `xtask check-claims` over `root` using `registry_path`.
pub fn check_workspace(
    root: &Path,
    registry_path: &Path,
    only_rules: &[Rule],
    filter_crate: Option<&str>,
) -> Result<CheckReport, (i32, String)> {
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

    let discovered = discover_crates(root)?;
    let rules: BTreeSet<Rule> = if only_rules.is_empty() {
        BTreeSet::from([Rule::L6, Rule::InvRet01])
    } else {
        only_rules.iter().copied().collect()
    };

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
    let mut files_checked = 0usize;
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
        if row.layer != "K" && row.layer != "E" {
            continue;
        }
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
            files_checked += 1;
            let mut hits = scan_source(name, &rel, &text, &rules)?;
            findings.append(&mut hits);
        }
    }

    findings.sort();
    Ok(CheckReport {
        crates_checked,
        files_checked,
        rules: rules.iter().map(|r| r.id().to_string()).collect(),
        findings,
    })
}
