//! What the equation of state says of a stage, in a form with which a column can calculate (RC-33.67).

use super::{Hydrocarbons, RANGE_K, Side};
use crate::gas::GasError;
use forl_qty::det;

/// A liquid and a vapor on one stage, and how both change near the temperature at which the equation was asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    pub kelvin: f64,
    /// Each substance's share in the vapor over its share in the liquid, as a logarithm, and how it rises, 1/K.
    ln_ratios: Vec<f64>,
    slopes: Vec<f64>,
    /// What each substance brings to the liquid's and to the vapor's heat, above the ideal gas at 25 °C, J/mol, and how it rises, J/(mol K).
    pub liquid: Vec<[f64; 2]>,
    pub vapor: Vec<[f64; 2]>,
    /// Of the liquid and of the vapor.
    pub compressibility: [f64; 2],
}

impl Stage {
    /// The ratios at another temperature, on a straight line over 1/T.
    pub fn ratios_at(&self, kelvin: f64, ratios: &mut [f64]) {
        let way = (kelvin - self.kelvin) * (self.kelvin / kelvin);
        let lines = self.ln_ratios.iter().zip(&self.slopes);
        for (ratio, (ln, slope)) in ratios.iter_mut().zip(lines) {
            *ratio = det::exp(ln + slope * way);
        }
    }
}

/// How far a number is from another, as the logarithm of their ratio.
pub fn off(number: f64, wanted: f64) -> f64 {
    det::ln(number / wanted)
}

impl Hydrocarbons {
    pub fn stage(
        &self,
        kelvin: f64,
        pascal: f64,
        liquid: &[f64],
        vapor: &[f64],
    ) -> Result<Stage, GasError> {
        // A second look one kelvin away, on the side where there is room, says how the heats rise.
        let toward = if kelvin < f64::midpoint(RANGE_K[0], RANGE_K[1]) {
            1.0
        } else {
            -1.0
        };
        let look = |shares, side| -> Result<_, GasError> {
            let here = self.partials(kelvin, pascal, shares, side)?;
            let there = self.partials(kelvin + toward, pascal, shares, side)?;
            let heats = here.j_mol.iter().zip(&there.j_mol);
            let heats: Vec<_> = heats.map(|(a, b)| [*a, (b - a) / toward]).collect();
            Ok((here, heats))
        };
        let (below, liquid) = look(liquid, Side::Liquid)?;
        let (above, vapor) = look(vapor, Side::Vapor)?;
        let less =
            |a: &[f64], b: &[f64]| -> Vec<f64> { a.iter().zip(b).map(|(a, b)| a - b).collect() };
        Ok(Stage {
            kelvin,
            ln_ratios: less(&below.ln_fugacity, &above.ln_fugacity),
            slopes: less(&below.slope, &above.slope),
            liquid,
            vapor,
            compressibility: [below.compressibility, above.compressibility],
        })
    }

    /// The ratios of a stage of which nothing is known but its temperature and its pressure: Wilson's law, with which FrankenSim's own flash begins. A
    /// column that has settled does not remember them.
    pub fn first_ratios(&self, kelvin: f64, pascal: f64) -> Vec<f64> {
        let each = self.components.iter().map(|c| {
            let warm = 1.0 - c.critical_temperature.value() / kelvin;
            let power = 5.373 * (1.0 + c.acentric_factor) * warm;
            c.critical_pressure.value() / pascal * det::exp(power)
        });
        each.collect()
    }
}
