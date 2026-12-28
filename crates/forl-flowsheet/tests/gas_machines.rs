//! Machines that push FORL's gas, and the power of real ones (`src/gas_machines.rs`, `crates/forl-archetype/src/site/gas_machines.rs`, RC-33.74).
//!
//! The rule was stamped by two outside authorities at 21:42:15 UTC on 2026-12-25, before the machines were built. No power of the two hydrogen compressors
//! had been read when FORL's own numbers for them were stamped too, at 21:47:26 UTC. `scripts/plant/gas_machines_reference.py` is the second calculation for
//! those machines and for the refinery's in all hours of a day. `scripts/plant/check_state.py` closes the books of every hour.
//!
//! Lines that begin with `number`, `forecast`, `verdict` or `told` go into the log of `scripts/e2e/rc_33_gas_machines.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::site::gas_machines::{Pushed, run};
use crude_state::site::own_gas::{Choices, OwnGas, run_with};
use crude_state::site::refinery::{Basis, joints::COOLED_K, plant::figures, plant::plant};
use crude_state::site::{self, Whole, ZERO_K, tonnes};
use forl_flowsheet::gas_machines::{Kind, Machine, PISTONS, Step, THREE_STEPS_PA, TURBO, steps};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, equal_ratios};
use forl_flowsheet::network::water::Steam;
use forl_flowsheet::staged::ColumnError;
use forl_flowsheet::steam_turbine::{End, Fall, Part, Size};
use forl_thermo_bridge::records::GAS_CONSTANT;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/gas_machines_reference.tsv");
/// As the rule has it: of a number, and K.
const CLOSE: f64 = 1e-4;
const CLOSE_K: f64 = 0.01;
/// As the rule has it, in 100: the root mean square of the misses.
const NEAR: f64 = 10.0;

const POUND: f64 = 0.453_592_37;
const PSI: f64 = 6_894.757_293_168_361;
/// The air's pressure, for pressures above it and for a standard cubic foot.
const AIR_PSI: f64 = 14.696;
const HORSE: f64 = 745.699_871_582_270_2;
/// Mercury at 0 °C, Pa in an inch, and inches in the air's pressure.
const MERCURY: [f64; 2] = [3_386.389, 29.921];

/// A flow of the maker, and FORL's power for it with pistons and with the rival's efficiency, hp. Both were stamped before a power was read.
const FORETOLD: [(&str, [f64; 2]); 10] = [
    ("compressor/ogj-midwest", [2939.33, 3604.35]),
    ("compressor/ogj-option-27.9", [3430.66, 4220.96]),
    ("compressor/ogj-option-29.4", [3615.10, 4447.90]),
    ("compressor/ogj-option-30.9", [3799.54, 4674.83]),
    ("compressor/ogj-option-31.4", [3861.03, 4750.47]),
    ("compressor/ogj-option-32.0", [3934.80, 4841.25]),
    ("compressor/ogj-option-39.6", [4869.32, 5991.04]),
    ("compressor/ogj-option-48.3", [5939.09, 7307.26]),
    ("compressor/ogj-option-58.0", [7131.83, 8774.76]),
    ("compressor/ogj-option-63.3", [7783.53, 9576.59]),
];
/// The same at the three pressures of the chart, with pistons only.
const FORETOLD_ON_THE_CHART: [f64; 3] = [3665.92, 3797.03, 3954.43];
/// FORL's compressor and its law for turbines on the machine in Oklahoma, hp.
const FORETOLD_IN_OKLAHOMA: [[f64; 2]; 2] = [[1237.3, 2786.04], [1200.5, 2765.19]];

/// Moles a second in a million cubic feet a day at 60 °F.
fn mmscfd() -> f64 {
    let foot: f64 = 0.3048;
    AIR_PSI * PSI * foot.powi(3) * 1e6 / 86_400.0 / (GAS_CONSTANT * (60.0 + 459.67) / 1.8)
}

fn absolute(psig: f64) -> f64 {
    (psig + AIR_PSI) * PSI
}

fn fahrenheit(degrees: f64) -> f64 {
    (degrees + 459.67) / 1.8
}

fn celsius(kelvin: f64) -> f64 {
    kelvin - ZERO_K
}

fn power(steps: &[Step]) -> f64 {
    steps.iter().map(|step| step.watt).sum()
}

fn rms(misses: &[f64]) -> f64 {
    let squares: f64 = misses.iter().map(|miss| miss * miss).sum();
    (squares / misses.len() as f64).sqrt()
}

fn holds(yes: bool) -> &'static str {
    if yes { "holds" } else { "fails" }
}

/// The maker's assumptions for one row: pressures before and behind, Pa, the loss in each damper, and what stands on the power for safety.
#[derive(Clone, Copy)]
struct Assumed {
    pascal: [f64; 2],
    dampers: f64,
    safe: f64,
}

fn as_made() -> Assumed {
    let made = |quantity| plant("compressor/ogj-midwest", quantity);
    Assumed {
        pascal: ["suction_pressure", "discharge_pressure"].map(|end| absolute(made(end))),
        dampers: made("damper_loss") / 100.0,
        safe: 1.0,
    }
}

fn option() -> Assumed {
    let share = |quantity: &str| plant("compressor/ogj-options", quantity) / 100.0;
    let end = |which: &str| {
        let psig = plant("compressor/ogj-midwest", &format!("{which}_pressure"));
        absolute(share(&format!("{which}_share")) * psig)
    };
    Assumed {
        pascal: ["suction", "discharge"].map(end),
        dampers: share("damper_loss"),
        safe: 1.0 + share("margin"),
    }
}

/// W of the maker's machine: three steps, hydrogen that comes and is cooled to 311 K.
fn makers(flow: f64, assumed: Assumed, kind: Kind) -> f64 {
    let hydrogen = Hydrocarbons::with_cuts(&["hydrogen"], &[]).unwrap();
    let machine = Machine {
        steps: 3,
        dampers: assumed.dampers,
        ..Machine::new(kind, assumed.pascal, COOLED_K)
    };
    let steps = machine.push(&hydrogen, &[flow * mmscfd()]).unwrap();
    assert_eq!(steps.len(), 3);
    power(&steps) * assumed.safe
}

fn row(name: &str) -> Assumed {
    if name == "compressor/ogj-midwest" {
        as_made()
    } else {
        option()
    }
}

/// At the chart's point `i` over the suction pressure: MMscfd, and what is assumed.
fn on_the_chart(i: usize) -> (f64, Assumed) {
    let case = format!("compressor/ogj-suction-{}", i + 1);
    let mut assumed = option();
    assumed.pascal[0] = absolute(plant(&case, "suction_pressure"));
    (plant(&case, "flow"), assumed)
}

/// Judgments 1 to 3, by the rule that stood before a power was read. The first two fail: FORL is too high in every row. So pistons stay at level 1.
#[test]
fn a_makers_powers_beside_what_was_foretold() {
    let mut misses = [Vec::new(), Vec::new()];
    let mut say = |name: &str, printed: f64, found: [f64; 2]| {
        let each = found.map(|hp| 100.0 * (hp / printed - 1.0));
        println!(
            "forecast {name} {:.2} hp, printed {printed}, {:+.1} in 100, the rival {:+.1}",
            found[0], each[0], each[1]
        );
        misses[0].push(each[0]);
        misses[1].push(each[1]);
    };
    for (name, foretold) in FORETOLD {
        let flow = plant(name, "flow");
        let found = [Kind::Pistons, Kind::Turbo].map(|kind| makers(flow, row(name), kind) / HORSE);
        for (found, foretold) in found.iter().zip(foretold) {
            assert!((found - foretold).abs() < 0.01, "{name} {found}");
        }
        if name == "compressor/ogj-midwest" {
            // The text says for how much the machine was designed, and the table has it once more, with another power.
            say("the text", plant(name, "power"), found);
            say(name, plant("compressor/ogj-option-27.5", "power"), found);
        } else {
            say(name, plant(name, "power"), found);
        }
    }
    let [ours, theirs] = misses;
    let all = [rms(&ours), rms(&theirs)];
    println!(
        "verdict table {}: {:.2} in 100 over {} powers where {NEAR}",
        holds(all[0] <= NEAR),
        all[0],
        ours.len()
    );
    println!(
        "verdict rival {}: {:.2} in 100, {:.2} with the efficiency of a turbo machine",
        holds(all[0] < all[1]),
        all[0],
        all[1]
    );
    // What was found. A change that turns a failure into a success has to say so.
    assert!(all[0] > NEAR && all[0] < all[1], "{all:?}");
    assert!(ours.iter().all(|miss| *miss > 0.0), "{ours:?}");

    let (mut misses, mut powers) = (Vec::new(), Vec::new());
    for (i, foretold) in FORETOLD_ON_THE_CHART.into_iter().enumerate() {
        let (flow, assumed) = on_the_chart(i);
        let hp = makers(flow, assumed, Kind::Pistons) / HORSE;
        assert!((hp - foretold).abs() < 0.01, "{i} {hp}");
        let printed = plant(&format!("compressor/ogj-suction-{}", i + 1), "power");
        let miss = 100.0 * (hp / printed - 1.0);
        println!(
            "forecast the chart's point {} {hp:.2} hp, drawn {printed}, {miss:+.1} in 100",
            i + 1
        );
        misses.push(miss);
        powers.push([hp, printed]);
    }
    let rises = powers
        .windows(2)
        .all(|two| (0..2).all(|who| two[1][who] > two[0][who]));
    let miss = rms(&misses);
    println!(
        "verdict suction {}: {miss:.2} in 100 where {NEAR}, and the power {} with the pressure in both",
        holds(miss <= NEAR && rises),
        if rises { "rises" } else { "does not rise" }
    );
    assert!(miss > NEAR && rises, "{misses:?}");
}

/// What was looked at after the powers had been read. It mends nothing.
#[test]
fn what_the_makers_powers_say_about_the_assumptions() {
    let each = |name: &str| plant(name, "power") / plant(name, "flow");
    let [mut low, mut high] = [each("compressor/ogj-option-27.5"); 2];
    for (name, _) in &FORETOLD[1..] {
        (low, high) = (low.min(each(name)), high.max(each(name)));
    }
    let bare = makers(1.0, as_made(), Kind::Pistons) / HORSE;
    let more = makers(1.0, option(), Kind::Pistons) / HORSE;
    println!(
        "told hp for a million cubic feet a day: the maker's table {low:.1} to {high:.1}, the machine as it stands among them. FORL {bare:.1} for that machine and {more:.1} with the options' assumptions"
    );
    // The machine as it stands and the options differ by less than the assumptions would make them.
    assert!(high / low < 1.03 && more / bare > 1.14, "{low} {high}");

    let at = |loss: &str| each(&format!("compressor/ogj-dampers-{loss}"));
    let ours = |dampers| makers(1.0, damped(dampers), Kind::Pistons);
    let ends = |loss: f64| {
        let mut assumed = damped(0.0);
        let [low, high] = assumed.pascal;
        assumed.pascal = [low * (1.0 - loss), high / (1.0 - loss)];
        makers(1.0, assumed, Kind::Pistons)
    };
    let rise = |ratio: f64| 100.0 * (ratio - 1.0);
    let [maker, steps, whole] = [
        rise(at("5") / at("0")),
        rise(ours(0.05) / ours(0.0)),
        rise(ends(0.05) / ends(0.0)),
    ];
    println!(
        "told with 5% lost in the dampers the maker's power for the same flow is {maker:+.1} in 100, FORL's {steps:+.1}, and {whole:+.1} if only the whole machine had them"
    );
    assert!((maker - whole).abs() < 1.0 && steps > 2.0 * maker);
}

/// The chart over the dampers' loss, near the middle of the chart over the suction pressure.
fn damped(dampers: f64) -> Assumed {
    let mut assumed = option();
    assumed.pascal[0] = absolute(256.5);
    Assumed { dampers, ..assumed }
}

fn oklahoma(hour: &str) -> (Vec<Step>, Fall) {
    let names: Vec<_> = figures()
        .into_iter()
        .filter(|figure| figure.case == "compressor/oklahoma-gas")
        .map(|figure| figure.quantity)
        .collect();
    let share = |name: &&str| plant("compressor/oklahoma-gas", name);
    let shares: Vec<f64> = names.iter().map(share).collect();
    let case = format!("compressor/oklahoma-{hour}");
    let printed = |quantity: &str| plant(&case, quantity);
    let each = printed("flow") * mmscfd() / shares.iter().sum::<f64>();
    let mol_s: Vec<f64> = shares.iter().map(|share| share * each).collect();
    let pascal = ["suction_pressure", "discharge_pressure"].map(|end| printed(end) * PSI);
    let kelvin = fahrenheit(printed("suction_temperature"));
    let gases = Hydrocarbons::with_cuts(&names, &[]).unwrap();
    let machine = Machine::new(Kind::Turbo, pascal, kelvin);
    let steps = machine.push(&gases, &mol_s).unwrap();

    let case = format!("turbine/oklahoma-{hour}");
    let printed = |quantity: &str| plant(&case, quantity);
    let kelvin = fahrenheit(printed("steam_temperature"));
    let steam = Steam::at(kelvin, absolute(printed("steam_pressure"))).unwrap();
    let kg_s = printed("steam") * 1000.0 * POUND / 3600.0;
    let part = Part {
        pascal: (MERCURY[1] - printed("vacuum")) * MERCURY[0],
        end: End::Condenser,
        size: Size::Flow(kg_s),
    };
    (steps, part.turns(&steam, kg_s).unwrap())
}

/// Judgment 4: the law of RC-33.73 on a fifth machine. It fails, as the forecast said it would.
#[test]
fn a_fifth_turbine_and_its_compressor() {
    let mut near = true;
    let mut words = Vec::new();
    for (hour, foretold) in ["730", "1030"].into_iter().zip(FORETOLD_IN_OKLAHOMA) {
        let case = format!("compressor/oklahoma-{hour}");
        let (steps, fall) = oklahoma(hour);
        let [compressor, turbine] = [power(&steps), fall.watt].map(|watt| watt / HORSE);
        assert!((compressor - foretold[0]).abs() < 0.05, "{compressor}");
        assert!((turbine - foretold[1]).abs() < 0.01, "{turbine}");
        let printed = plant(&case, "power");
        let miss = 100.0 * (turbine / printed - 1.0);
        println!(
            "forecast the turbine at {hour}: {turbine:.2} hp, its compressor took {printed}, {miss:+.1} in 100"
        );
        near &= miss.abs() <= NEAR;
        words.push(format!("{miss:+.1}"));

        let hot = 1.8 * steps[0].behind.kelvin - 459.67;
        let there = plant(&case, "discharge_temperature");
        let pounds = steps[0].kg_s * 60.0 / POUND;
        let theirs = plant(&case, "mass_flow");
        let each = 100.0 * (compressor / pounds / (printed / theirs) - 1.0);
        println!(
            "told that compressor with {TURBO}: {compressor:.0} hp and {hot:.1} °F behind it, there {printed} and {there}. The printed cubic feet hold {pounds:.0} lb/min, the paper has {theirs}. For each pound FORL is {each:+.1} in 100"
        );
        assert!((hot - there).abs() < 2.0 && each.abs() < 8.0);
    }
    println!(
        "verdict turbine {}: {} in 100 where {NEAR}",
        holds(near),
        words.join(" and ")
    );
    assert!(!near);
}

/// The machine for the rich gas of the plant on which FORL's gas plant is set, in one casing or in two with a drum between them. A simulator gave its numbers.
fn rich_gas(casings: usize) -> Vec<Step> {
    let gas: Vec<_> = figures()
        .iter()
        .filter(|figure| figure.case == "gas-plant/sun-2023" && figure.unit == "mol%")
        .filter_map(|figure| figure.quantity.strip_prefix("rich_gas_"))
        .collect();
    let gases = Hydrocarbons::with_cuts(&gas, &[]).unwrap();
    let share = |name: &&str| plant("gas-plant/sun-2023", &format!("rich_gas_{name}"));
    let shares: Vec<f64> = gas.iter().map(share).collect();
    let held = shares.iter().zip(gases.kg_mol()).map(|(x, kg)| x * kg);
    let printed = |quantity: &str| plant("compressor/sun-2023", quantity);
    let each = printed("flow") / 3.6 / held.sum::<f64>();
    let mol_s: Vec<f64> = shares.iter().map(|share| share * each).collect();
    let pascal = ["suction_pressure", "discharge_pressure"].map(|end| 1e6 * printed(end));
    let kelvin = printed("suction_temperature") + ZERO_K;
    let machine = Machine {
        steps: casings,
        drum_k: Some(COOLED_K),
        ..Machine::new(Kind::Turbo, pascal, kelvin)
    };
    machine.push(&gases, &mol_s).unwrap()
}

fn gas_plants_turbine() -> Fall {
    let printed = |quantity: &str| plant("turbine/sun-2023", quantity);
    let kelvin = printed("steam_temperature") + ZERO_K;
    let steam = Steam::at(kelvin, 1e6 * printed("steam_pressure")).unwrap();
    let kg_s = printed("steam") / 3600.0;
    let (pascal, end) = (1e6 * printed("pressure_behind"), End::Main);
    let size = Size::Flow(kg_s);
    Part { pascal, end, size }.turns(&steam, kg_s).unwrap()
}

#[test]
fn the_gas_plants_machine_in_the_paper() {
    let there = plant("compressor/sun-2023", "discharge_temperature");
    for casings in [1, 2] {
        let steps = rich_gas(casings);
        println!(
            "told the rich gas of the plant in China in {casings} casings: {:.2} MW, {:.1} °C behind them, there {there}",
            power(&steps) / 1e6,
            celsius(steps[casings - 1].behind.kelvin)
        );
    }
    assert!((celsius(rich_gas(1)[0].behind.kelvin) - there).abs() < 1.0);
    let fall = gas_plants_turbine();
    println!(
        "told its turbine: the law of RC-33.73 {:.2} MW and {:.1} °C behind it, there {}",
        fall.watt / 1e6,
        celsius(fall.behind.kelvin),
        plant("turbine/sun-2023", "temperature_behind")
    );
}

/// Judgment 6 for the judge's machines and those that are only told.
#[test]
fn the_second_calculation_finds_the_same_machines() {
    let cells = SECOND.lines().skip(1).map(|line| {
        let mut cells = line.split('\t');
        let mut next = || cells.next().unwrap();
        ((next(), next()), next().parse().unwrap())
    });
    let second: BTreeMap<(&str, &str), f64> = cells.collect();
    let mut ours: Vec<(String, &str, f64)> = Vec::new();
    for (name, _) in FORETOLD {
        for (kind, quantity) in [
            (Kind::Pistons, "power"),
            (Kind::Turbo, "power_of_the_rival"),
        ] {
            let watt = makers(plant(name, "flow"), row(name), kind);
            ours.push((name.into(), quantity, watt));
        }
    }
    for i in 0..3 {
        let (flow, assumed) = on_the_chart(i);
        let name = format!("compressor/ogj-suction-{}", i + 1);
        ours.push((name, "power", makers(flow, assumed, Kind::Pistons)));
    }
    for loss in ["0", "2.5", "5"] {
        let name = format!("compressor/ogj-dampers-{loss}");
        let assumed = damped(plant(&name, "loss") / 100.0);
        let watt = makers(plant(&name, "flow"), assumed, Kind::Pistons);
        ours.push((name, "power", watt));
    }
    for hour in ["730", "1030"] {
        let (steps, fall) = oklahoma(hour);
        let name = format!("compressor/oklahoma-{hour}");
        ours.push((name.clone(), "power", steps[0].watt));
        ours.push((name.clone(), "ideal_power", steps[0].ideal_w));
        ours.push((name, "temperature_behind", steps[0].behind.kelvin));
        ours.push((format!("turbine/oklahoma-{hour}"), "power", fall.watt));
    }
    for casings in [1, 2] {
        let steps = rich_gas(casings);
        let name = format!("compressor/sun-2023/{casings}");
        ours.push((name.clone(), "power", power(&steps)));
        let last = steps[casings - 1].behind.kelvin;
        ours.push((name, "temperature_behind", last));
    }
    let (name, fall) = ("turbine/sun-2023", gas_plants_turbine());
    ours.push((name.into(), "power", fall.watt));
    ours.push((name.into(), "temperature_behind", fall.behind.kelvin));
    // The rival of the fifth turbine is the script's alone: `tests/steam_turbine.rs` has him for the other four.
    let alone = second.keys().filter(|(name, quantity)| {
        name.starts_with("turbine/oklahoma") && *quantity == "power_of_the_rival"
    });
    assert_eq!(ours.len() + alone.count(), second.len());
    let (mut widest, mut warmest) = (0.0_f64, 0.0_f64);
    for (name, quantity, value) in &ours {
        let theirs = second[&(name.as_str(), *quantity)];
        let apart = (value / theirs - 1.0).abs();
        println!("number {name} {quantity} {value:.10e} {theirs:.10e} {apart:.1e}");
        if *quantity == "temperature_behind" {
            warmest = warmest.max((value - theirs).abs());
        } else {
            widest = widest.max(apart);
        }
    }
    let near = widest <= CLOSE && warmest <= CLOSE_K;
    println!(
        "verdict second {}: {} numbers, at most {widest:.1e} apart where {CLOSE:.0e}, and {warmest:.1e} K where {CLOSE_K}",
        holds(near),
        ours.len()
    );
    assert!(near);
}

type Settled = (&'static Basis, Whole<'static>, OwnGas, Vec<Pushed>);

/// Some tests look at one run of the usual hour.
fn settled() -> &'static Settled {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static ALL: OnceLock<Settled> = OnceLock::new();
    ALL.get_or_init(|| {
        let basis = BASIS.get_or_init(site::basis);
        let whole = site::run(basis).expect("the refinery settles");
        let dry = site::parted(basis, &whole);
        let own = run_with(basis, &whole, &dry, &Choices::default()).expect("it burns");
        let pushed = run(basis, &whole).expect("the machines turn");
        (basis, whole, own, pushed)
    })
}

/// Judgment 5 in the usual hour. `check_state.py` does the same for every hour of a day.
#[test]
fn every_joule_of_the_refinerys_machines_is_accounted_for() {
    let (_, _, _, pushed) = settled();
    assert_eq!(pushed.len(), 8);
    let most = (THREE_STEPS_PA[1] / THREE_STEPS_PA[0]).cbrt();
    for one in pushed {
        let Machine { pascal, kind, .. } = one.machine;
        let (first, last) = (&one.steps[0], &one.steps[one.steps.len() - 1]);
        assert_eq!(first.before.pascal, pascal[0], "{}", one.name);
        assert_eq!(last.behind.pascal, pascal[1], "{}", one.name);
        let shares: f64 = one.gas.iter().map(|(_, share)| share).sum();
        assert!((shares - 1.0).abs() < 1e-12);
        for (i, step) in one.steps.iter().enumerate() {
            let gained = step.mol_s * (step.behind.j_mol - step.before.j_mol);
            assert!((gained / step.watt - 1.0).abs() < 1e-9, "{}", one.name);
            assert!(step.watt > step.ideal_w && step.ideal_w > 0.0);
            let ratio = step.behind.pascal / step.before.pascal;
            assert!(kind == Kind::Turbo || ratio <= most * (1.0 + 1e-12));
            if let Some(next) = one.steps.get(i + 1) {
                assert_eq!(step.behind.pascal, next.before.pascal);
                let left = step.kg_s - step.drained_kg_s;
                assert!((next.kg_s / left - 1.0).abs() < 1e-12, "{}", one.name);
            } else {
                assert_eq!(step.drained_kg_s, 0.0, "{}", one.name);
            }
        }
    }
}

#[test]
fn what_the_refinerys_machines_need() {
    let (basis, whole, own, pushed) = settled();
    for one in pushed {
        let hottest = one.steps.iter().map(|step| step.behind.kelvin);
        println!(
            "told {} {:.3} kg/s, {:.0} to {:.0} kPa in {} steps, {:.3} MW, at most {:.1} °C, {:.3} MW to coolers, {:.4} kg/s to a drum",
            one.name,
            one.steps[0].kg_s,
            one.machine.pascal[0] / 1e3,
            one.machine.pascal[1] / 1e3,
            one.steps.len(),
            one.watt() / 1e6,
            celsius(hottest.fold(0.0, f64::max)),
            one.cooled_w() / 1e6,
            one.steps.iter().map(|step| step.drained_kg_s).sum::<f64>()
        );
    }
    let sum = |of: fn(&Pushed) -> f64| pushed.iter().map(of).sum::<f64>() / 1e6;
    let blower = &pushed[0];
    let (all, turned) = (sum(Pushed::watt), own.steam.mains.watt() / 1e6);
    println!(
        "told all machines {all:.3} MW, without losses {:.3}, and {:.3} MW to coolers. The steam's turbine gives {turned:.3}, so {:.3} are left",
        sum(Pushed::ideal_w),
        sum(Pushed::cooled_w) - blower.cooled_w() / 1e6,
        turned - all
    );
    println!(
        "told the blower's air is {:.1} °C hot, and FORL's cracker takes it at {} °C, as another plant prints",
        celsius(blower.steps[0].behind.kelvin),
        plant("cracker/pashikanti", "air_temperature")
    );
    // NASA's best stage in place of what is widely available.
    let best = plant("compressor/nasa-1972", "best_efficiency");
    let (mut usual, mut better) = (0.0, 0.0);
    for one in pushed.iter().filter(|one| one.machine.kind == Kind::Turbo) {
        let names: Vec<_> = one.gas.iter().map(|(name, _)| name.as_str()).collect();
        let gases = Hydrocarbons::with_cuts(&names, &[]).unwrap();
        let share = |(_, share): &(String, f64)| share * one.steps[0].mol_s;
        let mol_s: Vec<f64> = one.gas.iter().map(share).collect();
        let machine = Machine {
            efficiency: best,
            ..one.machine
        };
        usual += one.watt() / 1e6;
        better += power(&machine.push(&gases, &mol_s).unwrap()) / 1e6;
    }
    println!(
        "told the turbo machines need {usual:.3} MW with {TURBO} and {better:.3} with NASA's best {best}"
    );
    let crude = tonnes(basis, whole.comes()[0].1);
    let feed = tonnes(basis, &whole.inlets("CRACKER")[0]);
    let taranto = |quantity: &str| plant("refinery/taranto-2005", quantity);
    println!(
        "told for a tonne of crude the machines need {:.1} kWh, and all of Taranto's refinery took {:.1} from its wires in 2005. For a tonne of the cracker's feed blower and rich gas need {:.1}, and Taranto's cracker took {:.1}",
        1e3 * all / crude,
        1e3 * taranto("all_electricity") / taranto("crude"),
        (blower.watt() + pushed[1].watt()) / 1e3 / feed,
        taranto("cracker_electricity") / taranto("cracker_feed")
    );
}

#[test]
fn a_machine_takes_as_many_steps_as_the_makers() {
    assert_eq!(steps(THREE_STEPS_PA), 3);
    let [low, high] = THREE_STEPS_PA;
    assert_eq!(steps([low, 1.001 * high]), 4);
    assert_eq!(steps([low, 1.7 * low]), 1);
    assert_eq!(steps([low, 1.8 * low]), 2);
    // The pressures are the printed ones.
    for (one, other) in THREE_STEPS_PA.iter().zip(as_made().pascal) {
        assert!((one / other - 1.0).abs() < 1e-9, "{one} {other}");
    }
    let share = plant("compressor/doe-2015", "pistons_isentropic") / 100.0;
    assert_eq!(PISTONS, share);
    let share = plant("compressor/us-10724793", "widely_available");
    assert_eq!(TURBO, share);
    let ends = equal_ratios([1e5, 8e5], 3);
    for (found, expected) in ends.iter().zip([1e5, 2e5, 4e5, 8e5]) {
        assert!((found / expected - 1.0).abs() < 1e-14, "{ends:?}");
    }
}

#[test]
fn what_no_machine_does_is_refused() {
    let hydrogen = Hydrocarbons::with_cuts(&["hydrogen"], &[]).unwrap();
    let good = Machine::new(Kind::Pistons, [2.8e6, 5.17e6], COOLED_K);
    assert!(good.push(&hydrogen, &[100.0]).is_ok());
    let turned = |change: fn(&mut Machine)| {
        let mut machine = good;
        change(&mut machine);
        machine
    };
    let one = vec![1.0];
    for (machine, mol_s) in [
        (good, vec![0.0]),
        (good, vec![-1.0]),
        (good, vec![f64::NAN]),
        (good, vec![1.0, 1.0]),
        (turned(|m| m.steps = 0), one.clone()),
        (turned(|m| m.dampers = 0.5), one.clone()),
        (turned(|m| m.dampers = -0.1), one.clone()),
        (turned(|m| m.efficiency = 0.0), one.clone()),
        (turned(|m| m.efficiency = 1.1), one.clone()),
        (turned(|m| m.pascal = [5.17e6, 2.8e6]), one.clone()),
        (turned(|m| m.pascal = [5.17e6; 2]), one),
    ] {
        let refused = machine.push(&hydrogen, &mol_s).unwrap_err();
        let invalid = matches!(refused, ColumnError::InvalidOperation);
        assert!(invalid, "{machine:?} {refused:?}");
        assert_eq!(refused.refusal_code(), Some(110));
    }
    // A state that the gas's records do not reach.
    for machine in [
        turned(|m| m.pascal = [2.8e6, 2.1e7]),
        turned(|m| m.kelvin = 200.0),
        turned(|m| (m.pascal, m.steps) = ([1e5, 1.9e7], 1)),
    ] {
        let refused = machine.push(&hydrogen, &[1.0]).unwrap_err();
        let outside = matches!(refused, ColumnError::Gas(GasError::OutsideDomain { .. }));
        assert!(outside, "{refused:?}");
        assert_eq!(refused.refusal_code(), Some(106));
    }
}
