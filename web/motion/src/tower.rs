//! CT-401, the cooling tower: warm water falls through the fill while a fan draws the outside air up past it.
//!
//! Merkel's method gives how far the water cools. The air takes up the heat that the water loses and leaves saturated,
//! which is why a tower stands under a white cloud on a cool, damp morning and under none on a dry afternoon. Moist air
//! is `fs-thermochem`'s. The fill does what the industry's nominal rating asks, and the water comes back from the plant as
//! much warmer as a refinery warms it.

use fs_math::det;
use fs_thermochem::psychrometrics::{Spec, state};

use crate::given;
use crate::weather::{AIR_MODE, Weather, ZERO_C};

const WATER_CP: f64 = 4186.0;

/// Enthalpy of saturated air [J for each kg of dry air].
fn full(kelvin: f64, pascal: f64) -> f64 {
    state(AIR_MODE, pascal, kelvin, 1.0, Spec::TPhi)
        .map_or(f64::MAX, |air| air.enthalpy_j_per_kg_dry_air)
}
/// Merkel's integral over the fill, for water that cools from `hot` to `cold` in air that comes in at a given enthalpy.
/// Infinite where the air would be fuller than the water could make it.
fn merkel(hot: f64, cold: f64, air: f64, ratio: f64, pascal: f64) -> f64 {
    const N: usize = 24;
    let step = (hot - cold) / N as f64;
    let mut sum = 0.0;
    for i in 0..N {
        let t = cold + step * (i as f64 + 0.5);
        let drive = full(t, pascal) - (air + ratio * WATER_CP * (t - cold));
        if drive <= 0.0 {
            return f64::INFINITY;
        }
        sum += WATER_CP * step / drive;
    }
    sum
}

#[derive(Clone, Copy, Debug)]
pub struct Running {
    /// Water in and out [K], and the fan's speed as a share of full.
    pub hot: f64,
    pub cold: f64,
    pub fan: f64,
    /// The air that leaves: temperature [K], water [kg for each kg of dry air], and speed in the mouth [m/s].
    pub kelvin: f64,
    pub water: f64,
    pub speed: f64,
    /// Water lost to the air [kg/s] and heat carried off [W].
    pub evaporated: f64,
    pub heat: f64,
}

pub struct Tower {
    /// Merkel number and water flow [kg/s] at the nominal rating.
    rating: f64,
    pub flow: f64,
}
impl Tower {
    pub fn new() -> Self {
        let [hot, cold, wet] = [given::TOWER_HOT, given::TOWER_COLD, given::TOWER_WET]
            .map(|g| (g.value - 32.0) / 1.8 + ZERO_C);
        let pascal = given::ATM.value;
        let ratio = given::TOWER_RATIO.value;
        let into = full(wet, pascal);
        let rating = merkel(hot, cold, into, ratio, pascal);
        // At the rating the fan passes its full volume of the saturated air that comes out of the fill.
        let out = leaving(into + ratio * WATER_CP * (hot - cold), pascal);
        Self {
            rating,
            flow: ratio * given::TOWER_SPEED.value * mouth() / out.2,
        }
    }
    /// The tower at a share of its rated heat, in this weather. Its fan slows down once the water is cold enough.
    pub fn run(&self, load: f64, weather: &Weather) -> Running {
        let mut low = 0.25;
        let mut high = 1.0;
        let wanted = given::TOWER_HOLD.value + ZERO_C;
        let full_speed = self.at(1.0, load, weather);
        if full_speed.cold >= wanted {
            return full_speed;
        }
        for _ in 0..24 {
            let mid = 0.5 * (low + high);
            if self.at(mid, load, weather).cold < wanted {
                high = mid
            } else {
                low = mid
            }
        }
        self.at(high, load, weather)
    }
    fn at(&self, fan: f64, load: f64, weather: &Weather) -> Running {
        let (pascal, air) = (weather.pascal, weather.air());
        let range = load.clamp(0.05, 1.2) * given::TOWER_RANGE.value / 1.8;
        let volume = fan * given::TOWER_SPEED.value * mouth();
        let into = air.enthalpy_j_per_kg_dry_air;
        let mut out = leaving(into + given::TOWER_RATIO.value * WATER_CP * range, pascal);
        let mut dry = volume / out.2;
        for _ in 0..12 {
            out = leaving(into + self.flow / dry * WATER_CP * range, pascal);
            dry = volume / out.2;
        }
        let ratio = self.flow / dry;
        let able =
            self.rating * det::pow(ratio / given::TOWER_RATIO.value, given::TOWER_SLOPE.value);
        // The water settles where the fill can just do what the heat asks of it.
        let (mut low, mut high) = (weather.wet_bulb(), weather.wet_bulb() + 70.0);
        for _ in 0..40 {
            let mid = 0.5 * (low + high);
            if merkel(mid + range, mid, into, ratio, pascal) > able {
                low = mid
            } else {
                high = mid
            }
        }
        Running {
            hot: high + range,
            cold: high,
            fan,
            kelvin: out.0,
            water: out.1,
            speed: volume / mouth(),
            evaporated: dry * (out.1 - air.humidity_ratio),
            heat: self.flow * WATER_CP * range,
        }
    }
}
/// Area of the fan's mouth [m2].
#[must_use]
pub fn mouth() -> f64 {
    0.25 * core::f64::consts::PI * given::TOWER_FAN.value * given::TOWER_FAN.value
}
/// Saturated air of an enthalpy: temperature [K], water [kg/kg] and volume [m3], for each kg of dry air.
fn leaving(enthalpy: f64, pascal: f64) -> (f64, f64, f64) {
    let (mut low, mut high) = (250.0, 340.0);
    for _ in 0..44 {
        let mid = 0.5 * (low + high);
        if full(mid, pascal) < enthalpy {
            low = mid
        } else {
            high = mid
        }
    }
    state(AIR_MODE, pascal, high, 1.0, Spec::TPhi).map_or((high, 0.0, 1.0), |air| {
        (
            high,
            air.humidity_ratio,
            air.specific_volume_m3_per_kg_dry_air,
        )
    })
}

/// Example 1 of the chapter that the rating is from (`ASHRAE`): 75 °F wet bulb, water from 100 to 85 °F, and 1.2 of water
/// to air. The size of the tower that this takes, in transfer units: worked out here, and in the handbook's own table.
#[must_use]
pub fn example() -> (f64, f64) {
    let f = |t: f64| (t - 32.0) / 1.8 + ZERO_C;
    (
        merkel(
            f(100.0),
            f(85.0),
            full(f(75.0), given::ATM.value),
            1.2,
            given::ATM.value,
        ),
        1.2346,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::fog;

    #[test]
    fn at_the_nominal_rating_it_does_what_the_rating_says() {
        let tower = Tower::new();
        let wet = (given::TOWER_WET.value - 32.0) / 1.8;
        // The rating's ten degrees are a third of the thirty that a refinery asks for.
        let share = (given::TOWER_HOT.value - given::TOWER_COLD.value) / given::TOWER_RANGE.value;
        let now = tower.at(
            1.0,
            share,
            &Weather::new(wet, wet, given::ATM.value / 100.0, 2.0),
        );
        println!(
            "nominal: Merkel {:.3}, water {:.0} kg/s, heat {:.2} MW, {now:?}",
            tower.rating,
            tower.flow,
            now.heat / 1.0e6
        );
        assert!((now.cold - ZERO_C - (given::TOWER_COLD.value - 32.0) / 1.8).abs() < 0.05);
        // Heat out of the water is heat into the air.
        let dry = given::TOWER_SPEED.value * mouth()
            / leaving(full(now.kelvin, given::ATM.value), given::ATM.value).2;
        let gained =
            dry * (full(now.kelvin, given::ATM.value) - full(wet + ZERO_C, given::ATM.value));
        assert!((gained / now.heat - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn the_handbooks_worked_example_comes_out() {
        let (ntu, theirs) = example();
        println!("example 1: {ntu:.4}, handbook {theirs}");
        assert!((ntu / theirs - 1.0).abs() < 0.02, "{ntu}");
    }

    #[test]
    fn it_steams_at_dawn_and_not_on_a_dry_hot_afternoon() {
        let tower = Tower::new();
        let dawn = Weather::dawn();
        let now = tower.run(0.8, &dawn);
        println!(
            "dawn: {now:?}, fog {:.2} g/kg",
            1000.0 * fog(&dawn, now.kelvin, now.water)
        );
        assert!(fog(&dawn, now.kelvin, now.water) > 3.0e-4);
        assert!(now.cold - ZERO_C > given::TOWER_HOLD.value - 0.1);
        let afternoon = Weather::new(36.0, 14.0, 1012.0, 3.0);
        let then = tower.run(0.8, &afternoon);
        println!(
            "afternoon: {then:?}, fog {:.2} g/kg",
            1000.0 * fog(&afternoon, then.kelvin, then.water)
        );
        assert_eq!(fog(&afternoon, then.kelvin, then.water), 0.0);
    }
}
