//! How heat passes from condensing steam through a tube into water (RC-33.36), and from water through finned tubes into air (RC-33.37).
//!
//! Water is FrankenSim's: IAPWS-IF97 for density and heats, R12-08 for viscosity, R15-11 for conductivity. The law inside the tube is the one that
//! FrankenSim's `fs-convection` prints and the law outside is that of `fs-multiphase`. Those two crates are not linked, because they bring the
//! finite-element stack along. A program inside FrankenSim's tree holds both of them against this module (`tests/fixtures/plant/condenser_reference.tsv`).
//!
//! The steam has no air in it and the tube has no dirt on it, except for what the caller gives as fouling. Real condensers have both.

use crate::gas::GasError;
use crate::moist_air::within;
use crate::water::Saturation;
use forl_qty::det;
use forl_qty::fs_boundary::{Pressure, Temperature};
use fs_thermochem::water::if97::regions::If97FluidState;
use fs_thermochem::water::if97::{If97Region, If97State, MAXIMUM_PRESSURE_PA, saturation_pressure};
use fs_thermochem::water::transport::If97TransportState;
use std::f64::consts::PI;

/// Where the equations for liquid water hold, K.
pub const LIQUID_K: [f64; 2] = [273.16, 623.15];
/// Where Gnielinski's law holds: Reynolds and Prandtl numbers.
pub const REYNOLDS: [f64; 2] = [3_000.0, 5.0e6];
pub const PRANDTL: [f64; 2] = [0.5, 2_000.0];
const GRAVITY: f64 = 9.806_65;
/// Nusselt's film on a horizontal tube, and how much of its own cooling the condensate adds to the latent heat.
const FILM: f64 = 0.729;
const SUBCOOLED: f64 = 0.68;
/// The film is liquid, so its water is taken at a pressure a little above that of the steam.
const ABOVE: f64 = 1.001;
/// The wall's temperature settles in a few rounds, because the film's coefficient goes with the fourth root of the difference. So does the water's.
const ROUNDS: usize = 60;
const SETTLED_K: f64 = 1e-10;

/// Liquid water at one temperature and pressure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiquidWater {
    pub kg_m3: f64,
    /// Zero at the triple point.
    pub j_kg: f64,
    pub j_kg_k: f64,
    pub pa_s: f64,
    pub w_m_k: f64,
}

fn refused(error: impl std::fmt::Display) -> GasError {
    GasError::Refused(error.to_string())
}

impl LiquidWater {
    /// Water that would boil at this pressure is refused.
    pub fn at(kelvin: f64, pascal: f64) -> Result<Self, GasError> {
        let temperature = Temperature::new(within("water_temperature_k", kelvin, LIQUID_K)?);
        let boils = saturation_pressure(temperature).map_err(refused)?.value();
        let pressure = within("water_pressure_pa", pascal, [boils, MAXIMUM_PRESSURE_PA])?;
        let state = If97State::at_pressure_temperature(
            Pressure::new(pressure),
            temperature,
            If97Region::Region1,
        )
        .map_err(refused)?;
        let moves = If97TransportState::from_state(If97FluidState::Gibbs(state));
        let moves = moves.map_err(refused)?;
        Ok(Self {
            kg_m3: state.density().value(),
            j_kg: state.specific_enthalpy().value(),
            j_kg_k: state.cp().value(),
            pa_s: moves.dynamic_viscosity().value(),
            w_m_k: moves.thermal_conductivity().value(),
        })
    }

    pub fn prandtl(&self) -> f64 {
        self.pa_s * self.j_kg_k / self.w_m_k
    }
}

/// One tube.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tube {
    pub outer_m: f64,
    pub inner_m: f64,
    pub metal_w_m_k: f64,
    /// Dirt on the water's side, m²·K/W of inner surface.
    pub fouling_m2_k_w: f64,
}

/// What passes at one place of a tube.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    /// From the steam to the water, W/(m²·K) of outer surface.
    pub w_m2_k: f64,
    /// The outer face of the tube.
    pub wall_k: f64,
}

/// How much less the tubes of a bundle condense than one alone, because condensate rains on the lower ones. `row` is the number of tubes above one
/// another. Eissenberg's measured factor, as I. Demirel prints it (thesis, Naval Postgraduate School, 1980, equation 4).
pub fn bundle(row: f64) -> f64 {
    0.6 + 0.42 * det::pow(row, -0.25)
}

/// An eighth of the friction factor of a smooth tube, which is the wall's shear over density times velocity squared. The friction law of
/// FrankenSim's card "convection.gnielinski".
pub fn eighth_of_friction(reynolds: f64) -> f64 {
    let root = 0.79 * det::ln(reynolds) - 1.64;
    1.0 / (8.0 * root * root)
}

/// Gnielinski's law for turbulent flow in a smooth tube (International Chemical Engineering 16 (1976) 359), with the friction law and the range of
/// FrankenSim's `fs-convection` card "convection.gnielinski". The entrance of the tube is left out. The crude of `forl_unitops::fouling::preheat` uses it too.
pub fn nusselt(reynolds: f64, prandtl: f64) -> Result<f64, GasError> {
    let reynolds = within("reynolds", reynolds, REYNOLDS)?;
    let prandtl = within("prandtl", prandtl, PRANDTL)?;
    let eighth = eighth_of_friction(reynolds);
    let bend = det::exp(det::ln(prandtl) * 2.0 / 3.0) - 1.0;
    Ok(eighth * (reynolds - 1_000.0) * prandtl / (1.0 + 12.7 * det::sqrt(eighth) * bend))
}

/// The mean difference of temperature between two streams on both sides of a wall, K, from the differences at its two ends. It holds where both
/// temperatures go in a straight line with the heat that passed. Both differences are above zero.
pub fn mean_difference([one, other]: [f64; 2]) -> f64 {
    let x = (one - other) / (one + other);
    let xx = x * x;
    // Where both are nearly the same, the quotient would lose its digits. The next term of the series is less than a rounding.
    if xx < 1e-4 {
        0.5 * (one + other) / (1.0 + xx * (1.0 / 3.0 + xx * (1.0 / 5.0 + xx / 7.0)))
    } else {
        (one - other) / det::ln(one / other)
    }
}

/// Of water that flows through a tube.
pub fn reynolds(water: &LiquidWater, inner_m: f64, kg_s: f64) -> f64 {
    4.0 * kg_s / (PI * inner_m * water.pa_s)
}

/// From a tube's inner face to the water that flows through, W/(m²·K) of inner surface.
pub fn inside(water: &LiquidWater, inner_m: f64, kg_s: f64) -> Result<f64, GasError> {
    let nusselt = nusselt(reynolds(water, inner_m, kg_s), water.prandtl())?;
    Ok(nusselt * water.w_m_k / inner_m)
}

/// What lies between the water's film and the air that blows across finned tubes, per metre of tube: `w_m_k · (air / full_kg_s)^exponent`. Metal,
/// fins and the air's own film are all in it. The two numbers are fitted and belong to one cooler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fins {
    pub w_m_k: f64,
    pub exponent: f64,
    /// The air at which the conductance is `w_m_k`.
    pub full_kg_s: f64,
    /// The flows for which the numbers were held against measurements. Others are refused.
    pub water_kg_s: [f64; 2],
    pub air_kg_s: [f64; 2],
}

impl Fins {
    pub fn conductance(&self, water_kg_s: f64, air_kg_s: f64) -> Result<f64, GasError> {
        within("water_kg_s", water_kg_s, self.water_kg_s)?;
        let air = within("air_kg_s", air_kg_s, self.air_kg_s)?;
        Ok(self.w_m_k * det::pow(air / self.full_kg_s, self.exponent))
    }
}

/// A piece of finned tube with water inside and air across it. All flows are those of one tube in this piece.
#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub inner_m: f64,
    pub length_m: f64,
    pub fins_w_m_k: f64,
    pub water_kg_s: f64,
    pub water_pa: f64,
    /// The air's flow times its specific heat, W/K.
    pub air_w_k: f64,
}

impl Crossing {
    /// From the end where the water leaves back to where it came in: its temperature there, K, and the heat that passed, W. Along the piece the water
    /// counts with its mean temperature, and the air crosses it without mixing.
    pub fn back(&self, leaves_k: f64, air_k: f64) -> Result<[f64; 2], GasError> {
        let mut enters_k = leaves_k;
        for _ in 0..ROUNDS {
            let middle_k = f64::midpoint(enters_k, leaves_k);
            let water = LiquidWater::at(middle_k, self.water_pa)?;
            let film = PI * self.inner_m * inside(&water, self.inner_m, self.water_kg_s)?;
            let passes = self.length_m / (1.0 / film + 1.0 / self.fins_w_m_k);
            let share = -det::expm1(-passes / self.air_w_k);
            let heat = self.air_w_k * share * (middle_k - air_k);
            let next = leaves_k + heat / (self.water_kg_s * water.j_kg_k);
            let moved = (next - enters_k).abs();
            enters_k = next;
            if moved < SETTLED_K {
                return Ok([enters_k, heat]);
            }
        }
        Err(GasError::NoConvergence { iterations: ROUNDS })
    }
}

impl Tube {
    pub fn reynolds(&self, water: &LiquidWater, kg_s: f64) -> f64 {
        reynolds(water, self.inner_m, kg_s)
    }

    /// From the inner face to the water that flows through, W/(m²·K) of inner surface.
    pub fn inside(&self, water: &LiquidWater, kg_s: f64) -> Result<f64, GasError> {
        inside(water, self.inner_m, kg_s)
    }

    /// From the steam to the outer face, W/(m²·K): Nusselt's film on one horizontal tube, with the film's water at the mean temperature of both.
    pub fn film(&self, steam: &Saturation, wall_k: f64) -> Result<f64, GasError> {
        let colder = within(
            "steam_above_wall_k",
            steam.temperature_k - wall_k,
            [f64::MIN_POSITIVE, steam.temperature_k - LIQUID_K[0]],
        )?;
        let water = LiquidWater::at(
            steam.temperature_k - colder / 2.0,
            ABOVE * steam.pressure_pa,
        )?;
        let taken = steam.latent_j_kg() + SUBCOOLED * water.j_kg_k * colder;
        let runs = GRAVITY * water.kg_m3 * (water.kg_m3 - steam.vapor_kg_m3) / water.pa_s;
        let conducts = water.w_m_k * water.w_m_k * water.w_m_k;
        Ok(FILM * det::pow(runs * conducts * taken / (colder * self.outer_m), 0.25))
    }

    /// Everything between the steam and the water: the film with the bundle's factor, the metal, the dirt and the water's own resistance.
    pub fn between(
        &self,
        steam: &Saturation,
        bundle: f64,
        [water_k, water_pa]: [f64; 2],
        kg_s: f64,
    ) -> Result<Passage, GasError> {
        let across = steam.temperature_k - water_k;
        let inside = self.inside(&LiquidWater::at(water_k, water_pa)?, kg_s)?;
        let metal = self.outer_m * det::ln(self.outer_m / self.inner_m) / (2.0 * self.metal_w_m_k);
        let rest = metal + (self.fouling_m2_k_w + 1.0 / inside) * self.outer_m / self.inner_m;
        let mut wall_k = f64::midpoint(steam.temperature_k, water_k);
        for _ in 0..ROUNDS {
            let film = bundle * self.film(steam, wall_k)?;
            let next = steam.temperature_k - across / (1.0 + rest * film);
            let moved = (next - wall_k).abs();
            wall_k = next;
            if moved < SETTLED_K {
                return Ok(Passage {
                    w_m2_k: (wall_k - water_k) / (rest * across),
                    wall_k,
                });
            }
        }
        Err(GasError::NoConvergence { iterations: ROUNDS })
    }

    /// Water flows through a short piece of the tube: its temperature at the end, and what passed. The steam keeps its temperature, so the difference
    /// dies away exponentially.
    pub fn along(
        &self,
        steam: &Saturation,
        bundle: f64,
        [enters_k, water_pa]: [f64; 2],
        kg_s: f64,
        length_m: f64,
    ) -> Result<(f64, Passage), GasError> {
        let surface = PI * self.outer_m * length_m;
        let mut leaves_k = enters_k;
        for _ in 0..ROUNDS {
            let middle_k = f64::midpoint(enters_k, leaves_k);
            let here = self.between(steam, bundle, [middle_k, water_pa], kg_s)?;
            let carries = kg_s * LiquidWater::at(middle_k, water_pa)?.j_kg_k;
            let left = det::exp(-here.w_m2_k * surface / carries);
            let next = steam.temperature_k - (steam.temperature_k - enters_k) * left;
            let moved = (next - leaves_k).abs();
            leaves_k = next;
            if moved < SETTLED_K {
                return Ok((leaves_k, here));
            }
        }
        Err(GasError::NoConvergence { iterations: ROUNDS })
    }
}
