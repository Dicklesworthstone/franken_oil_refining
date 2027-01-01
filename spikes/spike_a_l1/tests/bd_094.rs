//! BD-094: the L1 world from end to end, and what its two measurements mean.
use forl_flowsheet::network::{
    ComponentIx, Digest32, MaterialAmount, SimTimeNs, StreamInventory, UnitId,
};
use forl_types::JsonValue;
use spike_a_l1::measure::{forked, rated};
use spike_a_l1::origin::{KEYS, missing};
use spike_a_l1::plant::{
    COMPONENTS, HOUR_NS, Materials, Plant, RECYCLE, SURGE, SURGE_MAY_BE_OFF, Stages, mass_fg, unit,
};
use spike_a_l1::readout::*;
use spike_a_l1::world::{Boundary, CRUDE_T_H, DAY_NS, Halt, World, advance, open};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Arc;

fn materials() -> Materials {
    Materials::with_extra_cuts(COMPONENTS as u32 - 5)
}

/// A new, empty folder of this run.
fn folder(name: &str) -> PathBuf {
    let path =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn root(stages: Stages, name: &str) -> Digest32 {
    let m = materials();
    let plant = Arc::new(Plant::new(&m, stages).unwrap());
    let folder = stages.logs.then(|| folder(name));
    rated(&plant, 2, u64::MAX, folder.as_deref()).unwrap().root
}

#[test]
fn the_plant_has_the_size_of_the_gate() {
    let m = materials();
    let plant = Arc::new(Plant::new(&m, Stages::ALL).unwrap());
    assert_eq!(m.layout.slots().len(), 180);
    assert_eq!(plant.units(), [14, 6]);
    let world = open(&plant, Clock::Hour, false);
    assert_eq!(world.state().farm().tanks().len(), 60);
}

/// Each stage contributes to the state root: a world without it comes to another one. The same world comes to the same root.
#[test]
fn flash_tears_allocation_observation_wired() {
    let all = root(Stages::ALL, "all");
    assert_eq!(all, root(Stages::ALL, "again"));
    for name in Stages::NAMES {
        assert_ne!(
            all,
            root(Stages::without(name).unwrap(), name),
            "{name} adds nothing"
        );
    }
}

fn outlet_fg(m: &Materials, done: &[Boundary], id: &UnitId, outlet: usize) -> u128 {
    let interval = done
        .iter()
        .find_map(|boundary| boundary.interval.as_ref())
        .unwrap();
    mass_fg(m, &interval.flowsheet.units[id].outlets[outlet].inventory)
}

/// The stages do what they are there for: every drum parts its feed, some gas goes round, and the buyer of hydrogen gets what is left over.
#[test]
fn every_stage_does_its_work() {
    let m = materials();
    let plant = Arc::new(Plant::new(&m, Stages::ALL).unwrap());
    let mut world = open(&plant, Clock::Hour, false);
    let (done, _) = advance(&mut world, SimTimeNs(HOUR_NS), u64::MAX).unwrap();
    for drum in 0..6 {
        let [liquid, vapour] =
            [0, 1].map(|outlet| outlet_fg(&m, &done, &unit("DRUM", drum), outlet));
        assert!(
            liquid > 0 && vapour > 0,
            "drum {drum} parts nothing: {liquid} {vapour}"
        );
    }
    let interval = done
        .iter()
        .find_map(|boundary| boundary.interval.as_ref())
        .unwrap();
    assert!(
        interval.flowsheet.receipt.passes > 2,
        "the recycle settles at once"
    );
    let round = outlet_fg(&m, &done, &unit(RECYCLE.0, RECYCLE.1), 1);
    let feed = outlet_fg(&m, &done, &unit("MIX", 1), 0);
    assert!(round * 100 > feed, "{round} of {feed} go round");

    // The hydrocracker gets all it asks for. The buyer after it asks for more than there is.
    let [cracker, sold, over] =
        [0, 1, 2].map(|outlet| outlet_fg(&m, &done, &unit("HEADER", 1), outlet));
    let asked = mass_fg(&m, &m.gas(40_000_000_000));
    // The gas of the comparison has all the nitrogen, 0.3 g, and the cracker gets its share of it.
    assert!(
        cracker.abs_diff(asked) < asked / 100_000,
        "the cracker gets {cracker} of {asked}"
    );
    assert!(
        sold > 0 && sold < mass_fg(&m, &m.gas(300_000_000_000)) && over == 0,
        "sold {sold}, left over {over}"
    );
}

/// The accounts of an inventory as plain numbers, slot by slot.
fn accounts(inventory: &StreamInventory) -> Vec<(ComponentIx, Vec<i64>)> {
    let numbers = |row: &MaterialAmount| match *row {
        MaterialAmount::Species { umol, .. } => vec![umol],
        MaterialAmount::Attributed { bulk_umol, ash_ug } => {
            bulk_umol.into_iter().chain([ash_ug]).collect()
        }
    };
    let rows = inventory.rows().iter();
    rows.map(|(&ix, row)| (ix, numbers(row))).collect()
}

/// The recycle ends in a drum that takes up what no pass repeats. Every interval settles in two weeks on the Day clock, the few minutes between
/// two events as well, and the drum never stands further from its stock than its card says.
#[test]
fn the_surge_drum_lets_every_interval_settle() {
    let m = materials();
    let plant = Arc::new(Plant::new(&m, Stages::ALL).unwrap());
    let surge = unit(SURGE.0, SURGE.1);
    let stock = accounts(&plant.stock[&surge][0].inventory);
    let mut world = open(&plant, Clock::Day, true);
    let (done, _) = advance(&mut world, SimTimeNs(14 * DAY_NS), u64::MAX).unwrap();
    let (mut held, mut furthest, mut passes) = (0, 0, Vec::new());
    let mut hours = Vec::new();
    for interval in done.iter().filter_map(|b| b.interval.as_ref()) {
        let closing = accounts(&interval.flowsheet.units[&surge].closing_holdup[0].inventory);
        assert_eq!(closing.len(), stock.len());
        for ((ix, now), (was_ix, was)) in closing.iter().zip(&stock) {
            assert_eq!(ix, was_ix);
            for (now, was) in now.iter().zip(was) {
                furthest = furthest.max(now.abs_diff(*was));
            }
        }
        let receipt = &interval.flowsheet.receipt;
        held += usize::from(receipt.held == [surge.clone()]);
        passes.push(receipt.passes);
        let took = interval.receipt.end().0 - interval.receipt.start().0;
        hours.push(took as f64 / HOUR_NS as f64);
    }
    println!("{held} of {} held, {furthest} off at most", passes.len());
    println!("{passes:?} passes in {hours:.2?} h");
    assert!(held > 0 && furthest > 0);
    assert!(furthest <= u64::from(SURGE_MAY_BE_OFF.each));
    assert!(hours.iter().any(|h| *h < 1.0) && hours.iter().any(|h| *h > 12.0));
}

/// The manager knows the crude tank only by its gauge. When that shows less than five days of crude, the plant runs slower until a ship comes.
#[test]
fn the_manager_acts_on_what_the_gauges_show() {
    let m = materials();
    let crude = |stages| {
        let plant = Arc::new(Plant::new(&m, stages).unwrap());
        let mut world = open(&plant, Clock::Day, false);
        let (done, _) = advance(&mut world, SimTimeNs(12 * DAY_NS), u64::MAX).unwrap();
        let days = done
            .iter()
            .filter_map(|boundary| boundary.interval.as_ref());
        let rates = days.map(|day| {
            let hours = (day.receipt.end().0 - day.receipt.start().0) as f64 / HOUR_NS as f64;
            let crude = day.charges.iter().find(|charge| charge.feed == plant.crude);
            let drawn = crude.unwrap().withdrawal.contents.inventory();
            (mass_fg(&m, drawn) as f64 / 1e21 / hours).round() as u64
        });
        rates.collect::<Vec<_>>()
    };
    let blind = crude(Stages::without("observation").unwrap());
    assert!(blind.iter().all(|rate| *rate == CRUDE_T_H), "{blind:?}");
    let seeing = crude(Stages::ALL);
    assert!(
        seeing.contains(&CRUDE_T_H) && seeing.contains(&(CRUDE_T_H * 17 / 20)),
        "{seeing:?}"
    );
}

#[test]
fn rate_formula_units() {
    // A year in an hour of one core is one; two cores make half of it, a minute sixty times as much.
    assert_eq!(rate(8760, 3600.0, 1), 1.0);
    assert_eq!(rate(8760, 3600.0, 2), 0.5);
    assert_eq!(rate(8760, 60.0, 1), 60.0);
    // §66.4: 300 mean 1.37 ms for an hour of the refinery.
    assert!((rate(1, 3600.0 / (300.0 * 8760.0), 1) - 300.0).abs() < 1e-9);
}

#[test]
fn readout_bands_300_30() {
    for optimized in [false, true] {
        assert_eq!(rate_readout(350.0, optimized), RateReadout::Holds);
        assert_eq!(rate_readout(300.0, optimized), RateReadout::Holds);
        assert_eq!(
            rate_readout(300.0_f64.next_down(), optimized),
            RateReadout::Interim
        );
        assert_eq!(rate_readout(120.0, optimized), RateReadout::Interim);
        assert_eq!(rate_readout(30.0, optimized), RateReadout::Interim);
    }
    for rate in [30.0_f64.next_down(), 20.0, 0.0] {
        assert_eq!(
            rate_readout(rate, false),
            RateReadout::NotYet,
            "nobody has tried to make it faster"
        );
        assert_eq!(rate_readout(rate, true), RateReadout::Fallback);
    }
}

#[test]
fn fork_day_clock_default() {
    assert_eq!(Clock::default(), Clock::Day);
}

#[test]
fn fork_5s_boundary_event_zoom_day_clock() {
    let run = |wall_s| Forks {
        clock: Clock::Day,
        zooms: true,
        cores: 8,
        wall_s,
    };
    assert_eq!(fork_readout(run(4.9)), ForkReadout::Within);
    assert_eq!(fork_readout(run(5.0)), ForkReadout::Within);
    assert_eq!(fork_readout(run(5.1)), ForkReadout::Beyond);
    let not = |run| {
        assert!(
            matches!(fork_readout(run), ForkReadout::NotReportable(_)),
            "{run:?}"
        )
    };
    not(Forks {
        cores: 7,
        ..run(1.0)
    });
    not(Forks {
        zooms: false,
        ..run(1.0)
    });
    not(Forks {
        clock: Clock::Hour,
        ..run(1.0)
    });
}

/// Who runs a fork changes nothing in it, and each plan leads somewhere else. Ships and full tanks end an interval in the middle of a day.
#[test]
fn forks_do_not_depend_on_their_threads() {
    let m = materials();
    let plant = Arc::new(Plant::new(&m, Stages::ALL).unwrap());
    let mut parent = open(&plant, Clock::Day, true);
    advance(&mut parent, SimTimeNs(DAY_NS), u64::MAX).unwrap();
    let before = parent.digest();
    let one = forked(&parent, 4, 6, 1, true, u64::MAX).unwrap();
    let three = forked(&parent, 4, 6, 3, true, u64::MAX).unwrap();
    assert_eq!(one.roots, three.roots);
    assert_eq!(one.roots.iter().collect::<BTreeSet<_>>().len(), 4);
    assert!(
        one.intervals > 4 * 6,
        "{} intervals: nothing happened between two mornings",
        one.intervals
    );
    assert_eq!(parent.digest(), before, "a fork changed its parent");
}

#[test]
fn a_world_whose_work_runs_out_has_no_rate() {
    let m = materials();
    let plant = Arc::new(Plant::new(&m, Stages::ALL).unwrap());
    assert_eq!(
        rated(&plant, 1, 200, Some(&folder("short"))).unwrap_err(),
        Halt::Budget
    );
}

/// The gauge's number with the receipt of its hour and the tank's checkpoint is read back from the disk.
#[test]
fn a_number_of_the_log_can_be_explained() {
    let m = materials();
    let plant = Arc::new(Plant::new(&m, Stages::ALL).unwrap());
    let mut world: World<'_> = open(&plant, Clock::Hour, false);
    let mut books = spike_a_l1::books::Books::create(&folder("explained")).unwrap();
    for day in 1..=2 {
        let (done, _) = advance(&mut world, SimTimeNs(day * DAY_NS), u64::MAX).unwrap();
        books.close(&world, &done).unwrap();
    }
    let crude = world
        .state()
        .farm()
        .tank(&spike_a_l1::world::tank(1))
        .unwrap();
    let told = books.explain(2, 23, 1).unwrap();
    let held_t = crude.mass_fg() as f64 / 1e21;
    assert!(
        (told.shown_t as f64 - held_t).abs() <= 0.000_3 * held_t + 1.0,
        "{} shown, {held_t} held",
        told.shown_t
    );
    assert_eq!(told.stock.len(), crude.inventory().rows().len());
    // A tank that nobody touched stands in the first day's checkpoint only.
    assert!(!books.explain(2, 0, 60).unwrap().stock.is_empty());
}

fn program(args: &[&str], budget: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_spike_a_l1"));
    command.args(args);
    for name in ["FORL_JOB_CORES", "FORL_JOB_MEM_GB", "FORL_JOB_WALL_MIN"] {
        command.env_remove(name);
        if budget {
            command.env(name, "4");
        }
    }
    command.output().unwrap()
}

fn last_record(output: &Output) -> (String, JsonValue) {
    let text = String::from_utf8(output.stdout.clone()).unwrap();
    let line = text
        .lines()
        .last()
        .expect("the program says something")
        .to_string();
    let record = JsonValue::parse(&line).unwrap();
    (line, record)
}

fn number(record: &JsonValue, key: &str) -> Option<f64> {
    match record.get(key) {
        Some(JsonValue::Number(text)) => text.parse().ok(),
        _ => None,
    }
}

/// Host, cores, memory, wall time, closure and toolchain stand in every record. What is no measurement says so and has no rate.
#[test]
fn receipt_complete() {
    let done = program(&["rate", "1", folder("receipt").to_str().unwrap()], true);
    assert_eq!(
        done.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    let (line, record) = last_record(&done);
    assert_eq!(missing(&line), [""; 0]);
    assert!(number(&record, "refinery_years_per_core_hour").unwrap() > 0.0);
    assert!(number(&record, "wall_s").unwrap() > 0.0);
    for key in KEYS {
        assert_eq!(
            missing(&line.replace(&format!("\"{key}\":"), "\"left-out\":")),
            [key]
        );
    }

    let stubbed = program(
        &[
            "rate",
            "1",
            folder("stubbed").to_str().unwrap(),
            "--without",
            "flash",
        ],
        true,
    );
    assert_eq!(stubbed.status.code(), Some(0));
    let (_, record) = last_record(&stubbed);
    assert_eq!(
        record.get("refinery_years_per_core_hour"),
        Some(&JsonValue::Null)
    );
    assert_eq!(
        record.get("invalid"),
        Some(&JsonValue::String("without flash".into()))
    );
}

#[test]
fn the_program_refuses_by_the_plans_codes() {
    let refused = |output: Output, code: f64, exit| {
        let (line, record) = last_record(&output);
        assert_eq!(
            (number(&record, "code"), output.status.code()),
            (Some(code), Some(exit)),
            "{line}"
        );
        assert!(!line.contains("refinery_years"));
    };
    refused(
        program(&["rate", "1", folder("unpaid").to_str().unwrap()], false),
        919.0,
        2,
    );
    refused(
        program(
            &[
                "rate",
                "1",
                folder("broke").to_str().unwrap(),
                "--work",
                "200",
            ],
            true,
        ),
        903.0,
        4,
    );
}

/// Four cores are no eight: the time is told, the predicate is not.
#[test]
fn forks_on_fewer_cores_are_not_reportable() {
    let done = program(&["forks", "30"], true);
    assert_eq!(
        done.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    let (line, record) = last_record(&done);
    assert_eq!(
        record.get("readout"),
        Some(&JsonValue::String(
            "NotReportable: fewer than 8 cores".into()
        )),
        "{line}"
    );
}
