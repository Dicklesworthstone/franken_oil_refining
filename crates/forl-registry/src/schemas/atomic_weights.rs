//! `registries/atomic_weights.toml` (BD-056; plan §13.3, §14.5, OPEN-SP-11): the weights that turn counted atoms into mass.
//!
//! Load-time rules, each named by its lint id:
//! - `atomic_weights/unpinned`: an element that a stream counts has no row, so its mass would be anybody's guess;
//! - `atomic_weights/element`: a row for another element, a second row, or a symbol that is not this number's;
//! - `atomic_weights/lc-1`: hydrogen or sulfur does not weigh what LC-1 pins, or another row claims to come from there;
//! - `atomic_weights/exact`: a weight that is no whole number of pg/µmol.

use crate::read::{Obj, R, document, invariant};
use crate::{ErrorKind, Milestone, RegistrySchema};

pub struct AtomicWeightTable;

const NAME: &str = "atomic_weights";

/// The elements of a stream's rows, its salts and its traces, and what LC-1 pins of them in pg/µmol.
const ELEMENTS: [(u8, &str, Option<i64>); 11] = [
    (1, "H", Some(1_007_940)),
    (6, "C", None),
    (7, "N", None),
    (8, "O", None),
    (11, "Na", None),
    (12, "Mg", None),
    (16, "S", Some(32_060_000)),
    (17, "Cl", None),
    (20, "Ca", None),
    (23, "V", None),
    (28, "Ni", None),
];

/// The number of an element that a stream can count.
pub(super) fn atomic_number(symbol: &str) -> Option<u8> {
    let known = ELEMENTS.iter().find(|(_, name, _)| *name == symbol);
    known.map(|(z, _, _)| *z)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtomicWeightRow {
    pub z: u8,
    pub symbol: &'static str,
    /// Picograms per micromole, which is the same number as femtograms per nanomole.
    pub pg_per_umol: i64,
    /// From LC-1 and not from the edition.
    pub pinned_by_lc1: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtomicWeightRows {
    /// Where every weight comes from that LC-1 does not pin.
    pub edition: String,
    pub doi: String,
    pub page: String,
    pub read_on: String,
    /// In the order of the atomic numbers.
    pub elements: Vec<AtomicWeightRow>,
}

impl AtomicWeightRows {
    /// Atomic numbers and weights, as `forl_stream::AtomicWeights::new` takes them.
    pub fn pg_per_umol(&self) -> Vec<(u8, i64)> {
        self.elements.iter().map(|e| (e.z, e.pg_per_umol)).collect()
    }
}

/// `"12.011"` is 12,011,000 pg/µmol. Nothing is rounded: a seventh decimal is no whole number of them.
fn exact(text: &str) -> Option<i64> {
    let (whole, part) = text.split_once('.')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(part) || whole.len() > 3 || part.len() > 6 {
        return None;
    }
    let value: i64 = format!("{whole}{part:0<6}").parse().ok()?;
    (value > 0).then_some(value)
}

fn element(mut o: Obj<'_>) -> R<AtomicWeightRow> {
    let symbol = o.text("symbol")?;
    o.set_row(&symbol);
    let z = o.int("z")?;
    let known = ELEMENTS
        .iter()
        .find(|&&(of, name, _)| i64::from(of) == z && name == symbol);
    let Some(&(z, symbol, pin)) = known else {
        return Err(o.invariant(
            "atomic_weights/element",
            "z",
            format!("{z} is not {symbol}, or no stream counts it"),
        ));
    };
    let weight = o.str("weight")?;
    let Some(pg_per_umol) = exact(&weight) else {
        return Err(o.invariant(
            "atomic_weights/exact",
            "weight",
            "grams per mole with one to six decimals",
        ));
    };
    let pinned_by_lc1 = o.pick("from", &[("edition", false), ("LC-1", true)])?;
    if pinned_by_lc1 != pin.is_some() || pin.is_some_and(|pin| pin != pg_per_umol) {
        return Err(o.invariant(
            "atomic_weights/lc-1",
            "weight",
            "LC-1 pins hydrogen at 1.00794 and sulfur at 32.06, and nothing else",
        ));
    }
    o.finish()?;
    Ok(AtomicWeightRow {
        z,
        symbol,
        pg_per_umol,
        pinned_by_lc1,
    })
}

impl RegistrySchema for AtomicWeightTable {
    const NAME: &'static str = NAME;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M0;
    const OWNER: &'static str = "BD-056";
    type Rows = AtomicWeightRows;

    fn parse(bytes: &[u8]) -> R<AtomicWeightRows> {
        let t = document(NAME, bytes)?;
        let mut root = Obj::root(NAME, &t);
        root.version("schema_version", 1)?;
        let edition = root.text("edition")?;
        let doi = root.text("doi")?;
        let page = root.text("page")?;
        let read_on = root.text("read_on")?;
        if !doi.starts_with("10.") {
            return root.fail(ErrorKind::BadValue, "doi", format!("{doi:?} is no DOI"));
        }
        let mut elements: Vec<AtomicWeightRow> = Vec::new();
        for o in root.tables("element")? {
            let row = element(o)?;
            if elements.iter().any(|e| e.z == row.z) {
                let said = "it is twice there";
                return Err(invariant(
                    NAME,
                    "atomic_weights/element",
                    row.symbol,
                    "z",
                    said,
                ));
            }
            elements.push(row);
        }
        root.finish()?;
        for (z, symbol, _) in ELEMENTS {
            if !elements.iter().any(|e| e.z == z) {
                return Err(invariant(
                    NAME,
                    "atomic_weights/unpinned",
                    symbol,
                    "-",
                    format!("element {z} has no weight"),
                ));
            }
        }
        elements.sort_by_key(|e| e.z);
        Ok(AtomicWeightRows {
            edition,
            doi,
            page,
            read_on,
            elements,
        })
    }

    fn count(rows: &AtomicWeightRows) -> usize {
        rows.elements.len()
    }
}
