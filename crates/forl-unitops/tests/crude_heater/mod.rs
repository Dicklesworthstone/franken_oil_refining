//! Crude heater 11H13 of Tosco's refinery in Bakersfield on 18 and 19 June 1981, as DeRosier and DaRos (EPA-600/7-84-074b) print it.
//!
//! The crude's flow, temperatures and pressures come from the control room every hour, the gas from a meter with a known error, the oil from the
//! carbon in the stack. The crude's boiling curve was not measured: every crude of `crude_cuts.tsv` with nearly the same density stands in for
//! it, and the median counts. All of this stood on the bead (RC-33.26) before the first calculation.
#![allow(dead_code)]

use super::plant::plant;
use forl_thermo_bridge::gas::GasData;
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3, heat, molar_mass};
use forl_unitops::crude::tower::flash;
use forl_unitops::heater::flue::{FlueError, FlueGas, Fuel};

const CASE: &str = "crude-heater/tosco";
const HOURS: &str = include_str!("../../../../tests/fixtures/plant/crude_heater.tsv");
const CRUDES: &str = include_str!("../../../../tests/fixtures/plant/crude_cuts.tsv");
pub const DAYS: [usize; 2] = [1, 2];
/// Lost through the walls. Invented.
const WALLS: f64 = 0.02;
/// Handwriting that can be read in two ways: day, time, column and the other reading.
const OTHER: [(usize, &str, &str, f64); 2] = [
    (1, "16:50", "out_east", 646.0),
    (2, "10:00", "out_psig", 34.0),
];
/// Of carbon, hydrogen, sulfur, oxygen and nitrogen, g/mol.
const ATOMS: [(&str, f64); 5] = [
    ("carbon", 12.011),
    ("hydrogen", 1.008),
    ("sulfur", 32.06),
    ("oxygen", 15.999),
    ("nitrogen", 14.007),
];
/// Atoms of carbon and hydrogen in the columns of the gas laboratory. "Total C6 plus" counts as hexane.
const MOLECULES: [(&str, f64, f64); 13] = [
    ("hydrogen", 0.0, 2.0),
    ("carbon_monoxide", 1.0, 0.0),
    ("methane", 1.0, 4.0),
    ("ethane", 2.0, 6.0),
    ("ethylene", 2.0, 4.0),
    ("propane", 3.0, 8.0),
    ("propylene", 3.0, 6.0),
    ("isobutane", 4.0, 10.0),
    ("normal_butane", 4.0, 10.0),
    ("butenes", 4.0, 8.0),
    ("isopentane", 5.0, 12.0),
    ("normal_pentane", 5.0, 12.0),
    ("hexanes_and_heavier", 6.0, 14.0),
];

const ZERO_K: f64 = 273.15;
const BTU: f64 = 1_055.055_852_62;
const POUND: f64 = 0.453_592_37;
const FOOT3: f64 = 0.028_316_846_592;
const BARREL: f64 = 0.158_987_294_928;
const PSI: f64 = 6_894.757_293_168;
const INCH_HG: f64 = 3_386.389;

fn kelvin(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) / 1.8 + ZERO_K
}

/// Moles in a cubic foot at one atmosphere.
fn per_foot3(fahrenheit: f64) -> f64 {
    101_325.0 * FOOT3 / 8.314_462_618 / kelvin(fahrenheit)
}

fn mixed(oil: &Fuel, gas: &Fuel, oil_share: f64) -> Fuel {
    let of = |o: f64, g: f64| oil_share * o + (1.0 - oil_share) * g;
    Fuel {
        carbon: of(oil.carbon, gas.carbon),
        hydrogen: of(oil.hydrogen, gas.hydrogen),
        sulfur: of(oil.sulfur, gas.sulfur),
        oxygen: of(oil.oxygen, gas.oxygen),
        nitrogen: of(oil.nitrogen, gas.nitrogen),
    }
}

/// J/kg of an oil at equilibrium.
fn content(cuts: &Cuts, [kelvin, pascal]: [f64; 2]) -> f64 {
    let vapor = flash(cuts, kelvin, pascal, 0.0).expect("an oil");
    let cut = |((kg, vapor), &gravity): ((&f64, &f64), &f64)| {
        let heat = heat(kelvin, gravity);
        (kg - vapor) * heat.liquid + vapor * heat.vapor
    };
    let cuts = cuts.kg_h.iter().zip(&vapor).zip(&cuts.gravity);
    cuts.map(cut).sum()
}

/// 1 kg/h of a crude in cuts of 10 K, and whether `Cuts` takes it. The two heaviest cuts of Helm have gravities of 1.045 and 1.051, beyond the
/// 1.044 at which `Cuts` ends. The rule on the bead counts Helm, so its cuts are weighed here: those of a crude 2% lighter, each made heavier
/// by as much.
fn weighed(curve: &[[f64; 2]], density: f64) -> (Cuts, bool) {
    const LIGHTER: f64 = 0.98;
    if let Ok(cuts) = Cuts::new(curve, 1.0, 1e-3 / density, 10.0) {
        return (cuts, true);
    }
    let mut cuts = Cuts::new(curve, 1.0, 1e-3 / (LIGHTER * density), 10.0).expect("a crude");
    for i in 0..cuts.gravity.len() {
        cuts.gravity[i] /= LIGHTER;
        cuts.kg_kmol[i] = molar_mass(cuts.boiling_k[i], cuts.gravity[i]);
    }
    (cuts, false)
}

/// Every crude with a density in g/cm³ within 0.02 of this one, and whether `Cuts` takes it.
fn stand_ins(density: f64) -> Vec<(&'static str, Cuts, bool)> {
    let mut whole = std::collections::BTreeMap::new();
    let mut ends: Vec<f64> = Vec::new();
    let mut found = Vec::new();
    for line in CRUDES.lines().skip(1) {
        let cells: Vec<&'static str> = line.split('\t').collect();
        let numbers = || {
            let cells = cells[4].split(' ').map(|c| c.replace(',', "."));
            cells.map(|c| c.parse::<f64>().expect("a number"))
        };
        match (cells[0], cells[2]) {
            ("0", "yield") => {
                let end = |cut: &str| cut.split_once('-').expect("two ends").1.to_owned();
                // The residue has no upper end: all has boiled at 900 °C.
                ends = cells[4]
                    .split(' ')
                    .map(|cut| end(cut).parse().unwrap_or(900.0))
                    .collect();
            }
            (nr, "whole") if nr != "0" => {
                whole.insert(cells[1], numbers().next().expect("a density"));
            }
            (nr, "yield") if nr != "0" => {
                let yields: Vec<f64> = numbers().collect();
                // What the yields lack is gas.
                let mut below = 1.0 - yields.iter().sum::<f64>() / 100.0;
                let mut curve = vec![[0.0, 0.0]];
                for (&end, percent) in ends.iter().zip(&yields) {
                    below += percent / 100.0;
                    if end == 900.0 {
                        curve.push([end, 1.0]);
                    } else if below > curve[curve.len() - 1][1] + 1e-12 {
                        curve.push([end, below]);
                    }
                }
                found.push((cells[1], curve));
            }
            _ => {}
        }
    }
    found.retain(|(name, _)| (whole[name] - density).abs() <= 0.02);
    found
        .into_iter()
        .map(|(name, curve)| {
            let (cuts, taken) = weighed(&curve, whole[name]);
            (name, cuts, taken)
        })
        .collect()
}

fn middle(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    (values[(n - 1) / 2] + values[n / 2]) / 2.0
}

/// One day at the heater.
pub struct Day {
    number: usize,
    hours: Vec<Vec<(&'static str, Option<f64>)>>,
    /// Atoms for each joule.
    oil: Fuel,
    gas: Fuel,
    /// J/kg and J/mol.
    oil_heat: f64,
    gas_heat: f64,
}

/// What was varied after the verdict, one change at a time.
#[derive(Clone, Copy)]
struct Setup {
    walls: f64,
    stack_f: f64,
    air_f: f64,
    oil_share: f64,
}

impl Day {
    pub fn new(number: usize, other_digits: bool) -> Self {
        let mut lines = HOURS.lines();
        let names: Vec<&'static str> = lines.next().expect("names").split('\t').collect();
        let mut hours = Vec::new();
        for line in lines {
            let cells: Vec<&'static str> = line.split('\t').collect();
            if cells[0] != number.to_string() {
                continue;
            }
            let mut row: Vec<_> = names
                .iter()
                .zip(&cells)
                .map(|(&n, c)| (n, c.parse().ok()))
                .collect();
            for (day, time, column, value) in OTHER {
                if other_digits && (day, time) == (number, cells[2]) {
                    let cell = row.iter_mut().find(|(n, _)| *n == column);
                    cell.expect("a column").1 = Some(value);
                }
            }
            hours.push(row);
        }
        let of = |quantity: &str| plant(&format!("{CASE}-{number}"), quantity);
        let oil_heat = of("oil_heating_value") * BTU / POUND;
        let gas_heat = of("gas_heating_value") * BTU / per_foot3(60.0);
        let [carbon, hydrogen, sulfur, oxygen, nitrogen] =
            ATOMS.map(|(name, grams)| of(&format!("oil_{name}")) / 100.0 / grams * 1e3 / oil_heat);
        let atoms = |count: fn(&(&str, f64, f64)) -> f64| {
            let part = |m: &(&str, f64, f64)| of(&format!("gas_{}", m.0)) / 100.0 * count(m);
            MOLECULES.iter().map(part).sum::<f64>() / gas_heat
        };
        Self {
            number,
            hours,
            oil: Fuel {
                carbon,
                hydrogen,
                sulfur,
                oxygen,
                nitrogen,
            },
            gas: Fuel {
                carbon: atoms(|m| m.1),
                hydrogen: atoms(|m| m.2),
                sulfur: 0.0,
                oxygen: of("gas_carbon_monoxide") / 100.0 / gas_heat,
                nitrogen: 2.0 * of("gas_nitrogen") / 100.0 / gas_heat,
            },
            oil_heat,
            gas_heat,
        }
    }

    pub fn of(&self, quantity: &str) -> f64 {
        plant(&format!("{CASE}-{}", self.number), quantity)
    }

    fn mean(&self, name: &str) -> f64 {
        let cells = self.hours.iter().flatten();
        let seen: Vec<f64> = cells.filter(|c| c.0 == name).filter_map(|c| c.1).collect();
        seen.iter().sum::<f64>() / seen.len() as f64
    }

    /// g/cm³ at 60 °F.
    fn density(&self) -> f64 {
        141.5 / (131.5 + self.of("crude_api")) * WATER_KG_M3 / 1e3
    }

    fn crude_kg_h(&self) -> f64 {
        let barrels = self.mean("crude") * plant(CASE, "crude_reading_unit") / 24.0;
        barrels * BARREL * self.density() * 1e3
    }

    /// K and Pa.
    fn ends(&self) -> [[f64; 2]; 2] {
        let barometer = self.of("barometer") * INCH_HG;
        let mean = |a: &str, b: &str| (self.mean(a) + self.mean(b)) / 2.0;
        [
            [
                kelvin(self.mean("in")),
                mean("in_east_psig", "in_west_psig") * PSI + barometer,
            ],
            [
                kelvin(mean("out_east", "out_west")),
                self.mean("out_psig") * PSI + barometer,
            ],
        ]
    }

    /// J/h for each crude that stands in, and whether `Cuts` takes that crude.
    fn taken_up(&self) -> Vec<(&'static str, f64, bool)> {
        let [cold, hot] = self.ends();
        let up = |cuts: &Cuts| (content(cuts, hot) - content(cuts, cold)) * self.crude_kg_h();
        let crudes = stand_ins(self.density());
        let crudes = crudes.iter();
        crudes
            .map(|(n, cuts, taken)| (*n, up(cuts), *taken))
            .collect()
    }

    /// Dry cubic feet a minute at 68 °F in the stack, by the formula of the contractor's sheet.
    fn stack_minute(&self) -> f64 {
        let hot = self.of("stack_temperature") + 460.0;
        let speed = self.of("stack_speed") * plant(CASE, "stack_area");
        let dry = 60.0 * (1.0 - self.of("stack_water")) * speed;
        dry * 528.0 / hot * self.of("stack_pressure") / 29.92
    }

    /// J/h of gas and of oil.
    fn fired(&self, meter: f64, by_sulfur: bool) -> [f64; 2] {
        let units = self.mean("gas") * plant(CASE, "gas_reading_unit") / 24.0;
        let gas = units * meter * per_foot3(60.0) * self.gas_heat;
        let minute = if self.number == 1 {
            self.of("stack_dry_flow")
        } else {
            self.stack_minute()
        };
        let dry = minute * 60.0 * per_foot3(68.0);
        let oil = if by_sulfur {
            let wet = dry / (1.0 - self.of("stack_water"));
            wet * self.of("sulfur_dioxide_wet") / 1e6 / self.oil.sulfur
        } else {
            let carbon = dry * self.of("carbon_dioxide_dry") / 100.0;
            (carbon - gas * self.gas.carbon) / self.oil.carbon
        };
        [gas, oil]
    }

    fn flue(&self, oil_share: f64) -> Result<FlueGas, FlueError> {
        let fuel = mixed(&self.oil, &self.gas, oil_share);
        FlueGas::new(&fuel, self.of("oxygen_dry") / 100.0)
    }

    fn setup(&self) -> Setup {
        Setup {
            walls: WALLS,
            stack_f: self.of("stack_temperature"),
            air_f: (plant(CASE, "air_lowest") + plant(CASE, "air_highest")) / 2.0,
            oil_share: self.of("oil_share_of_heat") / 100.0,
        }
    }

    fn efficiency(&self, data: &GasData, s: Setup) -> Result<f64, FlueError> {
        let loss = self
            .flue(s.oil_share)?
            .loss(data, kelvin(s.stack_f), kelvin(s.air_f))?;
        Ok(1.0 - loss - s.walls)
    }

    /// Every number of the day, named and ordered as in `crude_heater_reference.tsv`. Heats are in J/h.
    pub fn rows(&self, data: &GasData) -> Result<Vec<(String, f64)>, FlueError> {
        let base = self.setup();
        let up = self.taken_up();
        let values = || up.iter().map(|u| u.1);
        let duty = middle(values().collect());
        let [gas, oil] = self.fired(plant(CASE, "gas_meter_factor"), false);
        let flue = self.flue(base.oil_share)?;
        let efficiency = self.efficiency(data, base)?;
        let [inlet, outlet] = self.ends();
        let share = self.mean("crude") * plant(CASE, "crude_reading_unit");
        let nameplate = plant(CASE, "heat_capacity") * 1e6 * BTU;
        let mut rows = vec![
            ("crude".to_owned(), self.crude_kg_h()),
            ("inlet_kelvin".to_owned(), inlet[0]),
            ("outlet_kelvin".to_owned(), outlet[0]),
            ("outlet_pascal".to_owned(), outlet[1]),
        ];
        rows.extend(up.iter().map(|u| (format!("taken_up_{}", u.0), u.1)));
        let mut add = |name: &str, value: f64| rows.push((name.to_owned(), value));
        add("taken_up", duty);
        add("gas_heat", gas);
        add("oil_heat", oil);
        add("measured", gas + oil);
        add("efficiency", efficiency);
        add("foretold", duty / efficiency);
        add("habit", duty / 0.8);
        add(
            "nameplate",
            nameplate * share / plant(CASE, "crude_capacity"),
        );
        add("co2", 100.0 * flue.carbon_dioxide / flue.dry());
        add("water", 100.0 * flue.water / (flue.dry() + flue.water));
        add("stack_minute", self.stack_minute());
        let lowest = values().fold(f64::INFINITY, f64::min);
        let highest = values().fold(0.0, f64::max);
        add("foretold_lowest_crude", lowest / efficiency);
        add("foretold_highest_crude", highest / efficiency);
        let taken = up.iter().filter(|u| u.2).map(|u| u.1).collect();
        add("foretold_crudes_in_range", middle(taken) / efficiency);
        for (name, setup) in [
            (
                "walls_1",
                Setup {
                    walls: 0.01,
                    ..base
                },
            ),
            (
                "walls_4",
                Setup {
                    walls: 0.04,
                    ..base
                },
            ),
            (
                "thermocouple",
                Setup {
                    stack_f: self.mean("stack"),
                    ..base
                },
            ),
            (
                "air_75",
                Setup {
                    air_f: 75.0,
                    ..base
                },
            ),
            (
                "air_102",
                Setup {
                    air_f: 102.0,
                    ..base
                },
            ),
            (
                "own_shares",
                Setup {
                    oil_share: oil / (gas + oil),
                    ..base
                },
            ),
        ] {
            let name = format!("foretold_{name}");
            add(&name, duty / self.efficiency(data, setup)?);
        }
        let other = Self::new(self.number, true).taken_up();
        let other = middle(other.iter().map(|u| u.1).collect());
        add("foretold_other_digits", other / efficiency);
        add(
            "measured_by_sulfur",
            self.fired(plant(CASE, "gas_meter_factor"), true)
                .iter()
                .sum(),
        );
        add(
            "measured_meter_as_read",
            self.fired(1.0, false).iter().sum(),
        );
        Ok(rows)
    }
}
