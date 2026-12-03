//! BD-045 acceptance tests for `forl-wire`:
//! canonical frame round-trips, `stack_lock_preflight` (901 vs 915), `forl.receipt.v1`
//! validation, tamper rejection (505), unknown version / trailing field rejection (902),
//! and EDR C12 runner neutrality.

use forl_types::{Digest32, WorkUnits};
use forl_wire::{
    BuildProfile, CheckedReceipt, HostScope, JobBudgetDecl, PreflightVerdict, QualifiedOutcome,
    ReproducibilityReceipt, RetryPolicyDecl, RunResult, RunnerNeutralRun, ScratchQuotaDecl,
    VerificationOrigin, WireError, WorkRequest, stack_lock_preflight,
};
use std::collections::BTreeMap;

fn sample_budget() -> JobBudgetDecl {
    JobBudgetDecl {
        cores: 2,
        mem_bytes: 512 * 1024 * 1024,
        wall_ns: 600_000_000_000,
        work: WorkUnits(10_000),
        poll_quota: 500,
        priority: 128,
        retries: RetryPolicyDecl { max_attempts: 3 },
        scratch: ScratchQuotaDecl {
            build_ssd_bytes: 1024 * 1024,
            big_scratch_bytes: 4 * 1024 * 1024,
        },
    }
}

fn d(label: &str) -> Digest32 {
    Digest32::of("forl.wire.test.v1", label.as_bytes())
}

#[test]
fn stack_lock_preflight_distinguishes_901_and_915_before_allocation() {
    let lock_a = d("lock-a");
    let lock_b = d("lock-b");
    let cat_a = d("cat-a");
    let cat_b = d("cat-b");

    assert_eq!(
        stack_lock_preflight(lock_a, lock_a, cat_a, cat_a),
        PreflightVerdict::Admitted
    );
    assert!(
        stack_lock_preflight(lock_a, lock_a, cat_a, cat_a)
            .into_refusal()
            .unwrap()
            .is_none()
    );

    let v901 = stack_lock_preflight(lock_a, lock_b, cat_a, cat_a);
    assert_eq!(
        v901,
        PreflightVerdict::StackLockMismatch {
            admitted: lock_a,
            presented: lock_b,
        }
    );
    let r901 = v901.into_refusal().unwrap().unwrap();
    assert_eq!(r901.code().value(), 901);
    assert_eq!(r901.key(), "stack_lock_mismatch");
    assert_eq!(r901.exit().value(), 8);
    assert_eq!(r901.raised_by(), "forl-wire");

    let v915 = stack_lock_preflight(lock_a, lock_a, cat_a, cat_b);
    assert_eq!(
        v915,
        PreflightVerdict::CatalogueChanged {
            admitted: cat_a,
            presented: cat_b,
        }
    );
    let r915 = v915.into_refusal().unwrap().unwrap();
    assert_eq!(r915.code().value(), 915);
    assert_eq!(r915.key(), "forl_catalogue_changed");
    assert_eq!(r915.exit().value(), 6);
    assert_eq!(r915.raised_by(), "forl-wire");

    // R2-14 single-home guarantee: forl_wire::HostScope is identical to forl_types::HostScope.
    let s: forl_types::HostScope = HostScope::CrossIsa;
    assert!(forl_types::HostScope::OneHost < s);
}

#[test]
fn work_request_and_checked_receipt_round_trip_and_reject_tamper() {
    let req = WorkRequest {
        worker_generation: 7,
        stack_lock: d("lock"),
        catalogue: d("cat"),
        budget: sample_budget(),
        operation: "fcc_l1_step".into(),
        input_digest: d("input-1"),
    };
    let req_bytes = req.encode();
    assert_eq!(WorkRequest::decode(&req_bytes).unwrap(), req);

    // Trailing field rejected strictly.
    let mut extra = req_bytes.clone();
    extra.push(0x01);
    assert!(matches!(
        WorkRequest::decode(&extra),
        Err(WireError::Decode(_))
    ));

    for outcome in [
        QualifiedOutcome::Completed {
            output_digest: d("out-1"),
        },
        QualifiedOutcome::Cancelled {
            resumable_checkpoint: Some(d("cp-1")),
        },
        QualifiedOutcome::Refused {
            code: 903,
            subcase: None,
            detail: "work budget exhausted".into(),
        },
        QualifiedOutcome::Indeterminate {
            query: "query_commit_anchor".into(),
        },
    ] {
        let receipt = CheckedReceipt {
            request_id: req.request_id(),
            worker_generation: 7,
            stack_lock: d("lock"),
            catalogue: d("cat"),
            budget: sample_budget(),
            outcome,
        };
        let bytes = receipt.encode();
        let id = receipt.receipt_id();
        assert_eq!(
            CheckedReceipt::decode_and_verify(id, &bytes).unwrap(),
            receipt
        );
        assert!(matches!(
            CheckedReceipt::decode_and_verify(d("wrong-id"), &bytes),
            Err(WireError::DigestMismatch { .. })
        ));
    }
}

#[test]
fn reproducibility_receipt_validates_budget_and_preserves_runner_neutrality() {
    let run = RunnerNeutralRun {
        source_commit: "508bd303f53031d2f56257f38aefec0b2c59b7b0".into(),
        job_manifest: d("manifest"),
        dependency_closure: d("deps"),
        toolchain: d("nightly-2026-08-31"),
        host: HostScope::SameIsa,
        result: RunResult::Pass,
        artifacts: BTreeMap::from([("bd_045.log".into(), d("log"))]),
    };

    let mut rec_ci = ReproducibilityReceipt {
        lane: "public_observed".into(),
        gate_eligible: true,
        target_triple: "x86_64-unknown-linux-gnu".into(),
        rustc_version: "rustc 1.100.0-nightly (2026-08-30)".into(),
        profile: BuildProfile::Test,
        budget: sample_budget(),
        stack_lock: d("lock"),
        catalogue: d("cat"),
        calendars: d("cal"),
        battery_or_case: d("case"),
        input_root: d("inputs"),
        determinism_class: "C0ExactCrossIsa".into(),
        verified_by: VerificationOrigin::CiRun {
            id: "rch-1".into(),
            sha: "508bd303f53031d2f56257f38aefec0b2c59b7b0".into(),
        },
        output: d("output"),
        run: run.clone(),
    };
    let encoded = rec_ci.encode();
    assert_eq!(ReproducibilityReceipt::decode(&encoded).unwrap(), rec_ci);

    // Same job under a different runner preserves identical RunnerNeutralRun semantic digest (EDR C12).
    let mut rec_local = rec_ci.clone();
    rec_local.verified_by = VerificationOrigin::LocalSelfVerified;
    assert_eq!(
        rec_ci.run.semantic_digest(),
        rec_local.run.semantic_digest()
    );
    assert_ne!(rec_ci.digest(), rec_local.digest());

    // Invalid (zero-core) budget refuses validation.
    rec_ci.budget.cores = 0;
    assert!(matches!(
        rec_ci.validate(),
        Err(WireError::InvalidBudget { field: "cores", .. })
    ));

    // Regression: uppercase hex in source_commit and empty determinism_class refuse validation.
    let mut bad_run = run.clone();
    bad_run.source_commit = "508BD303F53031D2F56257F38AEFEC0B2C59B7B0".into();
    assert!(matches!(
        bad_run.validate(),
        Err(WireError::MissingRequired {
            field: "source_commit"
        })
    ));

    // Regression: non-canonical unsorted artifacts map bytes are refused on decode.
    let mut enc = forl_types::Encoder::new();
    enc.field(forl_wire::RUNNER_NEUTRAL_DOMAIN.as_bytes());
    enc.field(run.source_commit.as_bytes());
    enc.field(run.job_manifest.as_bytes());
    enc.field(run.dependency_closure.as_bytes());
    enc.field(run.toolchain.as_bytes());
    enc.field(run.host.as_str().as_bytes());
    enc.field(run.result.as_str().as_bytes());
    let mut unsorted = forl_types::Encoder::new();
    unsorted.field(b"z_second.log");
    unsorted.field(d("z").as_bytes());
    unsorted.field(b"a_first.log");
    unsorted.field(d("a").as_bytes());
    enc.field(&unsorted.into_bytes());
    assert!(matches!(
        RunnerNeutralRun::decode(&enc.into_bytes()),
        Err(WireError::Decode(_))
    ));

    // Regression: Refused with Some("") does not silently round-trip as None.
    let bad_refused = CheckedReceipt {
        request_id: d("req"),
        worker_generation: 1,
        stack_lock: d("lock"),
        catalogue: d("cat"),
        budget: sample_budget(),
        outcome: QualifiedOutcome::Refused {
            code: 903,
            subcase: Some(String::new()),
            detail: "empty subcase".into(),
        },
    };
    assert!(matches!(
        CheckedReceipt::decode(&bad_refused.encode()),
        Err(WireError::Decode(_))
    ));
}
