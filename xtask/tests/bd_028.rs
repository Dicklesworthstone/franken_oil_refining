//! BD-028: the FrankenSim leaf-closure receipt schema and verifier (`xtask receipt verify-fsleaf`).
//!
//! - **Fixtures.** `tests/fixtures/bd_028/make_fixtures.py` writes cargo test logs, honest manifests and planted
//!   manifests. It computes every verdict itself, from the BD-028 rules, without xtask. These tests require the Rust
//!   verifier to rebuild each honest manifest byte for byte from its rows, and to refuse each planted one with the key
//!   and exit that `planted/cases.json` names.
//! - **Closures and receipts** are built here from the honest manifests, then planted by mutation.
//! - **The binary** is driven for `fsleaf-row`, `fsleaf-checkout` (on real git repositories under
//!   `CARGO_TARGET_TMPDIR`), `fsleaf-write`, `fsleaf-combine` and `verify-fsleaf`.
//!
//! Each test prints JSONL lines `{bead, test, step, exit, detail}` for diagnosis from the log alone.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use xtask::fsleaf::{self, CheckoutFacts, ManifestInput, Problem};
use xtask::receipt::{self, blake3_hex};

const ARM64: &str = "aarch64-unknown-linux-gnu";
const X86: &str = "x86_64-unknown-linux-gnu";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .to_path_buf()
}

fn fixtures() -> PathBuf {
    root().join("tests/fixtures/bd_028")
}

fn log(test: &str, step: &str, exit: Option<i32>, detail: Value) {
    println!(
        "{}",
        json!({"bead": "BD-028", "test": test, "step": step, "exit": exit, "detail": detail})
    );
}

fn load(rel: &str) -> Value {
    let p = fixtures().join(rel);
    let t = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()));
    serde_json::from_str(&t).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn text(rel: &str) -> String {
    std::fs::read_to_string(fixtures().join(rel)).expect("read fixture log")
}

fn keys(ps: &[Problem]) -> Vec<&'static str> {
    ps.iter().map(|q| q.key).collect()
}

fn facts(v: &Value) -> CheckoutFacts {
    fsleaf::facts_from_json(v).expect("checkout facts")
}

/// The `ManifestInput` a manifest was built from, read back from the manifest itself.
fn input_of(m: &Value) -> ManifestInput {
    ManifestInput {
        label: m["candidate"]["label"].as_str().unwrap().into(),
        pin_prefix: m["candidate"]["pin_prefix"].as_str().map(str::to_string),
        reason: m["candidate"]["reason"].as_str().unwrap().into(),
        fs: facts(&m["checkout"]),
        constellation: m["constellation"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, e)| {
                (
                    k.clone(),
                    (e["pinned"].as_str().unwrap().into(), facts(&e["checkout"])),
                )
            })
            .collect(),
        triple: m["host"]["triple"].as_str().unwrap().into(),
        host_scope: m["host"]["scope"].as_str().unwrap().into(),
        host_label: m["host"]["label"].as_str().unwrap().into(),
        forl_commit: m["forl_commit"].as_str().unwrap().into(),
        job_budget: m["job_budget"].clone(),
        scratch_used_bytes: m["scratch_used_bytes"].as_u64().unwrap(),
        rows: m["rows"].as_array().unwrap().clone(),
    }
}

const HONEST: &[&str] = &[
    "pass-A-aarch64",
    "pass-A-x86_64",
    "pass-B-aarch64",
    "pass-B-x86_64",
    "fail-A-x86_64-thermochem",
    "fail-A-aarch64-voi-absent",
    "fail-A-aarch64-no-vectors",
];

fn honest(name: &str) -> Value {
    load(&format!("honest/{name}.json"))
}

#[test]
fn counts_are_parsed_from_libtest_summaries() {
    let pass = fsleaf::parse_counts(&text("logs/pass_blake3.log"));
    log("counts", "pass_blake3", None, json!(format!("{pass:?}")));
    assert_eq!(
        (
            pass.passed,
            pass.failed,
            pass.ignored,
            pass.test_binaries,
            pass.vector_tests_passed
        ),
        (5, 0, 1, 3, 2),
        "unit, integration and doc-test binaries each count; both vector tests are seen"
    );
    let fail = fsleaf::parse_counts(&text("logs/fail_thermochem.log"));
    assert_eq!((fail.passed, fail.failed, fail.test_binaries), (4, 1, 1));
    for no_tests in [
        "logs/compile_error.log",
        "logs/cargo_check.log",
        "logs/absent_crate.log",
    ] {
        let c = fsleaf::parse_counts(&text(no_tests));
        log("counts", no_tests, None, json!(format!("{c:?}")));
        assert_eq!(
            c,
            fsleaf::Counts::default(),
            "{no_tests} ran no test binary"
        );
    }
}

#[test]
fn rows_from_logs_decide_the_arms() {
    let rustc = "rustc -Vv text";
    let lock = "lock text";
    let row = |krate: &str, logf: &str, exit: i64, cmd: Option<&str>| {
        fsleaf::build_row(&fsleaf::RowInput {
            krate: krate.into(),
            fs_commit: "a".repeat(40),
            triple: X86.into(),
            command: cmd.map(str::to_string).unwrap_or(format!(
                "cargo +nightly-2026-08-31 test -p {krate} --locked"
            )),
            exit,
            duration_s: 1,
            log: text(logf),
            rustc_vv: rustc.into(),
            fs_lock: lock.into(),
        })
    };
    let mut rows: Vec<Value> = fsleaf::crates()
        .into_iter()
        .map(|c| row(c, "logs/pass_blake3.log", 0, None))
        .collect();
    let m = fsleaf::build_manifest(&ManifestInput {
        rows: rows.clone(),
        ..input_of(&honest("pass-A-x86_64"))
    });
    let mut m = m;
    m["candidate"]["fs_commit"] = json!("a".repeat(40));
    m["candidate"]["pin_prefix"] = Value::Null;
    m["checkout"]["commit"] = json!("a".repeat(40));
    assert!(
        fsleaf::check_manifest(&m).is_empty(),
        "{:?}",
        fsleaf::check_manifest(&m)
    );
    assert_eq!(m["verdict"], "pass");
    // fs-thermochem fails, and a crate absent at the revision runs no test binary: both are Fail rows.
    for (krate, logf, arm) in [
        (
            "fs-thermochem",
            "logs/fail_thermochem.log",
            "transitive_core",
        ),
        ("fs-voi", "logs/absent_crate.log", "dev_pins"),
        ("fs-qty", "logs/compile_error.log", "transitive_core"),
    ] {
        let mut rs = rows.clone();
        for r in rs.iter_mut() {
            if r["crate"] == krate {
                *r = row(krate, logf, 101, None);
            }
        }
        let f = fsleaf::build_manifest(&ManifestInput {
            rows: rs,
            ..input_of(&m)
        });
        log(
            "rows",
            krate,
            None,
            json!({"verdict": f["verdict"], "failing": f["failing"]}),
        );
        assert_eq!(f["verdict"], "fail");
        assert_eq!(f["arm_verdicts"][arm], "fail");
        assert_eq!(f["failing"][0]["crate"], krate);
        assert!(fsleaf::check_manifest(&f).is_empty());
    }
    // A row made from `cargo check` output is refused, never read as a pass.
    for r in rows.iter_mut() {
        if r["crate"] == "fs-qty" {
            *r = row(
                "fs-qty",
                "logs/cargo_check.log",
                0,
                Some("cargo +nightly-2026-08-31 check -p fs-qty"),
            );
        }
    }
    let c = fsleaf::build_manifest(&ManifestInput {
        rows,
        ..input_of(&m)
    });
    let ps = fsleaf::check_manifest(&c);
    log(
        "rows",
        "cargo-check",
        Some(fsleaf::exit_of(&ps)),
        json!(keys(&ps)),
    );
    assert!(keys(&ps).contains(&"not_a_test_run"));
    assert_eq!(c["verdict"], "fail", "no test binary ran, so the row fails");
}

#[test]
fn honest_manifests_rebuild_byte_for_byte_and_verify() {
    for name in HONEST {
        let m = honest(name);
        let again = fsleaf::build_manifest(&input_of(&m));
        assert_eq!(
            fsleaf::line(&again),
            fsleaf::line(&m),
            "{name}: the Rust verdicts differ from make_fixtures.py's"
        );
        let ps = fsleaf::check_manifest(&m);
        log(
            "honest",
            name,
            Some(fsleaf::exit_of(&ps)),
            json!({"verdict": m["verdict"], "problems": keys(&ps)}),
        );
        assert!(ps.is_empty(), "{name}: {ps:?}");
        assert_eq!(
            m["verdict"],
            if name.starts_with("pass") {
                "pass"
            } else {
                "fail"
            }
        );
    }
    let leaf = honest("fail-A-aarch64-no-vectors");
    assert_eq!(leaf["arm_verdicts"]["core_hash_leaf"], "fail");
    assert_eq!(
        leaf["arm_verdicts"]["direct"], "pass",
        "fs-blake3 builds and tests; only its vectors are missing"
    );
}

#[test]
fn planted_manifests_are_refused_with_their_key_and_exit() {
    let cases = load("planted/cases.json");
    let cases = cases.as_array().expect("cases");
    assert!(cases.len() >= 20);
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let m = load(&format!("planted/{name}.json"));
        let ps = fsleaf::check_manifest(&m);
        let exit = fsleaf::exit_of(&ps);
        log("planted", name, Some(exit), json!(keys(&ps)));
        assert!(
            keys(&ps).contains(&c["key"].as_str().unwrap()),
            "{name}: want {}, got {:?}",
            c["key"],
            keys(&ps)
        );
        assert_eq!(i64::from(exit), c["exit"].as_i64().unwrap(), "{name}: exit");
    }
}

#[test]
fn the_verdict_is_a_pure_function_of_the_rows() {
    for name in [
        "pass-A-x86_64",
        "fail-A-x86_64-thermochem",
        "fail-A-aarch64-voi-absent",
    ] {
        let m = honest(name);
        let base = fsleaf::build_manifest(&input_of(&m));
        let rows = m["rows"].as_array().unwrap().clone();
        let n = rows.len();
        for k in 0..n {
            let mut rotated = rows.clone();
            rotated.rotate_left(k);
            if k % 2 == 1 {
                rotated.reverse();
            }
            let again = fsleaf::build_manifest(&ManifestInput {
                rows: rotated.clone(),
                ..input_of(&m)
            });
            assert_eq!(again, base, "{name}: rotation {k} changed the manifest");
            let mut stated = m.clone();
            stated["rows"] = json!(rotated);
            assert!(
                fsleaf::check_manifest(&stated).is_empty(),
                "{name}: row order {k} changed the verdict"
            );
        }
        log(
            "order",
            name,
            None,
            json!({"orders": n, "verdict": base["verdict"]}),
        );
    }
}

#[test]
fn honest_closures_name_the_candidate_isa_crate_and_arm() {
    let pass = fsleaf::combine(&[
        honest("pass-A-x86_64"),
        honest("pass-B-aarch64"),
        honest("pass-A-aarch64"),
        honest("pass-B-x86_64"),
    ])
    .expect("an honest Pass closure combines");
    assert!(fsleaf::check_closure(&pass).is_empty());
    for c in pass["candidates"].as_array().unwrap() {
        assert_eq!(c["verdict"], "pass");
        assert_eq!(c["core_hash_leaf"], "pass");
        assert_eq!(c["manifests"].as_object().unwrap().len(), 2);
    }
    log("closure", "pass", Some(0), fsleaf::summary(&pass));

    let fail = fsleaf::combine(&[honest("pass-A-aarch64"), honest("fail-A-x86_64-thermochem")])
        .expect("an honest Fail closure combines");
    assert!(fsleaf::check_closure(&fail).is_empty());
    let c = &fail["candidates"][0];
    assert_eq!(c["verdict"], "fail");
    assert_eq!(
        c["core_hash_leaf"], "pass",
        "the hash leaf is reported on its own"
    );
    assert_eq!(
        c["failing"],
        json!([{"crate": "fs-thermochem", "arms": ["transitive_core"], "exit": 101, "failed": 1, "isa": "x86_64"}])
    );
    log("closure", "fail", Some(0), fsleaf::summary(&fail));

    // A crate cargo could not even build on arm64 fails only there, and the closure says which ISA it failed on.
    let absent_on_arm = honest("fail-A-aarch64-voi-absent");
    assert_eq!(absent_on_arm["host"]["triple"], ARM64);
    let arm_fail = fsleaf::combine(&[absent_on_arm, honest("pass-A-x86_64")])
        .expect("a Fail on one ISA still combines");
    assert!(fsleaf::check_closure(&arm_fail).is_empty());
    let c = &arm_fail["candidates"][0];
    assert_eq!(c["verdict"], "fail");
    assert_eq!(
        c["failing"],
        json!([{"crate": "fs-voi", "arms": ["dev_pins"], "exit": 101, "failed": 0, "isa": fsleaf::isa_of(ARM64)}])
    );
    log("closure", "fail-arm64", Some(0), fsleaf::summary(&arm_fail));
}

#[test]
fn planted_closures_are_refused() {
    let a64 = honest("pass-A-aarch64");
    let x86 = honest("pass-A-x86_64");
    let expect = |name: &str, ms: Vec<Value>, key: &str| {
        let ps = fsleaf::combine(&ms).expect_err(name);
        log(
            "closure-planted",
            name,
            Some(fsleaf::exit_of(&ps)),
            json!(keys(&ps)),
        );
        assert!(keys(&ps).contains(&key), "{name}: {:?}", keys(&ps));
        assert_eq!(fsleaf::exit_of(&ps), 8);
    };
    expect("one-isa", vec![a64.clone()], "one_isa_closure");
    // B's x86-64 manifest relabelled A: each manifest verifies alone, but candidate A now names two revisions.
    let mut b_as_a = honest("pass-B-x86_64");
    b_as_a["candidate"]["label"] = json!("A");
    expect(
        "b-merged-into-a",
        vec![a64.clone(), b_as_a, x86.clone()],
        "candidate_revision_conflict",
    );
    let mut other_lock = x86.clone();
    for r in other_lock["rows"].as_array_mut().unwrap() {
        r["fs_lock_blake3"] = json!("d".repeat(64));
    }
    expect(
        "lockfiles-differ",
        vec![a64.clone(), other_lock],
        "lockfile_mismatch",
    );
    let mut relabeled = honest("pass-A-aarch64");
    relabeled["candidate"]["label"] = json!("A2");
    let mut relabeled_x = x86.clone();
    relabeled_x["candidate"]["label"] = json!("A2");
    expect(
        "same-revision-twice",
        vec![a64.clone(), x86.clone(), relabeled, relabeled_x],
        "candidate_revision_conflict",
    );
    expect(
        "two-arm64",
        vec![a64.clone(), a64.clone(), x86.clone()],
        "duplicate_run",
    );
    let mut off = x86.clone();
    off["constellation"]["asupersync"]["pinned"] = json!("4".repeat(40));
    off["constellation"]["asupersync"]["checkout"]["commit"] = json!("4".repeat(40));
    expect(
        "constellations-differ",
        vec![a64.clone(), off],
        "candidate_revision_conflict",
    );

    // A closure whose stated verdict disagrees with its embedded manifests.
    let fail = fsleaf::combine(&[a64.clone(), honest("fail-A-x86_64-thermochem")]).unwrap();
    let mut forged = fail.clone();
    forged["candidates"][0]["verdict"] = json!("pass");
    forged["candidates"][0]["arm_verdicts"]["transitive_core"] = json!("pass");
    let ps = fsleaf::check_closure(&forged);
    log(
        "closure-planted",
        "forged-pass",
        Some(fsleaf::exit_of(&ps)),
        json!(keys(&ps)),
    );
    assert_eq!(keys(&ps), ["verdict_mismatch"]);
    // A one-ISA closure stated as a Pass.
    let mut one = fsleaf::combine(&[a64.clone(), x86.clone()]).unwrap();
    one["manifests"] = json!([a64]);
    assert!(keys(&fsleaf::check_closure(&one)).contains(&"one_isa_closure"));
}

const RUSTC_X86: &str = "rustc 1.93.0-nightly (0123456789 2026-08-30)\nbinary: rustc\ncommit-hash: \
0123456789abcdef0123456789abcdef01234567\ncommit-date: 2026-08-30\nhost: x86_64-unknown-linux-gnu\n\
release: 1.93.0-nightly\nLLVM version: 21.1.0\n";
const FS_LOCK: &str = "version = 4\n\n[[package]]\nname = \"fs-blake3\"\nversion = \"0.1.0\"\n";

/// A manifest whose rows carry the real digests of `RUSTC_X86` and `FS_LOCK`.
fn bound_manifest() -> Value {
    let m = honest("pass-A-x86_64");
    let mut input = input_of(&m);
    for r in input.rows.iter_mut() {
        r["rustc_vv_blake3"] = json!(blake3_hex(RUSTC_X86.as_bytes()));
        r["fs_lock_blake3"] = json!(blake3_hex(FS_LOCK.as_bytes()));
    }
    fsleaf::build_manifest(&input)
}

fn receipt_input() -> fsleaf::ReceiptInput {
    let fs_files: BTreeMap<String, String> = [
        ("Cargo.lock", FS_LOCK),
        ("Cargo.toml", "[workspace]\n"),
        (
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"nightly-2026-07-06\"\n",
        ),
        ("constellation.lock", "{\"libraries\": []}\n"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    fsleaf::ReceiptInput {
        ts_utc: "2026-12-01T00:00:00Z".into(),
        rustc_vv: RUSTC_X86.into(),
        cargo_v: "cargo 1.93.0-nightly (abc 2026-08-29)\n".into(),
        verified_by: "LocalSelfVerified".into(),
        job_manifest_blake3: blake3_hex(b"job"),
        fs_files,
        rows_blake3: blake3_hex(b"rows"),
    }
}

#[test]
fn the_receipt_binds_its_manifest_and_carries_the_full_job_budget() {
    let m = bound_manifest();
    let r = fsleaf::build_receipt(&m, &receipt_input()).expect("receipt builds");
    assert!(
        receipt::validate(&r).is_empty(),
        "{:?}",
        receipt::validate(&r)
    );
    assert_eq!(r["outputs"]["fsleaf_manifest"], fsleaf::digest(&m));
    assert_eq!(r["run"]["job_budget"], m["job_budget"]);
    for k in [
        "cores",
        "mem_bytes",
        "wall_ns",
        "work",
        "poll_quota",
        "priority",
        "retries",
        "scratch",
    ] {
        assert!(!r["job_budget"][k].is_null(), "JobBudgetDecl field {k}");
    }
    assert_eq!(r["fsleaf"]["core_hash_leaf"], "pass");
    assert_eq!(r["transcript_or_input_root"], fsleaf::input_root(&m));
    let ok = fsleaf::check_all(&[m.clone(), r.clone()]);
    assert!(ok.is_empty(), "{ok:?}");
    log("receipt", "honest", Some(0), fsleaf::summary(&r));

    let refused = |name: &str, records: Vec<Value>, key: &str, exit: i32| {
        let found = fsleaf::check_all(&records);
        let ps: Vec<Problem> = found.into_iter().map(|(_, q)| q).collect();
        log(
            "receipt-planted",
            name,
            Some(fsleaf::exit_of(&ps)),
            json!(keys(&ps)),
        );
        assert!(keys(&ps).contains(&key), "{name}: {:?}", keys(&ps));
        assert_eq!(fsleaf::exit_of(&ps), exit, "{name}");
    };
    refused(
        "manifest-not-supplied",
        vec![r.clone()],
        "manifest_missing",
        5,
    );
    let mut flipped = r.clone();
    flipped["fsleaf"]["verdict"] = json!("fail");
    refused(
        "per-arm-results-forged",
        vec![m.clone(), flipped],
        "receipt_manifest_mismatch",
        8,
    );
    let mut other = r.clone();
    other["run"]["source_commit"] = json!("e".repeat(40));
    refused(
        "other-revision",
        vec![m.clone(), other],
        "receipt_manifest_mismatch",
        8,
    );
    let mut no_budget = r.clone();
    no_budget["job_budget"]
        .as_object_mut()
        .unwrap()
        .remove("priority");
    no_budget["run"]["job_budget"] = no_budget["job_budget"].clone();
    refused(
        "budget-field-missing",
        vec![m.clone(), no_budget],
        "job_budget_undeclared",
        2,
    );
    let mut edited_manifest = m.clone();
    edited_manifest["host"]["label"] = json!("someone-else");
    refused(
        "manifest-edited",
        vec![edited_manifest, r.clone()],
        "manifest_missing",
        5,
    );
    let mut fail_m = m.clone();
    fail_m["rows"][3]["exit"] = json!(101);
    let fail_m = fsleaf::build_manifest(&input_of(&fail_m));
    let fr = fsleaf::build_receipt(&fail_m, &receipt_input()).unwrap();
    assert_eq!(fr["run"]["result"]["status"], "fail");
    assert!(
        fr["run"]["result"]["failed_step"]
            .as_str()
            .unwrap()
            .starts_with("arms: ")
    );
    assert!(
        fsleaf::check_all(&[fail_m, fr]).is_empty(),
        "a Fail receipt is well formed"
    );
}

// ---------------------------------------------------------------------------------------------------------------
// The binary

static N: AtomicUsize = AtomicUsize::new(0);

fn work_dir(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "bd_028-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&d).expect("create work dir");
    d
}

fn xtask(args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.args(args);
    for k in [
        "FORL_JOB_CORES",
        "FORL_JOB_MEM_GB",
        "FORL_JOB_WALL_MIN",
        "FORL_JOB_SCRATCH_GB",
    ] {
        c.env_remove(k);
    }
    for (k, v) in envs {
        c.env(k, v);
    }
    c.output().expect("run xtask")
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=BD-028 fixture",
            "-c",
            "user.email=fixture@invalid",
        ])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .env("GIT_AUTHOR_DATE", "2026-11-30T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-11-30T00:00:00Z")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Sets or clears every write bit under `dir`, outside `.git`.
fn set_writable(dir: &Path, writable: bool) {
    use std::os::unix::fs::PermissionsExt;
    let mode = |m: u32| if writable { m | 0o200 } else { m & !0o222 };
    let mut todo = vec![dir.to_path_buf()];
    let mut dirs = Vec::new();
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).expect("read dir") {
            let e = e.expect("entry");
            if e.file_name() == ".git" {
                continue;
            }
            let md = e.metadata().expect("metadata");
            if md.is_dir() {
                todo.push(e.path());
            } else {
                let mut p = md.permissions();
                p.set_mode(mode(p.mode()));
                std::fs::set_permissions(e.path(), p).expect("chmod file");
            }
        }
        dirs.push(d);
    }
    // Directories last when clearing (so their files stay reachable), first when setting.
    for d in dirs {
        let mut p = std::fs::metadata(&d).expect("dir metadata").permissions();
        p.set_mode(mode(p.mode()));
        std::fs::set_permissions(&d, p).expect("chmod dir");
    }
}

/// A FrankenSim-shaped checkout `fs/` with one constellation sibling `sib/`, both committed and read-only.
fn constellation(tag: &str) -> (PathBuf, String) {
    let w = work_dir(tag);
    let sib = w.join("sib");
    std::fs::create_dir_all(sib.join("src")).unwrap();
    std::fs::write(sib.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
    git(&sib, &["init", "-q"]);
    git(&sib, &["add", "-A"]);
    git(&sib, &["commit", "-q", "-m", "sib"]);
    let head = git(&sib, &["rev-parse", "HEAD"]);
    let fs = w.join("fs");
    std::fs::create_dir_all(fs.join("crates/fs-blake3")).unwrap();
    std::fs::write(fs.join("crates/fs-blake3/lib.rs"), "// leaf\n").unwrap();
    std::fs::write(
        fs.join("constellation.lock"),
        format!("{{\"libraries\": [{{\"lib\": \"sib\", \"git_head\": \"{head}\"}}]}}\n"),
    )
    .unwrap();
    git(&fs, &["init", "-q"]);
    git(&fs, &["add", "-A"]);
    git(&fs, &["commit", "-q", "-m", "fs"]);
    set_writable(&sib, false);
    set_writable(&fs, false);
    (fs, head)
}

#[test]
fn checkout_reads_the_commit_and_refuses_dirty_or_writable_trees() {
    let (fs, sib_head) = constellation("checkout");
    let fs_s = fs.to_str().unwrap();
    let out = xtask(&["receipt", "fsleaf-checkout", "--fs-root", fs_s], &[]);
    let v: Value = serde_json::from_slice(&out.stdout).expect("checkout JSON");
    log("checkout", "clean", out.status.code(), v.clone());
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(fsleaf::is_hex40(v["fs"]["commit"].as_str().unwrap()));
    assert_eq!(v["fs"]["tree_clean"], true);
    assert_eq!(v["fs"]["sources_readonly"], true);
    assert_eq!(v["constellation"]["sib"]["pinned"], sib_head);
    assert_eq!(v["constellation"]["sib"]["checkout"]["commit"], sib_head);

    let off_pin = xtask(
        &[
            "receipt",
            "fsleaf-checkout",
            "--fs-root",
            fs_s,
            "--pin-prefix",
            "f2cc89fb85",
        ],
        &[],
    );
    log("checkout", "off-pin", off_pin.status.code(), json!(null));
    assert_eq!(off_pin.status.code(), Some(8));

    set_writable(&fs.parent().unwrap().join("sib"), true);
    let writable = xtask(&["receipt", "fsleaf-checkout", "--fs-root", fs_s], &[]);
    let wv: Value = serde_json::from_slice(&writable.stdout).unwrap();
    log(
        "checkout",
        "sibling-writable",
        writable.status.code(),
        wv.clone(),
    );
    assert_eq!(writable.status.code(), Some(8));
    assert_eq!(
        wv["constellation"]["sib"]["checkout"]["sources_readonly"],
        false
    );

    set_writable(&fs, true);
    std::fs::write(fs.join("crates/fs-blake3/lib.rs"), "// edited\n").unwrap();
    set_writable(&fs, false);
    let dirty = xtask(&["receipt", "fsleaf-checkout", "--fs-root", fs_s], &[]);
    let dv: Value = serde_json::from_slice(&dirty.stdout).unwrap();
    log("checkout", "dirty", dirty.status.code(), dv.clone());
    assert_eq!(dirty.status.code(), Some(8));
    assert_eq!(dv["fs"]["tree_clean"], false);

    let missing = xtask(
        &[
            "receipt",
            "fsleaf-checkout",
            "--fs-root",
            fs.join("nowhere").to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(
        missing.status.code(),
        Some(5),
        "an unreadable checkout exits 5"
    );
    set_writable(&fs, true);
    set_writable(&fs.parent().unwrap().join("sib"), true);
}

#[test]
fn write_combine_and_verify_through_the_binary() {
    let w = work_dir("write");
    let fs = w.join("fs");
    std::fs::create_dir_all(&fs).unwrap();
    for (k, v) in [
        ("Cargo.lock", FS_LOCK),
        ("Cargo.toml", "[workspace]\n"),
        (
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"nightly-2026-07-06\"\n",
        ),
        ("constellation.lock", "{\"libraries\": []}\n"),
    ] {
        std::fs::write(fs.join(k), v).unwrap();
    }
    std::fs::write(w.join("rustc-vv.txt"), RUSTC_X86).unwrap();
    std::fs::write(
        w.join("cargo-v.txt"),
        "cargo 1.93.0-nightly (abc 2026-08-29)\n",
    )
    .unwrap();
    std::fs::write(w.join("job.json"), "{\"cores\": 4}\n").unwrap();
    std::fs::write(w.join("fs.lock"), FS_LOCK).unwrap();
    let commit = "a".repeat(40);
    let mut rows = String::new();
    for c in fsleaf::crates() {
        let out = xtask(
            &[
                "receipt",
                "fsleaf-row",
                "--crate",
                c,
                "--fs-commit",
                &commit,
                "--triple",
                X86,
                "--command",
                &format!("cargo +nightly-2026-08-31 test -p {c} --locked"),
                "--exit",
                "0",
                "--duration-s",
                "3",
                "--log",
                fixtures().join("logs/pass_blake3.log").to_str().unwrap(),
                "--rustc-vv",
                w.join("rustc-vv.txt").to_str().unwrap(),
                "--fs-lock",
                w.join("fs.lock").to_str().unwrap(),
            ],
            &[],
        );
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        rows.push_str(&String::from_utf8_lossy(&out.stdout));
    }
    std::fs::write(w.join("rows.jsonl"), &rows).unwrap();
    let checkout = json!({"fs": {"commit": commit, "tree_clean": true, "sources_readonly": true},
                          "constellation": {}});
    std::fs::write(w.join("checkout.json"), format!("{checkout}\n")).unwrap();
    let out_dir = w.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let p = |x: &str| w.join(x).to_str().unwrap().to_string();
    let args: Vec<String> = [
        "receipt",
        "fsleaf-write",
        "--out-dir",
        out_dir.to_str().unwrap(),
        "--rows",
        &p("rows.jsonl"),
        "--checkout",
        &p("checkout.json"),
        "--label",
        "B",
        "--reason",
        "FrankenSim HEAD at execution",
        "--host-scope",
        "native",
        "--host-label",
        "test-host",
        "--forl-commit",
        &"c".repeat(40),
        "--scratch-used-bytes",
        "1000",
        "--rustc-vv",
        &p("rustc-vv.txt"),
        "--cargo-v",
        &p("cargo-v.txt"),
        "--fs-root",
        fs.to_str().unwrap(),
        "--job-manifest",
        &p("job.json"),
        "--ts-utc",
        "2026-12-01T00:00:00Z",
        "--verified-by",
        "LocalSelfVerified",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let argv: Vec<&str> = args.iter().map(String::as_str).collect();
    let budget = [
        ("FORL_JOB_CORES", "4"),
        ("FORL_JOB_MEM_GB", "14"),
        ("FORL_JOB_WALL_MIN", "110"),
        ("FORL_JOB_SCRATCH_GB", "40"),
    ];
    let undeclared = xtask(&argv, &budget[..3]);
    log(
        "binary",
        "write-no-scratch-quota",
        undeclared.status.code(),
        json!(String::from_utf8_lossy(&undeclared.stderr)),
    );
    assert_eq!(
        undeclared.status.code(),
        Some(2),
        "a budget without its scratch quota refuses (919)"
    );
    let wrote = xtask(&argv, &budget);
    let wv: Value = serde_json::from_slice(&wrote.stdout).expect("write JSON");
    log("binary", "write", wrote.status.code(), wv.clone());
    assert_eq!(
        wrote.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&wrote.stderr)
    );
    assert_eq!(wv["verdict"], "pass");
    let again = xtask(&argv, &budget);
    assert_eq!(again.status.code(), Some(2), "a receipt is never rewritten");

    let manifest = out_dir.join(format!("manifest-B-{X86}.json"));
    let receipt_f = out_dir.join(format!("receipt-B-{X86}.jsonl"));
    let verify = xtask(
        &[
            "receipt",
            "verify-fsleaf",
            manifest.to_str().unwrap(),
            receipt_f.to_str().unwrap(),
        ],
        &[],
    );
    log(
        "binary",
        "verify",
        verify.status.code(),
        serde_json::from_slice(&verify.stdout).unwrap_or(Value::Null),
    );
    assert_eq!(
        verify.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
    let validate = xtask(&["receipt", "validate", receipt_f.to_str().unwrap()], &[]);
    assert_eq!(
        validate.status.code(),
        Some(0),
        "the BD-021 receipt validator accepts it"
    );
    let alone = xtask(
        &["receipt", "verify-fsleaf", receipt_f.to_str().unwrap()],
        &[],
    );
    assert_eq!(
        alone.status.code(),
        Some(5),
        "a receipt without its manifest is an input missing"
    );

    // One ISA cannot make a closure.
    let closure = w.join("closure.json");
    let one = xtask(
        &[
            "receipt",
            "fsleaf-combine",
            "--out",
            closure.to_str().unwrap(),
            manifest.to_str().unwrap(),
        ],
        &[],
    );
    log(
        "binary",
        "combine-one-isa",
        one.status.code(),
        json!(String::from_utf8_lossy(&one.stderr)),
    );
    assert_eq!(one.status.code(), Some(8));
    assert!(!closure.exists(), "a refused closure writes nothing");
    let both = xtask(
        &[
            "receipt",
            "fsleaf-combine",
            "--out",
            closure.to_str().unwrap(),
            fixtures()
                .join("honest/pass-A-aarch64.json")
                .to_str()
                .unwrap(),
            fixtures()
                .join("honest/fail-A-x86_64-thermochem.json")
                .to_str()
                .unwrap(),
        ],
        &[],
    );
    assert_eq!(
        both.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&both.stderr)
    );
    let cv = xtask(
        &["receipt", "verify-fsleaf", closure.to_str().unwrap()],
        &[],
    );
    let report: Value = serde_json::from_slice(&cv.stdout).unwrap();
    log("binary", "closure", cv.status.code(), report.clone());
    assert_eq!(cv.status.code(), Some(0));
    assert_eq!(
        report["records"][0]["summary"]["candidates"][0]["verdict"],
        "fail"
    );

    for name in ["rev-10-hex", "budget-no-wall", "sources-writable"] {
        let c = load("planted/cases.json")
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == name)
            .cloned()
            .unwrap();
        let o = xtask(
            &[
                "receipt",
                "verify-fsleaf",
                fixtures()
                    .join(format!("planted/{name}.json"))
                    .to_str()
                    .unwrap(),
            ],
            &[],
        );
        log(
            "binary",
            name,
            o.status.code(),
            json!(String::from_utf8_lossy(&o.stderr)),
        );
        assert_eq!(
            i64::from(o.status.code().unwrap()),
            c["exit"].as_i64().unwrap(),
            "{name}"
        );
    }
}
