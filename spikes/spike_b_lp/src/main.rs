//! `spike-b-lp text [N]`: a problem as its digest sees it, or all of them. `catalogue`: one line for each problem, in the form of `catalogue.tsv`.
//! `run SOLVER [FIRST LAST]`: solve and check, one line of JSON for each problem. `judge FILE...`: the verdict on BET-06 from the
//! lines of `run`.
//!
//! Exit 0; 2 for a wrong command; 8 if a problem is not the one that was frozen (505).

use spike_b_lp::check::check;
use spike_b_lp::family::{Case, ROW_FAMILIES, SEED};
use spike_b_lp::judge::{CASES, Matrix, Timed, judge};
use spike_b_lp::solvers::{Handed, TIMED, solve};
use std::collections::BTreeMap;
use std::process::ExitCode;

const FROZEN: &str = include_str!("../catalogue.tsv");
const REFERENCE: &str = include_str!("../reference.txt");

fn line(case: &Case) -> String {
    let (count, least, most) = case.coefficients();
    let (n, seed) = (case.number, SEED + case.number);
    format!("{n}\t{seed}\t{count}\t{least}\t{most}\t{}", case.digest())
}

/// The exact optimum of a problem in thousands of dollars, rounded to a double.
fn best(number: u64) -> f64 {
    let line = REFERENCE.lines().nth(number as usize).expect("a reference");
    let mut cells = line.split(' ');
    assert_eq!(
        cells.next(),
        Some(number.to_string().as_str()),
        "the order of the references"
    );
    assert_eq!(cells.next(), Some("optimal"));
    cells
        .nth(1)
        .expect("an objective")
        .parse()
        .expect("a number")
}

fn run(name: &str, first: u64, last: u64) -> Result<(), (u8, String)> {
    let (_, solver) = TIMED
        .iter()
        .find(|(n, _)| *n == name)
        .ok_or((2, format!("no solver {name}")))?;
    let frozen: Vec<&str> = FROZEN.lines().filter(|l| !l.starts_with('#')).collect();
    for number in first..last {
        let case = Case::new(number);
        if frozen.get(number as usize) != Some(&line(&case).as_str()) {
            return Err((8, format!("505: problem {number} is not the frozen one")));
        }
        let handed = Handed::new(&case);
        let answer = solve(*solver, &handed);
        let found = check(&case, best(number), answer.status, &answer.x);
        let say = |v: f64| {
            if v.is_finite() {
                format!("{v:.3e}")
            } else {
                "null".into()
            }
        };
        println!(
            "{{\"solver\":\"{name}\",\"case\":{number},\"status\":\"{:?}\",\"wall_ns\":{},\"steps\":{},\"row\":{},\"column\":{},\"objective\":{},\"valid\":{}}}",
            answer.status,
            answer.wall_ns,
            answer.steps,
            say(found.row),
            say(found.column),
            say(found.objective),
            found.valid
        );
    }
    Ok(())
}

/// The value of a key in a line that `run` wrote.
fn cell<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.split_once(&format!("\"{key}\":"))?.1;
    Some(rest.split([',', '}']).next()?.trim_matches('"'))
}

fn verdict(files: &[String]) -> Result<(), (u8, String)> {
    let mut by_solver: BTreeMap<String, BTreeMap<u64, Timed>> = BTreeMap::new();
    for file in files {
        let text = std::fs::read_to_string(file).map_err(|e| (2, format!("{file}: {e}")))?;
        for line in text.lines() {
            let wrong = || (2, format!("{file}: {line}"));
            let number = cell(line, "case")
                .and_then(|v| v.parse().ok())
                .ok_or_else(wrong)?;
            let result = Timed {
                wall_ns: cell(line, "wall_ns")
                    .and_then(|v| v.parse().ok())
                    .ok_or_else(wrong)?,
                valid: cell(line, "valid").ok_or_else(wrong)? == "true",
            };
            let of = by_solver
                .entry(cell(line, "solver").ok_or_else(wrong)?.into())
                .or_default();
            if number >= CASES as u64 || of.insert(number, result).is_some() {
                return Err((
                    2,
                    format!("{file}: problem {number} is not of the catalogue, or was timed twice"),
                ));
            }
        }
    }
    let matrices: Vec<Matrix> = by_solver
        .into_iter()
        .map(|(solver, results)| Matrix {
            admitted: TIMED.iter().any(|(name, _)| *name == solver),
            solver,
            results: results.into_values().collect(),
        })
        .collect();
    for matrix in &matrices {
        let all = matrix.summary();
        println!(
            "{{\"solver\":\"{}\",\"admitted\":{},\"solves\":{},\"misses\":{},\"median_ms\":{:.3},\"mean_ms\":{:.3},\"total_s\":{:.3}}}",
            matrix.solver,
            matrix.admitted,
            all.solves,
            all.misses,
            all.median_ns as f64 / 1e6,
            all.mean_ns / 1e6,
            all.mean_ns * all.solves as f64 / 1e9
        );
    }
    println!(
        "{{\"bet\":\"BET-06\",\"verdict\":\"{:?}\"}}",
        judge(&matrices)
    );
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let number = |text: &str| text.parse::<u64>().map_err(|e| (2, format!("{text}: {e}")));
    let done = match words.as_slice() {
        ["text"] => {
            (0..CASES as u64).for_each(|n| print!("{}", Case::new(n).text()));
            Ok(())
        }
        ["text", n] => number(n).map(|n| print!("{}", Case::new(n).text())),
        ["catalogue"] => {
            for (name, count) in ROW_FAMILIES {
                println!("# {count} rows: {name}");
            }
            println!(
                "# case, seed, coefficients, the smallest and the largest of them in ten-thousandths, BLAKE3 of the text"
            );
            (0..CASES as u64).for_each(|n| println!("{}", line(&Case::new(n))));
            Ok(())
        }
        ["run", solver] => run(solver, 0, CASES as u64),
        ["run", solver, first, last] => {
            number(first).and_then(|first| run(solver, first, number(last)?))
        }
        ["judge", _, ..] => verdict(&args[1..]),
        _ => Err((
            2,
            "text [N] | catalogue | run SOLVER [FIRST LAST] | judge FILE...".into(),
        )),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, why)) => {
            eprintln!("spike-b-lp: {why}");
            ExitCode::from(code)
        }
    }
}
