//! Does the twin know how much fuel a refinery's crude heater burns (RC-33.26)? No, not within the bead's rule.
//!
//! The rule stood on the bead before the first run: on both days the foretold heat must lie within 10% of the measured one. On the first day it
//! lies 13.2% below, so the heater stays at level 0. The flue gas also held more water than the fuels can give.
mod crude_heater;
mod plant;

use crude_heater::{DAYS, Day};
use forl_thermo_bridge::gas::{GasData, GasError};
use forl_thermo_bridge::records::liquid_water;
use forl_unitops::heater::flue::{AIR_OXYGEN, FlueError, FlueGas, Fuel};

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/crude_heater_reference.tsv");

fn data() -> GasData {
    GasData::gri30().expect("gas data")
}

/// By `scripts/plant/crude_heater_reference.py`.
fn reference(day: usize) -> Vec<(String, f64)> {
    let cells = REFERENCE
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>());
    cells
        .filter(|c| c[0] == day.to_string())
        .map(|c| (c[1].to_owned(), c[2].parse().expect("a number")))
        .collect()
}

fn both_days() -> [Vec<(String, f64)>; 2] {
    let data = data();
    DAYS.map(|day| Day::new(day, false).rows(&data).expect("a heater"))
}

fn of(rows: &[(String, f64)], name: &str) -> f64 {
    rows.iter().find(|r| r.0 == name).expect("a row").1
}

#[test]
fn the_sheets_formula_gives_the_flow_that_the_sheet_prints() {
    let [first, _] = both_days();
    let printed = Day::new(1, false).of("stack_dry_flow");
    assert!((of(&first, "stack_minute") / printed - 1.0).abs() < 5e-4);
}

/// The second calculation takes the gases' heats from NASA's records, FORL from FrankenSim's.
#[test]
fn a_second_calculation_gives_the_same_numbers() {
    let mut worst = [0.0_f64; 2];
    for (day, ours) in DAYS.into_iter().zip(both_days()) {
        let theirs = reference(day);
        assert_eq!(ours.len(), theirs.len());
        for ((name, ours), (their_name, theirs)) in ours.iter().zip(&theirs) {
            assert_eq!(name, their_name);
            let gas = name == "efficiency" || name.starts_with("foretold");
            let worst = &mut worst[usize::from(gas)];
            *worst = worst.max((ours / theirs - 1.0).abs());
        }
    }
    println!(
        "largest difference {:.1e}, and {:.1e} where the gases' heats enter",
        worst[0], worst[1]
    );
    assert!(worst[0] < 1e-7 && worst[1] < 2e-4, "{worst:?}");
}

/// What a fuel of known heat of formation leaves behind, worked out from the whole gas instead of from the loss.
#[test]
fn atoms_and_heat_balance_for_fuels_with_known_heats() {
    let data = data();
    let (stack, air) = (650.0, 310.0);
    let at = |kelvin: f64, gas: &[(&str, f64)]| {
        // FrankenSim refuses a gas of nothing.
        if gas.iter().all(|g| g.1 == 0.0) {
            return 0.0;
        }
        data.enthalpy_j(kelvin, gas).expect("a gas")
    };
    let liquid = liquid_water().enthalpy(300.0).expect("water");
    for (name, c, h, o) in [
        ("CH4", 1.0, 4.0, 0.0),
        ("H2", 0.0, 2.0, 0.0),
        ("CO", 1.0, 0.0, 1.0),
        ("C3H8", 3.0, 8.0, 0.0),
    ] {
        let needed = c + h / 4.0 - o / 2.0;
        let heating_value =
            at(300.0, &[(name, 1.0), ("O2", needed)]) - at(300.0, &[("CO2", c)]) - h / 2.0 * liquid;
        let fuel = Fuel {
            carbon: c / heating_value,
            hydrogen: h / heating_value,
            sulfur: 0.0,
            oxygen: o / heating_value,
            nitrogen: 0.0,
        };
        let flue = FlueGas::new(&fuel, 0.04).expect("a flue gas");
        assert!((flue.oxygen / flue.dry() - 0.04).abs() < 1e-14);
        let came = fuel.oxygen + 2.0 * AIR_OXYGEN * flue.air;
        let left = 2.0 * (flue.carbon_dioxide + flue.oxygen) + flue.water;
        assert!((came / left - 1.0).abs() < 1e-14, "{name}: oxygen");
        assert!((flue.nitrogen / flue.air / (1.0 - AIR_OXYGEN) - 1.0).abs() < 1e-14);
        // One mole of fuel at 300 K, its air, and all that leaves.
        let mole = |v: f64| v * heating_value;
        let air_gas = [
            ("O2", mole(flue.air) * AIR_OXYGEN),
            ("N2", mole(flue.air) * (1.0 - AIR_OXYGEN)),
        ];
        let out = [
            ("CO2", c),
            ("H2O", h / 2.0),
            ("N2", mole(flue.nitrogen)),
            ("O2", mole(flue.oxygen)),
        ];
        let given = at(300.0, &[(name, 1.0)]) + at(air, &air_gas) - at(stack, &out);
        let loss = flue.loss(&data, stack, air).expect("a loss");
        println!(
            "{name}: {:.1} kJ/mol, {:.4} up the stack",
            heating_value / 1e3,
            loss
        );
        assert!(
            (given / heating_value - (1.0 - loss)).abs() < 1e-12,
            "{name}"
        );
    }
}

#[test]
fn more_oxygen_and_a_hotter_stack_cost_fuel_and_nonsense_is_refused() {
    let data = data();
    let fuel = Fuel {
        carbon: 1.9e-6,
        hydrogen: 5.0e-6,
        sulfur: 0.0,
        oxygen: 0.0,
        nitrogen: 0.0,
    };
    let loss = |oxygen: f64, stack: f64, air: f64| {
        FlueGas::new(&fuel, oxygen).and_then(|flue| flue.loss(&data, stack, air))
    };
    let mut last = 0.0;
    for oxygen in [0.0, 0.02, 0.04, 0.08, 0.15] {
        let found = loss(oxygen, 650.0, 300.0).expect("a loss");
        assert!(found > last);
        last = found;
    }
    last = 0.0;
    for stack in [310.0, 400.0, 500.0, 700.0, 1000.0] {
        let found = loss(0.03, stack, 300.0).expect("a loss");
        assert!(found > last);
        last = found;
    }
    // Colder air costs fuel too, below 300 K as above it.
    let winter = [330.0, 301.0, 300.0, 299.0, 250.0].map(|air| loss(0.03, 650.0, air).unwrap());
    assert!(winter.windows(2).all(|w| w[1] > w[0]), "{winter:?}");
    let refused = |found: Result<f64, FlueError>| match found {
        Err(FlueError::Gas(GasError::OutsideDomain { variable, .. })) => variable,
        other => panic!("{other:?}"),
    };
    assert_eq!(refused(loss(AIR_OXYGEN, 650.0, 300.0)), "oxygen");
    assert_eq!(refused(loss(f64::NAN, 650.0, 300.0)), "oxygen");
    assert_eq!(refused(loss(0.03, 299.0, 300.0)), "stack_k");
    assert_eq!(refused(loss(0.03, 650.0, 200.0)), "air_k");
    let ash = Fuel {
        carbon: 0.0,
        hydrogen: 0.0,
        ..fuel
    };
    let found = FlueGas::new(&ash, 0.03);
    assert_eq!(found, Err(FlueError::InvalidFuel));
    assert_eq!(FlueError::InvalidFuel.refusal_code(), Some(902));
    let error = loss(AIR_OXYGEN, 650.0, 300.0).unwrap_err();
    assert_eq!(error.refusal_code(), Some(106));
}

/// The bead's rule, with the first numbers that came out.
#[test]
fn the_heater_burned_more_than_the_law_foretells() {
    let days = both_days();
    let miss = |name: &str| {
        let of_day = |rows: &Vec<(String, f64)>| of(rows, name) / of(rows, "measured") - 1.0;
        [of_day(&days[0]), of_day(&days[1])]
    };
    let rms = |m: [f64; 2]| ((m[0] * m[0] + m[1] * m[1]) / 2.0).sqrt();
    for (day, rows) in DAYS.iter().zip(&days) {
        let megawatt = |name: &str| of(rows, name) / 3.6e9;
        println!(
            "day {day}: measured {:.2} MW ({:.2} gas, {:.2} oil), taken up {:.2}, efficiency {:.4}, foretold {:.2}, habit {:.2}, nameplate {:.2}",
            megawatt("measured"),
            megawatt("gas_heat"),
            megawatt("oil_heat"),
            megawatt("taken_up"),
            of(rows, "efficiency"),
            megawatt("foretold"),
            megawatt("habit"),
            megawatt("nameplate"),
        );
    }
    let [law, habit, nameplate] = ["foretold", "habit", "nameplate"].map(miss);
    println!("misses: law {law:.3?}, habit {habit:.3?}, nameplate {nameplate:.3?}");
    // Part 4: the first day is out, so the level stays 0.
    assert!((law[0] + 0.132).abs() < 1e-3 && (law[1] + 0.045).abs() < 1e-3);
    assert!(law[0].abs() > 0.10);
    // Better than the habit, worse than the nameplate.
    let [law, habit, nameplate] = [law, habit, nameplate].map(rms);
    println!("root mean square: law {law:.3}, habit {habit:.3}, nameplate {nameplate:.3}");
    assert!((law - 0.099).abs() < 1e-3 && (habit - 0.143).abs() < 1e-3);
    assert!((nameplate - 0.051).abs() < 1e-3);
    // Part 6: carbon dioxide fits, water does not.
    for (day, rows) in DAYS.iter().zip(&days) {
        let plant = Day::new(*day, false);
        let co2 = of(rows, "co2") - plant.of("carbon_dioxide_dry");
        let water = of(rows, "water") - 100.0 * plant.of("stack_water");
        println!("day {day}: carbon dioxide {co2:+.2}, water {water:+.2} percentage points");
        assert!(co2.abs() < 1.0 && water < -3.5, "{co2} {water}");
    }
}

/// None of the guesses explains the first day alone. Only the lightest-boiling crude that stands in brings it within the rule.
#[test]
fn what_was_not_measured_does_not_save_the_first_day() {
    let [first, second] = both_days();
    let mut within = Vec::new();
    for (name, value) in &first {
        if name.starts_with("foretold") {
            let miss = value / of(&first, "measured") - 1.0;
            let next = of(&second, name) / of(&second, "measured") - 1.0;
            println!("{name:<24}{:+6.1}% {:+6.1}%", 100.0 * miss, 100.0 * next);
            if miss.abs() <= 0.10 {
                within.push(name.as_str());
            }
        }
    }
    assert_eq!(within, ["foretold_highest_crude"]);
}
