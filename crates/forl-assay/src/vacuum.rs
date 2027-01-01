//! Maxwell–Bonnell normalization of observed vacuum TBP temperatures to their
//! atmospheric equivalents (§15.4). Input temperatures are absolute millikelvin.
use crate::{
    AsOf, AssayAmounts, AssayEvidence, AssayKnot, AssayRevision, AssayRevisionError,
    DerivedEvidenceError, Digest32, SimTimeNs,
};
pub use forl_qty::ObservedTemp;
use forl_qty::det;
use forl_types::{ComputationDeterminism, DeterminismClass, Encoder, TimeRefusal};

/// Absolute pressure in mmHg in the method's supported range [2, 760].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AbsoluteMmHg(f64);

impl AbsoluteMmHg {
    pub fn new(value: f64) -> Result<Self, VacuumError> {
        if !(2.0..=760.0).contains(&value) {
            return Err(VacuumError::PressureOutsideDomain);
        }
        Ok(Self(value))
    }
    pub fn value(self) -> f64 {
        self.0
    }
}

/// Explicitly declared Watson factor. This vacuum-distillation conversion is
/// qualified only for the K = 12 reference condition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WatsonFactor(f64);

impl WatsonFactor {
    pub fn new(value: f64) -> Result<Self, VacuumError> {
        if !value.is_finite() || value <= 0.0 {
            return Err(VacuumError::InvalidWatsonFactor);
        }
        if value != 12.0 {
            return Err(VacuumError::UnsupportedWatsonFactor);
        }
        Ok(Self(value))
    }
    pub fn value(self) -> f64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VacuumObservation {
    pub temperature: ObservedTemp,
    pub pressure: AbsoluteMmHg,
    pub watson: WatsonFactor,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VacuumError {
    PressureOutsideDomain,
    InvalidWatsonFactor,
    UnsupportedWatsonFactor,
    CorrelationDomain,
    OutsideTbpGrid { point: usize },
    UnorderedTbp { point: usize },
    CoincidentGridKnots { point: usize },
    Time(TimeRefusal),
    Unavailable,
    OutsideValidity { valid_at: SimTimeNs },
    ReferenceOnly,
    Revision(AssayRevisionError),
}

impl VacuumError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::UnorderedTbp { .. } => Some(105),
            Self::PressureOutsideDomain
            | Self::UnsupportedWatsonFactor
            | Self::CorrelationDomain
            | Self::OutsideTbpGrid { .. } => Some(106),
            Self::Time(_) => Some(TimeRefusal::CODE),
            Self::ReferenceOnly => Some(509),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Time(error) => Some(error.subcase()),
            _ => None,
        }
    }

    /// `forl-types` detects a time refusal; this crate only relays it.
    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Time(_) => TimeRefusal::RAISER,
            _ => "forl-assay",
        }
    }
}

/// Corrected normal boiling point in kelvin before projection onto the TBP grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtmosphericTbpK(f64);

impl AtmosphericTbpK {
    pub fn kelvin(self) -> f64 {
        self.0
    }
}

/// The Kelvin form of Maxwell and Bonnell's law at one pressure, for a Watson factor of 12.
pub(crate) struct Vacuum(f64);

impl Vacuum {
    pub(crate) fn at(mmhg: f64) -> Self {
        let log_p = det::ln(mmhg) / std::f64::consts::LN_10;
        Self((0.972546 * log_p - 5.994296) / (95.76 * log_p - 2663.129))
    }

    /// From the boiling point at this pressure to that at one atmosphere, K.
    pub(crate) fn normal_boiling(&self, kelvin: f64) -> f64 {
        748.1 * self.0 / (1.0 / kelvin + 0.3861 * self.0 - 0.00051606)
    }

    /// And back.
    pub(crate) fn boiling(&self, normal_k: f64) -> f64 {
        1.0 / (748.1 * self.0 / normal_k - 0.3861 * self.0 + 0.00051606)
    }
}

impl VacuumObservation {
    pub fn atmospheric_tbp(self) -> Result<AtmosphericTbpK, VacuumError> {
        let kelvin = self.temperature.millikelvin() as f64 / 1000.0;
        if self.pressure.0 == 760.0 {
            return Ok(AtmosphericTbpK(kelvin));
        }
        let baseline_k = Vacuum::at(self.pressure.0).normal_boiling(kelvin);
        if !baseline_k.is_finite() || baseline_k <= 0.0 {
            return Err(VacuumError::CorrelationDomain);
        }
        // At the explicitly supplied K = 12 condition the Watson correction
        // vanishes. Other Watson factors require a separately qualified card.
        Ok(AtmosphericTbpK(baseline_k))
    }
}

/// Observations follow the source recovery sequence. Each cutpoint can have a
/// different operating pressure, as in staged distillation.
#[derive(Clone, Debug, PartialEq)]
pub struct VacuumTbpCurve {
    points: Vec<(VacuumObservation, AtmosphericTbpK, AssayKnot)>,
    digest: Digest32,
}

impl VacuumTbpCurve {
    pub fn new(measured: &[(VacuumObservation, AssayAmounts)]) -> Result<Self, VacuumError> {
        if measured.len() < 2 {
            return Err(VacuumError::Revision(AssayRevisionError::InsufficientKnots));
        }
        let mut points = Vec::with_capacity(measured.len());
        let mut bytes = Encoder::new();
        bytes.field(b"Maxwell-Bonnell:K,mmHg,Kw=12:grid-C-nearest-ties-even");
        bytes.field(&Self::determinism().encode());
        bytes.field(&(measured.len() as u64).to_le_bytes());
        let mut prior: Option<(f64, i16)> = None;
        for (point, &(source, cumulative)) in measured.iter().enumerate() {
            let normalized = source.atmospheric_tbp()?;
            let celsius = normalized.0 - 273.15;
            if !(-50.0..=850.0).contains(&celsius) {
                return Err(VacuumError::OutsideTbpGrid { point });
            }
            let temperature_c = celsius.round_ties_even() as i16;
            if let Some((last_k, last_grid)) = prior {
                if normalized.0 <= last_k {
                    return Err(VacuumError::UnorderedTbp { point });
                }
                if temperature_c == last_grid {
                    return Err(VacuumError::CoincidentGridKnots { point });
                }
            }
            let knot = AssayKnot {
                temperature_c,
                cumulative,
            };
            bytes.field(&source.temperature.millikelvin().to_le_bytes());
            bytes.field(&source.pressure.0.to_bits().to_le_bytes());
            bytes.field(&source.watson.0.to_bits().to_le_bytes());
            bytes.field(&normalized.0.to_bits().to_le_bytes());
            bytes.field(&temperature_c.to_le_bytes());
            cumulative.encode(&mut bytes);
            points.push((source, normalized, knot));
            prior = Some((normalized.0, temperature_c));
        }
        Ok(Self {
            points,
            digest: Digest32::of(
                "forl.assay.maxwell-bonnell.provisional.v1",
                &bytes.into_bytes(),
            ),
        })
    }

    pub fn points(&self) -> &[(VacuumObservation, AtmosphericTbpK, AssayKnot)] {
        &self.points
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn determinism() -> ComputationDeterminism {
        ComputationDeterminism::Float(DeterminismClass::C1SameIsaWorkerInv)
    }

    /// Bind the measured TBP accounts and optional measured heavy residue to
    /// the original evidence, including its upstream pressure/Watson method.
    pub fn derive_revision(
        &self,
        evidence: AssayEvidence,
        residue: Option<AssayAmounts>,
        valid_at: SimTimeNs,
        cutoff: &AsOf<SimTimeNs>,
    ) -> Result<AssayRevision, VacuumError> {
        let evidence = evidence
            .derived_method(
                valid_at,
                cutoff,
                "vacuum-tbp-to-atmospheric-tbp",
                "forl.assay.maxwell-bonnell-derived-method.provisional.v1",
                self.digest,
            )
            .map_err(|error| match error {
                DerivedEvidenceError::Time(source) => VacuumError::Time(source),
                DerivedEvidenceError::Unavailable => VacuumError::Unavailable,
                DerivedEvidenceError::OutsideValidity { valid_at } => {
                    VacuumError::OutsideValidity { valid_at }
                }
                DerivedEvidenceError::ReferenceOnly => VacuumError::ReferenceOnly,
            })?;
        AssayRevision::new(evidence, self.points.iter().map(|p| p.2).collect(), residue)
            .map_err(VacuumError::Revision)
    }
}
