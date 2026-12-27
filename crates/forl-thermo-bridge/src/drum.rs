//! Where the water stands in the drum of a boiler: its level, which rises when more steam stands under it, although no water came (RC-33.88).
//!
//! A drum, the riser tubes in the fire and the downcomers outside it are one closed vessel (`boiling`), so its pressure moves as that one's does.
//! What is new is where the steam is. That law is K. J. Åström's and R. D. Bell's: Drum-Boiler Dynamics, report TFRT-7577, Lund 1998,
//! equations 14 to 22.
//! - **Riser tubes.** The fire makes steam evenly over their height, and it moves with the water, without slip. The water goes round because the tubes
//!   are lighter than the downcomers.
//! - **Drum.** The steam that comes out of the tubes goes out through the surface at once. Under the surface stands what would be there without any cold,
//!   `Pool::rest_m3`, less what the cold feed water condenses on its way to boiling. After a change it comes back to that in the time in which
//!   the boiler gives off as much steam as `Pool::rest_m3` holds.
//! - A falling pressure makes steam in both, from the heat of the water and of the steel, and a rising one condenses some.
//!
//! The two numbers of `Pool` are no sizes. They stand in equation 19, which the report calls empirical: the authors tried several and took one that fits
//! the records of their boiler. Where the two numbers come from it does not say. The program in its appendix has a third, a constant 600 kg of steam for
//! the way back. That belongs to one boiler's pressure, so equation 20 of the text stands here instead.

use crate::boiling::{Boiling, Flows, Held, Vessel};
use crate::gas::GasError;
use crate::moist_air::within;
use crate::water::Saturation;
use forl_qty::det;

/// Halvings of a search between nothing and everything.
const HALVINGS: usize = 50;
const SHARE: [f64; 2] = [0.0, 1.0];
const SOME: [f64; 2] = [f64::MIN_POSITIVE, f64::MAX];
const SOME_OR_NONE: [f64; 2] = [0.0, f64::MAX];

/// What a drawing says of a boiler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub drum_m3: f64,
    pub risers_m3: f64,
    pub downcomers_m3: f64,
    /// Of the water in the drum, when it stands in the middle.
    pub surface_m2: f64,
    /// The heat that warms the steel by one kelvin: the risers', the drum's, and all other steel that is as hot as the water.
    pub riser_steel_j_k: f64,
    pub drum_steel_j_k: f64,
    pub other_steel_j_k: f64,
    /// The square of the kilograms that go round in a second, for each kilogram that the risers are lighter than water would make them (kg/s²).
    pub round_kg_s2: f64,
}

/// How the steam under the drum's surface behaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pool {
    /// How much steam would stand there if the feed water came in boiling.
    pub rest_m3: f64,
    /// How much of the steam in a surge from the tubes stays there beside what the surge brings.
    pub surge: f64,
}

/// Where the steam is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inside {
    /// Of the risers' volume.
    pub tubes: f64,
    /// Under the drum's surface.
    pub steam_kg: f64,
}

/// A boiler at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub held: Held,
    pub now: Boiling,
    pub inside: Inside,
    /// Of the water with the steam in it, above the drum's middle.
    pub level_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drum {
    sizes: Sizes,
    pool: Pool,
    vessel: Vessel,
}

/// By how much the water and its steam change in a second.
struct Slopes {
    pascal: f64,
    kelvin: f64,
    liquid_kg_m3: f64,
    vapor_kg_m3: f64,
    liquid_j_kg: f64,
    vapor_j_kg: f64,
}

/// The mean share of steam in tubes that boil evenly from their foot, at whose head a kilogram holds `steam` kilograms of it.
fn mean_share(steam: f64, water: &Saturation) -> f64 {
    let (liquid, vapor) = (water.liquid_kg_m3, water.vapor_kg_m3);
    let y = steam * (liquid - vapor) / vapor;
    let hollow = if y < 1e-4 {
        y / 2.0 - y * y / 3.0
    } else {
        1.0 - det::ln(1.0 + y) / y
    };
    liquid / (liquid - vapor) * hollow
}

/// The other way round: how much steam a kilogram holds at the head of tubes with this mean share.
fn at_the_head(share: f64, water: &Saturation) -> Result<f64, GasError> {
    within(
        "steam_share_of_the_tubes",
        share,
        [0.0, mean_share(1.0, water)],
    )?;
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..HALVINGS {
        let middle = (low + high) / 2.0;
        if mean_share(middle, water) < share {
            low = middle;
        } else {
            high = middle;
        }
    }
    Ok((low + high) / 2.0)
}

impl Drum {
    pub fn new(sizes: Sizes, pool: Pool) -> Result<Self, GasError> {
        within("drum_m3", sizes.drum_m3, SOME)?;
        within("risers_m3", sizes.risers_m3, SOME)?;
        within("downcomers_m3", sizes.downcomers_m3, SOME)?;
        within("surface_m2", sizes.surface_m2, SOME)?;
        within("round_kg_s2", sizes.round_kg_s2, SOME)?;
        within("riser_steel_j_k", sizes.riser_steel_j_k, SOME_OR_NONE)?;
        within("drum_steel_j_k", sizes.drum_steel_j_k, SOME_OR_NONE)?;
        within("other_steel_j_k", sizes.other_steel_j_k, SOME_OR_NONE)?;
        within("rest_m3", pool.rest_m3, SOME)?;
        within("surge", pool.surge, SOME_OR_NONE)?;
        Ok(Self {
            sizes,
            pool,
            vessel: Vessel::new(
                sizes.drum_m3 + sizes.risers_m3 + sizes.downcomers_m3,
                sizes.riser_steel_j_k + sizes.drum_steel_j_k + sizes.other_steel_j_k,
            )?,
        })
    }

    pub fn sizes(&self) -> &Sizes {
        &self.sizes
    }

    /// At rest at a pressure, with the water in the middle of the drum and as much feed water as steam; and the fire that this takes, in watts.
    pub fn at_rest(
        &self,
        pascal: f64,
        feed_kg_s: f64,
        feed_j_kg: f64,
    ) -> Result<(Standing, f64), GasError> {
        let water = Saturation::at_pressure(pascal)?;
        let feed = within("feed_kg_s", feed_kg_s, SOME)?;
        let heat_w = feed * (water.vapor_j_kg - feed_j_kg);
        let steam = heat_w / water.latent_j_kg();
        let (mut low, mut high) = (0.0, mean_share(1.0, &water));
        for _ in 0..HALVINGS {
            let share = (low + high) / 2.0;
            if at_the_head(share, &water)? * self.round_kg_s(share, &water) < steam {
                low = share;
            } else {
                high = share;
            }
        }
        let tubes = (low + high) / 2.0;
        let condensed = feed * (water.liquid_j_kg - feed_j_kg) / water.latent_j_kg();
        let below = water.vapor_kg_m3 * self.pool.rest_m3 * (1.0 - condensed / feed);
        let steam_kg = within("steam_under_the_surface_kg", below, SOME_OR_NONE)?;
        let water_m3 = self.sizes.drum_m3 / 2.0 - steam_kg / water.vapor_kg_m3
            + self.sizes.downcomers_m3
            + (1.0 - tubes) * self.sizes.risers_m3;
        let (held, now) = self.vessel.filled(pascal, water_m3 * water.liquid_kg_m3)?;
        let inside = Inside { tubes, steam_kg };
        Ok((self.standing(held, now, inside)?, heat_w))
    }

    /// One step in time, by its middle: first half a step with what was there at the start, then the whole one with what stood there halfway.
    ///
    /// A step may be no longer than the pool needs to come back to its rest.
    pub fn after(
        &self,
        at: &Standing,
        seconds: f64,
        flows: impl Fn(&Boiling) -> Flows,
    ) -> Result<Standing, GasError> {
        within("seconds", seconds, SOME)?;
        let moved = self.vessel.after(at.held, &at.now, seconds, &flows)?;
        let (from, to) = (&at.now.water, &moved.end.water);
        let each_second = |of: fn(&Saturation) -> f64| (of(to) - of(from)) / seconds;
        let slopes = Slopes {
            pascal: each_second(|w| w.pressure_pa),
            kelvin: each_second(|w| w.temperature_k),
            liquid_kg_m3: each_second(|w| w.liquid_kg_m3),
            vapor_kg_m3: each_second(|w| w.vapor_kg_m3),
            liquid_j_kg: each_second(|w| w.liquid_j_kg),
            vapor_j_kg: each_second(|w| w.vapor_j_kg),
        };
        let flows = flows(&moved.middle);
        let rest_kg = moved.middle.water.vapor_kg_m3 * self.pool.rest_m3;
        within(
            "part_of_the_way_back_in_a_step",
            seconds * flows.steam_kg_s / rest_kg,
            SHARE,
        )?;
        let on = |part: f64, by: Inside| -> Result<Inside, GasError> {
            let tubes = at.inside.tubes + part * by.tubes;
            let steam_kg = at.inside.steam_kg + part * by.steam_kg;
            Ok(Inside {
                tubes: within("steam_share_of_the_tubes", tubes, SHARE)?,
                steam_kg: within("steam_under_the_surface_kg", steam_kg, SOME_OR_NONE)?,
            })
        };
        let first = self.each_second(at.inside, &moved.middle, &slopes, &flows)?;
        let halfway = on(seconds / 2.0, first)?;
        let whole = self.each_second(halfway, &moved.middle, &slopes, &flows)?;
        self.standing(moved.held, moved.end, on(seconds, whole)?)
    }

    /// By how much the steam in the tubes and in the pool grows in a second.
    fn each_second(
        &self,
        inside: Inside,
        at: &Boiling,
        moves: &Slopes,
        flows: &Flows,
    ) -> Result<Inside, GasError> {
        let (sizes, water, latent) = (&self.sizes, &at.water, at.water.latent_j_kg());

        // The tubes: what the fire gives and they do not store makes steam.
        let share = inside.tubes;
        let stored = sizes.risers_m3
            * ((1.0 - share) * water.liquid_kg_m3 * moves.liquid_j_kg
                + share * water.vapor_kg_m3 * moves.vapor_j_kg
                - moves.pascal)
            + sizes.riser_steel_j_k * moves.kelvin;
        let made = (flows.heat_w - stored) / latent;
        let goes = self.round_kg_s(share, water);
        let head = at_the_head(share, water)?;
        let lighter = share * moves.vapor_kg_m3 + (1.0 - share) * moves.liquid_kg_m3;
        let denser = water.liquid_kg_m3 - water.vapor_kg_m3;
        let grows = (made - head * goes + head * sizes.risers_m3 * lighter
            - share * sizes.risers_m3 * moves.vapor_kg_m3)
            / (sizes.risers_m3 * (water.vapor_kg_m3 + head * denser));
        // What comes out of the tubes beyond what goes into them.
        let surge = sizes.risers_m3 * (denser * grows - lighter);

        // The pool: what the cold water and the water's and the steel's own store take condenses.
        let (steam, in_drum) = (inside.steam_kg, self.in_drum_m3(at, share));
        let stored = in_drum * water.liquid_kg_m3 * moves.liquid_j_kg + steam * moves.vapor_j_kg
            - (in_drum + steam / water.vapor_kg_m3) * moves.pascal
            + sizes.drum_steel_j_k * moves.kelvin;
        let cold = flows.feed_kg_s * (water.liquid_j_kg - flows.feed_j_kg);
        let above_rest = steam / (water.vapor_kg_m3 * self.pool.rest_m3) - 1.0;
        Ok(Inside {
            tubes: grows,
            steam_kg: (1.0 + self.pool.surge) * head * surge
                - (cold + stored) / latent
                - above_rest * flows.steam_kg_s,
        })
    }

    /// Kilograms of water and steam that go round in a second.
    pub fn round_kg_s(&self, tubes: f64, water: &Saturation) -> f64 {
        let lighter = (water.liquid_kg_m3 - water.vapor_kg_m3) * self.sizes.risers_m3 * tubes;
        (self.sizes.round_kg_s2 * lighter).sqrt()
    }

    /// What of the water is neither in the tubes nor in the downcomers.
    fn in_drum_m3(&self, now: &Boiling, tubes: f64) -> f64 {
        now.water_m3 - self.sizes.downcomers_m3 - (1.0 - tubes) * self.sizes.risers_m3
    }

    fn standing(&self, held: Held, now: Boiling, inside: Inside) -> Result<Standing, GasError> {
        let drum = [0.0, self.sizes.drum_m3];
        let water_m3 = within(
            "water_in_the_drum_m3",
            self.in_drum_m3(&now, inside.tubes),
            drum,
        )?;
        let pool_m3 = within(
            "water_and_steam_in_the_drum_m3",
            water_m3 + inside.steam_kg / now.water.vapor_kg_m3,
            drum,
        )?;
        Ok(Standing {
            held,
            now,
            inside,
            level_m: (pool_m3 - self.sizes.drum_m3 / 2.0) / self.sizes.surface_m2,
        })
    }
}
