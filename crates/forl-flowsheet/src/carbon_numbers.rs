//! Three measured totals of a naphtha, spread over carbon numbers (RC-33.49).
//!
//! A reformer works with paraffins, naphthenes and aromatics of each number of carbon atoms. An analysis usually gives three totals and a boiling curve.
//! [`spread`] fills the gap with boiling points alone:
//!
//! - **Tiles.** Each carbon number of a family owns the temperatures from the highest-boiling member of the group below it to its own highest-boiling member.
//! - **Both sums hold.** The families share every slice of the boiling curve so that each total and the curve are met. Nothing but paraffins boils below
//!   pentane, and no aromatic below hexane. Where several families boil, they share each slice in the same proportion.
//!
//! **It misses.** At the one naphtha with a whole curve that did not choose the rule, 17.3 in 100 of the weight stand at the wrong carbon number, and at the
//! three that did, 8.6 to 10.1. Most of it is told too heavy: the normal paraffin boils exactly where its tile ends. On 24 commercial solvents, of which only
//! the grade's range is printed, it is 23.4. Ten were allowed (`tests/carbon_numbers.rs`, docs/twin.md). The totals must be measured: none of this tells
//! how much paraffin there is (RC-33.48).

use std::fmt;

const ZERO_C: f64 = 273.15;
/// The carbon numbers of a [`Spread`], in its order. The last one holds everything heavier.
pub const CARBONS: [usize; 9] = [5, 6, 7, 8, 9, 10, 11, 12, 13];
/// Where the tiles of five to twelve carbon atoms end, in °C: the normal paraffins, and the highest-boiling rings that have six or five carbon atoms in the
/// ring. The last tile has no end.
const ENDS_C: [[f64; 8]; 3] = [
    // numbers: published (boiling points of the CRC Handbook in the Python package chemicals 1.5.2)
    [36.1, 68.7, 98.4, 125.6, 150.8, 174.1, 195.9, 216.3],
    // numbers: published (boiling points of the CRC Handbook in the Python package chemicals 1.5.2)
    [49.2, 80.7, 103.5, 131.8, 156.7, 180.9, 206.0, 225.0],
    // An aromatic has six carbon atoms at least, so the first tile is empty. numbers: published (the same table)
    [
        f64::NEG_INFINITY,
        80.08,
        110.6,
        144.4,
        176.0,
        205.0,
        232.0,
        268.0,
    ],
];
/// A cut that ends higher holds groups for which there is no tile.
const LAST_C: f64 = 240.0; // numbers: invented

/// What the analysis gives, on any one scale of weight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Totals {
    pub paraffins: f64,
    pub naphthenes: f64,
    pub aromatics: f64,
}

/// Weight by carbon number, in the order of [`CARBONS`] and on the scale of the totals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub paraffins: [f64; 9],
    pub naphthenes: [f64; 9],
    pub aromatics: [f64; 9],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpreadError {
    /// Fewer than two points, shares that do not rise from 0 to 1, a temperature that falls, a total below zero, nothing at all, or a part that ends before
    /// it begins.
    InvalidOperation,
    /// The cut ends above 240 °C.
    TooHeavy,
    /// More naphthenes than boil above pentane, or more aromatics than boil above hexane. The analysis and the curve belong to different naphthas.
    NoSuchNaphtha,
}

impl SpreadError {
    pub fn refusal_code(&self) -> u16 {
        match self {
            Self::InvalidOperation => 110,
            Self::TooHeavy | Self::NoSuchNaphtha => 106,
        }
    }
}

impl fmt::Display for SpreadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SpreadError {}

/// The share that has boiled at a temperature.
fn boiled(curve: &[[f64; 2]], kelvin: f64) -> f64 {
    let last = curve.iter().rposition(|point| point[1] <= kelvin);
    match last {
        None => 0.0,
        Some(i) if i + 1 == curve.len() => 1.0,
        Some(i) => {
            let [[from, cold], [to, warm]] = [curve[i], curve[i + 1]];
            from + (to - from) * (kelvin - cold) / (warm - cold)
        }
    }
}

/// `curve` holds the shares of the weight that have boiled, from 0 to 1, each with its true boiling point in K.
pub fn spread(curve: &[[f64; 2]], totals: Totals) -> Result<Spread, SpreadError> {
    spread_between(curve, totals, [0.0, f64::INFINITY])
}

/// The part of a [`spread`] that boils between two temperatures, K. Parts that meet add up to the whole.
pub fn spread_between(
    curve: &[[f64; 2]],
    totals: Totals,
    kelvin: [f64; 2],
) -> Result<Spread, SpreadError> {
    let given = [totals.paraffins, totals.naphthenes, totals.aromatics];
    let all: f64 = given.iter().sum();
    let positive = given.iter().all(|total| *total >= 0.0) && all.is_finite() && all > 0.0;
    let rises = curve
        .windows(2)
        .all(|pair| pair[0][0] < pair[1][0] && pair[0][1] <= pair[1][1]);
    let (Some(first), Some(last)) = (curve.first(), curve.last()) else {
        return Err(SpreadError::InvalidOperation);
    };
    let whole = first[0] == 0.0 && last[0] == 1.0 && first[1] > 0.0 && last[1].is_finite();
    if !(positive && rises && whole && kelvin[0] <= kelvin[1]) {
        return Err(SpreadError::InvalidOperation);
    }
    if last[1] > LAST_C + ZERO_C {
        return Err(SpreadError::TooHeavy);
    }
    let [_, naphthenes, aromatics] = given.map(|total| total / all);
    // Rings begin where the open chain with as many carbon atoms boils: naphthenes at pentane, aromatics at hexane.
    let starts = [ENDS_C[0][0], ENDS_C[0][1]].map(|c| boiled(curve, c + ZERO_C));
    let zones = [starts[0], starts[1] - starts[0], 1.0 - starts[1]];
    let others = zones[1] + zones[2] - aromatics;
    if aromatics > zones[2] || naphthenes > others {
        return Err(SpreadError::NoSuchNaphtha);
    }
    let part = |some: f64, of: f64| if some > 0.0 { some / of } else { 0.0 };
    let aromatic = part(aromatics, zones[2]);
    let ring = part(naphthenes, others);
    // Each family's part of every slice, below pentane, up to hexane and above it.
    let parts = [
        [1.0, 1.0 - ring, (1.0 - ring) * (1.0 - aromatic)],
        [0.0, ring, ring * (1.0 - aromatic)],
        [0.0, 0.0, aromatic],
    ];
    let [from, to] = kelvin.map(|k| boiled(curve, k));
    let mut families = [[0.0; 9]; 3];
    for ((family, part), ends) in families.iter_mut().zip(parts).zip(ENDS_C) {
        let below = |share: f64| {
            part[0] * share.min(starts[0])
                + part[1] * (share.min(starts[1]) - starts[0]).max(0.0)
                + part[2] * (share - starts[1]).max(0.0)
        };
        let mut before = below(from);
        let tiles = ends.map(|c| boiled(curve, c + ZERO_C));
        for (weight, share) in family.iter_mut().zip(tiles.into_iter().chain([1.0])) {
            let up_to = below(share.clamp(from, to));
            *weight = (up_to - before) * all;
            before = up_to;
        }
    }
    let [paraffins, naphthenes, aromatics] = families;
    Ok(Spread {
        paraffins,
        naphthenes,
        aromatics,
    })
}
