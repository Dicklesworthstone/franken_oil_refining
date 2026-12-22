//! Published figures of real plants, exactly as their sources print them (`tests/fixtures/plant`).
// Each test binary uses its own part of this module.
#![allow(dead_code)]

const SOURCES: &str = include_str!("../../../../tests/fixtures/plant/sources.tsv");
const FIGURES: &str = include_str!("../../../../tests/fixtures/plant/figures.tsv");

#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub case: &'static str,
    pub quantity: &'static str,
    pub printed: &'static str,
    pub unit: &'static str,
    pub kind: &'static str,
    pub source: &'static str,
    pub page: &'static str,
}

impl Figure {
    /// The number at the start of the printed text: 35 of "35-50", 20 of "20 psig", 57359 of "57,359", 0.000629 of "6.29e-4".
    pub fn value(&self) -> f64 {
        let text = self.printed.replace(',', "");
        (1..=text.len())
            .rev()
            .find_map(|end| text.get(..end)?.parse().ok())
            .unwrap_or_else(|| panic!("{} {}: {:?}", self.case, self.quantity, self.printed))
    }
}

fn rows<const N: usize>(text: &'static str) -> impl Iterator<Item = [&'static str; N]> {
    text.lines().skip(1).map(|line| {
        let cells: Vec<_> = line.split('\t').collect();
        cells
            .try_into()
            .unwrap_or_else(|_| panic!("a row needs {N} cells: {line}"))
    })
}

pub fn figures() -> Vec<Figure> {
    rows(FIGURES)
        .map(
            |[case, quantity, printed, unit, kind, source, page]| Figure {
                case,
                quantity,
                printed,
                unit,
                kind,
                source,
                page,
            },
        )
        .collect()
}

/// `(id, title, identifier, address, licence, bytes, sha256)`
pub fn sources() -> Vec<[&'static str; 7]> {
    rows(SOURCES).collect()
}

pub fn plant(case: &str, quantity: &str) -> f64 {
    let all = figures();
    let mut found = all
        .iter()
        .filter(|f| f.case == case && f.quantity == quantity);
    let figure = found
        .next()
        .unwrap_or_else(|| panic!("no figure {case} {quantity}"));
    assert!(found.next().is_none(), "two figures {case} {quantity}");
    figure.value()
}
