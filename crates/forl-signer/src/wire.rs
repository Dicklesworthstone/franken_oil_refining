//! `forl-wire` framing (`WorkRequest`, `CheckedReceipt`, `ReproducibilityReceipt` `forl.receipt.v1`)
//! and §72.3 `authority` + `refusal` JSONL records for `forl-signer` (`BD-083`).
//!
//! Never logs private keys, seeds, or human names (`INV-STORE-03`, §72.2 rule 10): only public-key
//! fingerprints, artifact digests, and human roles.

use crate::keys::{hex_encode, key_class_str};
use forl_types::{Digest32, HostScope, JsonValue, KeyClass, RefusalPayload, WorkUnits};
use forl_wire::{
    BuildProfile, CanonicalRecord, CheckedReceipt, GitRev, JobBudgetDecl, OutcomeSummary,
    ReproducibilityReceipt, RetryPolicyDecl, RunResult, RunnerNeutralRun, ScratchQuotaDecl,
    VerificationOrigin, WireError, WorkRequest, declared_none, no_determinism_claim,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// No line of a log is longer.
const MAX_LINE: u64 = 1 << 20;

/// Default §58.5 job budget for `forl-signer` operations (1 core, 512 MiB, 5 min = 300s).
pub fn default_signer_budget() -> JobBudgetDecl {
    JobBudgetDecl {
        cores: 1,
        mem_bytes: 512 * 1024 * 1024,
        wall_ns: 300 * 1_000_000_000,
        work: WorkUnits(1),
        poll_quota: 1_024,
        priority: 0,
        retries: RetryPolicyDecl { max_attempts: 1 },
        scratch: ScratchQuotaDecl {
            build_ssd_bytes: 0,
            big_scratch_bytes: 0,
        },
    }
}

/// The files that pin what this program is made of, as they stood when it was built.
const CARGO_LOCK: &[u8] = include_bytes!("../../../Cargo.lock");
const TOOLCHAIN: &str = include_str!("../../../rust-toolchain.toml");

/// The commit that this program was built from, as its caller names it. A receipt without one is refused, and so nothing
/// is minted.
pub fn source_commit() -> Result<GitRev, String> {
    let text = std::env::var("FORL_SOURCE_COMMIT").unwrap_or_default();
    GitRev::parse(&text).ok_or_else(|| {
        format!(
            "FORL_SOURCE_COMMIT must hold the full id of the commit that this program was built from, and holds {text:?}"
        )
    })
}

/// A completed signer operation as its request and the checked receipt that answers it.
#[derive(Clone, Debug)]
pub struct WireReceiptBundle {
    pub request: WorkRequest,
    pub checked_receipt: CheckedReceipt,
}

impl WireReceiptBundle {
    /// Signing reads no material catalogue and no calendars, and the receipt says so. It claims no determinism: keys and
    /// nonces are random.
    pub fn build(
        operation: &str,
        input_digest: Digest32,
        inputs: BTreeMap<String, Digest32>,
        output_digest: Digest32,
        budget: JobBudgetDecl,
        source_commit: GitRev,
        artifacts: BTreeMap<String, Digest32>,
    ) -> Result<Self, WireError> {
        let lock = Digest32::of_content(CARGO_LOCK);
        let request = WorkRequest {
            worker_generation: 1,
            stack_lock: lock,
            catalogue: declared_none("catalogue"),
            budget,
            operation: operation.to_owned(),
            body: input_digest,
            inputs,
        };
        let channel = TOOLCHAIN
            .lines()
            .find_map(|line| line.strip_prefix("channel = "))
            .unwrap_or("no channel");
        let receipt = ReproducibilityReceipt {
            lane: None,
            gate_eligible: BTreeSet::new(),
            target_triple: host_target_triple(),
            rustc_version: format!("channel {channel} of rust-toolchain.toml"),
            profile: if cfg!(debug_assertions) {
                BuildProfile::Dev
            } else {
                BuildProfile::Release
            },
            stack_lock: request.stack_lock,
            catalogue: request.catalogue,
            calendars: declared_none("calendars"),
            battery_or_case: declared_none("battery_or_case"),
            transcript_or_input_root: input_digest,
            determinism: no_determinism_claim(lock, HostScope::OneHost)?,
            scope: None,
            verified_by: VerificationOrigin::LocalSelfVerified,
            output: output_digest,
            fa_bundle: None,
            run: RunnerNeutralRun {
                source_commit,
                job_manifest: request.request_id(),
                dependency_closure: lock,
                toolchain: Digest32::of_content(TOOLCHAIN.as_bytes()),
                host: HostScope::OneHost,
                result: RunResult::Pass,
                artifacts,
                job_budget: budget,
            },
            gate_runs: BTreeSet::new(),
        };
        let checked_receipt = CheckedReceipt {
            request_id: request.request_id(),
            worker_generation: request.worker_generation,
            outcome: OutcomeSummary::Completed { output_digest },
            receipt,
        };
        request.validate()?;
        checked_receipt.validate()?;
        Ok(Self {
            request,
            checked_receipt,
        })
    }

    pub fn to_json_value(&self) -> JsonValue {
        let checked_bytes = self.checked_receipt.encode();
        let receipt = &self.checked_receipt.receipt;
        JsonValue::Object(vec![
            (
                "schema".into(),
                JsonValue::String(forl_wire::RECEIPT_SCHEMA.into()),
            ),
            (
                "request_id".into(),
                JsonValue::String(self.request.request_id().to_string()),
            ),
            (
                "checked_receipt_id".into(),
                JsonValue::String(self.checked_receipt.receipt_id().to_string()),
            ),
            (
                "checked_receipt_hex".into(),
                JsonValue::String(hex_encode(&checked_bytes)),
            ),
            (
                "reproducibility_receipt_digest".into(),
                JsonValue::String(receipt.digest().to_string()),
            ),
            (
                "reproducibility_receipt_hex".into(),
                JsonValue::String(hex_encode(&receipt.encode())),
            ),
            (
                "budget_cores".into(),
                JsonValue::Number(self.request.budget.cores.to_string()),
            ),
            (
                "budget_mem_bytes".into(),
                JsonValue::Number(self.request.budget.mem_bytes.to_string()),
            ),
            (
                "budget_wall_ns".into(),
                JsonValue::Number(self.request.budget.wall_ns.to_string()),
            ),
            (
                "input_digest".into(),
                JsonValue::String(self.request.body.to_string()),
            ),
            (
                "output_digest".into(),
                JsonValue::String(receipt.output.to_string()),
            ),
        ])
    }
}

/// What a log is for, as each of its lines says (§72.3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    Authority,
    Refusal,
}

impl Profile {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Authority => "authority",
            Self::Refusal => "refusal",
        }
    }
}

/// A §72.3 JSONL log, open for more lines (roles and public digests ONLY; zero secrets/names).
pub struct Log {
    file: File,
    path: PathBuf,
    profile: Profile,
}

/// One act of a human root, as an `authority` line tells it.
pub struct Act<'a> {
    pub decision_class: &'a str,
    pub token_digest: &'a str,
    pub effect_digest: &'a str,
    pub outcome: &'a str,
    pub human_role: &'a str,
}

impl Log {
    /// Open the log at `path`, a new one or one of the same profile whose last line is whole. Any other file, a key for
    /// one, stays as it is.
    pub fn open(path: &Path, profile: Profile) -> Result<Self, String> {
        let failed = |what: &str| format!("the log {} {what}", path.display());
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| failed(&format!("can have no folder: {e}")))?;
        }
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(path)
            .map_err(|e| failed(&format!("does not open: {e}")))?;
        let mut first = String::new();
        BufReader::new(&file)
            .take(MAX_LINE)
            .read_line(&mut first)
            .map_err(|e| failed(&format!("does not read: {e}")))?;
        if !first.is_empty() {
            let line = JsonValue::parse(first.trim_end()).ok();
            let says = line.as_ref().and_then(|line| line.get("profile"));
            if says.and_then(JsonValue::as_str) != Some(profile.as_str()) {
                return Err(failed(&format!("is no {} log", profile.as_str())));
            }
            let mut last = [0];
            (&file)
                .seek(SeekFrom::End(-1))
                .and_then(|_| (&file).read_exact(&mut last))
                .map_err(|e| failed(&format!("does not read: {e}")))?;
            if last != *b"\n" {
                return Err(failed("ends in the middle of a line"));
            }
        }
        Ok(Self {
            file,
            path: path.to_owned(),
            profile,
        })
    }

    /// Append one `authority` line.
    pub fn act(&mut self, act: &Act<'_>) -> Result<(), String> {
        let text = |text: &str| JsonValue::String(text.to_owned());
        self.append(vec![
            ("decision_class".into(), text(act.decision_class)),
            ("lane".into(), text("dev_custody_proof")),
            ("token_digest".into(), text(act.token_digest)),
            ("effect_digest".into(), text(act.effect_digest)),
            ("outcome".into(), text(act.outcome)),
            ("human_act_role".into(), text(act.human_role)),
            (
                "key_class".into(),
                text(key_class_str(KeyClass::NonDurableDev)),
            ),
        ])
    }

    /// Append one `refusal` line (`BD-083` / `P3R-R3 C15 Q5`).
    pub fn refusal(
        &mut self,
        payload: &RefusalPayload,
        triggering_input: &str,
    ) -> Result<(), String> {
        let text = |text: &str| JsonValue::String(text.to_owned());
        let number = |number: String| JsonValue::Number(number);
        let fix = payload.to_value().get("fix").cloned();
        let mut fields = vec![
            ("code".into(), number(payload.code().value().to_string())),
            ("key".into(), text(payload.key())),
            ("class".into(), text("Authority")),
            ("exit".into(), number(payload.exit().value().to_string())),
            ("owner_crate".into(), text("forl-signer")),
            ("fix".into(), fix.unwrap_or(JsonValue::Null)),
            (
                "registry_row".into(),
                text(&payload.registry_row().to_string()),
            ),
            ("triggering_input".into(), text(triggering_input)),
        ];
        if let Some(sub) = payload.subcase() {
            fields.push(("subcase".into(), text(sub)));
        }
        self.append(fields)
    }

    /// One line in one write, and on the disk before this returns.
    fn append(&mut self, mut fields: Vec<(String, JsonValue)>) -> Result<(), String> {
        let profile = JsonValue::String(self.profile.as_str().into());
        fields.insert(0, ("profile".into(), profile));
        let line = format!("{}\n", JsonValue::Object(fields).render());
        self.file
            .write_all(line.as_bytes())
            .and_then(|()| self.file.sync_all())
            .map_err(|e| format!("failed to write the log {}: {e}", self.path.display()))
    }
}

fn host_target_triple() -> String {
    let system = match std::env::consts::OS {
        "macos" => "apple-darwin",
        "linux" => "unknown-linux-gnu",
        other => other,
    };
    format!("{}-{system}", std::env::consts::ARCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A receipt that does not hold together is never handed out.
    #[test]
    fn a_bundle_answers_its_own_request_or_is_none() {
        let build = |operation: &str, artifact: &str| {
            let digest = Digest32::of("test", b"digest");
            let artifacts = BTreeMap::from([(artifact.to_owned(), digest)]);
            let commit = GitRev::parse("508bd303f53031d2f56257f38aefec0b2c59b7b0").expect("an id");
            let budget = default_signer_budget();
            let inputs = BTreeMap::from([("signer_key".into(), digest)]);
            WireReceiptBundle::build(operation, digest, inputs, digest, budget, commit, artifacts)
        };
        let bundle = build("mint_dev_key", "key").expect("a receipt");
        let receipt = &bundle.checked_receipt;
        assert_eq!(receipt.validate(), Ok(()));
        assert_eq!(receipt.answers(&bundle.request), Ok(()));
        let error = build(" ", "key").expect_err("no operation");
        assert_eq!(error.at(), (forl_wire::WORK_REQUEST_SCHEMA, "operation"));
        assert!(build("mint_dev_key", " ").is_err());
    }

    /// More lines go into a log of the same kind and into no other file, which stays as it is.
    #[test]
    fn a_log_takes_only_its_own_lines() {
        let folder = std::env::temp_dir().join(format!("forl-signer-log-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let path = folder.join("new/authority.jsonl");
        let act = |outcome| Act {
            decision_class: "n/a",
            token_digest: "none",
            effect_digest: "none",
            outcome,
            human_role: "OpsManager",
        };
        for outcome in ["first", "second"] {
            let mut log = Log::open(&path, Profile::Authority).expect("a log");
            log.act(&act(outcome)).expect("a line");
        }
        let both = fs::read_to_string(&path).expect("the log");
        let outcomes: Vec<String> = both
            .lines()
            .map(|line| {
                let line = JsonValue::parse(line).expect("a line of JSON");
                let said = line.get("outcome").and_then(JsonValue::as_str);
                said.expect("an outcome").to_owned()
            })
            .collect();
        assert_eq!(outcomes, ["first", "second"]);
        let error = |path: &Path, profile| Log::open(path, profile).err().expect("no such log");
        assert!(error(&path, Profile::Refusal).contains("is no refusal log"));
        assert!(error(&folder, Profile::Authority).contains("does not open"));
        for (text, says) in [
            (&both[..both.len() - 1], "ends in the middle of a line"),
            (
                "{\"schema\":\"forl.signer.dev-key.v1\"}\n",
                "is no authority log",
            ),
            ("{\"profile\":\"auth", "is no authority log"),
            ("\n", "is no authority log"),
        ] {
            let other = folder.join("other");
            fs::write(&other, text).expect("written");
            let error = error(&other, Profile::Authority);
            assert!(error.contains(says), "{text}: {error}");
            assert_eq!(fs::read_to_string(&other).expect("the file"), text);
        }
        let _ = fs::remove_dir_all(&folder);
    }
}
