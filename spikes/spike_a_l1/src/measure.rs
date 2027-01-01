//! The two measurements: how many refinery-years a core simulates in an hour, and how long 64 forks of 30 days take.
use crate::books::Books;
use crate::plant::{HOUR_NS, Plant};
use crate::readout::{Clock, Forks, rate};
use crate::world::{Boundary, DAY_NS, Event, Halt, TANKS, World, advance, open};
use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

/// Everything that a run leaves behind in one digest: the world, its past and its log.
pub fn root(world: &World<'_>, books: Option<&Books>) -> Digest32 {
    let mut out = Encoder::new();
    out.field(world.digest().as_bytes());
    out.field(world.head().as_bytes());
    match books {
        Some(books) => out.field(books.head().as_bytes()),
        None => out.field(&[]),
    }
    out.field(&books.map_or(0, Books::days).to_le_bytes());
    Digest32::of("forl.spike-a.root.v1", &out.into_bytes())
}

/// The value below which so many in a hundred lie.
pub fn percentile(sorted: &[f64], percent: usize) -> f64 {
    sorted[(sorted.len() * percent / 100).min(sorted.len() - 1)]
}

/// The median, the 95th percentile and the largest.
fn spread(mut values: Vec<f64>) -> [f64; 3] {
    values.sort_by(f64::total_cmp);
    let largest = values[values.len() - 1];
    [percentile(&values, 50), percentile(&values, 95), largest]
}

#[derive(Clone, Debug)]
pub struct Rated {
    pub hours: u64,
    pub intervals: u64,
    pub wall_s: f64,
    /// Of this thread, where the system tells it.
    pub cpu_s: Option<f64>,
    pub refinery_years_per_core_hour: f64,
    /// Microseconds of an hour: the median, the 95th percentile and the longest. The log's share is not in them.
    pub step_us: [f64; 3],
    /// The log and its checkpoints, as a share of the whole.
    pub log_share: f64,
    /// Milliseconds until a day is safe on the disk: the median, the 95th percentile and the longest. A full or busy disk shows here.
    pub log_day_ms: Option<[f64; 3]>,
    /// Passes over the recycle until nothing changed: the mean and the most.
    pub passes: [f64; 2],
    /// Bytes kept of a refinery-year: records and checkpoints.
    pub kept_bytes_a_year: [f64; 2],
    /// To read a gauge's number back with all that it rests on, microseconds.
    pub explain_p95_us: Option<f64>,
    pub root: Digest32,
}

/// Processor time of the calling thread, s. Linux only.
fn cpu_s() -> Option<f64> {
    let text = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    Some(text.split_whitespace().next()?.parse::<f64>().ok()? / 1e9)
}

fn passes(boundaries: &[Boundary]) -> impl Iterator<Item = u32> {
    boundaries
        .iter()
        .filter_map(|boundary| boundary.interval.as_ref())
        .map(|interval| interval.flowsheet.receipt.passes)
}

/// Runs the site for so many days by the hour. With a folder, every day is written down there.
pub fn rated(
    plant: &Arc<Plant<'_>>,
    days: u32,
    mut work: u64,
    folder: Option<&Path>,
) -> Result<Rated, Halt> {
    let wrong = |error: crate::books::BooksError| Halt::Refused(format!("{error:?}"));
    let mut books = folder.map(Books::create).transpose().map_err(wrong)?;
    let mut world = open(plant, Clock::Hour, false);
    let hours = u64::from(days) * 24;
    let mut step_us = Vec::with_capacity(hours as usize);
    let mut log_ms = Vec::with_capacity(days as usize);
    let (mut all, mut most, mut intervals) = (0u64, 0, 0u64);
    let (began, before) = (Instant::now(), cpu_s());
    for day in 0..i64::from(days) {
        let mut boundaries = Vec::with_capacity(32);
        for hour in 1..=24 {
            let started = Instant::now();
            let (done, left) = advance(&mut world, SimTimeNs(day * DAY_NS + hour * HOUR_NS), work)?;
            step_us.push(started.elapsed().as_secs_f64() * 1e6);
            work = left;
            boundaries.extend(done);
        }
        for passes in passes(&boundaries) {
            all += u64::from(passes);
            most = most.max(passes);
            intervals += 1;
        }
        if let Some(books) = &mut books {
            let started = Instant::now();
            books.close(&world, &boundaries).map_err(wrong)?;
            log_ms.push(started.elapsed().as_secs_f64() * 1e3);
        }
    }
    let wall_s = began.elapsed().as_secs_f64();
    let cpu_s = cpu_s().zip(before).map(|(after, before)| after - before);
    let root = root(&world, books.as_ref());
    let logged = log_ms.iter().sum::<f64>() / 1e3;

    let mut kept = [0.0; 2];
    let mut explain_p95_us = None;
    if let Some(books) = &mut books {
        kept = books
            .bytes
            .map(|bytes| bytes as f64 / f64::from(days) * 365.0);
        if plant.stages.observation {
            let mut took = Vec::new();
            for k in 0..200u64 {
                let (day, hour, n) = (
                    1 + k * 7 % u64::from(days),
                    (k * 11 % 24) as usize,
                    1 + (k * 13 % TANKS as u64) as usize,
                );
                let started = Instant::now();
                std::hint::black_box(books.explain(day, hour, n).map_err(wrong)?);
                took.push(started.elapsed().as_secs_f64() * 1e6);
            }
            took.sort_by(f64::total_cmp);
            explain_p95_us = Some(percentile(&took, 95));
        }
    }
    Ok(Rated {
        hours,
        intervals,
        wall_s,
        cpu_s,
        refinery_years_per_core_hour: rate(hours, wall_s, 1),
        step_us: spread(step_us),
        log_share: logged / wall_s,
        log_day_ms: (!log_ms.is_empty()).then(|| spread(log_ms)),
        passes: [all as f64 / intervals.max(1) as f64, f64::from(most)],
        kept_bytes_a_year: kept,
        explain_p95_us,
        root,
    })
}

#[derive(Clone, Debug)]
pub struct Forked {
    pub run: Forks,
    /// Seconds for one fork: the median, the 95th percentile and the longest.
    pub each_s: [f64; 3],
    /// Intervals that all forks settled.
    pub intervals: u64,
    /// What each fork came to, in the order of their plans.
    pub roots: Vec<Digest32>,
}

/// How much crude the n-th fork's manager wants, t/h. The first one changes nothing.
pub fn plan_t_h(fork: u32) -> u64 {
    crate::world::CRUDE_T_H - 2 * u64::from(fork)
}

/// Forks the world so many times and runs each for so many days by another plan, on so many threads.
pub fn forked(
    parent: &World<'_>,
    forks: u32,
    days: u32,
    cores: u32,
    zooms: bool,
    work: u64,
) -> Result<Forked, Halt> {
    let stop = SimTimeNs(parent.now().0 + i64::from(days) * DAY_NS);
    let next = AtomicU32::new(0);
    let began = Instant::now();
    let snapshot = parent.snapshot();
    let worker = || -> Result<Vec<(u32, f64, u64, Digest32)>, Halt> {
        let mut done = Vec::new();
        loop {
            let fork = next.fetch_add(1, Ordering::Relaxed);
            if fork >= forks {
                return Ok(done);
            }
            let started = Instant::now();
            let mut world = snapshot
                .fork()
                .map_err(|error| Halt::Refused(format!("{error:?}")))?;
            // The plan holds from the next morning on.
            let plan = Event::Plan(plan_t_h(fork)).at(SimTimeNs(parent.now().0 + DAY_NS));
            world
                .enqueue(vec![plan])
                .map_err(|error| Halt::Refused(format!("{error:?}")))?;
            let (boundaries, _) = advance(&mut world, stop, work)?;
            let intervals = passes(&boundaries).count() as u64;
            done.push((
                fork,
                started.elapsed().as_secs_f64(),
                intervals,
                root(&world, None),
            ));
        }
    };
    let results: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..cores).map(|_| scope.spawn(worker)).collect();
        threads
            .into_iter()
            .map(|thread| thread.join().expect("a fork's thread ends"))
            .collect()
    });
    let wall_s = began.elapsed().as_secs_f64();
    let mut done = Vec::new();
    for result in results {
        done.extend(result?);
    }
    done.sort_by_key(|(fork, ..)| *fork);
    Ok(Forked {
        run: Forks {
            clock: Clock::Day,
            zooms,
            cores,
            wall_s,
        },
        each_s: spread(done.iter().map(|(_, took, ..)| *took).collect()),
        intervals: done.iter().map(|(.., intervals, _)| intervals).sum(),
        roots: done.into_iter().map(|(.., root)| root).collect(),
    })
}

/// How many digests an hour makes, how many bytes they cover, and how long it takes to make them again, microseconds: the least that its
/// receipts cost.
#[cfg(feature = "probe")]
pub fn hashing(plant: &Arc<Plant<'_>>) -> Result<[f64; 3], Halt> {
    use std::cell::RefCell;
    use std::rc::Rc;
    let mut world = open(plant, Clock::Hour, false);
    advance(&mut world, SimTimeNs(DAY_NS), u64::MAX)?;
    let records = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&records);
    let hours = 6;
    let stop = SimTimeNs(DAY_NS + hours * HOUR_NS);
    let note = move |record: forl_types::HashedRecord<'_>| {
        sink.borrow_mut()
            .push((record.tag.unwrap_or("(content)"), record.canonical.to_vec()))
    };
    forl_types::probe_digests(note, || advance(&mut world, stop, u64::MAX).map(|_| ()))?;
    let records = records.take();
    let bytes: usize = records.iter().map(|(_, bytes)| bytes.len()).sum();
    let mut took: Vec<f64> = (0..21)
        .map(|_| {
            let started = Instant::now();
            for (tag, bytes) in &records {
                std::hint::black_box(Digest32::of(tag, bytes));
            }
            started.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    took.sort_by(f64::total_cmp);
    Ok([records.len() as f64, bytes as f64, took[10]].map(|sum| sum / hours as f64))
}
