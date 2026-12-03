//! BD-042 (`INV-RT-03`) lab tests for `forl-runtime`:
//! a Cx-free K-layer kernel called from an E caller via `asupersync::Cx::scoped_cpu` and
//! `CpuCxMeter` cancels deterministically at charge-count boundaries under `LabRuntime`,
//! maps `Stop::Cancelled` / `Stop::Budget` to its typed refusal, discards partial state,
//! leaves zero orphan tasks, and reaches full quiescence across pinned seeds.

use forl_runtime::{
    AsupersyncBudget, BudgetLedger, Cx, ForlLabConfig, JobBudget, JobBudgetDecl, RetryPolicy,
    ScopedCpuError, ScopedKernelOutcome, ScratchQuota, run_kernel_in_scoped_cpu, run_lab_scenario,
};
use forl_types::{Stop, WorkMeter, WorkUnits};
use std::sync::{Arc, Mutex};

/// Typed refusal returned by the fixture Cx-free K kernel.
/// Notice the kernel signature NEVER names `Cx`, `CpuCx`, or `asupersync`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum KernelRefusal {
    Cancelled { stopped_at_step: u64 },
    BudgetExhausted { stopped_at_step: u64 },
}

type KernelRunResult = (ScopedKernelOutcome<Vec<u64>, KernelRefusal>, u64, u32);
type BudgetRunResult = (
    ScopedKernelOutcome<Vec<u64>, KernelRefusal>,
    u64,
    Option<u16>,
);

/// Pure, Cx-free fixture K-layer kernel: takes ONLY `&mut dyn WorkMeter`.
///
/// Accumulates staged partial state in a local buffer and returns `Ok(total)` ONLY if every
/// step succeeds; on any `Stop` it drops the staged buffer and returns its typed refusal
/// (never "best so far"; §58.3, B3 §5.2).
fn fixture_k_kernel(
    meter: &mut dyn WorkMeter,
    total_steps: u64,
    mut on_after_charge: impl FnMut(u64),
) -> Result<Vec<u64>, KernelRefusal> {
    let mut staged = Vec::with_capacity(total_steps as usize);
    for step in 1..=total_steps {
        match meter.charge(WorkUnits(1)) {
            Ok(()) => {
                staged.push(step * 10);
                on_after_charge(step);
            }
            Err(Stop::Cancelled) => {
                drop(staged);
                return Err(KernelRefusal::Cancelled {
                    stopped_at_step: step,
                });
            }
            Err(Stop::Budget) => {
                drop(staged);
                return Err(KernelRefusal::BudgetExhausted {
                    stopped_at_step: step,
                });
            }
        }
    }
    Ok(staged)
}

fn budget_with_work(work_limit: u64) -> JobBudget {
    JobBudget::new(JobBudgetDecl {
        cores: 2,
        mem_bytes: 32 * 1024 * 1024,
        wall_ns: 5_000_000_000,
        work: WorkUnits(work_limit),
        poll_quota: 500,
        priority: 128,
        retries: RetryPolicy::new(2).unwrap(),
        scratch: ScratchQuota::new(1024 * 1024, 1024 * 1024),
    })
    .unwrap()
}

#[test]
fn k_kernel_via_scoped_cpu_cancels_at_step_boundary() {
    // Next-charge test: poll_every = 1; inject cancel right after charge 3 -> stops at charge 4.
    let mut observed_stops = Vec::new();
    for seed in 0..16u64 {
        let result_box: Arc<Mutex<Option<KernelRunResult>>> = Arc::new(Mutex::new(None));
        let capture = Arc::clone(&result_box);

        let report = run_lab_scenario(ForlLabConfig::new(seed), move |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            let (task, _) = lab
                .state
                .create_task(root, AsupersyncBudget::INFINITE, async move {
                    let cx = Cx::current().expect("lab task Cx");
                    let cancel_cx = cx.clone();
                    let mut ledger = BudgetLedger::new(Some(budget_with_work(100)), 1).unwrap();
                    let outcome = run_kernel_in_scoped_cpu(&cx, &mut ledger, 1, move |meter| {
                        fixture_k_kernel(meter, 20, move |completed_step| {
                            if completed_step == 3 {
                                cancel_cx.set_cancel_requested(true);
                            }
                        })
                    });
                    *capture.lock().unwrap() =
                        Some((outcome, ledger.work_spent().0, ledger.polls_used()));
                })
                .expect("spawn E caller task");
            lab.scheduler.lock().schedule(task, 0);
        });

        assert!(
            report.is_clean(),
            "seed {seed} must reach quiescence with zero oracle violations: oracle={:?}, inv={:?}",
            report.oracle_failures,
            report.invariant_violations
        );
        let (outcome, spent, polls) = result_box.lock().unwrap().take().expect("kernel ran");
        match outcome {
            ScopedKernelOutcome::KernelErr(KernelRefusal::Cancelled { stopped_at_step }) => {
                assert_eq!(stopped_at_step, 4);
                assert_eq!(spent, 3);
                assert_eq!(polls, 4);
                observed_stops.push((stopped_at_step, spent, polls));
            }
            other => panic!("expected KernelErr(Cancelled at step 4), got {other:?}"),
        }
    }
    assert!(observed_stops.iter().all(|x| *x == (4, 3, 4)));
}

#[test]
fn cadence_poll_every_4_cancels_at_charge_4_x2_57() {
    // X2 finding 57 (§58.3): poll_every = 4; cancel injected immediately after charge 1.
    // Charges 2 and 3 MUST NOT poll checkpoint; charge 4 hits the scheduled checkpoint
    // and stops with Stop::Cancelled (work_spent = 3, polls_used = 1).
    let result_box: Arc<Mutex<Option<KernelRunResult>>> = Arc::new(Mutex::new(None));
    let capture = Arc::clone(&result_box);

    let report = run_lab_scenario(ForlLabConfig::new(42), move |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async move {
                let cx = Cx::current().expect("lab task Cx");
                let cancel_cx = cx.clone();
                let mut ledger = BudgetLedger::new(Some(budget_with_work(100)), 4).unwrap();
                let outcome = run_kernel_in_scoped_cpu(&cx, &mut ledger, 1, move |meter| {
                    fixture_k_kernel(meter, 20, move |completed_step| {
                        if completed_step == 1 {
                            cancel_cx.set_cancel_requested(true);
                        }
                    })
                });
                *capture.lock().unwrap() =
                    Some((outcome, ledger.work_spent().0, ledger.polls_used()));
            })
            .expect("spawn cadence task");
        lab.scheduler.lock().schedule(task, 0);
    });

    assert!(
        report.is_clean(),
        "cadence test must be lab-clean: {report:?}"
    );
    let (outcome, spent, polls) = result_box.lock().unwrap().take().expect("kernel ran");
    match outcome {
        ScopedKernelOutcome::KernelErr(KernelRefusal::Cancelled { stopped_at_step }) => {
            assert_eq!(
                stopped_at_step, 4,
                "must stop at scheduled checkpoint charge 4"
            );
            assert_eq!(
                spent, 3,
                "charges 1, 2, 3 completed before checkpoint 4 refused"
            );
            assert_eq!(polls, 1, "charges 2 and 3 must not poll checkpoint");
        }
        other => panic!("expected KernelErr(Cancelled at step 4), got {other:?}"),
    }
}

#[test]
fn cancel_at_entry_refuses_before_kernel_runs_and_never_leaks_partial_state() {
    let executed = Arc::new(Mutex::new(false));
    let exec_flag = Arc::clone(&executed);
    let outcome_box = Arc::new(Mutex::new(None));
    let capture = Arc::clone(&outcome_box);

    let report = run_lab_scenario(ForlLabConfig::new(9), move |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async move {
                let cx = Cx::current().expect("lab task Cx");
                cx.set_cancel_requested(true);
                let mut ledger = BudgetLedger::new(Some(budget_with_work(100)), 1).unwrap();
                let outcome = run_kernel_in_scoped_cpu(&cx, &mut ledger, 1, move |meter| {
                    *exec_flag.lock().unwrap() = true;
                    fixture_k_kernel(meter, 5, |_| {})
                });
                *capture.lock().unwrap() = Some(outcome);
            })
            .expect("spawn entry-cancel task");
        lab.scheduler.lock().schedule(task, 0);
    });

    assert!(report.is_clean());
    assert!(
        !*executed.lock().unwrap(),
        "kernel must not run when Cx is already cancelled at scoped_cpu entry"
    );
    assert!(matches!(
        outcome_box.lock().unwrap().take(),
        Some(ScopedKernelOutcome::Runtime(ScopedCpuError::Cancelled(_)))
    ));
}

#[test]
fn budget_exhaustion_stops_at_charge_boundary_with_903() {
    let outcome_box: Arc<Mutex<Option<BudgetRunResult>>> = Arc::new(Mutex::new(None));
    let capture = Arc::clone(&outcome_box);

    let report = run_lab_scenario(ForlLabConfig::new(13), move |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async move {
                let cx = Cx::current().expect("lab task Cx");
                let mut ledger = BudgetLedger::new(Some(budget_with_work(5)), 2).unwrap();
                let outcome = run_kernel_in_scoped_cpu(&cx, &mut ledger, 1, |meter| {
                    fixture_k_kernel(meter, 20, |_| {})
                });
                let refusal_code = ledger
                    .terminal_error()
                    .and_then(|e| e.refusal())
                    .map(|r| r.code().value());
                *capture.lock().unwrap() = Some((outcome, ledger.work_spent().0, refusal_code));
            })
            .expect("spawn budget task");
        lab.scheduler.lock().schedule(task, 0);
    });

    assert!(report.is_clean());
    let (outcome, spent, code) = outcome_box.lock().unwrap().take().expect("kernel ran");
    match outcome {
        ScopedKernelOutcome::KernelErr(KernelRefusal::BudgetExhausted { stopped_at_step }) => {
            assert_eq!(stopped_at_step, 6);
            assert_eq!(spent, 5);
            assert_eq!(
                code,
                Some(903),
                "E-layer ledger must record registered 903 refusal"
            );
        }
        other => panic!("expected BudgetExhausted at step 6, got {other:?}"),
    }
}

#[test]
fn honest_kernel_completes_cleanly_and_meter_polls_independent_of_wall_time() {
    // 1. Honest control: uncanceled kernel completes with full deterministic result.
    let done_box = Arc::new(Mutex::new(None));
    let capture = Arc::clone(&done_box);
    let report = run_lab_scenario(ForlLabConfig::new(1), move |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async move {
                let cx = Cx::current().expect("lab task Cx");
                let mut ledger = BudgetLedger::new(Some(budget_with_work(50)), 4).unwrap();
                let outcome = run_kernel_in_scoped_cpu(&cx, &mut ledger, 1, |meter| {
                    fixture_k_kernel(meter, 5, |_| {})
                });
                *capture.lock().unwrap() = Some((outcome, ledger.work_spent().0));
            })
            .expect("spawn honest task");
        lab.scheduler.lock().schedule(task, 0);
    });
    assert!(report.is_clean());
    let (outcome, spent) = done_box.lock().unwrap().take().unwrap();
    match outcome {
        ScopedKernelOutcome::Ok(vals) => {
            assert_eq!(vals, vec![10, 20, 30, 40, 50]);
            assert_eq!(spent, 5);
        }
        other => panic!("expected Ok([10..50]), got {other:?}"),
    }

    // 2. Stopping step reproduces identically across 32 pinned seeds and varying synthetic work
    //    schedules (charge-count polling only, zero wall-time dependence).
    let mut baseline: Option<(u64, u64, u32)> = None;
    for seed in 0..32u64 {
        let res_box = Arc::new(Mutex::new(None));
        let cap = Arc::clone(&res_box);
        let r = run_lab_scenario(ForlLabConfig::new(seed), move |lab| {
            let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
            let (task, _) = lab
                .state
                .create_task(root, AsupersyncBudget::INFINITE, async move {
                    let cx = Cx::current().expect("lab task Cx");
                    let cancel_cx = cx.clone();
                    let mut ledger = BudgetLedger::new(Some(budget_with_work(100)), 4).unwrap();
                    let outcome = run_kernel_in_scoped_cpu(&cx, &mut ledger, 1, move |meter| {
                        fixture_k_kernel(meter, 24, move |step| {
                            if step == 5 {
                                cancel_cx.set_cancel_requested(true);
                            }
                        })
                    });
                    let step = match outcome {
                        ScopedKernelOutcome::KernelErr(KernelRefusal::Cancelled {
                            stopped_at_step,
                        }) => stopped_at_step,
                        other => panic!("unexpected outcome on seed {seed}: {other:?}"),
                    };
                    *cap.lock().unwrap() = Some((step, ledger.work_spent().0, ledger.polls_used()));
                })
                .expect("spawn task");
            lab.scheduler.lock().schedule(task, 0);
        });
        assert!(r.is_clean());
        let tup = res_box.lock().unwrap().take().unwrap();
        // Cancel after step 5 with poll_every = 4 -> polls at 4 (not cancelled) and 8 (cancelled!).
        assert_eq!(tup, (8, 7, 2));
        if let Some(prev) = baseline {
            assert_eq!(tup, prev);
        } else {
            baseline = Some(tup);
        }
    }
}

#[test]
fn scoped_cpu_contains_child_panic_enforces_worker_cap_and_surfaces_finish_errors() {
    // 1. Child panic is contained as ScopedCpuError::ChildPanicked, leaving LabRuntime quiescent
    //    and marking the BudgetLedger attempt abandoned via CpuCxMeter::Drop.
    let panic_outcome = Arc::new(Mutex::new(None));
    let capture = Arc::clone(&panic_outcome);
    let report = run_lab_scenario(ForlLabConfig::new(77), move |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async move {
                let cx = Cx::current().expect("lab task Cx");
                let mut ledger = BudgetLedger::new(Some(budget_with_work(20)), 1).unwrap();
                let out: ScopedKernelOutcome<u64, KernelRefusal> =
                    run_kernel_in_scoped_cpu(&cx, &mut ledger, 1, |meter| {
                        meter.charge(WorkUnits(1)).unwrap();
                        panic!("planted kernel panic");
                    });
                *capture.lock().unwrap() = Some((out, ledger.terminal_error().is_some()));
            })
            .expect("spawn panic task");
        lab.scheduler.lock().schedule(task, 0);
    });
    assert!(
        report.is_clean(),
        "contained panic must leave lab quiescent"
    );
    let (out, has_term) = panic_outcome.lock().unwrap().take().unwrap();
    assert!(matches!(
        out,
        ScopedKernelOutcome::Runtime(ScopedCpuError::ChildPanicked { .. })
    ));
    assert!(has_term, "Drop on CpuCxMeter must abandon ledger on panic");

    // 2. worker_cap = 0 refuses WorkerCapExceeded without running the kernel.
    let cap_outcome = Arc::new(Mutex::new(None));
    let cap_capture = Arc::clone(&cap_outcome);
    let report2 = run_lab_scenario(ForlLabConfig::new(78), move |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async move {
                let cx = Cx::current().expect("lab task Cx");
                let mut ledger = BudgetLedger::new(Some(budget_with_work(20)), 1).unwrap();
                let out: ScopedKernelOutcome<u64, KernelRefusal> =
                    run_kernel_in_scoped_cpu(&cx, &mut ledger, 0, |_| Ok(99));
                *cap_capture.lock().unwrap() = Some(out);
            })
            .expect("spawn cap task");
        lab.scheduler.lock().schedule(task, 0);
    });
    assert!(report2.is_clean());
    assert!(matches!(
        cap_outcome.lock().unwrap().take(),
        Some(ScopedKernelOutcome::Runtime(
            ScopedCpuError::WorkerCapExceeded { cap: 0 }
        ))
    ));

    // 3. If the kernel ignores Stop::Budget and tries to return Ok(val), meter.finish() failure
    //    surfaces ScopedKernelOutcome::Budget(...) and NEVER leaks Ok(val).
    let mask_outcome = Arc::new(Mutex::new(None));
    let mask_capture = Arc::clone(&mask_outcome);
    let report3 = run_lab_scenario(ForlLabConfig::new(79), move |lab| {
        let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
        let (task, _) = lab
            .state
            .create_task(root, AsupersyncBudget::INFINITE, async move {
                let cx = Cx::current().expect("lab task Cx");
                let mut ledger = BudgetLedger::new(Some(budget_with_work(1)), 1).unwrap();
                let out: ScopedKernelOutcome<u64, KernelRefusal> =
                    run_kernel_in_scoped_cpu(&cx, &mut ledger, 1, |meter| {
                        let _ = meter.charge(WorkUnits(1));
                        let _ = meter.charge(WorkUnits(1)); // triggers 903 in ledger
                        Ok(12345) // buggy kernel ignores Stop::Budget and returns Ok!
                    });
                *mask_capture.lock().unwrap() = Some(out);
            })
            .expect("spawn finish-mask task");
        lab.scheduler.lock().schedule(task, 0);
    });
    assert!(report3.is_clean());
    match mask_outcome.lock().unwrap().take() {
        Some(ScopedKernelOutcome::Budget(err)) => {
            assert_eq!(err.refusal().unwrap().code().value(), 903);
        }
        other => {
            panic!("expected Budget(903) when buggy kernel ignored Stop::Budget, got {other:?}")
        }
    }
}
