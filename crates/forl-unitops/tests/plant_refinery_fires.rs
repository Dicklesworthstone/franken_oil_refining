//! Does FORL know what a whole refinery burned in a year, and what left its two main chimneys?
//!
//! The forecast for Taranto in 2005 stood on RC-33.28 before the refinery's heating values, heat and chimneys were read. It knows the tonnes of
//! three fuels in each unit, and what the two hydrogen units took and gave. The fuel oil and the fuel gas are those that a laboratory took apart
//! at another refinery, Tosco's. The off-gas follows from atoms. The rivals take official factors for the same tonnes.
//!
//! The forecast fails its rule: 17.6% where 10% was allowed. It is nearer than both rivals. The refinery's own numbers contradict each other, and
//! a test here holds that fast too. `scripts/plant/refinery_fires_reference.py` does the sums a second time. There the fuel gas has its heat
//! from NASA's heats of formation, here from the laboratory's calorimeter. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_refinery_fires.sh`.
mod plant;

use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::records::liquid_water;
use forl_unitops::heater::flue::{FlueGas, Fuel};
use plant::plant;

const YEAR: &str = "refinery/taranto-2005";
const PLAN: &str = "refinery/taranto-plan";
const FUELS: [&str; 3] = ["fuel_oil", "fuel_gas", "off_gas"];
const CHIMNEYS: [(&str, &[&str]); 2] = [
    (
        "e1",
        &["crude_units", "naphtha_hydrotreater", "reformer", "hds_1"],
    ),
    (
        "e2",
        &[
            "cracker",
            "hds_2",
            "claus",
            "est",
            "hydrogen_from_naphtha",
            "hydrogen_from_gas",
        ],
    ),
];
const JUDGED: [&str; 8] = [
    "heat_fuel_oil",
    "heat_fuel_gas",
    "heat_off_gas",
    "heat_of_the_year",
    "carbon_dioxide_e1",
    "carbon_dioxide_e2",
    "flue_gas_e1",
    "flue_gas_e2",
];
/// As posted on the bead at 12:30:12 UTC on 2026-12-23, in the order of `JUDGED`: kJ/kg, MWh, t and Nm3/h.
const POSTED: [f64; 8] = [
    41_244.0,
    46_645.0,
    7_660.0,
    3_898_290.0,
    353_003.0,
    586_478.0,
    161_590.0,
    225_805.0,
];
/// Percent, the largest root mean square miss for level 2.
const ALLOWED: f64 = 10.0;
/// The sheets of both chimneys count a full year, and dry gas with 3% of oxygen.
const HOURS: f64 = 8_760.0;
const OXYGEN: f64 = 0.03;
/// Percent of the hydrogen made that leaves with the off-gas: the purifier's maker prints a recovery of 87.0%.
const LOST: f64 = 13.0;

const R: f64 = 8.314_462_618;
const ATMOSPHERE: f64 = 101_325.0;
const ZERO: f64 = 273.15;
/// Nm3 of a mole.
const NORMAL: f64 = R * ZERO / ATMOSPHERE;
const BTU: f64 = 1_055.055_852_62;
const POUND: f64 = 0.453_592_37;
const FOOT3: f64 = 0.028_316_846_592;
/// Of carbon, hydrogen, sulfur, oxygen and nitrogen, kg/mol.
const ATOM: [f64; 5] = [0.012_011, 0.001_008, 0.032_06, 0.015_999, 0.014_007];
const ELEMENTS: [&str; 5] = ["carbon", "hydrogen", "sulfur", "oxygen", "nitrogen"];
/// Atoms of carbon, hydrogen, oxygen and nitrogen in the columns of the gas laboratory. "Total C6 plus" counts as hexane.
const COLUMNS: [(&str, [f64; 4]); 14] = [
    ("hydrogen", [0.0, 2.0, 0.0, 0.0]),
    ("carbon_monoxide", [1.0, 0.0, 1.0, 0.0]),
    ("methane", [1.0, 4.0, 0.0, 0.0]),
    ("ethane", [2.0, 6.0, 0.0, 0.0]),
    ("ethylene", [2.0, 4.0, 0.0, 0.0]),
    ("propane", [3.0, 8.0, 0.0, 0.0]),
    ("propylene", [3.0, 6.0, 0.0, 0.0]),
    ("isobutane", [4.0, 10.0, 0.0, 0.0]),
    ("normal_butane", [4.0, 10.0, 0.0, 0.0]),
    ("butenes", [4.0, 8.0, 0.0, 0.0]),
    ("isopentane", [5.0, 12.0, 0.0, 0.0]),
    ("normal_pentane", [5.0, 12.0, 0.0, 0.0]),
    ("hexanes_and_heavier", [6.0, 14.0, 0.0, 0.0]),
    ("nitrogen", [0.0, 0.0, 0.0, 2.0]),
];
/// Atoms of carbon, hydrogen and oxygen. Water leaves the last place, because the forecast has none in its off-gas.
const PARTS: [(&str, &str, [f64; 3]); 5] = [
    ("methane", "CH4", [1.0, 4.0, 0.0]),
    ("carbon_monoxide", "CO", [1.0, 0.0, 1.0]),
    ("carbon_dioxide", "CO2", [1.0, 0.0, 2.0]),
    ("hydrogen", "H2", [0.0, 2.0, 0.0]),
    ("water", "H2O", [0.0, 2.0, 1.0]),
];
/// Atoms of carbon and hydrogen in a molecule of each hydrogen unit's feed.
const FEEDS: [(&str, [f64; 2]); 2] = [("naphtha", [5.0, 12.0]), ("gas", [1.0, 4.0])];

type Rows = Vec<(String, String, f64)>;

/// A kilogram: its atoms in mol, in the order of `ELEMENTS`, and its net heat in J.
#[derive(Clone, Copy, Debug)]
struct Kilogram {
    atoms: [f64; 5],
    net: f64,
}

impl Kilogram {
    /// Of any amount.
    fn of(atoms: [f64; 5], net: f64) -> Self {
        let kg: f64 = atoms.iter().zip(ATOM).map(|(n, m)| n * m).sum();
        Self {
            atoms: atoms.map(|n| n / kg),
            net: net / kg,
        }
    }

    fn mean(all: &[Self]) -> Self {
        let n = all.len() as f64;
        Self {
            atoms: std::array::from_fn(|i| all.iter().map(|k| k.atoms[i]).sum::<f64>() / n),
            net: all.iter().map(|k| k.net).sum::<f64>() / n,
        }
    }

    fn gross(&self) -> f64 {
        self.net + self.atoms[1] / 2.0 * condensing()
    }

    /// FORL's own law for a flue gas.
    fn flue(&self) -> FlueGas {
        let [carbon, hydrogen, sulfur, oxygen, nitrogen] = self.atoms;
        let fuel = Fuel {
            carbon,
            hydrogen,
            sulfur,
            oxygen,
            nitrogen,
        };
        FlueGas::new(&fuel, OXYGEN).expect("a fuel")
    }
}

fn data() -> GasData {
    GasData::gri30().expect("the gas data")
}

/// J/mol of a gas at 25 °C.
fn formation(gas: &str) -> f64 {
    data().record(gas).expect("a gas").formation()
}

/// J that a mole of water gives off when it condenses at 25 °C.
fn condensing() -> f64 {
    formation("H2O") - liquid_water().formation()
}

/// The two fuels of Tosco's heater, by the mean of these days.
fn tosco(days: &[usize]) -> [Kilogram; 2] {
    let of = |day: usize, what: &str| plant(&format!("crude-heater/tosco-{day}"), what);
    let oils: Vec<_> = days
        .iter()
        .map(|&day| {
            let share = ELEMENTS.map(|e| of(day, &format!("oil_{e}")));
            let sum: f64 = share.iter().sum();
            let atoms: [f64; 5] = std::array::from_fn(|i| share[i] / sum / ATOM[i]);
            let gross = of(day, "oil_heating_value") * BTU / POUND;
            Kilogram::of(atoms, gross - atoms[1] / 2.0 * condensing())
        })
        .collect();
    let mean = |what: &str| days.iter().map(|&d| of(d, what)).sum::<f64>() / days.len() as f64;
    let mut atoms = [0.0; 5];
    for (name, [c, h, o, n]) in COLUMNS {
        let moles = mean(&format!("gas_{name}")) / 100.0;
        for (sum, count) in atoms.iter_mut().zip([c, h, 0.0, o, n]) {
            *sum += moles * count;
        }
    }
    // The laboratory burned a cubic foot at 60 °F.
    let moles = ATMOSPHERE * FOOT3 / R / ((60.0 - 32.0) / 1.8 + ZERO);
    let gross = mean("gas_heating_value") * BTU / moles;
    let gas = Kilogram::of(atoms, gross - atoms[1] / 2.0 * condensing());
    [Kilogram::mean(&oils), gas]
}

/// Mol of carbon, hydrogen and oxygen atoms that a kilogram of the unit's feed leaves behind when the printed hydrogen has gone, and kg of feed.
fn left(unit: &str, [c, h]: [f64; 2]) -> ([f64; 3], f64) {
    let [fed, steam, made] = ["feed", "steam", "hydrogen"]
        .map(|what| plant(YEAR, &format!("hydrogen_from_{unit}_{what}")));
    let molecule = c * ATOM[0] + h * ATOM[1];
    let water = steam / fed / (2.0 * ATOM[1] + ATOM[3]);
    let product = made / fed / (2.0 * ATOM[1]);
    let hydrogen = h / molecule + 2.0 * water - 2.0 * product;
    ([c / molecule, hydrogen, water], fed)
}

/// Mol of methane, carbon monoxide, carbon dioxide and hydrogen from a kilogram of feed. Nothing if a part would be negative.
fn off_gas(unit: &str, feed: [f64; 2], lost: f64) -> Option<[f64; 4]> {
    let ([c, h, o], fed) = left(unit, feed);
    let product = plant(YEAR, &format!("hydrogen_from_{unit}_hydrogen")) / fed / (2.0 * ATOM[1]);
    let gone = product * lost / (100.0 - lost);
    let methane = (h - 2.0 * gone) / 4.0;
    let dioxide = o - (c - methane);
    let parts = [methane, c - methane - dioxide, dioxide, gone];
    parts.iter().all(|n| *n >= 0.0).then_some(parts)
}

/// J/mol of net heat of each of `PARTS`.
fn heats() -> [f64; 5] {
    let [dioxide, water] = ["CO2", "H2O"].map(formation);
    PARTS.map(|(_, gas, [c, h, _])| formation(gas) - c * dioxide - h / 2.0 * water)
}

fn burnable(moles: [f64; 4]) -> Kilogram {
    let count = |e: usize| {
        moles
            .iter()
            .zip(PARTS)
            .map(|(n, p)| n * p.2[e])
            .sum::<f64>()
    };
    let net = moles.iter().zip(heats()).map(|(n, q)| n * q).sum();
    Kilogram::of([count(0), count(1), 0.0, count(2), 0.0], net)
}

/// The refinery's off-gas, that of both units together.
fn off_gases(naphtha: [f64; 2], lost: f64, shifted: bool) -> Kilogram {
    let mut sum = [0.0; 4];
    for (unit, feed) in [("naphtha", naphtha), FEEDS[1]] {
        let fed = left(unit, feed).1;
        let parts = off_gas(unit, feed, lost).expect("an off-gas");
        sum = std::array::from_fn(|i| sum[i] + fed * parts[i]);
    }
    if shifted {
        // Each mole of monoxide becomes one of dioxide. Its hydrogen joins the product.
        sum[2] += std::mem::take(&mut sum[1]);
    }
    burnable(sum)
}

/// J/kg: the least net heat that the diagram's tonnes allow, whatever the reactors did. It stands at a corner, where no more than three of the
/// five gases are left.
fn poorest_off_gas() -> f64 {
    let heats = heats();
    let det = |m: [[f64; 3]; 3]| {
        let minor = |i: usize, j: usize| m[1][i] * m[2][j] - m[1][j] * m[2][i];
        m[0][0] * minor(1, 2) - m[0][1] * minor(0, 2) + m[0][2] * minor(0, 1)
    };
    let (mut joules, mut kilograms) = (0.0, 0.0);
    for (unit, feed) in FEEDS {
        let (atoms, fed) = left(unit, feed);
        let mut least = f64::INFINITY;
        for a in 0..5 {
            for b in a + 1..5 {
                for c in b + 1..5 {
                    let three = [a, b, c].map(|i| PARTS[i].2);
                    let whole = det(three);
                    if whole.abs() < 1e-9 {
                        continue;
                    }
                    let moles: [f64; 3] = std::array::from_fn(|i| {
                        let mut swapped = three;
                        swapped[i] = atoms;
                        det(swapped) / whole
                    });
                    if moles.iter().all(|n| *n >= -1e-9) {
                        let [x, y, z] = moles;
                        least = least.min(x * heats[a] + y * heats[b] + z * heats[c]);
                    }
                }
            }
        }
        joules += fed * least;
        kilograms += fed * (atoms[0] * ATOM[0] + atoms[1] * ATOM[1] + atoms[2] * ATOM[3]);
    }
    joules / kilograms
}

/// kg of a fuel in the units of a chimney. A unit without the fuel has no row.
fn burned_in(units: &[&str], fuel: &str) -> f64 {
    let rows = plant::figures();
    let mine = |f: &&plant::Figure| {
        let unit = f
            .quantity
            .strip_suffix(fuel)
            .and_then(|u| u.strip_suffix('_'));
        f.case == YEAR && unit.is_some_and(|u| units.contains(&u))
    };
    rows.iter().filter(mine).map(|f| f.value() * 1e6).sum()
}

const DIOXIDE: f64 = ATOM[0] + 2.0 * ATOM[3];

fn law(fuels: [Kilogram; 3]) -> Vec<(String, f64)> {
    let mut out: Vec<_> = FUELS
        .iter()
        .zip(&fuels)
        .map(|(name, f)| (format!("heat_{name}"), f.net / 1e3))
        .collect();
    let year = FUELS.iter().zip(&fuels);
    let year: f64 = year
        .map(|(name, f)| plant(YEAR, &format!("all_{name}")) * 1e6 * f.net)
        .sum();
    out.push(("heat_of_the_year".into(), year / 3.6e9));
    for (chimney, units) in CHIMNEYS {
        let sum = |of: &dyn Fn(&Kilogram) -> f64| -> f64 {
            let each = FUELS.iter().zip(&fuels);
            each.map(|(name, f)| burned_in(units, name) * of(f)).sum()
        };
        let mut add = |what: &str, value: f64| out.push((format!("{what}_{chimney}"), value));
        add(
            "carbon_dioxide",
            sum(&|f| f.flue().carbon_dioxide) * DIOXIDE / 1e3,
        );
        add("flue_gas", sum(&|f| f.flue().dry()) * NORMAL / HOURS);
        let sulfur = sum(&|f| f.flue().sulfur_dioxide) * (ATOM[2] + 2.0 * ATOM[3]) / 1e3;
        add("sulfur_dioxide_of_the_fuel", sulfur);
    }
    out
}

/// Official factors for the same tonnes: the European Union's for heat and carbon, method 19 of the US for the flue gas. The off-gas counts as
/// refinery gas or not at all. The method wants gross heat, and the ratio of gross to net is FORL's.
fn accountant([oil, gas]: [Kilogram; 2], count_off_gas: bool) -> Vec<(String, f64)> {
    let eu = |what: &str| plant("fuel/eu-defaults", what);
    let gas_heat = eu("refinery_gas_heat");
    let last = if count_off_gas { gas_heat } else { 0.0 };
    let heat = [eu("residual_fuel_oil_heat"), gas_heat, last];
    let of_gas = eu("refinery_gas_carbon_dioxide");
    let carbon = [eu("residual_fuel_oil_carbon_dioxide"), of_gas, of_gas];
    let wet = [oil.gross() / oil.net, gas.gross() / gas.net];
    let per_joule = |what: &str| plant("fuel/method-19", what) * FOOT3 / (1e6 * BTU);
    let flue = [
        wet[0] * per_joule("oil_dry_flue_gas"),
        wet[1] * per_joule("gas_dry_flue_gas"),
        wet[1] * per_joule("gas_dry_flue_gas"),
    ];
    let mut out: Vec<_> = (0..3)
        .map(|i| (format!("heat_{}", FUELS[i]), heat[i] * 1e3))
        .collect();
    let year: f64 = (0..3)
        .map(|i| plant(YEAR, &format!("all_{}", FUELS[i])) * heat[i] * 1e12)
        .sum();
    out.push(("heat_of_the_year".into(), year / 3.6e9));
    for (chimney, units) in CHIMNEYS {
        let joules: [f64; 3] = std::array::from_fn(|i| burned_in(units, FUELS[i]) * heat[i] * 1e6);
        let sum = |of: [f64; 3]| -> f64 { joules.iter().zip(of).map(|(j, x)| j * x).sum() };
        out.push((format!("carbon_dioxide_{chimney}"), sum(carbon) / 1e12));
        // The method puts 20.9% of oxygen into the air and measures at 20 °C.
        let spare = 20.9 / (20.9 - 100.0 * OXYGEN);
        let normal = ZERO / (ZERO + 20.0);
        out.push((
            format!("flue_gas_{chimney}"),
            sum(flue) * spare * normal / HOURS,
        ));
    }
    out
}

/// What the refinery prints, in the order of `JUDGED`.
fn printed() -> [f64; 8] {
    [
        plant(PLAN, "net_heat_of_fuel_oil") * 1e3,
        plant(PLAN, "net_heat_of_fuel_gas") * 1e3,
        plant(PLAN, "net_heat_of_off_gas"),
        plant(YEAR, "heat_from_fuel"),
        plant(YEAR, "carbon_dioxide_e1") / 1e3,
        plant(YEAR, "carbon_dioxide_e2") / 1e3,
        plant(YEAR, "flue_gas_e1") * 1e3,
        plant(YEAR, "flue_gas_e2") * 1e3,
    ]
}

/// Every number, named and ordered as in `refinery_fires_reference.tsv`.
fn rows() -> Rows {
    let [oil, gas] = tosco(&[1, 2]);
    let pentane = FEEDS[0].1;
    let off = off_gases(pentane, LOST, false);
    let mut out: Rows = Vec::new();
    let mut add = |case: &str, found: Vec<(String, f64)>| {
        out.extend(found.into_iter().map(|(q, v)| (case.to_owned(), q, v)));
    };
    add("law", law([oil, gas, off]));
    add("accountant", accountant([oil, gas], true));
    add("without_off_gas", accountant([oil, gas], false));
    for (case, lost) in [("lost_11.0", 11.0), ("lost_8.5", 8.5)] {
        add(case, law([oil, gas, off_gases(pentane, lost, false)]));
    }
    for day in [1, 2] {
        let [oil, gas] = tosco(&[day]);
        add(&format!("day_{day}"), law([oil, gas, off]));
    }
    add(
        "hexane",
        law([oil, gas, off_gases([6.0, 14.0], LOST, false)]),
    );
    add("shifted", law([oil, gas, off_gases(pentane, LOST, true)]));
    for (unit, feed) in FEEDS {
        let parts = off_gas(unit, feed, LOST).expect("an off-gas");
        let sum: f64 = parts.iter().sum();
        let share = parts.iter().zip(PARTS);
        let share = share.map(|(n, p)| (p.0.to_owned(), 100.0 * n / sum));
        add(&format!("off_gas_from_{unit}"), share.collect());
    }
    let [
        heat_oil,
        heat_gas,
        heat_off,
        _,
        co2_1,
        co2_2,
        flue_1,
        flue_2,
    ] = printed();
    let share = |tonnes: f64, flow: f64| 100.0 * tonnes * 1e3 / DIOXIDE * NORMAL / HOURS / flow;
    let shares = [("e1", share(co2_1, flue_1)), ("e2", share(co2_2, flue_2))];
    add(
        "printed",
        shares.map(|(e, v)| (format!("dioxide_{e}"), v)).to_vec(),
    );
    let alone = FUELS.iter().zip([oil, gas, off]).map(|(name, f)| {
        let flue = f.flue();
        let percent = 100.0 * flue.carbon_dioxide / flue.dry();
        (format!("dioxide_{name}"), percent)
    });
    add("alone", alone.collect());
    add(
        "atoms",
        vec![("poorest_off_gas".into(), poorest_off_gas() / 1e3)],
    );
    let tonnes = FUELS.map(|name| plant(YEAR, &format!("all_{name}")));
    let heats = [heat_oil, heat_gas, heat_off];
    let year: f64 = tonnes.iter().zip(heats).map(|(t, h)| t * h * 1e9).sum();
    add(
        "printed",
        vec![("heat_by_heating_values".into(), year / 3.6e9)],
    );
    let more = FUELS.iter().zip(tonnes).map(|(name, t)| {
        let plan = plant(PLAN, &format!("all_{name}"));
        (format!("over_2005_{name}"), plan / t)
    });
    add("plan", more.collect());
    out
}

fn of(rows: &Rows, case: &str, quantity: &str) -> f64 {
    let row = rows.iter().find(|r| r.0 == case && r.1 == quantity);
    row.unwrap_or_else(|| panic!("{case} {quantity}")).2
}

/// Percent, over the numbers for which `counts` holds.
fn rms(rows: &Rows, case: &str, counts: fn(&str) -> bool) -> f64 {
    let pairs = JUDGED.iter().zip(printed()).filter(|(q, _)| counts(q));
    let misses: Vec<f64> = pairs
        .map(|(q, p)| 100.0 * (of(rows, case, q) / p - 1.0))
        .collect();
    (misses.iter().map(|m| m * m).sum::<f64>() / misses.len() as f64).sqrt()
}

#[test]
fn a_second_calculation_gives_the_same_numbers() {
    let table = include_str!("../../../tests/fixtures/plant/refinery_fires_reference.tsv");
    let ours = rows();
    assert_eq!(ours.len(), table.lines().count() - 1);
    let mut worst = [0.0_f64; 2];
    for ((case, quantity, value), line) in ours.iter().zip(table.lines().skip(1)) {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!([case, quantity], [cells[0], cells[1]]);
        let theirs: f64 = cells[2].parse().expect("a number");
        // Without its off-gas the accountant has a heat of zero.
        let off = if theirs == 0.0 {
            value.abs()
        } else {
            (value / theirs - 1.0).abs()
        };
        // The heat of the fuel gas comes from a calorimeter here and from heats of formation there. It enters the accountant's flue gas too,
        // by the ratio of gross to net.
        let by_gas = if ["accountant", "without_off_gas"].contains(&case.as_str()) {
            quantity.starts_with("flue_gas")
        } else {
            ["heat_fuel_gas", "heat_of_the_year"].contains(&quantity.as_str())
        };
        let worst = &mut worst[usize::from(by_gas)];
        *worst = worst.max(off);
    }
    println!(
        "largest difference {:.1e}, and {:.1e} where the fuel gas's heat enters",
        worst[0], worst[1]
    );
    assert!(worst[0] < 5e-5 && worst[1] < 1e-3, "{worst:?}");
}

#[test]
fn the_forecast_fails_its_rule_and_beats_both_rivals() {
    let table = include_str!("../../../tests/fixtures/plant/refinery_fires_reference.tsv");
    let second = |case: &str, quantity: &str| -> f64 {
        let start = format!("{case}\t{quantity}\t");
        let line = table.lines().find(|l| l.starts_with(&start));
        line.expect("a row")[start.len()..]
            .parse()
            .expect("a number")
    };
    let rows = rows();
    for ((quantity, plant), posted) in JUDGED.iter().zip(printed()).zip(POSTED) {
        let law = of(&rows, "law", quantity);
        // The post has at most six digits, and its fuel gas has the heat from NASA's data.
        assert!((law / posted - 1.0).abs() < 1e-3, "{quantity}: {law}");
        println!(
            "number taranto-2005 {quantity} {plant:.1} {law:.1} {:.1} {:.1} {:.1}",
            of(&rows, "accountant", quantity),
            of(&rows, "without_off_gas", quantity),
            second("law", quantity),
        );
    }
    let all = |_: &str| true;
    let seven = |q: &str| q != "heat_off_gas";
    let miss = rms(&rows, "law", all);
    let rival = rms(&rows, "accountant", all);
    let [mine, theirs] = ["law", "without_off_gas"].map(|case| rms(&rows, case, seven));
    println!("verdict law {miss:.2}");
    println!("verdict accountant {rival:.2}");
    println!("verdict law:seven {mine:.2}");
    println!("verdict without_off_gas:seven {theirs:.2}");
    assert!(miss < rival && mine < theirs);
    assert!(miss > ALLOWED && (miss - 17.6).abs() < 0.1, "{miss}");
    // No variant that the rule names would have passed either.
    for case in [
        "lost_11.0",
        "lost_8.5",
        "day_1",
        "day_2",
        "hexane",
        "shifted",
    ] {
        let miss = rms(&rows, case, all);
        println!("verdict {case} {miss:.2}");
        assert!(miss > ALLOWED, "{case} {miss}");
    }
}

/// Found after the score. None of it enters the forecast.
#[test]
fn the_refinerys_own_numbers_contradict_each_other() {
    let rows = rows();
    let [.., off, year, _, _, _, _] = printed();
    // Atoms allow no off-gas as poor as the printed one.
    let poorest = of(&rows, "atoms", "poorest_off_gas");
    println!("verdict poorest_off_gas {poorest:.1}");
    assert!((poorest - 6_405.0).abs() < 5.0 && off < 0.86 * poorest);
    // E1 burns no off-gas, and yet its gas is richer in carbon dioxide than that of fuel oil alone.
    assert_eq!(burned_in(CHIMNEYS[0].1, "off_gas"), 0.0);
    let chimney = of(&rows, "printed", "dioxide_e1");
    let oil = of(&rows, "alone", "dioxide_fuel_oil");
    println!("verdict dioxide_e1 {chimney:.2}");
    println!("verdict dioxide_oil_alone {oil:.2}");
    assert!(chimney > 1.17 * oil && oil > of(&rows, "alone", "dioxide_fuel_gas"));
    // The year's heat is the tonnes times the heating values, within half a percent, so it tests nothing by itself.
    let product = of(&rows, "printed", "heat_by_heating_values");
    assert!((product / year - 1.0).abs() < 5e-3, "{product} {year}");
    // And the plan at full capacity is the year times 1.1: no second test.
    for fuel in FUELS {
        let more = of(&rows, "plan", &format!("over_2005_{fuel}"));
        assert!((more - 1.1).abs() < 5e-4, "{fuel} {more}");
    }
}

#[test]
fn sulfur_of_another_refinery_comes_near() {
    let rows = rows();
    let e1 = of(&rows, "law", "sulfur_dioxide_of_the_fuel_e1");
    let e2 = of(&rows, "law", "sulfur_dioxide_of_the_fuel_e2");
    let off = [
        e1 / (plant(YEAR, "sulfur_dioxide_e1") / 1e3) - 1.0,
        e2 / plant(YEAR, "sulfur_dioxide_of_the_fuel_e2") - 1.0,
    ];
    println!("verdict sulfur_dioxide_e1 {:.2}", 100.0 * off[0]);
    println!("verdict sulfur_dioxide_e2 {:.2}", 100.0 * off[1]);
    assert!((off[0] - 0.082).abs() < 1e-3 && (off[1] + 0.135).abs() < 1e-3);
}

#[test]
fn atoms_close_and_nonsense_is_refused() {
    let [oil, gas] = tosco(&[1, 2]);
    let off = off_gases(FEEDS[0].1, LOST, false);
    for fuel in [oil, gas, off] {
        let [c, h, s, o, n] = fuel.atoms;
        let flue = fuel.flue();
        let air = forl_unitops::heater::flue::AIR_OXYGEN;
        let brought = [2.0 * flue.air * air + o, 2.0 * flue.air * (1.0 - air) + n];
        let oxides = flue.carbon_dioxide + flue.sulfur_dioxide + flue.oxygen;
        let left = [2.0 * oxides + flue.water, 2.0 * flue.nitrogen];
        for (a, b) in brought.iter().zip(left) {
            assert!((a / b - 1.0).abs() < 1e-12, "{a} {b}");
        }
        assert!((flue.carbon_dioxide - c).abs() < 1e-12 && (flue.water - h / 2.0).abs() < 1e-12);
        assert!((flue.sulfur_dioxide - s).abs() < 1e-12);
        assert!((flue.oxygen / flue.dry() - OXYGEN).abs() < 1e-12);
    }
    for (unit, feed) in FEEDS {
        let parts = off_gas(unit, feed, LOST).expect("an off-gas");
        let (atoms, fed) = left(unit, feed);
        let gone = parts[3];
        for (e, want) in atoms.iter().enumerate() {
            let have: f64 = parts.iter().zip(PARTS).map(|(n, p)| n * p.2[e]).sum();
            assert!((have / want - 1.0).abs() < 1e-12, "{unit} {e}");
        }
        // What the atoms leave weighs what the diagram prints, within the last digit of its four flows.
        let kg = atoms[0] * ATOM[0] + atoms[1] * ATOM[1] + atoms[2] * ATOM[3];
        let made = plant(YEAR, &format!("hydrogen_from_{unit}_off_gas_made"));
        assert!((kg * fed - made).abs() < 0.2, "{unit}: {} {made}", kg * fed);
        assert!(gone > 0.0);
        // More hydrogen than the atoms can spare.
        assert_eq!(off_gas(unit, feed, 30.0), None);
    }
    // The feed of the second unit is no heavier than methane: with ethane its off-gas would hold less than no methane. And that of the first is
    // no methane, or its off-gas would hold less than no monoxide.
    assert_eq!(off_gas("gas", [2.0, 6.0], LOST), None);
    assert_eq!(off_gas("naphtha", [1.0, 4.0], LOST), None);
}
