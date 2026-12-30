//! `forl-signer` (S1 bin, Z-SIGNER; BD-083): M0 `custody-proof` slice.
//!
//! Structural human-root custody binary:
//! - Separate binary crate with NO exported `[lib]` target (`INV-WAR-7`, `INV-SEC-01`).
//! - Mints non-durable Ed25519 dev keys, dev `ApproverSessionCert`s (`<= 12h`), dev
//!   `HumanAuthorityToken`s (`<= 15m`), dev grants (`<= 90d`), and dev ratifications tagged with
//!   `forl_types::KeyClass::NonDurableDev` bound inside the signed canonical bytes.
//! - Requires interactive TTY presence challenge-response on every mint/sign (`303 presence_step_missing`),
//!   after showing all that will be signed.
//! - Refuses `create_production_key`, `run_production_ceremony`, and `activate_signature_slot`
//!   with `304 custody_adr_missing` (exit 7) while `OPEN-OWN-19` is unruled.
//! - Emits `forl-wire` `CheckedReceipt` + `forl.receipt.v1` receipts with declared job budgets.
#![forbid(unsafe_code)]

mod asked;
mod custody;
mod keys;
mod presence;
mod scan;
mod sign;
mod wire;

use asked::{ArtifactKind, SignParams};
use custody::{ProductionOp, gate_production_op};
use forl_types::{Digest32, Encoder, JsonValue, RefusalPayload};
use forl_wire::JobBudgetDecl;
use keys::{DevKeyPair, hex_decode_fixed, write_new_file};
use presence::{confirm_at_terminal, require_terminal};
use scan::{parse_scope_file, run_custody_scan};
use sign::{SignedArtifact, sign_dev_artifact};
use std::collections::BTreeMap;
use std::env;
use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;
use wire::{Act, Log, Profile, WireReceiptBundle, default_signer_budget, source_commit};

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

fn run_cli(args: &[String]) -> Result<u8, Failure> {
    let Some(cmd) = args.first().map(String::as_str) else {
        return Err((2, usage()));
    };
    let rest = &args[1..];
    match cmd {
        "mint-dev-key" => cmd_mint_dev_key(rest),
        "mint-session-cert" => cmd_mint_artifact(cmd, ArtifactKind::SessionCert, rest),
        "mint-a2-token" => cmd_mint_artifact(cmd, ArtifactKind::A2Token, rest),
        "mint-grant" => cmd_mint_artifact(cmd, ArtifactKind::DelegationGrant, rest),
        "mint-ratification" => cmd_mint_artifact(cmd, ArtifactKind::Ratification, rest),
        "verify-artifact" => cmd_verify_artifact(rest),
        "create-production-key" => cmd_production_op(ProductionOp::CreateProductionKey, cmd, rest),
        "run-production-ceremony" => {
            cmd_production_op(ProductionOp::RunProductionCeremony, cmd, rest)
        }
        "activate-signature-slot" => {
            cmd_production_op(ProductionOp::ActivateSignatureSlot, cmd, rest)
        }
        "custody-scan" => cmd_custody_scan(rest),
        "--help" | "-h" | "help" => {
            println!("{}", usage());
            Ok(0)
        }
        other => Err((2, format!("unknown command `{other}`\n{}", usage()))),
    }
}

/// Each command with its flags, as `--help` shows them and as `parse_flags` holds a call to them: what stands in brackets
/// may be left out.
const COMMANDS: [(&str, &str); 10] = [
    (
        "mint-dev-key",
        "--key-id ID --role ROLE --scope SCOPE --issued SECS --expires SECS --out-key PATH [--out-attestation PATH]",
    ),
    (
        "mint-session-cert",
        "--key PATH --id ID --role ROLE --scope SCOPE --device-pub HEX --issued SECS --expires SECS --out PATH",
    ),
    (
        "mint-a2-token",
        "--key PATH --id ID --human ID --role ROLE --scope SCOPE --class CLASS --effect-digest B3 --session-cert ID --issued SECS --expires SECS --out PATH",
    ),
    (
        "mint-grant",
        "--key PATH --id ID --role ROLE --scope SCOPE --class CLASS --subject-digest B3 --issued SECS --expires SECS --out PATH",
    ),
    (
        "mint-ratification",
        "--key PATH --id ID --role ROLE --scope SCOPE --subject-digest B3 --issued SECS --expires SECS --out PATH",
    ),
    ("verify-artifact", "--artifact PATH"),
    (
        "create-production-key",
        "[--owner-rulings PATH] [--out-key PATH]",
    ),
    (
        "run-production-ceremony",
        "[--owner-rulings PATH] [--out-key PATH]",
    ),
    (
        "activate-signature-slot",
        "[--owner-rulings PATH] [--out-key PATH]",
    ),
    (
        "custody-scan",
        "--scope-file PATH --workspace DIR [--allow-uncreated-manifests] [--skip-m0-check]",
    ),
];

/// The flags of every command that a person or an owner decides about.
const LOGS_AND_BUDGET: &str = "[--authority-log PATH] [--refusal-log PATH] [--budget-cores N] [--budget-mem-bytes N] [--budget-wall-ns N]";

type Flags = BTreeMap<String, String>;

/// Why the program ends without a refusal of its own: its exit and what it says.
type Failure = (u8, String);

fn decided(command: &str) -> bool {
    !matches!(command, "verify-artifact" | "custody-scan")
}

fn usage() -> String {
    let mut text = String::from("usage: forl-signer <command> [flags]\ncommands:");
    for (command, flags) in COMMANDS {
        text += &format!("\n  {command:<23} {flags}");
    }
    text + "\nand for each command that mints or creates something:\n  " + LOGS_AND_BUDGET
}

/// The flags of `command`: each with the name of its value, if it takes one, and whether it may be left out.
fn flags_of(command: &str) -> Vec<(&'static str, Option<&'static str>, bool)> {
    let own = COMMANDS.iter().find(|(name, _)| *name == command);
    let own = own.map_or("", |(_, flags)| flags);
    let more = if decided(command) {
        LOGS_AND_BUDGET
    } else {
        ""
    };
    let words: Vec<&str> = own.split(' ').chain(more.split(' ')).collect();
    let bare = |word: &'static str| word.trim_matches(['[', ']']);
    let mut flags = Vec::new();
    for (at, word) in words.iter().enumerate() {
        if bare(word).starts_with("--") {
            let value = words.get(at + 1).map(|next| bare(next));
            let value = value.filter(|next| !next.starts_with("--") && !word.ends_with(']'));
            flags.push((bare(word), value, word.starts_with('[')));
        }
    }
    flags
}

/// The flags that say what is asked for. A receipt's request digest covers them.
const ASKED: [&str; 12] = [
    "--class",
    "--device-pub",
    "--effect-digest",
    "--expires",
    "--human",
    "--id",
    "--issued",
    "--key-id",
    "--role",
    "--scope",
    "--session-cert",
    "--subject-digest",
];

/// One digest of the operation and everything asked for, each with its length.
fn request_digest(operation: &str, flags: &Flags) -> Digest32 {
    let mut asked = Encoder::new();
    asked.field(operation.as_bytes());
    for flag in ASKED {
        if let Some(value) = flags.get(flag) {
            asked.field(flag.as_bytes());
            asked.field(value.as_bytes());
        }
    }
    Digest32::of("forl.signer.request.v1", &asked.into_bytes())
}

/// What `command` was given. It does nothing with a flag that is not its own, and so refuses it.
fn parse_flags(command: &str, args: &[String]) -> Result<Flags, Failure> {
    let known = flags_of(command);
    let mut flags = Flags::new();
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        if !flag.starts_with("--") {
            return Err((2, format!("unexpected positional argument `{flag}`")));
        }
        let Some((_, value, _)) = known.iter().find(|(name, _, _)| name == flag) else {
            return Err((2, format!("unknown flag `{flag}` for {command}")));
        };
        let value = match value {
            None => "true".to_owned(),
            Some(_) => args
                .next()
                .ok_or_else(|| (2, format!("flag `{flag}` requires a value")))?
                .clone(),
        };
        if flags.insert(flag.clone(), value).is_some() {
            return Err((2, format!("flag `{flag}` stands twice")));
        }
    }
    for (name, _, may_miss) in known {
        if !may_miss && !flags.contains_key(name) {
            return Err((2, format!("missing required flag `{name}`")));
        }
    }
    Ok(flags)
}

/// The value of a flag as what it should be. No command guesses a time, a digest or anything else that is missing.
fn value<T: FromStr>(flags: &Flags, name: &str) -> Result<T, Failure>
where
    T::Err: Display,
{
    flags
        .get(name)
        .ok_or_else(|| (2, format!("missing required flag `{name}`")))?
        .parse()
        .map_err(|e| (2, format!("invalid {name}: {e}")))
}

fn parse_budget_flags(flags: &Flags) -> Result<JobBudgetDecl, Failure> {
    let mut b = default_signer_budget();
    if flags.contains_key("--budget-cores") {
        b.cores = value(flags, "--budget-cores")?;
    }
    if flags.contains_key("--budget-mem-bytes") {
        b.mem_bytes = value(flags, "--budget-mem-bytes")?;
    }
    if flags.contains_key("--budget-wall-ns") {
        b.wall_ns = value(flags, "--budget-wall-ns")?;
    }
    b.validate()
        .map_err(|e| (2, format!("job budget refused (919): {e}")))?;
    Ok(b)
}

/// The log at the path that `flag` gives, if it gives one.
fn log(flags: &Flags, flag: &str, profile: Profile) -> Result<Option<Log>, Failure> {
    let path = flags.get(flag).map(Path::new);
    path.map(|path| Log::open(path, profile))
        .transpose()
        .map_err(|e| (5, e))
}

fn emit_refusal_and_exit(
    payload: &RefusalPayload,
    flags: &Flags,
    triggering_input: &str,
) -> Result<u8, Failure> {
    println!("{}", payload.to_json());
    if let Some(mut log) = log(flags, "--refusal-log", Profile::Refusal)? {
        log.refusal(payload, triggering_input).map_err(|e| (5, e))?;
    }
    if let Some(mut log) = log(flags, "--authority-log", Profile::Authority)? {
        let subcase = payload.subcase().unwrap_or("base");
        log.act(&Act {
            decision_class: "n/a",
            token_digest: "none",
            effect_digest: "none",
            outcome: &format!("refused:{}/{subcase}", payload.code().value()),
            human_role: flags.get("--role").map_or("unspecified", String::as_str),
        })
        .map_err(|e| (5, e))?;
    }
    Ok(payload.exit().value())
}

fn cmd_mint_dev_key(args: &[String]) -> Result<u8, Failure> {
    let flags = parse_flags("mint-dev-key", args)?;
    let key_id: String = value(&flags, "--key-id")?;
    let (role, scope): (String, String) = (value(&flags, "--role")?, value(&flags, "--scope")?);
    // The key exists in memory only, until somebody has confirmed it.
    let key = DevKeyPair::generate_dev(key_id.clone(), role.clone(), scope.clone())
        .map_err(|e| (2, e))?;
    let asked = SignParams {
        kind: ArtifactKind::DevKeyAttestation,
        artifact_id: format!("attest-{key_id}"),
        human: None,
        role,
        scope,
        class_id: None,
        subject_digest: key.public.fingerprint,
        session_cert_id: None,
        device_public_key: Some(key.public.public_key_bytes),
        issued_utc_secs: value(&flags, "--issued")?,
        expires_utc_secs: value(&flags, "--expires")?,
    };
    mint("mint_dev_key", &flags, asked, || Ok(key))
}

fn cmd_mint_artifact(command: &str, kind: ArtifactKind, args: &[String]) -> Result<u8, Failure> {
    let flags = parse_flags(command, args)?;
    let device_public_key = match flags.get("--device-pub") {
        Some(hex) => Some(
            hex_decode_fixed::<32>(hex).map_err(|e| (2, format!("invalid --device-pub: {e}")))?,
        ),
        None => None,
    };
    let subject_digest = match &device_public_key {
        Some(device) => kind.subject(device),
        None if kind == ArtifactKind::A2Token => value(&flags, "--effect-digest")?,
        None => value(&flags, "--subject-digest")?,
    };
    let asked = SignParams {
        kind,
        artifact_id: value(&flags, "--id")?,
        human: flags.get("--human").cloned(),
        role: value(&flags, "--role")?,
        scope: value(&flags, "--scope")?,
        class_id: flags.get("--class").cloned(),
        subject_digest,
        session_cert_id: flags.get("--session-cert").cloned(),
        device_public_key,
        issued_utc_secs: value(&flags, "--issued")?,
        expires_utc_secs: value(&flags, "--expires")?,
    };
    let path: PathBuf = value(&flags, "--key")?;
    mint(kind.as_str(), &flags, asked, || {
        DevKeyPair::read_private_envelope(&path).map_err(|e| (5, e))
    })
}

/// The key, the logs and each output have a file of their own.
fn apart(flags: &Flags) -> Result<(), Failure> {
    let mut seen = BTreeMap::new();
    for (flag, path) in flags {
        let log_or_key = matches!(flag.as_str(), "--key" | "--authority-log" | "--refusal-log");
        if !log_or_key && !flag.starts_with("--out") {
            continue;
        }
        let whole = std::path::absolute(path).map_err(|e| (5, format!("{flag}: {e}")))?;
        if let Some(other) = seen.insert(whole, flag) {
            return Err((2, format!("{other} and {flag} name the same file {path}")));
        }
    }
    Ok(())
}

/// No output is there already. `write_new_file` would see it too, but only after somebody has confirmed.
fn vacant(flags: &Flags) -> Result<(), Failure> {
    for (flag, path) in flags {
        if flag.starts_with("--out") && fs::symlink_metadata(path).is_ok() {
            return Err((5, format!("{flag}: {path} is there already")));
        }
    }
    Ok(())
}

/// Have a person confirm `asked`, sign it, and hand it out. Whatever could go wrong is tried before anybody is asked. The log
/// is written before the files: it may know of an artifact that no file holds, and never the other way round.
fn mint(
    operation: &str,
    flags: &Flags,
    asked: SignParams,
    key: impl FnOnce() -> Result<DevKeyPair, Failure>,
) -> Result<u8, Failure> {
    let budget = parse_budget_flags(flags)?;
    let commit = source_commit().map_err(|e| (2, e))?;
    let (kind, subject, class) = (asked.kind, asked.subject_digest, asked.class_id.clone());
    let role = asked.role.clone();
    let asked = asked.check().map_err(|e| (2, e))?;
    apart(flags)?;
    if let Err(refusal) = require_terminal() {
        return emit_refusal_and_exit(&refusal, flags, operation);
    }
    vacant(flags)?;
    let key = key()?;
    let mut log = log(flags, "--authority-log", Profile::Authority)?;
    let confirmed = match confirm_at_terminal(asked, &key.public) {
        Ok(confirmed) => confirmed,
        Err(refusal) => return emit_refusal_and_exit(&refusal, flags, operation),
    };
    let challenge = confirmed.challenge().to_owned();
    let artifact = sign_dev_artifact(&key, confirmed).map_err(|e| (2, e))?;

    let new_key = kind == ArtifactKind::DevKeyAttestation;
    let digest = artifact.artifact_digest();
    let mut made = BTreeMap::from([(kind.as_str().to_owned(), digest)]);
    let mut read = BTreeMap::new();
    if new_key {
        made.insert("public_key_fingerprint".into(), key.public.fingerprint);
    } else {
        read.insert("signer_key".into(), key.public.fingerprint);
    }
    let request = request_digest(operation, flags);
    let bundle = WireReceiptBundle::build(operation, request, read, digest, budget, commit, made)
        .map_err(|e| (2, e.to_string()))?;

    let mut tell = |outcome: &str| match &mut log {
        Some(log) => log
            .act(&Act {
                decision_class: class.as_deref().unwrap_or("n/a"),
                token_digest: &digest.to_string(),
                effect_digest: &subject.to_string(),
                outcome: &format!("{outcome}_{}:{challenge}", kind.as_str()),
                human_role: &role,
            })
            .map_err(|e| (5, e)),
        None => Ok(()),
    };
    tell("minted")?;
    let file = |flag: &str| flags.get(flag).map(Path::new);
    let json = artifact.to_json_value();
    // The artifact is the last file, so `not_written` is always true of it, and it never speaks of a key that nobody has.
    let written = file("--out-key")
        .map_or(Ok(()), |path| key.write_private_envelope(path))
        .and_then(|()| {
            [file("--out"), file("--out-attestation")]
                .into_iter()
                .flatten()
                .try_for_each(|path| write_new_file(path, &json, 0o644))
        });
    if let Err(error) = written {
        tell("not_written")?;
        return Err((5, error));
    }

    // Stdout emits ONLY public key record, signed attestation, and wire receipt (ZERO private material!).
    let mut out = vec![("operation".into(), JsonValue::String(operation.into()))];
    if new_key {
        out.push(("public_key".into(), key.public.to_json_value()));
    }
    let name = if new_key { "attestation" } else { "artifact" };
    out.push((name.into(), json));
    out.push(("wire_receipt".into(), bundle.to_json_value()));
    println!("{}", JsonValue::Object(out).render());
    Ok(0)
}

fn cmd_verify_artifact(args: &[String]) -> Result<u8, Failure> {
    let flags = parse_flags("verify-artifact", args)?;
    let path: PathBuf = value(&flags, "--artifact")?;
    let text = fs::read_to_string(&path).map_err(|e| {
        (
            5,
            format!("failed to read artifact {}: {e}", path.display()),
        )
    })?;
    let artifact = SignedArtifact::from_json(&text).map_err(|e| (2, e))?;
    let text_of = |text: &str| JsonValue::String(text.to_owned());
    let seconds = |time: i64| JsonValue::Number(time.to_string());
    let (exit, said) = match artifact.verify_file(&text) {
        Ok(()) => (
            0,
            vec![
                ("verified", JsonValue::Bool(true)),
                ("kind", text_of(artifact.asked.kind.as_str())),
                ("algorithm", text_of(&artifact.algorithm)),
                (
                    "key_class",
                    text_of(keys::key_class_str(artifact.key_class)),
                ),
                (
                    "artifact_digest",
                    text_of(&artifact.artifact_digest().to_string()),
                ),
                // Whose key this is, the file cannot show: anybody has one.
                (
                    "signer_fingerprint",
                    text_of(&artifact.signer_fingerprint.to_string()),
                ),
                // There is no clock here. Whoever asks has to compare these with theirs.
                ("issued_utc_secs", seconds(artifact.asked.issued_utc_secs)),
                ("expires_utc_secs", seconds(artifact.asked.expires_utc_secs)),
            ],
        ),
        Err(reason) => (
            7,
            vec![
                ("verified", JsonValue::Bool(false)),
                ("reason", text_of(&reason)),
            ],
        ),
    };
    let named = |(name, value): (&str, JsonValue)| (name.to_owned(), value);
    let said = JsonValue::Object(said.into_iter().map(named).collect());
    println!("{}", said.render());
    Ok(exit)
}

fn cmd_production_op(op: ProductionOp, command: &str, args: &[String]) -> Result<u8, Failure> {
    let flags = parse_flags(command, args)?;
    parse_budget_flags(&flags)?;
    let rulings = flags
        .get("--owner-rulings")
        .map_or("registries/owner_rulings.toml", String::as_str);
    match gate_production_op(op, Path::new(rulings)) {
        Ok(()) => Ok(0),
        Err(refusal) => emit_refusal_and_exit(&refusal, &flags, op.as_str()),
    }
}

fn cmd_custody_scan(args: &[String]) -> Result<u8, Failure> {
    let flags = parse_flags("custody-scan", args)?;
    let scope_file: PathBuf = value(&flags, "--scope-file")?;
    let workspace: PathBuf = value(&flags, "--workspace")?;
    let allow_uncreated = flags.contains_key("--allow-uncreated-manifests");
    let enforce_m0 = !flags.contains_key("--skip-m0-check");
    let specs = parse_scope_file(&scope_file).map_err(|e| (2, e))?;
    let report = run_custody_scan(&workspace, &specs, enforce_m0, allow_uncreated);
    println!("{}", report.to_json_value().render());
    if report.passed { Ok(0) } else { Ok(8) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asked::tests::{KINDS, key, params};
    use crate::custody::{OpenOwn19Status, parse_open_own_19_from_toml};
    use crate::presence::tests::confirmed;
    use crate::presence::{PRESENCE_FIX_WHY, confirm};
    use forl_types::{Fix, KeyClass, refusal_catalogue};
    use std::collections::BTreeSet;
    use std::io::Cursor;

    /// No two requests share a digest, and where a file stands is no part of one.
    #[test]
    fn a_request_digest_covers_everything_that_is_asked() {
        let flags = |pairs: &[(&str, &str)]| -> Flags {
            let owned = |(flag, value): &(&str, &str)| ((*flag).to_owned(), (*value).to_owned());
            pairs.iter().map(owned).collect()
        };
        let bare = request_digest("mint_dev_key", &flags(&[]));
        let mut seen = BTreeSet::from([bare]);
        assert!(seen.insert(request_digest("session_cert", &flags(&[]))));
        let mut asked = BTreeSet::new();
        for (flag, value, _) in COMMANDS.iter().flat_map(|(name, _)| flags_of(name)) {
            if matches!(value, None | Some("PATH" | "DIR" | "N")) {
                assert_eq!(request_digest("mint_dev_key", &flags(&[(flag, "1")])), bare);
            } else if asked.insert(flag) {
                for value in ["1", "2"] {
                    let digest = request_digest("mint_dev_key", &flags(&[(flag, value)]));
                    assert!(seen.insert(digest), "{flag} {value}");
                }
            }
        }
        assert_eq!(asked, BTreeSet::from(ASKED));
        // One text split in two ways between two flags.
        let split = |role: &str, scope: &str| {
            request_digest("x", &flags(&[("--role", role), ("--scope", scope)]))
        };
        assert_ne!(split("a|b", "c"), split("a", "b|c"));
    }

    /// A command takes its own flags, needs each that the usage shows without brackets, and refuses every other one.
    #[test]
    fn a_command_takes_its_own_flags_and_no_others() {
        let all: BTreeSet<&str> = COMMANDS
            .iter()
            .flat_map(|(name, _)| flags_of(name))
            .map(|(flag, _, _)| flag)
            .collect();
        assert_eq!(all.len(), 27);
        for (command, line) in COMMANDS {
            let own = flags_of(command);
            let given = |left_out: &str| -> Vec<String> {
                own.iter()
                    .filter(|(flag, _, _)| *flag != left_out)
                    .flat_map(|(flag, value, _)| [Some(*flag), value.map(|_| "x")])
                    .flatten()
                    .map(str::to_owned)
                    .collect()
            };
            let whole = parse_flags(command, &given("")).expect(command);
            assert_eq!(whole.len(), own.len());
            for (flag, value, may_miss) in &own {
                assert!(usage().contains(line) && usage().contains(flag));
                let read = if value.is_some() { "x" } else { "true" };
                assert_eq!(whole[*flag], read, "{command} {flag}");
                match parse_flags(command, &given(flag)) {
                    Ok(_) => assert!(may_miss, "{command} without {flag}"),
                    Err((exit, says)) => {
                        assert!(!may_miss, "{command} without {flag}");
                        assert_eq!((exit, says.contains(flag)), (2, true), "{says}");
                    }
                }
            }
            for other in &all {
                if !whole.contains_key(*other) {
                    let mut more = given("");
                    more.extend([(*other).to_owned(), "x".to_owned()]);
                    let (exit, says) = parse_flags(command, &more).expect_err(other);
                    assert_eq!(exit, 2);
                    assert!(
                        says.contains("unknown flag") && says.contains(other),
                        "{says}"
                    );
                }
            }
        }
    }

    #[test]
    fn property_10k_requests_without_presence_never_yield_key_or_signature() {
        let mut seed: u64 = 0xBD08_3000_C0DE_5191;
        let mut next_u64 = || -> u64 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let signer = key().public;
        let mut screen = Vec::new();
        for trial in 0..10_000u64 {
            let mut asked = params(KINDS[(next_u64() % 5) as usize]);
            let mode = next_u64() % 5;
            let input: Vec<u8> = match mode {
                0 => b"000000000000\n".to_vec(),                   // piped stdin
                1 | 2 => Vec::new(), // nothing piped, or a terminal that closes
                3 => format!("wrong-{trial:012x}\n").into_bytes(), // TTY wrong challenge
                _ => b"deadbeefcafe\n".to_vec(), // empty role
            };
            if mode == 4 {
                asked.role.clear();
                let error = asked.check().expect_err("nobody can be asked for no role");
                assert!(error.contains("role must be"), "{error}");
                continue;
            }
            // A test has no terminal, or it would ask whoever runs it: then this says that one is there.
            let terminal = if mode < 2 { require_terminal() } else { Ok(()) };
            if mode < 2 && terminal.is_ok() {
                continue;
            }
            let asked = asked.check().expect("a good request");
            screen.clear();
            let err = confirm(
                asked,
                &signer,
                terminal,
                &mut Cursor::new(input),
                &mut screen,
            )
            .expect_err("request without satisfied presence MUST fail");
            assert_eq!(screen.is_empty(), mode < 2);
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
        assert_eq!(key().public.key_class, KeyClass::NonDurableDev);
        let asked = confirmed(params(ArtifactKind::SessionCert), &key());
        let cert = sign_dev_artifact(&key(), asked).unwrap();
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
        let error = tampered
            .verify_public()
            .expect_err("KeyClass canonical bytes are bound inside Ed25519 signature");
        assert!(error.contains("signature verification failed"), "{error}");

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
