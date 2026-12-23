//! Working sour water strippers as `sws::column` takes them: the towers of the 1972 survey and one of 1987.
//!
//! What the prints leave out is assumed here, the same for every tower: steam of about 10 bar, 0.007 bar of pressure drop per tray,
//! and the feed on the top tray. The survey prints no carbon dioxide.
#![allow(dead_code)]

use crate::plant::{Row, plant, strippers};
use forl_thermo_bridge::water::Saturation;
use forl_unitops::sws::column::{Feed, Flow, Heat, Stripper};
use forl_unitops::sws::equilibrium::{
    AMMONIA, HYDROGEN_SULFIDE, KG_MOL, SourWater, SourWaterError,
};
use std::collections::BTreeMap;

const PSI_PA: f64 = 6_894.757;
const ATMOSPHERE_PSI: f64 = 14.696;
const POUND_KG: f64 = 0.453_592_37;
const GALLON_KG: f64 = 3.785_411_784;
/// J/kg of steam blown in, and of heat that it gives off in a reboiler.
const STEAM_J_KG: f64 = 2.78e6;
const CONDENSED_J_KG: f64 = 2.02e6;
const TRAY_PA: f64 = 700.0;
/// The efficiencies among which a tower's own is sought.
pub const EFFICIENCY: [f64; 2] = [0.05, 1.0];

#[derive(Clone, Debug)]
pub struct Tower {
    pub name: String,
    /// Its efficiency is replaced by the caller's.
    pub stripper: Stripper,
    pub feed: Feed,
    pub heat: Heat,
    /// Ammonia and hydrogen sulfide that the plant left in the water, and those that came, ppm by weight.
    pub left: [f64; 2],
    pub came: [f64; 2],
}

pub fn kelvin(fahrenheit: f64) -> f64 {
    (fahrenheit + 459.67) / 1.8
}

pub fn ppm(water: &Flow) -> [f64; 2] {
    [AMMONIA, HYDROGEN_SULFIDE].map(|g| water.gases[g] * KG_MOL[g] / water.kg() * 1e6)
}

fn sour(ppm: [f64; 2]) -> SourWater {
    let mol = |ppm: f64, gas: usize| ppm * 1e-6 / KG_MOL[gas];
    SourWater {
        gases: [mol(ppm[0], AMMONIA), 0.0, mol(ppm[1], HYDROGEN_SULFIDE)],
        base: 0.0,
    }
}

impl Tower {
    /// A tower of the survey, or what keeps it from being computed.
    pub fn of(row: &Row) -> Result<Self, &'static str> {
        let note = row.text("note");
        for (word, why) in [
            ("caustic", "caustic of unknown amount"),
            ("recycle", "a feed that holds the recycle"),
            ("design", "design data"),
        ] {
            if note.contains(word) {
                return Err(why);
            }
        }
        let need = |column: &str| row.number(column).ok_or("a missing figure");
        let trays = row.number("trays").ok_or("no count of trays")?;
        let refluxed = row.text("reflux") == "yes";
        let (top_f, gas_f) = (row.number("top_f"), row.number("gas_f"));
        let hot = top_f.or(gas_f.filter(|_| !refluxed));
        let top_pa = match (row.number("top_psig"), hot) {
            (Some(gauge), _) => (gauge + ATMOSPHERE_PSI) * PSI_PA,
            (None, Some(f)) => Saturation::at_temperature(kelvin(f)).unwrap().pressure_pa,
            _ => return Err("no pressure"),
        };
        let cold = gas_f.or(row.number("recycle_f"));
        let condenser_k = match (refluxed, cold) {
            (false, _) => None,
            // Gas as hot as the top of the tower has not met the condenser yet.
            (true, Some(f)) if top_f != Some(f) => Some(kelvin(f)),
            (true, _) => return Err("no temperature of the condenser"),
        };
        let kg = need("steam_mlb_h")? * 1000.0 * POUND_KG / (need("feed_gpm")? * 60.0 * GALLON_KG);
        let heat = if row.text("heating_mlb_h") == "reboiler" {
            Heat::Reboiler(kg * CONDENSED_J_KG)
        } else {
            Heat::Steam {
                kg,
                enthalpy_j_kg: STEAM_J_KG,
            }
        };
        let came = [need("nh3_in")?, need("h2s_in")?];
        Ok(Self {
            name: row.text("stripper").to_owned(),
            stripper: Stripper {
                trays: trays as usize,
                trays_above_feed: 0,
                efficiency: 1.0,
                bottom_pa: top_pa + TRAY_PA * trays,
                top_pa,
                condenser_k,
            },
            feed: Feed {
                water: sour(came),
                kelvin: kelvin(need("feed_f")?),
            },
            heat,
            left: [need("nh3_out")?, need("h2s_out")?],
            came,
        })
    }

    /// Ammonia and hydrogen sulfide that the model leaves, ppm by weight.
    pub fn leaves(&self, efficiency: f64) -> Result<[f64; 2], SourWaterError> {
        let stripper = Stripper {
            efficiency,
            ..self.stripper
        };
        Ok(ppm(&stripper.strip(&self.feed, &self.heat)?.water()))
    }

    /// The efficiency at which the model leaves the ammonia that the plant left, or the nearer end of the range.
    pub fn own_efficiency(&self) -> Result<f64, SourWaterError> {
        let [mut low, mut high] = EFFICIENCY;
        for end in [high, low] {
            let short = self.leaves(end)?[0] > self.left[0];
            if short == (end == high) {
                return Ok(end);
            }
        }
        while high / low > 1.001 {
            let middle = (low * high).sqrt();
            if self.leaves(middle)?[0] > self.left[0] {
                low = middle;
            } else {
                high = middle;
            }
        }
        Ok((low * high).sqrt())
    }
}

/// The stripper of Al-Dhafiri and Reddy. The print gives neither its temperatures nor its pressure nor what heats it, only what is
/// usual in the trade: a feed of 82 to 99 °C, an overhead above 80 °C and 110 to 450 kPa. One tower for each corner of that, as far as
/// the law reaches.
pub fn al_dhafiri() -> Vec<Tower> {
    let figure = |quantity: &str| plant("sour-water-stripper/al-dhafiri", quantity);
    let (below, above) = (figure("trays_below_feed"), figure("trays_above_feed"));
    let trays = below + above;
    let kg = figure("steam") / (figure("feed") * 1000.0);
    let came = [figure("nh3_in"), figure("h2s_in")];
    let blown = Heat::Steam {
        kg,
        enthalpy_j_kg: STEAM_J_KG,
    };
    let mut towers = Vec::new();
    for (by, heat) in [
        ("live steam", blown),
        ("a reboiler", Heat::Reboiler(kg * CONDENSED_J_KG)),
    ] {
        for bottom_pa in [150e3, 340e3] {
            for feed_c in [82.0, 99.0] {
                for cold_c in [80.0, 95.0] {
                    towers.push(Tower {
                        name: format!(
                            "{by}, {bottom_pa} Pa, feed {feed_c} C, condenser {cold_c} C"
                        ),
                        stripper: Stripper {
                            trays: trays as usize,
                            trays_above_feed: above as usize,
                            efficiency: 1.0,
                            bottom_pa,
                            top_pa: bottom_pa - TRAY_PA * trays,
                            condenser_k: Some(cold_c + 273.15),
                        },
                        feed: Feed {
                            water: sour(came),
                            kelvin: feed_c + 273.15,
                        },
                        heat,
                        left: [figure("nh3_out"), figure("h2s_out")],
                        came,
                    });
                }
            }
        }
    }
    towers
}

/// A tower at an efficiency that others set.
#[derive(Clone, Debug)]
pub struct Judged {
    pub tower: Tower,
    pub efficiency: f64,
    pub computed: [f64; 2],
    /// What would be left if the tower let the same share through as the others do.
    pub same_share: [f64; 2],
}

pub struct Survey {
    /// Towers without a condenser and the efficiency that each one's ammonia asks for.
    pub own: Vec<(Tower, f64)>,
    /// The same towers, each judged with the middle efficiency of the others.
    pub open: Vec<Judged>,
    /// Towers with a condenser, judged with the middle efficiency of all open ones.
    pub refluxed: Vec<Judged>,
    pub efficiency: f64,
    /// Those that cannot be computed, by the reason.
    pub left_out: BTreeMap<String, Vec<&'static str>>,
}

impl Survey {
    pub fn new() -> Self {
        let mut left_out = BTreeMap::<_, Vec<_>>::new();
        let mut leave = |why: String, name| left_out.entry(why).or_default().push(name);
        let (mut own, mut cooled) = (Vec::new(), Vec::new());
        for row in &strippers() {
            let name = row.text("stripper");
            match Tower::of(row) {
                Err(why) => leave(why.to_owned(), name),
                Ok(tower) if tower.stripper.condenser_k.is_some() => cooled.push((name, tower)),
                Ok(tower) => match tower.own_efficiency() {
                    Err(error) => leave(error.to_string(), name),
                    Ok(efficiency) => own.push((tower, efficiency)),
                },
            }
        }
        let but = |i: usize| (0..own.len()).filter(move |j| *j != i);
        let judge = |tower: &Tower, others: &[usize]| {
            let middle = |of: &dyn Fn(&(Tower, f64)) -> f64| {
                median(others.iter().map(|j| of(&own[*j])).collect())
            };
            let efficiency = middle(&|(_, efficiency)| *efficiency);
            let same_share =
                [0, 1].map(|g| tower.came[g] * middle(&|(t, _)| t.left[g] / t.came[g]));
            Ok::<_, SourWaterError>(Judged {
                tower: tower.clone(),
                efficiency,
                computed: tower.leaves(efficiency)?,
                same_share,
            })
        };
        let open = own.iter().enumerate().map(|(i, (tower, _))| {
            let others: Vec<_> = but(i).collect();
            judge(tower, &others).expect("it has an efficiency of its own")
        });
        let open = open.collect();
        let all: Vec<_> = (0..own.len()).collect();
        let mut refluxed = Vec::new();
        for (name, tower) in &cooled {
            match judge(tower, &all) {
                Ok(judged) => refluxed.push(judged),
                Err(error) => leave(error.to_string(), *name),
            }
        }
        let efficiency = median(own.iter().map(|(_, efficiency)| *efficiency).collect());
        Self {
            own,
            open,
            refluxed,
            efficiency,
            left_out,
        }
    }
}

/// The middle one, or the geometric mean of the two in the middle.
pub fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    (values[(n - 1) / 2] * values[n / 2]).sqrt()
}
