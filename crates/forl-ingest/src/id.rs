//! Strict-string external identifiers (RR5 §8.1; §49.4; 511).
//!
//! Spreadsheet round trips corrupt public-data identifiers: FRS REGISTRY_ID appears as `1.10041E+11`, and CIK, OPID
//! and NPDES lose leading zeros. An identifier is read only from its original text cell, and the cell is checked
//! against the identifier's declared shape. A cell a spreadsheet turned into a number, or one that lost its padding,
//! refuses 511 and is never repaired. Family parsers (BD-063..BD-069) declare each identifier's shape.

/// What a source cell held. CSV and XML cells are text. A typed spreadsheet cell may be a number, carried here only
/// in its rendered form so that no float ever holds an identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cell<'a> {
    Text(&'a str),
    Number(&'a str),
    Missing,
}

/// The characters an identifier may contain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdCharset {
    /// ASCII digits only. FRS REGISTRY_ID, CIK and GHGRP facility ids are digit strings.
    Digits,
    /// ASCII digits and upper-case letters (an NPDES permit number, for example).
    UpperAlnum,
}

/// The identifier's length in characters. A publisher that pads with leading zeros declares an exact width.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdWidth {
    Exact(usize),
    Between(usize, usize),
}

/// A declared identifier shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IdShape {
    /// The identifier's name in refusals, such as `frs_registry_id`.
    pub kind: &'static str,
    pub charset: IdCharset,
    pub width: IdWidth,
}

/// An identifier that passed its shape: the exact text of its cell.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ExternalId {
    kind: &'static str,
    text: String,
}

impl ExternalId {
    pub fn kind(&self) -> &'static str {
        self.kind
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }
}

/// Why a cell is not a strict identifier. The table parser adds the column and record and raises 511.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StrictIdError {
    pub kind: &'static str,
    pub cell: String,
    pub detail: &'static str,
}

impl IdShape {
    /// Admit `cell` as this identifier, or say why it is not the original text.
    pub fn parse(&self, cell: Cell<'_>) -> Result<ExternalId, StrictIdError> {
        let text = match cell {
            Cell::Text(text) => text,
            Cell::Number(rendered) => {
                return Err(self.refuse(rendered, "a numeric cell, not the publisher's text"));
            }
            Cell::Missing => return Err(self.refuse("", "no cell")),
        };
        if let Some(detail) = self.defect(text) {
            return Err(self.refuse(text, detail));
        }
        Ok(ExternalId {
            kind: self.kind,
            text: text.to_owned(),
        })
    }

    fn defect(&self, text: &str) -> Option<&'static str> {
        if text.is_empty() {
            return Some("an empty cell");
        }
        if text.trim() != text {
            return Some("surrounding whitespace; the original cell is not reconstructed");
        }
        if scientific(text) {
            return Some("scientific notation, a spreadsheet's float rendering");
        }
        if self.charset == IdCharset::Digits && text.contains('.') {
            return Some("a decimal point, a float rendering");
        }
        if self.charset == IdCharset::Digits && text.contains(',') {
            return Some("digit grouping");
        }
        let in_charset = |c: char| match self.charset {
            IdCharset::Digits => c.is_ascii_digit(),
            IdCharset::UpperAlnum => c.is_ascii_digit() || c.is_ascii_uppercase(),
        };
        if !text.chars().all(in_charset) {
            return Some("a character outside the identifier's charset");
        }
        let len = text.chars().count();
        let (min, max) = match self.width {
            IdWidth::Exact(n) => (n, n),
            IdWidth::Between(min, max) => (min, max),
        };
        if len < min {
            return Some(if self.charset == IdCharset::Digits {
                "shorter than the declared width: leading zeros lost"
            } else {
                "shorter than the declared width"
            });
        }
        if len > max {
            return Some("longer than the declared width");
        }
        None
    }

    fn refuse(&self, cell: &str, detail: &'static str) -> StrictIdError {
        StrictIdError {
            kind: self.kind,
            cell: cell.to_owned(),
            detail,
        }
    }
}

/// A spreadsheet's scientific rendering of a number: digits, an optional fraction, `E` or `e`, a sign, digits.
/// Spreadsheets always print the exponent's sign, so an alphanumeric id with a bare `E` is not caught by this.
fn scientific(text: &str) -> bool {
    let Some((mantissa, exponent)) = text.split_once(['E', 'e']) else {
        return false;
    };
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let mantissa_ok = match mantissa.split_once('.') {
        Some((whole, fraction)) => digits(whole) && digits(fraction),
        None => digits(mantissa),
    };
    let exponent_ok = exponent.strip_prefix(['+', '-']).is_some_and(digits);
    mantissa_ok && exponent_ok
}
