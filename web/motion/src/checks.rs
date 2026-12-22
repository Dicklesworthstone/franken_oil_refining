//! The twin beside the real thing: what comes out of its models, and what a plant, an observatory or a handbook says.
//!
//! The page and `web/TWIN.md` both take their table from here, so neither can fall behind the code.

use crate::claus::{self, Gases};
use crate::given::{self, Source};
use crate::sky;
use crate::tower;
use crate::weather::{Weather, ZERO_C};

/// One thing that can be held against something outside this code.
#[derive(Clone, Copy, Debug)]
pub struct Check {
    pub what: &'static str,
    pub unit: &'static str,
    /// Digits after the point that are shown.
    pub digits: usize,
    pub ours: f64,
    pub theirs: f64,
    pub source: Source,
    /// Who found the other number, and how.
    pub how: &'static str,
    /// How far apart the two may be, as a share of the other one.
    pub within: f64,
    /// What a share is taken of: 0, or absolute zero for a temperature in Celsius.
    pub zero: f64,
}
impl Check {
    /// How far ours is from theirs, as a share of theirs.
    #[must_use]
    pub fn off(&self) -> f64 {
        (self.ours - self.zero) / (self.theirs - self.zero) - 1.0
    }
}

/// Runs the models at the conditions that each source describes.
///
/// # Errors
/// When a gas has no balance at the published feeds.
pub fn checks() -> Result<Vec<Check>, String> {
    let gases = Gases::new()?;
    let furnace = claus::furnace(&gases, 1.0, &Weather::dawn())?;
    let (units, theirs) = tower::example();
    let made = furnace.sulfur * 32.065e-3 * 3600.0 * given::RECOVERY.value;
    let row = |what, unit, digits, ours, theirs, source, how, within| Check {
        what,
        unit,
        digits,
        ours,
        theirs,
        source,
        how,
        within,
        zero: 0.0,
    };
    let plant = "Reported by the running plant";
    let seen = "Computed by the Observatory from measurements";
    Ok(vec![
        row(
            "Sulfur in the published feeds, at the plant's own recovery",
            "kg/h",
            0,
            made,
            given::SULFUR_OUT.value,
            given::IBRAHIM,
            plant,
            0.01,
        ),
        row(
            "Sulfur that forms in the flame itself",
            "of the feed",
            3,
            furnace.conversion,
            given::FURNACE_CONVERSION.value,
            given::IBRAHIM,
            "Simulated by the paper's authors",
            0.03,
        ),
        Check {
            zero: -ZERO_C,
            ..row(
                "Gas leaving the furnace",
                "°C",
                0,
                furnace.kelvin - ZERO_C,
                given::FURNACE_OUT_C.value,
                given::IBRAHIM,
                plant,
                0.04,
            )
        },
        row(
            "Size of a tower that cools water from 100 to 85 °F",
            "transfer units",
            3,
            units,
            theirs,
            given::ASHRAE,
            "Worked example in the handbook",
            0.02,
        ),
        row(
            "Daylight with the sun 10° up",
            "lux",
            0,
            sky::usual(10.0),
            sky::observatory(10.0),
            given::OBSERVATORY,
            seen,
            0.25,
        ),
        row(
            "Daylight with the sun 40° up",
            "lux",
            0,
            sky::usual(40.0),
            sky::observatory(40.0),
            given::OBSERVATORY,
            seen,
            0.05,
        ),
        row(
            "Daylight with the sun 80° up",
            "lux",
            0,
            sky::usual(80.0),
            sky::observatory(80.0),
            given::OBSERVATORY,
            seen,
            0.08,
        ),
    ])
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_twin_stands_up_beside_the_real_thing() {
        for c in super::checks().expect("the published feeds burn") {
            println!(
                "{}: {:.*} against {:.*} {} ({:+.1} %)",
                c.what,
                c.digits,
                c.ours,
                c.digits,
                c.theirs,
                c.unit,
                100.0 * c.off()
            );
            assert!(c.off().abs() < c.within, "{c:?}");
        }
    }
}
