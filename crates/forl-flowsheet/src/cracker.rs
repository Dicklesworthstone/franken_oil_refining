//! What a catalytic cracker makes of a raw gas oil, element by element (RC-33.58).
//!
//! [`divide`] gives gas and coke what was measured, and the liquids get what is left. The numbers were set on one plant and held against feeds of two other
//! laboratories, foretold before those were read. `tests/cracker_products.rs` has the scores.
//!
//! - **Sulfur.** Where a raw gas oil's sulfur goes was foretold for Gulf's riser within 2.6 in 100 of it, where 8 were allowed, and for an older pilot plant
//!   within 3.2. The coke's part of it, 3.25 from a laboratory bed, failed against chimneys of commercial crackers (`tests/cracker_chimney.rs`). [`SULFUR`]
//!   holds the average of the plants since.
//! - **Hydrogen in the liquids** comes out within 0.34 wt% of what a laboratory measured on three feeds, where 0.4 were allowed.
//!
//! **What this cannot do.** It is for a gas oil that was not hydrotreated: such a treatment leaves the sulfur that cracks worst, and then only 19 in 100 become
//! hydrogen sulfide. It does not say how the cycle oils' sulfur divides between the light and the heavy one. The plant's own contents miss Petro-Canada's by
//! half and by four fifths. It does not say how much is converted either.

use crate::coker::{Elements, GasPart, gas};
use forl_unitops::network::published::ModelError;

pub mod heat;
pub mod kernel;
pub mod regenerator;

/// In 100 of the sulfur that the feed brings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SulfurShares {
    pub hydrogen_sulfide: f64,
    pub gasoline: f64,
    /// The light and the heavy one together.
    pub cycle_oils: f64,
    pub coke: f64,
}

/// Gasoline and cycle oils as measured in an industrial cracker, coke as the geometric mean of four crackers, and hydrogen sulfide the rest.
///
/// The four put 2.5, 4.2, 5 and 6.7 in 100 into their flue gas, so one plant's chimney may well be off by half. The first plant's own sheet holds a fifth
/// more sulfur in its products than in its feed. That is why the coke's share comes from elsewhere and why the hydrogen sulfide is not the plant's.
/// numbers: published (Pashikanti 2011, PDF pages 206 to 208; US 4,153,535; US 3,997,430; Becker and others 1997)
pub const SULFUR: SulfurShares = SulfurShares {
    hydrogen_sulfide: 41.164,
    gasoline: 4.612,
    cycle_oils: 49.884,
    coke: 4.34,
};

/// In 100 of the feed's nitrogen, by what the plant's liquids do not hold. The fourteen feeds of the laboratory left 70 to 89 there, so this may be too much.
/// numbers: published (Pashikanti 2011, PDF page 206)
pub const NITROGEN_IN_COKE: f64 = 98.13;

/// Wt%, the median of 35 dated runs. numbers: published (Stratiev and others 2023, Table S12)
pub const COKE_HYDROGEN: f64 = 6.1;

/// The gas without its hydrogen sulfide, dry gas and LPG of the same plant together: hydrogen, methane, ethane, ethylene, propane, propylene, butanes,
/// butenes and pentenes. What came over with the catalyst from the regenerator is left out.
/// numbers: published (Pashikanti 2011, PDF pages 207 and 208)
pub const GASES: [GasPart; 9] = [
    gas(0, 2, 10.77),
    gas(1, 4, 9.84),
    gas(2, 6, 4.73),
    gas(2, 4, 4.77),
    gas(3, 8, 9.42),
    gas(3, 6, 28.98),
    gas(4, 10, 15.87),
    gas(4, 8, 15.45),
    gas(5, 10, 0.17),
];

/// Parts by weight in any unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Yields {
    /// With its hydrogen sulfide.
    pub gas: f64,
    /// Gasoline and cycle oils.
    pub liquids: f64,
    pub coke: f64,
}

/// What becomes of a gas oil.
#[derive(Clone, Debug, PartialEq)]
pub struct Products {
    /// Kilomoles of each of [`GASES`].
    pub gases: [f64; 9],
    /// Kilomoles.
    pub hydrogen_sulfide: f64,
    /// Gasoline and cycle oils together.
    pub liquids: Elements,
    /// What the regenerator burns, with the feed's metals.
    pub coke: Elements,
}

/// Gas and coke by what was measured, and the liquids by what those leave of every element. `feed` in kilograms, `grams` in a mole. `shares` are [`SULFUR`]
/// unless the caller knows better.
pub fn divide(
    feed: Elements,
    yields: &Yields,
    shares: &SulfurShares,
    grams: Elements,
) -> Result<Products, ModelError> {
    let refuse = |variable, value| ModelError::OutsideRange {
        variable,
        value,
        supported: [0.0, f64::MAX],
    };
    let parts = [yields.gas, yields.liquids, yields.coke];
    let mut given = feed.iter().chain(&parts).copied();
    if let Some(amount) = given.find(|x| !(x.is_finite() && *x >= 0.0)) {
        return Err(refuse("cracker feed or yield", amount));
    }
    let [_, _, sulfur, nitrogen, oxygen, nickel, vanadium] = feed;
    if oxygen > 0.0 {
        return Err(ModelError::OutsideRange {
            variable: "cracker feed, kg of oxygen",
            value: oxygen,
            supported: [0.0, 0.0],
        });
    }
    let whole = feed.iter().sum::<f64>() / parts.iter().sum::<f64>();

    let hydrogen_sulfide = shares.hydrogen_sulfide / 100.0 * sulfur / grams[2];
    let rest = yields.gas * whole - hydrogen_sulfide * (2.0 * grams[1] + grams[2]);
    let atoms = |gas: &GasPart| [f64::from(gas.carbon), f64::from(gas.hydrogen)];
    let each = |gas: &GasPart| {
        let [carbon, hydrogen] = atoms(gas);
        carbon * grams[0] + hydrogen * grams[1]
    };
    let together: f64 = GASES.iter().map(|gas| gas.percent * each(gas)).sum();
    let gases = GASES.map(|gas| gas.percent * rest / together);

    let bound = COKE_HYDROGEN / 100.0 * yields.coke * whole;
    let held = [
        shares.coke / 100.0 * sulfur,
        NITROGEN_IN_COKE / 100.0 * nitrogen,
    ];
    let carbon = yields.coke * whole - bound - held[0] - held[1] - nickel - vanadium;
    let coke = [carbon, bound, held[0], held[1], 0.0, nickel, vanadium];

    let mut left: Elements = std::array::from_fn(|i| feed[i] - coke[i]);
    for (part, kmol) in GASES.iter().zip(&gases) {
        let [carbon, hydrogen] = atoms(part);
        left[0] -= carbon * grams[0] * kmol;
        left[1] -= hydrogen * grams[1] * kmol;
    }
    left[1] -= 2.0 * grams[1] * hydrogen_sulfide;
    left[2] -= grams[2] * hydrogen_sulfide;
    // The metals went with the coke.
    left[4..].fill(0.0);

    let mut all = left.iter().chain(&coke).chain(&gases).copied();
    match all.find(|amount| amount.is_nan() || *amount < 0.0) {
        Some(amount) => Err(refuse("what gas and coke leave of an element", amount)),
        None => Ok(Products {
            gases,
            hydrogen_sulfide,
            liquids: left,
            coke,
        }),
    }
}
