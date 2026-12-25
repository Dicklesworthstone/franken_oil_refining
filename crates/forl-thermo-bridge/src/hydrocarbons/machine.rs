//! A vapor that a machine pushes to a higher pressure (RC-33.74).
//!
//! FrankenSim gives heat, volume and entropy of the real mixture. [`Hydrocarbons::raised`] follows `dh = v dp / efficiency` along the pressure and never
//! reads the entropy. [`Hydrocarbons::raised_without_loss`] looks for the temperature at which the entropy is the one before and never reads the volume.
//! With an efficiency of 1 both must end in the same state.
//!
//! What goes through a machine counts as vapor all the way, also where a little of it would condense.

use super::{Hydrocarbons, RANGE_K, mean, sum, within};
use crate::gas::GasError;
use crate::records::GAS_CONSTANT;
use forl_qty::det;
use forl_qty::fs_boundary::{Pressure, Temperature};
use fs_thermochem::eos::peng_robinson::PengRobinsonPhaseV1;

/// Between these pressures a machine may push a vapor, Pa, by our choice. No plant tests the equation above 57 bar.
pub const MACHINE_PA: [f64; 2] = [100_000.0, 20_000_000.0];
/// A step along the pressure, in its logarithm. A machine cut in three at odd places needs the same power within one part in 10^8 (`tests/machines.rs`).
const STEP: f64 = 0.1;
/// The search for a temperature ends when it moves by less than this, K.
const STILL_K: f64 = 1e-10;
const TURNS: usize = 60;
/// Parts of the interval over which the ideal gas's entropy is summed by Simpson's rule.
const PARTS: usize = 16;

/// A vapor in front of a machine or behind it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vapor {
    pub kelvin: f64,
    pub pascal: f64,
    /// Above the ideal gas at 25 °C.
    pub j_mol: f64,
    pub m3_mol: f64,
    /// What the entropy lacks to that of the ideal gas in the same state, J in a mole and a kelvin.
    residual_j_mol_k: f64,
}

impl Hydrocarbons {
    pub fn vapor(&self, kelvin: f64, pascal: f64, shares: &[f64]) -> Result<Vapor, GasError> {
        within("temperature_k", kelvin, RANGE_K)?;
        within("pressure_pa", pascal, MACHINE_PA)?;
        let state = self
            .mixture(shares)?
            .evaluate_pt(Temperature::new(kelvin), Pressure::new(pascal))?;
        let found = state.select(PengRobinsonPhaseV1::Vapor);
        Ok(Vapor {
            kelvin,
            pascal,
            j_mol: self.ideal(kelvin, shares) + found.residual_enthalpy_j_mol(),
            m3_mol: found.compressibility_factor() * GAS_CONSTANT * kelvin / pascal,
            residual_j_mol_k: found.residual_entropy_j_mol_k(),
        })
    }

    /// What the entropy gains from one state of a vapor to another, J in a mole and a kelvin.
    pub fn entropy_gain(&self, from: &Vapor, to: &Vapor, shares: &[f64]) -> f64 {
        // The integral of cp / T is H / T at both ends and the integral of H / T² between them, and with ln T for T that is one of H / T.
        let over = |kelvin: f64| {
            let each = self.substances.iter().map(|s| s.gas_j_mol(kelvin));
            mean(shares, each) / sum(shares) / kelvin
        };
        let (low, width) = (det::ln(from.kelvin), det::ln(to.kelvin / from.kelvin));
        let within: f64 = (0..=PARTS)
            .map(|i| {
                let weight = match i {
                    0 | PARTS => 1.0,
                    _ if i % 2 == 1 => 4.0,
                    _ => 2.0,
                };
                weight * over(det::exp(low + width * i as f64 / PARTS as f64))
            })
            .sum();
        let warmed = over(to.kelvin) - over(from.kelvin) + within * width / (3.0 * PARTS as f64);
        warmed - GAS_CONSTANT * det::ln(to.pascal / from.pascal) + to.residual_j_mol_k
            - from.residual_j_mol_k
    }

    /// The vapor at this pressure that holds this heat, J in a mole. The search begins at `near_k`.
    pub fn vapor_with_heat(
        &self,
        j_mol: f64,
        pascal: f64,
        shares: &[f64],
        near_k: f64,
    ) -> Result<Vapor, GasError> {
        self.vapor_where(pascal, shares, near_k, |found| found.j_mol - j_mol)
    }

    /// Behind a machine without losses, to which no heat comes and from which none goes.
    pub fn raised_without_loss(
        &self,
        before: &Vapor,
        pascal: f64,
        shares: &[f64],
    ) -> Result<Vapor, GasError> {
        higher(before, pascal)?;
        self.vapor_where(pascal, shares, before.kelvin, |found| {
            self.entropy_gain(before, found, shares)
        })
    }

    /// Behind a machine that loses the same part of its work in every small step of the pressure: `efficiency` is the polytropic one.
    pub fn raised(
        &self,
        before: &Vapor,
        pascal: f64,
        shares: &[f64],
        efficiency: f64,
    ) -> Result<Vapor, GasError> {
        higher(before, pascal)?;
        within("efficiency", efficiency, [0.01, 1.0])?;
        let ratio = det::ln(pascal / before.pascal);
        let steps = (ratio / STEP).ceil() as usize;
        let step = ratio / steps as f64;
        let mut now = *before;
        // Heat over the logarithm of the pressure rises by v p / efficiency. Runge and Kutta's four slopes for each step.
        let slope = |at: &Vapor| at.m3_mol * at.pascal / efficiency;
        for i in 0..steps {
            let ahead = |part: f64| {
                if i + 1 == steps && part == 1.0 {
                    pascal
                } else {
                    before.pascal * det::exp(step * (i as f64 + part))
                }
            };
            let (half, full) = (ahead(0.5), ahead(1.0));
            let at = |heat, pascal| self.vapor_with_heat(heat, pascal, shares, now.kelvin);
            let first = slope(&now);
            let second = slope(&at(now.j_mol + step / 2.0 * first, half)?);
            let third = slope(&at(now.j_mol + step / 2.0 * second, half)?);
            let fourth = slope(&at(now.j_mol + step * third, full)?);
            let gain = step / 6.0 * (first + 2.0 * (second + third) + fourth);
            now = at(now.j_mol + gain, full)?;
        }
        Ok(now)
    }

    /// Where `miss` is zero. It must rise with the temperature.
    fn vapor_where(
        &self,
        pascal: f64,
        shares: &[f64],
        near_k: f64,
        miss: impl Fn(&Vapor) -> f64,
    ) -> Result<Vapor, GasError> {
        let mut last = near_k;
        let mut was = miss(&self.vapor(last, pascal, shares)?);
        let mut now = last + 1.0;
        for _ in 0..TURNS {
            let found = self.vapor(now, pascal, shares)?;
            let is = miss(&found);
            let step = -is * (now - last) / (is - was);
            if is == 0.0 || step.abs() < STILL_K {
                return Ok(found);
            }
            (last, was) = (now, is);
            now += step;
        }
        Err(GasError::NoConvergence { iterations: TURNS })
    }
}

/// The pressures before, between and behind steps that all have the same ratio.
pub fn equal_ratios(pascal: [f64; 2], steps: usize) -> Vec<f64> {
    let [low, high] = pascal;
    let step = det::ln(high / low) / steps as f64;
    let between = (1..steps).map(|i| low * det::exp(step * i as f64));
    std::iter::once(low).chain(between).chain([high]).collect()
}

fn higher(before: &Vapor, pascal: f64) -> Result<(), GasError> {
    if pascal > before.pascal {
        within("pressure_pa", pascal, MACHINE_PA).map(|_| ())
    } else {
        Err(GasError::OutsideDomain {
            variable: "pressure_behind_pa",
            value: pascal,
            supported: [before.pascal, MACHINE_PA[1]],
        })
    }
}
