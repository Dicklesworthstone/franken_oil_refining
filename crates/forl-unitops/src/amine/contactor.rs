//! Absorption of sour gas in lean amine, stage by stage, and the closed circuit with a [`Stripper`].
//!
//! Hydrogen sulfide only hands over a proton, so it leaves every stage at equilibrium. Carbon dioxide reacts slowly with a
//! tertiary amine. It dissolves at a rate proportional to the free amine, to the liquid held on the stage and to the
//! distance from equilibrium. The constant of that rate also hides the mass transfer. It belongs to the unit and is fitted.
//! Lean solvent may enter at several heights.
//!
//! Left out: water taken up or given off by the gas, hydrocarbons dissolved in the solvent, and the gas's departure from an
//! ideal gas, which lowers the acid gases' fugacity by some percent at 30 bar.

use super::equilibrium::{AmineModelError, Loading, Solvent};
use super::stripper::{Regeneration, RichSolvent, Stripper};
use forl_qty::det;

const TOLERANCE: f64 = 1e-10;
const SWEEPS: usize = 2_000;

/// From the top of the absorber downward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactStage {
    /// Share of the lean solvent that enters here.
    pub lean_share: f64,
    /// Liquid on the stage, m³.
    pub liquid_m3: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Contactor {
    pub stages: Vec<ContactStage>,
    /// Fitted to the unit, m³/(mol s).
    pub co2_rate_m3_mol_s: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SourGas {
    pub mol_s: f64,
    /// Mole fractions of the whole gas.
    pub h2s: f64,
    pub co2: f64,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub heat_capacity_j_mol_k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeanSolvent {
    pub solvent: Solvent,
    pub loading: Loading,
    pub temperature_k: f64,
    /// Unloaded solution.
    pub kg_s: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Absorption {
    /// Mole fractions of the treated gas.
    pub h2s: f64,
    pub co2: f64,
    pub rich: Loading,
    pub gas_out_k: f64,
    pub rich_k: f64,
}

/// What leaves one stage: the gas upward and the solvent downward, at one temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StageOutlet {
    pub kelvin: f64,
    /// Mole fractions of the gas.
    pub h2s: f64,
    pub co2: f64,
    pub loading: Loading,
}

impl Absorption {
    /// What leaves at the two ends of these stages, which stand from the top downward.
    pub(crate) fn of(stages: &[StageOutlet]) -> Self {
        let (top, bottom) = (stages[0], stages[stages.len() - 1]);
        Self {
            h2s: top.h2s,
            co2: top.co2,
            rich: bottom.loading,
            gas_out_k: top.kelvin,
            rich_k: bottom.kelvin,
        }
    }
}

impl Contactor {
    fn check(&self, gas: &SourGas, lean: &LeanSolvent) -> Result<(), AmineModelError> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let shares: f64 = self.stages.iter().map(|s| s.lean_share).sum();
        let sound = self
            .stages
            .iter()
            .all(|s| s.lean_share >= 0.0 && positive(s.liquid_m3))
            && self.stages.first().is_some_and(|s| s.lean_share > 0.0)
            && (shares - 1.0).abs() < 1e-9
            && positive(self.co2_rate_m3_mol_s)
            && [
                gas.mol_s,
                gas.h2s,
                gas.pressure_pa,
                gas.temperature_k,
                gas.heat_capacity_j_mol_k,
                lean.kg_s,
            ]
            .into_iter()
            .all(positive)
            && gas.co2 >= 0.0
            && gas.h2s + gas.co2 < 0.5
            && lean.loading.h2s >= 0.0
            && lean.loading.co2 >= 0.0;
        if sound {
            lean.solvent.check()
        } else {
            Err(AmineModelError::InvalidSpecification)
        }
    }

    pub fn absorb(&self, gas: &SourGas, lean: &LeanSolvent) -> Result<Absorption, AmineModelError> {
        Ok(Absorption::of(&self.absorb_by_stage(gas, lean)?))
    }

    /// The same answer on every stage, from the top downward.
    pub fn absorb_by_stage(
        &self,
        gas: &SourGas,
        lean: &LeanSolvent,
    ) -> Result<Vec<StageOutlet>, AmineModelError> {
        self.check(gas, lean)?;
        let n = self.stages.len();
        let solvent = lean.solvent;
        let carrier = gas.mol_s * (1.0 - gas.h2s - gas.co2);
        let entering = [gas.h2s, gas.co2].map(|y| y / (1.0 - gas.h2s - gas.co2));
        let lean_in = [lean.loading.h2s, lean.loading.co2];
        let lean_heat = solvent
            .evaluate(lean.temperature_k, lean.loading)?
            .heat_j_mol;
        let lean_sensible = solvent.enthalpy_j_kg(lean.temperature_k)?;
        // Amine that passes each stage, mol/s.
        let feeds: Vec<f64> = self
            .stages
            .iter()
            .map(|s| s.lean_share * lean.kg_s * solvent.amine_mol_kg())
            .collect();
        let amine: Vec<f64> = feeds
            .iter()
            .scan(0.0, |sum, feed| {
                *sum += feed;
                Some(*sum)
            })
            .collect();

        let mut kelvin = vec![0.5 * (lean.temperature_k + gas.temperature_k) + 5.0; n]; // numbers: solver
        let mut held: [Vec<f64>; 2] =
            lean_in.map(|a| (0..n).map(|i| a + 0.02 * (i + 1) as f64).collect()); // numbers: solver
        // Moles of each gas per mole of carrier in the gas that leaves a stage.
        let mut rising = entering.map(|y| vec![y; n]);
        let (mut step, mut before) = (0.5, f64::INFINITY);
        for _ in 0..SWEEPS {
            let mut moved: f64 = 0.0;
            let mut heat = vec![0.0; n];
            // Acid gas that the liquid carries off a stage = `kept` × what came with it + `taken` × gas ratio, mol/s.
            let mut law = [vec![(0.0, 0.0); n], vec![(0.0, 0.0); n]];
            for i in 0..n {
                let loading = Loading {
                    h2s: held[0][i],
                    co2: held[1][i],
                };
                let at = solvent.evaluate(kelvin[i], loading)?;
                heat[i] = at.heat_j_mol;
                let pascal = gas.pressure_pa / (1.0 + rising[0][i] + rising[1][i]);
                law[0][i] = (0.0, amine[i] * pascal * loading.h2s / at.h2s_pa);
                // Rate = conductance × (pressure in the gas − pressure over the liquid).
                let conductance = self.co2_rate_m3_mol_s
                    * at.free_amine_mol_m3
                    * self.stages[i].liquid_m3
                    * Solvent::henry_co2(kelvin[i]);
                let kept = amine[i] / (amine[i] + conductance * at.co2_pa / loading.co2);
                law[1][i] = (kept, kept * conductance * pascal);
            }
            for g in 0..2 {
                // Down from the top: what the liquid carries off is `fixed` + `per_gas` × the gas ratio that comes from
                // below. Then up from the entering gas. Nothing is ever subtracted, so the traces left in a well-washed gas
                // keep their digits.
                let mut stages = Vec::with_capacity(n);
                // `spare` is the carrier's flow less `per_gas`.
                let (mut fixed, mut per_gas, mut spare) = (0.0, 0.0, carrier);
                for i in 0..n {
                    let (kept, taken) = law[g][i];
                    let coming = fixed + feeds[i] * lean_in[g];
                    let slope = kept * per_gas + taken;
                    let whole = taken + kept * carrier + (1.0 - kept) * spare;
                    stages.push((kept * coming, slope, (1.0 - kept) * coming, whole));
                    fixed = kept * coming + slope * (1.0 - kept) * coming / whole;
                    per_gas = slope * carrier / whole;
                    spare *= carrier / whole;
                }
                let mut below = entering[g];
                for i in (0..n).rev() {
                    let (stays, slope, leaves, whole) = stages[i];
                    let y = (carrier * below + leaves) / whole;
                    let a = ((stays + slope * y) / amine[i]).max(1e-12); // numbers: solver
                    let change = det::ln(a / held[g][i]);
                    moved = moved.max(change.abs());
                    held[g][i] *= det::exp(step * change);
                    rising[g][i] = y;
                    below = y;
                }
            }
            // Heat: a tridiagonal system in the temperatures, with the solution's heat capacity taken between the lean
            // solvent's temperature and the stage's.
            let gas_side = gas.mol_s * gas.heat_capacity_j_mol_k;
            let mut liquid_side = Vec::with_capacity(n);
            for i in 0..n {
                let above = kelvin[i] - lean.temperature_k;
                let away = if above.abs() < 1e-3 { 1e-3 } else { above };
                let per_kg =
                    (solvent.enthalpy_j_kg(lean.temperature_k + away)? - lean_sensible) / away;
                liquid_side.push(per_kg * amine[i] / solvent.amine_mol_kg());
            }
            let (mut upper, mut right) = (vec![0.0; n], vec![0.0; n]);
            for i in 0..n {
                let (from_above, heat_above) = if i == 0 {
                    (0.0, 0.0)
                } else {
                    (liquid_side[i - 1], amine[i - 1] * heat[i - 1])
                };
                let released = amine[i] * heat[i] - heat_above - feeds[i] * lean_heat;
                let from_gas = if i + 1 == n {
                    gas_side * (gas.temperature_k - lean.temperature_k)
                } else {
                    0.0
                };
                let (above_upper, above_right) = if i == 0 {
                    (0.0, 0.0)
                } else {
                    (upper[i - 1], right[i - 1])
                };
                let pivot = liquid_side[i] + gas_side - from_above * above_upper;
                upper[i] = if i + 1 == n { 0.0 } else { gas_side / pivot };
                right[i] = (released + from_gas + from_above * above_right) / pivot;
            }
            for i in (0..n).rev() {
                let below = if i + 1 == n { 0.0 } else { right[i + 1] };
                right[i] += upper[i] * below;
                let change = lean.temperature_k + right[i] - kelvin[i];
                moved = moved.max(change.abs() / kelvin[i]);
                kelvin[i] += step * change;
            }
            if moved < TOLERANCE {
                return (0..n)
                    .map(|i| {
                        let whole = 1.0 + rising[0][i] + rising[1][i];
                        let loading = Loading {
                            h2s: held[0][i],
                            co2: held[1][i],
                        };
                        solvent.check_state(kelvin[i], loading)?;
                        Ok(StageOutlet {
                            kelvin: kelvin[i],
                            h2s: rising[0][i] / whole,
                            co2: rising[1][i] / whole,
                            loading,
                        })
                    })
                    .collect();
            }
            // Shorter steps after a pass that went the wrong way, and longer ones again while all goes well. A rough start
            // must not leave the rest of the way to be crawled.
            step = if moved > before {
                (0.8 * step).max(0.05) // numbers: solver
            } else {
                (1.1 * step).min(0.5) // numbers: solver
            };
            before = moved;
        }
        Err(AmineModelError::NoConvergence { residual: before })
    }
}

/// An absorber and its regenerator with the same solvent going round.
#[derive(Clone, Debug, PartialEq)]
pub struct AmineCircuit {
    pub contactor: Contactor,
    pub stripper: Stripper,
    pub solvent: Solvent,
    pub solvent_kg_s: f64,
    pub lean_k: f64,
    /// The rich solvent after the heat exchanger.
    pub stripper_feed_k: f64,
}

impl AmineCircuit {
    /// The treated gas and the regeneration that a sour gas and a reboiler heat (J per kg of unloaded solution) lead to.
    pub fn run(
        &self,
        gas: &SourGas,
        heat_j_kg: f64,
    ) -> Result<(Absorption, Regeneration), AmineModelError> {
        let mut loading = Loading {
            h2s: 1e-3,
            co2: 1e-3,
        };
        let mut residual = f64::INFINITY;
        for _ in 0..60 {
            let lean = LeanSolvent {
                solvent: self.solvent,
                loading,
                temperature_k: self.lean_k,
                kg_s: self.solvent_kg_s,
            };
            let absorbed = self.contactor.absorb(gas, &lean)?;
            let rich = RichSolvent {
                solvent: self.solvent,
                loading: absorbed.rich,
                temperature_k: self.stripper_feed_k,
            };
            let regenerated = self.stripper.regenerate(&rich, heat_j_kg)?;
            residual = (regenerated.lean.h2s - loading.h2s)
                .abs()
                .max((regenerated.lean.co2 - loading.co2).abs());
            if residual < 1e-10 {
                return Ok((absorbed, regenerated));
            }
            loading = regenerated.lean;
        }
        Err(AmineModelError::NoConvergence { residual })
    }
}
