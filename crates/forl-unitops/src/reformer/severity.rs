//! A reformer as curves over octane and feed quality (`card:reformer:l1:severity@1.0.0`; plan §17.8, BD-115).
//!
//! The curves give reformate, light ends, hydrogen, coke and inlet temperature for a target octane of 95 to 104 and a feed
//! index `N + 2A`. Their coefficients were chosen inside the ranges of `planning/research/R6_refining_methods_sota.md` §4.4.
//! No plant or publication sets them. The hydrogen reported in cubic feet per barrel is the hydrogen that the card makes;
//! pressure moves its light gas and its coke but not its hydrogen. Carbon and hydrogen close exactly in whole micromoles, and
//! coke stays on the catalyst as a holdup. [`super::train`] computes the reactors from published kinetics.

use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::{ComponentIx, ExactApportioner, RecipientWeight};
use forl_types::Digest32;
use std::fmt;

pub const REFORMER_L1_CARD_ID: &str = "card:reformer:l1:severity@1.0.0";

/// Recorded next-rung MTHS target (not built in M1; gated M2–M3 per §13.8, DR-X4-14, BD-115).
pub const ANCHEYTA_MTHS_TARGET: &str = "card:reformer:l3:ancheyta-c6-c11@gated-m2-m3";

/// Emissions source class for catalyst coke burn during CCR or semi-regen cycle end (§19.6).
pub const REFORMER_REGEN_SOURCE_CLASS: &str = "SourceClass::ReformerRegen";

/// Heat taken up per mole of hydrogen made by dehydrogenation: the slope of Smith's equilibrium constant gives 213 kJ per mole
/// of naphthene, and three moles of hydrogen come from it. Cracking gives heat back and uses hydrogen up, so the figure per
/// mole that leaves a unit varies. Two plants' own analyses give 64 at 11 bar and 72 to 88 at 27 bar
/// (`tests/plant_reformer.rs`). numbers: published (Smith 1959, in Varela 1971, p. 17: 91,500 Btu/lb-mol over three)
pub const REACTION_HEAT_KJ_PER_MOL_H2: f64 = 71.0;

/// A mole of an ideal gas at 60 °F and one atmosphere, in cubic feet. numbers: exact (8.314462618 J/(mol K), 288.7056 K, 101,325 Pa, 0.3048 m)
const SCF_PER_MOL: f64 = 8.314_462_618 * (519.67 / 1.8) / 101_325.0 / (0.3048 * 0.3048 * 0.3048);
/// numbers: published (IUPAC's conventional atomic weights)
const CARBON_G_MOL: f64 = 12.011;
/// numbers: published (IUPAC's conventional atomic weights)
const HYDROGEN_G_MOL: f64 = 1.008;

/// Reformer regeneration mode (§17.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReformerRegenMode {
    /// Continuous catalyst regeneration (typical 3–7 wt% coke on catalyst, lower pressure 3.5–10 bar).
    ContinuousCcr,
    /// Semi-regenerative fixed-bed cycle (6–24 months, higher pressure 15–35 bar).
    SemiRegenerative,
}

/// Errors of the severity card and of [`super::train`].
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

/// Mole fractions of paraffins, naphthenes and aromatics.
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

    /// Standard reforming feed index `N + 2A`.
    #[must_use]
    pub fn n_plus_2a(self) -> f64 {
        self.naphthenes + 2.0 * self.aromatics
    }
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

// numbers: invented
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
    /// [`Self::h2_make_umol_h2`] as a gas at 60 °F and one atmosphere, for each barrel of feed.
    pub h2_scf_per_bbl: f64,
    pub coke_mass_frac_of_feed: f64,
    /// Endothermic furnace reaction duty (kW) from the hydrogen made.
    pub reaction_duty_kw: f64,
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
        // numbers: invented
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

        // Severity index s in [0, 1] for RON 95..=104; feed quality q = N + 2A. numbers: invented
        let s = (input.ron_target - 95.0) / 9.0;
        let n2a = input.feed_pna.n_plus_2a();

        // WAIT rises monotonically with severity and with catalyst deactivation. numbers: invented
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

        // Hydrogen made, in whole micromoles: a share of the hydrogen in the feed. numbers: invented
        let h2_frac_of_h = (0.12 + 0.11 * s + 0.05 * (n2a - 0.55)).clamp(0.08, 0.30);
        let raw_h2_atoms = ((input.feed_h_umol as f64) * h2_frac_of_h).round() as i128;
        let h2_make_umol_h2 = (raw_h2_atoms / 2).max(1);
        let h2_atoms = 2 * h2_make_umol_h2;
        // The other two hydrogen figures are the same amount in other units.
        let feed_bbl = input.feed_bbl_per_day * input.step_seconds / 86_400.0; // numbers: exact (seconds in a day)
        let h2_scf_per_bbl = h2_make_umol_h2 as f64 * 1e-6 * SCF_PER_MOL / feed_bbl;
        let h2_mass_frac = HYDROGEN_G_MOL * h2_atoms as f64
            / (CARBON_G_MOL * input.feed_c_umol as f64 + HYDROGEN_G_MOL * input.feed_h_umol as f64);

        // Higher pressure makes more light gas and less coke. numbers: invented
        let p_norm = ((input.pressure_bar - 5.0) / 30.0).clamp(0.0, 1.0);
        // Monotone curves, chosen to stay inside C5+ 78-89 wt%. numbers: invented
        let coke_mass_frac = (0.00025 + 0.00075 * s) * (1.0 + 0.25 * (1.0 - p_norm)); // numbers: invented
        // numbers: invented
        let lpg_gas_mass_frac =
            (0.075 + 0.075 * s + 0.035 * p_norm - 0.04 * (n2a - 0.55)).clamp(0.04, 0.22);
        let c5_plus_mass_frac = (1.0 - lpg_gas_mass_frac - h2_mass_frac - coke_mass_frac).max(0.65); // numbers: invented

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
        // - H2 make is exact whole µmol H2 (2 H atoms each), worked out above
        // - Reformate receives exact remaining H atoms (aromatic-rich H/C ~ 1.3-1.6).
        let coke_h = (coke_c / 2).min(input.feed_h_umol / 20);
        let target_lpg_h = ((lpg_c as f64) * 2.65).round() as i128; // numbers: invented
        let max_lpg_h = (input.feed_h_umol - coke_h - h2_atoms).max(0);
        let lpg_h = target_lpg_h.min(max_lpg_h / 2);
        let ref_h = input.feed_h_umol - coke_h - h2_atoms - lpg_h;
        if ref_h <= 0 {
            return Err(ReformerError::OutsideEnvelopeOrIow {
                detail: "feed H/C too low to close H2 make and reformate".into(),
            });
        }

        // Endothermic reaction duty from exact H2 make rate.
        let h2_mol_s = (h2_make_umol_h2 as f64) * 1e-6 / input.step_seconds;
        let reaction_duty_kw = h2_mol_s * REACTION_HEAT_KJ_PER_MOL_H2;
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
