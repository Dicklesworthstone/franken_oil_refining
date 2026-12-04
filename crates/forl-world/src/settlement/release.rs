//! Publish modeled element-quality coverage at an accepted physical boundary.
//!
//! This path proves only the explicitly supplied element limits on an actual
//! sampled stock. It issues no laboratory CoA, human authority or sale approval.

use super::{OperationalState, identity};
use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs};
use forl_tankage::{
    CompletedQualitySample, ElementQualitySpec, ModeledQualityReleaseReceipt,
    PendingQualitySample, QualityReleaseError, ReferenceKind, TankId,
};

/// An explicit physical coverage decision at the current world boundary.
/// Its expected head binds every prior native transaction, including another
/// release at the same instant. The sample itself is rechecked by tankage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeledReleaseOperation {
    pub at: SimTimeNs,
    pub expected_head: Digest32,
    pub covered_fg: u128,
    pub decision: Digest32,
}

/// Chained evidence of modeled coverage; no material or process time moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeledReleaseReceipt {
    at: SimTimeNs,
    previous: Digest32,
    before_state: Digest32,
    after_state: Digest32,
    native: ModeledQualityReleaseReceipt,
    digest: Digest32,
}

impl ModeledReleaseReceipt {
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn previous(&self) -> Digest32 { self.previous }
    pub fn before_state(&self) -> Digest32 { self.before_state }
    pub fn after_state(&self) -> Digest32 { self.after_state }
    pub fn native(&self) -> &ModeledQualityReleaseReceipt { &self.native }
    pub fn digest(&self) -> Digest32 { self.digest }
    pub fn product_release_authorized(&self) -> bool { false }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ModeledReleaseError {
    TimeMismatch { expected: SimTimeNs, actual: SimTimeNs },
    HeadMismatch { expected: Digest32, actual: Digest32 },
    Quality(QualityReleaseError),
}

impl ModeledReleaseError {
    /// Relays native physical/model errors, without inventing a CoA or
    /// authority refusal code for this development transaction.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Quality(error) => error.refusal_code(),
            Self::TimeMismatch { .. } | Self::HeadMismatch { .. } => None,
        }
    }
}

impl std::fmt::Display for ModeledReleaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ModeledReleaseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Quality(error) => Some(error),
            _ => None,
        }
    }
}

impl OperationalState<'_> {
    /// Capture actual current stock and the supplied complete element limits.
    /// The sample is always stamped at the accepted process cursor; availability
    /// is explicit. Sampling changes no physical state or settlement history.
    pub fn sample_modeled_product(
        &self,
        tank: &TankId,
        available_at: SimTimeNs,
        sample_id: ReferenceKind,
        specification: &ElementQualitySpec,
    ) -> Result<PendingQualitySample, QualityReleaseError> {
        self.farm.sample_modeled_quality(
            tank, self.now(), available_at, sample_id, specification,
        )
    }

    /// Install checked modeled coverage atomically without rebuilding the world.
    /// Native tankage proves availability, the sampled generation, effective
    /// element specification, passed results, remaining stock and unused sample
    /// identity. A failed check preserves all coverage, stock and native history.
    ///
    /// This pure development operation grants no real product-release authority.
    /// Process holdups, accepted intervals and cumulative energy/material totals
    /// remain unchanged; subsequent covered physical lifts use the native checks.
    pub fn release_modeled_product(
        &mut self,
        operation: ModeledReleaseOperation,
        sample: &CompletedQualitySample,
        effective_specification: &ElementQualitySpec,
    ) -> Result<ModeledReleaseReceipt, ModeledReleaseError> {
        if operation.at != self.now() {
            return Err(ModeledReleaseError::TimeMismatch {
                expected: self.now(), actual: operation.at,
            });
        }
        if operation.expected_head != self.head {
            return Err(ModeledReleaseError::HeadMismatch {
                expected: self.head, actual: operation.expected_head,
            });
        }
        let mut farm = self.farm.clone();
        let native = farm.release_modeled_quality(
            sample, operation.at, effective_specification, operation.covered_fg,
            operation.decision,
        ).map_err(ModeledReleaseError::Quality)?;
        let after_state = identity::state(&farm, &self.process);
        let mut bytes = Encoder::new();
        bytes.field(&operation.at.0.to_le_bytes());
        for digest in [self.head, self.digest, after_state, native.digest()] {
            bytes.field(digest.as_bytes());
        }
        let receipt = ModeledReleaseReceipt {
            at: operation.at, previous: self.head, before_state: self.digest,
            after_state, native,
            digest: Digest32::of(
                "forl.world.modeled-quality-release.provisional.v1", &bytes.into_bytes(),
            ),
        };

        // Only modeled coverage and its spent-sample record changed. No fallible
        // work follows publication and the accepted process sequence stays put.
        self.note_boundary_effect();
        self.farm = farm;
        self.digest = after_state;
        self.head = receipt.digest();
        Ok(receipt)
    }
}
