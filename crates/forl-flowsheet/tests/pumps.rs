//! Pumps that lift FORL's liquids, their motors, and real ones (`src/pumps.rs`, `examples/pumps/mod.rs`, RC-33.75). The refinery's own include those
//! at its two towers (RC-33.77).
//!
//! The rule was stamped by two outside authorities at 22:54:21 UTC on 2026-12-25, before the pumps were built. No efficiency, current or load of the judges had
//! been read when FORL's numbers for them were stamped too, at 22:57:08 UTC. `pumps_foretold.tsv` holds those numbers, copied from the stamped file.
//! `scripts/plant/pumps_reference.py` is the second calculation for the judges' pumps and for the refinery's in all hours of a day, and
//! `scripts/plant/check_state.py` closes the books of every hour.
//!
//! Lines that begin with `number`, `forecast`, `verdict` or `told` go into the log of `scripts/e2e/rc_33_pumps.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::site::cooling::heats_w;
use crude_state::site::gas_machines::{self, Pushed};
use crude_state::site::own_gas::{Choices, OwnGas, run_with};
use crude_state::site::pumps::{Lifted, cooled_w, run};
use crude_state::site::refinery::{Basis, plant::figures, plant::plant};
use crude_state::site::{self, Whole, ZERO_K, tonnes};
use forl_flowsheet::network::tube::LiquidWater;
use forl_flowsheet::network::water::Saturation;
use forl_flowsheet::pumps::{Driven, GRAVITY, INDEX_10, INDEX_40, Lift, Pump, PumpError, motor};
use std::sync::OnceLock;

const FORETOLD: &str = include_str!("../../../tests/fixtures/plant/pumps_foretold.tsv");
const SECOND: &str = include_str!("../../../tests/fixtures/plant/pumps_reference.tsv");
/// As the rule has it: of a number.
const CLOSE: f64 = 1e-4;
/// Pa in a metre of water, as the rule has it.
const WATER: f64 = 9_806.65;
const ATMOSPHERE: f64 = 101_325.0;
/// The three loads of plant B11A, and the row of the same table in which each of them stands. The table has slipped by one.
const SLIPPED: [(&str, usize); 3] = [("circulating", 5), ("condensate", 9), ("ground", 14)];
const B11A: &str = "pumps/netl-b11a";

fn water(m3_h: f64, head_m: f64) -> Lift {
    Lift {
        kg_s: m3_h / 3.6,
        kg_m3: 1e3,
        pascal: [0.0, head_m * WATER],
    }
}

fn driven(lift: &Lift, index: [f64; 2]) -> Driven {
    lift.lifted(index).unwrap().unwrap()
}

fn liquid_w(lift: &Lift) -> f64 {
    lift.kg_s / lift.kg_m3 * (lift.pascal[1] - lift.pascal[0])
}

/// What the US Department of Energy takes for pump and motor together.
fn doe() -> f64 {
    plant("pump/doe-2006", "pump_and_motor") / 100.0
}

/// The rival's pump alone: his number without the motor at the shaft's power.
fn rivals_pump(lift: &Lift) -> f64 {
    let mut efficiency = doe();
    for _ in 0..50 {
        efficiency = doe() / motor(liquid_w(lift) / efficiency).unwrap();
    }
    efficiency
}

fn table(text: &'static str) -> Vec<(&'static str, &'static str, [f64; 2])> {
    let row = |line: &'static str| {
        let cells: Vec<_> = line.split('\t').collect();
        let number = |i: usize| cells[i].parse().unwrap();
        (cells[0], cells[1], [number(2), number(3)])
    };
    text.lines().skip(1).map(row).collect()
}

/// The pumps of a group: their numbers stand in the name of its flow, as in `flow_1_2_5`.
fn members(flow: &str) -> Vec<&str> {
    flow.split('_').skip(1).collect()
}

/// A gauge in metres of water. One station prints 140 "bar" beside a rated head of 130 m: those are metres.
fn gauge_m(case: &str) -> f64 {
    let gauge = plant(case, "gauge");
    if case.starts_with("pump/high-lift") {
        gauge
    } else {
        gauge * 1e5 / WATER
    }
}

/// The pumps of a designed plant that share one load: how many run, and what each lifts without the allowances.
fn parts(case: &str, kind: &str) -> Vec<(f64, Lift)> {
    let all = figures();
    let of = |quantity: String| {
        let found = all
            .iter()
            .find(|f| f.case == case && f.quantity == quantity);
        found.map(|figure| figure.value())
    };
    let without = |allowance| 1.0 + plant("pumps/netl", allowance) / 100.0;
    let (flow, head) = (without("allowance_flow"), without("allowance_head"));
    let names = if kind == "feed" {
        (1..=3).map(|i| format!("feed_{i}")).collect()
    } else {
        vec![kind.to_owned()]
    };
    let part = |name: &String| {
        let m3_h = of(format!("{name}_flow"))? * 0.06 / flow;
        let lift = water(m3_h, of(format!("{name}_head"))? / head);
        // One pump gives water at two pressures, and the list counts it once.
        let count = of(format!("{name}_running")).or(of(format!("{kind}_1_running")));
        Some((count.unwrap(), lift))
    };
    names.iter().filter_map(part).collect()
}

/// FORL's number and the rival's: an efficiency in 100, or kW at the wires.
fn ours(case: &str, quantity: &str) -> [f64; 2] {
    let rated = |case: &str| water(plant(case, "flow"), plant(case, "head"));
    if case == "pump/cira" {
        let (flow, head) = (plant(case, "flow"), plant(case, "head"));
        let pump = Pump::new(flow, head, plant(case, "speed"), 7, INDEX_40).unwrap();
        return [pump.efficiency, rivals_pump(&rated(case))].map(|x| 100.0 * x);
    }
    if quantity == "best_efficiency" {
        let lift = rated(case);
        let efficiency = driven(&lift, INDEX_40).pump.efficiency;
        return [efficiency, rivals_pump(&lift)].map(|x| 100.0 * x);
    }
    let lifts: Vec<(f64, Lift)> = if let Some(kind) = quantity.strip_suffix("_load") {
        parts(case, kind)
    } else {
        let station = case.replace("pumps/", "pump/");
        let pumps = members(quantity)
            .into_iter()
            .map(|i| format!("{station}-{i}"));
        let pumps: Vec<_> = pumps.collect();
        let rated: f64 = pumps.iter().map(|pump| plant(pump, "flow")).sum();
        let shared = plant(case, quantity) / rated;
        let lift = |pump: &String| water(shared * plant(pump, "flow"), gauge_m(pump));
        pumps.iter().map(|pump| (1.0, lift(pump))).collect()
    };
    let wires = |of: &dyn Fn(&Lift) -> f64| lifts.iter().map(|(n, lift)| n * of(lift)).sum::<f64>();
    [
        wires(&|lift| driven(lift, INDEX_40).wire_w) / 1e3,
        wires(&|lift| liquid_w(lift) / doe()) / 1e3,
    ]
}

/// What the judge prints, or what his meters show.
fn there(case: &str, quantity: &str) -> f64 {
    if !quantity.starts_with("flow") {
        return plant(case, quantity);
    }
    let station = case.replace("pumps/", "pump/");
    let ampere = members(quantity)
        .into_iter()
        .map(|i| plant(&format!("{station}-{i}"), "current"));
    let volt = 3.0_f64.sqrt() * plant(case, "voltage");
    volt * ampere.sum::<f64>() * plant(case, "power_factor") / 1e3
}

fn rms(misses: impl Iterator<Item = f64>) -> f64 {
    let misses: Vec<_> = misses.collect();
    let squares: f64 = misses.iter().map(|miss| miss * miss).sum();
    (squares / misses.len() as f64).sqrt()
}

fn holds(yes: bool) -> &'static str {
    if yes { "holds" } else { "fails" }
}

/// Every stamped number comes out of the code that lifts the refinery's liquids.
#[test]
fn forls_code_gives_what_was_stamped() {
    let stamped = table(FORETOLD);
    assert_eq!(stamped.len(), 17 + 1 + 6 + 76);
    for (case, quantity, said) in stamped {
        // Loads were printed with one digit behind the point, everything else with two.
        let printed = if quantity.ends_with("_load") {
            0.05
        } else {
            0.005
        };
        for (found, said) in ours(case, quantity).into_iter().zip(said) {
            assert!(
                (found - said).abs() <= printed + 1e-9,
                "{case} {quantity} {found} {said}"
            );
        }
    }
}

/// Judgments 1 to 5, on the stamped numbers.
#[test]
fn the_judgments() {
    let stamped = table(FORETOLD);
    let chosen = |which: &dyn Fn(&str, &str) -> bool| -> Vec<_> {
        let rows = stamped.iter().filter(|row| which(row.0, row.1));
        rows.copied().collect()
    };
    let points = |which: usize, rows: &[(&str, &str, [f64; 2])]| {
        rms(rows
            .iter()
            .map(|(case, quantity, said)| said[which] - there(case, quantity)))
    };
    let shares =
        |which: usize, rows: &[(&str, &str, [f64; 2])], there: &dyn Fn(&str, &str) -> f64| {
            rms(rows
                .iter()
                .map(|(case, quantity, said)| 100.0 * (said[which] / there(case, quantity) - 1.0)))
        };
    let best = chosen(&|case, quantity| quantity == "best_efficiency" && case != "pump/cira");
    assert_eq!(best.len(), 17);
    for (case, quantity, said) in &best {
        let there = there(case, quantity);
        println!(
            "forecast {case} best efficiency {:.2}, there {there}, {:+.2} points, rival {:+.2}",
            said[0],
            said[0] - there,
            said[1] - there
        );
    }
    let (forl, rival) = (points(0, &best), points(1, &best));
    println!(
        "verdict best_efficiency {}: {forl:.2} points over 17 pumps where 5",
        holds(forl <= 5.0)
    );
    println!(
        "verdict beside_the_rival {}: {forl:.2} points, the rival {rival:.2}",
        holds(forl < rival)
    );
    assert!(forl > 5.0 && forl < rival, "{forl} {rival}");

    let meters = chosen(&|_, quantity| quantity.starts_with("flow"));
    assert_eq!(meters.len(), 6);
    for (case, quantity, said) in &meters {
        let there = there(case, quantity);
        println!(
            "forecast {case} {quantity} {:.2} kW, by its meters {there:.2}, {:+.1} in 100, rival {:+.1}",
            said[0],
            100.0 * (said[0] / there - 1.0),
            100.0 * (said[1] / there - 1.0)
        );
        // Every meter shows more than FORL foretells.
        assert!(said[0] < there);
    }
    let (forl, rival) = (shares(0, &meters, &there), shares(1, &meters, &there));
    println!(
        "verdict power_at_the_wires {}: {forl:.2} in 100 over 6 groups where 15, the rival {rival:.2}",
        holds(forl <= 15.0)
    );
    assert!(forl > 15.0 && rival < forl, "{forl} {rival}");

    let loads = chosen(&|_, quantity| quantity.ends_with("_load"));
    assert_eq!(loads.len(), 76);
    let mended = |case: &str, quantity: &str| {
        let kind = quantity.strip_suffix("_load").unwrap();
        let slipped = SLIPPED.iter().find(|one| case == B11A && one.0 == kind);
        match slipped {
            Some((_, row)) => plant(case, &format!("listed_{row}")),
            None => there(case, quantity),
        }
    };
    let printed = [0, 1].map(|which| shares(which, &loads, &there));
    let [forl, rival] = [0, 1].map(|which| shares(which, &loads, &mended));
    let holding = |forl: f64, rival: f64| holds(forl <= 10.0 && forl < rival);
    println!(
        "verdict loads_as_printed {}: {:.1} in 100 over 76 loads where 10, the rival {:.1}",
        holding(printed[0], printed[1]),
        printed[0],
        printed[1]
    );
    println!(
        "verdict loads_mended {}: {forl:.2} in 100 where 10, the rival {rival:.2}",
        holding(forl, rival)
    );
    for kind in ["circulating", "condensate", "ground", "feed"] {
        let of = chosen(&|_, quantity| quantity.strip_suffix("_load") == Some(kind));
        println!(
            "told {} loads of {kind}: {:.2} in 100, the rival {:.2}",
            of.len(),
            shares(0, &of, &mended),
            shares(1, &of, &mended)
        );
    }
    let others: Vec<_> = loads.iter().filter(|row| row.0 != B11A).copied().collect();
    println!(
        "told without the plant whose table has slipped: {:.2} in 100, the rival {:.2}",
        shares(0, &others, &there),
        shares(1, &others, &there)
    );
    assert!(forl > 10.0 && rival < forl, "{forl} {rival}");

    let cira = chosen(&|case, _| case == "pump/cira");
    let miss = points(0, &cira);
    println!(
        "verdict seven_stages {}: {:.2} in 100, there {}, {miss:.2} points where 5",
        holds(miss <= 5.0),
        cira[0].2[0],
        there("pump/cira", "best_efficiency")
    );
    assert!(miss <= 5.0);
}

/// The numbers of the table with the loads of plant B11A give the plant's own total only if each belongs to the row above it.
#[test]
fn a_table_of_the_judge_has_slipped_by_a_row() {
    let listed = figures()
        .into_iter()
        .filter(|figure| figure.case == B11A && figure.quantity.starts_with("listed_"));
    let listed: Vec<_> = listed.collect();
    assert_eq!(listed.len(), 21);
    let sum: f64 = listed.iter().map(|figure| figure.value()).sum();
    assert_eq!(sum, plant(B11A, "balance_of_plant"));
    for (kind, row) in SLIPPED {
        let printed = plant(B11A, &format!("{kind}_load"));
        assert_eq!(printed, plant(B11A, &format!("listed_{}", row - 1)));
        let ours = ours(B11A, &format!("{kind}_load"))[0];
        println!(
            "told {kind} of plant B11A: printed {printed} kW, in the row below {} kW, FORL {ours:.0} kW",
            plant(B11A, &format!("listed_{row}"))
        );
    }
}

/// Judgment 7 for the judges' pumps.
#[test]
fn the_second_calculation_finds_the_same_pumps() {
    // The pumps of the unit designed for Taranto are judged in `unit_pumps.rs`.
    let mut second = table(SECOND);
    second.retain(|row| !row.0.starts_with("unit-pump/"));
    assert_eq!(second.len(), table(FORETOLD).len());
    let mut widest = 0.0_f64;
    for (case, quantity, theirs) in second {
        for (ours, theirs) in ours(case, quantity).into_iter().zip(theirs) {
            let apart = (ours / theirs - 1.0).abs();
            println!("number {case} {quantity} {ours:.10e} {theirs:.10e} {apart:.1e}");
            widest = widest.max(apart);
        }
    }
    println!(
        "verdict second {}: 200 numbers, at most {widest:.1e} apart where {CLOSE:.0e}",
        holds(widest <= CLOSE)
    );
    assert!(widest <= CLOSE);
}

/// The regulation prints its motors as a table and as a formula. FORL has the formula.
#[test]
fn a_motor_is_as_good_as_the_regulations_table() {
    let mut widest = 0.0_f64;
    for figure in figures() {
        let power = figure.quantity.strip_prefix("efficiency_");
        let (true, Some(power)) = (figure.case == "motor/eu-2019-1781", power) else {
            continue;
        };
        let watt = 1e3 * power.parse::<f64>().unwrap();
        let found = 100.0 * motor(watt).unwrap();
        println!(
            "told a motor of {power} kW: {found:.2} in 100, the table {}",
            figure.value()
        );
        widest = widest.max((found - figure.value()).abs());
    }
    assert!(widest <= 0.06, "{widest}");
    assert_eq!(motor(1e3 * 200.0), motor(9e6));
    let great = plant("motor/eu-2019-1781", "power_200") * 1e3;
    assert_eq!(motor(great).unwrap(), 0.96);
}

/// What the module holds is what the regulation prints.
#[test]
fn the_formula_is_the_regulations() {
    let printed = |quantity: &str| plant("pump/eu-547-2012", quantity);
    for (index, name) in [(INDEX_40, "40"), (INDEX_10, "10")] {
        let constants =
            ["2900", "1450"].map(|speed| printed(&format!("constant_{speed}_index_{name}")));
        assert_eq!(index, constants);
    }
    let (m3_h, head_m) = (120.0_f64, 40.0_f64);
    let speed = printed("speed_slow");
    let pump = Pump::new(m3_h, head_m, speed, 1, INDEX_40).unwrap();
    let x = (speed * (m3_h / 3600.0).sqrt() / head_m.powf(0.75)).ln();
    let y = m3_h.ln();
    let percent = printed("x") * x + printed("y") * y
        - printed("x_squared") * x * x
        - printed("y_squared") * y * y
        - printed("x_y") * x * y
        - printed("constant_1450_index_40");
    assert!((pump.efficiency - percent / 100.0).abs() < 1e-14);
    assert!((pump.specific_speed - x.exp()).abs() < 1e-12);
    // The limits that decide which pumps can be chosen.
    let at = |head_m, speed, stages| Pump::new(m3_h, head_m, speed, stages, INDEX_40).unwrap();
    assert!(at(printed("head_slow"), speed, 1).within);
    assert!(!at(printed("head_slow") + 0.1, speed, 1).within);
    let fast = printed("speed_fast");
    assert!(at(printed("head_fast"), fast, 1).within);
    assert!(!at(printed("head_fast") + 0.1, fast, 1).within);
    let shape = |speed| at(20.0, speed, 1).specific_speed;
    let turns = |shape_there: f64| shape_there * speed / shape(speed);
    assert!(!at(20.0, turns(printed("specific_speed_to") + 0.1), 1).within);
    assert!(!at(20.0, turns(printed("specific_speed_from") - 0.1), 1).within);
}

/// The formula would fall again for the greatest pumps. FORL stays on its summit.
#[test]
fn a_greater_pump_is_never_worse() {
    let [low, high] = [1e3_f64, 1e6];
    let mut last = 0.0;
    for i in 0..=60 {
        let m3_h: f64 = low * (high / low).powf(i as f64 / 60.0);
        // The same shape: the head grows with the flow.
        let head_m = 20.0 * (m3_h / low).powf(2.0 / 3.0);
        let pump = Pump::new(m3_h, head_m, 1450.0, 1, INDEX_40).unwrap();
        assert!(pump.efficiency >= last - 1e-12, "{m3_h} {pump:?}");
        last = pump.efficiency;
    }
    let greater = Pump::new(1e7, 20.0 * 1e4_f64.powf(2.0 / 3.0), 1450.0, 1, INDEX_40).unwrap();
    assert!((greater.efficiency - last).abs() < 1e-12);
}

#[test]
fn what_no_pump_does_is_refused() {
    let good = water(100.0, 50.0);
    assert!(good.lifted(INDEX_40).unwrap().is_some());
    let still = Lift { kg_s: 0.0, ..good };
    assert_eq!(still.lifted(INDEX_40).unwrap(), None);
    let [low, high] = [2e5, 5e5];
    for lift in [
        Lift { kg_s: -1.0, ..good },
        Lift {
            kg_s: f64::NAN,
            ..good
        },
        Lift { kg_m3: 0.0, ..good },
        Lift {
            kg_m3: -1e3,
            ..good
        },
        Lift {
            pascal: [low, low],
            ..good
        },
        Lift {
            pascal: [high, low],
            ..good
        },
        Lift {
            pascal: [-1.0, high],
            ..good
        },
        Lift {
            pascal: [low, f64::NAN],
            ..good
        },
        Lift {
            pascal: [low, f64::INFINITY],
            ..good
        },
    ] {
        let refused = lift.lifted(INDEX_40).unwrap_err();
        assert_eq!(refused, PumpError::InvalidOperation, "{lift:?}");
        assert_eq!(refused.refusal_code(), 110);
    }
    let none = Pump::new(100.0, 50.0, 1450.0, 0, INDEX_40).unwrap_err();
    assert_eq!(none, PumpError::InvalidOperation);
    // A thimble of water to the top of a mountain, a pump whose formula leaves nothing, and a motor for a clock.
    let refused = water(0.5, 3_000.0).lifted(INDEX_40).unwrap_err();
    assert!(
        matches!(refused, PumpError::TooLittleFlow { specific_speed } if specific_speed < 6.0),
        "{refused:?}"
    );
    assert_eq!(refused.refusal_code(), 106);
    let refused = Pump::new(1.0, 90.0, 1450.0, 1, INDEX_40).unwrap_err();
    assert!(
        matches!(refused, PumpError::NoEfficiency { percent } if percent <= 0.0),
        "{refused:?}"
    );
    assert_eq!(refused.refusal_code(), 106);
    let refused = motor(50.0).unwrap_err();
    assert_eq!(refused, PumpError::TooLittlePower { watt: 50.0 });
    assert_eq!(refused.refusal_code(), 106);
}

type Settled = (
    &'static Basis,
    Whole<'static>,
    OwnGas,
    Vec<Pushed>,
    Vec<Lifted>,
);

/// All heat that goes to cooling water.
fn taken_w(whole: &Whole<'_>, own: &OwnGas, pushed: &[Pushed]) -> f64 {
    let machines = cooled_w(own, pushed).unwrap();
    heats_w(whole, own, machines).iter().sum()
}

/// Some tests look at one run of the usual hour.
fn settled() -> &'static Settled {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static ALL: OnceLock<Settled> = OnceLock::new();
    ALL.get_or_init(|| {
        let basis = BASIS.get_or_init(site::basis);
        let whole = site::run(basis).expect("the refinery settles");
        let dry = site::parted(basis, &whole);
        let own = run_with(basis, &whole, &dry, &Choices::default()).expect("it burns");
        let pushed = gas_machines::run(basis, &whole).expect("the machines turn");
        let taken = taken_w(&whole, &own, &pushed);
        let lifted = run(basis, &whole, &own, taken).expect("the pumps lift");
        (basis, whole, own, pushed, lifted)
    })
}

/// Judgment 6 in the usual hour. `check_state.py` does the same for every hour of a day.
#[test]
fn every_joule_of_the_refinerys_pumps_is_accounted_for() {
    let (_, whole, own, pushed, lifted) = settled();
    assert_eq!(lifted.len(), 22);
    for one in lifted {
        let Lift {
            kg_s,
            kg_m3,
            pascal,
        } = one.lift;
        let driven = one.driven.expect("every unit works in the usual hour");
        let liquid = kg_s / kg_m3 * (pascal[1] - pascal[0]);
        assert!((driven.liquid_w / liquid - 1.0).abs() < 1e-12);
        let shaft = liquid / driven.pump.efficiency;
        assert!((driven.shaft_w / shaft - 1.0).abs() < 1e-12, "{}", one.name);
        assert!((driven.wire_w * driven.motor / shaft - 1.0).abs() < 1e-12);
        let head = driven.pump.stage_m * driven.pump.stages as f64;
        assert!((head / one.lift.head_m() - 1.0).abs() < 1e-12);
    }
    // The cooling water takes what `cooling/mod.rs` says, and no more.
    let cooling = lifted.iter().find(|one| one.name == "cooling-water");
    let cooling = cooling.unwrap();
    let taken = taken_w(whole, own, pushed);
    let ends = ["cold_water", "hot_water"].map(|end| {
        let kelvin = plant("pumps/netl-b1a", end) + ZERO_K;
        let boiling = Saturation::at_temperature(kelvin).unwrap();
        let liquid = LiquidWater::at(kelvin, 1.001 * boiling.pressure_pa).unwrap();
        [liquid.j_kg, boiling.liquid_j_kg]
    });
    let [found, other] = [0, 1]
        .map(|standard| cooling.lift.kg_s * (ends[1][standard] - ends[0][standard]) / taken - 1.0);
    assert!(found.abs() < 1e-9, "{found:e}");
    // IAPWS SR1-86 has this warming 1.5 parts in 10,000 smaller than IF97.
    println!(
        "told the cooling water's heat: {found:.1e} from what it takes, and {other:.1e} by the other standard"
    );
    assert!(other.abs() < 2e-4, "{other:e}");
}

#[test]
fn what_the_refinerys_pumps_need() {
    let (basis, whole, own, pushed, lifted) = settled();
    for one in lifted {
        let driven = one.driven.unwrap();
        println!(
            "told {} {:.2} kg/s of {:.0} kg/m3, {:.0} to {:.0} kPa ({:.0} m) past {} fires and {} exchangers, {} stages at {:.0} a minute{}: pump {:.1} in 100, motor {:.1}, {:.1} kW from the wires",
            one.name,
            one.lift.kg_s,
            one.lift.kg_m3,
            one.lift.pascal[0] / 1e3,
            one.lift.pascal[1] / 1e3,
            one.lift.head_m(),
            one.passes[0],
            one.passes[1],
            driven.pump.stages,
            driven.pump.speed,
            if driven.pump.within {
                ""
            } else {
                " (outside the regulation)"
            },
            100.0 * driven.pump.efficiency,
            100.0 * driven.motor,
            driven.wire_w / 1e3
        );
    }
    let all = lifted.iter().map(Lifted::wire_w).sum::<f64>() / 1e6;
    let shafts = lifted.iter().map(Lifted::shaft_w).sum::<f64>() / 1e6;
    let gas = pushed.iter().map(Pushed::watt).sum::<f64>() / 1e6;
    let turned = own.steam.mains.watt() / 1e6;
    println!(
        "told all pumps take {all:.3} MW from the wires and {shafts:.3} at their shafts. The steam's turbine gives {turned:.3} and the machines for gas take {gas:.3}, so {:.3} are left",
        turned - gas - all
    );
    let with = |change: &dyn Fn(&Lifted) -> f64| lifted.iter().map(change).sum::<f64>() / 1e6;
    let worse = with(&|one| driven(&one.lift, INDEX_10).wire_w);
    let flat = with(&|one| liquid_w(&one.lift) / doe());
    println!(
        "told with the index of 0,10 they take {worse:.3} MW, with the rival's {} in 100 {flat:.3}",
        100.0 * doe()
    );
    let loss = 1e5
        * (plant("crude-unit/dewania", "first_exchanger_loss")
            + plant("crude-unit/dewania", "second_exchanger_loss"));
    let [less, more] = [-0.25, 0.25].map(|part| {
        with(&|one| {
            let mut lift = one.lift;
            lift.pascal[1] += part * loss * one.passes[1] as f64;
            driven(&lift, INDEX_40).wire_w
        })
    });
    println!(
        "told with a quarter less lost in every exchanger they take {less:.3} MW, with a quarter more {more:.3}"
    );
    let watt = |names: &[&str]| {
        let pumps = lifted.iter().filter(|one| names.contains(&one.name));
        let machines = pushed.iter().filter(|one| names.contains(&one.name));
        pumps.map(Lifted::wire_w).sum::<f64>() + machines.map(Pushed::watt).sum::<f64>()
    };
    let taranto = |quantity: &str| plant("refinery/taranto-2005", quantity);
    let crude = tonnes(basis, whole.comes()[0].1);
    let fed = |unit: &str| tonnes(basis, whole.outlet(unit, 0));
    for (unit, names, feed, electricity, mass) in [
        (
            "crude and vacuum units",
            &[
                "crude",
                "crude-residue",
                "tower-reflux",
                "tower-top-pumparound",
                "tower-middle-pumparound",
                "tower-bottom-pumparound",
                "unstabilized-naphtha",
                "kerosene",
                "vacuum-reflux",
                "vacuum-pumparound",
            ][..],
            crude,
            &["crude_units_electricity"][..],
            &["crude"][..],
        ),
        (
            "gas oil hydrotreater",
            &["diesels", "amine", "gas-oil-recycle", "gas-oil-hydrogen"],
            fed("DIESELS"),
            &["hds_1_electricity", "hds_2_electricity"],
            &["hds_1_feed", "hds_2_feed"],
        ),
        (
            "naphtha hydrotreater",
            &["naphtha", "naphtha-hydrogen"],
            fed("DEHEXANIZER"),
            &["naphtha_hydrotreater_electricity"],
            &["hydrotreated_naphtha_feed"],
        ),
        (
            "reformer",
            &[
                "treated-naphtha",
                "reformer-liquid",
                "reformer-recycle",
                "net-gas-1",
                "net-gas-2",
            ],
            fed("DEHEXANIZER"),
            &["reformer_electricity"],
            &["reformer_feed"],
        ),
        (
            "cracker",
            &["gas-oils", "cracked-gasoline"],
            fed("GASOILS"),
            &["cracker_electricity"],
            &["cracker_feed"],
        ),
    ] {
        let sum = |of: &[&str]| of.iter().map(|quantity| taranto(quantity)).sum::<f64>();
        println!(
            "told {unit}: {:.2} kWh for a tonne of feed by FORL's pumps and machines ({}), and {:.2} in Taranto in 2005 with everything on its wires",
            watt(names) / 1e3 / feed,
            names.join(", "),
            sum(electricity) / sum(mass)
        );
    }
}

/// Two pumps in papers whose power is no meter's reading. The second prints no pressure before its pump, so it can only be asked how far its power would reach.
#[test]
fn two_pumps_of_other_papers() {
    let mill = |quantity: &str| plant("pump/mill-feed", quantity);
    let kelvin = mill("temperature_before") + ZERO_K;
    let water = LiquidWater::at(kelvin, 1e3 * mill("pressure_behind")).unwrap();
    let lift = Lift {
        kg_s: mill("flow"),
        kg_m3: water.kg_m3,
        pascal: ["pressure_before", "pressure_behind"].map(|end| 1e3 * mill(end)),
    };
    let ours = driven(&lift, INDEX_40);
    println!(
        "told the feed pump of a sugar mill: FORL {:.0} kW with a pump of {:.1} in 100, the paper {} kW with {}",
        ours.wire_w / 1e3,
        100.0 * ours.pump.efficiency,
        mill("power"),
        mill("efficiency")
    );
    let paper = |quantity: &str| plant("gas-plant/sun-2023", quantity);
    let (kg_s, kg_m3) = (paper("naphtha_flow") / 3600.0, paper("naphtha_density"));
    let given = 1e3 * plant("pump/sun-2023", "power");
    let [mut low, mut high] = [1e4, 1e6];
    for _ in 0..60 {
        let middle = 0.5 * (low + high);
        let pascal = [ATMOSPHERE, ATMOSPHERE + middle];
        let lift = Lift {
            kg_s,
            kg_m3,
            pascal,
        };
        if driven(&lift, INDEX_40).wire_w < given {
            low = middle;
        } else {
            high = middle;
        }
    }
    println!(
        "told the pump for raw gasoline in China: its {} kW lift the gasoline by {:.2} bar with FORL's pump, and the paper prints no pressure before it",
        given / 1e3,
        low / 1e5
    );
    assert!(low > 1e4 && high < 1e6);
}

/// What the module holds of the motors, and of the earth's pull, is what is printed.
#[test]
fn the_motors_formula_is_the_regulations() {
    let printed = |quantity: &str| plant("motor/eu-2019-1781", quantity);
    for (kilowatt, prefix) in [(0.3_f64, "small_"), (30.0, "")] {
        let power = kilowatt.log10();
        let [a, b, c, d] = ["a", "b", "c", "d"].map(|name| printed(&format!("{prefix}{name}")));
        let percent = ((a * power + b) * power + c) * power + d;
        let found = 100.0 * motor(1e3 * kilowatt).unwrap();
        assert!(
            (found - percent).abs() < 1e-12,
            "{kilowatt} {found} {percent}"
        );
    }
    assert_eq!(1e3 * GRAVITY, WATER);
}
