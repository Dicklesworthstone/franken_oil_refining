//! Methane released when a coke drum is opened: 40 CFR 98.253(i), equations Y-18a to Y-18f.
//!
//! The equations and their defaults are printed in 81 FR 89261-89262 (9 December 2016, in force since 1 January 2019). 89 FR
//! 31930 (25 April 2024) amended Y-18b for beds that the water does not cover. The quenched bed holds more heat than water at
//! 212 °F can. That heat boils water off, and the steam carries methane out of the coke.
//!
//! Until 2019 the rule was a single equation Y-18: the gas in the drum's void space times its methane fraction. FORL computed
//! that one under the new numbers until 22 December 2026.
use super::CokerError;

/// Bulk density of the coke bed, t/ft³ (Y-18a).
pub const COKE_BED_T_PER_FT3: f64 = 0.0191; // numbers: published (81 FR 89261)
/// Methane carried out by the steam, kg/t, where the unit has no measurement of its own (Y-18f).
pub const METHANE_KG_PER_T_STEAM: f64 = 7.9; // numbers: published (81 FR 89261)

const COKE_PARTICLE_T_PER_FT3: f64 = 0.0382; // numbers: published (81 FR 89261)
const WATER_T_PER_FT3: f64 = 0.0270; // numbers: published (81 FR 89261)
const WATER_BTU_PER_T_F: f64 = 2205.0; // numbers: published (81 FR 89261)
const COKE_BTU_PER_T_F: f64 = 584.0; // numbers: published (81 FR 89261)
const VAPORIZATION_BTU_PER_T: f64 = 2_116_000.0; // numbers: published (81 FR 89261)
const LOST_THROUGH_WALL: f64 = 0.10; // numbers: published (81 FR 89261)
const BOILING_F: f64 = 212.0; // numbers: published (81 FR 89261)
/// The rule reads a cooler overhead line as 216 °F and a cooler bed as 212 °F.
const OVERHEAD_FLOOR_F: f64 = 216.0; // numbers: published (81 FR 89261)
/// Y-18d: T(°F) = a·P² + b·P + c, with P in psig. It stops rising at 40.1 psig.
const FROM_PRESSURE: [f64; 3] = [-0.039, 3.13, 220.0]; // numbers: published (81 FR 89261)

/// What the operator knows of the drum's temperature just before it is vented to the atmosphere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OpeningReading {
    /// Overhead line and bottom of the bed, °F (Y-18c).
    TemperaturesF { overhead: f64, bottom: f64 },
    /// Pressure of the drum, psig (Y-18d).
    OverheadPsig(f64),
}

/// One drum at the end of its cooling cycle. Lengths are in feet, as in the rule.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrumOpening {
    pub diameter_ft: f64,
    pub height_ft: f64,
    /// From the top of the drum down to the coke.
    pub outage_ft: f64,
    /// From the bottom of the drum up to the water.
    pub water_height_ft: f64,
    pub reading: OpeningReading,
}

/// Masses in tonnes for one drum opening.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecokingRelease {
    pub coke_t: f64,
    pub water_t: f64,
    pub opening_f: f64,
    pub steam_t: f64,
    pub methane_t: f64,
}

impl DrumOpening {
    /// The release of one opening, with the rule's default methane factor or the unit's own (kg per tonne of steam).
    pub fn release(&self, methane_kg_per_t_steam: f64) -> Result<DecokingRelease, CokerError> {
        let bed_ft = self.height_ft - self.outage_ft;
        let sound = [self.diameter_ft, self.height_ft, bed_ft]
            .iter()
            .all(|x| x.is_finite() && *x > 0.0)
            && self.outage_ft >= 0.0
            && (0.0..=self.height_ft).contains(&self.water_height_ft)
            && methane_kg_per_t_steam.is_finite()
            && methane_kg_per_t_steam >= 0.0;
        if !sound {
            return Err(CokerError::InvalidCard {
                detail: "a coke drum needs a bed inside it, water no higher than its top and a methane factor",
            });
        }
        let opening_f = self.reading.fahrenheit()?;
        // numbers: exact
        let area_ft2 = std::f64::consts::PI * self.diameter_ft * self.diameter_ft / 4.0;
        let coke_t = COKE_BED_T_PER_FT3 * bed_ft * area_ft2;
        let covered = (self.water_height_ft / bed_ft).min(1.0);
        let water_t = WATER_T_PER_FT3
            * (self.water_height_ft * area_ft2 - covered * coke_t / COKE_PARTICLE_T_PER_FT3);
        let steam_t = (1.0 - LOST_THROUGH_WALL)
            * (water_t * WATER_BTU_PER_T_F + coke_t * COKE_BTU_PER_T_F)
            * (opening_f - BOILING_F)
            / VAPORIZATION_BTU_PER_T;
        Ok(DecokingRelease {
            coke_t,
            water_t,
            opening_f,
            steam_t,
            methane_t: steam_t * methane_kg_per_t_steam * 0.001,
        })
    }
}

impl OpeningReading {
    fn fahrenheit(self) -> Result<f64, CokerError> {
        match self {
            Self::TemperaturesF { overhead, bottom } => {
                if !overhead.is_finite() || !bottom.is_finite() {
                    return Err(CokerError::InvalidCard {
                        detail: "the drum's temperatures must be finite",
                    });
                }
                Ok((overhead.max(OVERHEAD_FLOOR_F) + bottom.max(BOILING_F)) / 2.0)
            }
            Self::OverheadPsig(psig) => {
                let [a, b, c] = FROM_PRESSURE;
                let turns_at = -b / (2.0 * a);
                if !(0.0..=turns_at).contains(&psig) {
                    return Err(CokerError::OutsideEnvelopeOrIow {
                        detail: format!(
                            "drum pressure {psig} psig is outside 0 to {turns_at:.1} psig, where Eq. Y-18d rises"
                        ),
                    });
                }
                Ok((a * psig + b) * psig + c)
            }
        }
    }
}
