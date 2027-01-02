//! FORL's steam turns a turbine before it heats (`src/steam_turbine.rs`, `crates/forl-archetype/src/site/own_gas.rs`, RC-33.73).
//!
//! The rule was stamped by two outside authorities at 20:15:53 UTC on 2026-12-25, before the unit was built. The powers of four real machines were opened
//! after FORL's own numbers for them had been stamped too, at 20:18:10 UTC. `scripts/plant/steam_turbine_reference.py` is the second calculation for the
//! machines, and `scripts/plant/own_gas_reference.py` the one for the refinery's mains, for all hours of a day. `scripts/plant/check_state.py` closes the
//! books of every hour. Here the usual hour is looked at.
//!
//! Lines that begin with `number`, `forecast`, `verdict` or `told` go into the log of `scripts/e2e/rc_33_steam_turbine.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::site::own_gas::{Choices, FULL_KG_S, HOUR_S, LOW, OwnGas, run_with};
use crude_state::site::refinery::{Basis, plant::plant};
use crude_state::site::{self, Whole, tonnes};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::water::{Saturation, Steam};
use forl_flowsheet::own_gas::{STEAM_K, STEAM_PA, WARMER_K, steam_gives};
use forl_flowsheet::steam_turbine::{Asked, BEHIND_PA, End, Fall, Mains, Part, Size, mains};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/steam_turbine_reference.tsv");
/// As the rule has it: of a number, and K.
const CLOSE: f64 = 1e-4;
const CLOSE_K: f64 = 0.01;
/// As the rule has it, in 100: the root mean square of two misses.
const NEAR: f64 = 10.0;
/// The powers that were stamped before a real one was read, MW: FORL's, and the rival's, who gives every machine the same share of its ideal power.
const FORETOLD: [[f64; 4]; 2] = [
    [8.0724, 20.1054, 15.2644, 26.6673],
    [7.8105, 19.2469, 13.9272, 23.5982],
];
const TON: f64 = 1000.0 / 3600.0;
/// A technical atmosphere and the air, Pa. The file of Taranto counts some pressures from the air's.
const TECHNICAL: f64 = 98_066.5;
const AIR: f64 = 101_325.0;

/// All tests look at one run of the usual hour.
fn settled() -> (&'static Basis, &'static Whole<'static>, &'static OwnGas) {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static WHOLE: OnceLock<Whole<'static>> = OnceLock::new();
    static OWN: OnceLock<OwnGas> = OnceLock::new();
    let basis = BASIS.get_or_init(site::basis);
    let whole = WHOLE.get_or_init(|| site::run(basis).expect("the refinery settles"));
    let own = OWN.get_or_init(|| {
        let dry = site::parted(basis, whole);
        run_with(basis, whole, &dry, &Choices::default()).expect("it burns")
    });
    (basis, whole, own)
}

fn celsius(kelvin: f64) -> f64 {
    kelvin - 273.15
}

/// A machine: its steam, and its parts with the flow through each, kg/s.
struct Machine {
    name: &'static str,
    steam: Steam,
    parts: Vec<(Part, f64)>,
    /// What a generator makes of the shaft's power.
    electric: f64,
    printed_mw: f64,
}

fn machines() -> Vec<Machine> {
    let part = |pascal, end, size, kg_s| (Part { pascal, end, size }, kg_s);
    let taranto = |case: &str| {
        let kelvin = plant(case, "steam_temperature") + 273.15;
        Steam::at(kelvin, plant(case, "steam_pressure") * 1e5).unwrap()
    };
    let gauge = |case: &str, quantity: &str| plant(case, quantity) * TECHNICAL + AIR;
    let one = "turbine/taranto-back-pressure";
    let flow = plant(one, "steam_in") * TON;
    let behind = gauge(one, "pressure_behind");
    let mut all = vec![Machine {
        name: one,
        steam: taranto(one),
        parts: vec![part(behind, End::Main, Size::Flow(flow), flow)],
        electric: 1.0,
        printed_mw: plant(one, "power"),
    }];
    let tap = "turbine/taranto-tap";
    let [flow, last] = ["steam_in", "condenser_steam"].map(|name| plant(tap, name) * TON);
    let condenser = plant(tap, "condenser_pressure") * 100.0;
    all.push(Machine {
        name: tap,
        steam: taranto(tap),
        parts: vec![
            part(
                gauge(tap, "tap_pressure"),
                End::Main,
                Size::Flow(flow),
                flow,
            ),
            part(condenser, End::Condenser, Size::Flow(last), last),
        ],
        electric: 1.0,
        printed_mw: plant(tap, "power"),
    });
    for (case, end) in [
        ("turbine/mill-back-pressure", End::Main),
        ("turbine/mill-condensing", End::Condenser),
    ] {
        let kelvin = plant(case, "steam_temperature") + 273.15;
        let flow = plant(case, "steam");
        let size = match end {
            End::Main => Size::Power(plant(case, "nominal_power") * 1e6),
            End::Condenser => Size::Flow(flow),
        };
        all.push(Machine {
            name: case,
            steam: Steam::at(kelvin, plant(case, "steam_pressure") * 1e3).unwrap(),
            parts: vec![part(plant(case, "pressure_behind") * 1e3, end, size, flow)],
            electric: plant("turbine/mill", "generator_efficiency") / 100.0,
            printed_mw: plant(case, "generator_power") / 1e3,
        });
    }
    all
}

impl Machine {
    fn run(&self) -> Vec<Fall> {
        let mut steam = self.steam;
        let each = self.parts.iter().map(|(part, kg_s)| {
            let fall = part.turns(&steam, *kg_s).unwrap();
            steam = fall.behind;
            fall
        });
        each.collect()
    }

    fn megawatts(&self) -> f64 {
        self.run().iter().map(|fall| fall.watt).sum::<f64>() * self.electric / 1e6
    }

    /// With one share of the ideal power for every part.
    fn with_share(&self, share: f64) -> f64 {
        let (mut steam, mut sum) = (self.steam, 0.0);
        for (part, kg_s) in &self.parts {
            let j_kg = share * ideal(&steam, part.pascal);
            sum += j_kg * kg_s * self.electric / 1e6;
            steam = Steam::with_heat(steam.j_kg - j_kg, part.pascal).unwrap();
        }
        sum
    }
}

fn ideal(steam: &Steam, pascal: f64) -> f64 {
    steam.j_kg - steam.falls_to(pascal).unwrap().j_kg
}

/// Three turbines at work, by the paper of the law: steam, pressure behind, kg/s, and W.
fn at_work() -> [(&'static str, Steam, f64, f64, f64); 3] {
    [
        "turbine/varbanov-4",
        "turbine/varbanov-5",
        "turbine/varbanov-6",
    ]
    .map(|case| {
        let kelvin = plant(case, "steam_temperature") + 273.15;
        let steam = Steam::at(kelvin, plant(case, "steam_pressure") * 1e6).unwrap();
        let behind = plant(case, "pressure_behind") * 1e6;
        let watt = plant(case, "power") * 1e6;
        (case, steam, behind, plant(case, "steam"), watt)
    })
}

/// The rival's one share: the mean of those three.
fn share() -> f64 {
    let each = at_work().map(|(_, steam, behind, kg_s, watt)| watt / kg_s / ideal(&steam, behind));
    each.iter().sum::<f64>() / 3.0
}

fn rms(misses: &[f64]) -> f64 {
    let squares: f64 = misses.iter().map(|miss| miss * miss).sum();
    (squares / misses.len() as f64).sqrt()
}

/// Judgments 1 to 3. The first two fail and so does the third, by the rule that stood before the numbers were read. The turbine stays at level 1.
#[test]
fn four_real_machines_beside_what_was_foretold() {
    let machines = machines();
    let share = share();
    let printed: Vec<_> = machines.iter().map(|machine| machine.printed_mw).collect();
    let found: [Vec<f64>; 2] = [
        machines.iter().map(Machine::megawatts).collect(),
        machines.iter().map(|m| m.with_share(share)).collect(),
    ];
    let mut misses = [Vec::new(), Vec::new()];
    for (i, machine) in machines.iter().enumerate() {
        for (who, name) in ["FORL", "one share"].into_iter().enumerate() {
            let (mw, foretold) = (found[who][i], FORETOLD[who][i]);
            assert!((mw - foretold).abs() < 2e-4, "{} {name} {mw}", machine.name);
            let miss = 100.0 * (mw / printed[i] - 1.0);
            println!(
                "forecast {} {name} {mw:.4} MW, printed {:.3}, {miss:+.2} in 100",
                machine.name, printed[i]
            );
            misses[who].push(miss);
        }
    }
    let [ours, theirs] = misses;
    let two = [rms(&ours[..2]), rms(&ours[2..])];
    for (name, two, rival) in [
        ("refinery", two[0], rms(&theirs[..2])),
        ("mill", two[1], rms(&theirs[2..])),
    ] {
        let word = if two <= NEAR { "holds" } else { "fails" };
        println!("verdict {name} {word}: {two:.2} in 100 where {NEAR}, the rival {rival:.2}");
    }
    let all = [rms(&ours), rms(&theirs)];
    let word = if all[0] < all[1] { "holds" } else { "fails" };
    println!(
        "verdict rival {word}: {:.2} in 100 over all four, {:.2} for {:.1}% everywhere",
        all[0],
        all[1],
        100.0 * share
    );
    // What was found. A change that turns a failure into a success has to say so.
    assert!(two[0] > NEAR && two[1] > NEAR && all[0] > all[1]);
    // Two of the four are hit.
    assert!(ours[0].abs() < 1.0 && ours[3].abs() < 8.0, "{ours:?}");

    let own = plant("turbine/recap", "efficiency") / 100.0;
    let recap: Vec<_> = machines
        .iter()
        .zip(&printed)
        .map(|(m, printed)| 100.0 * (m.with_share(own) / printed - 1.0))
        .collect();
    println!(
        "told a design house's {:.0}% for old machines misses the four by {:.2} in 100",
        100.0 * own,
        rms(&recap)
    );
}

/// What was looked at after the powers had been read. It explains one failure and mends nothing.
#[test]
fn what_the_two_missed_machines_print_beside_their_power() {
    let all = machines();
    let tap = &all[1];
    let steam_in = tap.parts[0].1;
    let last = steam_in - plant("turbine/taranto-tap", "tap_steam") * TON;
    let first = tap.parts[0].0.turns(&tap.steam, steam_in).unwrap();
    let second = tap.parts[1].0.turns(&first.behind, last).unwrap();
    let mw = (first.watt + second.watt) / 1e6;
    let miss = 100.0 * (mw / tap.printed_mw - 1.0);
    println!(
        "told Taranto's machine with a tap: its three greatest flows are limits one by one. With the tap at its own, FORL finds {mw:.2} MW, {miss:+.1} in 100"
    );
    assert!(miss.abs() < NEAR);

    let mill = &all[2];
    let fall = mill.run()[0];
    let there = plant("turbine/mill-back-pressure", "temperature_behind");
    let left = Steam::at(there + 273.15, fall.behind.pascal).unwrap();
    let ideal = fall.ideal_w / fall.through_kg_s;
    let real = 100.0 * (mill.steam.j_kg - left.j_kg) / ideal;
    println!(
        "told the mill's turbine without a condenser: {there:.1} °C behind it, FORL {:.1}. Those {there:.1} °C are {real:.2}% of the ideal fall, the paper has {:.2}%",
        celsius(fall.behind.kelvin),
        plant("turbine/mill-back-pressure", "efficiency")
    );
    assert!((real - 42.95).abs() < 0.02, "{real}");
}

/// The paper prints three turbines that work and what its own law finds for them. The table of coefficients does not give the paper's numbers again.
#[test]
fn the_papers_own_turbines() {
    for (case, steam, pascal, kg_s, watt) in at_work() {
        let (end, size) = (End::Main, Size::Flow(kg_s));
        let ours = Part { pascal, end, size }.turns(&steam, kg_s).unwrap();
        let theirs = plant(case, "model_power");
        println!(
            "told {case}: {:.3} MW at work, {theirs:.3} by the paper's law, {:.3} by the same law from its table",
            watt / 1e6,
            ours.watt / 1e6
        );
        assert!((theirs * 1e6 / watt - 1.0).abs() < 0.011);
        assert!((ours.watt / watt - 1.0).abs() < 0.09);
    }
}

/// The law, written a second time from the figures' table.
#[test]
fn the_law_is_the_one_that_its_paper_prints() {
    let steam = Steam::at(755.15, 6.12e6).unwrap();
    for (end, name, pascal) in [
        (End::Main, "back", 1.48e6),
        (End::Main, "back", 4.5e5),
        (End::Condenser, "condensing", 5.0e3),
        (End::Condenser, "condensing", 1.4e4),
    ] {
        let border = plant("turbine-law/borders", name) * 1e6;
        let ideal = ideal(&steam, pascal);
        let (x, y) = (61.2, pascal / 1e5);
        let of = |size: &str, which: &str| {
            let cell = |i: usize| {
                plant(
                    &format!("turbine-law/{name}-{size}"),
                    &format!("{which}{i}"),
                )
            };
            cell(1) + cell(2) * x + cell(3) * y + cell(4) * x * y
        };
        // Just below the border, just above it, and far above.
        for (size, full_w) in [
            ("small", 0.999 * border),
            ("large", 1.001 * border),
            ("large", 3.0 * border),
        ] {
            let (a, b) = (of(size, "a"), of(size, "b"));
            let full = full_w / (b * ideal);
            for part_load in [1.0, 0.7, 0.4, 1.2, 1e-3] {
                let size = Size::Power(full_w);
                let part = Part { pascal, end, size };
                let fall = part.turns(&steam, part_load * full).unwrap();
                let line = b * ideal * full * (part_load + a * (part_load - 1.0));
                let expected = line.max(0.0);
                assert!((fall.watt - expected).abs() <= 1e-9 * full_w, "{fall:?}");
                assert!((fall.full_kg_s / full - 1.0).abs() < 1e-12);
                let heat = fall.behind.j_kg * fall.through_kg_s + fall.watt;
                assert!((heat / (steam.j_kg * fall.through_kg_s) - 1.0).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn a_valve_takes_what_a_part_cannot_swallow() {
    let steam = Steam::at(STEAM_K, STEAM_PA).unwrap();
    let part = Part {
        pascal: BEHIND_PA[0],
        end: End::Main,
        size: Size::Flow(20.0),
    };
    let full = part.turns_beside_a_valve(&steam, 20.0).unwrap();
    let more = part.turns_beside_a_valve(&steam, 30.0).unwrap();
    assert_eq!((full.through_kg_s, full.around_kg_s), (20.0, 0.0));
    assert!((more.through_kg_s - 20.0).abs() < 1e-12 && (more.around_kg_s - 10.0).abs() < 1e-12);
    assert!((more.watt / full.watt - 1.0).abs() < 1e-12);
    // The steam from the valve is hotter, and all of it mixes.
    let mixed = (20.0 * full.behind.j_kg + 10.0 * steam.j_kg) / 30.0;
    assert!((more.behind.j_kg / mixed - 1.0).abs() < 1e-12);
    // The paper's line itself has no such end.
    assert!(part.turns(&steam, 30.0).unwrap().watt > 1.4 * full.watt);
}

fn second() -> BTreeMap<(&'static str, &'static str), f64> {
    let cells = SECOND.lines().skip(1).map(|line| {
        let mut cells = line.split('\t');
        let mut next = || cells.next().unwrap();
        ((next(), next()), next().parse().unwrap())
    });
    cells.collect()
}

/// Judgment 5 for the four machines and for the paper's three.
#[test]
fn the_second_calculation_finds_the_same_machines() {
    let second = second();
    let mut ours: Vec<(String, &str, f64, f64)> = vec![("rival".into(), "share", share(), CLOSE)];
    for machine in machines() {
        let name = machine.name;
        ours.push((name.into(), "power", machine.megawatts() * 1e6, CLOSE));
        let rival = machine.with_share(share()) * 1e6;
        ours.push((name.into(), "power_of_the_rival", rival, CLOSE));
        for (i, fall) in (1..).zip(machine.run()) {
            for (quantity, value, close) in [
                ("power", fall.watt, CLOSE),
                ("ideal_power", fall.ideal_w, CLOSE),
                ("greatest_steam", fall.full_kg_s, CLOSE),
                (
                    "temperature_behind",
                    fall.behind.kelvin,
                    CLOSE_K / fall.behind.kelvin,
                ),
                ("dryness_behind", fall.behind.dry, CLOSE),
            ] {
                ours.push((format!("{name}/{i}"), quantity, value, close));
            }
        }
    }
    for (case, steam, pascal, kg_s, _) in at_work() {
        let (end, size) = (End::Main, Size::Flow(kg_s));
        let fall = Part { pascal, end, size }.turns(&steam, kg_s).unwrap();
        ours.push((case.into(), "power", fall.watt, CLOSE));
    }
    assert_eq!(ours.len(), second.len());
    let mut widest = 0.0_f64;
    for (name, quantity, value, close) in &ours {
        let theirs = second[&(name.as_str(), *quantity)];
        let apart = (value / theirs - 1.0).abs();
        println!("number {name} {quantity} {value:.10e} {theirs:.10e} {apart:.1e}");
        assert!(apart <= *close, "{name} {quantity}: {value} and {theirs}");
        widest = widest.max(apart);
    }
    println!(
        "verdict machines holds: {} numbers, at most {widest:.1e} apart where {CLOSE:.0e}",
        ours.len()
    );
}

/// What units and deaerator ask of the mains in the usual hour, with the heat of the reboilers in `reboilers`.
fn asked<'a>(own: &OwnGas, reboilers: &'a mut Vec<(f64, f64)>) -> Asked<'a> {
    let steam = &own.steam;
    let each = steam.condensed.iter().map(|one| (one.1 / HOUR_S, one.2));
    reboilers.extend(each);
    let mut fed_kg_s = [0.0; 3];
    for one in &steam.fed {
        fed_kg_s[one.main] += one.kilograms / HOUR_S;
    }
    // The deaerator draws from the low main before the last part of the turbine does (RC-33.89).
    fed_kg_s[LOW] += steam.deaerated.steam_kg_s;
    Asked {
        made_kg_s: steam.made.iter().map(|one| one.1).sum::<f64>() / HOUR_S,
        fed_kg_s,
        reboilers,
        warmer_k: WARMER_K,
    }
}

/// Parts that are full in this hour, kg/s. What a reboiler needs hangs a little on the size of the parts, hence the turns.
fn sized(asked: &Asked<'_>) -> [f64; 3] {
    let mut full = [asked.made_kg_s; 3];
    for _ in 0..30 {
        let parts = mains(asked, full).unwrap().parts;
        full = parts.map(|part| part.through_kg_s + part.around_kg_s);
    }
    full
}

/// Judgment 4 in the usual hour. `check_state.py` does the same for every hour of a day.
#[test]
fn every_kilogram_and_every_joule_of_the_usual_hour_is_accounted_for() {
    let (_, _, own) = settled();
    let steam = &own.steam;
    let Mains {
        steam: levels,
        reboilers,
        parts,
    } = &steam.mains;
    let mut taken = [0.0; 3];
    for one in &steam.fed {
        taken[one.main] += one.kilograms;
    }
    // The low main also warms the boilers' water (RC-33.89).
    taken[LOW] += steam.deaerated.steam_kg_s * HOUR_S;
    for ((name, joule, kelvin, kilograms), (main, kg_s)) in steam.condensed.iter().zip(reboilers) {
        // Hot products give all that this one needs.
        if *joule == 0.0 {
            assert_eq!([*kilograms, *kg_s], [0.0; 2], "{name}");
            continue;
        }
        assert!((kilograms / (kg_s * HOUR_S) - 1.0).abs() < 1e-12);
        taken[*main] += kilograms;
        // Steam gives what is above the boiling water at 15 K over the reboiler, and the next lower main would be too cold.
        let water = Saturation::at_temperature(kelvin + WARMER_K).unwrap();
        let given = kilograms * (levels[*main].j_kg - water.liquid_j_kg);
        assert!((given / joule - 1.0).abs() < 1e-10, "{name}");
        let boils = |level: &Steam| Saturation::at_pressure(level.pascal).unwrap().temperature_k;
        assert!(boils(&levels[*main]) >= kelvin + WARMER_K, "{name}");
        let next = levels.get(main + 1);
        assert!(next.is_none_or(|level| boils(level) < kelvin + WARMER_K));
        println!(
            "told {name} at {:.1} °C takes main {}",
            celsius(*kelvin),
            main + 1
        );
    }
    let made: f64 = steam.made.iter().map(|one| one.1).sum();
    let mut left = made;
    let mut joules = 0.0;
    for (i, part) in parts.iter().enumerate() {
        left -= taken[i];
        let flow = (part.through_kg_s + part.around_kg_s) * HOUR_S;
        assert!((flow / left - 1.0).abs() < 1e-11, "{i} {flow} {left}");
        let before = if i == 0 {
            levels[0]
        } else {
            parts[i - 1].behind
        };
        assert_eq!(before, levels[i]);
        joules += flow * (before.j_kg - part.behind.j_kg);
        assert!(part.watt > 0.0 && part.watt < part.ideal_w, "{part:?}");
    }
    assert!((left / steam.left() - 1.0).abs() < 1e-11);
    assert!((joules / HOUR_S / steam.mains.watt() - 1.0).abs() < 1e-9);
    // The energy that comes in with the steam goes out as power, with what is taken, and into the condenser.
    let comes = made * levels[0].j_kg;
    let mut goes = steam.mains.watt() * HOUR_S + left * parts[2].behind.j_kg;
    goes += taken
        .iter()
        .zip(levels)
        .map(|(kg, level)| kg * level.j_kg)
        .sum::<f64>();
    assert!((goes / comes - 1.0).abs() < 1e-9, "{goes} {comes}");
    println!(
        "verdict books holds: {:.1} t made, {:.1} to the condenser, {:.2} MW",
        made / 1e3,
        left / 1e3,
        steam.mains.watt() / 1e6
    );

    // The parts were built for this hour as it was until RC-33.89, when nobody paid for the boilers' water and for superheat. They keep that size.
    let mut reboilers = Vec::new();
    let full = sized(&asked(own, &mut reboilers));
    for (ours, full) in FULL_KG_S.iter().zip(&full) {
        println!("told a part for {ours} kg/s, the usual hour would need one for {full:.6}");
    }
    for (ours, full) in FULL_KG_S.iter().zip(&full) {
        assert!((0.7..1.0).contains(&(full / ours)), "{ours} {full}");
    }
}

/// The pressures are Taranto's. Its own steam is hotter from the start.
#[test]
fn the_mains_stand_where_tarantos_do() {
    let taranto = |quantity: &str| plant("steam/taranto", quantity);
    let condenser = plant("turbine/taranto-tap", "condenser_pressure") * 100.0;
    for (ours, theirs) in BEHIND_PA.into_iter().zip([
        taranto("middle_pressure") * 1e5,
        taranto("low_pressure") * 1e5,
        condenser,
    ]) {
        assert!((ours / theirs - 1.0).abs() < 1e-12, "{ours} {theirs}");
    }
    let (_, _, own) = settled();
    for (steam, name) in own.steam.mains.steam.iter().zip(["high", "middle", "low"]) {
        println!(
            "told the {name} main: {:.1} bar and {:.1} °C, in Taranto {} and {}",
            steam.pascal / 1e5,
            celsius(steam.kelvin),
            taranto(&format!("{name}_pressure")),
            taranto(&format!("{name}_temperature"))
        );
    }
}

/// What the turbine is worth, and what two choices move. Only told.
#[test]
fn what_the_power_is_worth() {
    let (basis, whole, own) = settled();
    let crude = tonnes(basis, &whole.inlets("TOWER")[0]);
    let mw = own.steam.mains.watt() / 1e6;
    let taranto = |quantity: &str| plant("refinery/taranto-2005", quantity);
    println!(
        "told {mw:.2} MW are {:.1} kWh for a tonne of crude. Taranto's units used {:.1} in 2005",
        1e3 * mw / crude,
        1e3 * taranto("all_electricity") / taranto("crude")
    );
    for (i, part) in own.steam.mains.parts.iter().enumerate() {
        println!(
            "told part {}: {:.1} t/h, {:.2} MW, {:.1}% of the ideal power",
            i + 1,
            (part.through_kg_s + part.around_kg_s) * HOUR_S / 1e3,
            part.watt / 1e6,
            100.0 * part.watt / part.ideal_w
        );
    }
    let superheat: f64 = own.steam.fed.iter().map(|one| one.superheat_j).sum();
    println!(
        "told heat that the crude heater and the furnace give to the steam that units are fed: {:.2} MW",
        superheat / HOUR_S / 1e6
    );

    let mut reboilers = Vec::new();
    let usual = asked(own, &mut reboilers);
    let again = mains(&usual, FULL_KG_S).unwrap();
    // Only behind the last part stands another pressure than the design's: that of the condenser (`tests/condensing.rs`).
    let ours = &own.steam.mains;
    assert_eq!(
        (&again.steam, &again.reboilers),
        (&ours.steam, &ours.reboilers)
    );
    assert_eq!(again.parts[..2], ours.parts[..2]);
    let larger = mains(&usual, FULL_KG_S.map(|full| 1.25 * full)).unwrap();
    println!(
        "told with every part a quarter larger: {:.2} MW",
        larger.watt() / 1e6
    );
    assert!(larger.watt() < again.watt());

    let high = Steam::at(STEAM_K, STEAM_PA).unwrap();
    let mut straight = Asked {
        reboilers: &[],
        ..usual
    };
    for (watt, kelvin) in usual.reboilers {
        straight.fed_kg_s[0] += watt / steam_gives(&high, *kelvin, WARMER_K).unwrap();
    }
    // With parts for that hour, as the refinery's are for its own.
    let full = sized(&straight);
    let without = mains(&straight, full).unwrap();
    println!(
        "told with the reboilers' steam straight from the boilers: {:.2} MW and {:.1} t/h to the condenser instead of {:.1}",
        without.watt() / 1e6,
        full[2] * HOUR_S / 1e3,
        (again.parts[2].through_kg_s + again.parts[2].around_kg_s) * HOUR_S / 1e3
    );
    assert!(without.watt() < again.watt());
}

#[test]
fn what_a_turbine_cannot_do_is_refused() {
    let steam = Steam::at(STEAM_K, STEAM_PA).unwrap();
    let part = Part {
        pascal: BEHIND_PA[0],
        end: End::Main,
        size: Size::Flow(20.0),
    };
    let wet = steam.falls_to(BEHIND_PA[1]).unwrap();
    assert!(wet.dry < 1.0);
    let last = Part {
        pascal: BEHIND_PA[2],
        end: End::Condenser,
        ..part
    };
    let upwards = Part {
        pascal: 4.0e6,
        ..part
    };
    let refused = [
        part.turns(&steam, 0.0),
        part.turns(&steam, f64::NAN),
        upwards.turns(&steam, 10.0),
        last.turns(&wet, 10.0),
        last.turns_beside_a_valve(&wet, 30.0),
    ];
    for refused in refused {
        let refused = refused.unwrap_err();
        assert!(
            matches!(refused, GasError::OutsideDomain { .. }),
            "{refused}"
        );
        assert_eq!(refused.refusal_code(), Some(106));
    }

    let (_, _, own) = settled();
    let mut reboilers = Vec::new();
    let usual = asked(own, &mut reboilers);
    let hot = [(1.0e6, 509.0)];
    for (what, asked) in [
        (
            "more is asked for than is made",
            Asked {
                made_kg_s: 20.0,
                ..usual
            },
        ),
        (
            "a reboiler is too hot for the boilers' steam",
            Asked {
                reboilers: &hot,
                ..usual
            },
        ),
    ] {
        let refused = mains(&asked, FULL_KG_S).unwrap_err();
        println!("told {what}: {refused}");
        assert_eq!(refused.refusal_code(), Some(106), "{what}");
    }
}
