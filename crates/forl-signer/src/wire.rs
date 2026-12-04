//! `forl-wire` framing (`WorkRequest`, `CheckedReceipt`, `ReproducibilityReceipt` `forl.receipt.v1`)
//! and §72.3 `authority` + `refusal` JSONL records for `forl-signer` (`BD-083`).
//!
//! Never logs private keys, seeds, or human names (`INV-STORE-03`, §72.2 rule 10): only public-key
//! fingerprints, artifact digests, and human roles.

use crate::keys::hex_encode;
use forl_types::{Digest32, HostScope, JsonValue, KeyClass, RefusalPayload, WorkUnits};
use forl_wire::{
    BuildProfile, CheckedReceipt, JobBudgetDecl, QualifiedOutcome, ReproducibilityReceipt,
    RetryPolicyDecl, RunResult, RunnerNeutralRun, ScratchQuotaDecl, VerificationOrigin, WireError,
    WorkRequest,
};
use std::collections::BTreeMap;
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

/// Bundled `forl-wire` request + checked receipt + `forl.receipt.v1` reproducibility receipt.
#[derive(Clone, Debug)]
pub struct WireReceiptBundle {
    pub request: WorkRequest,
    pub checked_receipt: CheckedReceipt,
    pub reproducibility_receipt: ReproducibilityReceipt,
}

impl WireReceiptBundle {
    /// Build and validate a complete `forl-wire` bundle for a completed or refused signer operation.
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        operation: &str,
        input_digest: Digest32,
        output_digest: Digest32,
        budget: JobBudgetDecl,
        outcome: QualifiedOutcome,
        source_commit: &str,
        artifacts: BTreeMap<String, Digest32>,
    ) -> Result<Self, WireError> {
        budget.validate()?;
        let stack_lock = Digest32::of("forl.signer.stack_lock.v1", b"forl-signer-m0-custody-proof");
        let catalogue = Digest32::of("forl.signer.catalogue.v1", b"refusals.toml-m0");
        let calendars = Digest32::of("forl.signer.calendars.v1", b"none");
        let battery_or_case = Digest32::of("forl.signer.case.v1", operation.as_bytes());
        let request = WorkRequest {
            worker_generation: 1,
            stack_lock,
            catalogue,
            budget,
            operation: operation.to_owned(),
            input_digest,
        };
        request.validate()?;
        let request_id = request.request_id();
        let checked_receipt = CheckedReceipt {
            request_id,
            worker_generation: 1,
            stack_lock,
            catalogue,
            budget,
            outcome: outcome.clone(),
        };
        // Round-trip verify CheckedReceipt canonical codec + digest identity.
        let checked_bytes = checked_receipt.encode();
        let checked_id = checked_receipt.receipt_id();
        let _ = CheckedReceipt::decode_and_verify(checked_id, &checked_bytes)?;

        let commit = if source_commit.len() == 40
            && source_commit
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            source_commit.to_owned()
        } else {
            "0000000000000000000000000000000000000000".to_owned()
        };
        let run_result = match outcome {
            QualifiedOutcome::Completed { .. } => RunResult::Pass,
            _ => RunResult::Fail,
        };
        let run = RunnerNeutralRun {
            source_commit: commit,
            job_manifest: request_id,
            dependency_closure: stack_lock,
            toolchain: Digest32::of("forl.signer.toolchain.v1", host_target_triple().as_bytes()),
            host: HostScope::OneHost,
            result: run_result,
            artifacts,
        };
        run.validate()?;

        let reproducibility_receipt = ReproducibilityReceipt {
            lane: "dev_custody_proof".into(),
            gate_eligible: false,
            target_triple: host_target_triple().into(),
            rustc_version: "rustc-nightly-forl".into(),
            profile: BuildProfile::Dev,
            budget,
            stack_lock,
            catalogue,
            calendars,
            battery_or_case,
            input_root: input_digest,
            determinism_class: "C0".into(),
            verified_by: VerificationOrigin::LocalSelfVerified,
            output: output_digest,
            run,
        };
        reproducibility_receipt.validate()?;
        // Round-trip verify `forl.receipt.v1` canonical decode.
        let rec_bytes = reproducibility_receipt.encode();
        let _ = ReproducibilityReceipt::decode(&rec_bytes)?;

        Ok(Self {
            request,
            checked_receipt,
            reproducibility_receipt,
        })
    }

    pub fn to_json_value(&self) -> JsonValue {
        let checked_bytes = self.checked_receipt.encode();
        let receipt_v1_bytes = self.reproducibility_receipt.encode();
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
                JsonValue::String(self.reproducibility_receipt.digest().to_string()),
            ),
            (
                "reproducibility_receipt_hex".into(),
                JsonValue::String(hex_encode(&receipt_v1_bytes)),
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
                JsonValue::String(self.request.input_digest.to_string()),
            ),
            (
                "output_digest".into(),
                JsonValue::String(self.reproducibility_receipt.output.to_string()),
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
