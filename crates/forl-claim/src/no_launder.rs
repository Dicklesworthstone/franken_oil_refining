//! Typed no-laundering checks NL-1..8 (§8.4; BD-047).

use crate::claim::ClaimId;
use crate::evidence::{
    ClaimColor, ClaimError, ClaimKind, EvidenceFloor, LaneSet, SubjectWorld, compose_color,
    project_color,
};
use crate::state::{EpistemicTag, conjoin_epistemic};
use forl_types::{RightsLabel, TenantId};

/// How one claim enters another (the table of §7.3; EDR C05). Rights pass along every edge (NL-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeKind {
    NumericDependency,
    ObservationSupport,
    ModelTraining,
    /// The record that resolved the model's forecasts. It says how good the model is and adds no evidence of its own.
    Calibration,
    /// A document about a value. It neither contaminates nor improves it.
    OriginDocumentation,
    /// The earlier claim that this one replaces. Its evidence stays its own.
    Supersession,
    /// A person's review of an import. By itself it raises nothing (§12.2).
    Review,
}

impl EdgeKind {
    pub const ALL: [Self; 7] = [
        Self::NumericDependency,
        Self::ObservationSupport,
        Self::ModelTraining,
        Self::Calibration,
        Self::OriginDocumentation,
        Self::Supersession,
        Self::Review,
    ];

    #[must_use]
    pub const fn propagates_epistemic_floor(self) -> bool {
        matches!(
            self,
            Self::NumericDependency | Self::ObservationSupport | Self::ModelTraining
        )
    }

    #[must_use]
    pub const fn propagates_lanes(self) -> bool {
        !matches!(self, Self::OriginDocumentation | Self::Review)
    }

    /// The name that a claim's digest covers.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NumericDependency => "NumericDependency",
            Self::ObservationSupport => "ObservationSupport",
            Self::ModelTraining => "ModelTraining",
            Self::Calibration => "Calibration",
            Self::OriginDocumentation => "OriginDocumentation",
            Self::Supersession => "Supersession",
            Self::Review => "Review",
        }
    }
}

/// A claim as an input of another one. Only [`Claim::parent`](crate::Claim::parent) makes one, so nobody can write down
/// an input that was never claimed.
#[derive(Clone, Debug)]
pub struct Parent {
    pub(crate) id: ClaimId,
    pub(crate) kind: ClaimKind,
    pub(crate) world: SubjectWorld,
    pub(crate) tenant: Option<TenantId>,
    pub(crate) hands_on: DerivedParent,
}

/// Summary of one parent claim feeding a derivation.
#[derive(Clone, Debug)]
pub struct DerivedParent {
    pub edge: EdgeKind,
    pub color: ClaimColor,
    pub floor: EvidenceFloor,
    pub lanes: LaneSet,
    pub epistemic: EpistemicTag,
    pub rights: RightsLabel,
    pub refused: bool,
}

/// Output of [`derive_epistemic`]: enforces NL-1, NL-2, NL-4, NL-5, NL-6, and NL-7 simultaneously.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedEpistemic {
    pub color: ClaimColor,
    pub floor: EvidenceFloor,
    pub lanes: LaneSet,
    pub epistemic: EpistemicTag,
    pub rights: RightsLabel,
    /// NL-4: calibration is NEVER inherited by derivation (`false` always).
    pub calibrated: bool,
}

/// Derive combined epistemic metadata across parent inputs, enforcing NL-1, NL-2, NL-4, NL-5,
/// NL-6, and NL-7 simultaneously.
pub fn derive_epistemic(
    parents: &[DerivedParent],
    declared_fallback_for_refusal: bool,
) -> Result<DerivedEpistemic, ClaimError> {
    if parents.is_empty() {
        return Err(ClaimError::WireMalformed { field: "parents" });
    }
    // NL-6: any refused input absorbs unless a declared fallback exists.
    let refused = |p: &DerivedParent| p.refused && p.edge.propagates_epistemic_floor();
    if parents.iter().any(refused) && !declared_fallback_for_refusal {
        return Err(ClaimError::RefusalAbsorbing);
    }

    // NL-7: rights take monotone union along EVERY edge (including OriginDocumentation).
    let rights = RightsLabel::union(parents.iter().map(|p| &p.rights));
    let epistemic_parents: Vec<&DerivedParent> = parents
        .iter()
        .filter(|p| p.edge.propagates_epistemic_floor())
        .collect();
    if epistemic_parents.is_empty() {
        return Err(ClaimError::WireMalformed {
            field: "epistemic_parents",
        });
    }

    let mut lanes = epistemic_parents[0].lanes;
    for p in parents.iter().filter(|p| p.edge.propagates_lanes()) {
        lanes = lanes.union(p.lanes);
    }

    // NL-2: minimal antichain of parent floors, capped at Derived.
    let floors: Vec<EvidenceFloor> = epistemic_parents.iter().map(|p| p.floor.clone()).collect();
    let floor = EvidenceFloor::derive_transform(&floors)?;

    // NL-1 + NL-4: weakest parent colour wins, further capped by uncalibrated floor projection
    // (an Assertion floor is always Uncolored; an uncalibrated derivation never exceeds Estimated).
    let colors: Vec<ClaimColor> = epistemic_parents.iter().map(|p| p.color).collect();
    let color = compose_color(&colors).min(project_color(&floor, false));

    // NL-5: knowledge states never upgrade under conjunction.
    let tags: Vec<EpistemicTag> = epistemic_parents.iter().map(|p| p.epistemic).collect();
    let epistemic = conjoin_epistemic(&tags);

    Ok(DerivedEpistemic {
        color,
        floor,
        lanes,
        epistemic,
        rights,
        // NL-4: calibration is NEVER inherited across derivation.
        calibrated: false,
    })
}

/// NL-8: compute `calibration_score = 1 - min(1, max(|cov80 - 0.8| / 0.2, ks_pit))`,
/// returning `0.0` when `uncalibrated` and refusing non-fixed-slot or out-of-range inputs.
pub fn compute_calibration_score(
    calibrated: bool,
    fixed_slot_origin: bool,
    cov80: f64,
    ks_pit: f64,
) -> Result<f64, ClaimError> {
    if !fixed_slot_origin {
        return Err(ClaimError::CalibrationScoreInvalid {
            detail: "calibration score may only be computed from fixed-slot forecasts (DR-X3-13)",
        });
    }
    if !calibrated {
        return Ok(0.0);
    }
    if !cov80.is_finite() || !(0.0..=1.0).contains(&cov80) {
        return Err(ClaimError::CalibrationScoreInvalid {
            detail: "cov80 must lie in [0.0, 1.0]",
        });
    }
    if !ks_pit.is_finite() || !(0.0..=1.0).contains(&ks_pit) {
        return Err(ClaimError::CalibrationScoreInvalid {
            detail: "ks_pit must lie in [0.0, 1.0]",
        });
    }
    let cov_err = (cov80 - 0.8).abs() / 0.2;
    let penalty = cov_err.max(ks_pit).min(1.0);
    Ok(1.0 - penalty)
}
