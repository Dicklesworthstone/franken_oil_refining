//! Does the flue gas law hold at a heater whose fuel was analyzed?
//!
//! In June 2022 an outside laboratory measured flow, water and carbon dioxide in two stacks of a refinery in Detroit. The forecast for the
//! charge heater stood on RC-33.30 before these answers were read. It knows the analysis of the fuel gas, the plant's fuel meters, the oxygen
//! in the dry flue gas and the weather at the airport. The rivals are EPA's factors for natural gas, and methane that brings the same heat.
//!
//! The law misses nine numbers by 2.5% and the better rival by 3.4%. Only carbon dioxide makes that difference. The interheater is not judged:
//! it was tested six days later and prints no fuel flow. There two of three measured waters contradict the laboratory's own dry gas.
//! `scripts/plant/detroit_heaters_reference.py` does the sums a second time. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_detroit_heaters.sh`.
#[allow(dead_code)]
mod fires;
mod plant;

use fires::{ATMOSPHERE, ATOM, BTU, COLUMNS, FOOT3, POUND, R, ZERO, condensing, formation};
use forl_unitops::heater::flue::{AIR_OXYGEN, FlueGas, Fuel};
use plant::plant;
use std::sync::LazyLock;

const SHEET: &str = "stack/detroit-fuel";
const JUDGED: [&str; 3] = ["dry_flow", "water", "carbon_dioxide"];
/// As posted on the bead at 13:12:40 UTC on 2026-12-23: million cubic feet an hour, percent, percent.
const POSTED: [[f64; 3]; 3] = [
    [1.7513, 14.93, 8.38],
    [1.7773, 14.90, 8.30],
    [1.8026, 14.31, 8.23],
];
/// Percent, the largest root mean square miss for level 2 and above.
const ALLOWED: f64 = 10.0;
/// Percent of oxygen in dry air, as method 19 has it.
const AIR_IN_METHOD: f64 = 20.9;

/// Atoms of carbon, hydrogen, oxygen and nitrogen in what the crude heater's laboratory did not list, or named otherwise.
const MORE: [(&str, [f64; 4]); 6] = [
    ("carbon_dioxide", [1.0, 0.0, 2.0, 0.0]),
    ("oxygen", [0.0, 0.0, 2.0, 0.0]),
    ("butene_1", [4.0, 8.0, 0.0, 0.0]),
    ("trans_butene", [4.0, 8.0, 0.0, 0.0]),
    ("cis_butene", [4.0, 8.0, 0.0, 0.0]),
    ("isobutylene", [4.0, 8.0, 0.0, 0.0]),
];
const METHANE: [f64; 4] = [1.0, 4.0, 0.0, 0.0];
/// The sheet's gas, with hexane for its heaviest part.
static FUEL: LazyLock<[f64; 4]> = LazyLock::new(|| sample([6.0, 14.0, 0.0, 0.0]));
/// The charge heater's three runs, then the interheater's.
static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| {
    let both = ["charge", "inter"].iter();
    both.flat_map(|stack| [1, 2, 3].map(|run| Run::new(stack, run)))
        .collect()
});

/// Moles in a cubic foot at one atmosphere.
fn per_foot3(fahrenheit: f64) -> f64 {
    ATMOSPHERE * FOOT3 / R / ((fahrenheit - 32.0) / 1.8 + ZERO)
}

/// Atoms in a mole of the sheet's gas, whose heaviest part has these atoms.
fn sample(heaviest: [f64; 4]) -> [f64; 4] {
    let mut atoms = [0.0; 4];
    let mut whole = 0.0;
    for (name, own) in COLUMNS.iter().chain(&MORE) {
        // The sheet lists these two with nothing in them, or by their parts.
        if ["butenes", "carbon_monoxide"].contains(name) {
            continue;
        }
        let percent = plant(SHEET, &format!("gas_{name}"));
        let own = if *name == "hexanes_and_heavier" {
            &heaviest
        } else {
            own
        };
        whole += percent;
        for (sum, count) in atoms.iter_mut().zip(own) {
            *sum += percent * count;
        }
    }
    assert!((whole - 100.0).abs() < 0.02, "{whole}");
    atoms.map(|n| n / whole)
}

/// FORL's law, for each mole of the fuel.
fn flue([carbon, hydrogen, oxygen, nitrogen]: [f64; 4], left: f64) -> FlueGas {
    let fuel = Fuel {
        carbon,
        hydrogen,
        sulfur: 0.0,
        oxygen,
        nitrogen,
    };
    FlueGas::new(&fuel, left).expect("a fuel that burns")
}

struct Run {
    case: String,
    /// Share of the dry flue gas, by the laboratory and by the plant's analyzer.
    oxygen: [f64; 2],
    /// Moles of water with a mole of dry air.
    damp: f64,
    /// Cubic feet an hour at 60 °F, by the meters and by the heat that the plant prints.
    fuel: [f64; 2],
    /// Million Btu an hour, as the plant prints it.
    net: f64,
    /// What the laboratory measured, in the order of `JUDGED`.
    printed: [f64; 3],
    /// The law, the rivals and the variants.
    cases: Vec<(&'static str, [f64; 3])>,
}

impl Run {
    fn new(stack: &str, run: usize) -> Self {
        let case = format!("stack/detroit-{stack}-{run}");
        let of = |what: &str| plant(&case, what);
        let mean = |what: &str| {
            let three: [f64; 3] = std::array::from_fn(|k| of(&format!("{what}_{}", k + 1)));
            three.iter().sum::<f64>() / 3.0
        };
        let law = |what: &str| plant("air/vapor-pressure", what);
        let (dew, pressure) = (of("dew_point") / 10.0, of("air_pressure") / 10.0);
        let vapor = law("factor") * 10_f64.powf(law("slope") * dew / (law("offset") + dew));
        let by_heat = |net: f64| net * 1e6 / plant(SHEET, "net_heat");
        let oxygen = of("oxygen") / 100.0;
        let (net, fuel, own) = if stack == "charge" {
            let net = mean("heat_input");
            let metered = mean("fuel") * 1e3 / 24.0;
            (net, [metered, by_heat(net)], mean("plant_oxygen") / 100.0)
        } else {
            let net = of("firing_rate");
            (net, [by_heat(net); 2], oxygen)
        };
        let mut run = Self {
            oxygen: [oxygen, own],
            damp: vapor / (pressure - vapor),
            fuel,
            net,
            printed: JUDGED.map(of),
            cases: Vec::new(),
            case,
        };
        run.cases = run.calculate();
        run
    }

    fn name(&self) -> &str {
        &self.case["stack/detroit-".len()..]
    }

    fn law(&self, atoms: [f64; 4], scf: f64, oxygen: f64, damp: f64) -> [f64; 3] {
        let gas = flue(atoms, oxygen);
        let water = gas.water + gas.air * damp;
        let dry = gas.dry();
        [
            scf * per_foot3(60.0) * dry / per_foot3(68.0),
            100.0 * water / (dry + water),
            100.0 * gas.carbon_dioxide / dry,
        ]
    }

    /// EPA's method 19: dry gas, wet gas and carbon dioxide of natural gas for its gross heat. The air's water comes with them.
    fn factors(&self, heat: f64) -> [f64; 3] {
        let factor = |what: &str| plant("fuel/method-19", what);
        let left = self.oxygen[0];
        let at_zero = factor("gas_dry_flue_gas") * heat;
        let dry = at_zero * AIR_IN_METHOD / (AIR_IN_METHOD - 100.0 * left);
        let dioxide = factor("gas_carbon_dioxide") * heat / dry;
        // All nitrogen in the gas came with the air.
        let air = dry * (1.0 - left - dioxide) / (1.0 - AIR_OXYGEN);
        let water = factor("gas_wet_flue_gas") * heat - at_zero + air * self.damp;
        [dry, 100.0 * water / (dry + water), 100.0 * dioxide]
    }

    /// Methane that brings the same gross heat.
    fn methane(&self) -> [f64; 3] {
        let own = formation("CH4") - formation("CO2") - 2.0 * (formation("H2O") - condensing());
        let sheet = plant(SHEET, "gross_heat") * BTU / per_foot3(60.0);
        let burned = self.fuel[0] * sheet / own;
        self.law(METHANE, burned, self.oxygen[0], self.damp)
    }

    /// Percent of water that the laboratory's own oxygen and carbon dioxide ask for, if carbon and hydrogen burned. No analysis of the fuel
    /// enters.
    fn water_by_dry_gas(&self) -> f64 {
        let dioxide = self.printed[2] / 100.0;
        let air = (1.0 - self.oxygen[0] - dioxide) / (1.0 - AIR_OXYGEN);
        let burned = 2.0 * (air * AIR_OXYGEN - self.oxygen[0] - dioxide);
        let water = burned + air * self.damp;
        100.0 * water / (1.0 + water)
    }

    /// What another run's answers say about this one: as they are, and for this run's fuel and oxygen. Looked at after the answers were known.
    fn copies(&self, first: &Self) -> [(&'static str, [f64; 3]); 2] {
        let left = (AIR_OXYGEN - self.oxygen[0]) / (AIR_OXYGEN - first.oxygen[0]);
        let [flow, water, dioxide] = first.printed;
        let flow = flow * self.fuel[0] / first.fuel[0] / left;
        [
            ("copy", first.printed),
            ("copy_scaled", [flow, water * left, dioxide * left]),
        ]
    }

    fn calculate(&self) -> Vec<(&'static str, [f64; 3])> {
        let [metered, by_heat] = self.fuel;
        let [left, own] = self.oxygen;
        let gross = metered * plant(SHEET, "gross_heat") / 1e6;
        let mut out = vec![
            ("law", self.law(*FUEL, metered, left, self.damp)),
            ("factors", self.factors(gross)),
            ("factors_net", self.factors(self.net)),
            ("methane", self.methane()),
        ];
        if self.name().starts_with("charge") {
            let heptane = sample([7.0, 16.0, 0.0, 0.0]);
            out.extend([
                ("dry_air", self.law(*FUEL, metered, left, 0.0)),
                ("heat_input", self.law(*FUEL, by_heat, left, self.damp)),
                ("heptane", self.law(heptane, metered, left, self.damp)),
                ("plant_oxygen", self.law(*FUEL, metered, own, self.damp)),
            ]);
        }
        out
    }
}

/// Every number, named and ordered as in `detroit_heaters_reference.tsv`.
fn rows() -> Vec<(String, String, f64)> {
    let mut out = Vec::new();
    let mut add = |case: &str, quantity: &str, value: f64| {
        out.push((case.to_owned(), quantity.to_owned(), value));
    };
    for run in RUNS.iter() {
        for (case, found) in &run.cases {
            for (quantity, value) in JUDGED.iter().zip(found) {
                add(case, &format!("{}:{quantity}", run.name()), *value);
            }
        }
    }
    let burned = flue(*FUEL, 0.0);
    let [carbon, hydrogen, _, oxygen, nitrogen] = ATOM;
    let mass = [carbon, hydrogen, oxygen, nitrogen];
    let mass: f64 = FUEL.iter().zip(mass).map(|(n, m)| n * m).sum();
    let gross = plant(SHEET, "gross_heat");
    add("fuel", "gross_heat", gross);
    add("fuel", "molar_mass", 1e3 * mass);
    let scf = burned.dry() / per_foot3(68.0) * per_foot3(60.0);
    add("fuel", "dry_flue_gas", scf / gross * 1e6);
    // How much oxygen of the air a mole of carbon dioxide took: a measure of the fuel alone, whatever the flow and the spare air.
    add(
        "taken",
        "law",
        AIR_OXYGEN * burned.dry() / burned.carbon_dioxide,
    );
    for run in RUNS.iter() {
        let value = 100.0 * (AIR_OXYGEN - run.oxygen[0]) / run.printed[2];
        add("taken", run.name(), value);
    }
    for run in RUNS.iter() {
        add("water_by_dry_gas", run.name(), run.water_by_dry_gas());
    }
    for run in RUNS.iter() {
        add("damp", run.name(), 100.0 * run.damp);
    }
    for run in &RUNS[1..3] {
        for (case, found) in run.copies(&RUNS[0]) {
            for (quantity, value) in JUDGED.iter().zip(found) {
                add(case, &format!("{}:{quantity}", run.name()), value);
            }
        }
    }
    out
}

/// Root mean square of these misses, in percent.
fn percent(misses: &[f64]) -> f64 {
    100.0 * (misses.iter().map(|m| m * m).sum::<f64>() / misses.len() as f64).sqrt()
}

/// Root mean square miss in percent of one case, for some of the three quantities.
fn rms(runs: &[Run], case: &str, which: &[usize]) -> f64 {
    let mut misses = Vec::new();
    for run in runs {
        let found = run.cases.iter().find(|c| c.0 == case);
        let found = found.expect("a case").1;
        misses.extend(which.iter().map(|&i| found[i] / run.printed[i] - 1.0));
    }
    percent(&misses)
}

#[test]
fn a_second_calculation_gives_the_same_numbers() {
    let table = include_str!("../../../tests/fixtures/plant/detroit_heaters_reference.tsv");
    let ours = rows();
    assert_eq!(ours.len(), table.lines().count() - 1);
    let mut worst = [0.0_f64; 2];
    for ((case, quantity, value), line) in ours.iter().zip(table.lines().skip(1)) {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!([case, quantity], [cells[0], cells[1]]);
        let theirs: f64 = cells[2].parse().expect("a number");
        // The gross heat of the fuel is the sheet's here and NASA's there. It decides how much methane is burned, and the factor of the fuel.
        let by_heat = ["gross_heat", "dry_flue_gas"].contains(&quantity.as_str())
            || (case == "methane" && quantity.ends_with("dry_flow"));
        let worst = &mut worst[usize::from(by_heat)];
        *worst = worst.max((value / theirs - 1.0).abs());
    }
    println!(
        "largest difference {:.1e}, and {:.1e} where the fuel's heat enters",
        worst[0], worst[1]
    );
    assert!(worst[0] < 1e-9 && worst[1] < 1e-3, "{worst:?}");
}

#[test]
fn the_forecast_holds_and_beats_both_rivals() {
    let runs = &RUNS[..3];
    let table = include_str!("../../../tests/fixtures/plant/detroit_heaters_reference.tsv");
    for (run, posted) in runs.iter().zip(POSTED) {
        for (i, quantity) in JUDGED.iter().enumerate() {
            let [law, factors, net, methane] = [0, 1, 2, 3].map(|k| run.cases[k].1[i]);
            let (unit, digit) = if i == 0 { (1e6, 1e-4) } else { (1.0, 1e-2) };
            // One unit of the last digit: 14.315 was posted as 14.31.
            assert!((law / unit - posted[i]).abs() < digit, "{quantity} {law}");
            let start = format!("law\t{}:{quantity}\t", run.name());
            let second = table.lines().find_map(|l| l.strip_prefix(&start));
            println!(
                "number {} {quantity} {} {law:.3} {factors:.3} {net:.3} {methane:.3} {}",
                run.name(),
                run.printed[i],
                second.expect("a row"),
            );
        }
    }
    let all = [0, 1, 2];
    let law = rms(runs, "law", &all);
    let rivals = ["factors", "factors_net", "methane"].map(|c| (c, rms(runs, c, &all)));
    println!("verdict law {law:.2}");
    for (name, miss) in rivals {
        println!("verdict {name} {miss:.2}");
        assert!(law < miss, "{name} {miss}");
    }
    assert!(law < ALLOWED && (law - 2.52).abs() < 0.01, "{law}");
    // The win comes from carbon dioxide alone. In flow and water EPA's factors are nearer.
    for (i, quantity) in JUDGED.iter().enumerate() {
        let [law, factors] = ["law", "factors"].map(|c| rms(runs, c, &[i]));
        println!("verdict law:{quantity} {law:.2}");
        println!("verdict factors:{quantity} {factors:.2}");
        assert_eq!(law < factors, i == 2, "{quantity} {law} {factors}");
    }
    // Without the water in the air the law would have lost to them.
    for case in ["dry_air", "heat_input", "heptane", "plant_oxygen"] {
        let miss = rms(runs, case, &all);
        println!("verdict {case} {miss:.2}");
        assert_eq!(miss < rivals[0].1, case != "dry_air", "{case} {miss}");
    }
    // Once a stack has been measured, scaling that measurement does better than the law. The rule did not ask this.
    let mut copied = [Vec::new(), Vec::new()];
    for run in &runs[1..] {
        for (misses, (_, found)) in copied.iter_mut().zip(run.copies(&runs[0])) {
            misses.extend((0..3).map(|i| found[i] / run.printed[i] - 1.0));
        }
    }
    let [plain, scaled] = copied.map(|misses| percent(&misses));
    let later = rms(&runs[1..], "law", &all);
    println!("verdict later_runs:law {later:.2}");
    println!("verdict later_runs:copy {plain:.2}");
    println!("verdict later_runs:copy_scaled {scaled:.2}");
    assert!(scaled < later && later < plain, "{scaled} {later} {plain}");
}

#[test]
fn the_interheater_would_have_failed_and_contradicts_itself() {
    let (charge, inter) = RUNS.split_at(3);
    let miss = rms(inter, "law", &[0, 1, 2]);
    println!("verdict inter:law {miss:.2}");
    assert!((miss - 21.0).abs() < 0.1, "{miss}");
    for (i, quantity) in JUDGED.iter().enumerate() {
        println!("verdict inter:{quantity} {:.2}", rms(inter, "law", &[i]));
    }
    // The dry gas asks for more water than was found in the first two runs. Everywhere else the two agree.
    for run in RUNS.iter() {
        let short = run.water_by_dry_gas() - run.printed[1];
        println!("verdict short_of_water:{} {short:.2}", run.name());
        let doubtful = ["inter-1", "inter-2"].contains(&run.name());
        let fits = if doubtful {
            short > 3.5
        } else {
            short.abs() < 0.4
        };
        assert!(fits, "{} {short}", run.name());
    }
    // For the printed heat, and after a correction for its lower oxygen, it sends up 12% more dry gas than the charge heater. Four heaters share
    // the stack, and the public file ends before the refinery's log: whether the heat covers all four is not known.
    let per_heat = |run: &Run| {
        let spare = AIR_OXYGEN / (AIR_OXYGEN - run.oxygen[0]);
        run.printed[0] / (plant(&run.case, "firing_rate") * spare)
    };
    let mean = |runs: &[Run]| runs.iter().map(per_heat).sum::<f64>() / 3.0;
    let more = 100.0 * (mean(inter) / mean(charge) - 1.0);
    println!("verdict inter:more_gas_for_its_heat {more:.2}");
    assert!((more - 12.2).abs() < 0.1, "{more}");
}

#[test]
fn the_sheet_agrees_with_itself_and_atoms_close() {
    // The meters count cubic feet at 60 °F and one atmosphere, as the sheet does.
    let sheet = |what: &str| plant(SHEET, what);
    let volume = sheet("gross_heat_by_weight") * sheet("molar_mass") / sheet("gross_heat");
    let own = per_foot3(60.0) / POUND * 1e-3;
    assert!((volume * own - 1.0).abs() < 1e-3, "{volume}");
    // The composition gives its molar mass and its factor for the dry flue gas.
    let found = rows();
    for (quantity, within) in [("molar_mass", 1e-3), ("dry_flue_gas", 5e-3)] {
        let row = found.iter().find(|r| r.0 == "fuel" && r.1 == quantity);
        let ratio = row.expect("a row").2 / sheet(quantity);
        assert!((ratio - 1.0).abs() < within, "{quantity} {ratio}");
    }
    // What goes in comes out, with the water of the air.
    let [carbon, hydrogen, oxygen, nitrogen] = *FUEL;
    for run in &RUNS[..3] {
        let gas = flue(*FUEL, run.oxygen[0]);
        let damp = gas.air * run.damp;
        let water = gas.water + damp;
        let o2 = gas.air * AIR_OXYGEN;
        let n2 = gas.air * (1.0 - AIR_OXYGEN);
        let o2_out = gas.carbon_dioxide + gas.oxygen;
        for (what, entered, leaves) in [
            ("carbon", carbon, gas.carbon_dioxide),
            ("hydrogen", hydrogen + 2.0 * damp, 2.0 * water),
            ("nitrogen", nitrogen + 2.0 * n2, 2.0 * gas.nitrogen),
            ("oxygen", oxygen + 2.0 * o2 + damp, 2.0 * o2_out + water),
        ] {
            assert!((entered - leaves).abs() < 1e-12 * entered, "{what}");
        }
        assert!((gas.oxygen / gas.dry() - run.oxygen[0]).abs() < 1e-12);
    }
    // In all six runs less oxygen was taken for each carbon dioxide than this fuel asks for: the gas was richer in carbon than the sheet says, or
    // the analyzers share a fault.
    let taken: Vec<_> = found.iter().filter(|r| r.0 == "taken").collect();
    let law = taken[0].2;
    for (_, name, value) in &taken[1..] {
        println!("verdict taken:{name} {:.2}", 100.0 * (value / law - 1.0));
        assert!((0.96..0.99).contains(&(value / law)), "{name} {value}");
    }
}
