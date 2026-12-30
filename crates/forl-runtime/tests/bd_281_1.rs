//! The runtime clauses of `G-SUB-RESOLVE` (BD-281.1): what asupersync 0.7.0 does with a lost response, a drain, a cancellation and a
//! late write, each on a thousand schedules, and that the same checks find a fault when one is planted. Then the runner's refusals.
//!
//! The scenarios are those of the sweep in `scripts/e2e/bd_281_1_runtime_clauses.sh`, which binds them to the locks of the tree.

#[path = "../examples/bd_281_1/runner.rs"]
mod runner;
#[path = "../examples/bd_281_1/scenarios.rs"]
mod scenarios;

use forl_runtime::{
    ExpectedLockClosure, ForlLabConfig, LockClosureMode, lock_digests, run_lab_scenario,
};
use forl_types::{Digest32, FixKind, Refusal};
use runner::{PLANTED_SEEDS, Request, declared, run};
use scenarios::{CLAUSES, Clause, Fault, finds, judge, lost_response_for_real, publish};

fn clause(name: &str) -> &'static Clause {
    let clause = CLAUSES.iter().find(|clause| clause.name == name);
    clause.expect("a clause of that name")
}

fn holds_on_a_thousand_seeds(name: &str) {
    for seed in 0..1_000 {
        let found = judge(clause(name), seed, None);
        assert!(found.is_empty(), "{name}, seed {seed}: {found:?}");
    }
}

fn is_caught_on_every_seed(name: &str, fault: &str) {
    let clause = clause(name);
    let plant = clause.plants.iter().find(|plant| plant.name == fault);
    let plant = plant.expect("a planted fault of that name");
    for seed in 0..PLANTED_SEEDS {
        let found = judge(clause, seed, Some(plant.fault));
        assert!(
            finds(clause, seed, plant),
            "{fault}, seed {seed}: {found:?}"
        );
    }
}

#[test]
fn lost_response_resolves_typed_within_budget() {
    holds_on_a_thousand_seeds("lost_response");
    let wall_ns = 50_000_000;
    let (found, took_ns) = lost_response_for_real(wall_ns);
    assert!(found.is_empty(), "{found:?}");
    // The clock of the job started a little before the question.
    assert!(took_ns > wall_ns / 2, "{took_ns}");
}

#[test]
fn lost_response_deadline_free_waiter_caught() {
    is_caught_on_every_seed("lost_response", "deadline_free_waiter");
}

#[test]
fn drain_runs_every_finalizer_once_and_quiesces() {
    holds_on_a_thousand_seeds("drain");
}

#[test]
fn drain_skipped_finalizer_caught() {
    is_caught_on_every_seed("drain", "skipped_finalizer");
}

#[test]
fn drain_unpublished_cancel_batch_wcc1f5_caught() {
    is_caught_on_every_seed("drain", "unpublished_cancel_batch");
}

#[test]
fn drain_forgotten_obligation_caught() {
    is_caught_on_every_seed("drain", "forgotten_obligation");
}

#[test]
fn cancel_kind_mapping_all_11() {
    holds_on_a_thousand_seeds("cancel_kinds");
}

#[test]
fn race_lost_loser_drains() {
    holds_on_a_thousand_seeds("race");
}

#[test]
fn root_cancel_rest_for_one_no_orphan() {
    holds_on_a_thousand_seeds("rest_for_one");
}

#[test]
fn cancel_ignoring_task_caught() {
    is_caught_on_every_seed("rest_for_one", "deaf_child");
}

/// The planted publisher is found on exactly the schedules on which an honest one is refused.
#[test]
fn stale_generation_never_published() {
    holds_on_a_thousand_seeds("publication");
    let clause = clause("publication");
    let mut late = 0;
    for seed in 0..PLANTED_SEEDS {
        let refused = !published_on(seed).refused.is_empty();
        late += u64::from(refused);
        let found = finds(clause, seed, &clause.plants[0]);
        assert_eq!(found, refused, "seed {seed}");
    }
    assert!(late > 0, "no schedule has a late write");
}

fn published_on(seed: u64) -> scenarios::Publication {
    let mut end = scenarios::Publication::default();
    run_lab_scenario(ForlLabConfig::new(seed), |lab| {
        end = publish(lab, None::<Fault>);
    });
    end
}

#[test]
fn stale_late_write_refuses_904_exit6() {
    let ends: Vec<_> = (0..PLANTED_SEEDS).map(published_on).collect();
    // Some of the late writes come from a worker whose task asupersync had cancelled.
    let by_a_cancelled_task = |end: &&scenarios::Publication| {
        let own = end.seen.iter().filter(|(of, _)| *of == 2).count();
        own < 3 && end.told == Some(true)
    };
    assert!(ends.iter().filter(by_a_cancelled_task).count() > 0);
    let refused: Vec<_> = ends.into_iter().flat_map(|end| end.refused).collect();
    assert!(!refused.is_empty());
    for (code, exit, by) in refused {
        assert_eq!((code, exit, by.as_str()), (904, 6, "forl-runtime"));
    }
}

type Locks<'a> = [(&'a str, &'a str)];
const CARGO: (&str, &str) = ("Cargo.lock", "name = \"asupersync\"\nversion = \"0.7.0\"\n");
const CANDIDATE: [(&str, &str); 2] = [
    CARGO,
    (
        "franken-stack.lock",
        "state = \"candidate\"\n  { name = \"asupersync\" },\n",
    ),
];
const COMMITTED: [(&str, &str); 2] = [
    CARGO,
    (
        "franken-stack.lock",
        "state = \"committed\"\n  { name = \"asupersync\" },\n",
    ),
];

fn expected(mode: LockClosureMode, locks: &Locks) -> ExpectedLockClosure {
    let (lock_set_digest, stack_digest) = lock_digests(locks);
    ExpectedLockClosure {
        mode,
        lock_set_digest,
        stack_digest,
    }
}

fn request<'a>(mode: LockClosureMode, admitted: &Locks, present: &'a Locks<'a>) -> Request<'a> {
    Request {
        budget: declared(|_| Some("4".into())),
        expected: expected(mode, admitted),
        present,
        commit: "0000000000000000000000000000000000000000",
        fixed_seeds: 5,
        rotating_seeds: 2,
    }
}

fn refusal_of(request: &Request) -> Refusal {
    let mut out = Vec::new();
    let Ok(Err(refusal)) = run(request, &mut out) else {
        panic!("the runner went on");
    };
    assert!(out.is_empty(), "something ran before the refusal");
    *refusal
}

/// With this many seeds a run would never end, so the refusal comes before the first lab.
const FOR_EVER: usize = usize::MAX;

#[test]
fn run_on_other_lock_refuses_901_exit8_before_allocation() {
    let refuses = |mut request: Request, what: &str| {
        request.fixed_seeds = FOR_EVER;
        let refusal = refusal_of(&request);
        let ends = (refusal.code().value(), refusal.exit().value());
        assert_eq!(ends, (901, 8), "{what}");
        assert_eq!(refusal.key(), "stack_lock_mismatch");
        assert_eq!(refusal.raised_by(), "forl-runtime");
        assert_eq!(refusal.fix(), &FixKind::UseAdmittedPin);
    };
    // Every lock of the set counts: a changed one, one more, and one that is gone.
    let other_cargo = [
        ("Cargo.lock", "name = \"asupersync\"\nversion = \"0.6.2\"\n"),
        CANDIDATE[1],
    ];
    let island = [
        CANDIDATE[0],
        CANDIDATE[1],
        ("surfaces/mcp/Cargo.lock", CARGO.1),
    ];
    for mode in [LockClosureMode::Candidate, LockClosureMode::Committed] {
        for (what, present) in [
            ("another stack lock", &COMMITTED[..]),
            ("another Cargo.lock", &other_cargo[..]),
            ("an island's lock", &island[..]),
            ("no Cargo.lock", &CANDIDATE[1..]),
            ("no stack lock", &CANDIDATE[..1]),
        ] {
            refuses(request(mode, &CANDIDATE, present), what);
            refuses(request(mode, present, &CANDIDATE), what);
        }
        // A set without a stack lock is not even its own.
        refuses(
            request(mode, &CANDIDATE[..1], &CANDIDATE[..1]),
            "no stack lock at all",
        );
        // The caller names both digests, and both have to be right.
        let mut one_wrong = request(mode, &CANDIDATE, &CANDIDATE);
        one_wrong.expected.stack_digest = lock_digests(&COMMITTED).1;
        refuses(one_wrong, "the digest of another stack lock");
    }
}

/// The digest of a lock set is the `stack_lock` of a receipt, whose recipe `xtask/src/receipt.rs` has.
#[test]
fn a_lock_set_has_the_digest_of_the_receipts() {
    let of = |text: &str| Digest32::of_content(text.as_bytes());
    let [cargo, stack] = CANDIDATE;
    let recipe = format!(
        "forl.stack_lock.v1\nCargo.lock {}\nfranken-stack.lock {}\n",
        of(cargo.1),
        of(stack.1)
    );
    let digests = (of(&recipe), of(stack.1));
    assert_eq!(lock_digests(&[cargo, stack]), digests);
    assert_eq!(lock_digests(&[stack, cargo]), digests, "in any order");
}

#[test]
fn undeclared_budget_refuses_919_exit2() {
    let declares =
        |left_out: &'static str| move |name: &str| (name != left_out).then(|| "4".to_string());
    assert!(declared(declares("")).is_some());
    for name in ["FORL_JOB_CORES", "FORL_JOB_MEM_GB", "FORL_JOB_WALL_MIN"] {
        // The lock is another one too: a job without a budget is not even compared.
        let mut request = request(LockClosureMode::Candidate, &CANDIDATE, &COMMITTED);
        request.budget = declared(declares(name));
        request.fixed_seeds = FOR_EVER;
        let refusal = refusal_of(&request);
        assert_eq!((refusal.code().value(), refusal.exit().value()), (919, 2));
        assert_eq!(refusal.key(), "job_budget_undeclared");
    }
}

/// The lock that BD-281 commits may differ from the candidate. The clauses then run in the committed mode, and each run says which
/// lock set it is bound to.
#[test]
fn runner_modes_expected_lock_set() {
    let runs = [
        (LockClosureMode::Candidate, CANDIDATE),
        (LockClosureMode::Committed, COMMITTED),
    ];
    let heads = runs.map(|(mode, locks)| {
        let mut out = Vec::new();
        let end = run(&request(mode, &locks, &locks), &mut out).expect("a vector takes every line");
        let problems = end.expect("the lock is the expected one");
        let text = String::from_utf8(out).expect("text");
        assert_eq!(problems, 0, "{text}");
        let lines: Vec<&str> = text.lines().collect();
        let planted: usize = CLAUSES.iter().map(|clause| clause.plants.len()).sum();
        assert_eq!(lines.len(), 1 + CLAUSES.len() + planted + 1);
        let named = format!("\"mode\":\"{}\"", mode.as_str());
        assert!(lines.iter().all(|line| line.contains(&named)));
        let (lock_set, stack) = lock_digests(&locks);
        assert!(lines[0].contains(&lock_set.to_string()) && lines[0].contains(&stack.to_string()));
        lines[0].to_string()
    });
    assert_ne!(heads[0], heads[1]);
}
