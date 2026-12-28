//! The vacuum tower of the Luján de Cuyo refinery before and after its rebuild (Hanson and Martin 2002), as `crude::{cuts, tower}` take it.
//!
//! How it is judged was written on the bead (RC-33.19) before the first run: nothing is fitted, the feed is 56% of the crude, its curve goes
//! through the four printed cuts in straight lines, and all oil above 600 °C is one cut. Finer cuts up there came afterwards.
#![allow(dead_code)]

use super::plant::plant;
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3, heavy_molar_mass, molar_mass, vapor_pressure};
use forl_unitops::crude::tower::{Fractionated, Pumparound, Side, Tower, flash};
use forl_unitops::network::det;

pub const BEFORE: &str = "vacuum-column/lujan-before";
pub const AFTER: &str = "vacuum-column/lujan-after";
/// The tower of 1992, the only one whose print gives the heat of its pumparounds.
const OTHER: &str = "vacuum-column/glitsch-3";
const MMHG: f64 = 133.322_368;
const BARREL_M3: f64 = 0.158_987_294_928;
const BTU_LB: f64 = 2_326.0;

/// Nobody printed these. Stages: two where light gas oil is drawn, three between the gas oils, two where the heavy one is drawn, two that wash
/// the vapor, and the flash zone. The top is as cold as the light pumparound comes back.
pub const LIGHT: usize = 2;
pub const HEAVY: usize = 7;
pub const TRAYS: usize = 10;
const TOP_K: f64 = 333.15;
const COOLING_K: f64 = 120.0;
/// Of the heat that the tower of 1992 took out in its heavy pumparound for each kg of gas oil. With all of it this tower's light section runs dry.
/// With this part, light and heavy pumparound share the heat as they did there.
pub const PART: f64 = 0.7;

pub fn kelvin(fahrenheit: f64) -> f64 {
    (fahrenheit + 459.67) / 1.8
}

pub fn fahrenheit(kelvin: f64) -> f64 {
    1.8 * kelvin - 459.67
}

/// Vol% of the crude that leaves as gas oil.
pub fn gas_oil(case: &str) -> f64 {
    plant(case, "light_gas_oil") + plant(case, "heavy_gas_oil")
}

/// What the bead's rule leaves to choose.
#[derive(Clone, Copy)]
pub struct Choice {
    /// Everything that boils above this, °C, is one cut.
    pub last_c: f64,
    pub watson: f64,
    /// The lightest part of the feed as steep as from 788 to 824 °F and not as from 788 to 954.
    pub narrow: bool,
    pub width_k: f64,
}

pub const RULE: Choice = Choice {
    last_c: 600.0,
    watson: 12.0,
    narrow: false,
    width_k: 15.0,
};
/// Chosen after the rule's result was seen.
pub const SPREAD: Choice = Choice {
    last_c: 680.0,
    ..RULE
};

/// The tower's feed for 70,000 barrels of crude a day.
pub struct Feed {
    /// Boiling temperature in K and vol% of the crude that boils below.
    pub curve: Vec<[f64; 2]>,
    /// Vol% of the crude in each cut.
    pub volume: Vec<f64>,
    pub cuts: Cuts,
}

fn between(line: &[[f64; 2]], x: f64, from: usize) -> f64 {
    let to = 1 - from;
    let i = line
        .partition_point(|p| p[from] <= x)
        .clamp(1, line.len() - 1);
    let (a, b) = (line[i - 1], line[i]);
    let share = ((x - a[from]) / (b[from] - a[from])).clamp(0.0, 1.0);
    a[to] + (b[to] - a[to]) * share
}

impl Feed {
    pub fn new(choice: Choice) -> Self {
        // Each cut point with what boils below it.
        let cut = |case: &str, heavy: bool| {
            let above = plant(case, "residue")
                + if heavy {
                    0.0
                } else {
                    plant(case, "heavy_gas_oil")
                };
            let name = if heavy { "heavy" } else { "light" };
            [
                plant(case, &format!("{name}_gas_oil_cut_point")),
                100.0 - above,
            ]
        };
        let mut curve = vec![
            cut(BEFORE, false),
            cut(AFTER, false),
            cut(BEFORE, true),
            cut(AFTER, true),
        ];
        let slope = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) / (b[1] - a[1]);
        let low = slope(curve[0], curve[if choice.narrow { 1 } else { 2 }]);
        let high = slope(curve[2], curve[3]);
        let first = 100.0 - gas_oil(BEFORE) - plant(BEFORE, "residue");
        curve.insert(0, [curve[0][0] - low * (curve[0][1] - first), first]);
        let last = curve[curve.len() - 1];
        curve.push([last[0] + high * (100.0 - last[1]), 100.0]);
        for point in &mut curve {
            point[0] = kelvin(point[0]);
        }

        let count = (choice.last_c / choice.width_k).round() as usize;
        let mut edges_c: Vec<f64> = (0..=count)
            .map(|i| choice.last_c * i as f64 / count as f64)
            .filter(|c| c + choice.last_c / count as f64 + 273.15 > curve[0][0])
            .collect();
        let mut boiling_k: Vec<f64> = edges_c
            .windows(2)
            .map(|e| (e[0] + e[1]) / 2.0 + 273.15)
            .collect();
        boiling_k.push(choice.last_c + 273.15);
        edges_c.push(curve[curve.len() - 1][0] - 273.15);
        let volume: Vec<f64> = edges_c
            .windows(2)
            .map(|e| between(&curve, e[1] + 273.15, 0) - between(&curve, e[0] + 273.15, 0))
            .collect();
        let gravity: Vec<f64> = boiling_k
            .iter()
            .map(|k| det::exp(det::ln(1.8 * k) / 3.0) / choice.watson)
            .collect();
        let kg_kmol = boiling_k
            .iter()
            .zip(&gravity)
            .map(|(&b, &g)| {
                if b > 873.15 + 1e-9 {
                    heavy_molar_mass(b, g)
                } else {
                    molar_mass(b, g)
                }
            })
            .collect();
        let m3_h = plant(AFTER, "feed") * BARREL_M3 / 24.0;
        let kg_h = volume
            .iter()
            .zip(&gravity)
            .map(|(v, g)| v / 100.0 * m3_h * g * WATER_KG_M3)
            .collect();
        Self {
            curve,
            volume,
            cuts: Cuts {
                edges_c,
                boiling_k,
                gravity,
                kg_kmol,
                kg_h,
                watson: choice.watson,
            },
        }
    }

    /// Vol% of the crude that an equilibrium flash sends up.
    pub fn goes_up(&self, case: &str, kelvin: f64) -> Result<f64, CrudeError> {
        let steam = if case == AFTER {
            plant(case, "coil_steam") / 100.0
        } else {
            0.0
        };
        let kg: f64 = self.cuts.kg_h.iter().sum();
        let pascal = plant(case, "flash_zone_pressure") * MMHG;
        let vapor = flash(&self.cuts, kelvin, pascal, steam * kg)?;
        Ok(vapor
            .iter()
            .zip(&self.cuts.kg_h)
            .zip(&self.volume)
            .map(|((v, m), volume)| v / m * volume)
            .sum())
    }

    /// K at which so much goes up.
    pub fn warm_enough(&self, case: &str, wanted: f64) -> Result<f64, CrudeError> {
        let (mut low, mut high) = (600.0, 672.0);
        for _ in 0..50 {
            let middle = 0.5 * (low + high);
            if self.goes_up(case, middle)? < wanted {
                low = middle;
            } else {
                high = middle;
            }
        }
        Ok(low)
    }

    /// The rival without a mixture: the boiling temperature at one atmosphere of the oil that boils in the flash zone, K, and the vol% of the
    /// crude in the feed that boils below.
    pub fn without_a_mixture(&self) -> [f64; 2] {
        let t = kelvin(plant(AFTER, "flash_zone_temperature"));
        let pascal = plant(AFTER, "flash_zone_pressure") * MMHG;
        let (mut low, mut high) = (600.0, 1_000.0);
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if vapor_pressure(t, middle).0 > pascal {
                low = middle;
            } else {
                high = middle;
            }
        }
        [low, between(&self.curve, low, 0) - self.curve[0][1]]
    }

    /// kg/h of what boils between two shares of the crude, vol%.
    fn slice(&self, from: f64, to: f64) -> f64 {
        let [from, to] = [from, to].map(|share| between(&self.curve, share, 1) - 273.15);
        self.cuts
            .kg_h
            .iter()
            .zip(self.cuts.edges_c.windows(2))
            .map(|(m, e)| m * ((e[1].min(to) - e[0].max(from)) / (e[1] - e[0])).clamp(0.0, 1.0))
            .sum()
    }

    /// The tower after the rebuild, with the plant's yields and this part of the printed steam.
    pub fn tower(&self, steam: f64) -> Tower {
        let first = self.curve[0][1];
        let middle = first + plant(AFTER, "light_gas_oil");
        let light = self.slice(first, middle);
        let heavy = self.slice(middle, 100.0 - plant(AFTER, "residue"));
        tower(&self.cuts, steam, light, heavy)
    }
}

/// This plant's temperatures and pressures for any feed.
pub fn tower(cuts: &Cuts, steam: f64, light_kg_h: f64, heavy_kg_h: f64) -> Tower {
    let feed: f64 = cuts.kg_h.iter().sum();
    let feed_k = kelvin(plant(AFTER, "flash_zone_temperature"));
    let side = |tray: usize, product_kg_h: f64| Side {
        tray,
        vapor_to: tray - 1,
        stripper_trays: 0,
        steam_kg_h: 0.0,
        product_kg_h,
    };
    let there = plant(OTHER, "light_gas_oil") + plant(OTHER, "heavy_gas_oil");
    let j_kg = plant(OTHER, "heavy_pumparound") * 1e6 / there * BTU_LB;
    Tower {
        trays: TRAYS,
        feed_tray: TRAYS,
        feed_k,
        top_pa: plant(AFTER, "top_pressure") * MMHG,
        bottom_pa: plant(AFTER, "flash_zone_pressure") * MMHG,
        condenser_k: TOP_K,
        distillate_kg_h: 0.0,
        steam_kg_h: 0.0,
        steam_k: feed_k,
        feed_steam_kg_h: steam * plant(AFTER, "coil_steam") / 100.0 * feed,
        sides: vec![side(LIGHT, light_kg_h), side(HEAVY, heavy_kg_h)],
        pumparounds: vec![Pumparound {
            tray: HEAVY,
            back_to: HEAVY - 1,
            cooling_k: COOLING_K,
            heat_j_h: PART * j_kg * (light_kg_h + heavy_kg_h),
        }],
        efficiency: 1.0,
    }
}

/// The second tower that both solvers calculate. No plant runs it.
pub fn little_steam(feed: &Feed) -> Tower {
    let mut tower = feed.tower(0.2);
    tower.condenser_k += 20.0;
    tower.pumparounds[0].cooling_k = 90.0;
    tower
}

/// °F at which a share of a product is over by volume, as a true boiling point.
pub fn point(cuts: &Cuts, kg_h: &[f64], share: f64) -> f64 {
    let volumes: Vec<f64> = kg_h.iter().zip(&cuts.gravity).map(|(m, g)| m / g).collect();
    let wanted = share * volumes.iter().sum::<f64>();
    let mut over = 0.0;
    for (volume, edges) in volumes.iter().zip(cuts.edges_c.windows(2)) {
        if over + volume >= wanted {
            let part = (wanted - over) / volume;
            return 1.8 * (edges[0] + (edges[1] - edges[0]) * part) + 32.0;
        }
        over += volume;
    }
    panic!("no such point");
}

/// What was reported and not judged.
pub struct Report {
    pub light_f: f64,
    pub heavy_f: f64,
    /// Liquid that falls into the flash zone, wt% of the feed.
    pub overflash: f64,
    /// Btu for each lb of gas oil.
    pub light_heat: f64,
    pub heavy_heat: f64,
    pub light_95_f: f64,
    pub heavy_5_f: f64,
}

pub fn report(cuts: &Cuts, tower: &Tower, found: &Fractionated) -> Report {
    let kg = |of: &[f64]| of.iter().sum::<f64>();
    let made = tower.sides.iter().map(|s| s.product_kg_h).sum::<f64>() * BTU_LB;
    Report {
        light_f: fahrenheit(found.sides[0].kelvin),
        heavy_f: fahrenheit(found.sides[1].kelvin),
        overflash: 100.0 * kg(&found.stages[tower.trays - 1].liquid) / kg(&cuts.kg_h),
        light_heat: found.condenser_j_h / made,
        heavy_heat: tower.pumparounds[0].heat_j_h / made,
        light_95_f: point(cuts, &found.sides[0].cuts, 0.95),
        heavy_5_f: point(cuts, &found.sides[1].cuts, 0.05),
    }
}
