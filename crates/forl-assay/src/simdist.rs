//! Historical API 1994 procedure 3A3.1 for atmospheric TBP temperatures
//! predicted from ASTM D2887 simulated-distillation measurements.
//!
//! The input percentiles refer to recovered weight. The empirical correlation
//! predicts temperatures at TBP volume recoveries. It supplies no cut masses,
//! elemental composition, physical volumes or initial boiling point.

use crate::{
    AsOf, AssayAmounts, AssayEvidence, AssayKnot, AssayRevision, AssayRevisionError,
    DerivedEvidenceError, Digest32, SimTimeNs,
};
use forl_qty::det;
use forl_types::{ComputationDeterminism, DeterminismClass, Encoder};

/// Laboratory D2887 weight-recovery coordinates. API 3A3.1 starts at 5 wt%.
pub const D2887_WEIGHT_PERCENT: [u8; 8] = [5, 10, 30, 50, 70, 90, 95, 100];
/// Corresponding volume-recovery coordinates of the predicted atmospheric TBP curve.
pub const TBP_VOLUME_PERCENT: [u8; 8] = [5, 10, 30, 50, 70, 90, 95, 100];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SimDistError {
    NonfiniteTemperature {
        point: usize,
    },
    UnorderedTemperature {
        point: usize,
    },
    MedianOutsideCalibration,
    GapOutsideCalibration {
        lower_point: usize,
    },
    OutsideTbpGrid {
        point: usize,
    },
    CoincidentGridKnots {
        point: usize,
    },
    InitialBoilingPointOutsideSupport,
    MeasurementCoordinateMismatch {
        point: usize,
        expected_c: i16,
        actual_c: i16,
    },
    Evidence(DerivedEvidenceError),
    Revision(AssayRevisionError),
}

impl SimDistError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::UnorderedTemperature { .. } => Some(105),
            Self::MedianOutsideCalibration
            | Self::GapOutsideCalibration { .. }
            | Self::OutsideTbpGrid { .. } => Some(106),
            Self::Evidence(error) => error.refusal_code(),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Evidence(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Evidence(error) => error.raised_by(),
            _ => "forl-assay",
        }
    }
}

/// Measured temperatures in °F on the D2887 weight-recovery grid. A run may
/// end at 95 wt% or continue through its approximate final boiling point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct D2887WeightTemperaturesF<const N: usize = 8>([f64; N]);

// Ascending segment (C, D, maximum observed SD gap in °F).
const SEGMENTS: [(f64, f64, f64); 7] = [
    (0.15779, 1.4296, 40.0),
    (0.011903, 2.0253, 75.0),
    (0.05342, 1.6988, 75.0),
    (0.19861, 1.3975, 75.0),
    (0.31531, 1.2938, 75.0),
    (0.97476, 0.8723, 40.0),
    (0.02172, 1.9733, 30.0),
];

impl D2887WeightTemperaturesF<8> {
    pub fn new(readings: [f64; 8]) -> Result<Self, SimDistError> {
        Self::admit(readings)
    }
}

impl D2887WeightTemperaturesF<7> {
    /// Admit a run with no reported final boiling point. The highest observable
    /// TBP coordinate from this experiment is its predicted 95% temperature.
    pub fn through_95(readings: [f64; 7]) -> Result<Self, SimDistError> {
        Self::admit(readings)
    }
}

impl<const N: usize> D2887WeightTemperaturesF<N> {
    // Only the two specialized constructors can create the private representation.
    fn admit(mut readings: [f64; N]) -> Result<Self, SimDistError> {
        for (point, t) in readings.iter_mut().enumerate() {
            if !t.is_finite() {
                return Err(SimDistError::NonfiniteTemperature { point });
            }
            if *t == 0.0 {
                *t = 0.0;
            }
        }
        for (i, edge) in readings.windows(2).enumerate() {
            if edge[1] <= edge[0] {
                return Err(SimDistError::UnorderedTemperature { point: i + 1 });
            }
            if edge[1] - edge[0] > SEGMENTS[i].2 {
                return Err(SimDistError::GapOutsideCalibration { lower_point: i });
            }
        }
        if !(250.0..=700.0).contains(&readings[3]) {
            return Err(SimDistError::MedianOutsideCalibration);
        }
        Ok(Self(readings))
    }

    pub fn fahrenheit(&self) -> &[f64; N] {
        &self.0
    }
    pub fn weight_percent(&self) -> &[u8] {
        &D2887_WEIGHT_PERCENT[..N]
    }

    /// Apply the empirical relationship within the published calibration range.
    /// The predicted 100% coordinate is the approximate final boiling point.
    pub fn to_tbp(self) -> Result<SimDistToTbp<N>, SimDistError> {
        let mut tbp_f = [0.0; N];
        tbp_f[3] = self.0[3];
        let gap = |i: usize| {
            let (c, d, _) = SEGMENTS[i];
            c * det::exp(d * det::ln(self.0[i + 1] - self.0[i]))
        };
        for i in (0..3).rev() {
            tbp_f[i] = tbp_f[i + 1] - gap(i);
        }
        for i in 3..N - 1 {
            tbp_f[i + 1] = tbp_f[i] + gap(i);
        }
        let mut grid_c = [0; N];
        let mut bytes = Encoder::new();
        bytes.field(b"D2887-wt%-F-to-atmospheric-TBP-vol%-F:grid-C-nearest-ties-even");
        bytes.field(self.weight_percent());
        bytes.field(&TBP_VOLUME_PERCENT[..N]);
        bytes.field(&SimDistToTbp::determinism().encode());
        for &(c, d, max_f) in &SEGMENTS[..N - 1] {
            for v in [c, d, max_f] {
                bytes.field(&v.to_bits().to_le_bytes());
            }
        }
        for (point, t) in tbp_f.iter().copied().enumerate() {
            if point > 0 && t <= tbp_f[point - 1] {
                return Err(SimDistError::UnorderedTemperature { point });
            }
            let celsius = (t - 32.0) * (5.0 / 9.0);
            if !(-50.0..=850.0).contains(&celsius) {
                return Err(SimDistError::OutsideTbpGrid { point });
            }
            grid_c[point] = celsius.round_ties_even() as i16;
            if point > 0 && grid_c[point] == grid_c[point - 1] {
                return Err(SimDistError::CoincidentGridKnots { point });
            }
            bytes.field(&self.0[point].to_bits().to_le_bytes());
            bytes.field(&t.to_bits().to_le_bytes());
            bytes.field(&grid_c[point].to_le_bytes());
        }
        let digest = Digest32::of("forl.assay.d2887-api94.provisional.v1", &bytes.into_bytes());
        Ok(SimDistToTbp {
            source: self,
            tbp_f,
            grid_c,
            digest,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimDistToTbp<const N: usize = 8> {
    source: D2887WeightTemperaturesF<N>,
    tbp_f: [f64; N],
    grid_c: [i16; N],
    digest: Digest32,
}

impl SimDistToTbp<8> {
    /// Computation class for both supported recovery grids.
    pub fn determinism() -> ComputationDeterminism {
        ComputationDeterminism::Float(DeterminismClass::C1SameIsaWorkerInv)
    }
}

impl<const N: usize> SimDistToTbp<N> {
    pub fn source(&self) -> &D2887WeightTemperaturesF<N> {
        &self.source
    }
    pub fn volume_percent(&self) -> &[u8] {
        &TBP_VOLUME_PERCENT[..N]
    }
    pub fn tbp_fahrenheit(&self) -> &[f64; N] {
        &self.tbp_f
    }
    pub fn grid_celsius(&self) -> &[i16; N] {
        &self.grid_c
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    /// Construct a cuttable revision from a measured atmospheric IBP and
    /// independent cumulative measurements at every resulting TBP
    /// grid temperatures. These exact accounts include light ends recovered
    /// between the true IBP and the first predicted (5 vol%) point. A separate
    /// measured undistilled residue may accompany the analyzed distillate.
    pub fn derive_revision(
        &self,
        evidence: AssayEvidence,
        measured_ibp_c: i16,
        measured: [AssayKnot; N],
        residue: Option<AssayAmounts>,
        valid_at: SimTimeNs,
        cutoff: &AsOf<SimTimeNs>,
    ) -> Result<AssayRevision, SimDistError> {
        let evidence = evidence
            .derived_method(
                valid_at,
                cutoff,
                "d2887-api94-to-atmospheric-tbp",
                "forl.assay.d2887-derived-method.provisional.v1",
                self.digest,
            )
            .map_err(SimDistError::Evidence)?;
        if !(-50..self.grid_c[0]).contains(&measured_ibp_c) {
            return Err(SimDistError::InitialBoilingPointOutsideSupport);
        }
        let mut knots = Vec::with_capacity(N + 1);
        knots.push(AssayKnot {
            temperature_c: measured_ibp_c,
            cumulative: AssayAmounts::default(),
        });
        for (point, knot) in measured.into_iter().enumerate() {
            let expected_c = self.grid_c[point];
            if knot.temperature_c != expected_c {
                return Err(SimDistError::MeasurementCoordinateMismatch {
                    point,
                    expected_c,
                    actual_c: knot.temperature_c,
                });
            }
            knots.push(knot);
        }
        AssayRevision::new(evidence, knots, residue).map_err(SimDistError::Revision)
    }
}
