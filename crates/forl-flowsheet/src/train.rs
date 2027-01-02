//! A preheat train: the crude takes up heat from what leaves the towers, before its heater warms it the rest of the way (RC-33.63).
//!
//! Every exchanger is a counterflow exchanger with the same number of transfer units: its conductance over the smaller of the two heat capacity rates.
//! With constant rates this is the textbook's law. An oil takes more heat per kelvin the hotter it is, so an exchanger is counted in pieces, and its
//! rates are the means over its length.
//!
//! [`UNITS`] is one number for all exchangers and was set on one refinery. `tests/preheat_train.rs` shows what it is worth: a first number, set on
//! another refinery, failed there by 88 K, and this one misses the heater's inlet of a third by 19 K.
//!
//! Water in the crude warms with it. Dirt that grows over months, pressure drop, heat lost to the air and oil that boils inside an exchanger are not in
//! here.

use forl_unitops::crude::cuts::{HEAT_RANGE_K, heat};
use forl_unitops::network::tube::mean_difference;

/// Transfer units of every exchanger.
/// numbers: fitted (the heater's inlet of 253 °C at Suez Oil Petroleum Company in Abo-mousa and others 2023, with their arrangement and hot streams)
pub const UNITS: f64 = 1.273_880_127_364_649_2;
/// Pieces of an exchanger, equal in heat.
const PIECES: usize = 16; // numbers: solver
/// Halvings of the range in which an exchanger's heat lies.
const HALVINGS: usize = 60; // numbers: solver
/// Rounds through the train. Each hands the hot streams on to their next exchanger.
const ROUNDS: usize = 500; // numbers: solver
/// The train has settled when no hot stream's outlet moves by more than this, K.
const STILL_K: f64 = 1e-10; // numbers: solver

/// Heat that a kilogram of liquid water takes for a kelvin, J. At 126 °C it then holds as much as the steam tables say, and at 230 °C 2 % less.
/// numbers: published (IAPWS-IF97, water on its boiling line)
const WATER_J_KG_K: f64 = 4_200.0;

/// What a stream carries in an hour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carrier {
    /// Heat capacity rate at 0 °C, J/(h K).
    rate: f64,
    /// By how much it grows with each kelvin, J/(h K²).
    growth: f64,
    /// Where this holds.
    range_k: [f64; 2],
}

impl Carrier {
    /// The same heat capacity rate at all temperatures, J/(h K), as plants print it.
    pub const fn constant(rate: f64) -> Self {
        Self {
            rate,
            growth: 0.0,
            range_k: [0.0, f64::MAX],
        }
    }

    /// A liquid oil from the kg/h and the specific gravity of its cuts. In the Bureau of Standards' law the heat capacity is a straight line.
    pub fn oil(kg_h: &[f64], gravity: &[f64]) -> Self {
        let [low, high] = HEAT_RANGE_K;
        let slope = |kelvin: f64| -> f64 {
            let one = |(m, &g): (&f64, &f64)| m * heat(kelvin, g).liquid_slope;
            kg_h.iter().zip(gravity).map(one).sum()
        };
        Self {
            rate: slope(low),
            growth: (slope(high) - slope(low)) / (high - low),
            range_k: HEAT_RANGE_K,
        }
    }

    /// Liquid water, kg/h.
    pub fn water(kg_h: f64) -> Self {
        Self {
            rate: WATER_J_KG_K * kg_h,
            growth: 0.0,
            range_k: HEAT_RANGE_K,
        }
    }

    /// The same stream with so much liquid water in it, kg/h.
    #[must_use]
    pub fn with_water(self, kg_h: f64) -> Self {
        Self {
            rate: self.rate + WATER_J_KG_K * kg_h,
            ..self
        }
    }

    /// A share of the same stream.
    #[must_use]
    pub fn share(self, share: f64) -> Self {
        Self {
            rate: self.rate * share,
            growth: self.growth * share,
            ..self
        }
    }

    /// Heat content above 0 °C, J/h.
    pub fn joule_h(self, kelvin: f64) -> f64 {
        let above = kelvin - HEAT_RANGE_K[0];
        above * (self.rate + 0.5 * self.growth * above)
    }

    /// The temperature at which the stream carries this much.
    pub fn kelvin(self, joule_h: f64) -> f64 {
        let root = (self.rate * self.rate + 2.0 * self.growth * joule_h).sqrt();
        HEAT_RANGE_K[0] + 2.0 * joule_h / (self.rate + root)
    }

    fn check(self, kelvin: f64) -> Result<(), TrainError> {
        let [low, high] = self.range_k;
        if (low..=high).contains(&kelvin) {
            Ok(())
        } else {
            Err(TrainError::OutsideRange { kelvin })
        }
    }

    fn sound(self) -> bool {
        self.rate.is_finite() && self.rate > 0.0 && self.growth.is_finite() && self.growth >= 0.0
    }
}

/// With what temperature a hot stream enters an exchanger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Enters {
    At(f64),
    /// As it leaves the exchanger with this number. They are counted from zero in the order of the parts, the branches and each branch's exchangers.
    After(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exchanger {
    pub hot: Carrier,
    pub enters: Enters,
    pub crude: Carrier,
    /// The most that the hot stream may lose here, J/h. A pumparound has to come back to its tray as warm as the tower wants it, so part of it goes
    /// around the exchanger.
    pub most_j_h: Option<f64>,
}

/// A part of the train, in the crude's order.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// Branches side by side, each a row of exchangers. The crude mixes behind them.
    Branches(Vec<Vec<Exchanger>>),
    /// A desalter or a drum changes the crude's temperature by this much, K.
    Vessel(f64),
}

/// What an exchanger did. Both temperatures of a stream are the same if the hot stream came no warmer than the crude.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Passed {
    pub hot_in_k: f64,
    pub hot_out_k: f64,
    pub crude_in_k: f64,
    pub crude_out_k: f64,
    /// Whole joules in an hour, which the hot stream lost and the crude has.
    pub joule_h: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Warmed {
    /// The crude behind the last part.
    pub kelvin: f64,
    pub exchangers: Vec<Passed>,
    /// The crude behind each part.
    pub behind_k: Vec<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrainError {
    /// A rate that is not positive, a part without an exchanger, or a hot stream that never entered the train.
    InvalidTrain,
    /// Outside the range in which an oil's heat is known.
    OutsideRange {
        kelvin: f64,
    },
    NoConvergence,
}

impl TrainError {
    pub fn refusal_code(&self) -> u16 {
        match self {
            Self::InvalidTrain => 110,
            Self::OutsideRange { .. } => 106,
            Self::NoConvergence => 107,
        }
    }
}

plain_error!(TrainError);

/// Transfer units that it takes to pass `joule_h`. Infinite if the hot stream would leave colder than the crude at the same place.
fn units(hot: Carrier, crude: Carrier, [hot_k, crude_k]: [f64; 2], joule_h: f64) -> f64 {
    let (hot_j, crude_j) = (hot.joule_h(hot_k), crude.joule_h(crude_k) + joule_h);
    let piece = joule_h / PIECES as f64;
    // From the hot end to the cold one.
    let warm = crude.kelvin(crude_j);
    let (mut out, mut cold) = (hot_k, warm);
    let mut conductance = 0.0;
    for i in 1..=PIECES {
        let before = out - cold;
        let taken = piece * i as f64;
        out = hot.kelvin(hot_j - taken);
        cold = crude.kelvin(crude_j - taken);
        let after = out - cold;
        if before <= 0.0 || after <= 0.0 {
            return f64::INFINITY;
        }
        conductance += piece / mean_difference([before, after]);
    }
    conductance * (hot_k - out).max(warm - crude_k) / joule_h
}

/// Heat that an exchanger with `wanted` transfer units passes from a hot stream to the crude, J/h, from the temperatures with which they enter.
/// Heat never runs backwards.
pub fn passes(hot: Carrier, crude: Carrier, enter_k: [f64; 2], wanted: f64) -> f64 {
    let [hot_k, crude_k] = enter_k;
    if hot_k <= crude_k {
        return 0.0;
    }
    let most = |stream: Carrier| stream.joule_h(hot_k) - stream.joule_h(crude_k);
    let (mut low, mut high) = (0.0, most(hot).min(most(crude)));
    for _ in 0..HALVINGS {
        let middle = f64::midpoint(low, high);
        if units(hot, crude, enter_k, middle) < wanted {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// All exchangers in their order, if this is a train.
fn check(parts: &[Part], units_each: f64) -> Result<Vec<Exchanger>, TrainError> {
    let mut all = Vec::new();
    let mut sound = units_each.is_finite() && units_each > 0.0;
    for part in parts {
        match part {
            Part::Vessel(change) => sound &= change.is_finite(),
            Part::Branches(branches) => {
                sound &= !branches.is_empty() && branches.iter().all(|branch| !branch.is_empty());
                all.extend(branches.iter().flatten().copied());
            }
        }
    }
    let known = |e: &Exchanger| {
        let limit = e.most_j_h.is_none_or(|most| most >= 0.0);
        limit && e.hot.sound() && e.crude.sound()
    };
    // Every hot stream comes from outside in the end, and goes to one place only.
    let comes = |first: &Exchanger| {
        let mut enters = first.enters;
        for _ in 0..=all.len() {
            match enters {
                Enters::At(kelvin) => return kelvin.is_finite(),
                Enters::After(i) if i < all.len() => enters = all[i].enters,
                Enters::After(_) => return false,
            }
        }
        false
    };
    let once = |i: usize| all.iter().filter(|e| e.enters == Enters::After(i)).count() <= 1;
    sound &= !all.is_empty() && all.iter().all(|e| known(e) && comes(e));
    if sound && (0..all.len()).all(once) {
        Ok(all)
    } else {
        Err(TrainError::InvalidTrain)
    }
}

/// Goes through the train once. `left` says how hot each hot stream left its exchanger in the round before, and `heat` what an exchanger passes.
fn walk(
    crude_k: f64,
    parts: &[Part],
    left: &[f64],
    heat: impl Fn(usize, &Exchanger, [f64; 2]) -> f64,
) -> Result<Warmed, TrainError> {
    let mut kelvin = crude_k;
    let mut exchangers = Vec::with_capacity(left.len());
    let mut behind_k = Vec::with_capacity(parts.len());
    for part in parts {
        match part {
            Part::Vessel(change) => kelvin += change,
            Part::Branches(branches) => {
                let (mut together, mut joule_h) = (Carrier::constant(0.0), 0.0);
                let mut alone = kelvin;
                for branch in branches {
                    let mut here = kelvin;
                    for e in branch {
                        let hot_k = match e.enters {
                            Enters::At(kelvin) => kelvin,
                            Enters::After(i) => left[i],
                        };
                        e.hot.check(hot_k)?;
                        e.crude.check(here)?;
                        let passed = heat(exchangers.len(), e, [hot_k, here]);
                        let warm = |stream: Carrier, from: f64, more: f64| {
                            if more == 0.0 {
                                from
                            } else {
                                stream.kelvin(stream.joule_h(from) + more)
                            }
                        };
                        let crude_out_k = warm(e.crude, here, passed);
                        exchangers.push(Passed {
                            hot_in_k: hot_k,
                            hot_out_k: warm(e.hot, hot_k, -passed),
                            crude_in_k: here,
                            crude_out_k,
                            joule_h: passed,
                        });
                        here = crude_out_k;
                    }
                    let crude = branch[branch.len() - 1].crude;
                    together.rate += crude.rate;
                    together.growth += crude.growth;
                    joule_h += crude.joule_h(here);
                    alone = here;
                }
                kelvin = if branches.len() == 1 {
                    alone
                } else {
                    together.kelvin(joule_h)
                };
            }
        }
        behind_k.push(kelvin);
    }
    Ok(Warmed {
        kelvin,
        exchangers,
        behind_k,
    })
}

/// Warms the crude from `crude_k` through all parts, with `units_each` transfer units in every exchanger.
pub fn warm(crude_k: f64, parts: &[Part], units_each: f64) -> Result<Warmed, TrainError> {
    let all = check(parts, units_each)?;
    // At first a hot stream that has not been cooled yet is as cold as the crude, and gives nothing where it comes second.
    let mut left = vec![crude_k; all.len()];
    let law = |_: usize, e: &Exchanger, enter_k: [f64; 2]| {
        let passed = passes(e.hot, e.crude, enter_k, units_each);
        e.most_j_h.map_or(passed, |most| passed.min(most))
    };
    let leaves = |train: &Warmed| -> Vec<f64> {
        let out = train.exchangers.iter().map(|passed| passed.hot_out_k);
        out.collect()
    };
    let mut settled = None;
    for _ in 0..ROUNDS {
        let train = walk(crude_k, parts, &left, law)?;
        let now = leaves(&train);
        let still = |(a, b): (&f64, &f64)| (a - b).abs() < STILL_K;
        let done = now.iter().zip(&left).all(still);
        left = now;
        if done {
            settled = Some(train);
            break;
        }
    }
    let settled = settled.ok_or(TrainError::NoConvergence)?;
    // Whole joules come last. Rounded in every round, they could go in a circle. The heats stand now, and each round hands them one exchanger further.
    let whole = |i: usize, _: &Exchanger, _: [f64; 2]| settled.exchangers[i].joule_h.floor();
    for _ in 0..=all.len() {
        let train = walk(crude_k, parts, &left, whole)?;
        let now = leaves(&train);
        if now == left {
            return Ok(train);
        }
        left = now;
    }
    Err(TrainError::NoConvergence)
}
