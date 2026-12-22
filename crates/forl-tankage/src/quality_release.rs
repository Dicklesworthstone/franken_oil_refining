//! Delayed, exact composition evidence for a modeled product release.
//!
//! This is a physical development slice of BD-341.1, not a laboratory CoA,
//! method observable or human authority proof. The caller supplies the complete
//! modeled element specification and a decision identity. Every receipt keeps
//! `product_release_authorized` false. No 403 is constructed in tankage.

use crate::{
    CoverageError, Digest32, ElementQualityReport, ElementQualitySpec, QualityError, ReferenceKind,
    ReleaseCoverage, SimTimeNs, TankError, TankFarm, TankId, TankService,
};
use forl_types::Encoder;

#[derive(Debug, PartialEq, Eq)]
pub enum QualityReleaseError {
    Tank(TankError),
    Quality(QualityError),
    UnsupportedService {
        tank: TankId,
        service: TankService,
    },
    AvailabilityBeforeSample {
        sampled_at: SimTimeNs,
        available_at: SimTimeNs,
    },
    ResultsPending {
        at: SimTimeNs,
        available_at: SimTimeNs,
    },
    BeforeCompletion {
        at: SimTimeNs,
        completed_at: SimTimeNs,
    },
    ConfigurationMismatch {
        sampled: Digest32,
        current: Digest32,
    },
    StaleGeneration {
        tank: TankId,
        sampled: u64,
        current: u64,
    },
    QualityHistoryMismatch {
        tank: TankId,
        sampled: Digest32,
        current: Digest32,
    },
    SpecificationMismatch {
        sampled: Digest32,
        effective: Digest32,
    },
    OffSpecification {
        report: ElementQualityReport,
    },
    CurrentOffSpecification {
        report: ElementQualityReport,
    },
    SampleAlreadyReleased(ReferenceKind),
    ZeroCoverage,
    Coverage(CoverageError),
}

impl QualityReleaseError {
    /// The authority layer owns release refusal codes. Preserve native physical
    /// failures, but do not invent an authority result for this modeled path.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Tank(error) => error.refusal_code(),
            _ => None,
        }
    }
}

impl std::fmt::Display for QualityReleaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for QualityReleaseError {}

/// Immutable sample of the actual admitted stock. The quality result is not
/// accessible through this type; completion requires the supplied availability
/// time. This in-memory timing contract is not a sealed observation channel.
///
/// ```compile_fail,E0616
/// use forl_tankage::PendingQualitySample;
/// fn bypass_delay(sample: &PendingQualitySample) {
///     let _ = &sample.report;
/// }
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct PendingQualitySample {
    id: ReferenceKind,
    tank: TankId,
    sampled_at: SimTimeNs,
    available_at: SimTimeNs,
    generation: u64,
    quality_history: Digest32,
    configuration: Digest32,
    report: ElementQualityReport,
    digest: Digest32,
}

impl std::fmt::Debug for PendingQualitySample {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingQualitySample")
            .field("id", &self.id)
            .field("tank", &self.tank)
            .field("sampled_at", &self.sampled_at)
            .field("available_at", &self.available_at)
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

impl PendingQualitySample {
    pub fn id(&self) -> &ReferenceKind {
        &self.id
    }
    pub fn tank(&self) -> &TankId {
        &self.tank
    }
    pub fn sampled_at(&self) -> SimTimeNs {
        self.sampled_at
    }
    pub fn available_at(&self) -> SimTimeNs {
        self.available_at
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn specification_digest(&self) -> Digest32 {
        self.report.specification_digest()
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    /// Complete the modeled analysis at an explicitly supplied simulation time.
    /// A failed completion does not consume the sample. Off-spec results remain
    /// inspectable evidence; they can never pass the release transition.
    pub fn complete(&self, at: SimTimeNs) -> Result<CompletedQualitySample, QualityReleaseError> {
        if at < self.available_at {
            return Err(QualityReleaseError::ResultsPending {
                at,
                available_at: self.available_at,
            });
        }
        let mut bytes = Encoder::new();
        bytes.field(self.digest.as_bytes());
        bytes.field(&at.0.to_le_bytes());
        Ok(CompletedQualitySample {
            sample: self.clone(),
            completed_at: at,
            digest: Digest32::of(
                "forl.tankage.completed-quality-sample.provisional.v1",
                &bytes.into_bytes(),
            ),
        })
    }
}

/// Only [`PendingQualitySample::complete`] can construct this witness. It
/// carries the entire immutable modeled report, including every supplied limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletedQualitySample {
    sample: PendingQualitySample,
    completed_at: SimTimeNs,
    digest: Digest32,
}

impl CompletedQualitySample {
    pub fn sample(&self) -> &PendingQualitySample {
        &self.sample
    }
    pub fn report(&self) -> &ElementQualityReport {
        &self.sample.report
    }
    pub fn completed_at(&self) -> SimTimeNs {
        self.completed_at
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

/// Native evidence that modeled coverage was installed atomically. This proves
/// composition, chronology and physical quantity checks, never custody, sale,
/// a test-method result or `HA-COA-RELEASE` authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeledQualityReleaseReceipt {
    at: SimTimeNs,
    tank: TankId,
    sample_digest: Digest32,
    decision: Digest32,
    specification_digest: Digest32,
    covered_fg: u128,
    current_quality: ElementQualityReport,
    before_farm_digest: Digest32,
    after_farm_digest: Digest32,
    digest: Digest32,
}

impl ModeledQualityReleaseReceipt {
    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn tank(&self) -> &TankId {
        &self.tank
    }
    pub fn sample_digest(&self) -> Digest32 {
        self.sample_digest
    }
    pub fn decision(&self) -> Digest32 {
        self.decision
    }
    pub fn specification_digest(&self) -> Digest32 {
        self.specification_digest
    }
    pub fn covered_fg(&self) -> u128 {
        self.covered_fg
    }
    pub fn current_quality(&self) -> &ElementQualityReport {
        &self.current_quality
    }
    pub fn before_farm_digest(&self) -> Digest32 {
        self.before_farm_digest
    }
    pub fn after_farm_digest(&self) -> Digest32 {
        self.after_farm_digest
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn product_release_authorized(&self) -> bool {
        false
    }
}

impl TankFarm<'_> {
    /// Sample actual stock against a complete caller-supplied element spec.
    /// Capturing the model result now preserves sample-time composition even
    /// if the tank changes before availability. Sampling is non-destructive;
    /// this slice does not model a laboratory aliquot or instrument noise.
    pub fn sample_modeled_quality(
        &self,
        tank: &TankId,
        at: SimTimeNs,
        available_at: SimTimeNs,
        sample_id: ReferenceKind,
        specification: &ElementQualitySpec,
    ) -> Result<PendingQualitySample, QualityReleaseError> {
        let stock = self
            .tank(tank)
            .ok_or_else(|| QualityReleaseError::Tank(TankError::UnknownTank(tank.clone())))?;
        if !matches!(
            stock.spec().service,
            TankService::Product | TankService::Blend
        ) {
            return Err(QualityReleaseError::UnsupportedService {
                tank: tank.clone(),
                service: stock.spec().service,
            });
        }
        if let Some(previous) = stock.last_changed_at()
            && at < previous
        {
            return Err(QualityReleaseError::Tank(TankError::TimeWentBackwards {
                tank: tank.clone(),
                previous,
                at,
            }));
        }
        if available_at < at {
            return Err(QualityReleaseError::AvailabilityBeforeSample {
                sampled_at: at,
                available_at,
            });
        }
        if self.quality_releases.contains_key(&sample_id) {
            return Err(QualityReleaseError::SampleAlreadyReleased(sample_id));
        }
        let report = specification
            .evaluate(self.layout, self.weights, stock.inventory())
            .map_err(QualityReleaseError::Quality)?;
        let mut bytes = Encoder::new();
        bytes.field(sample_id.as_str().as_bytes());
        bytes.field(tank.as_str().as_bytes());
        bytes.field(&at.0.to_le_bytes());
        bytes.field(&available_at.0.to_le_bytes());
        bytes.field(&stock.generation().to_le_bytes());
        bytes.field(stock.quality_history_digest().as_bytes());
        bytes.field(self.configuration_digest().as_bytes());
        bytes.field(report.digest().as_bytes());
        Ok(PendingQualitySample {
            id: sample_id,
            tank: tank.clone(),
            sampled_at: at,
            available_at,
            generation: stock.generation(),
            quality_history: stock.quality_history_digest(),
            configuration: self.configuration_digest(),
            report,
            digest: Digest32::of(
                "forl.tankage.pending-quality-sample.provisional.v1",
                &bytes.into_bytes(),
            ),
        })
    }

    /// Install physical release coverage only for completed, in-spec modeled
    /// evidence from the current quality history. Applied sample identities are
    /// never reusable: a later withdrawal cannot be covered a second time by
    /// resubmitting the same sample with another decision or history head.
    ///
    /// A new genuine sample may replace existing coverage, subject to all of the
    /// same checks. It replaces the allowance rather than adding to it. A draw
    /// between sampling and release is allowed, but coverage cannot exceed the
    /// remaining stock. Every refusal preserves the entire farm digest.
    pub fn release_modeled_quality(
        &mut self,
        completed: &CompletedQualitySample,
        at: SimTimeNs,
        effective_specification: &ElementQualitySpec,
        covered_fg: u128,
        decision: Digest32,
    ) -> Result<ModeledQualityReleaseReceipt, QualityReleaseError> {
        let sample = &completed.sample;
        if at < completed.completed_at {
            return Err(QualityReleaseError::BeforeCompletion {
                at,
                completed_at: completed.completed_at,
            });
        }
        if sample.configuration != self.configuration_digest() {
            return Err(QualityReleaseError::ConfigurationMismatch {
                sampled: sample.configuration,
                current: self.configuration_digest(),
            });
        }
        if self.quality_releases.contains_key(&sample.id) {
            return Err(QualityReleaseError::SampleAlreadyReleased(
                sample.id.clone(),
            ));
        }
        let stock = self.tank(&sample.tank).ok_or_else(|| {
            QualityReleaseError::Tank(TankError::UnknownTank(sample.tank.clone()))
        })?;
        if let Some(previous) = stock.last_changed_at()
            && at < previous
        {
            return Err(QualityReleaseError::Tank(TankError::TimeWentBackwards {
                tank: sample.tank.clone(),
                previous,
                at,
            }));
        }
        if !sample.report.passed() {
            return Err(QualityReleaseError::OffSpecification {
                report: sample.report.clone(),
            });
        }
        if sample.generation != stock.generation() {
            return Err(QualityReleaseError::StaleGeneration {
                tank: sample.tank.clone(),
                sampled: sample.generation,
                current: stock.generation(),
            });
        }
        if sample.quality_history != stock.quality_history_digest() {
            return Err(QualityReleaseError::QualityHistoryMismatch {
                tank: sample.tank.clone(),
                sampled: sample.quality_history,
                current: stock.quality_history_digest(),
            });
        }
        if sample.specification_digest() != effective_specification.digest() {
            return Err(QualityReleaseError::SpecificationMismatch {
                sampled: sample.specification_digest(),
                effective: effective_specification.digest(),
            });
        }
        if covered_fg == 0 {
            return Err(QualityReleaseError::ZeroCoverage);
        }
        // Exact apportionment can shift a small remaining stock's element ratio
        // even during a nominally homogeneous draw. The original sample remains
        // evidence, but cannot certify a failing current modeled inventory.
        let current_quality = effective_specification
            .evaluate(self.layout, self.weights, stock.inventory())
            .map_err(QualityReleaseError::Quality)?;
        if !current_quality.passed() {
            return Err(QualityReleaseError::CurrentOffSpecification {
                report: current_quality,
            });
        }
        let coverage = ReleaseCoverage::new(
            sample.tank.clone(),
            stock.generation(),
            effective_specification.digest(),
            covered_fg,
            stock.mass_fg(),
        )
        .map_err(QualityReleaseError::Coverage)?;
        let mut candidate = stock.clone();
        candidate.coverage = Some(coverage);
        candidate.modeled_specification = Some(effective_specification.clone());
        // Coverage cannot be consumed by a later call backdated before release.
        candidate.last_changed_at = Some(at);
        let before_farm_digest = self.digest();
        let mut released = Encoder::new();
        released.field(completed.digest.as_bytes());
        released.field(decision.as_bytes());
        released.field(&at.0.to_le_bytes());
        released.field(&covered_fg.to_le_bytes());
        released.field(current_quality.digest().as_bytes());
        let applied = Digest32::of(
            "forl.tankage.applied-quality-sample.provisional.v1",
            &released.into_bytes(),
        );
        // All fallible work precedes publication. Metadata, coverage and the
        // consumed identity enter the same deterministic physical state.
        self.tanks.insert(sample.tank.clone(), candidate);
        self.quality_releases.insert(sample.id.clone(), applied);
        let after_farm_digest = self.digest();
        let mut bytes = Encoder::new();
        bytes.field(before_farm_digest.as_bytes());
        bytes.field(after_farm_digest.as_bytes());
        bytes.field(applied.as_bytes());
        bytes.field(effective_specification.digest().as_bytes());
        bytes.field(&[0]); // product_release_authorized = false
        Ok(ModeledQualityReleaseReceipt {
            at,
            tank: sample.tank.clone(),
            sample_digest: completed.digest,
            decision,
            specification_digest: effective_specification.digest(),
            covered_fg,
            current_quality,
            before_farm_digest,
            after_farm_digest,
            digest: Digest32::of(
                "forl.tankage.modeled-quality-release.provisional.v1",
                &bytes.into_bytes(),
            ),
        })
    }
}
