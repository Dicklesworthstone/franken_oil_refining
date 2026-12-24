//! What a delayed coker makes of a residue, element by element (RC-33.56, RC-33.57).
//!
//! [`divide`] gives coke and gas what the same laboratory measured on eight residues, and the liquids get what is left. So nothing is lost, and the hydrogen
//! in the liquids follows from everything else. **It comes out too low.** Foretold blind for a new residue it was 11.6 wt% where the liquids' densities say
//! 12.4, and it is too low in four runs of another pilot plant as well, by 0.7 as a root mean square. `tests/coker_unit.rs` has the scores. The feed's
//! hydrogen times 1.22 is a better guess for the new residue, and closes no books.
//!
//! # Sulfur
//!
//! The University of Tulsa coked eight vacuum residues in its pilot plant and measured the sulfur of every product. Its final report shows the shares as
//! charts, and `scripts/plant/read_coker_charts.py` reads them from the drawing. [`SULFUR`] is the average of the eight.
//!
//! **Nothing here foretells one residue.** Neither the feed's carbon residue nor the project's own lines of 2002 order the eight, whose coke holds
//! between 15 and 49 in 100 of the sulfur. Whoever uses [`SULFUR`] shows [`SCATTER`] with it. `tests/coker_residues.rs` has the forecasts that failed.

pub mod kernel;

use forl_unitops::coker::{CokeCompositionCard, CokerYieldsWtPct};
use forl_unitops::network::published::ModelError;

/// In 100 of the sulfur that the feed brings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SulfurShares {
    pub coke: f64,
    pub liquid: f64,
    /// With the little that the pilot plant's water held.
    pub gas: f64,
}

/// The average of eight residues, each the average of its 5 to 26 runs at 900 and 930 °F and at 15 and 40 psig, brought to a sum of 100.
/// numbers: published (Volk and Wisecarver 2005, charts on pp. 250 to 256)
pub const SULFUR: SulfurShares = SulfurShares {
    coke: 30.68,
    liquid: 38.66,
    gas: 30.66,
};

/// How far the eight lie from their average, as a standard deviation. numbers: published (Volk and Wisecarver 2005, charts on pp. 250 to 256)
pub const SCATTER: SulfurShares = SulfurShares {
    coke: 9.9,
    liquid: 5.8,
    gas: 5.9,
};

/// What the average of seven misses the eighth by, as a root mean square over the three products and all eight.
/// numbers: published (Volk and Wisecarver 2005, charts on pp. 250 to 256)
pub const MISS: f64 = 8.5;

/// One gas of a mixture: its atoms, and its molecules in 100 of the mixture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GasPart {
    pub carbon: u16,
    pub hydrogen: u16,
    pub percent: f64,
}

pub(crate) const fn gas(carbon: u16, hydrogen: u16, percent: f64) -> GasPart {
    GasPart {
        carbon,
        hydrogen,
        percent,
    }
}

/// The gas without its hydrogen sulfide, the average of the same eight residues: hydrogen, methane, ethane, propane, butanes, pentanes, what is heavier, and
/// ethylene to pentenes. The report names the groups. That the last one is propylene and the one before it hexane is chosen here.
/// numbers: published (Volk and Wisecarver 2005, charts on pp. 267 to 274)
pub const GASES: [GasPart; 8] = [
    gas(0, 2, 13.36),
    gas(1, 4, 33.77),
    gas(2, 6, 8.75),
    gas(3, 8, 8.10),
    gas(4, 10, 5.19),
    gas(5, 12, 2.34),
    gas(6, 14, 2.91),
    gas(3, 6, 14.16),
];

/// Specific gravity of the naphtha and of all liquid behind it, diesel and gas oil together. numbers: published (US 6,673,234, average of four runs)
pub const GRAVITY: [f64; 2] = [0.738, 0.909];

/// The naphtha's sulfur in wt% as a part of what the liquid behind it holds. numbers: published (US 6,673,234, average of four runs)
pub const NAPHTHA_SULFUR: f64 = 0.111;

/// Hydrogen in an oil that was not cracked, wt%. numbers: published (National Bureau of Standards, Miscellaneous Publication 97, 1929)
pub(crate) fn hydrogen(gravity: f64) -> f64 {
    26.0 - 15.0 * gravity
}

/// Kilograms of carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium.
pub type Elements = [f64; 7];

/// What becomes of a residue.
#[derive(Clone, Debug, PartialEq)]
pub struct Products {
    pub coke: Elements,
    /// Kilomoles of each of [`GASES`].
    pub gases: [f64; 8],
    /// Kilomoles.
    pub hydrogen_sulfide: f64,
    pub naphtha: Elements,
    /// Diesel and gas oil.
    pub gas_oil: Elements,
    /// How much more hydrogen the liquids hold than oils of [`GRAVITY`] would, wt%.
    pub shift: f64,
}

impl Products {
    /// The gas in kilograms. `grams` in a mole, in the same order.
    pub fn gas(&self, grams: Elements) -> Elements {
        let atoms = |of: fn(&GasPart) -> u16| -> f64 {
            let each = GASES.iter().zip(&self.gases);
            each.map(|(gas, kmol)| f64::from(of(gas)) * kmol).sum()
        };
        let hydrogen = atoms(|gas| gas.hydrogen) + 2.0 * self.hydrogen_sulfide;
        let mut held = [0.0; 7];
        held[0] = atoms(|gas| gas.carbon) * grams[0];
        held[1] = hydrogen * grams[1];
        held[2] = self.hydrogen_sulfide * grams[2];
        held
    }
}

/// Coke and gas by what was measured on eight residues, and the liquids by what those leave of every element. `feed` in kilograms, `grams` in a mole.
///
/// Coke gets all metals, its parts of sulfur and nitrogen, and carbon and hydrogen in one proportion. Gas gets its part of the sulfur as hydrogen sulfide and
/// no nitrogen. The two liquids get the hydrogen that oils of their gravities would hold, moved alike until all is given out. How their nitrogen divides was
/// measured nowhere: it goes like their sulfur.
pub fn divide(
    feed: Elements,
    yields: &CokerYieldsWtPct,
    grams: Elements,
) -> Result<Products, ModelError> {
    let refuse = |variable, value| ModelError::OutsideRange {
        variable,
        value,
        supported: [0.0, f64::MAX],
    };
    if let Some(kg) = feed.iter().find(|kg| !(kg.is_finite() && **kg >= 0.0)) {
        return Err(refuse("coker feed, kg of an element", *kg));
    }
    let [_, _, sulfur, nitrogen, oxygen, nickel, vanadium] = feed;
    if oxygen > 0.0 {
        return Err(ModelError::OutsideRange {
            variable: "coker feed, kg of oxygen",
            value: oxygen,
            supported: [0.0, 0.0],
        });
    }
    let whole: f64 = feed.iter().sum();
    let weight = |percent: f64| percent / 100.0 * whole;
    let card = CokeCompositionCard::default();

    let held = [
        SULFUR.coke / 100.0 * sulfur,
        card.nitrogen_to_coke_frac * nitrogen,
    ];
    let rest = weight(yields.coke) - held[0] - held[1] - nickel - vanadium;
    let bound = card.atomic_h_to_c * grams[1];
    let bound = rest * bound / (grams[0] + bound);
    let coke = [rest - bound, bound, held[0], held[1], 0.0, nickel, vanadium];

    let hydrogen_sulfide = SULFUR.gas / 100.0 * sulfur / grams[2];
    let rest = weight(yields.gas) - hydrogen_sulfide * (2.0 * grams[1] + grams[2]);
    let each =
        |gas: &GasPart| f64::from(gas.carbon) * grams[0] + f64::from(gas.hydrogen) * grams[1];
    let together: f64 = GASES.iter().map(|gas| gas.percent * each(gas)).sum();
    let mut products = Products {
        coke,
        gases: GASES.map(|gas| gas.percent * rest / together),
        hydrogen_sulfide,
        naphtha: [0.0; 7],
        gas_oil: [0.0; 7],
        shift: 0.0,
    };

    let gas = products.gas(grams);
    let left: Elements = std::array::from_fn(|i| feed[i] - coke[i] - gas[i]);
    let kg = [weight(yields.naphtha), weight(yields.gas_oil)];
    let both = kg[0] + kg[1];
    let [light, heavy] = GRAVITY.map(hydrogen);
    let shift = 100.0 * left[1] / both - (kg[0] * light + kg[1] * heavy) / both;
    // The naphtha's part of what the liquids hold of sulfur or nitrogen.
    let part = NAPHTHA_SULFUR * kg[0] / (NAPHTHA_SULFUR * kg[0] + kg[1]);
    let [h, s, n] = [
        (light + shift) / 100.0 * kg[0],
        part * left[2],
        part * left[3],
    ];
    products.naphtha = [kg[0] - h - s - n, h, s, n, 0.0, 0.0, 0.0];
    products.gas_oil = std::array::from_fn(|i| {
        if i < 4 {
            left[i] - products.naphtha[i]
        } else {
            0.0
        }
    });
    products.shift = shift;

    let all = [&products.coke, &products.naphtha, &products.gas_oil];
    let all = all.into_iter().flatten().chain(&products.gases);
    let impossible = all.copied().find(|amount| amount.is_nan() || *amount < 0.0);
    match impossible {
        Some(amount) => Err(refuse("what coke and gas leave of an element", amount)),
        None => Ok(products),
    }
}
