//! An exchanger that clogs, day by day, for the page's scene.
//!
//! `cargo run --release --locked --manifest-path web/engine/Cargo.toml --bin exchanger_state > FILE` writes a state file like those
//! of FORL's own examples, and `bun run state FILE` cuts `web/data/exchanger.json` from it.
//!
//! Residue in the shell warms crude in the tubes, and a crust grows where the crude touches the hot metal. The exchangers are
//! E05 and E02 of the refinery that Diaz-Bejarano and others described in 2017. The laws are `fouling::preheat` of
//! `forl-unitops`, and the figures are read as `forl-unitops/tests/slow_state.rs` reads them.
//!
//! - One constant, how fast the crust grows, was set on the first period, and so was the area. The other two periods are judged:
//!   the same exchanger after a cleaning, and its neighbor.
//! - `EXCHANGER/<period>@<day>` is FORL's day. Flows and inlets are the plant's means, which hold for 25 days each.
//! - `clean_*` is the same day with the crust taken away: what the plant could have had.
//! - `crust` is a resistance on the outside of the tubes. How thick it is, nobody measured.
//! - A row with the level `printed` is the plant's own. Its crust is what the paper's authors worked out from the thermometers.

use forl_types::SimDurationNs;
use forl_unitops::fouling::preheat::{OilFlow, PreheatExchanger};
use forl_unitops::fouling::{FoulingCard, FoulingForm};
use std::error::Error;
use std::io::Write;

const FIGURES: &str = include_str!("../../../../tests/fixtures/plant/figures.tsv");
const INLETS: &str = include_str!("../../../../tests/fixtures/plant/preheat_fouling.tsv");
const CRUSTS: &str = include_str!("../../../../tests/fixtures/plant/preheat_resistance.tsv");
const FITTED: &str = include_str!("../../../../tests/fixtures/plant/slow_reference.tsv");
const PLANT: &str = "preheat/e02ab-e05ab";
const PERIODS: [&str; 3] = ["E05-P1", "E05-P3", "E02-P2"];
const DAY_NS: i64 = 86_400_000_000_000;
/// Water at 60 °F [kg/m3], to which an oil's gravity refers.
const WATER: f64 = 999.016;
const ZERO_C: f64 = 273.15;

type Table = Vec<Vec<&'static str>>;
fn table(text: &'static str) -> Table {
    text.lines()
        .skip(1)
        .map(|line| line.split('\t').collect())
        .collect()
}
/// The number in column `value` of the row that begins with `key`.
fn find(rows: &Table, key: &[&str], value: usize) -> Result<f64, String> {
    rows.iter()
        .find(|row| row.len() > value && row[..key.len()] == *key)
        .and_then(|row| row[value].parse().ok())
        .ok_or_else(|| format!("no {}", key.join(" ")))
}

/// What the plant's meters say of 25 days, from day `from` on [K, kg/s].
struct Window {
    from: f64,
    residue: OilFlow,
    crude: OilFlow,
    residue_out: f64,
    crude_out: f64,
}

fn windows(period: &str, gravities: [f64; 2]) -> Result<Vec<Window>, Box<dyn Error>> {
    let mut all = Vec::new();
    for row in table(INLETS).iter().filter(|row| row[0] == period) {
        let v = row[1..]
            .iter()
            .map(|x| x.parse::<f64>())
            .collect::<Result<Vec<_>, _>>()?;
        let [first, day, hot, warmed, cold, heated, residue, crude] = v[..] else {
            return Err("a row of the plant's inlets has other columns".into());
        };
        let flow = |celsius: f64, m3_h: f64, gravity: f64| OilFlow {
            kelvin: celsius + ZERO_C,
            kg_s: m3_h * WATER * gravity / 3_600.0,
            gravity,
        };
        all.push(Window {
            from: day - first,
            residue: flow(hot, residue, gravities[0]),
            crude: flow(cold, crude, gravities[1]),
            residue_out: warmed + ZERO_C,
            crude_out: heated + ZERO_C,
        });
    }
    Ok(all)
}

fn main() -> Result<(), Box<dyn Error>> {
    let (figures, fitted) = (table(FIGURES), table(FITTED));
    let at = |quantity: &str| find(&figures, &[PLANT, quantity], 2);
    let set = |quantity: &str| find(&fitted, &["preheat", "set", quantity], 3);
    let gravity = |quantity: &str| Ok::<_, String>(141.5 / (131.5 + at(quantity)?));
    let gravities = [gravity("residue_gravity")?, gravity("crude_gravity")?];
    let exchanger = PreheatExchanger {
        area_m2: set("area_m2")?,
        clean_w_m2_k: at("clean_coefficient")?,
        tubes_per_pass: at("tubes")? / at("tube_passes")?,
        inner_m: at("tube_inner")? * 1e-3,
        outer_m: at("tube_outer")? * 1e-3,
        density_kg_m3: set("density_kg_m3")?,
        // Of the hot crude. The paper doesn't print it, and `slow_state.rs` assumes the same.
        viscosity_m2_s: 0.7e-6,
    };
    let form = FoulingForm::Panchal1999 {
        re_exp: -0.66,
        pr_exp: -0.33,
    };
    let law = FoulingCard::new(form, set("alpha")?, 48_000.0, 4.03e-11, 0.0, 0.0)
        .and_then(|card| card.within([465.0, 530.0]))
        .map_err(|e| format!("{e:?}"))?;

    let mut out = std::io::stdout().lock();
    writeln!(out, "# format\tforl.plant-state\t1")?;
    writeln!(out, "# start\t2026-01-01T00:00:00Z")?;
    writeln!(out, "# step_s\t86400")?;
    writeln!(out, "# place\t@\tdays since the exchanger was cleaned")?;
    writeln!(out, "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource")?;
    for (quantity, value, unit, level, source) in [
        ("shells", at("shells")?, "count", "printed", "shells"),
        (
            "passes",
            at("tube_passes")?,
            "count",
            "printed",
            "tube_passes",
        ),
        ("tubes", at("tubes")?, "count", "printed", "tubes"),
        (
            "inside_diameter",
            exchanger.inner_m,
            "m",
            "printed",
            "tube_inner",
        ),
        (
            "outside_diameter",
            exchanger.outer_m,
            "m",
            "printed",
            "tube_outer",
        ),
    ] {
        writeln!(
            out,
            "0\tEXCHANGER\t{quantity}\t{value}\t{unit}\t{level}\tfigure:{PLANT}/{source}"
        )?;
    }
    writeln!(
        out,
        "0\tEXCHANGER\tarea\t{}\tm2\t2\tfitted:slow_reference.tsv, on period E05-P1",
        exchanger.area_m2
    )?;
    for period in PERIODS {
        let plant = windows(period, gravities)?;
        let crusts = table(CRUSTS)
            .iter()
            .filter(|row| row[0] == period)
            .map(|row| Ok((row[1].parse::<i64>()?, row[2].parse::<f64>()? * 1e-3)))
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
        let object = format!("EXCHANGER/{period}");
        for w in &plant {
            // The first window of a period may begin before its first day.
            let day = w.from.max(0.0);
            for (quantity, value, unit) in [
                ("residue_in", w.residue.kelvin, "K"),
                ("residue_out", w.residue_out, "K"),
                ("crude_in", w.crude.kelvin, "K"),
                ("crude_out", w.crude_out, "K"),
                ("residue_flow", w.residue.kg_s, "kg/s"),
                ("crude_flow", w.crude.kg_s, "kg/s"),
            ] {
                writeln!(
                    out,
                    "0\t{object}/meters@{day}\t{quantity}\t{value:.6}\t{unit}\tprinted\ttable:preheat_fouling.tsv"
                )?;
            }
        }
        for (day, crust) in &crusts {
            writeln!(
                out,
                "0\t{object}/meters@{day}\tcrust\t{crust:.6}\tm2 K/W\tprinted\ttable:preheat_resistance.tsv"
            )?;
        }
        let (Some(first), Some(last)) = (crusts.first(), crusts.last()) else {
            return Err(format!("{period} has no crust").into());
        };
        let mut state = law.state(first.1).map_err(|e| format!("{e:?}"))?;
        for day in 0..=last.0 {
            // On its last day a period still has the inlets of the window before.
            let w = plant
                .iter()
                .rfind(|w| w.from <= day.min(last.0 - 1) as f64)
                .ok_or("no inlets")?;
            let crust = state.resistance_m2_k_per_w();
            let solve = |r: f64| {
                exchanger
                    .exchange(w.residue, w.crude, r)
                    .map_err(|e| format!("{period} day {day}: {e:?}"))
            };
            let (now, clean) = (solve(crust)?, solve(0.0)?);
            for (quantity, value, unit) in [
                ("crust", crust, "m2 K/W"),
                ("heat", now.duty_w, "W"),
                ("crude_out", now.crude_out_k, "K"),
                ("residue_out", now.residue_out_k, "K"),
                ("crude_speed", now.velocity_m_s, "m/s"),
                ("film", now.conditions.wall_temperature_k, "K"),
                ("clean_heat", clean.duty_w, "W"),
                ("clean_crude_out", clean.crude_out_k, "K"),
            ] {
                writeln!(
                    out,
                    "0\t{object}@{day}\t{quantity}\t{value:.9}\t{unit}\t2\tmodel:forl_unitops::fouling::preheat"
                )?;
            }
            law.advance(&mut state, &now.conditions, SimDurationNs(DAY_NS))
                .map_err(|e| format!("{period} day {day}: {e:?}"))?;
        }
    }
    Ok(())
}
