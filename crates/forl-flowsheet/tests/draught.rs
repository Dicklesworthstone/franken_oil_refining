//! RC-33.79: a cooling tower that draws its own air. First an invented tower: its books, its laws of draught and circuit, and what it refuses. Then the
//! two great towers at Opole: the water that they lost in two years, foretold before it was read, by twelve classes of weather and power.
//!
//! numbers: invented (the tower of the first four tests stands nowhere)

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::cooling_tower::{ALMERIA, CoolingTower, TowerError, TowerInlet};
use forl_flowsheet::draught::{Chimney, Circuit, Drawn, Shell};
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::moist_air::{Fill, MoistAir};
use plant::plant;
use std::sync::LazyLock;

/// The tower of Opole, set on its designers' formula for the cooled water (formula 18 of the paper) by `scripts/plant/draught_reference.py`: the shell's area,
/// m2, and the number of its fill.
const AREA_M2: f64 = 8652.6;
const NUMBER: f64 = 4.37971;

static AIR: LazyLock<MoistAir> =
    LazyLock::new(|| MoistAir::new(&GasData::gri30().unwrap(), 101_325.0).unwrap());

fn chimney() -> Chimney {
    let fill = Fill {
        number: 1.6,
        exponent: ALMERIA.exponent,
        water_kg_s: [8_000.0, 25_000.0],
        dry_air_kg_s: [1_500.0, 40_000.0],
    };
    Chimney {
        tower: CoolingTower { air: *AIR, fill },
        shell: Shell {
            area_m2: 8_000.0,
            height_m: 111.0,
            resistance: 46.6,
        },
    }
}

fn circuit(celsius: f64, relative_humidity: f64, joule_per_kg: f64) -> Circuit {
    Circuit {
        water_kg_s: 17_600.0,
        joule_per_kg,
        air_k: celsius + 273.15,
        relative_humidity,
    }
}

#[test]
fn draught_holds_the_air_and_the_books_close() {
    let chimney = chimney();
    for celsius in [1.0, 10.0, 20.0, 30.0] {
        for joules in [17_000.0, 42_000.0] {
            let circuit = circuit(celsius, 0.7, joules);
            let drawn = chimney.run(&circuit).unwrap();
            let leaves = &drawn.leaves;
            let humidity = AIR.humidity(circuit.air_k, 0.7).unwrap();
            // Draught and resistance, worked out here from what the tower says about its air.
            let outside = AIR.density(circuit.air_k, humidity).unwrap();
            let above = AIR.density(leaves.air_k, leaves.water).unwrap();
            let mean = (outside + above) / 2.0;
            let speed = drawn.dry_air_kg_s * (1.0 + humidity) / (mean * 8_000.0);
            let held = 46.6 / 2.0 * mean * speed * speed;
            let pulls = 111.0 * 9.80665 * (outside - above);
            assert!((held / pulls - 1.0).abs() < 1e-6, "{held} {pulls}");
            assert!((drawn.draught_pa / pulls - 1.0).abs() < 1e-12);
            // Water, and the heat that the condenser gave: the cooled water comes back with it.
            let gained = drawn.dry_air_kg_s * (leaves.water - humidity);
            assert!((gained / leaves.evaporated_kg_s - 1.0).abs() < 1e-9);
            let brought = AIR.liquid(drawn.warm_k).unwrap() - AIR.liquid(leaves.cold_k).unwrap();
            assert!((brought / joules - 1.0).abs() < 1e-9);
            let left = 17_600.0 - leaves.evaporated_kg_s;
            let lost = 17_600.0 * AIR.liquid(drawn.warm_k).unwrap()
                - left * AIR.liquid(leaves.cold_k).unwrap();
            assert!((leaves.heat_w / lost - 1.0).abs() < 1e-9);
            // The same tower, told its warm water and its air, cools as much. In frosty air it is not told, because there the wet bulb has no liquid water.
            let told = chimney.tower.run(&TowerInlet {
                warm_k: drawn.warm_k,
                water_kg_s: 17_600.0,
                air_k: circuit.air_k,
                relative_humidity: 0.7,
                dry_air_kg_s: drawn.dry_air_kg_s,
            });
            if celsius > 1.0 {
                assert!((told.unwrap().cold_k - leaves.cold_k).abs() < 1e-6);
            } else {
                assert_eq!(told.unwrap_err().refusal_code(), Some(106));
            }
            println!(
                "told {celsius} C, {joules} J/kg: {:.0} kg/s of dry air, {:.1} Pa, {:.2} m/s, water {:.2} to {:.2} C, {:.1} kg/s evaporate, {:.1} kg/GJ",
                drawn.dry_air_kg_s,
                drawn.draught_pa,
                drawn.speed_m_s,
                drawn.warm_k - 273.15,
                leaves.cold_k - 273.15,
                leaves.evaporated_kg_s,
                leaves.evaporated_kg_s / (17_600.0 * joules) * 1e9
            );
        }
    }
}

#[test]
fn cold_air_draws_better_and_dries_less() {
    let at = |celsius| chimney().run(&circuit(celsius, 0.7, 42_000.0)).unwrap();
    let states = [1.0, 10.0, 20.0, 30.0].map(at);
    for pair in states.windows(2) {
        assert!(pair[0].dry_air_kg_s > pair[1].dry_air_kg_s);
        assert!(pair[0].leaves.evaporated_kg_s < pair[1].leaves.evaporated_kg_s);
        assert!(pair[0].leaves.cold_k < pair[1].leaves.cold_k);
    }
}

#[test]
fn vapor_makes_air_lighter_and_mist_makes_it_heavier() {
    let kelvin = 303.15;
    let full = AIR.full(kelvin).unwrap();
    let dry = AIR.density(kelvin, 0.0).unwrap();
    let damp = AIR.density(kelvin, full).unwrap();
    let foggy = AIR.density(kelvin, full + 0.01).unwrap();
    assert!(damp < dry && damp < foggy);
    // Mist adds its weight and nothing else.
    assert!((foggy / damp - (1.0 + full + 0.01) / (1.0 + full)).abs() < 1e-14);
    // Air is an ideal gas here: twice as thin at half of the pressure.
    let thin = MoistAir::new(&GasData::gri30().unwrap(), 101_325.0 / 2.0).unwrap();
    assert!((thin.density(kelvin, 0.0).unwrap() * 2.0 / dry - 1.0).abs() < 1e-14);
}

#[test]
fn refusals_say_why() {
    let sound = circuit(10.0, 0.7, 42_000.0);
    let chimney = chimney();
    for broken in [
        Circuit {
            water_kg_s: 0.0,
            ..sound
        },
        Circuit {
            joule_per_kg: -1.0,
            ..sound
        },
        Circuit {
            joule_per_kg: f64::NAN,
            ..sound
        },
    ] {
        let refused = chimney.run(&broken).unwrap_err();
        assert_eq!(refused, TowerError::InvalidOperation);
        assert_eq!(refused.refusal_code(), Some(110));
    }
    let mut flat = chimney;
    flat.shell.height_m = 0.0;
    assert_eq!(flat.run(&sound).unwrap_err(), TowerError::InvalidOperation);
    // Ice, and more water than the fill has a law for.
    for outside in [
        Circuit {
            air_k: 270.0,
            ..sound
        },
        Circuit {
            water_kg_s: 30_000.0,
            ..sound
        },
    ] {
        let refused = chimney.run(&outside).unwrap_err();
        assert!(
            matches!(refused, TowerError::Gas(GasError::OutsideDomain { .. })),
            "{refused:?}"
        );
        assert_eq!(refused.refusal_code(), Some(106));
    }
    // A shell so tight that less air comes through than the fill's law knows.
    let mut tight = chimney;
    tight.shell.resistance = 1e5;
    let refused = tight.run(&sound).unwrap_err();
    assert!(
        matches!(refused, TowerError::NoDraught { .. }),
        "{refused:?}"
    );
    assert_eq!(refused.refusal_code(), Some(106));
}

/// One of the twelve classes of two years at Opole, and what FORL makes of it.
struct Class {
    name: String,
    wind: f64,
    air_k: f64,
    power_mw: f64,
    joule_per_kg: f64,
    drawn: Drawn,
    /// Of both towers, t/h: what evaporates, and drift.
    lost_t_h: f64,
}

fn opole(quantity: &str) -> f64 {
    plant("opole/cooling", quantity)
}

/// Both ends of a printed range, in the middle.
fn middle(name: &str) -> f64 {
    f64::midpoint(
        opole(&format!("{name}_low")),
        opole(&format!("{name}_high")),
    )
}

/// Tonnes an hour in kilograms a second.
const T_H: f64 = 3.6;
/// The share of a tower's water that leaves as drops.
static DRIFT: LazyLock<f64> = LazyLock::new(|| plant("tower/drift", "natural_draft") / 100.0);

/// The air of a standard atmosphere at the height of Opole's weather station.
static HERE: LazyLock<MoistAir> = LazyLock::new(|| {
    let nws = |quantity| plant("air/nws", quantity);
    let feet = opole("station_elevation") / 0.3048;
    let share = (1.0 - feet / nws("pressure_altitude")).powf(1.0 / nws("pressure_exponent"));
    MoistAir::new(
        &GasData::gri30().unwrap(),
        100.0 * nws("sea_level_pressure") * share,
    )
    .unwrap()
});

/// One tower of Opole. Height and resistance follow from the area by the paper's formulas 9 and 10, which count water in tonnes an hour.
fn tower_of_opole() -> Chimney {
    let water_t_h = middle("water");
    let height =
        opole("height_factor") * (AREA_M2 / std::f64::consts::PI).powf(opole("height_exponent"));
    let load = opole("resistance_base") + opole("resistance_per_load") * water_t_h / AREA_M2;
    let fill = Fill {
        number: NUMBER,
        exponent: ALMERIA.exponent,
        water_kg_s: [15_000.0, 35_000.0],
        dry_air_kg_s: [2_000.0, 50_000.0],
    };
    Chimney {
        tower: CoolingTower { air: *HERE, fill },
        shell: Shell {
            area_m2: AREA_M2,
            height_m: height,
            resistance: opole("resistance_constant") + opole("resistance_factor") * load,
        },
    }
}

/// What the condenser of one unit gives, W, by the paper's formulas 5 and 6. The condensate leaves as warm as the steam.
fn condenser_w(power_mw: f64, warm_k: f64) -> f64 {
    let steam_t_h = opole("steam_per_power") * power_mw + opole("steam_constant");
    let steam_k = warm_k + middle("above");
    let steam_kj_kg = opole("enthalpy_constant") - opole("enthalpy_per_steam") * steam_t_h
        + opole("enthalpy_per_kelvin") * (steam_k - 273.15);
    steam_t_h / T_H * (1000.0 * steam_kj_kg - HERE.liquid(steam_k).unwrap())
}

/// One unit and its tower: the heat that a kilogram of water brings back, J, what the tower does, and the water that it loses with its drops, t/h.
fn one_unit(power_mw: f64, air_k: f64) -> (f64, Drawn, f64) {
    let tower = tower_of_opole();
    let water_kg_s = middle("water") / T_H;
    // The warmed water decides how warm the steam is, and that decides a little of the heat.
    let mut warm_k = 303.15;
    for _ in 0..30 {
        let joule_per_kg = condenser_w(power_mw, warm_k) / water_kg_s;
        let circuit = Circuit {
            water_kg_s,
            joule_per_kg,
            air_k,
            relative_humidity: opole("humidity") / 100.0,
        };
        let drawn = tower.run(&circuit).unwrap();
        let moved = (drawn.warm_k - warm_k).abs();
        warm_k = drawn.warm_k;
        if moved < 1e-7 {
            let lost = drawn.leaves.evaporated_kg_s + *DRIFT * water_kg_s;
            return (joule_per_kg, drawn, T_H * lost);
        }
    }
    panic!("the circle through the condenser does not settle");
}

static CLASSES: LazyLock<Vec<Class>> = LazyLock::new(|| {
    let work_out = |number: usize| {
        let name = format!("opole/class-{number}");
        let of = |quantity| plant(&name, quantity);
        let (air_k, power_mw) = (of("air") + 273.15, of("power"));
        let (joule_per_kg, drawn, lost_t_h) = one_unit(power_mw / 2.0, air_k);
        Class {
            wind: of("wind_class"),
            name,
            air_k,
            power_mw,
            joule_per_kg,
            drawn,
            lost_t_h: 2.0 * lost_t_h,
        }
    };
    std::thread::scope(|scope| {
        let all: Vec<_> = (1..=12)
            .map(|number| scope.spawn(move || work_out(number)))
            .collect();
        all.into_iter().map(|one| one.join().unwrap()).collect()
    })
});

/// The authors' balance: air leaves full of vapor at the mean of the warm and the cooled water. Both towers with drift, t/h.
fn balance(class: &Class, cold_k: f64, warm_k: f64) -> f64 {
    let humidity = HERE
        .humidity(class.air_k, opole("humidity") / 100.0)
        .unwrap();
    let leaves_k = f64::midpoint(cold_k, warm_k);
    let full = HERE.full(leaves_k).unwrap();
    let gains = HERE.enthalpy(leaves_k, full).unwrap()
        - HERE.enthalpy(class.air_k, humidity).unwrap()
        - (full - humidity) * HERE.liquid(cold_k).unwrap();
    2.0 * middle("water") * (class.joule_per_kg / gains * (full - humidity) + *DRIFT)
}

/// What the authors' own formula (19) says of the evaporation of both units with half of the power each, t/h. It was read after the judgment.
fn authors_evaporation(class: &Class) -> f64 {
    let of = |quantity| plant("opole/evaporation", quantity);
    let (power, air) = (class.power_mw / 2.0, class.air_k - 273.15);
    let humidity = opole("humidity");
    let one = of("constant") + of("power") * power + of("air") * air
        - of("minus_humidity") * humidity
        - of("minus_power_squared") * power * power
        - of("minus_air_squared") * air * air
        - of("minus_humidity_squared") * humidity * humidity
        + of("power_air") * power * air
        - of("minus_power_humidity") * power * humidity
        + of("air_humidity") * air * humidity;
    2.0 * one
}

/// The least that must evaporate to carry the heat of a class, if the air leaves full of vapor, at whatever temperature between the air's and the warmed
/// water's. No tower and no draught is in it. Both towers, t/h. Thought of after the judgment.
fn least_evaporation(class: &Class, relative_humidity: f64) -> f64 {
    let humidity = HERE.humidity(class.air_k, relative_humidity).unwrap();
    let before = HERE.enthalpy(class.air_k, humidity).unwrap();
    let cold = HERE.liquid(class.drawn.leaves.cold_k).unwrap();
    let least = (1..=200)
        .map(|part| {
            let leaves_k =
                class.air_k + (class.drawn.warm_k - class.air_k) * f64::from(part) / 200.0;
            let gained = HERE.full(leaves_k).unwrap() - humidity;
            gained / (HERE.enthalpy(leaves_k, humidity + gained).unwrap() - before - gained * cold)
        })
        .fold(f64::INFINITY, f64::min);
    2.0 * middle("water") * class.joule_per_kg * least
}

/// The numbers that were stamped before a measured loss was read: class, lost water in t/h, cooled water in °C, the balance in t/h.
fn foretold() -> Vec<[f64; 3]> {
    let table = include_str!("../../../tests/fixtures/plant/draught_foretold.tsv");
    let mut lines = table.lines().filter(|line| !line.starts_with('#'));
    let head: Vec<_> = lines.next().unwrap().split('\t').collect();
    let at = |name: &str| head.iter().position(|column| *column == name).unwrap();
    let columns = ["lost_t_h", "cooled_c", "rival_t_h"].map(at);
    let rows: Vec<_> = lines
        .enumerate()
        .map(|(row, line)| {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells[at("class")], (row + 1).to_string());
            columns.map(|column| cells[column].parse().unwrap())
        })
        .collect();
    assert_eq!(rows.len(), 12);
    rows
}

#[test]
fn forls_code_gives_what_was_stamped() {
    let mut worst = [0.0_f64; 2];
    for (class, [lost, cooled, rival]) in CLASSES.iter().zip(foretold()) {
        let cold_c = class.drawn.leaves.cold_k - 273.15;
        let own = balance(class, class.drawn.leaves.cold_k, class.drawn.warm_k);
        for (here, stamped) in [(class.lost_t_h, lost), (own, rival)] {
            worst[0] = worst[0].max((here / stamped - 1.0).abs());
        }
        worst[1] = worst[1].max((cold_c - cooled).abs());
    }
    println!(
        "told FORL's code and the stamped numbers part by at most {:.1e} of a flow and {:.1e} K",
        worst[0], worst[1]
    );
    assert!(worst[0] < 1e-3 && worst[1] < 0.01, "{worst:?}");
}

#[test]
fn the_books_of_opole() {
    let mut worst = [0.0_f64; 2];
    for class in CLASSES.iter() {
        let (drawn, leaves) = (&class.drawn, &class.drawn.leaves);
        let humidity = HERE
            .humidity(class.air_k, opole("humidity") / 100.0)
            .unwrap();
        let water_kg_s = middle("water") / T_H;
        let gained = drawn.dry_air_kg_s * (leaves.water - humidity);
        let left = water_kg_s - leaves.evaporated_kg_s;
        let given = water_kg_s * HERE.liquid(drawn.warm_k).unwrap()
            - left * HERE.liquid(leaves.cold_k).unwrap();
        let taken = drawn.dry_air_kg_s
            * (HERE.enthalpy(leaves.air_k, leaves.water).unwrap()
                - HERE.enthalpy(class.air_k, humidity).unwrap());
        for gap in [gained / leaves.evaporated_kg_s - 1.0, taken / given - 1.0] {
            worst[0] = worst[0].max(gap.abs());
        }
        let shell = tower_of_opole().shell;
        let outside = HERE.density(class.air_k, humidity).unwrap();
        let above = HERE.density(leaves.air_k, leaves.water).unwrap();
        let mean = f64::midpoint(outside, above);
        let speed = drawn.dry_air_kg_s * (1.0 + humidity) / mean / shell.area_m2;
        let held = shell.resistance / 2.0 * mean * speed * speed;
        let pulls = shell.height_m * 9.80665 * (outside - above);
        worst[1] = worst[1].max((held / pulls - 1.0).abs());
    }
    println!(
        "verdict books holds 24 balances of water and heat {:.1e}, draught {:.1e}",
        worst[0], worst[1]
    );
    assert!(worst[0] < 1e-9 && worst[1] < 1e-6, "{worst:?}");
}

fn rms(values: &[f64]) -> f64 {
    (values.iter().map(|x| x * x).sum::<f64>() / values.len() as f64).sqrt()
}

/// What is left when all have lost their mean.
fn shape(values: &[f64]) -> f64 {
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    rms(&values.iter().map(|x| x - mean).collect::<Vec<_>>())
}

fn holds(yes: bool) -> &'static str {
    if yes { "holds" } else { "fails" }
}

/// Judgments 1 to 5 on the stamped numbers. Whether they hold is told, not asserted: a forecast that missed stays one.
#[test]
fn the_judgments() {
    let measured = |class: &Class, quantity| plant(&class.name, quantity);
    let (mut lost, mut water, mut own, mut others) = (vec![], vec![], vec![], vec![]);
    let mut each = vec![];
    for (number, (class, [foretold, cooled, rival])) in CLASSES.iter().zip(foretold()).enumerate() {
        let (seen, cold_c) = (measured(class, "lost"), measured(class, "cooled"));
        // The table's last column is the mean over the hours of the class, so it is near the ratio of the two means and not equal to it.
        assert!((seen / class.power_mw - measured(class, "lost_per_power")).abs() < 0.05);
        println!(
            "number opole-{} air {:.3} power {:.3} wind {} lost {foretold:.1} measured {seen} cooled {cooled:.2} measured {cold_c}",
            number + 1,
            class.air_k - 273.15,
            class.power_mw,
            class.wind
        );
        lost.push(foretold / seen - 1.0);
        water.push(cooled - cold_c);
        own.push(rival / seen - 1.0);
        let warm_k = cold_c + 273.15 + class.drawn.warm_k - class.drawn.leaves.cold_k;
        others.push(balance(class, cold_c + 273.15, warm_k) / seen - 1.0);
        each.push([foretold / class.power_mw, measured(class, "lost_per_power")]);
    }
    // The first of every four rows is the calmest.
    let calm: Vec<_> = (0..12)
        .filter(|n| CLASSES[*n].wind == CLASSES[0].wind)
        .collect();
    assert_eq!(calm, [0, 4, 8]);
    let quiet = 100.0 * rms(&calm.iter().map(|n| lost[*n]).collect::<Vec<_>>());
    println!(
        "verdict calm_air {} {quiet:.2} in 100, 10 allowed",
        holds(quiet <= 10.0)
    );
    let all = 100.0 * rms(&lost);
    println!(
        "verdict every_class {} {all:.2} in 100, 15 allowed",
        holds(all <= 15.0)
    );
    let [forl, real] = [0, 1].map(|who| each[8][who] / each[0][who]);
    let apart = 100.0 * (forl / real - 1.0);
    println!(
        "verdict slope {} {forl:.4} measured {real:.4} {apart:+.2} in 100, 10 allowed",
        holds(apart.abs() <= 10.0)
    );
    let kelvin = rms(&water);
    println!(
        "verdict cooled_water {} {kelvin:.3} K, 2.0 allowed",
        holds(kelvin <= 2.0)
    );
    let [mine, first, second] = [&lost, &own, &others].map(|misses| 100.0 * shape(misses));
    println!(
        "verdict better_than_the_balance {} {mine:.2} against {first:.2} with FORL's water and {second:.2} with the measured water",
        holds(mine < first.min(second))
    );
    println!(
        "told as they are, FORL {all:.2}, the balance {:.2} and {:.2} in 100",
        100.0 * rms(&own),
        100.0 * rms(&others)
    );
    // The paper calls what is lost beyond the evaporation drift. By its own formula there would be less than none.
    let authors: Vec<_> = CLASSES
        .iter()
        .map(|class| authors_evaporation(class) / measured(class, "lost") - 1.0)
        .collect();
    let above = authors.iter().filter(|miss| **miss > 0.0).count();
    println!(
        "told the authors' formula for evaporation lies above their measured loss in {above} of 12 classes, by {:.1} to {:.1} in 100, root mean square {:.2}",
        100.0 * authors.iter().copied().fold(f64::INFINITY, f64::min),
        100.0 * authors.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        100.0 * rms(&authors)
    );
    // How much of the least that heat and vapor allow was measured? One share for the air of the classes and one for air that comes full of vapor.
    for relative_humidity in [opole("humidity") / 100.0, 1.0] {
        let shares: Vec<_> = CLASSES
            .iter()
            .map(|class| measured(class, "lost") / least_evaporation(class, relative_humidity))
            .collect();
        println!(
            "told with air of {:.0} in 100 the measured loss is {:.3} to {:.3} of the least that must evaporate, below it in {} of 12 classes",
            100.0 * relative_humidity,
            shares.iter().copied().fold(f64::INFINITY, f64::min),
            shares.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            shares.iter().filter(|share| **share < 1.0).count()
        );
    }
    // Could less heat close the gap? The least that both units can give to the water is what one alone would give for the whole power of a class.
    let alone: Vec<_> = CLASSES
        .iter()
        .map(|class| {
            let warm_k = class.drawn.warm_k;
            condenser_w(class.power_mw, warm_k) / (2.0 * condenser_w(class.power_mw / 2.0, warm_k))
        })
        .collect();
    let greatest = alone.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    println!(
        "told one unit alone would give at least {:.3} and at most {greatest:.3} of the heat; the loss would have to fall further in {} of 12 classes",
        alone.iter().copied().fold(f64::INFINITY, f64::min),
        lost.iter()
            .zip(&alone)
            .filter(|(miss, share)| 1.0 / (1.0 + **miss) < **share)
            .count()
    );
    // All hours of the table together.
    let sum = |of: &dyn Fn(usize) -> f64| {
        (0..12)
            .map(|n| measured(&CLASSES[n], "hours") * of(n))
            .sum::<f64>()
    };
    let (hours, energy) = (sum(&|_| 1.0), sum(&|n| CLASSES[n].power_mw));
    println!(
        "told over the {hours} hours of the table: {:.1} MW for each unit, {:.3} t/MWh measured, FORL {:.3}",
        energy / hours / 2.0,
        sum(&|n| measured(&CLASSES[n], "lost")) / energy,
        sum(&|n| foretold()[n][0]) / energy
    );
    // The authors' earlier paper prints the mean loss of one unit over a year, and no mean weather. FORL's answer in the three weathers of the classes:
    let earlier = |quantity| plant("opole/earlier-year", quantity);
    let power_mw = earlier("mean_power");
    assert!((earlier("mean_lost") / power_mw - earlier("lost_per_power")).abs() < 0.005);
    let ours = [0, 4, 8].map(|n: usize| one_unit(power_mw, CLASSES[n].air_k).2 / power_mw);
    println!(
        "told one unit at {power_mw} MW: {} t/MWh lost and {:.3} evaporated in the earlier paper, FORL {:.3} at {:.0} °C, {:.3} at {:.0} °C and {:.3} at {:.0} °C",
        earlier("lost_per_power"),
        earlier("mean_evaporated") / power_mw,
        ours[0],
        CLASSES[0].air_k - 273.15,
        ours[1],
        CLASSES[4].air_k - 273.15,
        ours[2],
        CLASSES[8].air_k - 273.15
    );
    for wind in 0..4 {
        let mean = (0..3).map(|air| lost[4 * air + wind]).sum::<f64>() / 3.0;
        println!(
            "told class of wind {}: FORL {:+.2} in 100",
            wind + 1,
            100.0 * mean
        );
    }
}
