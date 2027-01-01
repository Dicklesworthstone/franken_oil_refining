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
    Claim, ClaimBody, ClaimColor, ClaimError, ClaimId, ClaimKind, ClaimOrigin, ClaimPayload,
    ClaimState, ClaimWire, DerivedParent, EdgeKind, EpistemicTag, EventObservationClass,
    EvidenceClass, EvidenceFloor, EvidenceLane, IntervalKind, KnowledgeState, LaneSet, Nobody,
    Parent, Representation, RevalidationTrigger, Statement, SubjectWorld, TransferRequest,
    TransferValidation, Vouch, admit_optional_transfer, compute_calibration_score,
    derive_epistemic,
};
use forl_qty::{Additivity, ExtBy};
use forl_types::{
    AxisStamp, C1Float, Digest32, QuadTemporalStamp, Refusal, RightsLabel, SimTimeNs, TenantId,
    TimeAxis, UtcInstant, WallId, WorldId,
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
            inputs: Vec::new(),
            subject: SubjectWorld::Archetype("PADD3-COKER".into()),
            lanes: LaneSet::singleton(EvidenceLane::ArchetypeSimulated),
            kind: ClaimKind::Forecast,
            pilot_tenant: None,
        },
        says(
            "PADD3-COKER/FCC-1",
            "coke_yield",
            "daily",
            Additivity::Extensive { by: ExtBy::Mass },
            500i64,
            EpistemicTag::Estimated,
            utc(100),
        ),
        None,
        &Shop::new(),
    )
    .unwrap();
    assert!(!arch.gate_eligible_for_site_claim());

    // Real-target Observation from SyntheticTruth is refused at birth (LN-1 / LN-2).
    let promoted = Claim::from_origin(
        ClaimOrigin::InstrumentOrLabQa {
            record: qa_record(),
            lane: EvidenceLane::SyntheticTruth,
            subject: SubjectWorld::Real("SITE-000001".into()),
            observation_class: Some(EventObservationClass::ObservedRegulatorOrSatellite),
            pilot_tenant: None,
        },
        says(
            "SITE-000001/CDU-1",
            "throughput",
            "daily",
            Additivity::Extensive { by: ExtBy::Mass },
            100_000i64,
            EpistemicTag::Known,
            utc(100),
        ),
        None,
        &Shop::new(),
    );
    assert!(matches!(
        promoted,
        Err(ClaimError::WorldOriginPromotionRefused { .. })
    ));

    // Real-target Forecast with SyntheticTruth origin WITHOUT TransferValidation is NOT gate-eligible.
    let no_tv = Claim::from_origin(
        ClaimOrigin::ModelKernel {
            inputs: Vec::new(),
            subject: SubjectWorld::Real("SITE-000001".into()),
            lanes: LaneSet::singleton(EvidenceLane::SyntheticTruth),
            kind: ClaimKind::Forecast,
            pilot_tenant: None,
        },
        says(
            "SITE-000001/CDU-1",
            "throughput",
            "daily",
            Additivity::Extensive { by: ExtBy::Mass },
            100_000i64,
            EpistemicTag::Estimated,
            utc(100),
        ),
        None,
        &Shop::new(),
    )
    .unwrap();
    assert!(!no_tv.gate_eligible_for_site_claim());

    // Honest public observed claim IS gate-eligible and preserves its distinct EventObservationClass.
    let public_obs = Claim::from_origin(
        ClaimOrigin::InstrumentOrLabQa {
            record: qa_record(),
            lane: EvidenceLane::PublicObserved,
            subject: SubjectWorld::Real("SITE-000001".into()),
            observation_class: Some(EventObservationClass::InferredFromAggregates),
            pilot_tenant: None,
        },
        says(
            "SITE-000001/CDU-1",
            "outage",
            "weekly",
            Additivity::Refuse,
            1i64,
            EpistemicTag::Known,
            utc(100),
        ),
        None,
        &Shop::new(),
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
                record: qa_record(),
                lane: EvidenceLane::PilotObserved,
                subject: SubjectWorld::Real("SITE-000001".into()),
                observation_class: None,
                pilot_tenant: None,
            },
            says(
                "SITE-000001/FCC-1",
                "temp",
                "shift",
                Additivity::Refuse,
                700i64,
                EpistemicTag::Known,
                utc(100)
            ),
            None,
            &Shop::new()
        )
        .unwrap_err(),
        ClaimError::PilotTenantRequired
    );
    let pilot_ok = Claim::from_origin(
        ClaimOrigin::InstrumentOrLabQa {
            record: qa_record(),
            lane: EvidenceLane::PilotObserved,
            subject: SubjectWorld::Real("SITE-000001".into()),
            observation_class: None,
            pilot_tenant: Some(TenantId::parse("tenant-a").unwrap()),
        },
        says(
            "SITE-000001/FCC-1",
            "temp",
            "shift",
            Additivity::Refuse,
            700i64,
            EpistemicTag::Known,
            utc(100),
        ),
        None,
        &Shop::new(),
    )
    .unwrap();
    assert!(pilot_ok.gate_eligible_for_site_claim());
    // Its author gave it no label. Whose data it is stands there all the same (§7.6).
    let label = &pilot_ok.body().rights.tenants;
    assert_eq!(*label, [TenantId::parse("tenant-a").unwrap()].into());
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
        says(
            "SITE-000001/CDU-1",
            "util",
            "weekly",
            Additivity::Refuse,
            91i64,
            EpistemicTag::Estimated,
            utc(50),
        ),
        None,
        &Shop::new(),
    )
    .unwrap();

    let known = Shop {
        issued: vec![honest.id()],
    };
    let wire = |body: &ClaimBody<i64>, class: Option<&str>| ClaimWire {
        id: honest.id(),
        evidence_class: class.map(str::to_owned),
        body: body.canonical_bytes(),
    };

    // Honest round trip.
    let round = Claim::from_wire(&wire(honest.body(), None), &known).unwrap();
    assert_eq!(round, honest);

    // A sender who names a class is refused, even for a claim that was issued here (PO-RET-07).
    let named = wire(honest.body(), Some("Measured"));
    assert!(matches!(
        Claim::<i64>::from_wire(&named, &known),
        Err(ClaimError::CallerSetEvidenceRefused { .. })
    ));

    // A changed body under the old id, and the old body under a wrong id (505).
    let mut tampered = honest.body().clone();
    tampered.value = 92;
    assert!(matches!(
        Claim::<i64>::from_wire(&wire(&tampered, None), &known),
        Err(ClaimError::DerivedIdMismatch(_))
    ));
    let mut wrong = wire(honest.body(), None);
    wrong.id = ClaimId(Digest32::of("forl.test.wrong.v1", b"wrong"));
    assert!(matches!(
        Claim::<i64>::from_wire(&wrong, &known),
        Err(ClaimError::DerivedIdMismatch(_))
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
            inputs: Vec::new(),
            subject: SubjectWorld::Real("SITE-000001".into()),
            lanes: LaneSet::singleton(EvidenceLane::SyntheticTruth),
            kind: ClaimKind::Forecast,
            pilot_tenant: None,
        },
        says(
            "SITE-000001/FCC-1",
            "conv",
            "daily",
            Additivity::Refuse,
            74i64,
            EpistemicTag::Estimated,
            utc(500),
        ),
        Some(&citation),
        &Shop::new(),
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
            says(
                "SITE-000001/FCC-1",
                "yield",
                "daily",
                Additivity::Refuse,
                1i64,
                EpistemicTag::Estimated,
                utc(100)
            ),
            None,
            &Shop::new()
        ),
        Err(ClaimError::WireMalformed { field: "aoa" })
    ));
}

// ---- Nobody mints evidence by writing it down (§7.3, §8.1, PO-RET-07) ----

fn qa_record() -> Digest32 {
    Digest32::of("forl.test.qa.v1", b"bench sheet 17")
}

/// A store that holds one bench sheet and remembers the claims that it issued.
struct Shop {
    issued: Vec<ClaimId>,
}

impl Shop {
    const fn new() -> Self {
        Self { issued: Vec::new() }
    }
}

impl Vouch for Shop {
    fn has_record(&self, record: Digest32, subject: &str) -> bool {
        record == qa_record() && subject.starts_with("SITE-000001/")
    }

    fn issued(&self, claim: ClaimId) -> bool {
        self.issued.contains(&claim)
    }
}

fn says<T: ClaimPayload>(
    subject: &str,
    prop_key: &str,
    support: &str,
    additivity: Additivity,
    value: T,
    epistemic: EpistemicTag,
    time: AxisStamp,
) -> Statement<T> {
    Statement {
        subject: subject.into(),
        prop_key: prop_key.into(),
        support: support.into(),
        additivity,
        value,
        epistemic,
        validity_box: "box-1".into(),
        rights: RightsLabel::default(),
        authority: "test".into(),
        time,
        supersedes: None,
    }
}

fn reading(value: i64) -> Statement<i64> {
    let known = EpistemicTag::Known;
    says(
        "SITE-000001/FCC-1",
        "temp",
        "shift",
        Additivity::Refuse,
        value,
        known,
        utc(100),
    )
}

fn real() -> SubjectWorld {
    SubjectWorld::Real("SITE-000001".into())
}

fn measured(lane: EvidenceLane, tenant: Option<&str>) -> ClaimOrigin {
    ClaimOrigin::InstrumentOrLabQa {
        record: qa_record(),
        lane,
        subject: real(),
        observation_class: None,
        pilot_tenant: tenant.map(|t| TenantId::parse(t).unwrap()),
    }
}

fn model(subject: SubjectWorld, lane: EvidenceLane, inputs: Vec<Parent>) -> ClaimOrigin {
    ClaimOrigin::ModelKernel {
        inputs,
        subject,
        lanes: LaneSet::singleton(lane),
        kind: ClaimKind::Forecast,
        pilot_tenant: None,
    }
}

fn imported() -> ClaimOrigin {
    ClaimOrigin::UnreviewedAssertion {
        subject: real(),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        kind: ClaimKind::Observation,
        pilot_tenant: None,
    }
}

fn computed(parents: Vec<Parent>, subject: SubjectWorld) -> ClaimOrigin {
    ClaimOrigin::DeterministicTransform { parents, subject }
}

/// Written down by somebody, with the digest that belongs to it.
fn sent<T: ClaimPayload>(body: &ClaimBody<T>) -> ClaimWire {
    ClaimWire {
        id: body.derived_id(),
        evidence_class: None,
        body: body.canonical_bytes(),
    }
}

#[test]
fn a_measurement_needs_a_record_that_somebody_holds() {
    let public = || measured(EvidenceLane::PublicObserved, None);
    let held = Claim::from_origin(public(), reading(700), None, &Shop::new()).unwrap();
    assert!(held.gate_eligible_for_site_claim());
    assert_eq!(held.body().record, Some(qa_record()));

    let what = "the record of this measurement";
    let nobody = Claim::from_origin(public(), reading(700), None, &Nobody);
    assert_eq!(nobody.unwrap_err(), ClaimError::NotVouchedFor { what });
    // The sheet exists, for another site.
    let mut elsewhere = reading(700);
    elsewhere.subject = "SITE-000002/FCC-1".into();
    let elsewhere = Claim::from_origin(public(), elsewhere, None, &Shop::new());
    assert_eq!(elsewhere.unwrap_err(), ClaimError::NotVouchedFor { what });
}

#[test]
fn of_a_strangers_claim_only_an_assertion_is_taken() {
    let shop = Shop::new();
    let public = measured(EvidenceLane::PublicObserved, None);
    let honest = Claim::from_origin(public, reading(700), None, &shop).unwrap();
    let what = "the evidence of this claim";

    // Whole, with the right digest, and still nobody's: the same bytes pass once the store has issued them.
    let wire = sent(honest.body());
    assert_eq!(wire, honest.to_wire());
    let stranger = Claim::<i64>::from_wire(&wire, &shop);
    assert_eq!(stranger.unwrap_err(), ClaimError::NotVouchedFor { what });
    let known = Shop {
        issued: vec![honest.id()],
    };
    assert_eq!(Claim::<i64>::from_wire(&wire, &known).unwrap(), honest);

    // An import that was talked up on the way: every kind of better evidence is refused, a made-up admission too.
    let import = Claim::from_origin(imported(), reading(700), None, &Nobody).unwrap();
    let import = import.body();
    assert!(Claim::<i64>::from_wire(&sent(import), &known).is_ok());
    let made_up = Some(Digest32::of("forl.test.none.v1", b"no such record"));
    for class in [
        EvidenceClass::Measured,
        EvidenceClass::Derived,
        EvidenceClass::ModelledCalibrated,
        EvidenceClass::ModelledUncalibrated,
        EvidenceClass::Transferred { aoa: "a".into() },
        EvidenceClass::Elicited,
        EvidenceClass::Assumed,
    ] {
        let mut body = import.clone();
        body.evidence = EvidenceFloor::singleton(class);
        let forged = Claim::<i64>::from_wire(&sent(&body), &known);
        assert_eq!(forged.unwrap_err(), ClaimError::NotVouchedFor { what });
    }
    let mut calibrated = import.clone();
    calibrated.scope.calibration = made_up;
    let mut validated = import.clone();
    validated.scope.transfer = made_up;
    for body in [calibrated, validated] {
        let forged = Claim::<i64>::from_wire(&sent(&body), &known);
        assert_eq!(forged.unwrap_err(), ClaimError::NotVouchedFor { what });
    }
}

#[test]
fn a_sent_claim_keeps_to_the_lanes_even_if_it_was_issued() {
    let import = Claim::from_origin(imported(), reading(700), None, &Nobody).unwrap();
    let decode = |body: ClaimBody<i64>| {
        let id = body.derived_id();
        Claim::<i64>::from_wire(&sent(&body), &Shop { issued: vec![id] })
    };
    // Synthetic truth, sent as an observation of a real site (LN-1), and a pilot without its tenant (LN-5).
    let mut promoted = import.body().clone();
    promoted.lanes = LaneSet::singleton(EvidenceLane::SyntheticTruth);
    let mut nameless = import.body().clone();
    nameless.lanes = LaneSet::singleton(EvidenceLane::PilotObserved);
    let mut named = nameless.clone();
    named.pilot_tenant = Some(TenantId::parse("tenant-a").unwrap());

    assert!(matches!(
        decode(promoted).unwrap_err(),
        ClaimError::WorldOriginPromotionRefused { .. }
    ));
    assert_eq!(
        decode(nameless).unwrap_err(),
        ClaimError::PilotTenantRequired
    );
    // The label says whose data it is, or everybody could read it.
    let mislabelled = ClaimError::WireMalformed { field: "rights" };
    assert_eq!(decode(named.clone()).unwrap_err(), mislabelled);
    let other = TenantId::parse("tenant-b").unwrap();
    named.rights.tenants.insert(other);
    assert_eq!(decode(named.clone()).unwrap_err(), mislabelled);
    named.rights.tenants.extend(named.pilot_tenant.clone());
    assert!(decode(named).is_ok());
}

#[test]
fn every_part_of_a_body_moves_its_id() {
    let public = measured(EvidenceLane::PublicObserved, None);
    let claim = Claim::from_origin(public, reading(700), None, &Shop::new()).unwrap();
    let other = Digest32::of("forl.test.other.v1", b"other");
    let changes: [fn(&mut ClaimBody<i64>, Digest32); 19] = [
        |b, _| b.subject.push('x'),
        |b, _| b.prop_key.push('x'),
        |b, _| b.support.push('x'),
        |b, _| b.additivity = Additivity::Extensive { by: ExtBy::Mass },
        |b, _| b.value += 1,
        |b, _| b.epistemic = EpistemicTag::Estimated,
        |b, _| b.evidence = EvidenceFloor::singleton(EvidenceClass::Derived),
        |b, _| b.subject_world = SubjectWorld::Archetype("SITE-000001".into()),
        |b, _| b.kind = ClaimKind::Forecast,
        |b, _| b.lanes = LaneSet::singleton(EvidenceLane::SyntheticTruth),
        |b, _| b.scope.validity_box.push('x'),
        |b, other| b.scope.calibration = Some(other),
        |b, other| b.scope.transfer = Some(other),
        |b, _| b.observation = Some(EventObservationClass::ReportedDisclosure),
        |b, _| b.pilot_tenant = Some(TenantId::parse("tenant-a").unwrap()),
        |b, _| b.authority.push('x'),
        |b, _| b.time = utc(101),
        |b, other| b.supersedes = Some(ClaimId(other)),
        |b, other| b.record = Some(other),
    ];
    let mut ids = BTreeSet::from([claim.id()]);
    for change in changes {
        let mut body = claim.body().clone();
        change(&mut body, other);
        assert!(ids.insert(body.derived_id()), "{body:?}");
    }
    let mut walled = claim.body().clone();
    walled.rights.walls.insert(WallId::parse("wall-a").unwrap());
    assert!(ids.insert(walled.derived_id()));
    for edge in [EdgeKind::NumericDependency, EdgeKind::Review] {
        let mut body = claim.body().clone();
        body.inputs = vec![(edge, claim.id())];
        assert!(ids.insert(body.derived_id()));
    }
}

#[test]
fn a_citation_counts_for_the_claim_that_it_was_asked_about() {
    let record = TransferValidation::new(
        Digest32::of("forl.test.model.v1", b"trained on 400 worlds"),
        BTreeSet::new(),
        "SITE-000001",
        BTreeSet::from(["FCC-1".to_owned()]),
        BTreeSet::from([Digest32::of("forl.test.claim.v1", b"holdout")]),
        "rms 1.2%",
        86_400,
        utc(1_000),
        RightsLabel::default(),
        "forl-calib",
    )
    .unwrap();
    let asked = TransferRequest {
        kind: ClaimKind::Forecast,
        target: "SITE-000001".into(),
        unit: "FCC-1".into(),
        horizon_ns: 3_600,
        at: utc(100),
    };
    let citation = record.admits(&asked, &[]).unwrap();
    assert_eq!(citation.transfer_validation_id(), record.id());
    let trained = |subject: SubjectWorld, kind| ClaimOrigin::ModelKernel {
        inputs: Vec::new(),
        subject,
        lanes: LaneSet::singleton(EvidenceLane::SyntheticTruth),
        kind,
        pilot_tenant: None,
    };
    let claim = |origin, says| Claim::from_origin(origin, says, Some(&citation), &Nobody);

    let honest = claim(trained(real(), ClaimKind::Forecast), reading(74)).unwrap();
    assert!(honest.gate_eligible_for_site_claim());
    assert_eq!(honest.body().scope.transfer, Some(record.id()));

    let mut other_unit = reading(74);
    other_unit.subject = "SITE-000001/CDU-1".into();
    let mut later = reading(74);
    later.time = utc(101);
    let other_site = SubjectWorld::Real("SITE-000002".into());
    let world = SubjectWorld::Synthetic("SITE-000001".into());
    let forecast = ClaimKind::Forecast;
    for wrong in [
        claim(trained(real(), forecast), other_unit),
        claim(trained(real(), forecast), later),
        claim(trained(other_site, forecast), reading(74)),
        claim(trained(world, forecast), reading(74)),
        claim(trained(real(), ClaimKind::Counterfactual), reading(74)),
    ] {
        assert!(matches!(
            wrong.unwrap_err(),
            ClaimError::OutsideValidationScope { .. }
        ));
    }
}

#[test]
fn a_computed_claim_takes_what_its_inputs_hand_on() {
    let shop = Shop::new();
    let pilot = measured(EvidenceLane::PilotObserved, Some("tenant-a"));
    let mut walled = reading(700);
    walled.rights.walls.insert(WallId::parse("wall-a").unwrap());
    let read = Claim::from_origin(pilot, walled, None, &shop).unwrap();
    let public = model(real(), EvidenceLane::PublicObserved, Vec::new());
    let mut pending = reading(5);
    pending.epistemic = EpistemicTag::Pending;
    let forecast = Claim::from_origin(public, pending, None, &shop).unwrap();

    let one = computed(vec![read.parent(EdgeKind::NumericDependency)], real());
    let one = Claim::from_origin(one, reading(1), None, &shop).unwrap();
    assert_eq!(
        one.body().evidence,
        EvidenceFloor::singleton(EvidenceClass::Derived)
    );
    assert_eq!(one.body().kind, ClaimKind::Observation);

    let twice = || {
        vec![
            read.parent(EdgeKind::ObservationSupport),
            forecast.parent(EdgeKind::NumericDependency),
            read.parent(EdgeKind::ObservationSupport),
        ]
    };
    let both = Claim::from_origin(computed(twice(), real()), reading(2), None, &shop).unwrap();
    let body = both.body();
    assert_eq!(
        body.evidence,
        EvidenceFloor::singleton(EvidenceClass::ModelledUncalibrated)
    );
    assert_eq!(body.kind, ClaimKind::Forecast);
    assert_eq!(body.epistemic, EpistemicTag::Pending);
    assert_eq!(
        body.pilot_tenant,
        Some(TenantId::parse("tenant-a").unwrap())
    );
    assert!(body.lanes.contains_pilot() && body.lanes.contains(EvidenceLane::PublicObserved));
    assert!(
        body.rights
            .walls
            .contains(&WallId::parse("wall-a").unwrap())
    );
    assert_eq!(
        body.inputs,
        vec![
            (EdgeKind::NumericDependency, forecast.id()),
            (EdgeKind::ObservationSupport, read.id()),
        ]
    );

    // An unreviewed import takes everything that is computed with it down, in a model too.
    let import = Claim::from_origin(imported(), reading(9), None, &shop).unwrap();
    let with = |edge| {
        vec![
            read.parent(EdgeKind::NumericDependency),
            import.parent(edge),
        ]
    };
    let assertion = EvidenceFloor::singleton(EvidenceClass::Assertion);
    for origin in [
        computed(with(EdgeKind::NumericDependency), real()),
        model(
            real(),
            EvidenceLane::PublicObserved,
            with(EdgeKind::ModelTraining),
        ),
    ] {
        let low = Claim::from_origin(origin, reading(3), None, &shop).unwrap();
        assert_eq!(low.body().evidence, assertion);
        assert!(!low.gate_eligible_for_site_claim());
    }
    // As a document about the value it takes nothing down and lifts nothing.
    let noted = computed(with(EdgeKind::OriginDocumentation), real());
    let noted = Claim::from_origin(noted, reading(3), None, &shop).unwrap();
    assert_eq!(noted.body().evidence, one.body().evidence);
    // A computed claim needs something to compute with.
    let papers_only = computed(vec![read.parent(EdgeKind::Review)], real());
    assert!(Claim::from_origin(papers_only, reading(3), None, &shop).is_err());
    assert!(Claim::from_origin(computed(Vec::new(), real()), reading(3), None, &shop).is_err());
}

#[test]
fn what_each_edge_hands_on() {
    let training = [
        EdgeKind::NumericDependency,
        EdgeKind::ObservationSupport,
        EdgeKind::ModelTraining,
    ];
    let lanes_only = [EdgeKind::Calibration, EdgeKind::Supersession];
    let rights_only = [EdgeKind::OriginDocumentation, EdgeKind::Review];
    let hands_on = |e: EdgeKind| (e.propagates_epistemic_floor(), e.propagates_lanes());
    assert!(training.map(hands_on).iter().all(|on| *on == (true, true)));
    assert!(
        lanes_only
            .map(hands_on)
            .iter()
            .all(|on| *on == (false, true))
    );
    assert!(
        rights_only
            .map(hands_on)
            .iter()
            .all(|on| *on == (false, false))
    );
    // A calibration cannot be told as evidence in a transform, which has no model.
    let shop = Shop::new();
    let public = measured(EvidenceLane::PublicObserved, None);
    let read = Claim::from_origin(public, reading(700), None, &shop).unwrap();
    for edge in [EdgeKind::ModelTraining, EdgeKind::Calibration] {
        let parents = vec![read.parent(EdgeKind::NumericDependency), read.parent(edge)];
        let odd = Claim::from_origin(computed(parents, real()), reading(1), None, &shop);
        assert!(matches!(
            odd.unwrap_err(),
            ClaimError::CallerSetEvidenceRefused { .. }
        ));
    }
}

#[test]
fn a_simulated_world_trains_a_model_and_enters_no_number_of_a_real_site() {
    let shop = Shop::new();
    let archetype = SubjectWorld::Archetype("PADD3-COKER".into());
    // Its author says "public", and it comes from the archetype all the same.
    let about_a_world = model(archetype.clone(), EvidenceLane::PublicObserved, Vec::new());
    let simulated = Claim::from_origin(about_a_world, reading(5), None, &shop).unwrap();
    assert!(simulated.body().lanes.contains_world_lane());

    for edge in [EdgeKind::NumericDependency, EdgeKind::ObservationSupport] {
        let number = computed(vec![simulated.parent(edge)], real());
        assert!(matches!(
            Claim::from_origin(number, reading(5), None, &shop).unwrap_err(),
            ClaimError::WorldOriginPromotionRefused { .. }
        ));
    }
    let among_worlds = computed(
        vec![simulated.parent(EdgeKind::NumericDependency)],
        archetype,
    );
    assert!(Claim::from_origin(among_worlds, reading(5), None, &shop).is_ok());

    let trained = vec![simulated.parent(EdgeKind::ModelTraining)];
    let trained = model(real(), EvidenceLane::PublicObserved, trained);
    let trained = Claim::from_origin(trained, reading(5), None, &shop).unwrap();
    assert!(trained.body().lanes.contains_world_lane());
    assert!(!trained.gate_eligible_for_site_claim());
}

#[test]
fn only_an_instrument_observes_and_two_pilots_do_not_mix() {
    let shop = Shop::new();
    let lanes = LaneSet::singleton(EvidenceLane::PublicObserved);
    let (subject, kind, pilot_tenant) = (real, ClaimKind::Observation, None::<TenantId>);
    let aoa = "a".to_owned();
    for origin in [
        ClaimOrigin::ModelKernel {
            inputs: Vec::new(),
            subject: subject(),
            lanes,
            kind,
            pilot_tenant: pilot_tenant.clone(),
        },
        ClaimOrigin::Analogue {
            aoa,
            subject: subject(),
            lanes,
            kind,
            pilot_tenant: pilot_tenant.clone(),
        },
        ClaimOrigin::Elicitation {
            subject: subject(),
            lanes,
            kind,
            pilot_tenant: pilot_tenant.clone(),
        },
        ClaimOrigin::DeclaredPremise {
            subject: subject(),
            lanes,
            kind,
            pilot_tenant,
        },
    ] {
        assert!(matches!(
            Claim::from_origin(origin, reading(1), None, &shop).unwrap_err(),
            ClaimError::CallerSetEvidenceRefused { .. }
        ));
    }

    let of = |tenant| {
        let pilot = measured(EvidenceLane::PilotObserved, Some(tenant));
        let read = Claim::from_origin(pilot, reading(1), None, &shop).unwrap();
        read.parent(EdgeKind::NumericDependency)
    };
    let one = computed(vec![of("tenant-a"), of("tenant-a")], real());
    assert!(Claim::from_origin(one, reading(1), None, &shop).is_ok());
    let two = computed(vec![of("tenant-a"), of("tenant-b")], real());
    assert_eq!(
        Claim::from_origin(two, reading(1), None, &shop).unwrap_err(),
        ClaimError::WireMalformed {
            field: "pilot_tenant"
        }
    );
}

// ---- What a value can be (§7.2) ----

fn stated<T: ClaimPayload>(value: T) -> Statement<T> {
    let known = EpistemicTag::Known;
    says(
        "SITE-000001/FCC-1",
        "conv",
        "day",
        Additivity::Refuse,
        value,
        known,
        utc(100),
    )
}

fn level(p: f64) -> C1Float {
    C1Float::new(p)
}

#[test]
fn a_value_that_is_none_is_refused_when_built_and_when_sent() {
    let artifact = Digest32::of("forl.test.draws.v1", b"400 draws");
    let of = ClaimId(artifact);
    let interval = |lo, hi, kind| Representation::Interval { lo, hi, kind };
    let credible = |p| IntervalKind::Credible { level: level(p) };
    let conformal = |p| IntervalKind::Conformal {
        level: level(p),
        calibration: artifact,
    };
    let quantiles = |points: &[(f64, i64)]| {
        let points = points.iter().map(|(p, value)| (level(*p), *value));
        Representation::Quantiles(points.collect())
    };
    let ensemble = |index: &str| Representation::Ensemble {
        index: index.into(),
        artifact,
    };
    let projected = |policy: &str| Representation::Projected {
        value: 5,
        policy: policy.into(),
        of,
    };
    let honest = [
        quantiles(&[(0.1, 60), (0.5, 74), (0.9, 74)]),
        interval(60, 60, IntervalKind::Enclosure),
        interval(60, 80, IntervalKind::Manski),
        interval(60, 80, credible(0.8)),
        interval(60, 80, conformal(0.8)),
        ensemble("worlds-7"),
        Representation::Category("ULSD".into()),
        projected("P50"),
    ];
    let wrong = [
        quantiles(&[]),
        quantiles(&[(0.1, 60), (0.5, 59)]),
        quantiles(&[(0.5, 60), (0.5, 61)]),
        quantiles(&[(0.0, 60)]),
        quantiles(&[(1.0, 60)]),
        quantiles(&[(f64::NAN, 60)]),
        interval(61, 60, IntervalKind::Enclosure),
        interval(60, 80, credible(1.0)),
        interval(60, 80, conformal(0.0)),
        ensemble(" "),
        Representation::Category(String::new()),
        projected(" "),
    ];
    let mut payloads = BTreeSet::new();
    for value in honest {
        assert!(payloads.insert(value.encode_payload()), "{value:?}");
        assert!(Claim::from_origin(imported(), stated(value), None, &Nobody).is_ok());
    }
    let good = Claim::from_origin(imported(), stated(projected("P50")), None, &Nobody).unwrap();
    for value in wrong {
        let built = Claim::from_origin(imported(), stated(value.clone()), None, &Nobody);
        assert!(
            matches!(built, Err(ClaimError::WireMalformed { .. })),
            "{value:?}"
        );
        let mut body = good.body().clone();
        body.value = value;
        let decoded = Claim::<Representation<i64>>::from_wire(&sent(&body), &Nobody);
        assert!(matches!(decoded, Err(ClaimError::Undecodable(_))));
    }
}

#[test]
fn real_numbers_are_finite_and_have_an_order() {
    let real = |x: f64| Claim::from_origin(imported(), stated(C1Float::new(x)), None, &Nobody);
    assert!(real(-0.0).is_ok());
    assert_eq!(real(-0.0).unwrap().id(), real(0.0).unwrap().id());
    assert!(real(f64::NAN).is_err() && real(f64::INFINITY).is_err());
    let between = |lo: f64, hi: f64| {
        let (lo, hi) = (C1Float::new(lo), C1Float::new(hi));
        let kind = IntervalKind::Manski;
        Representation::Interval { lo, hi, kind }.check()
    };
    assert!(between(-1.5, 0.5).is_ok());
    assert!(between(0.5, -1.5).is_err() && between(0.5, f64::NAN).is_err());
    // A label has no order, so it has no interval.
    let (lo, hi, kind) = ("a".to_owned(), "b".to_owned(), IntervalKind::Manski);
    assert!(Representation::Interval { lo, hi, kind }.check().is_err());
}

#[test]
fn what_is_computed_with_a_refused_value_is_refused() {
    let shop = Shop::new();
    let public = || measured(EvidenceLane::PublicObserved, None);
    let what = "no assay of this crude".to_owned();
    let refusal = Refusal::new(212, Some("assay_missing"), "forl-claim", what).unwrap();
    let refused: Representation<i64> = Representation::Refused(refusal);
    let refused = Claim::from_origin(public(), stated(refused), None, &shop).unwrap();
    // Measured by a held record, and still no evidence for a gate.
    assert!(!refused.gate_eligible_for_site_claim());

    let read = Claim::from_origin(public(), reading(700), None, &shop).unwrap();
    let with = |edge| {
        vec![
            read.parent(EdgeKind::NumericDependency),
            refused.parent(edge),
        ]
    };
    for origin in [
        computed(with(EdgeKind::ObservationSupport), real()),
        model(
            real(),
            EvidenceLane::PublicObserved,
            with(EdgeKind::ModelTraining),
        ),
    ] {
        let absorbed = Claim::from_origin(origin, reading(1), None, &shop);
        assert_eq!(absorbed.unwrap_err(), ClaimError::RefusalAbsorbing);
    }
    // A document that was refused takes nothing away from the value that it stands beside.
    let noted = computed(with(EdgeKind::OriginDocumentation), real());
    assert!(Claim::from_origin(noted, reading(1), None, &shop).is_ok());
}

#[test]
fn each_refusal_has_its_registered_code() {
    let detail = "test";
    let digest = Digest32::of("forl.test.refusal.v1", b"a");
    let wrong = digest.verify("forl.test.refusal.v1", b"b").unwrap_err();
    let cut = ClaimWire::decode(b"").unwrap_err();
    let of = |error: ClaimError| {
        let refusal = error.refusal().unwrap();
        assert!(!refusal.what().is_empty());
        (
            refusal.code().value(),
            refusal.subcase(),
            refusal.exit().value(),
        )
    };
    let text = || detail.to_owned();
    let empty = LaneSet::from_lanes([]).unwrap_err();
    for (error, code, subcase, exit) in [
        (empty, 208, Some("lane_set_empty"), 3),
        (
            ClaimError::CallerSetEvidenceRefused { detail },
            208,
            None,
            3,
        ),
        (ClaimError::NotVouchedFor { what: detail }, 208, None, 3),
        (
            ClaimError::WorldOriginPromotionRefused { detail },
            202,
            None,
            3,
        ),
        (
            ClaimError::TransferValidationMissing,
            212,
            Some("transfer_validation_missing"),
            3,
        ),
        (
            ClaimError::TransferValidationExpired { detail: text() },
            212,
            Some("transfer_validation_expired"),
            3,
        ),
        (
            ClaimError::OutsideValidationScope { detail: text() },
            212,
            Some("outside_validation_scope"),
            3,
        ),
        (
            ClaimError::HoldoutNotIndependent {
                overlapping_claim: digest,
            },
            212,
            Some("holdout_not_independent"),
            3,
        ),
        (wrong.into(), 505, Some("derived_id_mismatch"), 8),
        (cut, 902, Some("canonical_decode_rejected"), 5),
    ] {
        assert_eq!(of(error), (code, subcase, exit));
    }
    // No row, no code.
    assert!(ClaimError::PilotTenantRequired.refusal().is_err());
}
