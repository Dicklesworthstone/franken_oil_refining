//! The typed registry error, and its relay as 902 `registry_load_rejected`.

use crate::Milestone;
use std::fmt;

/// What went wrong. Every variant is a typed outcome; no parser panics and none returns a partial result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The bytes are not TOML 1.0 (or not UTF-8).
    Syntax { line: u32, col: u32 },
    /// A key the schema does not define (§62.3: decoders refuse unknown fields).
    UnknownField,
    /// A required key is absent.
    MissingField,
    /// A key holds the wrong TOML type.
    WrongType {
        expected: &'static str,
        found: &'static str,
    },
    /// A value outside the schema's vocabulary or range.
    BadValue,
    /// An id that does not parse in its §60.9 per-kind grammar, or a numeric cell where an id belongs.
    BadId,
    /// The registry declares a schema version this parser does not read.
    SchemaVersion { found: String, expected: String },
    /// A registered load-time invariant failed; `rule` is its lint id.
    Invariant { rule: &'static str },
    /// The registry belongs to a phase that is not installed; no rows are produced.
    NotInstalled {
        phase: Milestone,
        installed: Milestone,
    },
}

/// A registry that failed to load. The record is boxed so a `Result` carrying it stays one pointer wide; its fields
/// read through [`Deref`](std::ops::Deref) (`e.kind`, `e.row`, …).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryError(Box<ErrorRecord>);

impl From<ErrorRecord> for RegistryError {
    fn from(r: ErrorRecord) -> Self {
        RegistryError(Box::new(r))
    }
}

impl std::ops::Deref for RegistryError {
    type Target = ErrorRecord;
    fn deref(&self) -> &ErrorRecord {
        &self.0
    }
}

impl std::ops::DerefMut for RegistryError {
    fn deref_mut(&mut self) -> &mut ErrorRecord {
        &mut self.0
    }
}

/// What a failed load records: which registry, row and field, which lint, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorRecord {
    /// The registry's name, the stem of `registries/<name>.toml`.
    pub registry: &'static str,
    pub kind: ErrorKind,
    /// The row's id when the parser had read it, `<table>[n]` (0-based) before that, and `-` for file-level errors.
    pub row: String,
    /// The dotted path of the field, `-` when there is none.
    pub path: String,
    pub detail: String,
}

/// 902's subcase key for a registry load rejection (§60.9).
pub const REGISTRY_LOAD_REJECTED: &str = "registry_load_rejected";

impl RegistryError {
    /// The lint id this error reports under. The CI lint and the loader name the same id for the same row.
    pub fn lint_id(&self) -> &'static str {
        match self.kind {
            ErrorKind::Syntax { .. } => "registry/syntax",
            ErrorKind::UnknownField => "registry/unknown-field",
            ErrorKind::MissingField => "registry/missing-field",
            ErrorKind::WrongType { .. } => "registry/wrong-type",
            ErrorKind::BadValue => "registry/bad-value",
            ErrorKind::BadId => "registry/bad-id",
            ErrorKind::SchemaVersion { .. } => "registry/schema-version",
            ErrorKind::Invariant { rule } => rule,
            ErrorKind::NotInstalled { .. } => "registry/not-installed",
        }
    }

    /// The registry's file, relative to the repository root.
    pub fn file(&self) -> String {
        match self.registry {
            "forl-claims" => "forl-claims.json".to_string(),
            name => format!("registries/{name}.toml"),
        }
    }

    /// The refusal the S1/V loader relays: 902 `input_schema_unsupported`, subcase `registry_load_rejected`, exit 5,
    /// raised by `forl-registry`, its diagnostic naming the file, the row and the lint id. `None` for
    /// [`ErrorKind::NotInstalled`]: asking for a registry before its phase is a caller error the loader reports as such,
    /// never a load rejection, and the bytes are not read. The `Err` arm carries a refusal-catalogue failure.
    pub fn refusal(&self) -> Option<Result<forl_types::Refusal, forl_types::RegistryError>> {
        if matches!(self.kind, ErrorKind::NotInstalled { .. }) {
            return None;
        }
        Some(forl_types::Refusal::new(
            902,
            Some(REGISTRY_LOAD_REJECTED),
            "forl-registry",
            self.diagnostic(),
        ))
    }
}

impl RegistryError {
    /// The refusal's diagnostic: the [`Display`](fmt::Display) text with NUL escaped and cut to 64 KiB, so a row or
    /// value echoed from hostile bytes still yields a valid refusal (the catalogue refuses NUL and more than 1 MiB).
    pub fn diagnostic(&self) -> String {
        const CAP: usize = 64 * 1024;
        let mut s = self.to_string().replace('\0', "\\u{0}");
        if s.len() > CAP {
            let mut cut = CAP;
            while !s.is_char_boundary(cut) {
                cut -= 1;
            }
            s.truncate(cut);
            s.push_str(" [truncated]");
        }
        s
    }
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: row {}: {}", self.file(), self.row, self.lint_id())?;
        if self.path != "-" {
            write!(f, " at `{}`", self.path)?;
        }
        match &self.kind {
            ErrorKind::Syntax { line, col } => write!(f, " (line {line}, column {col})")?,
            ErrorKind::WrongType { expected, found } => {
                write!(f, " (expected {expected}, found {found})")?
            }
            ErrorKind::SchemaVersion { found, expected } => {
                write!(f, " (found {found}, this parser reads {expected})")?
            }
            ErrorKind::NotInstalled { phase, installed } => {
                write!(
                    f,
                    " (a {} registry; the installed phase is {})",
                    phase.as_str(),
                    installed.as_str()
                )?;
            }
            _ => {}
        }
        if !self.detail.is_empty() {
            write!(f, ": {}", self.detail)?;
        }
        Ok(())
    }
}

impl std::error::Error for RegistryError {}
