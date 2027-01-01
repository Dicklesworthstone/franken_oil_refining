//! The source halves of L-2 and L-4 (plan §60.5; beads BD-023 and BD-043.1), read with a `syn` pass over each file.
//!
//! - **(b) No IO in S0.** Uses of `std::fs`, `std::net`, `std::process`, `std::os::*::fs`,
//!   `std::io::{stdin, stdout, stderr}` and `std::env::{var, var_os, vars, args}`.
//!   - Paths are resolved through the file's `use` aliases first, so `use std::fs as f; f::read(..)` is caught.
//!   - Paths inside macro bodies are read from the macro's tokens.
//!   - A glob import that could bring a denied path in (`use std::io::*`) counts too.
//!   - In non-test code the printing macros (`print!`, `println!`, `eprint!`, `eprintln!`, `dbg!`) also count. They
//!     write to stdout or stderr; this is the stricter reading of "S0 performs no IO".
//!   - In test code (`#[cfg(test)]` items, `#[test]` functions, `tests/` and `benches/` files) only file, network and
//!     process paths count. Fixtures there may be embedded with `include_bytes!` or `include_str!`, never opened (FE-02).
//! - **(c) Durable formats in S0.** Declarations of the `Digest32` type, or of a trait whose name matches a codec-trait
//!   pattern of `registries/crates.toml` `[formats]`. The caller decides which crate is the home.
//! - **The paths of L-4.** Every name in each path, `use` and `extern crate`, so that a re-export is seen too. The caller
//!   holds them against the crates that only one importer may name.
//! - **Implemented traits.** The caller knows which of them one crate alone may implement (FE-35).
//! - **Advisory (guidance, not a plan requirement).** §62.3 domain tags (`forl.<name>.v<N>`) declared as `const` or
//!   `static` string values.

use crate::deps_lint::Formats;
use proc_macro2::{TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};
use syn::ext::IdentExt;
use syn::visit::Visit;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct IoHit {
    pub line: usize,
    pub path: String,
    pub in_test: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Decl {
    pub line: usize,
    /// `codec trait`, `digest type` or `domain tag`.
    pub kind: String,
    pub item: String,
}

#[derive(Debug, Default)]
pub struct Scan {
    pub io: Vec<IoHit>,
    pub formats: Vec<Decl>,
    pub domain_tags: Vec<Decl>,
    /// Each name of each path, as written and with `use` aliases resolved, and its line.
    pub names: BTreeSet<(String, usize)>,
    /// The traits that code outside the tests implements, by their own names, and the line.
    pub impls: Vec<(String, usize)>,
}

/// Denied path prefixes, as segment lists. `*` matches any one segment. The flag is `true` when the path is denied in
/// test code too (file, network and process access).
const DENIED: &[(&[&str], bool)] = &[
    (&["std", "fs"], true),
    (&["std", "net"], true),
    (&["std", "process"], true),
    (&["std", "os", "*", "fs"], true),
    (&["std", "io", "stdin"], false),
    (&["std", "io", "stdout"], false),
    (&["std", "io", "stderr"], false),
    (&["std", "env", "var"], false),
    (&["std", "env", "var_os"], false),
    (&["std", "env", "vars"], false),
    (&["std", "env", "vars_os"], false),
    (&["std", "env", "args"], false),
    (&["std", "env", "args_os"], false),
];

const PRINT_MACROS: &[&str] = &["print", "println", "eprint", "eprintln", "dbg"];

fn seg_match(pat: &str, seg: &str) -> bool {
    pat == "*" || pat == seg
}

/// Is `path` (resolved segments) denied? Returns the denied prefix when it is.
fn denied(path: &[String], in_test: bool) -> Option<String> {
    for (pat, test_too) in DENIED {
        if in_test && !test_too {
            continue;
        }
        if path.len() >= pat.len() && pat.iter().zip(path).all(|(p, s)| seg_match(p, s)) {
            return Some(path[..pat.len()].join("::"));
        }
    }
    None
}

/// Could a glob import of `prefix::*` bring a denied path in?
fn glob_denied(prefix: &[String], in_test: bool) -> Option<String> {
    for (pat, test_too) in DENIED {
        if in_test && !test_too {
            continue;
        }
        // the glob sits at or above a denied path, or inside one
        let n = prefix.len().min(pat.len());
        if pat[..n]
            .iter()
            .zip(&prefix[..n])
            .all(|(p, s)| seg_match(p, s))
        {
            return Some(format!("{}::*", prefix.join("::")));
        }
    }
    None
}

fn glob_match(pattern: &str, name: &str) -> bool {
    if let Some(rest) = pattern.strip_prefix('*') {
        name.ends_with(rest) && name.len() > rest.len()
    } else if let Some(rest) = pattern.strip_suffix('*') {
        name.starts_with(rest) && name.len() > rest.len()
    } else {
        pattern == name
    }
}

fn is_domain_tag(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("forl.") else {
        return false;
    };
    let Some((name, ver)) = rest.rsplit_once(".v") else {
        return false;
    };
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
        && !ver.is_empty()
        && ver.chars().all(|c| c.is_ascii_digit())
}

/// A `#[test]`, or a `#[cfg(..)]` that names `test` outside `not(..)`.
pub(crate) fn attrs_mark_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        let p = a.path();
        if p.is_ident("test") {
            return true;
        }
        if p.is_ident("cfg")
            && let syn::Meta::List(l) = &a.meta
        {
            let t: String = l
                .tokens
                .to_string()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            return !t.contains("not(")
                && (t == "test" || t.split([',', '(', ')']).any(|x| x == "test"));
        }
        false
    })
}

/// Collect `use` aliases: the last identifier a use tree binds → its full path.
fn collect_uses(
    tree: &syn::UseTree,
    prefix: &mut Vec<String>,
    out: &mut Vec<(Vec<String>, Option<String>, usize)>,
) {
    match tree {
        syn::UseTree::Path(p) => {
            prefix.push(p.ident.unraw().to_string());
            collect_uses(&p.tree, prefix, out);
            prefix.pop();
        }
        syn::UseTree::Name(n) => {
            let mut full = prefix.clone();
            if n.ident != "self" {
                full.push(n.ident.unraw().to_string());
            }
            let bind = full.last().cloned();
            out.push((full, bind, n.ident.span().start().line));
        }
        syn::UseTree::Rename(r) => {
            let mut full = prefix.clone();
            if r.ident != "self" {
                full.push(r.ident.unraw().to_string());
            }
            out.push((
                full,
                Some(r.rename.unraw().to_string()),
                r.ident.span().start().line,
            ));
        }
        syn::UseTree::Glob(g) => {
            let mut full = prefix.clone();
            full.push("*".to_string());
            out.push((full, None, g.star_token.span.start().line));
        }
        syn::UseTree::Group(g) => {
            for t in &g.items {
                collect_uses(t, prefix, out);
            }
        }
    }
}

fn segments(path: &syn::Path) -> Vec<String> {
    let name = |s: &syn::PathSegment| s.ident.unraw().to_string();
    path.segments.iter().map(name).collect()
}

struct Visitor<'a> {
    aliases: BTreeMap<String, Vec<String>>,
    test_depth: usize,
    file_is_test: bool,
    formats: &'a Formats,
    out: Scan,
}

impl Visitor<'_> {
    fn in_test(&self) -> bool {
        self.file_is_test || self.test_depth > 0
    }

    fn resolve(&self, segs: &[String]) -> Vec<String> {
        let mut segs = segs.to_vec();
        // `::std::fs` and `std::fs` are the same path; `crate::`/`self::`/`super::` stay local
        if let Some(full) = segs.first().and_then(|s| self.aliases.get(s)) {
            let mut r = full.clone();
            r.extend(segs.drain(1..));
            return r;
        }
        segs
    }

    fn check_path(&mut self, segs: &[String], line: usize) {
        let resolved = self.resolve(segs);
        if resolved.len() > 1 {
            let names = segs.iter().chain(&resolved).cloned();
            self.out.names.extend(names.map(|name| (name, line)));
        }
        if let Some(p) = denied(&resolved, self.in_test()) {
            self.out.io.push(IoHit {
                line,
                path: p,
                in_test: self.in_test(),
            });
        }
    }

    /// Walk a macro body's tokens for `a::b::c` paths.
    fn scan_tokens(&mut self, ts: TokenStream) {
        let toks: Vec<TokenTree> = ts.into_iter().collect();
        let mut i = 0;
        while i < toks.len() {
            match &toks[i] {
                TokenTree::Group(g) => {
                    self.scan_tokens(g.stream());
                    i += 1;
                }
                TokenTree::Ident(id) => {
                    let line = id.span().start().line;
                    let mut segs = vec![id.unraw().to_string()];
                    let mut j = i + 1;
                    loop {
                        let colons = matches!((toks.get(j), toks.get(j + 1)),
                            (Some(TokenTree::Punct(a)), Some(TokenTree::Punct(b))) if a.as_char() == ':' && b.as_char() == ':');
                        if !colons {
                            break;
                        }
                        match toks.get(j + 2) {
                            Some(TokenTree::Ident(n)) => {
                                segs.push(n.unraw().to_string());
                                j += 3;
                            }
                            _ => break,
                        }
                    }
                    // a single identifier that is an alias of a denied path counts too (`f(..)` after `use std::fs::read as f`)
                    self.check_path(&segs, line);
                    i = j.max(i + 1);
                }
                _ => i += 1,
            }
        }
    }
}

impl<'ast> Visit<'ast> for Visitor<'_> {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        let t = attrs_mark_test(&m.attrs);
        self.test_depth += usize::from(t);
        syn::visit::visit_item_mod(self, m);
        self.test_depth -= usize::from(t);
    }

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        let t = attrs_mark_test(&f.attrs);
        self.test_depth += usize::from(t);
        syn::visit::visit_item_fn(self, f);
        self.test_depth -= usize::from(t);
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        let t = attrs_mark_test(&i.attrs);
        self.test_depth += usize::from(t);
        if let (false, Some((_, path, _))) = (self.in_test(), &i.trait_) {
            let line = i.impl_token.span.start().line;
            let name = self.resolve(&segments(path)).pop();
            self.out.impls.extend(name.map(|name| (name, line)));
        }
        syn::visit::visit_item_impl(self, i);
        self.test_depth -= usize::from(t);
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        let t = attrs_mark_test(&f.attrs);
        self.test_depth += usize::from(t);
        syn::visit::visit_impl_item_fn(self, f);
        self.test_depth -= usize::from(t);
    }

    fn visit_item_use(&mut self, u: &'ast syn::ItemUse) {
        let mut found = Vec::new();
        let mut prefix = Vec::new();
        collect_uses(&u.tree, &mut prefix, &mut found);
        let in_test = self.in_test() || attrs_mark_test(&u.attrs);
        for (full, _, line) in &found {
            let names = full.iter().map(|name| (name.clone(), *line));
            self.out.names.extend(names);
            if full.last().is_some_and(|s| s == "*") {
                let base = self.resolve(&full[..full.len() - 1]);
                if let Some(p) = glob_denied(&base, in_test) {
                    self.out.io.push(IoHit {
                        line: *line,
                        path: p,
                        in_test,
                    });
                }
            } else {
                let resolved = self.resolve(full);
                if let Some(p) = denied(&resolved, in_test) {
                    self.out.io.push(IoHit {
                        line: *line,
                        path: p,
                        in_test,
                    });
                }
            }
        }
    }

    fn visit_item_extern_crate(&mut self, e: &'ast syn::ItemExternCrate) {
        let line = e.ident.span().start().line;
        self.out.names.insert((e.ident.unraw().to_string(), line));
    }

    fn visit_meta_list(&mut self, m: &'ast syn::MetaList) {
        self.scan_tokens(m.tokens.clone());
        syn::visit::visit_meta_list(self, m);
    }

    fn visit_path(&mut self, p: &'ast syn::Path) {
        if let Some(first) = p.segments.first() {
            self.check_path(&segments(p), first.ident.span().start().line);
        }
        syn::visit::visit_path(self, p);
    }

    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        let name = m
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        let line = m
            .path
            .segments
            .first()
            .map(|s| s.ident.span().start().line)
            .unwrap_or(0);
        if !self.in_test() && PRINT_MACROS.contains(&name.as_str()) {
            self.out.io.push(IoHit {
                line,
                path: format!("{name}!"),
                in_test: false,
            });
        }
        self.scan_tokens(m.tokens.clone());
        syn::visit::visit_macro(self, m);
    }

    fn visit_item_struct(&mut self, s: &'ast syn::ItemStruct) {
        if s.ident == self.formats.digest_type {
            self.push_decl("digest type", &s.ident);
        }
        syn::visit::visit_item_struct(self, s);
    }

    fn visit_item_enum(&mut self, e: &'ast syn::ItemEnum) {
        if e.ident == self.formats.digest_type {
            self.push_decl("digest type", &e.ident);
        }
        syn::visit::visit_item_enum(self, e);
    }

    fn visit_item_union(&mut self, u: &'ast syn::ItemUnion) {
        if u.ident == self.formats.digest_type {
            self.push_decl("digest type", &u.ident);
        }
        syn::visit::visit_item_union(self, u);
    }

    fn visit_item_type(&mut self, t: &'ast syn::ItemType) {
        if t.ident == self.formats.digest_type {
            self.push_decl("digest type", &t.ident);
        }
        syn::visit::visit_item_type(self, t);
    }

    fn visit_item_trait(&mut self, t: &'ast syn::ItemTrait) {
        let n = t.ident.to_string();
        if self
            .formats
            .codec_trait_patterns
            .iter()
            .any(|p| glob_match(p, &n))
        {
            self.push_decl("codec trait", &t.ident);
        }
        syn::visit::visit_item_trait(self, t);
    }

    fn visit_item_const(&mut self, c: &'ast syn::ItemConst) {
        self.domain_tag(&c.expr);
        syn::visit::visit_item_const(self, c);
    }

    fn visit_item_static(&mut self, s: &'ast syn::ItemStatic) {
        self.domain_tag(&s.expr);
        syn::visit::visit_item_static(self, s);
    }
}

impl Visitor<'_> {
    fn push_decl(&mut self, kind: &str, ident: &syn::Ident) {
        self.out.formats.push(Decl {
            line: ident.span().start().line,
            kind: kind.to_string(),
            item: ident.to_string(),
        });
    }

    fn domain_tag(&mut self, e: &syn::Expr) {
        if let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(s),
            ..
        }) = e
            && is_domain_tag(&s.value())
        {
            self.out.domain_tags.push(Decl {
                line: s.span().start().line,
                kind: "domain tag".into(),
                item: s.value(),
            });
        }
    }
}

/// Scan one source file. `file_is_test` is true for files under `tests/` or `benches/`.
pub fn scan(text: &str, file_is_test: bool, formats: &Formats) -> Result<Scan, String> {
    let file = syn::parse_file(text).map_err(|e| e.to_string())?;
    // pass 1: aliases bound by every `use` in the file (a superset of any one scope: the stricter reading)
    let mut aliases = BTreeMap::new();
    for item in &file.items {
        collect_item_aliases(item, &mut aliases);
    }
    let mut v = Visitor {
        aliases,
        test_depth: 0,
        file_is_test,
        formats,
        out: Scan::default(),
    };
    if attrs_mark_test(&file.attrs) {
        v.test_depth = 1;
    }
    v.visit_file(&file);
    v.out.io.sort();
    v.out.io.dedup();
    v.out.formats.sort();
    v.out.domain_tags.sort();
    Ok(v.out)
}

fn collect_item_aliases(item: &syn::Item, aliases: &mut BTreeMap<String, Vec<String>>) {
    match item {
        syn::Item::Use(u) => {
            let mut found = Vec::new();
            collect_uses(&u.tree, &mut Vec::new(), &mut found);
            for (full, bind, _) in found {
                if let Some(b) = bind
                    && b != "_"
                    && full.len() > 1
                {
                    aliases.insert(b, full);
                }
            }
        }
        syn::Item::Mod(m) => {
            if let Some((_, items)) = &m.content {
                for i in items {
                    collect_item_aliases(i, aliases);
                }
            }
        }
        syn::Item::Fn(f) => {
            for s in &f.block.stmts {
                if let syn::Stmt::Item(i) = s {
                    collect_item_aliases(i, aliases);
                }
            }
        }
        _ => {}
    }
}
