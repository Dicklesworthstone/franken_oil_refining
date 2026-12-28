//! The water that the boilers of `crude_refinery.rs` take: who brings it back, who makes it up, and what warms it (RC-33.89).
//!
//! ```text
//!   reboilers' condensate ──────────┐
//!   turbine's condensate ─► pump ───┼─► deaerator ─► pump ─► boilers, cracker's boiler, hydrogen plant's furnace
//!   make-up from outside ───────────┘        ▲
//!                              steam from the low main
//! ```
//!
//! - **What comes back.** A reboiler's steam leaves it as boiling water, 15 K above the reboiler (`forl_flowsheet::own_gas::steam_gives`), and the steam of the
//!   turbine's last part as the water of its condenser. All of it comes back.
//! - **What is made up** is the steam that units blow into their oil or feed to a reaction, and the water that the boilers let out against salt. It comes with
//!   [`MAKE_UP_K`].
//! - **The deaerator** mixes the three with steam from the low main until the water boils. How much steam that takes follows from the first law alone. It
//!   passes by the turbine's last part, so it costs power.
//! - **The pump behind it** warms the water by a kelvin or so. The boilers get it at 125.3 °C, so the deaerator boils that much colder.
//!
//! Vented steam, leaks, flash steam from the water that is let out, and make-up that products warm first are missing.
//!
//! numbers: invented (how cold the make-up comes)

use super::condensing::{self, Condensed};
use super::pumps::{self, condensate_j_kg};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::moist_air::root;
use forl_flowsheet::network::water::{Saturation, Steam};
use forl_flowsheet::own_gas::{FEED_WATER_K, LET_OUT};

/// Water from outside, 15 °C.
/// numbers: invented
pub const MAKE_UP_K: f64 = 288.15;
/// How far below and above the boilers' water the deaerator's temperature is sought, K.
/// numbers: solver
const NEAR_K: [f64; 2] = [10.0, 1.0];
/// Two turns of the search may differ by this share of the feed water, and it may take so many.
/// numbers: solver
const STILL: f64 = 1e-12;
const TURNS: usize = 60;

/// Everything about the boilers' water that the turbine's condenser does not decide, kg/s and W above liquid water at its triple point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Water {
    /// Steam that is made, and water that is let out for it.
    pub made_kg_s: f64,
    pub let_out_kg_s: f64,
    /// Condensate of all reboilers, and what it holds.
    pub back_kg_s: f64,
    pub back_w: f64,
    /// Steam that units use up.
    pub used_kg_s: f64,
    /// The low main, from which the deaerator draws.
    pub low: Steam,
}

/// The deaerator in one hour, with the turbine's last part and its condenser.
#[derive(Clone, Debug, PartialEq)]
pub struct Deaerated {
    pub water: Water,
    pub steam_kg_s: f64,
    /// Steam that is left for the last part of the turbine.
    pub turned_kg_s: f64,
    /// How warm the water boils here, K.
    pub kelvin: f64,
    /// What the pump of the condensate gives to it before the deaerator, and the pump of the feed water behind it, W.
    pub pumps_w: [f64; 2],
}

fn boiling_j_kg(kelvin: f64) -> Result<f64, GasError> {
    Ok(Saturation::at_temperature(kelvin)?.liquid_j_kg)
}

/// Steam with `low_j_kg` that brings the water to a boil, kg/s. Without its condensate and the pump of that, the water lacks `wanted_w`. The condensate and
/// this steam are `left_kg_s` together, so each kilogram taken here is one less that comes back with `cold_j_kg`.
pub fn asks_kg_s(wanted_w: f64, left_kg_s: f64, cold_j_kg: f64, pump_w: f64, low_j_kg: f64) -> f64 {
    (wanted_w - left_kg_s * cold_j_kg - pump_w) / (low_j_kg - cold_j_kg)
}

impl Water {
    /// `made_kg_s` is all steam. `reboilers`: the steam of each and the temperature at which it condenses.
    pub fn new(
        made_kg_s: f64,
        used_kg_s: f64,
        reboilers: impl IntoIterator<Item = (f64, f64)>,
        low: Steam,
    ) -> Result<Self, GasError> {
        let [mut back_kg_s, mut back_w] = [0.0; 2];
        for (kg_s, kelvin) in reboilers {
            back_kg_s += kg_s;
            back_w += kg_s * boiling_j_kg(kelvin)?;
        }
        Ok(Self {
            made_kg_s,
            let_out_kg_s: made_kg_s * LET_OUT / (1.0 - LET_OUT),
            back_kg_s,
            back_w,
            used_kg_s,
            low,
        })
    }

    pub fn feed_kg_s(&self) -> f64 {
        self.made_kg_s + self.let_out_kg_s
    }

    pub fn make_up_kg_s(&self) -> f64 {
        self.used_kg_s + self.let_out_kg_s
    }

    /// Steam at the low main that no unit takes. The deaerator and the turbine's last part share it.
    pub fn left_kg_s(&self) -> f64 {
        self.made_kg_s - self.used_kg_s - self.back_kg_s
    }

    /// How warm the deaerator boils, so that its pump hands the water on as warm as the boilers want it, and what that pump gives, W.
    fn boils(&self) -> Result<(f64, f64), GasError> {
        let wanted = boiling_j_kg(FEED_WATER_K)?;
        let feed_kg_s = self.feed_kg_s();
        let pump_w = |kelvin| pumps::shaft_w(&pumps::feed_water(feed_kg_s, kelvin)?);
        let [below, above] = NEAR_K;
        let kelvin = root([FEED_WATER_K - below, FEED_WATER_K + above], |kelvin| {
            // In kilojoules, so that the search ends as finely as one for a temperature.
            Ok((boiling_j_kg(kelvin)? + pump_w(kelvin)? / feed_kg_s - wanted) / 1e3)
        })?;
        Ok((kelvin, pump_w(kelvin)?))
    }

    /// The deaerator's steam hangs on the condenser's water, and that on the steam that is left for the turbine, so both are found in turns.
    pub fn run(self, cold_k: f64) -> Result<(Deaerated, Condensed), GasError> {
        let (kelvin, feed_w) = self.boils()?;
        let wanted_w = self.feed_kg_s() * boiling_j_kg(kelvin)?
            - self.back_w
            - self.make_up_kg_s() * boiling_j_kg(MAKE_UP_K)?;
        let left = self.left_kg_s();
        let mut steam_kg_s = 0.0;
        for _ in 0..TURNS {
            let turned_kg_s = left - steam_kg_s;
            let shell = condensing::run(&self.low, turned_kg_s, cold_k)?;
            let condensate_w = pumps::shaft_w(&pumps::condensate(&shell.fall, kelvin)?)?;
            let cold_j_kg = condensate_j_kg(shell.fall.behind.pascal)?;
            let next = asks_kg_s(wanted_w, left, cold_j_kg, condensate_w, self.low.j_kg);
            let supported = [0.0, left];
            if !(supported[0]..=supported[1]).contains(&next) {
                return Err(GasError::OutsideDomain {
                    variable: "steam that the deaerator asks of the low main, kg/s",
                    value: next,
                    supported,
                });
            }
            if (next - steam_kg_s).abs() <= STILL * self.feed_kg_s() {
                let found = Deaerated {
                    water: self,
                    steam_kg_s,
                    turned_kg_s,
                    kelvin,
                    pumps_w: [condensate_w, feed_w],
                };
                return Ok((found, shell));
            }
            steam_kg_s = next;
        }
        Err(GasError::NoConvergence { iterations: TURNS })
    }
}
