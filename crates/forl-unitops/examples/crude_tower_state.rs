//! The crude tower of `crude_tower.rs` hour by hour over a day, in one file that a 3D scene can draw (RC-33.15).
//!
//! Each hour a fifth of a percent more diesel is drawn than the hour before. That is invented. All else is the tower of Radu, Bumbac and
//! Lavric (2022) as the tests take it, and the first hour is that tower unchanged.
//!
//! The format is that of `forl-flowsheet`'s example `plant_state`, which explains the rows and the header. Four keys are new:
//!
//! ```text
//! # cut        cut.07  370.65  742.1  98.3      boiling temperature in K, density at 60 °F in kg/m3, kg/kmol
//! # column     CDU/tray  42                     trays counted from the top, CDU/tray.1 to CDU/tray.42
//! # inside     CDU.reflux  CDU/condenser  CDU/tray.1   where a stream leaves and enters inside the unit
//! # measured   CDU/tray.1  temperature  403.15  K  figure:...   what the plant measured, to set beside the first hour
//! ```
//!
//! - **Balances are by mass.** A cut is a slice of the boiling curve and has no formula. `cut.*` and `water` are kg in one step.
//! - **What passes between two trays** stands at the tray it leaves: `liquid_flow` falls to the next tray, less what streams draw from it;
//!   `vapor_flow` (oil) and `steam_flow` rise to the tray above. Everything else that moves is a stream with a name and two ends.
//! - **`liquid_enthalpy` and `vapor_enthalpy`** count from liquid oil and liquid water at 0 °C. The vapor's includes the steam's.
//! - **`gas_amount`** is all the vapor in mol that rises from a tray in one step, oil and steam.
//! - **`vapor_density`** is that of an ideal gas, as in the tower. **`liquid_density`** follows a published law for light oils, which stands up
//!   to 3.4% above a table of 1937 where the two overlap, below 259 °C. It has level 1: nothing in the tower uses it.
//! - **The pressure of a tray** lies on a straight line between the printed top and bottom, read as above the atmosphere's. That is a choice.
//! - **A diameter or a height** is not in the file. The paper prints none, and its ten flooding figures give none (`tests/plant_crude_width.rs`).
//!   `forl_flowsheet::width` copies one from towers that stand, for the tower of the whole refinery (RC-33.64).
//! - **The trays of the draws and returns** are printed (Table 3 there). The feed's is not: tray 39 is where the authors' computed temperatures jump.
//! - **Each hour is a steady state of its own.** Nothing between two hours is computed.
//!
//! numbers: published (tests/fixtures/plant, by way of tests/crude/mod.rs; the change in the diesel's flow is invented)
#[path = "../tests/crude/mod.rs"]
pub mod crude;
#[path = "../tests/plant/mod.rs"]
pub mod plant;
#[path = "../../forl-archetype/src/state/tower.rs"]
mod tower;

use crude::{CUT_K, SIDES, TRAYS, stripping};
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3};
use plant::plant;
use std::fmt::{Display, Write};
use tower::{Heats, Names, Origin, Stream, columns, heats_in, places, stage, streams, total};

/// A date for the scene's clock. The paper gives none.
pub const START: &str = "2026-01-01T00:00:00Z";
pub const HOURS: usize = 24;
pub const COLUMNS: &str = "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource";
const STEP_S: usize = 3_600;
const ZERO_K: f64 = 273.15;
const DIESEL: usize = 2;

const TOWER: Origin = (Some(3), "model:forl_unitops::crude::tower");
const CRUDE: Origin = (Some(3), "model:forl_unitops::crude::cuts");
const HOT: Origin = (Some(1), "model:forl_unitops::crude::cuts::hot_density");
const NOTHING: Origin = (None, "none");
const LINE: Origin = (
    Some(0),
    "invented:a straight line between the printed pressures, read as above the atmosphere's",
);
const CONDENSER: Origin = (None, "figure:crude-column/radu/condenser_temperature");
const STEAM: Origin = (None, "figure:crude-column/radu-simulated/steam_temperature");
const DRAWN: Origin = (
    Some(0),
    "invented:the hour's share of crude-column/radu/diesel_flow",
);
/// The side products in the order of [`SIDES`]. Only the diesel's flow changes.
const NAMES: Names = Names {
    unit: "CDU",
    oil: "crude",
    before: ["feed.", "CDU."],
    found: TOWER,
    hot: HOT,
    pressure: LINE,
    warmth: [
        CONDENSER,
        STEAM,
        (None, "figure:crude-column/radu/feed_temperature"),
    ],
    flows: [
        (None, "figure:crude-column/radu/crude"),
        (None, "figure:crude-column/radu/steam"),
        (None, "figure:crude-column/radu/naphtha_flow"),
    ],
    sides: &[
        (
            "kerosene",
            [
                (None, "figure:crude-column/radu/kerosene_flow"),
                (None, "figure:crude-column/radu-simulated/kerosene_steam"),
            ],
        ),
        (
            "light_diesel",
            [
                (None, "figure:crude-column/radu/light_diesel_flow"),
                NOTHING,
            ],
        ),
        (
            "diesel",
            [
                DRAWN,
                (None, "figure:crude-column/radu-simulated/diesel_steam"),
            ],
        ),
        (
            "gas_oil",
            [
                (None, "figure:crude-column/radu/gas_oil_flow"),
                (None, "figure:crude-column/radu-simulated/gas_oil_steam"),
            ],
        ),
    ],
    pumps: &[
        (
            "naphtha",
            (
                None,
                "figure:crude-column/radu-simulated/naphtha_pumparound",
            ),
        ),
        (
            "kerosene",
            (
                None,
                "figure:crude-column/radu-simulated/kerosene_pumparound",
            ),
        ),
        (
            "diesel",
            (None, "figure:crude-column/radu-simulated/diesel_pumparound"),
        ),
    ],
};

/// The diesel's flow over its usual one.
pub fn diesel_share(hour: usize) -> f64 {
    1.0 + 0.002 * hour as f64
}

struct Rows {
    time_s: usize,
    text: String,
}

impl Rows {
    fn row(
        &mut self,
        object: &str,
        quantity: &str,
        value: impl Display,
        unit: &str,
        (level, source): Origin,
    ) {
        let level = level.map_or_else(|| "printed".to_owned(), |level| level.to_string());
        let time_s = self.time_s;
        writeln!(
            self.text,
            "{time_s}\t{object}\t{quantity}\t{value}\t{unit}\t{level}\t{source}"
        )
        .unwrap();
    }

    /// An empty value where nothing was computed or printed.
    fn known(
        &mut self,
        object: &str,
        quantity: &str,
        value: Option<f64>,
        unit: &str,
        from: Origin,
    ) {
        match value {
            Some(value) => self.row(object, quantity, value, unit, from),
            None => writeln!(
                self.text,
                "{}\t{object}\t{quantity}\t\t{unit}\t\tnone",
                self.time_s
            )
            .unwrap(),
        }
    }

    fn stream(&mut self, s: &Stream) {
        let kg = total(&s.oil) + s.water;
        self.row(&s.name, "mass_flow", kg / STEP_S as f64, "kg/s", s.flow);
        self.row(&s.name, "gas_share", s.gas_share, "kg/kg", TOWER);
        self.row(&s.name, "temperature", s.kelvin, "K", s.warmth);
        self.known(&s.name, "pressure", s.pascal, "Pa", LINE);
        self.row(&s.name, "enthalpy", s.joule, "J", TOWER);
        self.row(&s.name, "water", s.water, "kg", TOWER);
        let from = if s.name == "feed.crude" { CRUDE } else { TOWER };
        for (i, kg) in s.oil.iter().enumerate() {
            self.row(&s.name, &format!("cut.{:02}", i + 1), kg, "kg", from);
        }
    }
}

/// What the plant measured and the tower was not given, in the order of `crude::names`.
fn measured(text: &mut String) {
    let line = |text: &mut String, object: &str, quantity: &str, value: f64, unit, figure: &str| {
        writeln!(
            text,
            "# measured\t{object}\t{quantity}\t{value}\t{unit}\tfigure:crude-column/radu/{figure}"
        )
        .unwrap();
    };
    for k in TRAYS {
        let figure = format!("tray_{k}_temperature");
        let kelvin = plant("crude-column/radu", &figure) + ZERO_K;
        let object = format!("CDU/tray.{k}");
        line(text, &object, "temperature", kelvin, "K", &figure);
    }
    for (name, quantity) in SIDES
        .iter()
        .map(|side| (side.0, "temperature"))
        .chain([("naphtha", "d86_95_percent")])
        .chain(SIDES.iter().map(|side| (side.0, "d86_95_percent")))
    {
        let figure = format!("{name}_{quantity}");
        let kelvin = plant("crude-column/radu", &figure) + ZERO_K;
        line(text, &format!("CDU.{name}"), quantity, kelvin, "K", &figure);
    }
    let flow = plant("crude-column/radu", "residue_flow") / 3.6;
    line(
        text,
        "CDU.residue",
        "mass_flow",
        flow,
        "kg/s",
        "residue_flow",
    );
}

/// The rows of one hour.
fn hour(cuts: &Cuts, hour: usize) -> Result<(String, Vec<Stream>), CrudeError> {
    let mut tower = crude::tower(stripping());
    tower.sides[DIESEL].product_kg_h *= diesel_share(hour);
    let found = tower.fractionate(cuts)?;
    let heats = Heats::new(cuts, tower.condenser_k);
    let mut rows = Rows {
        time_s: hour * STEP_S,
        text: String::new(),
    };
    let all = streams(&NAMES, &heats, &tower, &found);
    for stream in &all {
        rows.stream(stream);
    }
    let products = std::iter::once(("naphtha", &found.distillate))
        .chain(SIDES.map(|s| s.0).into_iter().zip(&found.sides));
    for (name, product) in products {
        let kelvin = cuts.d86_95_c(&product.cuts).expect("a product") + ZERO_K;
        rows.row(&format!("CDU.{name}"), "d86_95_percent", kelvin, "K", TOWER);
    }
    let pumped: f64 = tower.pumparounds.iter().map(|p| p.heat_j_h).sum();
    rows.row("CDU", "heat", -found.condenser_j_h - pumped, "J", TOWER);
    rows.row("CDU", "work", 0.0, "J", TOWER);
    for (place, joule, from) in heats_in(&NAMES, &tower, &found) {
        rows.row(&place, "heat", joule, "J", from);
    }
    for (i, name) in places(&NAMES, &tower).iter().enumerate() {
        for (quantity, value, unit, from) in stage(&NAMES, &heats, &found, i, STEP_S as f64) {
            rows.row(name, quantity, value, unit, from);
        }
    }
    Ok((rows.text, all))
}

/// The file with these hours of the day. The first hour is the tower as printed.
pub fn state(hours: &[usize]) -> Result<String, CrudeError> {
    let cuts = crude::crude(CUT_K);
    let tower = crude::tower(stripping());
    let mut text = format!("# format\tforl.plant-state\t1\n# start\t{START}\n# step_s\t{STEP_S}\n");
    for &hour in hours {
        let (time_s, share) = (hour * STEP_S, diesel_share(hour));
        writeln!(text, "# hour\t{time_s}\tCDU.diesel\t{share:.3}").unwrap();
    }
    for (i, kelvin) in cuts.boiling_k.iter().enumerate() {
        let density = cuts.gravity[i] * WATER_KG_M3;
        let name = format!("cut.{:02}", i + 1);
        writeln!(
            text,
            "# cut\t{name}\t{kelvin}\t{density}\t{}",
            cuts.kg_kmol[i]
        )
        .unwrap();
    }
    for (name, trays) in columns(&NAMES, &tower) {
        writeln!(text, "# column\t{name}\t{trays}").unwrap();
    }
    let solved: Vec<_> = std::thread::scope(|scope| {
        let cuts = &cuts;
        let threads: Vec<_> = hours
            .iter()
            .map(|&i| scope.spawn(move || hour(cuts, i)))
            .collect();
        threads
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect::<Result<_, _>>()
    })?;
    for stream in &solved[0].1 {
        if let Some([from, to]) = stream.outside {
            writeln!(text, "# connect\t{}\t{from}\t{to}", stream.name).unwrap();
        }
    }
    for stream in &solved[0].1 {
        let [from, to] = &stream.inside;
        writeln!(text, "# inside\t{}\t{from}\t{to}", stream.name).unwrap();
    }
    measured(&mut text);
    writeln!(text, "{COLUMNS}").unwrap();
    for (rows, _) in &solved {
        text.push_str(rows);
    }
    Ok(text)
}

fn main() -> Result<(), CrudeError> {
    let day: Vec<_> = (0..HOURS).collect();
    print!("{}", state(&day)?);
    Ok(())
}
