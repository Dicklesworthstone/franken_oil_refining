//! The runner of the runtime clauses (BD-281.1), which BD-281 calls again on the committed lock.
//!
//! In this order: the job's budget (919), the preflight on the lock set (901), and only then the first lab. Every clause runs over
//! the fixed seeds, every seed that ever failed and the window that the commit chooses. Each planted fault runs after its clause.

use crate::scenarios::{CLAUSES, Clause, finds, judge, lost_response_for_real};
use forl_runtime::{
    ASUPERSYNC_VERSION, BudgetLedger, DporCampaignConfig, ExpectedLockClosure, JobBudget,
    JobBudgetDecl, LabCoverageReceipt, LabRuntime, RetryPolicy, ScratchQuota, lock_digests,
    run_dpor_campaign, verify_lock_closure_preflight,
};
use forl_types::{Digest32, Refusal, WorkUnits};
use std::io::{self, Write};

/// Seeds on which a clause once failed, one a line. They run in every sweep.
const FAILED_SEEDS: &str = include_str!("../../../../tests/fixtures/bd_281_1/failed_seeds.txt");
/// A planted fault runs over the seeds below this one.
pub const PLANTED_SEEDS: u64 = 100;
/// How long the job on the production runtime may ask.
const REAL_WALL_NS: u64 = 200_000_000;

pub struct Request<'a> {
    pub budget: Option<JobBudget>,
    pub expected: ExpectedLockClosure,
    /// The locks of the tree that runs, each by its path and its text. `xtask check-deps` writes the stack lock among them.
    pub present: &'a [(&'a str, &'a str)],
    pub commit: &'a str,
    pub fixed_seeds: usize,
    pub rotating_seeds: usize,
}

/// The budget that the environment declares for this job, if it declares all of it.
pub fn declared(value: impl Fn(&str) -> Option<String>) -> Option<JobBudget> {
    let number = |name: &str| value(name)?.parse::<u32>().ok();
    let declared = JobBudgetDecl {
        cores: number("FORL_JOB_CORES")?.try_into().ok()?,
        mem_bytes: u64::from(number("FORL_JOB_MEM_GB")?) << 30,
        wall_ns: u64::from(number("FORL_JOB_WALL_MIN")?) * 60_000_000_000,
        work: WorkUnits(1),
        poll_quota: 1,
        priority: 128,
        retries: RetryPolicy::new(1).expect("one attempt"),
        scratch: ScratchQuota::new(0, 0),
    };
    JobBudget::new(declared).ok()
}

fn sweep(clause: &Clause, request: &Request) -> LabCoverageReceipt {
    let failed = FAILED_SEEDS.lines().filter(|line| !line.starts_with('#'));
    let config = DporCampaignConfig {
        scenario: clause.name.into(),
        fixed_seed_count: request.fixed_seeds,
        failed_seeds: failed
            .map(|line| line.trim().parse().expect("a seed a line"))
            .collect(),
        rotating_seed_count: request.rotating_seeds,
        commit_digest: Digest32::of("forl.lab.commit.v1", request.commit.as_bytes()),
        worker_count: 2,
        max_steps: 10_000,
    };
    run_dpor_campaign(&config, |lab: &mut LabRuntime| {
        let found = (clause.scenario)(lab, None);
        assert!(found.is_empty(), "{found:?}");
    })
}

/// Run all clauses and write one JSON object a line. Gives the number of lines that do not hold, or the refusal before any of them.
pub fn run(request: &Request, out: &mut impl Write) -> io::Result<Result<usize, Box<Refusal>>> {
    if let Err(error) = BudgetLedger::new(request.budget, 1) {
        let refusal = error.refusal().expect("a job without a budget is refused");
        return Ok(Err(Box::new(refusal.clone())));
    }
    let (lock_set, stack) = lock_digests(request.present);
    let bound = match verify_lock_closure_preflight(&request.expected, lock_set, stack) {
        Ok(bound) => bound,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let mode = bound.mode.as_str();
    writeln!(
        out,
        "{{\"kind\":\"preflight\",\"mode\":\"{mode}\",\"lock_set\":\"{}\",\"stack\":\"{}\",\"receipt\":\"{}\"}}",
        bound.lock_set_digest, bound.stack_digest, bound.receipt_digest,
    )?;

    let mut problems = 0;
    let mut line = |number: u32, name: &str, control: &str, holds: bool, more: String| {
        problems += usize::from(!holds);
        writeln!(
            out,
            "{{\"kind\":\"clause\",\"gate\":\"G-SUB-RESOLVE\",\"mode\":\"{mode}\",\"clause\":{number},\"scenario\":\"{name}\",\
             \"control\":\"{control}\",\"holds\":{holds},\"verifier\":\"forl-runtime bd_281_1, asupersync {ASUPERSYNC_VERSION}\",\
             \"host_scope\":\"native\",{more}}}",
        )
    };
    for clause in &CLAUSES {
        let swept = sweep(clause, request);
        let holds = swept.oracle_violations == 0;
        let more = format!("\"coverage\":{}", swept.to_json());
        line(clause.number, clause.name, "honest", holds, more)?;
        for plant in clause.plants {
            let caught: Vec<u64> = (0..PLANTED_SEEDS)
                .filter(|seed| finds(clause, *seed, plant))
                .collect();
            let first = caught.first();
            let found = first.map(|seed| judge(clause, *seed, Some(plant.fault)));
            let more = format!(
                "\"fault\":\"{}\",\"seeds\":{PLANTED_SEEDS},\"caught\":{},\"found\":{:?}",
                plant.name,
                caught.len(),
                found.unwrap_or_default(),
            );
            let holds = !caught.is_empty();
            line(clause.number, clause.name, "planted", holds, more)?;
        }
    }
    let (found, took_ns) = lost_response_for_real(REAL_WALL_NS);
    let more = format!("\"wall_ns\":{REAL_WALL_NS},\"took_ns\":{took_ns},\"found\":{found:?}");
    line(
        1,
        "lost_response_for_real",
        "honest",
        found.is_empty(),
        more,
    )?;
    Ok(Ok(problems))
}
