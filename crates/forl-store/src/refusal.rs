//! Catalogue-backed refusals for durable-storage failures.
//!
//! Relayed type errors retain their original raise site. Unclassified operating
//! system failures and indeterminate writes remain errors, without a guessed code.

use crate::{CasError, StoreError};
use forl_types::{Refusal, RefusalAdapterError, TimeDecodeError};

impl CasError {
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RefusalAdapterError> {
        let (code, what) = match self {
            Self::Mismatch { digest } => (
                505,
                format!("CAS bytes or length do not match asserted digest {digest}"),
            ),
            Self::Unreadable { digest, source } => (
                506,
                format!(
                    "cannot read CAS digest {digest}: {source}; kind {:?}, OS {:?}",
                    source.kind(),
                    source.raw_os_error()
                ),
            ),
            Self::Io { .. } => return Ok(None),
        };
        Ok(Some(Refusal::new(code, None, "forl-store", what)?))
    }
}

impl StoreError {
    /// Return a registered refusal when the cause has a catalogue mapping.
    ///
    /// None retains the original error for the caller to handle; it never means
    /// success, permission to retry a write, or permission to truncate a journal.
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RefusalAdapterError> {
        let refusal = match self {
            Self::Blob(error) => return error.to_refusal(),
            Self::Codec(error) => Refusal::try_from(error)?,
            Self::Id(error) => Refusal::try_from(error)?,
            Self::Rights(error) => Refusal::try_from(error)?,
            Self::Stamp(TimeDecodeError::Stamp(_)) => return Ok(None),
            Self::Stamp(error) => Refusal::try_from(error)?,
            Self::RecordMismatch { seq } => Refusal::new(
                505,
                None,
                "forl-store",
                format!("journal record at sequence {seq} does not match its asserted digest"),
            )?,
            Self::Corrupt { offset } => Refusal::new(
                505,
                Some("mid_log_corruption"),
                "forl-store",
                format!("corrupt journal at byte offset {offset}; never truncate"),
            )?,
            Self::StaleAnchor { expected, actual } => Refusal::new(
                502,
                None,
                "forl-store",
                format!("stale anchor {expected:?}; current anchor {actual:?}"),
            )?,
            Self::InconsistentCut(reason) => Refusal::new(502, None, "forl-store", reason.clone())?,
            Self::CutClosureMismatch { .. } => {
                Refusal::new(505, None, "forl-store", self.to_string())?
            }
            Self::SegmentUnreadable { path, source } => Refusal::new(
                506,
                None,
                "forl-store",
                format!(
                    "cannot read journal {path:?}: {source}; kind {:?}, OS {:?}",
                    source.kind(),
                    source.raw_os_error()
                ),
            )?,
            Self::Io { .. } | Self::Invalid(_) | Self::ReopenRequired => return Ok(None),
        };
        Ok(Some(refusal))
    }
}
