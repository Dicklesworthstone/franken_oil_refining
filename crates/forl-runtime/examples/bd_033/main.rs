//! The fixtures and the seed sweep of `scripts/e2e/bd_033_runtime_budgets.sh` (BD-033).
//!
//! - `bd_033 honest | undeclared | over-budget | scratch-overrun | no-build-ssd | entropy-honest | entropy-planted` runs one
//!   job, prints one JSON line and ends with the exit code of its refusal, or 0.
//! - `bd_033 seed-tree` prints the digests of the golden stream on this machine.
//! - `bd_033 lab SCENARIO COMMIT [VERSION CONFIG CLASSES [ADR]]` runs a scenario over the seeds 0 to 999, every seed that ever
//!   failed and a window that the commit chooses. It prints the coverage receipt and a line of timings, and ends with 8 if a run
//!   broke an invariant or fewer kinds of schedule were met than in the prior receipt, whose three values follow the commit.
//!   Without a prior receipt this one is the first.

mod scenarios;

use forl_runtime::{
    ASUPERSYNC_VERSION, BudgetError, BudgetLedger, CxMeter, DetEntropy, DporCampaignConfig,
    ForlRuntime, JobBudget, JobBudgetDecl, LabCoverageReceipt, LabRuntime, OperationsRegion,
    RetryPolicy, RootSeed, ScratchError, ScratchFile, ScratchFolders, ScratchQuota, ScratchRoot,
    SeedTree, check_coverage_ratchet, run_dpor_campaign,
};
use forl_types::{Digest32, Refusal, WorkMeter, WorkUnits};
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

/// Seeds on which a scenario once failed, one a line. They run in every sweep.
const FAILED_SEEDS: &str = include_str!("../../../../tests/fixtures/bd_033/failed_seeds.txt");
const FIXED_SEEDS: usize = 1_000;
const ROTATING_SEEDS: usize = 200;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["seed-tree"] => seed_tree(),
        ["lab", scenario, commit, prior @ ..] => lab(scenario, commit, prior),
        [name] => fixture(name),
        _ => {
            eprintln!("bd_033: name a fixture, `seed-tree` or `lab SCENARIO COMMIT`");
            ExitCode::from(2)
        }
    }
}

fn budget() -> JobBudget {
    let declared = JobBudgetDecl {
        cores: 1,
        mem_bytes: 64 << 20,
        wall_ns: 60_000_000_000,
        work: WorkUnits(100),
        poll_quota: 100,
        priority: 128,
        retries: RetryPolicy::new(1).expect("one attempt"),
        scratch: ScratchQuota::new(0, 1 << 20),
    };
    JobBudget::new(declared).expect("a valid budget")
}

fn fixture(name: &str) -> ExitCode {
    let refusal = match name {
        "honest" => job(Some(budget()), 100),
        "undeclared" => job(None, 1),
        "over-budget" => job(Some(budget()), 101),
        "scratch-overrun" => scratch(ScratchRoot::BigScratch, "BIG_SCRATCH"),
        "no-build-ssd" => scratch(ScratchRoot::BuildSsd, "BUILD_SSD"),
        "entropy-honest" => entropy(false),
        "entropy-planted" => entropy(true),
        _ => {
            eprintln!("bd_033: there is no fixture {name}");
            return ExitCode::from(2);
        }
    };
    let Some(refusal) = refusal else {
        println!("{{\"fixture\":\"{name}\",\"exit\":0}}");
        return ExitCode::SUCCESS;
    };
    let subcase = refusal.subcase();
    println!(
        "{{\"fixture\":\"{name}\",\"exit\":{},\"code\":{},\"key\":\"{}\",\"class\":\"{}\",\"owner\":\"{}\",\"raised_by\":\"{}\",\
         \"fix\":\"{}\",\"subcase\":{},\"what\":{:?}}}",
        refusal.exit().value(),
        refusal.code().value(),
        refusal.key(),
        refusal.class().key(),
        refusal.owner(),
        refusal.raised_by(),
        refusal.fix().key(),
        subcase.map_or("null".into(), |key| format!("\"{key}\"")),
        refusal.what(),
    );
    ExitCode::from(refusal.exit().value())
}

fn refusal(error: &BudgetError) -> Refusal {
    error.refusal().expect("a refusal").clone()
}

/// A job of `units` units of work through the one entry for jobs.
fn job(budget: Option<JobBudget>, units: u64) -> Option<Refusal> {
    let runtime = ForlRuntime::production().expect("a runtime");
    let done = runtime.block_on_job(budget, OperationsRegion, move |cx, budget| async move {
        let mut ledger = BudgetLedger::new(Some(budget), 10)?;
        let mut meter = CxMeter::begin(&mut ledger, &cx)?;
        for _ in 0..units {
            if meter.charge(WorkUnits(1)).is_err() {
                break;
            }
        }
        meter.finish(1)
    });
    match done {
        Ok(Ok(())) => None,
        Ok(Err(error)) | Err(error) => Some(refusal(&error)),
    }
}

/// Write as much as the quota of `root` allows and one byte more, into the folder that `variable` names.
fn scratch(root: ScratchRoot, variable: &str) -> Option<Refusal> {
    let folder = PathBuf::from(std::env::var_os(variable).expect("the folder of this root"));
    let folders = match root {
        ScratchRoot::BuildSsd => ScratchFolders {
            build_ssd: Some(folder),
            big_scratch: None,
        },
        ScratchRoot::BigScratch => ScratchFolders {
            build_ssd: None,
            big_scratch: Some(folder),
        },
    };
    let budget = budget();
    let quota = budget.declaration().scratch.limit(root);
    let mut ledger = BudgetLedger::new(Some(budget), 10).expect("a ledger");
    let mut probe = || false;
    let mut job = ledger.begin_attempt(&mut probe).expect("an attempt");
    // Without any quota the first byte is refused before there is a file.
    let over = ScratchFile::create(&mut job, &folders, root, "bd_033.bin").and_then(|mut file| {
        let fits = vec![7u8; usize::try_from(quota).expect("a small quota")];
        file.write(&mut job, &fits).expect("the quota covers this");
        file.write(&mut job, &[7])
    });
    match over {
        Err(ScratchError::Budget(error)) => Some(refusal(&error)),
        other => panic!("one byte too many was not refused: {other:?}"),
    }
}

/// Start the production runtime, with the entropy of the operating system or with a planted seeded source.
fn entropy(planted: bool) -> Option<Refusal> {
    let runtime = if planted {
        ForlRuntime::production_with_entropy(Arc::new(DetEntropy::new(7)))
    } else {
        ForlRuntime::production()
    };
    let attested = runtime.expect("a runtime").attest_production_entropy();
    attested.err().map(|refusal| *refusal)
}

/// The stream of `tests/fixtures/bd_033/seed_tree_golden.json`.
fn seed_tree() -> ExitCode {
    let golden = include_str!("../../../../tests/fixtures/bd_033/seed_tree_golden.json");
    let hex = golden.split("\"key_hex\": \"").nth(1).expect("a key");
    let hex = hex.split('"').next().expect("its end");
    let byte = |at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex");
    let key: Vec<u8> = (0..hex.len()).step_by(2).map(byte).collect();
    let stream = SeedTree::new(RootSeed::from_label("forl-bd-033-golden-root")).stream(&key);
    println!("{} {}", stream.stream_id(), stream.stream_digest(64));
    ExitCode::SUCCESS
}

fn lab(scenario: &str, commit: &str, prior: &[&str]) -> ExitCode {
    let timings = RefCell::new(Vec::new());
    let run = |lab: &mut LabRuntime| {
        let started = Instant::now();
        let steps = lab.config().seed % 23;
        match scenario {
            "drain" => {
                scenarios::drain(lab, steps);
            }
            "commit" => {
                scenarios::commit(lab, steps);
            }
            _ => panic!("there is no scenario {scenario}"),
        }
        timings.borrow_mut().push(started.elapsed().as_secs_f64());
    };
    let config = DporCampaignConfig {
        scenario: scenario.into(),
        fixed_seed_count: FIXED_SEEDS,
        failed_seeds: FAILED_SEEDS
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| line.trim().parse().expect("a seed a line"))
            .collect(),
        rotating_seed_count: ROTATING_SEEDS,
        commit_digest: Digest32::of("forl.lab.commit.v1", commit.as_bytes()),
        worker_count: 2,
        max_steps: 10_000,
    };
    let (prior, adr) = match prior {
        [] => (None, None),
        [version, digest, classes] => (Some((version, digest, classes)), None),
        [version, digest, classes, adr] => (Some((version, digest, classes)), Some(*adr)),
        _ => {
            eprintln!("bd_033: the prior receipt is VERSION CONFIG CLASSES [ADR]");
            return ExitCode::from(2);
        }
    };
    let mut receipt = run_dpor_campaign(&config, run);
    receipt.adr_override = adr.map(Into::into);
    let prior = prior.map(|(version, digest, classes)| LabCoverageReceipt {
        asupersync_version: (*version).into(),
        explorer_config_digest: digest.parse().expect("the prior configuration's digest"),
        fixed_unique_classes: classes.parse().expect("the prior count"),
        ..receipt.clone()
    });
    println!("{}", receipt.to_json());
    println!("{}", perf(scenario, timings.into_inner()));
    match check_coverage_ratchet(prior.as_ref(), &receipt) {
        Ok(verdict) => {
            eprintln!("{scenario}: {verdict:?}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{scenario}: {error}");
            for failure in &receipt.failures {
                eprintln!("{scenario}: {failure}");
            }
            ExitCode::from(8)
        }
    }
}

/// Runs a second and the middle, slow and slowest runs. These are measurements of this machine and no part of a receipt.
fn perf(scenario: &str, mut seconds: Vec<f64>) -> String {
    seconds.sort_by(f64::total_cmp);
    let at = |share: usize| seconds[(seconds.len() - 1) * share / 100] * 1e6;
    format!(
        "{{\"scenario\":\"{scenario}\",\"asupersync_version\":\"{ASUPERSYNC_VERSION}\",\"cores\":1,\"runs\":{},\"runs_per_second\":{:.0},\
         \"p50_us\":{:.1},\"p95_us\":{:.1},\"p99_us\":{:.1}}}",
        seconds.len(),
        seconds.len() as f64 / seconds.iter().sum::<f64>(),
        at(50),
        at(95),
        at(99),
    )
}
