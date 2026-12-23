//! The cracker in Burgas: its 35 dated runs as an input of FORL's card, and what the plant says about each.
// Each test binary uses its own part of this module.
#![allow(dead_code)]

use crate::plant;
use forl_unitops::fcc::*;
use std::collections::BTreeMap;

pub const QUANTITIES: [&str; 5] = ["conversion", "gasoline", "gas", "coke", "bed_k"];

/// A table's rows as name and cell.
pub fn table(text: &'static str) -> Vec<BTreeMap<&'static str, &'static str>> {
    let mut lines = text.lines().map(|line| line.split('\t'));
    let head: Vec<_> = lines.next().unwrap().collect();
    lines
        .map(|cells| head.iter().copied().zip(cells).collect())
        .collect()
}

pub struct Run(pub BTreeMap<&'static str, &'static str>);

pub fn runs() -> Vec<Run> {
    let text = include_str!("../../../../tests/fixtures/plant/cracker_runs.tsv");
    table(text).into_iter().map(Run).collect()
}

impl Run {
    pub fn at(&self, name: &str) -> f64 {
        self.0[name].parse().unwrap()
    }

    /// Conversion, gasoline, gas and coke in percent of the feed, and the bed in kelvin.
    pub fn plant(&self) -> [f64; 5] {
        let gas = self.at("dry_gas") + self.at("c3") + self.at("c4");
        let bed = self.at("bed_c") + 273.15;
        [
            self.at("conversion"),
            self.at("naphtha"),
            gas,
            self.at("coke"),
            bed,
        ]
    }

    /// Oxygen's share of the dry flue gas, if the plant's air has burned all its coke with the card's trace of carbon monoxide.
    pub fn oxygen_left(&self) -> f64 {
        let coke_kg_h = self.at("feed_t_h") * 10.0 * self.at("coke");
        let hydrogen = self.at("coke_hydrogen") / 100.0;
        let carbon = coke_kg_h * (1.0 - hydrogen) / 12.011;
        let water = coke_kg_h * hydrogen / 2.016;
        let co = carbon * CO_TO_CO2 / (1.0 + CO_TO_CO2);
        // Oxygen is 23.2% of the card's dry air by weight. The rest is nitrogen.
        let nitrogen_per_oxygen = 31.998 * (1.0 / 0.232 - 1.0) / 28.014;
        let oxygen = self.at("air_nm3_h") / 22.414 / (1.0 + nitrogen_per_oxygen);
        let left = oxygen - (carbon - co / 2.0 + water / 2.0);
        left / (carbon + left + nitrogen_per_oxygen * oxygen)
    }

    /// The time of contact is printed for 250 t/h in the other paper. A pipe of fixed size gives the rest. The temperatures of steam
    /// and air are the second plant's, because this one prints none.
    pub fn feed(&self) -> RiserFeed {
        let there = |quantity| plant::plant("cracker/burgas-2022-09", quantity);
        let t_h = self.at("feed_t_h");
        RiserFeed {
            oil_kg_s: t_h / 3.6,
            oil_k: self.at("feed_c") + 273.15,
            steam_kg_s: (self.at("stripping_steam_kg_h") + self.at("lift_steam_kg_h")) / 3600.0,
            steam_k: plant::plant("cracker/pashikanti", "steam_temperature") + 273.15,
            contact: RiserContact::Seconds(there("contact_time") * there("feed_flow") / t_h),
        }
    }

    pub fn outlet_k(&self) -> f64 {
        self.at("outlet_c") + 273.15
    }

    pub fn input(&self) -> FccStepInput {
        let feed = self.feed();
        let umol = |mass_fraction: f64, kg_per_kmol: f64| {
            (feed.oil_kg_s * mass_fraction / kg_per_kmol * 1e9) as i128
        };
        FccStepInput {
            steam_kg_s: feed.steam_kg_s,
            steam_inlet_k: feed.steam_k,
            rot_k: self.outlet_k(),
            oil_inlet_k: feed.oil_k,
            contact: feed.contact,
            air_inlet_k: plant::plant("cracker/pashikanti", "air_temperature") + 273.15,
            cat_cooler_kw: 0.0,
            step_seconds: 1.0,
            // The feed's carbon and hydrogen are not printed. They set only its weight here.
            feed_c_umol: umol(0.88, 12.011),
            feed_h_umol: umol(0.12, 1.008),
            feed_s_umol: 0,
            feed_n_umol: 0,
            s_to_coke_frac: 0.0,
            n_to_coke_frac: 0.0,
        }
    }
}

/// As the card has it for full burn.
pub const CO_TO_CO2: f64 = 0.005;

/// The card with four factors: activity, one on the rate of gas oil to gas, extra coke, and one on all heats of cracking. The coke's hydrogen
/// and the oxygen in the flue gas are those of the run that set them.
pub fn card([activity, gas, coke, heat]: [f64; 4], set_by: &Run, dry_o2: f64) -> FccL1Card {
    let published = FourLumpKinetics::default();
    let mut frequency_per_s = published.frequency_per_s;
    frequency_per_s[1] *= gas;
    FccL1Card {
        kinetics: FourLumpKinetics {
            frequency_per_s,
            heat_kj_kg: published.heat_kj_kg.map(|h| h * heat),
            activity,
            coke,
            ..published
        },
        mode: RegeneratorMode::FullBurn {
            co_to_co2_ratio: CO_TO_CO2,
            excess_o2_frac: dry_o2,
        },
        coke_h_mass_frac: set_by.at("coke_hydrogen") / 100.0,
        rot_max_k: 830.0,
        t_rg_min_k: 850.0,
        t_rg_max_k: 1_250.0,
        max_cat_to_oil: 15.0,
        ..FccL1Card::default()
    }
}

pub fn percent(y: FourLumpYields) -> [f64; 4] {
    [1.0 - y.unconverted_vgo, y.gasoline, y.gas, y.coke].map(|v| 100.0 * v)
}

pub fn rms(values: impl Iterator<Item = f64>) -> f64 {
    let (n, sum) = values.fold((0.0, 0.0), |(n, sum), v| (n + 1.0, sum + v * v));
    (sum / n).sqrt()
}
