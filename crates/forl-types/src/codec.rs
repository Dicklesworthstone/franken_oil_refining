//! Ordered, minimally length-delimited fields. Each schema supplies its field
//! ordering, integer widths, and (for versioned envelopes) its version tag.

use std::fmt;

pub(crate) fn length_prefix(mut length: u64, bytes: &mut [u8; 10]) -> &[u8] {
    let mut n = 0;
    loop {
        let byte = (length & 0x7f) as u8;
        length >>= 7;
        bytes[n] = if length == 0 { byte } else { byte | 0x80 };
        n += 1;
        if length == 0 {
            return &bytes[..n];
        }
    }
}

/// The one definition of a field: its length, then its bytes.
pub(crate) fn write_field(value: &[u8], mut put: impl FnMut(&[u8])) {
    put(length_prefix(value.len() as u64, &mut [0; 10]));
    put(value);
}

/// Takes the fields of a record. An [`Encoder`] keeps their bytes, a [`DigestEncoder`](crate::DigestEncoder) digests them
/// as they come.
pub trait Fields {
    fn field(&mut self, value: &[u8]);

    /// One field for each of these values of the same width, in their order.
    fn fields<const WIDTH: usize, const N: usize>(&mut self, values: [[u8; WIDTH]; N]) {
        values.iter().for_each(|value| self.field(value));
    }
}

impl Fields for Encoder {
    fn field(&mut self, value: &[u8]) {
        Encoder::field(self, value);
    }
}

pub struct Encoder {
    bytes: Vec<u8>,
}

impl Default for Encoder {
    /// Most records are shorter than this. A buffer that grew from nothing took a fifth of a simulated season.
    fn default() -> Self {
        Self {
            bytes: Vec::with_capacity(256),
        }
    }
}

impl Encoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn field(&mut self, value: &[u8]) {
        write_field(value, |bytes| self.bytes.extend_from_slice(bytes));
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeErrorKind {
    Truncated,
    LengthOverflow,
    NonMinimalLength,
    InvalidValue,
    UnknownVersion,
    TrailingBytes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeError {
    pub kind: DecodeErrorKind,
    pub schema: &'static str,
    /// Zero-based field number and offset of its length prefix.
    pub field: usize,
    pub offset: usize,
}

impl DecodeError {
    pub const CODE: u16 = 902;
    pub const SUBCASE: &'static str = "canonical_decode_rejected";
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FORL-REF-902 {:?} in {} field {} at byte {}",
            self.kind, self.schema, self.field, self.offset
        )
    }
}

impl std::error::Error for DecodeError {}

pub struct Decoder<'a> {
    bytes: &'a [u8],
    schema: &'static str,
    offset: usize,
    field_number: usize,
    last_field: Option<(usize, usize)>,
}

impl<'a> Decoder<'a> {
    pub fn new(schema: &'static str, bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            schema,
            offset: 0,
            field_number: 0,
            last_field: None,
        }
    }

    fn next_error(&self, kind: DecodeErrorKind) -> DecodeError {
        DecodeError {
            kind,
            schema: self.schema,
            field: self.field_number,
            offset: self.offset,
        }
    }

    /// Semantic error in the most recently consumed field.
    pub fn error(&self, kind: DecodeErrorKind) -> DecodeError {
        let (field, offset) = self.last_field.unwrap_or((self.field_number, self.offset));
        DecodeError {
            kind,
            schema: self.schema,
            field,
            offset,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.offset == self.bytes.len()
    }

    /// Borrows the field payload. Invalid lengths never allocate memory or
    /// advance the cursor.
    pub fn field(&mut self) -> Result<&'a [u8], DecodeError> {
        let tail = &self.bytes[self.offset..];
        let mut length = 0u64;
        for (i, &byte) in tail.iter().take(10).enumerate() {
            if i == 9 && byte > 1 {
                return Err(self.next_error(DecodeErrorKind::LengthOverflow));
            }
            length |= u64::from(byte & 0x7f) << (7 * i);
            if byte < 0x80 {
                if i != 0 && byte == 0 {
                    return Err(self.next_error(DecodeErrorKind::NonMinimalLength));
                }
                let length = usize::try_from(length)
                    .map_err(|_| self.next_error(DecodeErrorKind::LengthOverflow))?;
                let field = tail[i + 1..]
                    .get(..length)
                    .ok_or_else(|| self.next_error(DecodeErrorKind::Truncated))?;
                self.last_field = Some((self.field_number, self.offset));
                self.offset += i + 1 + length;
                self.field_number += 1;
                return Ok(field);
            }
        }
        Err(self.next_error(DecodeErrorKind::Truncated))
    }

    /// Exactly one fixed-width field. Use from_le_bytes for integer values.
    pub fn fixed<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        self.field()?
            .try_into()
            .map_err(|_| self.error(DecodeErrorKind::InvalidValue))
    }

    pub fn text(&mut self) -> Result<&'a str, DecodeError> {
        std::str::from_utf8(self.field()?).map_err(|_| self.error(DecodeErrorKind::InvalidValue))
    }

    /// Reject undeclared fields, including a trailing zero-length field.
    pub fn finish(self) -> Result<(), DecodeError> {
        if self.is_empty() {
            Ok(())
        } else {
            Err(self.next_error(DecodeErrorKind::TrailingBytes))
        }
    }
}

/// A float admitted by a C1 schema. Its only zero is +0 and all NaNs have
/// the same quiet-NaN encoding. C0 schemas use integer fields.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct C1Float(u64);

impl C1Float {
    pub fn new(value: f64) -> Self {
        let bits = if value.is_nan() {
            0x7ff8_0000_0000_0000
        } else if value == 0.0 {
            0
        } else {
            value.to_bits()
        };
        Self(bits)
    }

    pub fn value(self) -> f64 {
        f64::from_bits(self.0)
    }

    pub fn encode(self, encoder: &mut Encoder) {
        encoder.field(&self.0.to_le_bytes());
    }

    pub fn decode(decoder: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        let bits = u64::from_le_bytes(decoder.fixed()?);
        let value = Self::new(f64::from_bits(bits));
        if bits == value.0 {
            Ok(value)
        } else {
            Err(decoder.error(DecodeErrorKind::InvalidValue))
        }
    }
}
