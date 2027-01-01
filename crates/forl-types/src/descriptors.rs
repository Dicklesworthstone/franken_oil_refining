//! Shared S0 identity and evidence descriptors (BD-029; plan §61.5).
//!
//! Encoding a descriptor proves neither its provenance nor the claim it describes. Determinism qualification,
//! equipment-register validation and publication decisions remain with their domain owners. These schemas are
//! provisional under ADR-017, and use the existing ordered, length-delimited codec without changing its format.

use crate::{
    CanonicalRecord, DecodeError, DecodeErrorKind, Decoder, DependencyRef, Digest32, Encoder,
    IdDecodeError, IdError, RightsLabel, Rung, SceFlagId, SeatId, SeatScope, SiteUid, Stop,
    TransformRef, WoCriticality, WorkUnits,
};
use std::{collections::BTreeSet, fmt, str::FromStr};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DescriptorDecodeError {
    Encoding(DecodeError),
    Identifier(IdError),
    Reference(IdDecodeError),
}

impl DescriptorDecodeError {
    pub fn code(&self) -> u16 {
        match self {
            Self::Encoding(_) => 902,
            Self::Identifier(e) => e.code,
            Self::Reference(e) => e.code(),
        }
    }
    pub fn subcase(&self) -> &'static str {
        match self {
            Self::Encoding(_) => DecodeError::SUBCASE,
            Self::Identifier(e) => e.subcase,
            Self::Reference(e) => e.subcase(),
        }
    }
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Encoding(_) => 5,
            Self::Identifier(e) => e.exit_code,
            Self::Reference(e) => e.exit_code(),
        }
    }
    pub const fn raised_by(&self) -> &'static str {
        "forl-types"
    }
}
impl fmt::Display for DescriptorDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encoding(e) => e.fmt(f),
            Self::Identifier(e) => e.fmt(f),
            Self::Reference(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for DescriptorDecodeError {}
impl From<DecodeError> for DescriptorDecodeError {
    fn from(error: DecodeError) -> Self {
        Self::Encoding(error)
    }
}
impl From<IdDecodeError> for DescriptorDecodeError {
    fn from(error: IdDecodeError) -> Self {
        Self::Reference(error)
    }
}

fn encoder(schema: &'static str) -> Encoder {
    let mut record = Encoder::new();
    record.field(schema.as_bytes());
    record
}
fn decoder<'a>(
    schema: &'static str,
    bytes: &'a [u8],
) -> Result<Decoder<'a>, DescriptorDecodeError> {
    let mut record = Decoder::new(schema, bytes);
    if record.text()? != schema {
        return Err(record.error(DecodeErrorKind::UnknownVersion).into());
    }
    Ok(record)
}
fn read_bool(record: &mut Decoder<'_>) -> Result<bool, DescriptorDecodeError> {
    match record.fixed::<1>()?[0] {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(record.error(DecodeErrorKind::InvalidValue).into()),
    }
}
fn encode_set<'a>(items: impl Iterator<Item = &'a str>) -> Vec<u8> {
    let mut fields = Encoder::new();
    for item in items {
        fields.field(item.as_bytes());
    }
    fields.into_bytes()
}
fn decode_set<T: FromStr<Err = IdError> + Ord>(
    schema: &'static str,
    bytes: &[u8],
) -> Result<BTreeSet<T>, DescriptorDecodeError> {
    let mut values = BTreeSet::new();
    let mut fields = Decoder::new(schema, bytes);
    while !fields.is_empty() {
        let value: T = fields
            .text()?
            .parse()
            .map_err(DescriptorDecodeError::Identifier)?;
        if values.last().is_some_and(|last| last >= &value) {
            return Err(fields.error(DecodeErrorKind::InvalidValue).into());
        }
        values.insert(value);
    }
    Ok(values)
}

macro_rules! record_adapter {
    ($name:ident, $schema:literal) => {
        impl CanonicalRecord for $name {
            type Error = DescriptorDecodeError;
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

macro_rules! enum_codec {
    ($name:ident, $schema:literal, { $($variant:ident = $tag:literal),+ $(,)? }) => {
        impl $name {
            pub fn encode(&self) -> Vec<u8> {
                let mut record = encoder($schema);
                record.field(&[match self { $(Self::$variant => $tag),+ }]);
                record.into_bytes()
            }
            pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
                let mut record = decoder($schema, bytes)?;
                let value = match record.fixed::<1>()?[0] {
                    $($tag => Self::$variant,)+
                    _ => return Err(record.error(DecodeErrorKind::InvalidValue).into()),
                };
                record.finish()?;
                Ok(value)
            }
        }
        record_adapter!($name, $schema);
    };
}
macro_rules! plain_enum {
    ($name:ident, $schema:literal, { $($variant:ident = $tag:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum $name { $($variant),+ }
        enum_codec!($name, $schema, { $($variant = $tag),+ });
    };
}

// Existing API types gain serialization; their definitions and constructors stay in ids.rs.
enum_codec!(Rung, "forl.rung.v1", { L0 = 0, L1 = 1, L2 = 2, L3 = 3 });
enum_codec!(WoCriticality, "forl.wo-criticality.v1", { Routine = 0, PsmMi = 1, SafetyCritical = 2, IndependentLayer = 3 });
enum_codec!(Stop, "forl.stop.v1", { Budget = 0, Cancelled = 1 });
plain_enum!(DeterminismClass, "forl.determinism-class.v1", {
    C0ExactCrossIsa = 0, C1SameIsaWorkerInv = 1, C2FixedSchedule = 2, C3Statistical = 3, C4Uncontrolled = 4,
});
plain_enum!(HostScope, "forl.host-scope.v1", { OneHost = 0, SameIsa = 1, CrossIsa = 2 });
plain_enum!(EncodingDeterminism, "forl.encoding-determinism.v1", { CanonicalBytes = 0, CanonicalUpToOrder = 1, Unspecified = 2 });
plain_enum!(LaneTag, "forl.lane-tag.v1", { PublicObserved = 0, ArchetypeSimulated = 1, SyntheticTruth = 2, PilotObserved = 3 });
plain_enum!(KeyClass, "forl.key-class.v1", { NonDurableDev = 0, Durable = 1 });

impl HostScope {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OneHost => "OneHost",
            Self::SameIsa => "SameIsa",
            Self::CrossIsa => "CrossIsa",
        }
    }
}

impl Ord for HostScope {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let rank = |scope: &Self| match scope {
            Self::OneHost => 0u8,
            Self::SameIsa => 1,
            Self::CrossIsa => 2,
        };
        rank(self).cmp(&rank(other))
    }
}
impl PartialOrd for HostScope {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl SeatScope {
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.seat-scope.v1");
        match self {
            Self::Site(site) => {
                record.field(&[0]);
                record.field(site.as_str().as_bytes());
            }
            Self::Company => record.field(&[1]),
        }
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.seat-scope.v1", bytes)?;
        let value = match record.fixed::<1>()?[0] {
            0 => Self::Site(
                SiteUid::parse(record.text()?).map_err(DescriptorDecodeError::Identifier)?,
            ),
            1 => Self::Company,
            _ => return Err(record.error(DecodeErrorKind::InvalidValue).into()),
        };
        record.finish()?;
        Ok(value)
    }
}
record_adapter!(SeatScope, "forl.seat-scope.v1");

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AccessClass {
    Actor,
    SeatRestricted(BTreeSet<SeatId>),
    CriticOnly,
    EvaluationOnly,
    Auditor,
}
impl AccessClass {
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.access-class.v1");
        match self {
            Self::Actor => record.field(&[0]),
            Self::SeatRestricted(seats) => {
                record.field(&[1]);
                record.field(&encode_set(seats.iter().map(SeatId::as_str)));
            }
            Self::CriticOnly => record.field(&[2]),
            Self::EvaluationOnly => record.field(&[3]),
            Self::Auditor => record.field(&[4]),
        }
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.access-class.v1", bytes)?;
        let value = match record.fixed::<1>()?[0] {
            0 => Self::Actor,
            1 => Self::SeatRestricted(decode_set("forl.access-class.v1", record.field()?)?),
            2 => Self::CriticOnly,
            3 => Self::EvaluationOnly,
            4 => Self::Auditor,
            _ => return Err(record.error(DecodeErrorKind::InvalidValue).into()),
        };
        record.finish()?;
        Ok(value)
    }
}
record_adapter!(AccessClass, "forl.access-class.v1");

/// Provisional set representation. Its membership and provenance must be supplied by the verified MI/RBI or world
/// equipment register, never inferred from an agent's declaration. An empty set grants no permission.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SceFlags(BTreeSet<SceFlagId>);
impl SceFlags {
    pub fn new(flags: BTreeSet<SceFlagId>) -> Self {
        Self(flags)
    }
    pub fn flags(&self) -> &BTreeSet<SceFlagId> {
        &self.0
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.sce-flags.v1");
        record.field(&encode_set(self.0.iter().map(SceFlagId::as_str)));
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.sce-flags.v1", bytes)?;
        let flags = decode_set("forl.sce-flags.v1", record.field()?)?;
        record.finish()?;
        Ok(Self(flags))
    }
}
record_adapter!(SceFlags, "forl.sce-flags.v1");

impl WorkUnits {
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.work-units.v1");
        record.field(&self.0.to_le_bytes());
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.work-units.v1", bytes)?;
        let value = u64::from_le_bytes(record.fixed()?);
        record.finish()?;
        Ok(Self(value))
    }
}
record_adapter!(WorkUnits, "forl.work-units.v1");

/// Guard-level result only; a pass does not authorize publication or satisfy source-use grants.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuardVerdict {
    Pass,
    Refused { reason: String },
}
/// Provisional object-safe S0 adapter. The guard owns its context and observed-presentation checks; the source layer
/// separately resolves licences and grants. No K-layer or runtime type appears in this interface.
pub trait GuardCheck {
    fn check(&self, lane: LaneTag, rights: &RightsLabel) -> GuardVerdict;
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct False;
impl False {
    const fn value(self) -> bool {
        false
    }
}

/// Hard-false disclosure flags; no setter, Boolean constructor or decoding path can create authorization.
///
/// ```compile_fail
/// use forl_types::NoAuthorityFlags;
/// let _ = NoAuthorityFlags::new(true);
/// ```
/// ```compile_fail
/// use forl_types::NoAuthorityFlags;
/// let mut flags = NoAuthorityFlags::new();
/// flags.execution_authorized = true;
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NoAuthorityFlags {
    execution_authorized: False,
    regulatory_compliance_claim: False,
    product_release_authorized: False,
    mechanical_integrity_signoff: False,
    moc_approved: False,
}
impl NoAuthorityFlags {
    pub const fn new() -> Self {
        Self {
            execution_authorized: False,
            regulatory_compliance_claim: False,
            product_release_authorized: False,
            mechanical_integrity_signoff: False,
            moc_approved: False,
        }
    }
    pub const fn execution_authorized(&self) -> bool {
        self.execution_authorized.value()
    }
    pub const fn regulatory_compliance_claim(&self) -> bool {
        self.regulatory_compliance_claim.value()
    }
    pub const fn product_release_authorized(&self) -> bool {
        self.product_release_authorized.value()
    }
    pub const fn mechanical_integrity_signoff(&self) -> bool {
        self.mechanical_integrity_signoff.value()
    }
    pub const fn moc_approved(&self) -> bool {
        self.moc_approved.value()
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.no-authority.v1");
        for _ in 0..5 {
            record.field(&[0]);
        }
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.no-authority.v1", bytes)?;
        for _ in 0..5 {
            if read_bool(&mut record)? {
                return Err(record.error(DecodeErrorKind::InvalidValue).into());
            }
        }
        record.finish()?;
        Ok(Self::new())
    }
}
record_adapter!(NoAuthorityFlags, "forl.no-authority.v1");

/// `name=false` for each flag, for programs that print text. Nobody else writes the names (INV-WAR-1).
impl fmt::Display for NoAuthorityFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "execution_authorized={} ", self.execution_authorized())?;
        write!(
            f,
            "regulatory_compliance_claim={} ",
            self.regulatory_compliance_claim()
        )?;
        write!(
            f,
            "product_release_authorized={} ",
            self.product_release_authorized()
        )?;
        write!(
            f,
            "mechanical_integrity_signoff={} ",
            self.mechanical_integrity_signoff()
        )?;
        write!(f, "moc_approved={}", self.moc_approved())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorkerCountError;
impl fmt::Display for WorkerCountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a tested worker count must be positive")
    }
}
impl std::error::Error for WorkerCountError {}

/// Tested worker counts are private, sorted and unique. An empty set records "untested" without qualifying it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkerInvariance {
    tested: Vec<u16>,
    pub batch_shuffled: bool,
    pub resumed: bool,
    pub stale_worker_lost: bool,
}
impl WorkerInvariance {
    pub fn new(
        mut tested: Vec<u16>,
        batch_shuffled: bool,
        resumed: bool,
        stale_worker_lost: bool,
    ) -> Result<Self, WorkerCountError> {
        if tested.contains(&0) {
            return Err(WorkerCountError);
        }
        tested.sort_unstable();
        tested.dedup();
        Ok(Self {
            tested,
            batch_shuffled,
            resumed,
            stale_worker_lost,
        })
    }
    pub fn tested(&self) -> &[u16] {
        &self.tested
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.worker-invariance.v1");
        let mut counts = Encoder::new();
        for count in &self.tested {
            counts.field(&count.to_le_bytes());
        }
        record.field(&counts.into_bytes());
        for flag in [self.batch_shuffled, self.resumed, self.stale_worker_lost] {
            record.field(&[u8::from(flag)]);
        }
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.worker-invariance.v1", bytes)?;
        let mut counts = Decoder::new("forl.worker-invariance.v1", record.field()?);
        let mut tested = Vec::new();
        while !counts.is_empty() {
            let count = u16::from_le_bytes(counts.fixed()?);
            if count == 0 || tested.last().is_some_and(|last| *last >= count) {
                return Err(counts.error(DecodeErrorKind::InvalidValue).into());
            }
            tested.push(count);
        }
        let value = Self {
            tested,
            batch_shuffled: read_bool(&mut record)?,
            resumed: read_bool(&mut record)?,
            stale_worker_lost: read_bool(&mut record)?,
        };
        record.finish()?;
        Ok(value)
    }
}
record_adapter!(WorkerInvariance, "forl.worker-invariance.v1");

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeterminismClaim {
    pub class: DeterminismClass,
    pub host: HostScope,
    pub workers: WorkerInvariance,
    pub weakest: DependencyRef,
    pub denominator: u32,
}
impl DeterminismClaim {
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.determinism-claim.v1");
        for bytes in [
            self.class.encode(),
            self.host.encode(),
            self.workers.encode(),
            self.weakest.encode(),
        ] {
            record.field(&bytes);
        }
        record.field(&self.denominator.to_le_bytes());
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.determinism-claim.v1", bytes)?;
        let value = Self {
            class: DeterminismClass::decode(record.field()?)?,
            host: HostScope::decode(record.field()?)?,
            workers: WorkerInvariance::decode(record.field()?)?,
            weakest: DependencyRef::decode(record.field()?)?,
            denominator: u32::from_le_bytes(record.fixed()?),
        };
        record.finish()?;
        Ok(value)
    }
}
record_adapter!(DeterminismClaim, "forl.determinism-claim.v1");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputationDeterminism {
    ExactRational,
    CertifiedInterval,
    Float(DeterminismClass),
}
impl ComputationDeterminism {
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.computation-determinism.v1");
        match self {
            Self::ExactRational => record.field(&[0]),
            Self::CertifiedInterval => record.field(&[1]),
            Self::Float(class) => {
                record.field(&[2]);
                record.field(&class.encode());
            }
        }
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.computation-determinism.v1", bytes)?;
        let value = match record.fixed::<1>()?[0] {
            0 => Self::ExactRational,
            1 => Self::CertifiedInterval,
            2 => Self::Float(DeterminismClass::decode(record.field()?)?),
            _ => return Err(record.error(DecodeErrorKind::InvalidValue).into()),
        };
        record.finish()?;
        Ok(value)
    }
}
record_adapter!(ComputationDeterminism, "forl.computation-determinism.v1");

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RegenerationScope {
    CrossIsa { quantizer_proof: Digest32 },
    SameIsa,
    OneHost,
}
impl RegenerationScope {
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.regeneration-scope.v1");
        match self {
            Self::CrossIsa { quantizer_proof } => {
                record.field(&[0]);
                record.field(quantizer_proof.as_bytes());
            }
            Self::SameIsa => record.field(&[1]),
            Self::OneHost => record.field(&[2]),
        }
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.regeneration-scope.v1", bytes)?;
        let value = match record.fixed::<1>()?[0] {
            0 => Self::CrossIsa {
                quantizer_proof: Digest32::from_bytes(record.fixed()?),
            },
            1 => Self::SameIsa,
            2 => Self::OneHost,
            _ => return Err(record.error(DecodeErrorKind::InvalidValue).into()),
        };
        record.finish()?;
        Ok(value)
    }
}
record_adapter!(RegenerationScope, "forl.regeneration-scope.v1");

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplayInputScope {
    pub frozen_inputs: Vec<Digest32>,
    pub transforms: Vec<TransformRef>,
    /// `None` is encoded as an absent optional field, never an implicit regeneration claim.
    pub regenerates_from: Option<RegenerationScope>,
}
impl ReplayInputScope {
    pub fn encode(&self) -> Vec<u8> {
        let mut record = encoder("forl.replay-input-scope.v1");
        let mut inputs = Encoder::new();
        for input in &self.frozen_inputs {
            inputs.field(input.as_bytes());
        }
        record.field(&inputs.into_bytes());
        let mut transforms = Encoder::new();
        for transform in &self.transforms {
            transforms.field(&transform.encode());
        }
        record.field(&transforms.into_bytes());
        if let Some(scope) = &self.regenerates_from {
            record.field(&scope.encode());
        }
        record.into_bytes()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DescriptorDecodeError> {
        let mut record = decoder("forl.replay-input-scope.v1", bytes)?;
        let mut inputs = Decoder::new("forl.replay-input-scope.v1", record.field()?);
        let mut frozen_inputs = Vec::new();
        while !inputs.is_empty() {
            frozen_inputs.push(Digest32::from_bytes(inputs.fixed()?));
        }
        let mut encoded_transforms = Decoder::new("forl.replay-input-scope.v1", record.field()?);
        let mut transforms = Vec::new();
        while !encoded_transforms.is_empty() {
            transforms.push(TransformRef::decode(encoded_transforms.field()?)?);
        }
        let regenerates_from = if record.is_empty() {
            None
        } else {
            Some(RegenerationScope::decode(record.field()?)?)
        };
        record.finish()?;
        Ok(Self {
            frozen_inputs,
            transforms,
            regenerates_from,
        })
    }
}
record_adapter!(ReplayInputScope, "forl.replay-input-scope.v1");
