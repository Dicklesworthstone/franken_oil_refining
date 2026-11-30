//! `CARGO_TARGET_DIR` derived from `$BUILD_SSD` (plan §60.7, §72.2 rule 8; BD-021).
//!
//! Bulk build output lives on the build volume the operator names in `$BUILD_SSD`. The derivation never falls back to a
//! default path: an unset, empty, relative, missing or read-only `$BUILD_SSD` is a named refusal (exit 2).
//! `scripts/env/forl_cargo_env.sh` performs the same derivation for shells; a test asserts that the two agree.

use std::ffi::OsStr;
use std::fmt;
use std::path::PathBuf;

/// The variable that names the build volume.
pub const VAR: &str = "BUILD_SSD";
/// The target directory, relative to `$BUILD_SSD`.
pub const SUBDIR: &str = "build/franken_oil_refining/target";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetDirError {
    Unset,
    Empty,
    NotAbsolute(String),
    Missing(String),
    NotADirectory(String),
    ReadOnly(String),
}

impl TargetDirError {
    /// A stable name for logs and tests.
    pub fn name(&self) -> &'static str {
        match self {
            TargetDirError::Unset => "build_ssd_unset",
            TargetDirError::Empty => "build_ssd_empty",
            TargetDirError::NotAbsolute(_) => "build_ssd_not_absolute",
            TargetDirError::Missing(_) => "build_ssd_missing",
            TargetDirError::NotADirectory(_) => "build_ssd_not_a_directory",
            TargetDirError::ReadOnly(_) => "build_ssd_read_only",
        }
    }
}

impl fmt::Display for TargetDirError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tail = "refusing to derive CARGO_TARGET_DIR; there is no fallback path (plan §60.7)";
        match self {
            TargetDirError::Unset => write!(f, "{}: ${VAR} is not set; {tail}", self.name()),
            TargetDirError::Empty => write!(f, "{}: ${VAR} is empty; {tail}", self.name()),
            TargetDirError::NotAbsolute(p) => {
                write!(f, "{}: ${VAR}={p:?} is not absolute; {tail}", self.name())
            }
            TargetDirError::Missing(p) => {
                write!(f, "{}: ${VAR}={p:?} does not exist; {tail}", self.name())
            }
            TargetDirError::NotADirectory(p) => write!(
                f,
                "{}: ${VAR}={p:?} is not a directory; {tail}",
                self.name()
            ),
            TargetDirError::ReadOnly(p) => {
                write!(f, "{}: ${VAR}={p:?} is read-only; {tail}", self.name())
            }
        }
    }
}

/// Derive the target directory from the value of `$BUILD_SSD` (`None` when unset). Reads metadata; never writes.
pub fn derive(build_ssd: Option<&OsStr>) -> Result<PathBuf, TargetDirError> {
    let raw = build_ssd.ok_or(TargetDirError::Unset)?;
    if raw.is_empty() {
        return Err(TargetDirError::Empty);
    }
    let base = PathBuf::from(raw);
    let shown = base.to_string_lossy().to_string();
    if !base.is_absolute() {
        return Err(TargetDirError::NotAbsolute(shown));
    }
    let md = std::fs::metadata(&base).map_err(|_| TargetDirError::Missing(shown.clone()))?;
    if !md.is_dir() {
        return Err(TargetDirError::NotADirectory(shown));
    }
    if md.permissions().readonly() {
        return Err(TargetDirError::ReadOnly(shown));
    }
    Ok(base.join(SUBDIR))
}

/// Derive from the process environment.
pub fn from_env() -> Result<PathBuf, TargetDirError> {
    derive(std::env::var_os(VAR).as_deref())
}
