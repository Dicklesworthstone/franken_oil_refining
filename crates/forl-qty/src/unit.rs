//! §57.4 core quantity types, `MeasureUnitId`, `Additivity`, INV-QTY law table, and W-QTY-1 blending (BD-043.1).

use crate::units::{
    ApiGravityDim, Dim, DimensionlessDim, EnergyDim, MassDim, MolesDim, UNITS, UnitRow, VolumeDim,
};
use forl_types::{
    DecodeError, DecodeErrorKind, Decoder, Encoder, IdError, KeyToken, Refusal,
    RefusalAdapterError, TimeRefusal,
};
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

/// Domain tag for canonical C1 `Quantity` encoding (§62.3).
pub const QUANTITY_DOMAIN: &str = "forl.qty.quantity.v1";

/// The eight §57.5 quantity conservation and basis laws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum QtyLaw {
    /// No combination of differing VolumeBasis; stage change only TOV -> GOV -> GSV -> NSV.
    InvQty01,
    /// IdealVol60 is never reconciled as conserved.
    InvQty02,
    /// Properties combine only through their Additivity tag; NonAdditive without card refuses.
    InvQty03,
    /// Custody-grade VCF conversion requires an admitted custody card/table.
    InvQty04,
    /// Money and inventory are never bare f64 (L-6).
    InvQty05,
    /// Cumulative ledgers use i128 and deltas use i64 with checked widening (never wrap).
    InvQty06,
    /// Rounding happens only at a declared RoundingPoint, recording a RoundingEvent.
    InvQty07,
    /// Mass in air and mass in vacuum never mix without explicit buoyancy conversion.
    InvQty08,
}

impl QtyLaw {
    pub const ALL: [Self; 8] = [
        Self::InvQty01,
        Self::InvQty02,
        Self::InvQty03,
        Self::InvQty04,
        Self::InvQty05,
        Self::InvQty06,
        Self::InvQty07,
        Self::InvQty08,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::InvQty01 => "INV-QTY-01",
            Self::InvQty02 => "INV-QTY-02",
            Self::InvQty03 => "INV-QTY-03",
            Self::InvQty04 => "INV-QTY-04",
            Self::InvQty05 => "INV-QTY-05",
            Self::InvQty06 => "INV-QTY-06",
            Self::InvQty07 => "INV-QTY-07",
            Self::InvQty08 => "INV-QTY-08",
        }
    }

    /// The codes by which §57.5 says that a breach is refused. This crate raises 101, 102, 105, 113 and 209 itself,
    /// and 106 for a card outside its box (erratum E-M0-01). It has no basis map, no books and no licensed bytes, so 104, 112, 508 and 832 belong to others.
    pub const fn refusals(self) -> &'static [u16] {
        match self {
            Self::InvQty01 => &[104, 105],
            Self::InvQty02 => &[101],
            // 112 comes from forl-assay, for an operand that is a bare grade name.
            Self::InvQty03 => &[113, 112],
            // 508 when licensed bytes would leave their scope.
            Self::InvQty04 => &[209, 508],
            // Lint L-6 stops the build.
            Self::InvQty05 => &[],
            Self::InvQty06 => &[102],
            // At the books, as the residual of a waterfall.
            Self::InvQty07 => &[832],
            Self::InvQty08 => &[105],
        }
    }
}

/// Errors raised by `forl-qty` domain laws (S0 pure errors; never silently clamp).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QtyError {
    /// A key that is no strict string (511, raised by forl-types).
    Id(IdError),
    /// A proper key that the table of units does not have.
    UndeclaredUnit {
        input: String,
    },
    WrongDimension {
        unit: &'static str,
        measures: &'static str,
        wanted: &'static str,
    },
    /// A unit that an integer `Amount` counts, asked to hold a float (INV-QTY-05).
    CountedUnit {
        unit: &'static str,
    },
    NonFiniteFloat {
        field: &'static str,
    },
    UnitMismatch {
        left: MeasureUnitId,
        right: MeasureUnitId,
    },
    BasisMismatch {
        law: QtyLaw,
        detail: String,
    },
    AdditivityRefused {
        law: QtyLaw,
        detail: String,
    },
    StageTransitionIllegal {
        from: &'static str,
        to: &'static str,
    },
    IdealVolumeNotConserved,
    CustodyCardRequired {
        detail: String,
    },
    /// An input for which a card was not made (106).
    OutsideValidityBox {
        card: String,
        detail: String,
    },
    Overflow {
        law: QtyLaw,
        detail: &'static str,
    },
    /// A column of an element ledger that has no room for what is added (INV-QTY-06).
    ColumnOverflow {
        column: &'static str,
        held: i128,
        added: i128,
    },
    CurrencyMismatch {
        left: String,
        right: String,
    },
    /// Two time axes, or two worlds (109, raised by forl-types).
    Time(TimeRefusal),
    InvalidDomain {
        field: &'static str,
        detail: &'static str,
    },
    /// Bytes that are no canonical quantity (902, raised by forl-types).
    Decode(DecodeError),
}

impl From<TimeRefusal> for QtyError {
    fn from(error: TimeRefusal) -> Self {
        Self::Time(error)
    }
}

impl From<DecodeError> for QtyError {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}

/// The refusals that this crate may raise, and those of forl-types that it relays.
impl TryFrom<&QtyError> for Refusal {
    type Error = RefusalAdapterError;

    fn try_from(error: &QtyError) -> Result<Self, Self::Error> {
        let what = error.to_string();
        Ok(match error {
            QtyError::Id(error) => Refusal::try_from(error)?,
            QtyError::Decode(error) => Refusal::try_from(error)?,
            QtyError::IdealVolumeNotConserved => Refusal::new(101, None, "forl-qty", what)?,
            QtyError::Time(error) => Refusal::try_from(error)?,
            QtyError::Overflow { .. } | QtyError::ColumnOverflow { .. } => {
                Refusal::new(102, None, "forl-qty", what)?
            }
            QtyError::BasisMismatch { .. } | QtyError::StageTransitionIllegal { .. } => {
                Refusal::new(105, None, "forl-qty", what)?
            }
            QtyError::AdditivityRefused { .. } => Refusal::new(113, None, "forl-qty", what)?,
            QtyError::CustodyCardRequired { .. } => Refusal::new(209, None, "forl-qty", what)?,
            QtyError::OutsideValidityBox { .. } => Refusal::new(106, None, "forl-qty", what)?,
            _ => {
                return Err(RefusalAdapterError::Unregistered {
                    kind: "QtyError",
                    what,
                });
            }
        })
    }
}

impl fmt::Display for QtyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(error) => error.fmt(f),
            Self::UndeclaredUnit { input } => {
                write!(f, "registries/units.toml has no unit {input:?}")
            }
            Self::WrongDimension {
                unit,
                measures,
                wanted,
            } => write!(f, "{unit} measures {measures}, not {wanted}"),
            Self::CountedUnit { unit } => {
                write!(
                    f,
                    "INV-QTY-05: {unit} is counted in integers, never held in a float"
                )
            }
            Self::NonFiniteFloat { field } => {
                write!(f, "non-finite float rejected in {field}")
            }
            Self::UnitMismatch { left, right } => {
                write!(f, "unit mismatch: {left} != {right}")
            }
            Self::BasisMismatch { law, detail } => write!(f, "{}: {detail}", law.id()),
            Self::AdditivityRefused { law, detail } => write!(f, "{}: {detail}", law.id()),
            Self::StageTransitionIllegal { from, to } => {
                write!(
                    f,
                    "INV-QTY-01: illegal volume stage transition {from} -> {to}"
                )
            }
            Self::IdealVolumeNotConserved => {
                write!(
                    f,
                    "INV-QTY-02: IdealVol60 is non-conserved and cannot enter a closed volume balance"
                )
            }
            Self::CustodyCardRequired { detail } => {
                write!(f, "INV-QTY-04: custody-grade VCF card required: {detail}")
            }
            Self::OutsideValidityBox { card, detail } => {
                write!(f, "card {card} does not hold here: {detail}")
            }
            Self::Overflow { law, detail } => {
                write!(f, "{}: arithmetic overflow ({detail})", law.id())
            }
            Self::CurrencyMismatch { left, right } => {
                write!(f, "currency mismatch: {left} != {right}")
            }
            Self::ColumnOverflow {
                column,
                held,
                added,
            } => write!(
                f,
                "INV-QTY-06: the {column} column holds {held} and has no room for {added}"
            ),
            Self::Time(error) => error.fmt(f),
            Self::InvalidDomain { field, detail } => write!(f, "invalid {field}: {detail}"),
            Self::Decode(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for QtyError {}

fn key(kind: &'static str, raw: &str) -> Result<KeyToken, QtyError> {
    KeyToken::parse(raw).map_err(|mut error| {
        error.kind = kind;
        QtyError::Id(error)
    })
}

/// A unit of the table [`UNITS`] (P2R ruling R2-15: never `forl_types::UnitId`, which names a unit of a refinery).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeasureUnitId(&'static UnitRow);

impl MeasureUnitId {
    /// The unit with exactly this id. Nothing is trimmed, folded or guessed.
    pub fn parse(raw: &str) -> Result<Self, QtyError> {
        let id = key("MeasureUnitId", raw)?;
        match UNITS.iter().find(|row| row.id == id.as_str()) {
            Some(row) => Ok(Self(row)),
            None => Err(QtyError::UndeclaredUnit { input: raw.into() }),
        }
    }

    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.0.id
    }

    #[must_use]
    pub const fn row(&self) -> &'static UnitRow {
        self.0
    }
}

impl FromStr for MeasureUnitId {
    type Err = QtyError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl fmt::Display for MeasureUnitId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

macro_rules! card_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(KeyToken);

        impl $name {
            pub fn parse(raw: &str) -> Result<Self, QtyError> {
                key(stringify!($name), raw).map(Self)
            }

            #[must_use]
            pub fn as_str(&self) -> &str {
                self.0.as_str()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

card_id! {
    /// The card of a blend rule. The cards belong to the crate that owns the rule (plan §60.3: forl-stream); here the id
    /// is opaque and nothing looks it up.
    BlendRuleCardId
}
card_id! {
    /// The card by which light and heavy volumes shrink when they mix ([`ShrinkageCard`](crate::ShrinkageCard)).
    ShrinkageCardId
}

card_id! {
    /// A rule by which an observed volume becomes a standard one ([`VcfRuleCard`](crate::VcfRuleCard)).
    VcfRuleId
}
card_id! {
    /// The place where an operator installs a licensed table of their own (OPEN-OWN-04).
    UserTableHookId
}
card_id! {
    /// A kind of stream for which a [`ShrinkageCard`](crate::ShrinkageCard) was made, as `crude` or `natural_gasoline`.
    StreamClass
}
card_id! {
    /// The group of readings that share one meter's bias ([`VolumeReading`](crate::VolumeReading)).
    BiasGroupId
}
card_id! {
    /// The claim behind a calibration. Claims belong to forl-claim; here the id is opaque.
    ClaimRef
}
card_id! {
    /// The record that an uncertainty comes from.
    UncertaintyRef
}
card_id! {
    /// The permit behind a permitted capacity.
    PermitRef
}
card_id! {
    /// The regulator's form that a value is reported on.
    FormId
}

/// Basis tag marker trait for [`Quantity`]. A refusal shows both bases, so a basis can be printed.
pub trait BasisTag: Clone + fmt::Debug + PartialEq + Eq {
    /// True for [`NoBasis`] alone. Every other basis encodes to bytes, or [`Quantity::new`] refuses it.
    const NONE: bool = false;
    /// The law that keeps two of these bases apart.
    const LAW: QtyLaw = QtyLaw::InvQty01;
    /// Refuses a state that cannot be, if the type can hold one. [`Quantity::new`] asks.
    fn check(&self) -> Result<(), QtyError> {
        Ok(())
    }
    fn encode_basis(&self) -> Vec<u8>;
    /// The basis with exactly these bytes. A state that contradicts itself is refused (105), and other bytes that are no
    /// basis are too (902).
    fn decode_basis(bytes: &[u8]) -> Result<Self, QtyError>;

    /// Refuse another basis (105). The refusal names the law and shows both.
    fn require_same(&self, other: &Self, what: &str) -> Result<(), QtyError> {
        if self == other {
            return Ok(());
        }
        Err(QtyError::BasisMismatch {
            law: Self::LAW,
            detail: format!("differing bases of {what}: {self:?} and {other:?}"),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoBasis;

impl BasisTag for NoBasis {
    const NONE: bool = true;
    fn encode_basis(&self) -> Vec<u8> {
        Vec::new()
    }
    fn decode_basis(bytes: &[u8]) -> Result<Self, QtyError> {
        Decoder::new("forl.qty.no_basis", bytes).finish()?;
        Ok(Self)
    }
}

/// Canonicalize a finite `f64` for C1 records (`-0.0 -> +0.0`; NaN/Inf rejected).
pub fn canonical_f64(value: f64, field: &'static str) -> Result<f64, QtyError> {
    if !value.is_finite() {
        return Err(QtyError::NonFiniteFloat { field });
    }
    if value == 0.0 { Ok(0.0) } else { Ok(value) }
}

/// Dimensioned, basis-tagged engineering quantity (§57.4; boundary/property use, never money or inventory).
#[derive(Clone, Debug)]
pub struct Quantity<D: Dim, B: BasisTag = NoBasis> {
    value: f64,
    unit: MeasureUnitId,
    basis: B,
    _d: PhantomData<D>,
}

impl<D: Dim, B: BasisTag> PartialEq for Quantity<D, B> {
    fn eq(&self, other: &Self) -> bool {
        self.value.to_bits() == other.value.to_bits()
            && self.unit == other.unit
            && self.basis == other.basis
    }
}

impl<D: Dim, B: BasisTag> Eq for Quantity<D, B> {}

impl<D: Dim, B: BasisTag> Quantity<D, B> {
    /// Refuses a unit of another dimension, one that is counted in integers, a basis that cannot be, and one without
    /// bytes, which would read back as none.
    pub fn new(value: f64, unit: MeasureUnitId, basis: B) -> Result<Self, QtyError> {
        let row = unit.row();
        if row.dimension != D::NAME {
            return Err(QtyError::WrongDimension {
                unit: row.id,
                measures: row.dimension,
                wanted: D::NAME,
            });
        }
        if row.counted_by.is_some() {
            return Err(QtyError::CountedUnit { unit: row.id });
        }
        basis.check()?;
        if B::NONE != basis.encode_basis().is_empty() {
            return Err(QtyError::InvalidDomain {
                field: "Quantity.basis",
                detail: "a basis has bytes, and NoBasis has none",
            });
        }
        let value = canonical_f64(value, "Quantity.value")?;
        Ok(Self {
            value,
            unit,
            basis,
            _d: PhantomData,
        })
    }

    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }

    #[must_use]
    pub fn unit(&self) -> &MeasureUnitId {
        &self.unit
    }

    #[must_use]
    pub fn basis(&self) -> &B {
        &self.basis
    }

    /// Whether both have one unit and one basis, without which nothing combines them.
    fn like(&self, rhs: &Self) -> Result<(), QtyError> {
        if self.unit != rhs.unit {
            return Err(QtyError::UnitMismatch {
                left: self.unit.clone(),
                right: rhs.unit.clone(),
            });
        }
        self.basis.require_same(&rhs.basis, D::NAME)
    }

    /// Add two quantities only when both `unit` and `basis` match. Two temperatures, pressures or gravities have no sum.
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, QtyError> {
        self.like(rhs)?;
        if !SUMS.contains(&D::NAME) {
            return Err(additivity_refused(format!(
                "two values of {} have no sum",
                D::NAME
            )));
        }
        Self::new(
            self.value + rhs.value,
            self.unit.clone(),
            self.basis.clone(),
        )
    }

    /// Canonical C1 encoding: schema tag, dimension name, IEEE-754 LE bits, unit id, basis bytes (§62.3).
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(QUANTITY_DOMAIN.as_bytes());
        enc.field(D::NAME.as_bytes());
        enc.field(&self.value.to_bits().to_le_bytes());
        enc.field(self.unit.as_str().as_bytes());
        enc.field(&self.basis.encode_basis());
        enc.into_bytes()
    }

    /// The quantity with exactly these bytes: 902 for bytes that are none, 105 for a basis that contradicts itself.
    pub fn decode(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = Decoder::new(QUANTITY_DOMAIN, bytes);
        if d.text()? != QUANTITY_DOMAIN {
            return Err(d.error(DecodeErrorKind::UnknownVersion).into());
        }
        if d.text()? != D::NAME {
            return Err(d.error(DecodeErrorKind::InvalidValue).into());
        }
        let value = f64::from_bits(u64::from_le_bytes(d.fixed()?));
        if !value.is_finite() || (value == 0.0 && value.is_sign_negative()) {
            return Err(d.error(DecodeErrorKind::InvalidValue).into());
        }
        // A unit that is unknown, counted or of another dimension makes the bytes no quantity (902).
        let unit = MeasureUnitId::parse(d.text()?);
        let foreign = d.error(DecodeErrorKind::InvalidValue);
        let basis = B::decode_basis(d.field()?)?;
        d.finish()?;
        unit.and_then(|unit| Self::new(value, unit, basis))
            .map_err(|_| foreign.into())
    }
}

/// Extensive summation axis (§57.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtBy {
    Mass,
    Moles,
    Energy,
}

/// Weighting basis for intensive linear blends (§57.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeightBasis {
    MassFraction,
    MoleFraction,
    VolumeFraction,
}

/// Canonical §57.4 `Additivity` tag enforcing INV-QTY-03.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Additivity {
    Extensive { by: ExtBy },
    StdVolume { shrinkage: ShrinkageCardId },
    IntensiveWeighted { basis: WeightBasis },
    NonAdditive { rule: BlendRuleCardId },
    Refuse,
}

/// A blend rule that its owner has resolved: a pure function and the id of the card that it came from.
pub trait BlendRule<D: Dim, B: BasisTag> {
    fn card(&self) -> &BlendRuleCardId;
    /// The blend of `(part, weight)` pairs, which have one unit and one basis.
    fn blend(&self, parts: &[(Quantity<D, B>, f64)]) -> Result<Quantity<D, B>, QtyError>;
}

/// The dimensions in which two values have a sum.
const SUMS: [&str; 5] = [
    MassDim::NAME,
    VolumeDim::NAME,
    MolesDim::NAME,
    EnergyDim::NAME,
    DimensionlessDim::NAME,
];

/// Whether a property of this dimension may blend as `tag` says. A mass, an amount and an energy sum, each by its own
/// axis; they and the volume have no weighted mean, and neither has °API (W-QTY-1).
fn admits(tag: &Additivity, dimension: &str) -> bool {
    match tag {
        Additivity::Extensive { by } => {
            dimension
                == match by {
                    ExtBy::Mass => MassDim::NAME,
                    ExtBy::Moles => MolesDim::NAME,
                    ExtBy::Energy => EnergyDim::NAME,
                }
        }
        Additivity::IntensiveWeighted { .. } => ![
            MassDim::NAME,
            VolumeDim::NAME,
            MolesDim::NAME,
            EnergyDim::NAME,
            ApiGravityDim::NAME,
        ]
        .contains(&dimension),
        _ => true,
    }
}

fn additivity_refused(detail: impl Into<String>) -> QtyError {
    QtyError::AdditivityRefused {
        law: QtyLaw::InvQty03,
        detail: detail.into(),
    }
}

/// Combine `(part, weight)` pairs as `tag` says (INV-QTY-03): the parts must have one unit and one basis, and the result
/// has them too.
///
/// A tag that the dimension does not admit is refused (113): °API has no mean, whatever the tag says.
///
/// A `NonAdditive` property needs `rule`, the evaluator of the very card that the tag names. Without one, or with that of
/// another card, the blend is refused (113).
pub fn combine<D: Dim, B: BasisTag>(
    tag: &Additivity,
    parts: &[(Quantity<D, B>, f64)],
    rule: Option<&dyn BlendRule<D, B>>,
) -> Result<Quantity<D, B>, QtyError> {
    if !admits(tag, D::NAME) {
        return Err(additivity_refused(format!(
            "{} does not blend by the tag {tag:?}",
            D::NAME
        )));
    }
    let terms: Vec<(f64, f64)> = parts.iter().map(|(part, w)| (part.value(), *w)).collect();
    let Additivity::NonAdditive { rule: card } = tag else {
        let value = combine_by_additivity(tag, &terms)?;
        let first = one_kind(parts)?;
        return Quantity::new(value, first.unit.clone(), first.basis.clone());
    };
    check_terms(&terms)?;
    let first = one_kind(parts)?;
    match rule {
        Some(rule) if rule.card() == card => {
            let blend = rule.blend(parts)?;
            first.like(&blend)?;
            Ok(blend)
        }
        Some(rule) => Err(additivity_refused(format!(
            "the property blends by the rule {card}, and the one at hand is {}",
            rule.card()
        ))),
        None => Err(additivity_refused(format!(
            "the property blends by the rule {card} alone, and it is not at hand"
        ))),
    }
}

fn one_kind<D: Dim, B: BasisTag>(
    parts: &[(Quantity<D, B>, f64)],
) -> Result<&Quantity<D, B>, QtyError> {
    let Some(((first, _), others)) = parts.split_first() else {
        return Err(NOTHING);
    };
    for (part, _) in others {
        first.like(part)?;
    }
    Ok(first)
}

const NOTHING: QtyError = QtyError::InvalidDomain {
    field: "terms",
    detail: "cannot combine empty term list",
};

fn check_terms(terms: &[(f64, f64)]) -> Result<(), QtyError> {
    if terms.is_empty() {
        return Err(NOTHING);
    }
    for &(v, w) in terms {
        canonical_f64(v, "term.value")?;
        let w = canonical_f64(w, "term.weight")?;
        if w < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "term.weight",
                detail: "weight must be non-negative",
            });
        }
    }
    Ok(())
}

/// Combine `(value, weight)` pairs strictly according to `Additivity` (INV-QTY-03).
///
/// - `Extensive`: sums `value` directly.
/// - `IntensiveWeighted`: computes `sum(w_i * v_i) / sum(w_i)`.
/// - `StdVolume`: refuses, because the volumes shrink: use [`ShrinkageCard::blend`](crate::ShrinkageCard::blend).
/// - `NonAdditive`: refuses, because plain numbers carry no rule: use [`combine`].
/// - `Refuse`: refuses whatever the terms are.
pub fn combine_by_additivity(
    additivity: &Additivity,
    terms: &[(f64, f64)],
) -> Result<f64, QtyError> {
    if *additivity == Additivity::Refuse {
        return Err(additivity_refused("property additivity is Refuse"));
    }
    check_terms(terms)?;
    match additivity {
        Additivity::Extensive { .. } => {
            let sum: f64 = terms.iter().map(|(v, _)| *v).sum();
            canonical_f64(sum, "extensive_sum")
        }
        Additivity::IntensiveWeighted { .. } => {
            let total_w: f64 = terms.iter().map(|(_, w)| *w).sum();
            // Infinite or below the smallest full-precision number, it would give a mean that is none of the parts.
            if !total_w.is_normal() {
                return Err(QtyError::InvalidDomain {
                    field: "term.weight",
                    detail: "total weight must be positive and in range",
                });
            }
            let weighted: f64 = terms.iter().map(|(v, w)| v * w).sum();
            canonical_f64(weighted / total_w, "intensive_weighted")
        }
        Additivity::StdVolume { shrinkage } => Err(additivity_refused(format!(
            "standard volumes shrink when they mix: blend them by the shrinkage card {shrinkage}"
        ))),
        Additivity::NonAdditive { rule } => Err(additivity_refused(format!(
            "the property blends by the rule {rule} alone"
        ))),
        Additivity::Refuse => Err(additivity_refused("property additivity is Refuse")),
    }
}

/// Convert °API gravity (60 °F) to specific gravity (`SG = 141.5 / (API + 131.5)`).
pub fn sg_from_api(api: f64) -> Result<f64, QtyError> {
    let api = canonical_f64(api, "api_gravity")?;
    let denom = api + 131.5;
    if denom <= 0.0 {
        return Err(QtyError::InvalidDomain {
            field: "api_gravity",
            detail: "API + 131.5 must be positive",
        });
    }
    canonical_f64(141.5 / denom, "specific_gravity")
}

/// Convert specific gravity (60/60 °F) to °API gravity (`API = 141.5 / SG - 131.5`).
pub fn api_from_sg(sg: f64) -> Result<f64, QtyError> {
    let sg = canonical_f64(sg, "specific_gravity")?;
    if sg <= 0.0 {
        return Err(QtyError::InvalidDomain {
            field: "specific_gravity",
            detail: "SG must be positive",
        });
    }
    canonical_f64(141.5 / sg - 131.5, "api_gravity")
}

/// Blend °API gravities honestly via ideal-volume-weighted specific gravity (W-QTY-1).
///
/// °API is `NonAdditive`; linear averaging of 20 °API and 40 °API yields the wrong 30.0 °API,
/// whereas blending via SG yields SG ≈ 0.87953 -> 29.38 °API.
pub fn blend_api_by_ideal_volume(components: &[(f64, f64)]) -> Result<(f64, f64), QtyError> {
    let mut sg_terms = Vec::with_capacity(components.len());
    for &(api, vol_weight) in components {
        sg_terms.push((sg_from_api(api)?, vol_weight));
    }
    let blended_sg = combine_by_additivity(
        &Additivity::IntensiveWeighted {
            basis: WeightBasis::VolumeFraction,
        },
        &sg_terms,
    )?;
    let blended_api = api_from_sg(blended_sg)?;
    Ok((blended_sg, blended_api))
}
