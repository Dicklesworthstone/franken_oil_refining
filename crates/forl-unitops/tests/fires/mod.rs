//! What burned at a refinery: the fuel oil and the gas that a laboratory took apart, and the off-gas of two hydrogen units, which follows from
//! atoms. `plant_refinery_fires.rs` explains the choices and holds them against a whole refinery.
use super::plant::{self, plant};
use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::records::liquid_water;
use forl_unitops::heater::flue::{AIR_OXYGEN, FlueGas, Fuel};
use forl_unitops::network::det;

pub const YEAR: &str = "refinery/taranto-2005";
pub const FUELS: [&str; 3] = ["fuel_oil", "fuel_gas", "off_gas"];
pub const OXYGEN: f64 = 0.03;
/// Percent of the hydrogen made that leaves with the off-gas: the purifier's maker prints a recovery of 87.0%.
pub const LOST: f64 = 13.0;

pub const R: f64 = 8.314_462_618;
pub const ATMOSPHERE: f64 = 101_325.0;
pub const ZERO: f64 = 273.15;
/// Nm3 of a mole.
pub const NORMAL: f64 = R * ZERO / ATMOSPHERE;

pub const BTU: f64 = 1_055.055_852_62;
pub const POUND: f64 = 0.453_592_37;
pub const FOOT3: f64 = 0.028_316_846_592;
/// Of carbon, hydrogen, sulfur, oxygen and nitrogen, kg/mol.
pub const ATOM: [f64; 5] = [0.012_011, 0.001_008, 0.032_06, 0.015_999, 0.014_007];

pub const ELEMENTS: [&str; 5] = ["carbon", "hydrogen", "sulfur", "oxygen", "nitrogen"];
/// Atoms of carbon, hydrogen, oxygen and nitrogen in the columns of the gas laboratory. "Total C6 plus" counts as hexane.
pub const COLUMNS: [(&str, [f64; 4]); 14] = [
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
pub const PARTS: [(&str, &str, [f64; 3]); 5] = [
    ("methane", "CH4", [1.0, 4.0, 0.0]),
    ("carbon_monoxide", "CO", [1.0, 0.0, 1.0]),
    ("carbon_dioxide", "CO2", [1.0, 0.0, 2.0]),
    ("hydrogen", "H2", [0.0, 2.0, 0.0]),
    ("water", "H2O", [0.0, 2.0, 1.0]),
];

/// Atoms of carbon and hydrogen in a molecule of each hydrogen unit's feed.
pub const FEEDS: [(&str, [f64; 2]); 2] = [("naphtha", [5.0, 12.0]), ("gas", [1.0, 4.0])];

/// A kilogram: its atoms in mol, in the order of `ELEMENTS`, and its net heat in J.
#[derive(Clone, Copy, Debug)]
pub struct Kilogram {
    pub atoms: [f64; 5],
    pub net: f64,
}

impl Kilogram {
    /// Of any amount.
    pub fn of(atoms: [f64; 5], net: f64) -> Self {
        let kg: f64 = atoms.iter().zip(ATOM).map(|(n, m)| n * m).sum();
        Self {
            atoms: atoms.map(|n| n / kg),
            net: net / kg,
        }
    }

    pub fn mean(all: &[Self]) -> Self {
        let n = all.len() as f64;
        Self {
            atoms: std::array::from_fn(|i| all.iter().map(|k| k.atoms[i]).sum::<f64>() / n),
            net: all.iter().map(|k| k.net).sum::<f64>() / n,
        }
    }

    pub fn gross(&self) -> f64 {
        self.net + self.atoms[1] / 2.0 * condensing()
    }

    /// FORL's own law for a flue gas, at the oxygen that Italian sheets refer to.
    pub fn flue(&self) -> FlueGas {
        self.flue_at(OXYGEN)
    }

    pub fn flue_at(&self, left: f64) -> FlueGas {
        let [carbon, hydrogen, sulfur, oxygen, nitrogen] = self.atoms;
        let fuel = Fuel {
            carbon,
            hydrogen,
            sulfur,
            oxygen,
            nitrogen,
        };
        FlueGas::new(&fuel, left).expect("a fuel")
    }
}

pub fn data() -> GasData {
    GasData::gri30().expect("the gas data")
}

/// J/mol of a gas at 25 °C.
pub fn formation(gas: &str) -> f64 {
    data().record(gas).expect("a gas").formation()
}

/// J that a mole of water gives off when it condenses at 25 °C.
pub fn condensing() -> f64 {
    formation("H2O") - liquid_water().formation()
}

/// The two fuels of Tosco's heater, by the mean of these days.
pub fn tosco(days: &[usize]) -> [Kilogram; 2] {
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
pub fn left(unit: &str, [c, h]: [f64; 2]) -> ([f64; 3], f64) {
    let [fed, steam, made] = ["feed", "steam", "hydrogen"]
        .map(|what| plant(YEAR, &format!("hydrogen_from_{unit}_{what}")));
    let molecule = c * ATOM[0] + h * ATOM[1];
    let water = steam / fed / (2.0 * ATOM[1] + ATOM[3]);
    let product = made / fed / (2.0 * ATOM[1]);
    let hydrogen = h / molecule + 2.0 * water - 2.0 * product;
    ([c / molecule, hydrogen, water], fed)
}

/// Mol of methane, carbon monoxide, carbon dioxide and hydrogen from a kilogram of feed. Nothing if a part would be negative.
pub fn off_gas(unit: &str, feed: [f64; 2], lost: f64) -> Option<[f64; 4]> {
    let ([c, h, o], fed) = left(unit, feed);
    let product = plant(YEAR, &format!("hydrogen_from_{unit}_hydrogen")) / fed / (2.0 * ATOM[1]);
    let gone = product * lost / (100.0 - lost);
    let methane = (h - 2.0 * gone) / 4.0;
    let dioxide = o - (c - methane);
    let parts = [methane, c - methane - dioxide, dioxide, gone];
    parts.iter().all(|n| *n >= 0.0).then_some(parts)
}

/// J/mol of net heat of each of `PARTS`.
pub fn heats() -> [f64; 5] {
    let [dioxide, water] = ["CO2", "H2O"].map(formation);
    PARTS.map(|(_, gas, [c, h, _])| formation(gas) - c * dioxide - h / 2.0 * water)
}

pub fn burnable(moles: [f64; 4]) -> Kilogram {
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
pub fn off_gases(naphtha: [f64; 2], lost: f64, shifted: bool) -> Kilogram {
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

/// The units that send their flue gas to each of the two main chimneys.
pub const CHIMNEYS: [(&str, &[&str]); 2] = [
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

/// kg of a fuel in the units of a chimney. A unit without the fuel has no row.
pub fn burned_in(units: &[&str], fuel: &str) -> f64 {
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

/// The laboratory's sheet of the fuel gas of a refinery in Detroit.
pub const SHEET: &str = "stack/detroit-fuel";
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
/// Moles in a cubic foot at one atmosphere.
pub fn per_foot3(fahrenheit: f64) -> f64 {
    ATMOSPHERE * FOOT3 / R / ((fahrenheit - 32.0) / 1.8 + ZERO)
}

/// Atoms in a mole of the sheet's gas, whose heaviest part has these atoms.
pub fn sample(heaviest: [f64; 4]) -> [f64; 4] {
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
pub fn flue([carbon, hydrogen, oxygen, nitrogen]: [f64; 4], left: f64) -> FlueGas {
    let fuel = Fuel {
        carbon,
        hydrogen,
        sulfur: 0.0,
        oxygen,
        nitrogen,
    };
    FlueGas::new(&fuel, left).expect("a fuel that burns")
}

/// Moles of water with a mole of dry air, from its dew point in °C and its pressure in hPa.
pub fn damp(dew: f64, pressure: f64) -> f64 {
    let law = |what: &str| plant("air/vapor-pressure", what);
    let vapor = law("factor") * det::pow(10.0, law("slope") * dew / (law("offset") + dew));
    vapor / (pressure - vapor)
}

/// The same for a stack test in Detroit, by the mean of the airport's hours in `detroit_weather.tsv`.
pub fn damp_on(case: &str) -> f64 {
    let weather = include_str!("../../../../tests/fixtures/plant/detroit_weather.tsv");
    let air: Vec<f64> = weather
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells[0] == case)
        .map(|cells| {
            let [dew, pressure] = [2, 3].map(|i| cells[i].parse::<f64>().expect("tenths"));
            damp(dew / 10.0, pressure / 10.0)
        })
        .collect();
    assert!(air.len() >= 9, "{case}");
    air.iter().sum::<f64>() / air.len() as f64
}

/// Percent of water that a laboratory's own shares of oxygen and carbon dioxide ask for, if carbon and hydrogen burned. No analysis of the
/// fuel enters.
pub fn water_by_dry_gas(oxygen: f64, dioxide: f64, damp: f64) -> f64 {
    let air = (1.0 - oxygen - dioxide) / (1.0 - AIR_OXYGEN);
    let burned = 2.0 * (air * AIR_OXYGEN - oxygen - dioxide);
    let water = burned + air * damp;
    100.0 * water / (1.0 + water)
}

/// EPA's method 19 for natural gas that brings so many million Btu of gross heat: cubic feet of dry gas at 68 °F, percent of water in the wet
/// gas and of carbon dioxide in the dry gas, at this share of oxygen. The air's water comes with them.
pub fn method_19(heat: f64, left: f64, damp: f64) -> [f64; 3] {
    let factor = |what: &str| plant("fuel/method-19", what);
    let at_zero = factor("gas_dry_flue_gas") * heat;
    let dry = at_zero * AIR_IN_METHOD / (AIR_IN_METHOD - 100.0 * left);
    let dioxide = factor("gas_carbon_dioxide") * heat / dry;
    // All nitrogen in the gas came with the air.
    let air = dry * (1.0 - left - dioxide) / (1.0 - AIR_OXYGEN);
    let water = factor("gas_wet_flue_gas") * heat - at_zero + air * damp;
    [dry, 100.0 * water / (dry + water), 100.0 * dioxide]
}
