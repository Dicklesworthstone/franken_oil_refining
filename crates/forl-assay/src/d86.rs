//! API 1994 (Daubert) conversion of D86 volume-recovery temperatures to
//! atmospheric TBP coordinates, following §15.4's seven-point convention.
//!
//! The constants and limits are those of procedure 3A1.1 in the API Technical Data Book (public ballot draft of chapter 3,
//! PDF pages 11 to 13). It was derived on fractions with a D86 median of up to 480 °F and is said to extrapolate well up to
//! 600 °F. A higher median, or a gap wider than the procedure allows, is refused.
use crate::{
    AsOf, AssayAmounts, AssayEvidence, AssayKnot, AssayRevision, AssayRevisionError,
    DerivedEvidenceError, Digest32, SimTimeNs,
};
use forl_qty::det;
use forl_types::{ComputationDeterminism, DeterminismClass, Encoder, TimeRefusal};

/// D86 distillation recovery coordinates expressed in volume percent. Neither
/// mass percentages nor volume recoveries are interpreted as elemental amounts.
pub const D86_VOLUME_PERCENT: [u8; 7] = [0, 10, 30, 50, 70, 90, 100];

/// The procedure's constants, each a factor and an exponent: for the median, and for the gap over each interval.
const MEDIAN: (f64, f64) = (0.87180, 1.0258);
const INTERVALS: [(f64, f64); 6] = [
    (7.4012, 0.60244),
    (4.9004, 0.71644),
    (3.0305, 0.80076),
    (2.5282, 0.82002),
    (3.0419, 0.75497),
    (0.11798, 1.6606),
];

fn power(base: f64, exponent: f64) -> f64 {
    det::exp(exponent * det::ln(base))
}

/// A point's source temperature is in °F. Curve elements follow the fixed
/// recovery grid in `D86_VOLUME_PERCENT`, including its IBP/FBP endpoints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct D86VolumeTemperaturesF([f64; 7]);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum D86Error {
    NonfiniteTemperature { point: usize },
    UnorderedTemperature { point: usize },
    NonpositiveMedian,
    MedianOutsideCalibration,
    GapOutsideCalibration { lower_point: usize },
    CorrelationDomain { point: usize },
    UnorderedTbp { point: usize },
    OutsideTbpGrid { point: usize },
    CoincidentGridKnots { point: usize },
    Time(TimeRefusal),
    Unavailable,
    OutsideValidity { valid_at: SimTimeNs },
    ReferenceOnly,
    Revision(AssayRevisionError),
}

impl D86Error {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::UnorderedTemperature { .. } | Self::UnorderedTbp { .. } => Some(105),
            Self::NonpositiveMedian
            | Self::MedianOutsideCalibration
            | Self::GapOutsideCalibration { .. }
            | Self::CorrelationDomain { .. }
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

impl D86VolumeTemperaturesF {
    pub fn new(mut fahrenheit: [f64; 7]) -> Result<Self, D86Error> {
        for (point, value) in fahrenheit.iter_mut().enumerate() {
            if !value.is_finite() {
                return Err(D86Error::NonfiniteTemperature { point });
            }
            // Canonicalize the two spellings of zero before hashing a witness.
            if *value == 0.0 {
                *value = 0.0;
            }
        }
        if let Some(point) = fahrenheit.windows(2).position(|edge| edge[0] >= edge[1]) {
            return Err(D86Error::UnorderedTemperature { point: point + 1 });
        }
        if fahrenheit[3] <= 0.0 {
            return Err(D86Error::NonpositiveMedian);
        }
        Ok(Self(fahrenheit))
    }

    pub fn fahrenheit(&self) -> &[f64; 7] {
        &self.0
    }

    /// The way back: the D86 curve that the procedure turns into this TBP curve, both in °F. Each step of it is a power law, so
    /// nothing has to be searched for. It holds where the way there does.
    pub fn from_tbp(tbp_f: [f64; 7]) -> Result<Self, D86Error> {
        if let Some(point) = tbp_f.iter().position(|value| !value.is_finite()) {
            return Err(D86Error::NonfiniteTemperature { point });
        }
        if let Some(point) = tbp_f.windows(2).position(|edge| edge[0] >= edge[1]) {
            return Err(D86Error::UnorderedTbp { point: point + 1 });
        }
        if tbp_f[3] <= 0.0 {
            return Err(D86Error::NonpositiveMedian);
        }
        let back =
            |value: f64, (factor, exponent): (f64, f64)| power(value / factor, 1.0 / exponent);
        let mut f = [0.0; 7];
        f[3] = back(tbp_f[3], MEDIAN);
        let gap = |i: usize| back(tbp_f[i + 1] - tbp_f[i], INTERVALS[i]);
        for i in (0..3).rev() {
            f[i] = f[i + 1] - gap(i);
        }
        for i in 3..6 {
            f[i + 1] = f[i] + gap(i);
        }
        let curve = Self::new(f)?;
        curve.to_tbp()?;
        Ok(curve)
    }

    /// Transform temperatures and preserve both the unrounded correlation
    /// result and the exact whole-degree coordinates used for material cutting.
    pub fn to_tbp(self) -> Result<D86ToTbp, D86Error> {
        // Ascending volume intervals 0–10, 10–30, 30–50, 50–70, 70–90, 90–100.
        // The published Fahrenheit coefficients operate on temperature gaps.
        const MAX_MEDIAN_F: f64 = 600.0;
        // The widest gap that the procedure allows in each interval. It gives none for the last.
        const MAX_GAP_F: [f64; 6] = [100.0, 250.0, 250.0, 150.0, 100.0, f64::INFINITY];
        if self.0[3] > MAX_MEDIAN_F {
            return Err(D86Error::MedianOutsideCalibration);
        }
        if let Some(lower_point) = (0..6).find(|&i| self.0[i + 1] - self.0[i] > MAX_GAP_F[i]) {
            return Err(D86Error::GapOutsideCalibration { lower_point });
        }
        let mut tbp_f = [0.0; 7];
        tbp_f[3] = MEDIAN.0 * power(self.0[3], MEDIAN.1);
        let gap = |i: usize| {
            let (a, b) = INTERVALS[i];
            a * power(self.0[i + 1] - self.0[i], b)
        };
        for i in (0..3).rev() {
            tbp_f[i] = tbp_f[i + 1] - gap(i);
        }
        for i in 3..6 {
            tbp_f[i + 1] = tbp_f[i] + gap(i);
        }
        let mut grid_c = [0; 7];
        for (point, temperature) in tbp_f.iter().copied().enumerate() {
            if !temperature.is_finite() {
                return Err(D86Error::CorrelationDomain { point });
            }
            if point > 0 && temperature <= tbp_f[point - 1] {
                return Err(D86Error::UnorderedTbp { point });
            }
            let celsius = (temperature - 32.0) * (5.0 / 9.0);
            if !(-50.0..=850.0).contains(&celsius) {
                return Err(D86Error::OutsideTbpGrid { point });
            }
            grid_c[point] = celsius.round_ties_even() as i16;
            if point > 0 && grid_c[point] <= grid_c[point - 1] {
                return Err(D86Error::CoincidentGridKnots { point });
            }
        }
        let mut record = Encoder::new();
        record.field(&D86_VOLUME_PERCENT);
        record.field(b"D86-volpct-F-to-TBP-F:grid-C-nearest-ties-even");
        record.field(&D86ToTbp::determinism().encode());
        for (a, b) in INTERVALS {
            record.field(&a.to_bits().to_le_bytes());
            record.field(&b.to_bits().to_le_bytes());
        }
        for i in 0..7 {
            record.field(&self.0[i].to_bits().to_le_bytes());
            record.field(&tbp_f[i].to_bits().to_le_bytes());
            record.field(&grid_c[i].to_le_bytes());
        }
        Ok(D86ToTbp {
            source: self,
            tbp_f,
            grid_c,
            digest: Digest32::of("forl.assay.d86-api94.provisional.v1", &record.into_bytes()),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct D86ToTbp {
    source: D86VolumeTemperaturesF,
    tbp_f: [f64; 7],
    grid_c: [i16; 7],
    digest: Digest32,
}

impl D86ToTbp {
    pub fn source(&self) -> &D86VolumeTemperaturesF {
        &self.source
    }
    pub fn tbp_fahrenheit(&self) -> &[f64; 7] {
        &self.tbp_f
    }
    pub fn grid_celsius(&self) -> &[i16; 7] {
        &self.grid_c
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn determinism() -> ComputationDeterminism {
        ComputationDeterminism::Float(DeterminismClass::C1SameIsaWorkerInv)
    }

    /// The caller supplies cumulative exact element, ash and organic-chlorine
    /// measurements at the corresponding recovery points. The D86 curve alone
    /// carries no composition. The revision retains source, custody and time,
    /// with a derived method identity linking the source method and conversion.
    pub fn derive_revision(
        &self,
        evidence: AssayEvidence,
        cumulative: [AssayAmounts; 7],
        residue: Option<AssayAmounts>,
        valid_at: SimTimeNs,
        cutoff: &AsOf<SimTimeNs>,
    ) -> Result<AssayRevision, D86Error> {
        let evidence = evidence
            .derived_method(
                valid_at,
                cutoff,
                "d86-api94-to-atmospheric-tbp",
                "forl.assay.d86-derived-method.provisional.v1",
                self.digest,
            )
            .map_err(|error| match error {
                DerivedEvidenceError::Time(source) => D86Error::Time(source),
                DerivedEvidenceError::Unavailable => D86Error::Unavailable,
                DerivedEvidenceError::OutsideValidity { valid_at } => {
                    D86Error::OutsideValidity { valid_at }
                }
                DerivedEvidenceError::ReferenceOnly => D86Error::ReferenceOnly,
            })?;
        let knots = self
            .grid_c
            .into_iter()
            .zip(cumulative)
            .map(|(temperature_c, cumulative)| AssayKnot {
                temperature_c,
                cumulative,
            })
            .collect();
        AssayRevision::new(evidence, knots, residue).map_err(D86Error::Revision)
    }
}
