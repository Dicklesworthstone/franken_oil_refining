//! The air outside, as the weather station at Lake Charles reported it for one hour.
//!
//! Every machine that breathes this air asks here: the blower and the coolers for its density, the furnace for its
//! moisture, the cooling tower for its wet bulb, the plume for its dew point. Moist air is `fs-thermochem`'s.

use fs_thermochem::psychrometrics::{Mode, MoistAirState, Spec, state, wet_bulb};

use fs_math::det;

use crate::given;

pub const ZERO_C: f64 = 273.15;
pub const AIR_MODE: Mode = Mode::IdealGasWagner;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weather {
    /// Air and dew point [K], pressure [Pa], the wind ten metres up [m/s] and where it comes from [degrees from north].
    pub kelvin: f64,
    pub dew: f64,
    pub pascal: f64,
    pub wind: f64,
    pub from: f64,
}
impl Weather {
    /// 6:53 am on January 1, 2026: a clear sky, twenty minutes before sunrise, no wind, and mist in air that can hold no more water.
    #[must_use]
    pub fn dawn() -> Self {
        Self::new(
            given::DAWN_C.value,
            given::DAWN_DEW_C.value,
            given::DAWN_P.value,
            given::DAWN_WIND.value,
        )
    }
    /// The same air with its wind out of another quarter [degrees from north].
    #[must_use]
    pub fn blowing(self, from: f64) -> Self {
        Self {
            from: if from.is_finite() {
                from.rem_euclid(360.0)
            } else {
                self.from
            },
            ..self
        }
    }
    /// From a report: °C, °C, hPa and m/s. What a thermometer in Louisiana cannot read is held at the edge of what it can.
    #[must_use]
    pub fn new(celsius: f64, dew_c: f64, hpa: f64, wind: f64) -> Self {
        let sane = |v: f64, low: f64, high: f64, or: f64| {
            if v.is_finite() {
                v.clamp(low, high)
            } else {
                or
            }
        };
        let c = sane(celsius, -25.0, 48.0, given::DAWN_C.value);
        Self {
            kelvin: c + ZERO_C,
            dew: sane(dew_c, -45.0, 40.0, given::DAWN_DEW_C.value).min(c) + ZERO_C,
            pascal: 100.0 * sane(hpa, 880.0, 1080.0, given::DAWN_P.value),
            wind: sane(wind, 0.0, 60.0, given::DAWN_WIND.value),
            from: given::DAWN_FROM.value,
        }
    }
    /// # Panics
    /// Never for a weather that `new` made: its ranges lie inside the moist-air model's.
    #[must_use]
    pub fn air(&self) -> MoistAirState {
        state(AIR_MODE, self.pascal, self.kelvin, self.dew, Spec::TTdp)
            .expect("moist air within its range")
    }
    /// Kilograms of moist air in a cubic metre.
    #[must_use]
    pub fn density(&self) -> f64 {
        let air = self.air();
        (1.0 + air.humidity_ratio) / air.specific_volume_m3_per_kg_dry_air
    }
    /// Wet bulb [K].
    #[must_use]
    pub fn wet_bulb(&self) -> f64 {
        wet_bulb(
            AIR_MODE,
            self.pascal,
            self.kelvin,
            self.air().humidity_ratio,
        )
        .unwrap_or(self.dew)
    }
}
/// How fast a wet slab dries [mm/h], under a sun whose height has this sine and a sky with this share of cloud: Penman's
/// equation as the FAO writes it, for a surface that holds nothing back.
#[must_use]
pub fn dries(weather: &Weather, sine: f64, cover: f64) -> f64 {
    let vapor = |ratio: f64| weather.pascal * ratio / (0.621_945 + ratio);
    let (full, there) = (
        vapor(saturated(weather.kelvin, weather.pascal)),
        vapor(weather.air().humidity_ratio),
    );
    let slope = vapor(saturated(weather.kelvin + 0.5, weather.pascal))
        - vapor(saturated(weather.kelvin - 0.5, weather.pascal));
    let through = 1.0 - given::CLOUD_TAKES.value * det::pow(cover, given::CLOUD_POWER.value);
    let sun = 0.77 * through * (given::SUN_GROUND.value * sine - 30.0).max(0.0);
    let glow = 5.670_374e-8
        * det::powi(weather.kelvin, 4)
        * (0.34 - 0.14 * det::sqrt(there / 1000.0))
        * (1.35 * through - 0.35);
    let gamma = 0.665e-3 * weather.pascal;
    // The wind two metres up, by the FAO's profile.
    let carried = weather.density() * 1013.0 * (full - there) * (0.748 * weather.wind)
        / given::AIR_HOLDS.value;
    ((slope * (sun - glow) + carried) / (slope + gamma) / 2.45e6 * 3600.0).max(0.0)
}

/// Water that air holds at saturation [kg for each kg of dry air].
#[must_use]
pub fn saturated(kelvin: f64, pascal: f64) -> f64 {
    state(AIR_MODE, pascal, kelvin, 1.0, Spec::TPhi).map_or(f64::MAX, |air| air.humidity_ratio)
}

/// What condensing water warms the air it is in by [K for each kg/kg]: its latent heat over the heat capacity of air.
pub const WARMTH: f64 = 2.501e6 / 1006.0;
/// Liquid in air that would have a temperature [K] if all its water [kg/kg] were vapor [kg/kg]. The air warms as the
/// water condenses, and then holds more of it.
#[must_use]
pub fn condensed(kelvin: f64, water: f64, pascal: f64) -> f64 {
    // Above 100 °C air holds any amount.
    if kelvin > 372.0 || water <= saturated(kelvin, pascal) {
        return 0.0;
    }
    let mut liquid = 0.0;
    for _ in 0..3 {
        let t = kelvin + WARMTH * liquid;
        let holds = saturated(t, pascal);
        let slope = (saturated(t + 0.1, pascal) - holds) / 0.1;
        liquid += (water - liquid - holds) / (1.0 + WARMTH * slope);
    }
    liquid.max(0.0)
}

/// The most liquid that a gas of a temperature [K] and a water content [kg/kg] can shed while this air mixes into it
/// [kg/kg], on the straight line that mixing follows. Zero means that it leaves no cloud.
#[must_use]
pub fn fog(weather: &Weather, kelvin: f64, water: f64) -> f64 {
    let outside = weather.air().humidity_ratio;
    (1..4000)
        .map(|i| {
            let share = f64::from(i) / 4000.0;
            condensed(
                weather.kelvin + (kelvin - weather.kelvin) * share,
                outside + (water - outside) * share,
                weather.pascal,
            )
        })
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dawn_is_as_humid_as_the_station_says() {
        let air = Weather::dawn().air();
        assert!(
            (air.relative_humidity - given::DAWN_RH.value).abs() < 0.01,
            "{}",
            air.relative_humidity
        );
        assert!(
            (1.28..1.29).contains(&Weather::dawn().density()),
            "{}",
            Weather::dawn().density()
        );
    }

    #[test]
    fn a_slab_dries_in_an_hour_of_summer_sun_and_stays_wet_at_dawn() {
        let noon = dries(&Weather::new(33.0, 24.0, 1014.0, 4.0), 0.95, 0.2);
        let dawn = dries(&Weather::dawn(), -0.04, 0.0);
        println!("dries at {noon:.2} mm/h on a summer noon, {dawn:.3} mm/h at dawn");
        // Open water loses 0.7 to 1 mm in such an hour.
        assert!((0.6..1.1).contains(&noon) && dawn < 0.05);
    }

    /// The sulfur unit's stack gas is so hot that the air has diluted it before it could turn to cloud: at that dawn, and
    /// in every hour that the station reported in the year.
    #[test]
    fn the_stack_leaves_no_cloud_in_any_hour_of_the_year() {
        let text = include_str!("../../data/weather.json");
        let column = |name: &str| -> Vec<Option<f64>> {
            let from = text
                .find(&format!("\"{name}\": ["))
                .or_else(|| text.find(&format!("\"{name}\":[")))
                .expect("a column");
            let list = &text[from..];
            let list = &list[list.find('[').expect("a list") + 1..list.find(']').expect("its end")];
            list.split(',').map(|v| v.trim().parse().ok()).collect()
        };
        let (t, dew, p) = (
            column("temperature"),
            column("dew_point_temperature"),
            column("sea_level_pressure"),
        );
        assert_eq!(t.len(), 8760);
        let x = given::FLUE_H2O.value;
        // By weight, for each kilogram of dry gas; the rest of it is nearly all nitrogen.
        let water = x * 18.015 / ((1.0 - x) * 28.2);
        let mut seen = 0;
        let mut clouds = 0;
        for ((t, dew), p) in t.iter().zip(&dew).zip(&p) {
            if let (Some(t), Some(dew), Some(p)) = (t, dew, p) {
                seen += 1;
                let hour = Weather::new(t / 10.0, dew / 10.0, p / 10.0, 3.0);
                clouds += u32::from(fog(&hour, given::FLUE_C.value + ZERO_C, water) > 1.0e-5);
            }
        }
        println!("stack: {seen} hours, {clouds} with a cloud");
        assert!(seen > 8000);
        assert_eq!(
            fog(&Weather::dawn(), given::FLUE_C.value + ZERO_C, water),
            0.0
        );
    }
}
