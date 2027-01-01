//! Molar mass and critical point of a narrow cut, from its boiling point and its gravity: the property-method cards of §54.7 (BD-105).
//!
//! A card is a law with its constants, the cuts that it is for, and by how much it missed what was measured. Outside of its range it refuses, because its
//! exponentials would go on giving numbers. Nothing here chooses between two laws for one property: the refinery's towers take Lee and Kesler's critical
//! data of 1976 (`forl-thermo-bridge`, `petroleum::critical`), which miss the same substances by 0.90% and 4.2%.
//!
//! The law is Riazi and Daubert's of 1987 (Ind. Eng. Chem. Res. 26, 755), here for K and bar. The paper's own constants for the critical point are for °R and
//! psi. They were read in the program pychemqt and not in the paper, and `tests/bd_105.rs` holds the two sets together. For the molar mass the API Technical
//! Data Book has constants of its own (Processes 11 (2023) 426, eq. 9).

use forl_qty::det;

/// Boiling points of the cuts that the laws are for, K: 80 to 650 °F.
pub const BOILS_K: [f64; 2] = [(80.0 + 459.67) / 1.8, (650.0 + 459.67) / 1.8];
/// And their specific gravities at 60 °F. The paper's limits are not known to us. The measured hydrocarbons have 0.625 to 1.030.
pub const GRAVITY: [f64; 2] = [0.62, 1.04];

/// One property of a cut that boils at T K and has the gravity S: a · exp(b·T + c·S + d·T·S) · T^e · S^f.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropertyMethodCard {
    pub id: &'static str,
    /// Of what comes out.
    pub unit: &'static str,
    constants: [f64; 6],
    /// Root mean square of what the law misses, as a part of the measured value, over 51 hydrocarbons.
    pub misses: f64,
    /// The row of `registries/oracles.toml` with its known answers.
    pub oracle: &'static str,
}

pub const MOLAR_MASS: PropertyMethodCard = PropertyMethodCard {
    id: "riazi-daubert-1987-molar-mass@1",
    unit: "g/mol",
    constants: [42.965, 2.097e-4, -7.787_12, 2.084_76e-3, 1.260_07, 4.983_08],
    misses: 0.0425,
    oracle: "ORC-11",
};

pub const CRITICAL_TEMPERATURE: PropertyMethodCard = PropertyMethodCard {
    id: "riazi-daubert-1987-critical-temperature@1",
    unit: "K",
    constants: [
        9.5233, -9.314e-4, -0.544_442, 6.479_1e-4, 0.810_67, 0.536_91,
    ],
    misses: 0.0076,
    oracle: "ORC-11",
};

pub const CRITICAL_PRESSURE: PropertyMethodCard = PropertyMethodCard {
    id: "riazi-daubert-1987-critical-pressure@1",
    unit: "bar",
    constants: [3.1958e5, -8.505e-3, -4.8014, 5.749e-3, -0.4844, 4.0846],
    misses: 0.0435,
    oracle: "ORC-11",
};

/// A cut that a card is not for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutsideCard {
    pub card: &'static str,
    pub boils_k: f64,
    pub gravity: f64,
}

impl OutsideCard {
    pub fn refusal_code(&self) -> Option<u16> {
        Some(106)
    }

    pub fn raised_by(&self) -> &'static str {
        "forl-assay"
    }
}

impl PropertyMethodCard {
    pub fn of(&self, boils_k: f64, gravity: f64) -> Result<f64, OutsideCard> {
        let within = |value: f64, [low, high]: [f64; 2]| (low..=high).contains(&value);
        if !within(boils_k, BOILS_K) || !within(gravity, GRAVITY) {
            return Err(OutsideCard {
                card: self.id,
                boils_k,
                gravity,
            });
        }
        let [a, b, c, d, e, f] = self.constants;
        let power = b * boils_k
            + c * gravity
            + d * boils_k * gravity
            + e * det::ln(boils_k)
            + f * det::ln(gravity);
        Ok(a * det::exp(power))
    }
}
