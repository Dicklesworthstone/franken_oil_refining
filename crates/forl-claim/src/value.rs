//! What the value of a claim can be (§7.2), and the exact integers among them (INV-RET-14; BD-046).

use crate::claim::ClaimId;
use crate::evidence::{ClaimError, ClaimKind};
use forl_qty::{BasisVolumeAmount, Rational};
use forl_types::{
    C1Float, CanonicalRecord, DecodeError, DecodeErrorKind, Decoder, Digest32, Encoder, Refusal,
};
use std::num::NonZeroU128;

mod sealed {
    pub trait Sealed {}
    impl Sealed for i64 {}
    impl Sealed for i128 {}
}

/// An integer that can be exact. No float is one, and no other crate can add a type.
///
/// ```compile_fail,E0277
/// fn exact(_: impl forl_claim::ExactInt) {}
/// exact(1.0_f64);
/// ```
/// ```
/// fn exact(_: impl forl_claim::ExactInt) {}
/// exact(1_i64);
/// ```
pub trait ExactInt: sealed::Sealed + Into<i128> {}
impl ExactInt for i64 {}
impl ExactInt for i128 {}

/// An integer of a ledger that closes: an amount of an element, money in cents. Only the crates that keep such ledgers
/// (`forl-stream`, `forl-balance`, `forl-ledger`) may make one. For that they switch on `c0-exact`, and `xtask lint deps`
/// refuses the feature and the constructor to every other crate, because cargo lends a feature to the whole build.
///
/// Anyone may read one. Nobody can write one down:
///
/// ```compile_fail,E0451
/// let _ = forl_claim::ExactValue { inner: 5 };
/// ```
#[cfg_attr(
    not(feature = "c0-exact"),
    doc = "Without the feature there is no constructor:\n\n```compile_fail,E0599\nlet _ = forl_claim::ExactValue::from_int(5_i64);\n```"
)]
#[cfg_attr(
    feature = "c0-exact",
    doc = "With the feature an integer passes and a float does not:\n\n```\nassert_eq!(forl_claim::ExactValue::from_int(5_i64).value(), 5);\n```\n```compile_fail,E0277\nlet _ = forl_claim::ExactValue::from_int(5.0_f64);\n```"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExactValue {
    inner: i128,
}

impl ExactValue {
    #[cfg(feature = "c0-exact")]
    #[must_use]
    pub fn from_int<I: ExactInt>(value: I) -> Self {
        let inner = value.into();
        Self { inner }
    }

    #[must_use]
    pub const fn value(self) -> i128 {
        self.inner
    }
}

/// Shows that a value is read on behalf of [`Claim::from_wire`](crate::Claim::from_wire), which asks who issued the claim.
/// Nobody else can make one, so the bytes of an [`ExactValue`] are no way around its constructor.
pub struct Reading(pub(crate) ());

/// What a claim can carry as its value.
pub trait ClaimPayload: Clone + Eq {
    fn encode_payload(&self) -> Vec<u8>;

    /// The value that these bytes are of.
    fn decode_payload(bytes: &[u8], reading: &Reading) -> Option<Self>;

    /// Is this a value at all? Asked when a claim is built and when one is decoded.
    fn check(&self) -> Result<(), ClaimError> {
        Ok(())
    }

    /// Is this value at most the other one? False where values have no order, so a label has neither quantiles nor an interval.
    fn at_most(&self, _other: &Self) -> bool {
        false
    }

    /// Why there is no value. What is computed with it is refused for the same reason (NL-6).
    fn refusal(&self) -> Option<&Refusal> {
        None
    }

    /// An exact integer, which only a ledger can hold.
    fn is_exact(&self) -> bool {
        false
    }

    /// May a claim of this kind say this? A value that tells itself whether somebody measured it has to agree with its claim.
    fn fits(&self, _kind: ClaimKind) -> bool {
        true
    }
}

impl ClaimPayload for i64 {
    fn encode_payload(&self) -> Vec<u8> {
        self.to_le_bytes().to_vec()
    }

    fn decode_payload(bytes: &[u8], _: &Reading) -> Option<Self> {
        bytes.try_into().ok().map(i64::from_le_bytes)
    }

    fn at_most(&self, other: &Self) -> bool {
        self <= other
    }
}

impl ClaimPayload for i128 {
    fn encode_payload(&self) -> Vec<u8> {
        self.to_le_bytes().to_vec()
    }

    fn decode_payload(bytes: &[u8], _: &Reading) -> Option<Self> {
        bytes.try_into().ok().map(i128::from_le_bytes)
    }

    fn at_most(&self, other: &Self) -> bool {
        self <= other
    }
}

impl ClaimPayload for String {
    fn encode_payload(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }

    fn decode_payload(bytes: &[u8], _: &Reading) -> Option<Self> {
        String::from_utf8(bytes.to_vec()).ok()
    }
}

/// Canonical form of a real number. NaN and minus zero have one spelling, so equal values have equal digests.
impl ClaimPayload for C1Float {
    fn encode_payload(&self) -> Vec<u8> {
        self.value().to_le_bytes().to_vec()
    }

    fn decode_payload(bytes: &[u8], _: &Reading) -> Option<Self> {
        let value = f64::from_le_bytes(bytes.try_into().ok()?);
        Some(Self::new(value))
    }

    fn check(&self) -> Result<(), ClaimError> {
        ordered(self.value().is_finite(), "value")
    }

    fn at_most(&self, other: &Self) -> bool {
        self.value() <= other.value()
    }
}

/// A volume with its stage, its temperature and its water. Bytes that contradict themselves are no volume.
impl ClaimPayload for BasisVolumeAmount {
    fn encode_payload(&self) -> Vec<u8> {
        self.encode()
    }

    fn decode_payload(bytes: &[u8], _: &Reading) -> Option<Self> {
        Self::decode(bytes).ok()
    }

    /// Two kinds of barrels have no order.
    fn at_most(&self, other: &Self) -> bool {
        self.basis == other.basis && self.amount <= other.amount
    }
}

/// An exact fraction, such as a correction factor that a table prints with five digits.
impl ClaimPayload for Rational {
    fn encode_payload(&self) -> Vec<u8> {
        [self.num().to_le_bytes(), self.den().get().to_le_bytes()].concat()
    }

    /// Only the lowest terms are read.
    fn decode_payload(bytes: &[u8], _: &Reading) -> Option<Self> {
        let (num, den) = bytes.split_at_checked(16)?;
        let num = i128::from_le_bytes(num.try_into().ok()?);
        let den = NonZeroU128::new(u128::from_le_bytes(den.try_into().ok()?))?;
        let value = Self::new(num, den);
        ((value.num(), value.den()) == (num, den)).then_some(value)
    }

    fn at_most(&self, other: &Self) -> bool {
        // A difference that does not fit has no sign that could be told.
        other.checked_sub(*self).is_ok_and(|more| more.num() >= 0)
    }
}

impl ClaimPayload for ExactValue {
    fn encode_payload(&self) -> Vec<u8> {
        self.inner.to_le_bytes().to_vec()
    }

    fn decode_payload(bytes: &[u8], _: &Reading) -> Option<Self> {
        let inner = i128::from_le_bytes(bytes.try_into().ok()?);
        Some(Self { inner })
    }

    fn is_exact(&self) -> bool {
        true
    }
}

/// What the two ends of an interval mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalKind {
    /// The value lies inside, by proof.
    Enclosure,
    /// It lies inside with this probability, given a model.
    Credible { level: C1Float },
    /// It lies inside this often, by a calibration record.
    Conformal {
        level: C1Float,
        calibration: Digest32,
    },
    /// All that the data allow without further assumptions.
    Manski,
}

/// How a claim holds its value (§7.2). A distribution with its parameters (`Closed`) is still missing, because no crate
/// defines one yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Representation<T> {
    Exact(ExactValue),
    /// Draws of a joint simulation, joined by their world's index and never drawn again on their own.
    Ensemble {
        index: String,
        artifact: Digest32,
    },
    /// Values at rising probabilities.
    Quantiles(Vec<(C1Float, T)>),
    Interval {
        lo: T,
        hi: T,
        kind: IntervalKind,
    },
    /// A person's or a regulator's label. It is never a probability.
    Category(String),
    /// The one point that a book or a report has to carry. `policy` chose it, and `of` still holds the whole.
    Projected {
        value: T,
        policy: String,
        of: ClaimId,
    },
    Refused(Refusal),
}

fn ordered(holds: bool, field: &'static str) -> Result<(), ClaimError> {
    if holds {
        Ok(())
    } else {
        Err(ClaimError::WireMalformed { field })
    }
}

fn is_level(level: C1Float) -> bool {
    level.value() > 0.0 && level.value() < 1.0
}

fn decode<T: ClaimPayload>(
    bytes: &[u8],
    reading: &Reading,
) -> Result<Representation<T>, DecodeError> {
    let mut dec = Decoder::new("Representation", bytes);
    let digest = |dec: &mut Decoder<'_>| dec.fixed().map(Digest32::from_bytes);
    let value = |dec: &mut Decoder<'_>| {
        let bytes = dec.field()?;
        T::decode_payload(bytes, reading).ok_or_else(|| dec.error(DecodeErrorKind::InvalidValue))
    };
    let read = match dec.text()? {
        "Exact" => {
            let exact = ExactValue::decode_payload(dec.field()?, reading);
            Representation::Exact(exact.ok_or_else(|| dec.error(DecodeErrorKind::InvalidValue))?)
        }
        "Ensemble" => Representation::Ensemble {
            index: dec.text()?.to_owned(),
            artifact: digest(&mut dec)?,
        },
        "Quantiles" => {
            let mut points = Vec::new();
            while !dec.is_empty() {
                points.push((C1Float::decode(&mut dec)?, value(&mut dec)?));
            }
            Representation::Quantiles(points)
        }
        "Interval" => Representation::Interval {
            lo: value(&mut dec)?,
            hi: value(&mut dec)?,
            kind: match dec.text()? {
                "Enclosure" => IntervalKind::Enclosure,
                "Credible" => IntervalKind::Credible {
                    level: C1Float::decode(&mut dec)?,
                },
                "Conformal" => IntervalKind::Conformal {
                    level: C1Float::decode(&mut dec)?,
                    calibration: digest(&mut dec)?,
                },
                "Manski" => IntervalKind::Manski,
                _ => return Err(dec.error(DecodeErrorKind::InvalidValue)),
            },
        },
        "Category" => Representation::Category(dec.text()?.to_owned()),
        "Projected" => Representation::Projected {
            value: value(&mut dec)?,
            policy: dec.text()?.to_owned(),
            of: ClaimId(digest(&mut dec)?),
        },
        "Refused" => {
            let refusal = Refusal::decode(dec.field()?).ok();
            Representation::Refused(
                refusal.ok_or_else(|| dec.error(DecodeErrorKind::InvalidValue))?,
            )
        }
        _ => return Err(dec.error(DecodeErrorKind::InvalidValue)),
    };
    dec.finish()?;
    Ok(read)
}

impl<T: ClaimPayload> ClaimPayload for Representation<T> {
    fn encode_payload(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        match self {
            Self::Exact(value) => {
                enc.field(b"Exact");
                enc.field(&value.encode_payload());
            }
            Self::Ensemble { index, artifact } => {
                enc.field(b"Ensemble");
                enc.field(index.as_bytes());
                enc.field(artifact.as_bytes());
            }
            Self::Quantiles(points) => {
                enc.field(b"Quantiles");
                for (level, value) in points {
                    level.encode(&mut enc);
                    enc.field(&value.encode_payload());
                }
            }
            Self::Interval { lo, hi, kind } => {
                enc.field(b"Interval");
                enc.field(&lo.encode_payload());
                enc.field(&hi.encode_payload());
                match kind {
                    IntervalKind::Enclosure => enc.field(b"Enclosure"),
                    IntervalKind::Credible { level } => {
                        enc.field(b"Credible");
                        level.encode(&mut enc);
                    }
                    IntervalKind::Conformal { level, calibration } => {
                        enc.field(b"Conformal");
                        level.encode(&mut enc);
                        enc.field(calibration.as_bytes());
                    }
                    IntervalKind::Manski => enc.field(b"Manski"),
                }
            }
            Self::Category(label) => {
                enc.field(b"Category");
                enc.field(label.as_bytes());
            }
            Self::Projected { value, policy, of } => {
                enc.field(b"Projected");
                enc.field(&value.encode_payload());
                enc.field(policy.as_bytes());
                enc.field(of.0.as_bytes());
            }
            Self::Refused(refusal) => {
                enc.field(b"Refused");
                enc.field(&refusal.encode());
            }
        }
        enc.into_bytes()
    }

    fn decode_payload(bytes: &[u8], reading: &Reading) -> Option<Self> {
        decode(bytes, reading).ok()
    }

    fn check(&self) -> Result<(), ClaimError> {
        match self {
            Self::Exact(_) | Self::Refused(_) => Ok(()),
            Self::Ensemble { index, .. } => ordered(!index.trim().is_empty(), "index"),
            Self::Quantiles(points) => {
                for (level, value) in points {
                    ordered(is_level(*level), "quantiles")?;
                    value.check()?;
                }
                let rises = |pair: &[(C1Float, T)]| {
                    pair[0].0.value() < pair[1].0.value() && pair[0].1.at_most(&pair[1].1)
                };
                ordered(
                    !points.is_empty() && points.windows(2).all(rises),
                    "quantiles",
                )
            }
            Self::Interval { lo, hi, kind } => {
                lo.check()?;
                hi.check()?;
                let level = match kind {
                    IntervalKind::Credible { level } | IntervalKind::Conformal { level, .. } => {
                        is_level(*level)
                    }
                    IntervalKind::Enclosure | IntervalKind::Manski => true,
                };
                ordered(lo.at_most(hi) && level, "interval")
            }
            Self::Category(label) => ordered(!label.trim().is_empty(), "category"),
            Self::Projected { value, policy, .. } => {
                value.check()?;
                ordered(!policy.trim().is_empty(), "policy")
            }
        }
    }

    fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Refused(refusal) => Some(refusal),
            _ => None,
        }
    }

    fn is_exact(&self) -> bool {
        matches!(self, Self::Exact(_))
    }

    fn fits(&self, kind: ClaimKind) -> bool {
        match self {
            Self::Quantiles(points) => points.iter().all(|(_, value)| value.fits(kind)),
            Self::Interval { lo, hi, .. } => lo.fits(kind) && hi.fits(kind),
            Self::Projected { value, .. } => value.fits(kind),
            _ => true,
        }
    }
}
