//! Money (plan §57.4, C0; INV-QTY-05 and -07; BD-043.3). Prices and exchange rates are exact fractions. What they give is
//! an [`ExactMoney`], and only a rounding at a declared [`RoundingPoint`] turns that into whole minor units. The volumes of
//! a custody ticket are rounded by the same rule ([`round_volume`]).

use crate::exact::{
    Amount, BasisVolumeAmount, ExactUnit, Rational, WholeUnit, canonical, decoder, encoder,
    overflow,
};
use crate::unit::{BasisTag, MeasureUnitId, QtyError, QtyLaw};
use crate::units::{Dim, VolumeDim, VolumeFlowDim};
use crate::volume::VolumeBasis;
use forl_types::{AxisStamp, CanonicalRecord, DecodeErrorKind, Decoder, Encoder};
use std::fmt;
use std::marker::PhantomData;
use std::num::{NonZeroU64, NonZeroU128};
use std::str::FromStr;

/// Strict 3-letter ISO-4217 uppercase ASCII currency code (e.g. `"USD"`, `"CAD"`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurrencyId(String);

impl CurrencyId {
    pub fn parse(raw: &str) -> Result<Self, QtyError> {
        if raw.len() == 3 && raw.bytes().all(|b| b.is_ascii_uppercase()) {
            Ok(Self(raw.to_owned()))
        } else {
            Err(QtyError::InvalidDomain {
                field: "CurrencyId",
                detail: "expected 3 uppercase ASCII letters (ISO-4217)",
            })
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn require_same(&self, other: &Self) -> Result<(), QtyError> {
        if self == other {
            return Ok(());
        }
        Err(QtyError::CurrencyMismatch {
            left: self.to_string(),
            right: other.to_string(),
        })
    }

    fn take(d: &mut Decoder<'_>) -> Result<Self, QtyError> {
        let read = Self::parse(d.text()?);
        read.map_err(|_| d.error(DecodeErrorKind::InvalidValue).into())
    }
}

impl FromStr for CurrencyId {
    type Err = QtyError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl fmt::Display for CurrencyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

mod sealed {
    pub trait Sealed {
        const CODE: &'static str;
    }
}

/// A currency that a type names, for an [`Amount`] of [`MinorUnit`]s. [`Money`] holds any currency.
pub trait Currency: sealed::Sealed {}

macro_rules! currency {
    ($name:ident, $code:literal) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name;
        impl sealed::Sealed for $name {
            const CODE: &'static str = $code;
        }
        impl Currency for $name {}
    };
}

currency!(Usd, "USD");
currency!(Cad, "CAD");

/// The cent of a [`Currency`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MinorUnit<C: Currency>(PhantomData<C>);

impl<C: Currency> ExactUnit for MinorUnit<C> {
    const UNIT_NAME: &'static str = C::CODE;
}

impl<C: Currency> WholeUnit for MinorUnit<C> {}

impl<C: Currency> From<Amount<MinorUnit<C>>> for Money {
    fn from(amount: Amount<MinorUnit<C>>) -> Self {
        Self::new(amount.value(), CurrencyId(C::CODE.to_owned()))
    }
}

/// Whole minor units, such as cents (C0, INV-QTY-05).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Money {
    pub minor: i128,
    pub ccy: CurrencyId,
}

impl Money {
    #[must_use]
    pub const fn new(minor: i128, ccy: CurrencyId) -> Self {
        Self { minor, ccy }
    }

    pub fn checked_add(&self, rhs: &Self) -> Result<Self, QtyError> {
        self.ccy.require_same(&rhs.ccy)?;
        let minor = self.minor.checked_add(rhs.minor);
        let minor = minor.ok_or(overflow("Money::checked_add"))?;
        Ok(Self::new(minor, self.ccy.clone()))
    }

    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, QtyError> {
        self.ccy.require_same(&rhs.ccy)?;
        let minor = self.minor.checked_sub(rhs.minor);
        let minor = minor.ok_or(overflow("Money::checked_sub"))?;
        Ok(Self::new(minor, self.ccy.clone()))
    }
}

impl CanonicalRecord for Money {
    type Error = QtyError;
    const SCHEMA: &'static str = "forl.qty.money.v1";

    fn encode(&self) -> Vec<u8> {
        let mut enc = encoder::<Self>();
        enc.field(&self.minor.to_le_bytes());
        enc.field(self.ccy.0.as_bytes());
        enc.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = decoder::<Self>(bytes)?;
        let minor = i128::from_le_bytes(d.fixed()?);
        let ccy = CurrencyId::take(&mut d)?;
        d.finish()?;
        Ok(Self::new(minor, ccy))
    }
}

/// Money that nobody has rounded: a fraction of minor units. [`round_money`] makes [`Money`] of it, and no other function here
/// does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactMoney {
    pub minor: Rational,
    pub ccy: CurrencyId,
}

impl ExactMoney {
    #[must_use]
    pub const fn new(minor: Rational, ccy: CurrencyId) -> Self {
        Self { minor, ccy }
    }

    pub fn checked_add(&self, rhs: &Self) -> Result<Self, QtyError> {
        self.ccy.require_same(&rhs.ccy)?;
        Ok(Self::new(
            self.minor.checked_add(rhs.minor)?,
            self.ccy.clone(),
        ))
    }
}

impl From<&Money> for ExactMoney {
    fn from(money: &Money) -> Self {
        Self::new(Rational::from_int(money.minor), money.ccy.clone())
    }
}

/// A fraction in lowest terms, so that a price and a rate have one encoding each.
fn lowest(num: i128, den: NonZeroU64) -> (i128, NonZeroU64) {
    let lowest = Rational::new(num, den.into());
    let den = NonZeroU64::try_from(lowest.den()).expect("a divisor is no larger");
    (lowest.num(), den)
}

/// The two numbers of a price or a rate, as the record has them.
fn take_ratio(d: &mut Decoder<'_>) -> Result<(i128, NonZeroU64), QtyError> {
    let num = i128::from_le_bytes(d.fixed()?);
    let den = NonZeroU64::new(u64::from_le_bytes(d.fixed()?));
    let den = den.ok_or_else(|| d.error(DecodeErrorKind::InvalidValue))?;
    Ok((num, den))
}

/// `num / den` minor units for one `per` (§57.4). A price by volume says for which barrel it is, and no other price has a
/// basis. There is none by the barrel a day, because it could not say whether a stream day or a calendar day is meant. A negative price is a price: where one may not be, the owner of that domain refuses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitPrice {
    num: i128,
    den: NonZeroU64,
    ccy: CurrencyId,
    per: MeasureUnitId,
    basis: Option<VolumeBasis>,
}

impl UnitPrice {
    pub fn new(
        num: i128,
        den: NonZeroU64,
        ccy: CurrencyId,
        per: MeasureUnitId,
        basis: Option<VolumeBasis>,
    ) -> Result<Self, QtyError> {
        if per.row().dimension == VolumeFlowDim::NAME {
            return Err(QtyError::BasisMismatch {
                law: QtyLaw::InvQty01,
                detail: format!("a price per {per} cannot say which day it means"),
            });
        }
        let by_volume = per.row().dimension == VolumeDim::NAME;
        if by_volume != basis.is_some() {
            return Err(QtyError::BasisMismatch {
                law: QtyLaw::InvQty01,
                detail: if by_volume {
                    format!("a price per {per} has to say on which volume basis")
                } else {
                    format!("a price per {per} has no volume basis")
                },
            });
        }
        let (num, den) = lowest(num, den);
        Ok(Self {
            num,
            den,
            ccy,
            per,
            basis,
        })
    }

    #[must_use]
    pub const fn num(&self) -> i128 {
        self.num
    }

    #[must_use]
    pub const fn den(&self) -> NonZeroU64 {
        self.den
    }

    #[must_use]
    pub const fn ccy(&self) -> &CurrencyId {
        &self.ccy
    }

    #[must_use]
    pub const fn per(&self) -> &MeasureUnitId {
        &self.per
    }

    #[must_use]
    pub const fn basis(&self) -> Option<&VolumeBasis> {
        self.basis.as_ref()
    }

    /// What `amount` costs, exactly. It may be counted in another unit of the same dimension: a price per gallon goes with
    /// micro-barrels. `basis` is that of a volume, and has to be the price's (105).
    pub fn cost<U: ExactUnit>(
        &self,
        amount: Amount<U>,
        basis: Option<&VolumeBasis>,
    ) -> Result<ExactMoney, QtyError> {
        let counted = MeasureUnitId::parse(U::UNIT_NAME)?;
        let (counted, per) = (counted.row(), self.per.row());
        if counted.dimension != per.dimension {
            return Err(QtyError::WrongDimension {
                unit: counted.id,
                measures: counted.dimension,
                wanted: per.dimension,
            });
        }
        match (&self.basis, basis) {
            (Some(priced), Some(basis)) => priced.require_same(basis, "a price and a volume")?,
            (None, None) => {}
            (priced, basis) => {
                return Err(QtyError::BasisMismatch {
                    law: QtyLaw::InvQty01,
                    detail: format!("the price is for {priced:?} and the amount is {basis:?}"),
                });
            }
        }
        // Both scales are positive fractions of one base unit, so this many `per` are in one `U`.
        let one =
            ratio(counted.scale.0, counted.scale.1).checked_mul(ratio(per.scale.1, per.scale.0))?;
        let minor = Rational::new(self.num, self.den.into())
            .checked_mul(one)?
            .checked_mul(Rational::from_int(amount.value()))?;
        Ok(ExactMoney::new(minor, self.ccy.clone()))
    }
}

fn ratio(num: i64, den: i64) -> Rational {
    let den = NonZeroU128::new(den.unsigned_abs().into());
    Rational::new(num.into(), den.expect("a scale is positive"))
}

impl CanonicalRecord for UnitPrice {
    type Error = QtyError;
    const SCHEMA: &'static str = "forl.qty.unit_price.v1";

    fn encode(&self) -> Vec<u8> {
        let mut enc = encoder::<Self>();
        enc.field(&self.num.to_le_bytes());
        enc.field(&self.den.get().to_le_bytes());
        enc.field(self.ccy.0.as_bytes());
        enc.field(self.per.as_str().as_bytes());
        let basis = self.basis.as_ref().map(BasisTag::encode_basis);
        enc.field(&basis.unwrap_or_default());
        enc.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = decoder::<Self>(bytes)?;
        let (num, den) = take_ratio(&mut d)?;
        let ccy = CurrencyId::take(&mut d)?;
        let per = MeasureUnitId::parse(d.text()?);
        let per = per.map_err(|_| d.error(DecodeErrorKind::InvalidValue))?;
        let basis = match d.field()? {
            [] => None,
            basis => Some(VolumeBasis::decode_basis(basis)?),
        };
        let bad = d.error(DecodeErrorKind::InvalidValue);
        d.finish()?;
        canonical(Self::new(num, den, ccy, per, basis), bytes, bad)
    }
}

/// `num / den` minor units of `to` for one of `from` (§57.4). A public rate is stamped in UTC, a game's in its own time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FxRate {
    num: i128,
    den: NonZeroU64,
    from: CurrencyId,
    to: CurrencyId,
    stamp: AxisStamp,
}

impl FxRate {
    pub fn new(
        num: i128,
        den: NonZeroU64,
        from: CurrencyId,
        to: CurrencyId,
        stamp: AxisStamp,
    ) -> Result<Self, QtyError> {
        let invalid = |field, detail| Err(QtyError::InvalidDomain { field, detail });
        if num <= 0 {
            return invalid("FxRate.num", "an exchange rate is positive");
        }
        if from == to {
            return invalid("FxRate.to", "a rate leads to another currency");
        }
        let (num, den) = lowest(num, den);
        Ok(Self {
            num,
            den,
            from,
            to,
            stamp,
        })
    }

    #[must_use]
    pub const fn num(&self) -> i128 {
        self.num
    }

    #[must_use]
    pub const fn den(&self) -> NonZeroU64 {
        self.den
    }

    #[must_use]
    pub const fn from(&self) -> &CurrencyId {
        &self.from
    }

    #[must_use]
    pub const fn to(&self) -> &CurrencyId {
        &self.to
    }

    #[must_use]
    pub const fn stamp(&self) -> &AxisStamp {
        &self.stamp
    }

    /// The same money in the other currency, exactly. `at` is the time of the money. A rate on another axis, or of another
    /// world, is refused (109, by the rule of forl-types). Whether the rate was known by then is the caller's to ask.
    pub fn convert(&self, money: &ExactMoney, at: &AxisStamp) -> Result<ExactMoney, QtyError> {
        self.stamp.axis().check_as_of(at.axis())?;
        self.from.require_same(&money.ccy)?;
        let rate = Rational::new(self.num, self.den.into());
        Ok(ExactMoney::new(
            money.minor.checked_mul(rate)?,
            self.to.clone(),
        ))
    }
}

impl CanonicalRecord for FxRate {
    type Error = QtyError;
    const SCHEMA: &'static str = "forl.qty.fx_rate.v1";

    fn encode(&self) -> Vec<u8> {
        let mut enc = encoder::<Self>();
        enc.field(&self.num.to_le_bytes());
        enc.field(&self.den.get().to_le_bytes());
        enc.field(self.from.0.as_bytes());
        enc.field(self.to.0.as_bytes());
        enc.field(&self.stamp.encode());
        enc.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = decoder::<Self>(bytes)?;
        let (num, den) = take_ratio(&mut d)?;
        let (from, to) = (CurrencyId::take(&mut d)?, CurrencyId::take(&mut d)?);
        let stamp = AxisStamp::decode(d.field()?);
        let bad = d.error(DecodeErrorKind::InvalidValue);
        let stamp = stamp.map_err(|_| bad.clone())?;
        d.finish()?;
        canonical(Self::new(num, den, from, to, stamp), bytes, bad)
    }
}

/// How a [`RoundingRule`] rounds (§57.4). Each mode rounds a debt as it rounds a claim: the two books of one sale agree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingMode {
    /// To the nearest, and from the middle to the even multiple.
    HalfEven,
    /// To the nearest, and from the middle away from zero.
    HalfUp,
    /// Towards zero.
    Down,
    /// Away from zero.
    Up,
}

impl RoundingMode {
    const ALL: [Self; 4] = [Self::HalfEven, Self::HalfUp, Self::Down, Self::Up];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::HalfEven => "half_even",
            Self::HalfUp => "half_up",
            Self::Down => "down",
            Self::Up => "up",
        }
    }
}

/// Where a rule may round (INV-QTY-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingPoint {
    FaSlot,
    Invoice,
    CustodyTicket,
    Report,
}

impl RoundingPoint {
    const ALL: [Self; 4] = [
        Self::FaSlot,
        Self::Invoice,
        Self::CustodyTicket,
        Self::Report,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::FaSlot => "fa_slot",
            Self::Invoice => "invoice",
            Self::CustodyTicket => "custody_ticket",
            Self::Report => "report",
        }
    }
}

/// How and where to round, and to multiples of how many minor units (§57.4). A rule without its point is no rule:
///
/// ```compile_fail,E0063
/// use forl_qty::{RoundingMode, RoundingRule};
/// let nowhere = RoundingRule { mode: RoundingMode::HalfEven, granularity_minor: 1 };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundingRule {
    pub mode: RoundingMode,
    pub granularity_minor: u32,
    pub at: RoundingPoint,
}

impl RoundingRule {
    fn put(self, enc: &mut Encoder) {
        enc.field(self.mode.name().as_bytes());
        enc.field(&self.granularity_minor.to_le_bytes());
        enc.field(self.at.name().as_bytes());
    }

    fn take(d: &mut Decoder<'_>) -> Result<Self, QtyError> {
        let name = d.text()?;
        let mode = RoundingMode::ALL.into_iter().find(|m| m.name() == name);
        let mode = mode.ok_or_else(|| d.error(DecodeErrorKind::InvalidValue))?;
        let granularity_minor = u32::from_le_bytes(d.fixed()?);
        let name = d.text()?;
        let at = RoundingPoint::ALL.into_iter().find(|p| p.name() == name);
        let at = at.ok_or_else(|| d.error(DecodeErrorKind::InvalidValue))?;
        Ok(Self {
            mode,
            granularity_minor,
            at,
        })
    }
}

/// The record of one rounding (INV-QTY-07). Only [`round_money`] and [`round_volume`] make one, so its residual is always
/// `exact - rounded`, and the roundings of a book add up to what they left out. The fractions count minor units of the
/// money, or micro-barrels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundingEvent<T = Money> {
    rule: RoundingRule,
    exact: Rational,
    rounded: T,
    residual: Rational,
}

impl<T> RoundingEvent<T> {
    #[must_use]
    pub const fn rule(&self) -> RoundingRule {
        self.rule
    }

    #[must_use]
    pub const fn exact(&self) -> Rational {
        self.exact
    }

    #[must_use]
    pub const fn rounded(&self) -> &T {
        &self.rounded
    }

    #[must_use]
    pub const fn residual(&self) -> Rational {
        self.residual
    }
}

impl CanonicalRecord for RoundingEvent {
    type Error = QtyError;
    const SCHEMA: &'static str = "forl.qty.rounding_event.v1";

    fn encode(&self) -> Vec<u8> {
        let mut enc = encoder::<Self>();
        self.rule.put(&mut enc);
        self.exact.put(&mut enc);
        enc.field(&self.rounded.minor.to_le_bytes());
        enc.field(self.rounded.ccy.0.as_bytes());
        self.residual.put(&mut enc);
        enc.into_bytes()
    }

    /// Rounds again, and refuses a record that says something else.
    fn decode(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = decoder::<Self>(bytes)?;
        let rule = RoundingRule::take(&mut d)?;
        let exact = Rational::take(&mut d)?;
        let _rounded: [u8; 16] = d.fixed()?;
        let ccy = CurrencyId::take(&mut d)?;
        Rational::take(&mut d)?;
        let bad = d.error(DecodeErrorKind::InvalidValue);
        d.finish()?;
        let again = round_money(rule, &ExactMoney::new(exact, ccy));
        canonical(again.map(|(_, event)| event), bytes, bad)
    }
}

impl CanonicalRecord for RoundingEvent<BasisVolumeAmount> {
    type Error = QtyError;
    const SCHEMA: &'static str = "forl.qty.volume_rounding_event.v1";

    fn encode(&self) -> Vec<u8> {
        let mut enc = encoder::<Self>();
        self.rule.put(&mut enc);
        self.exact.put(&mut enc);
        enc.field(&self.rounded.encode());
        self.residual.put(&mut enc);
        enc.into_bytes()
    }

    /// Rounds again, and refuses a record that says something else.
    fn decode(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = decoder::<Self>(bytes)?;
        let rule = RoundingRule::take(&mut d)?;
        let exact = Rational::take(&mut d)?;
        let rounded = BasisVolumeAmount::decode(d.field()?)?;
        Rational::take(&mut d)?;
        let bad = d.error(DecodeErrorKind::InvalidValue);
        d.finish()?;
        let again = round_volume(rule, exact, &rounded.basis);
        canonical(again.map(|(_, event)| event), bytes, bad)
    }
}

/// Round at the rule's [`RoundingPoint`], and keep what that leaves out (INV-QTY-07).
pub fn round_money(
    rule: RoundingRule,
    exact: &ExactMoney,
) -> Result<(Money, RoundingEvent), QtyError> {
    let money = |minor| Money::new(minor, exact.ccy.clone());
    round(rule, exact.minor, "round_money", money)
}

/// Round micro-barrels to multiples of `rule.granularity_minor` of them: a hundredth of a barrel is 10,000.
pub fn round_volume(
    rule: RoundingRule,
    exact: Rational,
    basis: &VolumeBasis,
) -> Result<(BasisVolumeAmount, RoundingEvent<BasisVolumeAmount>), QtyError> {
    let volume = |micro_bbl| BasisVolumeAmount::new(micro_bbl, basis.clone());
    round(rule, exact, "round_volume", volume)
}

fn round<T: Clone>(
    rule: RoundingRule,
    exact: Rational,
    what: &'static str,
    made: impl Fn(i128) -> T,
) -> Result<(T, RoundingEvent<T>), QtyError> {
    let step = u128::from(rule.granularity_minor);
    if step == 0 {
        return Err(QtyError::InvalidDomain {
            field: "RoundingRule.granularity_minor",
            detail: "nothing is a multiple of zero",
        });
    }
    let (den, negative) = (exact.den(), exact.num() < 0);
    let signed = |size: u128, negative: bool| {
        if negative {
            0i128.checked_sub_unsigned(size)
        } else {
            0i128.checked_add_unsigned(size)
        }
    };
    let rounded = || {
        let whole = den.get().checked_mul(step)?;
        // The size alone, so that both signs round alike.
        let size = exact.num().unsigned_abs();
        let (steps, rest) = (size / whole, size % whole);
        let up = match rule.mode {
            RoundingMode::Down => false,
            RoundingMode::Up => rest > 0,
            RoundingMode::HalfUp => rest >= whole - rest,
            RoundingMode::HalfEven => {
                rest > whole - rest || (rest == whole - rest && steps % 2 == 1)
            }
        };
        let minor = (steps + u128::from(up)).checked_mul(step)?;
        // What was cut off has the sign of the amount, and what was put on has the other.
        let residual = if up { whole - rest } else { rest };
        Some((signed(minor, negative)?, signed(residual, negative != up)?))
    };
    let (count, residual) = rounded().ok_or(overflow(what))?;
    let there = made(count);
    let event = RoundingEvent {
        rule,
        exact,
        rounded: there.clone(),
        residual: Rational::new(residual, den),
    };
    Ok((there, event))
}
