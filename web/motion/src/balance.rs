//! One plant, one balance: how much of everything flows at a load, in the weather of an hour.
//!
//! The sulfur unit is the published one of Ibrahim and others (2023), scaled to what the median US refinery can recover.
//! The blower breathes what the furnace burns, the furnace is as hot as its chemistry makes it, and the boiler and the
//! cooling tower take the heat away. Each machine of the page reads its duty here.

use crate::claus::{self, Furnace, Gases, elemental};
use crate::flame;
use crate::given;
use crate::tower::{Running, Tower};
use crate::weather::{Weather, ZERO_C};

const GAS: f64 = 8.314_462_618;
/// Gas leaves the waste-heat boiler at this temperature [K].
const BOILER_OUT: f64 = given::BOILER_OUT_C.value + ZERO_C;

/// The size of this plant against the published one: 1 would be as large.
#[must_use]
pub fn scale() -> f64 {
    let made = given::PLANT_SULFUR.value * given::SHORT_TON.value / 24.0;
    made / given::SULFUR_OUT.value
}

#[derive(Clone, Debug)]
pub struct Balance {
    pub load: f64,
    pub furnace: Furnace,
    /// Air that the blower draws in [m3/s], and the furnace's gas at its outlet [m3/s].
    pub breath: f64,
    pub gas: f64,
    /// Seconds that the gas spends in the furnace.
    pub stay: f64,
    /// Sulfur recovered [t/day] and heat that the boiler takes out of the furnace's gas [W].
    pub sulfur: f64,
    pub boiler: f64,
    /// Stack gas [m3/s].
    pub flue: f64,
    pub tower: Running,
}

/// Figures sent to the page, in the order of `facts`.
pub const FACTS: usize = 24;

impl Balance {
    pub fn new(gases: &Gases, tower: &Tower, load: f64, weather: &Weather) -> Result<Self, String> {
        // Below a third of its load the blower's vanes can shut no further.
        let load = load.clamp(0.33, 1.0);
        let whole = load * scale();
        let furnace = claus::furnace(gases, whole, weather)?;
        let moles: f64 = furnace.out.values().sum();
        let gas = moles * GAS * furnace.kelvin / claus::PRESSURE;
        let boiler = gases.enthalpy(&furnace.out, furnace.kelvin)?
            - gases.enthalpy(&furnace.out, BOILER_OUT)?;
        let kelvin = given::FLUE_C.value + ZERO_C;
        Ok(Self {
            load,
            breath: furnace.air * GAS * weather.kelvin / weather.pascal,
            gas,
            stay: flame::volume() / gas,
            sulfur: furnace.sulfur * 32.065e-3 * given::RECOVERY.value * 86.4,
            boiler,
            // The stack gas is nitrogen and steam, 27.0 g/mol.
            flue: given::FLUE_GAS.value * whole / 3600.0 / 0.027 * GAS * kelvin / weather.pascal,
            tower: tower.run(load, weather),
            furnace,
        })
    }
    #[must_use]
    pub fn facts(&self) -> [f64; FACTS] {
        let f = &self.furnace;
        let moles: f64 = f.out.values().sum();
        let share = |name: &str| f.out.get(name).copied().unwrap_or(0.0) / moles;
        let t = &self.tower;
        [
            self.load,
            f.kelvin - ZERO_C,
            f.conversion,
            self.breath * 3600.0,
            f.air_kg * 3600.0,
            f.acid_kg * 3600.0,
            self.gas,
            self.stay,
            self.sulfur,
            self.boiler,
            self.flue,
            t.hot - ZERO_C,
            t.cold - ZERO_C,
            t.kelvin - ZERO_C,
            t.speed,
            t.fan,
            t.evaporated,
            t.heat,
            share("H2S"),
            share("SO2"),
            elemental(&f.out) / 2.0 / moles,
            share("H2"),
            share("H2O"),
            share("N2"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plant_makes_what_the_median_refinery_can() {
        let (gases, tower) = (Gases::new().expect("tables"), Tower::new());
        let b = Balance::new(&gases, &tower, 1.0, &Weather::dawn()).expect("a balance");
        let short = b.sulfur * 1000.0 / given::SHORT_TON.value;
        println!(
            "scale {:.3}: {:.1} short tons a day, air {:.0} m3/h, furnace gas {:.1} m3/s for {:.2} s, boiler {:.1} MW, stack {:.1} m3/s",
            scale(),
            short,
            b.breath * 3600.0,
            b.gas,
            b.stay,
            b.boiler / 1.0e6,
            b.flue
        );
        assert!(
            (short / given::PLANT_SULFUR.value - 1.0).abs() < 0.005,
            "{short}"
        );
        assert!(
            b.stay >= given::RESIDENCE.value,
            "the gas stays {} s",
            b.stay
        );
        assert!(b.furnace.kelvin - ZERO_C > given::AMMONIA_C.value);
        println!(
            "facts {:?}",
            b.facts().map(|v| (v * 1000.0).round() / 1000.0)
        );
    }
}
