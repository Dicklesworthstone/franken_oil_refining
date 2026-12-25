//! How wide and how tall a crude tower is, copied from towers that stand (RC-33.64).
//!
//! The source of FORL's crude tower prints neither. Three towers whose builders or owners print throughput and width carry 21.7 to 24.4 t of crude an
//! hour on each square metre: Rijeka, Pengerang and Whitegate. [`size`] gives a new tower the geometric mean of the three. Each of the three is found
//! within 5 in 100 of its width from the other two.
//!
//! A flooding law was tried first and failed as its rule was written: with the vapor of the tower of RC-33.5 it makes the three 17 to 24 in 100 wider than
//! they stand, and lets the one in Whitegate flood at four fifths of what it carried. With the vapor of the tower on Leona crude it comes within 9 in
//! 100 of all three, and gives that tower itself 5.8 m where the copy says 5.9. That was seen after the answers, so the copy stands.
//! `tests/tower_width.rs` holds the law, the copy and the judgment.
//!
//! This is a copy and no physics: another crude, other pumparounds or packings instead of trays change nothing here. A throughput outside the three is
//! refused.

use std::fmt;

/// Crude on a square metre of the tower, t/h.
/// numbers: fitted (geometric mean of Rijeka, Pengerang and Whitegate: `crude-tower/…` in tests/fixtures/plant/figures.tsv)
pub const LOAD_T_H_M2: f64 = 23.134_918_738_116_73;
/// The smallest and the largest of the three, t/h of crude.
/// numbers: published (Whitegate, Kister and others 2016; Pengerang, PETRONAS 2017, with the density of the crude of Radu and others 2022)
pub const RANGE_T_H: [f64; 2] = [295.0, 1_700.577_189_875_839];
/// Trays with two or more passes stand this far apart, m, up to a width of 20 feet, and further apart above.
/// numbers: published (table on page 24 of the slides on column design, AIChE Southwest Process Technology Conference 2016: 24 and 30 inches, 20 feet)
const DISTANCE_M: [f64; 2] = [0.609_6, 0.762];
const WIDE_M: f64 = 6.096; // numbers: published (the same table)
/// What the tower in Rijeka has above, below and between its 48 trays that they do not need, m.
/// numbers: fitted (its height of 44 m less 48 times 24 inches)
const BEYOND_THE_TRAYS_M: f64 = 14.739_2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    /// Inside.
    pub diameter_m: f64,
    pub tray_distance_m: f64,
    /// Of the shell, without what it stands on.
    pub height_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SizeError {
    /// No trays, or a throughput that is not a positive number.
    InvalidTower,
    /// More or less crude than any of the three towers carries, t/h.
    OutsideRange { crude_t_h: f64 },
}

impl SizeError {
    pub fn refusal_code(&self) -> u16 {
        match self {
            Self::InvalidTower => 110,
            Self::OutsideRange { .. } => 106,
        }
    }
}

impl fmt::Display for SizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SizeError {}

/// The size of a crude tower with `trays` trays for `crude_t_h` tonnes of crude an hour.
pub fn size(crude_t_h: f64, trays: usize) -> Result<Size, SizeError> {
    if trays == 0 || !crude_t_h.is_finite() || crude_t_h <= 0.0 {
        return Err(SizeError::InvalidTower);
    }
    let [least, most] = RANGE_T_H;
    if !(least..=most).contains(&crude_t_h) {
        return Err(SizeError::OutsideRange { crude_t_h });
    }
    let diameter_m = (4.0 * crude_t_h / LOAD_T_H_M2 / std::f64::consts::PI).sqrt(); // numbers: exact
    let tray_distance_m = DISTANCE_M[usize::from(diameter_m > WIDE_M)];
    Ok(Size {
        diameter_m,
        tray_distance_m,
        height_m: trays as f64 * tray_distance_m + BEYOND_THE_TRAYS_M,
    })
}
