//! §57.4 core quantity types, `MeasureUnitId`, `Additivity`, INV-QTY law table, and W-QTY-1 blending (BD-043.1).

use forl_types::{DecodeErrorKind, Decoder, Encoder};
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
}

/// Errors raised by `forl-qty` domain laws (S0 pure errors; never silently clamp).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QtyError {
    InvalidMeasureUnit {
        input: String,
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
    Overflow {
        law: QtyLaw,
        detail: &'static str,
    },
    CurrencyMismatch {
        left: String,
        right: String,
    },
    AxisMismatch {
        detail: &'static str,
    },
    InvalidDomain {
        field: &'static str,
        detail: &'static str,
    },
    Decode(String),
}

impl fmt::Display for QtyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMeasureUnit { input } => {
                write!(f, "invalid MeasureUnitId {input:?}")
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
            Self::Overflow { law, detail } => {
                write!(f, "{}: arithmetic overflow ({detail})", law.id())
            }
            Self::CurrencyMismatch { left, right } => {
                write!(f, "currency mismatch: {left} != {right}")
            }
            Self::AxisMismatch { detail } => write!(f, "time axis mismatch: {detail}"),
            Self::InvalidDomain { field, detail } => write!(f, "invalid {field}: {detail}"),
            Self::Decode(msg) => write!(f, "canonical decode rejected: {msg}"),
        }
    }
}

impl std::error::Error for QtyError {}

/// Strict measurement-unit identifier (P2R ruling R2-15: distinct from `forl_types::UnitId`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeasureUnitId(String);

impl MeasureUnitId {
    pub fn parse(raw: &str) -> Result<Self, QtyError> {
        let valid = !raw.is_empty()
            && raw.len() <= 64
            && raw.as_bytes()[0].is_ascii_alphabetic()
            && raw
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-/.^".contains(&b));
        if valid {
            Ok(Self(raw.to_owned()))
        } else {
            Err(QtyError::InvalidMeasureUnit {
                input: raw.to_owned(),
            })
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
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
        f.write_str(&self.0)
    }
}

/// Dimension marker trait for [`Quantity`].
pub trait Dim {
    const NAME: &'static str;
}

/// Basis tag marker trait for [`Quantity`].
pub trait BasisTag: Clone + PartialEq + Eq {
    fn encode_basis(&self) -> Vec<u8>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoBasis;

impl BasisTag for NoBasis {
    fn encode_basis(&self) -> Vec<u8> {
        Vec::new()
    }
}

macro_rules! dim_marker {
    ($name:ident, $label:literal) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name;
        impl Dim for $name {
            const NAME: &'static str = $label;
        }
    };
}

dim_marker!(MassDim, "mass");
dim_marker!(VolumeDim, "volume");
dim_marker!(MolesDim, "amount_of_substance");
dim_marker!(TemperatureDim, "temperature");
dim_marker!(PressureDim, "pressure");
dim_marker!(DensityDim, "density");
dim_marker!(EnergyDim, "energy");
dim_marker!(SpecificGravityDim, "specific_gravity");
dim_marker!(ApiGravityDim, "api_gravity");
dim_marker!(HeatingValueDim, "heating_value");
dim_marker!(DimensionlessDim, "dimensionless");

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
    pub fn new(value: f64, unit: MeasureUnitId, basis: B) -> Result<Self, QtyError> {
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

    /// Add two quantities only when both `unit` and `basis` match.
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, QtyError> {
        if self.unit != rhs.unit {
            return Err(QtyError::UnitMismatch {
                left: self.unit.clone(),
                right: rhs.unit.clone(),
            });
        }
        if self.basis != rhs.basis {
            return Err(QtyError::BasisMismatch {
                law: QtyLaw::InvQty01,
                detail: format!("differing basis on dimension {}", D::NAME),
            });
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
}

impl<D: Dim> Quantity<D, NoBasis> {
    pub fn decode_no_basis(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = Decoder::new(QUANTITY_DOMAIN, bytes);
        let schema = d.text().map_err(|e| QtyError::Decode(e.to_string()))?;
        if schema != QUANTITY_DOMAIN {
            return Err(QtyError::Decode(
                d.error(DecodeErrorKind::UnknownVersion).to_string(),
            ));
        }
        let dim = d.text().map_err(|e| QtyError::Decode(e.to_string()))?;
        if dim != D::NAME {
            return Err(QtyError::Decode(format!(
                "dimension mismatch: expected {}, got {dim}",
                D::NAME
            )));
        }
        let bits = u64::from_le_bytes(d.fixed().map_err(|e| QtyError::Decode(e.to_string()))?);
        let value = f64::from_bits(bits);
        if !value.is_finite() || (value == 0.0 && value.is_sign_negative()) {
            return Err(QtyError::Decode("non-canonical f64 bits".into()));
        }
        let unit = MeasureUnitId::parse(d.text().map_err(|e| QtyError::Decode(e.to_string()))?)?;
        let basis_bytes = d.field().map_err(|e| QtyError::Decode(e.to_string()))?;
        if !basis_bytes.is_empty() {
            return Err(QtyError::Decode("unexpected non-empty basis".into()));
        }
        d.finish().map_err(|e| QtyError::Decode(e.to_string()))?;
        Ok(Self {
            value,
            unit,
            basis: NoBasis,
            _d: PhantomData,
        })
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
    StdVolume { shrinkage: Option<String> },
    IntensiveWeighted { basis: WeightBasis },
    NonAdditive { rule: Option<String> },
    Refuse,
}

/// Combine `(value, weight)` pairs strictly according to `Additivity` (INV-QTY-03).
///
/// - `Extensive`: sums `value` directly.
/// - `IntensiveWeighted`: computes `sum(w_i * v_i) / sum(w_i)`.
/// - `StdVolume { shrinkage: None }`: refuses (shrinkage card required for non-ideal std volume blends).
/// - `NonAdditive { rule: None }` or `Refuse`: refuses (`INV-QTY-03`).
pub fn combine_by_additivity(
    additivity: &Additivity,
    terms: &[(f64, f64)],
) -> Result<f64, QtyError> {
    if terms.is_empty() {
        return Err(QtyError::InvalidDomain {
            field: "terms",
            detail: "cannot combine empty term list",
        });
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
    match additivity {
        Additivity::Extensive { .. } => {
            let sum: f64 = terms.iter().map(|(v, _)| *v).sum();
            canonical_f64(sum, "extensive_sum")
        }
        Additivity::IntensiveWeighted { .. } => {
            let total_w: f64 = terms.iter().map(|(_, w)| *w).sum();
            if total_w <= 0.0 {
                return Err(QtyError::InvalidDomain {
                    field: "term.weight",
                    detail: "total weight must be positive",
                });
            }
            let weighted: f64 = terms.iter().map(|(v, w)| v * w).sum();
            canonical_f64(weighted / total_w, "intensive_weighted")
        }
        Additivity::StdVolume { shrinkage: None } => Err(QtyError::AdditivityRefused {
            law: QtyLaw::InvQty03,
            detail: "StdVolume blend requires a declared ShrinkageCardId".into(),
        }),
        Additivity::StdVolume { shrinkage: Some(_) } => Err(QtyError::AdditivityRefused {
            law: QtyLaw::InvQty03,
            detail: "apply ShrinkageCard::blend_std_volumes explicitly instead of raw summation"
                .into(),
        }),
        Additivity::NonAdditive { rule } => Err(QtyError::AdditivityRefused {
            law: QtyLaw::InvQty03,
            detail: match rule {
                Some(r) => {
                    format!("NonAdditive property must be blended via named rule card {r:?}")
                }
                None => {
                    "NonAdditive property has no blend rule card; linear blending refused".into()
                }
            },
        }),
        Additivity::Refuse => Err(QtyError::AdditivityRefused {
            law: QtyLaw::InvQty03,
            detail: "property additivity is Refuse".into(),
        }),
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
