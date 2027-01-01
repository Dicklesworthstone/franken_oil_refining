//! The boilers lose their fire: how the pressure of the high steam main falls, second by second (RC-33.86), and who has to let go of its steam so that the
//! others can go on.
//!
//! - **Who makes the steam.** The cracker's flue gas, the hydrogen plant's furnace and the sulfur plant go on as before. The boilers' fire is out from one
//!   second to the next.
//! - **Who takes it.** Every valve stays as it is, so what a user gets goes with the pressure, until somebody shuts that user off. The lower mains hang on the
//!   high one through the turbine, and fall with it by the same share.
//! - **What holds the pressure up** is the heat in the boiling water and in the steel of everything that makes steam. When the pressure falls, water boils
//!   without fire (`forl_thermo_bridge::boiling`).
//! - **Feed water** follows the steam, so that the weight in the boilers stays the same.
//! - **The sizes are borrowed.** Nobody printed how much water and steel this refinery's boilers hold. They get those of a power station's boiler, for each
//!   kilogram of steam that it makes at full load.
//! - **When a user stops.** A reboiler, when steam of its main condenses no warmer than it boils. The hydrogen plant, when its steam no longer comes in against
//!   the pressure of its tubes. Steam that is blown into an oil only gets less.
//!
//! Not in here: what a unit does once its steam is gone, the power that the turbine then lacks, and a flare for the gas that nobody takes any more.
//!
//! numbers: published (tests/fixtures/plant)

use super::site;

use forl_flowsheet::network::boiling::{Boiling, Flows, Vessel};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::water::Saturation;
use forl_flowsheet::own_gas::FEED_WATER_K;
pub use forl_flowsheet::own_gas::STEAM_PA;
use site::own_gas::{self, HOUR_S, LOW, Steam};
use site::refinery::plant::plant;
use site::refinery::reforming_tubes;

/// The run ends after half an hour.
/// numbers: solver
pub const SECONDS: usize = 1_800;

/// Who gives up its steam, one after another, and the units that this takes. What makes steam itself comes last, and so it is not in here: the cracker, the
/// hydrogen plant and the sulfur plant with its two solvents.
///
/// A refinery has such an order in writing. None was found in print, so this one is FORL's own: first what only makes power, then what only parts products.
pub const ORDER: [(&str, &[&str]); 4] = [
    ("the turbine's condenser", &["CONDENSER"]),
    (
        "the columns of the reformate",
        &["DEHEXANIZER", "STABILIZER", "SPLITTER"],
    ),
    ("the gas plant", &["GASPLANT"]),
    ("the crude towers", &["TOWER", "VACUUM"]),
];

/// One that takes steam in the hour, from whichever main.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct User {
    /// The unit, and behind a `/` which part of it.
    pub name: &'static str,
    pub kg_s: f64,
    /// It stops when the high main falls to this, Pa. Zero: it only gets less.
    pub stops_pa: f64,
}

impl User {
    /// Its place in [`ORDER`]. None: it keeps its steam.
    pub fn place(&self) -> Option<usize> {
        let unit = self.name.split('/').next().unwrap_or(self.name);
        ORDER.iter().position(|group| group.1.contains(&unit))
    }
}

/// The steam of an hour.
#[derive(Clone, Debug, PartialEq)]
pub struct Main {
    /// By what still makes steam when the boilers' fire is out, kg/s.
    pub others_kg_s: f64,
    pub boilers_kg_s: f64,
    /// The hottest reboiler on this main needs steam that condenses above this, K.
    pub reboiler_k: f64,
    pub users: Vec<User>,
}

impl Main {
    pub fn of_the_usual_hour() -> Self {
        let basis = site::basis();
        let whole = site::run(&basis).expect("the refinery settles");
        let dry = site::parted(&basis, &whole);
        let steam = own_gas::run(&basis, &whole, &dry).expect("it burns").steam;
        Self::of(&steam).expect("water boils there")
    }

    pub fn of(steam: &Steam) -> Result<Self, GasError> {
        let made = steam.made.map(|(_, kilograms)| kilograms / HOUR_S);
        let [cracker, furnace, boilers, sulfur] = made;
        // The sulfur plant's heaters only get colder with their steam. No column stands on them.
        let heater = |name: &str| name.starts_with("SULFUR/heater");
        let boil = steam.condensed.iter().filter(|one| !heater(one.0));
        let hottest = boil.map(|one| one.2);

        // The main at this place falls with the high one, and its steam condenses at `kelvin` when the high one stands here.
        let stops_pa = |main: usize, kelvin: f64| {
            let share = STEAM_PA / steam.mains.steam[main].pascal;
            Ok::<_, GasError>(share * Saturation::at_temperature(kelvin)?.pressure_pa)
        };
        let fed = steam.fed.iter().map(|one| User {
            name: one.unit,
            kg_s: one.kilograms / HOUR_S,
            stops_pa: match one.unit {
                "SMR" => reforming_tubes().inlet_pa,
                _ => 0.0,
            },
        });
        let mut users: Vec<_> = fed.collect();
        for (one, (main, _)) in steam.condensed.iter().zip(&steam.mains.reboilers) {
            users.push(User {
                name: one.0,
                kg_s: one.3 / HOUR_S,
                stops_pa: if heater(one.0) {
                    0.0
                } else {
                    stops_pa(*main, one.2)?
                },
            });
        }
        users.push(User {
            name: "DEAERATOR",
            kg_s: steam.deaerated.steam_kg_s,
            stops_pa: stops_pa(LOW, steam.deaerated.kelvin)?,
        });
        users.push(User {
            name: "CONDENSER",
            kg_s: steam.deaerated.turned_kg_s,
            stops_pa: 0.0,
        });
        // Where hot products are enough, no steam helps them.
        users.retain(|user| user.kg_s > 0.0);
        Ok(Self {
            others_kg_s: cracker + furnace + sulfur,
            boilers_kg_s: boilers,
            reboiler_k: hottest.fold(0.0, f64::max),
            users,
        })
    }

    pub fn all_kg_s(&self) -> f64 {
        self.others_kg_s + self.boilers_kg_s
    }

    /// Those that keep their steam when the first `groups` of [`ORDER`] have given it up.
    pub fn stay(&self, groups: usize) -> impl Iterator<Item = &User> {
        let stays = move |user: &&User| user.place().is_none_or(|place| place >= groups);
        self.users.iter().filter(stays)
    }
}

/// The boiling part of a boiler that makes so much steam at full load, as large as the power station's: the vessel, and the water in it, kg.
pub fn borrowed(steam_kg_s: f64, size: f64) -> Result<(Vessel, f64), GasError> {
    let printed = |quantity: &str| plant("boiler/oresund", quantity);
    let times = size * steam_kg_s / printed("steam_at_full_load");
    let volume_m3: f64 = ["drum", "risers", "downcomers"]
        .map(|part| printed(&format!("volume_{part}")))
        .iter()
        .sum();
    let steel_j_k = printed("steel") * printed("steel_heat_capacity");
    let vessel = Vessel::new(times * volume_m3, times * steel_j_k)?;
    Ok((vessel, times * printed("water")))
}

/// Pa at the end of each step, from the moment when the fire goes out. Nobody gives up its steam.
pub fn falls(main: &Main, size: f64, step_s: f64) -> Result<Vec<f64>, GasError> {
    let kg_s = main.all_kg_s();
    falls_for(main, size, step_s, |_| kg_s)
}

/// The same, when all together would take `asked_kg_s(second)` at the pressure of the start.
///
/// A main that is full again gets no fuller: the turbine takes what is too much.
fn falls_for(
    main: &Main,
    size: f64,
    step_s: f64,
    asked_kg_s: impl Fn(f64) -> f64,
) -> Result<Vec<f64>, GasError> {
    let (vessel, water_kg) = borrowed(main.all_kg_s(), size)?;
    let full = vessel.filled(STEAM_PA, water_kg)?;
    let (mut held, mut now) = full;
    let feed_j_kg = Saturation::at_temperature(FEED_WATER_K)?.liquid_j_kg;
    // What evaporates the water of those that go on. The superheaters are not a part of the vessel.
    let heat_w = main.others_kg_s * (now.water.vapor_j_kg - feed_j_kg);
    let mut pascal = vec![STEAM_PA];
    for step in 0..(SECONDS as f64 / step_s) as usize {
        let kg_s = asked_kg_s(step as f64 * step_s);
        let flows = |b: &Boiling| {
            let steam_kg_s = kg_s * b.water.pressure_pa / STEAM_PA;
            Flows {
                heat_w,
                feed_kg_s: steam_kg_s,
                feed_j_kg,
                steam_kg_s,
            }
        };
        let moved = vessel.after(held, &now, step_s, flows)?;
        (held, now) = (moved.held, moved.end);
        if now.water.pressure_pa > STEAM_PA {
            (held, now) = full;
        }
        pascal.push(now.water.pressure_pa.min(STEAM_PA));
    }
    Ok(pascal)
}

/// Seconds until the pressure has fallen to so much, straight between two steps. None if it does not within the run.
pub fn seconds_until(pascal: &[f64], limit: f64, step_s: f64) -> Option<f64> {
    let step = pascal.windows(2).position(|two| two[1] <= limit)?;
    let [before, after] = [pascal[step], pascal[step + 1]];
    Some(step_s * (step as f64 + (before - limit) / (before - after)))
}

/// How long one may wait before a group gives up its steam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wait {
    /// Those that stay go on to the end of the run if it happens before this second. What comes after the run is not said: see [`Shed::last_pa`].
    Until(f64),
    /// They go on to the end of the run without it.
    NotNeeded,
    /// They do not go on, however soon it happens.
    TooLittle,
}

/// The main when the first groups of [`ORDER`] give up their steam, all at the same second.
#[derive(Clone, Debug, PartialEq)]
pub struct Shed {
    pub groups: usize,
    /// What those that stay took in the hour, kg/s.
    pub stay_kg_s: f64,
    pub lowest_pa: f64,
    /// At the end of the run.
    pub last_pa: f64,
    /// The first of those that stay to stop all the same, and when, s.
    pub stops: Option<(&'static str, f64)>,
    pub wait: Wait,
}

/// The main without any group giving up its steam, then with the first, with the first two, and so on. They do so at second `after_s`.
pub fn sheds(main: &Main, size: f64, after_s: f64, step_s: f64) -> Result<Vec<Shed>, GasError> {
    let nobody = falls(main, size, step_s)?;
    let shed = |groups: usize| {
        // As a difference, so that nobody giving up is the run above to the last bit.
        let gone = |user: &&User| user.place().is_some_and(|place| place < groups);
        let gone: f64 = main.users.iter().filter(gone).map(|user| user.kg_s).sum();
        let all_kg_s = main.all_kg_s();
        let stay_kg_s = all_kg_s - gone;
        let when = |after_s: f64| {
            let asked = move |second| {
                if second < after_s {
                    all_kg_s
                } else {
                    stay_kg_s
                }
            };
            falls_for(main, size, step_s, asked)
        };
        let pascal = when(after_s)?;
        let stops = main.stay(groups).filter_map(|user| {
            let second = seconds_until(&pascal, user.stops_pa, step_s)?;
            Some((user.name, second))
        });
        let stops = stops.min_by(|a, b| a.1.total_cmp(&b.1));
        let needs_pa = main.stay(groups).map(|user| user.stops_pa);
        let needs_pa = needs_pa.fold(0.0, f64::max);
        // The lowest pressure of a run in which they act at the start of this step.
        let lowest = |step: usize| {
            let pascal = when(step as f64 * step_s)?;
            Ok::<_, GasError>(pascal.into_iter().fold(f64::INFINITY, f64::min))
        };
        let wait = match seconds_until(&nobody, needs_pa, step_s) {
            None => Wait::NotNeeded,
            Some(_) if lowest(0)? <= needs_pa => Wait::TooLittle,
            Some(second) => {
                let (mut saves, mut late) = (0, (second / step_s) as usize);
                if lowest(late)? > needs_pa {
                    // The main comes back up, or stays above the limit.
                    Wait::Until(second)
                } else {
                    // It settles below the limit, and the run ends before it gets there. The later they act, the nearer it comes.
                    while late - saves > 1 {
                        let middle = saves.midpoint(late);
                        if lowest(middle)? > needs_pa {
                            saves = middle;
                        } else {
                            late = middle;
                        }
                    }
                    let nearest = [lowest(saves)?, lowest(late)?];
                    let past = seconds_until(&nearest, needs_pa, step_s).unwrap_or(0.0);
                    Wait::Until(saves as f64 * step_s + past)
                }
            }
        };
        Ok(Shed {
            groups,
            stay_kg_s,
            lowest_pa: pascal.iter().copied().fold(f64::INFINITY, f64::min),
            last_pa: pascal[pascal.len() - 1],
            stops,
            wait,
        })
    };
    (0..=ORDER.len()).map(shed).collect()
}
