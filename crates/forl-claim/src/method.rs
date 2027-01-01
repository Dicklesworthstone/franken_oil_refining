//! What a named test method reports (§14.10, §20.13; EDR PH-07; BD-354).
//!
//! A laboratory's number means something only together with the method and the edition behind it. The vapour pressure of
//! D5191 is not the equilibrium one, and the index of D4737 is no cetane number. So a [`MethodObservable`] gives its
//! number only to who names the key that they want it for, and that is the whole of a comparison with a specification.

use crate::evidence::{ClaimError, ClaimKind};
use crate::value::{ClaimPayload, Reading};
use forl_types::{C1Float, Decoder, Digest32, Encoder, KeyToken};
use std::collections::BTreeSet;
use std::fmt;

/// An enum whose values have one name each, in tables and in bytes.
macro_rules! words {
    ($($(#[$doc:meta])* $name:ident { $($(#[$of:meta])* $value:ident = $word:literal),+ $(,)? })+) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($(#[$of])* $value),+ }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$value),+];

            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$value => $word),+ }
            }

            /// The value with exactly this name.
            #[must_use]
            pub fn named(name: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|one| one.as_str() == name)
            }
        }
    )+};
}

words! {
    /// A method of which FORL knows what it reports. Another one needs an amendment of §20.13.
    MethodStandard {
        /// Vapour pressure of a sample that holds air, with the dry equivalent worked out from it.
        AstmD5191 = "ASTM D5191",
        /// An index worked out from density and three temperatures of a distillation.
        AstmD4737ProcA = "ASTM D4737 Procedure A",
        /// The engine.
        AstmD613 = "ASTM D613",
        /// The ignition delay in a chamber of constant volume.
        AstmD6890 = "ASTM D6890",
    }
    /// What a method reports, with its unit in the name where it has one.
    ObservableQuantity {
        DvpeKpa = "dvpe_kpa",
        CetaneIndex = "cetane_index",
        CetaneNumber = "cetane_number",
        DerivedCetaneNumber = "derived_cetane_number",
    }
    /// Something in a sample that no balance of its elements shows.
    Additive {
        Biodiesel = "biodiesel",
        CetaneImprover = "cetane_improver",
    }
}

impl MethodStandard {
    /// The designation that every edition of it begins with, as `D4737` does `D4737-21`.
    #[must_use]
    pub const fn designation(self) -> &'static str {
        match self {
            Self::AstmD5191 => "D5191",
            Self::AstmD4737ProcA => "D4737",
            Self::AstmD613 => "D613",
            Self::AstmD6890 => "D6890",
        }
    }

    #[must_use]
    pub const fn reports(self) -> ObservableQuantity {
        match self {
            Self::AstmD5191 => ObservableQuantity::DvpeKpa,
            Self::AstmD4737ProcA => ObservableQuantity::CetaneIndex,
            Self::AstmD613 => ObservableQuantity::CetaneNumber,
            Self::AstmD6890 => ObservableQuantity::DerivedCetaneNumber,
        }
    }
}

macro_rules! names {
    ($($(#[$doc:meta])* $name:ident)+) => {$(
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(KeyToken);

        impl $name {
            pub fn parse(raw: &str) -> Result<Self, ClaimError> {
                let key = KeyToken::parse(raw);
                key.map(Self).map_err(|_| ClaimError::WireMalformed { field: stringify!($name) })
            }

            #[must_use]
            pub fn as_str(&self) -> &str {
                self.0.as_str()
            }
        }
    )+};
}

names! {
    /// One edition of a standard, as its publisher writes it: `D4737-21`.
    EditionId
    SampleId
    LabId
    /// The card of the model that an estimate was made with.
    LabModelCardId
}

/// A standard and its edition (§60.3: the one spelling of a method's id). Two editions are two methods.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TestMethodId {
    standard: MethodStandard,
    edition: EditionId,
}

impl TestMethodId {
    /// Refuses an edition of another standard.
    pub fn new(standard: MethodStandard, edition: EditionId) -> Result<Self, ClaimError> {
        let year = edition.as_str().strip_prefix(standard.designation());
        if year.is_none_or(|year| !year.starts_with('-')) {
            return Err(ClaimError::WireMalformed { field: "edition" });
        }
        Ok(Self { standard, edition })
    }

    #[must_use]
    pub const fn standard(&self) -> MethodStandard {
        self.standard
    }

    #[must_use]
    pub const fn edition(&self) -> &EditionId {
        &self.edition
    }
}

impl fmt::Display for TestMethodId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.standard.as_str(), self.edition.as_str())
    }
}

/// What a specification names and what a laboratory reports: a quantity by a method. Two of them are the same or they
/// cannot be compared.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MethodObservableKey {
    method: TestMethodId,
    quantity: ObservableQuantity,
}

impl MethodObservableKey {
    /// Refuses a quantity that the method does not report: nobody reads a cetane number from D4737.
    pub fn new(method: TestMethodId, quantity: ObservableQuantity) -> Result<Self, ClaimError> {
        if method.standard.reports() != quantity {
            return Err(ClaimError::WireMalformed { field: "quantity" });
        }
        Ok(Self { method, quantity })
    }

    #[must_use]
    pub const fn method(&self) -> &TestMethodId {
        &self.method
    }

    #[must_use]
    pub const fn quantity(&self) -> ObservableQuantity {
        self.quantity
    }

    fn encode(&self, enc: &mut Encoder) {
        enc.field(self.method.standard.as_str().as_bytes());
        enc.field(self.method.edition.as_str().as_bytes());
        enc.field(self.quantity.as_str().as_bytes());
    }

    fn decode(dec: &mut Decoder<'_>) -> Option<Self> {
        let standard = MethodStandard::named(dec.text().ok()?)?;
        let edition = EditionId::parse(dec.text().ok()?).ok()?;
        let quantity = ObservableQuantity::named(dec.text().ok()?)?;
        Self::new(TestMethodId::new(standard, edition).ok()?, quantity).ok()
    }
}

impl fmt::Display for MethodObservableKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} by {}", self.quantity.as_str(), self.method)
    }
}

/// A number of one method was asked for under another. `forl-lab` refuses it with 113 `method_observable_mismatch`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodMismatch {
    pub asked: MethodObservableKey,
    pub reported: MethodObservableKey,
}

impl fmt::Display for MethodMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (asked, reported) = (&self.asked, &self.reported);
        write!(
            f,
            "asked for {asked}, and the laboratory reports {reported}"
        )
    }
}

impl std::error::Error for MethodMismatch {}

/// Who got the number, and how. Nothing turns one into the other, and a claim's kind has to agree
/// ([`ClaimPayload::fits`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeasurementStatus {
    Measured { lab: LabId },
    Estimated { card: LabModelCardId },
}

/// What was done to a sample before the test, and what is in it that its elements do not show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SampleConditioning {
    pub air_saturated: bool,
    pub holds: BTreeSet<Additive>,
}

/// How far a model's number may lie below and above the one that a laboratory would report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiscrepancyBand {
    pub below: C1Float,
    pub above: C1Float,
}

/// A number only where the method applies. Outside there is a reason, and no number that somebody could use all the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MethodResult {
    InDomain {
        /// In the unit of the quantity.
        value: C1Float,
        /// What two results of one laboratory differ by, if its table is there (OPEN-OWN-04).
        repeatability: Option<C1Float>,
        /// And those of two laboratories.
        reproducibility: Option<C1Float>,
        discrepancy: Option<DiscrepancyBand>,
    },
    OutOfDomain {
        reason: String,
    },
}

/// One result of one method for one sample (§20.13).
///
/// The number is not in reach without a key, and nobody writes `Measured` over an estimate:
///
/// ```compile_fail,E0616
/// fn number(of: &forl_claim::MethodObservable) -> &forl_claim::MethodResult {
///     &of.result
/// }
/// ```
/// ```compile_fail,E0616
/// fn relabel(of: &mut forl_claim::MethodObservable, as_if: forl_claim::MeasurementStatus) {
///     of.status = as_if;
/// }
/// ```
/// ```
/// use forl_claim::{MethodMismatch, MethodObservable, MethodObservableKey, MethodResult};
/// fn number<'a>(
///     of: &'a MethodObservable,
///     spec: &MethodObservableKey,
/// ) -> Result<&'a MethodResult, MethodMismatch> {
///     of.under(spec)
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodObservable {
    key: MethodObservableKey,
    sample: SampleId,
    status: MeasurementStatus,
    conditioning: SampleConditioning,
    /// The row of `registries/test_methods.toml` with the conditions of the test.
    protocol: Digest32,
    result: MethodResult,
}

const SCHEMA: &str = "forl.method_observable.v1";

impl MethodObservable {
    #[must_use]
    pub const fn new(
        key: MethodObservableKey,
        sample: SampleId,
        status: MeasurementStatus,
        conditioning: SampleConditioning,
        protocol: Digest32,
        result: MethodResult,
    ) -> Self {
        Self {
            key,
            sample,
            status,
            conditioning,
            protocol,
            result,
        }
    }

    /// The result for a specification that names this key.
    pub fn under(&self, asked: &MethodObservableKey) -> Result<&MethodResult, MethodMismatch> {
        if *asked == self.key {
            return Ok(&self.result);
        }
        Err(MethodMismatch {
            asked: asked.clone(),
            reported: self.key.clone(),
        })
    }

    #[must_use]
    pub const fn key(&self) -> &MethodObservableKey {
        &self.key
    }

    #[must_use]
    pub const fn sample(&self) -> &SampleId {
        &self.sample
    }

    #[must_use]
    pub const fn status(&self) -> &MeasurementStatus {
        &self.status
    }

    #[must_use]
    pub const fn conditioning(&self) -> &SampleConditioning {
        &self.conditioning
    }

    #[must_use]
    pub const fn protocol(&self) -> Digest32 {
        self.protocol
    }
}

/// Nothing, or one number.
fn write(value: Option<C1Float>, enc: &mut Encoder) {
    let bytes = value.map(|one| one.value().to_le_bytes());
    enc.field(bytes.as_ref().map_or(&[], |bytes| bytes));
}

fn read(dec: &mut Decoder<'_>) -> Option<Option<C1Float>> {
    let bytes = dec.field().ok()?;
    if bytes.is_empty() {
        return Some(None);
    }
    let value = f64::from_le_bytes(bytes.try_into().ok()?);
    Some(Some(C1Float::new(value)))
}

impl ClaimPayload for MethodObservable {
    fn encode_payload(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(SCHEMA.as_bytes());
        self.key.encode(&mut enc);
        enc.field(self.sample.as_str().as_bytes());
        let (how, who) = match &self.status {
            MeasurementStatus::Measured { lab } => ("Measured", lab.as_str()),
            MeasurementStatus::Estimated { card } => ("Estimated", card.as_str()),
        };
        enc.field(how.as_bytes());
        enc.field(who.as_bytes());
        enc.field(&[u8::from(self.conditioning.air_saturated)]);
        let holds = &self.conditioning.holds;
        let holds: Vec<&str> = holds.iter().map(|one| one.as_str()).collect();
        enc.field(holds.join(" ").as_bytes());
        enc.field(self.protocol.as_bytes());
        match &self.result {
            MethodResult::InDomain {
                value,
                repeatability,
                reproducibility,
                discrepancy,
            } => {
                enc.field(b"InDomain");
                write(Some(*value), &mut enc);
                write(*repeatability, &mut enc);
                write(*reproducibility, &mut enc);
                write(discrepancy.map(|band| band.below), &mut enc);
                write(discrepancy.map(|band| band.above), &mut enc);
            }
            MethodResult::OutOfDomain { reason } => {
                enc.field(b"OutOfDomain");
                enc.field(reason.as_bytes());
            }
        }
        enc.into_bytes()
    }

    fn decode_payload(bytes: &[u8], _: &Reading) -> Option<Self> {
        let mut dec = Decoder::new(SCHEMA, bytes);
        if dec.text().ok()? != SCHEMA {
            return None;
        }
        let key = MethodObservableKey::decode(&mut dec)?;
        let sample = SampleId::parse(dec.text().ok()?).ok()?;
        let (how, who) = (dec.text().ok()?, dec.text().ok()?);
        let status = match how {
            "Measured" => MeasurementStatus::Measured {
                lab: LabId::parse(who).ok()?,
            },
            "Estimated" => MeasurementStatus::Estimated {
                card: LabModelCardId::parse(who).ok()?,
            },
            _ => return None,
        };
        let air_saturated = match dec.fixed().ok()? {
            [0] => false,
            [1] => true,
            [_] => return None,
        };
        let holds = dec.text().ok()?.split_terminator(' ').map(Additive::named);
        let conditioning = SampleConditioning {
            air_saturated,
            holds: holds.collect::<Option<_>>()?,
        };
        let protocol = Digest32::from_bytes(dec.fixed().ok()?);
        let result = match dec.text().ok()? {
            "InDomain" => MethodResult::InDomain {
                value: read(&mut dec)??,
                repeatability: read(&mut dec)?,
                reproducibility: read(&mut dec)?,
                discrepancy: match (read(&mut dec)?, read(&mut dec)?) {
                    (None, None) => None,
                    (Some(below), Some(above)) => Some(DiscrepancyBand { below, above }),
                    _ => return None,
                },
            },
            "OutOfDomain" => MethodResult::OutOfDomain {
                reason: dec.text().ok()?.to_owned(),
            },
            _ => return None,
        };
        // Additives in another order, a second spelling of a number or bytes at the end: the claim around it compares all its bytes.
        Some(Self::new(
            key,
            sample,
            status,
            conditioning,
            protocol,
            result,
        ))
    }

    fn check(&self) -> Result<(), ClaimError> {
        let holds = match &self.result {
            MethodResult::InDomain {
                value,
                repeatability,
                reproducibility,
                discrepancy,
            } => {
                let band = discrepancy.iter().flat_map(|band| [band.below, band.above]);
                let widths = repeatability.iter().chain(reproducibility).copied();
                let fits = |width: C1Float| width.value().is_finite() && width.value() >= 0.0;
                value.value().is_finite() && widths.chain(band).all(fits)
            }
            MethodResult::OutOfDomain { reason } => !reason.trim().is_empty(),
        };
        let field = "MethodResult";
        holds
            .then_some(())
            .ok_or(ClaimError::WireMalformed { field })
    }

    /// A measurement stands in an observation and an estimate never does.
    fn fits(&self, kind: ClaimKind) -> bool {
        let of_the_site = matches!(
            kind,
            ClaimKind::Observation | ClaimKind::AdministrativeRecord
        );
        match self.status {
            MeasurementStatus::Measured { .. } => of_the_site,
            MeasurementStatus::Estimated { .. } => !of_the_site,
        }
    }
}
