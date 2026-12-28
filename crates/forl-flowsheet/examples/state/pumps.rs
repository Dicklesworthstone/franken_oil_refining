//! The pumps that lift the refinery's liquids in the rows of `crude_state.rs` (RC-33.75, RC-33.77, RC-33.89).
//!
//! - **`PUMPS/amine`** and its like are one pump each. `shaft_power` is what the liquid's volume times its rise in pressure asks for over `efficiency`, and
//!   `power` what the motor draws for it from the wires. `head` is the rise in metres of this liquid.
//! - **`speed` and `stages`** are the choice with the best efficiency. FORL knows no real pump of a refinery with both.
//! - **`# lifts`** in the header names the stream that a pump lifts. Feed water, condensate and cooling water are no streams of the refinery's books: they
//!   know steam only as a heat. The pumps change no stream, because the books know no pressure. What a pump gives to its liquid ends in the cooling tower
//!   (`COOLING/PUMPS`), but for three: the boilers' own water keeps the work of `feed-water` and `condensate`, and propane takes that of `reformer-liquid`.
//! - **A pump stands still** in an hour in which nothing comes to it. Then its flow, powers, speed, stages and efficiencies are 0.
//! - **`PUMPS/cooling-water`** has two more rows: the heat that its water takes from the steam behind the turbine, and the work of the machines for gas that
//!   ends in it. What it takes from the coolers of the units stands under `COOLING`: `state/cooling.rs`.
//! - **`PUMPS power`** is the sum at the wires. `TURBINE power_after_pumps` is what the steam's turbine gives beyond it and beyond the machines for gas.
//!   No generator's loss is counted.

use super::burning::CONDENSED;
use super::rows::{Origin, Rows};
use super::site::pumps::{Lifted, tower_k};

const LIFTED: Origin<'static> = (Some(1), "model:forl_flowsheet::pumps");
const TURNED: Origin<'static> = (Some(1), "model:forl_flowsheet::steam_turbine");
const ATMOSPHERE: Origin<'static> = (Some(0), "invented:one atmosphere");
const LOSSES: Origin<'static> = (
    Some(0),
    "invented:the pressure of the unit behind it, and on the way the losses of crude-unit/dewania",
);
const TOWER: Origin<'static> = (Some(1), "model:forl_flowsheet::crude_tower");
const LINE: Origin<'static> = (
    Some(0),
    "invented:a straight line between the printed pressures of the tower",
);
const COLUMN: Origin<'static> = (Some(2), "model:forl_flowsheet::light_column");
const STRIPPER: Origin<'static> = (Some(1), "model:forl_flowsheet::naphtha_treater");
const BOILING: Origin<'static> = (
    Some(1),
    "model:crates/forl-flowsheet/examples/deaerator/mod.rs",
);

const fn figure(source: &'static str) -> Origin<'static> {
    (None, source)
}

const LOOP: Origin<'static> = figure("figure:hydrotreater/bandar-abbas/pressure");
const SWEETENED: Origin<'static> = figure("figure:amine-circuit/signalta-a/reboiler_pressure");

/// By how much a pump at a tower raises the pressure.
const COPIED: Origin<'static> = (
    Some(0),
    "invented:the rise that the same service has in the unit designed for Taranto, unit-pump/ in the figures",
);

/// The stream that each pump lifts, and who gives the pressures at its ends.
const PUMPS: [(&str, Option<&str>, [Origin<'static>; 2]); 22] = [
    ("crude", Some("feed.crude"), [ATMOSPHERE, LOSSES]),
    ("crude-residue", Some("TOWER.6"), [TOWER, LOSSES]),
    ("vacuum-residue", Some("VACUUM.4"), [TOWER, LOSSES]),
    ("gas-oils", Some("GASOILS.0"), [TOWER, LOSSES]),
    ("diesels", Some("DIESELS.0"), [TOWER, LOSSES]),
    ("naphtha", Some("DEHEXANIZER.0"), [COLUMN, LOSSES]),
    (
        "treated-naphtha",
        Some("NAPHTHATREATER.0"),
        [STRIPPER, LOSSES],
    ),
    (
        "reformer-liquid",
        Some("REFSEP.0"),
        [
            figure("figure:reformer/pashikanti/separator_pressure"),
            figure("figure:reformer/pashikanti/second_recontactor_pressure"),
        ],
    ),
    ("amine", Some("REGENERATOR.0"), [SWEETENED, LOOP]),
    (
        "fuel-gas-amine",
        Some("GASREGENERATOR.0"),
        [
            SWEETENED,
            figure("figure:gas-plant/sun-2023/reabsorber_pressure"),
        ],
    ),
    (
        "cracked-gasoline",
        Some("CRACKER.1"),
        [
            figure("figure:compressor/sun-2023/suction_pressure"),
            figure("figure:gas-plant/sun-2023/absorber_pressure"),
        ],
    ),
    (
        "feed-water",
        None,
        [BOILING, figure("figure:cracker/trecate/steam_pressure")],
    ),
    ("condensate", None, [CONDENSED, BOILING]),
    ("cooling-water", None, [ATMOSPHERE, LIFTED]),
    ("tower-reflux", Some("TOWER/reflux"), [LINE, COPIED]),
    (
        "tower-top-pumparound",
        Some("TOWER/pump.naphtha.hot"),
        [LINE, COPIED],
    ),
    (
        "tower-middle-pumparound",
        Some("TOWER/pump.kerosene.hot"),
        [LINE, COPIED],
    ),
    (
        "tower-bottom-pumparound",
        Some("TOWER/pump.diesel.hot"),
        [LINE, COPIED],
    ),
    ("unstabilized-naphtha", Some("OVERHEAD.0"), [LINE, COPIED]),
    ("kerosene", Some("TOWER.2"), [LINE, COPIED]),
    ("vacuum-reflux", Some("VACUUM/reflux"), [LINE, COPIED]),
    (
        "vacuum-pumparound",
        Some("VACUUM/pump.heavy_gas_oil.hot"),
        [LINE, COPIED],
    ),
];

/// Which stream each pump lifts, for the header.
pub fn lifts() -> Vec<(String, &'static str)> {
    let each = PUMPS.iter();
    each.filter_map(|(name, stream, _)| stream.map(|s| (format!("PUMPS/{name}"), s)))
        .collect()
}

/// `cooled_w` is the heat of the condenser and what the machines leave for the water, `left_w` what the turbine gives beyond the machines for gas.
pub fn write(rows: &mut Rows<'_>, pumps: &[Lifted], cooled_w: [f64; 2], left_w: f64) {
    assert_eq!(pumps.len(), PUMPS.len());
    for (one, (name, _, [low, high])) in pumps.iter().zip(PUMPS) {
        assert_eq!(one.name, name);
        let place = format!("PUMPS/{name}");
        let pump = one.driven.map(|driven| driven.pump);
        for (quantity, value, unit, origin) in [
            ("mass_flow", one.lift.kg_s, "kg/s", LIFTED),
            ("density", one.lift.kg_m3, "kg/m3", LIFTED),
            ("pressure_before", one.lift.pascal[0], "Pa", low),
            ("pressure_behind", one.lift.pascal[1], "Pa", high),
            ("head", one.lift.head_m(), "m", LIFTED),
            (
                "speed",
                pump.map_or(0.0, |pump| pump.speed / 60.0),
                "1/s",
                LIFTED,
            ),
            (
                "stages",
                pump.map_or(0.0, |pump| pump.stages as f64),
                "1",
                LIFTED,
            ),
            (
                "efficiency",
                pump.map_or(0.0, |pump| pump.efficiency),
                "1",
                LIFTED,
            ),
            (
                "motor_efficiency",
                one.driven.map_or(0.0, |driven| driven.motor),
                "1",
                LIFTED,
            ),
            ("shaft_power", one.shaft_w(), "W", LIFTED),
            ("power", one.wire_w(), "W", LIFTED),
        ] {
            rows.row(&place, quantity, value, unit, origin);
        }
    }
    let place = "PUMPS/cooling-water";
    for (quantity, kelvin, source) in [
        (
            "temperature_before",
            tower_k()[0],
            "figure:pumps/netl-b1a/cold_water",
        ),
        (
            "temperature_warmed",
            tower_k()[1],
            "figure:pumps/netl-b1a/hot_water",
        ),
    ] {
        rows.row(place, quantity, kelvin, "K", figure(source));
    }
    for (quantity, watt) in ["from_condenser", "from_coolers"].into_iter().zip(cooled_w) {
        rows.row(place, quantity, watt, "W", LIFTED);
    }
    let all: f64 = pumps.iter().map(Lifted::wire_w).sum();
    rows.row("PUMPS", "power", all, "W", LIFTED);
    rows.row("TURBINE", "power_after_pumps", left_w - all, "W", TURNED);
}
