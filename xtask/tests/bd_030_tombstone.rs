//! BD-030: the `Tick` tombstone scan. `Tick` is a retired name of `SimTimeNs` (ADR-024). It may survive only as the
//! alias record `forl_types::RETIRED_TIME_ALIASES`, never as a Rust identifier. Every Rust source under the
//! workspace's crate roots is lexed with xtask's lexer, so text inside strings and comments (test fixtures, docs) is
//! not a hit. This lives in xtask because S0 crates' tests may not read files (L-2).

use std::path::{Path, PathBuf};
use xtask::lexer::{Tok, lex};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if name == "target" || name.starts_with('.') {
                continue;
            }
            rust_files(&p, out);
        } else if name.ends_with(".rs") {
            out.push(p);
        }
    }
}

fn tick_lines(src: &str) -> Vec<usize> {
    lex(src)
        .unwrap_or_else(|e| panic!("unlexable source: {e:?}"))
        .into_iter()
        .filter(|t| t.tok == Tok::Ident("Tick".to_string()))
        .map(|t| t.line)
        .collect()
}

#[test]
fn tick_survives_only_as_the_retired_alias_record() {
    assert!(
        forl_types::RETIRED_TIME_ALIASES.contains(&("Tick", "SimTimeNs")),
        "the alias record names Tick -> SimTimeNs"
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for dir in ["crates", "xtask", "workers", "surfaces", "annex"] {
        let d = root.join(dir);
        if d.is_dir() {
            rust_files(&d, &mut files);
        }
    }
    let mut hits = Vec::new();
    for f in &files {
        let src =
            std::fs::read_to_string(f).unwrap_or_else(|e| panic!("read {}: {e}", f.display()));
        for line in tick_lines(&src) {
            hits.push(format!(
                "{}:{line}",
                f.strip_prefix(root).unwrap().display()
            ));
        }
    }
    println!(
        "tombstone scan: {} Rust files, {} `Tick` identifier(s)",
        files.len(),
        hits.len()
    );
    assert!(files.len() > 100, "the scan reached the workspace");
    assert!(hits.is_empty(), "`Tick` outside the alias record: {hits:?}");
}

#[test]
fn the_scan_sees_a_planted_identifier_and_ignores_text() {
    let planted =
        "pub struct Tick(i64);\nfn f() -> &'static str { \"Tick\" } // Tick in a comment\n";
    assert_eq!(tick_lines(planted), vec![1]);
    assert!(tick_lines("const A: &str = r#\"pub struct Tick\"#;").is_empty());
}
