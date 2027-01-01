//! BD-080: `INV-WAR-1` over the workspace. Every output says `false` to five flags, and only one place says so. The flags are the fields of
//! `forl_types::NoAuthorityFlags`; beside that file only the phase's envelope module may name one: forl-cli's at M0, forl-surface's from M1
//! (§44.10). This lives in xtask because it reads files.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::path::Path;
use xtask::unsafe_lint::files;

const DEFINITION: &str = "crates/forl-types/src/descriptors.rs";
/// The crate with the envelope module. From M1 it is forl-surface.
const EMITTER: &str = "forl-cli";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The names as the definition has them, so a sixth flag is looked for as soon as it exists.
fn flags() -> Vec<String> {
    let file = syn::parse_file(&read(&root().join(DEFINITION))).unwrap();
    let mut structs = file.items.iter().filter_map(|item| match item {
        syn::Item::Struct(s) if s.ident == "NoAuthorityFlags" => Some(s),
        _ => None,
    });
    let fields = &structs.next().expect("the definition").fields;
    fields
        .iter()
        .map(|f| f.ident.as_ref().unwrap().to_string())
        .collect()
}

fn may_name_flags(path: &str, emitter: &str) -> bool {
    path == DEFINITION
        || path == format!("crates/{emitter}/src/envelope.rs")
        || path.starts_with(&format!("crates/{emitter}/src/envelope/"))
}

/// Each line that names a flag: as an identifier or inside a literal. Comments may, and so may `x.flag()`, which only reads what is false.
fn named(src: &str, flags: &[String]) -> Vec<usize> {
    fn walk(tokens: TokenStream, flags: &[String], lines: &mut Vec<usize>) {
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        for (at, token) in tokens.iter().enumerate() {
            let before = at.checked_sub(1).map(|i| &tokens[i]);
            let follows = |sign| matches!(before, Some(TokenTree::Punct(p)) if p.as_char() == sign);
            match token {
                TokenTree::Group(group) => {
                    let first = group.stream().into_iter().next();
                    let comment = (follows('#') || follows('!'))
                        && group.delimiter() == Delimiter::Bracket
                        && matches!(first, Some(TokenTree::Ident(i)) if i == "doc");
                    if !comment {
                        walk(group.stream(), flags, lines);
                    }
                }
                TokenTree::Ident(ident) => {
                    let called = matches!(tokens.get(at + 1), Some(TokenTree::Group(g))
                        if g.delimiter() == Delimiter::Parenthesis && g.stream().is_empty());
                    if flags.iter().any(|f| ident == f) && !(follows('.') && called) {
                        lines.push(ident.span().start().line);
                    }
                }
                TokenTree::Literal(literal) => {
                    let text = literal.to_string();
                    if flags.iter().any(|f| text.contains(f.as_str())) {
                        lines.push(literal.span().start().line);
                    }
                }
                TokenTree::Punct(_) => {}
            }
        }
    }
    let mut lines = Vec::new();
    let tokens = src
        .parse()
        .unwrap_or_else(|e| panic!("unlexable source: {e}"));
    walk(tokens, flags, &mut lines);
    lines
}

#[test]
fn only_the_definition_and_the_envelope_name_an_authority_flag() {
    let flags = flags();
    assert_eq!(flags.len(), 5, "{flags:?}");
    let mut crates: Vec<_> = std::fs::read_dir(root().join("crates"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    crates.push(root().join("xtask"));
    let (mut count, mut defined, mut hits) = (0, 0, Vec::new());
    for part in ["src", "examples", "benches"] {
        for file in crates.iter().flat_map(|dir| files(&dir.join(part), ".rs")) {
            let path = file.strip_prefix(root()).unwrap().to_str().unwrap();
            let lines = named(&read(&file), &flags);
            count += 1;
            if path == DEFINITION {
                defined = lines.len();
            } else if !may_name_flags(path, EMITTER) {
                hits.extend(lines.iter().map(|line| format!("{path}:{line}")));
            }
        }
    }
    println!("{count} Rust files read, {} name a flag", hits.len());
    assert!(count > 300, "the scan reached {count} files only");
    assert!(
        defined >= flags.len(),
        "the definition is seen {defined} times"
    );
    assert!(hits.is_empty(), "INV-WAR-1, a flag is named here: {hits:?}");
}

#[test]
fn a_planted_flag_is_seen_in_forl_warrant_and_reading_one_is_not() {
    let flags = flags();
    for flag in &flags {
        for planted in [
            format!("\nconst A: &str = \"{flag}\";"),
            format!("\nconst A: &str = r#\"{{\"{flag}\": true}}\"#;"),
            format!("\nstruct Receipt {{ {flag}: bool }}"),
            format!("\nfn f(x: &mut X) {{ x.{flag} = true; }}"),
            format!("\nfn {flag}() -> bool {{ true }}"),
        ] {
            assert_eq!(named(&planted, &flags), [2], "{planted}");
        }
        for honest in [
            format!("//! `{flag}` is false.\n/// `{flag}` too.\nfn f() {{}} // {flag}"),
            format!("fn f(x: &X) -> bool {{ x.no_authority().{flag}() }}"),
        ] {
            assert!(named(&honest, &flags).is_empty(), "{honest}");
        }
    }
    for (path, m0, m1) in [
        ("crates/forl-warrant/src/check.rs", false, false),
        ("crates/forl-cli/src/envelope.rs", true, false),
        ("crates/forl-cli/src/envelope/json.rs", true, false),
        ("crates/forl-cli/src/envelope_spoof.rs", false, false),
        ("crates/forl-surface/src/envelope/mod.rs", false, true),
        (DEFINITION, true, true),
    ] {
        assert_eq!(may_name_flags(path, "forl-cli"), m0, "{path} at M0");
        assert_eq!(may_name_flags(path, "forl-surface"), m1, "{path} from M1");
    }
}
