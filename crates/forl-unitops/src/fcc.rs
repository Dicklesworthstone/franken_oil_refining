//! L1 Fluid Catalytic Cracker (FCC) card `card:fcc:l1:four-lump@1.0.0` with coupled
//! reactor–regenerator coke & heat balance, exact integer element conservation, and
//! O-10 / O-27 oracles (§17.3, §19.6; BD-113).
//!
//! - Kinetics: Lee–Chen–Kwong 4-lump (VGO -> gasoline, gas, coke) with Froment decay
//!   `phi = exp(-k_c * C_c)`, integrated with fixed 20-step deterministic RK4 via `forl_qty::det`.
//! - Kinetic total coke mass is projected onto actual CHSN material before its
//!   combustion heat and oxygen demand enter the coupled solve. The projection's
//!   exact target, realized mass and bounded grain loss are retained in the result.
//! - The material boundary is hydrocarbon feed plus required oxygen versus retained
//!   hydrocarbons plus modeled coke flue gas. Dry-air inerts and dispersion-steam
//!   material are outside this reduced model. Heat uses the supplied C/H LHV law;
//!   it does not provide sulfur-oxidation heat or a complete plant first-law model.

mod material;
pub mod network;

use forl_balance::ApportionmentError;
use forl_qty::det;
use forl_stream::{AtomicWeights, ElementInventory, InventoryError};
use forl_types::Digest32;
use material::{CokeMaterialBasis, CokeProjection};
use std::fmt;

/// Canonical card identifier (§17.3; BD-113).
pub const FCC_L1_CARD_ID: &str = "card:fcc:l1:four-lump@1.0.0";

/// Universal gas constant (J / (mol · K)).
const R_GAS_J_MOL_K: f64 = 8.314_462_618;

/// Standard combustion heats (MJ / kg element, LHV basis; RR6 §4.1, BD-113):
/// C -> CO2 = 32.76 MJ/kg C, C -> CO = 9.20 MJ/kg C, H -> H2O = 119.9 MJ/kg H.
pub const DH_C_TO_CO2_MJ_KG: f64 = 32.76;
pub const DH_C_TO_CO_MJ_KG: f64 = 9.20;
pub const DH_H_TO_H2O_MJ_KG: f64 = 119.9;

/// Regenerator combustion regime (R1-agy_1-02: never substitute Arthur's surface ratio for full burn).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RegeneratorMode {
    /// Complete combustion with CO promoter and 1–3% excess O2 (`rho = CO/CO2` in `[0.0001, 0.02]`).
    FullBurn {
        co_to_co2_ratio: f64,
        excess_o2_frac: f64,
    },
    /// O2-limited partial combustion feeding a CO boiler (`rho = CO/CO2` in `[0.1, 1.5]`).
    PartialBurn { co_to_co2_ratio: f64 },
}

impl RegeneratorMode {
    /// Fraction of burned carbon forming CO (`f_CO = rho / (1 + rho)`).
    #[must_use]
    pub fn co_fraction(self) -> f64 {
        let rho = self.co_to_co2_ratio();
        rho / (1.0 + rho)
    }

    /// Fraction of burned carbon forming CO2 (`1 - f_CO`).
    #[must_use]
    pub fn co2_fraction(self) -> f64 {
        1.0 - self.co_fraction()
    }

    #[must_use]
    pub const fn co_to_co2_ratio(self) -> f64 {
        match self {
            Self::FullBurn {
                co_to_co2_ratio, ..
            }
            | Self::PartialBurn { co_to_co2_ratio } => co_to_co2_ratio,
        }
    }

    #[must_use]
    pub const fn excess_o2_frac(self) -> f64 {
        match self {
            Self::FullBurn { excess_o2_frac, .. } => excess_o2_frac,
            Self::PartialBurn { .. } => 0.0,
        }
    }

    pub fn validate(self) -> Result<(), FccError> {
        match self {
            Self::FullBurn {
                co_to_co2_ratio,
                excess_o2_frac,
            } => {
                if !co_to_co2_ratio.is_finite()
                    || !(0.0001..=0.02).contains(&co_to_co2_ratio)
                    || !excess_o2_frac.is_finite()
                    || !(0.01..=0.05).contains(&excess_o2_frac)
                {
                    return Err(FccError::InvalidCard {
                        detail: "FullBurn requires CO/CO2 in [0.0001, 0.02] and excess O2 in [0.01, 0.05]",
                    });
                }
            }
            Self::PartialBurn { co_to_co2_ratio } => {
                if !co_to_co2_ratio.is_finite() || !(0.1..=1.5).contains(&co_to_co2_ratio) {
                    return Err(FccError::InvalidCard {
                        detail: "PartialBurn requires CO/CO2 in [0.1, 1.5]",
                    });
                }
            }
        }
        Ok(())
    }
}

/// Four-lump Arrhenius kinetic parameters (Lee–Chen–Kwong 1989 + Froment decay).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FourLumpKinetics {
    /// Pre-exponential factors (1 / s) for paths 1->2, 1->3, 1->4, 2->3, 2->4.
    pub k12_0: f64,
    pub k13_0: f64,
    pub k14_0: f64,
    pub k23_0: f64,
    pub k24_0: f64,
    /// Activation energies (J / mol).
    pub e12_j_mol: f64,
    pub e13_j_mol: f64,
    pub e14_j_mol: f64,
    pub e23_j_mol: f64,
    pub e24_j_mol: f64,
    /// Froment coke-deactivation constant `k_c` (1 / wt-frac coke on catalyst).
    pub decay_kc: f64,
    /// Equilibrium catalyst activity multiplier (`A > 0`).
    pub activity: f64,
}

impl Default for FourLumpKinetics {
    /// Representative M1 L1 four-lump VGO cracking parameters tuned to RR6 §4.1 magnitudes
    /// (ROT 500–540 °C, C/O 5–8, delta coke 0.5–1.0 wt%, conversion ~68–76 wt%).
    fn default() -> Self {
        Self {
            k12_0: 4.5e4,
            k13_0: 1.4e4,
            k14_0: 1.45e3,
            k23_0: 1.2e3,
            k24_0: 2.0e2,
            e12_j_mol: 68_000.0,
            e13_j_mol: 72_000.0,
            e14_j_mol: 62_000.0,
            e23_j_mol: 75_000.0,
            e24_j_mol: 70_000.0,
            decay_kc: 120.0,
            activity: 1.0,
        }
    }
}

/// Complete L1 FCC unit card (`card:fcc:l1:four-lump@1.0.0`).
#[derive(Clone, Debug, PartialEq)]
pub struct FccL1Card {
    pub kinetics: FourLumpKinetics,
    pub mode: RegeneratorMode,
    /// Catalyst specific heat `c_p,cat` (kJ / (kg · K)), typical ~1.12.
    pub cp_cat_kj_kg_k: f64,
    /// Air specific heat `c_p,air` (kJ / (kg · K)), typical ~1.05.
    pub cp_air_kj_kg_k: f64,
    /// Supplied dry-air oxygen mass fraction. It converts actual required O2
    /// mass to thermal air demand; inert-air species are not material outputs.
    pub air_oxygen_mass_frac: f64,
    /// Dispersion steam specific heat `c_p,stm` (kJ / (kg · K)), typical ~2.1.
    pub cp_steam_kj_kg_k: f64,
    /// Oil feed vaporization + sensible + endothermic cracking heat demand (kJ / kg oil).
    pub oil_heat_demand_kj_kg: f64,
    /// Hydrogen mass fraction of coke (typical 0.06–0.08).
    pub coke_h_mass_frac: f64,
    /// Regenerator ambient heat loss (kW).
    pub regen_heat_loss_kw: f64,
    /// IOW limits (K): riser outlet temperature `[rot_min_k, rot_max_k]` and regen dense bed `t_rg_max_k`.
    pub rot_min_k: f64,
    pub rot_max_k: f64,
    pub t_rg_min_k: f64,
    pub t_rg_max_k: f64,
    /// Hard equipment limits: air blower max mass flow (kg/s) and catalyst circulation max (kg/s).
    pub air_blower_max_kg_s: f64,
    pub max_cat_to_oil: f64,
    /// Maximum allowed relative heat-balance residual.
    pub heat_balance_tol_rel: f64,
}

impl Default for FccL1Card {
    fn default() -> Self {
        Self {
            kinetics: FourLumpKinetics::default(),
            mode: RegeneratorMode::FullBurn {
                co_to_co2_ratio: 0.005,
                excess_o2_frac: 0.02,
            },
            cp_cat_kj_kg_k: 1.12,
            cp_air_kj_kg_k: 1.05,
            air_oxygen_mass_frac: 0.232,
            cp_steam_kj_kg_k: 2.10,
            oil_heat_demand_kj_kg: 1_350.0,
            coke_h_mass_frac: 0.07,
            regen_heat_loss_kw: 1_500.0,
            rot_min_k: 773.15,   // 500 °C
            rot_max_k: 813.15,   // 540 °C
            t_rg_min_k: 933.15,  // 660 °C
            t_rg_max_k: 1033.15, // 760 °C
            air_blower_max_kg_s: 120.0,
            max_cat_to_oil: 10.0,
            heat_balance_tol_rel: 1e-4,
        }
    }
}

/// Operating point and exact integer feed element inventory (`µmol` over one step) for FCC step.
#[derive(Clone, Debug, PartialEq)]
pub struct FccStepInput {
    /// Dispersion steam mass flow rate (kg / s) and inlet temperature (K).
    pub steam_kg_s: f64,
    pub steam_inlet_k: f64,
    /// Riser outlet temperature target (K).
    pub rot_k: f64,
    /// Riser residence time (s), typical 2–4 s.
    pub residence_s: f64,
    /// Regenerator air blower inlet temperature (K).
    pub air_inlet_k: f64,
    /// Catalyst cooler heat removal duty (kW >= 0).
    pub cat_cooler_kw: f64,
    /// Step duration (s). Oil mass flow is derived from the exact feed inventory
    /// and the caller's pinned atomic weights divided by this duration.
    pub step_seconds: f64,
    /// Exact integer feed element inventory (`µmol` of C, H, S, N) for this step.
    pub feed_c_umol: i128,
    pub feed_h_umol: i128,
    pub feed_s_umol: i128,
    pub feed_n_umol: i128,
    /// Fraction of feed sulfur that deposits on coke (`0..=1`); the remainder
    /// stays in the aggregate hydrocarbon product inventory.
    pub s_to_coke_frac: f64,
    /// Fraction of feed nitrogen that deposits on coke (`0..=1`).
    pub n_to_coke_frac: f64,
}

/// Errors raised by `FccL1Card::solve`.
#[derive(Debug, PartialEq, Eq)]
pub enum FccError {
    InvalidCard {
        detail: &'static str,
    },
    /// FORL-REF-110 (`forl-unitops`): ROT or regenerator dense-bed temperature outside IOW.
    OutsideEnvelopeOrIow {
        detail: String,
    },
    /// FORL-REF-111 (`forl-unitops`): air blower or catalyst circulation hard limit exceeded.
    CapacityExceeded {
        detail: String,
    },
    /// FORL-REF-108 (`forl-unitops`): the kinetic coke cannot be supplied by the inventory.
    MaterialInfeasible {
        detail: &'static str,
    },
    /// FORL-REF-107 (`forl-unitops`): the bounded coupled solve did not converge.
    HeatBalanceUnconverged,
    Apportionment(ApportionmentError),
    /// The pinned mass basis is missing a required weight or exceeds checked arithmetic.
    Inventory(InventoryError),
}

impl FccError {
    /// Unit-owned refusals and unchanged upstream arithmetic refusal codes.
    #[must_use]
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OutsideEnvelopeOrIow { .. } => Some(110),
            Self::CapacityExceeded { .. } => Some(111),
            Self::MaterialInfeasible { .. } => Some(108),
            Self::HeatBalanceUnconverged => Some(107),
            Self::Apportionment(_) => Some(ApportionmentError::CODE),
            Self::Inventory(InventoryError::Overflow) => Some(102),
            _ => None,
        }
    }

    #[must_use]
    pub const fn raised_by(&self) -> &'static str {
        match self {
            Self::Inventory(_) => "forl-stream",
            Self::Apportionment(_) => ApportionmentError::RAISED_BY,
            _ => "forl-unitops",
        }
    }
}

impl fmt::Display for FccError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCard { detail } => write!(f, "invalid FCC card: {detail}"),
            Self::OutsideEnvelopeOrIow { detail } => write!(f, "FORL-REF-110: {detail}"),
            Self::CapacityExceeded { detail } => write!(f, "FORL-REF-111: {detail}"),
            Self::MaterialInfeasible { detail } => write!(f, "FORL-REF-108: {detail}"),
            Self::HeatBalanceUnconverged => {
                write!(f, "coupled FCC heat-coke balance did not converge")
            }
            Self::Apportionment(e) => e.fmt(f),
            Self::Inventory(e) => write!(f, "FCC material inventory: {e:?}"),
        }
    }
}

impl std::error::Error for FccError {}

/// Four-lump mass-fraction yields (`y_vgo + y_gasoline + y_gas + y_coke == 1.0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FourLumpYields {
    pub unconverted_vgo: f64,
    pub gasoline: f64,
    pub gas: f64,
    pub coke: f64,
}

/// Exact integer step element inventory (`µmol` of C, H, S, N, O).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ElementInventoryUmol {
    pub c: i128,
    pub h: i128,
    pub s: i128,
    pub n: i128,
    pub o: i128,
}

impl ElementInventoryUmol {
    /// Derive exact mass from the caller's pinned weights, converting this
    /// card's micromoles to the stream ledger's nanomoles with checked arithmetic.
    pub fn mass_fg(self, weights: &AtomicWeights) -> Result<i128, InventoryError> {
        let mut elements = ElementInventory::default();
        for (atomic_number, amount_umol) in [
            (6usize, self.c),
            (1, self.h),
            (16, self.s),
            (7, self.n),
            (8, self.o),
        ] {
            elements.atoms_nmol[atomic_number] = amount_umol
                .checked_mul(1_000)
                .ok_or(InventoryError::Overflow)?;
        }
        weights.mass_fg(&elements)
    }

    #[must_use]
    pub const fn add(self, rhs: Self) -> Self {
        Self {
            c: self.c + rhs.c,
            h: self.h + rhs.h,
            s: self.s + rhs.s,
            n: self.n + rhs.n,
            o: self.o + rhs.o,
        }
    }
}

/// Exact integer regenerator flue-gas species (`µmol` per step; feeds `forl-emissions` `SourceClass::FccRegenerator`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlueGasUmol {
    pub co2: i128,
    pub co: i128,
    pub h2o: i128,
    pub so2: i128,
    pub n2_from_coke: i128,
    pub o2_excess: i128,
    /// Exact O2 required for this modeled burn (`µmol` of O2 molecules).
    /// An actual-air inlet adapter must separately supply and debit this amount.
    pub air_o2_in: i128,
}

impl FlueGasUmol {
    /// Exact atomic element tally of the flue gas (`C, H, S, N, O` in `µmol` of atoms).
    #[must_use]
    pub const fn elements(self) -> ElementInventoryUmol {
        ElementInventoryUmol {
            c: self.co2 + self.co,
            h: 2 * self.h2o,
            s: self.so2,
            n: 2 * self.n2_from_coke,
            o: 2 * self.co2 + self.co + self.h2o + 2 * self.so2 + 2 * self.o2_excess,
        }
    }
}

/// Reduced FCC result with exact hydrocarbon-feed/required-O2 material closure.
#[derive(Clone, Debug, PartialEq)]
pub struct FccStepOutput {
    /// Exact CHSN feed mass, derived with the caller's pinned atomic weights.
    pub feed_mass_fg: i128,
    /// The feed mass divided by the declared step duration, in kg/s.
    pub oil_feed_kg_s: f64,
    /// Identity of the weight edition and actual weight values used for this step.
    pub atomic_weights_digest: Digest32,
    /// Exact mass of the coke actually converted to the modeled flue species.
    pub coke_mass_fg: i128,
    /// Exact mass of required inlet oxygen, including the retained excess O2.
    pub air_oxygen_mass_fg: i128,
    /// Floating display of the unprojected kinetic coke mass; not an exact ledger value.
    pub kinetic_coke_target_mass_fg: f64,
    /// Exact floor of feed mass times the supplied binary64 kinetic coke fraction.
    pub kinetic_coke_target_floor_fg: i128,
    /// Nonnegative floor-target minus realized coke mass, subtracted in i128
    /// before conversion to f64. The unfloored target has an additional <1 fg loss.
    pub coke_mass_residual_fg: f64,
    /// Conservative display of the strict one-C plus four-H mass-grain bound
    /// on the floored-target loss. Exact verification uses the two integer masses.
    pub coke_mass_quantization_bound_fg: f64,
    pub yields: FourLumpYields,
    pub regen_temp_k: f64,
    pub cat_to_oil: f64,
    pub cat_circulation_kg_s: f64,
    pub delta_coke_wt_frac: f64,
    /// Absolute difference between realized coke rate and catalyst rate times
    /// the coke loading used by kinetics, checked against grain plus float roundoff.
    pub coke_coupling_residual_kg_s: f64,
    pub coke_burn_kg_s: f64,
    pub air_required_kg_s: f64,
    pub heat_generated_kw: f64,
    pub heat_removed_kw: f64,
    pub heat_residual_rel: f64,
    /// Exact hydrocarbon product elements (`unconverted + gasoline + gas`, excluding burned coke).
    pub hydrocarbon_products: ElementInventoryUmol,
    /// Exact burned coke elements selected from the kinetic total-mass target.
    pub burned_coke: ElementInventoryUmol,
    /// Exact flue gas species from burning `burned_coke` with `air_o2_in`.
    pub flue_gas: FlueGasUmol,
}

/// Integrate Lee–Chen–Kwong four-lump kinetics with Froment decay using fixed 20-step RK4 (C1 deterministic).
#[must_use]
pub fn integrate_four_lump_rk4(
    kin: &FourLumpKinetics,
    t_k: f64,
    residence_s: f64,
    delta_coke_wt_frac: f64,
) -> FourLumpYields {
    let rate = |k0: f64, ea: f64| kin.activity * k0 * det::exp(-ea / (R_GAS_J_MOL_K * t_k));
    let k12 = rate(kin.k12_0, kin.e12_j_mol);
    let k13 = rate(kin.k13_0, kin.e13_j_mol);
    let k14 = rate(kin.k14_0, kin.e14_j_mol);
    let k23 = rate(kin.k23_0, kin.e23_j_mol);
    let k24 = rate(kin.k24_0, kin.e24_j_mol);
    let phi = det::exp(-kin.decay_kc * delta_coke_wt_frac.max(0.0));

    let rhs = |y: [f64; 4]| -> [f64; 4] {
        let y1 = y[0];
        let y2 = y[1];
        let y1_sq = y1 * y1;
        let dy1 = -(k12 + k13 + k14) * y1_sq * phi;
        let dy2 = (k12 * y1_sq - (k23 + k24) * y2) * phi;
        let dy3 = (k13 * y1_sq + k23 * y2) * phi;
        let dy4 = (k14 * y1_sq + k24 * y2) * phi;
        [dy1, dy2, dy3, dy4]
    };

    const STEPS: usize = 20;
    let h = residence_s / (STEPS as f64);
    let mut y = [1.0, 0.0, 0.0, 0.0];
    for _ in 0..STEPS {
        let k1 = rhs(y);
        let y_a = [
            y[0] + 0.5 * h * k1[0],
            y[1] + 0.5 * h * k1[1],
            y[2] + 0.5 * h * k1[2],
            y[3] + 0.5 * h * k1[3],
        ];
        let k2 = rhs(y_a);
        let y_b = [
            y[0] + 0.5 * h * k2[0],
            y[1] + 0.5 * h * k2[1],
            y[2] + 0.5 * h * k2[2],
            y[3] + 0.5 * h * k2[3],
        ];
        let k3 = rhs(y_b);
        let y_c = [
            y[0] + h * k3[0],
            y[1] + h * k3[1],
            y[2] + h * k3[2],
            y[3] + h * k3[3],
        ];
        let k4 = rhs(y_c);
        for i in 0..4 {
            y[i] += (h / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
        }
    }
    FourLumpYields {
        unconverted_vgo: y[0],
        gasoline: y[1],
        gas: y[2],
        coke: y[3],
    }
}

impl FccL1Card {
    /// Validate the reduced-model parameters before a standalone solve or
    /// admission of a material-coupled network adapter.
    pub fn validate(&self) -> Result<(), FccError> {
        self.mode.validate()?;
        if !self.cp_cat_kj_kg_k.is_finite()
            || !self.cp_air_kj_kg_k.is_finite()
            || !self.air_oxygen_mass_frac.is_finite()
            || !self.cp_steam_kj_kg_k.is_finite()
            || !self.oil_heat_demand_kj_kg.is_finite()
            || !self.coke_h_mass_frac.is_finite()
            || !self.regen_heat_loss_kw.is_finite()
            || !self.rot_min_k.is_finite()
            || !self.rot_max_k.is_finite()
            || !self.t_rg_min_k.is_finite()
            || !self.t_rg_max_k.is_finite()
            || !self.air_blower_max_kg_s.is_finite()
            || !self.max_cat_to_oil.is_finite()
            || !self.heat_balance_tol_rel.is_finite()
            || self.cp_cat_kj_kg_k <= 0.0
            || self.cp_air_kj_kg_k <= 0.0
            || self.air_oxygen_mass_frac <= 0.0
            || self.air_oxygen_mass_frac > 1.0
            || self.cp_steam_kj_kg_k <= 0.0
            || self.oil_heat_demand_kj_kg <= 0.0
            || !(0.0..0.5).contains(&self.coke_h_mass_frac)
            || self.regen_heat_loss_kw < 0.0
            || self.rot_min_k <= 0.0
            || self.rot_min_k > self.rot_max_k
            || self.t_rg_min_k <= 0.0
            || self.t_rg_min_k > self.t_rg_max_k
            || self.air_blower_max_kg_s <= 0.0
            || self.max_cat_to_oil <= 0.0
            || self.heat_balance_tol_rel <= 0.0
            || !self.kinetics.activity.is_finite()
            || self.kinetics.activity <= 0.0
            || !self.kinetics.decay_kc.is_finite()
            || self.kinetics.decay_kc < 0.0
            || [
                self.kinetics.k12_0,
                self.kinetics.k13_0,
                self.kinetics.k14_0,
                self.kinetics.k23_0,
                self.kinetics.k24_0,
                self.kinetics.e12_j_mol,
                self.kinetics.e13_j_mol,
                self.kinetics.e14_j_mol,
                self.kinetics.e23_j_mol,
                self.kinetics.e24_j_mol,
            ]
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
        {
            return Err(FccError::InvalidCard {
                detail: "FCC card parameters must be finite and within physical bounds",
            });
        }
        Ok(())
    }

    /// Coupled reactor–regenerator solve with exact integer element closure (§17.3, INV-PS-05).
    /// Feed mass and oil rate come only from the supplied step inventory, pinned
    /// atomic weights and duration; there is no independent oil-flow declaration.
    pub fn solve(
        &self,
        input: &FccStepInput,
        weights: &AtomicWeights,
    ) -> Result<FccStepOutput, FccError> {
        self.validate()?;
        if !input.steam_kg_s.is_finite()
            || !input.steam_inlet_k.is_finite()
            || !input.rot_k.is_finite()
            || !input.residence_s.is_finite()
            || !input.air_inlet_k.is_finite()
            || !input.cat_cooler_kw.is_finite()
            || !input.step_seconds.is_finite()
            || !input.s_to_coke_frac.is_finite()
            || !input.n_to_coke_frac.is_finite()
            || input.steam_kg_s < 0.0
            || input.steam_inlet_k <= 0.0
            || input.rot_k <= 0.0
            || input.air_inlet_k <= 0.0
            || input.cat_cooler_kw < 0.0
            || input.residence_s <= 0.0
            || input.step_seconds <= 0.0
            || input.feed_c_umol <= 0
            || input.feed_h_umol <= 0
            || input.feed_s_umol < 0
            || input.feed_n_umol < 0
            || !(0.0..=1.0).contains(&input.s_to_coke_frac)
            || !(0.0..=1.0).contains(&input.n_to_coke_frac)
        {
            return Err(FccError::InvalidCard {
                detail: "non-finite, non-positive feed/residence/step, or invalid sulfur/nitrogen partition",
            });
        }

        // All four feed accounts use the same caller-pinned mass basis as the
        // stream ledger. Convert µmol to nmol before entering its checked mass
        // calculation; never infer mass from an independent flow-rate field.
        let mut feed_elements = ElementInventory::default();
        for (atomic_number, amount_umol) in [
            (6usize, input.feed_c_umol),
            (1, input.feed_h_umol),
            (16, input.feed_s_umol),
            (7, input.feed_n_umol),
        ] {
            feed_elements.atoms_nmol[atomic_number] = amount_umol
                .checked_mul(1_000)
                .ok_or(FccError::Inventory(InventoryError::Overflow))?;
        }
        let feed_mass_fg = weights
            .mass_fg(&feed_elements)
            .map_err(FccError::Inventory)?;
        let oil_feed_kg_s = (feed_mass_fg as f64 / 1.0e18) / input.step_seconds;
        if feed_mass_fg <= 0 || !oil_feed_kg_s.is_finite() || oil_feed_kg_s <= 0.0 {
            return Err(FccError::InvalidCard {
                detail: "derived oil feed rate must be finite and positive",
            });
        }

        if !(self.rot_min_k..=self.rot_max_k).contains(&input.rot_k) {
            return Err(FccError::OutsideEnvelopeOrIow {
                detail: format!(
                    "ROT {:.2} K outside [{:.2}, {:.2}] K",
                    input.rot_k, self.rot_min_k, self.rot_max_k
                ),
            });
        }

        // Riser heat duty supplied by circulating hot catalyst (kW).
        let q_riser_kw = oil_feed_kg_s * self.oil_heat_demand_kj_kg
            + input.steam_kg_s * self.cp_steam_kj_kg_k * (input.rot_k - input.steam_inlet_k);
        if !q_riser_kw.is_finite() || q_riser_kw <= 0.0 {
            return Err(FccError::InvalidCard {
                detail: "riser heat demand must be finite and positive",
            });
        }

        let material = CokeMaterialBasis::new(input, weights, feed_mass_fg)?;

        // Every temperature trial uses its own exact coke/flue projection. The
        // same coke sets catalyst loading, released C/H heat and required air.
        let eval_at_trg = |t_rg: f64| -> Result<CoupledPoint, FccError> {
            let f_cat = q_riser_kw / (self.cp_cat_kj_kg_k * (t_rg - input.rot_k));
            let cat_to_oil = f_cat / oil_feed_kg_s;
            if !f_cat.is_finite()
                || f_cat <= 0.0
                || !cat_to_oil.is_finite()
                || cat_to_oil <= 0.0
            {
                return Err(FccError::HeatBalanceUnconverged);
            }
            let mut delta_coke = 0.007;
            // The legacy continuous iteration only proposes a starting coke
            // loading. A fixed initial loading can demand unavailable atoms
            // even when this temperature has a feasible coupled solution.
            // No predictor mass, air or heat can enter an accepted result:
            // the exact projection and grain-bounded loop below decide that.
            for _ in 0..25 {
                let yields = integrate_four_lump_rk4(
                    &self.kinetics,
                    input.rot_k,
                    input.residence_s,
                    delta_coke,
                );
                validate_yields(yields)?;
                let next_delta = yields.coke / cat_to_oil;
                delta_coke = 0.5 * delta_coke + 0.5 * next_delta;
                if !delta_coke.is_finite() || delta_coke <= 0.0 {
                    return Err(FccError::HeatBalanceUnconverged);
                }
            }
            for _ in 0..80 {
                let yields = integrate_four_lump_rk4(
                    &self.kinetics,
                    input.rot_k,
                    input.residence_s,
                    delta_coke,
                );
                validate_yields(yields)?;
                let projection = material.project(self, input, yields.coke)?;
                if projection.coke_burn_kg_s <= 0.0 || projection.heat_generated_kw <= 0.0 {
                    return Err(FccError::MaterialInfeasible {
                        detail: "kinetic coke has no representable C/H combustion heat",
                    });
                }
                let loading_coke_rate = f_cat * delta_coke;
                let coke_coupling_residual_kg_s =
                    (projection.coke_burn_kg_s - loading_coke_rate).abs();
                let grain_rate = (projection.coke_mass_quantization_bound_fg / 1.0e18)
                    / input.step_seconds;
                let roundoff_rate = 32.0
                    * f64::EPSILON
                    * projection.coke_burn_kg_s.abs().max(loading_coke_rate.abs());
                let coupling_limit = grain_rate + roundoff_rate;
                if !coke_coupling_residual_kg_s.is_finite() || !coupling_limit.is_finite() {
                    return Err(FccError::HeatBalanceUnconverged);
                }
                if coke_coupling_residual_kg_s <= coupling_limit {
                    let q_rem = projection.air_required_kg_s
                        * self.cp_air_kj_kg_k
                        * (t_rg - input.air_inlet_k)
                        + q_riser_kw
                        + input.cat_cooler_kw
                        + self.regen_heat_loss_kw;
                    let residual_kw = projection.heat_generated_kw - q_rem;
                    if !q_rem.is_finite() || !residual_kw.is_finite() {
                        return Err(FccError::HeatBalanceUnconverged);
                    }
                    return Ok(CoupledPoint {
                        residual_kw,
                        yields,
                        cat_to_oil,
                        cat_circulation_kg_s: f_cat,
                        delta_coke_wt_frac: delta_coke,
                        coke_coupling_residual_kg_s,
                        heat_removed_kw: q_rem,
                        projection,
                    });
                }
                let next_delta = projection.coke_burn_kg_s / f_cat;
                delta_coke = 0.5 * delta_coke + 0.5 * next_delta;
                if !delta_coke.is_finite() || delta_coke <= 0.0 {
                    return Err(FccError::HeatBalanceUnconverged);
                }
            }
            Err(FccError::HeatBalanceUnconverged)
        };

        // Bracket beyond the IOW so excursions are reported, never clamped.
        // If an endpoint is materially infeasible, retain the bounded search
        // for an adjacent pair of feasible trials from the original solver.
        let mut lo = input.rot_k + 50.0;
        let mut hi = 1_250.0;
        if lo >= hi {
            return Err(FccError::HeatBalanceUnconverged);
        }
        let residual_at = |temperature| eval_at_trg(temperature).map(|point| point.residual_kw);
        let (mut f_lo, f_hi) = match (residual_at(lo), residual_at(hi)) {
            (Ok(low), Ok(high)) => (low, high),
            (low, high) => {
                // An endpoint's coke may exceed available H or carry less
                // mass than its S/N while an interior heat root is feasible.
                // Material failures reset adjacency; all other errors retain
                // their refusal rather than being hidden by a grid search.
                let mut material_error = FccError::HeatBalanceUnconverged;
                for endpoint in [low, high] {
                    if let Err(error) = endpoint {
                        match error {
                            FccError::MaterialInfeasible { .. } => material_error = error,
                            _ => return Err(error),
                        }
                    }
                }
                let mut previous: Option<(f64, f64)> = None;
                let mut bracket = None;
                let mut saw_feasible = false;
                for sample in 0..=64 {
                    let temperature = lo + (hi - lo) * f64::from(sample) / 64.0;
                    match residual_at(temperature) {
                        Ok(residual) => {
                            saw_feasible = true;
                            if residual == 0.0 {
                                bracket = Some((temperature, temperature, residual, residual));
                                break;
                            }
                            if let Some((last_temperature, last_residual)) = previous {
                                if last_residual.is_sign_positive() != residual.is_sign_positive() {
                                    bracket = Some((
                                        last_temperature,
                                        temperature,
                                        last_residual,
                                        residual,
                                    ));
                                    break;
                                }
                            }
                            previous = Some((temperature, residual));
                        }
                        Err(FccError::MaterialInfeasible { .. }) => previous = None,
                        Err(error) => return Err(error),
                    }
                }
                let Some((new_lo, new_hi, low, high)) = bracket else {
                    return Err(if saw_feasible {
                        FccError::HeatBalanceUnconverged
                    } else {
                        material_error
                    });
                };
                lo = new_lo;
                hi = new_hi;
                (low, high)
            }
        };
        if f_lo != 0.0 && f_hi != 0.0 && f_lo.is_sign_positive() == f_hi.is_sign_positive() {
            return Err(FccError::HeatBalanceUnconverged);
        }
        if f_lo == 0.0 {
            hi = lo;
        } else if f_hi == 0.0 {
            lo = hi;
        } else {
            for _ in 0..80 {
                let mid = 0.5 * (lo + hi);
                let f_mid = eval_at_trg(mid)?.residual_kw;
                if f_mid == 0.0 || (hi - lo) < 1e-9 {
                    lo = mid;
                    hi = mid;
                    break;
                }
                if f_lo.is_sign_positive() != f_mid.is_sign_positive() {
                    hi = mid;
                } else {
                    lo = mid;
                    f_lo = f_mid;
                }
            }
        }
        let t_rg = 0.5 * (lo + hi);
        let point = eval_at_trg(t_rg)?;
        let heat_residual_rel = point.residual_kw.abs() / point.projection.heat_generated_kw;
        // A narrow bracket is not proof of a root: exact material projection
        // is discontinuous at coarse grain. Recheck the actual thermal residual.
        if !heat_residual_rel.is_finite() || heat_residual_rel > self.heat_balance_tol_rel {
            return Err(FccError::HeatBalanceUnconverged);
        }

        // Enforce physical IOW and equipment limits after the coupled solve.
        if t_rg < self.t_rg_min_k || t_rg > self.t_rg_max_k {
            return Err(FccError::OutsideEnvelopeOrIow {
                detail: format!(
                    "regenerator dense-bed temperature {t_rg:.2} K outside [{:.2}, {:.2}] K",
                    self.t_rg_min_k, self.t_rg_max_k
                ),
            });
        }
        if point.projection.air_required_kg_s > self.air_blower_max_kg_s {
            return Err(FccError::CapacityExceeded {
                detail: format!(
                    "regenerator air demand {:.2} kg/s exceeds blower max {:.2} kg/s",
                    point.projection.air_required_kg_s, self.air_blower_max_kg_s
                ),
            });
        }
        if point.cat_to_oil > self.max_cat_to_oil {
            return Err(FccError::CapacityExceeded {
                detail: format!(
                    "catalyst-to-oil ratio {:.2} exceeds max {:.2}",
                    point.cat_to_oil, self.max_cat_to_oil
                ),
            });
        }

        Ok(FccStepOutput {
            feed_mass_fg,
            oil_feed_kg_s,
            atomic_weights_digest: weights.digest(),
            coke_mass_fg: point.projection.coke_mass_fg,
            air_oxygen_mass_fg: point.projection.air_oxygen_mass_fg,
            kinetic_coke_target_mass_fg: feed_mass_fg as f64 * point.yields.coke,
            kinetic_coke_target_floor_fg: point.projection.kinetic_coke_target_floor_fg,
            coke_mass_residual_fg: point.projection.coke_mass_residual_fg,
            coke_mass_quantization_bound_fg: point.projection.coke_mass_quantization_bound_fg,
            yields: point.yields,
            regen_temp_k: t_rg,
            cat_to_oil: point.cat_to_oil,
            cat_circulation_kg_s: point.cat_circulation_kg_s,
            delta_coke_wt_frac: point.delta_coke_wt_frac,
            coke_coupling_residual_kg_s: point.coke_coupling_residual_kg_s,
            coke_burn_kg_s: point.projection.coke_burn_kg_s,
            air_required_kg_s: point.projection.air_required_kg_s,
            heat_generated_kw: point.projection.heat_generated_kw,
            heat_removed_kw: point.heat_removed_kw,
            heat_residual_rel,
            hydrocarbon_products: point.projection.hydrocarbon_products,
            burned_coke: point.projection.burned_coke,
            flue_gas: point.projection.flue_gas,
        })
    }
}

struct CoupledPoint {
    residual_kw: f64,
    yields: FourLumpYields,
    cat_to_oil: f64,
    cat_circulation_kg_s: f64,
    delta_coke_wt_frac: f64,
    coke_coupling_residual_kg_s: f64,
    heat_removed_kw: f64,
    projection: CokeProjection,
}

fn validate_yields(yields: FourLumpYields) -> Result<(), FccError> {
    let fractions = [
        yields.unconverted_vgo,
        yields.gasoline,
        yields.gas,
        yields.coke,
    ];
    if fractions
        .iter()
        .any(|fraction| !fraction.is_finite() || !(0.0..=1.0).contains(fraction))
        || (fractions.iter().sum::<f64>() - 1.0).abs() > 128.0 * f64::EPSILON
    {
        return Err(FccError::HeatBalanceUnconverged);
    }
    Ok(())
}

/// Oracle O-10 (§17.2, Jechura): multi-base delta-base yield evaluation
/// `y = base + sum_i (delta_i * activity_i)`.
#[must_use]
pub fn delta_base_yield(base: f64, deltas_and_activities: &[(f64, f64)]) -> f64 {
    let mut y = base;
    for &(delta, activity) in deltas_and_activities {
        y += delta * activity;
    }
    y
}

/// Oracle O-27 (§19.6, EPA Subpart Y Eq Y-8): reported-lane FCC regenerator CO2 (metric tonnes).
/// `CO2_t = q_bbl * cbf_kg_per_bbl * 0.001 * carbon_fraction * (44.0 / 12.0)`.
#[must_use]
pub fn subpart_y_eq_y8_co2_tonnes(q_bbl: f64, cbf_kg_per_bbl: f64, carbon_fraction: f64) -> f64 {
    q_bbl * cbf_kg_per_bbl * 0.001 * carbon_fraction * (44.0 / 12.0)
}
