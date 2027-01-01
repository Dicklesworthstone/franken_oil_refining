//! Hydrogen sulfide and carbon dioxide over a loaded amine: pressures and heats from one set of constants.
//!
//! The reactions are those every electrolyte model of these solvents starts from:
//!
//! - H₂S + Am ⇌ AmH⁺ + HS⁻,
//! - CO₂ + 2 Am ⇌ AmH⁺ + AmCOO⁻, which a tertiary amine such as MDEA cannot do,
//! - CO₂ + Am + H₂O ⇌ AmH⁺ + HCO₃⁻.
//!
//! Concentrations stand in for activities. The constants are therefore fitted, and `scripts/plant/amine_reference.py` fits
//! them on the points marked `fit` in `tests/fixtures/plant/amine_solubility.tsv`. For DEA the measured heat of absorption
//! joins the fit, because the fitted pressures of carbon dioxide were measured at two temperatures only. Without it the heat
//! came out 20 to 35 kJ/mol wrong. Dissolved gas follows Henry's law with Sander's (2015) constants. For MDEA the bicarbonate
//! constant is the sulfide constant times the ratio of the two acids' first dissociation constants (USGS, PHREEQC) times one
//! fitted factor.
//!
//! `tests/plant_amine.rs` states how far each law misses other laboratories' points. Below a hydrogen sulfide loading of 0.02
//! the DEA law gives about six tenths of the measured pressure.

use crate::network::limits::{LimitUse, Origin};
use forl_qty::det;
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::water::Saturation;
use std::fmt;

pub(super) const R_GAS_J_MOL_K: f64 = 8.314_462_618; // numbers: exact
pub(crate) const WATER_KG_MOL: f64 = 0.018_015; // numbers: exact
/// Loaded DEA of 24 to 36 wt% measured 1031 to 1047 kg/m³ in the refinery of `plant_amine`. One value is used throughout.
pub const SOLUTION_KG_M3: f64 = 1_030.0; // numbers: fitted (the refinery of `plant_amine`)
/// The fits' centre.
const REFERENCE_K: f64 = 350.0; // numbers: exact
/// The fitted points span 298.15 to 393.2 K; points of another laboratory check them up to 408 K.
const TEMPERATURE_K: [f64; 2] = [298.0, 409.0]; // numbers: published (the solubility points in tests/fixtures/plant/amine_solubility.tsv)
/// Moles of both gases per mole of amine. Above it physical solution takes over and the fits stop.
const LOADING: [f64; 2] = [0.0, 0.8]; // numbers: invented (inside the range of the points)
/// Henry's constants at 298.15 K, mol/(m³ Pa), and their temperature dependence, K.
const HENRY: [[f64; 2]; 2] = [[1.0e-3, 2_100.0], [3.3e-4, 2_400.0]]; // numbers: published (Sander 2015)
/// log₁₀ K = a₀ + a₁T + a₂/T + a₃ log₁₀T + a₄/T²: CO₃²⁻ + H⁺ ⇌ HCO₃⁻, then CO₃²⁻ + 2 H⁺ ⇌ CO₂ + H₂O, then HS⁻ + H⁺ ⇌ H₂S.
// numbers: published (USGS, PHREEQC)
const PROTONATION: [[f64; 5]; 3] = [
    [107.8871, 0.032_528_49, -5_151.79, -38.925_61, 563_713.9],
    [464.1965, 0.093_448_13, -26_986.16, -165.759_51, 2_248_628.9],
    [-11.17, 0.023_86, 3_279.0, 0.0, 0.0],
];

#[derive(Clone, Debug, PartialEq)]
pub enum AmineModelError {
    /// A size, flow or share that no unit can have.
    InvalidSpecification,
    /// Outside the points behind the equilibrium law.
    OutsideDomain {
        variable: &'static str,
        value: f64,
        supported: [f64; 2],
    },
    /// The heat cannot raise steam on every stage.
    NoSteam,
    NoConvergence {
        residual: f64,
    },
    Water(GasError),
}

impl AmineModelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification => Some(902),
            Self::OutsideDomain { .. } | Self::NoSteam => Some(106),
            Self::NoConvergence { .. } => Some(107),
            Self::Water(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for AmineModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSpecification => write!(f, "invalid amine unit"),
            Self::OutsideDomain {
                variable,
                value,
                supported: [low, high],
            } => write!(f, "{variable} {value} outside [{low}, {high}]"),
            Self::NoSteam => write!(f, "too little reboiler heat to raise steam"),
            Self::NoConvergence { residual } => {
                write!(f, "the amine unit did not converge: {residual:e} left")
            }
            Self::Water(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for AmineModelError {}

impl From<GasError> for AmineModelError {
    fn from(error: GasError) -> Self {
        Self::Water(error)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Amine {
    /// DEA, a secondary amine.
    Diethanolamine,
    /// MDEA, a tertiary amine.
    Methyldiethanolamine,
    /// MEA, a primary amine. For carbon dioxide alone: hydrogen sulfide over it is refused.
    Monoethanolamine,
}

#[derive(Clone, Copy, Debug)]
enum Bicarbonate {
    Fitted([f64; 2]),
    /// From the sulfide constant and the two acids' strengths, times e to this power.
    FromAcidStrength(f64),
}

/// ln K = a + b (1/T − 1/350 K) with concentrations in kmol/m³.
#[derive(Clone, Copy, Debug)]
struct Law {
    kg_mol: f64,
    /// None where no point was fitted.
    sulfide: Option<[f64; 2]>,
    carbamate: Option<[f64; 2]>,
    bicarbonate: Bicarbonate,
    /// Added to every ln K, per unit of total loading and per kmol/m³ of amine beyond 3.
    crowding: [f64; 2],
    /// Of the amine in solution, J/(mol K): at 303.2 K, and its rise per kelvin.
    heat_capacity: [f64; 2],
    mass_fraction: [f64; 2],
}

impl Amine {
    /// Atomic number and count.
    pub fn atoms(self) -> &'static [(u8, u16)] {
        match self {
            Self::Diethanolamine => &[(1, 11), (6, 4), (7, 1), (8, 2)],
            Self::Methyldiethanolamine => &[(1, 13), (6, 5), (7, 1), (8, 2)],
            Self::Monoethanolamine => &[(1, 7), (6, 2), (7, 1), (8, 1)],
        }
    }

    pub fn kg_mol(self) -> f64 {
        self.law().kg_mol
    }

    // numbers: fitted (tests/fixtures/plant/amine_solubility.tsv)
    fn law(self) -> Law {
        match self {
            Self::Diethanolamine => Law {
                kg_mol: 0.105_14, // numbers: exact
                sulfide: Some([3.554_1, 3_339.4]),
                carbamate: Some([4.424_3, 7_261.4]),
                bicarbonate: Bicarbonate::Fitted([4.394_3, 5_641.7]),
                crowding: [0.0, 0.0],
                heat_capacity: [269.0, 1.06],
                mass_fraction: [0.05, 0.52],
            },
            Self::Methyldiethanolamine => Law {
                kg_mol: 0.119_16, // numbers: exact
                sulfide: Some([2.971_8, 2_851.7]),
                carbamate: None,
                bicarbonate: Bicarbonate::FromAcidStrength(-0.715),
                crowding: [1.267_6, -0.086_4],
                heat_capacity: [279.0, 1.16],
                mass_fraction: [0.10, 0.51],
            },
            Self::Monoethanolamine => Law {
                kg_mol: 0.061_08, // numbers: exact
                sulfide: None,
                carbamate: Some([8.180_21, 9_152.06]),
                bicarbonate: Bicarbonate::Fitted([6.106_51, 5_126.57]),
                crowding: [0.0, 0.0],
                heat_capacity: [168.0, 0.28],
                mass_fraction: [0.14, 0.45],
            },
        }
    }
}

/// Moles per mole of amine.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Loading {
    pub h2s: f64,
    pub co2: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solvent {
    pub amine: Amine,
    /// Amine in the unloaded solution, kg/kg.
    pub mass_fraction: f64,
    /// Strong acid that no steam drives off (heat-stable salts), moles per mole of amine.
    pub bound_acid: f64,
}

/// A solution at equilibrium.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equilibrium {
    pub h2s_pa: f64,
    pub co2_pa: f64,
    /// Amine that holds neither acid nor proton, mol/m³.
    pub free_amine_mol_m3: f64,
    /// Heat given off when this much gas dissolves and reacts, J per mole of amine.
    pub heat_j_mol: f64,
}

/// ln K and its slope with 1/T, which is the heat given off over R, in kelvin.
fn protonation(a: &[f64; 5], kelvin: f64) -> [f64; 2] {
    let ln_10 = std::f64::consts::LN_10;
    [
        ln_10 * (a[0] + a[1] * kelvin + a[2] / kelvin + a[4] / (kelvin * kelvin))
            + a[3] * det::ln(kelvin),
        ln_10 * (a[2] - a[1] * kelvin * kelvin + 2.0 * a[4] / kelvin) - a[3] * kelvin,
    ]
}

impl Law {
    /// ln K and heat over R of the three reactions, without crowding.
    fn constants(&self, kelvin: f64) -> [Option<[f64; 2]>; 3] {
        let at = |[a, b]: [f64; 2]| [a + b * (1.0 / kelvin - 1.0 / REFERENCE_K), b];
        let sulfide = self.sulfide.map(at);
        let bicarbonate = match self.bicarbonate {
            Bicarbonate::Fitted(law) => Some(at(law)),
            Bicarbonate::FromAcidStrength(factor) => {
                let [first, both, sulfide_acid] =
                    PROTONATION.map(|coefficients| protonation(&coefficients, kelvin));
                let ratio = |i: usize| first[i] - both[i] + sulfide_acid[i];
                sulfide.map(|[ln_k, over_r]| [ln_k + ratio(0) + factor, over_r + ratio(1)])
            }
        };
        [sulfide, self.carbamate.map(at), bicarbonate]
    }
}

fn within(variable: &'static str, value: f64, supported: [f64; 2]) -> Result<(), AmineModelError> {
    if (supported[0]..=supported[1]).contains(&value) {
        Ok(())
    } else {
        Err(AmineModelError::OutsideDomain {
            variable,
            value,
            supported,
        })
    }
}

/// Protonated amine at a given free amine: the root h of h = bound + Σ nᵢ qᵢ / (h + qᵢ). Each term alone gives a lower bound,
/// and from below Newton's method cannot overshoot, because the right side is convex.
fn protonated(bound: f64, acids: [[f64; 2]; 2]) -> f64 {
    // A single acid's root is exact. This form of it subtracts no like numbers. At MEA's strong carbamate the other loses more digits than the search allows.
    if let ([_, 0.0], true) = (acids[0], bound == 0.0) {
        let [n, q] = acids[1];
        return 2.0 * n * q / (q + (q * q + 4.0 * q * n).sqrt()); // numbers: exact
    }
    let alone = |[n, q]: [f64; 2]| 0.5 * ((q * q + 4.0 * q * n).sqrt() - q); // numbers: exact
    let mut h = bound.max(alone(acids[0])).max(alone(acids[1]));
    for _ in 0..40 {
        let (mut excess, mut slope) = (h - bound, 1.0);
        for [n, q] in acids {
            if q > 0.0 {
                let share = q / (h + q);
                excess -= n * share;
                slope += n * share / (h + q);
            }
        }
        let next = h - excess / slope;
        if next <= h * (1.0 + 1e-15) {
            return h;
        }
        h = next;
    }
    h
}

impl Solvent {
    pub fn amine_mol_kg(&self) -> f64 {
        self.mass_fraction / self.amine.law().kg_mol
    }

    pub fn water_mol_kg(&self) -> f64 {
        (1.0 - self.mass_fraction) / WATER_KG_MOL
    }

    /// The same solvent after `water` kilograms joined each kilogram of it.
    pub(super) fn diluted(&self, water: f64) -> Self {
        Self {
            mass_fraction: self.mass_fraction / (1.0 + water),
            ..*self
        }
    }

    pub(super) fn check(&self) -> Result<(), AmineModelError> {
        within(
            "amine_mass_fraction",
            self.mass_fraction,
            self.amine.law().mass_fraction,
        )?;
        within("bound_acid", self.bound_acid, [0.0, 0.2]) // numbers: invented (inside the range of the points)
    }

    /// How near this solvent came to the end of the fitted points, if it was as warm and as loaded as this on its way.
    pub fn limits(
        &self,
        kelvin: impl IntoIterator<Item = f64>,
        loadings: impl IntoIterator<Item = Loading>,
    ) -> Vec<LimitUse> {
        let origin = Origin::ModelAssumption;
        let loadings = loadings.into_iter().map(|at| at.h2s + at.co2);
        let strength = self.amine.law().mass_fraction;
        let all = [
            LimitUse::nearest(
                origin,
                "solvent-temperature",
                "solvent (K)",
                kelvin,
                TEMPERATURE_K,
            ),
            LimitUse::nearest(
                origin,
                "solvent-loading",
                "acid gas on the amine (mol/mol)",
                loadings,
                LOADING,
            ),
            Some(LimitUse::of_model(
                "amine-strength",
                "amine in the solvent (kg/kg)",
                self.mass_fraction,
                strength,
            )),
        ];
        all.into_iter().flatten().collect()
    }

    /// Refuses a state that the fitted points do not reach.
    pub(super) fn check_state(&self, kelvin: f64, at: Loading) -> Result<(), AmineModelError> {
        within("temperature_k", kelvin, TEMPERATURE_K)?;
        let sour = if self.amine.law().sulfide.is_some() {
            LOADING
        } else {
            [0.0, 0.0]
        };
        within("h2s_loading", at.h2s, sour)?;
        within("co2_loading", at.co2, LOADING)?;
        within("total_loading", at.h2s + at.co2, LOADING)
    }

    /// Sensible enthalpy of the unloaded solution, J/kg. Zero is an arbitrary point, the same for every temperature.
    pub fn enthalpy_j_kg(&self, kelvin: f64) -> Result<f64, AmineModelError> {
        let [c, rise] = self.amine.law().heat_capacity;
        let above = kelvin - 303.2; // numbers: exact
        Ok(
            (1.0 - self.mass_fraction) * Saturation::at_temperature(kelvin)?.liquid_j_kg
                + self.amine_mol_kg() * above * (c + 0.5 * rise * above),
        )
    }

    pub fn equilibrium(&self, kelvin: f64, at: Loading) -> Result<Equilibrium, AmineModelError> {
        self.check()?;
        self.check_state(kelvin, at)?;
        self.evaluate(kelvin, at)
    }

    /// The law without its domain check, for a solver's trial states.
    pub(super) fn evaluate(
        &self,
        kelvin: f64,
        at: Loading,
    ) -> Result<Equilibrium, AmineModelError> {
        let law = self.amine.law();
        let amine = SOLUTION_KG_M3 * self.amine_mol_kg() / 1_000.0; // kmol/m³
        let crowding = law.crowding[0] * (at.h2s + at.co2) + law.crowding[1] * (amine - 3.0); // numbers: exact
        let constants = law.constants(kelvin);
        let [sulfide, carbamate, bicarbonate] =
            constants.map(|found| found.map_or(0.0, |[ln_k, _]| det::exp(ln_k + crowding)));
        let (h2s, co2, bound) = (at.h2s * amine, at.co2 * amine, self.bound_acid * amine);

        // At each free amine the charges fix the protonated amine. The amine balance then fixes the free amine. Its left side
        // rises with the free amine, so the false-position steps (Illinois rule) keep the root between two bounds.
        let state = |free: f64| {
            let q = [sulfide * free, (carbamate * free + bicarbonate) * free];
            let h = protonated(bound, [[h2s, q[0]], [co2, q[1]]]);
            let as_carbamate = co2 * carbamate * free * free / (h + q[1]);
            (q, h, as_carbamate, free + h + as_carbamate - amine)
        };
        let (mut low, mut high) = ((0.0, -amine), (amine, state(amine).3));
        let mut free = amine;
        let mut side = 0;
        for step in 0.. {
            if high.1 <= 1e-13 * amine {
                break;
            }
            if step == 100 {
                return Err(AmineModelError::NoConvergence { residual: high.1 });
            }
            free = (low.0 * high.1 - high.0 * low.1) / (high.1 - low.1);
            let miss = state(free).3;
            if miss.abs() <= 1e-13 * amine {
                break;
            }
            if miss < 0.0 {
                low = (free, miss);
                if side == -1 {
                    high.1 *= 0.5;
                }
                side = -1;
            } else {
                high = (free, miss);
                if side == 1 {
                    low.1 *= 0.5;
                }
                side = 1;
            }
        }
        let (q, h, as_carbamate, _) = state(free);
        let pressure = |total: f64, q: f64, [k, warmth]: [f64; 2]| {
            let henry = k * det::exp(warmth * (1.0 / kelvin - 1.0 / 298.15)); // numbers: exact
            1_000.0 * total * h / (h + q) / henry
        };
        let extents = [
            h2s * q[0] / (h + q[0]),
            as_carbamate,
            co2 * bicarbonate * free / (h + q[1]),
        ];
        let reacted: f64 = extents
            .iter()
            .zip(constants)
            .map(|(extent, found)| extent * found.map_or(0.0, |[_, over_r]| over_r))
            .sum();
        Ok(Equilibrium {
            h2s_pa: pressure(h2s, q[0], HENRY[0]),
            co2_pa: pressure(co2, q[1], HENRY[1]),
            free_amine_mol_m3: 1_000.0 * free,
            heat_j_mol: R_GAS_J_MOL_K
                * ((reacted / amine) + at.h2s * HENRY[0][1] + at.co2 * HENRY[1][1]),
        })
    }

    /// Physical solubility of CO₂, mol/(m³ Pa).
    pub(super) fn henry_co2(kelvin: f64) -> f64 {
        HENRY[1][0] * det::exp(HENRY[1][1] * (1.0 / kelvin - 1.0 / 298.15)) // numbers: exact
    }

    /// Slope of ln(pressure) with temperature, per kelvin, from the heats at zero loading. Used to steer Newton steps only.
    pub(super) fn steepness(&self, kelvin: f64) -> [f64; 2] {
        let [sulfide, carbamate, bicarbonate] = self.amine.law().constants(kelvin);
        let over = |found: Option<[f64; 2]>| found.map_or(0.0, |[_, over_r]| over_r);
        [
            over(sulfide) + HENRY[0][1],
            over(carbamate).max(over(bicarbonate)) + HENRY[1][1],
        ]
        .map(|kelvins| kelvins / (kelvin * kelvin))
    }
}
