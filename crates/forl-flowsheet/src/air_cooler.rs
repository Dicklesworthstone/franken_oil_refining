//! An air cooler: water runs through rows of finned tubes, a fan blows air across them, and the water's outlet follows from the weather (RC-33.37).
//!
//! Every tube passes the air as often as there are rows, and the water enters where the air leaves. Each pass is cut into pieces, and the air of one place
//! stays there from row to row. What the water loses in a piece the air gains.
//!
//! Inside the tubes stands Gnielinski's law with FrankenSim's water. Copper, fins and the air's own film are one conductance with two fitted numbers
//! (`forl_thermo_bridge::tube::Fins`). [`ALMERIA`] belongs to one pilot cooler and holds for no other. `tests/air_cooler.rs` holds it against two campaigns
//! that were foretold before they were read.
//!
//! The air is dry and may be colder than ice, but water that would leave below 0.01 °C is refused. Wind, hot air that is drawn in again, dirt and the
//! fan's work are not in here.

use forl_unitops::network::gas::GasError;
use forl_unitops::network::moist_air::{MoistAir, root};
use forl_unitops::network::tube::{
    Crossing, Fins, LIQUID_K, LiquidWater, REYNOLDS, inside, reynolds,
};
use std::fmt;

/// Pieces along each pass.
const PIECES: usize = 10; // numbers: solver
/// A guess at the outlet that asks for water this much warmer than came in is far enough off, K.
const ENOUGH_K: f64 = 1.0; // numbers: solver
/// The search for the outlet starts this much above the coldest water that flows turbulent, K.
const ABOVE_K: f64 = 1e-6; // numbers: solver

/// The fins of the pilot cooler at the Plataforma Solar de Almería, per metre of its 60 tubes. The range is that of the fit, widened by a tenth.
/// numbers: fitted (27 points of campaign DC-cal in Zenodo record 17312369)
pub const ALMERIA: Fins = Fins {
    w_m_k: 37.61,
    exponent: 0.7866,
    // numbers: published (Serrano Rodríguez 2026, equation 8.2, at full speed)
    full_kg_s: 29.17,
    // numbers: fitted (the flows of the same 27 points, widened by a tenth)
    water_kg_s: [1.23, 7.54],
    air_kg_s: [1.97, 24.0],
};

/// What comes to the cooler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoolerInlet {
    pub warm_k: f64,
    pub water_kg_s: f64,
    pub water_pa: f64,
    pub air_k: f64,
    /// Dry air.
    pub air_kg_s: f64,
}

/// What leaves it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoolerOutlet {
    pub cold_k: f64,
    /// The mean of the air that leaves.
    pub air_k: f64,
    /// What the water lost. The air gained the same.
    pub heat_w: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CoolerError {
    /// A size, flow or fitted number that is not positive, or no tubes.
    InvalidOperation,
    /// The water comes no warmer than the air.
    NothingToCool { warm_k: f64, air_k: f64 },
    /// The water would leave as ice.
    Freezes,
    /// The water would cool so far that it no longer flows turbulent, and the law inside the tubes ends there.
    TurnsLaminar,
    /// A temperature or flow outside its range, or no solution.
    Gas(GasError),
}

impl CoolerError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::NothingToCool { .. } | Self::Freezes | Self::TurnsLaminar => Some(106),
            Self::Gas(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for CoolerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CoolerError {}

impl From<GasError> for CoolerError {
    fn from(error: GasError) -> Self {
        Self::Gas(error)
    }
}

/// A cooler at one place.
#[derive(Clone, Copy, Debug)]
pub struct AirCooler {
    pub air: MoistAir,
    pub inner_m: f64,
    /// Side by side in each row.
    pub tubes: u32,
    pub rows: u32,
    /// Of one pass.
    pub length_m: f64,
    pub fins: Fins,
}

impl AirCooler {
    fn sound(&self, inlet: &CoolerInlet) -> bool {
        let positive = [
            self.inner_m,
            self.length_m,
            self.fins.w_m_k,
            self.fins.full_kg_s,
            inlet.water_kg_s,
            inlet.air_kg_s,
        ];
        positive.iter().all(|v| v.is_finite() && *v > 0.0)
            && self.fins.exponent.is_finite()
            && self.tubes > 0
            && self.rows > 0
    }

    pub fn run(&self, inlet: &CoolerInlet) -> Result<CoolerOutlet, CoolerError> {
        if !self.sound(inlet) {
            return Err(CoolerError::InvalidOperation);
        }
        if inlet.warm_k <= inlet.air_k {
            return Err(CoolerError::NothingToCool {
                warm_k: inlet.warm_k,
                air_k: inlet.air_k,
            });
        }
        let tubes = f64::from(self.tubes);
        let warmer = self.air.dry(inlet.air_k + 1.0)?;
        let air_w_k = inlet.air_kg_s * (warmer - self.air.dry(inlet.air_k)?);
        let piece = Crossing {
            inner_m: self.inner_m,
            length_m: self.length_m / PIECES as f64,
            fins_w_m_k: self.fins.conductance(inlet.water_kg_s, inlet.air_kg_s)?,
            water_kg_s: inlet.water_kg_s / tubes,
            water_pa: inlet.water_pa,
            air_w_k: air_w_k / (tubes * PIECES as f64),
        };
        // No outlet is colder than the air, and none colder than the law allows.
        let mut coldest_k = inlet.air_k.max(LIQUID_K[0]);
        let mut colder = CoolerError::Freezes;
        let water = |kelvin| LiquidWater::at(kelvin, inlet.water_pa);
        inside(&water(inlet.warm_k)?, self.inner_m, piece.water_kg_s)?;
        let beyond = |kelvin| -> Result<f64, GasError> {
            Ok(reynolds(&water(kelvin)?, self.inner_m, piece.water_kg_s) - REYNOLDS[0])
        };
        if beyond(coldest_k)? < 0.0 {
            coldest_k = ABOVE_K + root([coldest_k, inlet.warm_k], beyond)?;
            colder = CoolerError::TurnsLaminar;
        }
        if self.back(&piece, inlet, coldest_k)?[0] > inlet.warm_k {
            return Err(colder);
        }
        let cold_k = root([coldest_k, inlet.warm_k], |cold_k| {
            Ok(self.back(&piece, inlet, cold_k)?[0] - inlet.warm_k)
        })?;
        let heat_w = tubes * self.back(&piece, inlet, cold_k)?[1];
        Ok(CoolerOutlet {
            cold_k,
            air_k: inlet.air_k + heat_w / air_w_k,
            heat_w,
        })
    }

    /// From a guess at the outlet, where the fresh air comes, back through all rows: how warm the water must have come, K, and the heat of one tube, W.
    fn back(
        &self,
        piece: &Crossing,
        inlet: &CoolerInlet,
        cold_k: f64,
    ) -> Result<[f64; 2], GasError> {
        let mut air = [inlet.air_k; PIECES];
        let (mut water_k, mut heat_w) = (cold_k, 0.0);
        for row in 0..self.rows {
            for step in 0..PIECES {
                // The tube turns at the end of each row.
                let place = if row % 2 == 0 {
                    step
                } else {
                    PIECES - 1 - step
                };
                let [enters_k, heat] = piece.back(water_k, air[place])?;
                air[place] += heat / piece.air_w_k;
                (water_k, heat_w) = (enters_k, heat_w + heat);
                if water_k > inlet.warm_k + ENOUGH_K {
                    return Ok([water_k, heat_w]);
                }
            }
        }
        Ok([water_k, heat_w])
    }
}
