//! Why a frame was refused, with the frame and the field by name (BD-045).

use forl_types::{DecodeError, DecodeErrorKind, DigestMismatch, Refusal, RefusalAdapterError};
use std::fmt;

/// Crate raiser identity registered in `registries/refusals.toml` (INV-OWN-07).
pub const RAISED_BY: &str = "forl-wire";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireError {
    /// The bytes do not spell a value of this schema: another schema or version, an undeclared field, bytes after the
    /// last one, or a value outside its field's range. `seen` is what stood there, where that helps.
    Decode {
        frame: &'static str,
        field: &'static str,
        seen: Option<String>,
        error: DecodeError,
    },
    /// A field that no receiver can do without is empty, blank or all zeros.
    Missing {
        frame: &'static str,
        field: &'static str,
    },
    /// Every field reads, but they cannot all be true of one job.
    Invalid {
        frame: &'static str,
        field: &'static str,
        detail: &'static str,
    },
    /// An asserted digest is not the digest of the bytes that came with it.
    Digest(DigestMismatch),
}

impl WireError {
    /// The frame and the first offending field.
    #[must_use]
    pub const fn at(&self) -> (&'static str, &'static str) {
        match self {
            Self::Decode { frame, field, .. }
            | Self::Missing { frame, field }
            | Self::Invalid { frame, field, .. } => (frame, field),
            Self::Digest(error) => (error.tag, "digest"),
        }
    }
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode {
                frame,
                field,
                seen,
                error,
            } => {
                write!(
                    f,
                    "{frame}: field `{field}` does not read ({:?} at byte {})",
                    error.kind, error.offset
                )?;
                match seen {
                    Some(seen) => write!(f, ", found {seen:?}"),
                    None => Ok(()),
                }
            }
            Self::Missing { frame, field } => write!(f, "{frame}: field `{field}` is missing"),
            Self::Invalid {
                frame,
                field,
                detail,
            } => write!(f, "{frame}: field `{field}` {detail}"),
            Self::Digest(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for WireError {}

/// The registered refusal of an error. What the canonical codec refuses is relayed from `forl-types` (P3R-R1 ruling 9):
/// 902 `canonical_decode_rejected` (exit 5) for another version, a field too many or bytes that are no fields, and 505
/// `derived_id_mismatch` (exit 8). A value that the codec could read and this crate refuses is its own 902
/// `input_schema_unsupported` (exit 5).
impl TryFrom<&WireError> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &WireError) -> Result<Self, Self::Error> {
        match error {
            WireError::Digest(error) => Self::try_from(error),
            WireError::Decode { error: codec, .. }
                if codec.kind != DecodeErrorKind::InvalidValue =>
            {
                Ok(Self::new(
                    DecodeError::CODE,
                    Some(DecodeError::SUBCASE),
                    "forl-types",
                    error.to_string(),
                )?)
            }
            _ => Ok(Self::new(902, None, RAISED_BY, error.to_string())?),
        }
    }
}
