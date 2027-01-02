//! The name of a reference class. Part lifted from fmine-claim@a99a6eccb5, `crates/fmine-claim/src/refclass.rs` (MIT with the OpenAI/Anthropic rider): the name and
//! its spelling, and nothing of the register behind it.

use std::fmt;

use crate::codes::{Refusal, RefusalCode};

/// Canonical `REFCLASS-...` identifier (`BD-050`, plan §9.3).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RefClassId(String);

impl RefClassId {
    /// Validate and construct a `REFCLASS-...` identifier.
    ///
    /// Must start with `"REFCLASS-"`, have at least one character after the prefix, be at most 64
    /// bytes, and contain only ASCII uppercase letters, digits, or `'-'`.
    pub fn parse(raw: &str) -> Result<Self, Refusal> {
        let trimmed = raw.trim();
        let valid_chars = trimmed
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-');
        if trimmed != raw
            || !trimmed.starts_with("REFCLASS-")
            || trimmed.len() <= "REFCLASS-".len()
            || trimmed.len() > 64
            || !valid_chars
        {
            return Err(Refusal::new(
                RefusalCode::UndeclaredUnitBasisOrTz107,
                format!("invalid RefClassId {raw:?}: must match REFCLASS-[A-Z0-9-]+ (<= 64 bytes)"),
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    /// Underlying `REFCLASS-...` identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RefClassId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
