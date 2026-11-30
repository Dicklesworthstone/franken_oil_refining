use forl_runtime::{
    BudgetError, BudgetLedger, BudgetResource, CancellationReason, JobBudget, JobBudgetDecl,
    RetryPolicy, ScratchQuota, ScratchRoot,
};
use forl_types::{Stop, WorkMeter, WorkUnits};
use std::cell::Cell;

fn declaration() -> JobBudgetDecl {
    JobBudgetDecl {
        cores: 2,
        mem_bytes: 1024,
        wall_ns: 100,
        work: WorkUnits(100),
        poll_quota: 100,
        priority: 0,
        retries: RetryPolicy::new(3).unwrap(),
        scratch: ScratchQuota::new(100, 200),
    }
}
fn ledger(decl: JobBudgetDecl, poll_every: u32) -> BudgetLedger {
    BudgetLedger::new(Some(JobBudget::new(decl).unwrap()), poll_every).unwrap()
}
fn code(error: &BudgetError) -> u16 {
    error.refusal().unwrap().code().value()
}

#[test]
fn missing_declarations_and_invalid_fields_have_distinct_outcomes() {
    let error = BudgetLedger::new(None, 1).unwrap_err();
    assert_eq!(code(&error), 919);
    assert_eq!(error.refusal().unwrap().exit().value(), 2);
    for field in ["cores", "mem_bytes", "wall_ns"] {
        let mut declared = declaration();
        match field {
            "cores" => declared.cores = 0,
            "mem_bytes" => declared.mem_bytes = 0,
            _ => declared.wall_ns = 0,
        }
        let error = JobBudget::new(declared).unwrap_err();
        assert!(
            matches!(error, BudgetError::InvalidDeclaration { field: rejected, .. } if rejected == field)
        );
        assert!(error.refusal().is_none());
    }
    assert!(matches!(
        RetryPolicy::new(0),
        Err(BudgetError::InvalidDeclaration {
            field: "retries.max_attempts",
            ..
        })
    ));
    assert!(matches!(
        BudgetLedger::new(Some(JobBudget::new(declaration()).unwrap()), 0),
        Err(BudgetError::InvalidDeclaration {
            field: "poll_every",
            ..
        })
    ));
    assert_eq!(RetryPolicy::new(u32::MAX).unwrap().max_attempts(), u32::MAX);
}

#[test]
fn exact_work_limit_is_legal_but_a_failed_charge_is_terminal() {
    let mut declared = declaration();
    declared.work = WorkUnits(10);
    let mut job = ledger(declared, 10);
    let mut probe = || false;
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    assert_eq!(attempt.remaining(), WorkUnits(10));
    attempt.charge(WorkUnits(6)).unwrap();
    assert_eq!(attempt.remaining(), WorkUnits(4));
    attempt.charge(WorkUnits(4)).unwrap();
    assert_eq!(attempt.remaining(), WorkUnits(0));
    assert_eq!(attempt.charge(WorkUnits(1)), Err(Stop::Budget));
    assert_eq!(attempt.charge(WorkUnits(0)), Err(Stop::Budget));
    let error = attempt.finish(1).unwrap_err();
    assert_eq!(code(&error), 903);
    assert_eq!(error.refusal().unwrap().exit().value(), 4);
    assert_eq!(job.work_spent(), WorkUnits(10));
    assert_eq!(job.remaining(), WorkUnits(0));
    assert_eq!(job.begin_attempt(&mut probe).err().unwrap(), error);
}

#[test]
fn three_attempts_cannot_each_spend_forty_percent_of_a_fresh_quota() {
    let mut job = ledger(declaration(), 10);
    let mut probe = || false;
    for elapsed in [1, 2] {
        let mut attempt = job.begin_attempt(&mut probe).unwrap();
        attempt.charge(WorkUnits(40)).unwrap();
        attempt.finish(elapsed).unwrap();
    }
    assert_eq!(job.remaining(), WorkUnits(20));
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    assert_eq!(attempt.charge(WorkUnits(40)), Err(Stop::Budget));
    // Even a later smaller charge cannot bypass the first refusal.
    assert_eq!(attempt.charge(WorkUnits(1)), Err(Stop::Budget));
    let error = attempt.finish(3).unwrap_err();
    assert!(matches!(
        error,
        BudgetError::Exhausted {
            resource: BudgetResource::Work,
            limit: 100,
            spent: 80,
            requested: 40,
            ..
        }
    ));
    assert_eq!(job.attempts_started(), 3);
    assert_eq!(job.work_spent(), WorkUnits(80));
}

#[test]
fn retry_limit_counts_the_first_attempt_and_is_cumulative() {
    let mut declared = declaration();
    declared.retries = RetryPolicy::new(2).unwrap();
    let mut job = ledger(declared, 2);
    let mut probe = || false;
    job.begin_attempt(&mut probe).unwrap().finish(1).unwrap();
    job.begin_attempt(&mut probe).unwrap().finish(2).unwrap();
    let error = job.begin_attempt(&mut probe).err().unwrap();
    assert!(matches!(
        error,
        BudgetError::Exhausted {
            resource: BudgetResource::Attempts,
            limit: 2,
            spent: 2,
            requested: 1,
            ..
        }
    ));
    assert_eq!(code(&error), 903);
    assert_eq!(job.attempts_started(), 2);
    assert_eq!(job.begin_attempt(&mut probe).err().unwrap(), error);
}

#[test]
fn explicit_zero_quotas_are_not_missing_budgets() {
    let mut declared = declaration();
    declared.work = WorkUnits(0);
    declared.scratch = ScratchQuota::new(0, 0);
    let mut job = ledger(declared, 2);
    let mut probe = || false;
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    attempt.charge(WorkUnits(0)).unwrap();
    attempt.charge_scratch(ScratchRoot::BuildSsd, 0).unwrap();
    assert_eq!(attempt.charge(WorkUnits(1)), Err(Stop::Budget));
    assert_eq!(code(&attempt.finish(0).unwrap_err()), 903);

    let mut job = ledger(declared, 2);
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    let error = attempt
        .charge_scratch(ScratchRoot::BuildSsd, 1)
        .unwrap_err();
    assert!(matches!(
        error,
        BudgetError::Exhausted {
            resource: BudgetResource::Scratch(ScratchRoot::BuildSsd),
            ..
        }
    ));
    assert_eq!(attempt.finish(0).unwrap_err(), error);
}

#[test]
fn time_reports_are_monotonic_and_regression_stops_the_job() {
    let mut job = ledger(declaration(), 2);
    job.report_elapsed(5).unwrap();
    job.report_elapsed(5).unwrap();
    let mut probe = || false;
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    let error = attempt.report_elapsed(4).unwrap_err();
    assert_eq!(
        error,
        BudgetError::ElapsedRegression {
            previous_ns: 5,
            reported_ns: 4
        }
    );
    assert_eq!(attempt.charge(WorkUnits(1)), Err(Stop::Cancelled));
    assert_eq!(attempt.finish(6).unwrap_err(), error);
    // Accounting may advance after a failure; its first cause never disappears.
    assert_eq!(job.elapsed_ns(), 6);
    assert_eq!(job.begin_attempt(&mut probe).err().unwrap(), error);
}

#[test]
fn wall_deadline_accumulates_across_retries_and_delay_without_becoming_903() {
    let mut job = ledger(declaration(), 10);
    let mut probe = || false;
    job.begin_attempt(&mut probe).unwrap().finish(40).unwrap();
    job.begin_attempt(&mut probe).unwrap().finish(80).unwrap();
    job.report_elapsed(99).unwrap(); // retry/backoff time belongs to the same job
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    let error = attempt.advance_elapsed(1).unwrap_err();
    assert_eq!(
        error,
        BudgetError::Cancelled {
            reason: CancellationReason::Deadline {
                elapsed_ns: 100,
                limit_ns: 100
            }
        }
    );
    assert!(error.refusal().is_none());
    assert_eq!(attempt.charge(WorkUnits(0)), Err(Stop::Cancelled));
    assert_eq!(attempt.finish(100).unwrap_err(), error);
    assert_eq!(job.work_spent(), WorkUnits(0));
}

#[test]
fn elapsed_arithmetic_is_checked_at_the_u64_boundary() {
    let mut declared = declaration();
    declared.wall_ns = u64::MAX;
    let mut job = ledger(declared, 1);
    job.report_elapsed(u64::MAX - 1).unwrap();
    let error = job.advance_elapsed(2).unwrap_err();
    assert_eq!(
        error,
        BudgetError::ElapsedOverflow {
            previous_ns: u64::MAX - 1,
            increment_ns: 2
        }
    );
    assert_eq!(job.elapsed_ns(), u64::MAX - 1);
    let mut probe = || false;
    assert_eq!(job.begin_attempt(&mut probe).err().unwrap(), error);
}

#[test]
fn cancellation_probe_cadence_survives_attempt_boundaries() {
    let mut job = ledger(declaration(), 3);
    let calls = Cell::new(0);
    let mut probe = || {
        calls.set(calls.get() + 1);
        calls.get() == 2
    };
    for elapsed in [1, 2] {
        let mut attempt = job.begin_attempt(&mut probe).unwrap();
        let count = if elapsed == 1 { 2 } else { 3 };
        for _ in 0..count {
            attempt.charge(WorkUnits(1)).unwrap();
        }
        attempt.finish(elapsed).unwrap();
    }
    assert_eq!(calls.get(), 1); // call three, not the start of a fresh attempt
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    assert_eq!(attempt.charge(WorkUnits(1)), Err(Stop::Cancelled)); // cumulative call six
    assert_eq!(attempt.charge(WorkUnits(0)), Err(Stop::Cancelled));
    let error = attempt.finish(3).unwrap_err();
    assert_eq!(
        error,
        BudgetError::Cancelled {
            reason: CancellationReason::Requested
        }
    );
    assert_eq!(calls.get(), 2);
    assert_eq!(job.charge_calls(), 6);
    assert_eq!(job.polls_used(), 2);
    assert_eq!(job.work_spent(), WorkUnits(5));
    assert_eq!(job.begin_attempt(&mut probe).err().unwrap(), error);
}

#[test]
fn probe_quota_cannot_be_replenished_by_retrying() {
    let mut declared = declaration();
    declared.poll_quota = 1;
    let mut job = ledger(declared, 2);
    let calls = Cell::new(0);
    let mut probe = || {
        calls.set(calls.get() + 1);
        false
    };
    let mut first = job.begin_attempt(&mut probe).unwrap();
    first.charge(WorkUnits(1)).unwrap();
    first.charge(WorkUnits(1)).unwrap();
    first.finish(1).unwrap();
    let mut second = job.begin_attempt(&mut probe).unwrap();
    second.charge(WorkUnits(1)).unwrap();
    assert_eq!(second.charge(WorkUnits(1)), Err(Stop::Budget));
    let error = second.finish(2).unwrap_err();
    assert!(matches!(
        error,
        BudgetError::Exhausted {
            resource: BudgetResource::CancellationProbes,
            limit: 1,
            spent: 1,
            requested: 1,
            ..
        }
    ));
    assert_eq!(calls.get(), 1);
    assert_eq!(job.polls_used(), 1);
    assert_eq!(job.charge_calls(), 3);
    assert_eq!(job.work_spent(), WorkUnits(3));
}

#[test]
fn zero_probe_quota_refuses_before_the_first_required_probe() {
    let mut declared = declaration();
    declared.poll_quota = 0;
    let mut job = ledger(declared, 1);
    let mut probe = || panic!("a zero probe allowance must not invoke the probe");
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    assert_eq!(attempt.charge(WorkUnits(0)), Err(Stop::Budget));
    let error = attempt.finish(0).unwrap_err();
    assert!(matches!(
        error,
        BudgetError::Exhausted {
            resource: BudgetResource::CancellationProbes,
            ..
        }
    ));
    assert_eq!(job.work_spent(), WorkUnits(0));
}

#[test]
fn abandoned_and_forgotten_attempts_cannot_skip_completion_accounting() {
    let mut probe = || false;
    for forget in [false, true] {
        let mut job = ledger(declaration(), 2);
        let mut attempt = job.begin_attempt(&mut probe).unwrap();
        attempt.charge(WorkUnits(1)).unwrap();
        if forget {
            std::mem::forget(attempt);
        } else {
            drop(attempt);
        }
        let error = job.begin_attempt(&mut probe).err().unwrap();
        assert_eq!(
            error,
            BudgetError::Cancelled {
                reason: CancellationReason::AbandonedAttempt
            }
        );
        assert_eq!(job.attempts_started(), 1);
        assert_eq!(job.work_spent(), WorkUnits(1));
        assert_eq!(job.begin_attempt(&mut probe).err().unwrap(), error);
    }
}

#[test]
fn explicit_cancellation_cannot_be_ignored_at_finish() {
    let mut job = ledger(declaration(), 10);
    let mut probe = || false;
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    let error = attempt.request_cancel();
    assert_eq!(attempt.charge(WorkUnits(0)), Err(Stop::Cancelled));
    assert_eq!(attempt.finish(1).unwrap_err(), error);
    assert_eq!(job.begin_attempt(&mut probe).err().unwrap(), error);

    let mut job = ledger(declaration(), 10);
    job.request_cancel();
    assert!(matches!(
        job.begin_attempt(&mut probe).err().unwrap(),
        BudgetError::Cancelled {
            reason: CancellationReason::Requested
        }
    ));
}

#[test]
fn scratch_rewrites_are_cumulative_and_roots_have_independent_allowances() {
    let mut job = ledger(declaration(), 10);
    let mut probe = || false;
    for elapsed in [1, 2] {
        let mut attempt = job.begin_attempt(&mut probe).unwrap();
        attempt.charge_scratch(ScratchRoot::BuildSsd, 40).unwrap();
        attempt.charge_scratch(ScratchRoot::BigScratch, 60).unwrap();
        attempt.finish(elapsed).unwrap();
    }
    assert_eq!(job.scratch_written(ScratchRoot::BuildSsd), 80);
    assert_eq!(job.scratch_written(ScratchRoot::BigScratch), 120);
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    let error = attempt
        .charge_scratch(ScratchRoot::BuildSsd, 40)
        .unwrap_err();
    assert!(matches!(
        error,
        BudgetError::Exhausted {
            resource: BudgetResource::Scratch(ScratchRoot::BuildSsd),
            limit: 100,
            spent: 80,
            requested: 40,
            ..
        }
    ));
    assert_eq!(
        attempt
            .charge_scratch(ScratchRoot::BigScratch, 1)
            .unwrap_err(),
        error
    );
    assert_eq!(attempt.finish(3).unwrap_err(), error);
    assert_eq!(job.scratch_written(ScratchRoot::BuildSsd), 80);
    assert_eq!(job.scratch_written(ScratchRoot::BigScratch), 120);
}

#[test]
fn maximum_work_and_scratch_charges_never_wrap_into_fresh_capacity() {
    let mut declared = declaration();
    declared.work = WorkUnits(u64::MAX);
    declared.scratch = ScratchQuota::new(u64::MAX, 0);
    let mut probe = || false;
    let mut job = ledger(declared, 10);
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    attempt.charge(WorkUnits(u64::MAX)).unwrap();
    assert_eq!(attempt.charge(WorkUnits(1)), Err(Stop::Budget));
    let error = attempt.finish(1).unwrap_err();
    assert!(matches!(
        error,
        BudgetError::Exhausted {
            resource: BudgetResource::Work,
            spent: u64::MAX,
            requested: 1,
            ..
        }
    ));
    assert_eq!(job.work_spent(), WorkUnits(u64::MAX));

    let mut job = ledger(declared, 10);
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    attempt
        .charge_scratch(ScratchRoot::BuildSsd, u64::MAX)
        .unwrap();
    let error = attempt
        .charge_scratch(ScratchRoot::BuildSsd, 1)
        .unwrap_err();
    assert!(matches!(
        error,
        BudgetError::Exhausted {
            resource: BudgetResource::Scratch(ScratchRoot::BuildSsd),
            spent: u64::MAX,
            requested: 1,
            ..
        }
    ));
    assert_eq!(attempt.finish(1).unwrap_err(), error);
    assert_eq!(job.scratch_written(ScratchRoot::BuildSsd), u64::MAX);
}

#[test]
fn the_first_terminal_cause_survives_later_deadline_and_cancellation_reports() {
    let mut job = ledger(declaration(), 10);
    let mut probe = || false;
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    assert_eq!(attempt.charge(WorkUnits(101)), Err(Stop::Budget));
    let first = attempt.terminal_error().unwrap().clone();
    assert_eq!(attempt.request_cancel(), first);
    assert_eq!(attempt.finish(100).unwrap_err(), first);
    assert_eq!(job.elapsed_ns(), 100);
    assert_eq!(code(job.terminal_error().unwrap()), 903);
}

#[test]
fn a_caught_cancellation_probe_panic_still_prevents_success() {
    let mut job = ledger(declaration(), 1);
    let mut probe = || panic!("failed cancellation checkpoint");
    let mut attempt = job.begin_attempt(&mut probe).unwrap();
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        attempt.charge(WorkUnits(1))
    }));
    assert!(panic.is_err());
    assert_eq!(attempt.charge(WorkUnits(0)), Err(Stop::Cancelled));
    let error = attempt.finish(1).unwrap_err();
    assert_eq!(
        error,
        BudgetError::Cancelled {
            reason: CancellationReason::ProbeFailed
        }
    );
    assert_eq!(job.work_spent(), WorkUnits(0));
    assert_eq!(job.polls_used(), 1);
    assert_eq!(job.begin_attempt(&mut probe).err().unwrap(), error);
}
