//! Published figures of real plants, exactly as their sources print them (`tests/fixtures/plant`).
// Each test binary uses its own part of this module.
#![allow(dead_code)]

const SOURCES: &str = include_str!("../../../../../tests/fixtures/plant/sources.tsv");
const FIGURES: &str = include_str!("../../../../../tests/fixtures/plant/figures.tsv");
const SOLUBILITY: &str = include_str!("../../../../../tests/fixtures/plant/amine_solubility.tsv");
const STRIPPERS: &str =
    include_str!("../../../../../tests/fixtures/plant/sour_water_strippers.tsv");
const SOUR_WATER: &str =
    include_str!("../../../../../tests/fixtures/plant/sour_water_equilibrium.tsv");
const SOUR_WATER_COLUMNS: &str =
    include_str!("../../../../../tests/fixtures/plant/sour_water_reference.tsv");
const TANKS: &str = include_str!("../../../../../tests/fixtures/plant/tank_losses.tsv");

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
    /// The number at the start of the printed text: 35 of "35-50", 20 of "20 psig", 57359 of "57,359", 0.000629 of "6.29e-4",
    /// -0.7 of "−0.7" with a true minus sign, and 8648 of "8 648".
    /// A comma is a decimal one, as in "0,141" and "47,5", unless exactly three digits follow it and a number other than zero stands
    /// before it, as in "57,359", "4,160.5" and "1,729,750". Two dots or more part thousands, as in "1.450.530.594",
    /// and so does a dot before a decimal comma, as in "4.498,3". Of two dots the last is a decimal one unless exactly three digits follow
    /// it, as in "1.012.3". Of "<0.001" it is the limit, 0.001.
    pub fn value(&self) -> f64 {
        if let Some((whole, rest)) = self.printed.split_once(',') {
            let thousands = whole.split_once('.').map(|(_, last)| last);
            let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
            if thousands.is_some_and(|last| last.len() == 3 && digits(last)) && digits(rest) {
                let number = format!("{}.{rest}", whole.replace('.', ""));
                return number.parse().expect("a number with a decimal comma");
            }
        }
        let digits = |c: char| c == '.' || c.is_ascii_digit();
        let number = self.printed.split(|c| !digits(c)).next().unwrap_or("");
        if let Some((whole, last)) = number.rsplit_once('.')
            && whole.contains('.')
        {
            let dot = if last.len() == 3 { "" } else { "." };
            let number = format!("{}{dot}{last}", whole.replace('.', ""));
            return number.parse().expect("a number with dots");
        }
        let text = match self.printed.split_once(',') {
            Some((whole, rest))
                if whole == "0"
                    || rest
                        .split(',')
                        .any(|part| part.split('.').next().map_or(0, str::len) != 3) =>
            {
                self.printed.replace(',', ".")
            }
            _ => self.printed.replace(',', ""),
        };
        let mut text = text.trim_start_matches('<').replace('−', "-");
        // A space before exactly three digits parts thousands.
        while let Some((whole, rest)) = text.split_once(' ') {
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            if digits != 3 || !whole.ends_with(|c: char| c.is_ascii_digit()) {
                break;
            }
            text = format!("{whole}{rest}");
        }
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

/// `role amine temperature_k strength strength_unit h2s co2 loading_unit h2s_pressure co2_pressure pressure_unit source page`
pub fn solubility() -> Vec<[&'static str; 13]> {
    rows(SOLUBILITY).collect()
}

/// A row of a table whose first line names its columns.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    head: &'static str,
    cells: &'static str,
}

impl Row {
    pub fn text(&self, column: &str) -> &'static str {
        let at = self.head.split('\t').position(|name| name == column);
        at.and_then(|at| self.cells.split('\t').nth(at))
            .unwrap_or_else(|| panic!("no column {column}: {}", self.cells))
    }

    /// Nothing where the print has no number: "-" is an empty cell, "?" one that the scan does not show clearly, and some cells
    /// hold a word such as "trace".
    pub fn number(&self, column: &str) -> Option<f64> {
        self.text(column).parse().ok()
    }
}

fn named_rows(text: &'static str) -> Vec<Row> {
    let (head, body) = text.split_once('\n').expect("a head");
    body.lines().map(|cells| Row { head, cells }).collect()
}

/// The American Petroleum Institute's survey of 1972, as EPA printed it in 1977.
pub fn strippers() -> Vec<Row> {
    named_rows(STRIPPERS)
}

/// Four strippers by `scripts/plant/sour_water_reference.py`, stage by stage from the bottom.
pub fn sour_water_columns() -> Vec<Row> {
    named_rows(SOUR_WATER_COLUMNS)
}

/// Pressures over sour water, in mm Hg: what the 1980 report's program printed and what was measured.
pub fn sour_water() -> Vec<Row> {
    named_rows(SOUR_WATER)
}

/// Losses measured at tanks, with the prediction that EPA printed beside each.
pub fn tanks() -> Vec<Row> {
    named_rows(TANKS)
}

pub fn plant(case: &str, quantity: &str) -> f64 {
    // The table is read once: a refinery asks it for hundreds of figures.
    static ALL: std::sync::OnceLock<Vec<Figure>> = std::sync::OnceLock::new();
    let mut found = ALL
        .get_or_init(figures)
        .iter()
        .filter(|f| f.case == case && f.quantity == quantity);
    let figure = found
        .next()
        .unwrap_or_else(|| panic!("no figure {case} {quantity}"));
    assert!(found.next().is_none(), "two figures {case} {quantity}");
    figure.value()
}

/// The parameters that make the sum of the squared misses least, none below its floor. Damped Gauss and Newton steps, with
/// slopes taken over `nudge`.
pub fn least_squares(
    start: &[f64],
    nudge: &[f64],
    floor: &[f64],
    misses: impl Fn(&[f64]) -> Vec<f64>,
) -> Vec<f64> {
    let n = start.len();
    let cost = |misses: &[f64]| misses.iter().map(|m| m * m).sum::<f64>();
    let mut at = start.to_vec();
    let mut base = misses(&at);
    let mut damping = 1e-3;
    for _ in 0..200 {
        let slopes: Vec<Vec<f64>> = (0..n)
            .map(|p| {
                let mut moved = at.clone();
                moved[p] += nudge[p];
                let there = misses(&moved);
                there
                    .iter()
                    .zip(&base)
                    .map(|(a, b)| (a - b) / nudge[p])
                    .collect()
            })
            .collect();
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let mut system: Vec<Vec<f64>> = slopes
            .iter()
            .map(|a| {
                let row = slopes.iter().map(|b| dot(a, b));
                row.chain([-dot(a, &base)]).collect()
            })
            .collect();
        for (i, row) in system.iter_mut().enumerate() {
            row[i] *= 1.0 + damping;
        }
        // Gauss elimination. The damped matrix is positive definite, so no pivoting is needed.
        for i in 0..n {
            for k in i + 1..n {
                let share = system[k][i] / system[i][i];
                for j in i..=n {
                    system[k][j] -= share * system[i][j];
                }
            }
        }
        let mut step = vec![0.0; n];
        for i in (0..n).rev() {
            let known: f64 = (i + 1..n).map(|j| system[i][j] * step[j]).sum();
            step[i] = (system[i][n] - known) / system[i][i];
        }
        let next: Vec<f64> = (0..n).map(|p| (at[p] + step[p]).max(floor[p])).collect();
        let there = misses(&next);
        let gain = cost(&base) - cost(&there);
        if gain > 0.0 {
            (at, base, damping) = (next, there, damping * 0.3);
            if gain < 1e-14 {
                break;
            }
        } else {
            damping *= 4.0;
            if damping > 1e12 {
                break;
            }
        }
    }
    at
}
