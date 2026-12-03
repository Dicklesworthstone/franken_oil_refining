//! Catalytic reformer L1 severity-indexed truth card (`card:reformer:l1:severity@1.0.0`)
//! and L2 Smith (1959) four-reaction P/N/A kinetics card (`card:reformer:l2:smith-pna@1.0.0`)
//! with exact `i128` element closure, catalyst coke holdup (INV-PS-05), and O-23 oracle (§17.8; BD-115).
//!
//! - L1 truth card: monotone C5+ reformate, H₂ make (800–1,700 scf/bbl), LPG/dry-gas, and
//!   coke-on-catalyst holdup as functions of RON target (95–104) and feed `N + 2A`, with WAIT
//!   derived from RON target and catalyst activity.
//! - L2 engineer card (FE-28, DR-X4-14): Smith (1959) four reactions on P/N/A lumps (T in °R):
//!   1. `N <-> A + 3 H2` (`k_f1 = exp(23.21 - 34750/T)`, `K_p1 = exp(46.15 - 46045/T) atm^3`)
//!   2. `N + H2 <-> P`   (`k_f2 = exp(35.98 - 59600/T)`, `K_p2 = exp(8000/T - 7.12) atm^-1`)
//!   3. `P + H2 -> light` (`k_f3 = exp(42.97 - 62300/T)`)
//!   4. `N + H2 -> light` (`k_f4 = k_f3`)
//! - Conservation (§13.3, FE-35, INV-PS-05): coke on catalyst is an explicit holdup (never
//!   carbon slack), burned in CCR or semi-regen (`SourceClass::ReformerRegen`). Exact `i128`
//!   C and H inventories close identically to zero across reformate + LPG/gas + H₂ make + coke
//!   via `forl_balance::IntegerApportioner`.

use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::{ComponentIx, ExactApportioner, RecipientWeight};
use forl_qty::det;
use forl_types::Digest32;
use std::fmt;

/// Canonical L1 and L2 card identifiers (§17.8; BD-115).
pub const REFORMER_L1_CARD_ID: &str = "card:reformer:l1:severity@1.0.0";
pub const REFORMER_L2_SMITH_CARD_ID: &str = "card:reformer:l2:smith-pna@1.0.0";

/// Recorded next-rung MTHS target (not built in M1; gated M2–M3 per §13.8, DR-X4-14, BD-115).
pub const ANCHEYTA_MTHS_TARGET: &str = "card:reformer:l3:ancheyta-c6-c11@gated-m2-m3";

/// Emissions source class for catalyst coke burn during CCR or semi-regen cycle end (§19.6).
pub const REFORMER_REGEN_SOURCE_CLASS: &str = "SourceClass::ReformerRegen";

/// H₂-based endothermic reaction heat reference (~+105 kJ / mol H₂ net across the train, H-SP-ENTH).
pub const NOMINAL_REFORMER_DH_KJ_PER_MOL_H2: f64 = 105.0;

/// Dehydrogenation endotherm in reactor 1 (+71,000 Btu / lb-mol naphthene = 165.15 MJ / kmol; RR6 §4.4).
pub const DEHYDROGENATION_DH_BTU_LBMOL: f64 = 71_000.0;

/// Reformer regeneration mode (§17.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReformerRegenMode {
    /// Continuous catalyst regeneration (typical 3–7 wt% coke on catalyst, lower pressure 3.5–10 bar).
    ContinuousCcr,
    /// Semi-regenerative fixed-bed cycle (6–24 months, higher pressure 15–35 bar).
    SemiRegenerative,
}

/// Errors raised by reformer L1/L2 cards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReformerError {
    InvalidCard {
        detail: &'static str,
    },
    /// FORL-REF-110 (`forl-unitops`): RON, WAIT, pressure, H2/HC, or feed sulfur outside IOW/envelope.
    OutsideEnvelopeOrIow {
        detail: String,
    },
    /// FORL-REF-111 (`forl-unitops`): CCR regeneration or furnace duty limit exceeded.
    CapacityExceeded {
        detail: String,
    },
    Apportionment(ApportionmentError),
}

impl ReformerError {
    #[must_use]
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OutsideEnvelopeOrIow { .. } => Some(110),
            Self::CapacityExceeded { .. } => Some(111),
            Self::InvalidCard { .. } | Self::Apportionment(_) => None,
        }
    }

    #[must_use]
    pub const fn raised_by(&self) -> &'static str {
        "forl-unitops"
    }
}

impl fmt::Display for ReformerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCard { detail } => write!(f, "invalid reformer card: {detail}"),
            Self::OutsideEnvelopeOrIow { detail } => {
                write!(f, "FORL-REF-110 mv_outside_envelope_or_iow: {detail}")
            }
            Self::CapacityExceeded { detail } => {
                write!(f, "FORL-REF-111 offsite_capacity_exceeded: {detail}")
            }
            Self::Apportionment(e) => write!(f, "reformer apportionment error: {e}"),
        }
    }
}

impl std::error::Error for ReformerError {}

/// Exact integer C and H element inventory (`µmol`) for reformer streams and catalyst coke holdup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReformerElementsUmol {
    pub c: i128,
    pub h: i128,
}

impl ReformerElementsUmol {
    #[must_use]
    pub const fn add(self, rhs: Self) -> Self {
        Self {
            c: self.c + rhs.c,
            h: self.h + rhs.h,
        }
    }
}

/// Smith (1959) four-reaction kinetic rate and equilibrium constants at temperature `temp_rankine` (°R).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmithRates {
    /// Reaction 1 (`N <-> A + 3 H2`) forward rate constant.
    pub k_f1: f64,
    /// Reaction 1 equilibrium constant (atm³).
    pub k_p1_atm3: f64,
    /// Reaction 2 (`N + H2 <-> P`) forward rate constant.
    pub k_f2: f64,
    /// Reaction 2 equilibrium constant (atm⁻¹).
    pub k_p2_inv_atm: f64,
    /// Reaction 3 (paraffin hydrocracking) rate constant.
    pub k_f3: f64,
    /// Reaction 4 (naphthene hydrocracking) rate constant (`k_f4 = k_f3`).
    pub k_f4: f64,
}

/// Evaluate Smith (1959) rate & equilibrium constants deterministically using `forl_qty::det::exp` (O-23).
///
/// Pinned oracle O-23 at `900 °F = 1359.67 °R`:
/// - `K_p1 = exp(46.15 - 46045 / 1359.67) = 2.1646e5 atm³`
/// - `k_f1 = exp(23.21 - 34750 / 1359.67) = 0.095591`
#[must_use]
pub fn smith_rates_rankine(temp_rankine: f64) -> SmithRates {
    let k_f1 = det::exp(23.21 - 34_750.0 / temp_rankine);
    let k_p1_atm3 = det::exp(46.15 - 46_045.0 / temp_rankine);
    let k_f2 = det::exp(35.98 - 59_600.0 / temp_rankine);
    let k_p2_inv_atm = det::exp(8_000.0 / temp_rankine - 7.12);
    let k_f3 = det::exp(42.97 - 62_300.0 / temp_rankine);
    SmithRates {
        k_f1,
        k_p1_atm3,
        k_f2,
        k_p2_inv_atm,
        k_f3,
        k_f4: k_f3,
    }
}

/// Convert Kelvin to Rankine (`°R = 1.8 * K`).
#[must_use]
pub fn kelvin_to_rankine(temp_k: f64) -> f64 {
    temp_k * 1.8
}

/// Convert Fahrenheit to Rankine (`°R = °F + 459.67`).
#[must_use]
pub fn fahrenheit_to_rankine(temp_f: f64) -> f64 {
    temp_f + 459.67
}

/// P/N/A lump mole fractions for L2 Smith kinetics (from bin sub-accounts or fixture PIONA; §17.8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PnaComposition {
    pub paraffins: f64,
    pub naphthenes: f64,
    pub aromatics: f64,
}

impl PnaComposition {
    pub fn validate(self) -> Result<(), ReformerError> {
        let sum = self.paraffins + self.naphthenes + self.aromatics;
        if !self.paraffins.is_finite()
            || !self.naphthenes.is_finite()
            || !self.aromatics.is_finite()
            || self.paraffins < 0.0
            || self.naphthenes < 0.0
            || self.aromatics < 0.0
            || (sum - 1.0).abs() > 1e-6
        {
            return Err(ReformerError::InvalidCard {
                detail: "P/N/A mole fractions must be finite, non-negative, and sum to 1.0",
            });
        }
        Ok(())
    }

    /// Standard reforming feed index `N + 2A` (RR6 §4.4).
    #[must_use]
    pub fn n_plus_2a(self) -> f64 {
        self.naphthenes + 2.0 * self.aromatics
    }
}

/// Output of L2 Smith 4-reaction P/N/A kinetic integration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmithKineticResult {
    pub out_p: f64,
    pub out_n: f64,
    pub out_a: f64,
    pub light_cracked_mol_per_mol_feed: f64,
    pub net_h2_mol_per_mol_feed: f64,
    pub estimated_ron: f64,
}

/// Integrate Smith (1959) four-reaction P/N/A kinetics with fixed 40-step deterministic RK4.
///
/// Tracks molar amounts `(P, N, A, L_crack, H2)` per 1.0 mol heavy-naphtha feed (mean carbon
/// number `c_bar`, typical C8 = 8.0) at reactor temperature `temp_k`, total pressure
/// `pressure_bar`, hydrogen-to-hydrocarbon ratio `h2_hc_ratio`, and dimensionless contact time
/// `tau` (`W / F` proxy scaled to Smith units).
pub fn integrate_smith_pna_rk4(
    feed: PnaComposition,
    temp_k: f64,
    pressure_bar: f64,
    h2_hc_ratio: f64,
    tau: f64,
) -> Result<SmithKineticResult, ReformerError> {
    feed.validate()?;
    if !temp_k.is_finite()
        || !pressure_bar.is_finite()
        || !h2_hc_ratio.is_finite()
        || !tau.is_finite()
        || temp_k <= 500.0
        || pressure_bar <= 0.0
        || h2_hc_ratio <= 0.0
        || tau <= 0.0
    {
        return Err(ReformerError::InvalidCard {
            detail: "Smith RK4 requires positive finite T, pressure, H2/HC, and tau",
        });
    }
    let rates = smith_rates_rankine(kelvin_to_rankine(temp_k));
    let p_atm = pressure_bar / 1.01325;
    // State: [P, N, A, L_cracked, H2_total] per 1.0 mol HC feed.
    let mut y = [
        feed.paraffins,
        feed.naphthenes,
        feed.aromatics,
        0.0,
        h2_hc_ratio,
    ];
    let steps = 40usize;
    let h = tau / (steps as f64);

    let rhs = |s: [f64; 5]| -> [f64; 5] {
        let p = s[0].max(0.0);
        let n = s[1].max(0.0);
        let a = s[2].max(0.0);
        let l = s[3].max(0.0);
        let h2 = s[4].max(1e-9);
        let total_mol = (p + n + a + l + h2).max(1e-9);
        let p_p = p_atm * (p / total_mol);
        let p_n = p_atm * (n / total_mol);
        let p_a = p_atm * (a / total_mol);
        let p_h2 = p_atm * (h2 / total_mol);

        // 1: N <-> A + 3 H2
        let r1 = rates.k_f1 * (p_n - (p_a * p_h2 * p_h2 * p_h2) / rates.k_p1_atm3);
        // 2: N + H2 <-> P
        let r2 = rates.k_f2 * (p_n * p_h2 - p_p / rates.k_p2_inv_atm);
        // 3 & 4: hydrocracking (scaled to pressure_atm^-0.5 mild hydrocracking rate)
        let r3 = rates.k_f3 * p_p / p_atm;
        let r4 = rates.k_f4 * p_n / p_atm;

        // Stoichiometry:
        // dP = +r2 - r3
        // dN = -r1 - r2 - r4
        // dA = +r1
        // dL = +r3 + r4 (1 mol C8 -> light fragments, consuming 1 mol H2 per scission)
        // dH2 = +3*r1 - r2 - r3 - r4
        [r2 - r3, -r1 - r2 - r4, r1, r3 + r4, 3.0 * r1 - r2 - r3 - r4]
    };

    for _ in 0..steps {
        let k1 = rhs(y);
        let mut ya = [0.0; 5];
        for i in 0..5 {
            ya[i] = y[i] + 0.5 * h * k1[i];
        }
        let k2 = rhs(ya);
        let mut yb = [0.0; 5];
        for i in 0..5 {
            yb[i] = y[i] + 0.5 * h * k2[i];
        }
        let k3 = rhs(yb);
        let mut yc = [0.0; 5];
        for i in 0..5 {
            yc[i] = y[i] + h * k3[i];
        }
        let k4 = rhs(yc);
        for i in 0..5 {
            y[i] += (h / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
        }
    }

    if !y.iter().all(|v| v.is_finite()) {
        return Err(ReformerError::InvalidCard {
            detail: "Smith RK4 integration diverged to non-finite state",
        });
    }

    let out_p = y[0].max(0.0);
    let out_n = y[1].max(0.0);
    let out_a = y[2].max(0.0);
    let light = y[3].max(0.0);
    let net_h2 = y[4] - h2_hc_ratio;
    let c5_sum = (out_p + out_n + out_a).max(1e-9);
    // Approximate reformate RON from C5+ P/N/A blend (P~65, N~76, A~112).
    let estimated_ron = (65.0 * out_p + 76.0 * out_n + 112.0 * out_a) / c5_sum;

    Ok(SmithKineticResult {
        out_p,
        out_n,
        out_a,
        light_cracked_mol_per_mol_feed: light,
        net_h2_mol_per_mol_feed: net_h2,
        estimated_ron,
    })
}

/// L1 severity-indexed catalytic reformer card (`card:reformer:l1:severity@1.0.0`; §17.8).
#[derive(Clone, Debug, PartialEq)]
pub struct ReformerL1Card {
    pub regen_mode: ReformerRegenMode,
    pub ron_min: f64,
    pub ron_max: f64,
    pub wait_min_k: f64,
    pub wait_max_k: f64,
    pub pressure_min_bar: f64,
    pub pressure_max_bar: f64,
    pub h2_hc_min: f64,
    pub h2_hc_max: f64,
    /// Maximum allowable hydrotreated naphtha feed sulfur (ppmw; §18.2 requires < 0.5 ppm).
    pub max_feed_sulfur_ppmw: f64,
    /// Maximum furnace heat duty (kW) — exceeding refuses 111.
    pub max_furnace_duty_kw: f64,
    /// Maximum CCR catalyst coke regeneration rate (`µmol C / s`) — exceeding refuses 111.
    pub max_coke_regen_umol_c_s: i128,
}

impl Default for ReformerL1Card {
    fn default() -> Self {
        Self {
            regen_mode: ReformerRegenMode::ContinuousCcr,
            ron_min: 95.0,
            ron_max: 104.0,
            wait_min_k: 753.15, // 480 °C
            wait_max_k: 803.15, // 530 °C
            pressure_min_bar: 3.5,
            pressure_max_bar: 35.0,
            h2_hc_min: 3.0,
            h2_hc_max: 8.0,
            max_feed_sulfur_ppmw: 0.5,
            max_furnace_duty_kw: 120_000.0,
            max_coke_regen_umol_c_s: 20_000_000,
        }
    }
}

/// Step input for `ReformerL1Card::solve`.
#[derive(Clone, Debug, PartialEq)]
pub struct ReformerStepInput {
    pub feed_bbl_per_day: f64,
    pub feed_pna: PnaComposition,
    pub feed_sulfur_ppmw: f64,
    pub ron_target: f64,
    pub pressure_bar: f64,
    pub h2_hc_ratio: f64,
    /// Catalyst activity in `(0.5, 1.1]`; lower activity requires higher WAIT to hold RON.
    pub catalyst_activity: f64,
    pub step_seconds: f64,
    /// Exact integer feed element inventory (`µmol` C and H over this step).
    pub feed_c_umol: i128,
    pub feed_h_umol: i128,
}

/// Output of `ReformerL1Card::solve` with exact `i128` C and H conservation.
#[derive(Clone, Debug, PartialEq)]
pub struct ReformerStepOutput {
    pub card_id: &'static str,
    pub next_mths_target: &'static str,
    pub wait_k: f64,
    pub c5_plus_mass_frac: f64,
    pub lpg_gas_mass_frac: f64,
    pub h2_scf_per_bbl: f64,
    pub coke_mass_frac_of_feed: f64,
    /// Endothermic furnace reaction duty (kW) consistent with H-SP-ENTH (~105 kJ/mol H₂).
    pub reaction_duty_kw: f64,
    /// Specific reaction heat per mol H₂ produced (kJ / mol H₂).
    pub dh_kj_per_mol_h2: f64,
    /// Exact `i128` element accounts closing to `feed_c_umol` and `feed_h_umol`.
    pub reformate: ReformerElementsUmol,
    pub lpg_gas: ReformerElementsUmol,
    pub h2_make_umol_h2: i128,
    /// Catalyst coke holdup (`INV-PS-05`, burned under `SourceClass::ReformerRegen`).
    pub catalyst_coke_holdup: ReformerElementsUmol,
}

impl ReformerStepOutput {
    /// Total output elements across reformate + LPG/gas + H₂ make + catalyst coke holdup.
    #[must_use]
    pub const fn total_elements(&self) -> ReformerElementsUmol {
        let products = self
            .reformate
            .add(self.lpg_gas)
            .add(self.catalyst_coke_holdup);
        ReformerElementsUmol {
            c: products.c,
            h: products.h + 2 * self.h2_make_umol_h2,
        }
    }
}

impl ReformerL1Card {
    /// Solve L1 severity-indexed reformer step with exact `i128` C/H closure and INV-PS-05 coke holdup.
    pub fn solve(&self, input: &ReformerStepInput) -> Result<ReformerStepOutput, ReformerError> {
        input.feed_pna.validate()?;
        if !self.ron_min.is_finite()
            || !self.ron_max.is_finite()
            || !self.wait_min_k.is_finite()
            || !self.wait_max_k.is_finite()
            || !self.pressure_min_bar.is_finite()
            || !self.pressure_max_bar.is_finite()
            || !self.h2_hc_min.is_finite()
            || !self.h2_hc_max.is_finite()
            || !self.max_feed_sulfur_ppmw.is_finite()
            || !self.max_furnace_duty_kw.is_finite()
            || self.ron_min > self.ron_max
            || self.wait_min_k > self.wait_max_k
            || self.pressure_min_bar > self.pressure_max_bar
            || self.h2_hc_min > self.h2_hc_max
            || self.max_feed_sulfur_ppmw <= 0.0
            || self.max_furnace_duty_kw <= 0.0
            || self.max_coke_regen_umol_c_s <= 0
        {
            return Err(ReformerError::InvalidCard {
                detail: "reformer card bounds must be finite and ordered",
            });
        }
        if !input.feed_bbl_per_day.is_finite()
            || !input.step_seconds.is_finite()
            || !input.feed_sulfur_ppmw.is_finite()
            || !input.ron_target.is_finite()
            || !input.pressure_bar.is_finite()
            || !input.h2_hc_ratio.is_finite()
            || !input.catalyst_activity.is_finite()
            || input.feed_bbl_per_day <= 0.0
            || input.step_seconds <= 0.0
            || input.feed_sulfur_ppmw < 0.0
            || input.feed_c_umol <= 0
            || input.feed_h_umol <= 0
            || !(0.5..=1.1).contains(&input.catalyst_activity)
        {
            return Err(ReformerError::InvalidCard {
                detail: "reformer requires finite positive feed/step/inventory, non-negative sulfur, and catalyst_activity in [0.5, 1.1]",
            });
        }

        // Enforce IOW / operating envelopes (FORL-REF-110).
        if input.feed_sulfur_ppmw >= self.max_feed_sulfur_ppmw {
            return Err(ReformerError::OutsideEnvelopeOrIow {
                detail: format!(
                    "feed sulfur {:.3} ppmw >= max {:.3} ppmw (poisoning Pt catalyst)",
                    input.feed_sulfur_ppmw, self.max_feed_sulfur_ppmw
                ),
            });
        }
        if !(self.ron_min..=self.ron_max).contains(&input.ron_target) {
            return Err(ReformerError::OutsideEnvelopeOrIow {
                detail: format!(
                    "RON target {:.2} outside [{:.2}, {:.2}]",
                    input.ron_target, self.ron_min, self.ron_max
                ),
            });
        }
        if !(self.pressure_min_bar..=self.pressure_max_bar).contains(&input.pressure_bar) {
            return Err(ReformerError::OutsideEnvelopeOrIow {
                detail: format!(
                    "pressure {:.2} bar outside [{:.2}, {:.2}] bar",
                    input.pressure_bar, self.pressure_min_bar, self.pressure_max_bar
                ),
            });
        }
        if !(self.h2_hc_min..=self.h2_hc_max).contains(&input.h2_hc_ratio) {
            return Err(ReformerError::OutsideEnvelopeOrIow {
                detail: format!(
                    "H2/HC ratio {:.2} outside [{:.2}, {:.2}]",
                    input.h2_hc_ratio, self.h2_hc_min, self.h2_hc_max
                ),
            });
        }

        // Severity index s in [0, 1] for RON 95..=104; feed quality q = N + 2A.
        let s = (input.ron_target - 95.0) / 9.0;
        let n2a = input.feed_pna.n_plus_2a();

        // WAIT rises monotonically with severity and with catalyst deactivation.
        let wait_k =
            763.15 + 24.0 * s + 30.0 * (1.0 - input.catalyst_activity) - 4.0 * (n2a - 0.55);
        if !(self.wait_min_k..=self.wait_max_k).contains(&wait_k) {
            return Err(ReformerError::OutsideEnvelopeOrIow {
                detail: format!(
                    "WAIT {:.2} K outside [{:.2}, {:.2}] K",
                    wait_k, self.wait_min_k, self.wait_max_k
                ),
            });
        }

        // Pressure penalty: lower pressure favours aromatics & H2, higher pressure increases hydrocracking.
        let p_norm = ((input.pressure_bar - 5.0) / 30.0).clamp(0.0, 1.0);
        // Monotone L1 curves calibrated to RR6 §4.4 (H2 800-1700 scf/bbl, C5+ 78-89 wt%).
        let h2_scf_per_bbl =
            (900.0 + 480.0 * s + 340.0 * (n2a - 0.35) - 140.0 * p_norm).clamp(800.0, 1_700.0);
        let coke_mass_frac = (0.00025 + 0.00075 * s) * (1.0 + 0.25 * (1.0 - p_norm));
        let lpg_gas_mass_frac =
            (0.075 + 0.075 * s + 0.035 * p_norm - 0.04 * (n2a - 0.55)).clamp(0.04, 0.22);
        let h2_mass_frac = (h2_scf_per_bbl / 1_200.0 * 0.025).clamp(0.015, 0.042);
        let c5_plus_mass_frac = (1.0 - lpg_gas_mass_frac - h2_mass_frac - coke_mass_frac).max(0.65);

        // Exact integer carbon apportionment across reformate, LPG/gas, and catalyst coke holdup (INV-PS-05).
        let scale = 1_000_000_000u64;
        let coke_c_w = ((coke_mass_frac * (scale as f64)).round() as u64).max(1);
        let lpg_c_w = ((lpg_gas_mass_frac * (scale as f64)).round() as u64).max(1);
        let ref_c_w = scale.saturating_sub(coke_c_w + lpg_c_w).max(1);
        let apportioner = IntegerApportioner;
        let col_c = Digest32::of(
            "forl.reformer.apportion.c.v1",
            REFORMER_L1_CARD_ID.as_bytes(),
        );
        let split_c = apportioner
            .apportion(
                col_c,
                input.feed_c_umol,
                &[
                    RecipientWeight {
                        component: ComponentIx(0),
                        weight: ref_c_w,
                    },
                    RecipientWeight {
                        component: ComponentIx(1),
                        weight: lpg_c_w,
                    },
                    RecipientWeight {
                        component: ComponentIx(2),
                        weight: coke_c_w,
                    },
                ],
            )
            .map_err(ReformerError::Apportionment)?;
        let (ref_c, lpg_c, coke_c) = (split_c.amounts[0], split_c.amounts[1], split_c.amounts[2]);

        // Check CCR regeneration capacity (FORL-REF-111).
        let coke_rate_umol_c_s = ((coke_c as f64) / input.step_seconds).ceil() as i128;
        if self.regen_mode == ReformerRegenMode::ContinuousCcr
            && coke_rate_umol_c_s > self.max_coke_regen_umol_c_s
        {
            return Err(ReformerError::CapacityExceeded {
                detail: format!(
                    "CCR coke rate {coke_rate_umol_c_s} umol C/s exceeds max {}",
                    self.max_coke_regen_umol_c_s
                ),
            });
        }

        // Exact integer hydrogen balance:
        // - Catalyst coke holdup has atomic H/C ~ 0.50 (graphitic coke)
        // - LPG/dry gas (~C3H8) has atomic H/C ~ 2.65
        // - H2 make is exact whole µmol H2 (2 H atoms each) proportional to h2_scf_per_bbl
        // - Reformate receives exact remaining H atoms (aromatic-rich H/C ~ 1.3-1.6).
        let coke_h = (coke_c / 2).min(input.feed_h_umol / 20);
        let target_lpg_h = ((lpg_c as f64) * 2.65).round() as i128;
        // Target H2 make in µmol H atoms (~12-26% of feed H atoms liberated as molecular H2).
        let h2_frac_of_h = (0.12 + 0.11 * s + 0.05 * (n2a - 0.55)).clamp(0.08, 0.30);
        let raw_h2_atoms = ((input.feed_h_umol as f64) * h2_frac_of_h).round() as i128;
        let h2_make_umol_h2 = (raw_h2_atoms / 2).max(1);
        let h2_atoms = 2 * h2_make_umol_h2;
        let max_lpg_h = (input.feed_h_umol - coke_h - h2_atoms).max(0);
        let lpg_h = target_lpg_h.min(max_lpg_h / 2);
        let ref_h = input.feed_h_umol - coke_h - h2_atoms - lpg_h;
        if ref_h <= 0 {
            return Err(ReformerError::OutsideEnvelopeOrIow {
                detail: "feed H/C too low to close H2 make and reformate".into(),
            });
        }

        // Endothermic reaction duty from exact H2 make rate (H-SP-ENTH ~105 kJ / mol H2).
        let h2_mol_s = (h2_make_umol_h2 as f64) * 1e-6 / input.step_seconds;
        let dh_kj_per_mol_h2 = NOMINAL_REFORMER_DH_KJ_PER_MOL_H2 * (1.0 + 0.04 * (s - 0.5));
        let reaction_duty_kw = h2_mol_s * dh_kj_per_mol_h2;
        if reaction_duty_kw > self.max_furnace_duty_kw {
            return Err(ReformerError::CapacityExceeded {
                detail: format!(
                    "reformer furnace duty {reaction_duty_kw:.1} kW exceeds max {:.1} kW",
                    self.max_furnace_duty_kw
                ),
            });
        }

        Ok(ReformerStepOutput {
            card_id: REFORMER_L1_CARD_ID,
            next_mths_target: ANCHEYTA_MTHS_TARGET,
            wait_k,
            c5_plus_mass_frac,
            lpg_gas_mass_frac,
            h2_scf_per_bbl,
            coke_mass_frac_of_feed: coke_mass_frac,
            reaction_duty_kw,
            dh_kj_per_mol_h2,
            reformate: ReformerElementsUmol { c: ref_c, h: ref_h },
            lpg_gas: ReformerElementsUmol { c: lpg_c, h: lpg_h },
            h2_make_umol_h2,
            catalyst_coke_holdup: ReformerElementsUmol {
                c: coke_c,
                h: coke_h,
            },
        })
    }
}
