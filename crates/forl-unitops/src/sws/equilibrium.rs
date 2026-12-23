//! Ammonia, carbon dioxide and hydrogen sulfide over sour water: pressures and heats from one set of published constants.
//!
//! This is the SWEQ model of G. M. Wilson, "A New Correlation of NH3, CO2, and H2S Volatility Data from Aqueous Sour Water
//! Systems", EPA-600/2-80-067, 1980. The gases dissolve and then react:
//!
//! - NH₃ + H⁺ ⇌ NH₄⁺ and H₂O ⇌ H⁺ + OH⁻,
//! - H₂S ⇌ H⁺ + HS⁻ and HS⁻ ⇌ H⁺ + S²⁻,
//! - CO₂ + H₂O ⇌ H⁺ + HCO₃⁻ and HCO₃⁻ ⇌ H⁺ + CO₃²⁻,
//! - NH₃ + HCO₃⁻ ⇌ NH₂COO⁻ + H₂O.
//!
//! Only the free molecules have a pressure, so an acid holds ammonia back and ammonia holds the acids back. The charges must
//! add up to zero, and that fixes the acidity. Heats come from the same constants, by the slope of each with temperature.
//!
//! `tests/plant_sour_water.rs` compares the pressures with the report's own program and with the measurements that it prints.

use forl_qty::det;
use forl_thermo_bridge::gas::GasError;
use std::fmt;

/// Amounts of ammonia, carbon dioxide and hydrogen sulfide, in this order.
pub type Gases = [f64; 3];
pub const AMMONIA: usize = 0;
pub const CARBON_DIOXIDE: usize = 1;
pub const HYDROGEN_SULFIDE: usize = 2;

/// Of the three gases. The report's own values.
pub const KG_MOL: Gases = [0.017_031, 0.044_01, 0.034_08]; // numbers: published (Wilson 1980)
pub(super) const WATER_KG_MOL: f64 = 0.018_015; // numbers: exact
pub(super) const R_GAS_J_MOL_K: f64 = 8.314_462_618; // numbers: exact
const PASCAL_PER_PSI: f64 = 6_894.757_293; // numbers: exact
const RANKINE_PER_KELVIN: f64 = 1.8; // numbers: exact

/// "Estimated ranges of applicability": 20 to 140 °C, up to 50 psia, up to about 30 wt% dissolved.
const TEMPERATURE_K: [f64; 2] = [293.15, 413.15]; // numbers: published (Wilson 1980)
const PRESSURE_PA: [f64; 2] = [0.0, 344_737.9]; // numbers: published (Wilson 1980)
const DISSOLVED: [f64; 2] = [0.0, 0.30]; // numbers: published (Wilson 1980)

/// ln K = a + b/T + c/T² + d/T³ + e/T⁴ with T in degrees Rankine and concentrations in mol per kg of solution.
type Law = [f64; 5];
// numbers: published (Wilson 1980)
const HYDROSULFIDE: Law = [-293.88, 683_858.0, -6.271_25e8, 2.555_1e11, -3.917_57e13];
// numbers: published (Wilson 1980)
const SULFIDE: Law = [
    -657.965,
    1_649_360.0,
    -15.896_4e8,
    6.724_72e11,
    -10.604_3e13,
];
// numbers: published (Wilson 1980)
const BICARBONATE: Law = [-241.79, 536_256.0, -4.812_3e8, 1.94e11, -2.964_45e13];
// numbers: published (Wilson 1980)
const CARBONATE: Law = [-295.6, 655_893.0, -5.966_7e8, 2.424_9e11, -3.719_2e13];
// numbers: published (Wilson 1980)
const AMMONIUM: Law = [1.587, 11_160.0, 0.0, 0.0, 0.0];
// numbers: published (Wilson 1980)
const CARBAMATE: Law = [-5.40, 3_465.0, 0.0, 0.0, 0.0];
// numbers: published (Wilson 1980)
const HYDROXIDE: Law = [39.555_4, -177_822.0, 1.843e8, -0.854_1e11, 1.429_2e13];
/// What the other acid does to the first step of hydrogen sulfide and of carbon dioxide, per mol/kg of that acid.
// numbers: published (Wilson 1980)
const ACID_ON_ACID: [f64; 2] = [0.427, -0.278];
/// (a + b/T) I^0.4 on the first step of carbon dioxide, I the ionic strength.
// numbers: published (Wilson 1980)
const IONIC: [f64; 2] = [-1.32, 1_558.8];
// numbers: published (Wilson 1980)
const IONIC_POWER: f64 = 0.4;
/// Henry's constants, psi per mol/kg. That of ammonia is a + b/T + c ln T + dT.
// numbers: published (Wilson 1980)
const HENRY_AMMONIA: [f64; 4] = [178.339, -15_517.91, -25.676_7, 0.019_66];
// numbers: published (Wilson 1980)
const HENRY_CARBON_DIOXIDE: Law = [18.33, -24_895.1, 0.223_996e8, -0.090_918e11, 0.126_01e13];
// numbers: published (Wilson 1980)
const HENRY_HYDROGEN_SULFIDE: Law = [100.684, -246_254.0, 2.390_29e8, -1.018_98e11, 1.597_34e13];
/// (a + b/T) per mol/kg: free ammonia on its own constant, and carbon dioxide on that of hydrogen sulfide.
// numbers: published (Wilson 1980)
const AMMONIA_ON_AMMONIA: [f64; 2] = [-0.168_2, 131.4];
// numbers: published (Wilson 1980)
const CARBON_DIOXIDE_ON_SULFIDE: [f64; 2] = [0.965, -486.0];
/// Acids on ammonia's constant (carbon dioxide counts twice), and free ammonia on that of hydrogen sulfide.
// numbers: published (Wilson 1980)
const ACID_ON_AMMONIA: f64 = 0.06;
// numbers: published (Wilson 1980)
const AMMONIA_ON_SULFIDE: f64 = -0.05;

const TOLERANCE: f64 = 1e-13; // numbers: solver
const TRIES: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub enum SourWaterError {
    /// A size, flow or share that no unit can have.
    InvalidSpecification,
    /// Outside the range that the report states for its law.
    OutsideDomain {
        variable: &'static str,
        value: f64,
        supported: [f64; 2],
    },
    /// The heat does not raise steam on every tray.
    NoSteam,
    NoConvergence {
        residual: f64,
    },
    Water(GasError),
}

impl SourWaterError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification => Some(902),
            Self::OutsideDomain { .. } | Self::NoSteam => Some(106),
            Self::NoConvergence { .. } => Some(107),
            Self::Water(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for SourWaterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSpecification => write!(f, "invalid sour water stripper"),
            Self::OutsideDomain {
                variable,
                value,
                supported: [low, high],
            } => write!(f, "{variable} {value} outside [{low}, {high}]"),
            Self::NoSteam => write!(f, "too little steam to keep every tray boiling"),
            Self::NoConvergence { residual } => {
                write!(f, "the stripper did not converge: {residual:e} left")
            }
            Self::Water(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for SourWaterError {}

impl From<GasError> for SourWaterError {
    fn from(error: GasError) -> Self {
        Self::Water(error)
    }
}

/// What is dissolved, in mol per kg of solution.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SourWater {
    /// Each gas in all its forms.
    pub gases: Gases,
    /// Strong base such as caustic, less strong acid. An acid binds ammonia for good.
    pub base: f64,
}

/// Sour water at equilibrium.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equilibrium {
    pub pressures_pa: Gases,
    /// Moles of water in a mole of solution, ions counted.
    pub water_share: f64,
    pub ph: f64,
    /// Heat given off when the gases dissolved and reacted, J per kg of solution.
    pub heat_j_kg: f64,
}

/// ln K and its slope with 1/T.
fn at(law: &Law, over: f64) -> [f64; 2] {
    let [a, b, c, d, e] = *law;
    [
        a + over * (b + over * (c + over * (d + over * e))),
        b + over * (2.0 * c + over * (3.0 * d + over * 4.0 * e)), // numbers: exact
    ]
}

/// The constants at one temperature and composition: each with its slope.
struct Constants {
    hydrosulfide: [f64; 2],
    sulfide: [f64; 2],
    bicarbonate: [f64; 2],
    carbonate: [f64; 2],
    ammonium: [f64; 2],
    carbamate: [f64; 2],
    hydroxide: [f64; 2],
}

/// mol/kg.
#[derive(Clone, Copy, Debug, Default)]
struct Species {
    ammonia: f64,
    ammonium: f64,
    carbamate: f64,
    carbon_dioxide: f64,
    bicarbonate: f64,
    carbonate: f64,
    hydrogen_sulfide: f64,
    hydrosulfide: f64,
    sulfide: f64,
    hydrogen: f64,
    hydroxide: f64,
}

impl Constants {
    fn new(over: f64, gases: &Gases) -> Self {
        let real = |law: &Law, more: f64| {
            let [ln, slope] = at(law, over);
            [det::exp(ln + more), slope]
        };
        Self {
            hydrosulfide: real(&HYDROSULFIDE, ACID_ON_ACID[0] * gases[CARBON_DIOXIDE]),
            sulfide: real(&SULFIDE, 0.0),
            bicarbonate: real(&BICARBONATE, ACID_ON_ACID[1] * gases[HYDROGEN_SULFIDE]),
            carbonate: real(&CARBONATE, 0.0),
            ammonium: real(&AMMONIUM, 0.0),
            carbamate: real(&CARBAMATE, 0.0),
            hydroxide: real(&HYDROXIDE, 0.0),
        }
    }

    /// Every species for one acidity. `strengthened` multiplies the first step of carbon dioxide.
    fn species(&self, gases: &Gases, hydrogen: f64, strengthened: f64) -> Species {
        let first = self.hydrosulfide[0] / hydrogen;
        let second = first * self.sulfide[0] / hydrogen;
        let hydrogen_sulfide = gases[HYDROGEN_SULFIDE] / (1.0 + first + second);
        // Ammonia and carbon dioxide meet in the carbamate: a quadratic for the free ammonia.
        let bicarbonate = strengthened * self.bicarbonate[0] / hydrogen;
        let alone = 1.0 + bicarbonate * (1.0 + self.carbonate[0] / hydrogen);
        let with_ammonia = bicarbonate * self.carbamate[0];
        let protonated = 1.0 + self.ammonium[0] * hydrogen;
        let (total, carbon) = (gases[AMMONIA], gases[CARBON_DIOXIDE]);
        let a = protonated * with_ammonia;
        let b = protonated * alone + with_ammonia * (carbon - total);
        let c = total * alone;
        let root = det::sqrt(b * b + 4.0 * a * c); // numbers: exact
        // Of the two equal forms of the root, the one that adds.
        let ammonia = if b >= 0.0 {
            2.0 * c / (b + root)
        } else {
            (root - b) / (2.0 * a)
        };
        let carbon_dioxide = carbon / (alone + with_ammonia * ammonia);
        Species {
            ammonia,
            ammonium: self.ammonium[0] * hydrogen * ammonia,
            carbamate: with_ammonia * carbon_dioxide * ammonia,
            carbon_dioxide,
            bicarbonate: bicarbonate * carbon_dioxide,
            carbonate: bicarbonate * carbon_dioxide * self.carbonate[0] / hydrogen,
            hydrogen_sulfide,
            hydrosulfide: first * hydrogen_sulfide,
            sulfide: second * hydrogen_sulfide,
            hydrogen,
            hydroxide: self.hydroxide[0] / hydrogen,
        }
    }

    /// The acidity at which the charges add up to zero.
    fn neutral(
        &self,
        water: &SourWater,
        strengthened: f64,
        near: Option<f64>,
    ) -> Result<(f64, Species), SourWaterError> {
        let charge = |ln_hydrogen: f64| {
            let s = self.species(&water.gases, det::exp(ln_hydrogen), strengthened);
            s.excess() + water.base
        };
        // pH 16 to -2, or close to the last answer.
        let (mut low, mut high) = near.map_or((-36.9, 4.7), |x| (x - 0.5, x + 0.5)); // numbers: solver
        let (mut at_low, mut at_high) = (charge(low), charge(high));
        if at_low > 0.0 || at_high < 0.0 {
            return match near {
                Some(_) => self.neutral(water, strengthened, None),
                None => Err(SourWaterError::NoConvergence { residual: at_low }),
            };
        }
        // Regula falsi with the Illinois rule, and a halving whenever the bracket has shrunk too little.
        let mut side = 0;
        for step in 0..TRIES {
            let width = high - low;
            if width <= TOLERANCE * low.abs().max(1.0) {
                break;
            }
            let mut x = low - at_low * width / (at_high - at_low);
            if step % 4 == 3 || !(low < x && x < high) {
                x = 0.5 * (low + high);
            }
            if x <= low || x >= high {
                break;
            }
            let here = charge(x);
            if here == 0.0 {
                (low, high) = (x, x);
            } else if here < 0.0 {
                (low, at_low) = (x, here);
                if side == -1 {
                    at_high *= 0.5;
                }
                side = -1;
            } else {
                (high, at_high) = (x, here);
                if side == 1 {
                    at_low *= 0.5;
                }
                side = 1;
            }
        }
        let x = 0.5 * (low + high);
        Ok((x, self.species(&water.gases, det::exp(x), strengthened)))
    }
}

impl Species {
    /// Positive charges less negative ones, without the strong base.
    fn excess(&self) -> f64 {
        self.ammonium + self.hydrogen
            - self.hydroxide
            - self.hydrosulfide
            - 2.0 * self.sulfide
            - self.bicarbonate
            - 2.0 * self.carbonate
            - self.carbamate
    }

    fn ionic_strength(&self, base: f64) -> f64 {
        0.5 * (self.ammonium
            + self.hydrogen
            + self.hydroxide
            + self.hydrosulfide
            + 4.0 * self.sulfide // numbers: exact
            + self.bicarbonate
            + 4.0 * self.carbonate // numbers: exact
            + self.carbamate
            + base.abs())
    }

    fn dissolved(&self) -> f64 {
        self.ammonia
            + self.ammonium
            + self.carbamate
            + self.carbon_dioxide
            + self.bicarbonate
            + self.carbonate
            + self.hydrogen_sulfide
            + self.hydrosulfide
            + self.sulfide
            + self.hydrogen
            + self.hydroxide
    }
}

impl SourWater {
    /// kg of water in a kg of solution.
    pub fn water_kg(&self) -> f64 {
        1.0 - self.dissolved_kg()
    }

    fn dissolved_kg(&self) -> f64 {
        self.gases.iter().zip(KG_MOL).map(|(n, kg)| n * kg).sum()
    }

    pub(super) fn check(&self, kelvin: f64) -> Result<(), SourWaterError> {
        let sound = self.gases.iter().all(|n| n.is_finite() && *n >= 0.0)
            && self.base.is_finite()
            && kelvin.is_finite();
        if !sound {
            return Err(SourWaterError::InvalidSpecification);
        }
        within("temperature, K", kelvin, TEMPERATURE_K)?;
        within("dissolved gas, kg/kg", self.dissolved_kg(), DISSOLVED)
    }

    /// Pressures, acidity and heat at a temperature.
    pub fn evaluate(&self, kelvin: f64) -> Result<Equilibrium, SourWaterError> {
        self.check(kelvin)?;
        self.solve(kelvin)
    }

    /// The same without a look at the range, for a column on its way to an answer inside it.
    pub(super) fn solve(&self, kelvin: f64) -> Result<Equilibrium, SourWaterError> {
        let over = 1.0 / (RANKINE_PER_KELVIN * kelvin);
        let constants = Constants::new(over, &self.gases);
        let ionic = IONIC[0] + IONIC[1] * over;
        let strengthened = |strength: f64| {
            if strength > 0.0 {
                det::exp(ionic * det::exp(IONIC_POWER * det::ln(strength)))
            } else {
                1.0
            }
        };
        let (mut ln_hydrogen, mut species) = constants.neutral(self, 1.0, None)?;
        let mut strength = 0.0;
        if self.gases[CARBON_DIOXIDE] > 0.0 {
            let mut left = f64::INFINITY;
            for _ in 0..TRIES {
                let next = species.ionic_strength(self.base);
                left = (next - strength).abs();
                strength = next;
                if left <= 10.0 * TOLERANCE * strength {
                    break;
                }
                (ln_hydrogen, species) =
                    constants.neutral(self, strengthened(strength), Some(ln_hydrogen))?;
            }
            if left > 1e-9 * strength {
                return Err(SourWaterError::NoConvergence { residual: left });
            }
        }

        let rankine = 1.0 / over;
        let [ammonia, carbon_dioxide, hydrogen_sulfide] = self.gases;
        let [a, b, c, d] = HENRY_AMMONIA;
        let per_ammonia = AMMONIA_ON_AMMONIA[0] + AMMONIA_ON_AMMONIA[1] * over;
        let per_acid = CARBON_DIOXIDE_ON_SULFIDE[0] + CARBON_DIOXIDE_ON_SULFIDE[1] * over;
        let [over_carbon, slope_carbon] = at(&HENRY_CARBON_DIOXIDE, over);
        let [over_sulfur, slope_sulfur] = at(&HENRY_HYDROGEN_SULFIDE, over);
        let ln_henry = [
            a + b * over
                + c * det::ln(rankine)
                + d * rankine
                + per_ammonia * species.ammonia
                + ACID_ON_AMMONIA * (2.0 * carbon_dioxide + hydrogen_sulfide),
            over_carbon,
            over_sulfur + AMMONIA_ON_SULFIDE * species.ammonia + per_acid * carbon_dioxide,
        ];
        let free = [
            species.ammonia,
            species.carbon_dioxide,
            species.hydrogen_sulfide,
        ];
        let water = self.water_kg() / WATER_KG_MOL;

        // A slope with 1/T is a heat over the gas constant. The heat of a kilogram counts half of what ammonia does to itself.
        let slope_ammonia =
            b - c * rankine - d * rankine * rankine + 0.5 * AMMONIA_ON_AMMONIA[1] * species.ammonia;
        let slope_sulfur = slope_sulfur + CARBON_DIOXIDE_ON_SULFIDE[1] * carbon_dioxide;
        let k = &constants;
        let first_carbon = k.bicarbonate[1]
            + if strength > 0.0 {
                IONIC[1] * det::exp(IONIC_POWER * det::ln(strength))
            } else {
                0.0
            };
        let bound = -ammonia * slope_ammonia
            - carbon_dioxide * slope_carbon
            - hydrogen_sulfide * slope_sulfur
            + species.ammonium * k.ammonium[1]
            + species.hydroxide * k.hydroxide[1]
            + (species.hydrosulfide + species.sulfide) * k.hydrosulfide[1]
            + species.sulfide * k.sulfide[1]
            + (species.bicarbonate + species.carbonate + species.carbamate) * first_carbon
            + species.carbonate * k.carbonate[1]
            + species.carbamate * k.carbamate[1];
        Ok(Equilibrium {
            pressures_pa: std::array::from_fn(|i| PASCAL_PER_PSI * det::exp(ln_henry[i]) * free[i]),
            water_share: water / (water + species.dissolved() + self.base.abs()),
            ph: -ln_hydrogen / std::f64::consts::LN_10,
            heat_j_kg: bound * R_GAS_J_MOL_K / RANKINE_PER_KELVIN,
        })
    }
}

pub(super) fn within(
    variable: &'static str,
    value: f64,
    supported: [f64; 2],
) -> Result<(), SourWaterError> {
    if (supported[0]..=supported[1]).contains(&value) {
        Ok(())
    } else {
        Err(SourWaterError::OutsideDomain {
            variable,
            value,
            supported,
        })
    }
}

pub(super) fn check_pressure(pascal: f64) -> Result<(), SourWaterError> {
    within("pressure, Pa", pascal, PRESSURE_PA)
}
