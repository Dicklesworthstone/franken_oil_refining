//! Exact counts of what is conserved or owned (plan §57.4, C0; INV-QTY-06; BD-043.3). They are integers, a step's small
//! ones are added to wide ones, and what does not fit is refused (102) and never wraps. [`Rational`] is the fraction that
//! prices and residuals are made of.

use crate::unit::{BasisTag, QtyError, QtyLaw};
use crate::volume::VolumeBasis;
use forl_types::{CanonicalRecord, DecodeError, DecodeErrorKind, Decoder, Encoder};
use std::marker::PhantomData;
use std::num::NonZeroU128;

/// A unit that an [`Amount`] counts.
pub trait ExactUnit {
    const UNIT_NAME: &'static str;
}

/// An [`ExactUnit`] whose count says all there is to say, so that it has an encoding. A count of barrels does not: it is
/// encoded with its basis, as a [`BasisVolumeAmount`] or a [`Capacity`](crate::Capacity).
pub trait WholeUnit: ExactUnit {}

/// An [`ExactUnit`] of which nothing appears and nothing is lost. No volume is one: barrels change with heat and with what
/// they are mixed with (INV-QTY-02).
pub trait ConservedUnit: ExactUnit {}

macro_rules! exact_unit {
    ($name:ident, $label:literal) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name;
        impl ExactUnit for $name {
            const UNIT_NAME: &'static str = $label;
        }
    };
}

exact_unit!(MicroMol, "umol");
exact_unit!(NanoMol, "nmol");
exact_unit!(MilliKgVac, "mkg_vac");
exact_unit!(RinGal, "rin_gal");
exact_unit!(MicroBblUnit, "ubbl");
exact_unit!(MicroBblPerDay, "ubbl/d");

impl WholeUnit for MicroMol {}
impl WholeUnit for NanoMol {}
impl WholeUnit for MilliKgVac {}
impl WholeUnit for RinGal {}

impl ConservedUnit for MicroMol {}
impl ConservedUnit for NanoMol {}
impl ConservedUnit for MilliKgVac {}

pub(crate) const fn overflow(detail: &'static str) -> QtyError {
    QtyError::Overflow {
        law: QtyLaw::InvQty06,
        detail,
    }
}

/// The start of every record of this crate: the name of its schema.
pub(crate) fn encoder<T: CanonicalRecord>() -> Encoder {
    let mut enc = Encoder::new();
    enc.field(T::SCHEMA.as_bytes());
    enc
}

pub(crate) fn decoder<T: CanonicalRecord>(bytes: &[u8]) -> Result<Decoder<'_>, QtyError> {
    let mut d = Decoder::new(T::SCHEMA, bytes);
    if d.text()? != T::SCHEMA {
        return Err(d.error(DecodeErrorKind::UnknownVersion).into());
    }
    Ok(d)
}

/// What was read, if it can be and encodes to these very bytes. A fraction that is not in lowest terms does not.
pub(crate) fn canonical<T: CanonicalRecord>(
    read: Result<T, QtyError>,
    bytes: &[u8],
    bad: DecodeError,
) -> Result<T, QtyError> {
    read.ok()
        .filter(|value| value.encode() == bytes)
        .ok_or(QtyError::Decode(bad))
}

/// Exact signed count of `U` (C0). It never wraps (INV-QTY-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount<U: ExactUnit> {
    value: i128,
    _u: PhantomData<U>,
}

impl<U: ExactUnit> Amount<U> {
    pub const ZERO: Self = Self::new(0);

    #[must_use]
    pub const fn new(value: i128) -> Self {
        Self {
            value,
            _u: PhantomData,
        }
    }

    #[must_use]
    pub const fn value(self) -> i128 {
        self.value
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, QtyError> {
        let sum = self.value.checked_add(rhs.value);
        sum.map(Self::new).ok_or(overflow("Amount::checked_add"))
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, QtyError> {
        let rest = self.value.checked_sub(rhs.value);
        rest.map(Self::new).ok_or(overflow("Amount::checked_sub"))
    }

    pub fn checked_mul(self, factor: i128) -> Result<Self, QtyError> {
        let product = self.value.checked_mul(factor);
        product
            .map(Self::new)
            .ok_or(overflow("Amount::checked_mul"))
    }
}

/// What went in less what came out or stayed. It is zero if a balance closes.
pub fn imbalance<U: ConservedUnit>(
    into: &[Amount<U>],
    out: &[Amount<U>],
) -> Result<Amount<U>, QtyError> {
    let sum = |all: &[Amount<U>]| {
        let mut all = all.iter();
        all.try_fold(Amount::<U>::new(0), |sum, one| {
            Amount::checked_add(sum, Amount::new(one.value))
        })
    };
    sum(into)?.checked_sub(sum(out)?)
}

impl<U: WholeUnit> CanonicalRecord for Amount<U> {
    type Error = QtyError;
    const SCHEMA: &'static str = "forl.qty.amount.v1";

    fn encode(&self) -> Vec<u8> {
        let mut enc = encoder::<Self>();
        enc.field(&self.value.to_le_bytes());
        enc.field(U::UNIT_NAME.as_bytes());
        enc.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = decoder::<Self>(bytes)?;
        let value = i128::from_le_bytes(d.fixed()?);
        if d.text()? != U::UNIT_NAME {
            return Err(d.error(DecodeErrorKind::InvalidValue).into());
        }
        d.finish()?;
        Ok(Self::new(value))
    }
}

/// Micro-barrels with the [`VolumeBasis`] that says which barrels they are (INV-QTY-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasisVolumeAmount {
    pub amount: Amount<MicroBblUnit>,
    pub basis: VolumeBasis,
}

impl BasisVolumeAmount {
    #[must_use]
    pub const fn new(micro_bbl: i128, basis: VolumeBasis) -> Self {
        Self {
            amount: Amount::new(micro_bbl),
            basis,
        }
    }

    /// Refuses another basis (105).
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, QtyError> {
        self.basis.require_same(&rhs.basis, "two volumes")?;
        Ok(Self {
            amount: self.amount.checked_add(rhs.amount)?,
            basis: self.basis.clone(),
        })
    }
}

impl CanonicalRecord for BasisVolumeAmount {
    type Error = QtyError;
    const SCHEMA: &'static str = "forl.qty.volume.v1";

    fn encode(&self) -> Vec<u8> {
        let mut enc = encoder::<Self>();
        enc.field(&self.amount.value.to_le_bytes());
        enc.field(MicroBblUnit::UNIT_NAME.as_bytes());
        enc.field(&self.basis.encode_basis());
        enc.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = decoder::<Self>(bytes)?;
        let value = i128::from_le_bytes(d.fixed()?);
        if d.text()? != MicroBblUnit::UNIT_NAME {
            return Err(d.error(DecodeErrorKind::InvalidValue).into());
        }
        let basis = VolumeBasis::decode_basis(d.field()?)?;
        d.finish()?;
        Ok(Self::new(value, basis))
    }
}

/// The columns of an [`ElementVec`] and a [`StepDelta`] (FE-31). The last one holds the ash and every other element.
pub const ELEMENT_COLUMNS: [&str; 8] = ["C", "H", "S", "N", "O", "Ni", "V", "other"];

/// What has passed since the start, in each of the [`ELEMENT_COLUMNS`] (INV-QTY-06).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ElementVec(pub [i128; 8]);

/// What passed in one step. It widens into an [`ElementVec`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StepDelta(pub [i64; 8]);

impl ElementVec {
    pub const ZERO: Self = Self([0; 8]);

    fn plus(self, added: [i128; 8]) -> Result<Self, QtyError> {
        let mut sums = self.0;
        for ((sum, added), column) in sums.iter_mut().zip(added).zip(ELEMENT_COLUMNS) {
            let held = *sum;
            *sum = held.checked_add(added).ok_or(QtyError::ColumnOverflow {
                column,
                held,
                added,
            })?;
        }
        Ok(Self(sums))
    }

    /// Refuses (102) if any column would overflow, and names it with what it holds.
    pub fn checked_apply_delta(self, delta: StepDelta) -> Result<Self, QtyError> {
        self.plus(delta.0.map(i128::from))
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, QtyError> {
        self.plus(rhs.0)
    }
}

/// An exact fraction in lowest terms with a positive denominator (C0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rational {
    num: i128,
    den: NonZeroU128,
}

const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Rational {
    #[must_use]
    pub fn new(num: i128, den: NonZeroU128) -> Self {
        let shared = gcd(num.unsigned_abs(), den.get());
        let size = num.unsigned_abs() / shared;
        Self {
            num: if num < 0 {
                0i128.wrapping_sub_unsigned(size)
            } else {
                0i128.wrapping_add_unsigned(size)
            },
            den: NonZeroU128::new(den.get() / shared).expect("a divisor is no larger"),
        }
    }

    #[must_use]
    pub const fn from_int(num: i128) -> Self {
        Self {
            num,
            den: NonZeroU128::MIN,
        }
    }

    #[must_use]
    pub const fn num(self) -> i128 {
        self.num
    }

    #[must_use]
    pub const fn den(self) -> NonZeroU128 {
        self.den
    }

    /// `join` of the two numerators over the least common denominator, so that fractions of the same cent never overflow
    /// early.
    fn joined(self, rhs: Self, join: fn(i128, i128) -> Option<i128>) -> Option<Self> {
        let (a, b) = (self.den.get(), rhs.den.get());
        let shared = gcd(a, b);
        let left = self.num.checked_mul(i128::try_from(b / shared).ok()?)?;
        let right = rhs.num.checked_mul(i128::try_from(a / shared).ok()?)?;
        let den = NonZeroU128::new((a / shared).checked_mul(b)?)?;
        Some(Self::new(join(left, right)?, den))
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, QtyError> {
        self.joined(rhs, i128::checked_add)
            .ok_or(overflow("Rational::checked_add"))
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, QtyError> {
        self.joined(rhs, i128::checked_sub)
            .ok_or(overflow("Rational::checked_sub"))
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, QtyError> {
        // Reduced crosswise first: what cancels cannot overflow.
        let (a, b) = (Self::new(self.num, rhs.den), Self::new(rhs.num, self.den));
        let product = || Some((a.num.checked_mul(b.num)?, a.den.checked_mul(b.den)?));
        let (num, den) = product().ok_or(overflow("Rational::checked_mul"))?;
        Ok(Self::new(num, den))
    }

    pub(crate) fn put(self, enc: &mut Encoder) {
        enc.field(&self.num.to_le_bytes());
        enc.field(&self.den.get().to_le_bytes());
    }

    /// The caller compares the bytes, so that only lowest terms are read ([`canonical`]).
    pub(crate) fn take(d: &mut Decoder<'_>) -> Result<Self, QtyError> {
        let num = i128::from_le_bytes(d.fixed()?);
        let den = NonZeroU128::new(u128::from_le_bytes(d.fixed()?));
        let den = den.ok_or_else(|| d.error(DecodeErrorKind::InvalidValue))?;
        Ok(Self::new(num, den))
    }
}
