//! ASTM D1160 distillations as true boiling points, and back.
//!
//! D1160 boils an oil under vacuum with little fractionation and prints its temperatures as if at one atmosphere. Edmister and Okamoto's curves tell how
//! much wider the true boiling curve is at 10 mm Hg. Their equations are Riazi's (Characterization and Properties of Petroleum Fractions, 2005, eq. 3.34),
//! read in the program pychemqt. From 50 vol% on, both curves are the same.
//!
//! The equations give the distance between two neighbouring points of the true curve. So the point at 10% is counted from the true point at 30%, which gives
//! the book's table 3.13. The printed equation counts it from the D1160 point at 30% and comes out about 4 K higher.

use crate::vacuum::Vacuum;

/// The shares between which the equations give distances.
pub const SHARES: [f64; 4] = [0.0, 0.1, 0.3, 0.5];
/// Of the distillation that the equations describe, mm Hg.
const PRESSURE: f64 = 10.0;
/// Where the curve for the first tenth ends, K: 120 °F. Beyond it the true curve stays as much wider as there.
const END_K: f64 = 120.0 / 1.8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum D1160Error {
    /// A temperature that is not above the one before.
    Unordered { point: usize },
    /// Not finite, or not above absolute zero.
    OutsideRange { point: usize },
    /// Two true boiling points so close together that no D1160 distillation belongs to them.
    TooNarrow { point: usize },
}

impl D1160Error {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Unordered { .. } => Some(105),
            _ => None,
        }
    }
}

impl std::fmt::Display for D1160Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for D1160Error {}

/// What a true boiling point lies above the D1160 temperature at each of [`SHARES`], in K at 10 mm Hg.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Correction([f64; 4]);

impl Correction {
    /// From the D1160 temperatures at [`SHARES`], K at one atmosphere.
    pub fn of_d1160(kelvin: [f64; 4]) -> Result<Self, D1160Error> {
        let printed = at_ten(kelvin)?;
        let mut boils = printed;
        for i in (0..3).rev() {
            boils[i] = boils[i + 1] - wider(i, printed[i + 1] - printed[i]);
        }
        Ok(Self(std::array::from_fn(|i| boils[i] - printed[i])))
    }

    /// From the true boiling points at [`SHARES`], K at one atmosphere.
    pub fn of_true(kelvin: [f64; 4]) -> Result<Self, D1160Error> {
        let boils = at_ten(kelvin)?;
        let mut printed = boils;
        for i in (0..3).rev() {
            let distance = boils[i + 1] - boils[i];
            if distance < wider(i, 0.0) {
                return Err(D1160Error::TooNarrow { point: i });
            }
            // `wider` rises, and adds or takes less than its argument once.
            let [mut low, mut high] = [0.0, 2.0 * distance + 1.0];
            for _ in 0..60 {
                let middle = 0.5 * (low + high);
                if wider(i, middle) < distance {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            printed[i] = printed[i + 1] - 0.5 * (low + high);
        }
        Ok(Self(std::array::from_fn(|i| boils[i] - printed[i])))
    }

    /// In K at 10 mm Hg, at [`SHARES`].
    pub fn at_shares(&self) -> [f64; 4] {
        self.0
    }

    /// Between [`SHARES`] in straight lines, and nothing above the last.
    fn at(&self, share: f64) -> f64 {
        for i in 1..SHARES.len() {
            if share < SHARES[i] {
                let part = (share - SHARES[i - 1]) / (SHARES[i] - SHARES[i - 1]);
                return self.0[i - 1] + (self.0[i] - self.0[i - 1]) * part.max(0.0);
            }
        }
        0.0
    }

    /// The true boiling point for a D1160 temperature at a share, both in K at one atmosphere.
    pub fn to_true(&self, kelvin: f64, share: f64) -> f64 {
        let law = Vacuum::at(PRESSURE);
        law.normal_boiling(law.boiling(kelvin) + self.at(share))
    }

    /// The D1160 temperature for a true boiling point at a share, both in K at one atmosphere.
    pub fn to_d1160(&self, kelvin: f64, share: f64) -> f64 {
        let law = Vacuum::at(PRESSURE);
        law.normal_boiling(law.boiling(kelvin) - self.at(share))
    }
}

fn at_ten(kelvin: [f64; 4]) -> Result<[f64; 4], D1160Error> {
    for (point, value) in kelvin.iter().enumerate() {
        if !(value.is_finite() && *value > 0.0) {
            return Err(D1160Error::OutsideRange { point });
        }
        if point > 0 && *value <= kelvin[point - 1] {
            return Err(D1160Error::Unordered { point });
        }
    }
    let law = Vacuum::at(PRESSURE);
    Ok(kelvin.map(|k| law.boiling(k)))
}

/// Distance between two neighbours of [`SHARES`] on the true curve, from their distance on the D1160 curve. K at 10 mm Hg.
fn wider(first: usize, distance: f64) -> f64 {
    if first > 0 {
        return 0.3 + distance * (1.2775 + distance * (-5.539e-3 + distance * 2.7486e-5));
    }
    let law = |d: f64| d * (2.2566 + d * (-266.2e-4 + d * 1.4093e-4));
    if distance > END_K {
        distance + law(END_K) - END_K
    } else {
        law(distance)
    }
}
