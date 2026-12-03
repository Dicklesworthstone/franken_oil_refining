//! BD-045 (P1 ruling S1 G02-44) tests for `xtask check-budget-parity`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use xtask::budget_parity::{RUNTIME_BUDGET_REL, WIRE_BUDGET_REL, check_sources};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn work_dir(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "bd_045_parity-{}-{}-{tag}",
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

#[test]
fn live_workspace_job_budget_decl_parity_passes() {
    let out = xtask(&[
        "check-budget-parity",
        "--root",
        repo_root().to_str().unwrap(),
    ]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "live budget parity failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!String::from_utf8_lossy(&out.stderr).contains("FORL-REF"));
}

#[test]
fn planted_top_level_and_nested_drifts_are_detected() {
    let wire_live = std::fs::read_to_string(repo_root().join(WIRE_BUDGET_REL)).unwrap();
    let rt_live = std::fs::read_to_string(repo_root().join(RUNTIME_BUDGET_REL)).unwrap();
    assert!(check_sources(&wire_live, &rt_live).unwrap().is_empty());

    // Planted 1: top-level type drift on `cores` (u16 -> u32 in forl-wire).
    let wire_bad_top = wire_live.replace("pub cores: u16,", "pub cores: u32,");
    let f1 = check_sources(&wire_bad_top, &rt_live).unwrap();
    assert!(
        f1.iter()
            .any(|f| f.pair == "JobBudgetDecl<->JobBudgetDecl" && f.field == "cores")
    );

    // Planted 2: nested ScratchQuota field dropped on runtime side.
    let rt_bad_scratch = rt_live.replace("big_scratch_bytes: u64,", "");
    let f2 = check_sources(&wire_live, &rt_bad_scratch).unwrap();
    assert!(
        f2.iter()
            .any(|f| f.pair == "ScratchQuotaDecl<->ScratchQuota" && f.field == "big_scratch_bytes")
    );

    // Planted 3: nested RetryPolicy field renamed on wire side.
    let wire_bad_retry = wire_live.replace("pub max_attempts: u32,", "pub attempts: u32,");
    let f3 = check_sources(&wire_bad_retry, &rt_live).unwrap();
    assert!(
        f3.iter()
            .any(|f| f.pair == "RetryPolicyDecl<->RetryPolicy" && f.field == "max_attempts")
    );

    // CLI exit codes: 5 unreadable, 2 malformed, 8 drift (zero FORL-REF).
    let w = work_dir("exits");
    let o5 = xtask(&["check-budget-parity", "--root", w.to_str().unwrap()]);
    assert_eq!(o5.status.code(), Some(5));
    assert!(!String::from_utf8_lossy(&o5.stderr).contains("FORL-REF"));

    std::fs::create_dir_all(w.join("crates/forl-wire/src")).unwrap();
    std::fs::create_dir_all(w.join("crates/forl-runtime/src")).unwrap();
    std::fs::write(w.join(WIRE_BUDGET_REL), "pub struct Broken { ???").unwrap();
    std::fs::write(w.join(RUNTIME_BUDGET_REL), &rt_live).unwrap();
    let o2 = xtask(&["check-budget-parity", "--root", w.to_str().unwrap()]);
    assert_eq!(o2.status.code(), Some(2));

    std::fs::write(w.join(WIRE_BUDGET_REL), &wire_bad_top).unwrap();
    let o8 = xtask(&["check-budget-parity", "--root", w.to_str().unwrap()]);
    assert_eq!(o8.status.code(), Some(8));
    assert!(!String::from_utf8_lossy(&o8.stderr).contains("FORL-REF"));

    // Unknown CLI flag -> exit 2.
    let bad_flag = xtask(&["check-budget-parity", "--bogus"]);
    assert_eq!(bad_flag.status.code(), Some(2));
}

#[test]
fn parity_handles_cfg_test_shadow_qualified_paths_duplicates_and_array_lengths() {
    let wire_live = std::fs::read_to_string(repo_root().join(WIRE_BUDGET_REL)).unwrap();
    let rt_live = std::fs::read_to_string(repo_root().join(RUNTIME_BUDGET_REL)).unwrap();

    // 1. A #[cfg(test)] shadow struct must be ignored, not overwrite the real struct.
    let wire_with_test =
        format!("{wire_live}\n#[cfg(test)]\nstruct JobBudgetDecl {{ bogus: u8 }}\n");
    assert!(check_sources(&wire_with_test, &rt_live).unwrap().is_empty());

    // 2. Duplicate non-test struct must error with exit 2.
    let wire_dup = format!("{wire_live}\nstruct JobBudgetDecl {{ bogus: u8 }}\n");
    assert_eq!(check_sources(&wire_dup, &rt_live).unwrap_err().0, 2);

    // 3. Qualified module path on one side (e.g. `crate::budget::RetryPolicyDecl`) matches.
    let wire_qual = wire_live.replace(
        "pub retry: RetryPolicyDecl,",
        "pub retry: crate::budget::RetryPolicyDecl,",
    );
    assert!(check_sources(&wire_qual, &rt_live).unwrap().is_empty());

    // 4. Array length drift ([u8; 32] vs [u8; 16]) is caught instead of erased as `[u8; _]`.
    let w_arr = "pub struct JobBudgetDecl { pub tag: [u8; 32] }\n\
                 pub struct RetryPolicyDecl { pub a: u8 }\n\
                 pub struct ScratchQuotaDecl { pub b: u8 }\n";
    let r_arr = "pub struct JobBudgetDecl { pub tag: [u8; 16] }\n\
                 pub struct RetryPolicy { pub a: u8 }\n\
                 pub struct ScratchQuota { pub b: u8 }\n";
    let f_arr = check_sources(w_arr, r_arr).unwrap();
    assert_eq!(f_arr.len(), 1);
    assert_eq!(f_arr[0].field, "tag");
    assert_eq!(f_arr[0].wire, "[u8; 32]");
    assert_eq!(f_arr[0].runtime, "[u8; 16]");
}
