//! A sour water stripper, tray by tray.
//!
//! Steam rises from the bottom, blown in or raised in a reboiler. On every tray the pressures follow [`super::equilibrium`],
//! the water's vapor pressure and enthalpy are FrankenSim's, and the heat balance decides how much steam goes on up. A gas may
//! fall short of equilibrium by one Murphree efficiency, the same for all three. A condenser on top may send water back, with
//! the gas that dissolves in it.
//!
//! Left out: the sensible heat of the gases (less than one part in a hundred of the steam's heat in the tested columns) and heat
//! lost through the wall, which is the caller's to subtract. Everything counts for one kilogram of sour water fed.

use super::equilibrium::{
    Equilibrium, Gases, KG_MOL, SourWater, SourWaterError, WATER_KG_MOL, check_pressure,
};
use forl_qty::det;
use forl_thermo_bridge::water::Saturation;

/// Largest relative change of any flow or temperature in the last sweep.
const TOLERANCE: f64 = 1e-10;
const SWEEPS: usize = 12_000;
/// Sweeps in a row in which some stage gets no steam before the heat is called too little.
const STARVED: usize = 1_000;

/// What makes the steam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heat {
    /// Steam blown in under the lowest tray, kg and J/kg.
    Steam { kg: f64, enthalpy_j_kg: f64 },
    /// Heat through a reboiler under the lowest tray, J.
    Reboiler(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stripper {
    pub trays: usize,
    /// Trays above the one that the feed falls on.
    pub trays_above_feed: usize,
    /// Share of the way to equilibrium that a gas gets on each tray.
    pub efficiency: f64,
    pub bottom_pa: f64,
    pub top_pa: f64,
    /// Temperature at which water is condensed from the vapor and returned to the top tray.
    pub condenser_k: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feed {
    pub water: SourWater,
    pub kelvin: f64,
}

/// A stream of water with gas in it, in mol.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flow {
    pub water: f64,
    pub gases: Gases,
}

/// One stage: the liquid that leaves it downward and the vapor that leaves it upward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    pub kelvin: f64,
    pub pascal: f64,
    pub liquid: Flow,
    pub vapor: Flow,
    pub ph: f64,
    /// Heat that the dissolved gases have given off, J.
    pub held_j: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stripped {
    /// From the bottom up. A reboiler is the first.
    pub stages: Vec<Stage>,
    /// Water returned by the condenser, and what leaves overhead.
    pub reflux: Option<Stage>,
    pub overhead: Flow,
}

impl Flow {
    pub fn kg(&self) -> f64 {
        let gases = self.gases.iter().zip(KG_MOL);
        self.water * WATER_KG_MOL + gases.map(|(n, kg)| n * kg).sum::<f64>()
    }

    fn solution(&self, base: f64) -> SourWater {
        let kg = self.kg();
        SourWater {
            gases: self.gases.map(|n| n / kg),
            base: base / kg,
        }
    }
}

impl Stage {
    fn sum(&self) -> f64 {
        let flows = [self.liquid, self.vapor];
        self.kelvin + flows.iter().map(Flow::kg).sum::<f64>()
    }
}

impl Stripped {
    /// What leaves at the bottom.
    pub fn water(&self) -> Flow {
        self.stages[0].liquid
    }

    /// One gas in the water that leaves, kg/kg.
    pub fn left(&self, gas: usize) -> f64 {
        self.water().gases[gas] * KG_MOL[gas] / self.water().kg()
    }
}

/// One Newton step to the temperature at which the pressures add up. Clausius and Clapeyron give water's slope, which serves for all.
fn warmer(kelvin: f64, pascal: f64, at: &Equilibrium, steam: &Saturation) -> f64 {
    let total = steam.pressure_pa * at.water_share + at.pressures_pa.iter().sum::<f64>();
    let per_kelvin =
        steam.latent_j_kg() * WATER_KG_MOL / (super::equilibrium::R_GAS_J_MOL_K * kelvin * kelvin);
    (det::ln(pascal / total) / per_kelvin).clamp(-5.0, 5.0) // numbers: solver
}

impl Stripper {
    fn check(&self, feed: &Feed, heat: &Heat) -> Result<(), SourWaterError> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let heated = match *heat {
            Heat::Steam { kg, enthalpy_j_kg } => positive(kg) && positive(enthalpy_j_kg),
            Heat::Reboiler(joule) => positive(joule),
        };
        let sound = (1..=80).contains(&self.trays)
            && self.trays_above_feed < self.trays
            && positive(self.efficiency)
            && self.efficiency <= 1.0
            && positive(self.top_pa)
            && self.bottom_pa.is_finite()
            && self.bottom_pa >= self.top_pa
            && self.condenser_k.is_none_or(positive)
            && heated;
        if !sound {
            return Err(SourWaterError::InvalidSpecification);
        }
        check_pressure(self.bottom_pa)?;
        feed.water.check(feed.kelvin)
    }

    pub fn strip(&self, feed: &Feed, heat: &Heat) -> Result<Stripped, SourWaterError> {
        self.check(feed, heat)?;
        let fed = Flow {
            water: feed.water.water_kg() / WATER_KG_MOL,
            gases: feed.water.gases,
        };
        let base = feed.water.base;
        let liquid_j = |kelvin: f64| -> Result<f64, SourWaterError> {
            Ok(Saturation::at_temperature(kelvin)?.liquid_j_kg * WATER_KG_MOL)
        };
        let fed_j = fed.water * liquid_j(feed.kelvin)? - feed.water.solve(feed.kelvin)?.heat_j_kg;
        let (blown, brought, reboiler) = match *heat {
            Heat::Steam { kg, enthalpy_j_kg } => (kg / WATER_KG_MOL, kg * enthalpy_j_kg, 0),
            Heat::Reboiler(joule) => (0.0, joule, 1),
        };
        let count = self.trays + reboiler;
        let (top, on) = (count - 1, count - 1 - self.trays_above_feed);
        let reach = |i: usize| if i < reboiler { 1.0 } else { self.efficiency };

        let mut stages = Vec::with_capacity(count);
        for i in 0..count {
            let up = if top == 0 { 0.0 } else { i as f64 / top as f64 };
            let pascal = self.bottom_pa + (self.top_pa - self.bottom_pa) * up;
            let share = (0.02 + up).min(1.0); // numbers: solver
            stages.push(Stage {
                kelvin: Saturation::at_pressure(pascal)?.temperature_k,
                pascal,
                liquid: Flow {
                    water: fed.water + blown,
                    gases: fed.gases.map(|n| n * share),
                },
                vapor: Flow {
                    water: 0.1 * fed.water, // numbers: solver
                    gases: fed.gases,
                },
                ph: 0.0,
                held_j: 0.0,
            });
        }
        let mut reflux = self.condenser_k.map(|kelvin| Stage {
            kelvin,
            pascal: self.top_pa,
            liquid: Flow {
                water: 0.05 * fed.water, // numbers: solver
                gases: fed.gases.map(|n| 0.5 * n),
            },
            ..stages[top]
        });
        // Water that leaves overhead, and each gas in the reflux over the same gas overhead.
        let (mut lost, mut returned) = (0.05 * fed.water, [0.5; 3]); // numbers: solver
        let least = 1e-4 * fed.water; // numbers: solver

        let (mut step, mut before) = (0.5, f64::INFINITY); // numbers: solver
        let mut starved = 0;
        for _ in 0..SWEEPS {
            let mut moved: f64 = 0.0;
            // Each gas in the rising vapor at equilibrium, over the same gas in the liquid.
            let mut ratio = vec![[0.0; 3]; count];
            for (i, here) in stages.iter_mut().enumerate() {
                let held = here.liquid.solution(if i <= on { base } else { 0.0 });
                let at = held.solve(here.kelvin)?;
                let steam = Saturation::at_temperature(here.kelvin)?;
                let change = warmer(here.kelvin, here.pascal, &at, &steam);
                moved = moved.max(change.abs() / here.kelvin);
                here.kelvin = (here.kelvin + 0.7 * change).max(280.0); // numbers: solver
                here.ph = at.ph;
                here.held_j = at.heat_j_kg * here.liquid.kg();
                let of_water = steam.pressure_pa * at.water_share;
                for gas in 0..3 {
                    let over = held.gases[gas] * here.liquid.kg();
                    if over > 0.0 {
                        ratio[i][gas] = here.vapor.water * at.pressures_pa[gas] / (of_water * over);
                    }
                }
            }
            if let Some(cold) = &mut reflux {
                let held = cold.liquid.solution(0.0);
                let at = held.solve(cold.kelvin)?;
                let steam = Saturation::at_temperature(cold.kelvin)?;
                let of_water = steam.pressure_pa * at.water_share;
                // The gas that is not water has to fill what water leaves of the pressure.
                let room = (cold.pascal - of_water).max(1e-3 * cold.pascal); // numbers: solver
                let gas_mol: f64 = (0..3)
                    .map(|g| fed.gases[g] - stages[0].liquid.gases[g])
                    .sum();
                let water = (gas_mol * of_water / room)
                    .max(least)
                    .min(stages[top].vapor.water);
                let change = det::ln(water / lost);
                moved = moved.max(change.abs());
                lost *= det::exp(step * change);
                cold.ph = at.ph;
                cold.held_j = at.heat_j_kg * cold.liquid.kg();
                for gas in 0..3 {
                    if at.pressures_pa[gas] > 0.0 {
                        let now = cold.liquid.gases[gas] * of_water / (at.pressures_pa[gas] * lost);
                        returned[gas] = now;
                    }
                }
            } else {
                returned = [0.0; 3];
            }

            for gas in 0..3 {
                if fed.gases[gas] <= 0.0 {
                    continue;
                }
                let flows = self.carry(&stages, &ratio, gas, on, reach, returned[gas]);
                // What leaves at the bottom and what leaves overhead share the feed.
                let (below, above) = flows;
                let up = below[on].1 / above[top - on].1;
                let bottom = fed.gases[gas] / (1.0 + up);
                let over = bottom * up;
                let mut settle = |old: &mut f64, new: f64| {
                    let change = det::ln(new.max(1e-30) / old.max(1e-30)); // numbers: solver
                    moved = moved.max(change.abs());
                    *old = old.max(1e-30) * det::exp(step * change); // numbers: solver
                };
                for (i, stage) in stages.iter_mut().enumerate() {
                    let (liquid, vapor) = if i <= on {
                        (below[i].0 * bottom, below[i].1 * bottom)
                    } else {
                        let (l, v) = above[top - i];
                        (l * over, v * over)
                    };
                    settle(&mut stage.liquid.gases[gas], liquid);
                    stage.vapor.gases[gas] = vapor;
                }
                if let Some(cold) = &mut reflux {
                    settle(&mut cold.liquid.gases[gas], returned[gas] * over);
                }
            }

            // Heat, from the bottom up to any stage: what comes in less what leaves below rises with the steam.
            let boiling = liquid_j(stages[0].kelvin)?;
            let bottom = match reflux {
                Some(_) => blown + fed.water - lost,
                None => {
                    let rising =
                        Saturation::at_temperature(stages[top].kelvin)?.vapor_j_kg * WATER_KG_MOL;
                    let steam = (brought + fed_j - (blown + fed.water) * boiling
                        + stages[0].held_j)
                        / (rising - boiling);
                    blown + fed.water - steam
                }
            };
            let mut dry = false;
            for i in 0..count {
                let rising =
                    Saturation::at_temperature(stages[i].kelvin)?.vapor_j_kg * WATER_KG_MOL;
                let (water_in, heat_in) = if i >= on {
                    (blown + fed.water, brought + fed_j)
                } else {
                    (blown, brought)
                };
                let above = if i < top { Some(stages[i + 1]) } else { reflux };
                let (falling, held) = match above {
                    Some(stage) => (liquid_j(stage.kelvin)?, stage.held_j),
                    None => (boiling, stages[0].held_j),
                };
                let steam = (heat_in + (bottom - water_in) * falling - held - bottom * boiling
                    + stages[0].held_j)
                    / (rising - falling);
                let steam = if i == top && reflux.is_none() {
                    water_in - bottom
                } else {
                    steam
                };
                dry |= steam <= least;
                let steam = steam.max(least);
                let change = steam / stages[i].vapor.water - 1.0;
                moved = moved.max(change.abs());
                stages[i].vapor.water *= 1.0 + step * change;
                // The liquid from above closes the water around everything below.
                let liquid = (bottom + stages[i].vapor.water - water_in).max(least);
                if i < top {
                    stages[i + 1].liquid.water = liquid;
                } else if let Some(cold) = &mut reflux {
                    cold.liquid.water = liquid;
                }
            }
            stages[0].liquid.water = bottom.max(least);
            starved = if dry { starved + 1 } else { 0 };
            if starved == STARVED {
                return Err(SourWaterError::NoSteam);
            }

            // `max` passes over a number that is none, so look for one here.
            let whole: f64 = stages.iter().chain(&reflux).map(Stage::sum).sum();
            if !whole.is_finite() {
                return Err(SourWaterError::NoConvergence { residual: whole });
            }
            if moved < TOLERANCE {
                return self.accept(stages, reflux, lost, fed, base, on, least);
            }
            // Shorter steps while the sweeps swing, longer ones while they settle.
            // numbers: solver
            step = if moved > before {
                (0.7 * step).max(0.004)
            } else {
                (1.03 * step).min(0.7)
            };
            before = moved;
        }
        Err(SourWaterError::NoConvergence { residual: before })
    }

    /// One gas on every stage, liquid and vapor: up to the feed for one mole that leaves at the bottom, and from the top down to the
    /// stage above the feed for one mole that leaves overhead. The last entry of the second list is the vapor that the feed stage must
    /// send up. Only sums of positive numbers, so that a trace keeps its digits.
    #[allow(clippy::type_complexity)]
    fn carry(
        &self,
        stages: &[Stage],
        ratio: &[Gases],
        gas: usize,
        on: usize,
        reach: impl Fn(usize) -> f64,
        returned: f64,
    ) -> (Vec<(f64, f64)>, Vec<(f64, f64)>) {
        // What a tray keeps of the vapor from below, for the change in steam between them.
        let kept = |i: usize| {
            let below = if i == 0 {
                return 0.0;
            } else {
                stages[i - 1].vapor.water
            };
            (1.0 - reach(i)) * stages[i].vapor.water / below
        };
        let mut below = Vec::with_capacity(on + 1);
        let (mut liquid, mut vapor) = (1.0, 0.0);
        for (i, ratio) in ratio.iter().enumerate().take(on + 1) {
            vapor = kept(i) * vapor + reach(i) * ratio[gas] * liquid;
            below.push((liquid, vapor));
            liquid = 1.0 + vapor;
        }
        let top = stages.len() - 1;
        let mut above = Vec::with_capacity(top - on + 1);
        let mut falling = returned;
        for i in (on + 1..=top).rev() {
            let leaving = 1.0 + falling;
            // vapor = kept (1 + liquid) + reach ratio liquid, solved for the liquid.
            let liquid = (leaving - kept(i)).max(0.0) / (kept(i) + reach(i) * ratio[i][gas]);
            above.push((liquid, leaving));
            falling = liquid;
        }
        above.push((0.0, 1.0 + falling));
        (below, above)
    }

    #[allow(clippy::too_many_arguments)]
    fn accept(
        &self,
        stages: Vec<Stage>,
        mut reflux: Option<Stage>,
        lost: f64,
        fed: Flow,
        base: f64,
        on: usize,
        least: f64,
    ) -> Result<Stripped, SourWaterError> {
        for (i, stage) in stages.iter().chain(&reflux).enumerate() {
            let base = if i <= on { base } else { 0.0 };
            stage.liquid.solution(base).check(stage.kelvin)?;
            // numbers: solver
            if stage.vapor.water <= 1.001 * least || stage.liquid.water <= 1.001 * least {
                return Err(SourWaterError::NoSteam);
            }
        }
        let water = match reflux {
            Some(_) => lost,
            None => stages[stages.len() - 1].vapor.water,
        };
        let gases = std::array::from_fn(|g| fed.gases[g] - stages[0].liquid.gases[g]);
        let overhead = Flow { water, gases };
        if let Some(cold) = &mut reflux {
            cold.vapor = overhead;
        }
        Ok(Stripped {
            stages,
            reflux,
            overhead,
        })
    }
}
