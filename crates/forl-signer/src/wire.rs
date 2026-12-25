//! `forl-wire` framing (`WorkRequest`, `CheckedReceipt`, `ReproducibilityReceipt` `forl.receipt.v1`)
//! and §72.3 `authority` + `refusal` JSONL records for `forl-signer` (`BD-083`).
//!
//! Never logs private keys, seeds, or human names (`INV-STORE-03`, §72.2 rule 10): only public-key
//! fingerprints, artifact digests, and human roles.

use crate::keys::hex_encode;
use forl_types::{Digest32, HostScope, JsonValue, KeyClass, RefusalPayload, WorkUnits};
use forl_wire::{
    BuildProfile, CanonicalRecord, CheckedReceipt, GitRev, JobBudgetDecl, OutcomeSummary,
    ReproducibilityReceipt, RetryPolicyDecl, RunResult, RunnerNeutralRun, ScratchQuotaDecl,
    VerificationOrigin, WireError, WorkRequest, declared_none, no_determinism_claim,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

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
            inputs: BTreeMap::new(),
        };
        let channel = TOOLCHAIN
            .lines()
            .find_map(|line| line.strip_prefix("channel = "))
            .unwrap_or("no channel");
        let receipt = ReproducibilityReceipt {
            lane: None,
            gate_eligible: BTreeSet::new(),
            target_triple: host_target_triple().into(),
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
        checked_receipt.answers(&request)?;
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

/// Append one §72.3 `authority` JSONL line (roles and public digests ONLY; zero secrets/names).
#[allow(clippy::too_many_arguments)]
pub fn append_authority_log(
    path: &Path,
    decision_class: &str,
    lane: &str,
    token_digest: &str,
    effect_digest: &str,
    outcome: &str,
    human_role: &str,
    key_class: KeyClass,
) -> Result<(), String> {
    let kc = match key_class {
        KeyClass::NonDurableDev => "NonDurableDev",
        KeyClass::Durable => "Durable",
    };
    let line = JsonValue::Object(vec![
        ("profile".into(), JsonValue::String("authority".into())),
        (
            "decision_class".into(),
            JsonValue::String(decision_class.into()),
        ),
        ("lane".into(), JsonValue::String(lane.into())),
        (
            "token_digest".into(),
            JsonValue::String(token_digest.into()),
        ),
        (
            "effect_digest".into(),
            JsonValue::String(effect_digest.into()),
        ),
        ("outcome".into(), JsonValue::String(outcome.into())),
        (
            "human_act_role".into(),
            JsonValue::String(human_role.into()),
        ),
        ("key_class".into(), JsonValue::String(kc.into())),
    ])
    .render();
    append_jsonl(path, &line)
}

/// Append one §72.3 `refusal` JSONL line (`BD-083` / `P3R-R3 C15 Q5`).
pub fn append_refusal_log(
    path: &Path,
    payload: &RefusalPayload,
    triggering_input: &str,
) -> Result<(), String> {
    let mut fields = vec![
        ("profile".into(), JsonValue::String("refusal".into())),
        (
            "code".into(),
            JsonValue::Number(payload.code().value().to_string()),
        ),
        ("key".into(), JsonValue::String(payload.key().to_owned())),
        ("class".into(), JsonValue::String("Authority".into())),
        (
            "exit".into(),
            JsonValue::Number(payload.exit().value().to_string()),
        ),
        (
            "owner_crate".into(),
            JsonValue::String("forl-signer".into()),
        ),
        (
            "fix".into(),
            payload
                .to_value()
                .get("fix")
                .cloned()
                .unwrap_or(JsonValue::Null),
        ),
        (
            "registry_row".into(),
            JsonValue::String(payload.registry_row().to_string()),
        ),
        (
            "triggering_input".into(),
            JsonValue::String(triggering_input.to_owned()),
        ),
    ];
    if let Some(sub) = payload.subcase() {
        fields.push(("subcase".into(), JsonValue::String(sub.to_owned())));
    }
    let line = JsonValue::Object(fields).render();
    append_jsonl(path, &line)
}

fn append_jsonl(path: &Path, line: &str) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create log parent dir: {e}"))?;
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("failed to open log {}: {e}", path.display()))?;
    writeln!(f, "{line}").map_err(|e| format!("failed to write log {}: {e}", path.display()))
}

pub fn host_target_triple() -> &'static str {
    if cfg!(all(target_arch = "x86_64", target_os = "linux")) {
        "x86_64-unknown-linux-gnu"
    } else if cfg!(all(target_arch = "aarch64", target_os = "linux")) {
        "aarch64-unknown-linux-gnu"
    } else if cfg!(all(target_arch = "aarch64", target_os = "macos")) {
        "aarch64-apple-darwin"
    } else if cfg!(all(target_arch = "x86_64", target_os = "macos")) {
        "x86_64-apple-darwin"
    } else {
        "unknown-host"
    }
}
