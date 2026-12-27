//! A closed vessel in which water boils, such as a steam boiler's drum with its pipes: how its pressure moves when fire, feed water and steam change.
//!
//! Water, steam and the steel around them share one temperature, in a volume that never changes. Two balances say what the vessel holds,
//! and at every instant one pressure fits both. The heat stored in the water and the steel is why a boiler answers slowly.
//!
//! The vessel knows nothing of where in it the steam is, so it cannot say how high the water stands.

use crate::gas::GasError;
use crate::moist_air::within;
use crate::water::Saturation;

/// How exactly the stored heat has to be met, as a share of all that is stored, and how many tries that may take.
const TOLERANCE: f64 = 1e-13;
const TRIES: usize = 60;
/// A temperature step of the search, in kelvin: no wider than this, and as wide for the slope.
const WIDEST_K: f64 = 20.0;
const SLOPE_K: f64 = 0.01;
/// By this share the pressure may change within half a step. More, and the step is too long to be believed.
pub const HALF_STEP: f64 = 0.05;
/// Zero of the steel's heat, as of the water's.
const ZERO_K: f64 = 273.16;
const ANY: [f64; 2] = [-f64::MAX, f64::MAX];
const NOT_NEGATIVE: [f64; 2] = [0.0, f64::MAX];

/// What boils together: a volume, and the steel that is as hot as the water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vessel {
    volume_m3: f64,
    steel_j_k: f64,
}

/// Water and steam in the vessel, and all heat in them and in the steel. Zero is the liquid at the triple point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub kg: f64,
    pub joules: f64,
}

/// The one state that fits what is held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boiling {
    pub water: Saturation,
    pub water_m3: f64,
}

/// What comes and goes at one instant. Dry steam leaves.
///
/// A steam flow that does not depend on the pressure runs away over many minutes: nothing in the vessel brings the pressure back.
/// Behind a valve that stands still, steam goes with the pressure, and that does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flows {
    pub heat_w: f64,
    pub feed_kg_s: f64,
    pub feed_j_kg: f64,
    pub steam_kg_s: f64,
}

/// The vessel after a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moved {
    pub middle: Boiling,
    pub end: Boiling,
    pub held: Held,
}

impl Vessel {
    pub fn new(volume_m3: f64, steel_j_k: f64) -> Result<Self, GasError> {
        Ok(Self {
            volume_m3: within("volume_m3", volume_m3, [f64::MIN_POSITIVE, f64::MAX])?,
            steel_j_k: within("steel_j_k", steel_j_k, NOT_NEGATIVE)?,
        })
    }

    /// Boiling at a pressure, with so much liquid water.
    pub fn filled(&self, pascal: f64, water_kg: f64) -> Result<(Held, Boiling), GasError> {
        let water = Saturation::at_pressure(pascal)?;
        let water_m3 = self.beside_steam(water_kg / water.liquid_kg_m3)?;
        let kg = water_kg + water.vapor_kg_m3 * (self.volume_m3 - water_m3);
        let joules = self.joules(&water, kg).0;
        Ok((Held { kg, joules }, Boiling { water, water_m3 }))
    }

    /// The state in which the vessel holds so much, searched from a temperature nearby.
    pub fn stands(&self, held: Held, near_k: f64) -> Result<Boiling, GasError> {
        let kg = within("kg", held.kg, NOT_NEGATIVE)?;
        let asked = within("joules", held.joules, ANY)?;
        let at = |kelvin: f64| Saturation::at_temperature(kelvin).map(|w| (w, self.joules(&w, kg)));
        let (mut water, (mut joules, mut water_m3)) = at(near_k)?;
        let slope = (at(near_k + SLOPE_K)?.1.0 - joules) / SLOPE_K;
        let limit = TOLERANCE * (asked.abs() + self.steel_j_k * near_k);
        for _ in 0..TRIES {
            if (joules - asked).abs() <= limit {
                return Ok(Boiling {
                    water,
                    water_m3: self.beside_steam(water_m3)?,
                });
            }
            let step = ((asked - joules) / slope).clamp(-WIDEST_K, WIDEST_K);
            (water, (joules, water_m3)) = at(water.temperature_k + step)?;
        }
        Err(GasError::NoConvergence { iterations: TRIES })
    }

    /// One step in time: from its start to its middle, and then the whole of it with what flows in the middle.
    pub fn after(
        &self,
        held: Held,
        now: &Boiling,
        seconds: f64,
        flows: impl Fn(&Boiling) -> Flows,
    ) -> Result<Moved, GasError> {
        within("seconds", seconds, NOT_NEGATIVE)?;
        let half = self.moved(held, now, seconds / 2.0, &flows(now))?;
        let middle = self.believed(half, now)?;
        let held = self.moved(held, &middle, seconds, &flows(&middle))?;
        let end = self.believed(held, &middle)?;
        Ok(Moved { middle, end, held })
    }

    /// Joules held at a boiling temperature, and the cubic meters of water that so many kilograms leave.
    fn joules(&self, water: &Saturation, kg: f64) -> (f64, f64) {
        let w = water;
        let water_m3 = (kg - w.vapor_kg_m3 * self.volume_m3) / (w.liquid_kg_m3 - w.vapor_kg_m3);
        let liquid = w.liquid_kg_m3 * water_m3 * w.liquid_j_kg;
        let vapor = w.vapor_kg_m3 * (self.volume_m3 - water_m3) * w.vapor_j_kg;
        let steel = self.steel_j_k * (w.temperature_k - ZERO_K);
        (
            liquid + vapor - w.pressure_pa * self.volume_m3 + steel,
            water_m3,
        )
    }

    fn beside_steam(&self, water_m3: f64) -> Result<f64, GasError> {
        within("water_m3", water_m3, [0.0, self.volume_m3])
    }

    fn moved(
        &self,
        held: Held,
        at: &Boiling,
        seconds: f64,
        flows: &Flows,
    ) -> Result<Held, GasError> {
        let heat_w = within("heat_w", flows.heat_w, ANY)?;
        let feed = within("feed_kg_s", flows.feed_kg_s, NOT_NEGATIVE)?;
        let feed_j_kg = within("feed_j_kg", flows.feed_j_kg, ANY)?;
        let steam = within("steam_kg_s", flows.steam_kg_s, NOT_NEGATIVE)?;
        let watt = heat_w + feed * feed_j_kg - steam * at.water.vapor_j_kg;
        Ok(Held {
            kg: held.kg + seconds * (feed - steam),
            joules: held.joules + seconds * watt,
        })
    }

    fn believed(&self, held: Held, before: &Boiling) -> Result<Boiling, GasError> {
        let there = self.stands(held, before.water.temperature_k)?;
        let change = there.water.pressure_pa / before.water.pressure_pa - 1.0;
        within(
            "pressure_change_in_half_a_step",
            change,
            [-HALF_STEP, HALF_STEP],
        )?;
        Ok(there)
    }
}
