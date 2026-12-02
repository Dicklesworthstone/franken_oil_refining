//! forl-src's own reference tokens: the payloads of `LicenceObligation`, `GrantBasis` and `UseGrant` (§49.3).
//!
//! Each is an opaque registry token (ASCII alphanumerics and `-_.:`, alphanumeric at both ends), the grammar
//! `forl-types` uses for its registry identifiers. Parsing never repairs a value.

use std::{fmt, str::FromStr};

/// A value outside the registry-token grammar.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenError {
    pub kind: &'static str,
    pub input: String,
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {:?} is not a registry token (ASCII alphanumerics and -_.:, alphanumeric at both ends)",
            self.kind, self.input
        )
    }
}

impl std::error::Error for TokenError {}

pub(crate) fn registry_token(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.ends_with(|c: char| c.is_ascii_alphanumeric())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(&b))
}

macro_rules! token_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(String);

        impl $name {
            pub fn parse(value: &str) -> Result<Self, TokenError> {
                if registry_token(value) {
                    Ok(Self(value.to_owned()))
                } else {
                    Err(TokenError {
                        kind: stringify!($name),
                        input: value.to_owned(),
                    })
                }
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = TokenError;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::parse(s)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

token_id!(
    /// The attribution text a source asks for (`Attribution(NoticeId)`).
    NoticeId
);
token_id!(
    /// A licence, such as a share-alike licence (`ShareAlike(LicenceId)`, `GrantBasis::OpenLicence`).
    LicenceId
);
token_id!(
    /// The owner of third-party values inside a source (`ThirdPartyValues(OwnerId)`).
    OwnerId
);
token_id!(
    /// A statute (`StatutoryAccessLimit(StatuteRef)`, `GrantBasis::PublicDomain`).
    StatuteRef
);
token_id!(
    /// A key, registration or login a source requires (`KeyRequired(KeyRef)`).
    KeyRef
);
token_id!(
    /// A recorded `UseGrant`.
    UseGrantId
);
token_id!(
    /// A series within a source, for a grant scoped to some series only.
    SeriesId
);
token_id!(
    /// A territory a grant covers.
    TerritoryId
);
