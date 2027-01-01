//! What stands behind the numbers of an equation of state, and what may be made of its answers (§55.1, BD-109).
//!
//! FrankenSim evaluates the equation of Peng and Robinson (1976), looks for the stable phases of a mixture and splits it. It takes critical points,
//! acentric factors and interaction coefficients as bare numbers. A [`PrPackage`] knows of each where it comes from and where it holds, and refuses where
//! one would have to be guessed. What it finds comes as a [`FlashReceipt`], which says where the mixture lies outside of what anybody has checked.

use crate::records::HeatRecord;
use forl_qty::fs_boundary::{MolarMass, Pressure, Temperature};
use forl_stream::ComponentIx;
use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId};
use forl_types::{Digest32, DigestEncoder};
use fs_thermochem::eos::peng_robinson::{MAX_PENG_ROBINSON_COMPONENTS_V1, PengRobinsonComponentV1};
use std::collections::BTreeMap;
use std::fmt;

mod receipt;
mod reduction;
mod state;
pub use receipt::{
    FlashReceipt, Parted, PhaseWeights, ThermoReplayMode, ThermoScope, TransferError,
    quantize_fraction,
};
pub use reduction::{Lump, Reduction};
pub use state::{FlashCondition, FlashSpec, Phases, Purpose, Standing};
pub(crate) use state::{Settled, settled};

/// The revision of FrankenSim that this crate is built with.
pub const FRANKENSIM: &str = "3a08c110133de5a4a1ea29dd11e98ae9df349c22";
/// Up to this acentric factor the law of 1976 stands; up to the second one its successor of 1978 is passed to it as another factor.
pub const LIGHT: f64 = 0.49;
pub const HEAVIEST: f64 = 1.5;
/// A mixture with a larger share of hydrogen than this is rich in it. The plan says "trace" and no number, so this one is ours.
pub const TRACE_HYDROGEN: f64 = 0.01;

const MODEL: &str = "Peng-Robinson 1976";

/// Where a number holds. Both ends belong to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Validity {
    pub kelvin: [f64; 2],
    pub pascal: [f64; 2],
}

/// The catalogue entry that a row was lowered from, and the record of its uncertainty if there is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub entry: Digest32,
    pub uncertainty: Option<Digest32>,
}

/// What a component is to its neighbours. Two hydrocarbons may go without an interaction coefficient, and nothing else may.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// A cut of an oil too.
    Hydrocarbon,
    Hydrogen,
    /// Nitrogen, carbon dioxide, hydrogen sulfide and every other gas that is no hydrocarbon.
    Gas,
    Water,
}

/// From where a record of heat counts.
#[derive(Clone, Debug, PartialEq)]
pub enum Datum {
    /// From the elements, on this reference.
    Formation(EnthalpyReferenceId),
    /// From this temperature, without the heat of formation.
    SensibleOnly { zero_k: f64 },
    /// By a label of its source that nobody has declared equal to a reference.
    Named(String),
    /// From liquid water at its triple point, as the steam tables do.
    If97,
}

/// The critical point of a component and what else the equation wants to know, with the heat of its ideal gas.
#[derive(Clone, Debug, PartialEq)]
pub struct PrComponentParams {
    pub slot: ComponentIx,
    pub family: Family,
    pub critical_k: f64,
    pub critical_pa: f64,
    pub acentric: f64,
    pub kg_mol: f64,
    /// Péneloux's constant shift of the volume. FrankenSim takes it off the volume and off the heat, so nobody here does it again.
    pub shift_m3_mol: f64,
    pub gas: HeatRecord,
    pub datum: Datum,
    pub validity: Validity,
    pub source: Source,
}

/// How strongly two components attract each other, less than their mean.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KijLaw {
    Constant(f64),
    /// It tells a split at one temperature. How it turns the heat of a phase is in no formula here, so a flash with it knows no heat.
    LinearInT {
        at_k: f64,
        value: f64,
        per_k: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrPairParams {
    /// The earlier slot first.
    pub pair: [ComponentIx; 2],
    pub law: KijLaw,
    pub validity: Validity,
    pub source: Source,
}

/// How the equation is told that a component is heavy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlphaLaw {
    Pr76,
    Pr78Remap,
}

/// A reason why nobody vouches for an answer (§55). None of them makes it wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uncertified {
    HeavyCut(ComponentIx),
    /// More than [`TRACE_HYDROGEN`] of the mixture.
    HydrogenRich,
    /// Water would part from the oil as a third phase, which the equation does not have.
    Water(ComponentIx),
    /// A coefficient that changes with temperature.
    TemperatureLaw([ComponentIx; 2]),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ThermoError {
    /// The rows are no package, or the question is none.
    Malformed(&'static str),
    OutsideValidity {
        variable: &'static str,
        value: f64,
        supported: [f64; 2],
        model: &'static str,
    },
    /// A decision would rest on a number whose uncertainty nobody has stated.
    UncertaintyUnknown(Vec<ComponentIx>),
    WorkExhausted {
        evaluations: usize,
    },
    NotConverged {
        iterations: usize,
    },
    PhaseOutsideModel {
        what: &'static str,
        value: f64,
        supported: [f64; 2],
    },
    /// The searches for phases contradict each other, or the state is so near to a critical point that they cannot tell.
    Ambiguous(String),
    /// No temperature where the package holds gives the mixture this heat, J/mol.
    NotBracketed {
        target: f64,
        supported: [f64; 2],
    },
    ForeignDatum {
        /// The component of a package.
        slot: Option<ComponentIx>,
        datum: Datum,
        expected: EnthalpyReferenceId,
    },
    /// A lump boils on average where another lump's cuts do, so it does not stand for its own.
    Reduction {
        lump: usize,
        boils_k: f64,
    },
    Uncertified(Vec<Uncertified>),
    PairUnsourced([ComponentIx; 2]),
    /// FrankenSim refused for a reason that has no code, in its own words.
    Kernel(String),
}

impl ThermoError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OutsideValidity { .. } => Some(106),
            Self::NotConverged { .. } => Some(107),
            Self::UncertaintyUnknown(_) => Some(203),
            Self::WorkExhausted { .. } => Some(903),
            Self::PhaseOutsideModel { .. } => Some(921),
            Self::Ambiguous(_) => Some(922),
            Self::NotBracketed { .. } => Some(923),
            Self::ForeignDatum { .. } => Some(EnergyReferenceMismatch::CODE),
            Self::Reduction { .. } => Some(925),
            Self::Uncertified(_) => Some(926),
            Self::PairUnsourced(_) => Some(927),
            Self::Malformed(_) | Self::Kernel(_) => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::ForeignDatum {
                datum: Datum::Formation(_) | Datum::If97,
                ..
            } => Some(EnergyReferenceMismatch::SUBCASE),
            _ => None,
        }
    }
}

impl fmt::Display for ThermoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutsideValidity {
                variable,
                value,
                supported: [low, high],
                model,
            } => write!(f, "{model}: {variable} {value} outside [{low}, {high}]"),
            Self::PhaseOutsideModel {
                what,
                value,
                supported: [low, high],
            } => write!(f, "{MODEL}: {what} {value} outside [{low}, {high}]"),
            Self::NotBracketed {
                target,
                supported: [low, high],
            } => write!(f, "{MODEL}: {target} J/mol outside [{low}, {high}]"),
            other => write!(f, "{other:?}"),
        }
    }
}

impl std::error::Error for ThermoError {}

pub(super) fn within(
    variable: &'static str,
    value: f64,
    supported: [f64; 2],
) -> Result<(), ThermoError> {
    if (supported[0]..=supported[1]).contains(&value) {
        return Ok(());
    }
    Err(ThermoError::OutsideValidity {
        variable,
        value,
        supported,
        model: MODEL,
    })
}

/// The acentric factor that gives the law of 1976 what the law of 1978 has at `acentric`: both know it only through one number, κ.
pub fn remapped(acentric: f64) -> f64 {
    let kappa = 0.379_642 + acentric * (1.485_03 + acentric * (-0.164_423 + acentric * 0.016_666));
    let (square, line, rest) = (0.269_92, 1.542_26, kappa - 0.374_64);
    2.0 * rest / (line + (line * line - 4.0 * square * rest).sqrt())
}

/// Components and pairs of one mixture, all of them on one reference of heat.
#[derive(Clone, Debug)]
pub struct PrPackage {
    reference: EnthalpyReferenceId,
    components: Vec<PrComponentParams>,
    alpha: Vec<AlphaLaw>,
    kernel: Vec<PengRobinsonComponentV1>,
    pairs: BTreeMap<[usize; 2], PrPairParams>,
    digest: Digest32,
}

impl PrPackage {
    /// The components in the order of their slots.
    pub fn new(
        reference: EnthalpyReferenceId,
        components: Vec<PrComponentParams>,
        pairs: Vec<PrPairParams>,
    ) -> Result<Self, ThermoError> {
        let many = components.len();
        within(
            "components",
            many as f64,
            [1.0, MAX_PENG_ROBINSON_COMPONENTS_V1 as f64],
        )?;
        if components.windows(2).any(|two| two[0].slot >= two[1].slot) {
            return Err(ThermoError::Malformed("the slots are not in order"));
        }
        let (mut alpha, mut kernel) = (vec![], vec![]);
        for row in &components {
            row.sound()?;
            if row.datum != Datum::Formation(reference) {
                return Err(ThermoError::ForeignDatum {
                    slot: Some(row.slot),
                    datum: row.datum.clone(),
                    expected: reference,
                });
            }
            let (law, acentric_factor) = row.alpha()?;
            alpha.push(law);
            kernel.push(PengRobinsonComponentV1 {
                critical_temperature: Temperature::new(row.critical_k),
                critical_pressure: Pressure::new(row.critical_pa),
                acentric_factor,
                molar_mass: MolarMass::new(row.kg_mol),
            });
        }
        let place = |slot| components.binary_search_by_key(&slot, |row| row.slot).ok();
        let mut known = BTreeMap::new();
        for row in pairs {
            let [Some(first), Some(second)] = row.pair.map(place) else {
                return Err(ThermoError::Malformed("a pair names no component"));
            };
            row.sound()?;
            if first >= second || known.insert([first, second], row).is_some() {
                return Err(ThermoError::Malformed("a pair stands twice or backwards"));
            }
        }
        let digest = digest(reference, &components, &known);
        Ok(Self {
            reference,
            components,
            alpha,
            kernel,
            pairs: known,
            digest,
        })
    }

    pub fn reference(&self) -> EnthalpyReferenceId {
        self.reference
    }

    pub fn components(&self) -> &[PrComponentParams] {
        &self.components
    }

    pub fn alpha_laws(&self) -> &[AlphaLaw] {
        &self.alpha
    }

    /// Of every row, with its source.
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

impl Source {
    pub(crate) fn encode(&self, body: &mut DigestEncoder) {
        body.field(self.entry.as_bytes());
        let uncertainty = self.uncertainty.as_ref();
        body.field(uncertainty.map_or(&[][..], |digest| &digest.as_bytes()[..]));
    }
}

fn positive(numbers: &[f64]) -> bool {
    numbers.iter().all(|x| x.is_finite() && *x > 0.0)
}

impl Validity {
    fn sound(&self) -> bool {
        let rises = |[low, high]: [f64; 2]| positive(&[low, high]) && low <= high;
        rises(self.kelvin) && rises(self.pascal)
    }

    /// Where both hold.
    fn and(&self, other: &Self) -> Self {
        let both = |[a, b]: [f64; 2], [c, d]: [f64; 2]| [a.max(c), b.min(d)];
        Self {
            kelvin: both(self.kelvin, other.kelvin),
            pascal: both(self.pascal, other.pascal),
        }
    }
}

impl PrComponentParams {
    fn sound(&self) -> Result<(), ThermoError> {
        let numbers = [self.critical_k, self.critical_pa, self.kg_mol];
        if positive(&numbers)
            && self.acentric.is_finite()
            && self.shift_m3_mol.is_finite()
            && self.validity.sound()
        {
            Ok(())
        } else {
            Err(ThermoError::Malformed("a component's numbers"))
        }
    }

    fn alpha(&self) -> Result<(AlphaLaw, f64), ThermoError> {
        if self.acentric <= LIGHT {
            return Ok((AlphaLaw::Pr76, self.acentric));
        }
        if self.acentric <= HEAVIEST {
            return Ok((AlphaLaw::Pr78Remap, remapped(self.acentric)));
        }
        Err(ThermoError::PhaseOutsideModel {
            what: "acentric_factor",
            value: self.acentric,
            supported: [LIGHT, HEAVIEST],
        })
    }

    /// Where the row and its record of heat hold.
    fn holds(&self) -> Validity {
        let [low, high] = self.gas.range_k();
        let [a, b] = self.validity.kelvin;
        Validity {
            kelvin: [a.max(low), b.min(high)],
            ..self.validity
        }
    }
}

impl PrPairParams {
    fn sound(&self) -> Result<(), ThermoError> {
        let finite = match self.law {
            KijLaw::Constant(value) => value.is_finite(),
            KijLaw::LinearInT { at_k, value, per_k } => {
                positive(&[at_k]) && value.is_finite() && per_k.is_finite()
            }
        };
        if finite && self.validity.sound() {
            Ok(())
        } else {
            Err(ThermoError::Malformed("a pair's numbers"))
        }
    }

    fn at(&self, kelvin: f64) -> f64 {
        match self.law {
            KijLaw::Constant(value) => value,
            KijLaw::LinearInT { at_k, value, per_k } => value + per_k * (kelvin - at_k),
        }
    }
}

fn digest(
    reference: EnthalpyReferenceId,
    components: &[PrComponentParams],
    pairs: &BTreeMap<[usize; 2], PrPairParams>,
) -> Digest32 {
    let mut body = DigestEncoder::new("forl.thermo.package.provisional.v1");
    body.field(reference.0.as_bytes());
    let numbers = |body: &mut DigestEncoder, row: &[f64]| {
        for x in row {
            body.field(&x.to_bits().to_le_bytes());
        }
    };
    body.field(&(components.len() as u64).to_le_bytes());
    for row in components {
        body.field(&row.slot.0.to_le_bytes());
        body.field(&[row.family as u8]);
        let Validity { kelvin, pascal } = row.validity;
        let own = [
            row.critical_k,
            row.critical_pa,
            row.acentric,
            row.kg_mol,
            row.shift_m3_mol,
        ];
        numbers(&mut body, &own);
        numbers(&mut body, &row.gas.numbers().collect::<Vec<_>>());
        numbers(&mut body, &[kelvin[0], kelvin[1], pascal[0], pascal[1]]);
        row.source.encode(&mut body);
    }
    for row in pairs.values() {
        let Validity { kelvin, pascal } = row.validity;
        body.field(&row.pair[0].0.to_le_bytes());
        body.field(&row.pair[1].0.to_le_bytes());
        match row.law {
            KijLaw::Constant(value) => numbers(&mut body, &[value]),
            KijLaw::LinearInT { at_k, value, per_k } => {
                numbers(&mut body, &[at_k, value, per_k]);
            }
        }
        numbers(&mut body, &[kelvin[0], kelvin[1], pascal[0], pascal[1]]);
        row.source.encode(&mut body);
    }
    body.digest()
}
