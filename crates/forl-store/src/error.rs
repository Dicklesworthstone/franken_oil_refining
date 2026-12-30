use crate::{Anchor, CasError};
use forl_types::{
    DecodeError, IdError, RightsDecodeError, SchemaId, Stop, TimeDecodeError, TimeRefusal,
};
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
    /// The published checkpoint is not borne out by the log as it stands: nothing is truncated (§62.3).
    CheckpointMismatch {
        seq: u64,
        reason: &'static str,
    },
    ReopenRequired,
    /// A schema freeze before every registry-lock ruling is `Ruled` with its ADR (§62.1; 304 `freeze_without_ruling`).
    FreezeWithoutRuling {
        domain: SchemaId,
        /// The rulings still pending, in `REGISTRY_LOCK_RULINGS` order.
        pending: Vec<String>,
    },
    /// A frozen schema's layout changed without a migration record (502 `schema_change_without_migration`).
    SchemaChangeWithoutMigration {
        domain: SchemaId,
        frozen: u32,
        current: u32,
    },
    /// A freeze of a schema the lock has never declared: a caller defect, no code.
    UndeclaredSchema {
        domain: SchemaId,
    },
    /// A lock record that contradicts the lock replayed so far: not written by the migration module, no code.
    LockRecordRejected {
        seq: u64,
        reason: String,
    },
    /// The projection's own file cannot serve. The log is untouched, and the projection is written again from it: no code.
    Projection(String),
    /// The job's meter stopped a rebuild. What was applied stays, and whoever declared the budget has the refusal: no code.
    Stopped(Stop),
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
            | Self::CutClosureMismatch { .. }
            | Self::CheckpointMismatch { .. } => Some(505),
            Self::StaleAnchor { .. }
            | Self::InconsistentCut(_)
            | Self::SchemaChangeWithoutMigration { .. } => Some(502),
            Self::FreezeWithoutRuling { .. } => Some(304),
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
            | Self::ReopenRequired
            | Self::UndeclaredSchema { .. }
            | Self::LockRecordRejected { .. }
            | Self::Projection(_)
            | Self::Stopped(_) => None,
        }
    }

    /// The registered subcase of [`Self::refusal_code`], when the refusal has one; `to_refusal` emits the same.
    /// `xtask lint refusals` (INV-OWN-07) pairs this table with `refusal_code` and `raised_by` by pattern.
    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Corrupt { .. } => Some("mid_log_corruption"),
            Self::FreezeWithoutRuling { .. } => Some("freeze_without_ruling"),
            Self::SchemaChangeWithoutMigration { .. } => Some("schema_change_without_migration"),
            Self::Codec(_)
            | Self::Rights(RightsDecodeError::Encoding(_))
            | Self::Stamp(TimeDecodeError::Codec(_)) => Some(DecodeError::SUBCASE),
            Self::Id(e) | Self::Rights(RightsDecodeError::Identifier(e)) => Some(e.subcase),
            Self::Stamp(TimeDecodeError::Refusal(r)) => Some(r.subcase()),
            _ => None,
        }
    }

    /// The crate that raises [`Self::refusal_code`]. A relayed `forl-types` error keeps its type-crate raise site;
    /// every other refusal here is the store's own.
    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Codec(_)
            | Self::Rights(RightsDecodeError::Encoding(_))
            | Self::Stamp(TimeDecodeError::Codec(_)) => "forl-types",
            Self::Id(e) | Self::Rights(RightsDecodeError::Identifier(e)) => e.raised_by(),
            Self::Stamp(TimeDecodeError::Refusal(_)) => TimeRefusal::RAISER,
            _ => "forl-store",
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
            Self::CheckpointMismatch { seq, reason } => {
                write!(f, "505 checkpoint at sequence {seq}: {reason}")
            }
            Self::ReopenRequired => {
                write!(f, "indeterminate append, reopen and verify the journal")
            }
            Self::FreezeWithoutRuling { domain, pending } => write!(
                f,
                "304 freeze_without_ruling: {domain} cannot freeze before {} recorded",
                pending.join(" and ")
            ),
            Self::SchemaChangeWithoutMigration {
                domain,
                frozen,
                current,
            } => write!(
                f,
                "502 schema_change_without_migration: {domain} froze at v{frozen}, current v{current}"
            ),
            Self::UndeclaredSchema { domain } => {
                write!(f, "{domain} is not declared in the migration lock")
            }
            Self::LockRecordRejected { seq, reason } => {
                write!(f, "lock record at sequence {seq} rejected: {reason}")
            }
            Self::Projection(reason) => write!(f, "the projection cannot serve: {reason}"),
            Self::Stopped(stop) => write!(f, "the job's meter stopped the rebuild: {stop:?}"),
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
