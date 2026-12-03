use super::{BlendError, BlendQuality};
use forl_types::{Digest32, Encoder};

/// Supplied inclusive viscosity bounds at one absolute temperature.
/// This evaluates an estimated Refutas property, not a laboratory method.
/// Exact elemental limits remain separate ElementQualitySpec constraints.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendGrade {
    temperature_mk: u32,
    viscosity_bounds: [f64; 2],
}

impl BlendGrade {
    pub fn new(
        temperature_mk: u32,
        mut viscosity_bounds: [f64; 2],
    ) -> Result<Self, BlendError> {
        if temperature_mk == 0
            || viscosity_bounds.iter().any(|value| !value.is_finite() || *value < 0.0)
            || viscosity_bounds[0] > viscosity_bounds[1]
        {
            return Err(BlendError::InvalidGrade);
        }
        for value in &mut viscosity_bounds {
            if *value == 0.0 {
                *value = 0.0;
            }
        }
        Ok(Self {
            temperature_mk,
            viscosity_bounds,
        })
    }

    pub fn temperature_mk(&self) -> u32 {
        self.temperature_mk
    }

    pub fn viscosity_bounds(&self) -> [f64; 2] {
        self.viscosity_bounds
    }

    pub fn digest(&self) -> Digest32 {
        let mut encoded = Encoder::new();
        encoded.field(b"estimated-kinematic-viscosity-cst;inclusive-bounds");
        encoded.field(&self.temperature_mk.to_le_bytes());
        for value in self.viscosity_bounds {
            encoded.field(&value.to_bits().to_le_bytes());
        }
        Digest32::of(
            "forl.blend.viscosity-grade.provisional.v1",
            &encoded.into_bytes(),
        )
    }

    pub fn evaluate(&self, quality: &BlendQuality) -> Result<GradeAssessment, BlendError> {
        if quality.temperature_mk() != self.temperature_mk {
            return Err(BlendError::TemperatureMismatch {
                expected_mk: self.temperature_mk,
                actual_mk: quality.temperature_mk(),
            });
        }
        let actual_cst = quality.viscosity_cst();
        let mut failures = Vec::new();
        if actual_cst < self.viscosity_bounds[0] {
            failures.push(GradeFailure::ViscosityBelow {
                actual_cst,
                minimum_cst: self.viscosity_bounds[0],
            });
        }
        if actual_cst > self.viscosity_bounds[1] {
            failures.push(GradeFailure::ViscosityAbove {
                actual_cst,
                maximum_cst: self.viscosity_bounds[1],
            });
        }
        let mut encoded = Encoder::new();
        encoded.field(self.digest().as_bytes());
        encoded.field(quality.digest().as_bytes());
        encoded.field(&[u8::from(failures.is_empty())]);
        Ok(GradeAssessment {
            failures,
            digest: Digest32::of(
                "forl.blend.viscosity-grade-assessment.provisional.v1",
                &encoded.into_bytes(),
            ),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GradeFailure {
    ViscosityBelow {
        actual_cst: f64,
        minimum_cst: f64,
    },
    ViscosityAbove {
        actual_cst: f64,
        maximum_cst: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct GradeAssessment {
    failures: Vec<GradeFailure>,
    digest: Digest32,
}

impl GradeAssessment {
    pub fn passed(&self) -> bool {
        self.failures.is_empty()
    }

    pub fn failures(&self) -> &[GradeFailure] {
        &self.failures
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}
