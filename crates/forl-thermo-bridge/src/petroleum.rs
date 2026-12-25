//! A narrow cut of an oil, known by its boiling point and its gravity: its heat, density and molar mass (RC-33.25), and what the equation of state needs of
//! it (RC-33.67).
//!
//! The heats are the National Bureau of Standards' of 1929 (Miscellaneous Publication 97). Critical temperature and pressure are Lee and Kesler's of 1976, as
//! "Fuels" 6 (2025) 36 prints them. R. Fleckenstein's thesis (Colorado School of Mines, T-1913) prints them in °R and psi. Converted, its last number is
//! 9.901 where the paper has 9.9099. From 300 to 700 K and gravities of 0.60 to 1.07 the two differ by at most 0.012 K and 0.08% of the pressure.
//!
//! The acentric factor is nobody's correlation. It is the one with which the equation boils where the cut boils.

use crate::gas::GasError;
use crate::moist_air::{root, within};
use forl_qty::det;
use forl_qty::fs_boundary::{MolarMass, Pressure, Temperature};
use fs_thermochem::eos::peng_robinson::{
    PengRobinsonComponentV1, PengRobinsonMixtureV1, PengRobinsonPhaseV1,
};
use std::f64::consts::LN_10;

const ZERO_K: f64 = 273.15;
/// Water at 60 °F, kg/m³, to which specific gravity refers: 8.33722 pounds in a US gallon, by the same publication.
pub const WATER_KG_M3: f64 = 999.019;
/// J/kg in one Btu/lb.
const BTU_LB: f64 = 2_326.0;
/// Temperatures of the laws for heat, K: 32 to 750 °F for the liquid (p. 26 of the Bureau's publication).
pub const HEAT_RANGE_K: [f64; 2] = [273.15, 672.04];
/// Specific gravities of the oils with which the Bureau compared its law for the liquid's heat (its Table 11). A cut outside gets the heat of the nearer end.
const HEAT_GRAVITIES: [f64; 2] = [0.64, 1.0];
/// Boiling points of a cut, K, and specific gravities. The choice is ours. The paper calls the critical data good for 5 to 50 carbon atoms. The 51 hydrocarbons
/// of `tests/critical_points.rs` boil between 301 and 616 K and have gravities of 0.625 to 1.030: the law misses their measured critical temperatures by 0.9%
/// and their pressures by 4.2% (root mean square). Cycle oil reaches a little beyond them.
pub const CUT_BOILS_K: [f64; 2] = [300.0, 700.0];
pub const CUT_GRAVITY: [f64; 2] = [0.62, 1.07];
/// Between these the gravity of an oil is searched for.
const GRAVITIES: [f64; 2] = [0.5, 1.1];
/// One atmosphere, Pa.
const ATMOSPHERE: f64 = 101_325.0;
/// Between these the acentric factor is searched for, by halving.
const ACENTRIC: [f64; 2] = [0.0, 1.5];
const HALVINGS: usize = 60;
/// A single phase is a liquid if its compressibility is below this: at its critical point the equation gives every substance 0.307.
const DENSE: f64 = 0.3;

/// Heat content above the liquid at 0 °C, J/kg, and its slope with temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heat {
    pub liquid: f64,
    pub liquid_slope: f64,
    pub vapor: f64,
    pub vapor_slope: f64,
}

/// Equations 5 and 6 of NBS Miscellaneous Publication 97. The Bureau found the first good to 4% up to 400 °F and to about 5% up to 750 °F,
/// and the second to 10%.
pub fn heat(kelvin: f64, gravity: f64) -> Heat {
    let f = 1.8 * (kelvin - ZERO_K) + 32.0;
    let gravity = gravity.clamp(HEAT_GRAVITIES[0], HEAT_GRAVITIES[1]);
    let root = det::sqrt(gravity);
    let liquid = BTU_LB * (0.388 * (f - 32.0) + 0.000_45 / 2.0 * (f * f - 1_024.0)) / root;
    let liquid_slope = 1.8 * BTU_LB * (0.388 + 0.000_45 * f) / root;
    let latent = BTU_LB * (110.9 - 0.09 * f) / gravity;
    Heat {
        liquid,
        liquid_slope,
        vapor: liquid + latent,
        vapor_slope: liquid_slope - 1.8 * BTU_LB * 0.09 / gravity,
    }
}

/// kg/m³ of a liquid oil at its own temperature, from its density at 60 °F. The law of Standing and Katz at one atmosphere, for light oils (RSC
/// Advances 10 (2020) 33911, eq. 41, whose print lacks the bracket before 8.1). No range is printed. For an oil of 22 °API it stands 0.2% above the National
/// Bureau of Standards' table of 1937 at 100 °F and 3.4% above it at 499 °F, where the table ends. The tower does not use it.
pub fn hot_density(kelvin: f64, kg_m3: f64) -> f64 {
    const LB_FT3: f64 = 0.453_592_37 / 0.028_316_846_592;
    let cold = kg_m3 / LB_FT3;
    let warmer = 1.8 * kelvin - 520.0;
    let first = 0.0133 + 152.4 * det::exp(-2.45 * det::ln(cold));
    let second = 8.1e-6 - 0.0622 * det::exp(-0.764 * LN_10 * cold);
    LB_FT3 * (cold - first * warmer + second * warmer * warmer)
}

/// kg/kmol, from the boiling temperature and the gravity (Processes 11 (2023) 426, eq. 9, after the API Technical Data Book).
pub fn molar_mass(boiling_k: f64, gravity: f64) -> f64 {
    let [a, b, c, d, e, f] = [42.965, 2.097e-4, 7.787_12, 2.084_76e-3, 1.260_07, 4.983_08];
    let power = b * boiling_k - c * gravity
        + d * boiling_k * gravity
        + e * det::ln(boiling_k)
        + f * det::ln(gravity);
    a * det::exp(power)
}

/// Cube root of a boiling temperature in °R. Over the specific gravity it is Watson's factor.
pub fn watson_root(boiling_k: f64) -> f64 {
    det::exp(det::ln(1.8 * boiling_k) / 3.0)
}

/// Critical temperature, K, and pressure, Pa.
pub fn critical(boils_k: f64, gravity: f64) -> [f64; 2] {
    let (t, s) = (boils_k, gravity);
    let kelvin = 189.8 + 450.6 * s + (0.4244 + 0.1174 * s) * t + (0.1441 - 1.0069 * s) * 1e5 / t;
    let ln_bar = 5.689 - 0.0566 / s - (0.436_39 + 4.1216 / s + 0.213_43 / (s * s)) * 1e-3 * t
        + (0.475_79 + 1.182 / s + 0.153_02 / (s * s)) * 1e-6 * t * t
        - (2.4505 + 9.9099 / (s * s)) * 1e-10 * t * t * t;
    [kelvin, 1e5 * det::exp(ln_bar)]
}

/// One cut, as a substance of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    pub name: String,
    pub boils_k: f64,
    /// Of the liquid at 60 °F over that of water at 60 °F.
    pub gravity: f64,
    pub kg_mol: f64,
}

impl Cut {
    pub(crate) fn sound(&self) -> Result<(), GasError> {
        within("cut_boils_k", self.boils_k, CUT_BOILS_K)?;
        within("cut_gravity", self.gravity, CUT_GRAVITY)?;
        within("cut_kg_mol", self.kg_mol, [0.05, 0.7])?;
        Ok(())
    }

    /// Of the ideal gas, J/mol. The Bureau's vapor stands in for it. That is our choice.
    pub(crate) fn gas_j_mol(&self, kelvin: f64) -> f64 {
        self.kg_mol * heat(kelvin, self.gravity).vapor
    }

    /// Critical data, with the acentric factor that lets the equation boil at the cut's boiling point under one atmosphere.
    pub(crate) fn component(&self) -> Result<PengRobinsonComponentV1, GasError> {
        let [kelvin, pascal] = critical(self.boils_k, self.gravity);
        let with = |acentric_factor| PengRobinsonComponentV1 {
            critical_temperature: Temperature::new(kelvin),
            critical_pressure: Pressure::new(pascal),
            acentric_factor,
            molar_mass: MolarMass::new(self.kg_mol),
        };
        let [mut low, mut high] = ACENTRIC;
        for _ in 0..HALVINGS {
            let middle = f64::midpoint(low, high);
            let state = PengRobinsonMixtureV1::new(vec![with(middle)], vec![1.0], vec![])?
                .evaluate_pt(Temperature::new(self.boils_k), Pressure::new(ATMOSPHERE))?;
            let liquid = state.select(PengRobinsonPhaseV1::Liquid);
            let vapor = state.select(PengRobinsonPhaseV1::Vapor);
            // The liquid still boils off as long as it has the greater fugacity, and a greater factor makes it boil later.
            let one = liquid.compressibility_factor() == vapor.compressibility_factor();
            let boils_off = if one {
                liquid.compressibility_factor() > DENSE
            } else {
                liquid.log_fugacity_coefficients()[0] > vapor.log_fugacity_coefficients()[0]
            };
            (low, high) = if boils_off {
                (middle, high)
            } else {
                (low, middle)
            };
        }
        Ok(with(f64::midpoint(low, high)))
    }
}

/// The specific gravity of an oil whose density, kg/m³, was measured at another temperature.
pub fn gravity(kelvin: f64, kg_m3: f64) -> Result<f64, GasError> {
    let dense = GRAVITIES.map(|gravity| gravity * WATER_KG_M3);
    let cold = root(dense, |cold| Ok(hot_density(kelvin, cold) - kg_m3))?;
    Ok(cold / WATER_KG_M3)
}

/// An oil as cuts of about this width. Its curve says what part of its volume boils below which temperature, °C, and is straight between its points. Every
/// cut boils in its middle. One Watson factor for all of them gives each its density, so that the volumes add up to the oil's. Beside the cuts stands
/// each one's part of the oil's weight.
pub fn cuts(
    label: &str,
    curve: &[[f64; 2]],
    gravity: f64,
    width_k: f64,
) -> Result<(Vec<Cut>, Vec<f64>), GasError> {
    let rising = curve
        .windows(2)
        .all(|w| w[0][0] < w[1][0] && w[0][1] < w[1][1]);
    let (Some(first), Some(last)) = (curve.first(), curve.last()) else {
        return Err(GasError::Refused("a boiling curve needs points".to_owned()));
    };
    if !(rising && first[0] == 0.0 && last[0] == 1.0 && width_k > 0.0) {
        let why = "a boiling curve rises from nothing to all of the oil";
        return Err(GasError::Refused(why.to_owned()));
    }
    within("oil_gravity", gravity, CUT_GRAVITY)?;
    let whole_k = last[1] - first[1];
    let count = (whole_k / width_k).round_ties_even().max(1.0);
    let edge = |i: usize| first[1] + whole_k * i as f64 / count;
    let below = |celsius: f64| {
        let line = curve.windows(2).find(|w| celsius <= w[1][1]);
        line.map_or(1.0, |w| {
            let [[low, from], [high, to]] = [w[0], w[1]];
            low + (high - low) * (celsius - from) / (to - from)
        })
    };
    let count = count as usize;
    let volumes: Vec<f64> = (0..count)
        .map(|i| below(edge(i + 1)) - below(edge(i)))
        .collect();
    let boils: Vec<f64> = (0..count)
        .map(|i| f64::midpoint(edge(i), edge(i + 1)) + ZERO_K)
        .collect();
    let roots: Vec<f64> = boils.iter().map(|b| watson_root(*b)).collect();
    let watson = volumes.iter().zip(&roots).map(|(v, r)| v * r).sum::<f64>() / gravity;
    let each = boils.iter().zip(&roots).map(|(boils_k, root)| {
        let gravity = root / watson;
        Cut {
            name: format!("{label} {:.0}", boils_k - ZERO_K),
            boils_k: *boils_k,
            gravity,
            kg_mol: 1e-3 * molar_mass(*boils_k, gravity),
        }
    });
    let cuts: Vec<Cut> = each.collect();
    let weights: Vec<f64> = volumes
        .iter()
        .zip(&cuts)
        .map(|(v, cut)| v * cut.gravity)
        .collect();
    let all: f64 = weights.iter().sum();
    Ok((cuts, weights.iter().map(|w| w / all).collect()))
}
