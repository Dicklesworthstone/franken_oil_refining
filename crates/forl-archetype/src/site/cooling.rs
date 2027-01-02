//! Who takes the heat that `site` throws away: one cooling tower in the air of a measured day (RC-33.78).
//!
//! - **The heat.** What fires and steam give a unit, less what its streams keep, goes to cooling water. So every condenser, cooler and drum is counted, and
//!   also the coolers that no unit names: the main columns behind the coker and the cracker. Hot oil runs from the crude tower to the vacuum tower, the coker
//!   and the cracker, so these stand together as `oils`. Water comes at 16 °C and leaves at 27 °C, a copy of a designed power plant's.
//! - **No water** can bring the head of `STABILIZER` to 285 K and the drum `RECONTACT2` to 283 K. A loop of propane does that (`cold.rs`, RC-33.83).
//!   `STABILIZER` is what water takes of the first, and `COLD` the condenser of the loop.
//! - **The tower** is a number of the pilot towers whose fill FORL knows (`forl_flowsheet::cooling_tower`), all with the same water and air. In the hardest hour
//!   of the day every fan runs at full speed. That is 18:53, not the hour with the most heat, whose air is colder. In the others all turn slower, so that
//!   the water comes back at 16 °C.
//! - **The air** is that of Detroit's airport on 4 February 2019, hour by hour in UTC. Of the 339 days of that year with a routine report in every hour, 27
//!   November has the middle mean wet bulb, but there the pilot's fill would get less water in some hours than its law covers. The next colder day has no
//!   such hour.
//! - **The fans.** The law that was foretold for them failed (`tests/cooling.rs`). At full speed they take the share of the heat that the designers of 21 power
//!   plants gave theirs, and at a lower speed what the pilot's meter says (`forl_flowsheet::fans`).
//! - **The water** that evaporates follows from the tower's equations. Drift and the cycles of concentration are those of a tower designed for Taranto.
//!
//! numbers: published (tests/fixtures/plant; the number of cells and the hardest hour's heat follow from the day)

use super::own_gas::{FIRES, HOUR_S, OwnGas};
use super::refinery::{id, plant::plant};
use super::{Whole, ZERO_K, pumps};
use forl_flowsheet::cooling_tower::{ALMERIA, CoolingTower, TowerError, TowerInlet, TowerOutlet};
use forl_flowsheet::fans::{ALMERIA as SLOWER, Fans};
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::moist_air::MoistAir;
use forl_flowsheet::network::water::Saturation;
use std::sync::LazyLock;

/// Pilot towers side by side: the least that were enough in every hour of the day before RC-33.89. Now about 3,200 would do, but the tower keeps its size.
pub const CELLS: f64 = 3278.0;
/// What the water took in the hour that needed them all, W. The fans are as strong as that hour asked.
pub const HARDEST_W: f64 = 385.53e6;

/// Who gives heat to the water. `oils` are both towers with the first drum, the coker and the cracker. `MACHINES` is what those for gas leave behind them, and
/// `PUMPS` the work of all that lift a liquid which a cooler takes in (RC-33.89). `SULFUR` is the unit for that plant's tail gas (RC-68).
pub const TAKEN: [&str; 20] = [
    "oils",
    "DEHEXANIZER",
    "GASPLANT",
    "REFSEP",
    "RECONTACT1",
    "SPLITTER",
    "SHIFT",
    "KNOCKOUT",
    "HTSEP",
    "REGENERATOR",
    "GASREGENERATOR",
    "NAPHTHATREATER",
    "TURBINE",
    "MACHINES",
    "STABILIZER",
    "COLD",
    "LIGHTCOOLER",
    "HEAVYCOOLER",
    "SULFUR",
    "PUMPS",
];

const OILS: [&str; 5] = ["TOWER", "OVERHEAD", "VACUUM", "COKER", "CRACKER"];
const WEATHER: &str = include_str!("../../../../tests/fixtures/plant/refinery_weather.tsv");

/// Why there is no answer for an hour.
#[derive(Debug)]
pub enum Uncooled {
    Water(GasError),
    Tower(TowerError),
}

impl From<GasError> for Uncooled {
    fn from(error: GasError) -> Self {
        Self::Water(error)
    }
}

impl From<TowerError> for Uncooled {
    fn from(error: TowerError) -> Self {
        Self::Tower(error)
    }
}

/// The air of one hour.
#[derive(Clone, Copy, Debug)]
pub struct Weather {
    pub kelvin: f64,
    pub dew_k: f64,
    pub pascal: f64,
}

/// The tower in one hour. Flows are those of all cells together, kg/s.
#[derive(Clone, Debug)]
pub struct Cooled {
    /// In the order of [`TAKEN`], W.
    pub heats_w: [f64; TAKEN.len()],
    pub water_kg_s: f64,
    pub weather: Weather,
    /// From 0 to 1.
    pub relative_humidity: f64,
    /// Water in the air that comes, for a kilogram of dry air.
    pub humidity: f64,
    pub dry_air_kg_s: f64,
    /// What the air of all cells takes up, by the record of water's heat that the tower goes by.
    pub taken_w: f64,
    /// What leaves one cell.
    pub cell: TowerOutlet,
    /// Of the fans, as a share of the full one.
    pub speed: f64,
    pub fans_w: f64,
    pub evaporated_kg_s: f64,
    pub drift_kg_s: f64,
    pub blowdown_kg_s: f64,
}

impl Cooled {
    pub fn heat_w(&self) -> f64 {
        self.heats_w.iter().sum()
    }

    pub fn make_up_kg_s(&self) -> f64 {
        self.evaporated_kg_s + self.drift_kg_s + self.blowdown_kg_s
    }
}

pub fn weather(hour: usize) -> Weather {
    let row = WEATHER.lines().nth(hour + 1).expect("an hour of the day");
    let cells: Vec<_> = row.split('\t').collect();
    // The reports have tenths of a degree and of a hectopascal.
    let [air, dew, pressure] = [1, 2, 3].map(|i| cells[i].parse::<f64>().unwrap() / 10.0);
    Weather {
        kelvin: air + ZERO_K,
        dew_k: dew + ZERO_K,
        pascal: 100.0 * pressure,
    }
}

/// All of [`TAKEN`] but the pumps, whose own work hangs on it, W.
pub fn others_w(whole: &Whole<'_>, own: &OwnGas) -> Result<[f64; TAKEN.len() - 1], GasError> {
    // What the streams of a unit lose.
    let first = |unit: &str| -(whole.first.units[&id(unit)].heat_into_unit_j as f64);
    let rest = |unit: &str| -(whole.rest.unit(unit).heat_into_unit_j as f64);
    let fires = |of: &str| -> f64 {
        let each = FIRES.iter().zip(&own.fired);
        let each = each.filter(|(fire, _)| fire.1.split('/').next() == Some(of));
        each.map(|(_, fired)| fired.given_j).sum()
    };
    let steam = |of: &str| -> f64 {
        let each = own.steam.condensed.iter();
        let each = each.filter(|one| one.0.split('/').next() == Some(of));
        each.map(|one| one.1).sum()
    };
    let [dehexanizer, _, splitter] = own.steam.condensers;
    // The heater of the crude tower warms steam too, and that steam brings the heat into a unit (RC-33.89). What kerosene and diesel give to other feeds
    // never comes to their coolers, and what leaves with the brine of the desalter does not either.
    let oils = OILS.map(|unit| first(unit) + fires(unit));
    let warmth = &own.warmth;
    let elsewhere =
        own.steam.superheat_j() + HOUR_S * (warmth.given_w("diesel") + warmth.given_w("kerosene"));
    let elsewhere = elsewhere + own.desalter.lost_j_h();
    let washed = &own.washed.units[&id("GASREGENERATOR")];
    let hourly = [
        oils.iter().sum::<f64>() - elsewhere,
        dehexanizer,
        first("GASPLANT") + steam("GASPLANT"),
        // Its outlet warms the reformer's feed first.
        rest("REFSEP") + rest("REFORMER") + fires("REFORMER"),
        rest("RECONTACT1"),
        splitter,
        rest("SHIFT"),
        rest("KNOCKOUT"),
        rest("HTSEP") + rest("HYDROTREATER") + fires("HYDROTREATER"),
        rest("REGENERATOR") + steam("REGENERATOR"),
        steam("GASREGENERATOR") - washed.heat_into_unit_j as f64,
        fires("NAPHTHATREATER") - own.naphtha.heat_j() as f64,
    ];
    let hourly = hourly.into_iter().map(|joule| joule / HOUR_S);
    let steam = &own.steam;
    let machines_w = [
        pumps::condensed_w(&steam.mains.parts[2])?,
        pumps::machines_w(own),
    ];
    let colder = [steam.cold.head_w[0], steam.cold.given_w()];
    let reformates = [
        rest("LIGHTCOOLER") / HOUR_S,
        rest("HEAVYCOOLER") / HOUR_S - warmth.given_w("heavy_reformate"),
    ];
    let sulfur = [own.sulfur.cleaned.cooled_j / HOUR_S];
    let each = hourly.chain(machines_w).chain(colder).chain(reformates);
    let mut each = each.chain(sulfur);
    Ok(std::array::from_fn(|_| each.next().unwrap()))
}

/// The same with what the pumps bring.
pub fn heats_w(others_w: [f64; TAKEN.len() - 1], pumped_w: f64) -> [f64; TAKEN.len()] {
    let mut each = others_w.into_iter().chain([pumped_w]);
    std::array::from_fn(|_| each.next().unwrap())
}

/// The air that the pilot's fan moves at 50 Hz, kg/s, and the share of that speed at which it moves less.
fn full_air() -> [f64; 4] {
    let [less, linear, square] =
        ["air_constant", "air_linear", "air_square"].map(|q| plant("tower/almeria", q));
    let hertz = 50.0;
    [
        less + hertz * (linear + hertz * square),
        less,
        linear,
        square,
    ]
}

fn speed(dry_air_kg_s: f64) -> f64 {
    let [_, less, linear, square] = full_air();
    let root = (linear * linear - 4.0 * square * (less - dry_air_kg_s)).sqrt();
    (root - linear) / (2.0 * square) / 50.0
}

/// The fans of the whole tower. The designers' share is one plant's, and it is the same in all 21.
pub fn fans() -> Fans {
    let designed = |quantity: &str| plant("pumps/netl-b1a", quantity);
    let share = 1e3 * designed("tower_fans") / (1e9 * designed("tower_load") / HOUR_S);
    Fans {
        full_w: share * HARDEST_W,
        exponent: SLOWER,
    }
}

/// Cells that get water: all of them, unless each would get less than the least with which the pilot tower was measured. Then some are shut, fans and all.
pub fn in_service(water_kg_s: f64) -> f64 {
    CELLS.min((water_kg_s / ALMERIA.water_kg_s[0]).floor())
}

/// `lifted`: all pumps of the hour, as `pumps::run` found them beside [`others_w`].
pub fn run(
    whole: &Whole<'_>,
    own: &OwnGas,
    lifted: &[pumps::Lifted],
    hour: usize,
) -> Result<Cooled, Uncooled> {
    let heats_w = heats_w(others_w(whole, own)?, pumps::in_the_tower_w(lifted));
    let cells = in_service(pumps::water_kg_s(heats_w.iter().sum())?);
    let mut cooled = in_air(heats_w, weather(hour), cells)?;
    cooled.fans_w *= cells / CELLS;
    Ok(cooled)
}

fn air(weather: Weather) -> Result<MoistAir, GasError> {
    static GAS: LazyLock<GasData> = LazyLock::new(|| GasData::gri30().unwrap());
    MoistAir::new(&GAS, weather.pascal)
}

/// How far one cell's heat is from closed, as a share of what its water brings: that goes to the air, and stays in the water that comes out.
pub fn gap(
    weather: Weather,
    water_kg_s: f64,
    warm_k: f64,
    leaves: &TowerOutlet,
) -> Result<f64, GasError> {
    let air = air(weather)?;
    let brings_w = water_kg_s * air.liquid(warm_k)?;
    let keeps_w = (water_kg_s - leaves.evaporated_kg_s) * air.liquid(leaves.cold_k)?;
    Ok((leaves.heat_w + keeps_w) / brings_w - 1.0)
}

/// One of so many cells, with all the air that its fan can move, and what comes to it.
fn cell(
    water_kg_s: f64,
    weather: Weather,
    cells: f64,
) -> Result<(CoolingTower, TowerInlet), Uncooled> {
    let tower = CoolingTower {
        air: air(weather)?,
        fill: ALMERIA,
    };
    let steam = |kelvin| Saturation::at_temperature(kelvin).map(|line| line.pressure_pa);
    let inlet = TowerInlet {
        warm_k: pumps::tower_k()[1],
        water_kg_s: water_kg_s / cells,
        air_k: weather.kelvin,
        relative_humidity: steam(weather.dew_k)? / steam(weather.kelvin)?,
        dry_air_kg_s: full_air()[0],
    };
    Ok((tower, inlet))
}

/// All fans at full speed: how warm the water comes to the tower, K, and what leaves one cell. Every kilogram brings the same heat as between 16 and 27 °C.
pub fn at_full_speed(
    heat_w: f64,
    weather: Weather,
    cells: f64,
) -> Result<(f64, TowerOutlet), Uncooled> {
    let (tower, inlet) = cell(pumps::water_kg_s(heat_w)?, weather, cells)?;
    let [cold_k, warm_k] = pumps::tower_k();
    let joules = tower.air.liquid(warm_k)? - tower.air.liquid(cold_k)?;
    Ok(tower.in_circuit(&inlet, joules)?)
}

/// So many cells for these heats in this air.
pub fn in_air(
    heats_w: [f64; TAKEN.len()],
    weather: Weather,
    cells: f64,
) -> Result<Cooled, Uncooled> {
    let water_kg_s = pumps::water_kg_s(heats_w.iter().sum())?;
    let (tower, inlet) = cell(water_kg_s, weather, cells)?;
    let relative_humidity = inlet.relative_humidity;
    let (dry_air_kg_s, cell) = tower.cool_to(&inlet, pumps::tower_k()[0])?;
    let speed = speed(dry_air_kg_s).min(1.0);
    let taranto = |quantity: &str| plant("cooling-water/taranto-new-unit", quantity);
    let evaporated_kg_s = cells * cell.evaporated_kg_s;
    let drift_kg_s = taranto("drift") / 100.0 * water_kg_s;
    let blowdown_kg_s = evaporated_kg_s / (taranto("cycles") - 1.0) - drift_kg_s;
    Ok(Cooled {
        heats_w,
        water_kg_s,
        weather,
        relative_humidity,
        humidity: tower.air.humidity(weather.kelvin, relative_humidity)?,
        dry_air_kg_s: cells * dry_air_kg_s,
        taken_w: cells * cell.heat_w,
        cell,
        speed,
        fans_w: fans().power_w(speed)?,
        evaporated_kg_s,
        drift_kg_s,
        blowdown_kg_s,
    })
}
