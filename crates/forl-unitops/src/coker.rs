//! Delayed coker L1 truth card (`card:coker:l1:volk@2.0.0`), L0 planner Gary & Handwerk
//! correlation (`card:coker:l0:gh-ccr@1.0.0`), coke composition card, exact `i128` element
//! conservation (INV-PS-05), `DrumPhase` discrete-event state machine with `forl_types::ClockDecl`,
//! cycle-averaged Planning/Capital view, and EPA Subpart Y Eq Y-18a–e decoking CH₄ (§17.5, §19.6; BD-116).

pub mod cycle;
pub mod parcel;

use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::{ComponentIx, ExactApportioner, RecipientWeight};
use forl_qty::det;
use forl_types::{ClockDecl, ClockName, Digest32, SimDurationNs, TimeRefusal};
use std::fmt;

/// Canonical card identifiers (§17.5; BD-116).
pub const COKER_L1_VOLK_CARD_ID: &str = "card:coker:l1:volk@2.0.0";
pub const COKER_L0_GH_CARD_ID: &str = "card:coker:l0:gh-ccr@1.0.0";

/// EPA Subpart Y Eqs Y-18a–e coke bulk density (tonnes / ft³; §19.6, BD-116).
pub const COKE_BULK_DENSITY_TONNES_PER_FT3: f64 = 0.0191;

/// Emissions source class for coker decoking CH₄ (§19.6).
pub const COKER_DECOKING_SOURCE_CLASS: &str = "SourceClass::CokerDecoking";

/// Nanoseconds per hour (`3.6 * 10^12`).
pub const NS_PER_HOUR: i64 = 3_600_000_000_000;

/// Errors raised by delayed coker cards and drum state machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CokerError {
    InvalidCard {
        detail: &'static str,
    },
    /// FORL-REF-110 (`forl-unitops`): CCR, furnace outlet T, pressure, recycle, or fill cycle outside envelope.
    OutsideEnvelopeOrIow {
        detail: String,
    },
    /// FORL-REF-111 (`forl-unitops`): coke pit/handling or furnace duty capacity exceeded.
    CapacityExceeded {
        detail: String,
    },
    Clock(TimeRefusal),
    Apportionment(ApportionmentError),
}

impl CokerError {
    #[must_use]
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OutsideEnvelopeOrIow { .. } => Some(110),
            Self::CapacityExceeded { .. } => Some(111),
            Self::InvalidCard { .. } | Self::Clock(_) | Self::Apportionment(_) => None,
        }
    }

    #[must_use]
    pub const fn raised_by(&self) -> &'static str {
        "forl-unitops"
    }
}

impl fmt::Display for CokerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCard { detail } => write!(f, "invalid coker card: {detail}"),
            Self::OutsideEnvelopeOrIow { detail } => {
                write!(f, "FORL-REF-110 mv_outside_envelope_or_iow: {detail}")
            }
            Self::CapacityExceeded { detail } => {
                write!(f, "FORL-REF-111 offsite_capacity_exceeded: {detail}")
            }
            Self::Clock(e) => write!(f, "coker clock error: {e}"),
            Self::Apportionment(e) => write!(f, "coker apportionment error: {e}"),
        }
    }
}

impl std::error::Error for CokerError {}

/// Exact integer C, H, S, N inventory (`µmol`) for delayed-coker streams and coke lump.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CokerElementsUmol {
    pub c: i128,
    pub h: i128,
    pub s: i128,
    pub n: i128,
}

impl CokerElementsUmol {
    #[must_use]
    pub const fn add(self, rhs: Self) -> Self {
        Self {
            c: self.c + rhs.c,
            h: self.h + rhs.h,
            s: self.s + rhs.s,
            n: self.n + rhs.n,
        }
    }
}

/// Product yield vector in mass percent (sum = 100.0 wt%).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CokerYieldsWtPct {
    pub coke: f64,
    pub gas: f64,
    pub naphtha: f64,
    pub gas_oil: f64,
}

/// L0 Gary & Handwerk (G&H) delayed coker correlation vs feed CCR wt% (§17.5; G-PS-06 oracle).
///
/// Worked example (CCR = 20.0 wt%):
/// - `coke = 1.6 * 20 = 32.0 wt%`
/// - `gas = 7.8 + 0.144 * 20 = 10.68 wt%`
/// - `naphtha = 11.29 + 0.343 * 20 = 18.15 wt%`
/// - `gas_oil = 100 - 32.0 - 10.68 - 18.15 = 39.17 wt%`
pub fn gary_handwerk_yields(ccr_wt_pct: f64) -> Result<CokerYieldsWtPct, CokerError> {
    if !ccr_wt_pct.is_finite() || !(5.0..=40.0).contains(&ccr_wt_pct) {
        return Err(CokerError::OutsideEnvelopeOrIow {
            detail: format!("G&H CCR {ccr_wt_pct:.2} wt% outside [5.0, 40.0] wt%"),
        });
    }
    let coke = 1.6 * ccr_wt_pct;
    let gas = 7.8 + 0.144 * ccr_wt_pct;
    let naphtha = 11.29 + 0.343 * ccr_wt_pct;
    let gas_oil = 100.0 - coke - gas - naphtha;
    if gas_oil <= 0.0 {
        return Err(CokerError::OutsideEnvelopeOrIow {
            detail: "G&H gas_oil yield non-positive".into(),
        });
    }
    Ok(CokerYieldsWtPct {
        coke,
        gas,
        naphtha,
        gas_oil,
    })
}

/// Ramsbottom Carbon Residue (RCR) from Conradson Carbon Residue (CCR) (§17.5):
/// `RCR = exp(-0.236 + 0.883 * ln(CCR) + 0.0657 * (ln(CCR))^2)` using `forl_qty::det`.
pub fn rcr_from_ccr(ccr_wt_pct: f64) -> Result<f64, CokerError> {
    if !ccr_wt_pct.is_finite() || ccr_wt_pct <= 0.0 {
        return Err(CokerError::InvalidCard {
            detail: "CCR must be strictly positive for RCR transform",
        });
    }
    let ln_c = det::ln(ccr_wt_pct);
    Ok(det::exp(-0.236 + 0.883 * ln_c + 0.0657 * ln_c * ln_c))
}

/// Micro-carbon residue, heater outlet and drum pressure over which [`volk_2002_yields`] holds: 16 to 29 wt%, 900 to
/// 950 °F and 6 to 40 psig (Volk et al. 2002, pp. 116 and 121). Micro-carbon and Conradson residue are the same scale.
pub const VOLK_2002_CCR_WT_PCT: [f64; 2] = [16.0, 29.0];
pub const VOLK_2002_OUTLET_K: [f64; 2] = [(900.0 - 32.0) / 1.8 + 273.15, 783.15];
pub const VOLK_2002_DRUM_BARG: [f64; 2] = [6.0 * BAR_PER_PSI, 40.0 * BAR_PER_PSI];

const BAR_PER_PSI: f64 = 0.068_947_572_931_683_6;

/// Table 30, p. 116: wt% of feed = a·MCR + b·T(°F) + c·P(psig) + d·LSV(1/min) + e.
const VOLK_2002_COKE: [f64; 5] = [0.9407, -0.0609, 0.1529, -319.759, 65.075];
const VOLK_2002_GAS: [f64; 5] = [0.1729, 0.0191, 0.136_46, -786.319, -6.762];
const VOLK_2002_LIQUID: [f64; 5] = [-1.1139, 0.0419, -0.2897, 1103.08, 41.59];
const VOLK_2002_GASOLINE: [f64; 5] = [-0.3086, 0.0137, 0.1571, -819.63, 16.461];

/// Product yields of an industrial delayed coker, from micro-carbon residue, heater outlet temperature and drum
/// pressure: the general correlation of M. Volk, K. Wisecarver and C. Sheppard, "Fundamentals of Delayed Coking Joint
/// Industry Project", University of Tulsa for the US Department of Energy, 2002 (OSTI 807578).
///
/// Table 30 fits a laboratory reactor. Section 5 (pp. 119-121) carries it to industrial units: the space velocity is
/// held at 0.0085 1/min, coke is multiplied by 0.91 and gas by 0.82, liquid is the remainder, and gasoline is rescaled to
/// that liquid and multiplied by 0.75. `gas_oil` is the rest of the liquid, diesel included. The authors set those
/// factors with data from three refineries and their pilot plant.
///
/// The correlation has no recycle term. The report saw more coke and less liquid with 20% recycle and printed no
/// coefficient, so recycle does not change these yields. The 2023 refit stays out (OPEN-PS-08).
pub fn volk_2002_yields(
    ccr_wt_pct: f64,
    outlet_k: f64,
    drum_pressure_barg: f64,
) -> Result<CokerYieldsWtPct, CokerError> {
    for (name, value, [low, high], unit) in [
        ("CCR", ccr_wt_pct, VOLK_2002_CCR_WT_PCT, "wt%"),
        ("heater outlet", outlet_k, VOLK_2002_OUTLET_K, "K"),
        (
            "drum pressure",
            drum_pressure_barg,
            VOLK_2002_DRUM_BARG,
            "barg",
        ),
    ] {
        if !(low..=high).contains(&value) {
            return Err(CokerError::OutsideEnvelopeOrIow {
                detail: format!("{name} {value:.2} {unit} outside [{low:.2}, {high:.2}] {unit}"),
            });
        }
    }
    let at = [
        ccr_wt_pct,
        (outlet_k - 273.15) * 1.8 + 32.0,
        drum_pressure_barg / BAR_PER_PSI,
        0.0085,
        1.0,
    ];
    let yield_of = |row: [f64; 5]| row.iter().zip(at).map(|(a, x)| a * x).sum::<f64>();
    let coke = 0.91 * yield_of(VOLK_2002_COKE);
    let gas = 0.82 * yield_of(VOLK_2002_GAS);
    let liquid = 100.0 - coke - gas;
    let naphtha = 0.75 * yield_of(VOLK_2002_GASOLINE) * liquid / yield_of(VOLK_2002_LIQUID);
    Ok(CokerYieldsWtPct {
        coke,
        gas,
        naphtha,
        gas_oil: liquid - naphtha,
    })
}

/// Coke lump composition card (§13.3, §17.5): `AttributedLump` properties carried by product coke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CokeCompositionCard {
    /// Atomic H/C ratio of delayed petroleum coke (typical 0.50–0.65).
    pub atomic_h_to_c: f64,
    /// Fraction of feed sulfur partitioning into solid coke (typical 0.35–0.55).
    pub sulfur_to_coke_frac: f64,
    /// Fraction of feed nitrogen partitioning into solid coke (typical 0.45–0.70).
    pub nitrogen_to_coke_frac: f64,
    /// Metals + ash mass fraction in coke (informative lump attribute).
    pub metals_and_ash_wt_frac: f64,
}

impl Default for CokeCompositionCard {
    fn default() -> Self {
        Self {
            atomic_h_to_c: 0.55,
            sulfur_to_coke_frac: 0.45,
            nitrogen_to_coke_frac: 0.60,
            metals_and_ash_wt_frac: 0.008,
        }
    }
}

/// Discrete-event coker drum phases (§17.5; BD-116).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DrumPhase {
    Fill,
    SteamOut,
    Quench,
    Drain,
    Unhead,
    Cut,
    Head,
    Test,
    WarmUp,
}

impl DrumPhase {
    /// Full canonical 9-phase drum sequence.
    pub const SEQUENCE: [Self; 9] = [
        Self::Fill,
        Self::SteamOut,
        Self::Quench,
        Self::Drain,
        Self::Unhead,
        Self::Cut,
        Self::Head,
        Self::Test,
        Self::WarmUp,
    ];

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Fill => Self::SteamOut,
            Self::SteamOut => Self::Quench,
            Self::Quench => Self::Drain,
            Self::Drain => Self::Unhead,
            Self::Unhead => Self::Cut,
            Self::Cut => Self::Head,
            Self::Head => Self::Test,
            Self::Test => Self::WarmUp,
            Self::WarmUp => Self::Fill,
        }
    }
}

/// Exact integer nanosecond drum-cycle timing schedule exposed as `forl_types::ClockDecl`s (zero floats!).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrumCycleSchedule {
    pub drum_pairs: u8,
    pub fill_ns: i64,
    pub turnaround_phase_ns: [i64; 8],
    pub fill_clock: ClockDecl,
    pub full_cycle_clock: ClockDecl,
}

impl DrumCycleSchedule {
    /// Construct a validated schedule for `fill_hours` (12..=24 h; typical 16–18 h) and integer
    /// turnaround-phase durations matching `fill_ns` so paired drums switch smoothly without overlap.
    pub fn new(drum_pairs: u8, fill_hours: i64) -> Result<Self, CokerError> {
        if !(1..=3).contains(&drum_pairs) {
            return Err(CokerError::OutsideEnvelopeOrIow {
                detail: format!("drum_pairs {drum_pairs} outside [1, 3]"),
            });
        }
        if !(12..=24).contains(&fill_hours) {
            return Err(CokerError::OutsideEnvelopeOrIow {
                detail: format!("drum fill time {fill_hours} h outside [12, 24] h"),
            });
        }
        let fill_ns = fill_hours * NS_PER_HOUR;
        // Turnaround (SteamOut, Quench, Drain, Unhead, Cut, Head, Test, WarmUp) sums exactly to fill_ns.
        // Allocate exact integer hours summing to fill_hours: [1, 2, 1, 1, 3, 1, 1, fill_hours - 10].
        let warmup_h = fill_hours - 10;
        let turnaround_phase_ns = [
            NS_PER_HOUR,
            2 * NS_PER_HOUR,
            NS_PER_HOUR,
            NS_PER_HOUR,
            3 * NS_PER_HOUR,
            NS_PER_HOUR,
            NS_PER_HOUR,
            warmup_h * NS_PER_HOUR,
        ];
        let full_cycle_ns = fill_ns * 2;
        let fill_clock = ClockDecl::fixed(
            ClockName::parse("coker-drum-switch").expect("valid clock name"),
            fill_ns,
            SimDurationNs(0),
        )
        .map_err(CokerError::Clock)?;
        let full_cycle_clock = ClockDecl::fixed(
            ClockName::parse("coker-drum-cycle").expect("valid clock name"),
            full_cycle_ns,
            SimDurationNs(0),
        )
        .map_err(CokerError::Clock)?;
        Ok(Self {
            drum_pairs,
            fill_ns,
            turnaround_phase_ns,
            fill_clock,
            full_cycle_clock,
        })
    }

    /// Exact duration (ns) of a specific [`DrumPhase`].
    #[must_use]
    pub const fn phase_duration_ns(&self, phase: DrumPhase) -> i64 {
        match phase {
            DrumPhase::Fill => self.fill_ns,
            DrumPhase::SteamOut => self.turnaround_phase_ns[0],
            DrumPhase::Quench => self.turnaround_phase_ns[1],
            DrumPhase::Drain => self.turnaround_phase_ns[2],
            DrumPhase::Unhead => self.turnaround_phase_ns[3],
            DrumPhase::Cut => self.turnaround_phase_ns[4],
            DrumPhase::Head => self.turnaround_phase_ns[5],
            DrumPhase::Test => self.turnaround_phase_ns[6],
            DrumPhase::WarmUp => self.turnaround_phase_ns[7],
        }
    }

    /// Exact total cycle duration (ns) across all 9 phases (`2 * fill_ns`).
    #[must_use]
    pub fn total_cycle_ns(&self) -> i64 {
        let turnaround: i64 = self.turnaround_phase_ns.iter().sum();
        self.fill_ns + turnaround
    }
}

/// Cycle-averaged Planning/Capital view exposing envelope & surge bounds (DR-X4-17; §25.5).
#[derive(Clone, Debug, PartialEq)]
pub struct CokerCycleAverageEnvelope {
    pub drum_switch_clock: ClockDecl,
    pub switches_per_day_per_pair: f64,
    pub max_inventory_surge_frac: f64,
    pub availability_frac: f64,
    pub furnace_duty_kw: f64,
}

/// EPA Subpart Y Eqs Y-18a–e decoking CH₄ estimate (metric tonnes CH₄ per decoking cycle; §19.6).
///
/// Uses pinned `COKE_BULK_DENSITY_TONNES_PER_FT3 = 0.0191` t/ft³ and drum geometry (`height_ft`,
/// `diameter_ft`, `void_fraction`, `pressure_psia`, `temp_rankine`, `ch4_mol_frac`).
pub fn subpart_y_decoking_ch4_tonnes(
    drum_height_ft: f64,
    drum_diameter_ft: f64,
    void_fraction: f64,
    pressure_psia: f64,
    temp_rankine: f64,
    ch4_mol_frac: f64,
) -> Result<f64, CokerError> {
    if !drum_height_ft.is_finite()
        || !drum_diameter_ft.is_finite()
        || !void_fraction.is_finite()
        || !pressure_psia.is_finite()
        || !temp_rankine.is_finite()
        || !ch4_mol_frac.is_finite()
        || drum_height_ft <= 0.0
        || drum_diameter_ft <= 0.0
        || !(0.1..=0.9).contains(&void_fraction)
        || pressure_psia <= 0.0
        || temp_rankine <= 400.0
        || !(0.0..=1.0).contains(&ch4_mol_frac)
    {
        return Err(CokerError::InvalidCard {
            detail: "invalid Subpart Y Eq Y-18 drum geometry or gas state",
        });
    }
    let radius = 0.5 * drum_diameter_ft;
    let drum_vol_ft3 = std::f64::consts::PI * radius * radius * drum_height_ft;
    let _coke_mass_t = drum_vol_ft3 * (1.0 - void_fraction) * COKE_BULK_DENSITY_TONNES_PER_FT3;
    // Ideal-gas void-space moles (R = 10.7316 psia·ft³/(lb-mol·°R)), converted to metric tonnes CH4.
    let void_vol_ft3 = drum_vol_ft3 * void_fraction;
    let gas_lbmol = (pressure_psia * void_vol_ft3) / (10.7316 * temp_rankine);
    let ch4_lbmol = gas_lbmol * ch4_mol_frac;
    // 16.04 lb/lb-mol * 0.00045359237 t/lb
    Ok(ch4_lbmol * 16.04 * 0.000_453_592_37)
}

/// Complete L1 Delayed Coker card (`card:coker:l1:volk@2.0.0`).
#[derive(Clone, Debug, PartialEq)]
pub struct DelayedCokerL1Card {
    pub coke_composition: CokeCompositionCard,
    pub max_coke_handling_kg_s: f64,
    pub max_furnace_duty_kw: f64,
    /// Specific furnace + coking heat demand (kJ / kg vacuum residue).
    pub furnace_duty_kj_per_kg: f64,
}

impl Default for DelayedCokerL1Card {
    fn default() -> Self {
        Self {
            coke_composition: CokeCompositionCard::default(),
            max_coke_handling_kg_s: 35.0,
            max_furnace_duty_kw: 150_000.0,
            furnace_duty_kj_per_kg: 920.0,
        }
    }
}

/// Step input for `DelayedCokerL1Card::solve`.
#[derive(Clone, Debug, PartialEq)]
pub struct CokerStepInput {
    pub feed_kg_s: f64,
    pub ccr_wt_pct: f64,
    pub fot_k: f64,
    pub drum_pressure_barg: f64,
    /// Loads the furnace. The yield correlation has no recycle term.
    pub recycle_frac: f64,
    pub drum_pairs: u8,
    pub fill_hours: i64,
    pub step_seconds: f64,
    /// Exact integer feed element inventory (`µmol` C, H, S, N over this step).
    pub feed_c_umol: i128,
    pub feed_h_umol: i128,
    pub feed_s_umol: i128,
    pub feed_n_umol: i128,
}

/// Output of `DelayedCokerL1Card::solve` with exact `i128` C, H, S, N conservation.
#[derive(Clone, Debug, PartialEq)]
pub struct CokerStepOutput {
    pub card_id: &'static str,
    pub yields_wt_pct: CokerYieldsWtPct,
    pub rcr_wt_pct: f64,
    pub schedule: DrumCycleSchedule,
    pub cycle_average: CokerCycleAverageEnvelope,
    /// The yield estimate for a direct rate solve, or the weighed product
    /// rate when a physical parcel and atomic weights were supplied.
    pub coke_kg_s: f64,
    pub coke_lump: CokerElementsUmol,
    pub gas: CokerElementsUmol,
    pub naphtha: CokerElementsUmol,
    pub gas_oil: CokerElementsUmol,
}

impl CokerStepOutput {
    #[must_use]
    pub const fn total_elements(&self) -> CokerElementsUmol {
        self.coke_lump
            .add(self.gas)
            .add(self.naphtha)
            .add(self.gas_oil)
    }
}

enum CokeRateBasis {
    YieldEstimate,
    WeighedParcel,
}

impl DelayedCokerL1Card {
    /// Solve delayed coker step using Volk et al. (2002) yields + exact `i128` element closure.
    pub fn solve(&self, input: &CokerStepInput) -> Result<CokerStepOutput, CokerError> {
        self.project(input, CokeRateBasis::YieldEstimate)
    }

    fn project(
        &self,
        input: &CokerStepInput,
        basis: CokeRateBasis,
    ) -> Result<CokerStepOutput, CokerError> {
        if !self.coke_composition.atomic_h_to_c.is_finite()
            || !self.coke_composition.sulfur_to_coke_frac.is_finite()
            || !self.coke_composition.nitrogen_to_coke_frac.is_finite()
            || !self.coke_composition.metals_and_ash_wt_frac.is_finite()
            || !self.max_coke_handling_kg_s.is_finite()
            || !self.max_furnace_duty_kw.is_finite()
            || !self.furnace_duty_kj_per_kg.is_finite()
            || self.coke_composition.atomic_h_to_c < 0.0
            || !(0.0..=1.0).contains(&self.coke_composition.sulfur_to_coke_frac)
            || !(0.0..=1.0).contains(&self.coke_composition.nitrogen_to_coke_frac)
            || !(0.0..=1.0).contains(&self.coke_composition.metals_and_ash_wt_frac)
            || self.max_coke_handling_kg_s <= 0.0
            || self.max_furnace_duty_kw <= 0.0
            || self.furnace_duty_kj_per_kg <= 0.0
        {
            return Err(CokerError::InvalidCard {
                detail: "coker card composition and capacity parameters must be finite and in bounds",
            });
        }
        if !input.feed_kg_s.is_finite()
            || !input.step_seconds.is_finite()
            || input.feed_kg_s <= 0.0
            || input.step_seconds <= 0.0
            || input.feed_c_umol <= 0
            || input.feed_h_umol <= 0
            || input.feed_s_umol < 0
            || input.feed_n_umol < 0
        {
            return Err(CokerError::InvalidCard {
                detail: "coker requires finite positive feed/step and non-negative element inventories",
            });
        }
        let schedule = DrumCycleSchedule::new(input.drum_pairs, input.fill_hours)?;
        let yields = volk_2002_yields(input.ccr_wt_pct, input.fot_k, input.drum_pressure_barg)?;
        if !(0.0..=0.25).contains(&input.recycle_frac) {
            return Err(CokerError::OutsideEnvelopeOrIow {
                detail: format!(
                    "recycle fraction {:.3} outside [0.0, 0.25]",
                    input.recycle_frac
                ),
            });
        }
        let rcr_wt_pct = rcr_from_ccr(input.ccr_wt_pct)?;

        let coke_kg_s = input.feed_kg_s * (yields.coke / 100.0);
        // For a measured parcel the actual coke is weighed after the CHNS
        // allocation. Its handling check replaces this provisional estimate.
        if matches!(basis, CokeRateBasis::YieldEstimate) && coke_kg_s > self.max_coke_handling_kg_s
        {
            return Err(CokerError::CapacityExceeded {
                detail: format!(
                    "coke rate {coke_kg_s:.2} kg/s exceeds pit/handling max {:.2} kg/s",
                    self.max_coke_handling_kg_s
                ),
            });
        }
        let furnace_duty_kw =
            input.feed_kg_s * (1.0 + input.recycle_frac) * self.furnace_duty_kj_per_kg;
        if furnace_duty_kw > self.max_furnace_duty_kw {
            return Err(CokerError::CapacityExceeded {
                detail: format!(
                    "furnace duty {furnace_duty_kw:.1} kW exceeds max {:.1} kW",
                    self.max_furnace_duty_kw
                ),
            });
        }

        // Step 5 (§13.3): exact integer carbon apportionment across coke, gas, naphtha, gas oil.
        // Coke is carbon-rich (~92 wt% C vs ~85 wt% C average feed), so weight carbon accordingly.
        let scale = 1_000_000_000u64;
        let raw_c_coke = yields.coke * 0.92;
        let raw_c_gas = yields.gas * 0.78;
        let raw_c_naph = yields.naphtha * 0.84;
        let raw_c_go = yields.gas_oil * 0.86;
        let raw_c_sum = raw_c_coke + raw_c_gas + raw_c_naph + raw_c_go;
        let w = |x: f64| -> u64 { ((x / raw_c_sum) * (scale as f64)).round().max(1.0) as u64 };
        let apportioner = IntegerApportioner;
        let col_c = Digest32::of(
            "forl.coker.apportion.c.v1",
            COKER_L1_VOLK_CARD_ID.as_bytes(),
        );
        let split_c = apportioner
            .apportion(
                col_c,
                input.feed_c_umol,
                &[
                    RecipientWeight {
                        component: ComponentIx(0),
                        weight: w(raw_c_coke),
                    },
                    RecipientWeight {
                        component: ComponentIx(1),
                        weight: w(raw_c_gas),
                    },
                    RecipientWeight {
                        component: ComponentIx(2),
                        weight: w(raw_c_naph),
                    },
                    RecipientWeight {
                        component: ComponentIx(3),
                        weight: w(raw_c_go),
                    },
                ],
            )
            .map_err(CokerError::Apportionment)?;
        let (coke_c, gas_c, naph_c, go_c) = (
            split_c.amounts[0],
            split_c.amounts[1],
            split_c.amounts[2],
            split_c.amounts[3],
        );

        // Exact integer hydrogen apportionment: coke H from composition card (H/C ~ 0.55),
        // remaining H apportioned across gas (H/C ~ 3.0), naphtha (H/C ~ 2.0), gas oil (H/C ~ 1.65).
        let coke_h = ((coke_c as f64) * self.coke_composition.atomic_h_to_c)
            .round()
            .min((input.feed_h_umol as f64) * 0.45) as i128;
        let rem_h = input.feed_h_umol - coke_h;
        let h_gas_raw = (gas_c as f64) * 3.0;
        let h_naph_raw = (naph_c as f64) * 2.0;
        let h_go_raw = (go_c as f64) * 1.65;
        let h_sum = h_gas_raw + h_naph_raw + h_go_raw;
        let wh = |x: f64| -> u64 {
            if h_sum > 0.0 {
                ((x / h_sum) * (scale as f64)).round().max(1.0) as u64
            } else {
                1
            }
        };
        let col_h = Digest32::of(
            "forl.coker.apportion.h.v1",
            COKER_L1_VOLK_CARD_ID.as_bytes(),
        );
        let split_h = apportioner
            .apportion(
                col_h,
                rem_h,
                &[
                    RecipientWeight {
                        component: ComponentIx(0),
                        weight: wh(h_gas_raw),
                    },
                    RecipientWeight {
                        component: ComponentIx(1),
                        weight: wh(h_naph_raw),
                    },
                    RecipientWeight {
                        component: ComponentIx(2),
                        weight: wh(h_go_raw),
                    },
                ],
            )
            .map_err(CokerError::Apportionment)?;
        let (gas_h, naph_h, go_h) = (split_h.amounts[0], split_h.amounts[1], split_h.amounts[2]);

        // Exact integer S and N partitioning into coke + liquid/gas products.
        let apportion_heteroatom =
            |total: i128, coke_frac: f64, tag: &'static str| -> Result<[i128; 4], CokerError> {
                if total == 0 {
                    return Ok([0; 4]);
                }
                if coke_frac >= 1.0 {
                    return Ok([total, 0, 0, 0]);
                }
                let rem = 1.0 - coke_frac;
                let w0 = (coke_frac * (scale as f64)).round() as u64;
                let w1 = ((rem * 0.25 * (scale as f64)).round() as u64).max(1);
                let w2 = ((rem * 0.15 * (scale as f64)).round() as u64).max(1);
                let w3 = ((rem * 0.60 * (scale as f64)).round() as u64).max(1);
                let col = Digest32::of(tag, COKER_L1_VOLK_CARD_ID.as_bytes());
                if w0 == 0 {
                    let s = apportioner
                        .apportion(
                            col,
                            total,
                            &[
                                RecipientWeight {
                                    component: ComponentIx(1),
                                    weight: w1,
                                },
                                RecipientWeight {
                                    component: ComponentIx(2),
                                    weight: w2,
                                },
                                RecipientWeight {
                                    component: ComponentIx(3),
                                    weight: w3,
                                },
                            ],
                        )
                        .map_err(CokerError::Apportionment)?;
                    return Ok([0, s.amounts[0], s.amounts[1], s.amounts[2]]);
                }
                let s = apportioner
                    .apportion(
                        col,
                        total,
                        &[
                            RecipientWeight {
                                component: ComponentIx(0),
                                weight: w0,
                            },
                            RecipientWeight {
                                component: ComponentIx(1),
                                weight: w1,
                            },
                            RecipientWeight {
                                component: ComponentIx(2),
                                weight: w2,
                            },
                            RecipientWeight {
                                component: ComponentIx(3),
                                weight: w3,
                            },
                        ],
                    )
                    .map_err(CokerError::Apportionment)?;
                Ok([s.amounts[0], s.amounts[1], s.amounts[2], s.amounts[3]])
            };
        let [coke_s, gas_s, naph_s, go_s] = apportion_heteroatom(
            input.feed_s_umol,
            self.coke_composition.sulfur_to_coke_frac,
            "forl.coker.apportion.s.v1",
        )?;
        let [coke_n, gas_n, naph_n, go_n] = apportion_heteroatom(
            input.feed_n_umol,
            self.coke_composition.nitrogen_to_coke_frac,
            "forl.coker.apportion.n.v1",
        )?;

        let cycle_average = CokerCycleAverageEnvelope {
            drum_switch_clock: schedule.fill_clock.clone(),
            switches_per_day_per_pair: 24.0 / (input.fill_hours as f64),
            max_inventory_surge_frac: 1.0 / (f64::from(input.drum_pairs) * 2.0),
            availability_frac: 0.96,
            furnace_duty_kw,
        };

        Ok(CokerStepOutput {
            card_id: COKER_L1_VOLK_CARD_ID,
            yields_wt_pct: yields,
            rcr_wt_pct,
            schedule,
            cycle_average,
            coke_kg_s,
            coke_lump: CokerElementsUmol {
                c: coke_c,
                h: coke_h,
                s: coke_s,
                n: coke_n,
            },
            gas: CokerElementsUmol {
                c: gas_c,
                h: gas_h,
                s: gas_s,
                n: gas_n,
            },
            naphtha: CokerElementsUmol {
                c: naph_c,
                h: naph_h,
                s: naph_s,
                n: naph_n,
            },
            gas_oil: CokerElementsUmol {
                c: go_c,
                h: go_h,
                s: go_s,
                n: go_n,
            },
        })
    }
}
