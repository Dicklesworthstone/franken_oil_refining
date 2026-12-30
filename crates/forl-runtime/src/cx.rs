//! Real `asupersync =0.7.0` runtime bootstrap, `CxMeter`, §58.6 cancellation mapping,
//! entropy attestation (719 `runtime_entropy_mismatch`), and cancel-atomic two-phase commit (BD-033).

use crate::budget::{BudgetError, BudgetLedger, JobBudget, ScratchRoot};
use crate::regions::{JobRegion, enter};
use asupersync::cx::{ChildRegionSpec, CpuCx, Cx, ScopedCpuError};
use asupersync::error::Error;
use asupersync::record::{ObligationAbortReason, ObligationKind};
use asupersync::runtime::obligation_mailbox::ObligationToken;
use asupersync::runtime::{JoinError, RootDrainOutcome, RootDrainReport, Runtime, RuntimeBuilder};
use asupersync::types::{Budget, CancelKind, Time};
use asupersync::util::{DetEntropy, EntropySource, OsEntropy, StrictEntropyGuard};
use forl_types::{Digest32, Refusal, RegistryError, Stop, WorkMeter, WorkUnits};
use std::fmt;
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::sync::{Arc, Mutex, TryLockError};
use std::time::Duration;

/// Crate raiser identity registered in `registries/refusals.toml`.
pub const RAISED_BY: &str = "forl-runtime";

/// Domain tag for two-phase commit buffer records.
pub const TWO_PHASE_RECORD_DOMAIN: &str = "forl.runtime.two-phase.v1";

impl JobBudget {
    /// Map this FORL [`JobBudget`] onto an `asupersync::Budget` (§58.5).
    ///
    /// - `work` -> `cost_quota` (fairness budget)
    /// - `poll_quota` -> `poll_quota`
    /// - `priority` -> `priority`
    /// - `wall_ns` -> `deadline` when a starting `now` is supplied (safety envelope only)
    #[must_use]
    pub fn to_asupersync_budget(&self, now: Option<Time>) -> Budget {
        let decl = self.declaration();
        let mut budget = Budget::new()
            .with_poll_quota(decl.poll_quota)
            .with_cost_quota(decl.work.0)
            .with_priority(decl.priority);
        if let Some(start) = now {
            let deadline_ns = start.as_nanos().saturating_add(decl.wall_ns);
            budget = budget.with_deadline(Time::from_nanos(deadline_ns));
        }
        budget
    }
}

/// Why a checkpoint failed, if it did. A cancellation without a reason counts as somebody's request.
fn cancelled(checkpoint: Result<(), Error>) -> Option<CancelKind> {
    let error = checkpoint.err()?;
    Some(
        error
            .cancel_reason()
            .map_or(CancelKind::User, |reason| reason.kind),
    )
}

/// Ask at a checkpoint whether whoever holds `cx` was stopped, and why. [`map_cancel_kind`] says what follows from the answer.
pub fn stopped_by<Caps>(cx: &Cx<Caps>) -> Option<CancelKind> {
    cancelled(cx.checkpoint())
}

/// [`WorkMeter`] implementation backed by [`BudgetLedger`] and an `asupersync::Cx`.
///
/// Cancellation checkpoints (`cx.checkpoint()`) execute strictly on cumulative
/// `poll_every` charge-count boundaries and never on wall time (§58.3).
pub struct CxMeter<'a, Caps> {
    ledger: &'a mut BudgetLedger,
    cx: &'a Cx<Caps>,
    finished: bool,
}

impl<'a, Caps> CxMeter<'a, Caps> {
    /// Start an exclusive metered attempt bound to `cx`.
    pub fn begin(ledger: &'a mut BudgetLedger, cx: &'a Cx<Caps>) -> Result<Self, BudgetError> {
        ledger.begin_raw_attempt()?;
        Ok(Self {
            ledger,
            cx,
            finished: false,
        })
    }

    pub fn charge_scratch(&mut self, root: ScratchRoot, bytes: u64) -> Result<(), BudgetError> {
        self.ledger.charge_scratch_public(root, bytes)
    }

    pub fn budget(&self) -> &JobBudget {
        self.ledger.budget()
    }

    pub fn report_elapsed(&mut self, elapsed_ns: u64) -> Result<(), BudgetError> {
        self.ledger.report_elapsed(elapsed_ns)
    }

    pub fn work_spent(&self) -> WorkUnits {
        self.ledger.work_spent()
    }

    pub fn polls_used(&self) -> u32 {
        self.ledger.polls_used()
    }

    pub fn terminal_error(&self) -> Option<&BudgetError> {
        self.ledger.terminal_error()
    }

    /// Finish the attempt and account for cumulative elapsed nanoseconds.
    pub fn finish(mut self, cumulative_elapsed_ns: u64) -> Result<(), BudgetError> {
        self.finished = true;
        self.ledger.finish_raw_attempt(cumulative_elapsed_ns)
    }
}

impl<Caps> WorkMeter for CxMeter<'_, Caps> {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        let cx = self.cx;
        self.ledger
            .charge_work(units, &mut || cancelled(cx.checkpoint()))
    }

    fn remaining(&self) -> WorkUnits {
        self.ledger.remaining()
    }
}

impl<Caps> Drop for CxMeter<'_, Caps> {
    fn drop(&mut self) {
        if !self.finished {
            self.ledger.abandon_raw_attempt();
        }
    }
}

/// [`WorkMeter`] implementation bound to a borrowed `asupersync::cx::CpuCx` inside
/// [`Cx::scoped_cpu`] (§58.2, §58.3; BD-042).
///
/// Identical deterministic charge-count polling discipline to [`CxMeter`]:
/// `cpu_cx.checkpoint()` is polled strictly every `poll_every` charge calls, never on wall time.
pub struct CpuCxMeter<'a, Caps> {
    ledger: &'a mut BudgetLedger,
    cx: &'a CpuCx<Caps>,
    finished: bool,
}

impl<'a, Caps> CpuCxMeter<'a, Caps> {
    /// Start an exclusive metered attempt bound to a [`CpuCx`] worker.
    pub fn begin(ledger: &'a mut BudgetLedger, cx: &'a CpuCx<Caps>) -> Result<Self, BudgetError> {
        ledger.begin_raw_attempt()?;
        Ok(Self {
            ledger,
            cx,
            finished: false,
        })
    }

    pub fn report_elapsed(&mut self, elapsed_ns: u64) -> Result<(), BudgetError> {
        self.ledger.report_elapsed(elapsed_ns)
    }

    #[must_use]
    pub fn work_spent(&self) -> WorkUnits {
        self.ledger.work_spent()
    }

    #[must_use]
    pub fn polls_used(&self) -> u32 {
        self.ledger.polls_used()
    }

    #[must_use]
    pub fn terminal_error(&self) -> Option<&BudgetError> {
        self.ledger.terminal_error()
    }

    pub fn finish(mut self, cumulative_elapsed_ns: u64) -> Result<(), BudgetError> {
        self.finished = true;
        self.ledger.finish_raw_attempt(cumulative_elapsed_ns)
    }
}

impl<Caps> WorkMeter for CpuCxMeter<'_, Caps> {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        let cx = self.cx;
        self.ledger
            .charge_work(units, &mut || cancelled(cx.checkpoint()))
    }

    fn remaining(&self) -> WorkUnits {
        self.ledger.remaining()
    }
}

impl<Caps> Drop for CpuCxMeter<'_, Caps> {
    fn drop(&mut self) {
        if !self.finished {
            self.ledger.abandon_raw_attempt();
        }
    }
}

/// Outcome of running a Cx-free K-layer kernel from an E caller via [`run_kernel_in_scoped_cpu`].
///
/// Guarantees that a cancelled or panicked scope NEVER leaks a partial `Ok(T)` result (§58.3; BD-042).
#[derive(Debug)]
pub enum ScopedKernelOutcome<T, E> {
    /// The kernel completed cleanly and the `scoped_cpu` region exited without cancellation.
    Ok(T),
    /// The kernel stopped cleanly (e.g. on `Stop::Cancelled` or `Stop::Budget`) and mapped the
    /// stop to its own typed refusal with partial state discarded.
    KernelErr(E),
    /// `BudgetLedger` refused to start or finalize the metered attempt (e.g. 903/919).
    Budget(BudgetError),
    /// The `asupersync::Cx::scoped_cpu` region itself refused entry, exceeded `worker_cap`,
    /// caught a child panic, or observed cancellation before/after the kernel returned `Ok`.
    Runtime(ScopedCpuError),
}

/// Invoke a Cx-free K kernel from an E caller inside `cx.scoped_cpu(worker_cap, ...)` backed by
/// [`CpuCxMeter`] (§58.2, §58.3, INV-RT-03; BD-042).
///
/// The kernel receives only `&mut dyn WorkMeter` — never a `Cx`, `CpuCx`, clock, or IO handle.
/// All worker threads join before this function returns; on cancellation no partial `Ok(T)` escapes.
pub fn run_kernel_in_scoped_cpu<Caps, T, E, K>(
    cx: &Cx<Caps>,
    ledger: &mut BudgetLedger,
    worker_cap: usize,
    kernel: K,
) -> ScopedKernelOutcome<T, E>
where
    Caps: Send + Sync + 'static,
    T: Send,
    E: Send,
    K: FnOnce(&mut dyn WorkMeter) -> Result<T, E> + Send,
{
    let mut slot: Option<Result<Result<T, E>, BudgetError>> = None;
    let mut spawn_err: Option<ScopedCpuError> = None;

    let scope_res = {
        let slot_ref = &mut slot;
        let spawn_err_ref = &mut spawn_err;
        cx.scoped_cpu(worker_cap, move |scope| {
            if let Err(err) = scope.spawn(move |cpu_cx| {
                let outcome = match CpuCxMeter::begin(ledger, cpu_cx) {
                    Ok(mut meter) => {
                        let res = kernel(&mut meter);
                        let elapsed = meter.ledger.elapsed_ns();
                        let finish_res = meter.finish(elapsed);
                        match res {
                            Ok(val) => match finish_res {
                                Ok(()) => Ok(Ok(val)),
                                Err(budget_err) => Err(budget_err),
                            },
                            Err(kernel_err) => Ok(Err(kernel_err)),
                        }
                    }
                    Err(budget_err) => Err(budget_err),
                };
                *slot_ref = Some(outcome);
            }) {
                *spawn_err_ref = Some(err);
            }
        })
    };

    if let Some(err) = spawn_err {
        return ScopedKernelOutcome::Runtime(err);
    }

    match scope_res {
        Ok(()) => match slot {
            Some(Ok(Ok(val))) => ScopedKernelOutcome::Ok(val),
            Some(Ok(Err(kernel_err))) => ScopedKernelOutcome::KernelErr(kernel_err),
            Some(Err(budget_err)) => ScopedKernelOutcome::Budget(budget_err),
            None => {
                ScopedKernelOutcome::Runtime(ScopedCpuError::WorkerCapExceeded { cap: worker_cap })
            }
        },
        Err(ScopedCpuError::Cancelled(err)) => match slot {
            // Preserve the kernel's typed refusal when it cleanly observed Stop::Cancelled at a
            // step boundary and discarded partial state. Never leak Ok(val) on a cancelled scope!
            Some(Ok(Err(kernel_err))) => ScopedKernelOutcome::KernelErr(kernel_err),
            Some(Err(budget_err)) => ScopedKernelOutcome::Budget(budget_err),
            _ => ScopedKernelOutcome::Runtime(ScopedCpuError::Cancelled(err)),
        },
        Err(other) => ScopedKernelOutcome::Runtime(other),
    }
}

/// Execution profile of a [`ForlRuntime`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeProfile {
    Production,
    Lab { entropy_seed: u64 },
}

impl RuntimeProfile {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Production => "production",
            Self::Lab { .. } => "lab",
        }
    }
}

/// Entropy binding emitted into receipts (§58.4).
///
/// Contains NO wall time and NO trace fingerprint (INV-RT-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntropyReceipt {
    pub profile: &'static str,
    pub entropy_source: &'static str,
}

/// Errors building a [`ForlRuntime`].
#[derive(Debug)]
pub enum RuntimeInitError {
    Asupersync(String),
}

impl fmt::Display for RuntimeInitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Asupersync(msg) => write!(f, "asupersync runtime init failed: {msg}"),
        }
    }
}

impl std::error::Error for RuntimeInitError {}

/// Single FORL wrapper around `asupersync::runtime::Runtime` (BD-033).
pub struct ForlRuntime {
    profile: RuntimeProfile,
    runtime: Runtime,
    entropy_source: Arc<dyn EntropySource>,
    receipt: EntropyReceipt,
    /// Held by the job that runs. asupersync would let a second one wait for ever while the first keeps the only worker.
    one_job: Mutex<()>,
}

impl ForlRuntime {
    /// Production runtime with explicitly installed `OsEntropy` (`entropy_source = "os"`).
    pub fn production() -> Result<Self, RuntimeInitError> {
        let source: Arc<dyn EntropySource> = Arc::new(OsEntropy);
        Self::build(
            RuntimeProfile::Production,
            source,
            EntropyReceipt {
                profile: "production",
                entropy_source: "os",
            },
        )
    }

    /// Production-profile runtime with a caller-supplied entropy source, used to test
    /// that a mismatched provider (such as `DetEntropy`) is refused with 719.
    pub fn production_with_entropy(
        source: Arc<dyn EntropySource>,
    ) -> Result<Self, RuntimeInitError> {
        Self::build(
            RuntimeProfile::Production,
            source,
            EntropyReceipt {
                profile: "production",
                entropy_source: "os",
            },
        )
    }

    /// Deterministic lab-profile runtime with explicit `DetEntropy::new(entropy_seed)`.
    pub fn lab_profile(entropy_seed: u64) -> Result<Self, RuntimeInitError> {
        let source: Arc<dyn EntropySource> = Arc::new(DetEntropy::new(entropy_seed));
        let source_id = source.source_id();
        Self::build(
            RuntimeProfile::Lab { entropy_seed },
            source,
            EntropyReceipt {
                profile: "lab",
                entropy_source: source_id,
            },
        )
    }

    fn build(
        profile: RuntimeProfile,
        entropy_source: Arc<dyn EntropySource>,
        receipt: EntropyReceipt,
    ) -> Result<Self, RuntimeInitError> {
        let runtime = RuntimeBuilder::current_thread()
            .with_entropy_source(Arc::clone(&entropy_source))
            .build()
            .map_err(|e| RuntimeInitError::Asupersync(e.to_string()))?;
        Ok(Self {
            profile,
            runtime,
            entropy_source,
            receipt,
            one_job: Mutex::new(()),
        })
    }

    pub const fn profile(&self) -> RuntimeProfile {
        self.profile
    }

    pub const fn entropy_receipt(&self) -> EntropyReceipt {
        self.receipt
    }

    pub fn effective_entropy_source_id(&self) -> &'static str {
        self.entropy_source.source_id()
    }

    /// Attest that a production runtime's effective entropy source is OS entropy (`"os"`)
    /// and matches its receipt. Refuses **719** subcase `runtime_entropy_mismatch` (exit 3,
    /// fix `UseAttestedOsEntropy`) on any mismatch (§58.4; P1 ruling S1 G02-19).
    pub fn attest_production_entropy(&self) -> Result<(), Box<Refusal>> {
        attest_production_entropy(
            self.profile,
            self.effective_entropy_source_id(),
            self.receipt,
        )
    }

    /// Run a job in its region: the single admission choke point (§58.4, §58.5, §72.2 rule 8).
    ///
    /// Submitting `budget: None` refuses **919** `job_budget_undeclared` (exit 2). The job runs as a task in a region of its own
    /// and gets a [`Cx`] with the capabilities of `region`. What it finds with `Cx::current()`, and every task that it starts,
    /// carries no others ([`enter`] says what asupersync makes of that). When the job ends, the tasks that it started and did
    /// not wait for are cancelled, and this function returns when all of them have ended.
    ///
    /// The wall limit counts from here. When it is over, the job's next checkpoint fails, and a job that waits is woken for it.
    /// A job that was cancelled, or that ends after its wall limit, gives the reason and no result. What it did outside before
    /// stays done: whoever committed something and was then stopped has to be asked about it before a retry (905). A job that
    /// never asks at a checkpoint cannot be stopped: this function waits until it ends, and its result is lost.
    ///
    /// Every call is a job of its own and has all of `budget`. If the job panics, this function does too, after the drain.
    ///
    /// A runtime runs one job at a time, and a job waits for no other. A second one, from another thread or from inside a job, is
    /// not admitted, also not by another runtime.
    pub fn block_on_job<R, F, Fut, T>(
        &self,
        budget: Option<JobBudget>,
        region: R,
        job: F,
    ) -> Result<T, BudgetError>
    where
        R: JobRegion,
        F: FnOnce(Cx<R::Caps>, JobBudget) -> Fut + 'static,
        Fut: Future<Output = T> + 'static,
        T: Send + 'static,
    {
        let budget = budget.ok_or_else(BudgetError::missing)?;
        let _held = match self.one_job.try_lock() {
            Ok(held) => held,
            Err(TryLockError::Poisoned(by_a_panic)) => by_a_panic.into_inner(),
            Err(TryLockError::WouldBlock) => {
                return Err(not_admitted(&"the runtime runs another job"));
            }
        };
        if Cx::current().is_some() {
            return Err(not_admitted(&"a job cannot wait for another runtime's job"));
        }
        self.runtime.block_on(run_in_region(region, budget, job))
    }

    /// Whether the underlying asupersync runtime has no live tasks or I/O.
    #[must_use]
    pub fn is_quiescent(&self) -> bool {
        self.runtime.is_quiescent()
    }

    /// Structured root-region drain with bounded wait (§58.2, §58.6). The runtime takes no job afterwards.
    #[must_use]
    pub fn drain_root_region(&self, bound: Duration) -> RootDrainOutcome {
        self.runtime.drain_root_region(bound)
    }

    /// The same drain, with what was left at its end.
    #[must_use]
    pub fn shutdown_drained(&self, bound: Duration) -> RootDrainReport {
        self.runtime.shutdown_drained(bound)
    }
}

fn not_admitted(reason: &dyn fmt::Display) -> BudgetError {
    BudgetError::NotAdmitted {
        reason: reason.to_string(),
    }
}

/// Open a region for the job, run the job in it as a task, and close the region.
async fn run_in_region<R, F, Fut, T>(region: R, budget: JobBudget, job: F) -> Result<T, BudgetError>
where
    R: JobRegion,
    F: FnOnce(Cx<R::Caps>, JobBudget) -> Fut + 'static,
    Fut: Future<Output = T> + 'static,
    T: Send + 'static,
{
    let here = Cx::current().ok_or_else(|| not_admitted(&"the runtime has no context"))?;
    let start = here.now();
    let limits = budget.to_asupersync_budget(Some(start));
    let spec = ChildRegionSpec::inherit().with_budget(limits);
    let own = here.open_child_region(spec).await;
    let own = own.map_err(|error| not_admitted(&error))?;
    let task = own
        .cx()
        .spawn_local(move |cx| as_task(region, cx, budget, job));
    let mut task = task.map_err(|error| not_admitted(&error))?;
    // The runtime wakes each task of the region at the wall limit, so a job that waits hears of it too.
    let ended = task.join(&here).await;
    let closed = own.close().await;
    let elapsed_ns = here.now().duration_since(start);
    let (given, stopped) = match ended {
        Ok((given, stopped)) => (Some(given), stopped),
        Err(JoinError::Cancelled(reason)) => (None, Some(reason.kind)),
        Err(JoinError::Panicked(panic)) => {
            std::panic::resume_unwind(Box::new(panic.message().to_owned()))
        }
        Err(error) => return Err(not_admitted(&error)),
    };
    closed.map_err(|error| not_admitted(&error))?;
    let late = elapsed_ns >= budget.declaration().wall_ns;
    if let Some(kind) = stopped.or(late.then_some(CancelKind::Deadline)) {
        return Err(BudgetError::cancelled(kind, &budget, elapsed_ns));
    }
    given.ok_or_else(|| not_admitted(&"the job gave no result"))
}

/// The job as a task of its region. Gives its result, and why it was cancelled if it was.
async fn as_task<R, F, Fut, T>(
    region: R,
    cx: Cx,
    budget: JobBudget,
    job: F,
) -> (T, Option<CancelKind>)
where
    R: JobRegion,
    F: FnOnce(Cx<R::Caps>, JobBudget) -> Fut,
    Fut: Future<Output = T>,
{
    let cx = enter(region, &cx);
    let work = {
        let _narrowed = cx.clone().set_current_restricted();
        job(cx.clone(), budget)
    };
    let mut work = pin!(work);
    // The runtime installs the task's full context for every turn, so it is narrowed for every turn.
    let given = poll_fn(|turn| {
        let _narrowed = cx.clone().set_current_restricted();
        work.as_mut().poll(turn)
    })
    .await;
    let kind = || cx.cancel_reason().map_or(CancelKind::User, |why| why.kind);
    (given, cx.is_cancel_requested().then(kind))
}

/// Standalone production entropy attestation (§58.4; P1 ruling S1 G02-19).
///
/// Returns `Ok(())` only when the profile is `Production`, the effective entropy
/// source id is `"os"`, and `receipt.entropy_source == "os"`. Otherwise raises
/// registered refusal **719** subcase `runtime_entropy_mismatch` (`forl-runtime`, exit 3).
pub fn attest_production_entropy(
    profile: RuntimeProfile,
    effective_source_id: &str,
    receipt: EntropyReceipt,
) -> Result<(), Box<Refusal>> {
    let ok = matches!(profile, RuntimeProfile::Production)
        && effective_source_id == "os"
        && receipt.profile == "production"
        && receipt.entropy_source == "os";
    if ok {
        return Ok(());
    }
    let detail = format!(
        "production entropy attestation failed: profile={}, effective_source={effective_source_id:?}, receipt_source={:?}",
        profile.as_str(),
        receipt.entropy_source
    );
    let refusal = Refusal::new(719, Some("runtime_entropy_mismatch"), RAISED_BY, detail)
        .expect("719 runtime_entropy_mismatch is registered for forl-runtime");
    Err(Box::new(refusal))
}

/// Enable asupersync strict-entropy isolation for a world-stepping scope (§58.4).
#[must_use]
pub fn enter_world_step_strict_entropy() -> StrictEntropyGuard {
    StrictEntropyGuard::new()
}

/// §58.6 runtime outcome produced by cancellation or budget mapping.
///
/// Contains NO wall time and NO trace fingerprint (INV-RT-04).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeOutcome {
    Cancelled {
        kind: CancelKind,
        resumable_checkpoint: Option<Digest32>,
        budget: JobBudget,
    },
    Refused(Box<Refusal>),
    Indeterminate {
        kind: CancelKind,
        query: String,
        refusal: Box<Refusal>,
    },
}

/// Map every [`CancelKind`] (all 11 variants) to its §58.6 FORL runtime outcome.
///
/// - Any cancel while `in_commit` is true yields `Indeterminate` with **905** (exit 9).
/// - `User`, `Shutdown`, `ParentCancelled`, `LinkedExit` -> `Cancelled { resumable_checkpoint }`.
/// - `Timeout`, `Deadline` -> `Cancelled { resumable_checkpoint: None }` with the budget recorded.
/// - `PollQuota`, `CostBudget` -> `Refused(903)` (exit 4).
/// - `RaceLost`, `FailFast` -> `Cancelled { resumable_checkpoint: None }` (loser drains).
/// - `ResourceUnavailable` -> `Indeterminate(905)` when `external_effect_possible`, else `Refused(903)`.
pub fn map_cancel_kind(
    kind: CancelKind,
    in_commit: bool,
    external_effect_possible: bool,
    budget: JobBudget,
    resumable_checkpoint: Option<Digest32>,
) -> Result<RuntimeOutcome, RegistryError> {
    if in_commit {
        let refusal = Refusal::new(
            905,
            None,
            RAISED_BY,
            format!("cancelled during commit ({kind:?}); resolve effect state before any retry"),
        )?;
        return Ok(RuntimeOutcome::Indeterminate {
            kind,
            query: "query_commit_anchor".into(),
            refusal: Box::new(refusal),
        });
    }
    match kind {
        CancelKind::User
        | CancelKind::Shutdown
        | CancelKind::ParentCancelled
        | CancelKind::LinkedExit => Ok(RuntimeOutcome::Cancelled {
            kind,
            resumable_checkpoint,
            budget,
        }),
        CancelKind::Timeout
        | CancelKind::Deadline
        | CancelKind::RaceLost
        | CancelKind::FailFast => Ok(RuntimeOutcome::Cancelled {
            kind,
            resumable_checkpoint: None,
            budget,
        }),
        CancelKind::PollQuota | CancelKind::CostBudget => {
            let refusal = Refusal::new(
                903,
                None,
                RAISED_BY,
                format!("runtime budget exhausted via {kind:?}"),
            )?;
            Ok(RuntimeOutcome::Refused(Box::new(refusal)))
        }
        CancelKind::ResourceUnavailable => {
            if external_effect_possible {
                let refusal = Refusal::new(
                    905,
                    None,
                    RAISED_BY,
                    "resource unavailable after possible external effect; resolve before retry"
                        .into(),
                )?;
                Ok(RuntimeOutcome::Indeterminate {
                    kind,
                    query: "query_external_effect".into(),
                    refusal: Box::new(refusal),
                })
            } else {
                let refusal = Refusal::new(
                    903,
                    None,
                    RAISED_BY,
                    "resource unavailable before external effect".into(),
                )?;
                Ok(RuntimeOutcome::Refused(Box::new(refusal)))
            }
        }
    }
}

/// Why [`under_obligation`] gave no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObligationError<E> {
    /// The task was cancelled before the obligation was opened.
    Stopped(CancelKind),
    /// The region takes no obligation, or the context belongs to no running task.
    NotOpened(String),
    /// The work failed, and the obligation is aborted.
    Work(E),
}

/// An open obligation. Unless it is committed it is aborted, also when the work panics or nobody waits for it any more. asupersync
/// takes a token that is only dropped for a leak, and panics.
struct Open<'a, Caps> {
    cx: &'a Cx<Caps>,
    token: Option<ObligationToken>,
}

impl<Caps> Drop for Open<'_, Caps> {
    fn drop(&mut self) {
        if let Some(token) = self.token.take() {
            token.abort(if self.cx.is_cancel_requested() {
                ObligationAbortReason::Cancel
            } else {
                ObligationAbortReason::Error
            });
        }
    }
}

/// Do `work` under an open obligation (§58.4, §58.6). The obligation is committed when `work` gives `Ok` and aborted in every other
/// case. A task that was cancelled earlier opens none, because its region takes none any more.
pub async fn under_obligation<Caps, T, E>(
    cx: &Cx<Caps>,
    kind: ObligationKind,
    work: impl Future<Output = Result<T, E>>,
) -> Result<T, ObligationError<E>> {
    if let Some(kind) = stopped_by(cx) {
        return Err(ObligationError::Stopped(kind));
    }
    let token = match cx.try_register_obligation_checked(kind, cx.task_id()) {
        Ok(Some(token)) => Some(token),
        Ok(None) => return Err(ObligationError::NotOpened("no running task".into())),
        Err(error) => return Err(ObligationError::NotOpened(error.to_string())),
    };
    let mut open = Open { cx, token };
    let done = work.await.map_err(ObligationError::Work)?;
    if let Some(token) = open.token.take() {
        token.commit();
    }
    Ok(done)
}

/// One atomically committed record in [`TwoPhaseCommitBuffer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommittedEntry {
    pub bytes: Vec<u8>,
    pub digest: Digest32,
}

/// Open reservation for a two-phase append (§58.6).
///
/// Dropping a reservation without calling [`TwoPhaseCommitBuffer::commit`] aborts
/// cleanly and leaves the buffer unchanged.
#[derive(Debug)]
pub struct CommitReservation {
    bytes: Vec<u8>,
    digest: Digest32,
}

impl CommitReservation {
    #[must_use]
    pub const fn digest(&self) -> Digest32 {
        self.digest
    }
}

/// In-memory cancel-atomic two-phase buffer (§58.6; BD-033).
///
/// A cancellation injected while a reservation is open leaves the record either
/// completely committed with its verified digest or completely absent, never partial.
#[derive(Clone, Debug, Default)]
pub struct TwoPhaseCommitBuffer {
    entries: Vec<CommittedEntry>,
}

impl TwoPhaseCommitBuffer {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Phase 1: stage a payload and compute its canonical digest without mutating the buffer.
    #[must_use]
    pub fn reserve(&self, payload: Vec<u8>) -> CommitReservation {
        let digest = Digest32::of(TWO_PHASE_RECORD_DOMAIN, &payload);
        CommitReservation {
            bytes: payload,
            digest,
        }
    }

    /// Phase 2: check `cx.checkpoint()` and commit atomically, or abort with `Stop::Cancelled`.
    pub fn commit<Caps>(
        &mut self,
        reservation: CommitReservation,
        cx: &Cx<Caps>,
    ) -> Result<Digest32, Stop> {
        if cx.checkpoint().is_err() {
            drop(reservation);
            return Err(Stop::Cancelled);
        }
        let digest = reservation.digest;
        self.entries.push(CommittedEntry {
            bytes: reservation.bytes,
            digest,
        });
        Ok(digest)
    }

    #[must_use]
    pub fn entries(&self) -> &[CommittedEntry] {
        &self.entries
    }

    /// Verify every committed entry matches its digest (no partial record).
    #[must_use]
    pub fn verify_all(&self) -> bool {
        self.entries
            .iter()
            .all(|e| e.digest == Digest32::of(TWO_PHASE_RECORD_DOMAIN, &e.bytes))
    }
}
