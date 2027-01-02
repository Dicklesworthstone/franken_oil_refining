//! §8.6 `TransferValidation` type, canonical ID derivation, and pure `admits` check (TV-1..5, LN-2a; BD-046).

use crate::evidence::{ClaimError, ClaimKind};
use forl_types::{AxisStamp, Digest32, Encoder, RightsLabel};
use std::collections::BTreeSet;

/// Domain tag for canonical `TransferValidation` ID derivation.
pub const TRANSFER_VALIDATION_DOMAIN: &str = "forl.transfer-validation.v1";

/// Revalidation triggers that expire a [`TransferValidation`] (TV-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RevalidationTrigger {
    Supersession { superseded_claim: Digest32 },
    ValidityBoxExit { variable: String },
    CalibrationAlarm { family: String },
}

/// Request checked by [`TransferValidation::admits`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferRequest {
    pub kind: ClaimKind,
    pub target: String,
    pub unit: String,
    pub horizon_ns: u64,
    pub at: AxisStamp,
}

/// What [`TransferValidation::admits`] answers. Nothing else makes one, and it holds for the claim that was asked about only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferCitation {
    record: Digest32,
    rights: RightsLabel,
    asked: TransferRequest,
}

impl TransferCitation {
    #[must_use]
    pub const fn transfer_validation_id(&self) -> Digest32 {
        self.record
    }

    /// What the record rests on. A claim that cites it takes this over, like the rights of any input (BD-048).
    #[must_use]
    pub const fn rights(&self) -> &RightsLabel {
        &self.rights
    }

    #[must_use]
    pub const fn asked(&self) -> &TransferRequest {
        &self.asked
    }
}

/// §8.6 versioned transfer-validation record (type in `forl-claim`, admitted by `forl-calib` from M2).
///
/// All fields are private after construction so the content-addressed `id` cannot be forged by
/// post-hoc mutation of `max_horizon_ns`, `holdout`, `target`, or `review_by`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferValidation {
    id: Digest32,
    model_digest: Digest32,
    training_lineage: BTreeSet<Digest32>,
    target: String,
    domain_units: BTreeSet<String>,
    holdout: BTreeSet<Digest32>,
    discrepancy_summary: String,
    max_horizon_ns: u64,
    review_by: AxisStamp,
    rights: RightsLabel,
    authority: String,
}

impl TransferValidation {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        model_digest: Digest32,
        training_lineage: BTreeSet<Digest32>,
        target: impl Into<String>,
        domain_units: BTreeSet<String>,
        holdout: BTreeSet<Digest32>,
        discrepancy_summary: impl Into<String>,
        max_horizon_ns: u64,
        review_by: AxisStamp,
        rights: RightsLabel,
        authority: impl Into<String>,
    ) -> Result<Self, ClaimError> {
        let target = target.into();
        let discrepancy_summary = discrepancy_summary.into();
        let authority = authority.into();
        if target.trim().is_empty() {
            return Err(ClaimError::WireMalformed { field: "target" });
        }
        if domain_units.is_empty() || domain_units.iter().any(|u| u.trim().is_empty()) {
            return Err(ClaimError::WireMalformed {
                field: "domain_units",
            });
        }
        if holdout.is_empty() {
            return Err(ClaimError::WireMalformed { field: "holdout" });
        }
        if max_horizon_ns == 0 {
            return Err(ClaimError::WireMalformed {
                field: "max_horizon_ns",
            });
        }
        if authority.trim().is_empty() {
            return Err(ClaimError::WireMalformed { field: "authority" });
        }
        // TV-2: holdout MUST be disjoint from training/tuning lineage.
        for claim in &holdout {
            if training_lineage.contains(claim) {
                return Err(ClaimError::HoldoutNotIndependent {
                    overlapping_claim: *claim,
                });
            }
        }

        let mut enc = Encoder::new();
        enc.field(TRANSFER_VALIDATION_DOMAIN.as_bytes());
        enc.field(model_digest.as_bytes());
        enc.field(target.as_bytes());
        enc.field(discrepancy_summary.as_bytes());
        enc.field(&max_horizon_ns.to_le_bytes());
        enc.field(&review_by.encode());
        enc.field(&rights.encode());
        enc.field(authority.as_bytes());
        let mut train_enc = Encoder::new();
        for d in &training_lineage {
            train_enc.field(d.as_bytes());
        }
        enc.field(&train_enc.into_bytes());
        let mut dom_enc = Encoder::new();
        for u in &domain_units {
            dom_enc.field(u.as_bytes());
        }
        enc.field(&dom_enc.into_bytes());
        let mut hold_enc = Encoder::new();
        for d in &holdout {
            hold_enc.field(d.as_bytes());
        }
        enc.field(&hold_enc.into_bytes());

        let id = Digest32::of(TRANSFER_VALIDATION_DOMAIN, &enc.into_bytes());
        Ok(Self {
            id,
            model_digest,
            training_lineage,
            target,
            domain_units,
            holdout,
            discrepancy_summary,
            max_horizon_ns,
            review_by,
            rights,
            authority,
        })
    }

    #[must_use]
    pub const fn id(&self) -> Digest32 {
        self.id
    }

    #[must_use]
    pub const fn model_digest(&self) -> Digest32 {
        self.model_digest
    }

    #[must_use]
    pub fn training_lineage(&self) -> &BTreeSet<Digest32> {
        &self.training_lineage
    }

    #[must_use]
    pub fn target(&self) -> &str {
        &self.target
    }

    #[must_use]
    pub fn domain_units(&self) -> &BTreeSet<String> {
        &self.domain_units
    }

    #[must_use]
    pub fn holdout(&self) -> &BTreeSet<Digest32> {
        &self.holdout
    }

    #[must_use]
    pub fn discrepancy_summary(&self) -> &str {
        &self.discrepancy_summary
    }

    #[must_use]
    pub const fn max_horizon_ns(&self) -> u64 {
        self.max_horizon_ns
    }

    #[must_use]
    pub fn review_by(&self) -> &AxisStamp {
        &self.review_by
    }

    #[must_use]
    pub fn rights(&self) -> &RightsLabel {
        &self.rights
    }

    #[must_use]
    pub fn authority(&self) -> &str {
        &self.authority
    }

    /// Pure current-in-scope check (TV-1, TV-3, TV-5): never mutates any existing claim.
    pub fn admits(
        &self,
        req: &TransferRequest,
        triggers: &[RevalidationTrigger],
    ) -> Result<TransferCitation, ClaimError> {
        // TV-1 / LN-2a: only Forecast or Counterfactual may cross the transfer bridge.
        if !matches!(req.kind, ClaimKind::Forecast | ClaimKind::Counterfactual) {
            return Err(ClaimError::OutsideValidationScope {
                detail: format!(
                    "TransferValidation admits Forecast/Counterfactual only, never {:?}",
                    req.kind
                ),
            });
        }
        // TV-3: any revalidation trigger expires new admissions.
        if let Some(first) = triggers.first() {
            return Err(ClaimError::TransferValidationExpired {
                detail: format!("revalidation trigger fired: {first:?}"),
            });
        }
        // TV-3 + INV-RET-10: compare `at` against `review_by` on the same axis and world.
        let expired = match (&req.at, &self.review_by) {
            (AxisStamp::Utc(a), AxisStamp::Utc(r)) => a.available() >= r.available(),
            (AxisStamp::Sim(a), AxisStamp::Sim(r)) if a.axis() == r.axis() => {
                a.available() >= r.available()
            }
            _ => return Err(ClaimError::TimeAxisMismatch),
        };
        if expired {
            return Err(ClaimError::TransferValidationExpired {
                detail: "request timestamp is at or past review_by".into(),
            });
        }
        // TV-1: target, domain unit, and horizon bounds.
        if req.target != self.target {
            return Err(ClaimError::OutsideValidationScope {
                detail: format!("target {:?} != validated {:?}", req.target, self.target),
            });
        }
        if !self.domain_units.contains(&req.unit) {
            return Err(ClaimError::OutsideValidationScope {
                detail: format!("unit {:?} is outside validated domain", req.unit),
            });
        }
        if req.horizon_ns > self.max_horizon_ns {
            return Err(ClaimError::OutsideValidationScope {
                detail: format!(
                    "horizon {} ns exceeds validated max {} ns",
                    req.horizon_ns, self.max_horizon_ns
                ),
            });
        }
        Ok(TransferCitation {
            record: self.id,
            rights: self.rights.clone(),
            asked: req.clone(),
        })
    }
}

/// Helper when a caller supplies `Option<&TransferValidation>` for a world-origin real-site claim.
pub fn admit_optional_transfer(
    record: Option<&TransferValidation>,
    req: &TransferRequest,
    triggers: &[RevalidationTrigger],
) -> Result<TransferCitation, ClaimError> {
    match record {
        None => Err(ClaimError::TransferValidationMissing),
        Some(tv) => tv.admits(req, triggers),
    }
}
