//! The runtime clauses of `G-SUB-RESOLVE` as lab scenarios (BD-281.1). The tests run them, and so does the sweep of
//! `scripts/e2e/bd_281_1_runtime_clauses.sh`.
//!
//! Every scenario runs asupersync's own servers, finalizers, cancellations, races and supervisors, and gives what it found wrong.
//! A planted fault takes the place of one honest part, and the same check has to find it.

use forl_runtime::{
    AsupersyncBudget, CancelKind, CancelReason, Cx, ForlLabConfig, ForlRuntime, GenServer,
    GenServerRef, GenerationFence, JobBudget, JobBudgetDecl, LabRuntime, ManagedGeneration,
    ManagedRestartMode, ObligationKind, OperationsRegion, Outcome, RegionId, RegionState, Reply,
    RestForOne, RetryPolicy, RootDrainOutcome, RuntimeOutcome, ScratchQuota, ask, cancel_region,
    map_cancel_kind, run_lab_scenario, stopped_by, under_obligation,
};
use forl_types::{Digest32, WorkUnits};
use std::future::{Future, pending};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::task::{Context, Poll};
use std::time::Duration;

/// What a scenario or the lab found wrong, in words. Empty for a clause that holds.
pub type Findings = Vec<String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Whoever asks a server has no deadline.
    DeadlineFreeWaiter,
    /// A finalizer is taken from its region, reported as run, and never runs.
    SkippedFinalizer,
    /// `asupersync-wcc1f5`: the batch of a cancellation is thrown away instead of published.
    UnpublishedCancel,
    /// A task that is cancelled drops its obligation and settles nothing.
    ForgottenObligation,
    /// A supervised child ignores its cancellation.
    DeafChild,
    /// A worker writes although the fence refused it.
    PublisherPastTheFence,
}

/// A fault, its name in the record, and what the check says when it has found it.
pub struct Plant {
    pub name: &'static str,
    pub fault: Fault,
    pub sign: &'static str,
}

/// A scenario, the clause of BD-281.1 that it belongs to, and the faults that its check must find.
pub struct Clause {
    pub number: u32,
    pub name: &'static str,
    pub scenario: fn(&mut LabRuntime, Option<Fault>) -> Findings,
    pub plants: &'static [Plant],
}

pub const CLAUSES: [Clause; 6] = [
    Clause {
        number: 1,
        name: "lost_response",
        scenario: lost_response,
        plants: &[Plant {
            name: "deadline_free_waiter",
            fault: Fault::DeadlineFreeWaiter,
            sign: "Keeps: whoever asked still waits",
        }],
    },
    Clause {
        number: 2,
        name: "drain",
        scenario: drain,
        plants: &[
            Plant {
                name: "skipped_finalizer",
                fault: Fault::SkippedFinalizer,
                sign: "the finalizer `third` ran 0 times",
            },
            Plant {
                name: "unpublished_cancel_batch",
                fault: Fault::UnpublishedCancel,
                sign: "the task `waits` never heard that it was cancelled",
            },
            Plant {
                name: "forgotten_obligation",
                fault: Fault::ForgottenObligation,
                sign: "oracle obligation_leak",
            },
        ],
    },
    Clause {
        number: 3,
        name: "cancel_kinds",
        scenario: cancel_kinds,
        plants: &[],
    },
    Clause {
        number: 3,
        name: "race",
        scenario: race,
        plants: &[],
    },
    Clause {
        number: 3,
        name: "rest_for_one",
        scenario: rest_for_one,
        plants: &[Plant {
            name: "deaf_child",
            fault: Fault::DeafChild,
            sign: "the supervisor never ended",
        }],
    },
    Clause {
        number: 4,
        name: "publication",
        scenario: publication,
        plants: &[Plant {
            name: "publisher_past_the_fence",
            fault: Fault::PublisherPastTheFence,
            sign: "after its end",
        }],
    },
];

/// One run of a clause: what its own check found, and what the lab and its oracles did.
pub fn judge(clause: &Clause, seed: u64, fault: Option<Fault>) -> Findings {
    let mut found = Findings::new();
    let report = run_lab_scenario(ForlLabConfig::new(seed), |lab| {
        found = (clause.scenario)(lab, fault);
    });
    if !report.quiescent {
        found.push("the runtime does not come to rest".into());
    }
    if report.panicked_tasks > 0 {
        found.push(format!("{} tasks panicked", report.panicked_tasks));
    }
    let oracles = report.oracle_failures.iter();
    found.extend(oracles.map(|name| format!("oracle {name}")));
    found.extend(report.invariant_violations);
    found
}

/// Whether the clause's check finds a planted fault on a seed, and says so in its own words.
pub fn finds(clause: &Clause, seed: u64, plant: &Plant) -> bool {
    let found = judge(clause, seed, Some(plant.fault));
    found.iter().any(|line| line.contains(plant.sign))
}

// ---------------------------------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------------------------------

/// What several tasks write and the check reads.
struct Shared<T>(Arc<Mutex<T>>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: Default> Default for Shared<T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

impl<T> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, T> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Hand the thread back once, so that another task or a cancellation can come in between.
struct Pause(bool);

const fn pause() -> Pause {
    Pause(false)
}

impl Future for Pause {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

/// Wait without an end, until the task is cancelled.
async fn parked(cx: &Cx) {
    cx.cancelled().await;
    let _ = cx.checkpoint();
}

fn here() -> Cx {
    Cx::current().expect("a task of the lab has a context")
}

fn spawn_within(
    lab: &mut LabRuntime,
    region: RegionId,
    limits: AsupersyncBudget,
    work: impl Future<Output = ()> + Send + 'static,
) {
    let made = lab.state.create_task(region, limits, work);
    let (task, _) = made.expect("the region takes a task");
    lab.scheduler.lock().schedule(task, 0);
}

fn spawn(lab: &mut LabRuntime, region: RegionId, work: impl Future<Output = ()> + Send + 'static) {
    spawn_within(lab, region, AsupersyncBudget::INFINITE, work);
}

fn region_below(lab: &mut LabRuntime, parent: RegionId) -> RegionId {
    let made = lab
        .state
        .create_child_region(parent, AsupersyncBudget::INFINITE);
    made.expect("a region below")
}

/// Run on until nothing can run any more. While every task waits, the lab's clock goes to the next alarm.
fn run(lab: &mut LabRuntime) {
    loop {
        lab.run_until_idle();
        let steps_left = lab.config().max_steps.is_none_or(|most| lab.steps() < most);
        if lab.is_quiescent() || lab.next_timer_deadline().is_none() || !steps_left {
            return;
        }
        lab.advance_to_next_timer();
    }
}

/// Run on until the regions have no finalizer left that could run. The lab hands a region its next finalizer only when it takes a step,
/// and with nothing else to do it takes none.
fn run_with_finalizers(lab: &mut LabRuntime, regions: &[RegionId]) {
    let left = |lab: &LabRuntime| -> usize {
        let counts = regions
            .iter()
            .map(|of| lab.state.region_finalizer_count(*of));
        counts.sum()
    };
    loop {
        run(lab);
        let before = left(lab);
        lab.step_for_test();
        if left(lab) == before {
            return;
        }
    }
}

/// Let some turns pass before the next thing happens, by the seed.
fn some_turns(lab: &mut LabRuntime) {
    for _ in 0..lab.config().seed % 23 {
        lab.step_for_test();
    }
}

/// What must be left when everything was cancelled: nothing.
fn at_rest(lab: &LabRuntime, found: &mut Findings) {
    let left = [
        ("tasks", lab.state.live_task_count()),
        ("obligations", lab.state.pending_obligation_count()),
        ("regions", lab.state.live_region_count()),
    ];
    for (what, count) in left {
        if count > 0 {
            found.push(format!("{count} {what} are left"));
        }
    }
    if !lab.is_quiescent() {
        found.push("the runtime is not at rest after the drain".into());
    }
}

fn budget_of(wall_ns: u64) -> JobBudget {
    let declared = JobBudgetDecl {
        cores: 1,
        mem_bytes: 64 << 20,
        wall_ns,
        work: WorkUnits(1_000),
        poll_quota: 64,
        priority: 128,
        retries: RetryPolicy::new(1).expect("one attempt"),
        scratch: ScratchQuota::new(0, 0),
    };
    JobBudget::new(declared).expect("a valid budget")
}

fn budget() -> JobBudget {
    budget_of(1_000_000_000)
}

/// An outcome in the words of §58.6.
fn in_words(outcome: &RuntimeOutcome) -> String {
    match outcome {
        RuntimeOutcome::Cancelled {
            kind,
            resumable_checkpoint,
            ..
        } => match resumable_checkpoint {
            Some(_) => format!("cancelled by {kind:?}, may go on"),
            None => format!("cancelled by {kind:?}"),
        },
        RuntimeOutcome::Refused(refusal) => {
            let (code, exit) = (refusal.code().value(), refusal.exit().value());
            format!("refused {code}, exit {exit}")
        }
        RuntimeOutcome::Indeterminate { refusal, .. } => {
            format!("indeterminate, {}", refusal.code().value())
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Clause 1: a lost response
// ---------------------------------------------------------------------------------------------------------------------

/// What a server does with a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Habit {
    Answers,
    HangsUp,
    /// The question is taken and its answer never comes.
    Keeps,
}

struct Desk {
    habit: Habit,
    kept: Vec<Reply<u64>>,
}

impl GenServer for Desk {
    type Call = u64;
    type Reply = u64;
    type Cast = ();
    type Info = ();

    fn handle_call(
        &mut self,
        _cx: &Cx,
        question: u64,
        reply: Reply<u64>,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        match self.habit {
            Habit::Answers => {
                let _ = reply.send(question + 1);
            }
            Habit::HangsUp => {
                let _ = reply.abort();
            }
            Habit::Keeps => self.kept.push(reply),
        }
        Box::pin(async {})
    }
}

const HABITS: [Habit; 3] = [Habit::Answers, Habit::HangsUp, Habit::Keeps];

/// Start a server of each habit in a region. They serve until it is cancelled.
fn open_desks(lab: &mut LabRuntime, office: RegionId) -> Vec<(Habit, GenServerRef<Desk>)> {
    let desks = Shared::<Vec<(Habit, GenServerRef<Desk>)>>::default();
    let out = desks.clone();
    spawn(lab, office, async move {
        let cx = here();
        let servers = HABITS.map(|habit| {
            let kept = Vec::new();
            let server = cx.spawn_gen_server(Desk { habit, kept }, 4);
            (habit, server.expect("a server"))
        });
        let known = servers.iter().map(|(habit, of)| (*habit, of.server_ref()));
        out.lock().extend(known);
        parked(&cx).await;
    });
    lab.run_until_idle();
    std::mem::take(&mut *desks.lock())
}

fn said(end: Result<u64, RuntimeOutcome>) -> String {
    end.map_or_else(|outcome| in_words(&outcome), |answer| answer.to_string())
}

/// Jobs ask servers that answer, hang up and keep the question. Two more ask the one that hangs up: one job may have had an effect
/// outside by then, and the other asks again and again. Each has its end within its budget, before anybody cancels anything.
fn lost_response(lab: &mut LabRuntime, fault: Option<Fault>) -> Findings {
    let budget = budget();
    let wall_ns = budget.declaration().wall_ns;
    let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
    let office = region_below(lab, root);
    let desks = open_desks(lab, office);

    let asked_at = lab.now();
    let limited = budget.to_asupersync_budget(Some(asked_at));
    let limits = match fault {
        Some(Fault::DeadlineFreeWaiter) => AsupersyncBudget::INFINITE,
        _ => limited,
    };
    let ends = Shared::<Vec<(String, u64, String)>>::default();
    for (habit, desk) in desks {
        if habit == Habit::HangsUp {
            let (desk, ends) = (desk.clone(), ends.clone());
            spawn_within(lab, office, limited, async move {
                let cx = here();
                // Every question costs turns, so the quota of the job ends the asking.
                let (last, stopped) = loop {
                    let last = ask(&cx, &desk, 41, budget, false).await;
                    if let Some(kind) = stopped_by(&cx) {
                        break (last, kind);
                    }
                };
                let took = cx.now().duration_since(asked_at);
                let last = format!("{} for {stopped:?}", said(last));
                ends.lock().push(("AsksAgain".into(), took, last));
            });
        }
        if habit == Habit::HangsUp {
            let (desk, ends) = (desk.clone(), ends.clone());
            spawn_within(lab, office, limited, async move {
                let cx = here();
                let answer = ask(&cx, &desk, 41, budget, true).await;
                let took = cx.now().duration_since(asked_at);
                ends.lock()
                    .push(("AfterAnEffect".into(), took, said(answer)));
            });
        }
        let ends = ends.clone();
        spawn_within(lab, office, limits, async move {
            let cx = here();
            let answer = ask(&cx, &desk, 41, budget, false).await;
            let took = cx.now().duration_since(asked_at);
            ends.lock().push((format!("{habit:?}"), took, said(answer)));
        });
    }
    run(lab);

    let mut found = Findings::new();
    let wanted = [
        ("Answers", "42"),
        ("HangsUp", "refused 903, exit 4"),
        ("Keeps", "cancelled by Deadline"),
        ("AsksAgain", "refused 903, exit 4 for PollQuota"),
        ("AfterAnEffect", "indeterminate, 905"),
    ];
    for (who, wanted) in wanted {
        match ends.lock().iter().find(|(name, ..)| name == who) {
            None => found.push(format!(
                "{who}: whoever asked still waits, and no alarm is set"
            )),
            Some((_, took, _)) if *took > wall_ns => {
                found.push(format!("{who}: the end came after {took} ns"));
            }
            Some((_, _, end)) if end != wanted => {
                found.push(format!("{who}: {end}, not {wanted}"));
            }
            Some(_) => {}
        }
    }
    cancel_region(lab, root, &CancelReason::new(CancelKind::Shutdown));
    run(lab);
    at_rest(lab, &mut found);
    found
}

/// How long after its wall limit a question on the real clock may end. The limit is no promise about a busy machine.
const LATE_NS: u64 = 10_000_000_000;

/// The same on the production runtime and its clock: a job asks a server that keeps the question. The job ends at its wall limit
/// with a typed reason, the server ends with the job, and nothing is left when the runtime closes. Gives the time that the
/// question took as well. If the job never ends, this says so and leaves it behind in its thread.
pub fn lost_response_for_real(wall_ns: u64) -> (Findings, u64) {
    let (tell, heard) = mpsc::channel();
    std::thread::spawn(move || tell.send(asked_for_real(wall_ns)));
    // The runtime may take twenty seconds more to close.
    let patience = Duration::from_nanos(wall_ns + 6 * LATE_NS);
    heard.recv_timeout(patience).unwrap_or_else(|why| {
        let never = format!("the job on the real clock did not come back: {why}");
        (vec![never], u64::MAX)
    })
}

fn asked_for_real(wall_ns: u64) -> (Findings, u64) {
    let runtime = ForlRuntime::production().expect("a runtime");
    let end = Shared::<Option<(String, u64)>>::default();
    let out = end.clone();
    let budget = budget_of(wall_ns);
    let job = runtime.block_on_job(
        Some(budget),
        OperationsRegion,
        move |_, budget| async move {
            let cx = here();
            let asked_at = cx.now();
            let desk = Desk {
                habit: Habit::Keeps,
                kept: Vec::new(),
            };
            let server = cx.spawn_gen_server(desk, 4).expect("a server");
            let answer = ask(&cx, &server.server_ref(), 41, budget, false).await;
            let took = cx.now().duration_since(asked_at);
            *out.lock() = Some((said(answer), took));
        },
    );

    let mut found = Findings::new();
    let reason = job.err().and_then(|error| error.cancel_kind());
    if reason != Some(CancelKind::Deadline) {
        found.push(format!(
            "the job ended for {reason:?}, not for its deadline"
        ));
    }
    let (end, took) = end.lock().take().unwrap_or_default();
    if end != "cancelled by Deadline" {
        found.push(format!("the question ended with `{end}`"));
    }
    if took > wall_ns + LATE_NS {
        found.push(format!(
            "the question ended after {took} ns, with a limit of {wall_ns}"
        ));
    }
    if !runtime.is_quiescent() {
        found.push("the job is over and left something behind".into());
    }
    let end = runtime.shutdown_drained(Duration::from_secs(20));
    let left = end.live_tasks + end.pending_obligations + end.live_regions + end.queued_finalizers;
    if end.outcome != RootDrainOutcome::Quiescent || left > 0 {
        found.push(format!("the runtime does not close: {end:?}"));
    }
    (found, took)
}

// ---------------------------------------------------------------------------------------------------------------------
// Clause 2: a drain with finalizers
// ---------------------------------------------------------------------------------------------------------------------

/// Holds an open obligation while it works, and gives it back when it is cancelled, unless it forgets.
async fn owes(ended: Shared<Vec<&'static str>>, name: &'static str, forgets: bool) {
    let cx = here();
    let kind = ObligationKind::Transaction;
    let work = async {
        while cx.checkpoint().is_ok() {
            pause().await;
        }
        Err::<(), _>("the job was stopped")
    };
    if forgets {
        // asupersync takes a token that nobody settles for a leak.
        let token = cx.try_register_obligation_checked(kind, cx.task_id());
        let _ = work.await;
        drop(token);
    } else {
        let _ = under_obligation(&cx, kind, work).await;
    }
    ended.lock().push(name);
}

async fn waits(waiting: Shared<usize>, ended: Shared<Vec<&'static str>>, name: &'static str) {
    *waiting.lock() += 1;
    parked(&here()).await;
    ended.lock().push(name);
}

/// Two regions, one below the other, each with a task at work under an obligation, a task that waits, and three finalizers.
/// Their root is cancelled when both obligations are open and both tasks wait. One more task has not begun by then.
fn drain(lab: &mut LabRuntime, fault: Option<Fault>) -> Findings {
    let ran = Shared::<Vec<&'static str>>::default();
    let ended = Shared::<Vec<&'static str>>::default();
    let waiting = Shared::<usize>::default();
    let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
    let below = region_below(lab, root);
    let plan = [
        (root, ["owes", "waits"], ["first", "second", "third"]),
        (
            below,
            ["owes below", "waits below"],
            ["first below", "second below", "third below"],
        ),
    ];
    for (region, [owing, idle], [first, second, third]) in plan {
        let forgets = fault == Some(Fault::ForgottenObligation) && region == below;
        spawn(lab, region, owes(ended.clone(), owing, forgets));
        spawn(lab, region, waits(waiting.clone(), ended.clone(), idle));
        let note = |name| {
            let ran = ran.clone();
            move || ran.lock().push(name)
        };
        let (first, second, third) = (note(first), note(second), note(third));
        let taken = [
            lab.state.register_sync_finalizer(region, first),
            lab.state.register_async_finalizer(region, async move {
                pause().await;
                second();
            }),
            lab.state.register_sync_finalizer(region, third),
        ];
        assert_eq!(taken, [true; 3], "an open region takes a finalizer");
    }
    let owed = |lab: &LabRuntime| lab.state.pending_obligation_count();
    for _ in 0..1_000 {
        if owed(lab) == 2 && *waiting.lock() == 2 {
            break;
        }
        lab.step_for_test();
    }
    some_turns(lab);
    let open = owed(lab);
    spawn(lab, root, owes(ended.clone(), "comes late", false));
    let reason = CancelReason::user("the job is stopped");
    if fault == Some(Fault::UnpublishedCancel) {
        // The batch is what wakes the tasks that wait.
        drop(lab.state.cancel_request(root, &reason, None));
    } else {
        cancel_region(lab, root, &reason);
    }
    if fault == Some(Fault::SkippedFinalizer) {
        // A region gives out its finalizers when nothing else is left in it.
        let state = |lab: &LabRuntime| lab.state.region(root).map(|root| root.state());
        while state(lab) != Some(RegionState::Finalizing) {
            lab.step_for_test();
        }
        let taken = lab.state.pop_region_finalizer(root);
        let (_never_run, mut receipt) = taken.expect("the root has finalizers");
        let told = lab.state.complete_manual_finalizer(&mut receipt);
        told.expect("the runtime believes it");
    }
    run_with_finalizers(lab, &[root, below]);

    let mut found = Findings::new();
    if open != 2 {
        found.push(format!(
            "{open} obligations were open at the cancellation, not 2"
        ));
    }
    let wanted = [
        "third below",
        "second below",
        "first below",
        "third",
        "second",
        "first",
    ];
    for name in wanted {
        let times = ran.lock().iter().filter(|ran| **ran == name).count();
        if times != 1 {
            found.push(format!("the finalizer `{name}` ran {times} times"));
        }
    }
    if found.is_empty() && *ran.lock() != wanted {
        found.push(format!("the finalizers ran as {:?}", ran.lock()));
    }
    for name in ["owes", "waits", "owes below", "waits below", "comes late"] {
        if !ended.lock().contains(&name) {
            found.push(format!(
                "the task `{name}` never heard that it was cancelled"
            ));
        }
    }
    at_rest(lab, &mut found);
    found
}

// ---------------------------------------------------------------------------------------------------------------------
// Clause 3: cancellation
// ---------------------------------------------------------------------------------------------------------------------

/// The rows of §58.6 for a stop outside a commit and before any effect outside.
const OUTCOMES: [(CancelKind, &str); 11] = [
    (CancelKind::User, "cancelled by User, may go on"),
    (CancelKind::Timeout, "cancelled by Timeout"),
    (CancelKind::Deadline, "cancelled by Deadline"),
    (CancelKind::PollQuota, "refused 903, exit 4"),
    (CancelKind::CostBudget, "refused 903, exit 4"),
    (CancelKind::FailFast, "cancelled by FailFast"),
    (CancelKind::RaceLost, "cancelled by RaceLost"),
    (
        CancelKind::ParentCancelled,
        "cancelled by ParentCancelled, may go on",
    ),
    (CancelKind::ResourceUnavailable, "refused 903, exit 4"),
    (CancelKind::Shutdown, "cancelled by Shutdown, may go on"),
    (CancelKind::LinkedExit, "cancelled by LinkedExit, may go on"),
];

/// Eleven regions, each cancelled for another reason. The task in each hears its own, and §58.6 gives the outcome.
fn cancel_kinds(lab: &mut LabRuntime, _: Option<Fault>) -> Findings {
    let heard = Shared::<Vec<(CancelKind, Option<CancelKind>)>>::default();
    let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
    let regions = OUTCOMES.map(|(kind, _)| {
        let region = region_below(lab, root);
        let heard = heard.clone();
        spawn(lab, region, async move {
            let cx = here();
            cx.cancelled().await;
            heard.lock().push((kind, stopped_by(&cx)));
        });
        (kind, region)
    });
    some_turns(lab);
    for (kind, region) in regions {
        cancel_region(lab, region, &CancelReason::new(kind));
    }
    run(lab);

    let mut found = Findings::new();
    let checkpoint = Some(Digest32::of("forl.bd281_1.checkpoint.v1", b"hour 7"));
    for (kind, wanted) in OUTCOMES {
        let hears = |heard: &[(CancelKind, Option<CancelKind>)]| {
            let own = heard.iter().find(|(sent, _)| *sent == kind);
            own.and_then(|(_, heard)| *heard)
        };
        let Some(heard) = hears(&heard.lock()) else {
            found.push(format!("{kind:?}: the task heard nothing"));
            continue;
        };
        let outcome = map_cancel_kind(heard, false, false, budget(), checkpoint);
        let end = in_words(&outcome.expect("903 and 905 are registered"));
        if end != wanted {
            found.push(format!("{kind:?}: {end}, not {wanted}"));
        }
    }
    cancel_region(lab, root, &CancelReason::new(CancelKind::Shutdown));
    run(lab);
    at_rest(lab, &mut found);
    found
}

/// A race whose loser has work of its own running. The loser and that work have signed off before the race gives its winner.
fn race(lab: &mut LabRuntime, _: Option<Fault>) -> Findings {
    async fn runs_until_stopped(log: Shared<Vec<String>>, name: &'static str) {
        let cx = here();
        while cx.checkpoint().is_ok() {
            pause().await;
        }
        let kind = cx.cancel_reason().map(|reason| reason.kind);
        log.lock().push(format!("{name}: {kind:?}"));
    }

    let log = Shared::<Vec<String>>::default();
    let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
    let region = region_below(lab, root);
    let quick = 1 + lab.config().seed % 5;
    let at_work = Shared::<bool>::default();
    let out = log.clone();
    spawn(lab, region, async move {
        let cx = here();
        let runs = at_work.clone();
        let winner = async move {
            while !*runs.lock() {
                pause().await;
            }
            for _ in 0..quick {
                pause().await;
            }
            "the quick one"
        };
        let (own, below) = (out.clone(), out.clone());
        let loser = async move {
            let started = here().spawn(move |_| async move {
                *at_work.lock() = true;
                runs_until_stopped(below, "its child").await;
            });
            assert!(started.is_ok(), "the loser starts a child");
            runs_until_stopped(own, "the loser").await;
            "the slow one"
        };
        let won = cx.race_drained(vec![Box::pin(winner), Box::pin(loser)]);
        let won = won.await.unwrap_or("nobody");
        out.lock().push(format!("won: {won}"));
    });
    run(lab);

    let mut found = Findings::new();
    let log = log.lock().clone();
    if log.last().map(String::as_str) != Some("won: the quick one") {
        found.push(format!("the race did not end last: {log:?}"));
    }
    if !log.contains(&"the loser: Some(RaceLost)".into()) {
        found.push(format!("the loser did not hear that it lost: {log:?}"));
    }
    if !log.iter().any(|line| line.starts_with("its child: Some(")) {
        found.push(format!("the loser's child was not stopped: {log:?}"));
    }
    cancel_region(lab, root, &CancelReason::new(CancelKind::Shutdown));
    run(lab);
    at_rest(lab, &mut found);
    found
}

/// The children of the root region in the order of §58.4.
const TREE: [&str; 7] = [
    "StoreRegion",
    "ScenarioVaultRegion",
    "ArenaRegion",
    "SolverRegion",
    "WorkerBridgeRegion",
    "FinanceBridgeRegion",
    "OperationsRegion",
];
/// The child that fails once, and the one that a planted fault makes deaf.
const FAILS: usize = 2;
const DEAF: usize = 4;

/// The children that the supervisor names in its notes of one action, in the order of the notes.
fn noted(lab: &LabRuntime, action: &str) -> Vec<&'static str> {
    let action = format!("action={action} ");
    let events = lab.trace().snapshot();
    let notes = events.iter().map(|event| format!("{:?}", event.data));
    let notes = notes.filter(|note| note.contains("managed_supervisor") && note.contains(&action));
    notes
        .filter_map(|note| TREE.into_iter().find(|name| note.contains(name)))
        .collect()
}

/// The root's supervisor starts its seven children. The third fails once, so it and the four after it start again. Then the root is
/// cancelled, and the children are joined from the last to the first.
fn rest_for_one(lab: &mut LabRuntime, fault: Option<Fault>) -> Findings {
    let begun = Shared::<Vec<(&'static str, u64)>>::default();
    let ended = Shared::<Vec<(&'static str, u64)>>::default();
    let mut tree = RestForOne::<&'static str>::new("forl");
    for (at, name) in TREE.into_iter().enumerate() {
        let (begun, ended) = (begun.clone(), ended.clone());
        let deaf = at == DEAF && fault == Some(Fault::DeafChild);
        let work = move |cx: Cx, generation: ManagedGeneration| {
            let (begun, ended) = (begun.clone(), ended.clone());
            async move {
                begun.lock().push((name, generation.number));
                if at == FAILS && generation.number == 1 {
                    pause().await;
                    return Outcome::Err("planted");
                }
                if deaf {
                    pending::<()>().await;
                }
                parked(&cx).await;
                ended.lock().push((name, generation.number));
                Outcome::Cancelled(cx.cancel_reason().expect("a reason"))
            }
        };
        tree = tree.child(name, ManagedRestartMode::Transient, work);
    }
    let supervisor = tree
        .supervisor(3, Duration::from_secs(60))
        .expect("a supervisor");
    let report = Shared::<Option<(bool, u64, u64, u64)>>::default();
    let out = report.clone();
    let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
    spawn(lab, root, async move {
        let end = supervisor.run(&here()).await;
        let cancelled = matches!(end.outcome, Outcome::Cancelled(_));
        *out.lock() = Some((cancelled, end.started, end.joined, end.restart_batches));
    });
    run(lab);
    cancel_region(lab, root, &CancelReason::new(CancelKind::Shutdown));
    run(lab);

    let mut found = Findings::new();
    let rest = &TREE[FAILS..];
    let backwards = |names: &[&'static str]| names.iter().rev().copied().collect::<Vec<_>>();
    let wanted = [TREE.as_slice(), rest].concat();
    let started = noted(lab, "started");
    if started != wanted {
        found.push(format!("the children started as {started:?}"));
    }
    let wanted = [backwards(rest), backwards(&TREE)].concat();
    let drained = noted(lab, "drained");
    if drained != wanted {
        found.push(format!("the children were drained as {drained:?}"));
    }
    for (at, name) in TREE.into_iter().enumerate() {
        let of = |all: &[(&str, u64)]| {
            let mut own: Vec<u64> = all
                .iter()
                .filter(|(n, _)| *n == name)
                .map(|x| x.1)
                .collect();
            own.sort_unstable();
            own
        };
        let again = at >= FAILS;
        let wanted = if again { vec![1, 2] } else { vec![1] };
        let (begun, ended) = (of(&begun.lock()), of(&ended.lock()));
        if begun != wanted {
            found.push(format!("{name}: the generations {begun:?} began"));
        }
        let wanted = if at == FAILS { vec![2] } else { wanted };
        if ended != wanted {
            found.push(format!("{name}: the generations {ended:?} signed off"));
        }
    }
    let all = (TREE.len() + rest.len()) as u64;
    match *report.lock() {
        None => found.push("the supervisor never ended".into()),
        Some(end) if end != (true, all, all, 1) => {
            found.push(format!("the supervisor ended with {end:?}"));
        }
        Some(_) => {}
    }
    at_rest(lab, &mut found);
    found
}

// ---------------------------------------------------------------------------------------------------------------------
// Clause 4: no stale publication
// ---------------------------------------------------------------------------------------------------------------------

/// What became of three generations of a worker, each of which wants to publish three values.
#[derive(Default)]
pub struct Publication {
    pub fence: GenerationFence<u64>,
    /// What a reader sees: the generation and its value.
    pub seen: Vec<(u64, u64)>,
    /// Each generation that is over, with the number of values that a reader had seen by then.
    pub over: Vec<(u64, usize)>,
    /// The code, the exit and the crate of each refusal.
    pub refused: Vec<(u16, u8, String)>,
    /// How many workers began. One that is cancelled before its first turn never does.
    pub begun: usize,
    /// Whether the second worker, whose task was cancelled, saw that when it had written. Nothing if it never began.
    pub told: Option<bool>,
}

impl Publication {
    fn end(&mut self, generation: u64) {
        self.over.push((generation, self.seen.len()));
    }
}

/// The first generation is superseded by the second, and nobody tells its worker. The second is cancelled, at the fence and as a task
/// of asupersync, and its worker looks up only when it has written. The third may finish.
pub fn publish(lab: &mut LabRuntime, fault: Option<Fault>) -> Publication {
    let desk = Shared::<Publication>::default();
    let turns = 1 + lab.config().seed % 6;
    let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
    let region = region_below(lab, root);
    let out = desk.clone();
    spawn(lab, region, async move {
        let cx = here();
        let mut workers = Vec::new();
        for number in 1..=3 {
            let token = {
                let mut desk = out.lock();
                if number == 2 {
                    desk.end(1);
                }
                desk.fence.issue_generation()
            };
            let desk = out.clone();
            let worker = cx.spawn(move |cx| async move {
                desk.lock().begun += 1;
                for value in 0..3 {
                    pause().await;
                    let mut desk = desk.lock();
                    let own = (token.generation(), value);
                    match desk.fence.publish(token, value) {
                        Ok(_) => desk.seen.push(own),
                        Err(refusal) => {
                            let (code, exit) = (refusal.code().value(), refusal.exit().value());
                            let by = refusal.raised_by().to_string();
                            desk.refused.push((code, exit, by));
                            if fault == Some(Fault::PublisherPastTheFence) {
                                desk.seen.push(own);
                            }
                        }
                    }
                }
                cx.checkpoint().is_err()
            });
            workers.push(worker.expect("a worker"));
            for _ in 0..turns {
                pause().await;
            }
            if number == 2 {
                {
                    let mut desk = out.lock();
                    desk.fence.cancel_generation(token);
                    desk.end(2);
                }
                workers[1].abort_with_reason(CancelReason::user("another input"));
                pause().await;
            }
        }
        for (number, mut worker) in (1..).zip(workers) {
            let told = worker.join(&cx).await.ok();
            if number == 2 {
                out.lock().told = told;
            }
        }
    });
    run(lab);
    cancel_region(lab, root, &CancelReason::new(CancelKind::Shutdown));
    run(lab);
    std::mem::take(&mut *desk.lock())
}

fn publication(lab: &mut LabRuntime, fault: Option<Fault>) -> Findings {
    let end = publish(lab, fault);
    let mut found = Findings::new();
    for (generation, by_then) in &end.over {
        let late = end.seen[*by_then..].iter();
        for (_, value) in late.filter(|(of, _)| of == generation) {
            found.push(format!(
                "generation {generation} published {value} after its end"
            ));
        }
    }
    if end.seen != end.fence.published() {
        found.push("a reader sees more than the fence admitted".into());
    }
    if end.seen.len() + end.refused.len() != 3 * end.begun && fault.is_none() {
        found.push("a write was neither published nor refused".into());
    }
    if end.seen.iter().filter(|(of, _)| *of == 2).count() < 3 && end.told == Some(false) {
        found.push("the second worker was stopped at its work and never heard of it".into());
    }
    if end.seen.iter().filter(|(of, _)| *of == 3).count() != 3 {
        found.push("the last generation did not publish its three values".into());
    }
    let stale = (904, 6, "forl-runtime".to_string());
    if let Some(other) = end.refused.iter().find(|refused| **refused != stale) {
        found.push(format!("a late write was refused with {other:?}"));
    }
    at_rest(lab, &mut found);
    found
}
