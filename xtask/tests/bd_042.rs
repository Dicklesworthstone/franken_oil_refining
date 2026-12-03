//! BD-042 (`L-3` / `INV-RT-03`, `L-3-E`, `INV-TIME-06`) tests for `xtask check-caps`.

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
        "bd_042-{}-{}-{tag}",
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

/// Create a real Cargo workspace fixture under `dir` with `registries/crates.toml` copied from
/// the live repo and a list of `(crate_name, extra_deps_toml, lib_rs_source)` members.
fn make_workspace(dir: &Path, members: &[(&str, &str, &str)]) {
    std::fs::create_dir_all(dir.join("registries")).unwrap();
    std::fs::copy(
        repo_root().join("registries/crates.toml"),
        dir.join("registries/crates.toml"),
    )
    .unwrap();
    let member_list: Vec<String> = members
        .iter()
        .map(|(name, _, _)| format!("\"crates/{name}\""))
        .collect();
    std::fs::write(
        dir.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
            member_list.join(", ")
        ),
    )
    .unwrap();
    for (name, extra_deps, src) in members {
        let cdir = dir.join("crates").join(name);
        std::fs::create_dir_all(cdir.join("src")).unwrap();
        std::fs::write(
            cdir.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{extra_deps}\n"
            ),
        )
        .unwrap();
        std::fs::write(cdir.join("src/lib.rs"), src).unwrap();
    }
}

#[test]
fn honest_k_closure_and_live_workspace_pass_check_caps() {
    let out = xtask(&["check-caps", "--root", repo_root().to_str().unwrap()]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "live workspace check-caps failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!String::from_utf8_lossy(&out.stderr).contains("FORL-REF"));
    let rows = parse_jsonl(&out);
    let header = rows
        .iter()
        .find(|r| r["kind"] == "header")
        .expect("header row");
    assert!(
        header["k_crates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "forl-balance"),
        "expected K crates scanned: {header}"
    );
    assert!(
        header["targets"].as_array().unwrap().len() >= 2,
        "expected both native targets checked: {header}"
    );
}

#[test]
fn planted_direct_and_transitive_asupersync_in_k_closure_fail_l3_with_path() {
    // Planted 1: K crate `forl-balance` depends TRANSITIVELY on `asupersync` through a
    // convenience crate `helper-conv` (BD-042 §58.8 failure mode).
    let w = work_dir("transitive_asupersync");
    make_workspace(
        &w,
        &[
            ("asupersync", "", "pub struct Cx;\n"),
            (
                "helper-conv",
                "asupersync = { path = \"../asupersync\" }\n",
                "pub use asupersync::Cx;\n",
            ),
            (
                "forl-balance",
                "helper-conv = { path = \"../helper-conv\" }\n",
                "pub fn pure_mass(x: i64) -> i64 { x }\n",
            ),
        ],
    );
    let out = xtask(&[
        "check-caps",
        "--root",
        w.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(out.status.code(), Some(8));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.contains("FORL-REF"));
    let rows = parse_jsonl(&out);
    let finding = rows
        .iter()
        .find(|r| r["kind"] == "finding" && r["rule"] == "L-3" && r["crate"] == "forl-balance")
        .expect("expected L-3 transitive finding");
    let path: Vec<&str> = finding["path"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(path, vec!["forl-balance", "helper-conv", "asupersync"]);
}

#[test]
fn k_public_signature_naming_cx_fails_l3() {
    let w = work_dir("k_pub_cx");
    make_workspace(
        &w,
        &[(
            "forl-balance",
            "",
            "pub struct Cx;\npub fn step(_cx: &Cx) -> i64 { 0 }\n",
        )],
    );
    let out = xtask(&[
        "check-caps",
        "--root",
        w.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(out.status.code(), Some(8));
    let rows = parse_jsonl(&out);
    assert!(
        rows.iter()
            .any(|r| r["kind"] == "finding" && r["rule"] == "L-3" && r["crate"] == "forl-balance"),
        "expected K public Cx signature L-3 finding: {rows:?}"
    );
}

#[test]
fn e_layer_direct_spawn_and_fs_fail_and_forl_runtime_passes() {
    // Planted E crate calling std::thread::spawn and std::fs::read directly -> exit 8, L-3-E.
    let w_bad = work_dir("e_direct_io_spawn");
    make_workspace(
        &w_bad,
        &[(
            "forl-world",
            "",
            "use std::fs as disk;\n\
             pub fn rogue_io() { let _ = disk::read_to_string(\"a\"); }\n\
             pub fn rogue_spawn() { let _ = std::thread::spawn(|| 1u8); }\n",
        )],
    );
    let o_bad = xtask(&[
        "check-caps",
        "--root",
        w_bad.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(o_bad.status.code(), Some(8));
    let rows = parse_jsonl(&o_bad);
    assert!(rows.iter().any(|r| {
        r["rule"] == "L-3-E"
            && r["crate"] == "forl-world"
            && r["symbol"].as_str().unwrap_or("").contains("std::fs")
    }));
    assert!(rows.iter().any(|r| {
        r["rule"] == "L-3-E"
            && r["crate"] == "forl-world"
            && r["symbol"]
                .as_str()
                .unwrap_or("")
                .contains("std::thread::spawn")
    }));

    // Honest control: E crate calling forl-runtime API passes exit 0.
    let w_ok = work_dir("e_honest_runtime");
    make_workspace(
        &w_ok,
        &[
            ("forl-runtime", "", "pub fn run_step() -> u64 { 1 }\n"),
            (
                "forl-world",
                "forl-runtime = { path = \"../forl-runtime\" }\n",
                "pub fn step() -> u64 { forl_runtime::run_step() }\n",
            ),
        ],
    );
    let o_ok = xtask(&[
        "check-caps",
        "--root",
        w_ok.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(
        o_ok.status.code(),
        Some(0),
        "honest E crate should pass: {}",
        String::from_utf8_lossy(&o_ok.stderr)
    );
}

#[test]
fn inv_time_06_scopes_i_ii_iii_alias_and_supervision_control() {
    // 1. Scope (i) K crate with aliased `use std::time::SystemTime as T; T::now()` -> exit 8.
    let w_k = work_dir("time_scope_k_alias");
    make_workspace(
        &w_k,
        &[(
            "forl-balance",
            "",
            "use std::time::SystemTime as T;\npub fn stamp() { let _ = T::now(); }\n",
        )],
    );
    let o_k = xtask(&[
        "check-caps",
        "--root",
        w_k.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(o_k.status.code(), Some(8));
    let rows_k = parse_jsonl(&o_k);
    assert!(rows_k.iter().any(|r| {
        r["rule"] == "INV-TIME-06" && r["scope"].as_str().unwrap_or("").starts_with("(i)")
    }));

    // 2. Scope (ii) forl-clock with `std::time::Instant::now()` -> exit 8.
    let w_clk = work_dir("time_scope_clock");
    make_workspace(
        &w_clk,
        &[(
            "forl-clock",
            "",
            "pub fn tick() { let _ = std::time::Instant::now(); }\n",
        )],
    );
    let o_clk = xtask(&[
        "check-caps",
        "--root",
        w_clk.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(o_clk.status.code(), Some(8));
    let rows_clk = parse_jsonl(&o_clk);
    assert!(rows_clk.iter().any(|r| {
        r["rule"] == "INV-TIME-06" && r["scope"].as_str().unwrap_or("").starts_with("(ii)")
    }));

    // 3. Scope (iii) E module tagged C1 calling aliased `forl_runtime::Cx as R; R::now()` -> exit 8.
    let w_c1 = work_dir("time_scope_c1_tag");
    make_workspace(
        &w_c1,
        &[(
            "forl-world",
            "",
            "//! @forl-determinism: C1\n\
             pub mod rt { pub struct Cx; impl Cx { pub fn now() -> u64 { 0 } } }\n\
             use rt::Cx as R;\n\
             pub fn bad() -> u64 { R::now() }\n",
        )],
    );
    let o_c1 = xtask(&[
        "check-caps",
        "--root",
        w_c1.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(o_c1.status.code(), Some(8));
    let rows_c1 = parse_jsonl(&o_c1);
    assert!(rows_c1.iter().any(|r| {
        r["rule"] == "INV-TIME-06" && r["scope"].as_str().unwrap_or("").starts_with("(iii)")
    }));

    // 4. Honest control: `Instant::now()` in `forl-runtime` supervision passes; untagged E
    //    module is explicitly reported in `untagged_e_modules`, not silently dropped.
    let w_ctrl = work_dir("time_supervision_control");
    make_workspace(
        &w_ctrl,
        &[
            (
                "forl-runtime",
                "",
                "pub fn supervise() { let _ = std::time::Instant::now(); }\n",
            ),
            ("forl-world", "", "pub fn untagged_step() -> u64 { 1 }\n"),
        ],
    );
    let o_ctrl = xtask(&[
        "check-caps",
        "--root",
        w_ctrl.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(
        o_ctrl.status.code(),
        Some(0),
        "forl-runtime supervision should pass: {}",
        String::from_utf8_lossy(&o_ctrl.stderr)
    );
    let rows_ctrl = parse_jsonl(&o_ctrl);
    let header = rows_ctrl.iter().find(|r| r["kind"] == "header").unwrap();
    assert!(
        header["untagged_e_modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "crates/forl-world/src/lib.rs"),
        "untagged E module must be reported in header: {header}"
    );
}

#[test]
fn check_caps_exit_codes_69_7_no_forl_ref() {
    // Exit 5: unreadable root.
    let w = work_dir("exits");
    let o5 = xtask(&["check-caps", "--root", w.join("missing").to_str().unwrap()]);
    assert_eq!(o5.status.code(), Some(5));
    assert!(!String::from_utf8_lossy(&o5.stderr).contains("FORL-REF"));

    // Exit 2: malformed module determinism tag.
    let w2 = work_dir("malformed_tag");
    make_workspace(
        &w2,
        &[(
            "forl-world",
            "",
            "//! @forl-determinism: C99\npub fn x() {}\n",
        )],
    );
    let o2 = xtask(&[
        "check-caps",
        "--root",
        w2.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(o2.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&o2.stderr).contains("FORL-REF"));

    // Exit 6: conflicting determinism tags on the same file.
    let w6 = work_dir("ambiguous_tag");
    make_workspace(
        &w6,
        &[(
            "forl-world",
            "",
            "//! @forl-determinism: C0\n//! @forl-determinism: C1\npub fn x() {}\n",
        )],
    );
    let o6 = xtask(&[
        "check-caps",
        "--root",
        w6.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(o6.status.code(), Some(6));
    assert!(!String::from_utf8_lossy(&o6.stderr).contains("FORL-REF"));

    // Exit 2: unknown CLI flag.
    let bad = xtask(&["check-caps", "--unknown-flag"]);
    assert_eq!(bad.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&bad.stderr).contains("FORL-REF"));

    // Exit 6: duplicate crate name under crates/ detected BEFORE cargo metadata.
    let w_dup = work_dir("dup_crate_dir");
    make_workspace(&w_dup, &[("forl-balance", "", "pub fn ok() {}\n")]);
    let dup = w_dup.join("crates/forl-balance-dup");
    std::fs::create_dir_all(dup.join("src")).unwrap();
    std::fs::write(
        dup.join("Cargo.toml"),
        "[package]\nname = \"forl-balance\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(dup.join("src/lib.rs"), "pub fn ok() {}\n").unwrap();
    let o_dup = xtask(&[
        "check-caps",
        "--root",
        w_dup.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(o_dup.status.code(), Some(6));
    assert!(!String::from_utf8_lossy(&o_dup.stderr).contains("FORL-REF"));
}

#[test]
fn check_caps_catches_post_fn_alias_qself_and_field_cx_now() {
    // 1. Post-fn `use std as s;` trying to evade L-3-E `std::fs::read` + `#![forbid]` before `// @forl-determinism: C1` + `self.cx.now()` + `<std::time::SystemTime>::now()`.
    let w = work_dir("evasion_hardening");
    make_workspace(
        &w,
        &[(
            "forl-world",
            "",
            "#![forbid(unsafe_code)]\n\
             // @forl-determinism: C1\n\
             pub fn rogue_fs() { let _ = s::fs::read(\"a\"); }\n\
             pub fn qself_time() { let _ = <std::time::SystemTime>::now(); }\n\
             pub struct Hold<T> { pub cx: T }\n\
             impl<T> Hold<T> {\n\
                 pub fn bad_field(&self) where T: FakeNow { let _ = (&self.cx).now(); }\n\
             }\n\
             pub trait FakeNow { fn now(&self) -> u64; }\n\
             use std as s;\n",
        )],
    );
    let out = xtask(&[
        "check-caps",
        "--root",
        w.to_str().unwrap(),
        "--target",
        "aarch64-apple-darwin",
    ]);
    assert_eq!(out.status.code(), Some(8));
    let rows = parse_jsonl(&out);
    assert!(
        rows.iter()
            .any(|r| r["rule"] == "L-3-E" && r["symbol"].as_str().unwrap_or("").contains("std::fs")),
        "post-fn `use std as s` must not evade L-3-E: {rows:?}"
    );
    assert!(
        rows.iter().any(|r| {
            r["rule"] == "INV-TIME-06"
                && r["symbol"]
                    .as_str()
                    .unwrap_or("")
                    .contains("SystemTime::now")
        }),
        "QSelf `<std::time::SystemTime>::now()` must be caught: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r["rule"] == "INV-TIME-06" && r["symbol"] == "_.cx.now()"),
        "field receiver `self.cx.now()` must be caught: {rows:?}"
    );
}
