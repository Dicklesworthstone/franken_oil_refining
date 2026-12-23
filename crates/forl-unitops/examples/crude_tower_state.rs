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
//! - **The trays of the draws and returns** are printed (Table 3 there). The feed's is not: tray 39 is where the authors' computed temperatures jump.
//! - **Each hour is a steady state of its own.** Nothing between two hours is computed.
//!
//! numbers: published (tests/fixtures/plant, by way of tests/crude/mod.rs; the change in the diesel's flow is invented)
#[path = "../tests/crude/mod.rs"]
pub mod crude;
#[path = "../tests/plant/mod.rs"]
pub mod plant;

use crude::{CUT_K, SIDES, TRAYS, stripping};
use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::water::Saturation;
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3, heat, hot_density};
use forl_unitops::crude::tower::{Fractionated, Tower};
use plant::plant;
use std::fmt::{Display, Write};

/// A date for the scene's clock. The paper gives none.
pub const START: &str = "2026-01-01T00:00:00Z";
pub const HOURS: usize = 24;
pub const COLUMNS: &str = "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource";
const STEP_S: usize = 3_600;
const ZERO_K: f64 = 273.15;
const GAS_J_MOL_K: f64 = 8.314_462_618;
const WATER_KG_KMOL: f64 = 18.015;
const DIESEL: usize = 2;
const PUMPS: [&str; 3] = ["naphtha", "kerosene", "diesel"];

/// Where a number comes from: a level and a source. No level: a source prints the number.
type Origin = (Option<u8>, &'static str);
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
/// The products whose flow is printed and does not change, in the order of [`SIDES`].
const FLOWS: [Origin; 4] = [
    (None, "figure:crude-column/radu/kerosene_flow"),
    (None, "figure:crude-column/radu/light_diesel_flow"),
    DRAWN,
    (None, "figure:crude-column/radu/gas_oil_flow"),
];
const STRIPPING: [Origin; 4] = [
    (None, "figure:crude-column/radu-simulated/kerosene_steam"),
    NOTHING,
    (None, "figure:crude-column/radu-simulated/diesel_steam"),
    (None, "figure:crude-column/radu-simulated/gas_oil_steam"),
];
const COOLING: [Origin; 3] = [
    (
        None,
        "figure:crude-column/radu-simulated/naphtha_pumparound",
    ),
    (
        None,
        "figure:crude-column/radu-simulated/kerosene_pumparound",
    ),
    (None, "figure:crude-column/radu-simulated/diesel_pumparound"),
];

/// The diesel's flow over its usual one.
pub fn diesel_share(hour: usize) -> f64 {
    1.0 + 0.002 * hour as f64
}

/// A stream with both its ends: outside the site or the unit, and the place inside.
struct Stream {
    name: String,
    /// Not for a stream that stays inside the unit.
    outside: Option<[&'static str; 2]>,
    inside: [String; 2],
    /// kg/h of each cut.
    oil: Vec<f64>,
    water: f64,
    joule: f64,
    gas_share: f64,
    kelvin: f64,
    pascal: Option<f64>,
    flow: Origin,
    warmth: Origin,
}

/// Heat contents above the liquids at 0 °C.
struct Heats<'a> {
    cuts: &'a Cuts,
    gas: GasData,
    /// Steam that boils at the condenser's temperature, J/kg, and what the gas data say of steam as hot as that.
    boiled: [f64; 2],
    /// Water at the condenser's temperature, J/kg.
    water: f64,
}

impl<'a> Heats<'a> {
    fn new(cuts: &'a Cuts, condenser_k: f64) -> Self {
        let gas = GasData::gri30().expect("gas data");
        let at = Saturation::at_temperature(condenser_k).expect("a condenser");
        let bare = steam(&gas, condenser_k);
        Self {
            cuts,
            gas,
            boiled: [at.vapor_j_kg, bare],
            water: at.liquid_j_kg,
        }
    }

    fn oil(&self, kg: &[f64], kelvin: f64, vapor: bool) -> f64 {
        let one = |(m, &g): (&f64, &f64)| {
            let at = heat(kelvin, g);
            m * if vapor { at.vapor } else { at.liquid }
        };
        kg.iter().zip(&self.cuts.gravity).map(one).sum()
    }

    fn steam(&self, kelvin: f64) -> f64 {
        self.boiled[0] + steam(&self.gas, kelvin) - self.boiled[1]
    }
}

fn steam(gas: &GasData, kelvin: f64) -> f64 {
    let kmol = gas.enthalpy_j(kelvin, &[("H2O", 1_000.0)]).expect("steam");
    kmol / WATER_KG_KMOL
}

fn total(kg: &[f64]) -> f64 {
    kg.iter().sum()
}

/// The unit's name for stage `i` of the solver, which counts the condenser, the trays, and then the strippers' trays.
fn places(tower: &Tower) -> Vec<String> {
    let mut names = vec!["CDU/condenser".to_owned()];
    names.extend((1..=tower.trays).map(|k| format!("CDU/tray.{k}")));
    for (side, (name, ..)) in tower.sides.iter().zip(SIDES) {
        if side.steam_kg_h > 0.0 {
            names.extend((1..=side.stripper_trays).map(|k| format!("CDU/stripper.{name}.{k}")));
        }
    }
    names
}

/// Every flow but those from one tray to the next.
#[allow(clippy::too_many_lines)]
fn streams(heats: &Heats<'_>, tower: &Tower, found: &Fractionated) -> Vec<Stream> {
    let places = places(tower);
    let stage = |i: usize| &found.stages[i];
    let away = || "-".to_owned();
    let liquid = |name: String, from: usize, to: String, oil: Vec<f64>| Stream {
        name,
        outside: None,
        inside: [places[from].clone(), to],
        joule: heats.oil(&oil, stage(from).kelvin, false),
        oil,
        water: 0.0,
        gas_share: 0.0,
        kelvin: stage(from).kelvin,
        pascal: Some(stage(from).pascal),
        flow: TOWER,
        warmth: if from == 0 { CONDENSER } else { TOWER },
    };
    let vapor = |name: String, from: usize, to: String| {
        let s = stage(from);
        Stream {
            joule: heats.oil(&s.vapor, s.kelvin, true) + s.steam_kg_h * heats.steam(s.kelvin),
            water: s.steam_kg_h,
            gas_share: 1.0,
            ..liquid(name, from, to, s.vapor.clone())
        }
    };
    let part = |of: &[f64], kg: f64| -> Vec<f64> {
        let share = kg / total(of);
        of.iter().map(|m| share * m).collect()
    };
    let none = vec![0.0; heats.cuts.kg_h.len()];
    let steamed = |name: String, to: usize, kg: f64, flow: Origin| Stream {
        name,
        outside: Some(["-", "CDU"]),
        inside: [away(), places[to].clone()],
        oil: none.clone(),
        water: kg,
        joule: kg * heats.steam(tower.steam_k),
        gas_share: 1.0,
        kelvin: tower.steam_k,
        pascal: None,
        flow,
        warmth: STEAM,
    };
    let leaves = |stream: Stream, flow: Origin| Stream {
        outside: Some(["CDU", "-"]),
        flow,
        ..stream
    };

    let crude = total(&heats.cuts.kg_h);
    let mut all = vec![
        Stream {
            name: "feed.crude".to_owned(),
            outside: Some(["-", "CDU"]),
            inside: [away(), places[tower.feed_tray].clone()],
            oil: heats.cuts.kg_h.clone(),
            water: 0.0,
            joule: found.feed_j_h,
            gas_share: found.flashed_kg_h / crude,
            kelvin: tower.feed_k,
            pascal: Some(stage(tower.feed_tray).pascal),
            flow: (None, "figure:crude-column/radu/crude"),
            warmth: (None, "figure:crude-column/radu/feed_temperature"),
        },
        steamed(
            "feed.steam".to_owned(),
            tower.trays,
            tower.steam_kg_h,
            (None, "figure:crude-column/radu/steam"),
        ),
    ];

    let top = vapor("CDU.overhead".to_owned(), 1, places[0].clone());
    let gas = vapor("CDU.gas".to_owned(), 0, away());
    let kg = top.water - gas.water;
    let water = Stream {
        water: kg,
        joule: kg * heats.water,
        ..liquid("CDU.water".to_owned(), 0, away(), none.clone())
    };
    all.extend([top, leaves(gas, TOWER), leaves(water, TOWER)]);
    let naphtha = found.distillate.cuts.clone();
    all.push(leaves(
        liquid("CDU.naphtha".to_owned(), 0, away(), naphtha),
        (None, "figure:crude-column/radu/naphtha_flow"),
    ));
    let reflux = part(&stage(0).liquid, found.reflux_kg_h);
    all.push(liquid(
        "CDU.reflux".to_owned(),
        0,
        places[1].clone(),
        reflux,
    ));

    let mut first = tower.trays + 1;
    for (i, (side, (name, ..))) in tower.sides.iter().zip(SIDES).enumerate() {
        let product = &found.sides[i].cuts;
        let mut from = side.tray;
        if side.steam_kg_h > 0.0 {
            from = first + side.stripper_trays - 1;
            let risen = vapor(
                format!("CDU.vapors.{name}"),
                first,
                places[side.vapor_to].clone(),
            );
            let drawn = part(
                &stage(side.tray).liquid,
                total(product) + total(&stage(first).vapor),
            );
            all.extend([
                steamed(
                    format!("feed.steam.{name}"),
                    from,
                    side.steam_kg_h,
                    STRIPPING[i],
                ),
                liquid(
                    format!("CDU.draw.{name}"),
                    side.tray,
                    places[first].clone(),
                    drawn,
                ),
                risen,
            ]);
            first = from + 1;
        }
        all.push(leaves(
            liquid(format!("CDU.{name}"), from, away(), product.clone()),
            FLOWS[i],
        ));
    }
    for (i, (pump, name)) in tower.pumparounds.iter().zip(PUMPS).enumerate() {
        let cooler = format!("CDU/cooler.{name}");
        let oil = part(&stage(pump.tray).liquid, found.pumped_kg_h[i]);
        let hot = liquid(
            format!("CDU.pump.{name}.hot"),
            pump.tray,
            cooler.clone(),
            oil.clone(),
        );
        let kelvin = hot.kelvin - pump.cooling_k;
        all.extend([
            Stream {
                name: format!("CDU.pump.{name}.cold"),
                inside: [cooler, places[pump.back_to].clone()],
                joule: heats.oil(&oil, kelvin, false),
                oil,
                kelvin,
                pascal: None,
                ..liquid(String::new(), pump.tray, String::new(), Vec::new())
            },
            hot,
        ]);
    }
    all.push(leaves(
        liquid(
            "CDU.residue".to_owned(),
            tower.trays,
            away(),
            found.residue.cuts.clone(),
        ),
        TOWER,
    ));
    all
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

    fn stage(&mut self, heats: &Heats<'_>, name: &str, found: &Fractionated, i: usize) {
        let (s, cuts) = (&found.stages[i], heats.cuts);
        let (falls, rises) = (total(&s.liquid), total(&s.vapor));
        let oil: f64 = s.vapor.iter().zip(&cuts.kg_kmol).map(|(m, w)| m / w).sum();
        let mol = 1e3 * (oil + s.steam_kg_h / WATER_KG_KMOL);
        let volume = mol * GAS_J_MOL_K * s.kelvin / s.pascal;
        let cold: f64 = s
            .liquid
            .iter()
            .zip(&cuts.gravity)
            .map(|(m, g)| m / (g * WATER_KG_M3))
            .sum();
        let second = STEP_S as f64;
        let warmth = if i == 0 { CONDENSER } else { TOWER };
        self.row(name, "temperature", s.kelvin, "K", warmth);
        self.row(name, "pressure", s.pascal, "Pa", LINE);
        self.row(name, "liquid_flow", falls / second, "kg/s", TOWER);
        self.row(name, "vapor_flow", rises / second, "kg/s", TOWER);
        self.row(name, "steam_flow", s.steam_kg_h / second, "kg/s", TOWER);
        self.row(name, "gas_amount", mol, "mol", TOWER);
        let density = (rises + s.steam_kg_h) / volume;
        self.row(name, "vapor_density", density, "kg/m3", TOWER);
        let density = hot_density(s.kelvin, falls / cold);
        self.row(name, "liquid_density", density, "kg/m3", HOT);
        let joule = heats.oil(&s.liquid, s.kelvin, false);
        self.row(name, "liquid_enthalpy", joule, "J", TOWER);
        let joule = heats.oil(&s.vapor, s.kelvin, true) + s.steam_kg_h * heats.steam(s.kelvin);
        self.row(name, "vapor_enthalpy", joule, "J", TOWER);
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
    let all = streams(&heats, &tower, &found);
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
    rows.row("CDU/condenser", "heat", -found.condenser_j_h, "J", TOWER);
    for ((pump, name), from) in tower.pumparounds.iter().zip(PUMPS).zip(COOLING) {
        rows.row(
            &format!("CDU/cooler.{name}"),
            "heat",
            -pump.heat_j_h,
            "J",
            from,
        );
    }
    for (i, name) in places(&tower).iter().enumerate() {
        rows.stage(&heats, name, &found, i);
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
    writeln!(text, "# column\tCDU/tray\t{}", tower.trays).unwrap();
    for (side, (name, ..)) in tower.sides.iter().zip(SIDES) {
        if side.steam_kg_h > 0.0 {
            let trays = side.stripper_trays;
            writeln!(text, "# column\tCDU/stripper.{name}\t{trays}").unwrap();
        }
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
