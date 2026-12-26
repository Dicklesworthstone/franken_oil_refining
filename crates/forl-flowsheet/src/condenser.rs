//! A surface condenser: steam condenses on a bundle of horizontal tubes, and cooling water flows through them in passes (RC-33.36).
//!
//! Nothing in here is fitted. Film, tube and water come from [`tube`](forl_unitops::network::tube). The steam is saturated and free of air, and it has
//! one temperature in the whole shell. The condensate leaves at that temperature.
//!
//! **This is what a clean condenser without air could do, not what a real one does.** Held blind against 54 measured points of a pilot plant it gives an
//! outlet that is 2.4 K too warm on average, because the real one passes about half as much heat for each kelvin (`tests/condenser.rs`).

use forl_unitops::network::gas::GasError;
use forl_unitops::network::moist_air::root;
use forl_unitops::network::tube::{LiquidWater, Tube};
use forl_unitops::network::water::Saturation;
use std::f64::consts::PI;

/// Steps along each pass.
const CELLS: u32 = 10; // numbers: solver
/// Water this close to the steam's temperature is as warm as the steam.
const SAME_K: f64 = 1e-7; // numbers: solver
/// The hottest steam that [`Condenser::under`] looks at. Above it a condenser would stand under more than one atmosphere.
const HOTTEST_K: f64 = 373.15; // numbers: solver

/// Six units of one design.
const SHAWNEE: f64 = (0.480 + 0.466 + 0.462 + 0.470 + 0.438 + 0.412) / 6.0; // numbers: published (bundle-factors-1992)

/// What the bundle leaves of the film's coefficient on a single tube in condensers of the Tennessee Valley Authority, measured in service shortly after
/// cleaning (T. J. Rabas, Argonne National Laboratory 1992, table 3, plain tubes). One number for each design, the mean of its units and metals. It
/// holds whatever a laboratory's bundle lacks: air, steam that has to find its way, and more rows.
pub const DESIGNS: &[(&str, f64)] = &[
    ("Gallatin 1 and 2", (0.555 + 0.566) / 2.0), // numbers: published (bundle-factors-1992)
    ("Gallatin 3 and 4", (0.460 + 0.470 + 0.567 + 0.518) / 4.0), // numbers: published (bundle-factors-1992)
    ("Shawnee", SHAWNEE),
    ("Kingston", (0.372 + 0.461) / 2.0), // numbers: published (bundle-factors-1992)
];
/// The mean of the four designs, for a condenser of a power plant whose own factor nobody measured.
pub const IN_SERVICE: f64 = (DESIGNS[0].1 + DESIGNS[1].1 + DESIGNS[2].1 + DESIGNS[3].1) / 4.0; // numbers: exact

/// A bundle of tubes. The water goes through `passes` groups of `tubes_a_pass` tubes, one after the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Condenser {
    pub tube: Tube,
    pub tubes_a_pass: u32,
    pub passes: u32,
    pub length_m: f64,
    /// What the neighbors leave of the film's coefficient on a single tube: [`bundle`](forl_unitops::network::tube::bundle) from a laboratory, for the
    /// tubes above one another, or [`IN_SERVICE`] from power plants.
    pub factor: f64,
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
    pub steam_k: f64,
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
    /// No steam, or steam that brings no heat.
    NoSteam { heat_w: f64 },
    /// Even at this temperature the water does not take all that the steam brings.
    TooMuchSteam { steam_k: f64, heat_w: f64 },
    /// A temperature, pressure or Reynolds number outside its range, or no solution.
    Gas(GasError),
}

impl CondenserError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::NothingCondenses { .. } | Self::NoSteam { .. } | Self::TooMuchSteam { .. } => {
                Some(106)
            }
            Self::Gas(error) => error.refusal_code(),
        }
    }
}

plain_error!(CondenserError, GasError => Gas);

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
            && self.factor.is_finite()
            && self.factor > 0.0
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
        let cells = self.passes * CELLS;
        let piece_m = self.length_m / f64::from(CELLS);
        let (mut warm_k, mut w_m2_k, mut passed) = (inlet.cold_k, 0.0, 0.0);
        for _ in 0..cells {
            // Water as warm as the steam takes up nothing more. The coefficient of the last piece that did stands for the rest.
            if inlet.steam_k - warm_k > SAME_K {
                let water = [warm_k, inlet.water_pa];
                let (leaves_k, here) =
                    self.tube.along(&steam, self.factor, water, each, piece_m)?;
                (warm_k, w_m2_k) = (leaves_k, here.w_m2_k);
            }
            passed += w_m2_k / f64::from(cells);
        }
        let heat_w = inlet.water_kg_s * (LiquidWater::at(warm_k, inlet.water_pa)?.j_kg - cold.j_kg);
        Ok(CondenserOutlet {
            steam_k: inlet.steam_k,
            warm_k,
            heat_w,
            condensed_kg_s: heat_w / steam.latent_j_kg(),
            w_m2_k: passed,
        })
    }

    /// The steam's temperature at which this water takes the heat that the steam brings, and what leaves then. `brings_w` is that heat for a
    /// temperature of the steam: a flow times what each kilogram gives up until it is water.
    pub fn under(
        &self,
        cold_k: f64,
        water_kg_s: f64,
        water_pa: f64,
        brings_w: impl Fn(&Saturation) -> f64,
    ) -> Result<CondenserOutlet, CondenserError> {
        let at = |steam_k: f64| -> Result<(f64, CondenserOutlet), CondenserError> {
            let inlet = CondenserInlet {
                steam_k,
                cold_k,
                water_kg_s,
                water_pa,
            };
            let leaves = self.run(&inlet)?;
            Ok((brings_w(&Saturation::at_temperature(steam_k)?), leaves))
        };
        // Steam a hair warmer than the water gives next to nothing.
        let coldest_k = cold_k + SAME_K;
        let (heat_w, _) = at(coldest_k)?;
        if !heat_w.is_finite() || heat_w <= 0.0 {
            return Err(CondenserError::NoSteam { heat_w });
        }
        let (heat_w, most) = at(HOTTEST_K)?;
        if !heat_w.is_finite() || most.heat_w < heat_w {
            return Err(CondenserError::TooMuchSteam {
                steam_k: HOTTEST_K,
                heat_w,
            });
        }
        let mut refused = None;
        let found = root([coldest_k, HOTTEST_K], |steam_k| match at(steam_k) {
            Ok((brings_w, leaves)) => Ok(leaves.heat_w - brings_w),
            Err(error) => {
                refused = Some(error);
                Err(GasError::NoConvergence { iterations: 0 })
            }
        });
        match (refused, found) {
            (Some(error), _) => Err(error),
            (None, found) => Ok(at(found?)?.1),
        }
    }
}
