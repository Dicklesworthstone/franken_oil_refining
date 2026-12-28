//! Gases of a sulfur plant: which molecules they become when they have time, and what sulfur does over its own liquid.
//!
//! Hydrogen sulfide burns to sulfur dioxide, and both make sulfur, whose vapor is a mixture of seven molecules from S2 to S8. How far this goes follows from the
//! free energies of the molecules alone. They come from NASA's records (`sulfur_records.tsv`, written by `scripts/plant/sulfur_records.py`), so no conversion is
//! put in, and none is fitted.
//!
//! [`equilibrium`] is the iteration of Gordon and McBride, NASA RP-1311 (1994), which NASA's own program uses: the unknowns are one potential for each element
//! and the logarithm of all moles. `tests/sulfur.rs` does not trust it: it checks that no reaction could still gain, and that no atom is lost.
//!
//! An ideal gas. Not in here: how long a reaction takes, heat that a furnace loses, hydrogen sulfide in the liquid, soot, and salts of ammonia.
//!
//! The crate's other gases come from FrankenSim's bank, which holds no sulfur. The records here count heat from the same elements at 298.15 K.

use crate::gas::{GasError, within};
use crate::moist_air::root;
use crate::records::{GAS_CONSTANT, HeatRecord, Span, enthalpy_over_r, entropy_over_r};
use forl_qty::det;
use std::sync::LazyLock;

/// The order of [`Moles`].
pub const GASES: [&str; 24] = [
    "H2S", "SO2", "H2O", "H2", "CO", "CO2", "COS", "CS2", "N2", "O2", "NH3", "CH4", "SO", "SH",
    "S", "H", "OH", "S2", "S3", "S4", "S5", "S6", "S7", "S8",
];
pub const H2S: usize = 0;
pub const SO2: usize = 1;
pub const H2O: usize = 2;
pub const H2: usize = 3;
pub const CO: usize = 4;
pub const CO2: usize = 5;
pub const COS: usize = 6;
pub const CS2: usize = 7;
pub const N2: usize = 8;
pub const O2: usize = 9;
pub const NH3: usize = 10;
pub const CH4: usize = 11;
/// S2. The other molecules of sulfur follow it up to S8.
pub const S2: usize = 17;
/// Hydrogen, sulfur, oxygen, carbon and nitrogen.
pub const ELEMENTS: usize = 5;
/// The place of sulfur among them.
pub const SULFUR: usize = 1;
/// Of each gas, in any unit.
pub type Moles = [f64; GASES.len()];

/// The pressure of the records, Pa.
const RECORD_PA: f64 = 1e5;
/// The records of the gases begin and end here, K.
pub const RANGE_K: [f64; 2] = [300.0, 6000.0];
/// The liquid from its melting point to where it boils, K.
pub const LIQUID_K: [f64; 2] = [388.36, 717.0];

/// numbers: solver
const TURNS: usize = 400;
const STILL: f64 = 1e-13;

struct Substance {
    atoms: [f64; ELEMENTS],
    /// Low and high end, the terms, and the constant of the entropy.
    spans: Vec<(Span, f64)>,
}

impl Substance {
    fn at(&self, kelvin: f64) -> &(Span, f64) {
        let place = self.spans.iter().find(|one| kelvin <= one.0.range_k[1]);
        place.unwrap_or(&self.spans[self.spans.len() - 1])
    }

    /// Joules per mole. The caller has checked the range.
    fn enthalpy(&self, kelvin: f64) -> f64 {
        GAS_CONSTANT * enthalpy_over_r(&self.at(kelvin).0.terms, kelvin)
    }

    /// The free energy of a mole at the records' pressure, over `R T`.
    fn gibbs(&self, kelvin: f64) -> f64 {
        let (span, constant) = self.at(kelvin);
        enthalpy_over_r(&span.terms, kelvin) / kelvin
            - entropy_over_r(&span.terms, kelvin)
            - constant
    }
}

/// The gases in their order, and then the liquid.
static SUBSTANCES: LazyLock<Vec<Substance>> = LazyLock::new(|| {
    let mut all: Vec<Substance> = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    for line in include_str!("sulfur_records.tsv").lines().skip(1) {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap_or_default();
        let numbers: Vec<f64> = fields.map(|text| text.parse().unwrap()).collect();
        let span = Span {
            range_k: [numbers[5], numbers[6]],
            terms: std::array::from_fn(|i| numbers[7 + i]),
        };
        if names.last() != Some(&name) {
            names.push(name);
            all.push(Substance {
                atoms: std::array::from_fn(|i| numbers[i]),
                spans: Vec::new(),
            });
        }
        let last = all.len() - 1;
        all[last].spans.push((span, numbers[15]));
    }
    assert!(names[..GASES.len()] == GASES && names.len() == GASES.len() + 1);
    all
});

/// The record of a gas, for a network that prices streams.
pub fn record(gas: usize) -> HeatRecord {
    let spans = &SUBSTANCES[gas].spans;
    HeatRecord::new(spans[0].0, spans.get(1).map(|one| one.0)).expect("NASA's two ranges meet")
}

/// The liquid between its melting point and 432.25 K, for `atoms` in one mole.
pub fn liquid_record(atoms: f64) -> HeatRecord {
    let spans = &SUBSTANCES[GASES.len()].spans;
    let whole = |i: usize| Span {
        range_k: spans[i].0.range_k,
        terms: spans[i].0.terms.map(|term| atoms * term),
    };
    HeatRecord::new(whole(0), Some(whole(1))).expect("NASA's two ranges meet")
}

/// Hydrogen, sulfur, oxygen, carbon and nitrogen in a gas.
pub fn atoms(moles: &Moles) -> [f64; ELEMENTS] {
    let mut found = [0.0; ELEMENTS];
    for (n, substance) in moles.iter().zip(SUBSTANCES.iter()) {
        for (sum, count) in found.iter_mut().zip(substance.atoms) {
            *sum += n * count;
        }
    }
    found
}

/// Atoms of sulfur in its own molecules.
pub fn free_sulfur(moles: &Moles) -> f64 {
    (S2..GASES.len())
        .map(|i| (i - S2 + 2) as f64 * moles[i])
        .sum()
}

/// The heat of a gas with its heat of formation, J for moles.
pub fn heat(moles: &Moles, kelvin: f64) -> Result<f64, GasError> {
    let kelvin = within("temperature_k", kelvin, RANGE_K)?;
    let each = moles.iter().zip(SUBSTANCES.iter());
    Ok(each.map(|(n, of)| n * of.enthalpy(kelvin)).sum())
}

/// The heat of a mole of atoms in the liquid, J.
pub fn liquid_heat(kelvin: f64) -> Result<f64, GasError> {
    let kelvin = within("temperature_k", kelvin, LIQUID_K)?;
    Ok(SUBSTANCES[GASES.len()].enthalpy(kelvin))
}

/// `μ / R T` of a gas with this share of the moles.
pub fn potential(gas: usize, share: f64, kelvin: f64, pascal: f64) -> f64 {
    SUBSTANCES[gas].gibbs(kelvin) + det::ln(share * pascal / RECORD_PA)
}

/// Solves `matrix x = right` in place. `None` if a pivot is gone.
fn solve<const N: usize>(mut m: [[f64; N]; N], mut b: [f64; N], size: usize) -> Option<[f64; N]> {
    for k in 0..size {
        let best = (k..size).max_by(|&i, &j| m[i][k].abs().total_cmp(&m[j][k].abs()))?;
        if m[best][k] == 0.0 {
            return None;
        }
        m.swap(k, best);
        b.swap(k, best);
        for i in k + 1..size {
            let part = m[i][k] / m[k][k];
            for j in k..size {
                m[i][j] -= part * m[k][j];
            }
            b[i] -= part * b[k];
        }
    }
    for k in (0..size).rev() {
        let known: f64 = (k + 1..size).map(|j| m[k][j] * b[j]).sum();
        b[k] = (b[k] - known) / m[k][k];
    }
    Some(b)
}

/// What a gas becomes when the molecules of `among` may turn into each other. All others pass and only thin them.
pub fn equilibrium(
    among: &[usize],
    moles: &Moles,
    kelvin: f64,
    pascal: f64,
) -> Result<Moles, GasError> {
    let kelvin = within("temperature_k", kelvin, RANGE_K)?;
    let pascal = within("pressure_pa", pascal, [1.0, 1e7])?;
    let mut passing = *moles;
    let mut reacting = [0.0; GASES.len()];
    for &i in among {
        reacting[i] = std::mem::replace(&mut passing[i], 0.0);
    }
    let bystanders: f64 = passing.iter().sum();
    let wanted = atoms(&reacting);
    // An element that is not there has no potential, and a molecule that needs it is not made.
    let kept: Vec<usize> = (0..ELEMENTS).filter(|&e| wanted[e] > 0.0).collect();
    let possible =
        |i: &usize| (0..ELEMENTS).all(|e| wanted[e] > 0.0 || SUBSTANCES[*i].atoms[e] == 0.0);
    let gases: Vec<usize> = among.iter().copied().filter(possible).collect();
    if kept.is_empty() || gases.is_empty() {
        return Ok(*moles);
    }
    let free: Vec<f64> = gases
        .iter()
        .map(|&i| SUBSTANCES[i].gibbs(kelvin) + det::ln(pascal / RECORD_PA))
        .collect();
    let start = kept.iter().map(|&e| wanted[e]).sum::<f64>() / 10.0 / gases.len() as f64;
    let mut n = vec![start; gases.len()];
    let mut total = n.iter().sum::<f64>() + bystanders;
    let size = kept.len() + 1;
    for _ in 0..TURNS {
        let now: Vec<f64> = n
            .iter()
            .zip(&free)
            .map(|(n, g)| g + det::ln(n / total))
            .collect();
        let mut matrix = [[0.0; ELEMENTS + 1]; ELEMENTS + 1];
        let mut right = [0.0; ELEMENTS + 1];
        // One row for each element, and the last for all moles together.
        let count = |row: usize, i: usize| {
            kept.get(row)
                .map_or(1.0, |&e| SUBSTANCES[gases[i]].atoms[e])
        };
        for row in 0..size {
            for i in 0..gases.len() {
                let part = count(row, i) * n[i];
                for (column, cell) in matrix[row].iter_mut().enumerate().take(size) {
                    *cell += part * count(column, i);
                }
                right[row] += part * (now[i] - 1.0);
            }
            right[row] += kept.get(row).map_or(total - bystanders, |&e| wanted[e]);
        }
        matrix[size - 1][size - 1] -= total;
        let found = solve(matrix, right, size)
            .ok_or_else(|| GasError::Refused("a gas without an equilibrium".to_owned()))?;
        let grows = found[size - 1];
        let steps: Vec<f64> = (0..gases.len())
            .map(|i| (0..size).map(|row| count(row, i) * found[row]).sum::<f64>() - now[i])
            .collect();
        // Gordon and McBride's bounds: no large share may change by more than e², and no trace may jump past a ten-thousandth.
        let mut most = 5.0 * grows.abs();
        let mut part = 1.0_f64;
        for (n, step) in n.iter().zip(&steps) {
            let share = n / total;
            if share > 1e-8 {
                most = most.max(step.abs());
            } else if *step > 0.0 {
                part = part.min(((-det::ln(share) - 9.210_340_4) / (step - grows)).abs());
            }
        }
        part = part.min(2.0 / most.max(1e-30));
        for (n, step) in n.iter_mut().zip(&steps) {
            *n *= det::exp((part * step).clamp(-50.0, 50.0));
        }
        total *= det::exp(part * grows);
        let moved = n.iter().zip(&steps).map(|(n, step)| (n * step).abs());
        if part == 1.0 && grows.abs() < STILL && moved.fold(0.0, f64::max) < STILL * total {
            for (i, n) in gases.into_iter().zip(n) {
                passing[i] = n;
            }
            return Ok(passing);
        }
    }
    Err(GasError::NoConvergence { iterations: TURNS })
}

/// The temperature between `inside` at which the gas, in equilibrium among `among`, holds `joule`, and the gas there.
pub fn adiabatic(
    among: &[usize],
    moles: &Moles,
    joule: f64,
    pascal: f64,
    inside: [f64; 2],
) -> Result<(f64, Moles), GasError> {
    let kelvin = root(inside, |kelvin| {
        let found = equilibrium(among, moles, kelvin, pascal)?;
        Ok(heat(&found, kelvin)? - joule)
    })?;
    Ok((kelvin, equilibrium(among, moles, kelvin, pascal)?))
}

/// The pressure of each molecule of sulfur, from S2 to S8, over the liquid, Pa.
pub fn over_liquid(kelvin: f64) -> Result<[f64; 7], GasError> {
    let kelvin = within("temperature_k", kelvin, LIQUID_K)?;
    let liquid = SUBSTANCES[GASES.len()].gibbs(kelvin);
    Ok(std::array::from_fn(|i| {
        let count = (i + 2) as f64;
        RECORD_PA * det::exp(count * liquid - SUBSTANCES[S2 + i].gibbs(kelvin))
    }))
}

/// The gas at another temperature where nothing reacts but sulfur's own molecules, and the atoms of sulfur that turn liquid.
pub fn condensed(moles: &Moles, kelvin: f64, pascal: f64) -> Result<(Moles, f64), GasError> {
    let full = over_liquid(kelvin)?;
    let others: f64 = moles[..S2].iter().sum();
    let sulfur = free_sulfur(moles);
    // `level`: the activity of the liquid, one where it is there.
    let held = |level: f64| {
        let mut power = level;
        let each = full.map(|pressure| {
            power *= level;
            pressure * power
        });
        let all: f64 = each.iter().sum();
        let mut gas = *moles;
        let mut atoms = 0.0;
        for (i, pressure) in each.into_iter().enumerate() {
            gas[S2 + i] = others * pressure / (pascal - all);
            atoms += (i + 2) as f64 * gas[S2 + i];
        }
        (if all < pascal { atoms } else { f64::INFINITY }, gas)
    };
    let (most, gas) = held(1.0);
    if most <= sulfur {
        return Ok((gas, sulfur - most));
    }
    let [mut low, mut high] = [0.0, 1.0];
    for _ in 0..TURNS {
        let level = f64::midpoint(low, high);
        if level <= low || level >= high {
            break;
        }
        if held(level).0 < sulfur {
            low = level;
        } else {
            high = level;
        }
    }
    Ok((held(low).1, 0.0))
}
