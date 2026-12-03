//! BD-046 and BD-047 acceptance tests for `forl-claim`:
//! - Distinct FE-23 `EvidenceLane` and `EventObservationClass` enums;
//! - Non-promotable world lanes default `gate_eligible_for_site_claim = false` (LN-1..5, LN-2a);
//! - `ClaimState` (all 10 variants) -> `KnowledgeState` (5 channel variants) projection (§11.1);
//! - Derived `ClaimId`, tamper rejection (505), caller-set class rejection (PO-RET-07);
//! - `ExactValue` integer-only sealed trait (INV-RET-14);
//! - `EvidenceFloor` partial-order minimal antichains (incomparable middle classes);
//! - `TransferValidation` TV-1..5 admission (missing, expired, trigger, holdout overlap, scope);
//! - NL-1..8 no-laundering rules with planted defects and honest twins.

use forl_claim::{
    Claim, ClaimColor, ClaimError, ClaimId, ClaimKind, ClaimOrigin, ClaimState, ClaimWire,
    DerivedParent, EdgeKind, EpistemicTag, EventObservationClass, EvidenceClass, EvidenceFloor,
    EvidenceLane, ExactValue, KnowledgeState, LaneSet, RevalidationTrigger, SubjectWorld,
    TransferRequest, TransferValidation, admit_optional_transfer, compute_calibration_score,
    derive_epistemic,
};
use forl_qty::{Additivity, ExtBy};
use forl_types::{
    AxisStamp, Digest32, QuadTemporalStamp, RightsLabel, SimTimeNs, TenantId, TimeAxis, UtcInstant,
    WallId, WorldId,
};
use std::collections::BTreeSet;

fn utc(t: i64) -> AxisStamp {
    AxisStamp::Utc(
        QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(0), UtcInstant(1)),
            None,
            UtcInstant(t),
            UtcInstant(t),
            None,
        )
        .unwrap(),
    )
}

fn sim(t: i64) -> AxisStamp {
    AxisStamp::Sim(
        QuadTemporalStamp::new(
            TimeAxis::Sim(WorldId::parse("world-test-1").unwrap()),
            (SimTimeNs(0), SimTimeNs(1)),
            None,
            SimTimeNs(t),
            SimTimeNs(t),
            None,
        )
        .unwrap(),
    )
}

#[test]
fn fe_23_lanes_and_observation_class_are_distinct_and_non_promotable_gate_ineligible() {
    // Empty LaneSet refuses at construction (P1 S2 G03-Q7).
    assert_eq!(LaneSet::from_lanes([]), Err(ClaimError::EmptyLaneSet));

    // Archetype-subject claim is NEVER gate-eligible for a real site claim.
    let arch = Claim::from_origin(
        ClaimOrigin::ModelKernel {
            subject: SubjectWorld::Archetype("PADD3-COKER".into()),
            lanes: LaneSet::singleton(EvidenceLane::ArchetypeSimulated),
            kind: ClaimKind::Forecast,
            pilot_tenant: None,
        },
        "PADD3-COKER/FCC-1",
        "coke_yield",
        "daily",
        Additivity::Extensive { by: ExtBy::Mass },
        ExactValue::new(500i64),
        EpistemicTag::Estimated,
        "box-1",
        None,
        RightsLabel::default(),
        "agent",
        utc(100),
        None,
    )
    .unwrap();
    assert!(!arch.gate_eligible_for_site_claim());

    // Real-target Observation from SyntheticTruth is refused at birth (LN-1 / LN-2).
    let promoted = Claim::from_origin(
        ClaimOrigin::InstrumentOrLabQa {
            lane: EvidenceLane::SyntheticTruth,
            subject: SubjectWorld::Real("SITE-000001".into()),
            observation_class: Some(EventObservationClass::ObservedRegulatorOrSatellite),
            pilot_tenant: None,
        },
        "SITE-000001/CDU-1",
        "throughput",
        "daily",
        Additivity::Extensive { by: ExtBy::Mass },
        100_000i64,
        EpistemicTag::Known,
        "box-1",
        None,
        RightsLabel::default(),
        "obs",
        utc(100),
        None,
    );
    assert!(matches!(
        promoted,
        Err(ClaimError::WorldOriginPromotionRefused { .. })
    ));

    // Real-target Forecast with SyntheticTruth origin WITHOUT TransferValidation is NOT gate-eligible.
    let no_tv = Claim::from_origin(
        ClaimOrigin::ModelKernel {
            subject: SubjectWorld::Real("SITE-000001".into()),
            lanes: LaneSet::singleton(EvidenceLane::SyntheticTruth),
            kind: ClaimKind::Forecast,
            pilot_tenant: None,
        },
        "SITE-000001/CDU-1",
        "throughput",
        "daily",
        Additivity::Extensive { by: ExtBy::Mass },
        100_000i64,
        EpistemicTag::Estimated,
        "box-1",
        None,
        RightsLabel::default(),
        "model",
        utc(100),
        None,
    )
    .unwrap();
    assert!(!no_tv.gate_eligible_for_site_claim());

    // Honest public observed claim IS gate-eligible and preserves its distinct EventObservationClass.
    let public_obs = Claim::from_origin(
        ClaimOrigin::InstrumentOrLabQa {
            lane: EvidenceLane::PublicObserved,
            subject: SubjectWorld::Real("SITE-000001".into()),
            observation_class: Some(EventObservationClass::InferredFromAggregates),
            pilot_tenant: None,
        },
        "SITE-000001/CDU-1",
        "outage",
        "weekly",
        Additivity::Refuse,
        1i64,
        EpistemicTag::Known,
        "box-1",
        None,
        RightsLabel::default(),
        "eia",
        utc(100),
        None,
    )
    .unwrap();
    assert!(public_obs.gate_eligible_for_site_claim());
    assert_eq!(
        public_obs.body().observation,
        Some(EventObservationClass::InferredFromAggregates)
    );

    // LN-5: PilotObserved without pilot_tenant refuses; with tenant succeeds.
    assert_eq!(
        Claim::from_origin(
            ClaimOrigin::InstrumentOrLabQa {
                lane: EvidenceLane::PilotObserved,
                subject: SubjectWorld::Real("SITE-000001".into()),
                observation_class: None,
                pilot_tenant: None,
            },
            "SITE-000001/FCC-1",
            "temp",
            "shift",
            Additivity::Refuse,
            700i64,
            EpistemicTag::Known,
            "box-1",
            None,
            RightsLabel::default(),
            "pilot",
            utc(100),
            None,
        )
        .unwrap_err(),
        ClaimError::PilotTenantRequired
    );
    let pilot_ok = Claim::from_origin(
        ClaimOrigin::InstrumentOrLabQa {
            lane: EvidenceLane::PilotObserved,
            subject: SubjectWorld::Real("SITE-000001".into()),
            observation_class: None,
            pilot_tenant: Some(TenantId::parse("tenant-a").unwrap()),
        },
        "SITE-000001/FCC-1",
        "temp",
        "shift",
        Additivity::Refuse,
        700i64,
        EpistemicTag::Known,
        "box-1",
        None,
        RightsLabel::default(),
        "pilot",
        utc(100),
        None,
    )
    .unwrap();
    assert!(pilot_ok.gate_eligible_for_site_claim());
}

#[test]
fn section_11_1_projection_covers_all_ten_claim_states() {
    assert_eq!(
        ClaimState::Known(42i64).project_to_channel().unwrap(),
        KnowledgeState::Known {
            value: 42,
            estimated: false
        }
    );
    assert_eq!(
        ClaimState::Estimated(42i64).project_to_channel().unwrap(),
        KnowledgeState::Known {
            value: 42,
            estimated: true
        }
    );
    assert_eq!(
        ClaimState::<i64>::Pending {
            expected_at: Some(utc(200))
        }
        .project_to_channel()
        .unwrap(),
        KnowledgeState::Pending {
            expected_at: Some(utc(200))
        }
    );
    assert_eq!(
        ClaimState::<i64>::Unknown.project_to_channel().unwrap(),
        KnowledgeState::Unknown
    );
    assert_eq!(
        ClaimState::<i64>::NotObservable
            .project_to_channel()
            .unwrap(),
        KnowledgeState::Unknown
    );
    assert_eq!(
        ClaimState::<i64>::Indeterminate
            .project_to_channel()
            .unwrap(),
        KnowledgeState::Unknown
    );
    assert_eq!(
        ClaimState::Stale {
            value: 10i64,
            age_ns: 60
        }
        .project_to_channel()
        .unwrap(),
        KnowledgeState::Stale {
            value: 10,
            age_ns: 60
        }
    );
    assert_eq!(
        ClaimState::<i64>::Redacted {
            reason: "mnpi".into()
        }
        .project_to_channel()
        .unwrap(),
        KnowledgeState::Redacted {
            reason: "mnpi".into()
        }
    );
    // Conflicted and NotApplicable NEVER reach a raw channel.
    assert!(matches!(
        ClaimState::<i64>::Conflicted.project_to_channel(),
        Err(ClaimError::NotChannelRepresentable {
            state: "Conflicted"
        })
    ));
    assert!(matches!(
        ClaimState::<i64>::NotApplicable.project_to_channel(),
        Err(ClaimError::NotChannelRepresentable {
            state: "NotApplicable"
        })
    ));
}

#[test]
fn wire_decode_checks_derived_id_and_refuses_caller_set_class() {
    let honest = Claim::from_origin(
        ClaimOrigin::DeclaredPremise {
            subject: SubjectWorld::Real("SITE-000001".into()),
            lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
            kind: ClaimKind::Forecast,
            pilot_tenant: None,
        },
        "SITE-000001/CDU-1",
        "util",
        "weekly",
        Additivity::Refuse,
        91i64,
        EpistemicTag::Estimated,
        "box-1",
        None,
        RightsLabel::default(),
        "agent",
        utc(50),
        None,
    )
    .unwrap();

    // Honest round-trip passes.
    let round = Claim::from_wire(
        honest.id(),
        ClaimWire {
            body: Some(honest.body().clone()),
            caller_claimed_class: None,
        },
    )
    .unwrap();
    assert_eq!(round.id(), honest.id());

    // Planted defect 1: caller tries to inject Measured class on wire -> refused (PO-RET-07).
    assert!(matches!(
        Claim::from_wire(
            honest.id(),
            ClaimWire {
                body: Some(honest.body().clone()),
                caller_claimed_class: Some(EvidenceClass::Measured),
            },
        ),
        Err(ClaimError::CallerSetEvidenceRefused { .. })
    ));

    // Planted defect 2: tampered body byte with old id -> DerivedIdMismatch (505).
    let mut tampered = honest.body().clone();
    tampered.value = 92;
    assert!(matches!(
        Claim::from_wire(
            honest.id(),
            ClaimWire {
                body: Some(tampered),
                caller_claimed_class: None,
            },
        ),
        Err(ClaimError::DerivedIdMismatch { .. })
    ));
    let wrong_id = ClaimId(Digest32::of("forl.test.wrong.v1", b"wrong"));
    assert!(matches!(
        Claim::from_wire(
            wrong_id,
            ClaimWire {
                body: Some(honest.body().clone()),
                caller_claimed_class: None,
            },
        ),
        Err(ClaimError::DerivedIdMismatch { .. })
    ));
}

#[test]
fn transfer_validation_enforces_tv_1_to_tv_5_and_enables_gate_eligibility() {
    let train_a = Digest32::of("forl.test.claim.v1", b"train-a");
    let hold_b = Digest32::of("forl.test.claim.v1", b"holdout-b");
    let model = Digest32::of("forl.test.model.v1", b"fcc-surrogate-v1");

    // TV-2 planted defect: holdout overlaps training lineage -> HoldoutNotIndependent.
    let overlap = TransferValidation::new(
        model,
        BTreeSet::from([train_a]),
        "SITE-000001",
        BTreeSet::from(["FCC-1".to_owned()]),
        BTreeSet::from([train_a]),
        "rms 1.2%",
        86_400,
        utc(1_000),
        RightsLabel::default(),
        "forl-calib",
    );
    assert_eq!(
        overlap.unwrap_err(),
        ClaimError::HoldoutNotIndependent {
            overlapping_claim: train_a
        }
    );

    // Honest TransferValidation record.
    let tv = TransferValidation::new(
        model,
        BTreeSet::from([train_a]),
        "SITE-000001",
        BTreeSet::from(["FCC-1".to_owned()]),
        BTreeSet::from([hold_b]),
        "rms 1.2%",
        86_400,
        utc(1_000),
        RightsLabel::default(),
        "forl-calib",
    )
    .unwrap();

    let honest_req = TransferRequest {
        kind: ClaimKind::Forecast,
        target: "SITE-000001".into(),
        unit: "FCC-1".into(),
        horizon_ns: 3_600,
        at: utc(500),
    };

    // Missing record -> TransferValidationMissing.
    assert_eq!(
        admit_optional_transfer(None, &honest_req, &[]).unwrap_err(),
        ClaimError::TransferValidationMissing
    );

    // Expired by review_by or revalidation trigger -> TransferValidationExpired.
    let mut late = honest_req.clone();
    late.at = utc(1_000);
    assert!(matches!(
        tv.admits(&late, &[]).unwrap_err(),
        ClaimError::TransferValidationExpired { .. }
    ));
    assert!(matches!(
        tv.admits(
            &honest_req,
            &[RevalidationTrigger::CalibrationAlarm {
                family: "F1".into()
            }]
        )
        .unwrap_err(),
        ClaimError::TransferValidationExpired { .. }
    ));

    // Axis mismatch (Sim vs Utc) -> TimeAxisMismatch.
    let mut sim_req = honest_req.clone();
    sim_req.at = sim(500);
    assert_eq!(
        tv.admits(&sim_req, &[]).unwrap_err(),
        ClaimError::TimeAxisMismatch
    );

    // Out of scope (wrong target, wrong unit, wrong kind Observation, horizon too long).
    let mut obs_req = honest_req.clone();
    obs_req.kind = ClaimKind::Observation;
    assert!(matches!(
        tv.admits(&obs_req, &[]).unwrap_err(),
        ClaimError::OutsideValidationScope { .. }
    ));
    let mut far_req = honest_req.clone();
    far_req.horizon_ns = 100_000;
    assert!(matches!(
        tv.admits(&far_req, &[]).unwrap_err(),
        ClaimError::OutsideValidationScope { .. }
    ));

    // Honest admission unlocks gate_eligible_for_site_claim on a real-target Forecast.
    let citation = tv.admits(&honest_req, &[]).unwrap();
    let forecast = Claim::from_origin(
        ClaimOrigin::ModelKernel {
            subject: SubjectWorld::Real("SITE-000001".into()),
            lanes: LaneSet::singleton(EvidenceLane::SyntheticTruth),
            kind: ClaimKind::Forecast,
            pilot_tenant: None,
        },
        "SITE-000001/FCC-1",
        "conv",
        "daily",
        Additivity::Refuse,
        74i64,
        EpistemicTag::Estimated,
        "box-1",
        Some(citation),
        RightsLabel::default(),
        "model",
        utc(500),
        None,
    )
    .unwrap();
    assert!(forecast.gate_eligible_for_site_claim());
}

#[test]
fn evidence_floor_antichains_and_nl_1_to_nl_8_no_laundering_rules() {
    // §7.4 incomparable middle classes form a 2-member antichain!
    let floor = EvidenceFloor::from_classes([
        EvidenceClass::Measured,
        EvidenceClass::ModelledUncalibrated,
        EvidenceClass::Transferred {
            aoa: "padd3-coker".into(),
        },
    ])
    .unwrap();
    assert_eq!(floor.members().len(), 2);
    assert!(
        floor
            .members()
            .contains(&EvidenceClass::ModelledUncalibrated)
    );
    assert!(floor.meets_minimum(&EvidenceClass::Assumed));
    assert!(!floor.meets_minimum(&EvidenceClass::ModelledCalibrated));

    // NL-2: any Assertion collapses the floor to {Assertion}.
    let with_assert =
        EvidenceFloor::from_classes([EvidenceClass::Measured, EvidenceClass::Assertion]).unwrap();
    assert_eq!(with_assert.members().len(), 1);
    assert!(with_assert.contains_assertion());

    // NL-1, NL-2, NL-4, NL-5, NL-6, NL-7 together in derive_epistemic.
    let mut mnpi_rights = RightsLabel::default();
    mnpi_rights
        .walls
        .insert(WallId::parse("wall-mnpi").unwrap());

    let p_val = DerivedParent {
        edge: EdgeKind::NumericDependency,
        color: ClaimColor::Validated,
        floor: EvidenceFloor::singleton(EvidenceClass::Measured),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        epistemic: EpistemicTag::Known,
        rights: RightsLabel::default(),
        refused: false,
    };
    let p_est = DerivedParent {
        edge: EdgeKind::NumericDependency,
        color: ClaimColor::Estimated,
        floor: EvidenceFloor::singleton(EvidenceClass::ModelledUncalibrated),
        lanes: LaneSet::singleton(EvidenceLane::ArchetypeSimulated),
        epistemic: EpistemicTag::Pending,
        rights: mnpi_rights.clone(),
        refused: false,
    };
    let derived = derive_epistemic(&[p_val.clone(), p_est.clone()], false).unwrap();
    assert_eq!(derived.color, ClaimColor::Estimated); // NL-1
    assert_eq!(
        derived.floor,
        EvidenceFloor::singleton(EvidenceClass::ModelledUncalibrated)
    ); // NL-2
    assert!(!derived.calibrated); // NL-4: never inherited
    assert_eq!(derived.epistemic, EpistemicTag::Pending); // NL-5: Pending ∧ Known = Pending
    assert!(
        derived
            .rights
            .walls
            .contains(&WallId::parse("wall-mnpi").unwrap())
    ); // NL-7: monotone
    assert!(derived.lanes.contains_world_lane()); // LN-1: monotone union

    // NL-6: refused parent is absorbing without a declared fallback.
    let mut p_refused = p_val;
    p_refused.refused = true;
    assert_eq!(
        derive_epistemic(&[p_refused.clone(), p_est.clone()], false).unwrap_err(),
        ClaimError::RefusalAbsorbing
    );
    assert!(derive_epistemic(&[p_refused, p_est], true).is_ok());

    // NL-8: calibration_score formula and fixed-slot enforcement.
    assert_eq!(
        compute_calibration_score(false, true, 0.8, 0.0).unwrap(),
        0.0
    );
    assert!(compute_calibration_score(true, false, 0.8, 0.05).is_err());
    let score = compute_calibration_score(true, true, 0.84, 0.10).unwrap();
    // |0.84 - 0.80| / 0.2 = 0.20, max(0.20, 0.10) = 0.20 -> score = 0.80.
    assert!((score - 0.80).abs() < 1e-12);

    // Regression: Assertion floor forces Uncolored even if caller supplies higher parent color;
    // uncalibrated derivation never exceeds Estimated (NL-1 + NL-4).
    let bad_assert_parent = DerivedParent {
        edge: EdgeKind::NumericDependency,
        color: ClaimColor::Verified,
        floor: EvidenceFloor::singleton(EvidenceClass::Assertion),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        epistemic: EpistemicTag::Known,
        rights: RightsLabel::default(),
        refused: false,
    };
    let d_assert = derive_epistemic(&[bad_assert_parent], false).unwrap();
    assert_eq!(d_assert.color, ClaimColor::Uncolored);

    let verified_measured = DerivedParent {
        edge: EdgeKind::NumericDependency,
        color: ClaimColor::Verified,
        floor: EvidenceFloor::singleton(EvidenceClass::Measured),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        epistemic: EpistemicTag::Known,
        rights: RightsLabel::default(),
        refused: false,
    };
    let d_uncal = derive_epistemic(&[verified_measured], false).unwrap();
    assert_eq!(d_uncal.color, ClaimColor::Estimated);
    assert!(!d_uncal.calibrated);

    // Regression: empty holdout / zero horizon / empty aoa are refused at construction.
    let model = Digest32::of("forl.test.model.v1", b"m");
    assert!(matches!(
        TransferValidation::new(
            model,
            BTreeSet::new(),
            "SITE-000001",
            BTreeSet::from(["FCC-1".to_owned()]),
            BTreeSet::new(),
            "empty holdout",
            3600,
            utc(1000),
            RightsLabel::default(),
            "forl-calib",
        ),
        Err(ClaimError::WireMalformed { field: "holdout" })
    ));
    assert!(matches!(
        Claim::from_origin(
            ClaimOrigin::Analogue {
                aoa: "   ".into(),
                subject: SubjectWorld::Real("SITE-000001".into()),
                lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
                kind: ClaimKind::Forecast,
                pilot_tenant: None,
            },
            "SITE-000001/FCC-1",
            "yield",
            "daily",
            Additivity::Refuse,
            1i64,
            EpistemicTag::Estimated,
            "box-1",
            None,
            RightsLabel::default(),
            "agent",
            utc(100),
            None,
        ),
        Err(ClaimError::WireMalformed { field: "aoa" })
    ));
}
