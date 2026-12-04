//! The INV-OWN-07 refusal lint (plan §60.9; BD-031): `xtask lint refusals`.
//!
//! §60.9's lint line: "every code used in a crate exists here (INV-OWN-07); alias and retired codes are never
//! reissued". The roster row names the registry and the generated catalogue, so the lint checks four things:
//! - **Catalogue freshness.** The header of `crates/forl-types/src/refusal_catalogue_generated.rs` records the sha256
//!   of `registries/refusals.toml` and `registries/aliases.toml`. A mismatch means a registry edit was not
//!   regenerated.
//! - **Registration.** Every code a crate uses has a row. A tombstoned code, or a code spelled by an alias
//!   (`FORL-REF-604`, `708`, `811`), is never reissued.
//! - **Subcases.** A subcase a crate names belongs to its code.
//! - **Registry rules.** No row or subcase `fix` prescribes a clamp, and every exit follows its family rule (the
//!   family default, or the row's for a subcase) unless it lists an `exit_exception`. These are the catalogue
//!   generator's rules, re-checked on the parsed rows; a stale catalogue is itself a finding.
//! - **Raisers.** BD-031's binding reading of the sketch (P1 ruling S1 G02-10 with erratum S1 E7) gives
//!   `raised_by` as "every crate that constructs the code", and item (3) says that "INV-OWN-07 fails a raise of a
//!   code or subcase from any crate outside its applicable `raised_by` set". A raise site is:
//!   - a `Refusal::new` call, which also names its own crate; `forl_types::Refusal::new` refuses any other raiser
//!     at run time;
//!   - a code-table arm, whose raiser is the one stated by the impl's `raised_by()` arm or `RAISED_BY` constant.
//!     When the table states none, the raiser is the enclosing crate, unless a `Refusal::new(self.code(), ..)` in
//!     the same file states the raiser for the table.
//!
//!   An xtask raiser may name a `command` (§60.9's "xtask (`check-licence`, BD-092)"). It then admits sites only
//!   in that command's module (`src/check_licence.rs` or `src/check_licence/`), so the code raised from any other
//!   xtask command fails (BD-031's planted 508).
//!
//! The lint reads sites with `syn` from each crate's `src/` (`crates/*` and `xtask`). It skips `#[cfg(test)]` and
//! `#[test]` items and out-of-line test modules, and it excludes the generated catalogue. There are three kinds of
//! site:
//! - `Refusal::new(code, subcase, raised_by, what)` calls.
//! - **Code tables**: an impl's `refusal_code()` or `code()` returning `u16` or `Option<u16>`, or its
//!   `const CODE: u16`. The lint pairs each table arm by pattern with the same impl's `subcase()` and `raised_by()`,
//!   or with `const SUBCASE` and `const RAISED_BY` (or `RAISER`).
//! - String literals that name `FORL-REF-NNN`, including those inside macros such as `write!`.
//!
//! Three cases are checked elsewhere or noted, not failed:
//! - An arm that delegates (`error.refusal_code()`) is checked where the delegate is defined.
//! - A `RAISED_BY` constant that names another crate is a note (`relay_raiser_not_enclosing_crate`). A relay table
//!   may attribute an origin crate, but a constant declares the type's own raiser.
//! - A site the lint cannot resolve statically (a computed code, or an arm it cannot pair) is a note.
//!
//! Exits (§69.7): 0 clean; 8 on a finding; 2 on an unparseable registry, manifest, catalogue header or source file;
//! 5 on an unreadable one.

use crate::deps_source::attrs_mark_test;
use crate::unsafe_lint::rust_files;
use forl_registry::RegistrySchema;
use forl_registry::schemas::{Aliases, Fix, Refusals};
use proc_macro2::{TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};
use syn::{Expr, ImplItem, ImplItemFn, Pat};

/// The registry, aliases and generated catalogue, relative to the root.
pub const REFUSALS: &str = "registries/refusals.toml";
pub const ALIASES: &str = "registries/aliases.toml";
pub const CATALOGUE: &str = "crates/forl-types/src/refusal_catalogue_generated.rs";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub krate: String,
    pub file: String,
    pub line: usize,
    pub rule: &'static str,
    pub detail: String,
}

#[derive(Debug, Default)]
pub struct Report {
    pub crates: Vec<String>,
    pub files: usize,
    pub sites: usize,
    /// The catalogue file and whether its recorded digests match the registry files.
    pub catalogue: Option<(String, bool)>,
    pub findings: Vec<Finding>,
    pub notes: Vec<Finding>,
    pub unparseable: Vec<Finding>,
    pub unreadable: Vec<Finding>,
}

impl Report {
    pub fn exit_code(&self) -> i32 {
        if !self.unreadable.is_empty() {
            5
        } else if !self.unparseable.is_empty() {
            2
        } else if !self.findings.is_empty() {
            8
        } else {
            0
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        let f = |v: &Vec<Finding>| {
            v.iter()
                .map(|x| {
                    serde_json::json!({"crate": x.krate, "file": x.file, "line": x.line, "rule": x.rule,
                                       "detail": x.detail})
                })
                .collect::<Vec<_>>()
        };
        let mut note_counts: BTreeMap<&str, usize> = BTreeMap::new();
        for n in &self.notes {
            *note_counts.entry(n.rule).or_default() += 1;
        }
        serde_json::json!({
            "lint": "refusals (INV-OWN-07)", "crates": self.crates, "files": self.files, "sites": self.sites,
            "catalogue": self.catalogue.as_ref().map(|(file, fresh)| serde_json::json!({"file": file, "fresh": fresh})),
            "findings": f(&self.findings), "notes": f(&self.notes), "note_counts": note_counts,
            "unparseable": f(&self.unparseable), "unreadable": f(&self.unreadable), "exit": self.exit_code(),
        })
    }
}

/// Where the lint reads from. [`Options::at`] gives the defaults under a root.
#[derive(Debug, Clone)]
pub struct Options {
    pub root: PathBuf,
    pub refusals: PathBuf,
    pub aliases: PathBuf,
    pub catalogue: PathBuf,
}

impl Options {
    pub fn at(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            refusals: root.join(REFUSALS),
            aliases: root.join(ALIASES),
            catalogue: root.join(CATALOGUE),
        }
    }
}

/// The registry as the lint needs it: each row's raisers and subcases, and the codes that are never reissued.
#[derive(Debug, Default)]
pub struct Registry {
    rows: BTreeMap<u16, Row>,
    retired: BTreeMap<u16, String>,
    alias_sources: BTreeSet<String>,
}

/// A registered raiser: the crate and, for an xtask raiser narrowed to one command, that command.
type Scope = (String, Option<String>);

#[derive(Debug)]
struct Row {
    raisers: Vec<Scope>,
    /// Subcase key → its own raisers (empty: the row's raisers apply, as in `forl_types::Refusal::new`).
    subcases: BTreeMap<String, Vec<Scope>>,
}

fn scopes(raisers: &[forl_registry::schemas::Raiser]) -> Vec<Scope> {
    raisers
        .iter()
        .map(|x| (x.krate.clone(), x.command.clone()))
        .collect()
}

fn show(scope: &Scope) -> String {
    match scope {
        (k, Some(c)) => format!("{k} ({c})"),
        (k, None) => k.clone(),
    }
}

/// The xtask command a file of the xtask crate belongs to: its top module under `src/`, with `-` for `_`
/// (`xtask/src/check_licence.rs` and `xtask/src/check_licence/walk.rs` are `check-licence`).
fn xtask_command(file: &str) -> Option<String> {
    let rest = file.strip_prefix("xtask/src/")?;
    let top = rest.split('/').next()?;
    Some(top.trim_end_matches(".rs").replace('_', "-"))
}

impl Registry {
    /// Parse both registry files with forl-registry's schemas.
    pub fn parse(refusals: &[u8], aliases: &[u8]) -> Result<Self, String> {
        let r = Refusals::parse(refusals).map_err(|e| e.to_string())?;
        let a = Aliases::parse(aliases).map_err(|e| e.to_string())?;
        let mut reg = Self::default();
        for (code, row) in &r.rows {
            reg.rows.insert(
                *code,
                Row {
                    raisers: scopes(&row.raised_by),
                    subcases: BTreeMap::new(),
                },
            );
        }
        for ((code, key), sub) in &r.subcases {
            if let Some(row) = reg.rows.get_mut(code) {
                row.subcases.insert(key.clone(), scopes(&sub.raised_by));
            }
        }
        for (code, t) in &a.tombstones {
            reg.retired
                .insert(*code, format!("{:?} tombstone: {}", t.status, t.reason));
        }
        for (source, alias) in &a.aliases {
            reg.alias_sources.insert(source.clone());
            if let Some(code) = canonical_code(source) {
                reg.retired.entry(code).or_insert_with(|| {
                    format!("{source} is a never-reissued alias of {}", alias.target)
                });
            }
        }
        Ok(reg)
    }

    fn row(&self, code: u16) -> Result<&Row, (&'static str, String)> {
        if let Some(why) = self.retired.get(&code) {
            return Err(("reissued_code", format!("{code} is never reissued ({why})")));
        }
        self.rows.get(&code).ok_or_else(|| {
            (
                "unregistered_code",
                format!("{code} has no row in registries/refusals.toml"),
            )
        })
    }

    fn subcase(&self, code: u16, key: &str) -> Result<(), String> {
        let row = self
            .rows
            .get(&code)
            .ok_or_else(|| format!("{code} has no row"))?;
        if row.subcases.contains_key(key) {
            Ok(())
        } else {
            let known: Vec<&str> = row.subcases.keys().map(String::as_str).collect();
            Err(format!(
                "subcase {key:?} is not registered under {code} (its subcases: {known:?})"
            ))
        }
    }

    /// The raisers registered for `code` and `subcase`: the subcase's own list when it has one, else the row's.
    fn raisers(&self, code: u16, subcase: Option<&str>) -> Vec<Scope> {
        let Some(row) = self.rows.get(&code) else {
            return Vec::new();
        };
        subcase
            .and_then(|k| row.subcases.get(k))
            .filter(|r| !r.is_empty())
            .unwrap_or(&row.raisers)
            .clone()
    }
}

/// `FORL-REF-NNN` exactly → NNN.
fn canonical_code(s: &str) -> Option<u16> {
    let d = s.strip_prefix("FORL-REF-")?;
    if d.len() == 3 && d.bytes().all(|b| b.is_ascii_digit()) {
        d.parse().ok()
    } else {
        None
    }
}

/// Every `FORL-REF-NNN` in a string: exactly three digits after the prefix, not followed by a fourth.
fn forl_refs(s: &str) -> Vec<u16> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find("FORL-REF-") {
        let after = &rest[i + "FORL-REF-".len()..];
        let n = after.bytes().take_while(u8::is_ascii_digit).count();
        if n == 3
            && let Ok(code) = after[..3].parse()
        {
            out.push(code);
        }
        rest = after;
    }
    out
}

/// SHA-256, hex. The catalogue header records each registry file's sha256 (scripts/registry/generate_refusals.py).
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (wi, word) in w.iter_mut().zip(block.as_chunks::<4>().0) {
            *wi = u32::from_be_bytes(*word);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for (k, wi) in K.iter().zip(w.iter()) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(*k)
                .wrapping_add(*wi);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// A constant's value: a code or a string.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Val {
    Int(u16),
    Str(String),
}

/// Constants by (crate, owning type or "" for a module-level constant, name). A name bound to two values is
/// ambiguous and resolves to nothing.
#[derive(Default)]
struct Consts(BTreeMap<(String, String, String), BTreeSet<Val>>);

impl Consts {
    fn add(&mut self, krate: &str, owner: &str, name: &str, v: Val) {
        self.0
            .entry((krate.to_string(), owner.to_string(), name.to_string()))
            .or_default()
            .insert(v);
    }

    fn one(set: Option<&BTreeSet<Val>>) -> Option<Val> {
        set.filter(|s| s.len() == 1)
            .and_then(|s| s.iter().next().cloned())
    }

    /// Resolve a path to a constant: `NAME` and `crate::…::NAME` in the same crate, `Self::NAME` in the enclosing
    /// impl's type, `Type::NAME` in that type (the same crate first, then a unique value across crates).
    fn resolve(&self, krate: &str, ty: Option<&str>, path: &syn::Path) -> Option<Val> {
        let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let name = segs.last()?.clone();
        let module = |k: &str| Self::one(self.0.get(&(k.to_string(), String::new(), name.clone())));
        match segs.as_slice() {
            [_] => module(krate),
            [first, ..] if first == "crate" || first == "super" || first == "self" => module(krate),
            [.., owner, _] => {
                let owner = if owner == "Self" { ty? } else { owner.as_str() };
                if let Some(v) = Self::one(self.0.get(&(
                    krate.to_string(),
                    owner.to_string(),
                    name.clone(),
                ))) {
                    return Some(v);
                }
                let all: BTreeSet<Val> = self
                    .0
                    .iter()
                    .filter(|((_, o, n), _)| o == owner && *n == name)
                    .flat_map(|(_, s)| s.iter().cloned())
                    .collect();
                if all.len() == 1 {
                    all.into_iter().next()
                } else {
                    None
                }
            }
            [] => None,
        }
    }
}

fn strip(mut e: &Expr) -> &Expr {
    loop {
        e = match e {
            Expr::Paren(p) => &p.expr,
            Expr::Group(g) => &g.expr,
            Expr::Reference(r) => &r.expr,
            Expr::Block(b) if b.block.stmts.len() == 1 => match &b.block.stmts[0] {
                syn::Stmt::Expr(inner, None) => inner,
                _ => return e,
            },
            _ => return e,
        };
    }
}

fn lit_val(e: &Expr) -> Option<Val> {
    match strip(e) {
        Expr::Lit(l) => match &l.lit {
            syn::Lit::Int(i) => i.base10_parse::<u16>().ok().map(Val::Int),
            syn::Lit::Str(s) => Some(Val::Str(s.value())),
            _ => None,
        },
        _ => None,
    }
}

fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

fn returns_code(output: &syn::ReturnType) -> bool {
    fn is_u16(ty: &syn::Type) -> bool {
        matches!(ty, syn::Type::Path(p) if p.qself.is_none() && p.path.is_ident("u16"))
    }
    let syn::ReturnType::Type(_, ty) = output else {
        return false;
    };
    if is_u16(ty) {
        return true;
    }
    let syn::Type::Path(p) = ty.as_ref() else {
        return false;
    };
    let Some(last) = p.path.segments.last() else {
        return false;
    };
    if last.ident != "Option" {
        return false;
    }
    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return false;
    };
    matches!(args.args.first(), Some(syn::GenericArgument::Type(t)) if is_u16(t))
}

fn is_self(e: &Expr) -> bool {
    match strip(e) {
        Expr::Unary(u) => is_self(&u.expr),
        Expr::Path(p) => p.path.is_ident("self"),
        _ => false,
    }
}

/// What an argument or a table arm evaluates to.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Arg {
    Val(Val),
    /// `None`: no refusal, or no subcase.
    Nothing,
    /// `self.code()`, `self.refusal_code()`, `self.subcase()` or `self.raised_by()`: the impl's own table.
    FromImpl,
    /// Another method call, field or function call: a relay checked where it is defined.
    Delegated,
    /// No raiser is stated: the enclosing crate is assumed, and a mismatch is a note.
    Implicit,
    Unknown(String),
}

// ---- Pattern pairing -------------------------------------------------------------------------------------------

/// A pattern's top-level alternatives.
fn alts(p: &Pat) -> Vec<&Pat> {
    match p {
        Pat::Or(o) => o.cases.iter().flat_map(alts).collect(),
        Pat::Paren(x) => alts(&x.pat),
        _ => vec![p],
    }
}

fn unwrap_pat(mut p: &Pat) -> &Pat {
    loop {
        p = match p {
            Pat::Paren(x) => &x.pat,
            Pat::Reference(r) => &r.pat,
            _ => return p,
        };
    }
}

/// A binding (`error`, `_x`) matches anything; an identifier that starts upper-case is a unit variant or constant.
fn is_binding(i: &syn::PatIdent) -> bool {
    i.subpat.is_none()
        && !i
            .ident
            .to_string()
            .starts_with(|c: char| c.is_ascii_uppercase())
}

fn is_wild(p: &Pat) -> bool {
    match unwrap_pat(p) {
        Pat::Wild(_) | Pat::Rest(_) => true,
        Pat::Ident(i) => is_binding(i),
        _ => false,
    }
}

enum Payload<'a> {
    Unit,
    Tuple(Vec<&'a Pat>),
    Struct(Vec<(String, &'a Pat)>),
}

/// A variant pattern's path (a leading `Self` replaced by the impl's type) and its payload.
fn variant<'a>(p: &'a Pat, ty: &str) -> Option<(Vec<String>, Payload<'a>)> {
    let path = |path: &syn::Path| -> Vec<String> {
        let mut segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        if segs.first().is_some_and(|s| s == "Self") {
            segs[0] = ty.to_string();
        }
        segs
    };
    match unwrap_pat(p) {
        Pat::Path(x) => Some((path(&x.path), Payload::Unit)),
        Pat::Ident(i) if i.subpat.is_none() && !is_binding(i) => {
            Some((vec![i.ident.to_string()], Payload::Unit))
        }
        Pat::TupleStruct(x) => Some((path(&x.path), Payload::Tuple(x.elems.iter().collect()))),
        Pat::Struct(x) => Some((
            path(&x.path),
            Payload::Struct(
                x.fields
                    .iter()
                    .map(|f| {
                        let name = match &f.member {
                            syn::Member::Named(n) => n.to_string(),
                            syn::Member::Unnamed(ix) => ix.index.to_string(),
                        };
                        (name, f.pat.as_ref())
                    })
                    .collect(),
            ),
        )),
        _ => None,
    }
}

fn same_path(a: &[String], b: &[String]) -> bool {
    if a.len() == 1 || b.len() == 1 {
        a.last() == b.last()
    } else {
        a == b
    }
}

fn lit_eq(a: &Pat, b: &Pat) -> bool {
    let (Pat::Lit(a), Pat::Lit(b)) = (unwrap_pat(a), unwrap_pat(b)) else {
        return false;
    };
    match (&a.lit, &b.lit) {
        (syn::Lit::Str(x), syn::Lit::Str(y)) => x.value() == y.value(),
        (syn::Lit::Int(x), syn::Lit::Int(y)) => x.base10_digits() == y.base10_digits(),
        (syn::Lit::Char(x), syn::Lit::Char(y)) => x.value() == y.value(),
        (syn::Lit::Bool(x), syn::Lit::Bool(y)) => x.value == y.value,
        (syn::Lit::Byte(x), syn::Lit::Byte(y)) => x.value() == y.value(),
        _ => false,
    }
}

/// Every value `p` matches, `q` matches too (conservative: `false` when unsure).
fn covers(q: &Pat, p: &Pat, ty: &str) -> bool {
    let (q, p) = (unwrap_pat(q), unwrap_pat(p));
    if is_wild(q) {
        return true;
    }
    if let Pat::Ident(i) = q
        && let Some((_, sub)) = &i.subpat
    {
        return covers(sub, p, ty);
    }
    if let Pat::Ident(i) = p
        && let Some((_, sub)) = &i.subpat
    {
        return covers(q, sub, ty);
    }
    if matches!(p, Pat::Or(_)) {
        return alts(p).into_iter().all(|pa| covers(q, pa, ty));
    }
    if matches!(q, Pat::Or(_)) {
        return alts(q).into_iter().any(|qa| covers(qa, p, ty));
    }
    if is_wild(p) {
        return false;
    }
    match (variant(q, ty), variant(p, ty)) {
        (Some((qp, qpay)), Some((pp, ppay))) => {
            if !same_path(&qp, &pp) {
                return false;
            }
            match (qpay, ppay) {
                (Payload::Unit, _) => true,
                (Payload::Tuple(qe), _) if qe.iter().all(|x| is_wild(x)) => true,
                (Payload::Struct(qf), _) if qf.iter().all(|(_, x)| is_wild(x)) => true,
                (Payload::Tuple(qe), Payload::Tuple(pe)) => {
                    let rest = |v: &[&Pat]| v.iter().any(|x| matches!(unwrap_pat(x), Pat::Rest(_)));
                    !rest(&qe)
                        && !rest(&pe)
                        && qe.len() == pe.len()
                        && qe.iter().zip(&pe).all(|(a, b)| covers(a, b, ty))
                }
                (Payload::Struct(qf), Payload::Struct(pf)) => qf.iter().all(|(name, qx)| {
                    is_wild(qx)
                        || pf
                            .iter()
                            .find(|(n, _)| n == name)
                            .is_some_and(|(_, px)| covers(qx, px, ty))
                }),
                _ => false,
            }
        }
        _ => lit_eq(q, p),
    }
}

/// No value matches both (conservative: `false` when unsure).
fn disjoint(q: &Pat, p: &Pat, ty: &str) -> bool {
    let (q, p) = (unwrap_pat(q), unwrap_pat(p));
    if is_wild(q) || is_wild(p) {
        return false;
    }
    if matches!(q, Pat::Or(_)) || matches!(p, Pat::Or(_)) {
        return alts(q)
            .into_iter()
            .all(|qa| alts(p).into_iter().all(|pa| disjoint(qa, pa, ty)));
    }
    if let Pat::Ident(i) = q
        && let Some((_, sub)) = &i.subpat
    {
        return disjoint(sub, p, ty);
    }
    if let Pat::Ident(i) = p
        && let Some((_, sub)) = &i.subpat
    {
        return disjoint(q, sub, ty);
    }
    match (variant(q, ty), variant(p, ty)) {
        (Some((qp, qpay)), Some((pp, ppay))) => {
            if !same_path(&qp, &pp) {
                return true;
            }
            match (qpay, ppay) {
                (Payload::Tuple(qe), Payload::Tuple(pe)) if qe.len() == pe.len() => {
                    qe.iter().zip(&pe).any(|(a, b)| disjoint(a, b, ty))
                }
                (Payload::Struct(qf), Payload::Struct(pf)) => qf.iter().any(|(name, qx)| {
                    pf.iter()
                        .find(|(n, _)| n == name)
                        .is_some_and(|(_, px)| disjoint(qx, px, ty))
                }),
                _ => false,
            }
        }
        _ => matches!((q, p), (Pat::Lit(_), Pat::Lit(_))) && !lit_eq(q, p),
    }
}

fn covered_by_any(excluded: &[&Pat], q: &Pat, ty: &str) -> bool {
    alts(q)
        .into_iter()
        .all(|qa| excluded.iter().any(|e| covers(e, qa, ty)))
}

/// One arm of a code, subcase or raiser table. `pat: None` is the whole table (a constant, or a body with no
/// `match self`).
struct TableArm<'a> {
    pat: Option<&'a Pat>,
    guard: bool,
    value: ArmValue<'a>,
    line: usize,
}

enum ArmValue<'a> {
    Expr(&'a Expr),
    Fixed(Arg),
}

/// A piece of the matched region: the narrower pattern (`None`: everything), the arm that serves it, and the
/// patterns earlier arms have already taken.
type Piece<'p, 'a> = (Option<&'a Pat>, &'p TableArm<'a>, Vec<&'a Pat>);

/// Split `region` (minus `excluded`) by the first-match arms of another table of the same impl.
///
/// An arm whose pattern covers the region serves all of it. An arm inside the region serves that part. Arms
/// disjoint from the region, or wholly taken by earlier arms, are skipped. A partial overlap the lint cannot model
/// is an error, and the caller notes it.
fn refine<'p, 'a>(
    region: Option<&'a Pat>,
    excluded: &[&'a Pat],
    arms: &'p [TableArm<'a>],
    ty: &str,
) -> Result<Vec<Piece<'p, 'a>>, ()> {
    let mut out = Vec::new();
    let mut excl = excluded.to_vec();
    for arm in arms {
        let qalts: Vec<Option<&'a Pat>> = match arm.pat {
            Some(p) => alts(p).into_iter().map(Some).collect(),
            None => vec![None],
        };
        for qa in qalts {
            let whole = match (qa, region) {
                (None, _) => true,
                (Some(q), _) if is_wild(q) => true,
                (Some(q), Some(r)) => covers(q, r, ty),
                (Some(_), None) => false,
            };
            if whole {
                out.push((region, arm, excl.clone()));
                if !arm.guard {
                    return Ok(out);
                }
                continue;
            }
            let Some(q) = qa else { continue };
            if covered_by_any(&excl, q, ty) || region.is_some_and(|r| disjoint(q, r, ty)) {
                continue;
            }
            if region.is_none_or(|r| covers(r, q, ty)) {
                out.push((Some(q), arm, excl.clone()));
                if !arm.guard {
                    excl.push(q);
                }
                continue;
            }
            return Err(());
        }
    }
    if out.is_empty() { Err(()) } else { Ok(out) }
}

/// A table function's arms: the arms of its `match self`, or its whole body as one arm.
fn arms_of(f: &ImplItemFn) -> Option<Vec<TableArm<'_>>> {
    let [syn::Stmt::Expr(e, None)] = f.block.stmts.as_slice() else {
        return None;
    };
    Some(match strip(e) {
        Expr::Match(m) if is_self(&m.expr) => m
            .arms
            .iter()
            .map(|a| TableArm {
                pat: Some(&a.pat),
                guard: a.guard.is_some(),
                value: ArmValue::Expr(&a.body),
                line: a.fat_arrow_token.spans[0].start().line,
            })
            .collect(),
        body => vec![TableArm {
            pat: None,
            guard: false,
            value: ArmValue::Expr(body),
            line: f.sig.ident.span().start().line,
        }],
    })
}

fn fixed<'x>(arg: Arg, line: usize) -> Vec<TableArm<'x>> {
    vec![TableArm {
        pat: None,
        guard: false,
        value: ArmValue::Fixed(arg),
        line,
    }]
}

/// An impl's subcase and raiser tables and its type name, for [`Sites::triple`].
struct Sides<'s, 'x> {
    sub: &'s [TableArm<'x>],
    raiser: &'s [TableArm<'x>],
    ty: &'s str,
}

// ---- The site visitor ------------------------------------------------------------------------------------------

/// A type's code table in one file: its (code, subcase) pairs, the implicit-raiser findings that wait on a
/// `Refusal::new(self.code(), ..)` stating the raiser instead, and whether one did.
#[derive(Default)]
struct Table {
    pairs: Vec<(u16, Option<String>)>,
    pending: Vec<Finding>,
    stated: bool,
}

struct Sites<'a> {
    reg: &'a Registry,
    consts: &'a Consts,
    krate: &'a str,
    file: &'a str,
    ty: Vec<Option<String>>,
    tables: BTreeMap<String, Table>,
    sites: usize,
    findings: Vec<Finding>,
    notes: Vec<Finding>,
}

impl<'a> Sites<'a> {
    fn finding(&self, line: usize, rule: &'static str, detail: String) -> Finding {
        Finding {
            krate: self.krate.to_string(),
            file: self.file.to_string(),
            line,
            rule,
            detail,
        }
    }

    fn find(&mut self, line: usize, rule: &'static str, detail: String) {
        let f = self.finding(line, rule, detail);
        self.findings.push(f);
    }

    fn note(&mut self, line: usize, rule: &'static str, detail: String) {
        let f = self.finding(line, rule, detail);
        self.notes.push(f);
    }

    fn current_ty(&self) -> Option<String> {
        self.ty.last().cloned().flatten()
    }

    /// Evaluate an argument or arm value.
    fn eval(&self, e: &Expr, ty: Option<&str>) -> Arg {
        match strip(e) {
            Expr::Lit(_) => lit_val(e).map_or_else(
                || Arg::Unknown("a literal that is not a u16 or string".into()),
                Arg::Val,
            ),
            Expr::Path(p) if p.path.is_ident("None") => Arg::Nothing,
            Expr::Path(p) => self.consts.resolve(self.krate, ty, &p.path).map_or_else(
                || {
                    let segs: Vec<String> = p
                        .path
                        .segments
                        .iter()
                        .map(|s| s.ident.to_string())
                        .collect();
                    Arg::Unknown(format!("constant `{}` does not resolve", segs.join("::")))
                },
                Arg::Val,
            ),
            Expr::Call(c)
                if matches!(strip(&c.func), Expr::Path(p) if p.path.is_ident("Some"))
                    && c.args.len() == 1 =>
            {
                self.eval(&c.args[0], ty)
            }
            Expr::MethodCall(m)
                if is_self(&m.receiver)
                    && ["code", "refusal_code", "subcase", "raised_by"]
                        .contains(&m.method.to_string().as_str()) =>
            {
                Arg::FromImpl
            }
            Expr::MethodCall(_) | Expr::Field(_) | Expr::Call(_) => Arg::Delegated,
            _ => Arg::Unknown("an expression the lint does not evaluate".into()),
        }
    }

    fn value(&self, v: &ArmValue<'_>, ty: &str) -> Arg {
        match v {
            ArmValue::Expr(e) => self.eval(e, Some(ty)),
            ArmValue::Fixed(a) => a.clone(),
        }
    }

    fn check_code(&mut self, code: u16, line: usize) -> bool {
        match self.reg.row(code) {
            Ok(_) => true,
            Err((rule, detail)) => {
                self.find(line, rule, detail);
                false
            }
        }
    }

    /// Whether `raiser` may raise `code` (and `sub`) from this file: a registered raiser names its crate and either no
    /// command or, for a site in xtask, the command whose module the file is in.
    fn raiser_detail(&self, code: u16, sub: Option<&str>, raiser: &str) -> Option<String> {
        let allowed = self.reg.raisers(code, sub);
        let command = (raiser == "xtask" && self.krate == "xtask")
            .then(|| xtask_command(self.file))
            .flatten();
        let admits = |(k, c): &Scope| k == raiser && (c.is_none() || *c == command);
        if allowed.iter().any(admits) {
            return None;
        }
        let at = sub.map_or_else(|| code.to_string(), |k| format!("{code}/{k}"));
        let site = show(&(raiser.to_owned(), command));
        let allowed: Vec<String> = allowed.iter().map(show).collect();
        Some(format!(
            "{site} is not a registered raiser of {at} (registered: {allowed:?})"
        ))
    }

    /// `Refusal::new(code, subcase, raised_by, what)`.
    fn refusal_new(&mut self, call: &syn::ExprCall, line: usize) {
        self.sites += 1;
        let ty = self.current_ty();
        let code = self.eval(&call.args[0], ty.as_deref());
        let sub = self.eval(&call.args[1], ty.as_deref());
        let raiser = self.eval(&call.args[2], ty.as_deref());
        let stated = match &raiser {
            Arg::Val(Val::Str(r)) => {
                if r != self.krate {
                    self.find(
                        line,
                        "raiser_not_enclosing_crate",
                        format!("Refusal::new names {r} as the raiser inside {}", self.krate),
                    );
                }
                Some(r.clone())
            }
            other => {
                self.note(
                    line,
                    "unresolved_raiser",
                    format!("Refusal::new raiser: {other:?}"),
                );
                None
            }
        };
        let sub = match sub {
            Arg::Nothing => Some(None),
            Arg::Val(Val::Str(k)) => Some(Some(k)),
            Arg::FromImpl => None,
            other => {
                self.note(
                    line,
                    "unresolved_subcase",
                    format!("Refusal::new subcase: {other:?}"),
                );
                None
            }
        };
        match code {
            Arg::Val(Val::Int(c)) => {
                if !self.check_code(c, line) {
                    return;
                }
                let Some(sub) = sub else { return };
                if let Some(k) = &sub
                    && let Err(d) = self.reg.subcase(c, k)
                {
                    self.find(line, "unregistered_subcase", d);
                    return;
                }
                if let Some(r) = &stated
                    && let Some(d) = self.raiser_detail(c, sub.as_deref(), r)
                {
                    self.find(line, "unregistered_raiser", d);
                }
            }
            Arg::FromImpl => {
                let Some(key) = ty.filter(|t| self.tables.contains_key(t)) else {
                    self.note(
                        line,
                        "unresolved_code",
                        "self.code() with no code table for this type earlier in the file".into(),
                    );
                    return;
                };
                let Some(r) = stated else { return };
                let mut pairs = Vec::new();
                if let Some(table) = self.tables.get_mut(&key) {
                    table.stated = true;
                    table.pending.clear();
                    pairs = table.pairs.clone();
                }
                for (c, table_sub) in pairs {
                    let s = match &sub {
                        Some(explicit) => explicit.clone(),
                        None => table_sub,
                    };
                    if let Some(d) = self.raiser_detail(c, s.as_deref(), &r) {
                        self.find(line, "unregistered_raiser", d);
                    }
                }
            }
            other => self.note(
                line,
                "unresolved_code",
                format!("Refusal::new code: {other:?}"),
            ),
        }
    }

    /// An impl's code table, paired arm by arm with its subcase and raiser tables.
    fn table(&mut self, item: &'a syn::ItemImpl, ty: &str) {
        let mut code_fn = None;
        let mut sub_fn = None;
        let mut raiser_fn = None;
        let mut code_c = None;
        let mut sub_c = None;
        let mut raiser_c = None;
        for it in &item.items {
            match it {
                ImplItem::Fn(f) if !attrs_mark_test(&f.attrs) && f.sig.receiver().is_some() => {
                    let name = f.sig.ident.to_string();
                    if (name == "refusal_code" || name == "code") && returns_code(&f.sig.output) {
                        code_fn = Some(f);
                    } else if name == "subcase" {
                        sub_fn = Some(f);
                    } else if name == "raised_by" {
                        raiser_fn = Some(f);
                    }
                }
                ImplItem::Const(c) if !attrs_mark_test(&c.attrs) => {
                    let line = c.ident.span().start().line;
                    let v = lit_val(&c.expr).or_else(|| match strip(&c.expr) {
                        Expr::Path(p) => self.consts.resolve(self.krate, Some(ty), &p.path),
                        _ => None,
                    });
                    match (c.ident.to_string().as_str(), v) {
                        ("CODE", Some(Val::Int(v))) => code_c = Some((v, line)),
                        ("SUBCASE", Some(Val::Str(s))) => sub_c = Some((s, line)),
                        ("RAISED_BY" | "RAISER", Some(Val::Str(s))) => raiser_c = Some((s, line)),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        if let Some((r, line)) = &raiser_c
            && r != self.krate
        {
            self.note(
                *line,
                "relay_raiser_not_enclosing_crate",
                format!("{ty} declares {r} as its raiser inside {}", self.krate),
            );
        }
        let code_arms = match (code_fn, &code_c) {
            (Some(f), _) => match arms_of(f) {
                Some(a) => a,
                None => {
                    self.note(
                        f.sig.ident.span().start().line,
                        "unresolved_table",
                        format!(
                            "{ty}::{} is not a single expression or `match self`",
                            f.sig.ident
                        ),
                    );
                    return;
                }
            },
            (None, Some((c, line))) => fixed(Arg::Val(Val::Int(*c)), *line),
            (None, None) => return,
        };
        let side = |f: Option<&'a ImplItemFn>,
                    c: Option<(String, usize)>,
                    absent: Arg|
         -> Option<Vec<TableArm<'a>>> {
            match (f, c) {
                (Some(f), _) => arms_of(f),
                (None, Some((s, line))) => Some(fixed(Arg::Val(Val::Str(s)), line)),
                (None, None) => Some(fixed(absent, 0)),
            }
        };
        let sub_arms = side(sub_fn, sub_c, Arg::Nothing);
        let raiser_arms = side(raiser_fn, raiser_c, Arg::Implicit);
        let (Some(sub_arms), Some(raiser_arms)) = (sub_arms, raiser_arms) else {
            self.note(
                code_arms.first().map_or(0, |a| a.line),
                "unresolved_table",
                format!(
                    "{ty}: subcase() or raised_by() is not a single expression or `match self`"
                ),
            );
            return;
        };
        let sides = Sides {
            sub: &sub_arms,
            raiser: &raiser_arms,
            ty,
        };
        let mut table = Table::default();
        let mut excluded: Vec<&Pat> = Vec::new();
        for arm in &code_arms {
            let regions: Vec<Option<&Pat>> = match arm.pat {
                Some(p) => alts(p).into_iter().map(Some).collect(),
                None => vec![None],
            };
            let code = match self.value(&arm.value, ty) {
                Arg::Val(Val::Int(c)) => Some(c),
                Arg::Nothing | Arg::Delegated | Arg::FromImpl => None,
                other => {
                    self.note(
                        arm.line,
                        "unresolved_code",
                        format!("{ty} code arm: {other:?}"),
                    );
                    None
                }
            };
            if let Some(c) = code {
                for region in regions {
                    self.triple(c, region, &excluded, &sides, arm.line, &mut table);
                }
            }
            if !arm.guard
                && let Some(p) = arm.pat
            {
                excluded.extend(alts(p));
            }
        }
        self.tables.insert(ty.to_string(), table);
    }

    /// One code arm's region: its code, the subcase and raiser arms that serve it, and the checks on each.
    fn triple<'x>(
        &mut self,
        code: u16,
        region: Option<&'x Pat>,
        excluded: &[&'x Pat],
        sides: &Sides<'_, 'x>,
        line: usize,
        table: &mut Table,
    ) {
        let (sub_arms, raiser_arms, ty) = (sides.sub, sides.raiser, sides.ty);
        self.sites += 1;
        if !self.check_code(code, line) {
            return;
        }
        let Ok(subs) = refine(region, excluded, sub_arms, ty) else {
            self.note(
                line,
                "unpaired_arm",
                format!("{ty}: code {code}'s arm does not pair with subcase()"),
            );
            return;
        };
        for (r1, sarm, excl1) in subs {
            let sub = match self.value(&sarm.value, ty) {
                Arg::Val(Val::Str(k)) => Some(k),
                Arg::Nothing => None,
                Arg::Delegated | Arg::FromImpl => {
                    self.note(
                        sarm.line,
                        "unpaired_arm",
                        format!(
                            "{ty}: code {code} is local but its subcase is delegated; not checked"
                        ),
                    );
                    continue;
                }
                other => {
                    self.note(
                        sarm.line,
                        "unresolved_subcase",
                        format!("{ty} subcase arm: {other:?}"),
                    );
                    continue;
                }
            };
            if let Some(k) = &sub
                && let Err(d) = self.reg.subcase(code, k)
            {
                let at = if sarm.line == 0 { line } else { sarm.line };
                self.find(at, "unregistered_subcase", d);
                continue;
            }
            table.pairs.push((code, sub.clone()));
            let Ok(raisers) = refine(r1, &excl1, raiser_arms, ty) else {
                self.note(
                    line,
                    "unpaired_arm",
                    format!("{ty}: code {code}'s arm does not pair with raised_by()"),
                );
                continue;
            };
            for (_, rarm, _) in raisers {
                match self.value(&rarm.value, ty) {
                    Arg::Val(Val::Str(r)) => {
                        if let Some(d) = self.raiser_detail(code, sub.as_deref(), &r) {
                            let at = if rarm.line == 0 { line } else { rarm.line };
                            self.find(at, "unregistered_raiser", format!("{ty}: {d}"));
                        }
                    }
                    Arg::Implicit => {
                        if let Some(d) = self.raiser_detail(code, sub.as_deref(), self.krate) {
                            let f = self.finding(
                                line,
                                "unregistered_raiser",
                                format!("{ty} states no raiser, so {} raises it; {d}", self.krate),
                            );
                            table.pending.push(f);
                        }
                    }
                    Arg::Delegated | Arg::FromImpl => {}
                    other => self.note(
                        rarm.line,
                        "unresolved_raiser",
                        format!("{ty} raiser arm: {other:?}"),
                    ),
                }
            }
        }
    }

    fn forl_ref_literal(&mut self, value: &str, line: usize) {
        if self.reg.alias_sources.contains(value) {
            return;
        }
        for code in forl_refs(value) {
            self.sites += 1;
            self.check_code(code, line);
        }
    }

    fn macro_tokens(&mut self, ts: TokenStream) {
        for tt in ts {
            match tt {
                TokenTree::Group(g) => self.macro_tokens(g.stream()),
                TokenTree::Literal(l) => {
                    if let Ok(s) = syn::parse_str::<syn::LitStr>(&l.to_string()) {
                        self.forl_ref_literal(&s.value(), l.span().start().line);
                    }
                }
                _ => {}
            }
        }
    }

    fn finish(&mut self) {
        let pending: Vec<Finding> = std::mem::take(&mut self.tables)
            .into_values()
            .filter(|t| !t.stated)
            .flat_map(|t| t.pending)
            .collect();
        self.findings.extend(pending);
    }
}

impl<'ast> Visit<'ast> for Sites<'ast> {
    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        if !attrs_mark_test(&i.attrs) {
            visit::visit_item_mod(self, i);
        }
    }
    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        if !attrs_mark_test(&i.attrs) {
            visit::visit_item_fn(self, i);
        }
    }
    fn visit_impl_item_fn(&mut self, i: &'ast ImplItemFn) {
        if !attrs_mark_test(&i.attrs) {
            visit::visit_impl_item_fn(self, i);
        }
    }
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if attrs_mark_test(&i.attrs) {
            return;
        }
        let ty = type_name(&i.self_ty);
        if let Some(t) = &ty {
            self.table(i, t);
        }
        self.ty.push(ty);
        visit::visit_item_impl(self, i);
        self.ty.pop();
    }
    fn visit_item_const(&mut self, i: &'ast syn::ItemConst) {
        if attrs_mark_test(&i.attrs) {
            return;
        }
        if i.ident == "CODE"
            && let Some(Val::Int(c)) = lit_val(&i.expr)
        {
            self.sites += 1;
            self.check_code(c, i.ident.span().start().line);
        }
        visit::visit_item_const(self, i);
    }
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let Expr::Path(p) = strip(&call.func) {
            let segs: Vec<String> = p
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            if segs.len() >= 2
                && segs[segs.len() - 2] == "Refusal"
                && segs[segs.len() - 1] == "new"
                && call.args.len() >= 3
            {
                let line = p
                    .path
                    .segments
                    .last()
                    .map_or(0, |s| s.ident.span().start().line);
                self.refusal_new(call, line);
            }
        }
        visit::visit_expr_call(self, call);
    }
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}
    fn visit_lit_str(&mut self, l: &'ast syn::LitStr) {
        self.forl_ref_literal(&l.value(), l.span().start().line);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        self.macro_tokens(m.tokens.clone());
    }
}

/// Collects the constants the sites may name: module-level and impl constants with a literal value.
struct ConstCollector<'c> {
    krate: &'c str,
    consts: &'c mut Consts,
}

impl<'ast> Visit<'ast> for ConstCollector<'_> {
    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        if !attrs_mark_test(&i.attrs) {
            visit::visit_item_mod(self, i);
        }
    }
    fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    fn visit_item_const(&mut self, i: &'ast syn::ItemConst) {
        if !attrs_mark_test(&i.attrs)
            && let Some(v) = lit_val(&i.expr)
        {
            self.consts.add(self.krate, "", &i.ident.to_string(), v);
        }
    }
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if attrs_mark_test(&i.attrs) {
            return;
        }
        let Some(ty) = type_name(&i.self_ty) else {
            return;
        };
        for it in &i.items {
            if let ImplItem::Const(c) = it
                && !attrs_mark_test(&c.attrs)
                && let Some(v) = lit_val(&c.expr)
            {
                self.consts.add(self.krate, &ty, &c.ident.to_string(), v);
            }
        }
    }
}

// ---- Files and crates ------------------------------------------------------------------------------------------

/// The files of out-of-line modules a file declares: (path candidates, is the declaration test-only).
fn declared_modules(
    file: &Path,
    items: &[syn::Item],
    base: Option<PathBuf>,
    out: &mut Vec<(Vec<PathBuf>, bool)>,
    test: bool,
) {
    let base = base.unwrap_or_else(|| {
        let dir = file.parent().map(Path::to_path_buf).unwrap_or_default();
        let stem = file
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if matches!(stem.as_str(), "lib" | "main" | "mod") {
            dir
        } else {
            dir.join(stem)
        }
    });
    for item in items {
        if let syn::Item::Mod(m) = item {
            let name = m.ident.to_string();
            let is_test = test || attrs_mark_test(&m.attrs);
            match &m.content {
                None => out.push((
                    vec![
                        base.join(format!("{name}.rs")),
                        base.join(&name).join("mod.rs"),
                    ],
                    is_test,
                )),
                Some((_, inner)) => {
                    declared_modules(file, inner, Some(base.join(&name)), out, is_test)
                }
            }
        }
    }
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).display().to_string()
}

/// `crates/*` and `xtask` under the root, by package name.
fn crates(root: &Path, report: &mut Report) -> Vec<(String, PathBuf)> {
    let mut dirs = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root.join("crates")) {
        for e in rd.flatten() {
            if e.path().join("Cargo.toml").is_file() {
                dirs.push(e.path());
            }
        }
    }
    if root.join("xtask/Cargo.toml").is_file() {
        dirs.push(root.join("xtask"));
    }
    let mut out = Vec::new();
    for dir in dirs {
        let manifest = dir.join("Cargo.toml");
        let file = rel(root, &manifest);
        let fail = |rule: &'static str, detail: String| Finding {
            krate: "-".into(),
            file: file.clone(),
            line: 0,
            rule,
            detail,
        };
        let text = match std::fs::read_to_string(&manifest) {
            Ok(t) => t,
            Err(e) => {
                report
                    .unreadable
                    .push(fail("manifest_unreadable", e.to_string()));
                continue;
            }
        };
        let name = toml::from_str::<toml::Value>(&text)
            .map_err(|e| e.to_string())
            .and_then(|v| {
                v.get("package")
                    .and_then(|p| p.get("name"))
                    .and_then(|n| n.as_str())
                    .map(str::to_string)
                    .ok_or_else(|| "no [package] name".to_string())
            });
        match name {
            Ok(n) => out.push((n, dir)),
            Err(e) => report.unparseable.push(fail("manifest_unparseable", e)),
        }
    }
    out.sort();
    out
}

fn catalogue(o: &Options, refusals: &[u8], aliases: &[u8], report: &mut Report) {
    let file = rel(&o.root, &o.catalogue);
    let fail = |rule: &'static str, line: usize, detail: String| Finding {
        krate: "forl-types".into(),
        file: file.clone(),
        line,
        rule,
        detail,
    };
    let text = match std::fs::read_to_string(&o.catalogue) {
        Ok(t) => t,
        Err(e) => {
            report
                .unreadable
                .push(fail("catalogue_unreadable", 0, e.to_string()));
            return;
        }
    };
    let mut fresh = true;
    for (label, bytes) in [("refusals.toml", refusals), ("aliases.toml", aliases)] {
        let prefix = format!("// {label} sha256: ");
        let Some((ix, recorded)) = text
            .lines()
            .take(12)
            .enumerate()
            .find_map(|(i, l)| l.strip_prefix(prefix.as_str()).map(|d| (i + 1, d.trim())))
        else {
            report.unparseable.push(fail(
                "catalogue_header",
                0,
                format!("the header records no `{label} sha256`"),
            ));
            return;
        };
        let actual = sha256_hex(bytes);
        if recorded != actual {
            fresh = false;
            report.findings.push(fail(
                "catalogue_stale",
                ix,
                format!(
                    "generated from {label} sha256 {recorded}; the file is now {actual}: run scripts/registry/generate_refusals.py"
                ),
            ));
        }
    }
    report.catalogue = Some((file, fresh));
}

/// Each family's default exit, by hundreds digit (§60.9; the catalogue generator's `DEFAULT_EXIT`). 9xx has none.
const DEFAULT_EXIT: [(u16, u8); 8] = [
    (1, 3),
    (2, 3),
    (3, 7),
    (4, 7),
    (5, 8),
    (6, 8),
    (7, 3),
    (8, 3),
];

/// Whether `text` contains the word `clamp`, case ignored, at word boundaries (the generator's `\bclamp\b`).
fn says_clamp(text: &str) -> bool {
    let lower = text.to_lowercase();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    lower.match_indices("clamp").any(|(i, m)| {
        lower[..i].chars().next_back().is_none_or(|c| !word(c))
            && lower[i + m.len()..].chars().next().is_none_or(|c| !word(c))
    })
}

/// Whether a fix prescribes a clamp: its variant is `Clamp`, or an argument says the word. §60.9 has no Clamp
/// variant, and the generator refuses a clamp in any argument.
fn clamps(fix: &Fix) -> bool {
    says_clamp(&fix.kind)
        || [&fix.field, &fix.why, &fix.act, &fix.class]
            .into_iter()
            .flatten()
            .any(|s| says_clamp(s))
}

/// The exit rule (§60.9; ADR-005): an exit is 2..=9; a row's is its family's default and a subcase's is its row's,
/// unless it lists an `exit_exception`. `parent` is the row's exit when checking a subcase.
fn exit_rule(code: u16, exit: u8, parent: Option<u8>, excepted: bool) -> Option<String> {
    if !(2..=9).contains(&exit) {
        return Some(format!(
            "exit {exit} is outside 2..9 (0 and 1 are never refusal exits)"
        ));
    }
    if excepted {
        return None;
    }
    match parent {
        Some(row) => (exit != row).then(|| {
            format!("the subcase's exit {exit} overrides its row's {row} without an exit_exception")
        }),
        None => DEFAULT_EXIT
            .iter()
            .find(|(family, _)| *family == code / 100)
            .filter(|(_, default)| *default != exit)
            .map(|(family, default)| {
                format!(
                    "exit {exit} is not the {family}xx family default {default}, and the row lists no exit_exception"
                )
            }),
    }
}

/// The line of the `[[table]]` header whose `code` (and `key`, for a subcase) match, or 0.
fn toml_line(text: &str, table: &str, code: u16, key: Option<&str>) -> usize {
    let header = format!("[[{table}]]");
    let code_line = format!("code = {code}");
    let key_line = key.map(|k| format!("key = {k:?}"));
    let mut at: Option<(usize, bool, bool)> = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.starts_with('[') {
            if let Some((h, true, true)) = at {
                return h;
            }
            at = (line == header).then_some((i + 1, false, key.is_none()));
            continue;
        }
        if let Some((_, c, k)) = &mut at {
            *c |= line == code_line;
            *k |= key_line.as_deref() == Some(line);
        }
    }
    match at {
        Some((h, true, true)) => h,
        _ => 0,
    }
}

/// INV-OWN-07's registry rules, re-checked on the parsed rows: no fix prescribes a clamp (`fix_clamps`), and every
/// exit follows the family rule or lists its exception (`exit_outside_family`). The catalogue generator refuses the
/// same rows, so a defect here also leaves the catalogue stale until the row is fixed.
fn registry_rules(o: &Options, refusals: &[u8], report: &mut Report) {
    let Ok(r) = Refusals::parse(refusals) else {
        return;
    };
    let text = String::from_utf8_lossy(refusals);
    let file = rel(&o.root, &o.refusals);
    let mut push = |rule: &'static str, line: usize, detail: String| {
        report.findings.push(Finding {
            krate: "-".into(),
            file: file.clone(),
            line,
            rule,
            detail,
        });
    };
    for (code, row) in &r.rows {
        let line = toml_line(&text, "refusal", *code, None);
        if clamps(&row.fix) {
            push(
                "fix_clamps",
                line,
                format!("{code} {}: fix {:?} prescribes a clamp", row.key, row.fix),
            );
        }
        if let Some(d) = exit_rule(*code, row.exit, None, row.exit_exception.is_some()) {
            push(
                "exit_outside_family",
                line,
                format!("{code} {}: {d}", row.key),
            );
        }
    }
    for ((code, key), sub) in &r.subcases {
        let line = toml_line(&text, "subcase", *code, Some(key));
        if sub.fix.as_ref().is_some_and(clamps) {
            push(
                "fix_clamps",
                line,
                format!("{code}/{key}: fix {:?} prescribes a clamp", sub.fix),
            );
        }
        if let (Some(exit), Some(row)) = (sub.exit, r.rows.get(code))
            && let Some(d) = exit_rule(*code, exit, Some(row.exit), sub.exit_exception.is_some())
        {
            push("exit_outside_family", line, format!("{code}/{key}: {d}"));
        }
    }
}

/// Run the lint.
pub fn lint(o: &Options) -> Report {
    let mut report = Report::default();
    let read = |p: &Path, report: &mut Report| match std::fs::read(p) {
        Ok(b) => Some(b),
        Err(e) => {
            report.unreadable.push(Finding {
                krate: "-".into(),
                file: rel(&o.root, p),
                line: 0,
                rule: "registry_unreadable",
                detail: e.to_string(),
            });
            None
        }
    };
    let (Some(rb), Some(ab)) = (
        read(&o.refusals, &mut report),
        read(&o.aliases, &mut report),
    ) else {
        return report;
    };
    let reg = match Registry::parse(&rb, &ab) {
        Ok(r) => r,
        Err(e) => {
            report.unparseable.push(Finding {
                krate: "-".into(),
                file: rel(&o.root, &o.refusals),
                line: 0,
                rule: "registry_unparseable",
                detail: e,
            });
            return report;
        }
    };
    catalogue(o, &rb, &ab, &mut report);
    registry_rules(o, &rb, &mut report);

    let mut consts = Consts::default();
    let mut parsed: Vec<(String, String, syn::File)> = Vec::new();
    for (krate, dir) in crates(&o.root, &mut report) {
        report.crates.push(krate.clone());
        let mut files = rust_files(&dir.join("src"));
        files.sort();
        let mut asts = Vec::new();
        let mut declared = Vec::new();
        for f in files {
            if f.file_name()
                .is_some_and(|n| n == "refusal_catalogue_generated.rs")
            {
                continue;
            }
            let name = rel(&o.root, &f);
            let fail = |rule: &'static str, line: usize, detail: String| Finding {
                krate: krate.clone(),
                file: name.clone(),
                line,
                rule,
                detail,
            };
            let src = match std::fs::read(&f).map(String::from_utf8) {
                Ok(Ok(s)) => s,
                Ok(Err(_)) => {
                    report
                        .unparseable
                        .push(fail("not_utf8", 0, "the file is not UTF-8".into()));
                    continue;
                }
                Err(e) => {
                    report
                        .unreadable
                        .push(fail("file_unreadable", 0, e.to_string()));
                    continue;
                }
            };
            match syn::parse_file(&src) {
                Ok(ast) => {
                    let mut mods = Vec::new();
                    declared_modules(&f, &ast.items, None, &mut mods, false);
                    declared.push((f.clone(), mods));
                    asts.push((f, name, ast));
                }
                Err(e) => report.unparseable.push(fail(
                    "file_unparseable",
                    e.span().start().line,
                    e.to_string(),
                )),
            }
        }
        // Test-only modules, and every module they declare in turn.
        let mut skip: BTreeSet<PathBuf> = BTreeSet::new();
        let mut todo: Vec<PathBuf> = declared
            .iter()
            .flat_map(|(_, mods)| mods.iter().filter(|(_, t)| *t).flat_map(|(c, _)| c.clone()))
            .collect();
        while let Some(p) = todo.pop() {
            if skip.insert(p.clone())
                && let Some((_, mods)) = declared.iter().find(|(f, _)| *f == p)
            {
                todo.extend(mods.iter().flat_map(|(c, _)| c.clone()));
            }
        }
        for (f, name, ast) in asts {
            if skip.contains(&f) {
                continue;
            }
            ConstCollector {
                krate: &krate,
                consts: &mut consts,
            }
            .visit_file(&ast);
            parsed.push((krate.clone(), name, ast));
        }
    }
    report.files = parsed.len();
    for (krate, file, ast) in &parsed {
        let mut v = Sites {
            reg: &reg,
            consts: &consts,
            krate,
            file,
            ty: Vec::new(),
            tables: BTreeMap::new(),
            sites: 0,
            findings: Vec::new(),
            notes: Vec::new(),
        };
        v.visit_file(ast);
        v.finish();
        report.sites += v.sites;
        report.findings.append(&mut v.findings);
        report.notes.append(&mut v.notes);
    }
    for v in [&mut report.findings, &mut report.notes] {
        v.sort();
        v.dedup();
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_is_a_word_and_exits_follow_the_family() {
        for (text, clamps) in [
            ("clamp", true),
            ("CLAMP the reading", true),
            ("never clamp; tier up", true),
            ("clamp_flow", false),
            ("clamped", false),
            ("unclamp", false),
            ("", false),
        ] {
            assert_eq!(says_clamp(text), clamps, "{text:?}");
        }
        assert_eq!(exit_rule(101, 3, None, false), None);
        assert!(exit_rule(101, 9, None, false).is_some());
        assert_eq!(exit_rule(101, 9, None, true), None);
        assert_eq!(
            exit_rule(902, 5, None, false),
            None,
            "9xx has no family default"
        );
        assert!(
            exit_rule(902, 1, None, true).is_some(),
            "0 and 1 are never refusal exits"
        );
        assert!(exit_rule(502, 8, Some(6), false).is_some());
        assert_eq!(exit_rule(502, 8, Some(6), true), None);
        assert_eq!(exit_rule(502, 6, Some(6), false), None);
    }

    #[test]
    fn sha256_known_answers() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(
            sha256_hex(&[b'a'; 1000]),
            "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
        );
    }

    #[test]
    fn forl_ref_scan() {
        assert_eq!(forl_refs("FORL-REF-102 {}: x FORL-REF-505"), [102, 505]);
        assert!(forl_refs("FORL-REF-{:03}").is_empty());
        assert!(forl_refs("FORL-REF-1024").is_empty());
        assert_eq!(canonical_code("FORL-REF-604"), Some(604));
        assert_eq!(canonical_code("FREF-REF-108"), None);
    }

    fn arms(src: &str) -> syn::ExprMatch {
        syn::parse_str(src).expect("match")
    }

    #[test]
    fn pairing_follows_first_match() {
        let code = arms(
            "match self { Self::A(Inner::X) | Self::B => Some(102), Self::A(_) => Some(104), Self::C(e) => e.code(), _ => None }",
        );
        let raiser = arms(
            "match self { Self::C(e) => e.raised_by(), Self::B | Self::A(Inner::X) => \"forl-balance\", Self::A(_) => \"forl-basis\", _ => \"forl-unitops\" }",
        );
        let raiser_arms: Vec<TableArm<'_>> = raiser
            .arms
            .iter()
            .map(|a| TableArm {
                pat: Some(&a.pat),
                guard: false,
                value: ArmValue::Expr(&a.body),
                line: 0,
            })
            .collect();
        let value = |e: &Expr| match strip(e) {
            Expr::Lit(l) => match &l.lit {
                syn::Lit::Str(s) => s.value(),
                _ => String::new(),
            },
            _ => "delegated".into(),
        };
        let mut excluded: Vec<&Pat> = Vec::new();
        let mut got = Vec::new();
        for arm in &code.arms {
            for p in alts(&arm.pat) {
                let pieces = refine(Some(p), &excluded, &raiser_arms, "T").expect("pairs");
                for (_, r, _) in pieces {
                    if let ArmValue::Expr(e) = r.value {
                        got.push(value(e));
                    }
                }
            }
            excluded.extend(alts(&arm.pat));
        }
        assert_eq!(
            got,
            [
                "forl-balance",
                "forl-balance",
                "forl-basis",
                "delegated",
                "forl-unitops"
            ]
        );
        // The A(_) arm (after A(X) was taken by the first arm) pairs with forl-basis only.
        let a_any = &code.arms[1].pat;
        let excl: Vec<&Pat> = alts(&code.arms[0].pat);
        let pieces = refine(Some(a_any), &excl, &raiser_arms, "T").expect("pairs");
        assert_eq!(pieces.len(), 1);
        assert!(matches!(pieces[0].1.value, ArmValue::Expr(e) if value(e) == "forl-basis"));
    }

    #[test]
    fn a_whole_table_splits_by_the_other_tables_arms() {
        let sub = arms("match self { Self::A => \"a\", Self::B { .. } => \"b\" }");
        let sub_arms: Vec<TableArm<'_>> = sub
            .arms
            .iter()
            .map(|a| TableArm {
                pat: Some(&a.pat),
                guard: false,
                value: ArmValue::Expr(&a.body),
                line: 0,
            })
            .collect();
        let pieces = refine(None, &[], &sub_arms, "T").expect("pairs");
        assert_eq!(pieces.len(), 2);
    }

    #[test]
    fn partial_overlap_is_not_guessed() {
        let code = arms("match self { Self::A(Inner::X, _) => Some(102), _ => None }");
        let other = arms("match self { Self::A(_, Inner::Y) => \"y\", _ => \"z\" }");
        let other_arms: Vec<TableArm<'_>> = other
            .arms
            .iter()
            .map(|a| TableArm {
                pat: Some(&a.pat),
                guard: false,
                value: ArmValue::Expr(&a.body),
                line: 0,
            })
            .collect();
        // A(_, Y) and A(X, _) overlap without either covering the other: refused, not guessed.
        assert!(refine(Some(&code.arms[0].pat), &[], &other_arms, "T").is_err());
    }
}
