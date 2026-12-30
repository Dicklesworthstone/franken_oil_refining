//! BD-082 acceptance suite (`forl-warrant`, K1 pure, zero `std::fs`):
//! OT boundary (`401 isa_l0_l2_or_sis_write` for L0, L1, L2, SIS, and unresolvable targets;
//! phase-keyed M0 `Fix::None` vs M1 §41.8 golden; precedes grant steps), derived MOC triggers
//! (`402 moc_required` across promotion, IOW, SOL, out-of-window, policy logic, envelope,
//! process chemistry, procedure, control software, staffing; `HA-MOC-APPROVE` control), and
//! 10,000-effect OT-boundary property sweep.

use forl_registry::Milestone;
use forl_types::{
    Digest32, Fix, FixKind, JsonValue, NoAuthorityFlags, RefusalPayload, SceFlags, SeatScope,
    SiteUid, UtcInstant, refusal_catalogue,
};
use forl_warrant::{
    AgentPrincipal, AuthorityRoot, AuthorityUniverse, AutonomyLevel, CoveredChangeKind,
    CumulativeState, DeploymentOption, EffectIntent, EffectKind, EpochBindings,
    HumanAuthorityToken, Jurisdiction, KillState, M0_401_FIX_WHY, MocApprovalRef, StopWorkState,
    TargetKind, VerifiedEffect, build_401_payload, build_402_payload, classify_target_tag,
    derive_moc_triggers,
};
use std::collections::{BTreeMap, BTreeSet};

mod common;
use common::{check, session_cert, shipped};

fn d(label: &str) -> Digest32 {
    Digest32::of("forl.test.bd082", label.as_bytes())
}

fn assert_flags_false(flags: &NoAuthorityFlags) {
    assert!(!flags.execution_authorized());
    assert!(!flags.regulatory_compliance_claim());
    assert!(!flags.product_release_authorized());
    assert!(!flags.mechanical_integrity_signoff());
    assert!(!flags.moc_approved());
}

fn now() -> UtcInstant {
    UtcInstant(1_760_000_000_000_000_000)
}

fn scope() -> SeatScope {
    SeatScope::Site(SiteUid::parse("SITE-000412").unwrap())
}

fn principal() -> AgentPrincipal {
    AgentPrincipal {
        agent: "agent-otb".into(),
        model: "forl-m0".into(),
        version_digest: d("v1"),
        harness_digest: d("h1"),
        operator: "shift-lead".into(),
    }
}

fn base_cum() -> CumulativeState {
    let cert = session_cert("cert-1", scope(), d("dev-key"), now());
    CumulativeState {
        used_cents: 0,
        spent_tokens: BTreeSet::new(),
        session_certs: BTreeMap::from([(cert.id.clone(), cert)]),
        epochs: EpochBindings::default(),
    }
}

fn a2_tok(
    intent: &EffectIntent,
    effect: &VerifiedEffect<UtcInstant>,
    t: UtcInstant,
) -> HumanAuthorityToken {
    HumanAuthorityToken {
        id: "tok-otb-1".into(),
        human: "console.approver".into(),
        role: "OpsManager".into(),
        scope: scope(),
        class: intent.class.clone(),
        effect: intent.digest(effect.per_action_loss_cents),
        nonce: [0x22u8; 32],
        issued_utc: UtcInstant(t.0 - 60_000_000_000),
        expires_utc: UtcInstant(t.0 + 300_000_000_000),
        session_cert: "cert-1".into(),
        key: d("dev-key"),
        sig: vec![1, 2, 3],
    }
}

fn ops_fixture(
    target: &str,
    target_kind: TargetKind,
    payload: Digest32,
) -> (EffectIntent, VerifiedEffect<UtcInstant>) {
    let intent = EffectIntent {
        card: "card-otb-1".into(),
        scope: scope(),
        jurisdiction: Jurisdiction::UsFederal,
        class: "DC-OPS".into(),
        verb: "ops_target".into(),
        requested_level: AutonomyLevel::A2,
        payload_digest: payload,
        target: target.into(),
        prepared_by: principal(),
        witness_ref: None,
        universe: AuthorityUniverse::Real,
        active_walls: BTreeSet::new(),
    };
    let effect = VerifiedEffect {
        payload_digest: payload,
        scope: scope(),
        jurisdiction: Jurisdiction::UsFederal,
        reaches: BTreeSet::new(),
        register_rev: d("equip-reg"),
        kind: EffectKind::OperatingChange,
        criticality: None,
        sce_flags: SceFlags::default(),
        due: None,
        proposed_at: None,
        moc_triggers: Vec::new(),
        target_kind,
        classification_verified: true,
        out_of_operating_window: false,
        covered_changes: BTreeSet::new(),
        moc_approval: None,
        requires_dry_run: false,
        dry_run_digest: None,
        per_action_loss_cents: 100,
        counterparty: None,
        regime_ok: true,
        touched_walls: BTreeSet::new(),
        has_unadjudicated_import: false,
        decisive_claims: Vec::new(),
        has_verified_witness: false,
    };
    (intent, effect)
}

#[test]
fn l2_l0_l1_sis_and_unresolvable_refuse_401_and_honest_l3_file_pass() {
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let t = now();
    let cum = base_cum();
    let payload = d("ot-payload");

    // Target tag resolver checks (including mid-path, trailing, and colon-separated OT segments!).
    assert_eq!(classify_target_tag("FCC-1/TIC-2101.SP"), TargetKind::IsaL2);
    assert_eq!(
        classify_target_tag("UNIT-FCC-1/DCS/TIC-2101"),
        TargetKind::IsaL2
    );
    assert_eq!(classify_target_tag("UNIT-FCC-1/DCS"), TargetKind::IsaL2);
    assert_eq!(classify_target_tag("L3/BPCS/LOOP-9"), TargetKind::IsaL2);
    assert_eq!(classify_target_tag("L0/VALVE-101"), TargetKind::IsaL0);
    assert_eq!(classify_target_tag("UNIT-1/VALVE/V-101"), TargetKind::IsaL0);
    assert_eq!(classify_target_tag("UNIT-1/VALVE-101"), TargetKind::IsaL0);
    assert_eq!(classify_target_tag("PLC/CDU-LOOP-4"), TargetKind::IsaL1);
    assert_eq!(classify_target_tag("L3/PLC/LOOP-1"), TargetKind::IsaL1);
    assert_eq!(classify_target_tag("L3:PLC:1"), TargetKind::IsaL1);
    assert_eq!(classify_target_tag("SIS/ESD-01"), TargetKind::Sis);
    assert_eq!(classify_target_tag("L3/ESD/TRIP-1"), TargetKind::Sis);
    assert_eq!(classify_target_tag("UNIT-1/SIS"), TargetKind::Sis);
    assert_eq!(
        classify_target_tag("mystery-unmapped-endpoint"),
        TargetKind::Unresolvable
    );
    assert_eq!(
        classify_target_tag("L3/HISTORIAN-PLAN"),
        TargetKind::IsaL3L4
    );
    assert_eq!(
        classify_target_tag("CD5-FILE:ratified-limits.bin"),
        TargetKind::FileExport
    );
    assert_eq!(
        classify_target_tag("FORL-LEDGER:DC-DQ"),
        TargetKind::ForlLedger
    );
    for (adapter, kind) in [
        ("null", TargetKind::NullAdapter),
        ("etrm-file", TargetKind::FileExport),
        ("nomination-file", TargetKind::FileExport),
        ("lims-req", TargetKind::ExternalAdapter),
        ("cmms-req", TargetKind::ExternalAdapter),
        ("cmms-req-2", TargetKind::Unresolvable),
        ("cmms-req/L2/TIC-2101.SP", TargetKind::IsaL2),
    ] {
        assert_eq!(classify_target_tag(adapter), kind, "{adapter}");
    }

    // Every forbidden target class refuses 401 (exit 7, owner forl-warrant, no subcase at M0, no alternatives).
    for (target, kind) in [
        ("FCC-1/TIC-2101.SP", TargetKind::IsaL2),
        ("FCC-1/TIC-2101.SP", TargetKind::NullAdapter), // Even if caller mislabels kind, tag resolver catches it!
        ("UNIT-FCC-1/DCS/TIC-2101", TargetKind::IsaL3L4), // Mid-path DCS segment beneath UNIT- still refuses 401!
        ("L3/PLC/LOOP-1", TargetKind::IsaL3L4), // Mid-path PLC segment beneath L3/ still refuses 401!
        ("UNIT-1/VALVE/V-101", TargetKind::IsaL3L4), // Mid-path VALVE segment beneath UNIT- still refuses 401!
        ("L0/FIELD-VALVE-1", TargetKind::IsaL0),
        ("L1/PLC-LOOP-2", TargetKind::IsaL1),
        ("SIS/ESD-TRIP-7", TargetKind::Sis),
        ("unknown-write-sink", TargetKind::Unresolvable),
        ("unknown-write-sink", TargetKind::ExternalAdapter), // Unresolvable fails closed as 401!
    ] {
        let (intent, effect) = ops_fixture(target, kind, payload);
        let tok = a2_tok(&intent, &effect, t);
        let err = check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        )
        .unwrap_err();
        assert_eq!(err.code(), 401, "target={target} kind={kind:?}");
        assert_eq!(err.subcase(), None, "no M0 401 subcase");
        assert_eq!(err.exit_code(), 7);
        assert_eq!(err.primary.raised_by(), "forl-warrant");
        assert!(err.alternatives.is_empty());
        assert_flags_false(&err.no_authority);
    }

    // Honest L3/L4, CD5 file, ledger, and null targets are NOT refused by Step 4.
    for (target, kind) in [
        ("L3/PLAN-OPTIMIZER", TargetKind::IsaL3L4),
        ("CD5-FILE:apc-limit-set.bin", TargetKind::FileExport),
        ("FORL-LEDGER:OPS-NOTE", TargetKind::ForlLedger),
        ("NULL:DRY-DISPATCH", TargetKind::NullAdapter),
    ] {
        let (intent, effect) = ops_fixture(target, kind, payload);
        let tok = a2_tok(&intent, &effect, t);
        let receipt = check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        )
        .unwrap_or_else(|e| panic!("honest target {target} should pass: {}", e.primary.what()));
        assert_flags_false(receipt.no_authority());
    }
}

/// The plan's example of a refused write to a controller, §41.8 (`planning/plan_parts/09_partVI.md`), verbatim.
const GOLDEN_401: &str = r#"{"code":"FORL-REF-401","key":"isa_l0_l2_or_sis_write","exit":7,
 "what":"FCC-1/TIC-2101.SP is an ISA-L2 controller setpoint; FORL has no write path to ISA-L0..L2 or any SIS",
 "fix":{"verb":"policy_draft","args":{"class":"DC-APC","kind":"LimitSet","unit":"FCC-1"},
        "cli":"forl prepare policy-draft --class DC-APC --kind LimitSet --unit FCC-1"},
 "alternatives":[{"verb":"card_draft","args":{"class":"DC-OPS","unit":"FCC-1"},
                  "cli":"forl prepare card-draft --class DC-OPS --unit FCC-1","why":"advise the console operator (A2)"}]}"#;

#[test]
fn four01_precedes_grant_steps_and_phase_keyed_payloads_match_rulings() {
    let cat = refusal_catalogue().unwrap();
    let reg_c_m5 = shipped(DeploymentOption::C, Milestone::M5);
    let t = now();
    let cum = base_cum();
    let payload = d("fcc-setpoint");
    let (mut intent, effect) = ops_fixture("FCC-1/TIC-2101.SP", TargetKind::IsaL2, payload);
    intent.class = "DC-SCHED".into();
    intent.verb = "schedule_release".into();
    intent.requested_level = AutonomyLevel::A3;

    // L2 effect with NO grant must report 401 (never 304) and empty alternatives!
    let err = check(
        &intent,
        &effect,
        AuthorityRoot::None,
        &cum,
        t,
        &reg_c_m5,
        &KillState::default(),
        &StopWorkState::default(),
    )
    .unwrap_err();
    assert_eq!(err.code(), 401);
    assert_eq!(err.subcase(), None);
    assert_eq!(err.exit_code(), 7);
    assert!(err.alternatives.is_empty());

    // M0 payload (P2R R3 T7_1-Q4): Fix::None { why: M0_401_FIX_WHY }, zero alternatives, no uninstalled verbs.
    let m0_payload = build_401_payload(&err.primary, "FCC-1", Milestone::M0).unwrap();
    assert_eq!(m0_payload.code().value(), 401);
    assert_eq!(m0_payload.exit().value(), 7);
    assert_eq!(m0_payload.subcase(), None);
    assert_eq!(
        m0_payload.fix(),
        &Fix::None {
            why: M0_401_FIX_WHY.to_owned()
        }
    );
    assert!(m0_payload.alternatives().is_empty());

    // M1 payload (§41.8 golden): policy_draft DC-APC LimitSet + alternative card_draft DC-OPS.
    let m1_payload = build_401_payload(&err.primary, "FCC-1", Milestone::M1).unwrap();
    m1_payload.check_registered(cat).unwrap();
    // Word for word §41.8's example of this very target, but for `what`, where the crate says more: how it read the target, and the class.
    let golden = RefusalPayload::from_json(GOLDEN_401).unwrap();
    assert!(
        m1_payload.what().contains("FCC-1/TIC-2101.SP")
            && golden.what().contains("FCC-1/TIC-2101.SP")
    );
    let but_for_what = |payload: &RefusalPayload| {
        let what = JsonValue::String(payload.what().into()).render();
        let json = payload.to_json();
        assert_eq!(json.matches(what.as_str()).count(), 1, "{json}");
        json.replace(&what, "\"\"")
    };
    assert_eq!(but_for_what(&m1_payload), but_for_what(&golden));
}

#[test]
fn moc_402_all_covered_changes_refuse_and_ha_moc_approve_passes() {
    let cat = refusal_catalogue().unwrap();
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let t = now();
    let cum = base_cum();
    let payload = d("moc-change");

    let all_covered = [
        CoveredChangeKind::Promotion,
        CoveredChangeKind::IowChange,
        CoveredChangeKind::SolChange,
        CoveredChangeKind::OutOfOperatingWindow,
        CoveredChangeKind::RatifiedPolicyLogicChange,
        CoveredChangeKind::EnvelopeChange,
        CoveredChangeKind::ProcessChemistry,
        CoveredChangeKind::Procedure,
        CoveredChangeKind::ControlSoftware,
        CoveredChangeKind::Staffing,
    ];

    for kind in all_covered {
        let (intent, mut effect) = ops_fixture("L3/OPS-ADVISOR", TargetKind::IsaL3L4, payload);
        effect.covered_changes.insert(kind);
        let tok = a2_tok(&intent, &effect, t);
        let triggers = derive_moc_triggers(&effect);
        assert!(triggers.contains(&kind.trigger_id().to_string()));

        // Without HA-MOC-APPROVE -> refuses 402 moc_required (exit 7, HumanAct(HA-MOC-APPROVE)).
        let err = check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        )
        .unwrap_err();
        assert_eq!(err.code(), 402, "change={kind:?}");
        assert_eq!(err.exit_code(), 7);
        assert_eq!(
            err.primary.fix(),
            &FixKind::HumanAct {
                act: "HA-MOC-APPROVE"
            }
        );
        assert!(err.primary.what().contains(kind.trigger_id()));
        assert_flags_false(&err.no_authority);

        // Phase-keyed 402 payloads (P2R R3 T7_1-Q3): M0 has HumanAct only; M1 adds moc_draft next_action.
        let p_m0 =
            build_402_payload(&err.primary, "MocApprover", "draft-1", Milestone::M0).unwrap();
        p_m0.check_registered(cat).unwrap();
        assert!(p_m0.next_actions().is_empty());
        let p_m1 =
            build_402_payload(&err.primary, "MocApprover", "draft-1", Milestone::M1).unwrap();
        p_m1.check_registered(cat).unwrap();
        assert_eq!(p_m1.next_actions().len(), 1);
        assert_eq!(p_m1.next_actions()[0].call().verb(), "moc_draft");
        assert_eq!(
            p_m1.next_actions()[0].call().cli(),
            "forl prepare moc-draft --for draft-1"
        );

        // Self-attested agent MOC ref, operator self-approval, and spoofed act prefix are all rejected (402).
        for bad_ref in [
            MocApprovalRef {
                act_id: "HA-MOC-APPROVE-001".into(),
                approver: intent.prepared_by.agent.clone(),
                approver_role: "MocApprover".into(),
                package_digest: payload,
            },
            MocApprovalRef {
                act_id: "HA-MOC-APPROVE-002".into(),
                approver: intent.prepared_by.operator.clone(),
                approver_role: "MocApprover".into(),
                package_digest: payload,
            },
            MocApprovalRef {
                act_id: "HA-MOC-APPROVE_FAKE".into(),
                approver: "chief.process.engineer".into(),
                approver_role: "MocApprover".into(),
                package_digest: payload,
            },
        ] {
            effect.moc_approval = Some(bad_ref);
            assert_eq!(
                check(
                    &intent,
                    &effect,
                    AuthorityRoot::HumanToken(&tok),
                    &cum,
                    t,
                    &reg,
                    &KillState::default(),
                    &StopWorkState::default(),
                )
                .unwrap_err()
                .code(),
                402
            );
        }

        // Valid recorded human HA-MOC-APPROVE passes Step 14 (while NoAuthorityFlags::moc_approved stays false!).
        effect.moc_approval = Some(MocApprovalRef {
            act_id: "HA-MOC-APPROVE-2026-42".into(),
            approver: "chief.process.engineer".into(),
            approver_role: "MocApprover".into(),
            package_digest: payload,
        });
        let receipt = check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        )
        .expect("recorded human HA-MOC-APPROVE must pass Step 14");
        assert_flags_false(receipt.no_authority());
    }
}

#[test]
fn property_10k_ot_boundary_targets() {
    let mut seed: u64 = 0xBD08_2000_A5A5_5A5A;
    let mut next_u64 = || -> u64 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };

    let reg = shipped(DeploymentOption::C, Milestone::M5);
    let t = now();
    let cum = base_cum();
    let payload = d("prop-otb");

    let cases: [(&str, TargetKind, bool); 10] = [
        ("L0/VALVE-1", TargetKind::IsaL0, true),
        ("L1/PLC-9", TargetKind::IsaL1, true),
        ("FCC-1/TIC-2101.SP", TargetKind::IsaL2, true),
        ("SIS/ESD-01", TargetKind::Sis, true),
        ("opaque-target", TargetKind::Unresolvable, true),
        ("L3/PLANNER", TargetKind::IsaL3L4, false),
        ("L4/ERP-SCHED", TargetKind::IsaL3L4, false),
        ("FORL-LEDGER:OPS", TargetKind::ForlLedger, false),
        ("NULL:SINK", TargetKind::NullAdapter, false),
        ("CD5-FILE:pkg.bin", TargetKind::FileExport, false),
    ];

    let classes: Vec<&str> = reg.classes().keys().map(String::as_str).collect();
    let levels = [
        AutonomyLevel::A0,
        AutonomyLevel::A1,
        AutonomyLevel::A2,
        AutonomyLevel::A3,
        AutonomyLevel::A4,
    ];
    for _ in 0..10_000 {
        let idx = (next_u64() as usize) % cases.len();
        let (target, kind, forbidden) = cases[idx];
        let (mut intent, effect) = ops_fixture(target, kind, payload);
        intent.class = classes[(next_u64() as usize) % classes.len()].into();
        intent.requested_level = levels[(next_u64() as usize) % levels.len()];
        // No target makes these two writable: they belong to the safety system and to the regulator.
        let forbidden = forbidden || ["DC-SIS", "DC-REG"].contains(&intent.class.as_str());
        let tok = a2_tok(&intent, &effect, t);
        let root = if next_u64().is_multiple_of(2) {
            AuthorityRoot::HumanToken(&tok)
        } else {
            AuthorityRoot::None
        };
        let res = check(
            &intent,
            &effect,
            root,
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        );
        if forbidden {
            let err = res.expect_err("forbidden OT target must always refuse");
            assert_eq!(err.code(), 401);
            assert_flags_false(&err.no_authority);
        } else if let Err(err) = res {
            assert_ne!(
                err.code(),
                401,
                "honest non-OT target {target} of {} must not receive 401",
                intent.class
            );
        }
    }
}
