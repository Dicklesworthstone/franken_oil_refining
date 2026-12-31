//! The scanner behind the source halves of `xtask lint deps` (BD-023, BD-043.1), one snippet at a time.

use xtask::deps_lint::Formats;
use xtask::deps_source::scan;

fn fmts() -> Formats {
    Formats {
        digest_type: "Digest32".into(),
        digest_home: "forl-types".into(),
        codec_home: "forl-types".into(),
        codec_trait_patterns: vec!["Canonical*".into(), "*Codec".into()],
        receipt_schema_home: "forl-wire".into(),
    }
}

fn io(src: &str) -> Vec<String> {
    scan(src, false, &fmts())
        .expect("parses")
        .io
        .into_iter()
        .map(|h| h.path)
        .collect()
}

#[test]
fn direct_and_aliased_paths() {
    assert_eq!(io("fn f() { let _ = std::fs::read(\"x\"); }"), ["std::fs"]);
    assert_eq!(
        io("use std::fs as f;\nfn g() { let _ = f::read(\"x\"); }"),
        ["std::fs", "std::fs"]
    );
    assert_eq!(
        io("use std::io;\nfn g() { let _ = io::stdin(); }"),
        ["std::io::stdin"]
    );
    assert_eq!(
        io("fn g() { let _ = ::std::net::TcpStream::connect(\"a\"); }"),
        ["std::net"]
    );
    assert_eq!(
        io("use std::os::unix::fs::PermissionsExt;"),
        ["std::os::unix::fs"]
    );
    assert_eq!(
        io("fn g() { let _ = std::env::var(\"X\"); }"),
        ["std::env::var"]
    );
}

#[test]
fn globs_and_macros() {
    assert_eq!(io("use std::io::*;"), ["std::io::*"]);
    assert!(io("use std::collections::*;").is_empty());
    assert_eq!(
        io("fn g() { let _ = format!(\"{:?}\", std::fs::read(\"x\")); }"),
        ["std::fs"]
    );
    assert_eq!(io("fn g() { println!(\"hi\"); }"), ["println!"]);
}

#[test]
fn test_code_rules() {
    // embedding is allowed in tests; printing and env are not counted there, files still are
    assert!(io("#[cfg(test)]\nmod t { const B: &[u8] = include_bytes!(\"f.bin\"); #[test] fn a() { println!(\"x\"); } }").is_empty());
    assert_eq!(
        io("#[cfg(test)]\nmod t { #[test] fn a() { let _ = std::fs::read(\"f\"); } }"),
        ["std::fs"]
    );
    assert!(
        scan("fn a() { println!(\"x\"); }", true, &fmts())
            .expect("parses")
            .io
            .is_empty()
    );
}

#[test]
fn clean_s0_code_passes() {
    assert!(io("use std::collections::BTreeMap;\nuse std::io::Read;\npub fn f(m: &BTreeMap<u8, u8>) -> usize { m.len() }").is_empty());
}

#[test]
fn format_declarations() {
    let s = scan("pub struct Digest32([u8; 32]);\npub trait CanonicalEncode {}\npub trait WireCodec {}\npub trait Encode {}\nimpl CanonicalEncode for u8 {}", false, &fmts()).expect("parses");
    let items: Vec<&str> = s.formats.iter().map(|d| d.item.as_str()).collect();
    assert_eq!(items, ["Digest32", "CanonicalEncode", "WireCodec"]);
}

#[test]
fn domain_tags() {
    let s = scan("pub const S: &str = \"forl.receipt.v1\";\nconst N: &str = \"forl.x\";\nstatic T: &str = \"forl.a_b.v12\";", false, &fmts()).expect("parses");
    let tags: Vec<&str> = s.domain_tags.iter().map(|d| d.item.as_str()).collect();
    assert_eq!(tags, ["forl.receipt.v1", "forl.a_b.v12"]);
}

#[test]
fn a_path_into_fs_qty_is_found_however_it_is_written() {
    let lines = |src: &str| -> Vec<usize> {
        let names = scan(src, false, &fmts()).expect("parses").names;
        let found = names.into_iter().filter(|(name, _)| name == "fs_qty");
        found.map(|(_, line)| line).collect()
    };
    assert_eq!(lines("fn f(t: fs_qty::Temperature) {}"), [1]);
    assert_eq!(lines("\nuse fs_qty as q;"), [2]);
    // Under another name, through another crate, in raw spelling, and inside a macro or an attribute it is the same crate.
    assert_eq!(
        lines("use fs_qty::Pressure as P;\nfn f() { P::new(1.0); }"),
        [1, 2]
    );
    for src in [
        "use forl_qty::fs_qty::Qty;",
        "use forl_qty::fs_qty;",
        "fn f(t: forl_qty::fs_qty::Temperature) {}",
        "fn f(t: r#fs_qty::Temperature) {}",
        "extern crate fs_qty as q;",
        "fn f() { m!(fs_qty::Density::new(1.0)); }",
        "#[derive(fs_qty::Unit)] struct S;",
        "mod a { use other::x as fs_qty; } fn f(t: fs_qty::Temperature) {}",
    ] {
        assert_eq!(lines(src), [1], "{src}");
    }
    // A name alone, a text and a comment are no paths.
    assert!(
        lines("// fs_qty::Density\nfn f(fs_qty: u8) { g(fs_qty, \"fs_qty::Density\"); }")
            .is_empty()
    );
}
