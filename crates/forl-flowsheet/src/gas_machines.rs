//! Machines that push a gas from one pressure to a higher one, and the power that they need (RC-33.74).
//!
//! 1. [`Kind::Pistons`] needs the work of a machine without losses, over [`PISTONS`].
//! 2. [`Kind::Turbo`], blowers included, loses the same part of its work in every small step of the pressure: [`TURBO`] is its polytropic efficiency.
//!
//! A machine has steps with equal ratios of pressure and a cooler behind each. Heat, volume and entropy of the real gas are FrankenSim's.
//!
//! Not in here: motors, gears and bearings, part load, surge, the size and the speed of a machine.

use crate::staged::{ColumnError, dot};
use forl_unitops::network::hydrocarbons::{Hydrocarbons, Vapor, equal_ratios};

/// Ideal work over real work of large machines with pistons that push hydrogen.
/// numbers: published (`compressor/doe-2015/pistons_isentropic` in tests/fixtures/plant/figures.tsv)
pub const PISTONS: f64 = 0.88;
/// Polytropic, of turbo machines that are widely available. The same source calls 0.92 the best of their class.
/// numbers: published (`compressor/us-10724793/widely_available`)
pub const TURBO: f64 = 0.74;
/// The pressures before and behind a machine with three steps that pushes hydrogen in a refinery, Pa: no step here has a greater ratio than one of its.
/// numbers: published (`compressor/ogj-midwest/suction_pressure` and `discharge_pressure`, 250 and 1,450 psig)
pub const THREE_STEPS_PA: [f64; 2] = [1_825_014.676, 10_098_723.428];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Pistons,
    Turbo,
}

/// What a machine is asked to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Machine {
    pub kind: Kind,
    /// Ideal work over real work of pistons, or the polytropic efficiency of a turbo machine.
    pub efficiency: f64,
    pub steps: usize,
    /// Before the first step and behind the last.
    pub pascal: [f64; 2],
    /// At which the gas comes, and to which the last cooler brings it back.
    pub kelvin: f64,
    /// A drum at this temperature behind each cooler but the last, out of which only vapor goes on. Without one the gas comes back to `kelvin` and
    /// counts as vapor.
    pub drum_k: Option<f64>,
    /// The part of the pressure that each step's gas loses in a damper in front of the cylinder, and once more in one behind it.
    pub dampers: f64,
}

/// One step of a machine and the cooler behind it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub mol_s: f64,
    pub kg_s: f64,
    pub before: Vapor,
    pub behind: Vapor,
    pub watt: f64,
    /// Of a machine without losses between the same pressures.
    pub ideal_w: f64,
    /// What the cooler takes out.
    pub cooled_w: f64,
    /// What becomes liquid in the drum behind it.
    pub drained_kg_s: f64,
}

/// The fewest steps of which none has a greater ratio than those of the machine at [`THREE_STEPS_PA`].
pub fn steps(pascal: [f64; 2]) -> usize {
    let mut steps = 1;
    // A step's ratio is the third root of that machine's: its power is compared, so that no root is needed.
    let most = THREE_STEPS_PA[1] / THREE_STEPS_PA[0];
    let ratio = pascal[1] / pascal[0];
    while ratio * ratio * ratio > (0..steps).map(|_| most).product() {
        steps += 1;
    }
    steps
}

impl Machine {
    /// One machine as FORL's refinery has them: with a published efficiency, as many steps as [`steps`] says, and no loss in dampers.
    pub fn new(kind: Kind, pascal: [f64; 2], kelvin: f64) -> Self {
        let (efficiency, steps) = match kind {
            Kind::Pistons => (PISTONS, steps(pascal)),
            Kind::Turbo => (TURBO, 1),
        };
        Self {
            kind,
            efficiency,
            steps,
            pascal,
            kelvin,
            drum_k: None,
            dampers: 0.0,
        }
    }

    /// Pushes moles a second of each substance.
    pub fn push(&self, gases: &Hydrocarbons, mol_s: &[f64]) -> Result<Vec<Step>, ColumnError> {
        let flows = |mol_s: &[f64]| mol_s.iter().sum::<f64>();
        let sound = mol_s.len() == gases.kg_mol().len()
            && mol_s.iter().all(|n| n.is_finite() && *n >= 0.0)
            && flows(mol_s) > 0.0
            && self.steps > 0
            && self.pascal[0] < self.pascal[1]
            && self.efficiency > 0.0
            && self.efficiency <= 1.0
            && (0.0..0.5).contains(&self.dampers); // numbers: solver
        if !sound {
            return Err(ColumnError::InvalidOperation);
        }
        let all = flows(mol_s);
        let mut shares: Vec<f64> = mol_s.iter().map(|n| n / all).collect();
        let (mut flow, mut kelvin) = (all, self.kelvin);
        let ends = equal_ratios(self.pascal, self.steps);
        let mut steps = Vec::with_capacity(self.steps);
        for (i, ends) in ends.windows(2).enumerate() {
            let (low, high) = (
                ends[0] * (1.0 - self.dampers),
                ends[1] / (1.0 - self.dampers),
            );
            let before = gases.vapor(kelvin, low, &shares)?;
            let ideal = gases.raised_without_loss(&before, high, &shares)?;
            let least = ideal.j_mol - before.j_mol;
            let behind = match self.kind {
                Kind::Pistons => {
                    let held = before.j_mol + least / self.efficiency;
                    gases.vapor_with_heat(held, high, &shares, ideal.kelvin)?
                }
                Kind::Turbo => gases.raised(&before, high, &shares, self.efficiency)?,
            };
            let last = i + 1 == self.steps;
            let (cooled, on, next) = match self.drum_k {
                Some(drum_k) if !last => {
                    kelvin = drum_k;
                    let parted = gases.split(drum_k, high, &shares)?;
                    let (on, vapor) = if parted.vapor < 1.0 {
                        (parted.vapor, parted.vapor_shares)
                    } else {
                        (1.0, shares.clone()) // numbers: exact
                    };
                    (parted.j_mol, on, vapor)
                }
                _ => {
                    kelvin = self.kelvin;
                    let cooled = gases.vapor(kelvin, high, &shares)?;
                    (cooled.j_mol, 1.0, shares.clone()) // numbers: exact
                }
            };
            let kg_s = flow * dot(&shares, gases.kg_mol());
            steps.push(Step {
                mol_s: flow,
                kg_s,
                before,
                behind,
                watt: flow * (behind.j_mol - before.j_mol),
                ideal_w: flow * least,
                cooled_w: flow * (behind.j_mol - cooled),
                drained_kg_s: kg_s - flow * on * dot(&next, gases.kg_mol()),
            });
            flow *= on;
            shares = next;
        }
        Ok(steps)
    }
}
