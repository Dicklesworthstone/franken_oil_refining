//! Runs a boiler with a drum through a record of its fire, its feed water and its valve, and tells where the water stands (RC-33.88).
//!
//! usage: drum_runs < SETTINGS.tsv
//!
//! SETTINGS.tsv has a heading and one line for each sample, in order, eighteen cells each: the run's name; the pressure at the start (Pa); the drum,
//! the risers and the downcomers (m³); the surface (m²); the heat of the steel (J/K) in the risers, in the drum and elsewhere; what the water
//! that goes round gives for each kilogram that the risers are lighter (kg/s²); the pool's steam at rest (m³)
//! and the part of a surge that stays; the feed water's temperature (K); the seconds of a sample; how many steps it takes;
//! fuel, feed water (kg/s) and the valve's opening. Fuel and opening may have any unit: only their size beside their mean counts.
//! The boiler stood still at the means of its run, with the water in the middle of the drum.
//!
//! Told of each sample: the mean level and what the weight of the water alone would make of it, both in mm above the start, the pressure at the end
//! (Pa), and the steam's share of the tubes and of the drum's pool.
//!
//! numbers: none (all come from the settings)
use forl_flowsheet::network::boiling::{Boiling, Flows};
use forl_flowsheet::network::drum::{Drum, Pool, Sizes, Standing};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::water::Saturation;
use std::error::Error;
use std::io::Read;

pub type Sample = [f64; 17];

fn mean(samples: &[Sample], column: usize) -> f64 {
    samples.iter().map(|s| s[column]).sum::<f64>() / samples.len() as f64
}

pub fn run(samples: &[Sample]) -> Result<Vec<[f64; 5]>, GasError> {
    let [
        start_pa,
        drum_m3,
        risers_m3,
        downcomers_m3,
        surface_m2,
        riser_steel_j_k,
        drum_steel_j_k,
        other_steel_j_k,
        round_kg_s2,
        rest_m3,
        surge,
        feed_k,
        seconds,
        parts,
        ..,
    ] = samples[0];
    let [fuel, feed, opening] = [14, 15, 16].map(|column| mean(samples, column));
    let sizes = Sizes {
        drum_m3,
        risers_m3,
        downcomers_m3,
        surface_m2,
        riser_steel_j_k,
        drum_steel_j_k,
        other_steel_j_k,
        round_kg_s2,
    };
    let pool = Pool { rest_m3, surge };
    let drum = Drum::new(sizes, pool)?;
    let feed_j_kg = Saturation::at_temperature(feed_k)?.liquid_j_kg;
    let (mut now, heat_w) = drum.at_rest(start_pa, feed, feed_j_kg)?;
    let first_kg = now.held.kg;
    let mut told = Vec::with_capacity(samples.len());
    for &[.., burnt, fed, open] in samples {
        let flows = |b: &Boiling| Flows {
            heat_w: heat_w * burnt / fuel,
            feed_kg_s: fed,
            feed_j_kg,
            steam_kg_s: open / opening * feed * b.water.pressure_pa / start_pa,
        };
        // A sample's level is the mean over its ten seconds: half of each step's start and half of its end.
        let (mut level, mut water) = (0.0, 0.0);
        let mut add = |at: &Standing| {
            level += 1e3 * at.level_m / parts / 2.0;
            let more_m3 = (at.held.kg - first_kg) / at.now.water.liquid_kg_m3;
            water += 1e3 * more_m3 / surface_m2 / parts / 2.0;
        };
        for _ in 0..parts as usize {
            add(&now);
            now = drum.after(&now, seconds / parts, flows)?;
            add(&now);
        }
        let at = &now.now.water;
        let bubbles = now.inside.steam_kg / at.vapor_kg_m3;
        let pool = drum_m3 / 2.0 + now.level_m * surface_m2;
        told.push([
            level,
            water,
            at.pressure_pa,
            now.inside.tubes,
            bubbles / pool,
        ]);
    }
    Ok(told)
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
        let sample =
            Sample::try_from(numbers).map_err(|_| format!("not eighteen cells: {line}"))?;
        match runs.last_mut() {
            Some((last, samples)) if *last == name => samples.push(sample),
            _ => runs.push((name, vec![sample])),
        }
    }
    println!("run\tsample\tlevel_mm\twater_alone_mm\tpressure_pa\ttubes\tpool");
    for (name, samples) in &runs {
        for (i, [level, water, pascal, tubes, pool]) in run(samples)?.iter().enumerate() {
            println!("{name}\t{i}\t{level}\t{water}\t{pascal}\t{tubes}\t{pool}");
        }
    }
    Ok(())
}
