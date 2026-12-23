//! A surface condenser: steam condenses on a bundle of horizontal tubes, and cooling water flows through them in passes (RC-33.36).
//!
//! Nothing in here is fitted. Film, tube and water come from [`tube`](forl_unitops::network::tube). The steam is saturated and free of air, and it has
//! one temperature in the whole shell. The condensate leaves at that temperature.
//!
//! **This is what a clean condenser without air could do, not what a real one does.** Held blind against 54 measured points of a pilot plant it gives an
//! outlet that is 2.4 K too warm on average, because the real one passes about half as much heat for each kelvin (`tests/condenser.rs`).

use forl_unitops::network::gas::GasError;
use forl_unitops::network::tube::{LiquidWater, Tube, bundle};
use forl_unitops::network::water::Saturation;
use std::f64::consts::PI;
use std::fmt;

/// Steps along each pass.
const CELLS: u32 = 10; // numbers: solver
/// Water this close to the steam's temperature is as warm as the steam.
const SAME_K: f64 = 1e-7; // numbers: solver

/// A bundle of tubes. The water goes through `passes` groups of `tubes_a_pass` tubes, one after the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Condenser {
    pub tube: Tube,
    pub tubes_a_pass: u32,
    pub passes: u32,
    pub length_m: f64,
    /// Tubes above one another, on average. The lower ones condense less.
    pub row: f64,
}

/// What comes to the condenser.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CondenserInlet {
    pub steam_k: f64,
    pub cold_k: f64,
    pub water_kg_s: f64,
    pub water_pa: f64,
}

/// What leaves it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CondenserOutlet {
    pub warm_k: f64,
    /// What the water took up, from its enthalpy. The steam gave the same.
    pub heat_w: f64,
    pub condensed_kg_s: f64,
    /// The mean from steam to water, W/(m²·K) of outer surface.
    pub w_m2_k: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CondenserError {
    /// A size, a flow or a resistance that cannot be, or no tubes.
    InvalidOperation,
    /// The water is as warm as the steam or warmer.
    NothingCondenses { steam_k: f64, cold_k: f64 },
    /// A temperature, pressure or Reynolds number outside its range, or no solution.
    Gas(GasError),
}

impl CondenserError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::NothingCondenses { .. } => Some(106),
            Self::Gas(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for CondenserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CondenserError {}

impl From<GasError> for CondenserError {
    fn from(error: GasError) -> Self {
        Self::Gas(error)
    }
}

impl Condenser {
    /// The outer surface of all tubes, m².
    pub fn surface_m2(&self) -> f64 {
        PI * self.tube.outer_m * self.length_m * f64::from(self.tubes_a_pass * self.passes)
    }

    fn sound(&self, inlet: &CondenserInlet) -> bool {
        let tube = &self.tube;
        let positive = [
            tube.inner_m,
            tube.outer_m - tube.inner_m,
            tube.metal_w_m_k,
            self.length_m,
            inlet.water_kg_s,
        ];
        positive.iter().all(|v| v.is_finite() && *v > 0.0)
            && tube.fouling_m2_k_w.is_finite()
            && tube.fouling_m2_k_w >= 0.0
            && self.row.is_finite()
            && self.row >= 1.0
            && self.tubes_a_pass > 0
            && self.passes > 0
    }

    pub fn run(&self, inlet: &CondenserInlet) -> Result<CondenserOutlet, CondenserError> {
        if !self.sound(inlet) {
            return Err(CondenserError::InvalidOperation);
        }
        let steam = Saturation::at_temperature(inlet.steam_k)?;
        let cold = LiquidWater::at(inlet.cold_k, inlet.water_pa)?;
        if inlet.cold_k >= inlet.steam_k {
            return Err(CondenserError::NothingCondenses {
                steam_k: inlet.steam_k,
                cold_k: inlet.cold_k,
            });
        }
        let each = inlet.water_kg_s / f64::from(self.tubes_a_pass);
        let (cells, factor) = (self.passes * CELLS, bundle(self.row));
        let piece_m = self.length_m / f64::from(CELLS);
        let (mut warm_k, mut w_m2_k, mut passed) = (inlet.cold_k, 0.0, 0.0);
        for _ in 0..cells {
            // Water as warm as the steam takes up nothing more. The coefficient of the last piece that did stands for the rest.
            if inlet.steam_k - warm_k > SAME_K {
                let water = [warm_k, inlet.water_pa];
                let (leaves_k, here) = self.tube.along(&steam, factor, water, each, piece_m)?;
                (warm_k, w_m2_k) = (leaves_k, here.w_m2_k);
            }
            passed += w_m2_k / f64::from(cells);
        }
        let heat_w = inlet.water_kg_s * (LiquidWater::at(warm_k, inlet.water_pa)?.j_kg - cold.j_kg);
        Ok(CondenserOutlet {
            warm_k,
            heat_w,
            condensed_kg_s: heat_w / steam.latent_j_kg(),
            w_m2_k: passed,
        })
    }
}
