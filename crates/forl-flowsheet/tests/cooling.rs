//! Who cools FORL's refinery, and what the fans of a cooling tower need (`src/fans.rs`, `crates/forl-archetype/src/site/cooling.rs`, RC-33.78).
//!
//! The rule was stamped by two outside authorities at 02:48:51 UTC on 2026-12-26, before a line of this was written. FORL's powers for three judges were
//! stamped at 03:01:10 UTC, before any of theirs was read: `cooling_fans_foretold.tsv` holds them, copied from the stamped file. The law behind them was a
//! fan as good as an energy code asks for at the code's rating point, whose power falls with the cube of its speed. It failed in all three places, so it
//! stands here and not in the library.
//!
//! One judgment had less to say than the rule thought: before the rule was stamped, the number of digits of twelve of the measured powers had been seen, and
//! they alone decided that the first judgment would fail. Nobody noticed until the forecast was written.
//!
//! `scripts/plant/cooling_reference.py` is the second calculation, for the judges and for the refinery's tower in all hours of a day, and
//! `scripts/plant/check_state.py` closes the books of every hour. Lines that begin with `number`, `verdict` or `told` go into the log of
//! `scripts/e2e/rc_33_cooling.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::site::cooling::{
    self, CELLS, Cooled, HARDEST_W, TAKEN, Uncooled, Weather, fans, heats_w, in_air, others_w,
    weather,
};
use crude_state::site::own_gas::{FIRES, HOUR_S, OwnGas};
use crude_state::site::pumps::{self, in_the_tower_w, tower_k, water_kg_s};
use crude_state::site::refinery::{Basis, id, plant::plant};
use crude_state::site::{self, Whole, ZERO_K, own_gas, tonnes};
use forl_flowsheet::air_cooler::{self, AirCooler, CoolerInlet};
use forl_flowsheet::cooling_tower::{ALMERIA, CoolingTower, TowerError, TowerInlet};
use forl_flowsheet::fans::{ALMERIA as SLOWER, Fans};
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::moist_air::{Fill, MoistAir};
use forl_flowsheet::network::tube::{Fins, LiquidWater};
use forl_flowsheet::network::water::Saturation;
use forl_flowsheet::pumps::{GRAVITY, INDEX_40, Lift, motor};
use std::sync::{LazyLock, OnceLock};

const FORETOLD: &str = include_str!("../../../tests/fixtures/plant/cooling_fans_foretold.tsv");
const LATER: &str = include_str!("../../../tests/fixtures/plant/cooling_tower_later.tsv");
const POWER: &str = include_str!("../../../tests/fixtures/plant/cooling_power_runs.tsv");
/// As the rule has it: of a number.
const CLOSE: f64 = 1e-3;
/// A gallon in the USA is 231 cubic inches, and a horsepower 550 foot-pounds in a second. In m³/s and W.
const GALLON_A_MINUTE: f64 = 231.0 * 0.0254 * 0.0254 * 0.0254 / 60.0;
const HORSEPOWER: f64 = 550.0 * 0.3048 * 0.453_592_37 * 9.806_65;
const SEA_LEVEL: f64 = 101_325.0;
const FULL_HERTZ: f64 = 50.0;
/// The pilot tower's law without its limits. The forecast went by it: in the air of the power plants the pilot would get 1.9 kg/s of water, where the law
/// was fitted from 2.16 on.
const ANYWHERE: Fill = Fill {
    water_kg_s: [1e-3, 1e3],
    dry_air_kg_s: [1e-3, 1e3],
    ..ALMERIA
};
const NETL: [&str; 21] = [
    "b1a", "b1b", "b4a", "b4b", "b5a", "b5b", "b5b-q", "b11b.90", "b11b.95", "b12b.90", "b12b.95",
    "b31a", "b31b.90", "b31b.95", "b32a", "b32b.90", "b32b.95", "b11b.99", "b12b.99", "b31b.97",
    "b32b.97",
];

static AIR: LazyLock<MoistAir> =
    LazyLock::new(|| MoistAir::new(&GasData::gri30().unwrap(), SEA_LEVEL).unwrap());

/// Where a rising function comes to zero.
fn zero([mut low, mut high]: [f64; 2], at: impl Fn(f64) -> f64) -> f64 {
    assert!(at(low) < 0.0 && at(high) > 0.0);
    for _ in 0..60 {
        let middle = f64::midpoint(low, high);
        if at(middle) < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    f64::midpoint(low, high)
}

fn fahrenheit(case: &str, quantity: &str) -> f64 {
    (plant(case, quantity) - 32.0) / 1.8 + ZERO_K
}

fn density(kelvin: f64) -> f64 {
    Saturation::at_temperature(kelvin).unwrap().liquid_kg_m3
}

/// Heat for a kilogram of water, J, by the record that the tower goes by.
fn warmth(warm_k: f64, cold_k: f64) -> f64 {
    AIR.liquid(warm_k).unwrap() - AIR.liquid(cold_k).unwrap()
}

/// Air with this wet bulb that holds half of the water that it can hold.
fn half_full(air: MoistAir, bulb_k: f64) -> f64 {
    holding(air, 0.5, bulb_k)
}

/// Air with this wet bulb that holds this share of the water that it can hold.
fn holding(air: MoistAir, share: f64, bulb_k: f64) -> f64 {
    zero([bulb_k + 0.01, bulb_k + 30.0], |kelvin| {
        let humidity = air.humidity(kelvin, share).unwrap();
        air.wet_bulb(kelvin, humidity).unwrap() - bulb_k
    })
}

/// Water for a kilogram of dry air with which it leaves this cold, and the share of it that evaporates.
fn water_for_air(
    air: MoistAir,
    [warm_k, cold_k]: [f64; 2],
    air_k: f64,
    relative_humidity: f64,
) -> [f64; 2] {
    let tower = CoolingTower {
        air,
        fill: ANYWHERE,
    };
    let most = TowerInlet {
        warm_k,
        water_kg_s: 1.0,
        air_k,
        relative_humidity,
        dry_air_kg_s: 5.0,
    };
    let (dry_air_kg_s, leaves) = tower.cool_to(&most, cold_k).unwrap();
    [1.0 / dry_air_kg_s, leaves.evaporated_kg_s]
}

/// The two fans at the code's rating points.
struct Rated {
    /// Work of the tower's shaft for a kilogram of dry air, J.
    for_air: f64,
    /// At the shafts, with all of the air that each fan moves, W.
    tower_w: f64,
    cooler_w: f64,
}

static RATED: LazyLock<Rated> = LazyLock::new(|| {
    let ends = ["hot_water", "cold_water"];
    let code = "fans/code-tower";
    let [warm_k, cold_k] = ends.map(|end| fahrenheit(code, end));
    let air_k = half_full(*AIR, fahrenheit(code, "wet_bulb"));
    let [ratio, _] = water_for_air(*AIR, [warm_k, cold_k], air_k, 0.5);
    let for_water = |code: &str, warm_k: f64| {
        HORSEPOWER / (plant(code, "flow_for_power") * GALLON_A_MINUTE * density(warm_k))
    };
    let for_air = for_water(code, warm_k) * ratio;
    let curve = ["air_square", "air_linear", "air_constant"].map(|q| plant("tower/almeria", q));
    let full = (curve[0] * FULL_HERTZ + curve[1]) * FULL_HERTZ + curve[2];

    let code = "fans/code-cooler";
    let [warm_k, cold_k] = ends.map(|end| fahrenheit(code, end));
    let own = |quantity| plant("air_cooler/almeria", quantity);
    let cooler = AirCooler {
        air: *AIR,
        inner_m: own("inner_diameter") / 1e3,
        tubes: own("tubes") as u32,
        rows: own("passes") as u32,
        length_m: own("length"),
        // For this one point the law is stretched beyond the air that it was fitted to.
        fins: Fins {
            water_kg_s: [1e-3, 1e3],
            air_kg_s: [1e-3, 1e3],
            ..air_cooler::ALMERIA
        },
    };
    let water = zero([1.5, 30.0], |water_kg_s| {
        let inlet = CoolerInlet {
            warm_k,
            water_kg_s,
            water_pa: plant("condenser/almeria", "water_pressure") * 1e5,
            air_k: fahrenheit(code, "dry_bulb"),
            air_kg_s: air_cooler::ALMERIA.full_kg_s,
        };
        cooler.run(&inlet).unwrap().cold_k - cold_k
    });
    Rated {
        for_air,
        tower_w: for_air * full,
        cooler_w: for_water(code, warm_k) * water,
    }
});

fn from_wires(shaft_w: f64) -> f64 {
    shaft_w / motor(shaft_w).unwrap()
}

/// A state of the pilot plant: the row, how fast both fans turn, as a share, and what they took together, kW.
type State = (usize, [f64; 2], f64);

/// The dataset has one row twice.
static STATES: LazyLock<Vec<State>> = LazyLock::new(|| {
    let cells = |line: &'static str| line.split('\t').collect::<Vec<_>>();
    let taken: Vec<f64> = POWER
        .lines()
        .skip(1)
        .map(|line| cells(line)[1].parse().unwrap())
        .collect();
    let rows = LATER.lines().skip(1).map(cells);
    let states = rows.zip(taken).map(|(row, kilowatt)| {
        let speeds = [6, 11].map(|i| row[i].parse::<f64>().unwrap() / 100.0);
        (row[1].parse().unwrap(), speeds, kilowatt)
    });
    states.filter(|state| state.0 != 15).collect()
});

/// The fan of a great tower, kW from the wires, and the share of the water that evaporates.
fn great(heat_w: f64, ends: [f64; 2], air_k: f64, relative_humidity: f64) -> [f64; 2] {
    let [ratio, evaporated] = water_for_air(*AIR, ends, air_k, relative_humidity);
    let water = heat_w / warmth(ends[0], ends[1]);
    [from_wires(RATED.for_air * water / ratio) / 1e3, evaporated]
}

/// FORL's number for each row of the stamped table.
fn ours() -> Vec<(String, &'static str, f64)> {
    let mut rows = vec![
        ("rating".into(), "tower_shaft_w", RATED.tower_w),
        ("rating".into(), "cooler_shaft_w", RATED.cooler_w),
    ];
    for (row, speeds, _) in &*STATES {
        let fan = |shaft_w: f64, speed: f64| from_wires(shaft_w) * speed * speed * speed / 1e3;
        let tower = fan(RATED.tower_w, speeds[0]);
        let both = tower + fan(RATED.cooler_w, speeds[1]);
        rows.push((format!("almeria-{row:02}"), "Ce_cc", both));
        rows.push((format!("almeria-{row:02}"), "tower_fan", tower));
    }
    let site = "cooling-water/netl";
    // The coldest water that the site's rule gives, and 20 °F above it.
    let cold_k = fahrenheit(site, "cold_water");
    let ends = [cold_k + plant(site, "range") / 1.8, cold_k];
    let [air_k, bulb_k] = ["dry_bulb", "wet_bulb"].map(|bulb| fahrenheit(site, bulb));
    let relative = zero([0.1, 1.0], |relative| {
        let humidity = AIR.humidity(air_k, relative).unwrap();
        AIR.wet_bulb(air_k, humidity).unwrap() - bulb_k
    });
    for name in NETL {
        let load = plant(&format!("pumps/netl-{name}"), "tower_load") * 1e9 / HOUR_S;
        let [kilowatt, _] = great(load, ends, air_k, relative);
        rows.push((format!("netl-{name}"), "tower_fans_kw", kilowatt));
    }
    let site = |quantity: &str| plant("cooling-water/taranto-new-unit", quantity);
    let ends = ["hot_water", "cold_water"].map(|end| site(end) + ZERO_K);
    // A calorie of steam tables.
    let load = site("load") * 1e9 * 4.186_8 / HOUR_S;
    let [fan, _] = great(load, ends, half_full(*AIR, site("wet_bulb") + ZERO_K), 0.5);
    let dense = density(ends[1]);
    let lift = Lift {
        kg_s: site("pump_flow") / HOUR_S * dense,
        kg_m3: dense,
        pascal: [0.0, site("pump_head") * dense * GRAVITY],
    };
    let pump = lift.lifted(INDEX_40).unwrap().unwrap().wire_w / 1e3;
    for (quantity, kilowatt) in [
        ("one_pump_kw", pump),
        ("fan_kw", fan),
        ("acqua_torre_kw", 2.0 * pump + fan),
        ("with_one_pump_kw", pump + fan),
    ] {
        rows.push(("taranto".into(), quantity, kilowatt));
    }
    rows
}

/// Case, quantity, FORL's number and the rival's.
type Row = (&'static str, &'static str, f64, Option<f64>);

fn foretold() -> Vec<Row> {
    let row = |line: &'static str| {
        let cells: Vec<_> = line.split('\t').collect();
        (
            cells[0],
            cells[1],
            cells[2].parse().unwrap(),
            cells[3].parse().ok(),
        )
    };
    FORETOLD.lines().skip(1).map(row).collect()
}

/// Every stamped number comes out of FORL's tower, cooler, motors and pumps. Python made the stamped ones.
#[test]
fn forls_code_gives_what_was_stamped() {
    let (stamped, ours) = (foretold(), ours());
    assert_eq!((stamped.len(), ours.len()), (73, 73));
    let mut widest = 0.0_f64;
    for ((case, quantity, said, _), (own_case, own_quantity, found)) in stamped.iter().zip(&ours) {
        assert_eq!((*case, quantity), (own_case.as_str(), own_quantity));
        // The table has four decimals.
        let apart = (found - said).abs() - 5e-5;
        assert!(apart <= CLOSE * said, "{case} {quantity} {found} {said}");
        widest = widest.max(apart / said);
    }
    println!("told 73 numbers, at most {widest:.1e} apart from the stamped ones where {CLOSE:.0e}");
}

fn holds(yes: bool) -> &'static str {
    if yes { "holds" } else { "fails" }
}

fn rms(values: impl Iterator<Item = f64>) -> f64 {
    let (count, sum) = values.fold((0.0, 0.0), |(n, sum), v| (n + 1.0, sum + v * v));
    (sum / count).sqrt()
}

/// Judgments 1 to 5, on the stamped numbers.
#[test]
fn the_judgments() {
    let stamped = foretold();
    let of = |case: &str, quantity: &str| {
        let row = stamped
            .iter()
            .find(|row| (row.0, row.1) == (case, quantity));
        let row = row.unwrap();
        [row.2, row.3.unwrap_or(f64::NAN)]
    };
    for (row, [tower, cooler], measured) in &*STATES {
        let [forl, rival] = of(&format!("almeria-{row:02}"), "Ce_cc");
        println!(
            "number almeria-{row:02} tower's fan at {:.1} and cooler's at {:.1} in 100: {forl:.3} kW, measured {measured:.3} ({:+.0} in 100), the rival {rival:.2}",
            100.0 * tower,
            100.0 * cooler,
            100.0 * (forl / measured - 1.0)
        );
    }
    // Misses in kW, over the size of the measured powers.
    let measure = |which: usize, alone: bool| {
        let some = || STATES.iter().filter(move |one| !alone || one.1[1] == 0.0);
        let miss = some().map(|one| of(&format!("almeria-{:02}", one.0), "Ce_cc")[which] - one.2);
        100.0 * rms(miss) / rms(some().map(|one| one.2))
    };
    let [both, alone] = [false, true].map(|alone| [0, 1].map(|which| measure(which, alone)));
    println!(
        "verdict both_fans {}: {:.2} in 100 over {} states where 20",
        holds(both[0] <= 20.0),
        both[0],
        STATES.len()
    );
    println!(
        "verdict towers_fan {}: {:.2} in 100 over 5 states where 20, the rival {:.2}",
        holds(alone[0] <= 20.0),
        alone[0],
        alone[1]
    );
    println!(
        "verdict beside_the_rival {}: {:.2} against {:.2}",
        holds(both[0] < both[1]),
        both[0],
        both[1]
    );
    let plants = |which: usize| {
        let miss = NETL.iter().map(|name| {
            let printed = plant(&format!("pumps/netl-{name}"), "tower_fans");
            of(&format!("netl-{name}"), "tower_fans_kw")[which] / printed - 1.0
        });
        100.0 * rms(miss)
    };
    let [netl, rivals_netl] = [0, 1].map(plants);
    println!(
        "verdict power_plants {}: {netl:.2} in 100 over 21 plants where 20, the rival {rivals_netl:.2}",
        holds(netl <= 20.0)
    );
    let listed = plant("cooling-water/taranto-new-unit", "power");
    let [taranto, rivals_taranto] =
        of("taranto", "acqua_torre_kw").map(|said| 100.0 * (said / listed - 1.0));
    let [with_one, _] = of("taranto", "with_one_pump_kw").map(|said| 100.0 * (said / listed - 1.0));
    println!(
        "verdict taranto {}: {taranto:+.2} in 100 of {listed} kW where 15, the rival {rivals_taranto:+.2}, with one pump {with_one:+.2}",
        holds(taranto.abs() <= 15.0)
    );
    // As they fell on 26 December 2026. A change of a law must not turn a verdict in silence.
    let found = [
        both[0],
        both[1],
        alone[0],
        alone[1],
        netl,
        rivals_netl,
        taranto,
        rivals_taranto,
    ];
    let fell = [123.36, 247.06, 61.84, 452.10, 490.68, 262.20, 76.29, 79.37];
    for (found, fell) in found.into_iter().zip(fell) {
        assert!((found - fell).abs() < 0.01, "{found} {fell}");
    }
}

/// Four numbers fitted to the 23 states after they had been read. Only the first power is in the library.
#[test]
fn how_the_pilots_fans_slow_down() {
    let fitted = [1.9186, 6.3194, SLOWER, 2.6116];
    let power = |of: [f64; 4], [tower, cooler]: [f64; 2]| {
        of[0] * tower.powf(of[2]) + of[1] * cooler.powf(of[3])
    };
    let miss = |of: [f64; 4]| 100.0 * rms(STATES.iter().map(|one| power(of, one.1) / one.2 - 1.0));
    let best = miss(fitted);
    for i in 0..4 {
        for step in [0.99, 1.01] {
            let mut other = fitted;
            other[i] *= step;
            assert!(miss(other) > best, "{i} {step}");
        }
    }
    // The best that two cubes can do.
    let cubes = miss([6.9996, 7.0349, 3.0, 3.0]);
    let fastest = STATES.iter().map(|one| one.1[0]).fold(0.0, f64::max);
    println!(
        "told the pilot's fans take {:.2} kW of the tower's speed to the power {SLOWER} and {:.2} of the cooler's to {}: {best:.2} in 100 where two cubes miss by {cubes:.1}. The tower's fan never turned faster than {:.1} in 100",
        fitted[0],
        fitted[1],
        fitted[3],
        100.0 * fastest
    );
    assert!((best - 6.04).abs() < 0.01 && (cubes - 34.72).abs() < 0.01);
    assert!((0.86..0.88).contains(&fastest), "{fastest}");
}

/// What the rule wants told and not judged.
#[test]
fn told_beside_the_judgments() {
    // The other motor on the meter for everything: the pump that keeps the water going.
    let rest: Vec<f64> = POWER
        .lines()
        .skip(1)
        .map(|line| line.split('\t').map(|cell| cell.parse::<f64>().unwrap()))
        .map(|mut row| {
            let [_, fans, all] = [(); 3].map(|()| row.next().unwrap());
            all - fans
        })
        .collect();
    let [least, most] = [f64::min, f64::max].map(|pick| rest.iter().copied().reduce(pick).unwrap());
    println!(
        "told beside the fans {least:.2} to {most:.2} kW are left of Almería's total, for the pump and all else"
    );

    // The rule of thumb and Poppe.
    let netl = |quantity: &str| plant("cooling-water/netl", quantity);
    let cold_k = fahrenheit("cooling-water/netl", "cold_water");
    let ends = [cold_k + netl("range") / 1.8, cold_k];
    let [air_k, bulb_k] =
        ["dry_bulb", "wet_bulb"].map(|bulb| fahrenheit("cooling-water/netl", bulb));
    let share = zero([0.1, 1.0], |share| {
        AIR.wet_bulb(air_k, AIR.humidity(air_k, share).unwrap())
            .unwrap()
            - bulb_k
    });
    let [_, evaporated] = water_for_air(*AIR, ends, air_k, share);
    let thumb = netl("evaporation") * netl("range") / 10.0;
    let taranto = |quantity: &str| plant("cooling-water/taranto-new-unit", quantity);
    let ends = ["hot_water", "cold_water"].map(|end| taranto(end) + ZERO_K);
    let summer_k = half_full(*AIR, taranto("wet_bulb") + ZERO_K);
    let [_, warm] = water_for_air(*AIR, ends, summer_k, 0.5);
    let (.., cooled) = settled();
    let [cold_k, warm_k] = tower_k();
    println!(
        "told of the water evaporate, in 100: in NETL's plants {:.2} where its rule says {thumb:.2}, in Taranto's {:.2} where the document says {:.2}, in FORL's in its first hour {:.2} where NETL's rule says {:.2}",
        100.0 * evaporated,
        100.0 * warm,
        taranto("evaporation"),
        100.0 * cooled.evaporated_kg_s / cooled.water_kg_s,
        netl("evaporation") * (warm_k - cold_k) * 1.8 / 10.0
    );

    // The code gives the wet bulb and not how moist the air is, and it speaks of the sea's level.
    let code = "fans/code-tower";
    let ends = ["hot_water", "cold_water"].map(|end| fahrenheit(code, end));
    let bulb_k = fahrenheit(code, "wet_bulb");
    let nws = |quantity: &str| plant("air/nws", quantity);
    let feet = plant("tower/almeria", "elevation") / 0.3048;
    let thinner = (1.0 - feet / nws("pressure_altitude")).powf(1.0 / nws("pressure_exponent"));
    let there = MoistAir::new(&GasData::gri30().unwrap(), thinner * SEA_LEVEL).unwrap();
    let shaft = |air: MoistAir, share: f64| {
        let [ratio, _] = water_for_air(air, ends, holding(air, share, bulb_k), share);
        let [stamped, _] = water_for_air(*AIR, ends, half_full(*AIR, bulb_k), 0.5);
        RATED.tower_w * ratio / stamped
    };
    let [dry, moist, thin] = [(*AIR, 0.2), (*AIR, 0.95), (there, 0.5)].map(|(a, s)| shaft(a, s));
    println!(
        "told the tower's rating point is {:.0} W at the shaft, {dry:.0} in air of the same wet bulb that holds a fifth of the water it can, {moist:.0} where it holds 95 in 100, and {thin:.0} in the thinner air of Almería, {:.0} hPa",
        RATED.tower_w,
        thinner * SEA_LEVEL / 100.0
    );
    for other in [dry, moist, thin] {
        assert!((other / RATED.tower_w - 1.0).abs() < 0.1, "{other}");
    }
}

/// A fan's power over its speed.
#[test]
fn a_fan_stands_still_or_turns() {
    let fans = Fans {
        full_w: 1e6,
        exponent: SLOWER,
    };
    assert_eq!(fans.power_w(0.0), Ok(0.0));
    assert_eq!(fans.power_w(1.0), Ok(1e6));
    let half = fans.power_w(0.5).unwrap();
    assert!((half / (1e6 * 0.5_f64.powf(SLOWER)) - 1.0).abs() < 1e-14);
    for speed in [-0.1, 1.1, f64::NAN] {
        assert_eq!(fans.power_w(speed), Err(TowerError::InvalidOperation));
    }
    for broken in [
        Fans {
            full_w: 0.0,
            ..fans
        },
        Fans {
            exponent: f64::NAN,
            ..fans
        },
    ] {
        assert_eq!(broken.power_w(0.5), Err(TowerError::InvalidOperation));
    }
    assert_eq!(TowerError::InvalidOperation.refusal_code(), Some(110));
}

/// `cool_to` finds the air with which `run` makes this cold water, and refuses what no air can do.
#[test]
fn the_air_for_a_wanted_cold_water() {
    let tower = CoolingTower {
        air: *AIR,
        fill: ALMERIA,
    };
    let most = TowerInlet {
        warm_k: 300.15,
        water_kg_s: 2.5,
        air_k: 280.0,
        relative_humidity: 0.7,
        dry_air_kg_s: 4.4,
    };
    let (dry_air_kg_s, leaves) = tower.cool_to(&most, 289.15).unwrap();
    assert!((ALMERIA.dry_air_kg_s[0]..4.4).contains(&dry_air_kg_s));
    let back = tower
        .run(&TowerInlet {
            dry_air_kg_s,
            ..most
        })
        .unwrap();
    assert!((back.cold_k - 289.15).abs() < 1e-6, "{back:?}");
    assert!((back.heat_w / leaves.heat_w - 1.0).abs() < 1e-6);
    // The water's heat and its weight, by the tower's own records.
    let left = most.water_kg_s - leaves.evaporated_kg_s;
    let lost = most.water_kg_s * AIR.liquid(300.15).unwrap() - left * AIR.liquid(289.15).unwrap();
    assert!((leaves.heat_w / lost - 1.0).abs() < 1e-9);

    // Damp warm air would have to be more than the fan can move, or can never do it.
    let damp = TowerInlet {
        air_k: 288.0,
        relative_humidity: 0.95,
        ..most
    };
    let refused = tower.cool_to(&damp, 289.15).unwrap_err();
    assert!(
        matches!(refused, TowerError::NoSuchAir { cold_k: 289.15, .. }),
        "{refused:?}"
    );
    assert_eq!(refused.refusal_code(), Some(106));
    // So little cooling takes less air than the fill's law covers.
    let refused = tower.cool_to(&most, 299.9).unwrap_err();
    assert!(
        matches!(refused, TowerError::NoSuchAir { .. }),
        "{refused:?}"
    );
    for cold_k in [260.0, 300.15, f64::NAN] {
        let refused = tower.cool_to(&most, cold_k).unwrap_err();
        assert_eq!(refused, TowerError::InvalidOperation);
    }
    // Too much water for the fill.
    let flood = TowerInlet {
        water_kg_s: 7.0,
        ..most
    };
    let refused = tower.cool_to(&flood, 289.15).unwrap_err();
    assert!(
        matches!(refused, TowerError::Gas(GasError::OutsideDomain { .. })),
        "{refused:?}"
    );
    assert_eq!(refused.refusal_code(), Some(106));
}

type Settled = (
    &'static Basis,
    Whole<'static>,
    OwnGas,
    [f64; TAKEN.len()],
    Cooled,
);

/// The usual hour, in the air of the day's first.
fn settled() -> &'static Settled {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static ALL: OnceLock<Settled> = OnceLock::new();
    ALL.get_or_init(|| {
        let basis = BASIS.get_or_init(site::basis);
        let whole = site::run(basis).expect("the refinery settles");
        let dry = site::parted(basis, &whole);
        let own = own_gas::run(basis, &whole, &dry).expect("it burns");
        let others = others_w(&whole, &own).unwrap();
        let lifted = pumps::run(basis, &whole, &own, others.iter().sum());
        let lifted = lifted.expect("the pumps lift");
        let heats = heats_w(others, in_the_tower_w(&lifted));
        let cooled = cooling::run(&whole, &own, &lifted, 0).expect("the tower cools");
        (basis, whole, own, heats, cooled)
    })
}

/// Judgment 6 in the usual hour. `check_state.py` does the same for every hour of a day.
#[test]
fn every_joule_has_a_taker() {
    let (basis, whole, own, heats, cooled) = settled();
    assert_eq!(heats, &cooled.heats_w);
    let all = cooled.heat_w();
    // The cooler of the heavy reformate has nothing left to do when its exchanger takes all.
    assert!(heats.iter().all(|heat| *heat >= 0.0), "{heats:?}");
    // The warming of the water, by the record that the pump's flow goes by.
    let [cold_k, warm_k] = tower_k();
    let [cold, warm] = [cold_k, warm_k].map(|kelvin| {
        let boiling = Saturation::at_temperature(kelvin).unwrap().pressure_pa;
        LiquidWater::at(kelvin, 1.001 * boiling).unwrap().j_kg
    });
    let gap = cooled.water_kg_s * (warm - cold) / all - 1.0;
    assert!(gap.abs() < 1e-9, "{gap:e}");
    // Dry air and water.
    let gap = cooled.dry_air_kg_s * (cooled.cell.water - cooled.humidity) - cooled.evaporated_kg_s;
    assert!(gap.abs() < 1e-9 * cooled.water_kg_s, "{gap:e}");
    let falls = cooled.water_kg_s - cooled.evaporated_kg_s;
    let lost =
        cooled.water_kg_s * AIR.liquid(warm_k).unwrap() - falls * AIR.liquid(cold_k).unwrap();
    let gap = cooled.taken_w / lost - 1.0;
    assert!(gap.abs() < 1e-9, "{gap:e}");
    // What evaporated is made up at the temperature of the cold water, and brings the heat of that.
    let brought = cooled.evaporated_kg_s * AIR.liquid(cold_k).unwrap();
    let records = (cooled.taken_w - brought) / all - 1.0;
    assert!(records.abs() < 5e-3, "{records}");

    // All that fires and steam give, less what every unit keeps, is the water's or has a name.
    let kept = |unit: &str| match whole.first.units.get(&id(unit)) {
        Some(one) => one.heat_into_unit_j as f64,
        None => whole.rest.unit(unit).heat_into_unit_j as f64,
    };
    let given: f64 = FIRES
        .iter()
        .zip(&own.fired)
        .map(|(fire, fired)| (fire.0, fired.given_j))
        .filter(|one| !["BOILERS", "SULFUR"].contains(&one.0))
        .map(|one| one.1)
        .sum();
    // The sulfur plant gives its heat to the boilers' water, and what steam warms there comes back with it.
    let steam: f64 = own.steam.condensed.iter().map(|one| one.1).sum();
    let steam = steam - own.sulfur.train.warmed_j.iter().sum::<f64>();
    // The unit for its tail gas takes steam too, and gives heat to this water itself (RC-68).
    let cleaned = &own.sulfur.cleaned;
    let steam = steam - cleaned.warmed_j - cleaned.reboiled_j;
    assert_eq!(heats[18], cleaned.cooled_j / HOUR_S);
    let units = "TOWER OVERHEAD DEHEXANIZER VACUUM COKER CRACKER GASPLANT REFORMER REFSEP RECONTACT1 RECONTACT2 STABILIZER SPLITTER LIGHTCOOLER HEAVYCOOLER SHIFT KNOCKOUT PSA HYDROTREATER HTSEP REGENERATOR";
    let units: f64 = units.split(' ').map(kept).sum();
    let behind = own
        .washed
        .units
        .values()
        .map(|unit| unit.heat_into_unit_j as f64)
        .sum::<f64>()
        + own.naphtha.heat_j() as f64;
    // This water is too warm for two places: it takes a part of the first, and a loop of propane the rest, with the work that comes to the second.
    let colder = own.steam.condensers[1] - kept("RECONTACT2");
    let cold = &own.steam.cold;
    let work = HOUR_S * cold.drum_w + kept("RECONTACT2");
    let gap = HOUR_S * (cold.head_w[0] + cold.taken_w()) / (colder + work) - 1.0;
    assert!(gap.abs() < 1e-12, "{gap:e}");
    let gap = (heats[14] + heats[15]) * HOUR_S / (colder + work + HOUR_S * cold.watt) - 1.0;
    assert!(gap.abs() < 1e-9, "{gap:e}");
    // One fire warms steam as well. What hot products give to feeds stays inside (RC-33.89).
    let process: f64 = heats[..12].iter().chain(&heats[16..18]).sum::<f64>() * HOUR_S;
    // The desalter's brine leaves warmer than its water came, and no unit of the network sees that water (BD-112.1).
    let brine = own.desalter.lost_j_h();
    let gap = given + steam - own.steam.superheat_j() - units - behind - process - colder - brine;
    assert!(gap.abs() < 1e-6 * process, "{gap:e}");
    let passed: f64 = own.warmth.passed.iter().map(|one| one.heat_w).sum();
    let rest: f64 = own.warmth.rest.iter().map(|one| one.0).sum();
    println!(
        "told {:.2} MW come from two places that are colder than this water, and all of it has a taker. Hot products warm two feeds and a gas with {:.2} MW, and steam gives {:.2}",
        colder / 1e6 / HOUR_S,
        passed / 1e6,
        rest / 1e6
    );
    let machines: f64 = heats[12..14].iter().sum();
    let crude = tonnes(basis, whole.comes()[0].1);
    println!(
        "told {:.1} MW go to {:.0} kg/s of water, {:.2} MW of it from the turbine's condenser and the machines' coolers, and {:.2} are pumps' work. The tower takes {:.3} in 100 more or less by its own record",
        all / 1e6,
        cooled.water_kg_s,
        machines / 1e6,
        heats[19] / 1e6,
        100.0 * records
    );
    println!(
        "told make-up {:.1} t/h, {:.3} for a tonne of crude: {:.1} evaporate, {:.2} are drops, {:.1} are let go",
        3.6 * cooled.make_up_kg_s(),
        3.6 * cooled.make_up_kg_s() / crude,
        3.6 * cooled.evaporated_kg_s,
        3.6 * cooled.drift_kg_s,
        3.6 * cooled.blowdown_kg_s
    );
    for (name, heat) in TAKEN.into_iter().zip(heats) {
        println!("told {name} {:.3} MW", heat / 1e6);
    }
}

/// The fewest cells that can cool this heat in this air. Each may get no more water than the fill's law covers, and no less.
fn cells_for(heats: [f64; TAKEN.len()], weather: Weather) -> f64 {
    let water = water_kg_s(heats.iter().sum()).unwrap();
    let range = ALMERIA.water_kg_s.map(|each| water / each);
    zero([range[1] * 1.001, range[0] / 1.001], |cells| {
        match in_air(heats, weather, cells) {
            Ok(_) => 1.0,
            Err(Uncooled::Tower(TowerError::NoSuchAir { .. })) => -1.0,
            Err(other) => panic!("{other:?}"),
        }
    })
}

/// The hour that `HARDEST_W` stands for needs every cell. That no other hour needs more, a day shows: it would be refused.
#[test]
fn the_hardest_hour_needs_every_cell() {
    let mut heats = [0.0; TAKEN.len()];
    heats[0] = HARDEST_W;
    let least = cells_for(heats, weather(18));
    let tower = in_air(heats, weather(18), CELLS).unwrap();
    println!(
        "told {least:.2} cells are the fewest for {:.2} MW in hour 18. With {CELLS} the fans turn at {:.3} in 100, and a cell gets {:.3} kg/s of water",
        HARDEST_W / 1e6,
        100.0 * tower.speed,
        tower.water_kg_s / CELLS
    );
    assert!(least <= CELLS && least > CELLS - 1.0, "{least}");
}

/// The number of cells grows with the heat, and the fans follow the weather.
#[test]
fn the_tower_follows_heat_and_weather() {
    let (.., heats, cooled) = settled();
    let first = weather(0);
    assert!(cooled.speed < 1.0 && cooled.speed > 0.6, "{}", cooled.speed);
    let least = cells_for(*heats, first);
    assert!(least < CELLS, "{least}");
    let full = in_air(*heats, first, least * (1.0 + 1e-9)).unwrap();
    assert!((full.speed - 1.0).abs() < 1e-6, "{}", full.speed);
    // All of this heat is too much in the last hour's milder air. The refinery has less to give then.
    let refused = in_air(*heats, weather(23), CELLS).unwrap_err();
    assert!(
        matches!(refused, Uncooled::Tower(TowerError::NoSuchAir { .. })),
        "{refused:?}"
    );
    // A little less of it, in every hour's air.
    let some = heats.map(|heat| 0.95 * heat);
    let runs = (0..24).map(|hour| in_air(some, weather(hour), CELLS));
    let runs: Vec<_> = runs.map(Result::unwrap).collect();
    let warmest = runs
        .iter()
        .max_by(|a, b| a.cell.wet_bulb_k.total_cmp(&b.cell.wet_bulb_k));
    let fastest = runs.iter().max_by(|a, b| a.speed.total_cmp(&b.speed));
    let [warmest, fastest] = [warmest, fastest].map(|run| run.unwrap().cell.wet_bulb_k - ZERO_K);
    println!(
        "told the wet bulb is highest at {warmest:.2} °C, and the fans turn fastest at {fastest:.2}"
    );
    assert!((warmest - fastest).abs() < 0.2);
    // The designers' share, on the hardest hour.
    let share = 3.6 * plant("pumps/netl-b1a", "tower_fans") / plant("pumps/netl-b1a", "tower_load");
    let every = NETL.map(|name| {
        let of = |quantity: &str| plant(&format!("pumps/netl-{name}"), quantity);
        3.6 * of("tower_fans") / of("tower_load")
    });
    let [least, most] = [f64::min, f64::max].map(|pick| every.into_iter().reduce(pick).unwrap());
    println!(
        "told NETL's fans take {least:.4} to {most:.4} W for a kW of heat, plant B1A's {share:.4}"
    );
    assert!(most / least < 1.01);
    assert!((fans().full_w / (1e-3 * share * HARDEST_W) - 1.0).abs() < 1e-12);
    println!(
        "told at full speed the refinery's fans take {:.3} MW, in this hour {:.3} at {:.1} in 100 of the speed, where the cube would say {:.3}",
        fans().full_w / 1e6,
        cooled.fans_w / 1e6,
        100.0 * cooled.speed,
        fans().full_w * cooled.speed.powi(3) / 1e6
    );
    // A summer hour.
    let summer = Weather {
        kelvin: 302.15,
        dew_k: 293.65,
        ..first
    };
    let bulb_k = {
        let share = Saturation::at_temperature(summer.dew_k)
            .unwrap()
            .pressure_pa
            / Saturation::at_temperature(summer.kelvin)
                .unwrap()
                .pressure_pa;
        let humidity = AIR.humidity(summer.kelvin, share).unwrap();
        AIR.wet_bulb(summer.kelvin, humidity).unwrap()
    };
    let [cold_k, _] = tower_k();
    println!(
        "told in a summer hour of 29 °C with a wet bulb of {:.1} no fan and no number of cells brings the water to {:.0} °C",
        bulb_k - ZERO_K,
        cold_k - ZERO_K
    );
    assert!(bulb_k > cold_k);
    let refused = in_air(*heats, summer, CELLS).unwrap_err();
    let Uncooled::Tower(refused) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(refused.refusal_code(), Some(106), "{refused:?}");
}
