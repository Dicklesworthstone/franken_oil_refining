//! Strict string identifiers. Numeric inputs retain their wire type until
//! validation, so a spreadsheet number cannot accidentally acquire an ID.

use crate::{CanonicalRecord, DecodeError, DecodeErrorKind, Decoder, Digest32, Encoder};
use std::{fmt, str::FromStr};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum IdCell<'a> {
    Text(&'a str),
    Integer(i128),
    Float(f64),
    Missing,
}

/// A strict-identifier refusal. Only forl-types constructs one (`#[non_exhaustive]`): a crate outside the owner set
/// cannot assemble a 511 or 112 by struct literal and have it credited to forl-types' raiser (BD-029; BD-031's lint).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct IdError {
    pub kind: &'static str,
    pub input: String,
    pub code: u16,
    pub subcase: &'static str,
    pub exit_code: u8,
}

impl IdError {
    pub(crate) fn strict(kind: &'static str, value: IdCell<'_>) -> Self {
        let input = match value {
            IdCell::Text(text) => text.to_owned(),
            IdCell::Integer(n) => format!("integer({n})"),
            IdCell::Float(n) => format!("float({n})"),
            IdCell::Missing => "<missing>".into(),
        };
        Self {
            kind,
            input,
            code: 511,
            subcase: "strict_string_parse",
            exit_code: 5,
        }
    }

    pub const fn raised_by(&self) -> &'static str {
        "forl-types"
    }

    pub const fn fix(&self) -> &'static str {
        if self.code == 112 {
            "name the grade as grade:<slug>"
        } else {
            "re-read the original source text cell; do not coerce or reconstruct the identifier"
        }
    }
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FORL-REF-{:03} {}: invalid {} {:?}",
            self.code, self.subcase, self.kind, self.input
        )
    }
}

impl std::error::Error for IdError {}

// Opaque FORL registry keys are ASCII tokens. No padding, trimming or
// case folding is permitted because exact text participates in identity.
fn registry_token(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.ends_with(|c: char| c.is_ascii_alphanumeric())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(&b))
}

// A registry token whose parts may stand below one another, as a machine does in its unit.
fn path_token(s: &str) -> bool {
    s.split('/').all(registry_token)
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn slug(s: &str) -> bool {
    s.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

fn unit_id(s: &str) -> bool {
    let Some((site, local)) = s.split_once('/') else {
        return false;
    };
    let Some((kind, number)) = local.rsplit_once('-') else {
        return false;
    };
    registry_token(site)
        && !kind.is_empty()
        && kind
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && digits(number)
}

// The key of a row in a table that another S0 crate defines: a unit (`MJ/kg`), a rule card (`shrink:mpms-12-3`).
fn key_token(s: &str) -> bool {
    s.len() <= 64
        && s.starts_with(|c: char| c.is_ascii_alphabetic())
        && s.ends_with(|c: char| c.is_ascii_alphanumeric())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:/^".contains(&b))
}

macro_rules! text_id {
    ($name:ident, $validator:expr) => {
        #[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
        pub struct $name(String);

        impl $name {
            pub fn parse(value: &str) -> Result<Self, IdError> {
                Self::from_cell(IdCell::Text(value))
            }

            pub fn from_cell(cell: IdCell<'_>) -> Result<Self, IdError> {
                if let IdCell::Text(text) = cell {
                    if ($validator)(text) {
                        return Ok(Self(text.to_owned()));
                    }
                }
                Err(IdError::strict(stringify!($name), cell))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = IdError;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::parse(s)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl $name {
            pub fn encode(&self) -> Vec<u8> {
                encode_identifier(stringify!($name), self.as_str())
            }
            pub fn decode(bytes: &[u8]) -> Result<Self, IdDecodeError> {
                Self::parse(decode_identifier(stringify!($name), bytes)?)
                    .map_err(IdDecodeError::Identifier)
            }
        }

        impl crate::HistoryEntry for $name {
            fn write(&self, out: &mut impl crate::Fields) {
                out.field(self.as_str().as_bytes());
            }
        }

        impl CanonicalRecord for $name {
            type Error = IdDecodeError;
            const SCHEMA: &'static str = ID_SCHEMA;
            fn encode(&self) -> Vec<u8> {
                Self::encode(self)
            }
            fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
                Self::decode(bytes)
            }
        }
    };
}

// Not an identity by itself: a crate that defines such keys wraps this one, so that forl-types stays the only raiser
// of 511 (forl-qty's `MeasureUnitId` and card ids).
text_id!(KeyToken, key_token);
text_id!(SiteUid, registry_token);
text_id!(RegionId, registry_token);
text_id!(TenantId, registry_token);
text_id!(WorldId, registry_token);
text_id!(VintageId, registry_token);
text_id!(ClockName, registry_token);
text_id!(CalendarRuleId, registry_token);
// The calendars of section 57.4 that M0 has rows for; a reporting or tax calendar joins with its own bead.
text_id!(CalendarId, |s: &str| matches!(s, "utc" | "rfs")
    || s.strip_prefix("site-local:").is_some_and(registry_token));
text_id!(SchemaId, registry_token);
text_id!(MocTriggerId, registry_token);
text_id!(ValuationPolicyRef, registry_token);
text_id!(TurnaroundId, registry_token);
text_id!(SeatId, registry_token);
text_id!(WallId, registry_token);
text_id!(LicenceObligationId, registry_token);
text_id!(SourceId, |s: &str| s
    .strip_prefix("SRC:")
    .and_then(|id| id.split_once('-'))
    .is_some_and(|(family, number)| !family.is_empty()
        && family.bytes().all(|b| b.is_ascii_uppercase())
        && digits(number)));
text_id!(UnitId, unit_id);
// Tank identities are distinct from process-unit identities even where the
// text is legal in both namespaces. Original tank numbering is preserved.
text_id!(TankId, |s: &str| s.split_once('/').is_some_and(
    |(site, local)| { registry_token(site) && local.strip_prefix("TK-").is_some_and(digits) }
));
// The grammar admits a registry key; a tankage segregation registry separately
// determines whether that key and the requested transfer pairing are known.
text_id!(SegClassId, registry_token);

// The movement ledger (section 20.5): a move of oil, its way through the valves, and the papers of a custody transfer.
text_id!(MovementId, path_token);
text_id!(LineupId, registry_token);
text_id!(TicketId, registry_token);
// Section 23.3's form: `PTY-000017`.
text_id!(PartyId, |s: &str| s
    .strip_prefix("PTY-")
    .is_some_and(|number| number.len() == 6 && digits(number)));
text_id!(TitlePointId, registry_token);
text_id!(CertificateId, registry_token);
// An act that only a person can do (`HA-CUSTODY-TICKET`, section 44.7). Its row is forl-registry's.
text_id!(HumanActId, registry_token);

// What a draw of a sealed world is keyed by (section 25.7): a series or a lot, a machine (`SITE-1/CDU-1/P-101A`), a way for
// it to fail, and an instrument.
text_id!(ItemId, path_token);
text_id!(EquipId, path_token);
text_id!(ModeId, registry_token);
text_id!(TagId, path_token);

// Who agreed on what (plan §29.2), and the index that a price names. Several crates name the same party and the same price.
text_id!(ContractId, |s: &str| s
    .strip_prefix("CTR-")
    .and_then(|rest| rest.rsplit_once('-'))
    .is_some_and(
        |(book, number)| registry_token(book) && digits(number)
    ));
text_id!(FactorId, registry_token);

// The external-system grammars in plan §50.2. Variable-width numeric IDs
// retain leading zeros exactly as supplied by the source.
text_id!(SecCik, |s: &str| s.len() == 10 && digits(s));
text_id!(EpaFrsRegistryId, |s: &str| s.len() == 12
    && s.starts_with("110")
    && digits(s));
text_id!(EpaGhgrpFacilityId, |s: &str| s.len() == 7
    && s.starts_with("100")
    && digits(s));
text_id!(PhmsaOpid, digits);
text_id!(EcccNpriId, digits);
text_id!(EiaSiteId, digits);

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct GradeToken(String);

/// `GradeToken::parse`'s typed refusal (P3R-R3 ruling 24; X1 codex #1): code 112, subcase `grade_token_bare_name`,
/// raiser forl-types, exit 3, and the offending text. Its metadata is fixed (only the text varies), and it is never
/// BD-031's `RefusalPayload`; `From<GradeTokenError> for IdError` and the catalogue adapter handle the conversion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GradeTokenError {
    input: String,
}

impl GradeTokenError {
    pub const CODE: u16 = 112;
    pub const SUBCASE: &'static str = "grade_token_bare_name";
    pub const RAISED_BY: &'static str = "forl-types";
    pub const EXIT: u8 = 3;

    pub const fn code(&self) -> u16 {
        Self::CODE
    }
    pub const fn subcase(&self) -> &'static str {
        Self::SUBCASE
    }
    pub const fn raised_by(&self) -> &'static str {
        Self::RAISED_BY
    }
    pub const fn exit_code(&self) -> u8 {
        Self::EXIT
    }
    pub fn input(&self) -> &str {
        &self.input
    }
    pub const fn fix(&self) -> &'static str {
        "name the grade as grade:<slug>"
    }
}

impl fmt::Display for GradeTokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FORL-REF-{:03} {}: invalid GradeToken {:?}",
            Self::CODE,
            Self::SUBCASE,
            self.input
        )
    }
}

impl std::error::Error for GradeTokenError {}

impl From<GradeTokenError> for IdError {
    fn from(error: GradeTokenError) -> Self {
        Self {
            kind: "GradeToken",
            input: error.input,
            code: GradeTokenError::CODE,
            subcase: GradeTokenError::SUBCASE,
            exit_code: GradeTokenError::EXIT,
        }
    }
}

impl GradeToken {
    pub fn parse(value: &str) -> Result<Self, GradeTokenError> {
        if value.strip_prefix("grade:").is_some_and(slug) {
            Ok(Self(value.to_owned()))
        } else {
            Err(GradeTokenError {
                input: value.to_owned(),
            })
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for GradeToken {
    type Err = GradeTokenError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl fmt::Display for GradeToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl GradeToken {
    pub fn encode(&self) -> Vec<u8> {
        encode_identifier("GradeToken", self.as_str())
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, IdDecodeError> {
        Self::parse(decode_identifier("GradeToken", bytes)?)
            .map_err(|e| IdDecodeError::Identifier(e.into()))
    }
}

impl CanonicalRecord for GradeToken {
    type Error = IdDecodeError;
    const SCHEMA: &'static str = ID_SCHEMA;
    fn encode(&self) -> Vec<u8> {
        Self::encode(self)
    }
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        Self::decode(bytes)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SeatScope {
    Site(SiteUid),
    Company,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WoCriticality {
    Routine,
    PsmMi,
    SafetyCritical,
    IndependentLayer,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rung {
    L0,
    L1,
    L2,
    L3,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorkUnits(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop {
    Budget,
    Cancelled,
}

pub trait WorkMeter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop>;
    fn remaining(&self) -> WorkUnits;
}

/// The kind is included in the bytes: two different identity types never acquire the same content identity merely
/// because their text happens to match. The existing text constructors and lexical rules remain unchanged.
const ID_SCHEMA: &str = "forl.id.v1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdDecodeError {
    Encoding(DecodeError),
    Identifier(IdError),
}

impl IdDecodeError {
    pub fn code(&self) -> u16 {
        match self {
            Self::Encoding(_) => 902,
            Self::Identifier(error) => error.code,
        }
    }
    pub fn subcase(&self) -> &'static str {
        match self {
            Self::Encoding(_) => DecodeError::SUBCASE,
            Self::Identifier(error) => error.subcase,
        }
    }
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Encoding(_) => 5,
            Self::Identifier(error) => error.exit_code,
        }
    }
    pub const fn raised_by(&self) -> &'static str {
        "forl-types"
    }
}

impl fmt::Display for IdDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encoding(error) => error.fmt(f),
            Self::Identifier(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for IdDecodeError {}
impl From<DecodeError> for IdDecodeError {
    fn from(error: DecodeError) -> Self {
        Self::Encoding(error)
    }
}

fn encode_identifier(kind: &'static str, text: &str) -> Vec<u8> {
    let mut record = Encoder::new();
    record.field(ID_SCHEMA.as_bytes());
    record.field(kind.as_bytes());
    record.field(text.as_bytes());
    record.into_bytes()
}

fn decode_identifier<'a>(kind: &'static str, bytes: &'a [u8]) -> Result<&'a str, IdDecodeError> {
    let mut record = Decoder::new(ID_SCHEMA, bytes);
    if record.text()? != ID_SCHEMA {
        return Err(record.error(DecodeErrorKind::UnknownVersion).into());
    }
    if record.text()? != kind {
        return Err(record.error(DecodeErrorKind::InvalidValue).into());
    }
    let value = record.text()?;
    record.finish()?;
    Ok(value)
}

fn fs_token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

fn semver(s: &str) -> bool {
    let (without_build, build) = s.split_once('+').map_or((s, None), |(a, b)| (a, Some(b)));
    let (core, pre) = without_build
        .split_once('-')
        .map_or((without_build, None), |(a, b)| (a, Some(b)));
    let parts: Vec<_> = core.split('.').collect();
    if parts.len() != 3
        || !parts
            .iter()
            .all(|n| digits(n) && (n.len() == 1 || !n.starts_with('0')))
    {
        return false;
    }
    let valid_parts = |value: &str, prerelease: bool| {
        value.split('.').all(|part| {
            !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && (!prerelease || !digits(part) || part.len() == 1 || !part.starts_with('0'))
        })
    };
    pre.is_none_or(|p| valid_parts(p, true)) && build.is_none_or(|b| valid_parts(b, false))
}

fn unit_card_id(s: &str) -> bool {
    if s.len() > 256 {
        return false;
    }
    let Some((name, version)) = s.strip_prefix("card:").and_then(|s| s.split_once('@')) else {
        return false;
    };
    let parts: Vec<_> = name.split(':').collect();
    parts.len() == 3
        && slug(parts[0])
        && matches!(parts[1], "l0" | "l1" | "l2" | "l3")
        && slug(parts[2])
        && semver(version)
}

fn passport_id(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("PP-SITE-") else {
        return false;
    };
    if rest.len() < 12 || !rest.is_ascii() || s.len() > 256 {
        return false;
    }
    let (site_number, rest) = rest.split_at(6);
    if !digits(site_number) {
        return false;
    }
    let Some(rest) = rest.strip_prefix('-') else {
        return false;
    };
    let Some((kind, rest)) = rest.split_once('-') else {
        return false;
    };
    let Some((number, name)) = rest.split_once('-') else {
        return false;
    };
    !kind.is_empty()
        && kind.as_bytes()[0].is_ascii_uppercase()
        && kind
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && digits(number)
        && !number.starts_with('0')
        && fs_token(name)
}

text_id!(DesignId, registry_token);
text_id!(SceFlagId, registry_token);
text_id!(ReferenceKind, fs_token);
// SpeciesId/FS identifier intersection, plan §54.2. These parse existing identities; they do not mint packs.
text_id!(SpeciesToken, fs_token);
text_id!(PackId, fs_token);
text_id!(PackIdText, fs_token);
text_id!(UnitCardId, unit_card_id);
text_id!(PassportId, passport_id);
text_id!(EpaEis, digits);
text_id!(EpaCamd, digits);
text_id!(EcccGhgrpId, |s: &str| s.len() == 6
    && s.strip_prefix("G1").is_some_and(digits));
text_id!(FercCid, |s: &str| s.len() == 7
    && s.strip_prefix('C').is_some_and(digits));
text_id!(QuebecSago, |s: &str| s.len() == 8 && digits(s));
// EPA ECHO's NPDES Permit ID definition: nine alphanumeric characters. Original spelling is never repaired.
// https://echo.epa.gov/help/loading-tool/water-pollution-search/water-pollution-search-help
text_id!(EpaNpdes, |s: &str| s.len() == 9
    && s.bytes()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()));

macro_rules! content_reference {
    ($name:ident, $key_type:ty, $key:ident, $schema:literal) => {
        /// A reference binds a validated name to asserted content identity; content verification is a separate step.
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct $name {
            pub $key: $key_type,
            pub digest: Digest32,
        }
        impl $name {
            pub fn encode(&self) -> Vec<u8> {
                let mut record = Encoder::new();
                record.field($schema.as_bytes());
                record.field(self.$key.as_str().as_bytes());
                record.field(self.digest.as_bytes());
                record.into_bytes()
            }
            pub fn decode(bytes: &[u8]) -> Result<Self, IdDecodeError> {
                let mut record = Decoder::new($schema, bytes);
                if record.text()? != $schema {
                    return Err(record.error(DecodeErrorKind::UnknownVersion).into());
                }
                let key = <$key_type>::parse(record.text()?).map_err(IdDecodeError::Identifier)?;
                let digest = Digest32::from_bytes(record.fixed()?);
                record.finish()?;
                Ok(Self { $key: key, digest })
            }
        }
        impl CanonicalRecord for $name {
            type Error = IdDecodeError;
            const SCHEMA: &'static str = $schema;
            fn encode(&self) -> Vec<u8> {
                Self::encode(self)
            }
            fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
                Self::decode(bytes)
            }
        }
    };
}

content_reference!(UnitCardRef, UnitCardId, id, "forl.unit-card-ref.v1");
content_reference!(DependencyRef, ReferenceKind, kind, "forl.dependency-ref.v1");
content_reference!(TransformRef, ReferenceKind, kind, "forl.transform-ref.v1");
