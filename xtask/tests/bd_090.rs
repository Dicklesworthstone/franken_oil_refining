//! BD-090 (`L-8` `xtask check-libm`) tests: platform transcendentals, `powi`, `HashMap`/`HashSet`,
//! `fs_math::det::*` / `sqrt` / `BTreeMap` honest controls, module tagging, and §69.7 exit codes.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn work_dir(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "bd_090-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&d).expect("mkdir work_dir");
    d
}

fn xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("run xtask")
}

fn parse_jsonl(out: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid JSONL line"))
        .collect()
}

fn make_fixture(dir: &Path, krate: &str, src: &str) {
    std::fs::create_dir_all(dir.join("registries")).unwrap();
    std::fs::copy(
        repo_root().join("registries/crates.toml"),
        dir.join("registries/crates.toml"),
    )
    .unwrap();
    let cdir = dir.join("crates").join(krate);
    std::fs::create_dir_all(cdir.join("src")).unwrap();
    std::fs::write(
        cdir.join("Cargo.toml"),
        format!("[package]\nname = \"{krate}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
    )
    .unwrap();
    std::fs::write(cdir.join("src/lib.rs"), src).unwrap();
}

#[test]
fn check_libm_planted_exp_powi_and_hashmap_fail_and_det_sqrt_btreemap_pass() {
    // 1. Planted platform `.exp()` in a C0 module -> exit 8, L-8/libm.
    let w1 = work_dir("planted_exp");
    make_fixture(
        &w1,
        "forl-world",
        "//! @forl-determinism: C0\npub fn bad(x: f64) -> f64 { x.exp() }\n",
    );
    let o1 = xtask(&["check-libm", "--root", w1.to_str().unwrap()]);
    assert_eq!(o1.status.code(), Some(8));
    assert!(!String::from_utf8_lossy(&o1.stderr).contains("FORL-REF"));
    let r1 = parse_jsonl(&o1);
    assert!(r1.iter().any(|r| {
        r["kind"] == "finding"
            && r["rule"] == "L-8/libm"
            && r["symbol"] == ".exp()"
            && r["tag"] == "C0"
    }));

    // 2. Planted `.powi()` and `f64::ln` in a K crate -> exit 8, L-8/libm.
    let w2 = work_dir("planted_powi");
    make_fixture(
        &w2,
        "forl-balance",
        "pub fn bad_powi(x: f64) -> f64 { x.powi(3) + f64::ln(x) }\n",
    );
    let o2 = xtask(&["check-libm", "--root", w2.to_str().unwrap()]);
    assert_eq!(o2.status.code(), Some(8));
    let r2 = parse_jsonl(&o2);
    assert!(
        r2.iter()
            .any(|r| r["rule"] == "L-8/libm" && r["symbol"] == ".powi()")
    );
    assert!(
        r2.iter()
            .any(|r| r["rule"] == "L-8/libm" && r["symbol"] == "f64::ln")
    );

    // 3. Planted `HashMap` (even aliased!) in C1 module -> exit 8, L-8/hashmap.
    let w3 = work_dir("planted_hashmap");
    make_fixture(
        &w3,
        "forl-world",
        "//! @forl-determinism: C1\n\
         use std::collections::HashMap as Map;\n\
         pub fn collect_keys(m: &Map<u32, u32>) -> Vec<u32> { m.keys().copied().collect() }\n",
    );
    let o3 = xtask(&["check-libm", "--root", w3.to_str().unwrap()]);
    assert_eq!(o3.status.code(), Some(8));
    let r3 = parse_jsonl(&o3);
    assert!(
        r3.iter()
            .any(|r| r["rule"] == "L-8/hashmap" && r["tag"] == "C1")
    );

    // 4. Honest control: `fs_math::det::exp`, IEEE-exact `.sqrt()`, explicit `.mul_add()`,
    //    and `BTreeMap` in a C1 module pass exit 0!
    let w4 = work_dir("honest_det_btreemap");
    make_fixture(
        &w4,
        "forl-balance",
        "//! @forl-determinism: C1\n\
         use std::collections::BTreeMap;\n\
         pub mod fs_math { pub mod det { pub fn exp(x: f64) -> f64 { x } } }\n\
         pub fn honest(x: f64, m: &BTreeMap<u32, f64>) -> f64 {\n\
             let e = fs_math::det::exp(x);\n\
             let s = e.sqrt().mul_add(2.0, 1.0);\n\
             s + m.values().copied().sum::<f64>()\n\
         }\n",
    );
    let o4 = xtask(&["check-libm", "--root", w4.to_str().unwrap()]);
    assert_eq!(
        o4.status.code(),
        Some(0),
        "honest C1 det/sqrt/BTreeMap failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&o4.stdout),
        String::from_utf8_lossy(&o4.stderr)
    );
}

#[test]
fn check_libm_untagged_non_k_not_linted_and_external_tags_manifest_works() {
    // Untagged E module with HashMap is not linted until tagged via source or `--tags FILE`.
    let w = work_dir("tags_manifest");
    make_fixture(
        &w,
        "forl-world",
        "use std::collections::HashMap;\npub fn scratch(m: &HashMap<u8, u8>) -> usize { m.len() }\n",
    );
    let o_untagged = xtask(&["check-libm", "--root", w.to_str().unwrap()]);
    assert_eq!(o_untagged.status.code(), Some(0));

    let tags_file = w.join("tags.toml");
    std::fs::write(
        &tags_file,
        "[[module]]\npath = \"crates/forl-world/src/lib.rs\"\nclass = \"C1\"\n",
    )
    .unwrap();
    let o_tagged = xtask(&[
        "check-libm",
        "--root",
        w.to_str().unwrap(),
        "--tags",
        tags_file.to_str().unwrap(),
    ]);
    assert_eq!(o_tagged.status.code(), Some(8));
    let rows = parse_jsonl(&o_tagged);
    assert!(
        rows.iter()
            .any(|r| r["rule"] == "L-8/hashmap" && r["tag"] == "C1")
    );
}

#[test]
fn check_libm_exit_codes_69_7_and_live_workspace_clean() {
    // Exit 5: unreadable root.
    let w = work_dir("exits");
    let o5 = xtask(&["check-libm", "--root", w.join("nope").to_str().unwrap()]);
    assert_eq!(o5.status.code(), Some(5));
    assert!(!String::from_utf8_lossy(&o5.stderr).contains("FORL-REF"));

    // Exit 2: malformed tag file.
    let bad_tags = w.join("bad_tags.toml");
    std::fs::write(&bad_tags, "[[module]]\npath = \"a.rs\"\nclass = \"C9\"\n").unwrap();
    let o2 = xtask(&[
        "check-libm",
        "--root",
        repo_root().to_str().unwrap(),
        "--tags",
        bad_tags.to_str().unwrap(),
    ]);
    assert_eq!(o2.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&o2.stderr).contains("FORL-REF"));

    // Exit 6: conflicting tags between source file (C0) and tags manifest (C1).
    let w6 = work_dir("ambiguous_tags");
    make_fixture(
        &w6,
        "forl-world",
        "//! @forl-determinism: C0\npub fn clean() -> u64 { 1 }\n",
    );
    let conflict_tags = w6.join("tags.toml");
    std::fs::write(
        &conflict_tags,
        "[[module]]\npath = \"crates/forl-world/src/lib.rs\"\nclass = \"C1\"\n",
    )
    .unwrap();
    let o6 = xtask(&[
        "check-libm",
        "--root",
        w6.to_str().unwrap(),
        "--tags",
        conflict_tags.to_str().unwrap(),
    ]);
    assert_eq!(o6.status.code(), Some(6));
    assert!(!String::from_utf8_lossy(&o6.stderr).contains("FORL-REF"));

    // Exit 2: K crate trying to escape L-8 by tagging itself C4.
    let w_escape = work_dir("k_escape");
    make_fixture(
        &w_escape,
        "forl-balance",
        "//! @forl-determinism: C4\npub fn x(v: f64) -> f64 { v.exp() }\n",
    );
    let o_esc = xtask(&["check-libm", "--root", w_escape.to_str().unwrap()]);
    assert_eq!(o_esc.status.code(), Some(2));

    // Exit 2: unknown CLI flag.
    let bad = xtask(&["check-libm", "--nope"]);
    assert_eq!(bad.status.code(), Some(2));

    // Inline C1 submodule inside an untagged E crate IS linted; inline C4 submodule inside K crate exits 2.
    let w_sub = work_dir("inline_submod");
    make_fixture(
        &w_sub,
        "forl-world",
        "/// @forl-determinism: C1\npub mod det_kernel {\n    pub fn bad(x: f64) -> f64 { x.sin() }\n}\n",
    );
    let o_sub = xtask(&["check-libm", "--root", w_sub.to_str().unwrap()]);
    assert_eq!(o_sub.status.code(), Some(8));
    let sub_rows = parse_jsonl(&o_sub);
    assert!(
        sub_rows
            .iter()
            .any(|r| r["rule"] == "L-8/libm" && r["symbol"] == ".sin()")
    );

    let w_ksub = work_dir("k_submod_escape");
    make_fixture(
        &w_ksub,
        "forl-balance",
        "/// @forl-determinism: C4\npub mod escape { pub fn bad(x: f64) -> f64 { x.exp() } }\n",
    );
    let o_ksub = xtask(&["check-libm", "--root", w_ksub.to_str().unwrap()]);
    assert_eq!(o_ksub.status.code(), Some(2));

    // Live workspace passes L-8 cleanly (exit 0)!
    let live = xtask(&["check-libm", "--root", repo_root().to_str().unwrap()]);
    assert_eq!(
        live.status.code(),
        Some(0),
        "live workspace check-libm failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&live.stdout),
        String::from_utf8_lossy(&live.stderr)
    );
    assert!(!String::from_utf8_lossy(&live.stderr).contains("FORL-REF"));
}

#[test]
fn check_libm_catches_qself_post_fn_alias_inner_attr_tag_and_typo_toml_key() {
    // 1. `<f64>::exp(x)` QSelf (even when shadowed by `use dummy::exp;`) and post-fn
    //    `use core::f64 as flt; flt::powi(...)` after a multi-line `#![allow(...)]` inner attr.
    let w = work_dir("qself_and_post_fn_alias");
    make_fixture(
        &w,
        "forl-world",
        "#![forbid(unsafe_code)]\n\
         #![allow(\n\
             dead_code,\n\
         )]\n\
         // @forl-determinism: C0\n\
         use dummy::exp;\n\
         pub fn sneaky_qself(x: f64) -> f64 { <f64>::exp(x) }\n\
         pub fn sneaky_alias(x: f64) -> f64 { flt::powi(x, 2) }\n\
         use core::f64 as flt;\n",
    );
    let out = xtask(&["check-libm", "--root", w.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(8));
    let rows = parse_jsonl(&out);
    assert!(
        rows.iter()
            .any(|r| r["rule"] == "L-8/libm" && r["symbol"] == "f64::exp"),
        "expected QSelf <f64>::exp finding: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r["rule"] == "L-8/libm" && r["symbol"] == "core::f64::powi"),
        "expected post-fn alias flt::powi finding: {rows:?}"
    );

    // 2. Typo top-level TOML key `[[modules]]` in `--tags` must fail exit 2 (not silently empty!).
    let typo_tags = w.join("typo_tags.toml");
    std::fs::write(
        &typo_tags,
        "[[modules]]\npath = \"crates/forl-world/src/lib.rs\"\nclass = \"C0\"\n",
    )
    .unwrap();
    let o_typo = xtask(&[
        "check-libm",
        "--root",
        w.to_str().unwrap(),
        "--tags",
        typo_tags.to_str().unwrap(),
    ]);
    assert_eq!(o_typo.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&o_typo.stderr).contains("FORL-REF"));
}
