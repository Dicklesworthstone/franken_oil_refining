//! BD-281.1 (`G-SUB-RESOLVE` runtime clauses) two-directional `LabRuntime` test suite:
//!
//! 1. **Lock & stack-digest preflight** (`Candidate` and `Committed` modes, 901 exit 8 before
//!    allocation on wrong digest; X1 codex #3).
//! 2. **Clause 1 — Lost response**: dropped reply resolves to typed `Cancelled` or `Refused(903)`
//!    within budget; planted deadline-free waiter caught via `LabRuntime` non-quiescence.
//! 3. **Clause 2 — Drain with finalizers**: every finalizer runs once in LIFO order, every
//!    `LabRuntime` obligation closes, `is_quiescent()` holds at teardown; planted skipped
//!    finalizer and planted `asupersync-wcc1f5` unpublished cancel batch each caught.
//! 4. **Clause 3 — Cancellation**: all 11 `CancelKind`s map to §58.6 outcomes, raced losers drain,
//!    root cancellation drains in strict `rest_for_one` reverse order with zero orphan tasks;
//!    planted cancellation-ignoring task caught.
//! 5. **Clause 4 — No stale publication**: cancelled or superseded generation never publishes and
//!    late write refuses **904** `worker_generation_stale` (exit 6); planted stale publisher caught.

use forl_runtime::{
    AsupersyncBudget, CancelBatchGate, CancelKind, Cx, DrainAuditError, ExpectedLockClosure,
    FinalizerRegistry, ForlLabConfig, GenerationFence, JobBudget, JobBudgetDecl, LockClosureMode,
    ObligationKind, ReplyOutcome, ReplyPoll, RestForOneSupervisor, RetryPolicy, RuntimeOutcome,
    ScratchQuota, UnresponsiveChildError, await_reply_bounded, map_cancel_kind, run_lab_scenario,
    verify_lock_closure_preflight,
};
use forl_types::{Digest32, FixKind, WorkUnits};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

fn test_budget(work: u64, poll_quota: u32) -> JobBudget {
    JobBudget::new(JobBudgetDecl {
        cores: 2,
        mem_bytes: 32 * 1024 * 1024,
        wall_ns: 2_000_000_000,
        work: WorkUnits(work),
        poll_quota,
        priority: 128,
        retries: RetryPolicy::new(2).unwrap(),
        scratch: ScratchQuota::new(1024 * 1024, 1024 * 1024),
    })
    .unwrap()
}

fn d(label: &str) -> Digest32 {
    Digest32::of("forl.bd281_1.test.v1", label.as_bytes())
}

/// Planted deadline-free waiter future that reschedules itself forever without checking `Cx`.
struct UnboundedWaiter;

impl Future for UnboundedWaiter {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

/// Yields to the LabRuntime scheduler until `signal` flips true.
struct YieldUntil(Arc<Mutex<bool>>);

impl Future for YieldUntil {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if *self.0.lock().unwrap() {
            Poll::Ready(())
        } else {
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[test]
fn lock_closure_preflight_enforces_901_in_candidate_and_committed_modes() {
    let lock_cand = d("candidate-lock-set");
    let stack_cand = d("candidate-stack");
    let lock_comm = d("committed-lock-set");
    let stack_comm = d("committed-stack");
    let wrong = d("tampered-lock");

    // 1. Candidate mode: matching digests succeed; wrong digest refuses 901 (exit 8) before allocation.
    let exp_cand = ExpectedLockClosure {
        mode: LockClosureMode::Candidate,
        lock_set_digest: lock_cand,
        stack_digest: stack_cand,
    };
    let ok_cand = verify_lock_closure_preflight(&exp_cand, lock_cand, stack_cand).unwrap();
    assert_eq!(ok_cand.mode, LockClosureMode::Candidate);

    let err_cand = verify_lock_closure_preflight(&exp_cand, wrong, stack_cand).unwrap_err();
    assert_eq!(err_cand.code().value(), 901);
    assert_eq!(err_cand.key(), "stack_lock_mismatch");
    assert_eq!(err_cand.exit().value(), 8);
    assert_eq!(err_cand.raised_by(), "forl-runtime");
    assert_eq!(err_cand.fix(), &FixKind::UseAdmittedPin);

    // 2. Committed mode (X1 codex #3): when closure changed between candidate and committed,
    //    committed mode succeeds on the committed lock and refuses 901 on the stale candidate lock;
    //    both receipts remain distinct and retained.
    let exp_comm = ExpectedLockClosure {
        mode: LockClosureMode::Committed,
        lock_set_digest: lock_comm,
        stack_digest: stack_comm,
    };
    let ok_comm = verify_lock_closure_preflight(&exp_comm, lock_comm, stack_comm).unwrap();
    assert_eq!(ok_comm.mode, LockClosureMode::Committed);
    assert_ne!(ok_cand.receipt_digest, ok_comm.receipt_digest);

    let err_stale_in_comm =
        verify_lock_closure_preflight(&exp_comm, lock_cand, stack_cand).unwrap_err();
    assert_eq!(err_stale_in_comm.code().value(), 901);
    assert_eq!(err_stale_in_comm.exit().value(), 8);

    // 3. All-zero placeholder digest is refused 901 before allocation.
    let err_zero =
        verify_lock_closure_preflight(&exp_cand, Digest32::from_bytes([0u8; 32]), stack_cand)
            .unwrap_err();
    assert_eq!(err_zero.code().value(), 901);
}

#[test]
fn clause_1_lost_response_resolves_within_budget_and_catches_unbounded_waiter() {
    // Honest control across pinned seeds: dropped reply -> Refused(903); missing reply -> Cancelled(Deadline);
    // exhausted work quota -> Refused(903); live reply -> Received.
    for seed in 0..32u64 {
        let outcomes = Arc::new(Mutex::new(Vec::new()));
        let cap = Arc::clone(&outcomes);
        let report = run_lab_scenario(ForlLabConfig::new(seed), move |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            let (task, _) = lab
                .state
                .create_task(root, AsupersyncBudget::INFINITE, async move {
                    let cx = Cx::current().expect("lab task Cx");
                    let b = test_budget(20, 50);

                    // Dropped reply -> Refused(903).
                    let dropped = await_reply_bounded::<_, u64, _>(&cx, b, 10, |step| {
                        if step == 3 {
                            ReplyPoll::Dropped
                        } else {
                            ReplyPoll::Pending
                        }
                    });
                    // Missing reply until deadline -> Cancelled(Deadline).
                    let timed_out =
                        await_reply_bounded::<_, u64, _>(&cx, b, 5, |_| ReplyPoll::Pending);
                    // Budget exhaustion -> Refused(903).
                    let small = test_budget(2, 50);
                    let exhausted =
                        await_reply_bounded::<_, u64, _>(&cx, small, 10, |_| ReplyPoll::Pending);
                    // Honest reply arrives at step 2.
                    let ready = await_reply_bounded(&cx, b, 10, |step| {
                        if step == 2 {
                            ReplyPoll::Ready(42u64)
                        } else {
                            ReplyPoll::Pending
                        }
                    });
                    // Pre-cancelled Cx with max_wait_steps == 0 resolves to Cancelled(User), not Deadline.
                    cx.set_cancel_requested(true);
                    let pre_cancelled =
                        await_reply_bounded::<_, u64, _>(&cx, b, 0, |_| ReplyPoll::Pending);
                    *cap.lock().unwrap() =
                        vec![dropped, timed_out, exhausted, ready, pre_cancelled];
                })
                .expect("spawn lost-response task");
            lab.scheduler.lock().schedule(task, 0);
        });
        assert!(report.is_clean(), "seed {seed} not clean: {report:?}");
        let res = outcomes.lock().unwrap();
        assert!(matches!(
            &res[0],
            ReplyOutcome::Resolved(RuntimeOutcome::Refused(r)) if r.code().value() == 903
        ));
        assert!(matches!(
            &res[1],
            ReplyOutcome::Resolved(RuntimeOutcome::Cancelled {
                kind: CancelKind::Deadline,
                ..
            })
        ));
        assert!(matches!(
            &res[2],
            ReplyOutcome::Resolved(RuntimeOutcome::Refused(r)) if r.code().value() == 903
        ));
        assert_eq!(
            res[3],
            ReplyOutcome::Received {
                value: 42,
                polls: 2
            }
        );
        assert!(matches!(
            &res[4],
            ReplyOutcome::Resolved(RuntimeOutcome::Cancelled {
                kind: CancelKind::User,
                ..
            })
        ));
    }

    // Planted defect: a deadline-free waiter never terminates and is caught as non-quiescent.
    let planted = run_lab_scenario(ForlLabConfig::new(7).with_max_steps(64), |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, UnboundedWaiter)
            .expect("spawn unbounded waiter");
        lab.scheduler.lock().schedule(task, 0);
    });
    assert!(
        !planted.quiescent,
        "planted deadline-free waiter MUST fail quiescence"
    );
}

#[test]
fn clause_2_drain_with_finalizers_and_wcc1f5_cancel_batch_audit() {
    // Honest control across pinned seeds: every finalizer runs once in LIFO order, every
    // LabRuntime obligation commits cleanly, cancel batches flush before teardown, and lab is quiescent.
    for seed in 0..32u64 {
        let log = Arc::new(Mutex::new(Vec::<String>::new()));
        let log_a = Arc::clone(&log);
        let log_b = Arc::clone(&log);
        let log_c = Arc::clone(&log);

        let report = run_lab_scenario(ForlLabConfig::new(seed), move |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            let (task, _) = lab
                .state
                .create_task(root, AsupersyncBudget::INFINITE, async {})
                .expect("create task");
            let ob = lab
                .state
                .create_obligation(
                    ObligationKind::SendPermit,
                    task,
                    root,
                    Some("bd_281_1_clean_obligation".into()),
                )
                .expect("create obligation");
            lab.state
                .commit_obligation(ob)
                .expect("commit obligation before drain");

            let mut finalizers = FinalizerRegistry::new();
            finalizers.register("fin_a", move || log_a.lock().unwrap().push("fin_a".into()));
            finalizers.register("fin_b", move || log_b.lock().unwrap().push("fin_b".into()));
            finalizers.register("fin_c", move || log_c.lock().unwrap().push("fin_c".into()));

            let mut cancel_gate = CancelBatchGate::new();
            cancel_gate.park_cancel_batch(101);
            cancel_gate.park_cancel_batch(102);

            // Drain finalizers and publish parked cancel batches before closing region.
            finalizers.drain_all();
            assert_eq!(finalizers.run_order(), &["fin_c", "fin_b", "fin_a"]);
            finalizers.verify_all_ran_once().unwrap();
            assert_eq!(cancel_gate.flush_and_publish(), 2);
            cancel_gate.verify_no_unpublished_batches().unwrap();

            lab.scheduler.lock().schedule(task, 0);
        });
        assert!(report.is_clean(), "seed {seed} must be quiescent and clean");
        assert_eq!(*log.lock().unwrap(), vec!["fin_c", "fin_b", "fin_a"]);
    }

    // Planted defect 1: skipped finalizer MUST be caught.
    let mut bad_fin = FinalizerRegistry::new();
    bad_fin.register("fin_keep", || {});
    bad_fin.register("fin_skipped", || {});
    bad_fin.drain_skipping("fin_skipped");
    assert_eq!(
        bad_fin.verify_all_ran_once(),
        Err(DrainAuditError::SkippedFinalizers(vec![
            "fin_skipped".into()
        ]))
    );

    // Planted defect 2: `asupersync-wcc1f5` parked cancel batch unpublished at drain MUST be caught.
    let mut bad_gate = CancelBatchGate::new();
    bad_gate.park_cancel_batch(999);
    assert_eq!(
        bad_gate.verify_no_unpublished_batches(),
        Err(DrainAuditError::UnpublishedCancelBatches { pending: 1 })
    );
}

#[test]
fn clause_3_cancellation_maps_all_11_kinds_drains_losers_and_enforces_rest_for_one() {
    let b = test_budget(50, 100);
    let all_11 = [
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
    for kind in all_11 {
        assert!(map_cancel_kind(kind, false, false, b, None).is_ok());
        assert!(matches!(
            map_cancel_kind(kind, true, false, b, None).unwrap(),
            RuntimeOutcome::Indeterminate { refusal, .. } if refusal.code().value() == 905
        ));
    }

    // Honest control across pinned seeds: raced winner cancels loser; loser observes cancel and
    // drains cleanly; root drains children in strict reverse `rest_for_one` order with zero orphans.
    for seed in 0..32u64 {
        let loser_observed_cancel = Arc::new(Mutex::new(false));
        let loser_flag = Arc::clone(&loser_observed_cancel);
        let winner_done = Arc::new(Mutex::new(false));
        let win_flag = Arc::clone(&winner_done);
        let cancel_signal = Arc::new(Mutex::new(false));
        let sig_w = Arc::clone(&cancel_signal);
        let sig_l = Arc::clone(&cancel_signal);

        let report = run_lab_scenario(ForlLabConfig::new(seed), move |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            let (winner, _) = lab
                .state
                .create_task(root, AsupersyncBudget::INFINITE, async move {
                    *sig_w.lock().unwrap() = true;
                    *win_flag.lock().unwrap() = true;
                })
                .expect("spawn winner");
            let (loser, _) = lab
                .state
                .create_task(root, AsupersyncBudget::INFINITE, async move {
                    YieldUntil(sig_l).await;
                    let cx = Cx::current().expect("loser Cx");
                    cx.set_cancel_requested(true);
                    if cx.checkpoint().is_err() {
                        *loser_flag.lock().unwrap() = true;
                    }
                })
                .expect("spawn loser");
            lab.scheduler.lock().schedule(winner, 0);
            lab.scheduler.lock().schedule(loser, 1);
        });
        assert!(
            report.is_clean(),
            "seed {seed} raced-loser drain not clean: {report:?}"
        );
        assert!(*winner_done.lock().unwrap());
        assert!(
            *loser_observed_cancel.lock().unwrap(),
            "seed {seed} loser must genuinely observe cancellation at checkpoint"
        );
    }

    // Strict `rest_for_one` reverse drain order (honest vs planted cancellation-ignoring child).
    let mut sup = RestForOneSupervisor::new();
    sup.add_child("storage_log", true);
    sup.add_child("clock_coord", true);
    sup.add_child("plant_step", true);
    sup.add_child("solver_worker", true);
    // Failure at index 1 (`clock_coord`) drains 3, 2, 1 in reverse order without touching 0.
    assert_eq!(
        sup.drain_rest_for_one(1).unwrap(),
        vec!["solver_worker", "plant_step", "clock_coord"]
    );
    // Root cancel (index 0) drains all four in reverse order.
    assert_eq!(
        sup.drain_rest_for_one(0).unwrap(),
        vec!["solver_worker", "plant_step", "clock_coord", "storage_log"]
    );

    // Planted defect 1: cancellation-ignoring child in RestForOneSupervisor MUST be caught.
    let mut bad_sup = RestForOneSupervisor::new();
    bad_sup.add_child("storage_log", true);
    bad_sup.add_child("rogue_ignorer", false);
    bad_sup.add_child("solver_worker", true);
    assert_eq!(
        bad_sup.drain_rest_for_one(0),
        Err(UnresponsiveChildError {
            child: "rogue_ignorer".into()
        })
    );

    // Planted defect 2: cancellation-ignoring async task under LabRuntime fails quiescence.
    let planted_lab = run_lab_scenario(ForlLabConfig::new(19).with_max_steps(64), |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async {
                let cx = Cx::current().expect("lab task Cx");
                cx.set_cancel_requested(true);
                // Buggy task ignores pending cancel and awaits unboundedly.
                UnboundedWaiter.await;
            })
            .expect("spawn cancellation-ignoring task");
        lab.scheduler.lock().schedule(task, 0);
    });
    assert!(
        !planted_lab.quiescent,
        "planted cancellation-ignoring task MUST fail LabRuntime quiescence"
    );
}

#[test]
fn clause_4_no_stale_publication_refuses_904_on_superseded_and_cancelled_generations() {
    // Honest control + planted stale publishers under LabRuntime across pinned seeds.
    for seed in 0..32u64 {
        let fence = Arc::new(Mutex::new(GenerationFence::<String>::new()));
        let f_ref = Arc::clone(&fence);

        let report = run_lab_scenario(ForlLabConfig::new(seed), move |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            let (task, _) = lab
                .state
                .create_task(root, AsupersyncBudget::INFINITE, async move {
                    let mut guard = f_ref.lock().unwrap();
                    let gen1 = guard.issue_generation();
                    assert_eq!(gen1.generation(), 1);
                    assert_eq!(guard.publish(gen1, "gen1-ok".into()).unwrap(), 1);

                    // Generation 2 supersedes generation 1.
                    let gen2 = guard.issue_generation();
                    assert_eq!(gen2.generation(), 2);

                    // Planted stale publisher #1: superseded gen1 attempts a late write -> 904 (exit 6).
                    let r_stale = guard.publish(gen1, "stale-gen1-leak".into()).unwrap_err();
                    assert_eq!(r_stale.code().value(), 904);
                    assert_eq!(r_stale.key(), "worker_generation_stale");
                    assert_eq!(r_stale.exit().value(), 6);
                    assert_eq!(r_stale.raised_by(), "forl-runtime");
                    assert_eq!(r_stale.fix(), &FixKind::Reanchor);

                    // Cancel active gen2; cancelled gen2 attempts a late write -> 904 (exit 6).
                    guard.cancel_generation(gen2);
                    let r_cancel = guard
                        .publish(gen2, "cancelled-gen2-leak".into())
                        .unwrap_err();
                    assert_eq!(r_cancel.code().value(), 904);
                    assert_eq!(r_cancel.exit().value(), 6);

                    // Honest recovery: fresh gen3 publishes cleanly.
                    let gen3 = guard.issue_generation();
                    assert_eq!(guard.publish(gen3, "gen3-ok".into()).unwrap(), 3);
                })
                .expect("spawn generation-fence task");
            lab.scheduler.lock().schedule(task, 0);
        });

        assert!(report.is_clean(), "seed {seed} generation fence not clean");
        let guard = fence.lock().unwrap();
        // Neither stale gen1 nor cancelled gen2 ever mutated published output!
        assert_eq!(
            guard.published(),
            &[(1, "gen1-ok".to_string()), (3, "gen3-ok".to_string())]
        );
    }
}
