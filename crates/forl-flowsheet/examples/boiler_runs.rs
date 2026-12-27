//! Runs a boiler through a record of its fire, its feed water and its valve, and tells the pressure and the steam of each sample (RC-33.86).
//!
//! usage: boiler_runs < SETTINGS.tsv
//!
//! SETTINGS.tsv has a heading and one line for each sample, in order, ten cells each: the run's name, the pressure at the start (Pa), the volume
//! (m³), the steel's heat (J/K), the water at the start (kg), the feed water's temperature (K), the seconds of a sample, fuel, feed water (kg/s),
//! and the valve's opening. Fuel and opening may have any unit: only their size beside their mean counts.
//! The boiler stood still at the means of its run.
//!
//! A line `# RUN amiss KG JOULE` says by what share of the first ones the weight and the heat at the end miss what was there and what came and went.
//!
//! numbers: none (all come from the settings)
use forl_flowsheet::network::boiling::{Boiling, Flows, Vessel};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::water::Saturation;
use std::error::Error;
use std::io::Read;

/// Steps in each sample.
const PARTS: usize = 2;

pub type Sample = [f64; 9];

/// What a boiler does through one run.
pub struct Run {
    /// Of each sample the pressure in its middle (Pa), the steam then (kg/s), and the water at its end (m³).
    pub told: Vec<[f64; 3]>,
    /// By what share of the first ones the weight and the heat in the last state miss what was there and what came and went.
    pub amiss: [f64; 2],
}

fn mean(samples: &[Sample], column: usize) -> f64 {
    samples.iter().map(|s| s[column]).sum::<f64>() / samples.len() as f64
}

/// Kilograms and joules in a state, straight from its densities and heats. Zero of the steel's heat is that of the water's.
fn inside(state: &Boiling, volume_m3: f64, steel_j_k: f64) -> [f64; 2] {
    let w = &state.water;
    let liquid = w.liquid_kg_m3 * state.water_m3;
    let vapor = w.vapor_kg_m3 * (volume_m3 - state.water_m3);
    let steel_j = steel_j_k * (w.temperature_k - 273.16);
    let joules =
        liquid * w.liquid_j_kg + vapor * w.vapor_j_kg - w.pressure_pa * volume_m3 + steel_j;
    [liquid + vapor, joules]
}

pub fn run(samples: &[Sample]) -> Result<Run, GasError> {
    let [
        start_pa,
        volume_m3,
        steel_j_k,
        water_kg,
        feed_k,
        seconds,
        ..,
    ] = samples[0];
    let [fuel, feed, opening] = [6, 7, 8].map(|column| mean(samples, column));
    let vessel = Vessel::new(volume_m3, steel_j_k)?;
    let feed_j_kg = Saturation::at_temperature(feed_k)?.liquid_j_kg;
    let (mut held, mut now) = vessel.filled(start_pa, water_kg)?;
    let heat_w = feed * (now.water.vapor_j_kg - feed_j_kg);
    let first = inside(&now, volume_m3, steel_j_k);
    let mut tally = first;
    let mut told = Vec::with_capacity(samples.len());
    for &[.., burnt, fed, open] in samples {
        let through = |pascal: f64| open / opening * feed * pascal / start_pa;
        let flows = |b: &Boiling| Flows {
            heat_w: heat_w * burnt / fuel,
            feed_kg_s: fed,
            feed_j_kg,
            steam_kg_s: through(b.water.pressure_pa),
        };
        let step = seconds / PARTS as f64;
        let mut pascal = 0.0;
        for _ in 0..PARTS {
            let moved = vessel.after(held, &now, step, flows)?;
            let at = &moved.middle.water;
            let steam = through(at.pressure_pa);
            pascal += at.pressure_pa / PARTS as f64;
            tally[0] += step * (fed - steam);
            tally[1] += step * (heat_w * burnt / fuel + fed * feed_j_kg - steam * at.vapor_j_kg);
            (held, now) = (moved.held, moved.end);
        }
        told.push([pascal, through(pascal), now.water_m3]);
    }
    let last = inside(&now, volume_m3, steel_j_k);
    let amiss = [0, 1].map(|i: usize| (last[i] - tally[i]).abs() / first[i].abs());
    Ok(Run { told, amiss })
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    let mut runs: Vec<(&str, Vec<Sample>)> = Vec::new();
    for line in text.lines().skip(1) {
        let (name, cells) = line.split_once('\t').ok_or("a line without cells")?;
        let numbers = cells
            .split('\t')
            .map(str::parse)
            .collect::<Result<Vec<f64>, _>>()?;
        let sample = Sample::try_from(numbers).map_err(|_| format!("not ten cells: {line}"))?;
        match runs.last_mut() {
            Some((last, samples)) if *last == name => samples.push(sample),
            _ => runs.push((name, vec![sample])),
        }
    }
    println!("run\tsample\tpressure_pa\tsteam_kg_s\twater_m3");
    for (name, samples) in &runs {
        let run = run(samples)?;
        let [kg, joules] = run.amiss;
        println!("# {name}\tamiss\t{kg:e}\t{joules:e}");
        for (i, [pascal, steam, water]) in run.told.iter().enumerate() {
            println!("{name}\t{i}\t{pascal}\t{steam}\t{water}");
        }
    }
    Ok(())
}
