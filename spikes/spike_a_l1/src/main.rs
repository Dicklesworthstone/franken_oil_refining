//! `spike_a_l1 rate DAYS FOLDER`  runs the site by the hour and writes every day into a new journal in FOLDER, which has to be empty.
//! `spike_a_l1 forks DAYS`        runs 64 forks of so many days on the Day clock, on 8 threads.
//! `spike_a_l1 plant`             says what the plant is, and how much goes round in it.
//!
//! After these may stand `--without STAGE` (flash, tears, allocation, observation or logs), `--work UNITS` (what may be spent, one unit for each
//! unit of the plant that is asked), `--optimized` (one optimization cycle is done) and `--forks N`.
//! Prints one JSON object a line. Exit: 0 done | 1 wrong use | 2 no job budget (919) | 4 the work ran out (903) | 8 the world refused.
#![forbid(unsafe_code)]
use forl_flowsheet::network::SimTimeNs;
use spike_a_l1::measure::{forked, rated};
use spike_a_l1::origin::Origin;
use spike_a_l1::plant::{COMPONENTS, HOUR_NS, Materials, Plant, Stages, mass_fg};
use spike_a_l1::readout::{FORK_CORES, FORKS, fork_readout, rate_readout};
use spike_a_l1::world::{DAY_NS, Halt, TANKS, advance, open};
use std::process::ExitCode;
use std::sync::Arc;

struct Asked {
    what: String,
    days: u32,
    folder: Option<String>,
    without: Option<String>,
    work: u64,
    optimized: bool,
    forks: u32,
}

fn asked() -> Result<Asked, String> {
    let mut asked = Asked {
        what: String::new(),
        days: 1,
        folder: None,
        without: None,
        work: u64::MAX,
        optimized: false,
        forks: FORKS,
    };
    let mut plain = Vec::new();
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        let mut next = || words.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--without" => asked.without = Some(next()?),
            "--work" => asked.work = next()?.parse().map_err(|_| "--work needs a whole number")?,
            "--forks" => {
                asked.forks = next()?
                    .parse()
                    .map_err(|_| "--forks needs a whole number")?
            }
            "--optimized" => asked.optimized = true,
            _ => plain.push(word),
        }
    }
    let mut plain = plain.into_iter();
    asked.what = plain.next().ok_or("rate, forks or plant?")?;
    if let Some(days) = plain.next() {
        asked.days = days
            .parse()
            .ok()
            .filter(|days| *days > 0)
            .ok_or("the days must be a whole number above 0")?;
    }
    asked.folder = plain.next();
    if plain.next().is_some() {
        return Err("too many words".into());
    }
    Ok(asked)
}

fn refusal(code: u16, subcase: &str, detail: &str, exit: u8) -> ExitCode {
    println!(
        "{{\"kind\":\"refusal\",\"code\":{code},\"subcase\":\"{subcase}\",\"detail\":{detail:?},\"exit\":{exit}}}"
    );
    ExitCode::from(exit)
}

fn halted(halt: Halt) -> ExitCode {
    match halt {
        Halt::Budget => refusal(
            903,
            "work_budget_exhausted",
            "the work ran out before the run was over, so there is no rate",
            4,
        ),
        Halt::Refused(why) => {
            eprintln!("{why}");
            ExitCode::from(8)
        }
    }
}

fn numbers(values: &[f64], digits: usize) -> String {
    let values: Vec<_> = values
        .iter()
        .map(|value| format!("{value:.digits$}"))
        .collect();
    format!("[{}]", values.join(","))
}

fn optional(value: Option<f64>, digits: usize) -> String {
    value.map_or("null".into(), |value| format!("{value:.digits$}"))
}

fn main() -> ExitCode {
    let asked = match asked() {
        Ok(asked) => asked,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(1);
        }
    };
    let Some(origin) = Origin::of_job(|name| std::env::var(name).ok()) else {
        return refusal(
            919,
            "job_budget_undeclared",
            "FORL_JOB_CORES, FORL_JOB_MEM_GB and FORL_JOB_WALL_MIN say what the run may use",
            2,
        );
    };
    let stages = match &asked.without {
        None => Stages::ALL,
        Some(name) => match Stages::without(name) {
            Some(stages) => stages,
            None => {
                eprintln!("no stage is called {name}; there are {:?}", Stages::NAMES);
                return ExitCode::from(1);
            }
        },
    };
    let m = Materials::with_extra_cuts(COMPONENTS as u32 - 5);
    let plant = match Plant::new(&m, stages) {
        Ok(plant) => Arc::new(plant),
        Err(why) => return halted(Halt::Refused(why.0)),
    };
    let [l0, l1] = plant.units();
    let size = format!(
        "\"components\":{COMPONENTS},\"units_l0\":{l0},\"units_l1\":{l1},\"tanks\":{TANKS}"
    );
    let job = origin.members();
    match asked.what.as_str() {
        "plant" => {
            let mut world = open(&plant, spike_a_l1::readout::Clock::Hour, false);
            for hour in 1..=i64::from(asked.days) * 24 {
                let (done, _) = match advance(&mut world, SimTimeNs(hour * HOUR_NS), asked.work) {
                    Ok(done) => done,
                    Err(halt) => return halted(halt),
                };
                for interval in done
                    .iter()
                    .filter_map(|boundary| boundary.interval.as_ref())
                {
                    let tonnes = |mass: u128| mass as f64 / 1e21;
                    let round = plant.tear.as_ref().map_or(0.0, |port| {
                        tonnes(mass_fg(
                            &m,
                            &interval.flowsheet.units[&port.unit].outlets[port.index].inventory,
                        ))
                    });
                    let crude: f64 = interval
                        .charges
                        .iter()
                        .map(|charge| tonnes(mass_fg(&m, charge.withdrawal.contents.inventory())))
                        .sum();
                    let receipt = &interval.flowsheet.receipt;
                    println!(
                        "{{\"kind\":\"hour\",\"hour\":{hour},\"charged_t\":{crude:.3},\"recycled_t\":{round:.3},\"passes\":{},\"retreats\":{},\"held\":{}}}",
                        receipt.passes,
                        receipt.retreats,
                        receipt.held.len()
                    );
                }
            }
            #[cfg(feature = "probe")]
            match spike_a_l1::measure::hashing(&plant) {
                Ok([digests, bytes, us]) => println!(
                    "{{\"kind\":\"hashing\",{job},\"digests_an_hour\":{digests:.0},\"bytes_an_hour\":{bytes:.0},\"us_an_hour\":{us:.0}}}"
                ),
                Err(halt) => return halted(halt),
            }
            println!("{{\"kind\":\"plant\",{size},{job}}}");
            ExitCode::SUCCESS
        }
        "rate" => {
            let folder = match (&asked.folder, stages.logs) {
                (Some(folder), true) => Some(std::path::PathBuf::from(folder)),
                (None, true) => {
                    eprintln!("rate needs a folder for its journal");
                    return ExitCode::from(1);
                }
                (_, false) => None,
            };
            let run = match rated(&plant, asked.days, asked.work, folder.as_deref()) {
                Ok(run) => run,
                Err(halt) => return halted(halt),
            };
            let verdict = if stages.complete() {
                let rate = run.refinery_years_per_core_hour;
                format!(
                    "\"refinery_years_per_core_hour\":{rate:.2},\"readout\":\"{:?}\"",
                    rate_readout(rate, asked.optimized)
                )
            } else {
                format!(
                    "\"refinery_years_per_core_hour\":null,\"invalid\":\"without {}\"",
                    asked.without.as_deref().unwrap_or_default()
                )
            };
            println!(
                "{{\"kind\":\"rate\",{size},{job},\"cores_used\":1,\"hours\":{},\"intervals\":{},\"wall_s\":{:.3},\"cpu_s\":{},\"step_us\":{},\
                 \"log_share\":{:.4},\"log_day_ms\":{},\"passes\":{},\"kept_bytes_a_year\":{},\"explain_p95_us\":{},\"optimized\":{},{verdict},\"root\":\"{}\"}}",
                run.hours,
                run.intervals,
                run.wall_s,
                optional(run.cpu_s, 3),
                numbers(&run.step_us, 1),
                run.log_share,
                run.log_day_ms.map_or("null".into(), |ms| numbers(&ms, 1)),
                numbers(&run.passes, 2),
                numbers(&run.kept_bytes_a_year, 0),
                optional(run.explain_p95_us, 1),
                asked.optimized,
                run.root
            );
            ExitCode::SUCCESS
        }
        "forks" => {
            let here = std::thread::available_parallelism()
                .map_or(1, |n| n.get() as u32)
                .min(origin.cores);
            let threads = here.min(FORK_CORES);
            let mut parent = open(&plant, spike_a_l1::readout::Clock::Day, true);
            let run =
                advance(&mut parent, SimTimeNs(10 * DAY_NS), asked.work).and_then(|(_, left)| {
                    forked(&parent, asked.forks, asked.days, threads, true, left)
                });
            let run = match run {
                Ok(run) => run,
                Err(halt) => return halted(halt),
            };
            let verdict = if !stages.complete() {
                format!(
                    "\"readout\":null,\"invalid\":\"without {}\"",
                    asked.without.as_deref().unwrap_or_default()
                )
            } else if (asked.forks, asked.days) != (FORKS, spike_a_l1::readout::FORK_DAYS) {
                "\"readout\":null,\"invalid\":\"not 64 forks of 30 days\"".into()
            } else {
                format!("\"readout\":\"{}\"", fork_readout(run.run))
            };
            let mut roots = forl_flowsheet::network::Encoder::new();
            run.roots
                .iter()
                .for_each(|root| roots.field(root.as_bytes()));
            let root =
                forl_flowsheet::network::Digest32::of("forl.spike-a.forks.v1", &roots.into_bytes());
            println!(
                "{{\"kind\":\"forks\",{size},{job},\"forks\":{},\"days\":{},\"clock\":\"{:?}\",\"zooms\":{},\"cores_used\":{},\"wall_s\":{:.3},\
                 \"each_s\":{},\"intervals\":{},{verdict},\"root\":\"{root}\"}}",
                asked.forks,
                asked.days,
                run.run.clock,
                run.run.zooms,
                run.run.cores,
                run.run.wall_s,
                numbers(&run.each_s, 4),
                run.intervals
            );
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("{other}? rate, forks or plant");
            ExitCode::from(1)
        }
    }
}
