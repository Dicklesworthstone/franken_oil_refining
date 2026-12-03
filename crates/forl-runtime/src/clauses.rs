//! BD-281.1 (`G-SUB-RESOLVE` runtime clauses) primitives for `forl-runtime`:
//!
//! 1. **Lock & stack-digest preflight** ([`ExpectedLockClosure`], [`verify_lock_closure_preflight`]):
//!    validates expected lock-set and stack digests in `Candidate` or `Committed` mode before any
//!    allocation, refusing registered **901** `stack_lock_mismatch` (exit 8) on any mismatch
//!    (X1 codex #3).
//! 2. **Lost response** ([`await_reply_bounded`], [`ReplyOutcome`]): bounded reply wait that resolves
//!    dropped or missing replies to a typed [`RuntimeOutcome::Cancelled`] or
//!    [`RuntimeOutcome::Refused`] (`903`) within the declared [`JobBudget`].
//! 3. **Drain with finalizers** ([`FinalizerRegistry`], [`CancelBatchGate`]): guarantees every
//!    finalizer executes exactly once in LIFO order and detects unpublished parked cancel batches
//!    (`asupersync-wcc1f5`) before teardown.
//! 4. **Cancellation & `rest_for_one` drain** ([`RestForOneSupervisor`]): reverse-order child
//!    drain on failure or root cancel with explicit detection of cancellation-ignoring tasks.
//! 5. **No stale publication** ([`GenerationFence`], [`GenerationToken`]): enforces monotonic
//!    worker generations; cancelled or superseded generations can never publish and refuse
//!    registered **904** `worker_generation_stale` (exit 6).

use crate::budget::{BudgetLedger, JobBudget};
use crate::cx::{RAISED_BY, RuntimeOutcome, map_cancel_kind};
use asupersync::cx::Cx;
use asupersync::types::CancelKind;
use forl_types::{Digest32, Encoder, Refusal, Stop, WorkMeter, WorkUnits};
use std::collections::BTreeSet;
use std::fmt;

/// Domain tag for canonical lock-closure preflight receipts (BD-281.1 / BD-281).
pub const LOCK_PREFLIGHT_DOMAIN: &str = "forl.runtime.lock-preflight.v1";

// -------------------------------------------------------------------------------------------------
// 1. Lock & stack-digest preflight (901 stack_lock_mismatch, exit 8; X1 codex #3)
// -------------------------------------------------------------------------------------------------

/// Whether a runtime-clause suite is bound to BD-039's candidate lock or BD-281's committed lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockClosureMode {
    Candidate,
    Committed,
}

impl LockClosureMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Candidate => "candidate",
            Self::Committed => "committed",
        }
    }
}

/// Expected lock-set and stack digests supplied by the caller before allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedLockClosure {
    pub mode: LockClosureMode,
    pub lock_set_digest: Digest32,
    pub stack_digest: Digest32,
}

/// Verified preflight receipt emitted only when both expected digests match (and are non-zero).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockPreflightReceipt {
    pub mode: LockClosureMode,
    pub lock_set_digest: Digest32,
    pub stack_digest: Digest32,
    pub receipt_digest: Digest32,
}

fn is_zero_digest(d: Digest32) -> bool {
    d.as_bytes() == &[0u8; 32]
}

/// Verify `actual_lock_set` and `actual_stack` against `expected` BEFORE allocating worker state.
///
/// Refuses registered **901** `stack_lock_mismatch` (exit 8, `FixKind::UseAdmittedPin`,
/// `forl-runtime`) on any digest mismatch or all-zero placeholder digest in both `Candidate`
/// and `Committed` modes.
pub fn verify_lock_closure_preflight(
    expected: &ExpectedLockClosure,
    actual_lock_set: Digest32,
    actual_stack: Digest32,
) -> Result<LockPreflightReceipt, Box<Refusal>> {
    if is_zero_digest(expected.lock_set_digest)
        || is_zero_digest(expected.stack_digest)
        || is_zero_digest(actual_lock_set)
        || is_zero_digest(actual_stack)
    {
        let r = Refusal::new(
            901,
            None,
            RAISED_BY,
            format!(
                "lock preflight ({}) rejected all-zero placeholder digest before allocation",
                expected.mode.as_str()
            ),
        )
        .expect("901 stack_lock_mismatch is registered for forl-runtime");
        return Err(Box::new(r));
    }
    if expected.lock_set_digest != actual_lock_set || expected.stack_digest != actual_stack {
        let r = Refusal::new(
            901,
            None,
            RAISED_BY,
            format!(
                "lock preflight ({}) mismatch before allocation: expected lock={} stack={}, actual lock={} stack={}",
                expected.mode.as_str(),
                expected.lock_set_digest,
                expected.stack_digest,
                actual_lock_set,
                actual_stack
            ),
        )
        .expect("901 stack_lock_mismatch is registered for forl-runtime");
        return Err(Box::new(r));
    }
    let mut enc = Encoder::new();
    enc.field(LOCK_PREFLIGHT_DOMAIN.as_bytes());
    enc.field(expected.mode.as_str().as_bytes());
    enc.field(actual_lock_set.as_bytes());
    enc.field(actual_stack.as_bytes());
    let receipt_digest = Digest32::of(LOCK_PREFLIGHT_DOMAIN, &enc.into_bytes());
    Ok(LockPreflightReceipt {
        mode: expected.mode,
        lock_set_digest: actual_lock_set,
        stack_digest: actual_stack,
        receipt_digest,
    })
}

// -------------------------------------------------------------------------------------------------
// 2. Clause 1: Lost response (bounded reply wait within declared budget)
// -------------------------------------------------------------------------------------------------

/// Poll state of a reply slot consulted by [`await_reply_bounded`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplyPoll<T> {
    Ready(T),
    Pending,
    Dropped,
}

/// Typed resolution of a bounded reply wait (BD-281.1 clause 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplyOutcome<T> {
    Received { value: T, polls: u32 },
    Resolved(RuntimeOutcome),
}

/// Poll a reply channel up to `max_wait_steps` under a declared [`JobBudget`] and [`Cx`].
///
/// Guarantees a lost or dropped reply NEVER hangs unbounded:
/// - `ReplyPoll::Dropped` -> `RuntimeOutcome::Refused(903)` (via `CancelKind::ResourceUnavailable`,
///   no external effect);
/// - `Cx` cancellation -> `RuntimeOutcome::Cancelled { kind: CancelKind::User, .. }`;
/// - `WorkUnits` / `poll_quota` exhaustion -> `RuntimeOutcome::Refused(903)` (via
///   `CancelKind::CostBudget`);
/// - `max_wait_steps` exhausted -> `RuntimeOutcome::Cancelled { kind: CancelKind::Deadline, .. }`.
pub fn await_reply_bounded<Caps, T, F>(
    cx: &Cx<Caps>,
    budget: JobBudget,
    max_wait_steps: u32,
    mut poll_reply: F,
) -> ReplyOutcome<T>
where
    F: FnMut(u32) -> ReplyPoll<T>,
{
    if cx.checkpoint().is_err() {
        let out = map_cancel_kind(CancelKind::User, false, false, budget, None)
            .expect("User cancel maps cleanly");
        return ReplyOutcome::Resolved(out);
    }
    let mut ledger = match BudgetLedger::new(Some(budget), 1) {
        Ok(l) => l,
        Err(_) => {
            let out = map_cancel_kind(CancelKind::CostBudget, false, false, budget, None)
                .expect("CostBudget maps cleanly to 903");
            return ReplyOutcome::Resolved(out);
        }
    };
    let mut probe = || cx.checkpoint().is_err();
    let mut attempt = match ledger.begin_attempt(&mut probe) {
        Ok(a) => a,
        Err(_) => {
            let out = map_cancel_kind(CancelKind::CostBudget, false, false, budget, None)
                .expect("CostBudget maps cleanly to 903");
            return ReplyOutcome::Resolved(out);
        }
    };

    for step in 1..=max_wait_steps {
        match attempt.charge(WorkUnits(1)) {
            Ok(()) => {}
            Err(Stop::Cancelled) => {
                let _ = attempt.finish(0);
                let out = map_cancel_kind(CancelKind::User, false, false, budget, None)
                    .expect("User cancel maps cleanly");
                return ReplyOutcome::Resolved(out);
            }
            Err(Stop::Budget) => {
                let _ = attempt.finish(0);
                let out = map_cancel_kind(CancelKind::CostBudget, false, false, budget, None)
                    .expect("CostBudget maps cleanly to 903");
                return ReplyOutcome::Resolved(out);
            }
        }
        match poll_reply(step) {
            ReplyPoll::Ready(value) => {
                let _ = attempt.finish(0);
                return ReplyOutcome::Received { value, polls: step };
            }
            ReplyPoll::Dropped => {
                let _ = attempt.finish(0);
                let out =
                    map_cancel_kind(CancelKind::ResourceUnavailable, false, false, budget, None)
                        .expect("ResourceUnavailable before effect maps cleanly to 903");
                return ReplyOutcome::Resolved(out);
            }
            ReplyPoll::Pending => {}
        }
    }

    let _ = attempt.finish(0);
    let out = map_cancel_kind(CancelKind::Deadline, false, false, budget, None)
        .expect("Deadline maps cleanly");
    ReplyOutcome::Resolved(out)
}

// -------------------------------------------------------------------------------------------------
// 3. Clause 2: Drain with finalizers + asupersync-wcc1f5 cancel-batch gate
// -------------------------------------------------------------------------------------------------

/// Failure detected when auditing region finalizer drain or cancel-batch publication.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrainAuditError {
    SkippedFinalizers(Vec<String>),
    DuplicateFinalizerRun { name: String, count: usize },
    UnpublishedCancelBatches { pending: usize },
}

impl fmt::Display for DrainAuditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SkippedFinalizers(names) => {
                write!(f, "finalizers skipped at drain: {}", names.join(", "))
            }
            Self::DuplicateFinalizerRun { name, count } => {
                write!(f, "finalizer `{name}` ran {count} times (expected 1)")
            }
            Self::UnpublishedCancelBatches { pending } => {
                write!(
                    f,
                    "{pending} parked cancel batch(es) remain unpublished at drain (asupersync-wcc1f5)"
                )
            }
        }
    }
}

impl std::error::Error for DrainAuditError {}

struct FinalizerEntry {
    name: String,
    runs: usize,
    action: Option<Box<dyn FnOnce() + Send>>,
}

/// LIFO finalizer registry verifying every registered finalizer runs exactly once at teardown.
#[derive(Default)]
pub struct FinalizerRegistry {
    entries: Vec<FinalizerEntry>,
    run_order: Vec<String>,
}

impl FinalizerRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<F>(&mut self, name: impl Into<String>, action: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.entries.push(FinalizerEntry {
            name: name.into(),
            runs: 0,
            action: Some(Box::new(action)),
        });
    }

    /// Execute all pending finalizers in LIFO (reverse registration) order.
    pub fn drain_all(&mut self) {
        for entry in self.entries.iter_mut().rev() {
            if let Some(f) = entry.action.take() {
                f();
                entry.runs += 1;
                self.run_order.push(entry.name.clone());
            }
        }
    }

    /// Planted-defect helper: drain all finalizers EXCEPT `skip_name` (used to prove
    /// [`Self::verify_all_ran_once`] catches a skipped finalizer).
    pub fn drain_skipping(&mut self, skip_name: &str) {
        for entry in self.entries.iter_mut().rev() {
            if entry.name == skip_name {
                continue;
            }
            if let Some(f) = entry.action.take() {
                f();
                entry.runs += 1;
                self.run_order.push(entry.name.clone());
            }
        }
    }

    #[must_use]
    pub fn run_order(&self) -> &[String] {
        &self.run_order
    }

    /// Verify every registered finalizer executed exactly once.
    pub fn verify_all_ran_once(&self) -> Result<(), DrainAuditError> {
        let mut skipped = Vec::new();
        for entry in &self.entries {
            if entry.runs == 0 {
                skipped.push(entry.name.clone());
            } else if entry.runs > 1 {
                return Err(DrainAuditError::DuplicateFinalizerRun {
                    name: entry.name.clone(),
                    count: entry.runs,
                });
            }
        }
        if !skipped.is_empty() {
            return Err(DrainAuditError::SkippedFinalizers(skipped));
        }
        Ok(())
    }
}

/// Gate tracking parked cancel batches to catch `asupersync-wcc1f5` (unpublished cancel batch at
/// region drain; §58.8).
#[derive(Clone, Debug, Default)]
pub struct CancelBatchGate {
    parked_batches: Vec<u64>,
    published_batches: Vec<u64>,
}

impl CancelBatchGate {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn park_cancel_batch(&mut self, batch_id: u64) {
        self.parked_batches.push(batch_id);
    }

    /// Flush all parked cancel batches into the published set before quiescence check.
    pub fn flush_and_publish(&mut self) -> usize {
        let n = self.parked_batches.len();
        self.published_batches.append(&mut self.parked_batches);
        n
    }

    #[must_use]
    pub fn published(&self) -> &[u64] {
        &self.published_batches
    }

    /// Assert zero parked cancel batches remain unpublished at drain (`asupersync-wcc1f5`).
    pub fn verify_no_unpublished_batches(&self) -> Result<(), DrainAuditError> {
        if !self.parked_batches.is_empty() {
            return Err(DrainAuditError::UnpublishedCancelBatches {
                pending: self.parked_batches.len(),
            });
        }
        Ok(())
    }
}

// -------------------------------------------------------------------------------------------------
// 4. Clause 3: Cancellation & rest_for_one drain order
// -------------------------------------------------------------------------------------------------

/// Child descriptor registered with [`RestForOneSupervisor`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupervisedChild {
    pub name: String,
    /// When false, simulates a planted cancellation-ignoring task that refuses to drain.
    pub honors_cancel: bool,
}

/// Failure when a supervised child ignores cancellation during drain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnresponsiveChildError {
    pub child: String,
}

impl fmt::Display for UnresponsiveChildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "supervised child `{}` ignored cancellation and failed to drain",
            self.child
        )
    }
}

impl std::error::Error for UnresponsiveChildError {}

/// Ordered `rest_for_one` child supervisor (§58.4, BD-281.1 clause 3).
///
/// When child at `failed_index` fails (or the root region cancels from index `0`), all children
/// from the newest down to `failed_index` are drained in strict reverse order.
#[derive(Clone, Debug, Default)]
pub struct RestForOneSupervisor {
    children: Vec<SupervisedChild>,
}

impl RestForOneSupervisor {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_child(&mut self, name: impl Into<String>, honors_cancel: bool) {
        self.children.push(SupervisedChild {
            name: name.into(),
            honors_cancel,
        });
    }

    /// Drain children from the tail down to `from_index` (inclusive) in strict `rest_for_one`
    /// reverse order. Returns the exact drain sequence, or [`UnresponsiveChildError`] if a child
    /// ignores cancellation.
    pub fn drain_rest_for_one(
        &self,
        from_index: usize,
    ) -> Result<Vec<String>, UnresponsiveChildError> {
        let mut drained = Vec::new();
        if from_index >= self.children.len() {
            return Ok(drained);
        }
        for child in self.children[from_index..].iter().rev() {
            if !child.honors_cancel {
                return Err(UnresponsiveChildError {
                    child: child.name.clone(),
                });
            }
            drained.push(child.name.clone());
        }
        Ok(drained)
    }
}

// -------------------------------------------------------------------------------------------------
// 5. Clause 4: No stale publication (904 worker_generation_stale, exit 6)
// -------------------------------------------------------------------------------------------------

/// Monotonic worker generation handle issued by [`GenerationFence`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GenerationToken(u64);

impl GenerationToken {
    #[must_use]
    pub const fn generation(self) -> u64 {
        self.0
    }
}

/// Monotonic publication fence guaranteeing cancelled or superseded worker generations NEVER
/// publish (§58.8; BD-281.1 clause 4).
///
/// Any late write from a cancelled or superseded generation refuses registered **904**
/// `worker_generation_stale` (exit 6, `FixKind::Reanchor`, `forl-runtime`) without mutating
/// published state.
#[derive(Clone, Debug)]
pub struct GenerationFence<T> {
    active_generation: u64,
    cancelled_generations: BTreeSet<u64>,
    published: Vec<(u64, T)>,
}

impl<T> Default for GenerationFence<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> GenerationFence<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            active_generation: 0,
            cancelled_generations: BTreeSet::new(),
            published: Vec::new(),
        }
    }

    /// Issue a new active generation, superseding all prior generations.
    pub fn issue_generation(&mut self) -> GenerationToken {
        self.active_generation = self
            .active_generation
            .checked_add(1)
            .expect("worker generation counter overflow");
        GenerationToken(self.active_generation)
    }

    /// Permanently cancel `token`; even if `token` is currently active it may never publish.
    pub fn cancel_generation(&mut self, token: GenerationToken) {
        self.cancelled_generations.insert(token.0);
    }

    #[must_use]
    pub const fn active_generation(&self) -> u64 {
        self.active_generation
    }

    #[must_use]
    pub fn is_admitted(&self, token: GenerationToken) -> bool {
        token.0 > 0
            && token.0 == self.active_generation
            && !self.cancelled_generations.contains(&token.0)
    }

    /// Attempt to publish `value` under `token`.
    ///
    /// Refuses registered **904** `worker_generation_stale` (exit 6, `forl-runtime`) if `token`
    /// has been superseded or cancelled, leaving [`Self::published`] completely unchanged.
    pub fn publish(&mut self, token: GenerationToken, value: T) -> Result<u64, Box<Refusal>> {
        if !self.is_admitted(token) {
            let reason = if self.cancelled_generations.contains(&token.0) {
                format!(
                    "worker generation {} was cancelled and cannot publish (active={})",
                    token.0, self.active_generation
                )
            } else {
                format!(
                    "worker generation {} is stale (active={})",
                    token.0, self.active_generation
                )
            };
            let refusal = Refusal::new(904, None, RAISED_BY, reason)
                .expect("904 worker_generation_stale is registered for forl-runtime");
            return Err(Box::new(refusal));
        }
        self.published.push((token.0, value));
        Ok(token.0)
    }

    #[must_use]
    pub fn published(&self) -> &[(u64, T)] {
        &self.published
    }
}
