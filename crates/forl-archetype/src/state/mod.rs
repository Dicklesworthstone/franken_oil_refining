//! The refinery that starts from crude, hour by hour over a day, in one file that a 3D scene can draw (RC-33.62).
//!
//! The refinery is the one in `site`: Leona crude through the crude tower, the vacuum tower, the coker, the cracker and the gas plant, and its
//! naphtha and diesel through the loops of `site/refinery`. Every hour is solved in full. Two things change:
//!
//! - **The diesel.** Each hour a fifth of a percent less of it is drawn than in the hour before. That is invented. The vacuum tower, the coker and the
//!   cracker get as much more. With more diesel instead, as in `crude_tower_state.rs`, the hydrotreater would refuse the seventeenth hour: its bed is as
//!   large as its plant's for the first hour, and the plant's data end 1.7% above that flow.
//! - **The cracker runs like a plant did.** Hour by hour it takes the temperatures, the steam and the yields of the first 24 of the 35 dated runs of the
//!   cracker in Burgas, in the order of their dates. Those runs lie one to eight weeks apart. That they follow one another in hours is a choice, and the oil
//!   is Leona's.
//!
//! The format is that of `plant_state.rs`, which explains the rows and most of the header. The rest of the header:
//!
//! ```text
//! # run        3600  CRACKER  2022-05-23             the run that a unit follows in this hour: a row of tests/fixtures/plant/cracker_runs.tsv
//! # oil        leona-4  861.2  599.8  644.3           density at 60 °F in kg/m3, and from where to where it boils, K; empty where nobody says
//! # column     TOWER/tray  42                         trays counted from the top, TOWER/tray.1 to TOWER/tray.42
//! # size       TOWER  diameter  5.923  m  1  model:forl_flowsheet::width   what does not change from hour to hour: value, unit, level, source
//! # copy       feed.NAPHTHATREATER-naphtha  DEHEXANIZER.0   a stream that repeats another one: the same matter, counted twice
//! # pushes     MACHINES/rich-gas  CRACKER.0   a stream that a machine takes to another pressure: it stays the same stream
//! # lifts      PUMPS/diesels  DIESELS.0       a stream that a pump takes to another pressure: it stays the same stream
//! # inside     TOWER/reflux  TOWER/condenser  TOWER/tray.1   a stream inside a tower, the train or the gas plant, where it leaves and where it enters
//! # unknown    COKER/drum  which of the drums fills, and for how long      what somebody may look for and the model does not know
//! ```
//!
//! - **Oils.** Of an oil only the weight and the elements are known. `oil_mass.*` are kg in one step, and `oil.*` the elements of all oils in a stream
//!   together, in mol. Coke and the metals on the catalyst count as oils too. They are solids.
//! - **Two layers.** `TOWER.4` is a stream of the refinery: it has molecules, oils and an `enthalpy`, and the refinery's books close with it. `TOWER/diesel`
//!   is the same oil as the tower lets it go, before its cooler. It has `oil` and `water` in kg and a `heat_content` in J above liquid oil and liquid water at
//!   0 °C. The two heats have different zeros and are not to be mixed.
//! - **`moved_to_the_gas`** and its two neighbours are the kg that the refinery hands on elsewhere than the tower does, because it knows a component only
//!   as a gas or only as a liquid. `moved_in` and `moved_out` say the same of each product: what it gets from the others, and what it gives them. So the
//!   `oil` of `TOWER/naphtha`, and `moved_in` less `moved_out`, is the weight of `TOWER.1`.
//! - **Steam** that a tower's gas still holds is condensed in the refinery. All `water` of a tower's products together is the weight of `TOWER.7`.
//! - **The preheat train.** The crude passes `PREHEAT/exchanger.1` to `.11` and the desalter before it comes to `TOWER/heater`. The header's `inside` lines
//!   say which streams meet where: the crude is `PREHEAT/crude`, `PREHEAT/crude.mixed` with water from its tank, then `PREHEAT/crude.1` behind the first
//!   exchanger and so on, and a hot stream leaves its exchanger with `.warm` behind its name. So every exchanger has four temperatures. The arrangement is
//!   FORL's own: `preheat.rs`.
//! - **The desalter's water** has names of its own, with `DESALTER/` before them. `DESALTER/exchanger` warms the water at the valve with the brine. `salt` is
//!   sodium chloride. What the desalter leaves in the crude is steam in `TOWER/feed.crude`: `desalter.rs`.
//! - **What the crude does not take** goes into the coolers. `cooler.naphtha` stands at zero if the crude took all the heat of that pumparound.
//!   `product-coolers` takes out what the tower's products still carry above 38 °C, and condenses the steam that leaves with the gas.
//! - **The residue** of the crude tower goes hot to `VACUUM/heater`. The refinery's books know it only at 38 °C: they take its heat out of `TOWER` and put it
//!   into `VACUUM`. That is `heat_kept` of `TOWER/residue`.
//! - **The gas plant** has four towers, and every one of their stages is here: `state/gas_plant.rs` explains the rows. FORL missed the temperatures of a real
//!   one by 24 K and its products by 1.5 t/h of 154 (RC-33.67).
//! - **The heaters** of the towers and of the reformer have a fire: what their fuel holds, what goes up the stack and through the walls, and the flue gas.
//!   `plant_state.rs` explains the rows. Both towers' heaters share the stack that a refinery in Detroit has for them. Held against the tests of that
//!   stack they burn nearly twice as much for each barrel, and FORL does not know why (RC-33.66).
//! - **The refinery burns its own gas** in eleven heaters and raises steam with the rest: `state/own_gas.rs` explains the rows (RC-33.70). `SULFUR` makes liquid
//!   sulfur of what the solvent washed out of its gases (RC-60).
//! - **The naphtha's hydrotreater** works on a copy of what the reformer gets: `state/naphtha_treater.rs` explains the rows (RC-33.72).
//! - **Eight machines move the gas:** `state/gas_machines.rs` explains the rows (RC-33.74).
//! - **Twenty-two pumps lift the liquids:** `state/pumps.rs` explains the rows (RC-33.75, RC-33.77).
//! - **A cooling tower** takes the heat of every condenser and cooler that water can cool: `state/cooling.rs` explains the rows (RC-33.78).
//! - **A loop of propane** cools the two places that water cannot: `state/cold.rs` explains the rows (RC-33.83).
//! - **The crude's butane** lies in the liquid, though the books price it as a gas: they know no liquid butane.
//! - **The catalyst's flow** follows from the heat that the riser takes up. For the plant in Burgas the same sum gives 8.78 kg for a kilogram of oil on
//!   average where the plant says 8.57 (`tests/cracker_unit.rs`).
//! - **A source that starts with `table:`** is a column of a file in `tests/fixtures/plant`, in the row of the run that the header names.
//!   `refinery_weather.tsv` has one row for each hour.
//! - **The crude tower's size is a copy.** It is as wide as three towers that stand would be for this much crude, and as tall as one of them with this
//!   many trays: `forl_flowsheet::width`. A flooding law on the trays of this file gives nearly the same width, but it failed on real towers in the form
//!   in which it was to be judged (RC-33.64). No source was found that prints a vacuum tower's size together with what it takes in, so that one has none.
//! - **`surface_tension`** of a tray's liquid comes from the same published law that the flooding law asks for.
//! - **Reactors and circuits keep their size** from hour to hour. It is the one that the first hour's flows ask for.
//! - **Each hour is a steady state of its own.** Nothing between two hours is computed.
//!
//! numbers: published (tests/fixtures/plant, by way of `site`; the hourly flow of diesel and the pace of the cracker's runs are invented)

use super::Crew;
pub use super::site;

pub mod rows;

#[path = "gas_plant.rs"]
pub mod parting;

#[path = "naphtha_treater.rs"]
pub mod treating;

#[path = "own_gas.rs"]
pub mod burning;

#[path = "border.rs"]
pub mod bordering;
#[path = "cooling.rs"]
pub mod shedding;

#[path = "cold.rs"]
pub mod chilling;

#[path = "pumps.rs"]
pub mod lifting;
#[path = "gas_machines.rs"]
pub mod pushing;

mod tower;

mod flooding;

pub use site::refinery;

use forl_flowsheet::RunError;
use forl_flowsheet::crude_tower::{CrudeRun, CrudeTowerKernel};
use forl_flowsheet::gas_plant::kernel::GasPlantRun;
use forl_flowsheet::heaters::CRUDE_STACK;
use forl_flowsheet::network::ProcessStream;
use forl_flowsheet::train::Carrier;
use forl_flowsheet::width;
use forl_thermo_bridge::water::Saturation;
use forl_unitops::crude::cuts::{self, WATER_KG_M3};
use refinery::{Basis, ExampleError, FEEDS as LOOP_FEEDS, Site, joints, plant};
use rows::{JOINTS, Origin, Parts, Phases, Rows, feed_name, parts};
use site::deaerator::MAKE_UP_K;
use site::preheat::{self, BEFORE_THE_DESALTER, Leaves, Preheat, preheat};
use site::{Hour, Whole, border, cooling, desalter, gas_machines, own_gas, pumps, tonnes};
use std::fmt::Write;
use tower::{Heats, Names, Stream, columns, heats_in, places, stage, streams, total};

/// A date for the scene's clock.
pub const START: &str = "2026-01-01T00:00:00Z";
pub const HOURS: usize = 24;
pub const STEP_S: usize = 3_600;
pub const COLUMNS: &str = "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource";

const PARTING: tower::Origin = (Some(1), "model:forl_flowsheet::crude_tower");
const TRAIN: tower::Origin = (Some(1), "model:forl_flowsheet::train");
const TENSION: tower::Origin = (Some(1), "model:crates/forl-unitops/tests/flooding/mod.rs");
const WIDTH: &str = "1\tmodel:forl_flowsheet::width";
const COKING: Origin<'static> = (Some(1), "model:forl_flowsheet::coker");
const CRACKING: Origin<'static> = (Some(2), "model:forl_flowsheet::cracker");
/// The units before the loops, their level in `docs/twin.md` and what computes them.
pub const FRONT: [(&str, u8, &str); 9] = [
    ("TOWER", 1, "model:forl_flowsheet::crude_tower"),
    ("OVERHEAD", 1, "model:forl_flowsheet::drum"),
    ("DEHEXANIZER", 2, "model:forl_flowsheet::light_column"),
    ("DIESELS", 0, "invented:joints"),
    ("VACUUM", 1, "model:forl_flowsheet::crude_tower"),
    ("GASOILS", 0, "invented:joints"),
    ("COKER", 1, "model:forl_flowsheet::coker"),
    ("CRACKER", 2, "model:forl_flowsheet::cracker"),
    ("GASPLANT", 1, "model:forl_flowsheet::gas_plant"),
];
/// The feeds of the loops that still come from outside, by their place in `site/refinery`.
const STILL_FED: [usize; 3] = [1, 3, 4];

/// The units whose streams hold nothing but the crude.
const RUN: [&str; 4] = ["TOWER", "DIESELS", "VACUUM", "GASOILS"];
const RUNNING: Origin<'static> = (Some(1), "model:forl_assay::viscosity");
const NOTHING: tower::Origin = (None, "none");
const HOT: tower::Origin = (Some(1), "model:forl_unitops::crude::cuts::hot_density");
const LINE: tower::Origin = (
    Some(0),
    "invented:a straight line between the printed pressures, read as above the atmosphere's",
);
const EMPTIER_LINE: tower::Origin = (
    Some(0),
    "invented:a straight line between the printed pressures",
);
const CUT_POINTS: tower::Origin = (
    Some(0),
    "invented:the plant's cut points on this crude's curve",
);
const DRAWN: tower::Origin = (
    Some(0),
    "invented:the hour's share of what boils between the plant's cut points",
);
const PUMPED: tower::Origin = (
    Some(0),
    "invented:0.7 of vacuum-column/glitsch-3/heavy_pumparound for each kilogram of gas oil",
);
const AS_COLD: tower::Origin = (
    Some(0),
    "invented:as cold as the light pumparound comes back",
);
const FLASHED: tower::Origin = (
    None,
    "figure:vacuum-column/lujan-after/flash_zone_temperature",
);
const OUTDOORS: Origin<'static> = (Some(0), "invented:30 °C");
const TAP: Origin<'static> = (Some(0), "invented:15 °C");
/// How much water comes with the crude, is put in and stays there. Shares of the crude's volume are printed, and no page prints these tonnes, nor the crude's
/// together with its water.
const WATERED: Origin<'static> = (Some(1), "model:forl_archetype::site::desalter");
const SALT: Origin<'static> = (Some(1), "model:forl_unitops::desalter");
const NO_LOSS: Origin<'static> = (Some(0), "invented:no heat is lost");
const AS_IN_THE_RUN: Origin<'static> = (
    Some(0),
    "invented:as much steam for each tonne of oil as in the run",
);
const WARMER: Origin<'static> = (
    Some(0),
    "invented:100 °F above the drum, as its source assumes",
);

/// The side products and the pumparounds in the order of `crude::{SIDES, PUMPS}`. Only the diesel's flow changes.
const CRUDE_TOWER: Names = Names {
    unit: "TOWER",
    oil: "crude",
    before: ["TOWER/feed.", "TOWER/"],
    found: PARTING,
    hot: HOT,
    pressure: LINE,
    warmth: [
        (None, "figure:crude-column/radu/condenser_temperature"),
        (None, "figure:crude-column/radu-simulated/steam_temperature"),
        (None, "figure:crude-column/radu/feed_temperature"),
    ],
    flows: [
        (None, "figure:crude-column/radu/crude"),
        (None, "figure:crude-column/radu/steam"),
        CUT_POINTS,
    ],
    sides: &[
        (
            "kerosene",
            [
                CUT_POINTS,
                (None, "figure:crude-column/radu-simulated/kerosene_steam"),
            ],
        ),
        ("light_diesel", [CUT_POINTS, NOTHING]),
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
                CUT_POINTS,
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

const VACUUM_TOWER: Names = Names {
    unit: "VACUUM",
    oil: "residue",
    before: ["VACUUM/feed.", "VACUUM/"],
    found: PARTING,
    hot: HOT,
    pressure: EMPTIER_LINE,
    warmth: [AS_COLD, FLASHED, FLASHED],
    flows: [PARTING, NOTHING, NOTHING],
    sides: &[
        ("light_gas_oil", [CUT_POINTS, NOTHING]),
        ("heavy_gas_oil", [CUT_POINTS, NOTHING]),
    ],
    pumps: &[("heavy_gas_oil", PUMPED)],
};

/// What a scene may look for in vain.
pub const UNKNOWN: [(&str, &str); 24] = [
    (
        "PREHEAT/exchanger",
        "the size, how many shells it has, and how dirty it is",
    ),
    (
        "PREHEAT/desalter",
        "the size, the heat that it loses, its grid, and the salts of calcium and magnesium: the assays print only sodium",
    ),
    (
        "DESALTER/exchanger",
        "the size, how many shells it has, and how dirty it is",
    ),
    (
        "TOWER/tray",
        "how many passes the liquid takes, the weirs, and how many holes or valves",
    ),
    (
        "VACUUM/tray",
        "the diameter, and whether trays or packings stand there: these are stages in equilibrium",
    ),
    ("TOWER/heater", "tubes and burners"),
    ("VACUUM/heater", "tubes and burners, as at the other heater"),
    (
        "REFORMER/exchanger",
        "the size, and how many shells or plates it has",
    ),
    (
        "COKER/drum",
        "which of the drums fills, and for how long: the coke is an hour's average",
    ),
    ("COKER/heater", "tubes and burners"),
    ("CRACKER/heater", "tubes and burners"),
    ("CRACKER/riser", "the size, and how much catalyst it holds"),
    ("GASPLANT/absorber", STAGES),
    ("GASPLANT/reabsorber", STAGES),
    ("GASPLANT/desorber", STAGES),
    ("GASPLANT/stabilizer", STAGES),
    (
        "GASPLANT/drum",
        "the size, the water that it lets go, and how much of its heat is the compressor's work",
    ),
    (
        "GASPLANT/fractionator",
        "everything but what comes to it and what it lets go: no such tower is calculated",
    ),
    (
        "BOILERS",
        "how many there are, their size, and the power that their fans take",
    ),
    (
        "STEAM",
        "the pipes, and what the coolers of the cracker's products could raise",
    ),
    (
        "PUMPS",
        "their size, the pipes, how high the liquid goes, and the pumps inside the other units",
    ),
    (
        "COOLING/fans",
        "how many cells stand there, their size, the basin, and what keeps the water clean",
    ),
    (
        "COLD/machine",
        "its kind and size, how many steps it has with drums between them, and what of the cold goes back to a feed",
    ),
    (
        "NAPHTHATREATER/bed",
        "how large it is, its catalyst, and what the sulfur of the naphtha would take of the hydrogen",
    ),
];
const STAGES: &str =
    "the diameter, the height and what trays stand there: these are stages in equilibrium";

/// The diesel's flow over its usual one.
pub fn diesel_share(hour: usize) -> f64 {
    1.0 - 0.002 * hour as f64
}

fn front(name: &str) -> Origin<'static> {
    let row = FRONT.iter().find(|row| row.0 == name).unwrap();
    (Some(row.1), row.2)
}

/// The streams that leave the units before the loops, and where they go.
fn outlets() -> Vec<(&'static str, usize, &'static str)> {
    let links = site::LINKS.iter().map(|link| (link.0, link.1, link.2));
    let products = site::PRODUCTS.iter().map(|p| (p.1, p.2, "-"));
    let mut all: Vec<_> = links.chain(products).collect();
    all.sort_by_key(|outlet| (FRONT.iter().position(|row| row.0 == outlet.0), outlet.1));
    all
}

/// A stream inside a tower. `heat_content` counts from another zero than the `enthalpy` of the refinery's streams.
fn inner(rows: &mut Rows<'_>, s: &Stream) {
    let oil = total(&s.oil);
    let flow = (oil + s.water) / STEP_S as f64;
    rows.row(&s.name, "mass_flow", flow, "kg/s", s.flow);
    rows.row(&s.name, "gas_share", s.gas_share, "kg/kg", PARTING);
    rows.row(&s.name, "temperature", s.kelvin, "K", s.warmth);
    let line = if s.pascal.is_some_and(|pascal| pascal < 1e5) {
        EMPTIER_LINE
    } else {
        LINE
    };
    rows.known(&s.name, "pressure", s.pascal, "Pa", line);
    rows.row(&s.name, "heat_content", s.joule, "J", PARTING);
    rows.row(&s.name, "oil", oil, "kg", PARTING);
    rows.row(&s.name, "water", s.water, "kg", PARTING);
}

/// Leads the hot streams of a tower through the train. Each comes out of its exchanger as a stream of its own, and goes on to its cooler.
fn through_the_train(names: &Names, heats: &Heats<'_>, train: &Preheat, all: &mut Vec<Stream>) {
    let unit = names.unit;
    let own = preheat::ORDER.iter().zip(&train.warmed.exchangers);
    for (i, ((_, name, leaves), passed)) in own.enumerate().filter(|(_, one)| one.0.0 == unit) {
        let hot = if matches!(leaves, Leaves::Pumparound(_)) {
            format!("{unit}/{name}.hot")
        } else {
            format!("{unit}/{name}")
        };
        let hot = all.iter_mut().find(|s| s.name == hot).unwrap();
        assert_eq!(hot.kelvin, passed.hot_in_k, "{}", hot.name);
        let exchanger = format!("PREHEAT/exchanger.{}", i + 1);
        let goes = std::mem::replace(&mut hot.inside[1], exchanger.clone());
        let warm = Stream {
            name: format!("{unit}/{name}.warm"),
            outside: hot.outside,
            inside: [exchanger, goes],
            oil: hot.oil.clone(),
            water: hot.water,
            joule: heats.oil(&hot.oil, passed.hot_out_k, false),
            gas_share: 0.0,
            kelvin: passed.hot_out_k,
            pascal: None,
            flow: hot.flow,
            warmth: TRAIN,
        };
        all.push(warm);
    }
}

/// Where the brine warms the water that comes to the valve.
const BY_THE_BRINE: &str = "DESALTER/exchanger";

/// The crude on its way from the tank to its heater, and what each exchanger passes.
fn preheated(
    rows: &mut Rows<'_>,
    heats: &Heats<'_>,
    whole: &Whole<'_>,
    train: &Preheat,
) -> Vec<Stream> {
    let washed = &train.washed;
    let waters = &washed.waters;
    let count = preheat::ORDER.len();
    let mut places: Vec<_> = (1..=count)
        .map(|i| {
            (
                format!("PREHEAT/exchanger.{i}"),
                format!("PREHEAT/crude.{i}"),
            )
        })
        .collect();
    let desalted = "PREHEAT/crude.desalted".to_owned();
    places.insert(
        BEFORE_THE_DESALTER,
        ("PREHEAT/desalter".to_owned(), desalted),
    );
    places.insert(
        0,
        ("PREHEAT/mixer".to_owned(), "PREHEAT/crude.mixed".to_owned()),
    );
    let oil = &whole.tower.slices.kg_h;
    let none = vec![0.0; oil.len()];
    // Liquid water warms in the train by the train's own law.
    let stream = |name: String, inside: [String; 2], oil: &Vec<f64>, water: f64, kelvin: f64| {
        let warm = Carrier::water(water).joule_h(kelvin);
        Stream {
            name,
            outside: None,
            inside,
            oil: oil.clone(),
            water,
            joule: heats.oil(oil, kelvin, false) + warm,
            gas_share: 0.0,
            kelvin,
            pascal: None,
            flow: WATERED,
            warmth: TRAIN,
        }
    };
    let mut all = Vec::new();
    let (mut name, mut from) = ("PREHEAT/crude".to_owned(), "-".to_owned());
    let (mut kelvin, mut water) = (site::CRUDE_K, waters.own);
    let behind_k = std::iter::once(&train.mixed_k).chain(&train.warmed.behind_k);
    let next = places.into_iter().zip(behind_k);
    let next = next.map(|((place, leaves), behind_k)| (place, Some((leaves, *behind_k))));
    for (place, behind) in next.chain([("TOWER/heater".to_owned(), None)]) {
        all.push(stream(name, [from, place.clone()], oil, water, kelvin));
        let Some((leaves, behind_k)) = behind else {
            break;
        };
        water = match place.as_str() {
            "PREHEAT/mixer" => waters.arrives(),
            "PREHEAT/desalter" => waters.carried,
            _ => water,
        };
        (name, from, kelvin) = (leaves, place, behind_k);
    }
    all[0].warmth = OUTDOORS;
    let [first, second] = waters.wash;
    let water = [
        (
            "wash.1",
            ["-", "PREHEAT/mixer"],
            first,
            MAKE_UP_K,
            WATERED,
            TAP,
        ),
        (
            "wash.2",
            ["-", BY_THE_BRINE],
            second,
            MAKE_UP_K,
            WATERED,
            TAP,
        ),
        (
            "wash.warm",
            [BY_THE_BRINE, "PREHEAT/desalter"],
            second,
            washed.wash_k,
            WATERED,
            TRAIN,
        ),
        (
            "brine",
            ["PREHEAT/desalter", BY_THE_BRINE],
            waters.brine(),
            washed.kelvin,
            SALT,
            TRAIN,
        ),
        (
            "brine.cooled",
            [BY_THE_BRINE, "-"],
            waters.brine(),
            washed.brine_k,
            SALT,
            TRAIN,
        ),
    ];
    all.extend(
        water.map(|(name, inside, kg, kelvin, flow, warmth)| Stream {
            flow,
            warmth,
            ..stream(
                format!("DESALTER/{name}"),
                inside.map(str::to_owned),
                &none,
                kg,
                kelvin,
            )
        }),
    );
    for stream in &all {
        inner(rows, stream);
    }
    for (i, passed) in train.warmed.exchangers.iter().enumerate() {
        let place = format!("PREHEAT/exchanger.{}", i + 1);
        rows.row(&place, "heat_passed", passed.joule_h, "J", TRAIN);
    }
    rows.row("PREHEAT/desalter", "heat", 0.0, "J", NO_LOSS);
    rows.row(BY_THE_BRINE, "heat_passed", washed.joule_h, "J", TRAIN);
    let salt = desalter::salt(rows.basis, whole).expect("salt in the crude");
    let names = ["PREHEAT/crude", "PREHEAT/crude.desalted", "DESALTER/brine"];
    let kg = salt
        .iter()
        .flat_map(|salt| [salt.came, salt.stays, salt.leaves]);
    for (name, kg) in names.into_iter().zip(kg) {
        rows.row(name, "salt", kg, "kg", SALT);
    }
    all
}

/// All that a tower holds. `heater_j` is what its heater gives to the oil and to steam.
fn inside(
    rows: &mut Rows<'_>,
    names: &Names,
    (kernel, run): (&CrudeTowerKernel<'_>, &CrudeRun),
    train: &Preheat,
    heater_j: [f64; 2],
) -> Vec<Stream> {
    let given = &kernel.operation().tower;
    let (found, unit) = (&run.tower, names.unit);
    let heats = Heats::new(&run.slices, given.condenser_k);
    let mut all = streams(names, &heats, given, found);
    through_the_train(names, &heats, train, &mut all);
    // The feed comes out of the heater. What comes to it stands in the train, or in the other tower's bottom.
    all[0].inside[0] = format!("{unit}/heater");
    if unit == "VACUUM" {
        let steam = Stream {
            name: format!("{unit}/feed.steam"),
            outside: Some(["-", unit]),
            inside: ["-".to_owned(), format!("{unit}/heater")],
            oil: vec![0.0; run.slices.kg_h.len()],
            water: given.feed_steam_kg_h,
            joule: given.feed_steam_kg_h * heats.steam(given.feed_k),
            gas_share: 1.0,
            kelvin: given.feed_k,
            pascal: None,
            flow: PARTING,
            warmth: names.warmth[1],
        };
        all.insert(1, steam);
    }
    if unit == "TOWER" {
        // Its steam came as water, with the crude.
        all[0].flow = WATERED;
        let residue = all.iter_mut().find(|s| s.name == "TOWER/residue").unwrap();
        residue.inside[1] = "VACUUM/heater".to_owned();
    }
    for stream in &all {
        inner(rows, stream);
    }
    let heater = format!("{unit}/heater");
    rows.row(&heater, "heat", heater_j[0], "J", PARTING);
    rows.burns(&heater, CRUDE_STACK, heater_j[0] + heater_j[1]);
    for (place, joule, from) in heats_in(names, given, found) {
        let pump = place.replace("/cooler.", "/pump.");
        let warmed = preheat::ORDER
            .iter()
            .position(|(of, name, _)| format!("{of}/{name}") == pump);
        let (joule, from) = warmed.map_or((joule, from), |i| {
            (train.warmed.exchangers[i].joule_h + joule, TRAIN)
        });
        rows.row(&place, "heat", joule, "J", from);
    }
    let water = Saturation::at_temperature(joints::COOLED_K).unwrap();
    let above = |s: &Stream| {
        let cold = heats.oil(&s.oil, joints::COOLED_K, s.gas_share == 1.0);
        s.joule - cold - s.water * water.liquid_j_kg
    };
    let out = |s: &&Stream| s.outside.is_some_and(|ends| ends[1] == "-") && s.inside[1] == "-";
    let taken = -all.iter().filter(out).map(above).sum::<f64>();
    let place = format!("{unit}/product-coolers");
    rows.row(&place, "heat", taken, "J", PARTING);
    for (i, place) in places(names, given).iter().enumerate() {
        for (quantity, value, unit, from) in stage(names, &heats, found, i, STEP_S as f64) {
            rows.row(place, quantity, value, unit, from);
        }
        // The law wants liquid and vapor of one tray, and only the crude tower's chart was asked.
        if place.starts_with("TOWER/tray.") {
            let load = flooding::Load::of(&run.slices, &found.stages[i]);
            rows.row(place, "surface_tension", load.mn_m / 1e3, "N/m", TENSION);
        }
    }
    let moved = [
        "moved_to_the_gas",
        "moved_to_the_naphtha",
        "moved_behind_the_naphtha",
    ];
    for (quantity, kilograms) in moved.into_iter().zip(run.moved_kg) {
        rows.row(unit, quantity, kilograms, "kg", PARTING);
    }
    let sides = names.sides.iter().map(|side| side.0);
    let products = ["gas", "naphtha"]
        .into_iter()
        .chain(sides)
        .chain(["residue"]);
    for (product, handed) in products.zip(&run.handed_kg) {
        // A vacuum tower lets no naphtha go.
        let place = format!("{unit}/{product}");
        if all.iter().any(|stream| stream.name == place) {
            for (quantity, kilograms) in ["moved_in", "moved_out"].into_iter().zip(handed) {
                rows.row(&place, quantity, *kilograms, "kg", PARTING);
            }
        }
    }
    if let Some(residue) = all
        .iter()
        .find(|s| s.inside[1] == "VACUUM/heater" && s.name == "TOWER/residue")
    {
        rows.row("TOWER/residue", "heat_kept", above(residue), "J", PARTING);
    }
    all
}

/// Everything that comes to the units before the loops from outside.
fn feeds(rows: &mut Rows<'_>, whole: &Whole<'_>) {
    let [tower, vacuum] = [&whole.front.tower, &whole.front.vacuum]
        .map(|kernel| kernel.inner().operation().tower.steam_k);
    let blown =
        |quantity: &str| refinery::plant::plant("cracker/pashikanti", quantity) + site::ZERO_K;
    let [_, steam, _] = CRUDE_TOWER.warmth;
    for (name, to, inlet) in site::FEEDS {
        let (phases, warmth, flow) = match name {
            "crude" => (Phases::Known(site::CRUDE_K), OUTDOORS, CRUDE_TOWER.flows[0]),
            "tower steam" => (Phases::KnownGas(tower), steam, PARTING),
            // What the desalter leaves in the crude, as warm as the books take the crude.
            "crude water" => (Phases::Known(site::CRUDE_K), OUTDOORS, WATERED),
            "vacuum steam" => (Phases::KnownGas(vacuum), FLASHED, PARTING),
            "cracker air" => (
                Phases::KnownGas(blown("air_temperature")),
                (None, "figure:cracker/pashikanti/air_temperature"),
                CRACKING,
            ),
            "cracker steam" => (
                Phases::KnownGas(blown("steam_temperature")),
                (None, "figure:cracker/pashikanti/steam_temperature"),
                AS_IN_THE_RUN,
            ),
            other => unreachable!("a feed without an origin: {other}"),
        };
        let stream = &whole.feeds[&refinery::port(to, inlet)];
        rows.stream(&feed_name(name), stream, phases, warmth, None, flow);
    }
}

/// The units before the loops: what leaves each, its heat and work, and the places inside.
fn before(
    rows: &mut Rows<'_>,
    whole: &Whole<'_>,
    gas_plant: &GasPlantRun,
    superheat_j: f64,
    hour: usize,
) -> Vec<Inside> {
    let layout = &rows.basis.layout;
    let dehexanizer = whole.front.dehexanizer.inner();
    let parted = dehexanizer.evaluate_with_report(layout, &whole.inlets("DEHEXANIZER"), &[]);
    let parted = parted.unwrap();
    let (duty, settled) = (dehexanizer.duty(), &parted.settled);
    let hottest = settled.kelvin[settled.kelvin.len() - 1];
    let [top, bottom] = [
        "figure:dehexanizer/porvoo/top_pressure",
        "figure:dehexanizer/porvoo/bottom_pressure",
    ];
    let drum = whole.front.overhead.inner().drum();
    let plant = whole.front.gas_plant.inner().duty();
    let cracker = whole.front.cracker.inner().operation();
    let cold = joints::COOLED_K;
    feeds(rows, whole);
    for (from, index, _) in outlets() {
        let (phases, warmth, pressure) = match (from, index) {
            ("OVERHEAD", 0) => (
                Phases::Known(drum.kelvin),
                JOINTS,
                Some((drum.pascal, LINE)),
            ),
            ("OVERHEAD", _) => (
                Phases::KnownGas(drum.kelvin),
                JOINTS,
                Some((drum.pascal, LINE)),
            ),
            ("DEHEXANIZER", 0) => (
                Phases::Known(hottest),
                front(from),
                Some((duty.trays.bottom_pa, (None, bottom))),
            ),
            ("DEHEXANIZER", _) => (
                Phases::Known(settled.overhead.kelvin),
                front(from),
                Some((duty.trays.top_pa, (None, top))),
            ),
            ("GASPLANT", 0) => (
                Phases::KnownGas(gas_plant.washed.kelvin[0]),
                front(from),
                Some((plant.wash.pascal, parting::PRESSURES[1])),
            ),
            ("GASPLANT", 1) => (
                Phases::Known(gas_plant.run.stabilizer.kelvin[0]),
                front(from),
                Some((plant.stabilizer.pascal, parting::PRESSURES[3])),
            ),
            ("GASPLANT", 2) => (
                Phases::Known(plant.absorber.returns_k),
                parting::COOL[1],
                Some((plant.stabilizer.pascal, parting::PRESSURES[3])),
            ),
            ("GASPLANT", _) => (
                Phases::Known(cold),
                JOINTS,
                Some((plant.wash.pascal, parting::PRESSURES[1])),
            ),
            ("CRACKER", 3) => (Phases::KnownGas(cracker.flue_k), of_run("dilute_c"), None),
            ("TOWER" | "VACUUM" | "CRACKER", 0) | ("COKER", 1) => {
                (Phases::KnownGas(cold), JOINTS, None)
            }
            ("DIESELS" | "GASOILS", _) => (Phases::Liquid, JOINTS, None),
            _ => (Phases::Known(cold), JOINTS, None),
        };
        let stream = whole.outlet(from, index);
        let name = format!("{from}.{index}");
        rows.stream(&name, stream, phases, warmth, pressure, front(from));
        if RUN.contains(&from) {
            thickness(rows, &name, stream);
        }
    }
    for (name, _, _) in FRONT {
        let found = &whole.first.units[&refinery::id(name)];
        rows.row(name, "heat", found.heat_into_unit_j, "J", front(name));
        rows.row(name, "work", found.shaft_work_by_unit_j, "J", front(name));
    }

    let (tower, vacuum) = (whole.front.tower.inner(), whole.front.vacuum.inner());
    let train = preheat(whole).expect("a train between towers that have been solved");
    let heats = Heats::new(&whole.tower.slices, tower.operation().tower.condenser_k);
    let mut all = preheated(rows, &heats, whole, &train);
    let [[crude, _], [residue, _]] = train.heaters;
    all.extend(inside(
        rows,
        &CRUDE_TOWER,
        (tower, &whole.tower),
        &train,
        [crude, superheat_j],
    ));
    all.extend(inside(
        rows,
        &VACUUM_TOWER,
        (vacuum, &whole.vacuum),
        &train,
        [residue, 0.0],
    ));
    // The source counts the tray of the feed from below, and the file from the top.
    let given = [(None, top), (None, bottom), front("DEHEXANIZER")];
    let (trays, warming_j) = (&duty.trays, parted.warming_j);
    rows.column(
        "DEHEXANIZER",
        front("DEHEXANIZER"),
        given,
        trays,
        settled,
        warming_j,
    );
    coker(rows, whole);
    cracked(rows, whole, hour);
    let mut all: Vec<Inside> = all.into_iter().map(|s| (s.name, s.inside)).collect();
    all.extend(parting::write(rows, whole, gas_plant));
    all
}

/// How thick an oil from the crude's towers runs, at 140 and at 210 °F, and the ends between which that lies.
fn thickness(rows: &mut Rows<'_>, name: &str, stream: &ProcessStream) {
    for (runs, kelvin) in site::runs(rows.basis, stream)
        .into_iter()
        .zip(["333K", "372K"])
    {
        for (end, value) in [
            ("", runs.map(|between| between.middle)),
            (".least", runs.map(|between| between.least)),
            (".most", runs.map(|between| between.most)),
        ] {
            let quantity = format!("viscosity_{kelvin}{end}");
            let m2_s = value.map(|mm2_s| mm2_s * 1e-6);
            rows.known(name, &quantity, m2_s, "m2/s", RUNNING);
        }
    }
}

/// A column of the table of the cracker's runs.
fn of_run(column: &'static str) -> Origin<'static> {
    let source = match column {
        "feed_c" => "table:cracker_runs.tsv/feed_c",
        "outlet_c" => "table:cracker_runs.tsv/outlet_c",
        "bed_c" => "table:cracker_runs.tsv/bed_c",
        "dilute_c" => "table:cracker_runs.tsv/dilute_c",
        other => unreachable!("not a temperature of a run: {other}"),
    };
    (None, source)
}

fn coker(rows: &mut Rows<'_>, whole: &Whole<'_>) {
    let o = whole.front.coker.inner().operation();
    let drum = "figure:coker/tulsa-refinery-1/drum_temperature_100F_below_feed";
    let cooler = o.outlet_k - 100.0 / 1.8;
    rows.row("COKER/heater", "temperature", o.outlet_k, "K", WARMER);
    rows.row("COKER/drum", "temperature", cooler, "K", (None, drum));
    let pascal = 1e5 * o.drum_barg + 101_325.0;
    let printed = (None, "figure:coker/tulsa-refinery-1/drum_pressure");
    rows.row("COKER/drum", "pressure", pascal, "Pa", printed);
    let residue = o.carbon_residue / 100.0;
    rows.row("COKER", "carbon_residue", residue, "kg/kg", COKING);
}

/// The cracker: the oil warmed, the riser, and the regenerator, whose bed is as hot as in the run.
fn cracked(rows: &mut Rows<'_>, whole: &Whole<'_>, hour: usize) {
    let o = whole.front.cracker.inner().operation();
    let bed_k = site::of_run(Some(hour), |run| run("bed_c")) + site::ZERO_K;
    let riser = site::riser(rows.basis, whole, bed_k);
    let kilograms = 1e3 * tonnes(rows.basis, &whole.inlets("CRACKER")[0]);
    let liquid = |kelvin| cuts::heat(kelvin, o.feed_gravity).liquid;
    let warmed = kilograms * (liquid(o.preheat_k) - liquid(joints::COOLED_K));
    let per_second = |kilograms: f64| kilograms / STEP_S as f64;
    for (place, kelvin, column) in [
        ("CRACKER/preheater", o.preheat_k, "feed_c"),
        ("CRACKER/riser@1", o.outlet_k, "outlet_c"),
        ("CRACKER/regenerator", bed_k, "bed_c"),
        ("CRACKER/above-the-bed", o.flue_k, "dilute_c"),
    ] {
        rows.row(place, "temperature", kelvin, "K", of_run(column));
    }
    for (place, quantity, value, unit) in [
        ("CRACKER/preheater", "heat", warmed, "J"),
        ("CRACKER/riser", "heat_from_catalyst", riser.all_j, "J"),
        ("CRACKER/riser", "heat_of_cracking", riser.cracking_j, "J"),
        (
            "CRACKER/riser",
            "catalyst_flow",
            per_second(riser.catalyst_kg),
            "kg/s",
        ),
        (
            "CRACKER/regenerator",
            "coke_burnt",
            per_second(riser.coke_kg),
            "kg/s",
        ),
    ] {
        rows.row(place, quantity, value, unit, CRACKING);
    }
}

/// A stream inside a unit, and between which places it runs.
type Inside = (String, [String; 2]);
type Solved = (String, Vec<Inside>);

fn hour(basis: &Basis, parts: &Parts, built: &Site, hour: usize) -> Result<Solved, String> {
    let given = Hour {
        diesel: diesel_share(hour),
        run: Some(hour),
        ..Hour::default()
    };
    let whole = site::run_in(basis, given, built).map_err(|error| told(hour, &error))?;
    let gas_plant = site::parted(basis, &whole);
    let own = own_gas::run(basis, &whole, &gas_plant).map_err(|error| told(hour, &error))?;
    let others = cooling::others_w(&whole, &own);
    let others = others.map_err(|error| format!("hour {hour}: the cooling water: {error:?}"))?;
    let lifted = pumps::run(basis, &whole, &own, others.iter().sum());
    let lifted = lifted.map_err(|error| format!("hour {hour}: the pumps: {error:?}"))?;
    let shed = cooling::run(&whole, &own, &lifted, hour);
    let shed = shed.map_err(|error| format!("hour {hour}: the cooling tower: {error:?}"))?;
    let taken = cooling::TAKEN.iter().zip(shed.heats_w);
    let taken: Vec<f64> = taken
        .filter(|(name, _)| ["TURBINE", "MACHINES"].contains(name))
        .map(|one| one.1)
        .collect();
    let mut rows = Rows {
        basis,
        parts,
        fuel: own.gas.fuel,
        time_s: hour * STEP_S,
        text: String::new(),
    };
    let streams = before(&mut rows, &whole, &gas_plant, own.steam.superheat_j(), hour);
    for which in STILL_FED {
        rows.feed(&whole.rest, which);
    }
    rows.behind(&whole.units, &whole.rest);
    burning::write(&mut rows, &whole, &gas_plant, &own);
    let mut reboilers = own.steam.condensed.iter();
    let last = reboilers.find(|one| one.0 == "DEHEXANIZER").unwrap().2;
    treating::write(&mut rows, &own.naphtha, last);
    let turned_w = own.steam.mains.watt();
    pushing::write(&mut rows, &own.pushed, turned_w);
    let moved_w: f64 = own.pushed.iter().map(gas_machines::Pushed::watt).sum();
    lifting::write(&mut rows, &lifted, [taken[0], taken[1]], turned_w - moved_w);
    let lifted_w: f64 = lifted.iter().map(pumps::Lifted::wire_w).sum();
    let left_w = turned_w - moved_w - lifted_w;
    shedding::write(&mut rows, &shed, left_w);
    chilling::write(&mut rows, &own.steam.cold, left_w - shed.fans_w);
    let border = border::run(basis, &whole, &own, &lifted, &shed);
    let border = border.map_err(|error| format!("hour {hour}: the border: {error:?}"))?;
    bordering::write(&mut rows, &border);
    Ok((rows.text, streams))
}

fn told(hour: usize, error: &RunError<ExampleError>) -> String {
    let code = error.refusal_code_with(ExampleError::refusal_code);
    format!("hour {hour}: refusal {code:?}: {error:?}")
}

/// Density at 60 °F and the ends of the boiling range of every oil, empty where nobody says.
fn oils(text: &mut String, basis: &Basis, parts: &Parts) {
    let crude = site::assay(basis);
    let known = |name: &str| -> [Option<f64>; 3] {
        let light = |gravity: f64| [Some(gravity * WATER_KG_M3), None, None];
        let of_crude = name.strip_prefix(crude.name());
        if let Some(number) = of_crude.and_then(|rest| rest.strip_prefix('-')) {
            let cut = crude.cuts()[number.parse::<usize>().unwrap()];
            return [
                Some(cut.gravity * WATER_KG_M3),
                Some(cut.from_c + site::ZERO_K),
                Some(cut.to_c + site::ZERO_K),
            ];
        }
        match name {
            "coker-naphtha" => light(forl_flowsheet::coker::GRAVITY[0]),
            "coker-gas-oil" => light(forl_flowsheet::coker::GRAVITY[1]),
            "cracked-gasoline" => light(forl_flowsheet::cracker::heat::GRAVITY[0]),
            "cycle-oils" => light(forl_flowsheet::cracker::heat::GRAVITY[1]),
            _ => [None; 3],
        }
    };
    for oil in &parts.oils {
        let cells = known(&oil.name).map(|x| x.map_or(String::new(), |x| x.to_string()));
        writeln!(text, "# oil\t{}\t{}", oil.name, cells.join("\t")).unwrap();
    }
}

/// The file with these hours of the day. The hours are independent, and each has a thread of its own.
pub fn state(hours: &[usize], crew: &impl Crew) -> Result<String, String> {
    let basis = site::basis();
    let parts = parts(&basis);
    let built = site::usual_size(&basis).map_err(|error| told(0, &error))?;
    let mut text = format!("# format\tforl.plant-state\t1\n# start\t{START}\n# step_s\t{STEP_S}\n");
    text.push_str("# place\t@\tshare of the length from the inlet\n");
    let dates = site::run_dates();
    for &hour in hours {
        let (time_s, share) = (hour * STEP_S, diesel_share(hour));
        writeln!(text, "# hour\t{time_s}\tTOWER.4\t{share:.3}").unwrap();
    }
    for &hour in hours {
        let time_s = hour * STEP_S;
        let [day, month, year] = [0, 1, 2].map(|i| dates[hour].split('.').nth(i).unwrap());
        writeln!(text, "# run\t{time_s}\tCRACKER\t{year}-{month}-{day}").unwrap();
    }
    for (molecule, atoms) in parts.molecules.iter().zip(&parts.atoms) {
        writeln!(text, "# component\t{}\t{atoms}", molecule.name).unwrap();
    }
    oils(&mut text, &basis, &parts);
    let loops = STILL_FED.map(|which| LOOP_FEEDS[which]);
    for (name, to, _) in site::FEEDS.into_iter().chain(loops) {
        writeln!(text, "# connect\t{}\t-\t{to}", feed_name(name)).unwrap();
    }
    let behind = rows::outlets().into_iter();
    let behind = behind.map(|(from, index, to, _)| (from, index, to));
    for (from, index, to) in outlets().into_iter().chain(behind) {
        let elsewhere = burning::burnt(from, index).or(treating::taken(from, index));
        let to = elsewhere.unwrap_or(to);
        writeln!(text, "# connect\t{from}.{index}\t{from}\t{to}").unwrap();
    }
    for (name, from, to) in burning::connects().into_iter().chain(treating::connects()) {
        writeln!(text, "# connect\t{name}\t{from}\t{to}").unwrap();
    }
    for (copy, stream) in treating::copies() {
        writeln!(text, "# copy\t{copy}\t{stream}").unwrap();
    }
    for (machine, stream) in pushing::pushes() {
        writeln!(text, "# pushes\t{machine}\t{stream}").unwrap();
    }
    for (pump, stream) in lifting::lifts() {
        writeln!(text, "# lifts\t{pump}\t{stream}").unwrap();
    }
    let vacuum = site::vacuum::TRAYS;
    let trays = columns(&CRUDE_TOWER, &site::crudes::tower(site::assay(&basis)));
    let trays = trays.into_iter().chain([("VACUUM/tray".into(), vacuum)]);
    for (name, trays) in trays.chain(parting::columns()) {
        writeln!(text, "# column\t{name}\t{trays}").unwrap();
    }
    let stands = width::size(
        site::crudes::kg_h() / 1e3,
        site::crudes::tower(site::assay(&basis)).trays,
    )
    .map_err(|error| format!("the crude tower's size: {error}"))?;
    for (place, quantity, metres) in [
        ("TOWER", "diameter", stands.diameter_m),
        ("TOWER", "height", stands.height_m),
        ("TOWER/tray", "distance", stands.tray_distance_m),
    ] {
        writeln!(text, "# size\t{place}\t{quantity}\t{metres}\tm\t{WIDTH}").unwrap();
    }

    let solved = crew.each(hours, |&i| hour(&basis, &parts, &built, i));
    let solved = solved.into_iter().collect::<Result<Vec<Solved>, _>>()?;
    for (name, [from, to]) in &solved[0].1 {
        writeln!(text, "# inside\t{name}\t{from}\t{to}").unwrap();
    }
    for (place, what) in UNKNOWN {
        writeln!(text, "# unknown\t{place}\t{what}").unwrap();
    }
    writeln!(text, "{COLUMNS}").unwrap();
    for (rows, _) in &solved {
        text.push_str(rows);
    }
    Ok(text)
}
