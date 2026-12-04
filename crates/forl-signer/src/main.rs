//! `forl-signer` (S1 bin, Z-SIGNER; BD-083): M0 `custody-proof` slice.
//!
//! Structural human-root custody binary:
//! - Separate binary crate with NO exported `[lib]` target (`INV-WAR-7`, `INV-SEC-01`).
//! - Mints non-durable Ed25519 dev keys, dev `ApproverSessionCert`s (`<= 12h`), dev
//!   `HumanAuthorityToken`s (`<= 15m`), dev grants, and dev ratifications tagged with
//!   `forl_types::KeyClass::NonDurableDev` bound inside the signed canonical bytes.
//! - Requires interactive TTY presence challenge-response on every mint/sign (`303 presence_step_missing`).
//! - Refuses `create_production_key`, `run_production_ceremony`, and `activate_signature_slot`
//!   with `304 custody_adr_missing` (exit 7) while `OPEN-OWN-19` is unruled.
//! - Emits `forl-wire` `CheckedReceipt` + `forl.receipt.v1` receipts with declared job budgets.
#![forbid(unsafe_code)]

mod custody;
mod keys;
mod presence;
mod scan;
mod sign;
mod wire;

use custody::{ProductionOp, gate_production_op};
use forl_types::{Digest32, JsonValue, KeyClass, RefusalPayload};
use forl_wire::{JobBudgetDecl, QualifiedOutcome};
use keys::{DevKeyPair, hex_decode_fixed};
use presence::require_tty_presence;
use scan::{parse_scope_file, run_custody_scan};
use sign::{ArtifactKind, SignParams, SignedArtifact, sign_dev_artifact};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use wire::{WireReceiptBundle, append_authority_log, append_refusal_log, default_signer_budget};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run_cli(&args) {
        Ok(code) => ExitCode::from(code),
        Err((code, msg)) => {
            eprintln!("{msg}");
            ExitCode::from(code)
        }
    }
}

fn run_cli(args: &[String]) -> Result<u8, (u8, String)> {
    let Some(cmd) = args.first().map(String::as_str) else {
        return Err((2, usage()));
    };
    let rest = &args[1..];
    match cmd {
        "mint-dev-key" => cmd_mint_dev_key(rest),
        "mint-session-cert" => cmd_mint_artifact(ArtifactKind::SessionCert, rest),
        "mint-a2-token" => cmd_mint_artifact(ArtifactKind::A2Token, rest),
        "mint-grant" => cmd_mint_artifact(ArtifactKind::DelegationGrant, rest),
        "mint-ratification" => cmd_mint_artifact(ArtifactKind::Ratification, rest),
        "verify-artifact" => cmd_verify_artifact(rest),
        "create-production-key" => cmd_production_op(ProductionOp::CreateProductionKey, rest),
        "run-production-ceremony" => cmd_production_op(ProductionOp::RunProductionCeremony, rest),
        "activate-signature-slot" => cmd_production_op(ProductionOp::ActivateSignatureSlot, rest),
        "custody-scan" => cmd_custody_scan(rest),
        "--help" | "-h" | "help" => {
            println!("{}", usage());
            Ok(0)
        }
        other => Err((2, format!("unknown command `{other}`\n{}", usage()))),
    }
}

fn usage() -> String {
    "usage: forl-signer <command> [flags]\n\
     commands:\n\
       mint-dev-key            --key-id ID --role ROLE --scope SCOPE --out-key PATH [--out-attestation PATH]\n\
       mint-session-cert       --key PATH --id ID --role ROLE --scope SCOPE --device-pub HEX --issued SECS --expires SECS --out PATH\n\
       mint-a2-token           --key PATH --id ID --role ROLE --scope SCOPE --class CLASS --effect-digest B3 --session-cert ID --issued SECS --expires SECS --out PATH\n\
       mint-grant              --key PATH --id ID --role ROLE --scope SCOPE --class CLASS --subject-digest B3 --issued SECS --expires SECS --out PATH\n\
       mint-ratification       --key PATH --id ID --role ROLE --scope SCOPE --subject-digest B3 --issued SECS --expires SECS --out PATH\n\
       verify-artifact         --artifact PATH\n\
       create-production-key   [--owner-rulings PATH] [--refusal-log PATH]\n\
       run-production-ceremony [--owner-rulings PATH] [--refusal-log PATH]\n\
       activate-signature-slot [--owner-rulings PATH] [--refusal-log PATH]\n\
       custody-scan            --scope-file PATH --workspace DIR [--allow-uncreated-manifests]"
        .into()
}

fn parse_flags(args: &[String]) -> Result<BTreeMap<String, String>, (u8, String)> {
    let mut map = BTreeMap::new();
    let mut i = 0;
    while i < args.len() {
        let k = &args[i];
        if !k.starts_with("--") {
            return Err((2, format!("unexpected positional argument `{k}`")));
        }
        if matches!(
            k.as_str(),
            "--allow-uncreated-manifests" | "--skip-m0-check"
        ) {
            map.insert(k.clone(), "true".into());
            i += 1;
            continue;
        }
        let Some(v) = args.get(i + 1) else {
            return Err((2, format!("flag `{k}` requires a value")));
        };
        map.insert(k.clone(), v.clone());
        i += 2;
    }
    Ok(map)
}

fn req_flag<'a>(flags: &'a BTreeMap<String, String>, name: &str) -> Result<&'a str, (u8, String)> {
    flags
        .get(name)
        .map(String::as_str)
        .ok_or_else(|| (2, format!("missing required flag `{name}`")))
}

fn parse_budget_flags(flags: &BTreeMap<String, String>) -> Result<JobBudgetDecl, (u8, String)> {
    let mut b = default_signer_budget();
    if let Some(c) = flags.get("--budget-cores") {
        b.cores = c
            .parse::<u16>()
            .map_err(|e| (2, format!("invalid --budget-cores: {e}")))?;
    }
    if let Some(m) = flags.get("--budget-mem-bytes") {
        b.mem_bytes = m
            .parse::<u64>()
            .map_err(|e| (2, format!("invalid --budget-mem-bytes: {e}")))?;
    }
    if let Some(w) = flags.get("--budget-wall-ns") {
        b.wall_ns = w
            .parse::<u64>()
            .map_err(|e| (2, format!("invalid --budget-wall-ns: {e}")))?;
    }
    b.validate()
        .map_err(|e| (2, format!("job budget refused (919): {e}")))?;
    Ok(b)
}

fn emit_refusal_and_exit(
    payload: &RefusalPayload,
    flags: &BTreeMap<String, String>,
    triggering_input: &str,
) -> Result<u8, (u8, String)> {
    if let Some(refusal_log) = flags.get("--refusal-log") {
        append_refusal_log(Path::new(refusal_log), payload, triggering_input)
            .map_err(|e| (5, e))?;
    }
    if let Some(auth_log) = flags.get("--authority-log") {
        let role = flags
            .get("--role")
            .map(String::as_str)
            .unwrap_or("unspecified");
        let _ = append_authority_log(
            Path::new(auth_log),
            "n/a",
            "dev_custody_proof",
            "none",
            "none",
            &format!(
                "refused:{}/{}",
                payload.code().value(),
                payload.subcase().unwrap_or("base")
            ),
            role,
            KeyClass::NonDurableDev,
        );
    }
    println!("{}", payload.to_json());
    Ok(payload.exit().value())
}

fn cmd_mint_dev_key(args: &[String]) -> Result<u8, (u8, String)> {
    let flags = parse_flags(args)?;
    let budget = parse_budget_flags(&flags)?;
    let key_id = req_flag(&flags, "--key-id")?;
    let role = req_flag(&flags, "--role")?;
    let scope = req_flag(&flags, "--scope")?;
    let out_key = PathBuf::from(req_flag(&flags, "--out-key")?);
    let out_att = flags.get("--out-attestation").map(PathBuf::from);
    let issued = flags
        .get("--issued")
        .map(|s| s.parse::<i64>())
        .transpose()
        .map_err(|e| (2, format!("invalid --issued: {e}")))?
        .unwrap_or(1_760_000_000);
    let expires = flags
        .get("--expires")
        .map(|s| s.parse::<i64>())
        .transpose()
        .map_err(|e| (2, format!("invalid --expires: {e}")))?
        .unwrap_or(issued + 86_400);

    // Mandatory interactive TTY presence step BEFORE generating or writing any key!
    let proof = match require_tty_presence(role) {
        Ok(p) => p,
        Err(refusal) => return emit_refusal_and_exit(&refusal, &flags, "mint-dev-key"),
    };

    let kp =
        DevKeyPair::generate_dev(key_id.into(), role.into(), scope.into()).map_err(|e| (2, e))?;
    let attestation = sign_dev_artifact(
        &kp,
        SignParams {
            kind: ArtifactKind::DevKeyAttestation,
            artifact_id: format!("attest-{key_id}"),
            role: role.into(),
            scope: scope.into(),
            class_id: None,
            subject_digest: kp.public.fingerprint,
            session_cert_id: None,
            device_public_key: Some(kp.public.public_key_bytes),
            issued_utc_secs: issued,
            expires_utc_secs: expires,
        },
    )
    .map_err(|e| (2, e))?;

    // Write key file ONLY after presence + signing succeeded.
    kp.write_private_envelope(&out_key).map_err(|e| (5, e))?;
    if let Some(att_path) = &out_att {
        write_json_file(att_path, &attestation.to_json_value()).map_err(|e| (5, e))?;
    }

    let input_digest = Digest32::of(
        "forl.signer.mint-dev-key.input.v1",
        format!("{key_id}|{}|{scope}|{}", proof.role, proof.challenge_hex).as_bytes(),
    );
    let att_digest = attestation.artifact_digest();
    let mut artifacts = BTreeMap::new();
    artifacts.insert("public_key_fingerprint".into(), kp.public.fingerprint);
    artifacts.insert("dev_key_attestation".into(), att_digest);
    let commit = env::var("FORL_SOURCE_COMMIT").unwrap_or_default();
    let bundle = WireReceiptBundle::build(
        "mint_dev_key",
        input_digest,
        att_digest,
        budget,
        QualifiedOutcome::Completed {
            output_digest: att_digest,
        },
        &commit,
        artifacts,
    )
    .map_err(|e| (2, e.to_string()))?;

    if let Some(auth_log) = flags.get("--authority-log") {
        append_authority_log(
            Path::new(auth_log),
            "n/a",
            "dev_custody_proof",
            &att_digest.to_string(),
            &kp.public.fingerprint.to_string(),
            "minted_dev_key",
            role,
            KeyClass::NonDurableDev,
        )
        .map_err(|e| (5, e))?;
    }

    // Stdout emits ONLY public key record, signed attestation, and wire receipt (ZERO private material!).
    let out = JsonValue::Object(vec![
        ("operation".into(), JsonValue::String("mint_dev_key".into())),
        ("public_key".into(), kp.public.to_json_value()),
        ("attestation".into(), attestation.to_json_value()),
        ("wire_receipt".into(), bundle.to_json_value()),
    ]);
    println!("{}", out.render());
    Ok(0)
}

fn cmd_mint_artifact(kind: ArtifactKind, args: &[String]) -> Result<u8, (u8, String)> {
    let flags = parse_flags(args)?;
    let budget = parse_budget_flags(&flags)?;
    let key_path = PathBuf::from(req_flag(&flags, "--key")?);
    let artifact_id = req_flag(&flags, "--id")?;
    let role = req_flag(&flags, "--role")?;
    let scope = req_flag(&flags, "--scope")?;
    let out_path = PathBuf::from(req_flag(&flags, "--out")?);
    let issued: i64 = req_flag(&flags, "--issued")?
        .parse()
        .map_err(|e| (2, format!("invalid --issued: {e}")))?;
    let expires: i64 = req_flag(&flags, "--expires")?
        .parse()
        .map_err(|e| (2, format!("invalid --expires: {e}")))?;

    let class_id = flags.get("--class").cloned();
    let session_cert_id = flags.get("--session-cert").cloned();
    let device_public_key = match flags.get("--device-pub") {
        Some(hex) => Some(hex_decode_fixed::<32>(hex).map_err(|e| (2, e))?),
        None => None,
    };
    let subject_digest = if let Some(ed) = flags.get("--effect-digest") {
        ed.parse::<Digest32>()
            .map_err(|e| (2, format!("invalid --effect-digest: {e}")))?
    } else if let Some(sd) = flags.get("--subject-digest") {
        sd.parse::<Digest32>()
            .map_err(|e| (2, format!("invalid --subject-digest: {e}")))?
    } else if let Some(dpk) = &device_public_key {
        Digest32::of("forl.signer.device-pub.v1", dpk)
    } else {
        return Err((
            2,
            "requires --effect-digest, --subject-digest, or --device-pub".into(),
        ));
    };

    // Mandatory interactive TTY presence step BEFORE reading key or writing artifact!
    let proof = match require_tty_presence(role) {
        Ok(p) => p,
        Err(refusal) => return emit_refusal_and_exit(&refusal, &flags, kind.as_str()),
    };

    let signer = DevKeyPair::read_private_envelope(&key_path).map_err(|e| (5, e))?;
    let artifact = sign_dev_artifact(
        &signer,
        SignParams {
            kind,
            artifact_id: artifact_id.into(),
            role: role.into(),
            scope: scope.into(),
            class_id: class_id.clone(),
            subject_digest,
            session_cert_id,
            device_public_key,
            issued_utc_secs: issued,
            expires_utc_secs: expires,
        },
    )
    .map_err(|e| (2, e))?;

    write_json_file(&out_path, &artifact.to_json_value()).map_err(|e| (5, e))?;

    let art_digest = artifact.artifact_digest();
    let mut artifacts = BTreeMap::new();
    artifacts.insert(kind.as_str().into(), art_digest);
    let commit = env::var("FORL_SOURCE_COMMIT").unwrap_or_default();
    let bundle = WireReceiptBundle::build(
        kind.as_str(),
        subject_digest,
        art_digest,
        budget,
        QualifiedOutcome::Completed {
            output_digest: art_digest,
        },
        &commit,
        artifacts,
    )
    .map_err(|e| (2, e.to_string()))?;

    if let Some(auth_log) = flags.get("--authority-log") {
        append_authority_log(
            Path::new(auth_log),
            class_id.as_deref().unwrap_or("n/a"),
            "dev_custody_proof",
            &art_digest.to_string(),
            &subject_digest.to_string(),
            &format!("minted_{}:{}", kind.as_str(), proof.challenge_hex),
            &proof.role,
            KeyClass::NonDurableDev,
        )
        .map_err(|e| (5, e))?;
    }

    let out = JsonValue::Object(vec![
        ("operation".into(), JsonValue::String(kind.as_str().into())),
        ("artifact".into(), artifact.to_json_value()),
        ("wire_receipt".into(), bundle.to_json_value()),
    ]);
    println!("{}", out.render());
    Ok(0)
}

fn cmd_verify_artifact(args: &[String]) -> Result<u8, (u8, String)> {
    let flags = parse_flags(args)?;
    let path = PathBuf::from(req_flag(&flags, "--artifact")?);
    let text = fs::read_to_string(&path).map_err(|e| {
        (
            5,
            format!("failed to read artifact {}: {e}", path.display()),
        )
    })?;
    let artifact = SignedArtifact::from_json(&text).map_err(|e| (2, e))?;
    match artifact.verify_public() {
        Ok(()) => {
            let out = JsonValue::Object(vec![
                ("verified".into(), JsonValue::Bool(true)),
                (
                    "kind".into(),
                    JsonValue::String(artifact.kind.as_str().into()),
                ),
                (
                    "algorithm".into(),
                    JsonValue::String(artifact.algorithm.clone()),
                ),
                (
                    "key_class".into(),
                    JsonValue::String(keys::key_class_str(artifact.key_class).into()),
                ),
                (
                    "artifact_digest".into(),
                    JsonValue::String(artifact.artifact_digest().to_string()),
                ),
            ]);
            println!("{}", out.render());
            Ok(0)
        }
        Err(reason) => {
            let out = JsonValue::Object(vec![
                ("verified".into(), JsonValue::Bool(false)),
                ("reason".into(), JsonValue::String(reason)),
            ]);
            println!("{}", out.render());
            Ok(7)
        }
    }
}

fn cmd_production_op(op: ProductionOp, args: &[String]) -> Result<u8, (u8, String)> {
    let flags = parse_flags(args)?;
    let _budget = parse_budget_flags(&flags)?;
    let rulings_path = flags
        .get("--owner-rulings")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("registries/owner_rulings.toml"));
    match gate_production_op(op, &rulings_path) {
        Ok(()) => Ok(0),
        Err(refusal) => emit_refusal_and_exit(&refusal, &flags, op.as_str()),
    }
}

fn cmd_custody_scan(args: &[String]) -> Result<u8, (u8, String)> {
    let flags = parse_flags(args)?;
    let scope_file = PathBuf::from(req_flag(&flags, "--scope-file")?);
    let workspace = PathBuf::from(req_flag(&flags, "--workspace")?);
    let allow_uncreated = flags.contains_key("--allow-uncreated-manifests");
    let enforce_m0 = !flags.contains_key("--skip-m0-check");
    let specs = parse_scope_file(&scope_file).map_err(|e| (2, e))?;
    let report = run_custody_scan(&workspace, &specs, enforce_m0, allow_uncreated);
    println!("{}", report.to_json_value().render());
    if report.passed { Ok(0) } else { Ok(8) }
}

fn write_json_file(path: &Path, val: &JsonValue) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create output dir: {e}"))?;
    }
    fs::write(path, format!("{}\n", val.render()))
        .map_err(|e| format!("failed to write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custody::{OpenOwn19Status, parse_open_own_19_from_toml};
    use crate::presence::{PRESENCE_FIX_WHY, require_presence_with_io};
    use forl_types::{Fix, refusal_catalogue};
    use std::io::Cursor;

    #[test]
    fn property_10k_requests_without_presence_never_yield_key_or_signature() {
        let mut seed: u64 = 0xBD08_3000_C0DE_5191;
        let mut next_u64 = || -> u64 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut out_buf = Vec::new();
        for trial in 0..10_000u64 {
            let mode = next_u64() % 4;
            let role = if mode == 3 { "" } else { "OpsApprover" };
            let (is_tty, input_bytes): (bool, Vec<u8>) = match mode {
                0 => (false, b"000000000000\n".to_vec()), // piped stdin
                1 => (false, Vec::new()),                 // absent TTY + empty
                2 => (true, format!("wrong-{trial:012x}\n").into_bytes()), // TTY wrong challenge
                _ => (true, b"deadbeefcafe\n".to_vec()),  // empty role
            };
            let mut reader = Cursor::new(input_bytes);
            out_buf.clear();
            let err = require_presence_with_io(role, is_tty, &mut reader, &mut out_buf)
                .expect_err("request without satisfied presence MUST fail");
            assert_eq!(err.code().value(), 303);
            assert_eq!(err.subcase(), Some("presence_step_missing"));
            assert_eq!(err.exit().value(), 7);
            assert_eq!(
                err.fix(),
                &Fix::None {
                    why: PRESENCE_FIX_WHY.to_owned()
                }
            );
        }
    }

    #[test]
    fn tag_mutation_breaks_ed25519_verification_and_open_own_19_parses_shipped() {
        let kp = DevKeyPair::from_seed_dev(
            [0x42u8; 32],
            "dev-root-1".into(),
            "Root".into(),
            "SITE-000412".into(),
        );
        assert_eq!(kp.public.key_class, KeyClass::NonDurableDev);
        let dev_kp = DevKeyPair::from_seed_dev(
            [0x24u8; 32],
            "dev-handset-1".into(),
            "OpsManager".into(),
            "SITE-000412".into(),
        );

        let cert = sign_dev_artifact(
            &kp,
            SignParams {
                kind: ArtifactKind::SessionCert,
                artifact_id: "cert-1".into(),
                role: "OpsManager".into(),
                scope: "SITE-000412".into(),
                class_id: None,
                subject_digest: dev_kp.public.fingerprint,
                session_cert_id: None,
                device_public_key: Some(dev_kp.public.public_key_bytes),
                issued_utc_secs: 1_760_000_000,
                expires_utc_secs: 1_760_000_000 + 3600,
            },
        )
        .unwrap();
        assert_eq!(cert.key_class, KeyClass::NonDurableDev);
        cert.verify_public()
            .expect("honest Ed25519 cert must verify");

        // Flipping KeyClass::NonDurableDev -> KeyClass::Durable MUST break signature verification!
        let mut tampered = cert.clone();
        tampered.key_class = KeyClass::Durable;
        assert!(
            tampered.verify_public().is_err(),
            "altering KeyClass must break Ed25519 signature verification"
        );

        // Even updating signer_fingerprint to match Durable still breaks Ed25519 signature over signed bytes!
        tampered.signer_fingerprint =
            keys::compute_key_fingerprint(KeyClass::Durable, &tampered.signer_public_key);
        assert!(
            tampered.verify_public().is_err(),
            "KeyClass canonical bytes are bound inside Ed25519 signature"
        );

        // Shipped registries/owner_rulings.toml shows OPEN-OWN-19 Default -> all 3 prod ops refuse 304.
        let shipped = include_str!("../../../registries/owner_rulings.toml");
        assert_eq!(
            parse_open_own_19_from_toml(shipped),
            OpenOwn19Status::Unruled {
                status: "Default".into()
            }
        );
        let cat = refusal_catalogue().unwrap();
        for op in [
            ProductionOp::CreateProductionKey,
            ProductionOp::RunProductionCeremony,
            ProductionOp::ActivateSignatureSlot,
        ] {
            let r = custody::custody_adr_refusal(op, "blocked by OPEN-OWN-19");
            r.check_registered(cat).unwrap();
            assert_eq!(r.code().value(), 304);
            assert_eq!(r.subcase(), Some("custody_adr_missing"));
            assert_eq!(r.exit().value(), 7);
            assert!(r.what().contains(op.as_str()));
            assert!(r.what().contains("OPEN-OWN-19"));
        }
    }
}
