//! Regeneration of a loaded amine with reboiler steam, stage by stage.
//!
//! A reboiler and equilibrium stages above it. On every stage the pressures follow [`super::equilibrium`], the water's vapor
//! pressure and enthalpy are FrankenSim's, and the heat balance decides how much steam rises. A partial condenser returns the
//! water. Carbon dioxide may fall short of equilibrium by one Murphree efficiency.
//!
//! Left out: acid gas dissolved in the reflux and the sensible heat of the acid gas. Heat lost on the way is the caller's to
//! subtract from the steam's.

use super::equilibrium::{AmineModelError, Loading, R_GAS_J_MOL_K, Solvent, WATER_KG_MOL};
use forl_qty::det;
use forl_thermo_bridge::water::Saturation;

/// Largest relative change of any loading or steam flow in the last sweep.
const TOLERANCE: f64 = 1e-10;
const SWEEPS: usize = 2_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stripper {
    /// Equilibrium stages above the reboiler.
    pub stages: usize,
    /// Share of the way to equilibrium that carbon dioxide gets on each stage.
    pub co2_efficiency: f64,
    pub reboiler_pa: f64,
    pub top_pa: f64,
    pub condenser_k: f64,
}

/// What the rich solvent brings to the top stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RichSolvent {
    pub solvent: Solvent,
    pub loading: Loading,
    pub temperature_k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regeneration {
    pub lean: Loading,
    /// Condensed water returned, kg per kg of unloaded solution.
    pub reflux_kg_kg: f64,
    pub top_k: f64,
    pub reboiler_k: f64,
}

/// One stage of a regenerator: the solvent that leaves it and the vapor that rises from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    pub kelvin: f64,
    pub pascal: f64,
    pub loading: Loading,
    /// Steam that leaves upward, mol per kg of unloaded solution.
    pub steam: f64,
    /// Mole fraction of hydrogen sulfide in the vapor, at equilibrium with the solvent.
    pub h2s: f64,
}

impl Stripper {
    fn check(&self, rich: &RichSolvent, heat_j_kg: f64) -> Result<(), AmineModelError> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let sound = (1..=60).contains(&self.stages)
            && positive(self.co2_efficiency)
            && self.co2_efficiency <= 1.0
            && positive(self.top_pa)
            && positive(self.condenser_k)
            && self.reboiler_pa.is_finite()
            && self.reboiler_pa >= self.top_pa
            && positive(heat_j_kg)
            && positive(rich.loading.h2s)
            && rich.loading.co2 >= 0.0;
        if !sound {
            return Err(AmineModelError::InvalidSpecification);
        }
        rich.solvent.check()?;
        rich.solvent.check_state(rich.temperature_k, rich.loading)
    }

    /// The lean solvent for a given heat into the reboiler, J per kg of unloaded solution.
    pub fn regenerate(
        &self,
        rich: &RichSolvent,
        heat_j_kg: f64,
    ) -> Result<Regeneration, AmineModelError> {
        let stages = self.regenerate_by_stage(rich, heat_j_kg)?;
        let (bottom, top) = (stages[0], stages[stages.len() - 1]);
        Ok(Regeneration {
            lean: bottom.loading,
            reflux_kg_kg: top.steam * WATER_KG_MOL,
            top_k: top.kelvin,
            reboiler_k: bottom.kelvin,
        })
    }

    /// The same answer on every stage: the reboiler first, then upward.
    pub fn regenerate_by_stage(
        &self,
        rich: &RichSolvent,
        heat_j_kg: f64,
    ) -> Result<Vec<Stage>, AmineModelError> {
        self.check(rich, heat_j_kg)?;
        let (solvent, feed) = (rich.solvent, rich.loading);
        let (amine, water) = (solvent.amine_mol_kg(), solvent.water_mol_kg());
        let brought = solvent.enthalpy_j_kg(rich.temperature_k)?
            - amine * solvent.evaluate(rich.temperature_k, feed)?.heat_j_mol;
        let returned = Saturation::at_temperature(self.condenser_k)?.liquid_j_kg * WATER_KG_MOL;

        let last = self.stages;
        let mut stages: Vec<Stage> = (0..=last)
            .map(|i| {
                let up = i as f64 / last as f64;
                let pascal = self.reboiler_pa + (self.top_pa - self.reboiler_pa) * up;
                Ok(Stage {
                    kelvin: Saturation::at_pressure(pascal)?.temperature_k,
                    pascal,
                    loading: Loading {
                        h2s: feed.h2s * (0.1 + 0.9 * up),              // numbers: solver
                        co2: (feed.co2 * (0.1 + 0.9 * up)).max(1e-12), // numbers: solver
                    },
                    steam: 0.1 * water,
                    h2s: 0.0,
                })
            })
            .collect::<Result<_, AmineModelError>>()?;

        let (mut step, mut before) = (0.5, f64::INFINITY);
        for _ in 0..SWEEPS {
            let mut moved: f64 = 0.0;
            // Moles of each gas in the rising vapor per mole of amine, over the loading of the liquid it is at equilibrium with.
            let mut volatility = [vec![0.0; last + 1], vec![0.0; last + 1]];
            let mut held = vec![0.0; last + 1];
            for i in 0..=last {
                let reflux = if i == 0 { 0.0 } else { stages[i - 1].steam };
                let here = &mut stages[i];
                let wet = solvent.diluted(reflux * WATER_KG_MOL);
                let at = wet.evaluate(here.kelvin, here.loading)?;
                held[i] = at.heat_j_mol;
                let share = (water + reflux) / (water + reflux + amine);
                let steam = Saturation::at_temperature(here.kelvin)?;
                let of_water = steam.pressure_pa * share;
                // One Newton step to the bubble point. Clausius and Clapeyron give the slope for water.
                let per_kelvin = steam.latent_j_kg() * WATER_KG_MOL
                    / (R_GAS_J_MOL_K * here.kelvin * here.kelvin);
                let [h2s, co2] = wet.steepness(here.kelvin);
                let miss = of_water + at.h2s_pa + at.co2_pa - here.pascal;
                let slope = of_water * per_kelvin + at.h2s_pa * h2s + at.co2_pa * co2;
                let warmer = (-miss / slope).clamp(-5.0, 5.0); // numbers: solver
                moved = moved.max(warmer.abs() / here.kelvin);
                here.kelvin += 0.7 * warmer; // numbers: solver
                // Far from the solution the gases may claim more than the whole pressure.
                let left = (here.pascal - at.h2s_pa - at.co2_pa).max(0.1 * here.pascal);
                here.h2s = at.h2s_pa / here.pascal;
                let carried = here.steam / (left * amine);
                volatility[0][i] = carried * at.h2s_pa / here.loading.h2s;
                volatility[1][i] = carried * at.co2_pa / here.loading.co2;
            }
            // Around the stages from the bottom up to any one: liquid in = lean out + vapor out. All are proportional to the lean.
            for (gas, ratios) in volatility.iter().enumerate() {
                let (rich_in, efficiency) = [(feed.h2s, 1.0), (feed.co2, self.co2_efficiency)][gas];
                let (mut liquid, mut vapor) = (1.0, 0.0);
                let mut over_lean = Vec::with_capacity(last + 1);
                for (i, ratio) in ratios.iter().enumerate() {
                    over_lean.push(liquid);
                    let reach = if i == 0 { 1.0 } else { efficiency };
                    vapor += reach * (ratio * liquid - vapor);
                    liquid = 1.0 + vapor;
                }
                for (stage, over) in stages.iter_mut().zip(over_lean) {
                    let old = if gas == 0 {
                        &mut stage.loading.h2s
                    } else {
                        &mut stage.loading.co2
                    };
                    let change = det::ln((rich_in * over / liquid).max(1e-12) / *old);
                    moved = moved.max(change.abs());
                    *old *= det::exp(step * change);
                }
            }
            let lean_out = solvent.enthalpy_j_kg(stages[0].kelvin)? - amine * held[0];
            for i in 0..=last {
                let rising =
                    Saturation::at_temperature(stages[i].kelvin)?.vapor_j_kg * WATER_KG_MOL;
                let (coming, falling) = if i == last {
                    (brought, returned)
                } else {
                    let above = stages[i + 1].kelvin;
                    (
                        solvent.enthalpy_j_kg(above)? - amine * held[i + 1],
                        Saturation::at_temperature(above)?.liquid_j_kg * WATER_KG_MOL,
                    )
                };
                // Too little heat to make steam: the least flow keeps the sweep going and the check below refuses the result.
                let steam =
                    ((heat_j_kg + coming - lean_out) / (rising - falling)).max(1e-3 * water);
                let change = steam / stages[i].steam - 1.0;
                moved = moved.max(change.abs());
                stages[i].steam *= 1.0 + step * change;
            }
            if moved < TOLERANCE {
                for stage in &stages {
                    solvent.check_state(stage.kelvin, stage.loading)?;
                    // numbers: solver
                    if stage.steam <= 1.001e-3 * water {
                        return Err(AmineModelError::NoSteam);
                    }
                }
                return Ok(stages);
            }
            if moved > before {
                step = (0.8 * step).max(0.05); // numbers: solver
            }
            before = moved;
        }
        Err(AmineModelError::NoConvergence { residual: before })
    }
}
