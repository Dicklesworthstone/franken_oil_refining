//! UAX #15's NFC quick check, over the tables in `nfc_tables.txt` (generated from Python's `unicodedata`, the source of
//! BD-001's checker's verdicts).

use crate::nfc_tables::tables;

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

/// The NFC quick check of `s` (UAX #15 §9).
pub fn quick_check(s: &str) -> QuickCheck {
    let tables = tables();
    let mut last = 0u8;
    let mut result = QuickCheck::Yes;
    for c in s.chars() {
        if (c as u32) < 0x300 {
            last = 0;
            continue;
        }
        let k = tables.class.find(c).map_or(0, |(_, class)| class);
        if k != 0 && last > k {
            return QuickCheck::No;
        }
        if tables.never.hold(c) {
            return QuickCheck::No;
        }
        if tables.maybe.hold(c) {
            result = QuickCheck::Maybe;
        }
        last = k;
    }
    result
}

/// The Unicode version of the tables.
pub fn unicode_version() -> &'static str {
    tables().unicode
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
