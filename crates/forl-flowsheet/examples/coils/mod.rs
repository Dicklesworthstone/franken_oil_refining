//! Who makes steam hotter than its main in `crude_refinery.rs`, and who warms the natural gas of the hydrogen plant (RC-33.89). Until then nobody did.
//!
//! ```text
//! crude heater:      flame ─► crude's tubes ─► coil for steam ─► the crude's last tubes ─► the heater's own air ─► chimney
//! hydrogen furnace:  tubes with catalyst ─► coil for steam and natural gas ─► boiler ─► chimney
//! ```
//!
//! - **In the crude heater** lies a coil for the steam of both towers and of the cracker. Gela's two crude heaters superheat steam for their column, and Trecate's
//!   coil lies before the last tubes that warm crude. Behind all of the crude's tubes the gas would be colder than the steam has to become. The chimney stays as
//!   it is, so the heater burns more for the steam.
//! - **The furnace** warms its own feed with the gas that leaves its tubes, before that gas raises steam.
//! - **[`APPROACH_K`]** is the least between the gas and what it warms, at both ends of a coil and at both ends of the crude's last tubes. An hour in which it is
//!   less is refused.
//!
//! What a coil loses in pressure, how large it is and how hot its metal gets is missing.
//!
//! numbers: invented (the least distance, as at the exchangers for the feeds)

use super::own_gas::HOUR_S;
use super::warmth::APPROACH_K;
use forl_flowsheet::heaters::{AIR_K, Fired};
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::moist_air::root;
use forl_flowsheet::train::Carrier;
use forl_unitops::heater::flue::FlueError;

/// A coil in one hour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coil {
    pub heat_w: f64,
    /// Flue gas before the coil and behind it, K.
    pub gas_k: [f64; 2],
    /// The coldest that comes and the hottest that leaves, K.
    pub warmed_k: [f64; 2],
}

/// The coil in the crude heater, and the tubes behind it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Before {
    pub coil: Coil,
    /// What the crude takes behind the coil, W.
    pub crude_w: f64,
    /// Flue gas behind those tubes, K.
    pub gas_k: f64,
    /// The crude before them and behind them, K.
    pub crude_k: [f64; 2],
}

fn refused(variable: &'static str, value: f64, least: f64) -> GasError {
    GasError::OutsideDomain {
        variable,
        value,
        supported: [least, f64::MAX],
    }
}

fn enough(variable: &'static str, value: f64, least: f64) -> Result<(), GasError> {
    // A temperature that is no number is not enough.
    if value >= least {
        Ok(())
    } else {
        Err(refused(variable, value, least))
    }
}

/// `warmed_k`: how warm the steam comes and how hot the hottest of it leaves. The coil lies where the gas is just hot enough for that. `crude` comes to its first
/// tubes at `crude_k`.
pub fn in_the_crude_heater(
    gas: &GasData,
    fired: &Fired,
    heat_w: f64,
    warmed_k: [f64; 2],
    crude: Carrier,
    crude_k: f64,
) -> Result<Before, GasError> {
    // What the gas holds above the air that comes, W. The moles of a fire are those of its whole hour.
    let holds = |kelvin: f64| -> Result<f64, GasError> {
        match fired.flue.loss(gas, kelvin, AIR_K) {
            Ok(joule) => Ok(joule / HOUR_S),
            Err(FlueError::Gas(error)) => Err(error),
            Err(error) => Err(GasError::Refused(error.to_string())),
        }
    };
    let [cold, hot] = warmed_k;
    let before_k = hot + APPROACH_K;
    let left_w = holds(before_k)? - heat_w;
    let least_k = (cold + APPROACH_K).max(crude_k + APPROACH_K);
    if left_w < holds(least_k)? {
        let name = "flue gas behind the coil for steam in the crude heater, W";
        return Err(refused(name, left_w, holds(least_k)?));
    }
    // In kilowatts, so that the search ends as finely as one for a temperature.
    let behind_k = root([least_k, before_k], |kelvin| {
        Ok((holds(kelvin)? - left_w) / 1e3)
    })?;
    let gas_k = crude_k + APPROACH_K;
    let crude_w = left_w - holds(gas_k)?;
    let warmer_k = crude.kelvin(crude.joule_h(crude_k) + crude_w * HOUR_S);
    enough(
        "flue gas before the crude's last tubes, K",
        behind_k,
        warmer_k + APPROACH_K,
    )?;
    Ok(Before {
        coil: Coil {
            heat_w,
            gas_k: [before_k, behind_k],
            warmed_k,
        },
        crude_w,
        gas_k,
        crude_k: [crude_k, warmer_k],
    })
}

/// The gas that leaves the furnace's tubes with `brings_w` above its chimney warms the furnace's feed first. `holds`: what it has above the chimney at a
/// temperature, W. `ends_k`: where the search for its temperature ends.
pub fn in_the_furnace(
    holds: impl Fn(f64) -> Result<f64, GasError>,
    brings_w: f64,
    heat_w: f64,
    warmed_k: [f64; 2],
    ends_k: [f64; 2],
) -> Result<Coil, GasError> {
    let at = |watt: f64| root(ends_k, |kelvin| Ok((holds(kelvin)? - watt) / 1e3));
    let gas_k = [at(brings_w)?, at(brings_w - heat_w)?];
    let [cold, hot] = warmed_k;
    enough(
        "flue gas before the furnace's coil, K",
        gas_k[0],
        hot + APPROACH_K,
    )?;
    enough(
        "flue gas behind the furnace's coil, K",
        gas_k[1],
        cold + APPROACH_K,
    )?;
    Ok(Coil {
        heat_w,
        gas_k,
        warmed_k,
    })
}
