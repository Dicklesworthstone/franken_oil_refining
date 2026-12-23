//! The year 2005 of a whole refinery, every line and box of it, in one file that a 3D scene can draw (RC-33.29).
//!
//! Taranto's refinery drew its units, the lines between them and the year's kilotons for its environmental permit. `whole_site/network.rs`
//! closes that drawing into a network. This example prints it, with what each unit used and with the chimneys where they stand.
//!
//! The format is that of the example `plant_state`, which explains the rows and the header. There is one step, and it lasts a year. These keys
//! are new, and the first of them says that the file is a whole site:
//!
//! ```text
//! # site      refinery/taranto-2005          the refinery and the year, as in figures.tsv
//! # recycle   on_top                         how the drawing's contradiction about the cracker's recycle is read
//! # known     crude  printed                 what stands behind the flow of a line, see below
//! # chimney   e1     crude_units  reformer   the units whose burners send their gas to a chimney
//! ```
//!
//! - **`known` is one of four.** `printed`: the drawing prints the flow. `follows`: the other numbers leave at most 0.5 kt open. `range`: they
//!   leave more. `unexplained`: the drawing gives a box more or less than it takes, and this is the difference.
//! - **An end of a line** is a box of the drawing, or a unit's `burners`, or `-` for a seller or a buyer, or `?` for an unexplained line.
//! - **`mass_flow` balances** in every box. Where it is not printed, it is one flow among many that fit. Look at `mass_flow_least` and
//!   `mass_flow_most`, and do not show it as a measurement.
//! - **`mass_flow_printed`** is the drawing's own number. `mass_flow` keeps to it within its rounding.
//! - **Nothing says what the streams consist of.** The drawing does not, so there are no elements here and no energy balance.
//! - **What a unit uses:** `electricity`, `steam` (negative: it gives more than it takes), `sea_water`, `process_water` and `instrument_air`. Air
//!   and flue gas count cubic meters at 0 °C and one atmosphere. The drawing calls the air Nm3. Only thousands of them make sense.
//! - **A chimney** has the Gauss-Boaga coordinates, the height and the outlet's area that the refinery printed. Its dry gas is that of 2005 at 3%
//!   oxygen. The water in it and the speed at the outlet follow from the fuels of the units, as in RC-33.28. `e5` and `e6` are flares, and `s1`
//!   to `s9` are small vents: no source gives their flows.
//! - **Everything is a mean over the year.** Nothing within the year is known.
//!
//! `--ranges` prints the misfits and ranges alone, in the form of tests/fixtures/plant/whole_site_reference.tsv.
//!
//! numbers: published (tests/fixtures/plant/taranto_2005_lines.tsv and figures.tsv)

#[allow(dead_code)]
#[path = "../../forl-unitops/tests/fires/mod.rs"]
pub mod fires;
#[path = "whole_site/network.rs"]
pub mod network;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
pub mod plant;

use fires::{CHIMNEYS, FEEDS, FUELS, LOST, ZERO, burned_in, off_gases, tosco};
use forl_unitops::heater::flue::FlueGas;
use network::{Closed, FOLLOWS, PER_KT, PLAN, Recycle, Site, YEAR};
use std::fmt::Write;

pub const STEP_S: f64 = 365.0 * 86_400.0;
pub const COLUMNS: &str = "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource";
/// The three small chimneys and the unit on each. Every one of them burns gas alone.
pub const SMALL: [(&str, &[&str]); 3] = [
    ("e4", &["hot_oil"]),
    ("e7", &["isomerization"]),
    ("e8", &["rhu"]),
];
/// Flares and vents.
const OTHERS: [&str; 10] = ["e5", "e6", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "s9"];
pub const USERS: [&str; 18] = [
    "crude_units",
    "naphtha_hydrotreater",
    "reformer",
    "isomerization",
    "lpg",
    "hds_1",
    "hds_2",
    "rhu",
    "cracker",
    "hydrogen_from_naphtha",
    "hydrogen_from_gas",
    "claus_2000",
    "claus_2100",
    "claus_2700",
    "est",
    "utilities_management",
    "storage",
    "effluents",
];
/// What a unit uses, its unit in the file, and the size of the unit that the drawing prints.
pub const USES: [(&str, &str, f64); 5] = [
    ("electricity", "W", 3.6e9),
    ("steam_used", "kg/s", 1e6),
    ("sea_water", "kg/s", 1e6),
    ("process_water", "kg/s", 1e6),
    ("instrument_air", "m3/s", 1e3),
];

/// What stands behind the flow of a line.
pub fn known(site: &Site, closed: &Closed, line: usize) -> &'static str {
    let (least, most) = closed.ranges[line];
    match &site.lines[line] {
        l if l.misfit => "unexplained",
        l if l.printed.is_some() => "printed",
        _ if most - least <= FOLLOWS => "follows",
        _ => "range",
    }
}

/// A chimney's dry gas in normal cubic meters a second, as printed, and its wet gas by the fuels of its units.
pub fn flue_gas(name: &str, units: &[&str]) -> (f64, f64) {
    let dry = plant::plant(YEAR, &format!("flue_gas_{name}")) / 3.6;
    let [oil, gas] = tosco(&[1, 2]);
    let fuels = [oil, gas, off_gases(FEEDS[0].1, LOST, false)];
    let sum = |of: fn(&FlueGas) -> f64| -> f64 {
        let each = FUELS.iter().zip(&fuels);
        each.map(|(fuel, kg)| burned_in(units, fuel) * of(&kg.flue()))
            .sum()
    };
    (dry, dry * (1.0 + sum(|g| g.water) / sum(FlueGas::dry)))
}

/// Meters a second at the outlet of a chimney.
pub fn outlet_speed(name: &str, wet: f64) -> f64 {
    let case = format!("refinery/taranto-chimney-{name}");
    let warm = (plant::plant(&case, "temperature") + ZERO) / ZERO;
    wet * warm / plant::plant(&case, "outlet_area")
}

/// Kilograms a second of half tonnes a year.
fn rate(half_tonnes: f64) -> f64 {
    half_tonnes / PER_KT as f64 * 1e6 / STEP_S
}

pub fn state() -> String {
    let site = Site::new(YEAR, Recycle::OnTop);
    let closed = site.close();
    let drawn: Vec<_> = (0..site.lines.len())
        .filter(|&i| !site.lines[i].misfit || closed.ranges[i].1 > 0)
        .collect();
    let mut text = format!(
        "# format\tforl.plant-state\t1\n# start\t2005-01-01T00:00:00Z\n# step_s\t{STEP_S}\n# hour\t0\tcrude\t1.000\n# site\t{YEAR}\n\
         # recycle\t{}\n",
        Recycle::OnTop.name()
    );
    for &i in &drawn {
        let [from, to] = &site.lines[i].ends;
        writeln!(text, "# connect\t{}\t{from}\t{to}", site.lines[i].name).unwrap();
    }
    for &i in &drawn {
        let what = known(&site, &closed, i);
        writeln!(text, "# known\t{}\t{what}", site.lines[i].name).unwrap();
    }
    let chimneys = || CHIMNEYS.into_iter().chain(SMALL);
    for (name, units) in chimneys() {
        writeln!(text, "# chimney\t{name}\t{}", units.join("\t")).unwrap();
    }
    writeln!(text, "{COLUMNS}").unwrap();

    let mut row = |object: &str, quantity: &str, value: f64, unit: &str, origin: &str| {
        let level = if origin.starts_with("figure:") {
            "printed"
        } else {
            "1"
        };
        writeln!(
            text,
            "0\t{object}\t{quantity}\t{value}\t{unit}\t{level}\t{origin}"
        )
        .unwrap();
    };
    for &i in &drawn {
        let line = &site.lines[i];
        let (least, most) = closed.ranges[i];
        let flows = [
            ("mass_flow", closed.sum[i] as f64 / closed.found as f64),
            ("mass_flow_least", least as f64),
            ("mass_flow_most", most as f64),
        ];
        for (quantity, flow) in flows {
            row(
                &line.name,
                quantity,
                rate(flow),
                "kg/s",
                "model:whole_site::network",
            );
        }
        if let Some((figure, value, _)) = &line.printed {
            let from = format!("figure:{figure}");
            row(
                &line.name,
                "mass_flow_printed",
                rate(*value as f64),
                "kg/s",
                &from,
            );
        }
    }
    for user in USERS {
        for (quantity, unit, size) in USES {
            let value = plant::plant(YEAR, &format!("{user}_{quantity}")) * size / STEP_S;
            row(
                user,
                quantity,
                value,
                unit,
                &format!("figure:{YEAR}/{user}_{quantity}"),
            );
        }
    }
    let names = chimneys().map(|(name, _)| name).chain(OTHERS);
    for name in names {
        let case = format!("refinery/taranto-chimney-{name}");
        for f in plant::figures().iter().filter(|f| f.case == case) {
            let (value, unit) = if f.unit == "°C" {
                (f.value() + ZERO, "K")
            } else {
                (f.value(), f.unit)
            };
            let from = format!("figure:{case}/{}", f.quantity);
            row(&format!("chimney.{name}"), f.quantity, value, unit, &from);
        }
    }
    for (name, units) in chimneys() {
        let (object, (dry, wet)) = (format!("chimney.{name}"), flue_gas(name, units));
        let from = format!("figure:{YEAR}/flue_gas_{name}");
        row(&object, "flue_gas_dry", dry, "m3/s", &from);
        row(
            &object,
            "flue_gas_wet",
            wet,
            "m3/s",
            "model:forl_unitops::heater::flue",
        );
        row(
            &object,
            "outlet_speed",
            outlet_speed(name, wet),
            "m/s",
            "model:forl_unitops::heater::flue",
        );
    }
    text
}

/// Kilotons, exactly.
fn kt(half_tonnes: i64) -> String {
    format!("{}.{:04}", half_tonnes / PER_KT, half_tonnes % PER_KT * 5)
}

/// Every misfit and range of both drawings, and each printed line of 2005 as the others foretell it.
pub fn ranges() -> String {
    let mut text = String::from("case\trecycle\tline\tleast\tmost\n");
    let mut row = |case: &str, recycle: Recycle, line: &str, (least, most): (i64, i64)| {
        writeln!(
            text,
            "{case}\t{}\t{line}\t{}\t{}",
            recycle.name(),
            kt(least),
            kt(most)
        )
        .unwrap();
    };
    let sites =
        [YEAR, PLAN].map(|case| [Recycle::OnTop, Recycle::Inside].map(|r| (Site::new(case, r), r)));
    let closed = sites
        .each_ref()
        .map(|both| both.each_ref().map(|(site, _)| site.close()));
    let short = ["2005", "plan"];
    for (i, both) in sites.iter().enumerate() {
        for (j, (_, recycle)) in both.iter().enumerate() {
            let misfit = closed[i][j].misfit;
            row(short[i], *recycle, "least_misfit", (misfit, misfit));
        }
    }
    for (i, j) in [(0, 0), (0, 1), (1, 0)] {
        let (site, recycle) = &sites[i][j];
        for (line, range) in site.lines.iter().zip(&closed[i][j].ranges) {
            if !line.misfit || range.1 > 0 {
                row(short[i], *recycle, &line.name, *range);
            }
        }
    }
    let site = &sites[0][0].0;
    for (i, line) in site.lines.iter().enumerate() {
        if line.printed.is_some() {
            row("without", Recycle::OnTop, &line.name, site.foretold(i));
        }
    }
    text
}

#[allow(dead_code)]
fn main() {
    let only_ranges = std::env::args().nth(1).as_deref() == Some("--ranges");
    print!("{}", if only_ranges { ranges() } else { state() });
}
