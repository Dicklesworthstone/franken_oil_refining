//! Core `Claim<T>`, `ClaimBody<T>`, `ClaimWire<T>`, derived `ClaimId`,
//! computed `gate_eligible_for_site_claim`, and sealed integer-only `ExactValue` (§7, §8; BD-046).

use crate::evidence::{
    ClaimColor, ClaimError, ClaimKind, ClaimOrigin, EventObservationClass, EvidenceClass,
    EvidenceFloor, LaneSet, SubjectWorld, project_color,
};
use crate::state::EpistemicTag;
use crate::transfer::TransferCitation;
use forl_qty::{Additivity, ExtBy, WeightBasis};
use forl_types::{AxisStamp, Digest32, Encoder, RightsLabel, TenantId};

/// Domain tag for canonical `ClaimId` hashing (INV-RET-15).
pub const CLAIM_DOMAIN: &str = "forl.claim.v1";

/// Content-addressed claim identifier (`BLAKE3("forl.claim.v1" || canonical(ClaimBody))`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClaimId(pub Digest32);

/// Sealed trait permitting ONLY exact integer representations inside [`ExactValue`] (INV-RET-14).
mod sealed {
    pub trait Sealed {}
    impl Sealed for i64 {}
    impl Sealed for i128 {}
}

/// Marker for C0 exact integer claim payloads (`i64` or `i128` only; floats cannot implement this).
pub trait ExactInt: sealed::Sealed + Copy + Eq {
    fn encode_exact(self) -> Vec<u8>;
}

impl ExactInt for i64 {
    fn encode_exact(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(9);
        out.push(64);
        out.extend_from_slice(&self.to_le_bytes());
        out
    }
}

impl ExactInt for i128 {
    fn encode_exact(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(17);
        out.push(128);
        out.extend_from_slice(&self.to_le_bytes());
        out
    }
}

/// C0 exact value wrapper with private field (INV-RET-14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExactValue<I: ExactInt> {
    inner: I,
}

impl<I: ExactInt> ExactValue<I> {
    #[must_use]
    pub const fn new(value: I) -> Self {
        Self { inner: value }
    }

    #[must_use]
    pub const fn value(self) -> I {
        self.inner
    }
}

/// Trait for payloads that canonically encode into `ClaimBody<T>`.
pub trait ClaimPayload: Clone + Eq {
    fn encode_payload(&self) -> Vec<u8>;
}

impl ClaimPayload for i64 {
    fn encode_payload(&self) -> Vec<u8> {
        self.to_le_bytes().to_vec()
    }
}

impl ClaimPayload for i128 {
    fn encode_payload(&self) -> Vec<u8> {
        self.to_le_bytes().to_vec()
    }
}

impl<I: ExactInt> ClaimPayload for ExactValue<I> {
    fn encode_payload(&self) -> Vec<u8> {
        self.inner.encode_exact()
    }
}

impl ClaimPayload for String {
    fn encode_payload(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }
}

/// FE-38 validation scope attached to a claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationScope {
    pub validity_box: String,
    pub calibration: Option<Digest32>,
    pub transfer: Option<Digest32>,
}

/// Canonical hashed body of a [`Claim`] (holds NO `id`; INV-RET-02, INV-RET-15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimBody<T: ClaimPayload> {
    pub subject: String,
    pub prop_key: String,
    pub support: String,
    pub additivity: Additivity,
    pub value: T,
    pub epistemic: EpistemicTag,
    pub evidence: EvidenceFloor,
    pub subject_world: SubjectWorld,
    pub kind: ClaimKind,
    pub lanes: LaneSet,
    pub scope: ValidationScope,
    pub observation: Option<EventObservationClass>,
    pub rights: RightsLabel,
    pub pilot_tenant: Option<TenantId>,
    pub authority: String,
    pub time: AxisStamp,
    pub supersedes: Option<ClaimId>,
}

fn encode_additivity(additivity: &Additivity, enc: &mut Encoder) {
    match additivity {
        Additivity::Extensive { by } => {
            enc.field(b"Extensive");
            enc.field(match by {
                ExtBy::Mass => b"Mass",
                ExtBy::Moles => b"Moles",
                ExtBy::Energy => b"Energy",
            });
        }
        Additivity::StdVolume { shrinkage } => {
            enc.field(b"StdVolume");
            match shrinkage {
                None => enc.field(&[0]),
                Some(card) => {
                    enc.field(&[1]);
                    enc.field(card.as_bytes());
                }
            }
        }
        Additivity::IntensiveWeighted { basis } => {
            enc.field(b"IntensiveWeighted");
            enc.field(match basis {
                WeightBasis::MassFraction => b"MassFraction",
                WeightBasis::MoleFraction => b"MoleFraction",
                WeightBasis::VolumeFraction => b"VolumeFraction",
            });
        }
        Additivity::NonAdditive { rule } => {
            enc.field(b"NonAdditive");
            match rule {
                None => enc.field(&[0]),
                Some(r) => {
                    enc.field(&[1]);
                    enc.field(r.as_bytes());
                }
            }
        }
        Additivity::Refuse => {
            enc.field(b"Refuse");
        }
    }
}

impl<T: ClaimPayload> ClaimBody<T> {
    /// Canonical byte representation hashed into [`ClaimId`].
    #[must_use]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(CLAIM_DOMAIN.as_bytes());
        enc.field(self.subject.as_bytes());
        enc.field(self.prop_key.as_bytes());
        enc.field(self.support.as_bytes());
        let mut add_enc = Encoder::new();
        encode_additivity(&self.additivity, &mut add_enc);
        enc.field(&add_enc.into_bytes());
        enc.field(&self.value.encode_payload());
        enc.field(self.epistemic.as_str().as_bytes());
        self.evidence.encode_into(&mut enc);
        self.subject_world.encode_into(&mut enc);
        enc.field(self.kind.as_str().as_bytes());
        enc.field(&[self.lanes.bits()]);
        enc.field(self.scope.validity_box.as_bytes());
        match self.scope.calibration {
            None => enc.field(&[]),
            Some(d) => enc.field(d.as_bytes()),
        }
        match self.scope.transfer {
            None => enc.field(&[]),
            Some(d) => enc.field(d.as_bytes()),
        }
        match self.observation {
            None => enc.field(&[]),
            Some(obs) => enc.field(obs.as_str().as_bytes()),
        }
        enc.field(&self.rights.encode());
        match &self.pilot_tenant {
            None => enc.field(&[]),
            Some(t) => enc.field(t.as_str().as_bytes()),
        }
        enc.field(self.authority.as_bytes());
        enc.field(&self.time.encode());
        match self.supersedes {
            None => enc.field(&[]),
            Some(prev) => enc.field(prev.0.as_bytes()),
        }
        enc.into_bytes()
    }

    #[must_use]
    pub fn derived_id(&self) -> ClaimId {
        ClaimId(Digest32::of(CLAIM_DOMAIN, &self.canonical_bytes()))
    }
}

/// Validated, immutable claim envelope with private fields (EDR C05, INV-RET-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim<T: ClaimPayload> {
    id: ClaimId,
    body: ClaimBody<T>,
}

/// Untrusted wire DTO (every field validated on decode; caller-set class override refused).
#[derive(Clone, Debug)]
pub struct ClaimWire<T: ClaimPayload> {
    pub body: Option<ClaimBody<T>>,
    /// If a wire sender tries to inject a claimed evidence class override, decode refuses (PO-RET-07).
    pub caller_claimed_class: Option<EvidenceClass>,
}

impl<T: ClaimPayload> Claim<T> {
    /// Construct a validated claim strictly from its [`ClaimOrigin`] (§8.1, LN-1..5, LN-2a).
    #[allow(clippy::too_many_arguments)]
    pub fn from_origin(
        origin: ClaimOrigin,
        subject: impl Into<String>,
        prop_key: impl Into<String>,
        support: impl Into<String>,
        additivity: Additivity,
        value: T,
        epistemic: EpistemicTag,
        validity_box: impl Into<String>,
        transfer_citation: Option<TransferCitation>,
        rights: RightsLabel,
        authority: impl Into<String>,
        time: AxisStamp,
        supersedes: Option<ClaimId>,
    ) -> Result<Self, ClaimError> {
        let (evidence, subject_world, kind, lanes, observation, pilot_tenant) = match origin {
            ClaimOrigin::InstrumentOrLabQa {
                lane,
                subject,
                observation_class,
                pilot_tenant,
            } => (
                EvidenceFloor::singleton(EvidenceClass::Measured),
                subject,
                ClaimKind::Observation,
                LaneSet::singleton(lane),
                observation_class,
                pilot_tenant,
            ),
            ClaimOrigin::DeterministicTransform {
                parent_floors,
                parent_lanes,
                subject,
                kind,
                pilot_tenant,
            } => {
                let floor = EvidenceFloor::derive_transform(&parent_floors)?;
                let mut combined = *parent_lanes.first().ok_or(ClaimError::EmptyLaneSet)?;
                for l in &parent_lanes[1..] {
                    combined = combined.union(*l);
                }
                (floor, subject, kind, combined, None, pilot_tenant)
            }
            ClaimOrigin::ModelKernel {
                subject,
                lanes,
                kind,
                pilot_tenant,
            } => (
                EvidenceFloor::singleton(EvidenceClass::ModelledUncalibrated),
                subject,
                kind,
                lanes,
                None,
                pilot_tenant,
            ),
            ClaimOrigin::Analogue {
                aoa,
                subject,
                lanes,
                kind,
                pilot_tenant,
            } => {
                if aoa.trim().is_empty() {
                    return Err(ClaimError::WireMalformed { field: "aoa" });
                }
                (
                    EvidenceFloor::singleton(EvidenceClass::Transferred { aoa }),
                    subject,
                    kind,
                    lanes,
                    None,
                    pilot_tenant,
                )
            }
            ClaimOrigin::Elicitation {
                subject,
                lanes,
                kind,
                pilot_tenant,
            } => (
                EvidenceFloor::singleton(EvidenceClass::Elicited),
                subject,
                kind,
                lanes,
                None,
                pilot_tenant,
            ),
            ClaimOrigin::DeclaredPremise {
                subject,
                lanes,
                kind,
                pilot_tenant,
            } => (
                EvidenceFloor::singleton(EvidenceClass::Assumed),
                subject,
                kind,
                lanes,
                None,
                pilot_tenant,
            ),
            ClaimOrigin::UnreviewedAssertion {
                subject,
                lanes,
                kind,
                pilot_tenant,
            } => (
                EvidenceFloor::singleton(EvidenceClass::Assertion),
                subject,
                kind,
                lanes,
                None,
                pilot_tenant,
            ),
        };

        // LN-1 / LN-2: a claim with a world lane in its origins can NEVER be an Observation
        // or AdministrativeRecord about a real refinery target.
        if subject_world.is_real()
            && lanes.contains_world_lane()
            && matches!(
                kind,
                ClaimKind::Observation | ClaimKind::AdministrativeRecord
            )
        {
            return Err(ClaimError::WorldOriginPromotionRefused {
                detail: "world-origin claim cannot be an Observation or AdministrativeRecord about a real target",
            });
        }

        // LN-5: a PilotObserved claim must carry its pilot tenant.
        if lanes.contains_pilot() && pilot_tenant.is_none() {
            return Err(ClaimError::PilotTenantRequired);
        }

        let scope = ValidationScope {
            validity_box: validity_box.into(),
            calibration: None,
            transfer: transfer_citation.map(|c| c.transfer_validation_id),
        };

        let body = ClaimBody {
            subject: subject.into(),
            prop_key: prop_key.into(),
            support: support.into(),
            additivity,
            value,
            epistemic,
            evidence,
            subject_world,
            kind,
            lanes,
            scope,
            observation,
            rights,
            pilot_tenant,
            authority: authority.into(),
            time,
            supersedes,
        };
        let id = body.derived_id();
        Ok(Self { id, body })
    }

    /// Decode and validate a claim from untrusted [`ClaimWire`], verifying `asserted_id`
    /// and refusing any caller-injected evidence class override (PO-RET-07, INV-RET-15).
    pub fn from_wire(asserted_id: ClaimId, wire: ClaimWire<T>) -> Result<Self, ClaimError> {
        if wire.caller_claimed_class.is_some() {
            return Err(ClaimError::CallerSetEvidenceRefused {
                detail: "wire payload attempted to set evidence class directly",
            });
        }
        let body = wire
            .body
            .ok_or(ClaimError::WireMalformed { field: "body" })?;
        if body.subject_world.is_real()
            && body.lanes.contains_world_lane()
            && matches!(
                body.kind,
                ClaimKind::Observation | ClaimKind::AdministrativeRecord
            )
        {
            return Err(ClaimError::WorldOriginPromotionRefused {
                detail: "wire body attempts to promote world lane to real observation/admin record",
            });
        }
        if body.lanes.contains_pilot() && body.pilot_tenant.is_none() {
            return Err(ClaimError::PilotTenantRequired);
        }
        let recomputed = body.derived_id();
        if recomputed != asserted_id {
            return Err(ClaimError::DerivedIdMismatch {
                expected: asserted_id.0,
                actual: recomputed.0,
            });
        }
        Ok(Self {
            id: asserted_id,
            body,
        })
    }

    #[must_use]
    pub const fn id(&self) -> ClaimId {
        self.id
    }

    #[must_use]
    pub const fn body(&self) -> &ClaimBody<T> {
        &self.body
    }

    /// Computed, NEVER caller-set (§7.3, LN-1, LN-2a):
    /// - `false` whenever `subject_world` is an archetype or synthetic world;
    /// - `false` whenever `lanes` contains a world lane unless `kind` is `Forecast` or
    ///   `Counterfactual` about a real target with an admitted `TransferValidation` id;
    /// - `false` when the claim's evidence floor contains `Assertion`.
    #[must_use]
    pub fn gate_eligible_for_site_claim(&self) -> bool {
        if !self.body.subject_world.is_real() {
            return false;
        }
        if self.body.evidence.contains_assertion() {
            return false;
        }
        if self.body.lanes.contains_world_lane() {
            return matches!(
                self.body.kind,
                ClaimKind::Forecast | ClaimKind::Counterfactual
            ) && self.body.scope.transfer.is_some();
        }
        true
    }

    /// Computed colour view (§8.2).
    #[must_use]
    pub fn color(&self) -> ClaimColor {
        project_color(&self.body.evidence, self.body.scope.calibration.is_some())
    }
}
