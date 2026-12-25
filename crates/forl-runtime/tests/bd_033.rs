//! BD-033 acceptance and property tests for `forl-runtime`:
//! real `asupersync =0.7.0` `Cx`, region rows, `JobBudget`, `CxMeter`, §58.6 cancellation
//! mapping, two-phase commit atomicity, C0 cross-ISA Philox4x32-10 seed tree, OS/lab
//! entropy binding + 719 `runtime_entropy_mismatch`, `LabRuntime` + DPOR coverage ratchet.

use forl_runtime::{
    AgentSessionRegion, AsupersyncBudget, BudgetError, BudgetLedger, CancelKind, CancelReason,
    CancellationReason, CoverageRatchetError, Cx, CxMeter, DetEntropy, DporCampaignConfig,
    EntropyReceipt, EntropySource, FinanceBridgeRegion, ForlLabConfig, ForlRuntime, JobBudget,
    JobBudgetDecl, JobRegion, LabCoverageReceipt, LabRuntime, ObligationError, ObligationKind,
    OperationsCaps, OperationsRegion, OsEntropy, PlantStepRegion, REGION_ROWS, RatchetVerdict,
    RegionCaps, RegionRow, RegionSpec, RegionState, ReplyOutcome, ReplyPoll, RetryPolicy, RootSeed,
    RuntimeOutcome, RuntimeProfile, ScenarioVaultRegion, ScoringRegion, ScratchError, ScratchFile,
    ScratchFolders, ScratchQuota, ScratchRoot, SeedKeyPath, SeedTree, SolverRegion, StoreRegion,
    SupervisionPolicy, TwoPhaseCommitBuffer, WorkerBridgeRegion, attest_production_entropy,
    await_reply_bounded, cancel_region, check_coverage_ratchet, enter,
    enter_world_step_strict_entropy, map_cancel_kind, philox4x32_10, run_dpor_campaign,
    run_lab_scenario, strict_entropy_enabled, under_obligation, validate_region_rows,
};
use forl_types::{DesignId, Digest32, FixKind, Stop, WorkMeter, WorkUnits};
use std::collections::BTreeSet;
use std::fs;
use std::future::{Future, pending, poll_fn};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::task::Poll;
use std::time::{Duration, Instant, UNIX_EPOCH};

#[path = "../examples/bd_033/scenarios.rs"]
mod scenarios;

/// Ten minutes, so that a job which should finish does so on a busy machine too. A test about the limit sets its own.
const PATIENT_NS: u64 = 600_000_000_000;

fn default_decl() -> JobBudgetDecl {
    JobBudgetDecl {
        cores: 2,
        mem_bytes: 64 * 1024 * 1024,
        wall_ns: PATIENT_NS,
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

/// Run a job that is stopped, and give what the job saw itself and what the runtime says of it.
fn stopped<T, F, Fut>(runtime: &ForlRuntime, budget: JobBudget, job: F) -> (T, BudgetError)
where
    T: 'static,
    F: FnOnce(Cx<OperationsCaps>, JobBudget) -> Fut + 'static,
    Fut: Future<Output = T> + 'static,
{
    let saw = Arc::new(Mutex::new(None));
    let out = Arc::clone(&saw);
    let result = runtime.block_on_job(Some(budget), OperationsRegion, move |cx, budget| {
        let work = job(cx, budget);
        async move {
            let seen = work.await;
            *out.lock().unwrap() = Some(seen);
        }
    });
    let saw = saw.lock().unwrap().take().expect("the job ran to its end");
    (saw, result.expect_err("the job was stopped"))
}

/// Wait without an end, and give up when the task is cancelled.
async fn park<Caps>(cx: Cx<Caps>) {
    poll_fn(|_| match cx.checkpoint() {
        Ok(()) => Poll::Pending,
        Err(_) => Poll::Ready(()),
    })
    .await;
}

fn is_deadline(error: &BudgetError, limit: u64) -> bool {
    matches!(
        error,
        BudgetError::Cancelled {
            reason: CancellationReason::Deadline { elapsed_ns, limit_ns }
        } if *limit_ns == limit && *elapsed_ns >= limit
    )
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
    let started = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&started);
    let err = rt
        .block_on_job(None, OperationsRegion, move |_, _| {
            *flag.lock().unwrap() = true;
            async { 42u32 }
        })
        .unwrap_err();
    let refusal = err.refusal().expect("919 refusal");
    assert_eq!(refusal.code().value(), 919);
    assert_eq!(refusal.exit().value(), 2);
    assert_eq!(refusal.raised_by(), "forl-runtime");
    assert!(!*started.lock().unwrap(), "the refused job ran");

    // Honest control: declared budget succeeds.
    let ok = rt
        .block_on_job(
            Some(default_budget()),
            OperationsRegion,
            |_, b| async move {
                assert_eq!(b.declaration().work, WorkUnits(100));
                42u32
            },
        )
        .unwrap();
    assert_eq!(ok, 42);
}

/// Every file below a folder of this test, by name, with its size.
fn files(folder: &Path) -> Vec<(String, u64)> {
    let mut files: Vec<(String, u64)> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            (name, entry.metadata().unwrap().len())
        })
        .collect();
    files.sort();
    files
}

/// Two new, empty folders of this test run for the two scratch roots.
fn scratch_folders(test: &str) -> (ScratchFolders, PathBuf, PathBuf) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let folder = |root: &str| {
        let nanos = UNIX_EPOCH.elapsed().unwrap().as_nanos();
        let folder = base.join(format!("bd_033-{test}-{root}-{nanos}"));
        fs::create_dir_all(&folder).unwrap();
        folder
    };
    let (ssd, big) = (folder("ssd"), folder("big"));
    let folders = ScratchFolders {
        build_ssd: Some(ssd.clone()),
        big_scratch: Some(big.clone()),
    };
    (folders, ssd, big)
}

fn assert_quota_refusal(error: ScratchError, root: ScratchRoot, quota: u64, bytes: u64) {
    let ScratchError::Budget(error) = error else {
        panic!("not a refusal of the budget: {error}");
    };
    let refusal = error.refusal().unwrap();
    assert_eq!(refusal.code().value(), 903);
    assert_eq!(refusal.exit().value(), 4);
    // The line names the root, its quota and the bytes that were asked for.
    for part in [
        format!("{root:?}"),
        format!("limit {quota}"),
        format!("requested {bytes}"),
    ] {
        assert!(refusal.what().contains(&part), "{}", refusal.what());
    }
}

#[test]
fn scratch_quota_charged() {
    const MIB: usize = 1024 * 1024;
    let mut decl = default_decl();
    decl.scratch = ScratchQuota::new(0, MIB as u64);
    let budget = JobBudget::new(decl).unwrap();
    let mut probe = || false;
    let (folders, ssd, big) = scratch_folders("quota");
    let (ssd_root, big_root) = (ScratchRoot::BuildSsd, ScratchRoot::BigScratch);

    // 1 MiB on the big disk is written and gets its name.
    let mut ledger = BudgetLedger::new(Some(budget), 10).unwrap();
    let mut job = ledger.begin_attempt(&mut probe).unwrap();
    let mut file = ScratchFile::create(&mut job, &folders, big_root, "trace.bin").unwrap();
    file.write(&mut job, &vec![1; MIB / 2]).unwrap();
    assert_eq!(
        files(&big),
        [("trace.bin.unfinished".into(), MIB as u64 / 2)]
    );
    file.write(&mut job, &vec![2; MIB / 2]).unwrap();
    assert_eq!(file.finish(&mut job).unwrap(), big.join("trace.bin"));
    assert_eq!(files(&big), [("trace.bin".into(), MIB as u64)]);

    // One byte more is refused. The new file is gone, and so is the job: it finishes no file and starts no other.
    let mut held = ScratchFile::create(&mut job, &folders, big_root, "held.bin").unwrap();
    held.write(&mut job, &[]).unwrap();
    let mut more = ScratchFile::create(&mut job, &folders, big_root, "more.bin").unwrap();
    let error = more.write(&mut job, &[3]).unwrap_err();
    assert_quota_refusal(error, ScratchRoot::BigScratch, MIB as u64, 1);
    for file in [more, held] {
        assert!(matches!(
            file.finish(&mut job),
            Err(ScratchError::Budget(_))
        ));
    }
    let late = ScratchFile::create(&mut job, &folders, big_root, "late.bin");
    assert!(matches!(late, Err(ScratchError::Budget(_))));
    assert_eq!(files(&big), [("trace.bin".into(), MIB as u64)]);
    assert!(job.finish(10).is_err());

    // A write that crosses the quota is refused whole: the part that would fit is not written either.
    let mut ledger = BudgetLedger::new(Some(budget), 10).unwrap();
    let mut job = ledger.begin_attempt(&mut probe).unwrap();
    let mut file = ScratchFile::create(&mut job, &folders, big_root, "crossing.bin").unwrap();
    file.write(&mut job, &vec![1; MIB - 1]).unwrap();
    let error = file.write(&mut job, &[2; 2]).unwrap_err();
    assert_quota_refusal(error, ScratchRoot::BigScratch, MIB as u64, 2);
    let _ = job.finish(10);
    let before_drop = files(&big);
    assert!(before_drop.contains(&("crossing.bin.unfinished".into(), MIB as u64 - 1)));
    // Not even a job with quota left can finish a file whose last write failed.
    let mut ledger = BudgetLedger::new(Some(budget), 10).unwrap();
    let mut other = ledger.begin_attempt(&mut probe).unwrap();
    assert!(matches!(
        file.finish(&mut other),
        Err(ScratchError::Place(_))
    ));
    other.finish(10).unwrap();
    assert_eq!(files(&big), [("trace.bin".into(), MIB as u64)]);

    // A quota of zero on the build disk refuses the first byte, before there is a file for it.
    let mut ledger = BudgetLedger::new(Some(budget), 10).unwrap();
    let mut job = ledger.begin_attempt(&mut probe).unwrap();
    let error = ScratchFile::create(&mut job, &folders, ssd_root, "trace.bin").unwrap_err();
    assert_quota_refusal(error, ssd_root, 0, 1);
    assert_eq!(files(&ssd), []);
    let _ = job.finish(1);
}

/// A second attempt that writes its scratch again pays for it again.
#[test]
fn a_retry_pays_for_its_scratch_again() {
    let mut decl = default_decl();
    decl.scratch = ScratchQuota::new(0, 100);
    let budget = JobBudget::new(decl).unwrap();
    let mut ledger = BudgetLedger::new(Some(budget), 10).unwrap();
    let mut probe = || false;
    let (folders, _, big) = scratch_folders("retry");
    for (attempt, elapsed) in [("first", 10), ("second", 20)] {
        let mut job = ledger.begin_attempt(&mut probe).unwrap();
        let root = ScratchRoot::BigScratch;
        let mut file = ScratchFile::create(&mut job, &folders, root, "part.bin").unwrap();
        let written = file.write(&mut job, &[1; 60]);
        if attempt == "first" {
            written.unwrap();
            // The attempt fails for a reason of its own, and its unfinished file goes with it.
            drop(file);
            assert_eq!(files(&big), []);
            job.finish(elapsed).unwrap();
        } else {
            let refusal = written.unwrap_err().to_string();
            assert!(
                refusal.contains("already charged 60, requested 60"),
                "{refusal}"
            );
            assert!(job.finish(elapsed).is_err());
        }
    }
    assert_eq!(ledger.scratch_written(ScratchRoot::BigScratch), 60);
    assert_eq!(files(&big), []);
}

/// The running job's own meter pays for scratch too, and a name outside the folder or a name that is taken is refused.
#[test]
fn scratch_files_stay_in_their_folder() {
    let runtime = ForlRuntime::lab_profile(2).unwrap();
    let (folders, ssd, _) = scratch_folders("names");
    let root = ScratchRoot::BuildSsd;
    let places = folders.clone();
    let job = runtime.block_on_job(
        Some(default_budget()),
        OperationsRegion,
        move |cx, budget| async move {
            let mut ledger = BudgetLedger::new(Some(budget), 10).unwrap();
            let mut meter = CxMeter::begin(&mut ledger, &cx).unwrap();
            let mut file = ScratchFile::create(&mut meter, &places, root, "a.bin").unwrap();
            file.write(&mut meter, b"abc").unwrap();
            // Two jobs cannot write one file at once, and the second hears why.
            let twice = ScratchFile::create(&mut meter, &places, root, "a.bin").unwrap_err();
            assert!(twice.to_string().contains("unfinished"), "{twice}");
            file.finish(&mut meter).unwrap();
            meter.finish(1).unwrap();
            ledger.scratch_written(root)
        },
    );
    assert_eq!(job.unwrap(), 3);
    assert_eq!(fs::read(ssd.join("a.bin")).unwrap(), b"abc");
    let mut ledger = BudgetLedger::new(Some(default_budget()), 10).unwrap();
    let mut probe = || false;
    let mut job = ledger.begin_attempt(&mut probe).unwrap();
    for name in [
        "a.bin",
        "",
        ".",
        "..",
        "../b.bin",
        "sub/b.bin",
        "/b.bin",
        "b.bin/",
    ] {
        let refused = ScratchFile::create(&mut job, &folders, root, name);
        assert!(matches!(refused, Err(ScratchError::Place(_))), "{name:?}");
    }
    // Somebody else takes the name while the file is written: what they wrote stays, and the unfinished file goes.
    let late = ScratchFile::create(&mut job, &folders, root, "late.bin").unwrap();
    fs::write(ssd.join("late.bin"), b"theirs").unwrap();
    assert!(matches!(late.finish(&mut job), Err(ScratchError::Place(_))));
    assert_eq!(fs::read(ssd.join("late.bin")).unwrap(), b"theirs");
    let nowhere = ScratchFolders::default();
    let refused = ScratchFile::create(&mut job, &nowhere, ScratchRoot::BigScratch, "b.bin");
    assert!(matches!(refused, Err(ScratchError::Place(_))));
    assert_eq!(files(&ssd), [("a.bin".into(), 3), ("late.bin".into(), 6)]);
}

#[test]
fn wall_deadline_is_cancel_not_refusal() {
    let budget = default_budget();
    let mut ledger = BudgetLedger::new(Some(budget), 10).unwrap();
    let err = ledger.report_elapsed(PATIENT_NS).unwrap_err();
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

/// The runtime itself stops a job when its wall limit is over: one that works, at its next checkpoint, and one that waits.
#[test]
fn the_wall_limit_stops_a_running_job() {
    const LIMIT: u64 = 30_000_000;
    let mut decl = default_decl();
    decl.wall_ns = LIMIT;
    let short = JobBudget::new(decl).unwrap();
    let runtime = ForlRuntime::production().unwrap();
    let reason = |cx: &Cx<OperationsCaps>| cx.cancel_reason().map(|reason| reason.kind);

    let started = Instant::now();
    let (saw, error) = stopped(&runtime, short, move |cx, _| async move {
        while cx.checkpoint().is_ok() {
            std::hint::spin_loop();
        }
        reason(&cx)
    });
    assert_eq!(saw, Some(CancelKind::Deadline));
    assert!(is_deadline(&error, LIMIT), "{error:?}");
    assert!(started.elapsed() >= Duration::from_nanos(LIMIT));

    let (saw, error) = stopped(&runtime, short, move |cx, _| async move {
        park(cx.clone()).await;
        reason(&cx)
    });
    assert_eq!(saw, Some(CancelKind::Deadline));
    assert!(is_deadline(&error, LIMIT), "{error:?}");

    // A job that never asks cannot be stopped, but its result comes too late.
    let late = runtime.block_on_job(Some(short), OperationsRegion, |_, _| async {
        std::thread::sleep(Duration::from_nanos(2 * LIMIT));
        42
    });
    let error = late.unwrap_err();
    assert!(is_deadline(&error, LIMIT), "{error:?}");

    // The limit counts from the start of the job and not from the start of the runtime, which is older than it by now.
    decl.wall_ns = 1_000_000_000;
    let roomy = JobBudget::new(decl).unwrap();
    while started.elapsed() <= Duration::from_nanos(decl.wall_ns) {
        std::thread::sleep(Duration::from_millis(50));
    }
    let quick = runtime.block_on_job(Some(roomy), OperationsRegion, |cx, _| async move {
        cx.checkpoint().is_ok()
    });
    assert!(quick.unwrap());
}

/// The meter of a job says why the job was stopped: the wall limit is no request, and turns that are spent are a refusal.
#[test]
fn a_meter_keeps_the_reason_of_a_stop() {
    let runtime = ForlRuntime::production().unwrap();
    let mut decl = default_decl();
    decl.wall_ns = 30_000_000;
    decl.work = WorkUnits(u64::MAX);
    decl.poll_quota = u32::MAX;
    let short = JobBudget::new(decl).unwrap();
    let (of_the_meter, of_the_job) = stopped(&runtime, short, |cx, budget| async move {
        let mut ledger = BudgetLedger::new(Some(budget), 1).unwrap();
        let mut meter = CxMeter::begin(&mut ledger, &cx).unwrap();
        while meter.charge(WorkUnits(1)).is_ok() {}
        meter.finish(1).unwrap_err()
    });
    for error in [of_the_meter, of_the_job] {
        assert!(is_deadline(&error, decl.wall_ns), "{error:?}");
        assert!(error.refusal().is_none());
        assert_eq!(error.cancel_kind(), Some(CancelKind::Deadline));
    }

    // Two turns are allowed. The job spends them by waiting, and is refused when it wants to work.
    let mut decl = default_decl();
    decl.poll_quota = 2;
    let few = JobBudget::new(decl).unwrap();
    let (of_the_meter, of_the_job) = stopped(&runtime, few, |cx, budget| async move {
        for _ in 0..3 {
            scenarios::pause().await;
        }
        let mut ledger = BudgetLedger::new(Some(budget), 1).unwrap();
        let mut meter = CxMeter::begin(&mut ledger, &cx).unwrap();
        assert!(meter.charge(WorkUnits(1)).is_err());
        meter.finish(1).unwrap_err()
    });
    for error in [of_the_meter, of_the_job] {
        let refusal = error.refusal().unwrap();
        assert_eq!(refusal.code().value(), 903);
        assert!(refusal.what().contains("Turns"), "{}", refusal.what());
        assert_eq!(error.cancel_kind(), Some(CancelKind::PollQuota));
    }

    // Every call is a job of its own, with all of its budget.
    let fresh = runtime.block_on_job(Some(few), OperationsRegion, |cx, _| async move {
        cx.checkpoint().is_ok()
    });
    assert!(fresh.unwrap());
}

/// What a context may do, as a row of the table of regions.
fn row_of<Caps: forl_runtime::cap::CapSetRuntimeMask>(cx: &Cx<Caps>) -> RegionCaps {
    let caps = cx.capabilities();
    RegionCaps::new(caps.spawn, caps.time, caps.entropy, caps.io, caps.remote)
}

fn holds_its_row<R: JobRegion>(runtime: &ForlRuntime, region: R) {
    let caps = R::ROW.spec().caps;
    let found = runtime.block_on_job(Some(default_budget()), region, |cx, _| {
        let ambient = || row_of(&Cx::current().unwrap());
        // This runs before the first turn of the job.
        let mut found = vec![row_of(&cx), ambient()];
        async move {
            found.push(ambient());
            // The runtime installs the full context of a task again for every turn.
            scenarios::pause().await;
            found.push(ambient());
            // What a job starts has no more than the job.
            let here = Cx::current().unwrap();
            let child = here.spawn(|own| async move {
                scenarios::pause().await;
                [row_of(&own), row_of(&Cx::current().unwrap())]
            });
            let may_spawn = child.is_ok();
            if let Ok(mut child) = child {
                found.extend(child.join(&here).await.unwrap());
            }
            (found, may_spawn)
        }
    });
    let (found, may_spawn) = found.unwrap();
    assert_eq!(may_spawn, caps.spawn, "{:?}", R::ROW);
    assert_eq!(found, vec![caps; found.len()], "{:?}", R::ROW);
}

/// Every job, whatever it finds and whatever it starts, has the capabilities of its region and no others.
#[test]
fn a_job_has_the_capabilities_of_its_region() {
    let runtime = ForlRuntime::production().unwrap();
    holds_its_row(&runtime, StoreRegion);
    holds_its_row(&runtime, ScenarioVaultRegion);
    holds_its_row(&runtime, PlantStepRegion);
    holds_its_row(&runtime, AgentSessionRegion);
    holds_its_row(&runtime, ScoringRegion);
    holds_its_row(&runtime, SolverRegion);
    holds_its_row(&runtime, WorkerBridgeRegion);
    holds_its_row(&runtime, FinanceBridgeRegion);
    holds_its_row(&runtime, OperationsRegion);

    // A child that is started from the job's own context finds no more than the job either.
    let child = runtime.block_on_job(
        Some(default_budget()),
        PlantStepRegion,
        |cx, _| async move {
            let mut child = cx
                .spawn(|_| async { row_of(&Cx::current().unwrap()) })
                .unwrap();
            child.join(&cx).await.unwrap()
        },
    );
    assert_eq!(child.unwrap(), RegionRow::PlantStep.spec().caps);
}

/// A runtime runs one job at a time. A job that asks its own runtime or another one for a job, and a second thread, are told so and
/// do not wait for ever. The thread that asks here is left behind if it does.
#[test]
fn a_second_job_at_the_same_time_is_not_admitted() {
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let runtime = Arc::new(ForlRuntime::production().unwrap());
        let inner = Arc::clone(&runtime);
        let job = runtime.block_on_job(
            Some(default_budget()),
            OperationsRegion,
            |_, _| async move {
                let nested =
                    inner.block_on_job(Some(default_budget()), SolverRegion, |_, _| async { 1 });
                let elsewhere = std::thread::spawn(move || {
                    inner.block_on_job(Some(default_budget()), SolverRegion, |_, _| async { 2 })
                });
                let other = ForlRuntime::production().unwrap();
                let foreign =
                    other.block_on_job(Some(default_budget()), SolverRegion, |_, _| async { 4 });
                [nested, elsewhere.join().unwrap(), foreign]
            },
        );
        let after = runtime.block_on_job(Some(default_budget()), SolverRegion, |_, _| async { 3 });
        let _ = tell.send((job.unwrap(), after.unwrap()));
    });
    let answer = told.recv_timeout(Duration::from_secs(60));
    let (refused, after) = answer.expect("a job waits for ever");
    for job in refused {
        assert!(
            matches!(job, Err(BudgetError::NotAdmitted { .. })),
            "{job:?}"
        );
    }
    assert_eq!(after, 3);
}

/// The store's writer holds a connection that cannot leave its thread. Such a job runs too.
#[test]
fn a_job_may_hold_what_cannot_leave_its_thread() {
    let runtime = ForlRuntime::production().unwrap();
    let held = std::rc::Rc::new(std::cell::Cell::new(1));
    let own = std::rc::Rc::clone(&held);
    let job = runtime.block_on_job(
        Some(default_budget()),
        StoreRegion,
        move |_, _| async move {
            scenarios::pause().await;
            own.set(own.get() + 1);
            own.get()
        },
    );
    assert_eq!((job.unwrap(), held.get()), (2, 2));
}

/// A job's children end with it: one that it did not wait for is cancelled and gets to its end first, also when the job panics.
#[test]
fn a_job_that_ended_leaves_no_task_behind() {
    let runtime = ForlRuntime::production().unwrap();
    for panics in [false, true] {
        let ended = Arc::new(Mutex::new(false));
        let flag = Arc::clone(&ended);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            runtime.block_on_job(
                Some(default_budget()),
                OperationsRegion,
                move |cx, _| async move {
                    let child = cx.spawn(|cx| async move {
                        park(cx).await;
                        *flag.lock().unwrap() = true;
                    });
                    assert!(child.is_ok());
                    scenarios::pause().await;
                    assert!(!panics, "planted");
                    42
                },
            )
        }));
        match result {
            Ok(result) => assert_eq!((panics, result.unwrap()), (false, 42)),
            Err(panic) => {
                let said = panic.downcast_ref::<String>().expect("a message");
                assert!(panics && said.contains("planted"), "{said}");
            }
        }
        assert!(*ended.lock().unwrap(), "the child was not heard");
        assert!(runtime.is_quiescent(), "the job is over, its child is not");
    }

    // A runtime that is drained takes no job.
    let _ = runtime.drain_root_region(Duration::from_millis(50));
    let refused = runtime.block_on_job(Some(default_budget()), OperationsRegion, |_, _| async {
        42
    });
    assert!(
        matches!(refused, Err(BudgetError::NotAdmitted { .. })),
        "{refused:?}"
    );
}

/// The same metered kernel runs under 1,000 different schedules of delays, real ones and reported ones. The meter asks for a
/// cancellation at counts of charges and never at times, so every run stops at the same place with the same result.
#[test]
fn cxmeter_polls_on_counts() {
    const CANCEL_AT: usize = 12; // It is asked at every 4th charge, so this is the third time.
    let rt = ForlRuntime::lab_profile(11).expect("lab runtime");
    let mut schedules = BTreeSet::new();
    // Seed 0 is seed 1 to this generator.
    for schedule in 1..=1_000u64 {
        let random = DetEntropy::new(schedule);
        let delays: Vec<u64> = (0..20).map(|_| random.next_u64() % 1_000_000).collect();
        assert!(schedules.insert(delays.clone()), "schedule {schedule}");
        let (saw, error) = stopped(&rt, default_budget(), move |cx, budget| async move {
            let mut ledger = BudgetLedger::new(Some(budget), 4).unwrap();
            let mut meter = CxMeter::begin(&mut ledger, &cx).unwrap();
            let mut elapsed = 0;
            let mut stop = Ok(());
            for (step, delay) in (1..).zip(delays) {
                for _ in 0..delay / 1_000 {
                    std::hint::spin_loop();
                }
                elapsed += delay;
                meter.report_elapsed(elapsed).unwrap();
                if step == CANCEL_AT {
                    cx.set_cancel_requested(true);
                }
                stop = meter.charge(WorkUnits(1));
                if stop.is_err() {
                    break;
                }
            }
            let place = (meter.work_spent().0, meter.polls_used(), stop);
            let _ = meter.finish(elapsed);
            place
        });
        assert_eq!(saw, (11, 3, Err(Stop::Cancelled)), "schedule {schedule}");
        assert_eq!(error.cancel_kind(), Some(CancelKind::User));
    }
}

/// A region is cancelled while its children work, after another number of steps in each of 1,000 schedules. Every child sees
/// it, every region closes, and no oracle finds a task or an obligation left behind.
#[test]
fn cancel_drains_region_no_orphan() {
    let mut orders = BTreeSet::new();
    for seed in 0..1_000u64 {
        let mut order = Vec::new();
        let report = run_lab_scenario(ForlLabConfig::new(seed), |lab| {
            order = scenarios::drain(lab, seed % 23);
        });
        assert!(report.is_clean(), "seed {seed}: {report:?}");
        assert_eq!(report.open_regions, 0, "seed {seed}: {report:?}");
        assert_eq!(order.len(), 3, "seed {seed}: {order:?}");
        orders.insert(order);
    }
    assert!(orders.len() > 1, "all schedules were the same: {orders:?}");

    // Planted: a fourth child that never asks whether it was cancelled. The region does not come to rest.
    let ignored = |lab: &mut LabRuntime| {
        let seen = scenarios::Shared::default();
        let root = scenarios::region_at_work(lab, &seen);
        scenarios::spawn(lab, root, async {
            loop {
                scenarios::pause().await;
            }
        });
        let told = cancel_region(lab, root, &CancelReason::user("the job is stopped"));
        assert_eq!(told, 4);
        root
    };
    let config = ForlLabConfig::new(7).with_max_steps(500);
    let stuck = run_lab_scenario(config, |lab| {
        ignored(lab);
    });
    assert!(!stuck.quiescent && stuck.open_regions > 0, "{stuck:?}");

    // Planted: a supervisor calls that region closed all the same. The task-leak oracle finds the child.
    let orphan = run_lab_scenario(config, |lab| {
        let root = ignored(lab);
        for _ in 0..200 {
            lab.step_for_test();
        }
        lab.state
            .region(root)
            .expect("region")
            .set_state(RegionState::Closed);
    });
    let found = &orphan.oracle_failures;
    assert!(found.iter().any(|name| name == "task_leak"), "{orphan:?}");

    // Planted: a task ends and leaves an obligation open. The obligation-leak oracle finds it.
    let owed = run_lab_scenario(ForlLabConfig::new(7), |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        scenarios::spawn(lab, root, async {
            let cx = Cx::current().unwrap();
            let promise = cx
                .try_register_obligation_checked(ObligationKind::Transaction, cx.task_id())
                .unwrap()
                .unwrap();
            scenarios::pause().await;
            drop(promise);
        });
    });
    let found = &owed.oracle_failures;
    assert!(
        found.iter().any(|name| name == "obligation_leak"),
        "{owed:?}"
    );
}

/// The children of `scenarios::drain` all wake themselves. This one is parked when the cancellation comes.
#[test]
fn a_parked_child_is_drained_too() {
    let ended = scenarios::Shared::default();
    let flag = Arc::clone(&ended);
    let report = run_lab_scenario(ForlLabConfig::new(3), |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        scenarios::spawn(lab, root, async move {
            park(Cx::current().unwrap()).await;
            *flag.lock().unwrap() = true;
        });
        lab.run_until_idle();
        let told = cancel_region(lab, root, &CancelReason::user("the job is stopped"));
        assert_eq!(told, 1);
    });
    assert!(report.is_clean() && report.open_regions == 0, "{report:?}");
    assert!(*ended.lock().unwrap());
}

const ALL_KINDS: [CancelKind; 11] = [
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

/// A real cancellation of each kind reaches a meter and a wait for a reply. Both keep the kind, so §58.6 gives its own outcome.
#[test]
fn every_kind_of_cancellation_keeps_its_name() {
    for kind in ALL_KINDS {
        let seen = scenarios::Shared::default();
        let out = Arc::clone(&seen);
        let report = run_lab_scenario(ForlLabConfig::new(5), |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            scenarios::spawn(lab, root, async move {
                let cx = Cx::current().unwrap();
                park(cx.clone()).await;
                let mut ledger = BudgetLedger::new(Some(default_budget()), 1).unwrap();
                let mut meter = CxMeter::begin(&mut ledger, &cx).unwrap();
                assert!(meter.charge(WorkUnits(1)).is_err());
                let error = meter.finish(1).unwrap_err();
                let reply = await_reply_bounded::<_, u64, _>(&cx, default_budget(), 5, |_| {
                    ReplyPoll::Pending
                });
                *out.lock().unwrap() = Some((error, reply));
            });
            lab.run_until_idle();
            cancel_region(lab, root, &CancelReason::new(kind));
        });
        assert!(report.is_clean(), "{kind:?}: {report:?}");
        let (error, reply) = seen.lock().unwrap().take().unwrap();
        assert_eq!(error.cancel_kind(), Some(kind), "{error:?}");
        let quota = [CancelKind::PollQuota, CancelKind::CostBudget].contains(&kind);
        assert_eq!(error.refusal().is_some(), quota, "{error:?}");
        let outcome = map_cancel_kind(kind, false, false, default_budget(), None).unwrap();
        assert_eq!(reply, ReplyOutcome::Resolved(outcome), "{kind:?}");
    }
}

/// Work under an obligation settles it either way, and the trace of the lab says how. After a cancellation none is opened, and
/// the work does not run.
#[test]
fn an_obligation_is_settled_either_way() {
    let mut ends = Vec::new();
    let seen = scenarios::Shared::default();
    let out = Arc::clone(&seen);
    let report = run_lab_scenario(ForlLabConfig::new(9), |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        scenarios::spawn(lab, root, async move {
            let cx = Cx::current().unwrap();
            let work = |result: Result<u32, &'static str>| {
                under_obligation(&cx, ObligationKind::Transaction, async move {
                    scenarios::pause().await;
                    result
                })
            };
            let mut results = vec![work(Ok(1)).await, work(Err("the disk is full")).await];
            park(cx.clone()).await;
            results.push(work(Ok(2)).await);
            *out.lock().unwrap() = results;
        });
        lab.run_until_idle();
        cancel_region(lab, root, &CancelReason::new(CancelKind::Shutdown));
        lab.run_until_quiescent();
        let events = lab.trace().snapshot();
        let names = events.iter().map(|event| event.kind.stable_name());
        ends = names
            .filter(|name| name.starts_with("obligation_") && !name.ends_with("reserve"))
            .collect();
    });
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(ends, ["obligation_commit", "obligation_abort"]);
    assert_eq!(
        *seen.lock().unwrap(),
        [
            Ok(1),
            Err(ObligationError::Work("the disk is full")),
            Err(ObligationError::Stopped(CancelKind::Shutdown)),
        ]
    );
}

/// An obligation of a real job is settled too: when the work ends, when it panics, and when nobody waits for it any more. The
/// runtime takes one that is left open for a leak and panics with words of its own.
#[test]
fn a_job_leaves_no_obligation_open() {
    #[derive(Clone, Copy, Debug)]
    enum End {
        Done,
        Failed,
        Panicked,
        GivenUp,
    }
    let runtime = ForlRuntime::production().unwrap();
    for end in [End::Done, End::Failed, End::Panicked, End::GivenUp] {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            runtime.block_on_job(
                Some(default_budget()),
                StoreRegion,
                move |cx, _| async move {
                    let work = async {
                        scenarios::pause().await;
                        match end {
                            End::Done => Ok(7),
                            End::Failed => Err("the disk is full"),
                            End::Panicked => panic!("planted"),
                            End::GivenUp => pending().await,
                        }
                    };
                    let mut work =
                        std::pin::pin!(under_obligation(&cx, ObligationKind::Transaction, work));
                    let mut turns = 0;
                    poll_fn(|turn| {
                        turns += 1;
                        match work.as_mut().poll(turn) {
                            Poll::Ready(done) => Poll::Ready(Some(done)),
                            Poll::Pending if turns == 3 => Poll::Ready(None),
                            Poll::Pending => {
                                turn.waker().wake_by_ref();
                                Poll::Pending
                            }
                        }
                    })
                    .await
                },
            )
        }));
        match (end, result) {
            (End::Done, Ok(job)) => assert_eq!(job.unwrap(), Some(Ok(7))),
            (End::Failed, Ok(job)) => {
                let failed = ObligationError::Work("the disk is full");
                assert_eq!(job.unwrap(), Some(Err(failed)));
            }
            (End::GivenUp, Ok(job)) => assert_eq!(job.unwrap(), None),
            (End::Panicked, Err(panic)) => {
                let said = panic.downcast_ref::<String>().expect("a message");
                assert!(said.contains("planted"), "{said}");
            }
            (end, result) => panic!("{end:?}: {result:?}"),
        }
        assert!(runtime.is_quiescent(), "{end:?}");
    }
}

#[test]
fn cancel_kind_mapping() {
    let budget = default_budget();
    let cp = Some(Digest32::of("forl.test.checkpoint.v1", b"cp-1"));
    // Every cancel during a commit yields Indeterminate with 905 (exit 9).
    for kind in ALL_KINDS {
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
    let rt = ForlRuntime::lab_profile(2).expect("lab runtime");
    let (buf, error) = stopped(&rt, default_budget(), |cx, _| async move {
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
        buf
    });
    assert_eq!(buf.entries().len(), 1);
    assert!(buf.verify_all());
    assert_eq!(error.cancel_kind(), Some(CancelKind::User));
}

/// A cancellation lands at every step of an append, in 200 schedules: before it, between its parts, and after it. The log then
/// holds the whole record with its digest, or nothing of it.
#[test]
fn a_cancel_during_an_append_leaves_all_or_nothing() {
    let (mut whole, mut absent) = (0, 0);
    for seed in 0..200u64 {
        for steps in 0..40 {
            let mut log = TwoPhaseCommitBuffer::new();
            let report = run_lab_scenario(ForlLabConfig::new(seed), |lab| {
                log = scenarios::commit(lab, steps);
            });
            assert!(report.is_clean(), "seed {seed}, step {steps}: {report:?}");
            assert_eq!(report.open_regions, 0, "seed {seed}, step {steps}");
            match log.entries() {
                [] => absent += 1,
                [entry] => {
                    assert_eq!(entry.bytes, scenarios::RECORD);
                    whole += 1;
                }
                more => panic!("one append left {} records", more.len()),
            }
        }
    }
    assert!(whole > 0 && absent > 0, "{whole} whole, {absent} absent");

    // Planted: a writer that puts each part into the log at once leaves a part of the record behind.
    let mut torn = 0;
    for steps in 0..40 {
        let log = scenarios::Shared::<Vec<u8>>::default();
        let written = Arc::clone(&log);
        run_lab_scenario(ForlLabConfig::new(3), |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            scenarios::spawn(lab, root, async move {
                let cx = Cx::current().unwrap();
                for part in scenarios::RECORD.chunks(8) {
                    if cx.checkpoint().is_err() {
                        return;
                    }
                    written.lock().unwrap().extend_from_slice(part);
                    scenarios::pause().await;
                }
            });
            for _ in 0..steps {
                lab.step_for_test();
            }
            cancel_region(lab, root, &CancelReason::user("the job is stopped"));
        });
        let bytes = log.lock().unwrap().len();
        torn += usize::from(bytes != 0 && bytes != scenarios::RECORD.len());
    }
    assert!(torn > 0, "the planted writer was never cut off");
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

    // 4. A path without axes is a key of its own, and no part of a path can pass for a part of its neighbour.
    let id = |block: &str, axes: &[(&str, i64)], purpose: &str| {
        let axes = axes.iter().map(|&(axis, at)| (axis.into(), at)).collect();
        tree.stream(&SeedKeyPath::new(design.clone(), block, axes, purpose))
            .stream_id()
    };
    let near: BTreeSet<Digest32> = [
        id("ab", &[], "c"),
        id("a", &[], "bc"),
        id("ab", &[("", 0)], "c"),
        id("ab", &[("axis", 0)], "c"),
        id("ab", &[("axis", 1)], "c"),
        id("ab", &[("axis", 0), ("axis", 0)], "c"),
    ]
    .into();
    assert_eq!(near.len(), 6);
    assert_eq!(id("ab", &[], "c"), id("ab", &[], "c"));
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

    // The vault draws, and from the system in production. That no other region can is a test of `enter`'s documentation, because
    // it does not compile.
    let rt = ForlRuntime::production().expect("build runtime");
    let source = rt.block_on_job(
        Some(default_budget()),
        ScenarioVaultRegion,
        |cx, _| async move { cx.entropy().source_id() },
    );
    assert_eq!(source.unwrap(), "os");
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
        RuntimeProfile::Lab { entropy_seed: 2 },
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
        let rt = ForlRuntime::lab_profile(entropy_seed).expect("lab runtime");
        let drawn = rt.block_on_job(
            Some(default_budget()),
            ScenarioVaultRegion,
            |cx, _| async move {
                let mut out = [0u8; 32];
                cx.random_bytes(&mut out);
                out
            },
        );
        drawn.unwrap()
    };

    let a1 = draw_with_seed(12345);
    let a2 = draw_with_seed(12345);
    let b1 = draw_with_seed(54321);
    assert_eq!(
        a1, a2,
        "identical entropy_seed must produce identical draws"
    );
    assert_ne!(a1, b1, "distinct entropy seeds must differ");
}

/// The lab itself draws from the seed of its configuration, on the same schedule.
#[test]
fn the_lab_draws_from_its_entropy_seed() {
    let draw = |entropy_seed: u64| {
        let drawn = scenarios::Shared::default();
        let out = Arc::clone(&drawn);
        let config = ForlLabConfig::new(1).with_entropy_seed(entropy_seed);
        let report = run_lab_scenario(config, |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            scenarios::spawn(lab, root, async move {
                let vault = enter(ScenarioVaultRegion, &Cx::current().unwrap());
                let mut bytes = [0u8; 32];
                vault.random_bytes(&mut bytes);
                *out.lock().unwrap() = bytes;
            });
        });
        assert!(report.is_clean(), "{report:?}");
        let bytes = *drawn.lock().unwrap();
        assert_ne!(bytes, [0; 32]);
        bytes
    };
    assert_eq!(draw(7), draw(7));
    assert_ne!(draw(7), draw(8));
}

/// While a world is stepped, the system's entropy is out of bounds and a seeded source is not. The mode holds for the whole process
/// and would trip the tests beside this one, so the test starts itself again in a process of its own.
#[test]
fn strict_entropy_forbids_the_entropy_of_the_system() {
    const ALONE: &str = "FORL_BD_033_ALONE";
    if std::env::var_os(ALONE).is_none() {
        let alone = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "strict_entropy_forbids_the_entropy_of_the_system",
            ])
            .env(ALONE, "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&alone.stdout);
        assert!(
            alone.status.success() && said.contains("1 passed"),
            "{said}"
        );
        return;
    }
    let draw = || std::panic::catch_unwind(|| OsEntropy.next_u64()).is_ok();
    assert!(draw() && !strict_entropy_enabled());
    let outer = enter_world_step_strict_entropy();
    let inner = enter_world_step_strict_entropy();
    assert!(strict_entropy_enabled() && !draw());
    assert_eq!(DetEntropy::new(7).next_u64(), DetEntropy::new(7).next_u64());
    drop(outer);
    assert!(!draw(), "the inner scope is still open");
    drop(inner);
    assert!(draw() && !strict_entropy_enabled());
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
        failures: vec![],
        top_unexplored_fixed: vec![],
        adr_override: None,
    };

    // Planted decline without ADR fails, naming both counts.
    let mut dropped = prior.clone();
    dropped.fixed_unique_classes = 7;
    let err = check_coverage_ratchet(Some(&prior), &dropped).unwrap_err();
    assert_eq!(
        err,
        CoverageRatchetError::FixedCoverageDeclined {
            scenario: live.scenario.clone(),
            prior: 10,
            current: 7,
        }
    );

    // One class fewer is a decline as well, and without a prior receipt there is nothing to decline from.
    let mut by_one = prior.clone();
    by_one.fixed_unique_classes = 9;
    assert!(check_coverage_ratchet(Some(&prior), &by_one).is_err());
    assert_eq!(
        check_coverage_ratchet(None, &by_one).unwrap(),
        RatchetVerdict::NewBaseline
    );

    // Words that name no ADR excuse nothing.
    for words in ["", "yes", "ADR-", "ADR-42", "ADR-04x", "see ADR-042"] {
        by_one.adr_override = Some(words.into());
        assert!(
            check_coverage_ratchet(Some(&prior), &by_one).is_err(),
            "{words:?}"
        );
    }

    // Same decline WITH an ADR passes.
    let mut with_adr = dropped.clone();
    with_adr.adr_override = Some("ADR-042".into());
    assert_eq!(
        check_coverage_ratchet(Some(&prior), &with_adr).unwrap(),
        RatchetVerdict::AcceptedDeclineWithAdr {
            adr: "ADR-042".into()
        }
    );

    // Different explorer config digest starts a new baseline.
    let mut new_cfg = dropped.clone();
    new_cfg.explorer_config_digest = Digest32::of("forl.test.cfg.v1", b"other-config");
    assert_eq!(
        check_coverage_ratchet(Some(&prior), &new_cfg).unwrap(),
        RatchetVerdict::NewBaseline
    );

    // Lower rotating-lane count alone never fails.
    let mut rot_drop = prior.clone();
    rot_drop.rotating_unique_classes = 1;
    assert_eq!(
        check_coverage_ratchet(Some(&prior), &rot_drop).unwrap(),
        RatchetVerdict::Maintained
    );
}

/// The fixed lane runs every pinned seed and every seed that ever failed, also where DPOR alone would stop after one run, and
/// the receipt names each seed that broke an invariant.
#[test]
fn the_sweep_runs_every_seed_and_names_the_failing_one() {
    let config = DporCampaignConfig {
        scenario: "every_seed".into(),
        fixed_seed_count: 50,
        failed_seeds: vec![7, 4_242, 4_242],
        rotating_seed_count: 10,
        commit_digest: Digest32::of("forl.test.commit.v1", b"commit-a"),
        worker_count: 2,
        max_steps: 2_000,
    };
    let seeds = std::cell::RefCell::new(BTreeSet::new());
    let honest = run_dpor_campaign(&config, |lab| {
        let seed = lab.config().seed;
        seeds.borrow_mut().insert(seed);
        scenarios::commit(lab, seed % 23);
    });
    assert_eq!((honest.oracle_violations, honest.failures.len()), (0, 0));
    let base = config.rotating_base_seed();
    // Another commit has another window, and none of them meets the pinned seeds.
    let other = DporCampaignConfig {
        commit_digest: Digest32::of("forl.test.commit.v1", b"commit-b"),
        ..config.clone()
    };
    assert!(base.abs_diff(other.rotating_base_seed()) >= 10 && base >= 50);
    for seed in (0..50).chain([4_242]).chain(base..base + 10) {
        assert!(seeds.borrow().contains(&seed), "seed {seed} did not run");
    }
    assert!(honest.fixed_runs >= 51 && honest.rotating_runs >= 10);
    assert!(honest.fixed_unique_classes > 1);

    // Planted: a promise that is dropped on two pinned seeds and on the seed that failed before.
    let broken = run_dpor_campaign(&config, |lab| {
        let seed = lab.config().seed;
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        scenarios::spawn(lab, root, async move {
            let cx = Cx::current().unwrap();
            let promise = cx
                .try_register_obligation_checked(ObligationKind::Transaction, cx.task_id())
                .unwrap()
                .unwrap();
            if [31, 32, 4_242].contains(&seed) {
                drop(promise);
            } else {
                promise.commit();
            }
        });
        lab.run_until_quiescent();
    });
    for seed in [31, 32, 4_242] {
        let name = format!("seed {seed}: ");
        assert!(
            broken.failures.iter().any(|line| line.starts_with(&name)),
            "{:?}",
            broken.failures
        );
    }
    assert_eq!(broken.oracle_violations, broken.failures.len());
    assert!(check_coverage_ratchet(Some(&honest), &broken).is_err());

    // Planted: a task that waits for ever on one pinned seed. Nothing panics here.
    let broken = run_dpor_campaign(&config, |lab| {
        let seed = lab.config().seed;
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        scenarios::spawn(lab, root, async move {
            if seed == 31 {
                std::future::pending::<()>().await;
            }
        });
    });
    let named = |line: &String| line.starts_with("seed 31: ") && !line.contains("panicked");
    assert!(
        !broken.failures.is_empty() && broken.failures.iter().all(named),
        "{:?}",
        broken.failures
    );

    // Planted: on one pinned seed a supervisor calls a region closed while its child still works. The oracles find it.
    let broken = run_dpor_campaign(&config, |lab| {
        let seed = lab.config().seed;
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        scenarios::spawn(lab, root, async move {
            if seed == 31 {
                loop {
                    scenarios::pause().await;
                }
            }
        });
        if seed == 31 {
            for _ in 0..10 {
                lab.step_for_test();
            }
            let region = lab.state.region(root).expect("region");
            region.set_state(RegionState::Closed);
        }
    });
    assert!(
        broken.failures.contains(&"seed 31: task_leak".into()),
        "{:?}",
        broken.failures
    );
    assert!(broken.failures.iter().all(named), "{:?}", broken.failures);

    // Planted: a scenario that panics itself, outside of any task. The seeds after it still run.
    let broken = run_dpor_campaign(&config, |lab| {
        assert!(![31, 49].contains(&lab.config().seed), "planted");
    });
    assert_eq!(
        broken.failures,
        [
            "seed 31: the run panicked: planted",
            "seed 49: the run panicked: planted"
        ]
    );
    assert_eq!(broken.oracle_violations, 2);

    // Planted: a task that panics on one pinned seed. The lab catches the panic, and the sweep still has to name the seed.
    let panics = |lab: &mut LabRuntime| {
        let seed = lab.config().seed;
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        scenarios::spawn(lab, root, async move {
            scenarios::pause().await;
            assert_ne!(seed, 31, "planted");
        });
    };
    let broken = run_dpor_campaign(&config, panics);
    assert_eq!(broken.failures, ["seed 31: 1 panicked"]);
    assert!(check_coverage_ratchet(Some(&honest), &broken).is_err());
    let alone = |seed| run_lab_scenario(ForlLabConfig::new(seed), panics);
    assert!(alone(30).is_clean());
    assert_eq!((alone(31).panicked_tasks, alone(31).is_clean()), (1, false));

    // Without a whole recording nobody can say whether a task panicked, so such a run does not count as a good one. The first
    // scenario takes the recording away, the second only its first part.
    let takes_all = |lab: &mut LabRuntime| {
        panics(lab);
        lab.run_until_quiescent();
        assert!(lab.finish_replay_recording().is_some());
    };
    let takes_a_part = |lab: &mut LabRuntime| {
        panics(lab);
        lab.run_until_quiescent();
        assert!(lab.take_replay_recording().is_some());
    };
    for report in [
        run_lab_scenario(ForlLabConfig::new(31), takes_all),
        run_lab_scenario(ForlLabConfig::new(31), takes_a_part),
    ] {
        assert!(!report.is_clean());
        assert_eq!(
            report.invariant_violations,
            ["the recording of this run is not whole"]
        );
    }
    let blind = run_dpor_campaign(&config, takes_a_part);
    assert!(
        blind
            .failures
            .contains(&"seed 31: the recording of this run is not whole".into())
    );
}

/// INV-RT-04: what the lab writes down does not depend on when it ran. A sweep that finds nothing and one that finds something
/// are run twice, at different times, and give the same bytes. No field is named after a time or a fingerprint of a trace.
#[test]
fn no_wall_time_in_records() {
    let config = DporCampaignConfig {
        scenario: "at_another_time".into(),
        fixed_seed_count: 20,
        failed_seeds: vec![4_242],
        rotating_seed_count: 5,
        commit_digest: Digest32::of("forl.test.commit.v1", b"commit-a"),
        worker_count: 2,
        max_steps: 2_000,
    };
    for broken in [false, true] {
        let run = || {
            let sweep = run_dpor_campaign(&config, |lab| {
                let seed = lab.config().seed;
                scenarios::commit(lab, seed % 23);
                let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
                scenarios::spawn(lab, root, async move {
                    if broken && seed == 11 {
                        pending::<()>().await;
                    }
                });
            });
            let alone = run_lab_scenario(ForlLabConfig::new(11), |lab| {
                scenarios::drain(lab, 7);
            });
            (sweep.to_json(), format!("{alone:?}"))
        };
        let first = run();
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(run(), first);
        let (sweep, alone) = first;
        assert_eq!(sweep.contains("seed 11: "), broken, "{sweep}");
        for name in ["time", "nanos", "elapsed", "_ns", "utc", "fingerprint"] {
            let field = |text: &str| {
                text.split([',', '{', ' '])
                    .filter_map(|part| part.split_once(':'))
                    .any(|(field, _)| field.contains(name))
            };
            assert!(!field(&sweep) && !field(&alone), "{name}: {sweep} {alone}");
        }
    }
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
        failures: vec![],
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
