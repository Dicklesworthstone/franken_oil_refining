//! A steam turbine with taps, and the three mains between which it stands (RC-33.73).
//!
//! 1. [`Part`] is a turbine without taps, or what lies between two taps of a larger one. Its power is a straight line over its flow, by the law of Sun and
//!    Smith (2014, Chemical Engineering Transactions 39). What steam could give at most is its fall without friction, with FrankenSim's IAPWS-IF97.
//! 2. [`mains`] finds the hour of a refinery: which main each reboiler takes its steam from, how much of it, and what is left for each part of the turbine.
//!
//! The law's line has no end of its own. In a refinery, steam that a part cannot swallow goes around it through a valve, does no work and keeps its heat.
//!
//! Not in here: the machines that use the power, pipes, the size of the condenser, start and stop, wear.

use crate::own_gas::{STEAM_K, STEAM_PA, steam_gives};
use forl_unitops::network::gas::GasError;
use forl_unitops::network::water::{Saturation, Steam};

/// Where the middle main, the low one and the condenser stand at the power plant of the refinery in Taranto, Pa.
/// numbers: published (`steam/taranto` and `turbine/taranto-tap` in tests/fixtures/plant/figures.tsv)
pub const BEHIND_PA: [f64; 3] = [1_480_000.0, 450_000.0, 5_000.0];

/// The law's coefficients for machines whose greatest power is below a border, W, and for larger ones.
struct Class {
    small: Line,
    large: Line,
    border_w: f64,
}

/// `a` and `b` of the law: a constant, then the factors of the pressure before, of the one behind, and of both multiplied, in bar.
struct Line {
    a: [f64; 4],
    b: [f64; 4],
}

/// numbers: published (table 1 of Sun and Smith 2014: `turbine-law/back-small`, `turbine-law/back-large`)
const BACK_PRESSURE: Class = Class {
    small: Line {
        a: [0.196_61, -0.000_56, 0.000_16, 0.000_02],
        b: [0.776_84, -0.000_63, -0.005_22, 0.000_04],
    },
    large: Line {
        a: [0.163_78, -0.000_42, 0.003_21, -0.000_01],
        b: [0.832_31, -0.000_37, -0.004_71, 0.000_03],
    },
    border_w: 5e6,
};

/// numbers: published (the same table: `turbine-law/condensing-small`, `turbine-law/condensing-large`)
const CONDENSING: Class = Class {
    small: Line {
        a: [0.003_21, -0.000_31, 0.454_89, 0.003_46],
        b: [0.747_91, 0.000_65, 0.562_24, -0.008_81],
    },
    large: Line {
        a: [0.245_97, -0.001_00, -2.481_44, 0.028_88],
        b: [0.804_26, -0.000_04, 0.175_84, 0.000_98],
    },
    border_w: 20e6,
};

/// numbers: exact
const BAR: f64 = 1e5;

/// The share of a flow by which two turns of the search for an hour may differ at its end, and how many turns it may take.
/// numbers: solver
const STILL: f64 = 1e-12;
const TURNS: usize = 100;

/// Where the steam goes that leaves a part.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum End {
    Main,
    Condenser,
}

/// How large a part is built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size {
    /// The most steam that it swallows, kg/s.
    Flow(f64),
    /// Its power with that steam, W.
    Power(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// The pressure behind it, Pa.
    pub pascal: f64,
    pub end: End,
    pub size: Size,
}

/// What a part does with a flow of steam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    /// Steam that goes through, and steam that goes around through a valve, kg/s.
    pub through_kg_s: f64,
    pub around_kg_s: f64,
    /// The most steam that it swallows, kg/s.
    pub full_kg_s: f64,
    /// Shaft power, and what the steam that goes through would give without friction, W.
    pub watt: f64,
    pub ideal_w: f64,
    /// All of the steam behind it.
    pub behind: Steam,
}

fn outside(variable: &'static str, value: f64, supported: [f64; 2]) -> GasError {
    GasError::OutsideDomain {
        variable,
        value,
        supported,
    }
}

impl Part {
    /// The law's line is `b (1 + a) m - a b m_max`, times what a kilogram would give without friction. Where it falls below nothing the part gives nothing.
    /// Above the greatest flow it goes on, as the paper prints it.
    pub fn turns(&self, steam: &Steam, kg_s: f64) -> Result<Fall, GasError> {
        if steam.dry < 1.0 {
            let name = "share of steam before a turbine that is dry";
            return Err(outside(name, steam.dry, [1.0, 1.0]));
        }
        if !(kg_s > 0.0 && kg_s.is_finite()) {
            let name = "steam that is left for a part of a turbine, above 0 kg/s";
            return Err(outside(name, kg_s, [0.0, f64::INFINITY]));
        }
        let ideal = steam.j_kg - steam.falls_to(self.pascal)?.j_kg;
        let (before, behind) = (steam.pascal / BAR, self.pascal / BAR);
        let along =
            |by: &[f64; 4]| by[0] + by[1] * before + by[2] * behind + by[3] * before * behind;
        let class = match self.end {
            End::Main => &BACK_PRESSURE,
            End::Condenser => &CONDENSING,
        };
        let full_w = |line: &Line| match self.size {
            Size::Flow(kg_s) => along(&line.b) * ideal * kg_s,
            Size::Power(watt) => watt,
        };
        let line = if full_w(&class.small) < class.border_w {
            &class.small
        } else {
            &class.large
        };
        let (a, b) = (along(&line.a), along(&line.b));
        let full_kg_s = full_w(line) / (b * ideal);
        let watt = (b * ((1.0 + a) * kg_s - a * full_kg_s) * ideal).max(0.0);
        Ok(Fall {
            through_kg_s: kg_s,
            around_kg_s: 0.0,
            full_kg_s,
            watt,
            ideal_w: ideal * kg_s,
            behind: Steam::with_heat(steam.j_kg - watt / kg_s, self.pascal)?,
        })
    }

    /// The same with a valve beside the part, which takes what the part cannot swallow.
    pub fn turns_beside_a_valve(&self, steam: &Steam, kg_s: f64) -> Result<Fall, GasError> {
        let all = self.turns(steam, kg_s)?;
        if kg_s <= all.full_kg_s {
            return Ok(all);
        }
        let full = self.turns(steam, all.full_kg_s)?;
        Ok(Fall {
            around_kg_s: kg_s - full.through_kg_s,
            behind: Steam::with_heat(steam.j_kg - full.watt / kg_s, self.pascal)?,
            ..full
        })
    }
}

/// What a refinery asks of its three mains, the high one first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked<'a> {
    /// Steam that is made for the high main, and steam that units take in from each, kg/s.
    pub made_kg_s: f64,
    pub fed_kg_s: [f64; 3],
    /// Heat, W, and temperature, K, of each reboiler.
    pub reboilers: &'a [(f64, f64)],
    /// How much warmer than its reboiler steam condenses, K.
    pub warmer_k: f64,
}

/// The steam of one hour.
#[derive(Clone, Debug, PartialEq)]
pub struct Mains {
    /// The three mains, the high one first.
    pub steam: [Steam; 3],
    /// For each reboiler the main that it is fed from, and how much, kg/s.
    pub reboilers: Vec<(usize, f64)>,
    /// From the high main to the middle one, on to the low one, on to the condenser.
    pub parts: [Fall; 3],
}

impl Mains {
    /// Shaft power of the whole turbine, W.
    pub fn watt(&self) -> f64 {
        self.parts.iter().map(|part| part.watt).sum()
    }
}

/// The hour in which nothing changes any more. All steam that no unit takes from a main goes on through the turbine.
///
/// A reboiler takes the lowest main that is warm enough, through a valve. The steam behind a part depends on its power, and what a reboiler needs depends on
/// that steam, so the hour is found in turns.
pub fn mains(asked: &Asked<'_>, full_kg_s: [f64; 3]) -> Result<Mains, GasError> {
    let high = Steam::at(STEAM_K, STEAM_PA)?;
    let throttled = |pascal| Steam { pascal, ..high };
    let mut steam = [high, throttled(BEHIND_PA[0]), throttled(BEHIND_PA[1])];
    let mut boils = [0.0; 3];
    for (kelvin, main) in boils.iter_mut().zip(&steam) {
        *kelvin = Saturation::at_pressure(main.pascal)?.temperature_k;
    }
    let from = |kelvin: f64| {
        let warm = |main: &usize| kelvin + asked.warmer_k <= boils[*main];
        // Too hot for all of them: the high one refuses.
        (0..3).rev().find(warm).unwrap_or(0)
    };
    let ends = [End::Main, End::Main, End::Condenser];
    let parts = [0, 1, 2].map(|i| Part {
        pascal: BEHIND_PA[i],
        end: ends[i],
        size: Size::Flow(full_kg_s[i]),
    });
    let mut last = [0.0; 3];
    for _ in 0..TURNS {
        let mut taken = asked.fed_kg_s;
        let mut reboilers = Vec::with_capacity(asked.reboilers.len());
        for (watt, kelvin) in asked.reboilers {
            let main = from(*kelvin);
            let kg_s = watt / steam_gives(&steam[main], *kelvin, asked.warmer_k)?;
            taken[main] += kg_s;
            reboilers.push((main, kg_s));
        }
        let left = [
            asked.made_kg_s - taken[0],
            asked.made_kg_s - taken[0] - taken[1],
            asked.made_kg_s - taken[0] - taken[1] - taken[2],
        ];
        let first = parts[0].turns_beside_a_valve(&high, left[0])?;
        let second = parts[1].turns_beside_a_valve(&first.behind, left[1])?;
        let third = parts[2].turns_beside_a_valve(&second.behind, left[2])?;
        steam = [high, first.behind, second.behind];
        let mut moves = left.iter().zip(&last);
        if moves.all(|(now, before)| (now - before).abs() <= STILL * now) {
            return Ok(Mains {
                steam,
                reboilers,
                parts: [first, second, third],
            });
        }
        last = left;
    }
    Err(GasError::NoConvergence { iterations: TURNS })
}
