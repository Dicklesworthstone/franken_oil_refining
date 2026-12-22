//! BD-021 tests: the workspace skeleton, toolchain pin, `$BUILD_SSD` target dir, one asupersync id, the L-11
//! unsafe-clause lint and the receipt schema. Run: `cargo test -p xtask --test bd_021`.
//!
//! - Fixtures live under `tests/fixtures/bd_021/` and are never modified. A fixture that cargo must resolve (which
//!   writes a `Cargo.lock`) is copied first into a fresh directory under `CARGO_TARGET_TMPDIR`.
//! - Every check runs the real `xtask` binary or the real `cargo`; nothing is mocked.
//! - Each test prints a JSON log line (`bead`, `test`, `step`, `exit`, `detail`) so a failing run can be diagnosed
//!   from its output alone.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const WK0_CRATES: &[&str] = &[
    "forl-types",
    "forl-registry",
    "forl-runtime",
    "forl-store",
    "forl-src",
];
/// Every crate `registries/crates.toml` declares whose directory exists, plus xtask. Reading the registry keeps a new
/// crate from making this list stale. A crate directory that the registry does not declare still fails the comparison
/// with `cargo metadata`.
fn workspace_members() -> Vec<String> {
    let r = root();
    let text = std::fs::read_to_string(r.join("registries/crates.toml")).unwrap();
    let doc: toml::Table = toml::from_str(&text).unwrap();
    doc["crate"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["name"].as_str().unwrap().to_owned())
        .filter(|name| r.join("crates").join(name).is_dir())
        .chain(["xtask".to_owned()])
        .collect()
}

const ISLANDS: &[&str] = &["surfaces/mcp", "workers", "annex/gymnasium"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .to_path_buf()
}

fn fixture(rel: &str) -> PathBuf {
    root().join("tests/fixtures/bd_021").join(rel)
}

fn log(test: &str, step: &str, exit: Option<i32>, detail: Value) {
    println!(
        "{}",
        json!({"bead": "BD-021", "test": test, "step": step, "exit": exit, "detail": detail})
    );
}

fn xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(root())
        .output()
        .expect("run xtask")
}

fn stdout_json(o: &Output) -> Value {
    let text = String::from_utf8_lossy(&o.stdout);
    let last = text
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with('{'))
        .unwrap_or("null");
    serde_json::from_str(last).unwrap_or(Value::Null)
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

/// A fresh, empty scratch directory for this test (never deleted; it lives in the build's target directory).
fn scratch(test: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "bd_021-{test}-{}-{nanos}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for e in std::fs::read_dir(from).expect("read fixture dir") {
        let e = e.expect("dir entry");
        let target = to.join(e.file_name());
        if e.path().is_dir() {
            copy_dir(&e.path(), &target);
        } else {
            std::fs::copy(e.path(), &target).expect("copy fixture file");
        }
    }
}

fn findings(report: &Value) -> Vec<Value> {
    report["findings"].as_array().cloned().unwrap_or_default()
}

#[test]
fn one_asupersync_id_honest() {
    let manifest = root().join("Cargo.toml");
    let o = xtask(&[
        "check",
        "one-asupersync",
        "--manifest-path",
        manifest.to_str().unwrap(),
    ]);
    let r = stdout_json(&o);
    log(
        "one_asupersync_id_honest",
        "check",
        o.status.code(),
        r.clone(),
    );
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let ids = r["asupersync"].as_array().expect("asupersync ids");
    assert_eq!(ids.len(), 1, "exactly one asupersync package id: {ids:?}");
    assert_eq!(ids[0]["version"], "0.7.0");
    assert!(
        xtask::one_id::CRATES_IO.contains(&ids[0]["source"].as_str().unwrap()),
        "{ids:?}"
    );
    assert_eq!(r["namers"], json!(["forl-runtime"]));
    assert!(
        !r["enabled_features"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f == "sqlite")
    );
}

#[test]
fn two_asupersync_ids_planted() {
    let dir = scratch("dup");
    copy_dir(&fixture("dup_asupersync"), &dir);
    let manifest = dir.join("Cargo.toml");
    let o = xtask(&[
        "check",
        "one-asupersync",
        "--manifest-path",
        manifest.to_str().unwrap(),
    ]);
    let r = stdout_json(&o);
    log(
        "two_asupersync_ids_planted",
        "check",
        o.status.code(),
        r.clone(),
    );
    assert_eq!(o.status.code(), Some(8), "{}", stderr(&o));
    let ids: Vec<String> = r["asupersync"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(ids.len(), 2, "{ids:?}");
    let problems: Vec<String> = r["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap_or_default().to_string())
        .collect();
    for id in &ids {
        assert!(
            problems.iter().any(|p| p.contains(id.as_str())),
            "both ids are named: {problems:?}"
        );
    }
}

#[test]
fn target_dir_from_build_ssd() {
    use xtask::target_dir::{SUBDIR, TargetDirError, derive};
    let base = scratch("build_ssd");
    let got = derive(Some(base.as_os_str())).expect("derives under a writable BUILD_SSD");
    assert!(
        got.starts_with(&base) && got.ends_with(SUBDIR),
        "{}",
        got.display()
    );
    assert_eq!(derive(None), Err(TargetDirError::Unset));
    assert_eq!(derive(Some("".as_ref())), Err(TargetDirError::Empty));
    assert_eq!(
        derive(Some("relative/dir".as_ref())).unwrap_err().name(),
        "build_ssd_not_absolute"
    );
    assert_eq!(
        derive(Some(base.join("absent").as_os_str()))
            .unwrap_err()
            .name(),
        "build_ssd_missing"
    );

    // The binary refuses by name with no fallback, and agrees with the shell derivation.
    let unset = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("target-dir")
        .env_remove("BUILD_SSD")
        .output()
        .unwrap();
    log(
        "target_dir_from_build_ssd",
        "xtask unset",
        unset.status.code(),
        json!(stderr(&unset)),
    );
    assert_eq!(unset.status.code(), Some(2));
    assert!(stderr(&unset).contains("build_ssd_unset") && unset.stdout.is_empty());
    let set = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("target-dir")
        .env("BUILD_SSD", &base)
        .output()
        .unwrap();
    assert_eq!(set.status.code(), Some(0));
    let from_bin = String::from_utf8_lossy(&set.stdout).trim().to_string();
    let script = root().join("scripts/env/forl_cargo_env.sh");
    let sh = Command::new("sh")
        .arg(&script)
        .env("BUILD_SSD", &base)
        .output()
        .unwrap();
    let from_sh = String::from_utf8_lossy(&sh.stdout).trim().to_string();
    log(
        "target_dir_from_build_ssd",
        "agree",
        sh.status.code(),
        json!({"xtask": from_bin, "sh": from_sh}),
    );
    assert_eq!(sh.status.code(), Some(0));
    assert_eq!(
        from_bin, from_sh,
        "xtask and scripts/env/forl_cargo_env.sh must derive the same path"
    );
    let sh_unset = Command::new("sh")
        .arg(&script)
        .env_remove("BUILD_SSD")
        .output()
        .unwrap();
    assert_eq!(sh_unset.status.code(), Some(2));
    assert!(stderr(&sh_unset).contains("build_ssd_unset") && sh_unset.stdout.is_empty());
}

#[test]
fn no_hardcoded_volume_paths() {
    let (hits, n, how) = xtask::tree::scan_volume_paths(&root());
    log(
        "no_hardcoded_volume_paths",
        "scan",
        None,
        json!({"files": n, "listing": how, "hits": hits.len()}),
    );
    assert!(n > 0, "the scan saw no files");
    assert!(hits.is_empty(), "hardcoded volume paths: {hits:?}");

    // The scan is live: a planted path is found (the pattern is assembled so this file stays clean).
    let dir = scratch("volume_scan");
    let planted = ["CARGO_TARGET_DIR=", "/Vol", "umes/SOMEDISK/build"].concat();
    std::fs::write(dir.join("planted.sh"), format!("export {planted}\n")).unwrap();
    std::fs::write(
        dir.join("research.md"),
        "[csv](sandbox:/mn".to_string() + "t/data/x.csv)\n",
    )
    .unwrap();
    let (hits, _, _) = xtask::tree::scan_volume_paths(&dir);
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].file, "planted.sh");

    // Without git, a tagged cache directory (cargo's CACHEDIR.TAG, e.g. an rch target pool inside the checkout) is
    // build output and is skipped; a tag without the signature is not a cache tag, so its directory is still read.
    let sig = [
        "Signature: 8a477f597d28d172789f06886806bc55",
        "\n# cargo target\n",
    ]
    .concat();
    for (sub, tag) in [
        ("tagged_pool", sig.as_str()),
        ("untagged_pool", "not a cache tag\n"),
    ] {
        let d = dir.join(sub).join("tmp");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(dir.join(sub).join("CACHEDIR.TAG"), tag).unwrap();
        std::fs::write(d.join("left_over.sh"), format!("export {planted}\n")).unwrap();
    }
    // rch's own work directories and the root .gitignore's plain directory patterns are skipped as git would skip
    // them; an anchored pattern skips only its root path, and a wildcard pattern is left to git.
    std::fs::write(
        dir.join(".gitignore"),
        "**/node_modules/\n/build_out/\ncache_x/\nwild_*/\n",
    )
    .unwrap();
    for sub in [
        ".rch-target-w1-pool-abc/tmp",
        "node_modules/pkg",
        "build_out",
        "sub/build_out",
        "sub/cache_x",
        "wild_1",
    ] {
        let d = dir.join(sub);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("left_over.sh"), format!("export {planted}\n")).unwrap();
    }
    let (hits, _, how) = xtask::tree::scan_volume_paths(&dir);
    assert_eq!(how, "tree walk");
    let mut files: Vec<_> = hits.iter().map(|h| h.file.clone()).collect();
    files.sort();
    assert_eq!(
        files,
        [
            "planted.sh",
            "sub/build_out/left_over.sh",
            "untagged_pool/tmp/left_over.sh",
            "wild_1/left_over.sh"
        ],
        "{hits:?}"
    );
}

#[test]
fn toolchain_pin() {
    let text = std::fs::read_to_string(root().join("rust-toolchain.toml")).unwrap();
    let channel = text
        .lines()
        .find_map(|l| {
            l.trim()
                .strip_prefix("channel")
                .and_then(|r| r.trim().strip_prefix('='))
        })
        .map(|v| v.trim().trim_matches('"').to_string());
    log("toolchain_pin", "read", None, json!(channel));
    assert_eq!(channel.as_deref(), Some("nightly-2026-08-31"));
    assert!(text.contains("PROVISIONAL until G-SUB-RESOLVE (BD-281)"));
}

#[test]
fn layout_and_forbid_unsafe() {
    let r = root();
    for name in WK0_CRATES {
        let dir = r.join("crates").join(name);
        let contract = std::fs::read_to_string(dir.join("CONTRACT.md")).unwrap_or_default();
        for section in ["## Charter", "## API", "## Invariants", "## Budget"] {
            assert!(
                contract.contains(section),
                "{name}/CONTRACT.md lacks {section}"
            );
        }
        let lib = std::fs::read_to_string(dir.join("src/lib.rs")).unwrap();
        let f = xtask::unsafe_lint::check_source(name, "src/lib.rs", &lib, true).unwrap();
        assert!(f.is_empty(), "{name}: {f:?}");
    }
    for rootfile in ["xtask/src/lib.rs", "xtask/src/main.rs"] {
        let src = std::fs::read_to_string(r.join(rootfile)).unwrap();
        assert!(
            xtask::unsafe_lint::check_source("xtask", rootfile, &src, true)
                .unwrap()
                .is_empty(),
            "{rootfile}"
        );
    }
    assert!(r.join("xtask/CONTRACT.md").is_file());

    // The WK0 substrate and admitted material crates share the main workspace (ADR-013).
    let o = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(r.join("Cargo.toml"))
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    let meta: Value = serde_json::from_slice(&o.stdout).unwrap();
    let mut names: Vec<String> = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_string())
        .collect();
    names.sort();
    let mut want = workspace_members();
    want.sort();
    log("layout_and_forbid_unsafe", "members", None, json!(names));
    assert_eq!(names, want);
    let manifest = std::fs::read_to_string(r.join("Cargo.toml")).unwrap();
    for island in ISLANDS {
        assert!(
            !r.join(island).exists(),
            "{island} is created by its own bead, not BD-021"
        );
        assert!(
            !manifest.contains(&format!("\"{island}")),
            "{island} must not be a main-workspace member"
        );
    }

    // Planted: a crate root without the attribute fails and is named (L-11).
    let fx = fixture("no_forbid");
    let o = xtask(&["lint", "unsafe", "--root", fx.to_str().unwrap()]);
    let rep = stdout_json(&o);
    log(
        "layout_and_forbid_unsafe",
        "planted no_forbid",
        o.status.code(),
        rep.clone(),
    );
    assert_eq!(o.status.code(), Some(8));
    let f = findings(&rep);
    assert!(
        f.iter()
            .any(|x| x["crate"] == "forl-noforbid" && x["rule"] == "forbid_unsafe_code_missing"),
        "{f:?}"
    );
}

#[test]
fn only_runtime_names_asupersync() {
    let r = root();
    for name in workspace_members() {
        let dir = if name == "xtask" {
            r.join("xtask")
        } else {
            r.join("crates").join(&name)
        };
        let m = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        let names_it = m.lines().any(|l| l.trim_start().starts_with("asupersync"));
        assert_eq!(
            names_it,
            name == "forl-runtime",
            "{name}: only forl-runtime may name asupersync (L-4)"
        );
    }
    let root_manifest = std::fs::read_to_string(r.join("Cargo.toml")).unwrap();
    let pin = root_manifest
        .lines()
        .find(|l| l.starts_with("asupersync"))
        .expect("workspace pin");
    assert!(
        pin.contains("version = \"=0.7.0\"") && pin.contains("default-features = false"),
        "{pin}"
    );
    assert!(!pin.contains("sqlite"), "{pin}");
    assert!(
        !root_manifest
            .lines()
            .any(|l| l.trim_start().starts_with("[patch")),
        "no [patch] at WK0"
    );
    log(
        "only_runtime_names_asupersync",
        "manifests",
        None,
        json!(pin),
    );
}

#[test]
fn unsafe_lint_variants_planted() {
    let cases = [
        ("deny", "forl-deny", "deny_is_not_forbid", "src/lib.rs", 1),
        (
            "cfg_attr",
            "forl-cfgattr",
            "forbid_behind_cfg_attr",
            "src/lib.rs",
            1,
        ),
        (
            "allow_item",
            "forl-allowitem",
            "unsafe_code_allowed",
            "src/lib.rs",
            4,
        ),
        (
            "bin_root",
            "forl-binroot",
            "forbid_unsafe_code_missing",
            "src/bin/tool.rs",
            1,
        ),
    ];
    for (dir, krate, rule, file, line) in cases {
        let fx = fixture(&format!("lint_variants/{dir}"));
        let o = xtask(&["lint", "unsafe", "--root", fx.to_str().unwrap()]);
        let rep = stdout_json(&o);
        log(
            "unsafe_lint_variants_planted",
            dir,
            o.status.code(),
            rep.clone(),
        );
        assert_eq!(o.status.code(), Some(8), "{dir}: {}", stderr(&o));
        let f = findings(&rep);
        assert!(
            f.iter().any(|x| x["crate"] == krate
                && x["rule"] == rule
                && x["file"] == file
                && x["line"] == line),
            "{dir}: {f:?}"
        );
        assert!(
            stderr(&o).contains(&format!("{krate} {file}:{line} {rule}")),
            "{dir}: {}",
            stderr(&o)
        );
    }
    // The honest workspace passes, and the lint saw every package.
    let o = xtask(&["lint", "unsafe"]);
    let rep = stdout_json(&o);
    log(
        "unsafe_lint_variants_planted",
        "honest",
        o.status.code(),
        rep.clone(),
    );
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    for name in workspace_members() {
        assert!(
            rep["crates"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c.as_str() == Some(name.as_str())),
            "{name} not linted"
        );
    }
}

#[test]
fn unsafe_lint_new_crate() {
    let fx = fixture("new_crate");
    let o = xtask(&["lint", "unsafe", "--root", fx.to_str().unwrap()]);
    let rep = stdout_json(&o);
    log(
        "unsafe_lint_new_crate",
        "lint",
        o.status.code(),
        rep.clone(),
    );
    assert_eq!(o.status.code(), Some(8));
    let f = findings(&rep);
    assert!(!f.is_empty());
    assert!(
        f.iter().all(|x| x["crate"] == "forl-qty"),
        "only the new crate is named: {f:?}"
    );
    assert!(f.iter().any(|x| x["rule"] == "forbid_unsafe_code_missing"));
}

#[test]
fn unsafe_lint_exit_codes() {
    // Unparseable crate root: exit 2.
    let fx = fixture("lint_variants/unparseable");
    let o = xtask(&["lint", "unsafe", "--root", fx.to_str().unwrap()]);
    let rep = stdout_json(&o);
    log(
        "unsafe_lint_exit_codes",
        "unparseable",
        o.status.code(),
        rep.clone(),
    );
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    assert_eq!(rep["unparseable"][0]["rule"], "crate_root_unparseable");

    // Unreadable crate root: exit 5. The root path is a directory, which no read can open (this holds even for root).
    let dir = scratch("unreadable");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"forl-unreadable\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\npath = \"src/lib.rs\"\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("src/lib.rs")).unwrap();
    let o = xtask(&["lint", "unsafe", "--root", dir.to_str().unwrap()]);
    let rep = stdout_json(&o);
    log(
        "unsafe_lint_exit_codes",
        "unreadable",
        o.status.code(),
        rep.clone(),
    );
    assert_eq!(o.status.code(), Some(5), "{}", stderr(&o));
    assert_eq!(rep["unreadable"][0]["rule"], "crate_root_unreadable");
}

#[test]
fn receipt_schema() {
    let honest = fixture("receipts/honest.jsonl");
    let o = xtask(&["receipt", "validate", honest.to_str().unwrap()]);
    log(
        "receipt_schema",
        "honest fixture",
        o.status.code(),
        stdout_json(&o),
    );
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));

    let planted = fixture("receipts/missing_lockfile_digest.jsonl");
    let o = xtask(&["receipt", "validate", planted.to_str().unwrap()]);
    log(
        "receipt_schema",
        "missing lockfile digest",
        o.status.code(),
        json!(stderr(&o)),
    );
    assert_eq!(o.status.code(), Some(8));
    assert!(stderr(&o).contains("lockfile_blake3"), "{}", stderr(&o));

    // Every required field is load-bearing: dropping any one fails validation.
    let line = std::fs::read_to_string(&honest).unwrap();
    let rec: Value = serde_json::from_str(line.trim()).unwrap();
    for k in xtask::receipt::KEYS {
        let mut r = rec.clone();
        r.as_object_mut().unwrap().remove(*k);
        assert!(
            !xtask::receipt::validate(&r).is_empty(),
            "dropping `{k}` must fail"
        );
    }
    for k in xtask::receipt::RUN_KEYS {
        let mut r = rec.clone();
        r["run"].as_object_mut().unwrap().remove(*k);
        assert!(
            !xtask::receipt::validate(&r).is_empty(),
            "dropping `run.{k}` must fail"
        );
    }
}
