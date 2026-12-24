//! Heat content of the vapour in a catalytic reformer, by class and carbon number.
//!
//! - Hydrogen, methane, ethane and propane are FrankenSim's ([`crate::gas`]). Below 1000 K its heat capacities are polynomials
//!   of the fourth degree, so six samples fix each enthalpy exactly, and [`NaphthaGas::new`] takes them once.
//! - Butane to octane, cyclohexane, benzene, toluene and ethylbenzene are NASA's records in the data file of CEA
//!   (`data/thermo.inp`, <https://github.com/nasa/cea>, Apache 2.0). FrankenSim evaluates this form too, but only from cards of
//!   its materials database, which `forl-matdb` alone may import and which does not exist yet.
//! - Heavier members add the step between the last two records. A naphthene is its aromatic plus the difference between
//!   cyclohexane and benzene. That puts the heat of making toluene from methylcyclohexane 2% above NIST's figures at 770 K.
//!
//! Every paraffin is the straight one. All are ideal gases, and enthalpies include the heats of formation.

use crate::gas::{GasData, GasError};
use crate::records::{GAS_CONSTANT, HeatRecord, Span, Terms as Record, blend, enthalpy_over_r};

/// The records and FrankenSim's lower polynomials meet in this range.
pub const TEMPERATURE_RANGE_K: [f64; 2] = [300.0, 1000.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lump {
    Hydrogen,
    Paraffin(u8),
    Naphthene(u8),
    Aromatic(u8),
}

/// What [`NaphthaGas`] knows, in the order it returns them.
pub const LUMPS: [Lump; 21] = {
    use Lump::{Aromatic as A, Hydrogen, Naphthene as N, Paraffin as P};
    [
        Hydrogen,
        P(1),
        P(2),
        P(3),
        P(4),
        P(5),
        P(6),
        P(7),
        P(8),
        P(9),
        P(10),
        N(6),
        N(7),
        N(8),
        N(9),
        N(10),
        A(6),
        A(7),
        A(8),
        A(9),
        A(10),
    ]
};

impl Lump {
    /// Atoms of carbon and of hydrogen in one molecule.
    pub const fn atoms(self) -> [u32; 2] {
        match self {
            Self::Hydrogen => [0, 2],
            Self::Paraffin(n) => [n as u32, 2 * n as u32 + 2],
            Self::Naphthene(n) => [n as u32, 2 * n as u32],
            Self::Aromatic(n) => [n as u32, 2 * n as u32 - 6],
        }
    }
}

// Records between 300 and 1000 K.
pub(crate) const BUTANE: Record = [
    -3.17587254e5,
    6.17633182e3,
    -3.89156212e1,
    1.584654284e-1,
    -1.860050159e-4,
    1.199676349e-7,
    -3.20167055e-11,
    -4.54036339e4,
];
const PENTANE: Record = [
    -2.768894625e5,
    5.83428347e3,
    -3.61754148e1,
    1.533339707e-1,
    -1.528395882e-4,
    8.191092e-8,
    -1.792327902e-11,
    -4.66537525e4,
];
const HEXANE: Record = [
    -5.8159267e5,
    1.079097724e4,
    -6.63394703e1,
    2.523715155e-1,
    -2.904344705e-4,
    1.802201514e-7,
    -4.61722368e-11,
    -7.27154457e4,
];
const HEPTANE: Record = [
    -6.12743289e5,
    1.184085437e4,
    -7.4871886e1,
    2.918466052e-1,
    -3.41679549e-4,
    2.159285269e-7,
    -5.65585273e-11,
    -8.01340894e4,
];
const OCTANE: Record = [
    -6.98664715e5,
    1.338501096e4,
    -8.41516592e1,
    3.27193666e-1,
    -3.77720959e-4,
    2.339836988e-7,
    -6.01089265e-11,
    -9.02622325e4,
];
const CYCLOHEXANE: Record = [
    -5.67998704e5,
    1.034238704e4,
    -6.80004125e1,
    2.387797658e-1,
    -2.511890049e-4,
    1.425293184e-7,
    -3.40783319e-11,
    -6.40463516e4,
];
const BENZENE: Record = [
    -1.677340902e5,
    4.40450004e3,
    -3.71737791e1,
    1.640509559e-1,
    -2.020812374e-4,
    1.307915264e-7,
    -3.4442841e-11,
    -1.035455401e4,
];
const TOLUENE: Record = [
    -2.87796222e5,
    6.13394152e3,
    -4.57470676e1,
    1.936895724e-1,
    -2.304305304e-4,
    1.459301178e-7,
    -3.7907961e-11,
    -2.308402499e4,
];
const ETHYLBENZENE: Record = [
    -4.69494e5,
    9.30716836e3,
    -6.52176947e1,
    2.612080237e-1,
    -3.18175348e-4,
    2.051355473e-7,
    -5.40181735e-11,
    -4.07387021e4,
];

/// Joules per mole.
fn enthalpy(record: &Record, kelvin: f64) -> f64 {
    GAS_CONSTANT * enthalpy_over_r(record, kelvin)
}

/// What a naphthene's record has over that of its aromatic.
pub(crate) fn ring() -> Record {
    blend([(1.0, &CYCLOHEXANE), (-1.0, &BENZENE)])
}

/// One lump as a gas, from the same records as [`NaphthaGas`].
pub fn vapor(gas: &GasData, lump: Lump) -> Result<HeatRecord, GasError> {
    let aromatic = |n: u8| match n {
        6 => BENZENE,
        _ => {
            let more = f64::from(n) - 7.0;
            blend([(1.0 - more, &TOLUENE), (more, &ETHYLBENZENE)])
        }
    };
    let terms = match lump {
        Lump::Hydrogen => return gas.record("H2"),
        Lump::Paraffin(n @ 1..=3) => return gas.record(LIGHT[usize::from(n)]),
        Lump::Paraffin(4) => BUTANE,
        Lump::Paraffin(5) => PENTANE,
        Lump::Paraffin(6) => HEXANE,
        Lump::Paraffin(n @ 7..=10) => {
            let more = f64::from(n) - 7.0;
            blend([(1.0 - more, &HEPTANE), (more, &OCTANE)])
        }
        Lump::Aromatic(n @ 6..=10) => aromatic(n),
        Lump::Naphthene(n @ 6..=10) => blend([(1.0, &aromatic(n)), (1.0, &ring())]),
        _ => return Err(GasError::UnknownSpecies(format!("{lump:?}"))),
    };
    let span = Span {
        range_k: TEMPERATURE_RANGE_K,
        terms,
    };
    HeatRecord::new(span, None).map_err(|_| GasError::Refused(format!("{lump:?} has no record")))
}

const NODES: [f64; 6] = [300.0, 440.0, 580.0, 720.0, 860.0, 1000.0];
const LIGHT: [&str; 4] = ["H2", "CH4", "C2H6", "C3H8"];

/// Heat content of every lump. It keeps FrankenSim's four gases as the polynomials through [`NODES`].
#[derive(Clone, Debug, PartialEq)]
pub struct NaphthaGas([[f64; 6]; 4]);

impl NaphthaGas {
    pub fn new(gas: &GasData) -> Result<Self, GasError> {
        let mut light = [[0.0; 6]; 4];
        for (species, terms) in LIGHT.iter().zip(&mut light) {
            for (term, node) in terms.iter_mut().zip(NODES) {
                *term = gas.enthalpy_j(node, &[(species, 1.0)])?;
            }
            // Newton's divided differences.
            for order in 1..NODES.len() {
                for i in (order..NODES.len()).rev() {
                    terms[i] = (terms[i] - terms[i - 1]) / (NODES[i] - NODES[i - order]);
                }
            }
        }
        Ok(Self(light))
    }

    /// Joules per mole of each of [`LUMPS`], heats of formation included.
    pub fn enthalpies(&self, kelvin: f64) -> Result<[f64; LUMPS.len()], GasError> {
        let [low, high] = TEMPERATURE_RANGE_K;
        if !(low..=high).contains(&kelvin) {
            return Err(GasError::OutsideDomain {
                variable: "temperature_k",
                value: kelvin,
                supported: TEMPERATURE_RANGE_K,
            });
        }
        let at = |record| enthalpy(record, kelvin);
        let light = |terms: &[f64; 6]| {
            terms
                .iter()
                .zip(NODES)
                .rev()
                .fold(0.0, |sum, (term, node)| sum * (kelvin - node) + term)
        };
        let [heptane, octane, benzene, toluene, ethylbenzene] =
            [&HEPTANE, &OCTANE, &BENZENE, &TOLUENE, &ETHYLBENZENE].map(at);
        let ring = at(&CYCLOHEXANE) - benzene;
        let aromatic = |n: u8| match n {
            6 => benzene,
            _ => toluene + f64::from(n - 7) * (ethylbenzene - toluene),
        };
        Ok(LUMPS.map(|lump| match lump {
            Lump::Hydrogen => light(&self.0[0]),
            Lump::Paraffin(n @ 1..=3) => light(&self.0[usize::from(n)]),
            Lump::Paraffin(4) => at(&BUTANE),
            Lump::Paraffin(5) => at(&PENTANE),
            Lump::Paraffin(6) => at(&HEXANE),
            Lump::Paraffin(n) => heptane + f64::from(n - 7) * (octane - heptane),
            Lump::Naphthene(n) => aromatic(n) + ring,
            Lump::Aromatic(n) => aromatic(n),
        }))
    }
}
