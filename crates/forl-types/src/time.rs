//! Exact times, availability and recurrence declarations (ADR-024).
//!
//! The compile-fail checks below pin rustc's error code, so each fails for its stated reason (BD-030).
//!
//! ```compile_fail,E0308
//! use forl_types::{QuadTemporalStamp, SimTimeNs, UtcInstant};
//! fn same(a: QuadTemporalStamp<SimTimeNs>, b: QuadTemporalStamp<UtcInstant>) -> bool { a == b }
//! ```
//! ```compile_fail,E0308
//! use forl_types::{QuadTemporalStamp, SimTimeNs, UtcInstant};
//! fn publish(_: QuadTemporalStamp<UtcInstant>) {}
//! fn wrong(stamp: QuadTemporalStamp<SimTimeNs>) { publish(stamp); }
//! ```
//! ```compile_fail,E0308
//! use forl_types::{QuadTemporalStamp, SimTimeNs, UtcInstant};
//! fn record(_: QuadTemporalStamp<SimTimeNs>) {}
//! fn wrong(stamp: QuadTemporalStamp<UtcInstant>) { record(stamp); }
//! ```
//! ```compile_fail,E0308
//! use forl_types::{SimTimeNs, UtcInstant};
//! fn needs_sim(_: SimTimeNs) {}
//! needs_sim(UtcInstant(1));
//! ```
//! ```compile_fail,E0308
//! use forl_types::{SimTimeNs, UtcInstant};
//! fn needs_utc(_: UtcInstant) {}
//! needs_utc(SimTimeNs(1));
//! ```
//! ```compile_fail,E0308
//! use forl_types::{SimTimeNs, UtcInstant};
//! let _ = SimTimeNs(0) + UtcInstant(1);
//! ```

use std::{
    fmt,
    num::NonZeroI64,
    ops::{Add, Mul, Neg, Sub},
};

use crate::{
    CalendarRuleId, ClockName, DecodeError, DecodeErrorKind, Decoder, Encoder, VintageId, WorldId,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimTimeNs(pub i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcInstant(pub i64);

/// An epoch-free span on either axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimDurationNs(pub i64);

pub type DurationNs = SimDurationNs;

/// Retired names of the time types (ADR-024): `Tick` was the earlier name of `SimTimeNs`. It survives only in this
/// record. xtask's `bd_030_tombstone` test fails on any Rust identifier `Tick` in the workspace.
pub const RETIRED_TIME_ALIASES: &[(&str, &str)] = &[("Tick", "SimTimeNs")];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeFix {
    NarrowDomain,
    DeclareIntegralPeriod,
    SupplyInput { field: &'static str },
}

/// Registered subcases of FORL-REF-109 from §60.9.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeRefusal {
    SimTimeOverflow,
    NonIntegralPeriod,
    NonPositivePeriod,
    AsOfAxisMismatch,
    AsOfCrossWorld,
}

impl TimeRefusal {
    pub const CODE: u16 = 109;
    pub const EXIT: u8 = 3;
    pub const RAISER: &'static str = "forl-types";

    pub const fn subcase(self) -> &'static str {
        match self {
            Self::SimTimeOverflow => "sim_time_overflow",
            Self::NonIntegralPeriod => "non_integral_period",
            Self::NonPositivePeriod => "non_positive_period",
            Self::AsOfAxisMismatch => "as_of_axis_mismatch",
            Self::AsOfCrossWorld => "as_of_cross_world",
        }
    }

    pub const fn fix(self) -> TimeFix {
        match self {
            Self::SimTimeOverflow => TimeFix::NarrowDomain,
            Self::NonIntegralPeriod | Self::NonPositivePeriod => TimeFix::DeclareIntegralPeriod,
            Self::AsOfAxisMismatch | Self::AsOfCrossWorld => {
                TimeFix::SupplyInput { field: "as_of" }
            }
        }
    }
}

impl fmt::Display for TimeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FORL-REF-{:03} {}", Self::CODE, self.subcase())
    }
}

impl std::error::Error for TimeRefusal {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimeAxis {
    Sim(WorldId),
    Utc,
}

mod sealed {
    pub trait Sealed {
        const IS_SIM: bool;
        fn from_ns(ns: i64) -> Self;
        fn ns(self) -> i64;
    }
}

/// An instant on the simulated or UTC axis.
///
/// ```compile_fail,E0277
/// use forl_types::AxisInstant;
/// #[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
/// struct OtherEpoch(i64);
/// impl AxisInstant for OtherEpoch {}
/// ```
pub trait AxisInstant: Copy + Ord + sealed::Sealed {}

macro_rules! instant {
    ($instant:ident, $sim:expr, $schema:expr) => {
        impl sealed::Sealed for $instant {
            const IS_SIM: bool = $sim;

            fn ns(self) -> i64 {
                self.0
            }

            fn from_ns(ns: i64) -> Self {
                Self(ns)
            }
        }

        impl AxisInstant for $instant {}

        impl Add<SimDurationNs> for $instant {
            type Output = Result<Self, TimeRefusal>;

            fn add(self, span: SimDurationNs) -> Self::Output {
                self.checked_add(span)
            }
        }

        impl Sub<SimDurationNs> for $instant {
            type Output = Result<Self, TimeRefusal>;

            fn sub(self, span: SimDurationNs) -> Self::Output {
                self.checked_sub(span)
            }
        }

        impl Sub for $instant {
            type Output = Result<SimDurationNs, TimeRefusal>;

            fn sub(self, earlier: Self) -> Self::Output {
                self.checked_duration_since(earlier)
            }
        }

        impl $instant {
            pub fn checked_add(self, span: SimDurationNs) -> Result<Self, TimeRefusal> {
                self.0
                    .checked_add(span.0)
                    .map(Self)
                    .ok_or(TimeRefusal::SimTimeOverflow)
            }

            pub fn checked_sub(self, span: SimDurationNs) -> Result<Self, TimeRefusal> {
                self.0
                    .checked_sub(span.0)
                    .map(Self)
                    .ok_or(TimeRefusal::SimTimeOverflow)
            }

            pub fn checked_duration_since(
                self,
                earlier: Self,
            ) -> Result<SimDurationNs, TimeRefusal> {
                self.0
                    .checked_sub(earlier.0)
                    .map(SimDurationNs)
                    .ok_or(TimeRefusal::SimTimeOverflow)
            }

            pub fn encode(self) -> Vec<u8> {
                let mut out = Encoder::new();
                out.field(&self.0.to_le_bytes());
                out.into_bytes()
            }

            pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
                let mut input = Decoder::new($schema, bytes);
                let instant = Self(i64::from_le_bytes(input.fixed()?));
                input.finish()?;
                Ok(instant)
            }
        }
    };
}

instant!(SimTimeNs, true, "forl.sim_time_ns.v1");
instant!(UtcInstant, false, "forl.utc_instant.v1");

impl SimDurationNs {
    pub fn checked_add(self, other: Self) -> Result<Self, TimeRefusal> {
        self.0
            .checked_add(other.0)
            .map(Self)
            .ok_or(TimeRefusal::SimTimeOverflow)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, TimeRefusal> {
        self.0
            .checked_sub(other.0)
            .map(Self)
            .ok_or(TimeRefusal::SimTimeOverflow)
    }

    pub fn checked_mul(self, factor: i64) -> Result<Self, TimeRefusal> {
        self.0
            .checked_mul(factor)
            .map(Self)
            .ok_or(TimeRefusal::SimTimeOverflow)
    }

    pub fn checked_neg(self) -> Result<Self, TimeRefusal> {
        self.0
            .checked_neg()
            .map(Self)
            .ok_or(TimeRefusal::SimTimeOverflow)
    }

    pub fn encode(self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(&self.0.to_le_bytes());
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Decoder::new("forl.sim_duration_ns.v1", bytes);
        let span = Self(i64::from_le_bytes(input.fixed()?));
        input.finish()?;
        Ok(span)
    }
}

impl Add for SimDurationNs {
    type Output = Result<Self, TimeRefusal>;
    fn add(self, other: Self) -> Self::Output {
        self.checked_add(other)
    }
}

impl Sub for SimDurationNs {
    type Output = Result<Self, TimeRefusal>;
    fn sub(self, other: Self) -> Self::Output {
        self.checked_sub(other)
    }
}

impl Mul<i64> for SimDurationNs {
    type Output = Result<Self, TimeRefusal>;
    fn mul(self, factor: i64) -> Self::Output {
        self.checked_mul(factor)
    }
}

impl Neg for SimDurationNs {
    type Output = Result<Self, TimeRefusal>;
    fn neg(self) -> Self::Output {
        self.checked_neg()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StampError {
    AxisMismatch,
    ReversedValidInterval,
    CollectedBeforeValidStart,
    AvailableBeforeCollection,
}

impl fmt::Display for StampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::AxisMismatch => "time axis and instant type disagree",
            Self::ReversedValidInterval => "valid interval ends before its start",
            Self::CollectedBeforeValidStart => "collection precedes valid start",
            Self::AvailableBeforeCollection => "availability precedes collection",
        })
    }
}

impl std::error::Error for StampError {}

#[derive(Debug, PartialEq, Eq)]
pub enum TimeDecodeError {
    Codec(DecodeError),
    Stamp(StampError),
    Refusal(TimeRefusal),
}

impl From<DecodeError> for TimeDecodeError {
    fn from(error: DecodeError) -> Self {
        Self::Codec(error)
    }
}

impl fmt::Display for TimeDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Codec(err) => err.fmt(f),
            Self::Stamp(err) => err.fmt(f),
            Self::Refusal(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for TimeDecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Codec(err) => Some(err),
            Self::Stamp(err) => Some(err),
            Self::Refusal(err) => Some(err),
        }
    }
}

const STAMP_SCHEMA: &str = "forl.axis_stamp.v1";

impl TimeAxis {
    /// Refuse a mixed axis or world before comparing an as-of cutoff.
    pub fn check_as_of(&self, query: &Self) -> Result<(), TimeRefusal> {
        match (self, query) {
            (Self::Utc, Self::Utc) => Ok(()),
            (Self::Sim(record), Self::Sim(query)) if record == query => Ok(()),
            (Self::Sim(_), Self::Sim(_)) => Err(TimeRefusal::AsOfCrossWorld),
            _ => Err(TimeRefusal::AsOfAxisMismatch),
        }
    }
}

/// Separate decision-time and ledger-time cutoffs, on one validated axis.
///
/// A later archive capture can be selected at a historical decision cutoff only
/// with independent release evidence. These time values do not establish that
/// evidence, ledger-anchor membership, vintage eligibility or access rights.
///
/// ```compile_fail,E0308
/// use forl_types::{AsOf, QuadTemporalStamp, SimTimeNs, UtcInstant};
/// fn wrong(stamp: QuadTemporalStamp<SimTimeNs>, cutoff: AsOf<UtcInstant>) {
///     let _ = stamp.visible_as_of(&cutoff);
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsOf<T: AxisInstant> {
    axis: TimeAxis,
    available_through: T,
    recorded_through: T,
}

impl<T: AxisInstant> AsOf<T> {
    pub fn new(
        axis: TimeAxis,
        available_through: T,
        recorded_through: T,
    ) -> Result<Self, StampError> {
        if T::IS_SIM != matches!(axis, TimeAxis::Sim(_)) {
            return Err(StampError::AxisMismatch);
        }
        Ok(Self {
            axis,
            available_through,
            recorded_through,
        })
    }

    /// Select what was both available and recorded by one instant.
    pub fn at(axis: TimeAxis, at: T) -> Result<Self, StampError> {
        Self::new(axis, at, at)
    }

    pub fn axis(&self) -> &TimeAxis {
        &self.axis
    }
    pub fn available_through(&self) -> T {
        self.available_through
    }
    pub fn recorded_through(&self) -> T {
        self.recorded_through
    }
}

/// A run-time as-of query whose payload type agrees with its time axis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AxisAsOf {
    Sim(AsOf<SimTimeNs>),
    Utc(AsOf<UtcInstant>),
}

impl AxisAsOf {
    pub fn axis(&self) -> &TimeAxis {
        match self {
            Self::Sim(query) => query.axis(),
            Self::Utc(query) => query.axis(),
        }
    }
}

impl From<AsOf<SimTimeNs>> for AxisAsOf {
    fn from(query: AsOf<SimTimeNs>) -> Self {
        Self::Sim(query)
    }
}

impl From<AsOf<UtcInstant>> for AxisAsOf {
    fn from(query: AsOf<UtcInstant>) -> Self {
        Self::Utc(query)
    }
}

fn check_version(input: &mut Decoder<'_>) -> Result<(), DecodeError> {
    if input.fixed::<1>()? == [1] {
        Ok(())
    } else {
        Err(input.error(DecodeErrorKind::UnknownVersion))
    }
}

fn flag(input: &mut Decoder<'_>) -> Result<bool, DecodeError> {
    match input.fixed::<1>()? {
        [0] => Ok(false),
        [1] => Ok(true),
        _ => Err(input.error(DecodeErrorKind::InvalidValue)),
    }
}

fn read_axis(input: &mut Decoder<'_>) -> Result<TimeAxis, DecodeError> {
    check_version(input)?;
    if flag(input)? {
        Ok(TimeAxis::Utc)
    } else {
        WorldId::parse(input.text()?)
            .map(TimeAxis::Sim)
            .map_err(|_| input.error(DecodeErrorKind::InvalidValue))
    }
}

/// Valid time is a half-open interval. Forecasts may become available before valid time.
/// The ledger commit time can precede or follow availability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadTemporalStamp<T: AxisInstant> {
    axis: TimeAxis,
    valid: (T, T),
    collected: Option<T>,
    available: T,
    recorded: T,
    vintage: Option<VintageId>,
}

impl<T: AxisInstant> QuadTemporalStamp<T> {
    pub fn new(
        axis: TimeAxis,
        valid: (T, T),
        collected: Option<T>,
        available: T,
        recorded: T,
        vintage: Option<VintageId>,
    ) -> Result<Self, StampError> {
        if T::IS_SIM != matches!(axis, TimeAxis::Sim(_)) {
            return Err(StampError::AxisMismatch);
        }
        if valid.0 > valid.1 {
            return Err(StampError::ReversedValidInterval);
        }
        if let Some(sample) = collected {
            if sample < valid.0 {
                return Err(StampError::CollectedBeforeValidStart);
            }
            if available < sample {
                return Err(StampError::AvailableBeforeCollection);
            }
        }
        Ok(Self {
            axis,
            valid,
            collected,
            available,
            recorded,
            vintage,
        })
    }

    pub fn axis(&self) -> &TimeAxis {
        &self.axis
    }
    pub fn valid(&self) -> (T, T) {
        self.valid
    }
    pub fn collected(&self) -> Option<T> {
        self.collected
    }
    pub fn available(&self) -> T {
        self.available
    }
    pub fn recorded(&self) -> T {
        self.recorded
    }
    pub fn vintage(&self) -> Option<&VintageId> {
        self.vintage.as_ref()
    }

    /// The temporal part of §9.3's as-of decision query. Both cutoffs are inclusive.
    ///
    /// The store and source layers must additionally enforce anchor membership,
    /// published-vintage evidence, supersession rules and rights. A recorded but
    /// withheld result is excluded until available; a backfilled result is
    /// excluded from a ledger cutoff preceding its capture.
    pub fn visible_as_of(&self, query: &AsOf<T>) -> Result<bool, TimeRefusal> {
        self.axis.check_as_of(query.axis())?;
        Ok(self.available <= query.available_through && self.recorded <= query.recorded_through)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(&[1]);
        match &self.axis {
            TimeAxis::Sim(world) => {
                out.field(&[0]);
                out.field(world.as_str().as_bytes());
            }
            TimeAxis::Utc => out.field(&[1]),
        }
        out.field(&self.valid.0.ns().to_le_bytes());
        out.field(&self.valid.1.ns().to_le_bytes());
        out.field(&[u8::from(self.collected.is_some())]);
        if let Some(sample) = self.collected {
            out.field(&sample.ns().to_le_bytes());
        }
        out.field(&self.available.ns().to_le_bytes());
        out.field(&self.recorded.ns().to_le_bytes());
        out.field(&[u8::from(self.vintage.is_some())]);
        if let Some(vintage) = &self.vintage {
            out.field(vintage.as_str().as_bytes());
        }
        out.into_bytes()
    }

    fn decode_fields(axis: TimeAxis, input: &mut Decoder<'_>) -> Result<Self, TimeDecodeError> {
        let start = T::from_ns(i64::from_le_bytes(input.fixed()?));
        let end = T::from_ns(i64::from_le_bytes(input.fixed()?));
        let collected = if flag(input)? {
            Some(T::from_ns(i64::from_le_bytes(input.fixed()?)))
        } else {
            None
        };
        let available = T::from_ns(i64::from_le_bytes(input.fixed()?));
        let recorded = T::from_ns(i64::from_le_bytes(input.fixed()?));
        let vintage = if flag(input)? {
            let id = VintageId::parse(input.text()?)
                .map_err(|_| input.error(DecodeErrorKind::InvalidValue))?;
            Some(id)
        } else {
            None
        };
        Self::new(axis, (start, end), collected, available, recorded, vintage)
            .map_err(TimeDecodeError::Stamp)
    }

    /// Reject an encoded stamp if its axis disagrees with the instant type requested.
    pub fn decode(bytes: &[u8]) -> Result<Self, TimeDecodeError> {
        let mut input = Decoder::new(STAMP_SCHEMA, bytes);
        let axis = read_axis(&mut input)?;
        let stamp = Self::decode_fields(axis, &mut input)?;
        input.finish()?;
        Ok(stamp)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AxisStamp {
    Sim(QuadTemporalStamp<SimTimeNs>),
    Utc(QuadTemporalStamp<UtcInstant>),
}

impl AxisStamp {
    pub fn axis(&self) -> &TimeAxis {
        match self {
            Self::Sim(stamp) => stamp.axis(),
            Self::Utc(stamp) => stamp.axis(),
        }
    }

    /// Check availability and ledger cutoffs without mixing axes or worlds.
    pub fn visible_as_of(&self, query: &AxisAsOf) -> Result<bool, TimeRefusal> {
        self.axis().check_as_of(query.axis())?;
        match (self, query) {
            (Self::Sim(stamp), AxisAsOf::Sim(query)) => stamp.visible_as_of(query),
            (Self::Utc(stamp), AxisAsOf::Utc(query)) => stamp.visible_as_of(query),
            _ => Err(TimeRefusal::AsOfAxisMismatch),
        }
    }

    /// Compare availability only on the same axis and in the same world.
    /// Use `visible_as_of` when the ledger-time cutoff must also be checked.
    pub fn available_as_of(&self, cutoff: &Self) -> Result<bool, TimeRefusal> {
        match (self, cutoff) {
            (Self::Utc(record), Self::Utc(query)) => Ok(record.available <= query.available),
            (Self::Sim(record), Self::Sim(query)) => {
                if record.axis != query.axis {
                    return Err(TimeRefusal::AsOfCrossWorld);
                }
                Ok(record.available <= query.available)
            }
            _ => Err(TimeRefusal::AsOfAxisMismatch),
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::Sim(stamp) => stamp.encode(),
            Self::Utc(stamp) => stamp.encode(),
        }
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, TimeDecodeError> {
        let mut input = Decoder::new(STAMP_SCHEMA, bytes);
        let axis = read_axis(&mut input)?;
        let stamp = match axis {
            TimeAxis::Sim(_) => Self::Sim(QuadTemporalStamp::decode_fields(axis, &mut input)?),
            TimeAxis::Utc => Self::Utc(QuadTemporalStamp::decode_fields(axis, &mut input)?),
        };
        input.finish()?;
        Ok(stamp)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClockPeriod {
    FixedNs(NonZeroI64),
    Civil(CalendarRuleId),
}

impl ClockPeriod {
    pub fn fixed(ns: i64) -> Result<Self, TimeRefusal> {
        NonZeroI64::new(ns)
            .filter(|period| period.get() > 0)
            .map(Self::FixedNs)
            .ok_or(TimeRefusal::NonPositivePeriod)
    }

    /// Convert exact rational seconds to a whole nanosecond period.
    pub fn rational_seconds(numerator: i64, denominator: i64) -> Result<Self, TimeRefusal> {
        if denominator == 0 {
            return Err(TimeRefusal::NonIntegralPeriod);
        }
        if numerator == 0 || numerator.is_negative() != denominator.is_negative() {
            return Err(TimeRefusal::NonPositivePeriod);
        }
        let scaled = i128::from(numerator) * 1_000_000_000;
        let denominator = i128::from(denominator);
        if scaled % denominator != 0 {
            return Err(TimeRefusal::NonIntegralPeriod);
        }
        Self::fixed(i64::try_from(scaled / denominator).map_err(|_| TimeRefusal::SimTimeOverflow)?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockDecl {
    name: ClockName,
    period: ClockPeriod,
    phase: SimDurationNs,
}

impl ClockDecl {
    pub fn new(
        name: ClockName,
        period: ClockPeriod,
        phase: SimDurationNs,
    ) -> Result<Self, TimeRefusal> {
        if matches!(&period, ClockPeriod::FixedNs(ns) if ns.get() < 0) {
            return Err(TimeRefusal::NonPositivePeriod);
        }
        Ok(Self {
            name,
            period,
            phase,
        })
    }

    pub fn fixed(
        name: ClockName,
        period_ns: i64,
        phase: SimDurationNs,
    ) -> Result<Self, TimeRefusal> {
        Self::new(name, ClockPeriod::fixed(period_ns)?, phase)
    }

    pub fn name(&self) -> &ClockName {
        &self.name
    }
    pub fn period(&self) -> &ClockPeriod {
        &self.period
    }
    pub fn phase(&self) -> SimDurationNs {
        self.phase
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(&[1]);
        out.field(self.name.as_str().as_bytes());
        match &self.period {
            ClockPeriod::FixedNs(ns) => {
                out.field(&[0]);
                out.field(&ns.get().to_le_bytes());
            }
            ClockPeriod::Civil(rule) => {
                out.field(&[1]);
                out.field(rule.as_str().as_bytes());
            }
        }
        out.field(&self.phase.0.to_le_bytes());
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, TimeDecodeError> {
        let mut input = Decoder::new("forl.clock_decl.v1", bytes);
        check_version(&mut input)?;
        let name = ClockName::parse(input.text()?)
            .map_err(|_| input.error(DecodeErrorKind::InvalidValue))?;
        let period = if flag(&mut input)? {
            let id = CalendarRuleId::parse(input.text()?)
                .map_err(|_| input.error(DecodeErrorKind::InvalidValue))?;
            ClockPeriod::Civil(id)
        } else {
            ClockPeriod::fixed(i64::from_le_bytes(input.fixed()?))
                .map_err(TimeDecodeError::Refusal)?
        };
        let phase = SimDurationNs(i64::from_le_bytes(input.fixed()?));
        input.finish()?;
        Self::new(name, period, phase).map_err(TimeDecodeError::Refusal)
    }
}

impl crate::CanonicalRecord for AxisStamp {
    type Error = TimeDecodeError;
    const SCHEMA: &'static str = STAMP_SCHEMA;

    fn encode(&self) -> Vec<u8> {
        AxisStamp::encode(self)
    }
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        AxisStamp::decode(bytes)
    }
}

impl<T: AxisInstant> crate::CanonicalRecord for QuadTemporalStamp<T> {
    type Error = TimeDecodeError;
    const SCHEMA: &'static str = STAMP_SCHEMA;

    fn encode(&self) -> Vec<u8> {
        QuadTemporalStamp::encode(self)
    }
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        QuadTemporalStamp::decode(bytes)
    }
}

impl crate::CanonicalRecord for ClockDecl {
    type Error = TimeDecodeError;
    const SCHEMA: &'static str = "forl.clock_decl.v1";

    fn encode(&self) -> Vec<u8> {
        ClockDecl::encode(self)
    }
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        ClockDecl::decode(bytes)
    }
}
