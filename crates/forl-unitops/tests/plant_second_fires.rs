//! Does FORL know what a second refinery burned, and what left its chimneys?
//!
//! Two forecasts for the refinery of San Martino di Trecate stood on RC-33.38 before their answers were read. The first knows the tonnes of five
//! fuels in three years and at full capacity, their sulfur and two heating values. The second knows each heater's power and each chimney's
//! area and temperature. The fuel oil and the gas are those that a laboratory took apart at Tosco's refinery. The gas is thinned with nitrogen
//! until it has the heating value that Trecate prints. The rivals take official factors for the same tonnes and the same power.
//!
//! Carbon dioxide holds, 1.25% where 5% was allowed. The heat fails with 15.0% and the chimneys with 60.5%, so the level stays at 1. A test
//! here also holds fast where the study contradicts itself. `scripts/plant/second_fires_reference.py` does the sums a second time, and three
//! more variants whose gas has its heat from NASA's heats of formation. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_second_fires.sh`.
#[allow(dead_code)]
mod fires;
mod plant;

use fires::*;
use std::collections::HashMap;
use std::sync::LazyLock;

const PLAN: &str = "refinery/trecate-plan";
const HEATERS: &str = "refinery/trecate-heaters";
const YEARS: [&str; 3] = ["2009", "2010", "2011"];
const BURNED: [&str; 5] = ["fuel_gas", "butane", "kerosene", "fuel_oil", "coke"];
/// The same fuels among the European Union's factors.
const OFFICIAL: [&str; 5] = [
    "refinery_gas",
    "liquefied_gas",
    "kerosene",
    "residual_fuel_oil",
    "petroleum_coke",
];
/// The chimneys that serve only heaters of one row in the table of heats, and those heaters.
const GROUPS: [(&str, &str, &[u32]); 13] = [
    ("1", "crude_3", &[1]),
    ("2", "crude_2_at_capacity", &[2]),
    ("3_4", "reformer", &[3, 4]),
    ("5_13", "cyclic_reformer", &[5, 13]),
    ("7", "vacuum", &[7]),
    ("8", "bitumen", &[8]),
    ("9", "gas_oil_hydrotreater", &[9]),
    ("10", "boiler_1", &[10]),
    ("11", "boiler_2", &[11]),
    ("12", "boiler_3", &[12]),
    ("21", "diesel_hydrotreater", &[21]),
    ("22", "gasoline_hydrotreater", &[22]),
    ("24", "naphtha_hydrotreater", &[24]),
];
/// J, of the international steam table.
const CALORIE: f64 = 4.1868;
/// The share of hydrogen in the coke of FORL's cracker card.
const COKE_HYDROGEN: f64 = 0.07;
const HOURS: f64 = 8_760.0;
const DIOXIDE: f64 = ATOM[0] + 2.0 * ATOM[3];
const SULFUR_DIOXIDE: f64 = ATOM[2] + 2.0 * ATOM[3];

const FIRST: &str = include_str!("../../../tests/fixtures/plant/second_fires_forecast_1.txt");
const SECOND: &str = include_str!("../../../tests/fixtures/plant/second_fires_forecast_2.txt");
const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/second_fires_reference.tsv");

static FIGURES: LazyLock<HashMap<(&str, &str), plant::Figure>> = LazyLock::new(|| {
    let all = plant::figures().into_iter();
    all.map(|f| ((f.case, f.quantity), f)).collect()
});

/// In kg, W, Wh or the printed unit.
fn figure(case: &str, quantity: &str) -> f64 {
    let f = FIGURES.get(&(case, quantity));
    let f = f.unwrap_or_else(|| panic!("no {case} {quantity}"));
    let unit = match f.unit {
        "kt/yr" | "MW" | "MWh/yr" => 1e6,
        "t/yr" | "kW" => 1e3,
        "GWh/yr" => 1e9,
        _ => 1.0,
    };
    f.value() * unit
}

fn year(y: &str) -> String {
    format!("refinery/trecate-{y}")
}

/// J/kg, the mean of the two cases of the sheet.
fn printed_heat(fuel: &str) -> f64 {
    let sum: f64 = [1, 2]
        .map(|n| figure(PLAN, &format!("net_heat_of_{fuel}_{n}")))
        .iter()
        .sum();
    sum / 2.0 * CALORIE * 1e3
}

/// The gas with so much hydrogen or nitrogen that a kilogram gives this net heat, and the share of the gas in it.
fn met(gas: Kilogram, net: f64) -> (Kilogram, f64) {
    let other = if net > gas.net {
        Kilogram::of([0.0, 2.0, 0.0, 0.0, 0.0], -formation("H2O"))
    } else {
        Kilogram::of([0.0, 0.0, 0.0, 0.0, 2.0], 0.0)
    };
    let share = (net - other.net) / (gas.net - other.net);
    assert!((0.0..=1.0).contains(&share), "{share}");
    let atoms = std::array::from_fn(|i| share * gas.atoms[i] + (1.0 - share) * other.atoms[i]);
    (Kilogram { atoms, net }, share)
}

/// From its net heat alone, by the two laws of the National Bureau of Standards of 1929: gravity, then hydrogen. Sulfur is the refinery's.
fn kerosene() -> (Kilogram, f64) {
    let law = |what: &str| figure("oil/nbs-1929", what);
    let net = printed_heat("kerosene");
    let lost =
        (law("steam_of_hydrogen") * law("latent_heat_of_water") - law("volume_correction")) / 100.0;
    // net = top - slope d² - (26 - 15 d) lost
    let a = law("gross_heat_slope");
    let b = -law("hydrogen_slope") * lost;
    let c = net / (CALORIE * 1e3) + 26.0 * lost - law("gross_heat_at_zero");
    let gravity = (-b + (b * b - 4.0 * a * c).sqrt()) / (2.0 * a);
    let hydrogen = (26.0 - law("hydrogen_slope") * gravity) / 100.0;
    let sulfur = figure(PLAN, "sulfur_of_kerosene") / 100.0;
    let share = [1.0 - hydrogen - sulfur, hydrogen, sulfur, 0.0, 0.0];
    let atoms = std::array::from_fn(|i| share[i] / ATOM[i]);
    (Kilogram { atoms, net }, gravity)
}

fn butane() -> Kilogram {
    let burned = 4.0 * formation("CO2") + 5.0 * formation("H2O");
    let heat = figure("fuel/nasa", "normal_butane_formation") - burned;
    Kilogram::of([4.0, 10.0, 0.0, 0.0, 0.0], heat)
}

/// Its heat is not used.
fn coke(hydrogen: f64, sulfur: f64) -> Kilogram {
    let share = [1.0 - hydrogen - sulfur, hydrogen, sulfur, 0.0, 0.0];
    let atoms = std::array::from_fn(|i| share[i] / ATOM[i]);
    Kilogram { atoms, net: 0.0 }
}

/// In the order of `BURNED`.
fn fuels() -> [Kilogram; 5] {
    let [oil, gas] = tosco(&[1, 2]);
    let gas = met(gas, printed_heat("fuel_gas")).0;
    [gas, butane(), kerosene().0, oil, coke(COKE_HYDROGEN, 0.0)]
}

/// Carbon dioxide of each year in t, and heat at full capacity without the coke in MWh.
fn by_atoms(fuels: [Kilogram; 5]) -> Vec<(String, f64)> {
    let sum = |case: &str, of: &dyn Fn(&Kilogram) -> f64| -> f64 {
        let each = BURNED.iter().zip(&fuels);
        each.map(|(name, f)| figure(case, name) * of(f)).sum()
    };
    let mut out: Vec<_> = YEARS
        .iter()
        .map(|y| {
            let moles = sum(&year(y), &|f| f.flue().carbon_dioxide);
            (format!("carbon_dioxide_{y}"), moles * DIOXIDE / 1e3)
        })
        .collect();
    // The coke counts with a heat of zero.
    out.push(("heat_without_coke".into(), sum(PLAN, &|f| f.net) / 3.6e9));
    out
}

/// The same with the European Union's default factors.
fn by_factors() -> Vec<(String, f64)> {
    let eu = |name: &str, what: &str| figure("fuel/eu-defaults", &format!("{name}_{what}"));
    let sum = |case: &str, of: &dyn Fn(&str) -> f64| -> f64 {
        let each = BURNED.iter().zip(OFFICIAL);
        each.map(|(name, official)| figure(case, name) * of(official))
            .sum()
    };
    let mut out: Vec<_> = YEARS
        .iter()
        .map(|y| {
            let kg = sum(&year(y), &|f| eu(f, "heat") * eu(f, "carbon_dioxide") / 1e3);
            (format!("carbon_dioxide_{y}"), kg / 1e3)
        })
        .collect();
    let heat = sum(PLAN, &|f| {
        if f == "petroleum_coke" {
            0.0
        } else {
            eu(f, "heat") * 1e6
        }
    });
    out.push(("heat_without_coke".into(), heat / 3.6e9));
    out
}

/// Moles of wet gas from a kilogram.
fn wet(fuel: &Kilogram, _: &str, oxygen: f64) -> f64 {
    let flue = fuel.flue_at(oxygen);
    flue.dry() + flue.water
}

/// The same by the wet and the dry factor of method 19 for the fuel's gross heat.
fn wet_by_method(fuel: &Kilogram, name: &str, oxygen: f64) -> f64 {
    let factor = |what: &str| figure("fuel/method-19", &format!("{name}_{what}_flue_gas"));
    let foot3 = factor("wet") + factor("dry") * 100.0 * oxygen / (20.9 - 100.0 * oxygen);
    let mole = R * (ZERO + 20.0) / ATMOSPHERE;
    foot3 * FOOT3 / (1e6 * BTU) * fuel.gross() / mole
}

#[derive(Clone, Copy, PartialEq)]
enum Power {
    Printed,
    Design,
    OfTheYear,
}

/// W.
fn power(group: &str, heater: &str, which: Power) -> f64 {
    let unit = if group == "2" { "crude_2" } else { heater };
    let get = |name: &str, what: &str| figure(HEATERS, &format!("{name}_{what}"));
    match which {
        Power::Printed => get(heater, "power"),
        Power::Design => get(unit, "power"),
        Power::OfTheYear if heater.starts_with("boiler_") => {
            get(heater, "power") * get("boilers", "heat") / HOURS / get("boilers", "power")
        }
        Power::OfTheYear => get(unit, "heat") / HOURS,
    }
}

type Moles = fn(&Kilogram, &str, f64) -> f64;

/// m³/s of wet gas in each group. The fuel oil goes to the third crude unit alone, at its rate over a full year. Everything else burns gas.
fn chimneys(oxygen: f64, moles: Moles, which: Power) -> Vec<(String, f64)> {
    let [gas, _, _, oil, _] = fuels();
    let each = [moles(&gas, "gas", oxygen), moles(&oil, "oil", oxygen)];
    let of = |(group, heater, those): (&str, &str, &[u32])| {
        let burned = if group == "1" {
            figure(PLAN, "fuel_oil") / (HOURS * 3_600.0)
        } else {
            0.0
        };
        let rest = (power(group, heater, which) - burned * oil.net) / gas.net;
        assert!(rest > 0.0, "{group}");
        // Two chimneys of one group have the same speed.
        let (mut area, mut cold) = (0.0, 0.0);
        for n in those {
            let chimney = |what: &str| figure(&format!("refinery/trecate-chimney-{n}"), what);
            area += chimney("area");
            cold += chimney("area") / chimney("temperature");
        }
        let moles = rest * each[0] + burned * each[1];
        let volume = moles * R / ATMOSPHERE * area / cold;
        (format!("flue_gas_{group}"), volume)
    };
    GROUPS.map(of).to_vec()
}

type Rows = Vec<(String, String, f64)>;

fn rows() -> Rows {
    let mut out = Rows::new();
    let mut add = |case: &str, all: Vec<(String, f64)>| {
        out.extend(all.into_iter().map(|(q, v)| (case.to_owned(), q, v)));
    };
    let law = fuels();
    let with = |i: usize, fuel: Kilogram| {
        let mut all = law;
        all[i] = fuel;
        by_atoms(all)
    };
    add("law", by_atoms(law));
    add("official", by_factors());
    add("laboratory_gas", with(0, tosco(&[1, 2])[1]));
    add("coke_hydrogen_6", with(4, coke(0.06, 0.0)));
    add("coke_hydrogen_9", with(4, coke(0.09, 0.0)));
    let sulfur = figure(PLAN, "sulfur_of_coke") / 100.0;
    add("coke_with_sulfur", with(4, coke(COKE_HYDROGEN, sulfur)));
    let mut fuel = Vec::new();
    for (name, f) in BURNED.iter().zip(&law) {
        fuel.push((format!("carbon_{name}"), 100.0 * f.atoms[0] * ATOM[0]));
        if *name != "coke" {
            fuel.push((format!("net_heat_{name}"), f.net / 1e3));
        }
    }
    let gas = tosco(&[1, 2])[1];
    let share = met(gas, printed_heat("fuel_gas")).1;
    fuel.push(("laboratory_gas_share".into(), share));
    fuel.push(("laboratory_gas_heat".into(), gas.net / 1e3));
    fuel.push(("gravity_kerosene".into(), kerosene().1));
    add("fuel", fuel);
    for y in YEARS {
        let sulfur: f64 = ["fuel_gas", "kerosene", "fuel_oil", "coke"]
            .map(|f| figure(&year(y), f) * figure(PLAN, &format!("sulfur_of_{f}")) / 100.0)
            .iter()
            .sum();
        let dioxide = sulfur * SULFUR_DIOXIDE / ATOM[2] / 1e3;
        let each = BURNED.iter().zip(&law);
        let gas: f64 = each
            .map(|(name, f)| figure(&year(y), name) * f.flue().dry() * NORMAL)
            .sum();
        add(
            "law",
            vec![
                (format!("sulfur_dioxide_{y}"), dioxide),
                (format!("flue_gas_{y}"), gas / 1e6),
            ],
        );
    }
    add("law", chimneys(OXYGEN, wet, Power::Printed));
    add("official", chimneys(OXYGEN, wet_by_method, Power::Printed));
    add("oxygen_2", chimneys(0.02, wet, Power::Printed));
    add("oxygen_6", chimneys(0.06, wet, Power::Printed));
    add("heat_of_the_year", chimneys(OXYGEN, wet, Power::OfTheYear));
    add("design_power", chimneys(OXYGEN, wet, Power::Design));
    out
}

fn of(rows: &Rows, case: &str, quantity: &str) -> f64 {
    let row = rows.iter().find(|r| r.0 == case && r.1 == quantity);
    row.unwrap_or_else(|| panic!("{case} {quantity}")).2
}

/// What a year's pollutant and its concentration ask for, in millions of Nm³.
fn gas_by(pollutant: &str, y: &str) -> f64 {
    // kg over mg/Nm³ is millions of Nm³.
    figure(&year(y), pollutant) / figure(&year(y), &format!("{pollutant}_in_the_gas"))
}

/// The refinery's own number for a foretold one, in the forecast's unit.
fn answer(quantity: &str) -> f64 {
    if quantity == "heat_without_coke" {
        // The cracker's row holds the heat of its coke. In its place stands its heater at the printed power for the whole year.
        let get = |what: &str| figure(HEATERS, what);
        return (get("all_heat") - get("cracker_heat") + get("cracker_power") * HOURS) / 1e6;
    }
    let (what, last) = quantity.rsplit_once('_').expect("a name");
    if YEARS.contains(&last) {
        return if what == "flue_gas" {
            (gas_by("sulfur_dioxide", last) + gas_by("nitrogen_oxides", last)) / 2.0
        } else {
            figure(&year(last), what) / 1e3
        };
    }
    let group = quantity.strip_prefix("flue_gas_");
    let those = GROUPS
        .iter()
        .find(|g| Some(g.0) == group)
        .expect("a group")
        .2;
    let chimney = |n: &u32, what: &str| figure(&format!("refinery/trecate-chimney-{n}"), what);
    those
        .iter()
        .map(|n| chimney(n, "speed") * chimney(n, "area"))
        .sum()
}

fn miss(rows: &Rows, case: &str, quantity: &str) -> f64 {
    100.0 * (of(rows, case, quantity) / answer(quantity) - 1.0)
}

/// Percent.
fn rms(rows: &Rows, case: &str, those: &[String]) -> f64 {
    let squares: f64 = those.iter().map(|q| miss(rows, case, q).powi(2)).sum();
    (squares / those.len() as f64).sqrt()
}

fn each_year(what: &str) -> Vec<String> {
    YEARS.map(|y| format!("{what}_{y}")).to_vec()
}

fn groups() -> Vec<String> {
    GROUPS.map(|g| format!("flue_gas_{}", g.0)).to_vec()
}

#[test]
fn a_second_calculation_gives_the_same_numbers() {
    let ours = rows();
    let mut left: HashMap<(&str, &str), f64> = REFERENCE
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            ((cells[0], cells[1]), cells[2].parse().expect("a number"))
        })
        .collect();
    let mut worst = 0.0_f64;
    for (case, quantity, value) in &ours {
        let theirs = left.remove(&(case.as_str(), quantity.as_str()));
        let theirs = theirs.unwrap_or_else(|| panic!("{case} {quantity}"));
        worst = worst.max((value / theirs - 1.0).abs());
    }
    println!("{} numbers, largest difference {worst:.1e}", ours.len());
    assert!(worst < 5e-5, "{worst}");
    // Three gases have their heat from NASA's heats of formation, and only the second calculation knows those.
    let mut others: Vec<_> = left.keys().map(|k| k.0).collect();
    others.sort_unstable();
    others.dedup();
    assert_eq!(
        others,
        ["detroit_gas", "detroit_gas_met", "heats_of_formation"]
    );
}

#[test]
fn both_forecasts_are_those_on_the_bead() {
    let ours = rows();
    let mut seen = 0;
    for line in FIRST.lines().chain(SECOND.lines()) {
        let cells: Vec<_> = line.split_whitespace().collect();
        if ["law", "official"].contains(&cells[0]) {
            let posted: f64 = cells[2].parse().expect("a number");
            let value = of(&ours, cells[0], cells[1]);
            assert!((value / posted - 1.0).abs() < 5e-5, "{line}: {value}");
            seen += 1;
        }
    }
    assert_eq!(seen, 2 * (4 + 13) + 3 + 3);
}

#[test]
fn carbon_dioxide_holds_and_heat_and_chimneys_fail() {
    let rows = rows();
    let [dioxide, heat, gas] = [
        each_year("carbon_dioxide"),
        vec!["heat_without_coke".into()],
        groups(),
    ];
    let second = |case: &str, quantity: &str| -> f64 {
        let start = format!("{case}\t{quantity}\t");
        let line = REFERENCE.lines().find(|l| l.starts_with(&start));
        let line = line.expect("a row");
        line[start.len()..].parse().expect("a number")
    };
    for q in dioxide.iter().chain(&heat).chain(&gas) {
        println!(
            "number {q} {:.3} {:.3} {:.3} {:.3}",
            answer(q),
            of(&rows, "law", q),
            of(&rows, "official", q),
            second("law", q),
        );
    }
    let say = |name: &str, case: &str, those: &[String]| -> f64 {
        let value = rms(&rows, case, those);
        println!("verdict {name}:{case} {value:.2}");
        value
    };
    let near = |value: f64, stated: f64, digits: f64| {
        assert!((value - stated).abs() <= digits, "{value} is not {stated}");
    };
    // At most 5 percent, and nearer than the official factors.
    near(say("carbon_dioxide", "law", &dioxide), 1.25, 5e-3);
    near(say("carbon_dioxide", "official", &dioxide), 2.73, 5e-3);
    for (case, stated) in [
        ("laboratory_gas", 1.61),
        ("coke_hydrogen_6", 1.07),
        ("coke_hydrogen_9", 1.75),
        ("coke_with_sulfur", 1.53),
    ] {
        near(say("carbon_dioxide", case, &dioxide), stated, 5e-3);
    }
    // At most 5 percent.
    near(say("heat", "law", &heat), 14.96, 5e-3);
    near(say("heat", "official", &heat), 8.03, 5e-3);
    // At most 10 percent, and nearer than method 19.
    near(say("chimneys", "law", &gas), 60.5, 0.05);
    near(say("chimneys", "official", &gas), 61.8, 0.05);
    for (case, stated) in [
        ("oxygen_2", 56.5),
        ("oxygen_6", 78.3),
        ("heat_of_the_year", 29.6),
        ("design_power", 63.7),
    ] {
        near(say("chimneys", case, &gas), stated, 0.06);
    }
    // Five groups are near all the same.
    for q in ["1", "2", "3_4", "7", "22"] {
        let off = miss(&rows, "law", &format!("flue_gas_{q}"));
        assert!(off.abs() < 2.4, "{q} {off}");
    }
    // Told in advance, but not judged by the rule, and reported.
    near(
        say("gas_of_the_year", "law", &each_year("flue_gas")),
        52.3,
        0.05,
    );
    near(
        say("sulfur_dioxide", "law", &each_year("sulfur_dioxide")),
        32.4,
        0.06,
    );
}

/// Found after the score. None of it enters a forecast.
#[test]
fn the_study_contradicts_itself() {
    let rows = rows();
    // The speed in the bitumen heater's chimney asks for twelve times the heater's power.
    let more = answer("flue_gas_8") / of(&rows, "law", "flue_gas_8");
    let needs = figure(HEATERS, "bitumen_power") * more / 1e6;
    println!("verdict bitumen_heater_needs {needs:.1}");
    assert!((needs - 17.7).abs() < 0.05 && more > 11.8);
    // Three heaters give more heat in a year than their power allows, and the boilers and the gas turbine give exactly all of it.
    let hours = |unit: &str| {
        let [heat, power] =
            ["heat", "power"].map(|what| figure(HEATERS, &format!("{unit}_{what}")));
        heat / power
    };
    for unit in ["vacuum", "gasoline_hydrotreater", "bitumen"] {
        assert!(hours(unit) > 1.13 * HOURS, "{unit} {}", hours(unit));
    }
    for unit in ["boilers", "cogeneration"] {
        assert!((hours(unit) - HOURS).abs() < 1e-6, "{unit}");
    }
    // The rows of the table add up to its total.
    let all = FIGURES.values().filter(|f| f.case == HEATERS);
    let sum: f64 = all
        .filter(|f| f.quantity.ends_with("_heat") && f.quantity != "all_heat")
        .map(|f| figure(HEATERS, f.quantity))
        .sum();
    assert!((sum - figure(HEATERS, "all_heat")).abs() < 1.5e6, "{sum}");
    // Two pollutants ask for the same gas, twice what the fuels give with 3% of oxygen.
    for y in YEARS {
        let [sulfur, nitrogen] = ["sulfur_dioxide", "nitrogen_oxides"].map(|p| gas_by(p, y));
        assert!((sulfur / nitrogen - 1.0).abs() < 1e-4, "{y}");
        let ratio = sulfur / of(&rows, "law", &format!("flue_gas_{y}"));
        println!("verdict gas_over_fuels:{y} {ratio:.3}");
        assert!((2.0..2.2).contains(&ratio), "{y} {ratio}");
    }
    // Each printed area is that of the printed diameter.
    for n in GROUPS.iter().flat_map(|g| g.2) {
        let chimney = |what: &str| figure(&format!("refinery/trecate-chimney-{n}"), what);
        let round = std::f64::consts::PI / 4.0 * chimney("diameter").powi(2);
        assert!((round / chimney("area") - 1.0).abs() < 0.015, "{n}");
    }
}

#[test]
fn atoms_close_and_a_gas_meets_its_heat() {
    let air = forl_unitops::heater::flue::AIR_OXYGEN;
    for (name, fuel) in BURNED.iter().zip(fuels()) {
        let kg: f64 = fuel.atoms.iter().zip(ATOM).map(|(n, m)| n * m).sum();
        assert!((kg - 1.0).abs() < 1e-12, "{name} {kg}");
        for left in [0.02, OXYGEN, 0.06] {
            let flue = fuel.flue_at(left);
            assert!((flue.oxygen / flue.dry() - left).abs() < 1e-12);
            let oxides = flue.carbon_dioxide + flue.sulfur_dioxide + flue.oxygen;
            let brought = 2.0 * flue.air * air + fuel.atoms[3];
            assert!((brought / (2.0 * oxides + flue.water) - 1.0).abs() < 1e-12);
        }
    }
    let gas = tosco(&[1, 2])[1];
    // Thinned with nitrogen below its own heat, enriched with hydrogen above it.
    for (factor, more) in [(0.9, 4), (1.1, 1)] {
        let (other, share) = met(gas, factor * gas.net);
        assert!(share < 1.0 && other.net == factor * gas.net);
        assert!(other.atoms[more] > gas.atoms[more] && other.atoms[0] < gas.atoms[0]);
    }
    assert_eq!(met(gas, gas.net).1, 1.0);
}

#[test]
#[should_panic(expected = "-")]
fn no_mixture_gives_less_than_no_heat() {
    met(tosco(&[1, 2])[1], -1.0);
}
