//! Lossless conversion of implemented foundation errors to the shared catalogue.
//!
//! Carried metadata is validated before construction. A storage or surface layer
//! relaying an error keeps its original raise site and subcase.

use crate::{
    DecodeError, DescriptorDecodeError, DigestMismatch, EnvelopeError, GradeTokenError,
    IdDecodeError, IdError, Refusal, RegistryError, RightsDecodeError, TimeDecodeError,
    TimeRefusal,
};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalAdapterError {
    Registry(RegistryError),
    InconsistentMetadata {
        field: &'static str,
        supplied: String,
        expected: String,
    },
    /// The originating error has no registered mapping yet. Never invent a code.
    Unregistered {
        kind: &'static str,
        what: String,
    },
}

impl fmt::Display for RefusalAdapterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Registry(error) => error.fmt(f),
            Self::InconsistentMetadata {
                field,
                supplied,
                expected,
            } => write!(
                f,
                "inconsistent refusal {field}: supplied {supplied:?}, expected {expected:?}"
            ),
            Self::Unregistered { kind, what } => {
                write!(f, "no registered refusal mapping for {kind}: {what}")
            }
        }
    }
}

impl std::error::Error for RefusalAdapterError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Registry(error) => Some(error),
            _ => None,
        }
    }
}

impl From<RegistryError> for RefusalAdapterError {
    fn from(error: RegistryError) -> Self {
        Self::Registry(error)
    }
}

impl TryFrom<&GradeTokenError> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &GradeTokenError) -> Result<Self, Self::Error> {
        Self::try_from(&IdError::from(error.clone()))
    }
}

impl TryFrom<&IdError> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &IdError) -> Result<Self, Self::Error> {
        // IdError predates the catalogue and exposes mutable metadata publicly.
        // Accept only the two causes actually emitted by its constructors.
        let expected_subcase = match error.code {
            511 => "strict_string_parse",
            112 if error.kind == "GradeToken" => "grade_token_bare_name",
            _ => {
                return Err(RefusalAdapterError::Unregistered {
                    kind: "IdError",
                    what: error.to_string(),
                });
            }
        };
        if error.subcase != expected_subcase {
            return Err(RefusalAdapterError::InconsistentMetadata {
                field: "subcase",
                supplied: error.subcase.to_owned(),
                expected: expected_subcase.to_owned(),
            });
        }
        let refusal = Self::new(
            error.code,
            Some(expected_subcase),
            error.raised_by(),
            format!("invalid {} {:?}; {}", error.kind, error.input, error.fix()),
        )?;
        if error.exit_code != refusal.exit().value() {
            return Err(RefusalAdapterError::InconsistentMetadata {
                field: "exit",
                supplied: error.exit_code.to_string(),
                expected: refusal.exit().value().to_string(),
            });
        }
        Ok(refusal)
    }
}

impl TryFrom<&DecodeError> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &DecodeError) -> Result<Self, Self::Error> {
        Ok(Self::new(
            DecodeError::CODE,
            Some(DecodeError::SUBCASE),
            "forl-types",
            format!(
                "{:?} in schema {:?}, field {}, byte offset {}",
                error.kind, error.schema, error.field, error.offset
            ),
        )?)
    }
}

impl TryFrom<&DigestMismatch> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &DigestMismatch) -> Result<Self, Self::Error> {
        Ok(Self::new(
            DigestMismatch::CODE,
            Some(DigestMismatch::SUBCASE),
            "forl-types",
            format!(
                "schema {:?}: asserted {}, computed {}",
                error.tag, error.asserted, error.computed
            ),
        )?)
    }
}

impl TryFrom<&TimeRefusal> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &TimeRefusal) -> Result<Self, Self::Error> {
        Ok(Self::new(
            TimeRefusal::CODE,
            Some(error.subcase()),
            TimeRefusal::RAISER,
            error.to_string(),
        )?)
    }
}

impl TryFrom<&IdDecodeError> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &IdDecodeError) -> Result<Self, Self::Error> {
        match error {
            IdDecodeError::Encoding(error) => Self::try_from(error),
            IdDecodeError::Identifier(error) => Self::try_from(error),
        }
    }
}

impl TryFrom<&RightsDecodeError> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &RightsDecodeError) -> Result<Self, Self::Error> {
        match error {
            RightsDecodeError::Encoding(error) => Self::try_from(error),
            RightsDecodeError::Identifier(error) => Self::try_from(error),
        }
    }
}

impl TryFrom<&DescriptorDecodeError> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &DescriptorDecodeError) -> Result<Self, Self::Error> {
        match error {
            DescriptorDecodeError::Encoding(error) => Self::try_from(error),
            DescriptorDecodeError::Identifier(error) => Self::try_from(error),
            DescriptorDecodeError::Reference(error) => Self::try_from(error),
        }
    }
}

impl TryFrom<&TimeDecodeError> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &TimeDecodeError) -> Result<Self, Self::Error> {
        match error {
            TimeDecodeError::Codec(error) => Self::try_from(error),
            TimeDecodeError::Refusal(error) => Self::try_from(error),
            TimeDecodeError::Stamp(error) => Err(RefusalAdapterError::Unregistered {
                kind: "StampError",
                what: error.to_string(),
            }),
        }
    }
}

impl<'a, E> TryFrom<&'a EnvelopeError<E>> for Refusal
where
    Self: TryFrom<&'a E, Error = RefusalAdapterError>,
{
    type Error = RefusalAdapterError;

    fn try_from(error: &'a EnvelopeError<E>) -> Result<Self, Self::Error> {
        match error {
            EnvelopeError::Decode(error) => <Self as TryFrom<&E>>::try_from(error),
            EnvelopeError::NonCanonical(error) => <Self as TryFrom<&DecodeError>>::try_from(error),
            EnvelopeError::Identity(error) => <Self as TryFrom<&DigestMismatch>>::try_from(error),
        }
    }
}
