//! A boiler's pressure over time (RC-33.86): six runs of a 160 MW power station, and the refinery's steam main when its boilers lose their fire.
//!
//! The report with the records may not be passed on. So the runs start from levels of the moved flows, and each tenth value of the pressure stands beside the
//! forecast that was stamped before it was read (`tests/fixtures/plant/drum_{levels,forecast,reference}.tsv`, `scripts/plant/drum_reference.py`).
//! No measurement judges the refinery's main: the sizes of its boilers are borrowed. It is held against what must be so whatever the sizes are.
//!
//! The level of the water in the drum (RC-33.88) is held against a second calculation of the same law, `scripts/plant/drum_level_reference.py`. What the
//! record says of that law, and of the one that was foretold and failed, the script tells.

#[allow(dead_code)]
#[path = "../examples/drum_runs.rs"]
mod drum_runs;
#[allow(dead_code)]
#[path = "../examples/boiler_runs.rs"]
mod runs;
#[allow(dead_code)]
#[path = "../examples/boiler_trip.rs"]
mod trip;

use forl_flowsheet::network::boiling::Vessel;
use forl_flowsheet::network::water::Saturation;
use forl_flowsheet::own_gas::{FEED_WATER_K, STEAM_PA};
use runs::Sample;
use std::sync::LazyLock;
use trip::site::refinery::plant::plant;
use trip::{
    Main, SIZES, STEP_S, borrowed, borrowed_drum, falls, seconds_until, sinks, water_alone_mm,
};

const LEVELS: &str = include_str!("../../../tests/fixtures/plant/drum_levels.tsv");
const RECORD: &str = include_str!("../../../tests/fixtures/plant/drum_forecast.tsv");
const SECOND: &str = include_str!("../../../tests/fixtures/plant/drum_reference.tsv");
const LEVEL: &str = include_str!("../../../tests/fixtures/plant/drum_level_reference.tsv");
const RUNS: [&str; 6] = [
    "fuel-low",
    "feed-low",
    "valve-low",
    "fuel-high",
    "feed-high",
    "valve-high",
];
const SAMPLES: usize = 300;
/// Pa in one kg/cm².
const TECHNICAL: f64 = 98_066.5;
/// The one number that was set on this plant, on the run feed-low: the temperature with which feed water seems to enter, K.
const FEED_K: f64 = 513.918_803;

static MAIN: LazyLock<Main> = LazyLock::new(Main::of_the_usual_hour);

/// The rows of a table that belong to a run, without its name.
fn rows(table: &'static str, run: &str) -> Vec<Vec<&'static str>> {
    let cells = |line: &'static str| line.split('\t').collect::<Vec<_>>();
    let all = table.lines().skip(1).map(cells);
    all.filter(|row| row[0] == run)
        .map(|row| row[1..].to_vec())
        .collect()
}

/// An input of a run at every sample. A level holds until the next one. The valve stands still where nothing is said of it.
fn whole(run: &str, input: &str) -> Vec<f64> {
    let mut values: Vec<f64> = Vec::new();
    for level in rows(LEVELS, run).iter().filter(|row| row[0] == input) {
        let from = level[1].parse::<usize>().unwrap() / 10;
        assert!(from >= values.len(), "{run} {input} {level:?}");
        let before = values.last().copied().unwrap_or(f64::NAN);
        values.resize(from, before);
        values.push(level[2].parse().unwrap());
    }
    let last = values.last().copied().unwrap_or(1.0);
    values.resize(SAMPLES, last);
    values
}

fn start_pa(run: &str) -> f64 {
    plant(&format!("boiler/oresund-{run}"), "starting_pressure") * TECHNICAL
}

fn samples(run: &str, feed_k: f64, steel: bool) -> Vec<Sample> {
    let printed = |quantity: &str| plant("boiler/oresund", quantity);
    let volume_m3 = ["volume_drum", "volume_risers", "volume_downcomers"].map(printed);
    let steel_j_k = printed("steel") * printed("steel_heat_capacity");
    let [fuel, feed, opening] = ["fuel", "feed_water", "opening"].map(|input| whole(run, input));
    let sample = |i: usize| {
        [
            start_pa(run),
            volume_m3.iter().sum(),
            if steel { steel_j_k } else { 0.0 },
            printed("water"),
            feed_k,
            10.0,
            fuel[i],
            feed[i],
            opening[i],
        ]
    };
    (0..SAMPLES).map(sample).collect()
}

/// The pressure of each tenth sample, kg/cm².
fn foretold(run: &str, feed_k: f64, steel: bool) -> Vec<f64> {
    let told = runs::run(&samples(run, feed_k, steel)).unwrap().told;
    let tenth = told.iter().step_by(10);
    tenth.map(|one| one[0] / TECHNICAL).collect()
}

/// The guess without storage: what the heat boils off leaves at once, and the pressure is the one that drives it through the valve.
fn at_once(run: &str) -> Vec<f64> {
    let samples = samples(run, FEED_K, true);
    let mean = |column: usize| samples.iter().map(|s| s[column]).sum::<f64>() / SAMPLES as f64;
    let water = Saturation::at_pressure(start_pa(run)).unwrap();
    let feed_j_kg = Saturation::at_temperature(FEED_K).unwrap().liquid_j_kg;
    let [fuel, feed] = [mean(6), mean(7)];
    let pressure = |s: &Sample| {
        let heat = feed * (water.vapor_j_kg - feed_j_kg) * s[6] / fuel;
        let made = (heat - s[7] * (water.liquid_j_kg - feed_j_kg)) / water.latent_j_kg();
        start_pa(run) / TECHNICAL * made / feed
    };
    samples.iter().step_by(10).map(pressure).collect()
}

/// The pressure as it was read, kg/cm². None where the figures give no clear value.
fn record(run: &str) -> Vec<Option<f64>> {
    let read = rows(RECORD, run).into_iter();
    read.map(|row| (!row[1].is_empty()).then(|| row[1].parse().unwrap()))
        .collect()
}

/// The miss in 100 of the plant's movement, both about their means, and how large the forecast is beside the record.
fn compare(told: &[f64], seen: &[Option<f64>]) -> [f64; 2] {
    assert_eq!(told.len(), seen.len());
    let pairs: Vec<(f64, f64)> = told
        .iter()
        .zip(seen)
        .filter_map(|(x, y)| y.map(|y| (*x, y)))
        .collect();
    let many = pairs.len() as f64;
    let x = pairs.iter().map(|p| p.0).sum::<f64>() / many;
    let y = pairs.iter().map(|p| p.1).sum::<f64>() / many;
    let sum = |term: &dyn Fn(f64, f64) -> f64| -> f64 {
        pairs.iter().map(|p| term(p.0 - x, p.1 - y)).sum()
    };
    let own = sum(&|_, b| b * b);
    [
        100.0 * (sum(&|a, b| (a - b) * (a - b)) / own).sqrt(),
        sum(&|a, b| a * b) / own,
    ]
}

#[test]
fn a_second_calculation_finds_the_same_runs() {
    for name in RUNS {
        let run = runs::run(&samples(name, FEED_K, true)).unwrap();
        let second = rows(SECOND, name);
        assert_eq!(second.len(), SAMPLES / 10);
        let mut furthest: f64 = 0.0;
        for row in second {
            let sample = row[0].parse::<usize>().unwrap() / 10;
            for (here, there) in run.told[sample].iter().zip(&row[1..]) {
                let gap = (here / there.parse::<f64>().unwrap() - 1.0).abs();
                assert!(gap < 1e-6, "{name} at {}: {gap}", row[0]);
                furthest = furthest.max(gap);
            }
        }
        let [kg, joules] = run.amiss;
        println!(
            "\ntold {name}: {furthest:.1e} from the second calculation, balances {kg:.1e} {joules:.1e}"
        );
        assert!(kg < 1e-12 && joules < 1e-12, "{name}: {kg} {joules}");
    }
}

/// Each tenth sample tells what the whole record told: FORL follows the fire at low load, misses more than the rule allows at high load, and hardly
/// follows the feed water.
#[test]
fn the_excerpt_judges_the_forecast_as_the_whole_record_did() {
    let judged = RUNS.map(|name| compare(&foretold(name, FEED_K, true), &record(name)));
    for (name, [miss, size]) in RUNS.iter().zip(judged) {
        println!("\ntold {name}: misses {miss:.1} in 100, {size:.3} times as large");
    }
    let [fuel_low, _, valve_low, fuel_high, feed_high, valve_high] = judged;
    // Judgment 1 fails on the second of these, and judgment 4 on the feed water. Judgments 2 and 3 hold.
    assert!(fuel_low[0] <= 25.0 && (25.0..=50.0).contains(&fuel_high[0]));
    assert!(feed_high[0] > 60.0);
    assert!(valve_low[0] <= 35.0 && valve_high[0] <= 35.0);
    for (name, [miss, size]) in [("fuel-low", fuel_low), ("fuel-high", fuel_high)] {
        assert!((0.8..=1.25).contains(&size), "{name} {size}");
        let seen = record(name);
        for guess in [at_once(name), foretold(name, FEED_K, false)] {
            assert!(miss + 5.0 <= compare(&guess, &seen)[0], "{name}");
        }
        // Whoever says that the pressure stays misses all of the movement.
        assert!(miss + 5.0 <= 100.0);
    }
}

/// From all samples of the run that was given up, the miss is smallest at 240.77 °C. In each tenth sample it is larger 15 K away on either side.
#[test]
fn the_one_number_was_set_on_the_run_that_was_given_up() {
    let seen = record("feed-low");
    let miss = |feed_k: f64| compare(&foretold("feed-low", feed_k, true), &seen)[0];
    let [colder, set, warmer] = [FEED_K - 15.0, FEED_K, FEED_K + 15.0].map(miss);
    println!("\ntold feed-low: {colder:.1} {set:.1} {warmer:.1} in 100");
    assert!(set < colder && set < warmer, "{colder} {set} {warmer}");
}

#[test]
fn twice_the_boiler_takes_twice_the_time() {
    // Between two steps the time is read off a straight line. With the example's two seconds the first of these ratios came out as 1.99.
    let step_s = STEP_S / 4.0;
    let [half, one, double] = SIZES.map(|size| falls(&MAIN, size, step_s).unwrap());
    for (small, large) in [(&half, &one), (&one, &double)] {
        for share in [0.95, 0.9, 0.8, 0.7] {
            let limit = share * STEAM_PA;
            let [short, long] =
                [small, large].map(|run| seconds_until(run, limit, step_s).unwrap());
            println!("told {share} after {short:.3} and {long:.3} s");
            assert!((long / short - 2.0).abs() < 0.01, "{share}: {short} {long}");
        }
    }
}

#[test]
fn the_pressure_only_falls_and_ends_where_the_others_make_what_is_taken() {
    let feed_j_kg = Saturation::at_temperature(FEED_WATER_K)
        .unwrap()
        .liquid_j_kg;
    let evaporates = |pascal: f64| Saturation::at_pressure(pascal).unwrap().vapor_j_kg - feed_j_kg;
    let heat_w = MAIN.others_kg_s * evaporates(STEAM_PA);
    let run = falls(&MAIN, SIZES[0], STEP_S).unwrap();
    assert!(run.windows(2).all(|two| two[1] < two[0]));
    // Where it ends, the valves let through as much steam as the heat of the others makes at that pressure.
    let left = |pascal: f64| MAIN.all_kg_s() * pascal / STEAM_PA * evaporates(pascal) - heat_w;
    let last = *run.last().unwrap();
    assert!(left(last) > 0.0, "it fell below its end");
    assert!(left(last) < 0.05 * heat_w, "{last} Pa is far from its end");
}

#[test]
fn the_borrowed_boilers_hold_what_the_power_station_holds_for_each_kilogram_of_steam() {
    let full = plant("boiler/oresund", "steam_at_full_load");
    let (vessel, water_kg) = borrowed(full, 1.0).unwrap();
    assert_eq!(water_kg, plant("boiler/oresund", "water"));
    assert_eq!(vessel, Vessel::new(85.0, 300_000.0 * 650.0).unwrap());
    // The steam in it is about what the report prints for full load, 2,000 kg, though it is not asked for that.
    let pascal = plant("boiler/oresund", "pressure_at_full_load") * TECHNICAL;
    let steam_kg = vessel.filled(pascal, water_kg).unwrap().0.kg - water_kg;
    assert!((1_500.0..2_500.0).contains(&steam_kg), "{steam_kg}");
}

/// A run as `drum_runs` reads it, with twenty steps in a sample.
fn drum_samples(run: &str) -> Vec<drum_runs::Sample> {
    let printed = |quantity: &str| plant("boiler/oresund", quantity);
    let steel_j_k = |kilograms: f64| kilograms * printed("steel_heat_capacity");
    let [all, risers, drum] = ["steel", "steel_risers", "steel_drum"].map(printed);
    let [fuel, feed, opening] = ["fuel", "feed_water", "opening"].map(|input| whole(run, input));
    let sample = |i: usize| {
        [
            start_pa(run),
            printed("volume_drum"),
            printed("volume_risers"),
            printed("volume_downcomers"),
            printed("surface_drum"),
            steel_j_k(risers),
            steel_j_k(drum),
            steel_j_k(all - risers - drum),
            printed("circulation"),
            printed("steam_in_the_drum_without_cold"),
            printed("surge_through_the_surface"),
            FEED_K,
            10.0,
            20.0,
            fuel[i],
            feed[i],
            opening[i],
        ]
    };
    (0..SAMPLES).map(sample).collect()
}

#[test]
fn a_second_calculation_finds_the_same_levels() {
    for name in RUNS {
        let told = drum_runs::run(&drum_samples(name)).unwrap();
        let second = rows(LEVEL, name);
        assert_eq!(second.len(), SAMPLES / 10);
        let mut furthest = [0.0_f64; 2];
        for row in second {
            let here = told[row[0].parse::<usize>().unwrap()];
            for (k, there) in row[1..].iter().enumerate() {
                let there = there.parse::<f64>().unwrap();
                // Two levels in mm, then a pressure and two shares.
                let gap = if k < 2 {
                    (here[k] - there).abs()
                } else {
                    (here[k] / there - 1.0).abs()
                };
                let limit = if k < 2 { 0.01 } else { 5e-5 };
                assert!(gap <= limit, "{name}, sample {}, column {k}: {gap}", row[0]);
                let worst = &mut furthest[usize::from(k >= 2)];
                *worst = worst.max(gap);
            }
        }
        let [level, rest] = furthest;
        println!(
            "\ntold {name}: level {level:.1e} mm from the second calculation, rest {rest:.1e}"
        );
    }
}

#[test]
fn without_fire_the_water_sinks_at_once_though_none_is_lost() {
    let drum = borrowed_drum(MAIN.boilers_kg_s).unwrap();
    let [out, half, usual] = [0.0, 0.5, 1.0].map(|left| sinks(MAIN.boilers_kg_s, left).unwrap());
    let five_seconds = 20;
    println!(
        "\ntold after five seconds: {:.1} mm without fire, {:.1} mm with half of it",
        1e3 * out[five_seconds].level_m,
        1e3 * half[five_seconds].level_m,
    );
    assert!(out[five_seconds].level_m < half[five_seconds].level_m);
    assert!(half[five_seconds].level_m < -0.05);
    for run in [&out, &half, &usual] {
        for at in run {
            assert!(water_alone_mm(&drum, &run[0], at).abs() < 1e-6);
        }
    }
    // With all of its fire nothing moves.
    let most = usual.iter().map(|at| at.level_m.abs()).fold(0.0, f64::max);
    assert!(most < 1e-6, "{most}");
}
