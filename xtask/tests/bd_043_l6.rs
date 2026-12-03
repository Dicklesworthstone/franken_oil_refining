//! BD-043.3 (`L-6` / INV-QTY-05) and BD-046 (`INV-RET-01`) tests for `xtask check-claims`.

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
        "bd_043_l6-{}-{}-{tag}",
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

fn make_fixture_ws(dir: &Path, krate: &str, src_body: &str) {
    let reg_src = repo_root().join("registries/crates.toml");
    std::fs::create_dir_all(dir.join("registries")).unwrap();
    std::fs::copy(reg_src, dir.join("registries/crates.toml")).unwrap();
    let crate_src = dir.join("crates").join(krate).join("src");
    std::fs::create_dir_all(&crate_src).unwrap();
    std::fs::write(
        dir.join("crates").join(krate).join("Cargo.toml"),
        format!("[package]\nname = \"{krate}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
    )
    .unwrap();
    std::fs::write(crate_src.join("lib.rs"), src_body).unwrap();
}

fn parse_jsonl(out: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid JSONL line"))
        .collect()
}

#[test]
fn l6_planted_bare_f64_money_and_inventory_fail_and_honest_passes() {
    // Planted 1: K crate public fn returning bare f64 money.
    let w1 = work_dir("planted_money");
    make_fixture_ws(
        &w1,
        "forl-balance",
        "pub fn net_margin_usd(temp_k: f64) -> f64 { temp_k * 0.5 }\n",
    );
    let o1 = xtask(&[
        "check-claims",
        "--root",
        w1.to_str().unwrap(),
        "--only",
        "L-6",
    ]);
    assert_eq!(o1.status.code(), Some(8));
    let stderr1 = String::from_utf8_lossy(&o1.stderr);
    assert!(!stderr1.contains("FORL-REF"));
    let rows1 = parse_jsonl(&o1);
    assert!(rows1.iter().any(|r| {
        r["kind"] == "finding"
            && r["rule"] == "L-6"
            && r["item"] == "net_margin_usd"
            && r["file"] == "crates/forl-balance/src/lib.rs"
    }));

    // Planted 2: K crate public fn taking bare f64 barrels (inventory).
    let w2 = work_dir("planted_inv");
    make_fixture_ws(
        &w2,
        "forl-balance",
        "pub fn record_transfer(crude_barrels: f64) -> bool { crude_barrels > 0.0 }\n",
    );
    let o2 = xtask(&[
        "check-claims",
        "--root",
        w2.to_str().unwrap(),
        "--only",
        "L-6",
    ]);
    assert_eq!(o2.status.code(), Some(8));
    let rows2 = parse_jsonl(&o2);
    assert!(rows2.iter().any(|r| {
        r["kind"] == "finding" && r["rule"] == "L-6" && r["item"] == "record_transfer"
    }));

    // Honest control: typed Money / Amount<MicroBbl> + private f64 helper + physical f64 temp pass.
    let w3 = work_dir("honest_l6");
    make_fixture_ws(
        &w3,
        "forl-balance",
        r#"
pub struct Money(pub i128);
pub struct Amount<U>(pub i128, core::marker::PhantomData<U>);
pub struct MicroBbl;
pub fn settle_price_usd(temp_k: f64, qty: Amount<MicroBbl>) -> Money {
    let _ = temp_k;
    Money(qty.0)
}
fn internal_cost_helper(barrels: f64) -> f64 { barrels * 70.0 }
"#,
    );
    let o3 = xtask(&[
        "check-claims",
        "--root",
        w3.to_str().unwrap(),
        "--only",
        "L-6",
    ]);
    assert_eq!(
        o3.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&o3.stderr)
    );
}

#[test]
fn inv_ret_01_planted_bare_quantity_fails_and_claim_or_refusal_pass() {
    // Planted: public domain fn returning bare Quantity.
    let w1 = work_dir("planted_inv_ret_01");
    make_fixture_ws(
        &w1,
        "forl-balance",
        "pub struct Quantity<D, B>(pub f64, pub core::marker::PhantomData<(D, B)>);\n\
         pub fn crude_yield() -> Quantity<(), ()> { unimplemented!() }\n",
    );
    let o1 = xtask(&["check-claims", "--root", w1.to_str().unwrap()]);
    assert_eq!(o1.status.code(), Some(8));
    let rows1 = parse_jsonl(&o1);
    assert!(rows1.iter().any(|r| {
        r["kind"] == "finding" && r["rule"] == "INV-RET-01" && r["item"] == "crude_yield"
    }));

    // Honest: returns Claim<Quantity<...>> or Refusal.
    let w2 = work_dir("honest_inv_ret_01");
    make_fixture_ws(
        &w2,
        "forl-balance",
        "pub struct Quantity<D, B>(pub f64, pub core::marker::PhantomData<(D, B)>);\n\
         pub struct Claim<T>(pub T);\n\
         pub struct Refusal;\n\
         pub fn crude_yield() -> Result<Claim<Quantity<(), ()>>, Refusal> { Err(Refusal) }\n",
    );
    let o2 = xtask(&["check-claims", "--root", w2.to_str().unwrap()]);
    assert_eq!(
        o2.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&o2.stderr)
    );
}

#[test]
fn check_claims_exits_69_7_and_live_workspace_is_clean() {
    // Unreadable root -> exit 5.
    let w = work_dir("exits");
    let nowhere = w.join("does-not-exist");
    let o5 = xtask(&["check-claims", "--root", nowhere.to_str().unwrap()]);
    assert_eq!(o5.status.code(), Some(5));
    assert!(!String::from_utf8_lossy(&o5.stderr).contains("FORL-REF"));

    // Malformed Rust source -> exit 2.
    let w2 = work_dir("malformed_rs");
    make_fixture_ws(&w2, "forl-balance", "pub fn broken( { ??? }\n");
    let o2 = xtask(&["check-claims", "--root", w2.to_str().unwrap()]);
    assert_eq!(o2.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&o2.stderr).contains("FORL-REF"));

    // Ambiguous duplicate crate name under crates/ -> exit 6.
    let w6 = work_dir("ambiguous_crate");
    make_fixture_ws(&w6, "forl-balance", "pub fn ok() {}\n");
    let dup = w6.join("crates/forl-balance-copy");
    std::fs::create_dir_all(dup.join("src")).unwrap();
    std::fs::write(
        dup.join("Cargo.toml"),
        "[package]\nname = \"forl-balance\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(dup.join("src/lib.rs"), "pub fn ok() {}\n").unwrap();
    let o6 = xtask(&["check-claims", "--root", w6.to_str().unwrap()]);
    assert_eq!(o6.status.code(), Some(6));
    assert!(!String::from_utf8_lossy(&o6.stderr).contains("FORL-REF"));

    // Live workspace passes both L-6 and INV-RET-01 cleanly (exit 0).
    let live = xtask(&["check-claims", "--root", repo_root().to_str().unwrap()]);
    assert_eq!(
        live.status.code(),
        Some(0),
        "live workspace check-claims failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&live.stdout),
        String::from_utf8_lossy(&live.stderr)
    );

    // Unknown flag or missing flag value -> exit 2 (zero FORL-REF).
    let bad_flag = xtask(&["check-claims", "--only-rule", "L-6"]);
    assert_eq!(bad_flag.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&bad_flag.stderr).contains("FORL-REF"));

    let missing_val = xtask(&["check-claims", "--root"]);
    assert_eq!(missing_val.status.code(), Some(2));
}

#[test]
fn l6_and_inv_ret_01_catch_pub_trait_impl_trait_and_generic_value_params() {
    let w = work_dir("trait_and_generic_params");
    make_fixture_ws(
        &w,
        "forl-balance",
        r#"
pub struct Quantity<D, B>(pub f64, pub core::marker::PhantomData<(D, B)>);

pub trait LedgerApi {
    fn set_price_usd(&mut self, amount: f64);
    fn stream_yields(&self) -> impl Iterator<Item = Quantity<(), ()>>;
    fn dynamic_cost(&self) -> Box<dyn Fn() -> Quantity<(), ()>>;
}

pub fn add_barrels(qty: f64) -> bool {
    qty > 0.0
}
"#,
    );
    let out = xtask(&["check-claims", "--root", w.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(8));
    let rows = parse_jsonl(&out);
    assert!(
        rows.iter()
            .any(|r| r["rule"] == "L-6" && r["item"] == "LedgerApi::set_price_usd"),
        "expected pub trait L-6 finding: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r["rule"] == "INV-RET-01" && r["item"] == "LedgerApi::stream_yields"),
        "expected impl Iterator<Item = Quantity> finding: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r["rule"] == "INV-RET-01" && r["item"] == "LedgerApi::dynamic_cost"),
        "expected dyn Fn() -> Quantity finding: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|r| r["rule"] == "L-6" && r["item"] == "add_barrels"),
        "expected generic value param `qty: f64` on `add_barrels` finding: {rows:?}"
    );
}
