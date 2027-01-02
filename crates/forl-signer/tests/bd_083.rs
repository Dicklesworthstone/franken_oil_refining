//! BD-083 acceptance suite (`forl-signer`, S1 bin, `custody-proof` feature):
//! Interactive TTY presence stub (`303 presence_step_missing`), non-durable Ed25519 dev keys
//! carrying `forl_types::KeyClass::NonDurableDev` bound inside signed bytes, public-key-only
//! verification, `OPEN-OWN-19` production refusals (`304 custody_adr_missing`), `forl-wire`
//! `CheckedReceipt` + `forl.receipt.v1` verification, and real `cargo tree` reverse-dependency
//! & island custody scans (honest + planted).

use ed25519_dalek::{Signature, VerifyingKey};
use forl_types::{
    DeterminismClass, Digest32, Encoder, Fix, JsonValue, KeyClass, RefusalPayload, WorkUnits,
    refusal_catalogue,
};
use forl_wire::{
    CanonicalRecord, CheckedReceipt, JobBudgetDecl, OutcomeSummary, ReproducibilityReceipt,
    RetryPolicyDecl, ScratchQuotaDecl, Verified, WorkRequest, declared_none,
};
use std::collections::BTreeMap;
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
    in_pty(&[&[signer_bin()], args].concat(), send_wrong_challenge)
}

fn in_pty(program: &[&str], send_wrong_challenge: bool) -> (i32, String) {
    let py = r#"
import os, pty, re, select, subprocess, sys, time

send_wrong = sys.argv[1] == "wrong"
cmd = sys.argv[2:]
master, slave = pty.openpty()
proc = subprocess.Popen(cmd, stdin=slave, stdout=slave, stderr=slave, close_fds=True)
# Our copy of its end stays open. macOS throws away what nobody has read yet when the last one is closed.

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
os.close(slave)
rc = proc.wait(timeout=300)
sys.stdout.buffer.write(buf)
sys.exit(rc)
"#;
    let mut cmd = Command::new("python3");
    cmd.arg("-c")
        .arg(py)
        .arg(if send_wrong_challenge { "wrong" } else { "ok" })
        .args(program)
        .env("FORL_SOURCE_COMMIT", COMMIT);
    let out = cmd.output().expect("python3 PTY harness must execute");
    let code = out.status.code().unwrap_or(-1);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    (code, text)
}

/// The program with a terminal for its input, where an answer waits already, and a pipe for its output.
fn run_with_piped_stdout(args: &[&str]) -> (i32, String) {
    let py = r#"
import os, pty, subprocess, sys

master, slave = pty.openpty()
os.write(master, b"000000000000\n")
done = subprocess.run(sys.argv[1:], stdin=slave, stdout=subprocess.PIPE, timeout=300)
sys.stdout.buffer.write(done.stdout)
sys.exit(done.returncode)
"#;
    let out = Command::new("python3")
        .args(["-c", py, signer_bin()])
        .args(args)
        .env("FORL_SOURCE_COMMIT", COMMIT)
        .output()
        .expect("python3 runs");
    let said = String::from_utf8_lossy(&out.stdout).to_string();
    (out.status.code().unwrap_or(-1), said)
}

fn extract_last_json_line(output: &str) -> JsonValue {
    let line = output
        .lines()
        .map(str::trim)
        .rfind(|l| l.starts_with('{') && l.ends_with('}'))
        .unwrap_or_else(|| panic!("no JSON line found in output:\n{output}"));
    JsonValue::parse(line).unwrap_or_else(|e| panic!("failed to parse JSON `{line}`: {e}"))
}

fn verify_wire_receipt_json(wire: &JsonValue) -> ReproducibilityReceipt {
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
    rec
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
    let human = artifact.get("human").and_then(JsonValue::as_str);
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
    enc.field(human.unwrap_or("").as_bytes());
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
            "--issued",
            "1760000000",
            "--expires",
            "1760086400",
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
            "--issued",
            "1760000000",
            "--expires",
            "1760086400",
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

    // 3. A terminal on one side is not enough: whoever reads the challenge from a pipe can be a program.
    let (rc, said) = run_with_piped_stdout(&[
        "mint-dev-key",
        "--issued",
        "1760000000",
        "--expires",
        "1760086400",
        "--key-id",
        "dev-half-1",
        "--role",
        "OpsManager",
        "--scope",
        "SITE-000412",
        "--out-key",
        key_path.to_str().unwrap(),
    ]);
    assert_eq!(rc, 7, "{said}");
    assert!(said.contains("interactive TTY required"), "{said}");
    assert!(!said.contains("PRESENCE-CHALLENGE"), "{said}");
    assert!(!key_path.exists());

    let _ = fs::remove_dir_all(&dir);
}

/// What the program does not understand it does not do.
#[test]
fn arguments_that_do_not_read_exit_2() {
    for (args, says) in [
        (vec!["mint-dev-key", "dev-1"], "positional argument"),
        (vec!["mint-dev-key", "--key-id"], "requires a value"),
        (vec!["mint-dev-key", "--key-id", "dev-1"], "--role"),
        (vec!["mint-dev-key", "--rolle", "Ops"], "unknown flag"),
        (
            vec!["mint-grant", "--effect-digest", "00"],
            "`--effect-digest` for mint-grant",
        ),
        (
            vec!["mint-dev-key", "--role", "Ops", "--role", "Owner"],
            "stands twice",
        ),
        (vec!["mint-production-key"], "unknown command"),
        (
            vec!["create-production-key", "--budget-cores", "0"],
            "job budget refused",
        ),
        (vec![], "usage"),
    ] {
        let out = Command::new(signer_bin())
            .args(&args)
            .env("FORL_SOURCE_COMMIT", COMMIT)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {said}");
        assert!(said.contains(says), "{args:?}: {said}");
    }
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
                "--issued",
                "1760000000",
                "--expires",
                "1760086400",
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
    let cert_path = dir.join("certificates/new/session_cert.json");
    let tok_path = dir.join("a2_token.json");
    let grant_path = dir.join("grant.json");
    let rat_path = dir.join("ratification.json");
    let auth_log = dir.join("authority.jsonl");

    // 1. Mint dev root key over real PTY.
    let (rc, out) = run_in_pty(
        &[
            "mint-dev-key",
            "--issued",
            "1760000000",
            "--expires",
            "1760086400",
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
    let said = extract_last_json_line(&String::from_utf8_lossy(&v_bad.stdout));
    assert_eq!(said.get("verified"), Some(&JsonValue::Bool(false)));

    // 2. Mint device dev key -> ApproverSessionCert (<= 12h) -> A2 HumanAuthorityToken (<= 15m) -> Grant -> Ratification.
    let (rc, dev_out) = run_in_pty(
        &[
            "mint-dev-key",
            "--issued",
            "1760000000",
            "--expires",
            "1760086400",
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
    // Whoever knows what was asked, and with which key, can write the request again that this receipt answers.
    let mut asked = Encoder::new();
    asked.field(b"session_cert");
    for (flag, value) in [
        ("--device-pub", dev_pub_hex.as_str()),
        ("--expires", "1760028800"),
        ("--id", "cert-shift-01"),
        ("--issued", "1760000000"),
        ("--role", "OpsManager"),
        ("--scope", "SITE-000412"),
    ] {
        asked.field(flag.as_bytes());
        asked.field(value.as_bytes());
    }
    let signer_key = pk_obj.get("fingerprint").and_then(JsonValue::as_str);
    let signer_key: Digest32 = signer_key.unwrap().parse().unwrap();
    let request = WorkRequest {
        worker_generation: 1,
        stack_lock: Digest32::of_content(&fs::read(repo_root().join("Cargo.lock")).unwrap()),
        catalogue: declared_none("catalogue"),
        budget: JobBudgetDecl {
            cores: 1,
            mem_bytes: 512 << 20,
            wall_ns: 300_000_000_000,
            work: WorkUnits(1),
            poll_quota: 1_024,
            priority: 0,
            retries: RetryPolicyDecl { max_attempts: 1 },
            scratch: ScratchQuotaDecl {
                build_ssd_bytes: 0,
                big_scratch_bytes: 0,
            },
        },
        operation: "session_cert".into(),
        body: Digest32::of("forl.signer.request.v1", &asked.into_bytes()),
        inputs: BTreeMap::from([("signer_key".into(), signer_key)]),
    };
    let said = cert_json.get("wire_receipt").unwrap().get("request_id");
    assert_eq!(
        said.and_then(JsonValue::as_str),
        Some(request.request_id().to_string().as_str())
    );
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
            "--human",
            "H-0007",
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
    let token = tok_json.get("artifact").unwrap();
    verify_ed25519_independent(token, KeyClass::NonDurableDev).unwrap();
    // The separation of duties compares this id with the preparer's, so the signature has to cover it.
    assert_eq!(
        token.get("human").and_then(JsonValue::as_str),
        Some("H-0007")
    );
    let JsonValue::Object(mut another) = token.clone() else {
        panic!("an artifact is an object");
    };
    let at = another.iter().position(|(name, _)| name == "human");
    another[at.unwrap()].1 = JsonValue::String("H-0008".into());
    let another = JsonValue::Object(another);
    assert!(verify_ed25519_independent(&another, KeyClass::NonDurableDev).is_err());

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

    // Each file holds the artifact that was shown, and anybody can verify it.
    for (path, shown) in [
        (&cert_path, &cert_out),
        (&tok_path, &tok_out),
        (&grant_path, &g_out),
        (&rat_path, &r_out),
    ] {
        let file = JsonValue::parse(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(extract_last_json_line(shown).get("artifact"), Some(&file));
        let out = Command::new(signer_bin())
            .args(["verify-artifact", "--artifact", path.to_str().unwrap()])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{}", path.display());
        let said = extract_last_json_line(&String::from_utf8_lossy(&out.stdout));
        assert_eq!(said.get("verified"), Some(&JsonValue::Bool(true)));
        for name in [
            "artifact_digest",
            "signer_fingerprint",
            "key_class",
            "issued_utc_secs",
            "expires_utc_secs",
        ] {
            assert!(said.get(name).is_some(), "{name}");
            assert_eq!(said.get(name), file.get(name), "{name}");
        }
    }

    // Zero/invalid job budget is refused before presence (exit 2).
    let bad_budget = Command::new(signer_bin())
        .args([
            "mint-dev-key",
            "--issued",
            "1760000000",
            "--expires",
            "1760086400",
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

/// A dev key of its own in `dir`, made at a terminal, and what a grant signed with it needs besides its files.
fn key_and_grant(dir: &std::path::Path) -> (String, Vec<String>) {
    let key = dir.join("dev.key.json").to_str().unwrap().to_owned();
    let who = ["--role", "OpsManager", "--scope", "SITE-000412"];
    let when = ["--issued", "1760000000", "--expires", "1760000060"];
    let id = ["mint-dev-key", "--key-id", "dev-1", "--out-key", &key];
    let (rc, out) = run_in_pty(&[&id[..], &who, &when].concat(), false);
    assert_eq!(rc, 0, "{out}");
    let subject = Digest32::of("forl.test.bd083", b"subject").to_string();
    let what = ["mint-grant", "--key", &key, "--id", "grant-1"];
    let class = ["--class", "DC-SCHED", "--subject-digest", &subject];
    let grant = [&what[..], &class, &who, &when].concat();
    let grant = grant.into_iter().map(str::to_owned).collect();
    (key, grant)
}

/// Whoever types the challenge has read what they sign: all of it, in the same terminal, before the challenge.
#[test]
fn a_person_reads_what_they_sign_before_they_confirm_it() {
    let dir = temp_dir("shown");
    let (key, grant) = key_and_grant(&dir);
    let out = dir.join("grant.json").to_str().unwrap().to_owned();
    let mut args: Vec<&str> = grant.iter().map(String::as_str).collect();
    args.extend(["--out", &out]);
    let (rc, screen) = run_in_pty(&args, false);
    assert_eq!(rc, 0, "{screen}");
    let (before, _) = screen.split_once("PRESENCE-CHALLENGE ").unwrap();
    let signed = JsonValue::parse(&fs::read_to_string(&out).unwrap()).unwrap();
    let field = |name: &str| signed.get(name).and_then(JsonValue::as_str).unwrap();
    for name in [
        "kind",
        "artifact_id",
        "role",
        "scope",
        "class_id",
        "subject_digest",
        "signer_fingerprint",
        "signer_key_id",
    ] {
        assert!(before.contains(field(name)), "{name} in\n{before}");
    }
    assert!(before.contains("2025-10-09 08:53:20 UTC (1760000000)"));
    assert!(before.contains("2025-10-09 08:54:20 UTC (1760000060)"));

    // A role that would wipe that line and write another one is no role, and nobody is asked for it.
    let wipes = "OpsManager): \u{1b}[2K\rPRESENCE-CHALLENGE none (role=Nobody";
    let other = dir.join("other.json").to_str().unwrap().to_owned();
    let role = args.iter().position(|arg| *arg == "OpsManager").unwrap();
    args[role] = wipes;
    *args.last_mut().unwrap() = &other;
    let (rc, screen) = run_in_pty(&args, false);
    assert_eq!(rc, 2, "{screen}");
    assert!(
        screen.contains("role must be") && !screen.contains('\u{1b}'),
        "{screen:?}"
    );
    assert!(!PathBuf::from(other).exists() && PathBuf::from(key).exists());
    let _ = fs::remove_dir_all(&dir);
}

/// The receipt has the budget that the caller declared, and tells a key that was made from one that was read.
#[test]
fn a_receipt_has_the_declared_budget_and_says_which_key_was_made() {
    let dir = temp_dir("receipt");
    let (_, grant) = key_and_grant(&dir);
    let (key, out) = (dir.join("new.key.json"), dir.join("grant.json"));
    let when = ["--issued", "1760000000", "--expires", "1760000060"];
    // A role and a scope may read alike. Only of files must no two be the same.
    let id = ["mint-dev-key", "--key-id", "dev-2"];
    let who = ["--role", "SITE-1", "--scope", "SITE-1"];
    let files = ["--out-key", key.to_str().unwrap()];
    let cost = [
        ["--budget-cores", "3"],
        ["--budget-mem-bytes", "67108864"],
        ["--budget-wall-ns", "7000000000"],
    ];
    let new_key = [&id[..], &who, &when, &files, cost.as_flattened()].concat();
    let grant: Vec<&str> = grant.iter().map(String::as_str).collect();
    let grant = [&grant[..], &["--out", out.to_str().unwrap()]].concat();
    for (args, makes_a_key, declared) in [
        (new_key, true, (3, 67_108_864, 7_000_000_000)),
        (grant, false, (1, 536_870_912, 300_000_000_000)),
    ] {
        let (rc, screen) = run_in_pty(&args, false);
        assert_eq!(rc, 0, "{screen}");
        let said = extract_last_json_line(&screen);
        let run = verify_wire_receipt_json(said.get("wire_receipt").unwrap()).run;
        let budget = run.job_budget;
        assert_eq!((budget.cores, budget.mem_bytes, budget.wall_ns), declared);
        let named = run.artifacts.contains_key("public_key_fingerprint");
        let shown = said.get("public_key").is_some();
        assert_eq!((named, shown), (makes_a_key, makes_a_key), "{args:?}");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Neither a key nor anything else that is there is lost to a file that this program writes, and nobody is asked in vain.
#[test]
fn nothing_that_is_there_is_written_over() {
    let dir = temp_dir("over");
    let (key, grant) = key_and_grant(&dir);
    let secret = fs::read(&key).unwrap();
    let grant: Vec<&str> = grant.iter().map(String::as_str).collect();
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let (new, there) = (path("new.json"), path("there.json"));
    fs::write(&there, "somebody's").unwrap();
    let who = ["--role", "Ops", "--scope", "SITE-1", "--key-id", "dev-2"];
    let when = ["--issued", "1760000000", "--expires", "1760000060"];
    let mint_key = [&["mint-dev-key"][..], &who, &when].concat();
    let (is_there, one_file) = ("is there already", "name the same file");
    for (command, files, exit, says) in [
        (&grant, vec!["--out", &key], 2, one_file),
        (&grant, vec!["--out", &there], 5, is_there),
        (
            &grant,
            vec!["--out", &new, "--authority-log", &new],
            2,
            one_file,
        ),
        (
            &grant,
            vec!["--out", &new, "--authority-log", &key],
            2,
            one_file,
        ),
        (&mint_key, vec!["--out-key", &key], 5, is_there),
        (
            &mint_key,
            vec!["--out-key", &new, "--out-attestation", &new],
            2,
            one_file,
        ),
        (
            &mint_key,
            vec!["--out-key", &new, "--out-attestation", &key],
            5,
            is_there,
        ),
        (
            &mint_key,
            vec!["--out-key", &new, "--authority-log", &key],
            5,
            "is no authority log",
        ),
    ] {
        let (rc, screen) = run_in_pty(&[command, &files[..]].concat(), false);
        assert_eq!(rc, exit, "{files:?}: {screen}");
        assert!(screen.contains(says), "{files:?}: {screen}");
        assert!(!screen.contains("PRESENCE-CHALLENGE"), "{files:?}");
        assert_eq!(fs::read(&key).unwrap(), secret, "{files:?}");
        assert_eq!(fs::read_to_string(&there).unwrap(), "somebody's");
        assert!(!PathBuf::from(&new).exists(), "{files:?}");
    }

    // Two flags with one file are a mistake in the call, with or without a terminal. All else has to wait for one.
    for (files, exit) in [
        (&["--refusal-log", &new, "--authority-log", &new][..], 2),
        (&["--out", &there], 7),
    ] {
        let said = Command::new(signer_bin())
            .args(&grant)
            .args(files)
            .env("FORL_SOURCE_COMMIT", COMMIT)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert_eq!(said.status.code(), Some(exit), "{files:?}");
        assert!(!PathBuf::from(&new).exists(), "{files:?}");
        assert_eq!(fs::read_to_string(&there).unwrap(), "somebody's");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// The key is written before the text that attests it, so what the log says last is true of both, and half a file does
/// not stay.
#[test]
fn an_attestation_is_never_there_without_its_key() {
    let dir = temp_dir("order");
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let blocked = |name: &str| {
        fs::write(dir.join(name), "a file, so no folder").unwrap();
        path(&format!("{name}/deeper/file.json"))
    };
    let who = ["mint-dev-key", "--role", "Ops", "--scope", "SITE-1"];
    let when = ["--issued", "1760000000", "--expires", "1760000060"];
    let mint = [&who[..], &when, &["--key-id", "dev-1"]].concat();
    let (key, text, log) = (path("key.json"), path("attest.json"), path("log.jsonl"));
    for (out_key, out_text, key_stays) in [
        (blocked("a"), text.clone(), false),
        (key.clone(), blocked("b"), true),
    ] {
        let files = ["--out-key", &out_key, "--out-attestation", &out_text];
        let call = [&mint[..], &files, &["--authority-log", &log]].concat();
        let (rc, screen) = run_in_pty(&call, false);
        assert_eq!(rc, 5, "{screen}");
        assert_eq!(PathBuf::from(&key).exists(), key_stays, "{screen}");
        assert!(!PathBuf::from(&text).exists(), "{screen}");
        let lines = fs::read_to_string(&log).unwrap();
        let last = JsonValue::parse(lines.lines().last().unwrap()).unwrap();
        let outcome = last.get("outcome").and_then(JsonValue::as_str).unwrap();
        assert!(outcome.starts_with("not_written_dev_key_attestation:"));
    }

    // A disk that takes no byte more: the file can be made, and nothing can be written into it.
    let full = ["sh", "-c", "trap '' XFSZ; ulimit -f 0; exec \"$@\"", "sh"];
    let half = path("half.json");
    let call = [&full[..], &[signer_bin()], &mint, &["--out-key", &half]].concat();
    let (rc, screen) = in_pty(&call, false);
    assert_eq!(rc, 5, "{screen}");
    assert!(screen.contains("failed to write"), "{screen}");
    assert!(!screen.contains("still there"), "{screen}");
    assert!(!PathBuf::from(&half).exists(), "{screen}");
    let _ = fs::remove_dir_all(&dir);
}

/// No artifact exists that its log does not name. A line may be there without an artifact, and the next one says so.
#[test]
fn the_log_knows_every_artifact_there_is() {
    let dir = temp_dir("logged");
    let (_, grant) = key_and_grant(&dir);
    let grant: Vec<&str> = grant.iter().map(String::as_str).collect();
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let (out, log) = (path("grant.json"), path("authority.jsonl"));

    let folder = dir.to_str().unwrap();
    let files = ["--out", &out, "--authority-log", folder];
    let (rc, screen) = run_in_pty(&[&grant[..], &files].concat(), false);
    assert_eq!(rc, 5, "{screen}");
    assert!(!screen.contains("PRESENCE-CHALLENGE"), "{screen}");
    assert!(!PathBuf::from(&out).exists());

    let files = ["--out", &out, "--authority-log", &log];
    let (rc, screen) = run_in_pty(&[&grant[..], &files].concat(), false);
    assert_eq!(rc, 0, "{screen}");
    let digest = extract_last_json_line(&screen)
        .get("artifact")
        .and_then(|artifact| artifact.get("artifact_digest").cloned())
        .unwrap();

    // The folder of this one cannot be made, because a file has its name. That shows only when the artifact is written.
    let nowhere = path("grant.json/deeper/grant.json");
    let files = ["--out", &nowhere, "--authority-log", &log];
    let (rc, screen) = run_in_pty(&[&grant[..], &files].concat(), false);
    assert_eq!(rc, 5, "{screen}");
    assert!(!screen.contains("signature_hex"), "{screen}");

    let lines: Vec<JsonValue> = fs::read_to_string(&log)
        .unwrap()
        .lines()
        .map(|line| JsonValue::parse(line).unwrap())
        .collect();
    let of = |line: &JsonValue, name: &str| line.get(name).cloned().unwrap();
    let outcomes: Vec<String> = lines
        .iter()
        .map(|line| {
            let outcome = of(line, "outcome").as_str().unwrap().to_owned();
            outcome.split_once(':').unwrap().0.to_owned()
        })
        .collect();
    let wanted = [
        "minted_delegation_grant",
        "minted_delegation_grant",
        "not_written_delegation_grant",
    ];
    assert_eq!(outcomes, wanted);
    assert_eq!(of(&lines[0], "token_digest"), digest);
    assert_ne!(of(&lines[1], "token_digest"), digest);
    for name in ["token_digest", "effect_digest", "human_act_role"] {
        assert_eq!(of(&lines[1], name), of(&lines[2], name));
    }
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

/// The ruling alone opens nothing: this program has no production ceremony, whatever the registry says.
#[test]
fn production_ops_stay_refused_after_a_ruling() {
    let dir = temp_dir("ruled");
    let ruled = dir.join("ruled.toml");
    let row = "[[ruling]]\nid = \"OPEN-OWN-19\"\nstatus = \"Ruled\"\nadr = \"ADR-099\"\n";
    fs::write(&ruled, row).unwrap();
    for (rulings, says) in [
        (ruled, "ADR-099"),
        (dir.join("nowhere.toml"), "UnreadableOrMissing"),
    ] {
        for command in [
            "create-production-key",
            "run-production-ceremony",
            "activate-signature-slot",
        ] {
            let out = Command::new(signer_bin())
                .args([command, "--owner-rulings", rulings.to_str().unwrap()])
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(7), "{command}");
            let said = String::from_utf8_lossy(&out.stdout);
            let payload = RefusalPayload::from_json(said.trim()).expect("a refusal");
            assert_eq!(payload.code().value(), 304);
            assert_eq!(payload.subcase(), Some("custody_adr_missing"));
            assert!(payload.what().contains(says), "{}", payload.what());
        }
    }
    // The caller hears the refusal also when its line in a log is lost, and learns that it is.
    for log in ["--refusal-log", "--authority-log"] {
        let out = Command::new(signer_bin())
            .args(["create-production-key", log, dir.to_str().unwrap()])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(5), "{log}");
        let said = String::from_utf8_lossy(&out.stdout);
        let payload = RefusalPayload::from_json(said.trim()).expect("a refusal");
        assert_eq!(payload.code().value(), 304, "{log}");
    }
    // A log may stand in a folder that is not there yet, and each refusal is one more line.
    let log = dir.join("new/logs/refusal.jsonl");
    for lines in 1..=2 {
        let out = Command::new(signer_bin())
            .args([
                "create-production-key",
                "--refusal-log",
                log.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(7));
        assert_eq!(fs::read_to_string(&log).unwrap().lines().count(), lines);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// The scan believes cargo only when cargo answers, and its digest is that of the tree and not of cargo's other messages.
#[test]
fn a_scan_whose_cargo_says_nothing_fails() {
    // A program that the test wrote itself could not always be started: Linux refuses one that another thread's child still
    // holds open for writing.
    let fixtures = repo_root().join("tests/fixtures/bd_083");
    let scope = fixtures.join("agent_binaries_m0.toml");
    for (cargo, exit, status, tree) in [
        (PathBuf::from("/usr/bin/true"), 8, "cargo_error", Some("")),
        (fixtures.join("no-cargo"), 8, "error", None),
        (
            fixtures.join("chatty_cargo.sh"),
            0,
            "empty",
            Some("forl-signer v0.0.0\n"),
        ),
    ] {
        let out = Command::new(signer_bin())
            .args(["custody-scan", "--scope-file", scope.to_str().unwrap()])
            .args(["--workspace", repo_root().to_str().unwrap()])
            .arg("--allow-uncreated-manifests")
            .env("CARGO", &cargo)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(exit), "{status}");
        let report = extract_last_json_line(&String::from_utf8_lossy(&out.stdout));
        assert_eq!(report.get("passed"), Some(&JsonValue::Bool(exit == 0)));
        let Some(JsonValue::Array(entries)) = report.get("entries") else {
            panic!("no entries");
        };
        let said = |key: &str| entries[0].get(key).and_then(JsonValue::as_str);
        assert_eq!(said("status"), Some(status));
        if let Some(tree) = tree {
            let digest = Digest32::of("forl.signer.tree.v1", tree.as_bytes()).to_string();
            assert_eq!(said("cargo_tree_digest"), Some(digest.as_str()), "{status}");
        }
    }
}

/// The crate is a program and nothing else, so there is no code of it that another crate could call.
#[test]
fn the_signer_has_no_library() {
    let manifest = fs::read_to_string(repo_root().join("crates/forl-signer/Cargo.toml")).unwrap();
    assert!(!manifest.contains("[lib]"));
    assert!(!repo_root().join("crates/forl-signer/src/lib.rs").exists());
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
