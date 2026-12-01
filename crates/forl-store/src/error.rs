use crate::{Anchor, CasError};
use forl_types::{DecodeError, IdError, RightsDecodeError, TimeDecodeError};
use std::{
    fmt, io,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub enum StoreError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    SegmentUnreadable {
        path: PathBuf,
        source: io::Error,
    },
    Blob(CasError),
    Codec(DecodeError),
    Id(IdError),
    Stamp(TimeDecodeError),
    Rights(RightsDecodeError),
    Invalid(&'static str),
    RecordMismatch {
        seq: u64,
    },
    Corrupt {
        offset: u64,
    },
    StaleAnchor {
        expected: Anchor,
        actual: Anchor,
    },
    InconsistentCut(String),
    CutClosureMismatch {
        asserted: forl_types::Digest32,
        computed: forl_types::Digest32,
    },
    ReopenRequired,
}

impl StoreError {
    pub(crate) fn io(path: &Path, source: io::Error) -> Self {
        Self::Io {
            path: path.to_owned(),
            source,
        }
    }

    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::RecordMismatch { .. }
            | Self::Corrupt { .. }
            | Self::CutClosureMismatch { .. } => Some(505),
            Self::StaleAnchor { .. } | Self::InconsistentCut(_) => Some(502),
            Self::SegmentUnreadable { .. } => Some(506),
            Self::Blob(e) => e.refusal_code(),
            Self::Codec(_)
            | Self::Rights(RightsDecodeError::Encoding(_))
            | Self::Stamp(TimeDecodeError::Codec(_)) => Some(902),
            Self::Id(e) | Self::Rights(RightsDecodeError::Identifier(e)) => Some(e.code),
            Self::Stamp(TimeDecodeError::Refusal(_)) => Some(109),
            Self::Io { .. }
            | Self::Invalid(_)
            | Self::Stamp(TimeDecodeError::Stamp(_))
            | Self::ReopenRequired => None,
        }
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::SegmentUnreadable { path, source } => {
                write!(f, "506 unreadable log {}: {source}", path.display())
            }
            Self::Blob(e) => e.fmt(f),
            Self::Codec(e) => e.fmt(f),
            Self::Id(e) => e.fmt(f),
            Self::Rights(e) => e.fmt(f),
            Self::Stamp(e) => write!(f, "{e:?}"),
            Self::Invalid(reason) => write!(f, "invalid journal argument: {reason}"),
            Self::RecordMismatch { seq } => write!(f, "505 digest mismatch at sequence {seq}"),
            Self::Corrupt { offset } => write!(f, "505 mid_log_corruption at offset {offset}"),
            Self::StaleAnchor { expected, actual } => {
                write!(f, "502 stale anchor {expected:?}, current {actual:?}")
            }
            Self::InconsistentCut(reason) => write!(f, "502 inconsistent journal cut: {reason}"),
            Self::CutClosureMismatch { asserted, computed } => {
                write!(f, "505 cut closure {asserted} does not match {computed}")
            }
            Self::ReopenRequired => {
                write!(f, "indeterminate append, reopen and verify the journal")
            }
        }
    }
}
impl std::error::Error for StoreError {}

impl From<CasError> for StoreError {
    fn from(e: CasError) -> Self {
        Self::Blob(e)
    }
}
impl From<DecodeError> for StoreError {
    fn from(e: DecodeError) -> Self {
        Self::Codec(e)
    }
}
