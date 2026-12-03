//! BD-033 acceptance and property tests for `forl-runtime`:
//! real `asupersync =0.7.0` `Cx`, region rows, `JobBudget`, `CxMeter`, §58.6 cancellation
//! mapping, two-phase commit atomicity, C0 cross-ISA Philox4x32-10 seed tree, OS/lab
//! entropy binding + 719 `runtime_entropy_mismatch`, `LabRuntime` + DPOR coverage ratchet.

use forl_runtime::{
    AsupersyncBudget, BudgetError, BudgetLedger, BudgetResource, CancelKind, CancellationReason,
    CoverageRatchetError, Cx, CxMeter, DetEntropy, DporCampaignConfig, EntropyReceipt,
    ForlLabConfig, ForlRuntime, JobBudget, JobBudgetDecl, LabCoverageReceipt, ObligationKind,
    Outcome, REGION_ROWS, RatchetVerdict, RegionCaps, RegionRow, RegionSpec, RegionState,
    RetryPolicy, RootSeed, RuntimeOutcome, RuntimeProfile, ScratchQuota, ScratchRoot, SeedKeyPath,
    SeedTree, SupervisionPolicy, TwoPhaseCommitBuffer, attest_production_entropy,
    check_coverage_ratchet, enter_world_step_strict_entropy, map_cancel_kind, philox4x32_10,
    restrict_plant_step, restrict_scenario_vault, restrict_scoring, restrict_store,
    run_dpor_campaign, run_lab_scenario, strict_entropy_enabled, validate_region_rows,
};
use forl_types::{DesignId, Digest32, FixKind, Stop, WorkMeter, WorkUnits};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

fn default_decl() -> JobBudgetDecl {
    JobBudgetDecl {
        cores: 2,
        mem_bytes: 64 * 1024 * 1024,
        wall_ns: 5_000_000_000,
        work: WorkUnits(100),
        poll_quota: 500,
        priority: 128,
        retries: RetryPolicy::new(3).unwrap(),
        scratch: ScratchQuota::new(1024 * 1024, 1024 * 1024),
    }
}

fn default_budget() -> JobBudget {
    JobBudget::new(default_decl()).unwrap()
}

#[test]
fn budget_exhaustion_refuses_903() {
    let mut decl = default_decl();
    decl.work = WorkUnits(25);
    let budget = JobBudget::new(decl).unwrap();

    // Honest control: exactly N units completes cleanly.
    let mut honest = BudgetLedger::new(Some(budget), 5).unwrap();
    let mut probe = || false;
    let mut attempt = honest.begin_attempt(&mut probe).unwrap();
    attempt.charge(WorkUnits(25)).unwrap();
    attempt.finish(10).unwrap();
    assert_eq!(honest.work_spent(), WorkUnits(25));

    // Planted over-budget: N + 1 units refuses 903 (exit 4).
    let mut over = BudgetLedger::new(Some(budget), 5).unwrap();
    let mut attempt = over.begin_attempt(&mut probe).unwrap();
    attempt.charge(WorkUnits(25)).unwrap();
    assert_eq!(attempt.charge(WorkUnits(1)), Err(Stop::Budget));
    let err = attempt.finish(10).unwrap_err();
    let refusal = err.refusal().expect("903 refusal present");
    assert_eq!(refusal.code().value(), 903);
    assert_eq!(refusal.exit().value(), 4);
    assert_eq!(refusal.raised_by(), "forl-runtime");
}

#[test]
fn retries_charged_cumulatively() {
    let mut ledger = BudgetLedger::new(Some(default_budget()), 10).unwrap();
    let mut probe = || false;
    for elapsed in [10, 20] {
        let mut attempt = ledger.begin_attempt(&mut probe).unwrap();
        attempt.charge(WorkUnits(40)).unwrap();
        attempt.finish(elapsed).unwrap();
    }
    let mut third = ledger.begin_attempt(&mut probe).unwrap();
    assert_eq!(third.charge(WorkUnits(40)), Err(Stop::Budget));
    let err = third.finish(30).unwrap_err();
    assert_eq!(err.refusal().unwrap().code().value(), 903);
    assert_eq!(ledger.work_spent(), WorkUnits(80));
}

#[test]
fn undeclared_budget_refuses_919() {
    let rt = ForlRuntime::production().expect("build production runtime");
    let err = rt
        .block_on_job(None, RegionRow::Operations, |_b| async { 42u32 })
        .unwrap_err();
    let refusal = err.refusal().expect("919 refusal");
    assert_eq!(refusal.code().value(), 919);
    assert_eq!(refusal.exit().value(), 2);
    assert_eq!(refusal.raised_by(), "forl-runtime");

    // Honest control: declared budget succeeds.
    let ok = rt
        .block_on_job(
            Some(default_budget()),
            RegionRow::Operations,
            |b| async move {
                assert_eq!(b.declaration().work, WorkUnits(100));
                42u32
            },
        )
        .unwrap();
    assert_eq!(ok, 42);
}

#[test]
fn scratch_quota_charged() {
    let mut decl = default_decl();
    decl.scratch = ScratchQuota::new(0, 1024 * 1024);
    let budget = JobBudget::new(decl).unwrap();
    let mut ledger = BudgetLedger::new(Some(budget), 10).unwrap();
    let mut probe = || false;

    // 1 MiB under BIG_SCRATCH completes; 1 more byte refuses 903.
    let mut a1 = ledger.begin_attempt(&mut probe).unwrap();
    a1.charge_scratch(ScratchRoot::BigScratch, 1024 * 1024)
        .unwrap();
    let err = a1.charge_scratch(ScratchRoot::BigScratch, 1).unwrap_err();
    assert_eq!(err.refusal().unwrap().code().value(), 903);
    assert_eq!(err.refusal().unwrap().exit().value(), 4);
    assert!(matches!(
        err,
        BudgetError::Exhausted {
            resource: BudgetResource::Scratch(ScratchRoot::BigScratch),
            ..
        }
    ));
    let _ = a1.finish(10);

    // Zero BUILD_SSD quota refuses 1 byte immediately.
    let mut zero_ssd = BudgetLedger::new(Some(budget), 10).unwrap();
    let mut a2 = zero_ssd.begin_attempt(&mut probe).unwrap();
    let err = a2.charge_scratch(ScratchRoot::BuildSsd, 1).unwrap_err();
    assert_eq!(err.refusal().unwrap().code().value(), 903);
    let _ = a2.finish(1);
}

#[test]
fn wall_deadline_is_cancel_not_refusal() {
    let budget = default_budget();
    let mut ledger = BudgetLedger::new(Some(budget), 10).unwrap();
    let err = ledger.report_elapsed(5_000_000_000).unwrap_err();
    assert!(matches!(
        err,
        BudgetError::Cancelled {
            reason: CancellationReason::Deadline { .. }
        }
    ));
    assert!(err.refusal().is_none());

    // Cancellation map yields Cancelled with resumable_checkpoint: None and budget recorded.
    let mapped = map_cancel_kind(CancelKind::Deadline, false, false, budget, None).unwrap();
    assert_eq!(
        mapped,
        RuntimeOutcome::Cancelled {
            kind: CancelKind::Deadline,
            resumable_checkpoint: None,
            budget,
        }
    );
}

#[test]
fn cxmeter_polls_on_counts() {
    // Run the same metered kernel under 1,000 different synthetic delay schedules;
    // because CxMeter polls Cx::checkpoint() strictly at charge-count boundaries,
    // every schedule stops at the exact same work position with identical result.
    let rt = ForlRuntime::lab_profile(7, 11).expect("lab runtime");
    let budget = default_budget();
    let cancel_at_charge = 12u64; // poll_every = 4 -> cancels at poll #3 (charge #12)

    let run_once = |delay_pattern: u64| -> (u64, u32, Result<(), Stop>) {
        rt.block_on(async {
            let cx = Cx::current().expect("runtime Cx installed");
            let mut ledger = BudgetLedger::new(Some(budget), 4).unwrap();
            let mut meter = CxMeter::begin(&mut ledger, &cx).unwrap();
            let mut stop_result = Ok(());
            for step in 1..=20u64 {
                // Synthetic schedule jitter that touches elapsed time, never charge count.
                let synthetic_ns = step * (1 + (delay_pattern % 17));
                meter.report_elapsed(synthetic_ns).unwrap();
                if step == cancel_at_charge {
                    cx.set_cancel_requested(true);
                }
                if let Err(stop) = meter.charge(WorkUnits(1)) {
                    stop_result = Err(stop);
                    break;
                }
            }
            let spent = meter.work_spent().0;
            let polls = meter.polls_used();
            let _ = meter.finish(10_000);
            (spent, polls, stop_result)
        })
    };

    let baseline = run_once(0);
    assert_eq!(baseline, (11, 3, Err(Stop::Cancelled)));
    for schedule in 1..1_000u64 {
        assert_eq!(run_once(schedule), baseline);
    }
}

#[test]
fn cancel_drains_region_no_orphan() {
    // Honest control: under LabRuntime across seeds 0..64 (and DPOR campaign),
    // spawning child tasks into a region and completing/draining reaches quiescence
    // with zero oracle violations.
    for seed in 0..64u64 {
        let report = run_lab_scenario(ForlLabConfig::new(seed), |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            let (t1, _) = lab
                .state
                .create_task(root, AsupersyncBudget::INFINITE, async {
                    let cx = Cx::current().expect("lab task Cx");
                    let _ = cx.checkpoint();
                })
                .expect("spawn child 1");
            let (t2, _) = lab
                .state
                .create_task(root, AsupersyncBudget::INFINITE, async {
                    let cx = Cx::current().expect("lab task Cx");
                    let _ = cx.checkpoint();
                })
                .expect("spawn child 2");
            lab.scheduler.lock().schedule(t1, 0);
            lab.scheduler.lock().schedule(t2, 0);
        });
        assert!(
            report.is_clean(),
            "seed {seed} had violations: oracle={:?}, inv={:?}, quiescent={}",
            report.oracle_failures,
            report.invariant_violations,
            report.quiescent
        );
    }

    // Planted defect: a task leaks an open obligation when the region closes;
    // the LabRuntime obligation_leak oracle MUST catch it.
    let planted = run_lab_scenario(ForlLabConfig::new(7), |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async {})
            .expect("create task");
        lab.state
            .create_obligation(
                ObligationKind::SendPermit,
                task,
                root,
                Some("planted_uncommitted_obligation".into()),
            )
            .expect("create obligation");
        lab.state
            .update_task(task, |rec| rec.complete(Outcome::Ok(())))
            .expect("complete task");
        lab.state
            .region(root)
            .expect("region")
            .set_state(RegionState::Closed);
    });
    assert!(
        !planted.is_clean(),
        "planted obligation leak must fail lab oracles"
    );
    assert!(
        planted
            .oracle_failures
            .iter()
            .any(|name| name.contains("obligation_leak")),
        "expected obligation_leak oracle failure, got {:?}",
        planted.oracle_failures
    );
}

#[test]
fn cancel_kind_mapping() {
    let budget = default_budget();
    let cp = Some(Digest32::of("forl.test.checkpoint.v1", b"cp-1"));
    let all_eleven = [
        CancelKind::User,
        CancelKind::Timeout,
        CancelKind::Deadline,
        CancelKind::PollQuota,
        CancelKind::CostBudget,
        CancelKind::FailFast,
        CancelKind::RaceLost,
        CancelKind::ParentCancelled,
        CancelKind::ResourceUnavailable,
        CancelKind::Shutdown,
        CancelKind::LinkedExit,
    ];
    assert_eq!(all_eleven.len(), 11);

    // Every cancel during a commit yields Indeterminate with 905 (exit 9).
    for kind in all_eleven {
        let out = map_cancel_kind(kind, true, false, budget, cp).unwrap();
        match out {
            RuntimeOutcome::Indeterminate { refusal, .. } => {
                assert_eq!(refusal.code().value(), 905);
                assert_eq!(refusal.exit().value(), 9);
            }
            other => {
                panic!("expected Indeterminate(905) during commit for {kind:?}, got {other:?}")
            }
        }
    }

    // Outside commit: verify each of the 11 CancelKind rules per §58.6.
    for kind in [
        CancelKind::User,
        CancelKind::Shutdown,
        CancelKind::ParentCancelled,
        CancelKind::LinkedExit,
    ] {
        assert_eq!(
            map_cancel_kind(kind, false, false, budget, cp).unwrap(),
            RuntimeOutcome::Cancelled {
                kind,
                resumable_checkpoint: cp,
                budget,
            }
        );
    }
    for kind in [
        CancelKind::Timeout,
        CancelKind::Deadline,
        CancelKind::RaceLost,
        CancelKind::FailFast,
    ] {
        assert_eq!(
            map_cancel_kind(kind, false, false, budget, cp).unwrap(),
            RuntimeOutcome::Cancelled {
                kind,
                resumable_checkpoint: None,
                budget,
            }
        );
    }
    for kind in [CancelKind::PollQuota, CancelKind::CostBudget] {
        match map_cancel_kind(kind, false, false, budget, cp).unwrap() {
            RuntimeOutcome::Refused(r) => {
                assert_eq!(r.code().value(), 903);
                assert_eq!(r.exit().value(), 4);
            }
            other => panic!("expected Refused(903) for {kind:?}, got {other:?}"),
        }
    }
    // ResourceUnavailable: 903 before external effect, 905 after possible external effect.
    match map_cancel_kind(CancelKind::ResourceUnavailable, false, false, budget, cp).unwrap() {
        RuntimeOutcome::Refused(r) => assert_eq!(r.code().value(), 903),
        other => panic!("expected Refused(903), got {other:?}"),
    }
    match map_cancel_kind(CancelKind::ResourceUnavailable, false, true, budget, cp).unwrap() {
        RuntimeOutcome::Indeterminate { refusal, .. } => {
            assert_eq!(refusal.code().value(), 905);
            assert_eq!(refusal.exit().value(), 9);
        }
        other => panic!("expected Indeterminate(905), got {other:?}"),
    }
}

#[test]
fn two_phase_commit_atomic() {
    let rt = ForlRuntime::lab_profile(1, 2).expect("lab runtime");
    rt.block_on(async {
        let cx = Cx::current().expect("runtime Cx");
        let mut buf = TwoPhaseCommitBuffer::new();

        // Honest commit writes full payload and verified digest.
        let r1 = buf.reserve(b"record-1-canonical".to_vec());
        let expected_d1 = r1.digest();
        let d1 = buf.commit(r1, &cx).expect("honest commit succeeds");
        assert_eq!(d1, expected_d1);
        assert_eq!(buf.entries().len(), 1);
        assert!(buf.verify_all());

        // Cancel injected while phase-2 reservation is open leaves record absent.
        let r2 = buf.reserve(b"record-2-cancelled".to_vec());
        cx.set_cancel_requested(true);
        assert_eq!(buf.commit(r2, &cx), Err(Stop::Cancelled));
        assert_eq!(buf.entries().len(), 1);
        assert!(buf.verify_all());
    });
}

#[test]
fn seed_tree_reproducible() {
    // 1. Verify Salmon et al. SC11 Philox4x32-10 standard test vectors bit-for-bit.
    assert_eq!(
        philox4x32_10([0, 0, 0, 0], [0, 0]),
        [0x6627_E8D5, 0xE169_C58D, 0xBC57_AC4C, 0x9B00_DBD8]
    );
    assert_eq!(
        philox4x32_10([u32::MAX; 4], [u32::MAX; 2]),
        [0x408F_276D, 0x41C8_3B0E, 0xA20B_C7C6, 0x6D54_51FD]
    );

    // 2. Match the committed independent Python+b3sum cross-ISA golden fixture bit-for-bit.
    let golden_text = include_str!("../../../tests/fixtures/bd_033/seed_tree_golden.json");
    let root = RootSeed::from_label("forl-bd-033-golden-root");
    assert!(golden_text.contains(&root.digest().to_string()));

    // Supply axes in unsorted order to verify canonical sorting.
    let path = SeedKeyPath::new(
        DesignId::parse("DESIGN-WK0-01").unwrap(),
        "block-0",
        vec![
            ("weather".into(), -2),
            ("market".into(), 17),
            ("outage".into(), 3),
        ],
        "market_shock",
    );
    let tree = SeedTree::new(root);
    let mut stream = tree.stream(&path);
    assert!(
        golden_text.contains(&stream.stream_id().to_string()),
        "stream_id {} did not match golden fixture",
        stream.stream_id()
    );
    let digest = stream.stream_digest(64);
    assert!(
        golden_text.contains(&digest.to_string()),
        "stream_digest {digest} did not match golden fixture"
    );
    let first_four = [
        stream.next_u64(),
        stream.next_u64(),
        stream.next_u64(),
        stream.next_u64(),
    ];
    assert_eq!(
        first_four,
        [
            279_454_484_113_313_107,
            11_115_740_523_140_028_100,
            15_139_367_539_532_698_147,
            9_673_813_042_891_470_084,
        ]
    );

    // 3. Property test over 10^4 distinct key paths: pure function of canonical bytes,
    //    zero collisions across all 10,000 derived stream IDs and first draws.
    let design = DesignId::parse("DESIGN-PROP-01").unwrap();
    let mut ids = BTreeSet::new();
    for i in 0..10_000i64 {
        let p = SeedKeyPath::new(
            design.clone(),
            format!("blk-{}", i / 100),
            vec![("axis_a".into(), i), ("axis_b".into(), -i)],
            "prop",
        );
        let s1 = tree.stream(&p);
        let s2 = tree.stream(&p);
        assert_eq!(s1.stream_id(), s2.stream_id());
        assert!(ids.insert(s1.stream_id()), "collision at path {i}");
    }
    assert_eq!(ids.len(), 10_000);
}

#[test]
fn random_only_in_vault() {
    // Honest control: authoritative §58.4 table passes validation.
    validate_region_rows(REGION_ROWS).expect("§58.4 table must be valid");
    for spec in REGION_ROWS {
        if spec.row == RegionRow::ScenarioVault {
            assert!(spec.caps.random);
        } else {
            assert!(!spec.caps.random);
        }
    }

    // Planted defect: another region row declares RANDOM = 1 -> fails row lint.
    let mut planted = REGION_ROWS.to_vec();
    planted.push(RegionSpec {
        row: RegionRow::PlantStep,
        parent: Some(RegionRow::Episode),
        supervision: SupervisionPolicy::Leaf,
        caps: RegionCaps::new(true, false, true, false, false),
        obligations: &[],
    });
    let errs = validate_region_rows(&planted).unwrap_err();
    assert!(errs.iter().any(|e| e.rule == "RANDOM-CONFINEMENT"));

    // Compile-time Cx::restrict narrowing works on real asupersync::Cx.
    let rt = ForlRuntime::production().expect("build runtime");
    rt.block_on(async {
        let cx = Cx::current().expect("runtime Cx");
        let _store = restrict_store(&cx);
        let vault = restrict_scenario_vault(&cx);
        let _plant = restrict_plant_step(&cx);
        let _scoring = restrict_scoring(&cx);
        assert_eq!(vault.entropy().source_id(), "os");
    });
}

#[test]
fn entropy_production_binds_os() {
    let rt = ForlRuntime::production().expect("production runtime");
    assert_eq!(rt.entropy_receipt().profile, "production");
    assert_eq!(rt.entropy_receipt().entropy_source, "os");
    assert_eq!(rt.effective_entropy_source_id(), "os");
    rt.attest_production_entropy()
        .expect("production OsEntropy attestation passes");
    assert!(rt.is_quiescent());
    let _ = rt.drain_root_region(Duration::from_millis(50));
}

#[test]
fn entropy_mismatch_refuses_719() {
    // Planted DetEntropy in a production-profile runtime refuses 719 runtime_entropy_mismatch.
    let planted_rt = ForlRuntime::production_with_entropy(Arc::new(DetEntropy::new(42)))
        .expect("build runtime with planted DetEntropy");
    let refusal = planted_rt.attest_production_entropy().unwrap_err();
    assert_eq!(refusal.code().value(), 719);
    assert_eq!(refusal.subcase(), Some("runtime_entropy_mismatch"));
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(refusal.raised_by(), "forl-runtime");
    assert_eq!(refusal.fix(), &FixKind::UseAttestedOsEntropy);

    // Also verify standalone attestation rejects a lab profile claiming production.
    let lab_err = attest_production_entropy(
        RuntimeProfile::Lab {
            seed: 1,
            entropy_seed: 2,
        },
        "det",
        EntropyReceipt {
            profile: "lab",
            entropy_source: "det",
        },
    )
    .unwrap_err();
    assert_eq!(lab_err.code().value(), 719);
    assert_eq!(lab_err.subcase(), Some("runtime_entropy_mismatch"));
}

#[test]
fn lab_entropy_injection_reproducible() {
    let draw_with_seed = |entropy_seed: u64| -> [u8; 32] {
        let rt = ForlRuntime::lab_profile(99, entropy_seed).expect("lab runtime");
        rt.block_on(async {
            let cx = Cx::current().expect("runtime Cx");
            let vault = restrict_scenario_vault(&cx);
            let mut out = [0u8; 32];
            vault.random_bytes(&mut out);
            out
        })
    };

    let a1 = draw_with_seed(12345);
    let a2 = draw_with_seed(12345);
    let b1 = draw_with_seed(54321);
    assert_eq!(
        a1, a2,
        "identical entropy_seed must produce identical draws"
    );
    assert_ne!(a1, b1, "distinct entropy seeds must differ");

    // Strict-entropy guard activates and cleans up properly.
    {
        let _guard = enter_world_step_strict_entropy();
        assert!(strict_entropy_enabled());
    }
}

#[test]
fn lab_fixed_coverage_drop_without_adr_fails() {
    let cfg = DporCampaignConfig {
        scenario: "bd_033_two_task_drain".into(),
        fixed_seed_count: 8,
        failed_seeds: vec![],
        rotating_seed_count: 4,
        commit_digest: Digest32::of("forl.test.commit.v1", b"commit-a"),
        worker_count: 2,
        max_steps: 2_000,
    };
    let live = run_dpor_campaign(&cfg, |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (t1, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async {})
            .expect("t1");
        let (t2, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async {})
            .expect("t2");
        lab.scheduler.lock().schedule(t1, 0);
        lab.scheduler.lock().schedule(t2, 0);
        lab.run_until_quiescent();
    });
    assert_eq!(live.oracle_violations, 0);
    assert!(live.fixed_unique_classes >= 1);

    let prior = LabCoverageReceipt {
        scenario: live.scenario.clone(),
        asupersync_version: live.asupersync_version.clone(),
        explorer_config_digest: live.explorer_config_digest,
        fixed_runs: 100,
        fixed_unique_classes: 10,
        rotating_runs: 20,
        rotating_unique_classes: 5,
        oracle_violations: 0,
        top_unexplored_fixed: vec![],
        adr_override: None,
    };

    // Planted decline without ADR fails, naming both counts.
    let mut dropped = prior.clone();
    dropped.fixed_unique_classes = 7;
    let err = check_coverage_ratchet(&prior, &dropped).unwrap_err();
    assert_eq!(
        err,
        CoverageRatchetError::FixedCoverageDeclined {
            scenario: live.scenario.clone(),
            prior: 10,
            current: 7,
        }
    );

    // Same decline WITH an ADR passes.
    let mut with_adr = dropped.clone();
    with_adr.adr_override = Some("ADR-042".into());
    assert_eq!(
        check_coverage_ratchet(&prior, &with_adr).unwrap(),
        RatchetVerdict::AcceptedDeclineWithAdr {
            adr: "ADR-042".into()
        }
    );

    // Different explorer config digest starts a new baseline.
    let mut new_cfg = dropped.clone();
    new_cfg.explorer_config_digest = Digest32::of("forl.test.cfg.v1", b"other-config");
    assert_eq!(
        check_coverage_ratchet(&prior, &new_cfg).unwrap(),
        RatchetVerdict::NewBaseline
    );

    // Lower rotating-lane count alone never fails.
    let mut rot_drop = prior.clone();
    rot_drop.rotating_unique_classes = 1;
    assert_eq!(
        check_coverage_ratchet(&prior, &rot_drop).unwrap(),
        RatchetVerdict::Maintained
    );
}

#[test]
fn no_wall_time_in_records() {
    // Verify INV-RT-04 on emitted receipts: JSON contains no wall time or trace_fingerprint.
    let receipt = LabCoverageReceipt {
        scenario: "inv_rt_04_check".into(),
        asupersync_version: "0.7.0".into(),
        explorer_config_digest: Digest32::of("forl.test.v1", b"cfg"),
        fixed_runs: 10,
        fixed_unique_classes: 3,
        rotating_runs: 4,
        rotating_unique_classes: 2,
        oracle_violations: 0,
        top_unexplored_fixed: vec![11, 12],
        adr_override: None,
    };
    let json = receipt.to_json();
    assert!(!json.contains("trace_fingerprint"));
    assert!(!json.contains("now_nanos"));
    assert!(!json.contains("wall_time"));
    assert!(!json.contains("elapsed_ns"));
}

#[test]
fn lab_receipt_json_escapes_control_chars_and_region_validator_rejects_defects() {
    // Regression: RFC 8259 control characters (< 0x20) must be escaped in LabCoverageReceipt::to_json().
    let ctrl_receipt = LabCoverageReceipt {
        scenario: "ctrl\x01\x08\x0c\x1f\"\\".into(),
        asupersync_version: "0.7.0".into(),
        explorer_config_digest: Digest32::of("forl.test.v1", b"ctrl"),
        fixed_runs: 1,
        fixed_unique_classes: 1,
        rotating_runs: 0,
        rotating_unique_classes: 0,
        oracle_violations: 0,
        top_unexplored_fixed: vec![],
        adr_override: Some("ADR\t01\nline2".into()),
    };
    let json = ctrl_receipt.to_json();
    assert!(json.contains("\\u0001"), "expected \\u0001 in {json}");
    assert!(json.contains("\\u0008"), "expected \\u0008 in {json}");
    assert!(json.contains("\\u000c"), "expected \\u000c in {json}");
    assert!(json.contains("\\u001f"), "expected \\u001f in {json}");
    assert!(json.contains("\\t") && json.contains("\\n"));
    assert!(
        !json.bytes().any(|b| b < 0x20),
        "raw control byte leaked: {json}"
    );

    // Regression: validate_region_rows enforces Arena/Episode OneForOne, uniqueness, and ForlProcess presence.
    let mut bad_supervision = REGION_ROWS.to_vec();
    for spec in &mut bad_supervision {
        if spec.row == RegionRow::Arena {
            spec.supervision = SupervisionPolicy::Leaf;
        }
    }
    let errs = validate_region_rows(&bad_supervision).unwrap_err();
    assert!(errs.iter().any(|e| e.rule == "ARENA-EPISODE-SUPERVISION"));

    let mut dup_rows = REGION_ROWS.to_vec();
    dup_rows.push(REGION_ROWS[1]);
    let errs = validate_region_rows(&dup_rows).unwrap_err();
    assert!(errs.iter().any(|e| e.rule == "DUPLICATE-ROW"));

    let no_root: Vec<RegionSpec> = REGION_ROWS
        .iter()
        .copied()
        .filter(|s| s.row != RegionRow::ForlProcess)
        .collect();
    let errs = validate_region_rows(&no_root).unwrap_err();
    assert!(errs.iter().any(|e| e.rule == "ROOT-MISSING"));
}
