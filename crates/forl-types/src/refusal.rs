//! Validated, provisional refusal catalogue and immutable refusal records.
//!
//! This is the shared semantic core for typed failures. FixKind describes a
//! remedy template; the executable actions and dynamic arguments of the surface
//! payload in plan section 41.8 are owned by that later layer.

use crate::{CanonicalRecord, DecodeError, DecodeErrorKind, Decoder, Encoder};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    str::FromStr,
    sync::OnceLock,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RefusalCode(u16);

impl RefusalCode {
    pub fn new(value: u16) -> Result<Self, RegistryError> {
        if (100..=999).contains(&value) {
            Ok(Self(value))
        } else {
            Err(RegistryError::at(
                RegistryErrorKind::InvalidCode,
                value,
                "a refusal code has a family digit from 1 through 9",
            ))
        }
    }

    pub const fn value(self) -> u16 {
        self.0
    }
    pub const fn family(self) -> Family {
        match self.0 / 100 {
            1 => Family::Law,
            2 => Family::Evidence,
            3 => Family::Authority,
            4 => Family::Safety,
            5 => Family::Integrity,
            6 => Family::Verification,
            7 => Family::StudyLaw,
            8 => Family::Commercial,
            _ => Family::Substrate,
        }
    }
}

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FORL-REF-{:03}", self.0)
    }
}

impl FromStr for RefusalCode {
    type Err = RegistryError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let digits = value
            .strip_prefix("FORL-REF-")
            .filter(|s| s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()));
        let Some(digits) = digits else {
            return Err(RegistryError::new(
                RegistryErrorKind::InvalidCode,
                "expected FORL-REF- followed by three decimal digits",
            ));
        };
        Self::new(digits.parse().map_err(|_| {
            RegistryError::new(RegistryErrorKind::InvalidCode, "invalid refusal code")
        })?)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExitCode(u8);

impl ExitCode {
    /// Exit one is never emitted. Zero is valid for success, but no refusal row
    /// may use it: catalogue validation separately enforces the refusal rule.
    pub fn new(value: u8) -> Result<Self, RegistryError> {
        if value == 0 || (2..=9).contains(&value) {
            Ok(Self(value))
        } else {
            Err(RegistryError::new(
                RegistryErrorKind::InvalidExit,
                "exit must be zero or one of 2 through 9",
            ))
        }
    }
    pub const fn value(self) -> u8 {
        self.0
    }
}

impl fmt::Display for ExitCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Law,
    Evidence,
    Authority,
    Safety,
    Integrity,
    Verification,
    StudyLaw,
    Commercial,
    Substrate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalClass {
    Law,
    Evidence,
    Authority,
    Safety,
    Integrity,
    Inputs,
    Rights,
    Verification,
    StudyLaw,
    Commercial,
    Substrate,
}

impl RefusalClass {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Law => "law",
            Self::Evidence => "evidence",
            Self::Authority => "authority",
            Self::Safety => "safety",
            Self::Integrity => "integrity",
            Self::Inputs => "inputs",
            Self::Rights => "rights",
            Self::Verification => "verification",
            Self::StudyLaw => "study_law",
            Self::Commercial => "commercial",
            Self::Substrate => "substrate",
        }
    }
}

/// Registry remedy templates. ReplanAfter needs the winning move and instant;
// SourceBinaryInteraction needs a species pair. They intentionally carry no
/// fabricated identifiers: a surface action must bind those typed arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixKind {
    OpenReconCase,
    FixBasisMap,
    NarrowDomain,
    RaiseWorkBudget,
    SupplyInput { field: &'static str },
    Reanchor,
    RerunOnAdmittedCatalogue,
    UseAdmittedPin,
    ObtainGrant,
    HumanAct { act: &'static str },
    NarrowClaim { class: &'static str },
    AddMeasurement,
    DeclareIntegralPeriod,
    DeclarePrecedence,
    ResolveEffectFirst,
    RegisterStudy,
    ObtainRights,
    ReplanAfter,
    AttachAdmissibleClaimOrRemoveDecisiveness,
    ResolveOrAcknowledgeGap,
    RunSimulation,
    SourceBinaryInteraction,
    UseAttestedOsEntropy,
    None { why: &'static str },
}

impl FixKind {
    pub const fn key(self) -> &'static str {
        match self {
            Self::OpenReconCase => "open_recon_case",
            Self::FixBasisMap => "fix_basis_map",
            Self::NarrowDomain => "narrow_domain",
            Self::RaiseWorkBudget => "raise_work_budget",
            Self::SupplyInput { .. } => "supply_input",
            Self::Reanchor => "reanchor",
            Self::RerunOnAdmittedCatalogue => "rerun_on_admitted_catalogue",
            Self::UseAdmittedPin => "use_admitted_pin",
            Self::ObtainGrant => "obtain_grant",
            Self::HumanAct { .. } => "human_act",
            Self::NarrowClaim { .. } => "narrow_claim",
            Self::AddMeasurement => "add_measurement",
            Self::DeclareIntegralPeriod => "declare_integral_period",
            Self::DeclarePrecedence => "declare_precedence",
            Self::ResolveEffectFirst => "resolve_effect_first",
            Self::RegisterStudy => "register_study",
            Self::ObtainRights => "obtain_rights",
            Self::ReplanAfter => "replan_after",
            Self::AttachAdmissibleClaimOrRemoveDecisiveness => {
                "attach_admissible_claim_or_remove_decisiveness"
            }
            Self::ResolveOrAcknowledgeGap => "resolve_or_acknowledge_gap",
            Self::RunSimulation => "run_simulation",
            Self::SourceBinaryInteraction => "source_binary_interaction",
            Self::UseAttestedOsEntropy => "use_attested_os_entropy",
            Self::None { .. } => "none",
        }
    }

    pub const fn required_arguments(self) -> &'static [&'static str] {
        match self {
            Self::ReplanAfter => &["winner", "at"],
            Self::SourceBinaryInteraction => &["pair"],
            _ => &[],
        }
    }

    fn parameter(self) -> Option<&'static str> {
        match self {
            Self::SupplyInput { field } => Some(field),
            Self::HumanAct { act } => Some(act),
            Self::NarrowClaim { class } => Some(class),
            Self::None { why } => Some(why),
            _ => None,
        }
    }

    fn canonical(self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(self.key().as_bytes());
        if let Some(value) = self.parameter() {
            e.field(value.as_bytes());
        }
        e.into_bytes()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowStatus {
    Active,
    Proposed,
    Alias { of: u16 },
    Reserved,
    Retired,
    Unassigned,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalSubcase {
    pub key: &'static str,
    pub raised_by: Option<&'static [&'static str]>,
    pub exit: Option<u8>,
    pub fix: Option<FixKind>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalRow {
    pub code: u16,
    pub key: &'static str,
    pub class: RefusalClass,
    pub exit: u8,
    pub owner: &'static str,
    pub raised_by: &'static [&'static str],
    pub status: RowStatus,
    pub fix: FixKind,
    pub subcases: Vec<RefusalSubcase>,
    pub plan_text: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalAlias {
    pub source: &'static str,
    pub target: u16,
    pub subcase: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalTombstone {
    pub code: u16,
    pub status: RowStatus,
    pub reason: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryErrorKind {
    InvalidCode,
    InvalidExit,
    InvalidKey,
    InvalidOwner,
    InvalidFix,
    InvalidClass,
    InvalidStatus,
    InvalidAlias,
    InvalidReference,
    InvalidWhat,
    DuplicateCode,
    DuplicateKey,
    DuplicateSubcase,
    DuplicateAlias,
    UnknownCode,
    UnknownKey,
    UnknownSubcase,
    UnregisteredRaiser,
    NonEmittable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryError {
    pub kind: RegistryErrorKind,
    pub code: Option<u16>,
    pub detail: String,
}

impl RegistryError {
    pub(crate) fn new(kind: RegistryErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            code: None,
            detail: detail.into(),
        }
    }
    pub(crate) fn at(kind: RegistryErrorKind, code: u16, detail: impl Into<String>) -> Self {
        Self {
            kind,
            code: Some(code),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(code) = self.code {
            write!(
                f,
                "refusal registry {code}: {:?}: {}",
                self.kind, self.detail
            )
        } else {
            write!(f, "refusal registry {:?}: {}", self.kind, self.detail)
        }
    }
}
impl std::error::Error for RegistryError {}

/// An exact registry citation. Construction validates syntax; emission also
/// resolves the code and optional subcase against a validated catalogue.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegistryRef {
    code: RefusalCode,
    subcase: Option<String>,
}

impl RegistryRef {
    pub fn new(code: RefusalCode, subcase: Option<String>) -> Result<Self, RegistryError> {
        if subcase.as_deref().is_some_and(|s| !snake_key(s)) {
            return Err(RegistryError::at(
                RegistryErrorKind::InvalidReference,
                code.value(),
                "invalid registry subcase",
            ));
        }
        Ok(Self { code, subcase })
    }
    pub const fn code(&self) -> RefusalCode {
        self.code
    }
    pub fn subcase(&self) -> Option<&str> {
        self.subcase.as_deref()
    }
}

impl fmt::Display for RegistryRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "refusals.toml#{}", self.code.value())?;
        if let Some(subcase) = &self.subcase {
            write!(f, "/{subcase}")?;
        }
        Ok(())
    }
}

impl FromStr for RegistryRef {
    type Err = RegistryError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.len() > 512 {
            return Err(RegistryError::new(
                RegistryErrorKind::InvalidReference,
                "registry reference exceeds its canonical bound",
            ));
        }
        let rest = text.strip_prefix("refusals.toml#").ok_or_else(|| {
            RegistryError::new(
                RegistryErrorKind::InvalidReference,
                "expected refusals.toml# reference",
            )
        })?;
        let (digits, subcase) = match rest.split_once('/') {
            Some((code, subcase)) => (code, Some(subcase.to_owned())),
            None => (rest, None),
        };
        if digits.len() != 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(RegistryError::new(
                RegistryErrorKind::InvalidReference,
                "reference code must be three decimal digits",
            ));
        }
        let code = RefusalCode::new(digits.parse().map_err(|_| {
            RegistryError::new(
                RegistryErrorKind::InvalidReference,
                "invalid reference code",
            )
        })?)?;
        Self::new(code, subcase)
    }
}

pub(crate) fn snake_key(value: &str) -> bool {
    if value.len() > 256 {
        return false;
    }
    let mut bytes = value.bytes();
    if !bytes.next().is_some_and(|b| b.is_ascii_lowercase()) {
        return false;
    }
    let mut underscore = false;
    for b in bytes {
        if b == b'_' {
            if underscore {
                return false;
            }
            underscore = true;
        } else if b.is_ascii_lowercase() || b.is_ascii_digit() {
            underscore = false;
        } else {
            return false;
        }
    }
    !underscore
}

fn crate_name(value: &str) -> bool {
    if value.len() > 256 {
        return false;
    }
    if value == "xtask" {
        return true;
    }
    let Some(rest) = value.strip_prefix("forl-") else {
        return false;
    };
    !rest.is_empty()
        && !rest.starts_with('-')
        && !rest.ends_with('-')
        && !rest.contains("--")
        && rest
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn permanent_nonemittable(code: u16) -> Option<RowStatus> {
    match code {
        503 => Some(RowStatus::Unassigned),
        504 => Some(RowStatus::Reserved),
        507 => Some(RowStatus::Retired),
        604 => Some(RowStatus::Alias { of: 715 }),
        708 | 811 => Some(RowStatus::Alias { of: 510 }),
        _ => None,
    }
}

/// A row's exit in section 60.9: its family default or its listed exception. Kept here, separate from authored
/// row values, so a mistyped catalogue cannot bless its own exit. `xtask lint refusals` reads it too.
pub fn registered_base_exit(code: u16) -> Option<u8> {
    match code {
        502 => Some(6),
        506 | 511 => Some(5),
        508 | 509 | 512 | 513 | 514 => Some(7),
        510 => Some(3),
        701 | 702 => Some(2),
        703 | 704 | 802 | 813 | 852 => Some(7),
        709 | 717 => Some(6),
        710 => Some(4),
        712 | 718 => Some(8),
        901 | 911 | 918 | 933 | 954 | 956 => Some(8),
        902 | 912 | 913 | 916 | 917 | 924 | 927 => Some(5),
        903 | 935 | 951 | 952 | 955 => Some(4),
        904 | 915 | 934 | 953 => Some(6),
        905 => Some(9),
        914 => Some(7),
        919 => Some(2),
        921 | 922 | 923 | 925 | 926 | 931 | 932 | 941 | 942 | 943 | 944 | 957 => Some(3),
        100..=299 => Some(3),
        300..=499 => Some(7),
        500..=699 => Some(8),
        700..=899 => Some(3),
        _ => None,
    }
}

fn registered_subcase_exit(code: u16, key: &str, base: u8) -> u8 {
    match (code, key) {
        (306, "reservation_conflict") | (702, "same_tick_conflict") => 6,
        (704, "avoidability_witness_missing") => 3,
        _ => base,
    }
}

fn check_raisers(code: u16, raisers: &[&str]) -> Result<(), RegistryError> {
    if raisers.is_empty() {
        return Err(RegistryError::at(
            RegistryErrorKind::InvalidOwner,
            code,
            "raiser set is empty",
        ));
    }
    let mut seen = BTreeSet::new();
    for raiser in raisers {
        if !crate_name(raiser) || !seen.insert(*raiser) {
            return Err(RegistryError::at(
                RegistryErrorKind::InvalidOwner,
                code,
                format!("invalid or repeated raiser {raiser:?}"),
            ));
        }
    }
    Ok(())
}

fn check_fix(code: u16, fix: FixKind) -> Result<(), RegistryError> {
    if let Some(value) = fix.parameter() {
        if value.trim().is_empty()
            || value.contains('\0')
            || value.to_ascii_lowercase().contains("clamp")
        {
            return Err(RegistryError::at(
                RegistryErrorKind::InvalidFix,
                code,
                "remedy parameter is empty, invalid, or proposes a clamp",
            ));
        }
        if let FixKind::SupplyInput { field } = fix
            && !field.split('.').all(snake_key)
        {
            return Err(RegistryError::at(
                RegistryErrorKind::InvalidFix,
                code,
                "SupplyInput needs a typed field path",
            ));
        }
    }
    Ok(())
}

fn class_matches(code: RefusalCode, class: RefusalClass) -> bool {
    let expected = match code.value() {
        506 | 511 => RefusalClass::Inputs,
        508 | 509 | 512 | 513 | 514 => RefusalClass::Rights,
        510 => RefusalClass::Evidence,
        718 => RefusalClass::Verification,
        _ => match code.family() {
            Family::Law => RefusalClass::Law,
            Family::Evidence => RefusalClass::Evidence,
            Family::Authority => RefusalClass::Authority,
            Family::Safety => RefusalClass::Safety,
            Family::Integrity => RefusalClass::Integrity,
            Family::Verification => RefusalClass::Verification,
            Family::StudyLaw => RefusalClass::StudyLaw,
            Family::Commercial => RefusalClass::Commercial,
            Family::Substrate => RefusalClass::Substrate,
        },
    };
    class == expected
}

/// A validated catalogue owns its rows; callers cannot mutate validation results.
#[derive(Clone, Debug)]
pub struct RefusalCatalogue {
    rows: BTreeMap<u16, RefusalRow>,
    keys: BTreeMap<&'static str, u16>,
    subcases: BTreeMap<&'static str, u16>,
    aliases: BTreeMap<&'static str, RefusalAlias>,
    tombstones: BTreeMap<u16, RefusalTombstone>,
}

impl RefusalCatalogue {
    pub fn new(
        rows: Vec<RefusalRow>,
        aliases: Vec<RefusalAlias>,
        tombstones: Vec<RefusalTombstone>,
    ) -> Result<Self, RegistryError> {
        let mut result = Self {
            rows: BTreeMap::new(),
            keys: BTreeMap::new(),
            subcases: BTreeMap::new(),
            aliases: BTreeMap::new(),
            tombstones: BTreeMap::new(),
        };
        for row in rows {
            let code = RefusalCode::new(row.code)?;
            if result.rows.contains_key(&row.code) {
                return Err(RegistryError::at(
                    RegistryErrorKind::DuplicateCode,
                    row.code,
                    "duplicate row code",
                ));
            }
            if permanent_nonemittable(row.code).is_some()
                || !matches!(row.status, RowStatus::Active | RowStatus::Proposed)
            {
                return Err(RegistryError::at(
                    RegistryErrorKind::InvalidStatus,
                    row.code,
                    "reserved, retired and alias codes cannot be allocated as rows",
                ));
            }
            if !snake_key(row.key) {
                return Err(RegistryError::at(
                    RegistryErrorKind::InvalidKey,
                    row.code,
                    "row key is not canonical snake case",
                ));
            }
            if result.keys.insert(row.key, row.code).is_some() {
                return Err(RegistryError::at(
                    RegistryErrorKind::DuplicateKey,
                    row.code,
                    row.key,
                ));
            }
            if !class_matches(code, row.class) {
                return Err(RegistryError::at(
                    RegistryErrorKind::InvalidClass,
                    row.code,
                    "class does not belong to this family",
                ));
            }
            ExitCode::new(row.exit)?;
            if registered_base_exit(row.code) != Some(row.exit) {
                return Err(RegistryError::at(
                    RegistryErrorKind::InvalidExit,
                    row.code,
                    "base exit is not the family default or a registered exception",
                ));
            }
            check_raisers(row.code, row.raised_by)?;
            if row.raised_by.first().copied() != Some(row.owner) {
                return Err(RegistryError::at(
                    RegistryErrorKind::InvalidOwner,
                    row.code,
                    "registry owner must be the first raiser",
                ));
            }
            if row.plan_text.trim().is_empty() {
                return Err(RegistryError::at(
                    RegistryErrorKind::InvalidStatus,
                    row.code,
                    "row has no provenance",
                ));
            }
            check_fix(row.code, row.fix)?;
            for subcase in &row.subcases {
                if !snake_key(subcase.key) {
                    return Err(RegistryError::at(
                        RegistryErrorKind::InvalidKey,
                        row.code,
                        "subcase key is not canonical snake case",
                    ));
                }
                if result.subcases.insert(subcase.key, row.code).is_some() {
                    return Err(RegistryError::at(
                        RegistryErrorKind::DuplicateSubcase,
                        row.code,
                        subcase.key,
                    ));
                }
                if let Some(raisers) = subcase.raised_by {
                    check_raisers(row.code, raisers)?;
                }
                let exit = subcase.exit.unwrap_or(row.exit);
                ExitCode::new(exit)?;
                if exit != registered_subcase_exit(row.code, subcase.key, row.exit) {
                    return Err(RegistryError::at(
                        RegistryErrorKind::InvalidExit,
                        row.code,
                        format!("unregistered exit override for {}", subcase.key),
                    ));
                }
                if let Some(fix) = subcase.fix {
                    check_fix(row.code, fix)?;
                }
            }
            result.rows.insert(row.code, row);
        }
        if let Some(key) = result
            .keys
            .keys()
            .find(|key| result.subcases.contains_key(**key))
        {
            return Err(RegistryError::new(
                RegistryErrorKind::DuplicateKey,
                format!("row and subcase share key {key}"),
            ));
        }
        for tombstone in tombstones {
            RefusalCode::new(tombstone.code)?;
            if !matches!(
                tombstone.status,
                RowStatus::Reserved | RowStatus::Retired | RowStatus::Unassigned
            ) || tombstone.reason.trim().is_empty()
                || permanent_nonemittable(tombstone.code).is_some_and(|s| s != tombstone.status)
            {
                return Err(RegistryError::at(
                    RegistryErrorKind::InvalidStatus,
                    tombstone.code,
                    "invalid tombstone",
                ));
            }
            if result.rows.contains_key(&tombstone.code)
                || result
                    .tombstones
                    .insert(tombstone.code, tombstone.clone())
                    .is_some()
            {
                return Err(RegistryError::at(
                    RegistryErrorKind::DuplicateCode,
                    tombstone.code,
                    "code appears more than once",
                ));
            }
        }
        for alias in aliases {
            if alias.source.is_empty()
                || alias.source.trim() != alias.source
                || alias
                    .source
                    .bytes()
                    .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
            {
                return Err(RegistryError::new(
                    RegistryErrorKind::InvalidAlias,
                    "empty or noncanonical alias source",
                ));
            }
            let row = result.rows.get(&alias.target).ok_or_else(|| {
                RegistryError::at(
                    RegistryErrorKind::InvalidAlias,
                    alias.target,
                    "alias target is not an allocated row",
                )
            })?;
            if alias
                .subcase
                .is_some_and(|key| !row.subcases.iter().any(|s| s.key == key))
            {
                return Err(RegistryError::at(
                    RegistryErrorKind::InvalidAlias,
                    alias.target,
                    "alias targets an absent subcase",
                ));
            }
            if alias.source.starts_with("FORL-REF-") {
                let source: RefusalCode = alias.source.parse()?;
                if result.rows.contains_key(&source.value())
                    || result.tombstones.contains_key(&source.value())
                {
                    return Err(RegistryError::at(
                        RegistryErrorKind::InvalidAlias,
                        source.value(),
                        "alias source is already a row or tombstone",
                    ));
                }
                if let Some(status) = permanent_nonemittable(source.value())
                    && (status != (RowStatus::Alias { of: alias.target })
                        || (source.value() == 811 && alias.subcase != Some("rule_edition"))
                        || (matches!(source.value(), 604 | 708) && alias.subcase.is_some()))
                {
                    return Err(RegistryError::at(
                        RegistryErrorKind::InvalidAlias,
                        source.value(),
                        "permanent alias mapping cannot change",
                    ));
                }
            }
            if result.keys.contains_key(alias.source) || result.subcases.contains_key(alias.source)
            {
                return Err(RegistryError::new(
                    RegistryErrorKind::DuplicateAlias,
                    "alias shadows an allocated key",
                ));
            }
            if result.aliases.insert(alias.source, alias.clone()).is_some() {
                return Err(RegistryError::new(
                    RegistryErrorKind::DuplicateAlias,
                    alias.source,
                ));
            }
        }
        Ok(result)
    }

    pub fn rows(&self) -> impl Iterator<Item = &RefusalRow> {
        self.rows.values()
    }
    pub fn row(&self, code: u16) -> Option<&RefusalRow> {
        self.rows.get(&code)
    }
    pub fn aliases(&self) -> impl Iterator<Item = &RefusalAlias> {
        self.aliases.values()
    }
    pub fn tombstones(&self) -> impl Iterator<Item = &RefusalTombstone> {
        self.tombstones.values()
    }

    /// Compatibility lookup only. Normal emission never uses an alias code.
    pub fn canonical_alias(&self, source: &str) -> Option<(RefusalCode, Option<&'static str>)> {
        self.aliases
            .get(source)
            .map(|a| (RefusalCode(a.target), a.subcase))
    }

    pub fn resolve_key(
        &self,
        key: &str,
        raised_by: &str,
        what: String,
    ) -> Result<Refusal, RegistryError> {
        if !snake_key(key) {
            return Err(RegistryError::new(
                RegistryErrorKind::UnknownKey,
                "emission key is not canonical snake case within 256 bytes",
            ));
        }
        if let Some(code) = self.keys.get(key) {
            self.resolve(*code, None, raised_by, what)
        } else if let Some(code) = self.subcases.get(key) {
            self.resolve(*code, Some(key), raised_by, what)
        } else {
            Err(RegistryError::new(
                RegistryErrorKind::UnknownKey,
                format!("unregistered emission key {key:?}"),
            ))
        }
    }

    /// The row a refusal with this code is emitted under: an allocated row that is active or proposed, and not
    /// an alias, a tombstone or a permanently unassigned or reserved code.
    pub(crate) fn emittable_row(&self, code: RefusalCode) -> Result<&RefusalRow, RegistryError> {
        if permanent_nonemittable(code.value()).is_some()
            || self.tombstones.contains_key(&code.value())
            || self.aliases.contains_key(code.to_string().as_str())
        {
            return Err(RegistryError::at(
                RegistryErrorKind::NonEmittable,
                code.value(),
                "alias, reserved, retired or unassigned code cannot be emitted",
            ));
        }
        let row = self.rows.get(&code.value()).ok_or_else(|| {
            RegistryError::at(
                RegistryErrorKind::UnknownCode,
                code.value(),
                "unregistered refusal code",
            )
        })?;
        if !matches!(row.status, RowStatus::Active | RowStatus::Proposed) {
            return Err(RegistryError::at(
                RegistryErrorKind::NonEmittable,
                code.value(),
                "only active or proposed allocated rows can be emitted",
            ));
        }
        Ok(row)
    }

    pub fn resolve(
        &self,
        code: u16,
        subcase: Option<&str>,
        raised_by: &str,
        what: String,
    ) -> Result<Refusal, RegistryError> {
        let code = RefusalCode::new(code)?;
        if subcase.is_some_and(|key| !snake_key(key)) {
            return Err(RegistryError::at(
                RegistryErrorKind::UnknownSubcase,
                code.value(),
                "subcase is not canonical snake case within 256 bytes",
            ));
        }
        if !crate_name(raised_by) {
            return Err(RegistryError::at(
                RegistryErrorKind::UnregisteredRaiser,
                code.value(),
                "raiser is not a canonical crate name within 256 bytes",
            ));
        }
        let row = self.emittable_row(code)?;
        let detail = match subcase {
            None => None,
            Some(key) => Some(row.subcases.iter().find(|s| s.key == key).ok_or_else(|| {
                RegistryError::at(
                    RegistryErrorKind::UnknownSubcase,
                    code.value(),
                    format!("unregistered subcase {key:?}"),
                )
            })?),
        };
        let raisers = detail.and_then(|s| s.raised_by).unwrap_or(row.raised_by);
        let raiser = raisers
            .iter()
            .copied()
            .find(|raiser| *raiser == raised_by)
            .ok_or_else(|| {
                RegistryError::at(
                    RegistryErrorKind::UnregisteredRaiser,
                    code.value(),
                    format!("{raised_by:?} is not registered for this row/subcase"),
                )
            })?;
        if what.trim().is_empty() || what.len() > 1024 * 1024 || what.contains('\0') {
            return Err(RegistryError::at(
                RegistryErrorKind::InvalidWhat,
                code.value(),
                "diagnostic must be nonempty, NUL-free, and at most 1 MiB",
            ));
        }
        let subcase = detail.map(|s| s.key);
        Ok(Refusal {
            code,
            key: row.key,
            subcase,
            class: row.class,
            exit: ExitCode(detail.and_then(|s| s.exit).unwrap_or(row.exit)),
            owner: row.owner,
            raised_by: raiser,
            fix: detail.and_then(|s| s.fix).unwrap_or(row.fix),
            what,
            registry_ref: RegistryRef::new(code, subcase.map(str::to_owned))?,
        })
    }
}

static BUILTIN_CATALOGUE: OnceLock<Result<RefusalCatalogue, RegistryError>> = OnceLock::new();

pub fn refusal_catalogue() -> Result<&'static RefusalCatalogue, RegistryError> {
    BUILTIN_CATALOGUE
        .get_or_init(|| {
            use crate::refusal_catalogue_generated::{
                generated_aliases, generated_rows, generated_tombstones,
            };
            RefusalCatalogue::new(
                generated_rows(),
                generated_aliases(),
                generated_tombstones(),
            )
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// An emitted refusal is immutable and always has a registered raiser, resolved
/// subcase, exit and remedy. Catalogue validation is separate from phase
/// qualification: this provisional record grants no operational authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    code: RefusalCode,
    key: &'static str,
    subcase: Option<&'static str>,
    class: RefusalClass,
    exit: ExitCode,
    owner: &'static str,
    raised_by: &'static str,
    fix: FixKind,
    what: String,
    registry_ref: RegistryRef,
}

impl Refusal {
    pub fn new(
        code: u16,
        subcase: Option<&str>,
        raised_by: &str,
        what: String,
    ) -> Result<Self, RegistryError> {
        refusal_catalogue()?.resolve(code, subcase, raised_by, what)
    }

    pub const fn code(&self) -> RefusalCode {
        self.code
    }
    pub const fn key(&self) -> &'static str {
        self.key
    }
    pub const fn subcase(&self) -> Option<&'static str> {
        self.subcase
    }
    pub const fn class(&self) -> RefusalClass {
        self.class
    }
    pub const fn exit(&self) -> ExitCode {
        self.exit
    }
    pub const fn owner(&self) -> &'static str {
        self.owner
    }
    pub const fn raised_by(&self) -> &'static str {
        self.raised_by
    }
    pub const fn fix(&self) -> &FixKind {
        &self.fix
    }
    pub fn what(&self) -> &str {
        &self.what
    }
    pub const fn registry_ref(&self) -> &RegistryRef {
        &self.registry_ref
    }

    /// Canonical bytes carry resolved metadata, so a reader also checks that
    /// its catalogue agrees with the writer on the exit, remedy and raiser.
    pub fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(&[1]);
        e.field(&self.code.value().to_le_bytes());
        e.field(self.key.as_bytes());
        e.field(self.class.key().as_bytes());
        match self.subcase {
            None => e.field(&[0]),
            Some(key) => {
                e.field(&[1]);
                e.field(key.as_bytes());
            }
        }
        e.field(&[self.exit.value()]);
        e.field(self.owner.as_bytes());
        e.field(self.raised_by.as_bytes());
        e.field(&self.fix.canonical());
        e.field(self.what.as_bytes());
        e.field(self.registry_ref.to_string().as_bytes());
        e.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, RefusalDecodeError> {
        let mut d = Decoder::new(Self::SCHEMA, bytes);
        if d.fixed::<1>()? != [1] {
            return Err(d.error(DecodeErrorKind::UnknownVersion).into());
        }
        let code = u16::from_le_bytes(d.fixed()?);
        let key = d.text()?;
        let class = d.text()?;
        let subcase = match d.fixed::<1>()? {
            [0] => None,
            [1] => Some(d.text()?),
            _ => return Err(d.error(DecodeErrorKind::InvalidValue).into()),
        };
        let exit = d.fixed::<1>()?[0];
        let owner = d.text()?;
        let raised_by = d.text()?;
        let fix = d.field()?;
        let what = d.text()?;
        let registry_ref = d.text()?;
        // Do not allocate an attacker-supplied unbounded diagnostic before the
        // semantic size guard in the constructor can run.
        if what.len() > 1024 * 1024 {
            return Err(d.error(DecodeErrorKind::InvalidValue).into());
        }
        let value = Self::new(code, subcase, raised_by, what.to_owned())
            .map_err(RefusalDecodeError::Registry)?;
        if key != value.key
            || class != value.class.key()
            || exit != value.exit.value()
            || owner != value.owner
            || fix != value.fix.canonical()
            || registry_ref != value.registry_ref.to_string()
        {
            return Err(d.error(DecodeErrorKind::InvalidValue).into());
        }
        d.finish()?;
        Ok(value)
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code)?;
        if let Some(subcase) = self.subcase {
            write!(f, "/{subcase}")?;
        }
        write!(f, " {}: {}", self.key, self.what)
    }
}
impl std::error::Error for Refusal {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalDecodeError {
    Codec(DecodeError),
    Registry(RegistryError),
}

impl From<DecodeError> for RefusalDecodeError {
    fn from(error: DecodeError) -> Self {
        Self::Codec(error)
    }
}
impl fmt::Display for RefusalDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Codec(error) => error.fmt(f),
            Self::Registry(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for RefusalDecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Codec(error) => error,
            Self::Registry(error) => error,
        })
    }
}
impl CanonicalRecord for Refusal {
    type Error = RefusalDecodeError;
    const SCHEMA: &'static str = "forl.refusal_core.v1";
    fn encode(&self) -> Vec<u8> {
        Refusal::encode(self)
    }
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        Refusal::decode(bytes)
    }
}
