//! The cracker's riser: four lumps in an adiabatic plug flow.
//!
//! The reaction scheme is that of Lee, Chen, Huang and Pan (1989). The rate constants and heats of reaction are Han and
//! Chung's (2001), as John, Patel and Mujtaba (2018, Table A.7) print them. As in Heydari, Ale Ebrahim and Dabir (2010), the
//! oil vaporizes at the foot and gas and catalyst share one temperature. The gas speeds up as it cracks, and the catalyst
//! lags behind it by the slip factor of Patience et al. The gas is taken to fill the whole pipe. Counting the catalyst's own
//! volume would move a yield by up to 0.75 wt% (`evidence/RC-33.11`).
//!
//! Two factors belong to the unit and not to the publications: the catalyst's activity and its extra coke. They are fitted.
//! Han and Chung's own deactivation by coke is left out because, with the printed constants, it changes no rate by one part
//! in a million. The fitted activity stands for the average along the riser.

use super::{FccError, FccL1Card, FourLumpYields, R_GAS_J_MOL_K, validate_yields};
use forl_qty::det;
use std::f64::consts::PI;

const STEPS: usize = 20;
/// The most gas oil, as a share of the feed, that may crack in the first step at the rate of the inlet. Up to here 20 steps
/// come within 4e-4 of the feed of 600 steps, at any circulation and activity tried. Beyond it the error grows fast.
const FIRST_STEP: f64 = 0.8; // numbers: solver
const GRAVITY_M_S2: f64 = 9.806_65; // numbers: exact
/// Gas oil, gasoline and gas, kg/kmol. Coke is not in the gas.
const MOLAR_MASS: [f64; 3] = [333.0, 106.7, 40.0]; // numbers: published (Ali and Rohani 2010, p. 3)
const STEAM_MOLAR_MASS: f64 = 18.0; // numbers: published (Ali and Rohani 2010, p. 3)
/// Stokes settling of a 70 µm catalyst particle of 1410 kg/m³ in gas of 1.4e-5 Pa·s.
/// numbers: published (John et al. 2018, p. 50, for the particle; Ali and Rohani 2010, p. 3, for the gas)
const SETTLING_M_S: f64 = GRAVITY_M_S2 * 7.0e-5 * 7.0e-5 * 1_410.0 / (18.0 * 1.4e-5);

/// Slip = 1 + a / Fr + b · Fr_settling^c (Patience et al., as Selalame et al. 2023 print it, eq. 21).
const SLIP: [f64; 3] = [5.6, 0.47, 0.41]; // numbers: published (Selalame et al. 2023, eq. 21)

/// Rates of gas oil to gasoline, to gas and to coke (second order), then of gasoline to gas and to coke (first order).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FourLumpKinetics {
    pub frequency_per_s: [f64; 5],
    pub activation_j_mol: [f64; 5],
    /// Heat taken up, kJ per kg converted.
    pub heat_kj_kg: [f64; 5],
    /// Fitted to the unit. Multiplies every rate.
    pub activity: f64,
    /// Fitted to the unit. Multiplies gas oil to coke once more.
    pub coke: f64,
}

impl Default for FourLumpKinetics {
    /// The two factors are the least-squares fit to all four operating points of Ali and Rohani's unit (`plant_cracker`).
    /// numbers: published (Bradford John et al. 2018, p. 51)
    fn default() -> Self {
        Self {
            frequency_per_s: [1_457.50, 127.59, 1.98, 256.81, 6.29e-4],
            activation_j_mol: [57_359.0, 52_754.0, 31_820.0, 65_733.0, 66_570.0],
            heat_kj_kg: [195.0, 670.0, 745.0, 530.0, 690.0],
            activity: 0.130, // numbers: fitted (Ali and Rohani's four operating points)
            coke: 2.17,      // numbers: fitted (Ali and Rohani's four operating points)
        }
    }
}

impl FourLumpKinetics {
    pub(super) fn valid(&self) -> bool {
        self.frequency_per_s
            .iter()
            .chain(&self.activation_j_mol)
            .chain(&self.heat_kj_kg)
            .all(|v| v.is_finite() && *v >= 0.0)
            && [self.activity, self.coke]
                .iter()
                .all(|v| v.is_finite() && *v > 0.0)
    }

    /// The most heat that a kilogram of gas oil can take up, whichever way it cracks.
    fn greatest_heat(&self) -> f64 {
        let h = self.heat_kj_kg;
        (h[0] + h[3].max(h[4])).max(h[1]).max(h[2])
    }
}

/// How long the oil meets the catalyst.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RiserContact {
    Seconds(f64),
    /// A pipe of this size. The gas law and the slip factor give the time.
    Pipe {
        diameter_m: f64,
        height_m: f64,
        pressure_pa: f64,
    },
}

impl RiserContact {
    /// The parts that enter the unit card's identity.
    pub(super) fn values(self) -> [f64; 3] {
        match self {
            Self::Seconds(s) => [s, 0.0, 0.0],
            Self::Pipe {
                diameter_m,
                height_m,
                pressure_pa,
            } => [diameter_m, height_m, pressure_pa],
        }
    }

    pub(super) fn valid(self) -> bool {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        match self {
            Self::Seconds(s) => positive(s),
            Self::Pipe { .. } => self.values().into_iter().all(positive),
        }
    }
}

/// What enters the foot of the riser, apart from the catalyst.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiserFeed {
    pub oil_kg_s: f64,
    /// Liquid, below the card's vaporization temperature.
    pub oil_k: f64,
    pub steam_kg_s: f64,
    pub steam_k: f64,
    pub contact: RiserContact,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiserOutlet {
    pub yields: FourLumpYields,
    pub temperature_k: f64,
}

impl FccL1Card {
    /// The riser's outlet at a given catalyst-to-oil ratio and catalyst temperature.
    pub fn riser(
        &self,
        feed: &RiserFeed,
        cat_to_oil: f64,
        catalyst_k: f64,
    ) -> Result<RiserOutlet, FccError> {
        let (outlet, first_step) = self.march(feed, cat_to_oil, catalyst_k)?;
        if first_step > FIRST_STEP {
            return Err(FccError::RiserUnresolved);
        }
        Ok(outlet)
    }

    /// The outlet, and the share of the feed that the first step would crack at the rate of the inlet.
    pub(super) fn march(
        &self,
        feed: &RiserFeed,
        cat_to_oil: f64,
        catalyst_k: f64,
    ) -> Result<(RiserOutlet, f64), FccError> {
        let steam = feed.steam_kg_s / feed.oil_kg_s;
        // All heat is per kilogram of oil. The outlet of a riser without reactions fixes the inlet temperature.
        let capacity = cat_to_oil * self.cp_cat_kj_kg_k
            + steam * self.cp_steam_kj_kg_k
            + self.cp_oil_vapor_kj_kg_k;
        let inlet_k = (cat_to_oil * self.cp_cat_kj_kg_k * catalyst_k
            - self.heat_to(feed, steam, 0.0))
            / capacity;
        let k = &self.kinetics;
        let rates = |t: f64| -> [f64; 5] {
            std::array::from_fn(|i| {
                k.activity
                    * if i == 2 { k.coke } else { 1.0 }
                    * k.frequency_per_s[i]
                    * det::exp(-k.activation_j_mol[i] / (R_GAS_J_MOL_K * t))
            })
        };
        let seconds = |y: &[f64; 5]| match feed.contact {
            RiserContact::Seconds(s) => s,
            RiserContact::Pipe {
                diameter_m,
                height_m,
                pressure_pa,
            } => {
                let kmol =
                    (0..3).map(|i| y[i] / MOLAR_MASS[i]).sum::<f64>() + steam / STEAM_MOLAR_MASS;
                let gas_m_s = feed.oil_kg_s * kmol * 1_000.0 * R_GAS_J_MOL_K * y[4]
                    / pressure_pa
                    / (PI * diameter_m * diameter_m / 4.0); // numbers: exact
                let froude_of_1_m_s = 1.0 / (GRAVITY_M_S2 * diameter_m).sqrt();
                let slip = 1.0
                    + SLIP[0] / (gas_m_s * froude_of_1_m_s)
                    + SLIP[1] * det::exp(SLIP[2] * det::ln(SETTLING_M_S * froude_of_1_m_s));
                height_m * slip / gas_m_s
            }
        };
        // Gas oil, gasoline, gas and coke per kilogram of feed, then the temperature, over the whole riser.
        let slope = |y: &[f64; 5]| -> [f64; 5] {
            let k = rates(y[4]);
            let dose = cat_to_oil * seconds(y);
            let gas_oil = y[0] * y[0];
            let r = [
                dose * k[0] * gas_oil,
                dose * k[1] * gas_oil,
                dose * k[2] * gas_oil,
                dose * k[3] * y[1],
                dose * k[4] * y[1],
            ];
            let heat: f64 = (0..5).map(|i| r[i] * self.kinetics.heat_kj_kg[i]).sum();
            [
                -(r[0] + r[1] + r[2]),
                r[0] - r[3] - r[4],
                r[1] + r[3],
                r[2] + r[4],
                -heat / capacity,
            ]
        };
        let h = 1.0 / STEPS as f64;
        let along = |y: &[f64; 5], by: f64, d: &[f64; 5]| std::array::from_fn(|i| y[i] + by * d[i]);
        let mut y = [1.0, 0.0, 0.0, 0.0, inlet_k];
        let first_step = -h * slope(&y)[0];
        for _ in 0..STEPS {
            let a = slope(&y);
            let b = slope(&along(&y, 0.5 * h, &a));
            let c = slope(&along(&y, 0.5 * h, &b));
            let d = slope(&along(&y, h, &c));
            y = std::array::from_fn(|i| y[i] + h / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i])); // numbers: solver
        }
        let yields = FourLumpYields {
            unconverted_vgo: y[0],
            gasoline: y[1],
            gas: y[2],
            coke: y[3],
        };
        validate_yields(yields)?;
        let outlet = RiserOutlet {
            yields,
            temperature_k: y[4],
        };
        Ok((outlet, first_step))
    }

    /// Heat to bring a kilogram of oil and its steam from their inlets to vapor at `outlet_k`, kJ.
    fn heat_to(&self, feed: &RiserFeed, steam: f64, outlet_k: f64) -> f64 {
        self.cp_oil_liquid_kj_kg_k * (self.oil_vaporization_k - feed.oil_k)
            + self.oil_vaporization_kj_kg
            + self.cp_oil_vapor_kj_kg_k * (outlet_k - self.oil_vaporization_k)
            + steam * self.cp_steam_kj_kg_k * (outlet_k - feed.steam_k)
    }

    /// The catalyst-to-oil ratio that brings the riser's outlet to `outlet_k`.
    pub(super) fn cat_to_oil_for(
        &self,
        feed: &RiserFeed,
        catalyst_k: f64,
        outlet_k: f64,
    ) -> Result<f64, FccError> {
        let warm = self.heat_to(feed, feed.steam_kg_s / feed.oil_kg_s, outlet_k);
        let per_ratio = self.cp_cat_kj_kg_k * (catalyst_k - outlet_k);
        // Without any reaction the outlet would just reach `outlet_k`; with the most heat any reaction takes, too.
        let lo = warm / per_ratio;
        let hi = (warm + self.kinetics.greatest_heat()) / per_ratio;
        if !(lo > 0.0 && hi.is_finite()) {
            return Err(FccError::HeatBalanceUnconverged);
        }
        let miss = |ratio: f64| Ok(self.march(feed, ratio, catalyst_k)?.0.temperature_k - outlet_k);
        root([lo, hi], [miss(lo)?, miss(hi)?], 1e-9, miss)
    }
}

/// A root of `f` between `x[0]` and `x[1]`, where its values `y` differ in sign (Illinois method). It stops when `f` is within
/// `tolerance` of zero or the bracket cannot shrink; `f` may jump, so the caller checks what is left.
pub(super) fn root(
    mut x: [f64; 2],
    mut y: [f64; 2],
    tolerance: f64,
    mut f: impl FnMut(f64) -> Result<f64, FccError>,
) -> Result<f64, FccError> {
    for (x, y) in x.into_iter().zip(y) {
        if y.abs() <= tolerance {
            return Ok(x);
        }
    }
    if !y.iter().all(|v| v.is_finite()) || (y[0] > 0.0) == (y[1] > 0.0) {
        return Err(FccError::HeatBalanceUnconverged);
    }
    let mut last = 2;
    for _ in 0..200 {
        let mut mid = (x[0] * y[1] - x[1] * y[0]) / (y[1] - y[0]);
        if !(x[0] < mid && mid < x[1]) {
            mid = 0.5 * (x[0] + x[1]);
            if !(x[0] < mid && mid < x[1]) {
                return Ok(mid);
            }
        }
        let value = f(mid)?;
        if value.abs() <= tolerance {
            return Ok(mid);
        }
        let side = usize::from((value > 0.0) == (y[1] > 0.0));
        x[side] = mid;
        y[side] = value;
        if side == last {
            y[1 - side] *= 0.5;
        }
        last = side;
    }
    Err(FccError::HeatBalanceUnconverged)
}

#[cfg(test)]
#[path = "../../tests/plant/mod.rs"]
mod plant;

#[cfg(test)]
mod tests {
    use super::*;

    fn feed() -> RiserFeed {
        RiserFeed {
            oil_kg_s: 25.0,
            oil_k: 494.0,
            steam_kg_s: 1.25,
            steam_k: 773.0,
            contact: RiserContact::Seconds(3.0),
        }
    }

    #[test]
    fn the_constants_are_the_printed_ones() {
        let of = |case: &str, quantity: &str| plant::plant(&format!("cracker/{case}"), quantity);
        for (value, name) in MOLAR_MASS
            .into_iter()
            .chain([STEAM_MOLAR_MASS])
            .zip(["gas_oil", "gasoline", "gas", "steam"])
        {
            assert_eq!(value, of("ali-rohani", &format!("{name}_molar_mass")));
        }
        let d = of("han-chung", "particle_diameter");
        let settling = GRAVITY_M_S2 * d * d * of("han-chung", "particle_density")
            / (18.0 * of("ali-rohani", "gas_viscosity") * 1e-5);
        assert!((settling / SETTLING_M_S - 1.0).abs() < 1e-12);
        assert_eq!(
            SLIP,
            ["inverse_froude", "settling_factor", "settling_exponent"].map(|q| of("slip", q))
        );
    }

    #[test]
    fn a_riser_without_reactions_only_mixes() {
        let mut card = FccL1Card::default();
        card.kinetics.frequency_per_s = [0.0; 5];
        let out = card.riser(&feed(), 6.0, 1_000.0).unwrap();
        assert_eq!(out.yields.unconverted_vgo, 1.0);
        // By hand: catalyst 6·1.15, steam 0.05·1.9 and vapor 3.3 kJ/kg/K; the oil needs 2.67·(698 − 494) + 190 kJ/kg to boil.
        let heat = 6.9 * 1_000.0 + 0.095 * 773.0 + 3.3 * 698.0 - (2.67 * 204.0 + 190.0);
        assert!((out.temperature_k - heat / 10.295).abs() < 1e-9);
    }

    #[test]
    fn one_isothermal_reaction_follows_its_closed_form() {
        let card = FccL1Card {
            kinetics: FourLumpKinetics {
                frequency_per_s: [0.4, 0.0, 0.0, 0.0, 0.0],
                activation_j_mol: [0.0; 5],
                heat_kj_kg: [0.0; 5],
                activity: 0.5,
                coke: 1.0,
            },
            ..FccL1Card::default()
        };
        // Second order: y = 1 / (1 + k·t) with k·t = 6 · 3 · 0.5 · 0.4 = 3.6.
        let out = card.riser(&feed(), 6.0, 1_000.0).unwrap();
        assert!((out.yields.unconverted_vgo - 1.0 / 4.6).abs() < 1e-4);
        assert_eq!(out.yields.gas + out.yields.coke, 0.0);
    }

    #[test]
    fn a_wider_pipe_holds_the_oil_longer_and_cracks_more() {
        let card = FccL1Card::default();
        let at = |diameter_m| {
            let contact = RiserContact::Pipe {
                diameter_m,
                height_m: 33.0,
                pressure_pa: 180_000.0,
            };
            card.riser(&RiserFeed { contact, ..feed() }, 6.0, 1_000.0)
                .unwrap()
                .yields
                .unconverted_vgo
        };
        assert!(at(1.0) < at(0.8) && at(0.8) < at(0.6));
    }

    #[test]
    fn a_reaction_too_fast_for_the_steps_refuses() {
        let mut card = FccL1Card::default();
        let long = RiserFeed {
            contact: RiserContact::Seconds(12.0),
            ..feed()
        };
        assert!(card.riser(&long, 10.0, 960.0).is_ok());
        // Here 20 steps still give a finite answer, 1 wt% wrong.
        card.kinetics.activity = 0.5;
        assert_eq!(
            card.riser(&long, 10.0, 960.0),
            Err(FccError::RiserUnresolved)
        );
        assert_eq!(FccError::RiserUnresolved.refusal_code(), Some(107));
    }

    #[test]
    fn the_root_finder_survives_jumps_and_refuses_a_missing_bracket() {
        let cubic = |x: f64| Ok(x * x * x - 2.0);
        let x = root([0.0, 2.0], [-2.0, 6.0], 1e-14, cubic).unwrap();
        assert!((x - 1.259_921_049_894_873).abs() < 1e-12);
        let step = |x: f64| Ok(if x < 0.3 { -1.0 } else { 5.0 });
        assert!((root([0.0, 1.0], [-1.0, 5.0], 1e-9, step).unwrap() - 0.3).abs() < 1e-15);
        assert!(root([0.0, 1.0], [1.0, 5.0], 1e-9, step).is_err());
        assert!(root([0.0, 1.0], [f64::NAN, 5.0], 1e-9, step).is_err());
    }
}
