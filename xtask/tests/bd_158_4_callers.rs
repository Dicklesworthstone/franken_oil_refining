//! BD-158.4, INV-WAR-20 over the workspace: whoever asks the checker asks through `forl_warrant::Request`, so no shipped code calls `check` or
//! `check_gym` itself, and none reads an `AuditReceipt`. Tests may. This lives in xtask because it reads files.

use proc_macro2::{TokenStream, TokenTree};
use std::path::Path;
use xtask::unsafe_lint::files;

/// A host that keeps the checker's log has to name `AuditReceipt` when it implements `CheckerLog`. None exists yet; the first one (BD-159.2) gets
/// an exception here for that name and for no other.
const BARRED: [&str; 3] = ["check", "check_gym", "AuditReceipt"];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// The barred names, and a `*`, that a source takes out of forl-warrant, in a `use` or in a path.
fn taken(source: &str) -> Vec<String> {
    fn names(token: &TokenTree, out: &mut Vec<String>) {
        match token {
            TokenTree::Group(group) => group.stream().into_iter().for_each(|one| names(&one, out)),
            TokenTree::Ident(ident) if BARRED.iter().any(|name| ident == name) => {
                out.push(ident.to_string());
            }
            TokenTree::Punct(sign) if sign.as_char() == '*' => out.push("*".into()),
            _ => {}
        }
    }
    fn walk(tokens: TokenStream, out: &mut Vec<String>) {
        let tokens: Vec<_> = tokens.into_iter().collect();
        for (at, token) in tokens.iter().enumerate() {
            match token {
                TokenTree::Group(group) => walk(group.stream(), out),
                // The two colons, and then a name, a list in braces, or everything.
                TokenTree::Ident(ident) if ident == "forl_warrant" => {
                    let path = tokens[at + 1..].iter();
                    let mut path = path
                        .take_while(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ';'));
                    let named =
                        |t: &&TokenTree| !matches!(t, TokenTree::Punct(p) if p.as_char() == ':');
                    if let Some(first) = path.find(named) {
                        names(first, out);
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    let tokens = source.parse();
    walk(
        tokens.unwrap_or_else(|e| panic!("unlexable source: {e}")),
        &mut out,
    );
    out
}

#[test]
fn no_shipped_code_asks_the_checker_past_the_log() {
    let crates = std::fs::read_dir(root().join("crates")).unwrap();
    let crates = crates.map(|entry| entry.unwrap().path());
    let parts = crates.chain([root().join("xtask")]);
    let (mut count, mut hits) = (0, Vec::new());
    for part in parts.flat_map(|dir| ["src", "examples", "benches"].map(|part| dir.join(part))) {
        for file in files(&part, ".rs") {
            let source = std::fs::read_to_string(&file).unwrap();
            count += 1;
            let found = taken(&source).into_iter();
            hits.extend(found.map(|name| format!("{}: {name}", file.display())));
        }
    }
    assert!(count > 300, "the scan reached {count} files only");
    assert!(
        hits.is_empty(),
        "INV-WAR-20, ask through a Request: {hits:?}"
    );
}

#[test]
fn a_planted_call_is_seen_and_a_request_is_not() {
    for (source, name) in [
        ("use forl_warrant::check;", "check"),
        ("use forl_warrant::{Request, check_gym};", "check_gym"),
        ("use forl_warrant::check::check;", "check"),
        ("use forl_warrant::{check::{self}};", "check"),
        ("fn f() { let x = forl_warrant::check(a, b); }", "check"),
        (
            "mod m { pub use ::forl_warrant::AuditReceipt; }",
            "AuditReceipt",
        ),
        ("use forl_warrant::*;", "*"),
    ] {
        assert_eq!(taken(source), [name], "{source}");
    }
    for honest in [
        "use forl_warrant::{CallerProjection, RealCheck, Request};",
        "use other::check; fn f() { check(forl_warrant::MAX_A2_TOKEN_TTL_NS * 2) }",
        "//! `forl_warrant::check` is asked through a request.\nfn check() {}",
    ] {
        assert_eq!(taken(honest), [""; 0], "{honest}");
    }
}
