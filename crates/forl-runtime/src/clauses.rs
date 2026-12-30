//! What the runtime clauses of `G-SUB-RESOLVE` need from this crate (BD-281.1):
//!
//! 1. the preflight that binds a run to one set of locks ([`lock_digests`], [`verify_lock_closure_preflight`]): another
//!    `Cargo.lock` or `franken-stack.lock` refuses **901** `stack_lock_mismatch` (exit 8) before anything is allocated;
//! 2. a question to a server that cannot wait for ever ([`ask`]);
//! 3. the supervisor of the root region, which restarts `rest_for_one` ([`RestForOne`]);
//! 4. the fence that keeps a worker of an earlier generation from publishing ([`GenerationFence`]): **904**
//!    `worker_generation_stale` (exit 6).
//!
//! Finalizers, cancellation, races and the drain are asupersync's own. The scenarios in `examples/bd_281_1` try them as they are.

use crate::budget::JobBudget;
use crate::cx::{RAISED_BY, RuntimeOutcome, map_cancel_kind};
use asupersync::cx::{Cx, Scope};
use asupersync::gen_server::{CallError, GenServer, GenServerRef};
use asupersync::runtime::{RuntimeState, SpawnError};
use asupersync::supervision::{
    BackoffStrategy, ChildSpec, ManagedChildBinding, ManagedChildFactory, ManagedRestartMode,
    ManagedSupervisor, ManagedSupervisorBindError, RestartPolicy, SupervisionConfig,
    SupervisorBuilder,
};
use asupersync::types::{CancelKind, TaskId, policy::FailFast};
use forl_types::{Digest32, Encoder, Refusal};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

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

/// The two digests that bind a run (plan §62.6), from each lock's path in the repository and its text, in any order.
///
/// The first is that of the lock set: `Cargo.lock`, `franken-stack.lock` and the locks of the islands. A receipt that names
/// the same locks has the same digest as its `stack_lock`. The second is that of `franken-stack.lock` (BD-039) alone. If the
/// set has none, it is all zeros, which [`verify_lock_closure_preflight`] never admits.
#[must_use]
pub fn lock_digests(locks: &[(&str, &str)]) -> (Digest32, Digest32) {
    let of = |text: &str| Digest32::of_content(text.as_bytes());
    let sorted: BTreeMap<&str, Digest32> =
        locks.iter().map(|(path, text)| (*path, of(text))).collect();
    let lines = sorted.iter().map(|(path, lock)| format!("{path} {lock}\n"));
    let set = format!("forl.stack_lock.v1\n{}", lines.collect::<String>());
    let stack = sorted.get("franken-stack.lock").copied();
    (of(&set), stack.unwrap_or(Digest32::from_bytes([0; 32])))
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
// 2. A question to a server
// -------------------------------------------------------------------------------------------------

/// Ask a server and wait for its answer no longer than the job may. `cx` is the context of the task that asks. The runtime wakes a
/// waiting task at the deadline of its budget, so a job's question ends with the job's wall limit, also if the server keeps it for
/// ever. A task without a deadline would wait as long as the server lives.
///
/// Every end without an answer is the outcome that §58.6 gives to its reason. A server that stopped or hung up counts as a resource
/// that is gone: 903, or 905 if `effect_possible`, because the server may have done something outside before its answer was lost.
///
/// The task must live in a region below the root. asupersync gives an open answer to the region of whoever asked.
pub async fn ask<S: GenServer>(
    cx: &Cx,
    server: &GenServerRef<S>,
    question: S::Call,
    budget: JobBudget,
    effect_possible: bool,
) -> Result<S::Reply, RuntimeOutcome> {
    let kind = match server.call(cx, question).await {
        Ok(answer) => return Ok(answer),
        Err(CallError::Cancelled(reason)) => reason.kind,
        Err(CallError::NoReply | CallError::ServerStopped) => CancelKind::ResourceUnavailable,
    };
    let outcome = map_cancel_kind(kind, false, effect_possible, budget, None);
    Err(outcome.expect("903 and 905 are registered for forl-runtime"))
}

// -------------------------------------------------------------------------------------------------
// 3. The supervisor of the root region
// -------------------------------------------------------------------------------------------------

/// The children of a region in the order in which they start (§58.4), each with what starts it. When one fails, it and every later
/// one are cancelled, drained and started again in that order. At the end all are cancelled, and the last one is joined first.
///
/// Each child runs in a region of its own, with everything that it starts.
pub struct RestForOne<E> {
    tree: SupervisorBuilder,
    children: Vec<ManagedChildBinding<E>>,
}

impl<E: Send + 'static> RestForOne<E> {
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            tree: SupervisorBuilder::new(name).with_restart_policy(RestartPolicy::RestForOne),
            children: Vec::new(),
        }
    }

    /// Add the next child. `mode` says after which end it starts again.
    #[must_use]
    pub fn child(
        mut self,
        name: &str,
        mode: ManagedRestartMode,
        start: impl ManagedChildFactory<E>,
    ) -> Self {
        self.tree = self.tree.child(ChildSpec::new(name, never_started));
        self.children
            .push(ManagedChildBinding::new(name, mode, start));
        self
    }

    /// The supervisor, which allows `restarts` restarts within `window`. It runs when its `run` or `spawn` is called.
    pub fn supervisor(
        self,
        restarts: u32,
        window: Duration,
    ) -> Result<ManagedSupervisor<E>, ManagedSupervisorBindError> {
        let tree = self
            .tree
            .compile()
            .map_err(ManagedSupervisorBindError::Topology)?;
        let config =
            SupervisionConfig::rest_for_one(restarts, window).with_backoff(BackoffStrategy::None);
        tree.bind_managed(self.children, config)
    }
}

/// asupersync asks each child for the start function of its older supervisors too. A managed one never calls it.
fn never_started(
    _: &Scope<'static, FailFast>,
    _: &mut RuntimeState,
    _: &Cx,
) -> Result<TaskId, SpawnError> {
    unreachable!("a managed child starts through its factory")
}

// -------------------------------------------------------------------------------------------------
// 4. No stale publication (904 worker_generation_stale, exit 6)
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
