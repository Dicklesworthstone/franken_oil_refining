//! Strict string identifiers. Numeric inputs retain their wire type until
//! validation, so a spreadsheet number cannot accidentally acquire an ID.

use std::{fmt, str::FromStr};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum IdCell<'a> {
    Text(&'a str),
    Integer(i128),
    Float(f64),
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdError {
    pub kind: &'static str,
    pub input: String,
    pub code: u16,
    pub subcase: &'static str,
    pub exit_code: u8,
}

impl IdError {
    fn strict(kind: &'static str, value: IdCell<'_>) -> Self {
        let input = match value {
            IdCell::Text(text) => text.to_owned(),
            IdCell::Integer(n) => format!("integer({n})"),
            IdCell::Float(n) => format!("float({n})"),
            IdCell::Missing => "<missing>".into(),
        };
        Self { kind, input, code: 511, subcase: "strict_string_parse", exit_code: 5 }
    }
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FORL-REF-{:03} {}: invalid {} {:?}", self.code, self.subcase, self.kind, self.input)
    }
}

impl std::error::Error for IdError {}

// Opaque FORL registry keys are ASCII tokens. No padding, trimming or
// case folding is permitted because exact text participates in identity.
fn registry_token(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.ends_with(|c: char| c.is_ascii_alphanumeric())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(&b))
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn slug(s: &str) -> bool {
    s.split('-').all(|part| !part.is_empty()
        && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

fn unit_id(s: &str) -> bool {
    let Some((site, local)) = s.split_once('/') else { return false };
    let Some((kind, number)) = local.rsplit_once('-') else { return false };
    registry_token(site) && !kind.is_empty()
        && kind.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && digits(number)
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

            pub fn as_str(&self) -> &str { &self.0 }
        }

        impl FromStr for $name {
            type Err = IdError;
            fn from_str(s: &str) -> Result<Self, Self::Err> { Self::parse(s) }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.as_str()) }
        }
    };
}

text_id!(SiteUid, registry_token);
text_id!(RegionId, registry_token);
text_id!(TenantId, registry_token);
text_id!(WorldId, registry_token);
text_id!(VintageId, registry_token);
text_id!(ClockName, registry_token);
text_id!(CalendarRuleId, registry_token);
text_id!(SchemaId, registry_token);
text_id!(MocTriggerId, registry_token);
text_id!(ValuationPolicyRef, registry_token);
text_id!(TurnaroundId, registry_token);
text_id!(SeatId, registry_token);
text_id!(WallId, registry_token);
text_id!(LicenceObligationId, registry_token);
text_id!(SourceId, |s: &str| s.strip_prefix("SRC:")
    .and_then(|id| id.split_once('-'))
    .is_some_and(|(family, number)| !family.is_empty()
        && family.bytes().all(|b| b.is_ascii_uppercase()) && digits(number)));
text_id!(UnitId, unit_id);

// The external-system grammars in plan §50.2. Variable-width numeric IDs
// retain leading zeros exactly as supplied by the source.
text_id!(SecCik, |s: &str| s.len() == 10 && digits(s));
text_id!(EpaFrsRegistryId, |s: &str| s.len() == 12 && s.starts_with("110") && digits(s));
text_id!(EpaGhgrpFacilityId, |s: &str| s.len() == 7 && s.starts_with("100") && digits(s));
text_id!(PhmsaOpid, digits);
text_id!(EcccNpriId, digits);
text_id!(EiaSiteId, digits);

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct GradeToken(String);

impl GradeToken {
    pub fn parse(value: &str) -> Result<Self, IdError> {
        if value.strip_prefix("grade:").is_some_and(slug) {
            Ok(Self(value.to_owned()))
        } else {
            Err(IdError { kind: "GradeToken", input: value.to_owned(), code: 112,
                subcase: "grade_token_bare_name", exit_code: 3 })
        }
    }

    pub fn as_str(&self) -> &str { &self.0 }
}

impl FromStr for GradeToken {
    type Err = IdError;
    fn from_str(s: &str) -> Result<Self, Self::Err> { Self::parse(s) }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SeatScope { Site(SiteUid), Company }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WoCriticality { Routine, PsmMi, SafetyCritical, IndependentLayer }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rung { L0, L1, L2, L3 }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorkUnits(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop { Budget, Cancelled }

pub trait WorkMeter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop>;
    fn remaining(&self) -> WorkUnits;
}
