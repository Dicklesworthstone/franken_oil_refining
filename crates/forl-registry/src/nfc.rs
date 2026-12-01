//! UAX #15's NFC quick check, over the tables in `nfc_tables.rs` (generated from Python's `unicodedata`, the source of
//! BD-001's checker's verdicts).

use crate::nfc_tables::{CCC, NFC_QC_MAYBE, NFC_QC_NO};

/// The quick check's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickCheck {
    /// The text is in NFC.
    Yes,
    /// The text is not in NFC.
    No,
    /// Deciding needs the composition data this crate does not carry: a character that can compose with the one
    /// before it is present. The owner-ruling lint treats `Maybe` as not canonical (fail closed).
    Maybe,
}

fn ccc(c: char) -> u8 {
    let cp = c as u32;
    match CCC.binary_search_by(|&(a, b, _)| {
        if b < cp {
            std::cmp::Ordering::Less
        } else if a > cp {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    }) {
        Ok(i) => CCC[i].2,
        Err(_) => 0,
    }
}

fn in_ranges(c: char, ranges: &[(u32, u32)]) -> bool {
    let cp = c as u32;
    ranges
        .binary_search_by(|&(a, b)| {
            if b < cp {
                std::cmp::Ordering::Less
            } else if a > cp {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// The NFC quick check of `s` (UAX #15 §9).
pub fn quick_check(s: &str) -> QuickCheck {
    let mut last = 0u8;
    let mut result = QuickCheck::Yes;
    for c in s.chars() {
        if (c as u32) < 0x300 {
            last = 0;
            continue;
        }
        let k = ccc(c);
        if k != 0 && last > k {
            return QuickCheck::No;
        }
        if in_ranges(c, NFC_QC_NO) {
            return QuickCheck::No;
        }
        if in_ranges(c, NFC_QC_MAYBE) {
            result = QuickCheck::Maybe;
        }
        last = k;
    }
    result
}

/// The Unicode version of the tables.
pub fn unicode_version() -> &'static str {
    crate::nfc_tables::UNICODE_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_check_cases() {
        assert_eq!(quick_check("plain ASCII § – ≈ Δ γ ⁵ ′ −"), QuickCheck::Yes);
        assert_eq!(quick_check("caf\u{e9}"), QuickCheck::Yes);
        // e + combining acute composes to é: not NFC, and the quick check says Maybe (fail closed in the lint).
        assert_eq!(quick_check("cafe\u{301}"), QuickCheck::Maybe);
        // U+212B ANGSTROM SIGN normalises to U+00C5.
        assert_eq!(quick_check("\u{212b}"), QuickCheck::No);
        // Combining marks out of canonical order: dot below (220) after acute (230).
        assert_eq!(quick_check("a\u{301}\u{323}"), QuickCheck::No);
    }
}
