//! Content-addressed snapshots of validated canonical records (BD-029; §62.3).
//!
//! An asserted digest is not trusted until the body is decoded, validated and
//! re-encoded byte-for-byte. Identity establishes content integrity only: it does
//! not grant execution authority, calibration, publication rights or provenance.
use crate::{DecodeError, DecodeErrorKind, Decoder, Digest32, DigestMismatch};
use std::{fmt, marker::PhantomData};

/// A schema-owned codec with a fixed domain/version tag. Implementations must
/// validate their complete input, reject undeclared fields and preserve canonical
/// bytes. Semantic errors retain their original typed refusal through `Error`.
///
/// This trait uses the existing length-delimited `Encoder`/`Decoder` format; it
/// does not introduce another encoding. Values must encode deterministically.
pub trait CanonicalRecord: Sized {
    type Error: std::error::Error;
    const SCHEMA: &'static str;
    fn encode(&self) -> Vec<u8>;
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error>;
}

#[derive(Debug)]
pub enum EnvelopeError<E> {
    /// A syntax or domain validation refusal, preserved without recoding it.
    Decode(E),
    /// A reader accepted bytes that were not its unique canonical representation.
    NonCanonical(DecodeError),
    Identity(DigestMismatch),
}
impl<E: fmt::Display> fmt::Display for EnvelopeError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(e) => e.fmt(f),
            Self::NonCanonical(e) => {
                write!(f, "{e}: decoded value does not reproduce canonical input")
            }
            Self::Identity(e) => e.fmt(f),
        }
    }
}
impl<E: std::error::Error + 'static> std::error::Error for EnvelopeError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Decode(e) => e,
            Self::NonCanonical(e) => e,
            Self::Identity(e) => e,
        })
    }
}

/// Immutable canonical bytes and their derived identity. The original `T` is not
/// retained: even a body containing `Rc<Cell<_>>` cannot mutate the snapshot after
/// hashing. `body()` decodes a fresh value instead of returning a mutable alias.
pub struct Verified<T: CanonicalRecord> {
    canonical: Vec<u8>,
    id: Digest32,
    body_type: PhantomData<fn() -> T>,
}
impl<T: CanonicalRecord> Verified<T> {
    /// Snapshot a trusted, already-validated value. The encoder is called once.
    pub fn new(body: T) -> Self {
        let canonical = body.encode();
        let id = Digest32::of(T::SCHEMA, &canonical);
        Self {
            canonical,
            id,
            body_type: PhantomData,
        }
    }

    /// Decode and validate before checking canonicality and the carried digest.
    /// No envelope is constructed on any failure.
    pub fn from_wire(asserted: Digest32, bytes: &[u8]) -> Result<Self, EnvelopeError<T::Error>> {
        let body = T::decode(bytes).map_err(EnvelopeError::Decode)?;
        let canonical = body.encode();
        if canonical != bytes {
            let error = Decoder::new(T::SCHEMA, bytes).error(DecodeErrorKind::InvalidValue);
            return Err(EnvelopeError::NonCanonical(error));
        }
        asserted
            .verify(T::SCHEMA, &canonical)
            .map_err(EnvelopeError::Identity)?;
        Ok(Self {
            canonical,
            id: asserted,
            body_type: PhantomData,
        })
    }

    pub const fn id(&self) -> Digest32 {
        self.id
    }
    pub const fn schema(&self) -> &'static str {
        T::SCHEMA
    }
    pub fn canonical_bytes(&self) -> &[u8] {
        &self.canonical
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.canonical
    }
    pub fn body(&self) -> Result<T, T::Error> {
        T::decode(&self.canonical)
    }
}
impl<T: CanonicalRecord> Clone for Verified<T> {
    fn clone(&self) -> Self {
        Self {
            canonical: self.canonical.clone(),
            id: self.id,
            body_type: PhantomData,
        }
    }
}
impl<T: CanonicalRecord> fmt::Debug for Verified<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Verified")
            .field("schema", &T::SCHEMA)
            .field("id", &self.id)
            .field("byte_len", &self.canonical.len())
            .finish()
    }
}
impl<T: CanonicalRecord> PartialEq for Verified<T> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.canonical == other.canonical
    }
}
impl<T: CanonicalRecord> Eq for Verified<T> {}

#[cfg(feature = "domain-types")]
impl CanonicalRecord for crate::RightsLabel {
    type Error = crate::RightsDecodeError;
    const SCHEMA: &'static str = "forl.rights.v1";
    fn encode(&self) -> Vec<u8> {
        crate::RightsLabel::encode(self)
    }
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        crate::RightsLabel::decode(bytes)
    }
}
