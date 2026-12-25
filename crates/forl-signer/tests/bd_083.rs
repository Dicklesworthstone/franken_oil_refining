//! BD-083 acceptance suite (`forl-signer`, S1 bin, `custody-proof` feature):
//! Interactive TTY presence stub (`303 presence_step_missing`), non-durable Ed25519 dev keys
//! carrying `forl_types::KeyClass::NonDurableDev` bound inside signed bytes, public-key-only
//! verification, `OPEN-OWN-19` production refusals (`304 custody_adr_missing`), `forl-wire`
//! `CheckedReceipt` + `forl.receipt.v1` verification, and real `cargo tree` reverse-dependency
//! & island custody scans (honest + planted).

use ed25519_dalek::{Signature, VerifyingKey};
use forl_types::{
    DeterminismClass, Digest32, Encoder, Fix, JsonValue, KeyClass, RefusalPayload,
    refusal_catalogue,
};
use forl_wire::{
    CanonicalRecord, CheckedReceipt, OutcomeSummary, ReproducibilityReceipt, Verified,
};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

/// Any commit id will do here: the receipt repeats what its caller says.
const COMMIT: &str = "508bd303f53031d2f56257f38aefec0b2c59b7b0";

fn signer_bin() -> &'static str {
    env!("CARGO_BIN_EXE_forl-signer")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn temp_dir(tag: &str) -> PathBuf {
    let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("forl-bd083-{}-{}-{seq}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn hex_decode(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    assert!(b.len().is_multiple_of(2));
    let mut out = Vec::with_capacity(b.len() / 2);
    for &[hi_b, lo_b] in b.as_chunks::<2>().0 {
        let hi = (hi_b as char).to_digit(16).unwrap() as u8;
        let lo = (lo_b as char).to_digit(16).unwrap() as u8;
        out.push((hi << 4) | lo);
    }
    out
}

/// Drive `forl-signer` inside a real POSIX pseudo-terminal (PTY) using stdlib `python3` `pty`.
/// If `send_wrong_challenge` is false, responds with the exact issued challenge; otherwise sends a wrong token.
fn run_in_pty(args: &[&str], send_wrong_challenge: bool) -> (i32, String) {
    let py = r#"
import os, pty, re, select, subprocess, sys, time

send_wrong = sys.argv[1] == "wrong"
cmd = sys.argv[2:]
master, slave = pty.openpty()
proc = subprocess.Popen(cmd, stdin=slave, stdout=slave, stderr=slave, close_fds=True)
os.close(slave)

buf = b""
responded = False
# On a busy machine the program can take long to start. The loop ends as soon as it has ended.
deadline = time.time() + 300.0
while time.time() < deadline:
    r, _, _ = select.select([master], [], [], 0.1)
    if r:
        try:
            chunk = os.read(master, 4096)
        except OSError:
            break
        if not chunk:
            break
        buf += chunk
        if not responded:
            m = re.search(rb"PRESENCE-CHALLENGE ([0-9a-f]{12}) ", buf)
            if m:
                ans = b"000000000000\n" if send_wrong else (m.group(1) + b"\n")
                os.write(master, ans)
                responded = True
    if proc.poll() is not None:
        # drain remaining output
        while True:
            r2, _, _ = select.select([master], [], [], 0.05)
            if not r2:
                break
            try:
                chunk = os.read(master, 4096)
            except OSError:
                break
            if not chunk:
                break
            buf += chunk
        break

os.close(master)
rc = proc.wait(timeout=300)
sys.stdout.buffer.write(buf)
sys.exit(rc)
"#;
    let mut cmd = Command::new("python3");
    cmd.arg("-c")
        .arg(py)
        .arg(if send_wrong_challenge { "wrong" } else { "ok" })
        .arg(signer_bin())
        .args(args)
        .env("FORL_SOURCE_COMMIT", COMMIT);
    let out = cmd.output().expect("python3 PTY harness must execute");
    let code = out.status.code().unwrap_or(-1);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    (code, text)
}

fn extract_last_json_line(output: &str) -> JsonValue {
    let line = output
        .lines()
        .map(str::trim)
        .rfind(|l| l.starts_with('{') && l.ends_with('}'))
        .unwrap_or_else(|| panic!("no JSON line found in output:\n{output}"));
    JsonValue::parse(line).unwrap_or_else(|e| panic!("failed to parse JSON `{line}`: {e}"))
}

fn verify_wire_receipt_json(wire: &JsonValue) {
    assert_eq!(
        wire.get("schema").and_then(JsonValue::as_str),
        Some(forl_wire::RECEIPT_SCHEMA)
    );
    let checked_id = wire
        .get("checked_receipt_id")
        .and_then(JsonValue::as_str)
        .unwrap()
        .parse::<Digest32>()
        .unwrap();
    let checked_bytes = hex_decode(
        wire.get("checked_receipt_hex")
            .and_then(JsonValue::as_str)
            .unwrap(),
    );
    let checked = Verified::<CheckedReceipt>::from_wire(checked_id, &checked_bytes)
        .expect("CheckedReceipt must decode and verify digest");
    let checked = checked.body().expect("the verified body");
    assert!(matches!(checked.outcome, OutcomeSummary::Completed { .. }));

    let rec_digest = wire
        .get("reproducibility_receipt_digest")
        .and_then(JsonValue::as_str)
        .unwrap()
        .parse::<Digest32>()
        .unwrap();
    let rec_bytes = hex_decode(
        wire.get("reproducibility_receipt_hex")
            .and_then(JsonValue::as_str)
            .unwrap(),
    );
    let rec = ReproducibilityReceipt::decode(&rec_bytes)
        .expect("forl.receipt.v1 must decode and validate");
    assert_eq!(rec.digest(), rec_digest);
    assert_eq!(
        &checked.receipt, &rec,
        "the checked receipt holds the same receipt"
    );
    // What the receipt names is what stands in this repository, and nothing in it is a stand-in.
    let content = |path: &str| Digest32::of_content(&fs::read(repo_root().join(path)).unwrap());
    assert_eq!(rec.stack_lock, content("Cargo.lock"));
    assert_eq!(rec.run.toolchain, content("rust-toolchain.toml"));
    assert!(rec.rustc_version.contains("nightly-"));
    assert_eq!(rec.run.source_commit.as_str(), COMMIT);
    assert_eq!(rec.determinism.class, DeterminismClass::C4Uncontrolled);
    let none = ["catalogue", "calendars", "battery_or_case"];
    assert_eq!(rec.inputs_declared_none(), none);
}

fn verify_ed25519_independent(
    artifact: &JsonValue,
    forced_key_class: KeyClass,
) -> Result<(), String> {
    let domain = artifact.get("domain").and_then(JsonValue::as_str).unwrap();
    let algorithm = artifact
        .get("algorithm")
        .and_then(JsonValue::as_str)
        .unwrap();
    let artifact_id = artifact
        .get("artifact_id")
        .and_then(JsonValue::as_str)
        .unwrap();
    let signer_key_id = artifact
        .get("signer_key_id")
        .and_then(JsonValue::as_str)
        .unwrap();
    let pub_bytes: [u8; 32] = hex_decode(
        artifact
            .get("signer_public_key_hex")
            .and_then(JsonValue::as_str)
            .unwrap(),
    )
    .try_into()
    .unwrap();
    let role = artifact.get("role").and_then(JsonValue::as_str).unwrap();
    let scope = artifact.get("scope").and_then(JsonValue::as_str).unwrap();
    let class_id = artifact
        .get("class_id")
        .and_then(JsonValue::as_str)
        .unwrap_or("");
    let subject_digest: Digest32 = artifact
        .get("subject_digest")
        .and_then(JsonValue::as_str)
        .unwrap()
        .parse()
        .unwrap();
    let session_cert_id = artifact
        .get("session_cert_id")
        .and_then(JsonValue::as_str)
        .unwrap_or("");
    let device_pub: Vec<u8> = artifact
        .get("device_public_key_hex")
        .and_then(JsonValue::as_str)
        .map(hex_decode)
        .unwrap_or_default();
    let nonce: [u8; 32] = hex_decode(
        artifact
            .get("nonce_hex")
            .and_then(JsonValue::as_str)
            .unwrap(),
    )
    .try_into()
    .unwrap();
    let issued: i64 = match artifact.get("issued_utc_secs").unwrap() {
        JsonValue::Number(n) => n.parse().unwrap(),
        _ => panic!("issued_utc_secs must be number"),
    };
    let expires: i64 = match artifact.get("expires_utc_secs").unwrap() {
        JsonValue::Number(n) => n.parse().unwrap(),
        _ => panic!("expires_utc_secs must be number"),
    };
    let sig_bytes: [u8; 64] = hex_decode(
        artifact
            .get("signature_hex")
            .and_then(JsonValue::as_str)
            .unwrap(),
    )
    .try_into()
    .unwrap();

    let mut enc = Encoder::new();
    enc.field(domain.as_bytes());
    enc.field(&forced_key_class.encode());
    enc.field(algorithm.as_bytes());
    enc.field(artifact_id.as_bytes());
    enc.field(signer_key_id.as_bytes());
    enc.field(&pub_bytes);
    enc.field(role.as_bytes());
    enc.field(scope.as_bytes());
    enc.field(class_id.as_bytes());
    enc.field(subject_digest.as_bytes());
    enc.field(session_cert_id.as_bytes());
    enc.field(&device_pub);
    enc.field(&nonce);
    enc.field(&issued.to_le_bytes());
    enc.field(&expires.to_le_bytes());

    let vk = VerifyingKey::from_bytes(&pub_bytes).map_err(|e| e.to_string())?;
    let sig = Signature::from_bytes(&sig_bytes);
    vk.verify_strict(&enc.into_bytes(), &sig)
        .map_err(|e| e.to_string())
}

#[test]
fn mint_without_presence_fails_and_presence_missing_303() {
    let dir = temp_dir("no-presence");
    let key_path = dir.join("dev.key.json");
    let refusal_log = dir.join("refusal.jsonl");
    let cat = refusal_catalogue().unwrap();

    // 1. Piped stdin + fake env-var bypass attempt MUST refuse 303 presence_step_missing (exit 7) and write NO key!
    let mut child = Command::new(signer_bin())
        .args([
            "mint-dev-key",
            "--key-id",
            "dev-pipe-1",
            "--role",
            "OpsManager",
            "--scope",
            "SITE-000412",
            "--out-key",
            key_path.to_str().unwrap(),
            "--refusal-log",
            refusal_log.to_str().unwrap(),
        ])
        .env("FORL_SIGNER_PRESENCE", "1")
        .env("FORL_SOURCE_COMMIT", COMMIT)
        .env("FORL_SKIP_PRESENCE", "true")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"deadbeefcafe\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(7),
        "303 presence_step_missing exits 7"
    );
    assert!(
        !key_path.exists(),
        "no key file may be written when presence fails"
    );

    let payload = RefusalPayload::from_json(std::str::from_utf8(&out.stdout).unwrap().trim())
        .expect("stdout must be a canonical RefusalPayload JSON");
    payload.check_registered(cat).unwrap();
    assert_eq!(payload.code().value(), 303);
    assert_eq!(payload.subcase(), Some("presence_step_missing"));
    assert_eq!(payload.exit().value(), 7);
    assert_eq!(
        payload.fix(),
        &Fix::None {
            why: "perform the presence step on Z-SIGNER".into()
        }
    );

    // Refusal JSONL log records §72.3 fields cleanly.
    let log_text = fs::read_to_string(&refusal_log).unwrap();
    assert!(log_text.contains("\"presence_step_missing\""));
    assert!(log_text.contains("\"forl-signer\""));

    // 2. Real PTY with WRONG challenge response MUST also refuse 303 (exit 7) and write NO key!
    let (rc, pty_out) = run_in_pty(
        &[
            "mint-dev-key",
            "--key-id",
            "dev-wrong-1",
            "--role",
            "OpsManager",
            "--scope",
            "SITE-000412",
            "--out-key",
            key_path.to_str().unwrap(),
        ],
        true,
    );
    assert_eq!(rc, 7, "wrong PTY challenge must exit 7; output:\n{pty_out}");
    assert!(
        !key_path.exists(),
        "wrong PTY challenge must not write any key file"
    );
    let p_wrong = extract_last_json_line(&pty_out);
    assert_eq!(
        p_wrong.get("subcase").and_then(JsonValue::as_str),
        Some("presence_step_missing")
    );

    let _ = fs::remove_dir_all(&dir);
}

/// A receipt that cannot name its commit would be worth nothing, so nobody is even asked for the challenge.
#[test]
fn mint_without_a_source_commit_exits_2_and_writes_nothing() {
    let dir = temp_dir("no-commit");
    let key_path = dir.join("dev.key.json");
    for commit in ["", "508bd303", "0000000000000000000000000000000000000000"] {
        let out = Command::new(signer_bin())
            .args(["mint-dev-key", "--key-id", "dev-1", "--role", "OpsManager"])
            .args([
                "--scope",
                "SITE-000412",
                "--out-key",
                key_path.to_str().unwrap(),
            ])
            .env("FORL_SOURCE_COMMIT", commit)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{commit:?}");
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(said.contains("FORL_SOURCE_COMMIT"), "{said}");
        assert!(!key_path.exists());
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mint_with_presence_dev_key_tag_bound_and_wire_receipt_valid() {
    let dir = temp_dir("mint-pty");
    let root_key = dir.join("root.key.json");
    let root_att = dir.join("root.att.json");
    let dev_key = dir.join("device.key.json");
    let cert_path = dir.join("session_cert.json");
    let tok_path = dir.join("a2_token.json");
    let grant_path = dir.join("grant.json");
    let rat_path = dir.join("ratification.json");
    let auth_log = dir.join("authority.jsonl");

    // 1. Mint dev root key over real PTY.
    let (rc, out) = run_in_pty(
        &[
            "mint-dev-key",
            "--key-id",
            "dev-root-01",
            "--role",
            "SecurityLead",
            "--scope",
            "SITE-000412",
            "--out-key",
            root_key.to_str().unwrap(),
            "--out-attestation",
            root_att.to_str().unwrap(),
            "--authority-log",
            auth_log.to_str().unwrap(),
        ],
        false,
    );
    assert_eq!(rc, 0, "mint-dev-key over PTY failed:\n{out}");
    assert!(root_key.exists());
    assert!(root_att.exists());

    // Private key secret seed must NEVER appear in stdout or authority.jsonl (INV-STORE-03)!
    let key_file_json = JsonValue::parse(&fs::read_to_string(&root_key).unwrap()).unwrap();
    let secret_hex = key_file_json
        .get("secret_seed_hex")
        .and_then(JsonValue::as_str)
        .unwrap();
    assert!(!out.contains(secret_hex), "secret seed leaked to stdout!");
    let auth_text = fs::read_to_string(&auth_log).unwrap();
    assert!(
        !auth_text.contains(secret_hex),
        "secret seed leaked to authority.jsonl!"
    );

    let parsed = extract_last_json_line(&out);
    let pk_obj = parsed.get("public_key").unwrap();
    assert_eq!(
        pk_obj.get("algorithm").and_then(JsonValue::as_str),
        Some("Ed25519")
    );
    assert_eq!(
        pk_obj.get("key_class").and_then(JsonValue::as_str),
        Some("NonDurableDev")
    );
    let att_obj = parsed.get("attestation").unwrap();
    verify_wire_receipt_json(parsed.get("wire_receipt").unwrap());

    // Independent public-key-only Ed25519 verification passes for NonDurableDev, FAILS for Durable!
    verify_ed25519_independent(att_obj, KeyClass::NonDurableDev)
        .expect("public-key-only Ed25519 verification must pass with NonDurableDev");
    assert!(
        verify_ed25519_independent(att_obj, KeyClass::Durable).is_err(),
        "stripping or altering KeyClass::NonDurableDev -> Durable MUST break Ed25519 verification"
    );

    // Mutated artifact JSON file also fails `forl-signer verify-artifact`!
    let tampered_path = dir.join("tampered.att.json");
    let raw_att = fs::read_to_string(&root_att).unwrap();
    let tampered_att = raw_att.replace("\"NonDurableDev\"", "\"Durable\"");
    assert_ne!(raw_att, tampered_att);
    fs::write(&tampered_path, tampered_att).unwrap();
    let v_ok = Command::new(signer_bin())
        .args(["verify-artifact", "--artifact", root_att.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(v_ok.status.code(), Some(0));
    let v_bad = Command::new(signer_bin())
        .args([
            "verify-artifact",
            "--artifact",
            tampered_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        v_bad.status.code(),
        Some(7),
        "tampered KeyClass artifact must fail verify-artifact"
    );

    // 2. Mint device dev key -> ApproverSessionCert (<= 12h) -> A2 HumanAuthorityToken (<= 15m) -> Grant -> Ratification.
    let (rc, dev_out) = run_in_pty(
        &[
            "mint-dev-key",
            "--key-id",
            "dev-handset-01",
            "--role",
            "OpsManager",
            "--scope",
            "SITE-000412",
            "--out-key",
            dev_key.to_str().unwrap(),
        ],
        false,
    );
    assert_eq!(rc, 0, "device key mint failed:\n{dev_out}");
    let dev_pub_hex = extract_last_json_line(&dev_out)
        .get("public_key")
        .unwrap()
        .get("public_key_hex")
        .and_then(JsonValue::as_str)
        .unwrap()
        .to_owned();

    let (rc, cert_out) = run_in_pty(
        &[
            "mint-session-cert",
            "--key",
            root_key.to_str().unwrap(),
            "--id",
            "cert-shift-01",
            "--role",
            "OpsManager",
            "--scope",
            "SITE-000412",
            "--device-pub",
            &dev_pub_hex,
            "--issued",
            "1760000000",
            "--expires",
            "1760028800",
            "--out",
            cert_path.to_str().unwrap(),
        ],
        false,
    );
    assert_eq!(rc, 0, "mint-session-cert failed:\n{cert_out}");
    let cert_json = extract_last_json_line(&cert_out);
    verify_wire_receipt_json(cert_json.get("wire_receipt").unwrap());
    verify_ed25519_independent(cert_json.get("artifact").unwrap(), KeyClass::NonDurableDev)
        .unwrap();

    let effect_digest = Digest32::of("forl.test.bd083", b"effect-ops-target-1").to_string();
    let (rc, tok_out) = run_in_pty(
        &[
            "mint-a2-token",
            "--key",
            dev_key.to_str().unwrap(),
            "--id",
            "tok-a2-001",
            "--role",
            "OpsManager",
            "--scope",
            "SITE-000412",
            "--class",
            "DC-OPS",
            "--effect-digest",
            &effect_digest,
            "--session-cert",
            "cert-shift-01",
            "--issued",
            "1760000100",
            "--expires",
            "1760000700",
            "--out",
            tok_path.to_str().unwrap(),
            "--authority-log",
            auth_log.to_str().unwrap(),
        ],
        false,
    );
    assert_eq!(rc, 0, "mint-a2-token failed:\n{tok_out}");
    let tok_json = extract_last_json_line(&tok_out);
    verify_wire_receipt_json(tok_json.get("wire_receipt").unwrap());
    verify_ed25519_independent(tok_json.get("artifact").unwrap(), KeyClass::NonDurableDev).unwrap();

    // Dev DelegationGrant & Ratification also bind NonDurableDev and emit valid wire receipts.
    let (rc, g_out) = run_in_pty(
        &[
            "mint-grant",
            "--key",
            root_key.to_str().unwrap(),
            "--id",
            "grant-dev-01",
            "--role",
            "VpOperations",
            "--scope",
            "SITE-000412",
            "--class",
            "DC-SCHED",
            "--subject-digest",
            &effect_digest,
            "--issued",
            "1760000000",
            "--expires",
            "1760086400",
            "--out",
            grant_path.to_str().unwrap(),
        ],
        false,
    );
    assert_eq!(rc, 0, "mint-grant failed:\n{g_out}");
    verify_wire_receipt_json(extract_last_json_line(&g_out).get("wire_receipt").unwrap());

    let (rc, r_out) = run_in_pty(
        &[
            "mint-ratification",
            "--key",
            root_key.to_str().unwrap(),
            "--id",
            "rat-dev-01",
            "--role",
            "ProcessLead",
            "--scope",
            "SITE-000412",
            "--subject-digest",
            &effect_digest,
            "--issued",
            "1760000000",
            "--expires",
            "1760086400",
            "--out",
            rat_path.to_str().unwrap(),
        ],
        false,
    );
    assert_eq!(rc, 0, "mint-ratification failed:\n{r_out}");
    verify_wire_receipt_json(extract_last_json_line(&r_out).get("wire_receipt").unwrap());

    // Zero/invalid job budget is refused before presence (exit 2).
    let bad_budget = Command::new(signer_bin())
        .args([
            "mint-dev-key",
            "--key-id",
            "bad-budget",
            "--role",
            "OpsManager",
            "--scope",
            "SITE-000412",
            "--out-key",
            dir.join("never.key").to_str().unwrap(),
            "--budget-cores",
            "0",
        ])
        .output()
        .unwrap();
    assert_eq!(bad_budget.status.code(), Some(2));
    assert!(!dir.join("never.key").exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn production_ops_304_custody_adr_missing() {
    let dir = temp_dir("prod-ops");
    let refusal_log = dir.join("refusal.jsonl");
    let rulings = repo_root().join("registries/owner_rulings.toml");
    let cat = refusal_catalogue().unwrap();

    for (cli_cmd, op_name) in [
        ("create-production-key", "create_production_key"),
        ("run-production-ceremony", "run_production_ceremony"),
        ("activate-signature-slot", "activate_signature_slot"),
    ] {
        let prod_key = dir.join(format!("{op_name}.never.key"));
        let out = Command::new(signer_bin())
            .args([
                cli_cmd,
                "--owner-rulings",
                rulings.to_str().unwrap(),
                "--out-key",
                prod_key.to_str().unwrap(),
                "--refusal-log",
                refusal_log.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            !prod_key.exists(),
            "{cli_cmd} must never write any key file while OPEN-OWN-19 is unruled"
        );
        assert_eq!(
            out.status.code(),
            Some(7),
            "{cli_cmd} must exit 7 under OPEN-OWN-19 Default"
        );
        let payload = RefusalPayload::from_json(std::str::from_utf8(&out.stdout).unwrap().trim())
            .expect("stdout must be a valid RefusalPayload JSON");
        payload.check_registered(cat).unwrap();
        assert_eq!(payload.code().value(), 304);
        assert_eq!(payload.subcase(), Some("custody_adr_missing"));
        assert_eq!(payload.exit().value(), 7);
        assert!(
            payload.what().contains(op_name),
            "{cli_cmd} payload must name refused operation `{op_name}`: {}",
            payload.what()
        );
        assert!(
            payload.what().contains("OPEN-OWN-19"),
            "{cli_cmd} payload must name OPEN-OWN-19: {}",
            payload.what()
        );
        assert_eq!(
            payload.fix(),
            &Fix::HumanAct {
                act: "owner ruling OPEN-OWN-19".into(),
                role: "owner / security lead".into(),
            }
        );
    }

    let log_lines: Vec<String> = fs::read_to_string(&refusal_log)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(log_lines.len(), 3);
    assert!(log_lines.iter().all(|l| l.contains("custody_adr_missing")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn reverse_deps_agent_binaries_empty_planted_and_island_scans() {
    let root = repo_root();
    let dir = temp_dir("custody-scan");

    // 1. Live workspace check with checked-in M0 scope list (`forl-cli` on main workspace; `forl-fsim-worker` uncreated yet).
    let scope_m0 = root.join("tests/fixtures/bd_083/agent_binaries_m0.toml");
    let out = Command::new(signer_bin())
        .args([
            "custody-scan",
            "--scope-file",
            scope_m0.to_str().unwrap(),
            "--workspace",
            root.to_str().unwrap(),
            "--allow-uncreated-manifests",
        ])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "live workspace custody-scan must pass:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let live_json = extract_last_json_line(&String::from_utf8_lossy(&out.stdout));
    assert_eq!(live_json.get("passed"), Some(&JsonValue::Bool(true)));

    // 2. Planted agent binary linking forl-signer MUST fail with exit 8 and name the reverse edge!
    let planted_agent_scope = dir.join("planted_agent_scope.toml");
    fs::write(
        &planted_agent_scope,
        format!(
            "schema_version = 1\n\
             [[binary]]\nname = \"forl-cli\"\nmanifest = \"{}\"\nphase = \"M0\"\nisland = false\n\
             [[binary]]\nname = \"forl-fsim-worker\"\nmanifest = \"{}\"\nphase = \"M0\"\nisland = true\n",
            root.join("tests/fixtures/bd_083/planted_agent_links_signer/Cargo.toml")
                .display(),
            root.join("tests/fixtures/bd_083/honest_island_no_signer/Cargo.toml")
                .display(),
        ),
    )
    .unwrap();
    let out_planted_agent = Command::new(signer_bin())
        .args([
            "custody-scan",
            "--scope-file",
            planted_agent_scope.to_str().unwrap(),
            "--workspace",
            root.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        out_planted_agent.status.code(),
        Some(8),
        "planted agent binary linking forl-signer MUST fail"
    );
    let s_planted = String::from_utf8_lossy(&out_planted_agent.stdout);
    assert!(s_planted.contains("reverse_edge_found"));
    assert!(s_planted.contains("forl-cli"));

    // 3. Honest island workspace (no forl-signer) records `absent` and passes!
    let honest_pair_scope = dir.join("honest_pair_scope.toml");
    fs::write(
        &honest_pair_scope,
        format!(
            "schema_version = 1\n\
             [[binary]]\nname = \"forl-cli\"\nmanifest = \"Cargo.toml\"\nphase = \"M0\"\nisland = false\n\
             [[binary]]\nname = \"forl-fsim-worker\"\nmanifest = \"{}\"\nphase = \"M0\"\nisland = true\n",
            root.join("tests/fixtures/bd_083/honest_island_no_signer/Cargo.toml")
                .display(),
        ),
    )
    .unwrap();
    let out_honest_island = Command::new(signer_bin())
        .args([
            "custody-scan",
            "--scope-file",
            honest_pair_scope.to_str().unwrap(),
            "--workspace",
            root.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        out_honest_island.status.code(),
        Some(0),
        "honest workspace + honest island must pass:\n{}",
        String::from_utf8_lossy(&out_honest_island.stdout)
    );
    assert!(String::from_utf8_lossy(&out_honest_island.stdout).contains("\"absent\""));

    // 4. Planted island workspace linking forl-signer MUST fail!
    let planted_island_scope = dir.join("planted_island_scope.toml");
    fs::write(
        &planted_island_scope,
        format!(
            "schema_version = 1\n\
             [[binary]]\nname = \"forl-cli\"\nmanifest = \"Cargo.toml\"\nphase = \"M0\"\nisland = false\n\
             [[binary]]\nname = \"forl-fsim-worker\"\nmanifest = \"{}\"\nphase = \"M0\"\nisland = true\n",
            root.join("tests/fixtures/bd_083/planted_island_links_signer/Cargo.toml")
                .display(),
        ),
    )
    .unwrap();
    let out_planted_island = Command::new(signer_bin())
        .args([
            "custody-scan",
            "--scope-file",
            planted_island_scope.to_str().unwrap(),
            "--workspace",
            root.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        out_planted_island.status.code(),
        Some(8),
        "planted island linking forl-signer MUST fail"
    );
    assert!(String::from_utf8_lossy(&out_planted_island.stdout).contains("reverse_edge_found"));

    // 5. Planted island with missing Cargo.lock MUST fail as cargo_error (never a silent pass!).
    let missing_lock_scope = dir.join("missing_lock_scope.toml");
    fs::write(
        &missing_lock_scope,
        format!(
            "schema_version = 1\n\
             [[binary]]\nname = \"forl-cli\"\nmanifest = \"Cargo.toml\"\nphase = \"M0\"\nisland = false\n\
             [[binary]]\nname = \"forl-fsim-worker\"\nmanifest = \"{}\"\nphase = \"M0\"\nisland = true\n",
            root.join("tests/fixtures/bd_083/planted_island_missing_lockfile/Cargo.toml")
                .display(),
        ),
    )
    .unwrap();
    let out_missing_lock = Command::new(signer_bin())
        .args([
            "custody-scan",
            "--scope-file",
            missing_lock_scope.to_str().unwrap(),
            "--workspace",
            root.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        out_missing_lock.status.code(),
        Some(8),
        "missing island Cargo.lock MUST fail the scan, never pass silently"
    );
    assert!(String::from_utf8_lossy(&out_missing_lock.stdout).contains("cargo_error"));

    // 6. Agent binary scope list completeness: empty or missing forl-cli or forl-fsim-worker MUST fail!
    for (name, body) in [
        ("empty.toml", "schema_version = 1\n"),
        (
            "missing_worker.toml",
            "schema_version = 1\n[[binary]]\nname = \"forl-cli\"\nmanifest = \"Cargo.toml\"\nphase = \"M0\"\nisland = false\n",
        ),
        (
            "missing_cli.toml",
            "schema_version = 1\n[[binary]]\nname = \"forl-fsim-worker\"\nmanifest = \"workers/fsim-worker/Cargo.toml\"\nphase = \"M0\"\nisland = true\n",
        ),
    ] {
        let p = dir.join(name);
        fs::write(&p, body).unwrap();
        let o = Command::new(signer_bin())
            .args([
                "custody-scan",
                "--scope-file",
                p.to_str().unwrap(),
                "--workspace",
                root.to_str().unwrap(),
                "--allow-uncreated-manifests",
            ])
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(8),
            "incomplete scope list `{name}` MUST fail (no vacuous pass)"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}
