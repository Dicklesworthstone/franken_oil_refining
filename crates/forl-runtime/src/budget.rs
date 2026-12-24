//! Deterministic, cumulative budget accounting for one job.
//!
//! This module enforces declared work, cancellation-probe, attempt and scratch
//! write allowances. Callers charge before performing the work or write, and
//! report monotonic elapsed nanoseconds measured from the same job start,
//! including retry delays. It neither samples a clock nor performs IO.
//!
//! Core and memory declarations are not scheduler/OS reservations. `scratch`
//! charges its writes here; `cx` puts an asupersync context behind the probe
//! and enforces the wall limit (`ForlRuntime::block_on_job`). A ledger that is
//! used without them knows only what its caller reports.

use asupersync::types::CancelKind;
use forl_types::{Refusal, RegistryError, Stop, WorkMeter, WorkUnits};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryPolicy {
    max_attempts: u32,
}

impl RetryPolicy {
    /// Maximum attempts including the initial attempt. One disables retries.
    pub fn new(max_attempts: u32) -> Result<Self, BudgetError> {
        if max_attempts == 0 {
            return Err(BudgetError::InvalidDeclaration {
                field: "retries.max_attempts",
                reason: "must include at least the initial attempt",
            });
        }
        Ok(Self { max_attempts })
    }
    pub const fn max_attempts(self) -> u32 {
        self.max_attempts
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScratchRoot {
    BuildSsd,
    BigScratch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScratchQuota {
    build_ssd_bytes: u64,
    big_scratch_bytes: u64,
}

impl ScratchQuota {
    /// A zero quota explicitly allows no writes to that root.
    pub const fn new(build_ssd_bytes: u64, big_scratch_bytes: u64) -> Self {
        Self {
            build_ssd_bytes,
            big_scratch_bytes,
        }
    }
    pub const fn limit(self, root: ScratchRoot) -> u64 {
        match root {
            ScratchRoot::BuildSsd => self.build_ssd_bytes,
            ScratchRoot::BigScratch => self.big_scratch_bytes,
        }
    }
}

/// Explicit declarations, validated into JobBudget before admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobBudgetDecl {
    pub cores: u16,
    pub mem_bytes: u64,
    pub wall_ns: u64,
    pub work: WorkUnits,
    pub poll_quota: u32,
    pub priority: u8,
    pub retries: RetryPolicy,
    pub scratch: ScratchQuota,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobBudget {
    declaration: JobBudgetDecl,
}

impl JobBudget {
    pub fn new(declaration: JobBudgetDecl) -> Result<Self, BudgetError> {
        for (field, positive) in [
            ("cores", declaration.cores > 0),
            ("mem_bytes", declaration.mem_bytes > 0),
            ("wall_ns", declaration.wall_ns > 0),
        ] {
            if !positive {
                return Err(BudgetError::InvalidDeclaration {
                    field,
                    reason: "resource envelope must be positive",
                });
            }
        }
        // Work, probe and scratch quotas may be zero: that is an explicit denial
        // of consumption, not an undeclared budget.
        Ok(Self { declaration })
    }
    pub const fn declaration(&self) -> &JobBudgetDecl {
        &self.declaration
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetResource {
    Work,
    /// Polls of a task of the job by the runtime. asupersync counts them for each task by itself, against `poll_quota`.
    Turns,
    /// Checkpoints that the job's meters made, over all attempts together, against the same `poll_quota`.
    CancellationProbes,
    Attempts,
    ChargeCalls,
    Scratch(ScratchRoot),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CancellationReason {
    /// Somebody asked for it (`CancelKind::User`), or gave no reason.
    Requested,
    /// The wall limit is over. `elapsed_ns` is the time that was reported or measured, and at least the limit.
    Deadline {
        elapsed_ns: u64,
        limit_ns: u64,
    },
    /// The runtime cancelled the job for another reason, such as its shutdown.
    Runtime(CancelKind),
    AbandonedAttempt,
    ProbeFailed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BudgetError {
    InvalidDeclaration {
        field: &'static str,
        reason: &'static str,
    },
    MissingBudget {
        refusal: Box<Refusal>,
    },
    /// The runtime does not take this job: it is drained, it runs another one, or the caller is a job itself.
    NotAdmitted {
        reason: String,
    },
    Exhausted {
        resource: BudgetResource,
        limit: u64,
        spent: u64,
        requested: u64,
        refusal: Box<Refusal>,
    },
    Cancelled {
        reason: CancellationReason,
    },
    ElapsedRegression {
        previous_ns: u64,
        reported_ns: u64,
    },
    ElapsedOverflow {
        previous_ns: u64,
        increment_ns: u64,
    },
    Registry(RegistryError),
}

impl BudgetError {
    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::MissingBudget { refusal } | Self::Exhausted { refusal, .. } => {
                Some(refusal.as_ref())
            }
            _ => None,
        }
    }

    /// The refusal of a job without a budget (919).
    pub(crate) fn missing() -> Self {
        match Refusal::new(
            919,
            None,
            "forl-runtime",
            "the job did not declare a JobBudget".into(),
        ) {
            Ok(refusal) => Self::MissingBudget {
                refusal: Box::new(refusal),
            },
            Err(error) => Self::Registry(error),
        }
    }

    fn exhausted(resource: BudgetResource, limit: u64, spent: u64, requested: u64) -> Self {
        let detail = format!(
            "{resource:?} budget exhausted: limit {limit}, already charged {spent}, requested {requested}; retries share the same job budget"
        );
        match Refusal::new(903, None, "forl-runtime", detail) {
            Ok(refusal) => Self::Exhausted {
                resource,
                limit,
                spent,
                requested,
                refusal: Box::new(refusal),
            },
            Err(error) => Self::Registry(error),
        }
    }

    /// What it means for a job that the runtime cancelled it (§58.6): a quota that is spent is a refusal with 903, and the wall
    /// limit or any other cancellation is none.
    pub(crate) fn cancelled(kind: CancelKind, budget: &JobBudget, elapsed_ns: u64) -> Self {
        let declared = budget.declaration();
        let reason = match kind {
            CancelKind::PollQuota => {
                let quota = declared.poll_quota.into();
                return Self::exhausted(BudgetResource::Turns, quota, quota, 1);
            }
            CancelKind::CostBudget => {
                let work = declared.work.0;
                return Self::exhausted(BudgetResource::Work, work, work, 1);
            }
            CancelKind::Deadline => CancellationReason::Deadline {
                elapsed_ns: elapsed_ns.max(declared.wall_ns),
                limit_ns: declared.wall_ns,
            },
            CancelKind::User => CancellationReason::Requested,
            kind => CancellationReason::Runtime(kind),
        };
        Self::Cancelled { reason }
    }

    /// The kind of cancellation that this error stands for in §58.6. `None` if no cancellation is behind it.
    pub fn cancel_kind(&self) -> Option<CancelKind> {
        match self {
            Self::Exhausted { resource, .. } => Some(match resource {
                BudgetResource::Turns | BudgetResource::CancellationProbes => CancelKind::PollQuota,
                _ => CancelKind::CostBudget,
            }),
            Self::Cancelled { reason } => match reason {
                CancellationReason::Requested => Some(CancelKind::User),
                CancellationReason::Deadline { .. } => Some(CancelKind::Deadline),
                CancellationReason::Runtime(kind) => Some(*kind),
                CancellationReason::AbandonedAttempt | CancellationReason::ProbeFailed => None,
            },
            _ => None,
        }
    }

    fn kernel_stop(&self) -> Stop {
        match self {
            Self::Exhausted { .. } | Self::Registry(_) => Stop::Budget,
            _ => Stop::Cancelled,
        }
    }
}

impl fmt::Display for BudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDeclaration { field, reason } => {
                write!(f, "invalid job budget {field}: {reason}")
            }
            Self::MissingBudget { refusal } | Self::Exhausted { refusal, .. } => refusal.fmt(f),
            Self::NotAdmitted { reason } => write!(f, "job not admitted: {reason}"),
            Self::Cancelled { reason } => write!(f, "job cancelled: {reason:?}"),
            Self::ElapsedRegression {
                previous_ns,
                reported_ns,
            } => write!(
                f,
                "elapsed time regressed from {previous_ns} to {reported_ns} ns"
            ),
            Self::ElapsedOverflow {
                previous_ns,
                increment_ns,
            } => write!(
                f,
                "elapsed time overflows: {previous_ns} + {increment_ns} ns"
            ),
            Self::Registry(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for BudgetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::MissingBudget { refusal } | Self::Exhausted { refusal, .. } => {
                Some(refusal.as_ref())
            }
            Self::Registry(error) => Some(error),
            _ => None,
        }
    }
}

/// One non-Clone ledger for the whole job, including every retry and its delay.
/// A borrowed attempt is the only work meter; counters have no reset/refund API.
#[derive(Debug)]
pub struct BudgetLedger {
    budget: JobBudget,
    poll_every: u32,
    attempts_started: u32,
    work_spent: u64,
    charge_calls: u64,
    charges_since_poll: u32,
    polls_used: u32,
    scratch_written: [u64; 2],
    elapsed_ns: u64,
    terminal: Option<BudgetError>,
    active: bool,
}

impl BudgetLedger {
    pub fn new(budget: Option<JobBudget>, poll_every: u32) -> Result<Self, BudgetError> {
        let budget = budget.ok_or_else(BudgetError::missing)?;
        if poll_every == 0 {
            return Err(BudgetError::InvalidDeclaration {
                field: "poll_every",
                reason: "cancellation probe cadence must be positive",
            });
        }
        Ok(Self {
            budget,
            poll_every,
            attempts_started: 0,
            work_spent: 0,
            charge_calls: 0,
            charges_since_poll: 0,
            polls_used: 0,
            scratch_written: [0, 0],
            elapsed_ns: 0,
            terminal: None,
            active: false,
        })
    }

    pub(crate) fn begin_raw_attempt(&mut self) -> Result<(), BudgetError> {
        self.ready()?;
        if self.active {
            return Err(self.stop(BudgetError::Cancelled {
                reason: CancellationReason::AbandonedAttempt,
            }));
        }
        let limit = self.budget.declaration.retries.max_attempts;
        if self.attempts_started >= limit {
            return Err(self.exhaust(
                BudgetResource::Attempts,
                limit.into(),
                self.attempts_started.into(),
                1,
            ));
        }
        self.attempts_started += 1;
        self.active = true;
        Ok(())
    }

    pub(crate) fn finish_raw_attempt(
        &mut self,
        cumulative_elapsed_ns: u64,
    ) -> Result<(), BudgetError> {
        let result = self.report_elapsed(cumulative_elapsed_ns);
        self.active = false;
        result
    }

    pub(crate) fn abandon_raw_attempt(&mut self) {
        self.active = false;
        self.stop(BudgetError::Cancelled {
            reason: CancellationReason::AbandonedAttempt,
        });
    }

    pub(crate) fn charge_scratch_public(
        &mut self,
        root: ScratchRoot,
        bytes: u64,
    ) -> Result<(), BudgetError> {
        self.charge_scratch(root, bytes)
    }

    pub fn begin_attempt<'a>(
        &'a mut self,
        probe: &'a mut dyn FnMut() -> bool,
    ) -> Result<BudgetAttempt<'a>, BudgetError> {
        self.begin_raw_attempt()?;
        Ok(BudgetAttempt {
            ledger: self,
            probe,
            finished: false,
        })
    }

    pub const fn budget(&self) -> &JobBudget {
        &self.budget
    }
    pub const fn attempts_started(&self) -> u32 {
        self.attempts_started
    }
    pub const fn work_spent(&self) -> WorkUnits {
        WorkUnits(self.work_spent)
    }
    pub const fn charge_calls(&self) -> u64 {
        self.charge_calls
    }
    pub const fn polls_used(&self) -> u32 {
        self.polls_used
    }
    pub const fn elapsed_ns(&self) -> u64 {
        self.elapsed_ns
    }
    pub fn terminal_error(&self) -> Option<&BudgetError> {
        self.terminal.as_ref()
    }
    pub fn remaining(&self) -> WorkUnits {
        WorkUnits(if self.terminal.is_some() {
            0
        } else {
            self.budget.declaration.work.0 - self.work_spent
        })
    }
    pub fn scratch_written(&self, root: ScratchRoot) -> u64 {
        self.scratch_written[scratch_index(root)]
    }

    pub fn request_cancel(&mut self) -> BudgetError {
        self.stop(BudgetError::Cancelled {
            reason: CancellationReason::Requested,
        })
    }

    /// Report cumulative time since this job's start, including time between
    /// attempts. Equality is allowed; regression is terminal. At the deadline,
    /// the job is cancelled, independently of the work-budget refusal code.
    pub fn report_elapsed(&mut self, elapsed_ns: u64) -> Result<(), BudgetError> {
        if elapsed_ns < self.elapsed_ns {
            let error = BudgetError::ElapsedRegression {
                previous_ns: self.elapsed_ns,
                reported_ns: elapsed_ns,
            };
            return Err(self.stop(error));
        }
        self.elapsed_ns = elapsed_ns;
        if elapsed_ns >= self.budget.declaration.wall_ns {
            let error = BudgetError::Cancelled {
                reason: CancellationReason::Deadline {
                    elapsed_ns,
                    limit_ns: self.budget.declaration.wall_ns,
                },
            };
            return Err(self.stop(error));
        }
        self.ready()
    }

    pub fn advance_elapsed(&mut self, increment_ns: u64) -> Result<(), BudgetError> {
        match self.elapsed_ns.checked_add(increment_ns) {
            Some(next) => self.report_elapsed(next),
            None => {
                let error = BudgetError::ElapsedOverflow {
                    previous_ns: self.elapsed_ns,
                    increment_ns,
                };
                Err(self.stop(error))
            }
        }
    }

    fn ready(&self) -> Result<(), BudgetError> {
        match &self.terminal {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    fn stop(&mut self, error: BudgetError) -> BudgetError {
        // Preserve the first terminal cause. Later reporting can update elapsed
        // accounting but cannot turn a stopped attempt into a successful one.
        self.terminal.get_or_insert(error).clone()
    }

    fn exhaust(
        &mut self,
        resource: BudgetResource,
        limit: u64,
        spent: u64,
        requested: u64,
    ) -> BudgetError {
        self.stop(BudgetError::exhausted(resource, limit, spent, requested))
    }

    /// Charge `units`, and at every `poll_every`-th charge ask `probe` first whether the job was cancelled, and why.
    pub(crate) fn charge_work(
        &mut self,
        units: WorkUnits,
        probe: &mut dyn FnMut() -> Option<CancelKind>,
    ) -> Result<(), Stop> {
        if let Err(error) = self.ready() {
            return Err(error.kernel_stop());
        }
        let limit = self.budget.declaration.work.0;
        let Some(next_work) = self
            .work_spent
            .checked_add(units.0)
            .filter(|next| *next <= limit)
        else {
            return Err(self
                .exhaust(BudgetResource::Work, limit, self.work_spent, units.0)
                .kernel_stop());
        };
        let Some(next_charge) = self.charge_calls.checked_add(1) else {
            return Err(self
                .exhaust(BudgetResource::ChargeCalls, u64::MAX, self.charge_calls, 1)
                .kernel_stop());
        };
        // This counter never exceeds poll_every: it is reset exactly when equal.
        let next_since_poll = self.charges_since_poll + 1;
        let should_poll = next_since_poll == self.poll_every;
        if should_poll && self.polls_used >= self.budget.declaration.poll_quota {
            return Err(self
                .exhaust(
                    BudgetResource::CancellationProbes,
                    self.budget.declaration.poll_quota.into(),
                    self.polls_used.into(),
                    1,
                )
                .kernel_stop());
        }
        self.charge_calls = next_charge;
        self.charges_since_poll = if should_poll { 0 } else { next_since_poll };
        if should_poll {
            self.polls_used += 1; // strictly below the declared u32 quota above
            // A caller may catch a probe panic while retaining the attempt.
            // Arm a terminal marker before the callback; only normal return
            // can clear it, so a failed checkpoint never permits success.
            self.terminal = Some(BudgetError::Cancelled {
                reason: CancellationReason::ProbeFailed,
            });
            let cancelled = probe();
            self.terminal = None;
            if let Some(kind) = cancelled {
                let error = BudgetError::cancelled(kind, &self.budget, self.elapsed_ns);
                return Err(self.stop(error).kernel_stop());
            }
        }
        self.work_spent = next_work;
        Ok(())
    }

    fn charge_scratch(&mut self, root: ScratchRoot, bytes: u64) -> Result<(), BudgetError> {
        self.ready()?;
        let index = scratch_index(root);
        let spent = self.scratch_written[index];
        let limit = self.budget.declaration.scratch.limit(root);
        let Some(next) = spent.checked_add(bytes).filter(|next| *next <= limit) else {
            return Err(self.exhaust(BudgetResource::Scratch(root), limit, spent, bytes));
        };
        self.scratch_written[index] = next;
        Ok(())
    }
}

fn scratch_index(root: ScratchRoot) -> usize {
    match root {
        ScratchRoot::BuildSsd => 0,
        ScratchRoot::BigScratch => 1,
    }
}

/// An exclusive active attempt. Dropping it without finishing permanently stops
/// the job: a caller cannot skip elapsed accounting and start a fresh retry.
///
/// The probe is called only on the job's cumulative charge-count cadence, even
/// across retries. It must faithfully report the supervisor's cancellation
/// state. `CxMeter` is the same with an asupersync context for a probe.
pub struct BudgetAttempt<'a> {
    ledger: &'a mut BudgetLedger,
    probe: &'a mut dyn FnMut() -> bool,
    finished: bool,
}

impl BudgetAttempt<'_> {
    pub fn report_elapsed(&mut self, elapsed_ns: u64) -> Result<(), BudgetError> {
        self.ledger.report_elapsed(elapsed_ns)
    }
    pub fn advance_elapsed(&mut self, increment_ns: u64) -> Result<(), BudgetError> {
        self.ledger.advance_elapsed(increment_ns)
    }
    pub fn request_cancel(&mut self) -> BudgetError {
        self.ledger.request_cancel()
    }
    pub fn terminal_error(&self) -> Option<&BudgetError> {
        self.ledger.terminal_error()
    }
    pub fn work_spent(&self) -> WorkUnits {
        self.ledger.work_spent()
    }
    pub fn charge_scratch(&mut self, root: ScratchRoot, bytes: u64) -> Result<(), BudgetError> {
        self.ledger.charge_scratch(root, bytes)
    }
    pub fn budget(&self) -> &JobBudget {
        self.ledger.budget()
    }
    /// Account for the attempt before releasing its exclusive borrow. An
    /// ignored charge/cancellation error still makes finish fail.
    pub fn finish(mut self, cumulative_elapsed_ns: u64) -> Result<(), BudgetError> {
        let result = self.ledger.report_elapsed(cumulative_elapsed_ns);
        self.finished = true;
        self.ledger.active = false;
        result
    }
}

impl WorkMeter for BudgetAttempt<'_> {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        let probe = &mut *self.probe;
        self.ledger
            .charge_work(units, &mut || probe().then_some(CancelKind::User))
    }
    fn remaining(&self) -> WorkUnits {
        self.ledger.remaining()
    }
}

impl Drop for BudgetAttempt<'_> {
    fn drop(&mut self) {
        if !self.finished {
            self.ledger.active = false;
            self.ledger.stop(BudgetError::Cancelled {
                reason: CancellationReason::AbandonedAttempt,
            });
        }
    }
}
