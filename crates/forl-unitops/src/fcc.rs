//! L1 fluid catalytic cracker `card:fcc:l1:four-lump@3.0.0`: riser and regenerator solved together, exact integer element
//! conservation, and the O-10 and O-27 oracles (§17.3, §19.6; BD-113, RC-33.2).
//!
//! - The riser is `fcc::riser`: published four-lump kinetics in an adiabatic plug flow, with two factors fitted to a plant.
//! - The regenerator warms its air to flue gas with FrankenSim's gas data (`fs-thermochem`).
//! - The riser outlet temperature is held. The catalyst circulation and the regenerator temperature follow from it.
//! - Kinetic total coke mass is projected onto actual CHSN material before its
//!   combustion heat and oxygen demand enter the coupled solve. The projection's
//!   exact target, realized mass and bounded grain loss are retained in the result.
//! - The material boundary is hydrocarbon feed plus required oxygen versus retained
//!   hydrocarbons plus modeled coke flue gas. Dry-air inerts and dispersion-steam
//!   material are outside this reduced model. Heat uses the supplied C/H LHV law;
//!   it does not provide sulfur-oxidation heat or a complete plant first-law model.

mod material;
pub mod network;
mod riser;

pub use riser::{FourLumpKinetics, RiserContact, RiserFeed, RiserOutlet};

use forl_balance::ApportionmentError;
use forl_stream::{AtomicWeights, ElementInventory, InventoryError};
use forl_thermo_bridge::gas::{GasData, GasError};
use forl_types::Digest32;
use material::{CokeMaterialBasis, CokeProjection};
use riser::root;
use std::fmt;
use std::sync::LazyLock;

/// Canonical card identifier (§17.3; BD-113).
pub const FCC_L1_CARD_ID: &str = "card:fcc:l1:four-lump@3.0.0";

/// Universal gas constant (J / (mol · K)).
const R_GAS_J_MOL_K: f64 = 8.314_462_618; // numbers: exact

/// Heats of combustion to CO2, CO and water vapour, MJ per kg of carbon or hydrogen: the heats of formation at 298.15 K in
/// GRI-Mech 3.0 (393.51, 110.53 and 241.82 kJ/mol) over the atomic masses. That gives 119.95 for hydrogen.
pub const DH_C_TO_CO2_MJ_KG: f64 = 32.76; // numbers: published (GRI-Mech 3.0)
pub const DH_C_TO_CO_MJ_KG: f64 = 9.20; // numbers: published (GRI-Mech 3.0)
pub const DH_H_TO_H2O_MJ_KG: f64 = 119.9; // numbers: published (GRI-Mech 3.0)

/// Regenerator combustion regime (R1-agy_1-02: never substitute Arthur's surface ratio for full burn).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RegeneratorMode {
    /// Complete combustion with CO promoter (`rho = CO/CO2` in `[0.0001, 0.02]`). `excess_o2_frac` is what a plant's analyzer
    /// reads: oxygen's share of the dry flue gas by volume, 1–3% as a rule.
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

    // numbers: invented
    pub fn validate(self) -> Result<(), FccError> {
        match self {
            Self::FullBurn {
                co_to_co2_ratio,
                excess_o2_frac,
            } => {
                if !co_to_co2_ratio.is_finite() || !excess_o2_frac.is_finite() {
                    return Err(NO_NUMBER);
                }
                if !(0.0001..=0.02).contains(&co_to_co2_ratio)
                    || !(0.01..=0.05).contains(&excess_o2_frac)
                {
                    return Err(FccError::OutsideBox {
                        detail: "FullBurn requires CO/CO2 in [0.0001, 0.02] and excess O2 in [0.01, 0.05]",
                    });
                }
            }
            Self::PartialBurn { co_to_co2_ratio } => {
                if !co_to_co2_ratio.is_finite() {
                    return Err(NO_NUMBER);
                }
                if !(0.1..=1.5).contains(&co_to_co2_ratio) {
                    return Err(FccError::OutsideBox {
                        detail: "PartialBurn requires CO/CO2 in [0.1, 1.5]",
                    });
                }
            }
        }
        Ok(())
    }
}

/// Complete L1 FCC unit card (`card:fcc:l1:four-lump@3.0.0`).
#[derive(Clone, Debug, PartialEq)]
pub struct FccL1Card {
    pub kinetics: FourLumpKinetics,
    pub mode: RegeneratorMode,
    /// Catalyst specific heat (kJ / (kg · K)).
    pub cp_cat_kj_kg_k: f64,
    /// Coke specific heat (kJ / (kg · K)). The coke enters the regenerator as hot as the riser's outlet.
    pub cp_coke_kj_kg_k: f64,
    /// Supplied dry-air oxygen mass fraction. It converts actual required O2
    /// mass to thermal air demand; inert-air species are not material outputs.
    pub air_oxygen_mass_frac: f64,
    /// Dispersion steam specific heat (kJ / (kg · K)).
    pub cp_steam_kj_kg_k: f64,
    /// The oil as liquid feed and as vapor (kJ / (kg · K)), and its boiling: temperature (K) and heat (kJ / kg).
    pub cp_oil_liquid_kj_kg_k: f64,
    pub cp_oil_vapor_kj_kg_k: f64,
    pub oil_vaporization_k: f64,
    pub oil_vaporization_kj_kg: f64,
    /// Hydrogen mass fraction of coke (typical 0.06–0.08).
    pub coke_h_mass_frac: f64,
    /// Regenerator ambient heat loss (kW). An assumption about the unit, like the coke's hydrogen above.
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
    /// Ali and Rohani's unit, whose heat capacities and boiling point their readers print (`tests/fixtures/plant`). The rest,
    /// from the regenerator mode down to the limits, is typical and not that unit's. numbers: invented
    fn default() -> Self {
        Self {
            kinetics: FourLumpKinetics::default(),
            mode: RegeneratorMode::FullBurn {
                co_to_co2_ratio: 0.005,
                excess_o2_frac: 0.02,
            },
            cp_cat_kj_kg_k: 1.15,   // numbers: published (Sharma 2011, p. 34)
            cp_coke_kj_kg_k: 1.087, // numbers: published (Ali and Rohani 2010, p. 3)
            air_oxygen_mass_frac: 0.232, // numbers: exact (oxygen in dry air, rounded)
            cp_steam_kj_kg_k: 1.90, // numbers: published (Ali and Rohani 2010, p. 3)
            cp_oil_liquid_kj_kg_k: 2.67, // numbers: published (Sharma 2011, p. 34)
            cp_oil_vapor_kj_kg_k: 3.30, // numbers: published (Ali and Rohani 2010, p. 3)
            oil_vaporization_k: 698.0, // numbers: published (Ali and Rohani 2010, p. 3)
            oil_vaporization_kj_kg: 190.0, // numbers: published (Ali and Rohani 2010, p. 3)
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
    /// Liquid oil inlet temperature (K), below the card's vaporization temperature.
    pub oil_inlet_k: f64,
    pub contact: RiserContact,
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
    /// A number of the card or of the step that no plant can have. The caller's mistake, so it has no code.
    InvalidCard {
        detail: &'static str,
    },
    /// FORL-REF-106 (`forl-unitops`): the regenerator burns outside the CO/CO2 and O2 for which the card speaks.
    OutsideBox {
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
    /// FORL-REF-108 (`forl-unitops`): the riser asks for more heat than its own coke can give.
    HeatInfeasible {
        detail: String,
    },
    /// FORL-REF-106 (`forl-unitops`): a temperature that FrankenSim's gas data do not cover.
    GasData {
        detail: String,
    },
    /// FORL-REF-107 (`forl-unitops`): the bounded coupled solve did not converge.
    HeatBalanceUnconverged,
    /// FORL-REF-107 (`forl-unitops`): the oil cracks too fast for the riser's fixed number of steps to follow.
    RiserUnresolved,
    Apportionment(ApportionmentError),
    /// The pinned mass basis is missing a required weight or exceeds checked arithmetic.
    Inventory(InventoryError),
}

const NO_NUMBER: FccError = FccError::InvalidCard {
    detail: "CO/CO2 and excess O2 must be finite",
};

impl FccError {
    /// Unit-owned refusals and unchanged upstream arithmetic refusal codes.
    #[must_use]
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OutsideEnvelopeOrIow { .. } => Some(110),
            Self::CapacityExceeded { .. } => Some(111),
            Self::MaterialInfeasible { .. } | Self::HeatInfeasible { .. } => Some(108),
            Self::HeatBalanceUnconverged | Self::RiserUnresolved => Some(107),
            Self::GasData { .. } | Self::OutsideBox { .. } => Some(106),
            Self::Apportionment(_) => Some(ApportionmentError::CODE),
            Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::InvalidCard { .. } | Self::Inventory(_) => None,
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
            Self::HeatInfeasible { detail } => write!(f, "FORL-REF-108: {detail}"),
            Self::GasData { detail } => write!(f, "FORL-REF-106: {detail}"),
            Self::OutsideBox { detail } => write!(f, "FORL-REF-106: {detail}"),
            Self::HeatBalanceUnconverged => {
                write!(
                    f,
                    "FORL-REF-107: the balance of heat and coke did not converge"
                )
            }
            Self::RiserUnresolved => {
                write!(f, "FORL-REF-107: the riser reacts too fast for its steps")
            }
            Self::Apportionment(e) => e.fmt(f),
            Self::Inventory(e) => write!(f, "FCC material inventory: {e:?}"),
        }
    }
}

impl std::error::Error for FccError {}

/// Data for the regenerator's gases. Loading them parses the whole mechanism, so it happens once.
static GAS: LazyLock<Result<GasData, GasError>> = LazyLock::new(GasData::gri30);

/// Where the gas data begin and where this model takes the heats of combustion.
const BASE_K: f64 = 300.0; // numbers: exact (the gas data begin here)
const N2_KG_MOL: f64 = 0.028_014; // numbers: exact
const O2_KG_MOL: f64 = 0.031_998; // numbers: exact

/// Heat that `gas` (species, mol/s) takes up between [`BASE_K`] and `kelvin`, in kW.
fn warming_kw(kelvin: f64, gas: &[(&str, f64)]) -> Result<f64, FccError> {
    let at = |t| {
        GAS.as_ref()
            .map_err(GasError::clone)
            .and_then(|data| data.enthalpy_j(t, gas))
            .map_err(|e| FccError::GasData {
                detail: e.to_string(),
            })
    };
    Ok((at(kelvin)? - at(BASE_K)?) / 1_000.0)
}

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

impl FccL1Card {
    /// Validate the reduced-model parameters before a standalone solve or
    /// admission of a material-coupled network adapter.
    pub fn validate(&self) -> Result<(), FccError> {
        self.mode.validate()?;
        if !self.cp_cat_kj_kg_k.is_finite()
            || !self.cp_coke_kj_kg_k.is_finite()
            || !self.air_oxygen_mass_frac.is_finite()
            || !self.cp_steam_kj_kg_k.is_finite()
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
            || self.cp_coke_kj_kg_k <= 0.0
            || self.air_oxygen_mass_frac <= 0.0
            || self.air_oxygen_mass_frac > 1.0
            || self.cp_steam_kj_kg_k <= 0.0
            || ![
                self.cp_oil_liquid_kj_kg_k,
                self.cp_oil_vapor_kj_kg_k,
                self.oil_vaporization_k,
                self.oil_vaporization_kj_kg,
            ]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
            || !(0.0..0.5).contains(&self.coke_h_mass_frac)
            || self.regen_heat_loss_kw < 0.0
            || self.rot_min_k <= 0.0
            || self.rot_min_k > self.rot_max_k
            || self.t_rg_min_k <= 0.0
            || self.t_rg_min_k > self.t_rg_max_k
            || self.air_blower_max_kg_s <= 0.0
            || self.max_cat_to_oil <= 0.0
            || self.heat_balance_tol_rel <= 0.0
            || !self.kinetics.valid()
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
            || !input.oil_inlet_k.is_finite()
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
            || input.oil_inlet_k <= 0.0
            || input.oil_inlet_k > self.oil_vaporization_k
            || !input.contact.valid()
            || input.step_seconds <= 0.0
            || input.feed_c_umol <= 0
            || input.feed_h_umol <= 0
            || input.feed_s_umol < 0
            || input.feed_n_umol < 0
            || !(0.0..=1.0).contains(&input.s_to_coke_frac)
            || !(0.0..=1.0).contains(&input.n_to_coke_frac)
        {
            return Err(FccError::InvalidCard {
                detail: "non-finite or non-positive feed, contact or step, oil already above its boiling point, or invalid sulfur/nitrogen partition",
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

        let riser_feed = RiserFeed {
            oil_kg_s: oil_feed_kg_s,
            oil_k: input.oil_inlet_k,
            steam_kg_s: input.steam_kg_s,
            steam_k: input.steam_inlet_k,
            contact: input.contact,
        };
        let material = CokeMaterialBasis::new(input, weights, feed_mass_fg)?;

        // At each trial temperature of the regenerator, the circulation that holds the riser outlet sets the coke. The same
        // exact coke, as whole atoms, gives the heat released and the air it needs.
        let eval_at_trg = |t_rg: f64| -> Result<CoupledPoint, FccError> {
            let cat_to_oil = self.cat_to_oil_for(&riser_feed, t_rg, input.rot_k)?;
            let yields = self.march(&riser_feed, cat_to_oil, t_rg)?.0.yields;
            let projection = material.project(self, input, yields.coke)?;
            if projection.coke_burn_kg_s <= 0.0 || projection.heat_generated_kw <= 0.0 {
                return Err(FccError::MaterialInfeasible {
                    detail: "kinetic coke has no representable C/H combustion heat",
                });
            }
            let cat_circulation_kg_s = cat_to_oil * oil_feed_kg_s;
            let mol_s = |umol: i128| umol as f64 * 1e-6 / input.step_seconds;
            let flue = &projection.flue_gas;
            let nitrogen =
                projection.air_required_kg_s * (1.0 - self.air_oxygen_mass_frac) / N2_KG_MOL;
            let air = [("O2", mol_s(flue.air_o2_in)), ("N2", nitrogen)];
            let flue = [
                // The data hold no sulfur. The little SO2 is warmed as CO2.
                ("CO2", mol_s(flue.co2 + flue.so2)),
                ("CO", mol_s(flue.co)),
                ("H2O", mol_s(flue.h2o)),
                ("O2", mol_s(flue.o2_excess)),
                ("N2", nitrogen + mol_s(flue.n2_from_coke)),
            ];
            let heat_removed_kw = warming_kw(t_rg, &flue)?
                - warming_kw(input.air_inlet_k, &air)?
                - projection.coke_burn_kg_s * self.cp_coke_kj_kg_k * (input.rot_k - BASE_K)
                + cat_circulation_kg_s * self.cp_cat_kj_kg_k * (t_rg - input.rot_k)
                + input.cat_cooler_kw
                + self.regen_heat_loss_kw;
            let residual = 1.0 - heat_removed_kw / projection.heat_generated_kw;
            if !residual.is_finite() {
                return Err(FccError::HeatBalanceUnconverged);
            }
            Ok(CoupledPoint {
                residual,
                yields,
                cat_to_oil,
                cat_circulation_kg_s,
                heat_removed_kw,
                projection,
            })
        };

        // Bracket beyond the IOW so excursions are reported, never clamped.
        // If an endpoint is materially infeasible, retain the bounded search
        // for an adjacent pair of feasible trials from the original solver.
        let mut lo = input.rot_k + 50.0; // numbers: solver
        let mut hi = 1_250.0; // numbers: solver
        if lo >= hi {
            return Err(FccError::HeatBalanceUnconverged);
        }
        let residual_at = |temperature| eval_at_trg(temperature).map(|point| point.residual);
        let (f_lo, f_hi) = match (residual_at(lo), residual_at(hi)) {
            (Ok(low), Ok(high)) => (low, high),
            (low, high) => {
                // An endpoint's coke may exceed available H or carry less
                // mass than its S/N while an interior heat root is feasible.
                // Likewise a cool bed may ask for more catalyst than the riser's
                // steps can follow, while a warmer one asks for less. Both reset
                // adjacency; all other errors retain their refusal rather than
                // being hidden by a grid search.
                let mut material_error = FccError::HeatBalanceUnconverged;
                for endpoint in [low, high] {
                    if let Err(error) = endpoint {
                        match error {
                            FccError::MaterialInfeasible { .. } => material_error = error,
                            FccError::HeatBalanceUnconverged => {}
                            _ => return Err(error),
                        }
                    }
                }
                let resolved_at = |temperature: f64| -> Result<f64, FccError> {
                    let point = eval_at_trg(temperature)?;
                    self.riser(&riser_feed, point.cat_to_oil, temperature)?;
                    Ok(point.residual)
                };
                let mut previous: Option<(f64, f64)> = None;
                let mut bracket = None;
                let mut saw_feasible = false;
                for sample in 0..=64 {
                    let temperature = lo + (hi - lo) * f64::from(sample) / 64.0; // numbers: solver
                    match resolved_at(temperature) {
                        Ok(residual) => {
                            saw_feasible = true;
                            if residual == 0.0 {
                                bracket = Some((temperature, temperature, residual, residual));
                                break;
                            }
                            if let Some((last_temperature, last_residual)) = previous
                                && last_residual.is_sign_positive() != residual.is_sign_positive()
                            {
                                bracket =
                                    Some((last_temperature, temperature, last_residual, residual));
                                break;
                            }
                            previous = Some((temperature, residual));
                        }
                        Err(
                            FccError::MaterialInfeasible { .. }
                            | FccError::HeatBalanceUnconverged
                            | FccError::RiserUnresolved,
                        ) => previous = None,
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
        // A cooler bed asks for more circulation, which makes more coke. If the heat is short even at the cool end, there is no
        // operating point; if it is in excess even at the hot end, the bed is hotter than any regenerator stands.
        if f_lo < 0.0 && f_hi < 0.0 {
            return Err(FccError::HeatInfeasible {
                detail: format!(
                    "the coke cannot heat the oil even with the regenerator at {lo:.0} K"
                ),
            });
        }
        if f_lo > 0.0 && f_hi > 0.0 {
            return Err(FccError::OutsideEnvelopeOrIow {
                detail: format!("regenerator dense-bed temperature above {hi:.0} K"),
            });
        }
        let t_rg = root(
            [lo, hi],
            [f_lo, f_hi],
            1e-3 * self.heat_balance_tol_rel,
            residual_at,
        )?;
        let point = eval_at_trg(t_rg)?;
        // Trials may outrun the riser's steps; the answer may not.
        self.riser(&riser_feed, point.cat_to_oil, t_rg)?;
        let heat_residual_rel = point.residual.abs();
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
            delta_coke_wt_frac: point.projection.coke_burn_kg_s / point.cat_circulation_kg_s,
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
    /// The share of the released heat that nothing takes away.
    residual: f64,
    yields: FourLumpYields,
    cat_to_oil: f64,
    cat_circulation_kg_s: f64,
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
    // numbers: solver
    if fractions
        .iter()
        .any(|fraction| !fraction.is_finite() || !(0.0..=1.0).contains(fraction))
        || (fractions.iter().sum::<f64>() - 1.0).abs() > 128.0 * f64::EPSILON
    {
        return Err(FccError::HeatBalanceUnconverged);
    }
    Ok(())
}

/// Oracle O-10 (§17.2): multi-base delta-base yield evaluation, as in J. Jechura, Colorado School of Mines, CBEN 409
/// "Product Blending & Optimization", 2019, p. 16.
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
/// `CO2_t = q_bbl * cbf_kg_per_bbl * 0.001 * carbon_fraction * (44.0 / 12.0)`. numbers: published (40 CFR 98.253(c))
#[must_use]
pub fn subpart_y_eq_y8_co2_tonnes(q_bbl: f64, cbf_kg_per_bbl: f64, carbon_fraction: f64) -> f64 {
    q_bbl * cbf_kg_per_bbl * 0.001 * carbon_fraction * (44.0 / 12.0)
}
