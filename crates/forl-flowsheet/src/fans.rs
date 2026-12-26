//! The power of fans that turn slower than they can (RC-33.78).
//!
//! The law that was foretold, the rating point of an energy code and the cube of the speed, was held against the meter of Almería's pilot plant and
//! failed: it missed the measured power by 123 in 100, where 20 were allowed. It stands in `tests/cooling.rs` and nowhere else. What stands here was
//! fitted to the same 23 states after they had been read, so nothing has judged it. Above 87% of the full speed nothing was measured.

use crate::cooling_tower::TowerError;
use forl_unitops::network::det;

/// The electricity of the pilot tower's fan goes with this power of its speed.
/// numbers: fitted (23 steady states of a tower and a dry cooler on one meter, Zenodo record 17312546)
pub const ALMERIA: f64 = 1.6905;

/// Fans side by side that turn equally fast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fans {
    /// From the wires with all of them at full speed, W.
    pub full_w: f64,
    pub exponent: f64,
}

impl Fans {
    /// `speed` is a share of the full one.
    pub fn power_w(&self, speed: f64) -> Result<f64, TowerError> {
        let sound = |x: f64| x.is_finite() && x > 0.0;
        if !(sound(self.full_w) && sound(self.exponent) && (0.0..=1.0).contains(&speed)) {
            return Err(TowerError::InvalidOperation);
        }
        if speed == 0.0 {
            return Ok(0.0);
        }
        Ok(self.full_w * det::exp(self.exponent * det::ln(speed)))
    }
}
