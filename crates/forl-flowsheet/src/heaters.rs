//! What a refinery's heaters burn, and the exchanger between a reactor's outlet and its feed (RC-33.66).
//!
//! **The exchanger.** [`exchange`] lets a hot outlet warm the feed in counterflow until the feed is [`APPROACH_K`] colder than the outlet comes in. Both
//! streams bring their heat as a function of temperature, so a feed that boils and an outlet that condenses count. If hot and cold cross anywhere along
//! the way, the exchanger is refused.
//!
//! **The heater.** [`fire`] burns as much fuel as the tubes, the stack and the walls take together. The stack's loss is
//! [`forl_unitops::heater::flue`]'s. Fuel, oxygen and stack temperatures are those that were measured at the refinery in Detroit.
//!
//! **Both forecasts for that refinery failed (RC-33.66).** Held against its stack tests of 2015 to 2019, FORL's crude and vacuum heaters burn nearly twice
//! as much for each barrel, and its reformer's heaters a third to a quarter too little. A copy of another refinery's heat for each tonne misses the reformer
//! by less. `tests/heaters_per_barrel.rs` holds the numbers.
//!
//! Not in here: tubes and burners, and nitrogen oxides. [`crate::own_gas`] burns what the refinery makes itself and says whether that is enough.

use forl_unitops::heater::flue::{FlueError, FlueGas, Fuel};
use forl_unitops::network::gas::{GasData, GasError};
use forl_unitops::network::published::ModelError;
use std::fmt;

/// The feed leaves the exchanger this much colder than the outlet comes in, K.
/// numbers: published (European Commission, CORDIS EE./00143/84: the eight tubular exchangers of the reformer in Reichstett come no closer)
pub const APPROACH_K: f64 = 80.0;
/// What the walls lose of the fuel's gross heat.
/// numbers: invented
pub const WALLS: f64 = 0.02;
/// The air that the burners draw, K. It counts as dry.
/// numbers: invented
pub const AIR_K: f64 = 293.15;
/// The gas that the refinery in Detroit burned in June 2022. The refinery from crude burns its own since RC-33.70. This one stays for what is held against
/// Detroit, and for the older refinery of `plant_state`.
/// numbers: published (A9831_TEST_20220601, the laboratory's analysis; the heat of each gas from NASA's records)
pub const FUEL: Fuel = Fuel {
    carbon: 1.173_577_898_325_882e-6,
    hydrogen: 4.186_289_309_343_386e-6,
    sulfur: 0.0,
    oxygen: 2.825_709_962_432_255e-9,
    nitrogen: 5.288_114_358_266_077e-8,
};

/// What a stack test says of the flue gas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stack {
    /// Share of the dry gas.
    pub oxygen: f64,
    pub kelvin: f64,
}

/// The stack that the crude heater and the vacuum heater in Detroit share.
/// numbers: fitted (mean of six tests of 2017 to 2019: `stack/crude-…` in tests/fixtures/plant/figures.tsv)
pub const CRUDE_STACK: Stack = Stack {
    oxygen: 0.074_666_666_666_666_67,
    kelvin: 421.575_925_925_925_9,
};
/// The stack of the heater before the reformer's first bed there.
/// numbers: fitted (mean of its tests of 2015, 2018 and 2020: `stack/charge-…`)
pub const CHARGE_STACK: Stack = Stack {
    oxygen: 0.061_333_333_333_333_34,
    kelvin: 458.983_333_333_333_3,
};
/// The stack of the heaters between the beds.
/// numbers: fitted (mean of the tests of 2015, 2018 and 2020: `stack/inter-…`)
pub const INTERHEATERS_STACK: Stack = Stack {
    oxygen: 0.054_555_555_555_555_55,
    kelvin: 579.353_703_703_703_7,
};

/// The steps in which the way along an exchanger is looked at, K.
/// numbers: solver
const STEP_K: f64 = 5.0;

/// Where a stream boils, a step is halved until the straight line between its ends misses the middle by no more than this, K.
/// numbers: solver
const BEND_K: f64 = 2e-3;

#[derive(Debug, PartialEq)]
pub enum HeaterError {
    /// A number that is not finite or less than nothing, a feed that comes warmer than it is to leave, or a stream whose heat falls as it gets warmer.
    InvalidHeater,
    /// The feed would be as warm as the outlet where the feed has this temperature, K, or warmer.
    Crosses {
        kelvin: f64,
    },
    Stream(ModelError),
    Flue(FlueError),
}

impl HeaterError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidHeater | Self::Crosses { .. } => Some(110),
            Self::Stream(error) => error.refusal_code(),
            Self::Flue(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for HeaterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for HeaterError {}

impl From<ModelError> for HeaterError {
    fn from(error: ModelError) -> Self {
        Self::Stream(error)
    }
}

impl From<FlueError> for HeaterError {
    fn from(error: FlueError) -> Self {
        Self::Flue(error)
    }
}

/// What an exchanger did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exchanged {
    /// Whole joules, which the outlet lost and the feed has.
    pub joule: f64,
    pub feed_in_k: f64,
    pub feed_out_k: f64,
    pub outlet_in_k: f64,
    pub outlet_out_k: f64,
    /// How near the two come to each other, K, and how warm the feed is there.
    pub closest_k: f64,
    pub closest_at_k: f64,
}

/// Where the next point of a way lies, as parts of a step, and where a step is cut. FrankenSim's search for the phases of a mixture has no answer in a
/// narrow band around the temperature at which the mixture as one phase would fall apart. A point that lies there gives way to the next one here.
/// numbers: solver
const NEXT: [f64; 3] = [1.0, 0.7, 0.4];
/// numbers: solver
const CUTS: [f64; 3] = [0.5, 0.35, 0.65];
/// A step in which none of them has an answer stays straight if it is no wider than this, K. Its ends are still exact.
/// numbers: solver
const GAP_K: f64 = 1.25;

/// The first of these temperatures whose heat has an answer: J, and K.
fn answered(
    heat: &dyn Fn(f64) -> Result<f64, ModelError>,
    kelvins: [f64; 3],
) -> Result<[f64; 2], ModelError> {
    let mut found = Err(ModelError::InvalidOperation);
    for kelvin in kelvins {
        found = heat(kelvin).map(|joule| [joule, kelvin]);
        if !found.as_ref().is_err_and(unanswered) {
            break;
        }
    }
    found
}

fn unanswered(error: &ModelError) -> bool {
    matches!(error, ModelError::Gas(GasError::NoConvergence { .. }))
}

/// Points on the way down from one temperature: heat given off since, J, and K.
type Way = Vec<[f64; 2]>;

/// From `kelvin` down until `joule` have been given off. Between two points the heat runs in a straight line. With `bend_k` a step is halved until
/// that line misses its middle by no more.
fn down(
    heat: &dyn Fn(f64) -> Result<f64, ModelError>,
    kelvin: f64,
    joule: f64,
    bend_k: Option<f64>,
) -> Result<Way, HeaterError> {
    let start = heat(kelvin)?;
    let mut way = vec![[0.0, kelvin]];
    loop {
        let [given, warm] = way[way.len() - 1];
        if given >= joule {
            break;
        }
        let [held, cold] = answered(heat, NEXT.map(|part| warm - part * STEP_K))?;
        let next = start - held;
        if !next.is_finite() || next <= given {
            return Err(HeaterError::InvalidHeater);
        }
        way.push([next, cold]);
    }
    if let Some(bend_k) = bend_k {
        way = bent(heat, start, &way, bend_k)?;
    }
    let end = at(&way, joule);
    way.retain(|point| point[0] < joule);
    way.push([joule, end]);
    Ok(way)
}

/// The same way with more points where it is bent.
fn bent(
    heat: &dyn Fn(f64) -> Result<f64, ModelError>,
    start: f64,
    way: &Way,
    bend_k: f64,
) -> Result<Way, HeaterError> {
    // The points that are still to come, the next one last.
    let mut ahead: Way = way.iter().rev().copied().collect();
    let mut fine: Way = ahead.pop().into_iter().collect();
    while let Some(&[more, cold]) = ahead.last() {
        let [less, warm] = fine[fine.len() - 1];
        let found = answered(heat, CUTS.map(|part| warm + part * (cold - warm)));
        if found.as_ref().is_err_and(unanswered) && warm - cold <= GAP_K {
            fine.push([more, cold]);
            ahead.pop();
            continue;
        }
        let [held, middle] = found?;
        let given = start - held;
        if !(less < given && given < more) {
            return Err(HeaterError::InvalidHeater);
        }
        let straight = warm + (cold - warm) * (given - less) / (more - less);
        if (straight - middle).abs() > bend_k && warm - cold > bend_k {
            ahead.push([given, middle]);
        } else {
            fine.extend([[given, middle], [more, cold]]);
            ahead.pop();
        }
    }
    Ok(fine)
}

/// The temperature where this much has been given off.
fn at(way: &[[f64; 2]], joule: f64) -> f64 {
    let after = way.partition_point(|point| point[0] < joule).max(1);
    let after = after.min(way.len() - 1);
    let [[less, warm], [more, cold]] = [way[after - 1], way[after]];
    warm + (cold - warm) * (joule - less) / (more - less)
}

/// Counterflow between an outlet and the feed. `feed` and `outlet` give the heat of each stream at a temperature, J on any scale. The feed comes with
/// `feed_j` on its own scale, the outlet with `outlet_k`, and the feed leaves `approach_k` below that.
pub fn exchange(
    feed: &dyn Fn(f64) -> Result<f64, ModelError>,
    feed_j: f64,
    outlet: &dyn Fn(f64) -> Result<f64, ModelError>,
    outlet_k: f64,
    approach_k: f64,
) -> Result<Exchanged, HeaterError> {
    counterflow(feed, feed_j, outlet, outlet_k, approach_k, None)
}

/// [`exchange`] for streams that boil or condense on their way, whose heat changes its slope within a step.
pub fn exchange_boiling(
    feed: &dyn Fn(f64) -> Result<f64, ModelError>,
    feed_j: f64,
    outlet: &dyn Fn(f64) -> Result<f64, ModelError>,
    outlet_k: f64,
    approach_k: f64,
) -> Result<Exchanged, HeaterError> {
    counterflow(feed, feed_j, outlet, outlet_k, approach_k, Some(BEND_K))
}

fn counterflow(
    feed: &dyn Fn(f64) -> Result<f64, ModelError>,
    feed_j: f64,
    outlet: &dyn Fn(f64) -> Result<f64, ModelError>,
    outlet_k: f64,
    approach_k: f64,
    bend_k: Option<f64>,
) -> Result<Exchanged, HeaterError> {
    if !(feed_j.is_finite() && outlet_k.is_finite() && approach_k.is_finite()) || approach_k <= 0.0
    {
        return Err(HeaterError::InvalidHeater);
    }
    let feed_out_k = outlet_k - approach_k;
    let joule = (feed(feed_out_k)? - feed_j).round_ties_even();
    if joule.is_nan() || joule <= 0.0 {
        return Err(HeaterError::InvalidHeater);
    }
    let (cold, hot) = (
        down(feed, feed_out_k, joule, bend_k)?,
        down(outlet, outlet_k, joule, bend_k)?,
    );
    // Two broken lines come closest to each other at a corner of one of them.
    let corners = cold.iter().chain(&hot).map(|point| {
        let kelvin = at(&cold, point[0]);
        [at(&hot, point[0]) - kelvin, kelvin]
    });
    let [closest_k, closest_at_k] = corners.fold([f64::INFINITY, feed_out_k], |least, here| {
        if here[0] < least[0] { here } else { least }
    });
    if closest_k <= 0.0 {
        return Err(HeaterError::Crosses {
            kelvin: closest_at_k,
        });
    }
    Ok(Exchanged {
        joule,
        feed_in_k: cold[cold.len() - 1][1],
        feed_out_k,
        outlet_in_k: outlet_k,
        outlet_out_k: hot[hot.len() - 1][1],
        closest_k,
        closest_at_k,
    })
}

/// What a heater burned, and where the heat went.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fired {
    /// The fuel's gross heat, J.
    pub gross_j: f64,
    /// What the tubes got.
    pub given_j: f64,
    pub stack_j: f64,
    pub walls_j: f64,
    /// mol, with the dry air that came in.
    pub flue: FlueGas,
}

/// A fire that gives the tubes `given_j`. The walls lose the share `walls` of the fuel's gross heat.
pub fn fire(
    gas: &GasData,
    fuel: &Fuel,
    stack: Stack,
    walls: f64,
    air_k: f64,
    given_j: f64,
) -> Result<Fired, HeaterError> {
    if !(given_j.is_finite() && given_j >= 0.0 && (0.0..1.0).contains(&walls)) {
        return Err(HeaterError::InvalidHeater);
    }
    let each = FlueGas::new(fuel, stack.oxygen)?;
    let loss = each.loss(gas, stack.kelvin, air_k)?;
    let left = 1.0 - loss - walls;
    if left <= 0.0 {
        return Err(HeaterError::InvalidHeater);
    }
    let gross_j = given_j / left;
    Ok(Fired {
        gross_j,
        given_j,
        stack_j: gross_j * loss,
        walls_j: gross_j * walls,
        flue: FlueGas {
            carbon_dioxide: gross_j * each.carbon_dioxide,
            sulfur_dioxide: gross_j * each.sulfur_dioxide,
            water: gross_j * each.water,
            nitrogen: gross_j * each.nitrogen,
            oxygen: gross_j * each.oxygen,
            air: gross_j * each.air,
        },
    })
}
