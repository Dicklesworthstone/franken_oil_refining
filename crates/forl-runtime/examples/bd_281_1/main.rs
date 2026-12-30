//! The runtime clauses of `G-SUB-RESOLVE`, bound to one lock set (BD-281.1). `scripts/e2e/bd_281_1_runtime_clauses.sh` runs it.
//!
//! - `bd_281_1 digests PATH=FILE...` prints the digest of a lock set, and that of the `franken-stack.lock` in it. PATH is where a
//!   lock belongs in the repository, FILE where its text is.
//! - `bd_281_1 candidate|committed LOCK_SET STACK COMMIT PATH=FILE...` runs every clause if these locks, which are those of the tree
//!   that runs, have the digests LOCK_SET and STACK. It prints one JSON object a line.
//!
//! Ends with 0 if every clause holds and every planted fault is found, with 8 if not. A refusal ends with its own exit: 2 without a
//! declared budget (919), 8 on another lock (901), and then no clause has run.

mod runner;
mod scenarios;

use forl_runtime::{ExpectedLockClosure, LockClosureMode, lock_digests};
use runner::Request;
use std::process::ExitCode;

const FIXED_SEEDS: usize = 1_000;
const ROTATING_SEEDS: usize = 200;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["digests", files @ ..] => {
            let (lock_set, stack) = lock_digests(&named(&read(files)));
            println!("{lock_set} {stack}");
            ExitCode::SUCCESS
        }
        ["candidate", rest @ ..] => clauses(LockClosureMode::Candidate, rest),
        ["committed", rest @ ..] => clauses(LockClosureMode::Committed, rest),
        _ => usage(),
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "bd_281_1: digests PATH=FILE... | candidate|committed LOCK_SET STACK COMMIT PATH=FILE..."
    );
    ExitCode::from(2)
}

/// Each lock's path in the repository, and its text.
fn read(files: &[&str]) -> Vec<(String, String)> {
    let read = |arg: &&str| {
        let (path, file) = arg.split_once('=').expect("PATH=FILE");
        let text = std::fs::read_to_string(file);
        (
            path.to_string(),
            text.unwrap_or_else(|error| panic!("{file}: {error}")),
        )
    };
    files.iter().map(read).collect()
}

fn named(locks: &[(String, String)]) -> Vec<(&str, &str)> {
    locks
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect()
}

fn clauses(mode: LockClosureMode, args: &[&str]) -> ExitCode {
    let [lock_set, stack, commit, files @ ..] = args else {
        return usage();
    };
    let (Ok(lock_set_digest), Ok(stack_digest)) = (lock_set.parse(), stack.parse()) else {
        return usage();
    };
    let present = read(files);
    let request = Request {
        budget: runner::declared(|name| std::env::var(name).ok()),
        expected: ExpectedLockClosure {
            mode,
            lock_set_digest,
            stack_digest,
        },
        present: &named(&present),
        commit,
        fixed_seeds: FIXED_SEEDS,
        rotating_seeds: ROTATING_SEEDS,
    };
    match runner::run(&request, &mut std::io::stdout().lock()) {
        Ok(Ok(0)) => ExitCode::SUCCESS,
        Ok(Ok(problems)) => {
            eprintln!("bd_281_1: {problems} lines do not hold");
            ExitCode::from(8)
        }
        Ok(Err(refusal)) => {
            println!(
                "{{\"kind\":\"refusal\",\"mode\":\"{}\",\"exit\":{},\"code\":{},\"key\":\"{}\",\"raised_by\":\"{}\",\"fix\":\"{}\",\"what\":{:?}}}",
                mode.as_str(),
                refusal.exit().value(),
                refusal.code().value(),
                refusal.key(),
                refusal.raised_by(),
                refusal.fix().key(),
                refusal.what(),
            );
            ExitCode::from(refusal.exit().value())
        }
        Err(error) => {
            eprintln!("bd_281_1: the output cannot be written: {error}");
            ExitCode::from(1)
        }
    }
}
