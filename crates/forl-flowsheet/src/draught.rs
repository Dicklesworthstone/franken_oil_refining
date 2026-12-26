//! A cooling tower that draws its own air (RC-33.79).
//!
//! The warm damp air above the fill is lighter than the air outside. Over the height of the chimney that makes a pressure, and the air flows as fast as
//! the tower's resistance lets it. So no flow of air is given: it follows from the weather and the heat, and so do the cooled water and what evaporates.
//! Heat and vapor pass as in [`crate::cooling_tower`].
//!
//! Wind, flue gas in the tower, ice and rain below the fill are not in here.

use crate::cooling_tower::{CoolingTower, TowerError, TowerInlet, TowerOutlet};
use forl_unitops::network::gas::GasError;
use forl_unitops::network::moist_air::{RANGE_K, root};

/// Fall at the surface of the Earth, m/s2.
/// numbers: exact (the standard value, by definition)
const GRAVITY: f64 = 9.806_65;

/// The share of the draught by which draught and resistance may still differ.
const SETTLED: f64 = 1e-7; // numbers: solver

/// The chimney.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shell {
    /// Inside, at the upper edge of the air's inlet, m2.
    pub area_m2: f64,
    /// Of the column of light air that pulls, m.
    pub height_m: f64,
    /// Of fill, eliminators, rain and shell together, as a multiple of the pressure of the air's speed.
    pub resistance: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Chimney {
    pub tower: CoolingTower,
    pub shell: Shell,
}

/// The weather, the water and the heat that every kilogram of it brings back from the condenser, J.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circuit {
    pub water_kg_s: f64,
    pub joule_per_kg: f64,
    pub air_k: f64,
    pub relative_humidity: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub dry_air_kg_s: f64,
    pub warm_k: f64,
    pub draught_pa: f64,
    /// Of the air through the shell's area, m/s.
    pub speed_m_s: f64,
    pub leaves: TowerOutlet,
}

impl Chimney {
    /// What this flow of dry air makes of the circuit, and by how much the resistance is greater than the draught, Pa.
    fn with(&self, circuit: &Circuit, dry_air_kg_s: f64) -> Result<(f64, Drawn), TowerError> {
        let air = &self.tower.air;
        let inlet = TowerInlet {
            warm_k: circuit.air_k,
            water_kg_s: circuit.water_kg_s,
            air_k: circuit.air_k,
            relative_humidity: circuit.relative_humidity,
            dry_air_kg_s,
        };
        let (warm_k, leaves) = self.tower.in_circuit(&inlet, circuit.joule_per_kg)?;
        let humidity = air.humidity(circuit.air_k, circuit.relative_humidity)?;
        let outside = air.density(circuit.air_k, humidity)?;
        let above = air.density(leaves.air_k, leaves.water)?;
        let mean = f64::midpoint(outside, above);
        let speed_m_s = dry_air_kg_s * (1.0 + humidity) / (mean * self.shell.area_m2);
        let draught_pa = self.shell.height_m * GRAVITY * (outside - above);
        let held = self.shell.resistance / 2.0 * mean * speed_m_s * speed_m_s;
        let drawn = Drawn {
            dry_air_kg_s,
            warm_k,
            draught_pa,
            speed_m_s,
            leaves,
        };
        Ok((held - draught_pa, drawn))
    }

    /// The flow of air at which draught and resistance are equal. It is looked for in the range of the fill's law.
    pub fn run(&self, circuit: &Circuit) -> Result<Drawn, TowerError> {
        let shell = [
            self.shell.area_m2,
            self.shell.height_m,
            self.shell.resistance,
            circuit.water_kg_s,
            circuit.joule_per_kg,
        ];
        if !shell.iter().all(|x| x.is_finite() && *x > 0.0) {
            return Err(TowerError::InvalidOperation);
        }
        let ends = self.tower.fill.dry_air_kg_s;
        // `root` speaks of gases only, so a tower's refusal waits here.
        let mut refused = None;
        // In air for each kilogram of water, because `root` stops at a step of 1e-10, too fine for the thousands of kilograms of a great tower.
        let water = circuit.water_kg_s;
        // The pressure of a chimney full of something that weighs one kilogram less in every cubic meter, Pa: more than any draught.
        let whole = self.shell.height_m * GRAVITY;
        let mut miss = |ratio: f64| match self.with(circuit, ratio * water) {
            Ok((miss, _)) => Ok(miss),
            // Water that would freeze says that this is too much air, and water that stays too warm that it is too little.
            Err(TowerError::NoSuchWater { cold_k }) if cold_k <= RANGE_K[0] => Ok(whole),
            Err(TowerError::NoSuchWater { .. }) => Ok(-whole),
            Err(error) => {
                refused = Some(error);
                Err(GasError::NoConvergence { iterations: 0 })
            }
        };
        let found = root(ends.map(|air| air / water), &mut miss);
        if let Some(error) = refused {
            return Err(error);
        }
        let ratio = found.map_err(|_| TowerError::NoDraught { dry_air_kg_s: ends })?;
        let (miss, drawn) = self.with(circuit, ratio * water)?;
        // The search can also end where the water begins to freeze while the draught still pulls.
        if miss.abs() > SETTLED * drawn.draught_pa {
            return Err(TowerError::NoSuchWater {
                cold_k: drawn.leaves.cold_k,
            });
        }
        Ok(drawn)
    }
}
