//! The Unicode tables of `nfc_tables.txt`, which `scripts/registry/gen_nfc_tables.py` writes from Python's `unicodedata`.

use std::cmp::Ordering;
use std::sync::OnceLock;

/// Sorted inclusive ranges of code points. Only the combining classes give each a class other than 0.
pub(crate) struct Ranges(Vec<(u32, u32, u8)>);

impl Ranges {
    /// The first code point of the range that holds `c`, and the range's class.
    pub(crate) fn find(&self, c: char) -> Option<(u32, u8)> {
        let point = c as u32;
        let at = self.0.binary_search_by(|&(first, last, _)| match point {
            _ if last < point => Ordering::Less,
            _ if first > point => Ordering::Greater,
            _ => Ordering::Equal,
        });
        at.ok().map(|at| (self.0[at].0, self.0[at].2))
    }

    pub(crate) fn hold(&self, c: char) -> bool {
        self.find(c).is_some()
    }
}

pub(crate) struct Tables {
    pub(crate) unicode: &'static str,
    /// Canonical combining classes, for every class other than 0.
    pub(crate) class: Ranges,
    /// NFC_Quick_Check = No.
    pub(crate) never: Ranges,
    /// NFC_Quick_Check = Maybe.
    pub(crate) maybe: Ranges,
    /// General category Nd: what Python's `\d` matches in a `str` pattern.
    pub(crate) digit: Ranges,
    /// The code points for which Python's `str.isspace()` is true.
    pub(crate) space: Ranges,
}

pub(crate) fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let rows = |name: &'static str| {
            let lines = include_str!("nfc_tables.txt").lines();
            lines.filter_map(move |line| line.strip_prefix(name)?.strip_prefix(' '))
        };
        let ranges = |name: &'static str| {
            let point = |hex: &str| u32::from_str_radix(hex, 16).ok();
            let range = |row: &str| {
                let mut words = row.split(' ');
                let (first, last) = (point(words.next()?)?, point(words.next()?)?);
                Some((first, last, words.next().map_or(Ok(0), str::parse).ok()?))
            };
            Ranges(
                rows(name)
                    .map(|row| range(row).expect("generated"))
                    .collect(),
            )
        };
        Tables {
            unicode: rows("UNICODE").next().expect("generated"),
            class: ranges("CCC"),
            never: ranges("NFC_QC_NO"),
            maybe: ranges("NFC_QC_MAYBE"),
            digit: ranges("PY_DECIMAL"),
            space: ranges("PY_SPACE"),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_is_in_order_and_none_is_lost() {
        let t = tables();
        for (ranges, count) in [
            (&t.class, 403),
            (&t.never, 73),
            (&t.maybe, 49),
            (&t.digit, 72),
            (&t.space, 10),
        ] {
            assert_eq!(ranges.0.len(), count);
            assert!(ranges.0.iter().all(|&(first, last, _)| first <= last));
            assert!(ranges.0.windows(2).all(|two| two[0].1 < two[1].0));
        }
    }
}
