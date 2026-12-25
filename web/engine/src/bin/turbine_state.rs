//! The steam between the stages of the refinery's turbine, for the page's scene.
//!
//! `cargo run --release --locked --manifest-path web/engine/Cargo.toml --bin turbine_state -- DAY > FILE` reads the refinery's day
//! as `cargo run --release --locked -p forl-flowsheet --example crude_state` writes it, and `bun run state FILE` cuts
//! `web/data/turbine.json` from what comes out.
//!
//! FORL knows three parts: from the high main to the middle one, on to the low one, on to the condenser. It knows what goes in
//! and comes out of each, and not what stands inside. Here each part gets its stages.
//!
//! - A stage gives work by how fast its blades run, so the work of a part is shared out by the square of its stages' diameters. Long
//!   blades run slowly at their foot and carry less there, so the wheels before the condenser get less than their square.
//! - Every stage of a part wastes the same share of what its steam could give. That share is found so that the last one ends at
//!   the pressure behind the part. It is smaller than the part's own, for heat that one stage wastes is there for the next.
//! - The volume is what the enthalpy gains with the pressure while the entropy stays: dh = v dp.
//! - The diameters, the loads, their number and the speed are chosen for this scene. No source of FORL's prints a turbine's inside.
//! - The day's own rows of the turbine and its mains are copied behind the stages.

use forl_flowsheet::steam_turbine::{BEHIND_PA, End, Part, Size};
use forl_unitops::network::water::Steam;
use std::error::Error;
use std::io::Write;

/// Turns a second: one for each of the grid's.
const SPEED: f64 = 50.0;
/// The middle of each stage's blades [m from side to side], and how hard it is loaded next to the others of its part: its work
/// over the square of its blades' speed.
const WHEELS: [&[(f64, f64)]; 3] = [
    &[
        (0.90, 1.0),
        (0.90, 1.0),
        (0.91, 1.0),
        (0.92, 1.0),
        (0.93, 1.0),
        (0.94, 1.0),
    ],
    &[
        (0.95, 1.0),
        (0.95, 1.0),
        (0.96, 1.0),
        (0.97, 1.0),
        (0.98, 1.0),
        (0.99, 1.0),
    ],
    &[
        (1.06, 1.5),
        (1.12, 1.5),
        (1.19, 1.46),
        (1.27, 1.42),
        (1.37, 1.35),
        (1.50, 1.19),
        (1.68, 1.0),
    ],
];

/// The number of the day's first hour in the row of this place and quantity.
fn first(day: &str, place: &str, quantity: &str) -> Result<f64, String> {
    day.lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|f| f.len() > 4 && f[0] == "0" && f[1] == place && f[2] == quantity)
        .and_then(|f| f[3].parse().ok())
        .ok_or_else(|| format!("the day has no {quantity} of {place}"))
}

/// Halves a range until nothing lies between its ends: where `above` turns from false to true.
fn turning(
    mut low: f64,
    mut high: f64,
    above: impl Fn(f64) -> Result<bool, Box<dyn Error>>,
) -> Result<f64, Box<dyn Error>> {
    for _ in 0..200 {
        let middle = 0.5 * (low + high);
        if middle <= low || middle >= high {
            break;
        }
        if above(middle)? {
            high = middle;
        } else {
            low = middle;
        }
    }
    Ok(0.5 * (low + high))
}

/// The steam behind each stage, if every one keeps this share of what its steam could give. `None` where the work asks for more than
/// a fall to `last` pascal gives.
fn chain(
    from: &Steam,
    works: &[f64],
    kept: f64,
    last: f64,
) -> Result<Option<Vec<Steam>>, Box<dyn Error>> {
    let mut all = Vec::new();
    let mut now = *from;
    for work in works {
        let ideal = work / kept;
        if now.j_kg - now.falls_to(last)?.j_kg < ideal {
            return Ok(None);
        }
        let pascal = turning(last, now.pascal, |p| {
            Ok(now.j_kg - now.falls_to(p)?.j_kg < ideal)
        })?;
        now = Steam::with_heat(now.j_kg - work, pascal)?;
        all.push(now);
    }
    Ok(Some(all))
}

/// Cubic meters of a kilogram.
fn volume(steam: &Steam) -> Result<f64, Box<dyn Error>> {
    let by = 1e-4 * steam.pascal;
    let high = Steam::with_entropy(steam.j_kg_k, steam.pascal + by)?;
    let low = Steam::with_entropy(steam.j_kg_k, steam.pascal - by)?;
    Ok((high.j_kg - low.j_kg) / (2.0 * by))
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).ok_or("usage: turbine_state DAY")?;
    let day = std::fs::read_to_string(path)?;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    writeln!(out, "# format\tforl.plant-state\t1")?;
    writeln!(out, "# start\t2026-01-01T00:00:00Z")?;
    writeln!(out, "# step_s\t3600")?;
    writeln!(out, "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource")?;
    let mut row = |place: &str, quantity: &str, value: f64, unit: &str, level: &str, from: &str| {
        writeln!(
            out,
            "0\t{place}\t{quantity}\t{value}\t{unit}\t{level}\t{from}"
        )
    };
    const CHOSEN: &str = "chosen:web/engine/src/bin/turbine_state.rs";
    const FORL: &str = "model:forl_flowsheet::steam_turbine";
    const SPLIT: &str = "derived:web/engine/src/bin/turbine_state.rs";
    row("BLADES", "speed", SPEED, "1/s", "chosen", CHOSEN)?;

    let mut steam = Steam::at(
        first(&day, "STEAM", "temperature")?,
        first(&day, "STEAM", "pressure")?,
    )?;
    let mut number = 0;
    for (i, wheels) in WHEELS.iter().enumerate() {
        let kg_s = first(&day, &format!("TURBINE/part.{}", i + 1), "greatest_steam")?;
        let part = Part {
            pascal: BEHIND_PA[i],
            end: if i == 2 { End::Condenser } else { End::Main },
            size: Size::Flow(kg_s),
        };
        let fall = part.turns(&steam, kg_s)?;
        let work = fall.watt / kg_s;
        let shares: Vec<f64> = wheels
            .iter()
            .map(|(wide, load)| load * wide * wide)
            .collect();
        let whole: f64 = shares.iter().sum();
        let works: Vec<f64> = shares.iter().map(|share| work * share / whole).collect();
        // The more each stage keeps, the less far it has to fall. All of them together have to end at the pressure behind.
        let kept = turning(0.5, 1.0, |kept| {
            Ok(chain(&steam, &works, kept, part.pascal)?.is_some())
        })?;
        let behind = chain(&steam, &works, kept.next_up() + 1e-12, part.pascal)?
            .ok_or("the stages of a part don't reach the pressure behind it")?;

        let place = format!("BLADES/part.{}", i + 1);
        row(&place, "steam", kg_s, "kg/s", "1", FORL)?;
        row(&place, "power", fall.watt, "W", "1", FORL)?;
        row(&place, "kept", fall.watt / fall.ideal_w, "1", "1", FORL)?;
        row(&place, "kept_by_a_stage", kept, "1", "0", SPLIT)?;
        let mut before = steam;
        for (((wide, _), work), behind) in wheels.iter().zip(&works).zip(&behind) {
            number += 1;
            let place = format!("BLADES/stage.{number}");
            row(&place, "part", (i + 1) as f64, "1", "chosen", CHOSEN)?;
            row(&place, "diameter", *wide, "m", "chosen", CHOSEN)?;
            row(&place, "work", *work, "J/kg", "0", SPLIT)?;
            for (name, steam) in [("before", &before), ("behind", behind)] {
                let place = format!("{place}/{name}");
                row(&place, "pressure", steam.pascal, "Pa", "0", SPLIT)?;
                row(&place, "temperature", steam.kelvin, "K", "0", SPLIT)?;
                row(&place, "dryness", steam.dry, "kg/kg", "0", SPLIT)?;
                row(&place, "volume", volume(steam)?, "m3/kg", "0", SPLIT)?;
            }
            before = *behind;
        }
        let miss = (before.pascal / part.pascal - 1.0).abs();
        if miss > 1e-6 || (before.j_kg / fall.behind.j_kg - 1.0).abs() > 1e-9 {
            return Err(format!("part {} ends {miss} beside its pressure", i + 1).into());
        }
        steam = fall.behind;
    }
    for line in day.lines() {
        let place = line.split('\t').nth(1).unwrap_or_default();
        if !line.starts_with('#')
            && (place.starts_with("TURBINE")
                || ["STEAM", "STEAM/middle", "STEAM/low"].contains(&place))
        {
            writeln!(out, "{line}")?;
        }
    }
    out.flush()?;
    Ok(())
}
