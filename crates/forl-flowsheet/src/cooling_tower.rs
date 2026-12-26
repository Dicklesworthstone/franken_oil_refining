//! A wet cooling tower: warm water falls through a fill, air rises past it, and the cold water follows from the weather (RC-33.34).
//!
//! The equations are Poppe's, as Giovannini and others print them (J. Phys. Conf. Ser. 2177, 012009, equations 9 to 14). The water that evaporates
//! leaves the falling stream, the Lewis factor is not one, and air that is fuller than saturated carries mist. They are integrated over the water's
//! temperature. At every height the air has what the water lost, so water and heat balance to rounding.
//!
//! The fill is the only fitted part. [`ALMERIA`] belongs to one pilot tower and holds for no other. `tests/cooling_tower.rs` has two blind tests: the
//! first held, and the second, on a later campaign, failed where little water came (RC-33.35).
//! Drift, blowdown, ice and rain below the fill are not in here.

use forl_unitops::network::gas::GasError;
use forl_unitops::network::moist_air::{Fill, MoistAir, RANGE_K, root};
use std::fmt;

/// Steps over the water's temperature.
const STEPS: usize = 12; // numbers: solver
/// Rounds in which the evaporated water settles, and the share of the water's flow by which it may still move.
const ROUNDS: usize = 50; // numbers: solver
const SETTLED: f64 = 1e-11; // numbers: solver
/// The least cooling that is looked for, K.
const LEAST_K: f64 = 1e-6; // numbers: solver
/// The warmest water that is looked for in a closed circuit, K.
const WARMEST_K: f64 = 343.15; // numbers: solver
/// Room for rounding above the warmest that comes, K. Without it air as warm as the water is taken for too warm.
const ROOM_K: f64 = 1e-3; // numbers: solver

/// The fill of the pilot tower at the Plataforma Solar de Almería. The range of the water begins where the fit began. With less water the law gives
/// cold water that is up to 5 K too cold (RC-33.35). It ends where the measurements end, and so does the range of the air.
/// numbers: fitted (16 points of the first campaign in Zenodo record 10806201)
pub const ALMERIA: Fill = Fill {
    number: 1.2898,
    exponent: 0.7607,
    // numbers: fitted (from the least water of the fit to the most that was measured, and all flows of air that were measured)
    water_kg_s: [2.16, 6.55],
    dry_air_kg_s: [0.94, 4.49],
};

/// What comes to the tower.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TowerInlet {
    pub warm_k: f64,
    pub water_kg_s: f64,
    pub air_k: f64,
    /// From 0 to 1.
    pub relative_humidity: f64,
    pub dry_air_kg_s: f64,
}

/// What leaves it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TowerOutlet {
    pub cold_k: f64,
    pub evaporated_kg_s: f64,
    /// Of the air that came. In a closed circuit no lower than the record of liquid water goes.
    pub wet_bulb_k: f64,
    pub air_k: f64,
    /// Water in the air that leaves, vapor and mist, per kilogram of dry air.
    pub water: f64,
    pub mist: f64,
    /// What the air took up. The water's enthalpy fell by the same amount.
    pub heat_w: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TowerError {
    /// A flow or a transfer number that is not positive, or an exponent that is not finite.
    InvalidOperation,
    /// This air cannot cool the water by evaporation.
    NothingToCool { warm_k: f64, wet_bulb_k: f64 },
    /// No flow of dry air between these two brings the water to this temperature.
    NoSuchAir { cold_k: f64, dry_air_kg_s: [f64; 2] },
    /// In a closed circuit this flow of air leaves the water colder, or warmer, than the end of the range that is named here.
    NoSuchWater { cold_k: f64 },
    /// With none of these flows of dry air are the draught of a chimney and its resistance equal.
    NoDraught { dry_air_kg_s: [f64; 2] },
    /// A temperature, humidity, pressure or flow outside its range, or no solution.
    Gas(GasError),
}

impl TowerError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::NothingToCool { .. }
            | Self::NoSuchAir { .. }
            | Self::NoSuchWater { .. }
            | Self::NoDraught { .. } => Some(106),
            Self::Gas(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for TowerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for TowerError {}

impl From<GasError> for TowerError {
    fn from(error: GasError) -> Self {
        Self::Gas(error)
    }
}

/// A tower at one place.
#[derive(Clone, Copy, Debug)]
pub struct CoolingTower {
    pub air: MoistAir,
    pub fill: Fill,
}

/// One tower at work: what came and what stays the same from the bottom to the top.
#[derive(Clone, Copy)]
struct Climb<'a> {
    air: &'a MoistAir,
    inlet: &'a TowerInlet,
    humidity: f64,
    enthalpy: f64,
    wet_bulb_k: f64,
    /// No air in the tower is warmer.
    highest_k: f64,
}

impl Climb<'_> {
    /// The air's enthalpy where the water has this temperature: what it brought and what the water below has lost.
    fn risen(&self, [cold_k, left]: [f64; 2], water_k: f64, water: f64) -> Result<f64, GasError> {
        let gained = self.inlet.dry_air_kg_s * (water - self.humidity);
        let lost = (left + gained) * self.air.liquid(water_k)? - left * self.air.liquid(cold_k)?;
        Ok(self.enthalpy + lost / self.inlet.dry_air_kg_s)
    }

    /// How the air's water and the transfer number change with the water's temperature. None where the water would not cool.
    fn slope(
        &self,
        bottom: [f64; 2],
        water_k: f64,
        water: f64,
    ) -> Result<Option<[f64; 2]>, GasError> {
        let joules = self.risen(bottom, water_k, water)?;
        // A guess at the cold water that asks for warmer air than ever came is wrong.
        let [low, high] =
            [RANGE_K[0], self.highest_k].map(|kelvin| self.air.enthalpy(kelvin, water));
        if !(low?..=high?).contains(&joules) {
            return Ok(None);
        }
        let air_k = self.air.temperature(joules, water, self.highest_k)?;
        let [heat, humid] = self.air.drive(water_k, air_k, water)?;
        if heat <= 0.0 {
            return Ok(None);
        }
        let falls = bottom[1] + self.inlet.dry_air_kg_s * (water - self.humidity);
        let share = falls * self.air.liquid_capacity(water_k)? / heat;
        Ok(Some([
            share * humid / self.inlet.dry_air_kg_s,
            share / self.inlet.water_kg_s,
        ]))
    }

    /// From the cold water at the bottom to the warm water at the top: the air's water and the transfer number that this takes.
    fn climb(&self, bottom: [f64; 2]) -> Result<Option<[f64; 2]>, GasError> {
        let step = (self.inlet.warm_k - bottom[0]) / STEPS as f64;
        let (mut water, mut number) = (self.humidity, 0.0);
        for i in 0..STEPS {
            let at = bottom[0] + step * i as f64;
            let mut slopes = [[0.0; 2]; 4];
            for (k, part) in [0.0, 0.5, 0.5, 1.0].into_iter().enumerate() {
                let before = if k == 0 { 0.0 } else { slopes[k - 1][0] };
                let there = (at + part * step).min(self.inlet.warm_k);
                let Some(found) = self.slope(bottom, there, water + part * step * before)? else {
                    return Ok(None);
                };
                slopes[k] = found;
            }
            // Runge and Kutta's weights. numbers: exact
            let sum = |j: usize| {
                step / 6.0 * (slopes[0][j] + 2.0 * (slopes[1][j] + slopes[2][j]) + slopes[3][j])
            };
            (water, number) = (water + sum(0), number + sum(1));
        }
        Ok(Some([water, number]))
    }

    /// The same, with as much water at the bottom as did not evaporate.
    fn settle(&self, cold_k: f64, evaporated: &mut f64) -> Result<Option<[f64; 2]>, GasError> {
        for _ in 0..ROUNDS {
            let left = self.inlet.water_kg_s - *evaporated;
            let Some(top) = self.climb([cold_k, left])? else {
                return Ok(None);
            };
            let now = self.inlet.dry_air_kg_s * (top[0] - self.humidity);
            let moved = (now - *evaporated).abs();
            *evaporated = now;
            if moved < SETTLED * self.inlet.water_kg_s {
                return Ok(Some(top));
            }
        }
        Err(GasError::NoConvergence { iterations: ROUNDS })
    }

    /// What leaves a tower with this cold water.
    fn leave(&self, cold_k: f64, evaporated: &mut f64) -> Result<TowerOutlet, TowerError> {
        let [water, _] = self
            .settle(cold_k, evaporated)?
            .ok_or(GasError::NoConvergence { iterations: ROUNDS })?;
        let inlet = self.inlet;
        // The balance closes with the water that really left.
        let evaporated = inlet.dry_air_kg_s * (water - self.humidity);
        let left = inlet.water_kg_s - evaporated;
        let joules = self.risen([cold_k, left], inlet.warm_k, water)?;
        let air_k = self.air.temperature(joules, water, self.highest_k)?;
        Ok(TowerOutlet {
            cold_k,
            evaporated_kg_s: evaporated,
            wet_bulb_k: self.wet_bulb_k,
            air_k,
            water,
            mist: (water - self.air.full(air_k)?).max(0.0),
            heat_w: inlet.dry_air_kg_s * (joules - self.enthalpy),
        })
    }
}

impl CoolingTower {
    fn begin<'a>(&'a self, inlet: &'a TowerInlet) -> Result<Climb<'a>, TowerError> {
        let humidity = self.air.humidity(inlet.air_k, inlet.relative_humidity)?;
        self.begin_above(inlet, self.air.wet_bulb(inlet.air_k, humidity)?)
    }

    /// No water is looked for that is colder than `wet_bulb_k`.
    fn begin_above<'a>(
        &'a self,
        inlet: &'a TowerInlet,
        wet_bulb_k: f64,
    ) -> Result<Climb<'a>, TowerError> {
        let positive = [inlet.water_kg_s, inlet.dry_air_kg_s, self.fill.number];
        let sound = positive.iter().all(|v| v.is_finite() && *v > 0.0);
        if !(sound && self.fill.exponent.is_finite()) {
            return Err(TowerError::InvalidOperation);
        }
        let humidity = self.air.humidity(inlet.air_k, inlet.relative_humidity)?;
        self.air.full(inlet.warm_k)?;
        if inlet.warm_k <= wet_bulb_k + LEAST_K {
            return Err(TowerError::NothingToCool {
                warm_k: inlet.warm_k,
                wet_bulb_k,
            });
        }
        Ok(Climb {
            air: &self.air,
            inlet,
            humidity,
            enthalpy: self.air.enthalpy(inlet.air_k, humidity)?,
            wet_bulb_k,
            highest_k: (inlet.warm_k.max(inlet.air_k) + ROOM_K).min(RANGE_K[1]),
        })
    }

    /// The cold water, for the water and the air that come.
    pub fn run(&self, inlet: &TowerInlet) -> Result<TowerOutlet, TowerError> {
        let climb = self.begin(inlet)?;
        let wanted = self
            .fill
            .transfer_number(inlet.water_kg_s, inlet.dry_air_kg_s)?;
        // The colder the water at the bottom, the more fill it takes, and near the wet bulb there is no end of it. Cooling over transfer number, the
        // mean drive, runs evenly to zero there.
        let mut evaporated = 0.0;
        let mut miss = |cold_k: f64| {
            let cooled = inlet.warm_k - cold_k;
            let drive = climb
                .settle(cold_k, &mut evaporated)?
                .map_or(0.0, |top| cooled / top[1]);
            Ok(drive - cooled / wanted)
        };
        let cold_k = root([RANGE_K[0], inlet.warm_k - LEAST_K], &mut miss)?;
        climb.leave(cold_k, &mut evaporated)
    }

    /// The other way round: with how much dry air the water leaves at `cold_k`, kg/s, and what leaves then. `most` names what comes, with all the air
    /// that the fan can move. The least air that is tried is that of the fill's law.
    pub fn cool_to(
        &self,
        most: &TowerInlet,
        cold_k: f64,
    ) -> Result<(f64, TowerOutlet), TowerError> {
        let climb = self.begin(most)?;
        if !(RANGE_K[0]..=most.warm_k - LEAST_K).contains(&cold_k) {
            return Err(TowerError::InvalidOperation);
        }
        let with = |dry_air_kg_s: f64| TowerInlet {
            dry_air_kg_s,
            ..*most
        };
        let cooled = most.warm_k - cold_k;
        let mut evaporated = 0.0;
        // As in `run`. With more air the mean drive grows, and the drive that the fill asks for falls.
        let mut miss = |dry_air_kg_s: f64| {
            let inlet = &with(dry_air_kg_s);
            let wanted = self.fill.transfer_number(inlet.water_kg_s, dry_air_kg_s)?;
            let drive = Climb { inlet, ..climb }
                .settle(cold_k, &mut evaporated)?
                .map_or(0.0, |top| cooled / top[1]);
            Ok(drive - cooled / wanted)
        };
        let ends = [self.fill.dry_air_kg_s[0], most.dry_air_kg_s];
        // Asked again, an end answers from another first guess of the evaporated water, and at the edge of what the fan can do it might change its sign.
        let [least, greatest] = [miss(ends[0])?, miss(ends[1])?];
        if least > 0.0 || greatest < 0.0 {
            return Err(TowerError::NoSuchAir {
                cold_k,
                dry_air_kg_s: ends,
            });
        }
        let dry_air_kg_s = root(ends, |air| match air {
            _ if air == ends[0] => Ok(least),
            _ if air == ends[1] => Ok(greatest),
            _ => miss(air),
        })?;
        let inlet = &with(dry_air_kg_s);
        let leaves = Climb { inlet, ..climb }.leave(cold_k, &mut evaporated)?;
        Ok((dry_air_kg_s, leaves))
    }

    /// The tower in a closed circuit: its cooled water comes back with `joules` more in every kilogram. Gives the warm water that this makes, and what
    /// leaves. `inlet.warm_k` is not read.
    pub fn in_circuit(
        &self,
        inlet: &TowerInlet,
        joules: f64,
    ) -> Result<(f64, TowerOutlet), TowerError> {
        if !(joules.is_finite() && joules > 0.0) {
            return Err(TowerError::InvalidOperation);
        }
        let warmest = TowerInlet {
            warm_k: WARMEST_K,
            ..*inlet
        };
        // In frosty air the wet bulb lies under the record of liquid water. The search then begins where the record does.
        let humidity = self.air.humidity(inlet.air_k, inlet.relative_humidity)?;
        let coldest_k = match self.air.wet_bulb(inlet.air_k, humidity) {
            Err(GasError::OutsideDomain { .. }) => RANGE_K[0],
            found => found?,
        };
        let begun = self.begin_above(&warmest, coldest_k)?;
        let warmed = |cold_k: f64| {
            let holds = self.air.liquid(cold_k)? + joules;
            root([cold_k, WARMEST_K + ROOM_K], |kelvin| {
                Ok(self.air.liquid(kelvin)? - holds)
            })
        };
        // The cooled water lies between the wet bulb, where nothing drives heat out of it, and what comes back at the end of the range.
        let least = self.air.liquid(WARMEST_K)? - joules;
        let ends = [
            begun.wet_bulb_k,
            root([RANGE_K[0], WARMEST_K], |kelvin| {
                Ok(self.air.liquid(kelvin)? - least)
            })?,
        ];
        let wanted = self
            .fill
            .transfer_number(inlet.water_kg_s, inlet.dry_air_kg_s)?;
        let mut evaporated = 0.0;
        // As in `run`.
        let mut miss = |cold_k: f64| {
            let warm_k = warmed(cold_k)?;
            let climb = Climb {
                inlet: &TowerInlet { warm_k, ..*inlet },
                ..begun
            };
            let cooled = warm_k - cold_k;
            let drive = climb
                .settle(cold_k, &mut evaporated)?
                .map_or(0.0, |top| cooled / top[1]);
            Ok(drive - cooled / wanted)
        };
        if miss(ends[0])? > 0.0 {
            return Err(TowerError::NoSuchWater { cold_k: ends[0] });
        }
        if miss(ends[1])? < 0.0 {
            return Err(TowerError::NoSuchWater { cold_k: ends[1] });
        }
        let cold_k = root(ends, &mut miss)?;
        let warm_k = warmed(cold_k)?;
        let climb = Climb {
            inlet: &TowerInlet { warm_k, ..*inlet },
            ..begun
        };
        Ok((warm_k, climb.leave(cold_k, &mut evaporated)?))
    }
}
