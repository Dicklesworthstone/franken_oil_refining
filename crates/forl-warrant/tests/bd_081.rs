//! BD-081 acceptance suite (`forl-warrant`, K1 pure, zero `std::fs`):
//! Single-use A2 human tokens bound atomically to one frozen effect digest, public-key-only
//! `root -> ApproverSessionCert -> HumanAuthorityToken` chain checks, revoked-device `307`,
//! `GymApproval` real-dispatcher `309` (INC0), K-side `AuthorizeAndReserve` (`§44.11`, `FE-39`,
//! `P2R R3 T7_2-PE1`, `FX-EDR-08`), §60.9 subcase golden payloads, and 10,000-trial property check.

use forl_registry::Milestone;
use forl_types::{
    Digest32, FixKind, NoAuthorityFlags, PayloadParts, RefusalPayload, SceFlags, SeatId, SeatScope,
    SiteUid, SubcaseKey, UtcInstant, refusal_catalogue,
};
use forl_warrant::{
    AgentPrincipal, ApproverSessionCert, AuthorityProof, AuthorityRoot, AuthorityUniverse,
    AutonomyLevel, CumulativeState, DeploymentOption, EffectIntent, EffectKind, EpochSet,
    GymApproval, HumanAuthorityToken, Jurisdiction, KillState, LimitId, LimitQuota,
    MAX_SESSION_CERT_TTL_NS, PublicKeyVerifier, ReleaseBasis, ReservationLedger, ReservationState,
    ReserveRequest, StopWorkState, TargetKind, VerifiedEffect, WarrantCheckReceipt,
    build_303_payload, build_epoch_stale_payload, build_reservation_conflict_payload, check,
    check_with_verifier, reject_gym_approval_on_real_dispatcher,
};
use std::collections::{BTreeMap, BTreeSet};

mod common;
use common::shipped;

fn d(label: &str) -> Digest32 {
    Digest32::of("forl.test.bd081", label.as_bytes())
}

fn assert_flags_false(flags: &NoAuthorityFlags) {
    assert!(!flags.execution_authorized());
    assert!(!flags.regulatory_compliance_claim());
    assert!(!flags.product_release_authorized());
    assert!(!flags.mechanical_integrity_signoff());
    assert!(!flags.moc_approved());
}

fn now() -> UtcInstant {
    UtcInstant(1_750_000_000_000_000_000)
}

fn scope() -> SeatScope {
    SeatScope::Site(SiteUid::parse("SITE-000412").unwrap())
}

fn principal() -> AgentPrincipal {
    AgentPrincipal {
        agent: "agent-a2".into(),
        model: "forl-m0".into(),
        version_digest: d("v1"),
        harness_digest: d("h1"),
        operator: "shift-op".into(),
    }
}

fn base_epochs() -> EpochSet {
    EpochSet {
        grant_epoch: 1,
        policy_epoch: 2,
        deployment_epoch: 3,
        registry_epoch: 4,
        kill_epoch: 5,
        stop_work_epoch: 6,
        moc_epoch: 7,
        cumulative_rev: 10,
    }
}

/// Pure public-key-only dev verifier (non-durable dev vector check, zero minting API in crate).
struct DevMacVerifier {
    root_pub: Digest32,
}

impl DevMacVerifier {
    fn expected_cert_sig(&self, cert: &ApproverSessionCert) -> Vec<u8> {
        let mut msg = Vec::new();
        msg.extend_from_slice(self.root_pub.as_bytes());
        msg.extend_from_slice(cert.id.as_bytes());
        msg.extend_from_slice(cert.device_key.as_bytes());
        Digest32::of("forl.dev.cert_sig", &msg).as_bytes().to_vec()
    }

    fn expected_tok_sig(&self, cert: &ApproverSessionCert, tok: &HumanAuthorityToken) -> Vec<u8> {
        let mut msg = Vec::new();
        msg.extend_from_slice(cert.device_key.as_bytes());
        msg.extend_from_slice(tok.id.as_bytes());
        msg.extend_from_slice(tok.effect.as_bytes());
        msg.extend_from_slice(&tok.nonce);
        Digest32::of("forl.dev.tok_sig", &msg).as_bytes().to_vec()
    }
}

impl PublicKeyVerifier for DevMacVerifier {
    fn verify_session_cert(&self, cert: &ApproverSessionCert) -> bool {
        cert.root_sig == self.expected_cert_sig(cert)
    }

    fn verify_token(&self, cert: &ApproverSessionCert, token: &HumanAuthorityToken) -> bool {
        token.sig == self.expected_tok_sig(cert, token)
    }
}

fn fixture_chain(
    verifier: &DevMacVerifier,
    token_id: &str,
    payload: Digest32,
    t: UtcInstant,
) -> (ApproverSessionCert, HumanAuthorityToken, CumulativeState) {
    let device_key = d("dev-key-ops-1");
    let mut cert = ApproverSessionCert {
        id: "cert-shift-1".into(),
        role: "OpsManager".into(),
        scope: scope(),
        device_key,
        issued_utc: UtcInstant(t.0 - 3_600_000_000_000),
        expires_utc: UtcInstant(t.0 + 7 * 3_600_000_000_000),
        root_sig: Vec::new(),
    };
    cert.root_sig = verifier.expected_cert_sig(&cert);

    let mut tok = HumanAuthorityToken {
        id: token_id.into(),
        human: "jane.approver".into(),
        role: "OpsManager".into(),
        scope: scope(),
        class: "DC-OPS".into(),
        effect: payload,
        nonce: [0x5Au8; 32],
        issued_utc: UtcInstant(t.0 - 30_000_000_000),
        expires_utc: UtcInstant(t.0 + 300_000_000_000),
        session_cert: cert.id.clone(),
        key: device_key,
        sig: Vec::new(),
    };
    tok.sig = verifier.expected_tok_sig(&cert, &tok);

    let mut session_certs = BTreeMap::new();
    session_certs.insert(cert.id.clone(), cert.clone());
    let cum = CumulativeState {
        used_cents: 0,
        spent_tokens: BTreeSet::new(),
        valid_session_certs: BTreeSet::new(),
        session_certs,
        epochs: base_epochs(),
    };
    (cert, tok, cum)
}

fn ops_intent_effect(payload: Digest32) -> (EffectIntent, VerifiedEffect<UtcInstant>) {
    let intent = EffectIntent {
        card: "card-a2-1".into(),
        scope: scope(),
        jurisdiction: Jurisdiction::UsFederal,
        class: "DC-OPS".into(),
        verb: "ops_target".into(),
        requested_level: AutonomyLevel::A2,
        payload_digest: payload,
        target: "UNIT-FCC-1/OPTIMIZER".into(),
        prepared_by: principal(),
        witness_ref: None,
        universe: AuthorityUniverse::Real,
        active_walls: BTreeSet::new(),
    };
    let effect = VerifiedEffect {
        payload_digest: payload,
        register_rev: d("reg-1"),
        kind: EffectKind::OperatingChange,
        criticality: None,
        sce_flags: SceFlags::default(),
        due: None,
        proposed_at: None,
        moc_triggers: Vec::new(),
        target_kind: TargetKind::NullAdapter,
        classification_verified: true,
        out_of_operating_window: false,
        covered_changes: BTreeSet::new(),
        moc_approval: None,
        requires_dry_run: false,
        dry_run_digest: None,
        per_action_loss_cents: 60,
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
fn double_spend_and_digest_swap_refuse_303() {
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let v = DevMacVerifier {
        root_pub: d("z-signer-dev-root"),
    };
    let t = now();
    let d1 = d("effect-digest-A");
    let d2 = d("effect-digest-B");
    let (_cert, tok, mut cum) = fixture_chain(&v, "tok-single-1", d1, t);
    let (intent_a, effect_a) = ops_intent_effect(d1);

    // Honest control: valid token for its own digest passes check() and converts into AuthorityProof.
    let receipt = check_with_verifier(
        &intent_a,
        &effect_a,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        t,
        &reg,
        &KillState::default(),
        &StopWorkState::default(),
        Some(&v),
    )
    .expect("honest A2 token must pass");
    assert_flags_false(&receipt.no_authority);
    let _proof: AuthorityProof = tok.clone().into();

    // Double spend: once spent in ledger/view, second presentation refuses FORL-REF-303 (exit 7).
    cum.spent_tokens.insert(tok.id.clone());
    let err = check_with_verifier(
        &intent_a,
        &effect_a,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        t,
        &reg,
        &KillState::default(),
        &StopWorkState::default(),
        Some(&v),
    )
    .unwrap_err();
    assert_eq!(err.code(), 303);
    assert_eq!(err.exit_code(), 7);
    assert_flags_false(&err.no_authority);

    // Digest swap: token bound to digest A presented for digest B refuses FORL-REF-303 naming BOTH digests.
    cum.spent_tokens.clear();
    let (intent_b, effect_b) = ops_intent_effect(d2);
    let swap_err = check_with_verifier(
        &intent_b,
        &effect_b,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        t,
        &reg,
        &KillState::default(),
        &StopWorkState::default(),
        Some(&v),
    )
    .unwrap_err();
    assert_eq!(swap_err.code(), 303);
    assert_eq!(swap_err.exit_code(), 7);
    assert!(swap_err.primary.what().contains(&d1.to_string()));
    assert!(swap_err.primary.what().contains(&d2.to_string()));
    assert_flags_false(&swap_err.no_authority);
}

#[test]
fn chain_breaks_303_revoked_device_307_and_gym_to_real_309() {
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let v = DevMacVerifier {
        root_pub: d("z-signer-dev-root"),
    };
    let t = now();
    let payload = d("effect-chain");
    let (intent, effect) = ops_intent_effect(payload);
    let (cert, tok, cum) = fixture_chain(&v, "tok-chain-1", payload, t);

    // 1. Wrong device key -> 303.
    let mut tok_wrong_key = tok.clone();
    tok_wrong_key.key = d("rogue-device-key");
    let err = check_with_verifier(
        &intent,
        &effect,
        AuthorityRoot::HumanToken(&tok_wrong_key),
        &cum,
        t,
        &reg,
        &KillState::default(),
        &StopWorkState::default(),
        Some(&v),
    )
    .unwrap_err();
    assert_eq!(err.code(), 303);
    assert_eq!(err.exit_code(), 7);

    // 2. Expired session cert -> 303; >12h session cert -> 303.
    let mut cum_exp_cert = cum.clone();
    let mut bad_cert = cert.clone();
    bad_cert.expires_utc = UtcInstant(t.0 - 1);
    bad_cert.root_sig = v.expected_cert_sig(&bad_cert);
    cum_exp_cert
        .session_certs
        .insert(bad_cert.id.clone(), bad_cert);
    assert_eq!(
        check_with_verifier(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum_exp_cert,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            Some(&v),
        )
        .unwrap_err()
        .code(),
        303
    );

    let mut cum_long_cert = cum.clone();
    let mut long_cert = cert.clone();
    long_cert.expires_utc = UtcInstant(long_cert.issued_utc.0 + MAX_SESSION_CERT_TTL_NS + 1);
    long_cert.root_sig = v.expected_cert_sig(&long_cert);
    cum_long_cert
        .session_certs
        .insert(long_cert.id.clone(), long_cert);
    assert_eq!(
        check_with_verifier(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum_long_cert,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            Some(&v),
        )
        .unwrap_err()
        .code(),
        303
    );

    // 3. Expired token -> 303; missing/zero nonce -> 303; forged signature -> 303.
    let mut tok_exp = tok.clone();
    tok_exp.expires_utc = UtcInstant(t.0 - 1);
    tok_exp.sig = v.expected_tok_sig(&cert, &tok_exp);
    assert_eq!(
        check_with_verifier(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok_exp),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            Some(&v),
        )
        .unwrap_err()
        .code(),
        303
    );

    let mut tok_zero_nonce = tok.clone();
    tok_zero_nonce.nonce = [0u8; 32];
    tok_zero_nonce.sig = v.expected_tok_sig(&cert, &tok_zero_nonce);
    assert_eq!(
        check_with_verifier(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok_zero_nonce),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            Some(&v),
        )
        .unwrap_err()
        .code(),
        303
    );

    let mut tok_bad_sig = tok.clone();
    tok_bad_sig.sig[0] ^= 0xFF;
    assert_eq!(
        check_with_verifier(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok_bad_sig),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            Some(&v),
        )
        .unwrap_err()
        .code(),
        303
    );

    // Whitespace-padded token id must fail 303 so spent_tokens cannot be evaded.
    let mut tok_padded = tok.clone();
    tok_padded.id = format!("{} ", tok.id);
    tok_padded.sig = v.expected_tok_sig(&cert, &tok_padded);
    assert_eq!(
        check_with_verifier(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok_padded),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            Some(&v),
        )
        .unwrap_err()
        .code(),
        303
    );

    // 4. Revoked device key -> 307 grant_suspended (kill precedes root step, even with valid sig!).
    let mut kill = KillState::default();
    kill.revoked_devices.insert(cert.device_key);
    kill.reason = Some("lost hardware token".into());
    let err_307 = check_with_verifier(
        &intent,
        &effect,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        t,
        &reg,
        &kill,
        &StopWorkState::default(),
        Some(&v),
    )
    .unwrap_err();
    assert_eq!(err_307.code(), 307);
    assert_eq!(err_307.exit_code(), 7);
    assert_flags_false(&err_307.no_authority);

    // 5. GymApproval routed to real dispatcher -> 309 (INC0 marker in payload, flags false).
    let gym = GymApproval {
        season: "S2026".into(),
        seat: SeatId::parse("seat-ops-1").unwrap(),
        principal: "sim-manager".into(),
        card: "card-sim-9".into(),
        act: "HA-MOC-APPROVE".into(),
    };
    let err_309 = reject_gym_approval_on_real_dispatcher(&gym, base_epochs());
    assert_eq!(err_309.code(), 309);
    assert_eq!(err_309.exit_code(), 7);
    assert!(err_309.primary.what().contains("INC0"));
    assert_flags_false(&err_309.no_authority);
}

fn make_receipt(card: &str, epochs: EpochSet) -> WarrantCheckReceipt {
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let v = DevMacVerifier {
        root_pub: d("z-signer-dev-root"),
    };
    let t = now();
    let payload = d(card);
    let (_cert, tok, mut cum) = fixture_chain(&v, &format!("tok-{card}"), payload, t);
    cum.epochs = epochs;
    let (mut intent, effect) = ops_intent_effect(payload);
    intent.card = card.into();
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
    .unwrap()
}

#[test]
fn fx_edr_08_known_answer_epochs_and_planted_check_then_commit() {
    let epochs = base_epochs();
    let limit = LimitId("LIM-OPS-1H".into());
    let mut ledger = ReservationLedger::new(epochs);
    ledger.insert_quota(LimitQuota::new("LIM-OPS-1H", 100));

    let t1 = now();
    let t2 = UtcInstant(t1.0 + 1_000_000);
    let t3 = UtcInstant(t1.0 + 2_000_000);

    // Both R1 and R2 read cumulative_rev r = 10 against quota 100.
    let r1 = ReserveRequest {
        request_id: "R1".into(),
        receipt: make_receipt("card-R1", epochs),
        token_id: Some("tok-card-R1".into()),
        limit_id: limit.clone(),
        requested_cents: 60,
        now: t1,
    };
    let r2 = ReserveRequest {
        request_id: "R2".into(),
        receipt: make_receipt("card-R2", epochs),
        token_id: Some("tok-card-R2".into()),
        limit_id: limit.clone(),
        requested_cents: 60,
        now: t2,
    };

    // Planted check-then-commit anti-pattern: reading stale ledger snapshot outside CAS reserves BOTH (120 > 100)!
    let stale_snapshot = ledger.clone();
    let planted_r1 = stale_snapshot.decide_reservation(&r1).unwrap();
    let planted_r2 = stale_snapshot.decide_reservation(&r2).unwrap();
    assert_eq!(
        planted_r1.reservation.amount_cents + planted_r2.reservation.amount_cents,
        120,
        "planted check-then-commit overspends 120 > 100"
    );

    // Honest atomic AuthorizeAndReserve: R1 commits, advancing cumulative_rev to 11.
    let p1 = ledger
        .authorize_and_reserve(&r1)
        .expect("R1=60 must commit");
    assert_eq!(p1.next_cumulative_rev, 11);
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 60);
    assert_flags_false(&p1.no_authority);

    // R2's CAS sees cumulative_rev moved (10 -> 11): re-evaluates (60 + 60 = 120 > 100), refuses
    // 306 reservation_conflict (exit 6, FixKind::ReplanAfter), NEVER epoch_stale!
    let err_r2 = ledger.authorize_and_reserve(&r2).unwrap_err();
    assert_eq!(err_r2.code(), 306);
    assert_eq!(err_r2.subcase(), Some("reservation_conflict"));
    assert_eq!(err_r2.exit_code(), 6);
    assert_eq!(err_r2.primary.fix(), &FixKind::ReplanAfter);
    assert!(err_r2.primary.what().contains("R1"));
    assert!(
        !ledger.spent_tokens.contains("tok-card-R2"),
        "loser token must NOT be spent"
    );
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 60);

    // Cumulative rev moved (10 -> 11) with request that FITS (30 + 60 = 90 <= 100): commits cleanly, NEVER epoch_stale!
    let r_small = ReserveRequest {
        request_id: "R-FIT".into(),
        receipt: make_receipt("card-R-FIT", epochs),
        token_id: Some("tok-card-R-FIT".into()),
        limit_id: limit.clone(),
        requested_cents: 30,
        now: t2,
    };
    ledger
        .authorize_and_reserve(&r_small)
        .expect("cumulative_rev bump under limit must commit, never epoch_stale");
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 90);
    ledger
        .release_reservation("R-FIT", ReleaseBasis::CancelledBeforeSend)
        .unwrap();
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 60);

    // Indeterminate reservation stays HELD and refuses non-human release!
    assert!(ledger.mark_indeterminate("R1"));
    assert!(
        ledger
            .release_reservation("R1", ReleaseBasis::DefinitiveNack)
            .is_err(),
        "Indeterminate must stay held until HumanReconciliation"
    );
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 60);
    ledger
        .release_reservation(
            "R1",
            ReleaseBasis::HumanReconciliation {
                actor: "ops.director".into(),
            },
        )
        .unwrap();
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 0);

    // Now re-reserve R1b=60, definitively NACK it, and verify R3=60 reserves (FX-EDR-08 liveness).
    let r1b = ReserveRequest {
        request_id: "R1b".into(),
        receipt: make_receipt("card-R1b", ledger.epochs),
        token_id: Some("tok-card-R1b".into()),
        limit_id: limit.clone(),
        requested_cents: 60,
        now: t2,
    };
    ledger.authorize_and_reserve(&r1b).unwrap();
    ledger
        .release_reservation("R1b", ReleaseBasis::DefinitiveNack)
        .unwrap();
    assert_eq!(
        ledger.reservations.get("R1b").unwrap().state,
        ReservationState::Released(ReleaseBasis::DefinitiveNack)
    );

    let r3 = ReserveRequest {
        request_id: "R3".into(),
        receipt: make_receipt("card-R3", ledger.epochs),
        token_id: Some("tok-card-R3".into()),
        limit_id: limit.clone(),
        requested_cents: 60,
        now: t3,
    };
    ledger
        .authorize_and_reserve(&r3)
        .expect("R3=60 must reserve after definitive NACK of R1b");
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 60);

    // Double spend of already-spent token in AuthorizeAndReserve refuses 303 without mutating quota.
    let r_dup_tok = ReserveRequest {
        request_id: "R-DUP-TOK".into(),
        receipt: make_receipt("card-R-DUP", ledger.epochs),
        token_id: Some("tok-card-R3".into()),
        limit_id: limit.clone(),
        requested_cents: 10,
        now: t3,
    };
    let err_dup = ledger.authorize_and_reserve(&r_dup_tok).unwrap_err();
    assert_eq!(err_dup.code(), 303);
    assert_eq!(err_dup.exit_code(), 7);
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 60);

    // Whitespace-padded token_id or request_id cannot evade single-use or duplicate checks.
    let r_pad_tok = ReserveRequest {
        request_id: "R-PAD-TOK".into(),
        receipt: make_receipt("card-R-PAD-TOK", ledger.epochs),
        token_id: Some("tok-card-R3 ".into()),
        limit_id: limit.clone(),
        requested_cents: 10,
        now: t3,
    };
    assert_eq!(
        ledger.authorize_and_reserve(&r_pad_tok).unwrap_err().code(),
        303
    );
    let r_pad_id = ReserveRequest {
        request_id: " R3 ".into(),
        receipt: make_receipt("card-R-PAD-ID", ledger.epochs),
        token_id: Some("tok-fresh-pad".into()),
        limit_id: limit.clone(),
        requested_cents: 10,
        now: t3,
    };
    assert_eq!(
        ledger.authorize_and_reserve(&r_pad_id).unwrap_err().code(),
        306
    );

    // Per-limit last_winner isolation: a commit on LIM-B must never be blamed for contention on LIM-A.
    let limit_b = LimitId("LIM-OTHER-1H".into());
    ledger.insert_quota(LimitQuota::new("LIM-OTHER-1H", 500));
    let epochs_before_b = ledger.epochs;
    let r_other = ReserveRequest {
        request_id: "WIN-OTHER-B".into(),
        receipt: make_receipt("card-other-b", epochs_before_b),
        token_id: Some("tok-other-b".into()),
        limit_id: limit_b,
        requested_cents: 50,
        now: t3,
    };
    ledger.authorize_and_reserve(&r_other).unwrap();
    let r_over_a = ReserveRequest {
        request_id: "LOSE-ON-A".into(),
        receipt: make_receipt("card-lose-a", epochs_before_b),
        token_id: Some("tok-lose-a".into()),
        limit_id: limit.clone(),
        requested_cents: 50,
        now: t3,
    };
    let conflict_a = ledger.authorize_and_reserve(&r_over_a).unwrap_err();
    assert_eq!(conflict_a.code(), 306);
    assert_eq!(conflict_a.subcase(), Some("reservation_conflict"));
    assert!(
        conflict_a.primary.what().contains("R3"),
        "LIM-A conflict must name LIM-A's winner R3, got: {}",
        conflict_a.primary.what()
    );
    assert!(
        !conflict_a.primary.what().contains("WIN-OTHER-B"),
        "LIM-A conflict must NOT blame unrelated LIM-B winner"
    );

    // Overflow guard: held + requested overflowing i128::MAX refuses 306 even if limit_cents == i128::MAX.
    let limit_ovf = LimitId("LIM-OVF".into());
    let mut ovf_q = LimitQuota::new("LIM-OVF", i128::MAX);
    ovf_q.held_cents = i128::MAX;
    ledger.insert_quota(ovf_q);
    let r_ovf = ReserveRequest {
        request_id: "R-OVF".into(),
        receipt: make_receipt("card-ovf", ledger.epochs),
        token_id: None,
        limit_id: limit_ovf,
        requested_cents: 1,
        now: t3,
    };
    assert_eq!(
        ledger.decide_reservation(&r_ovf).unwrap_err().code(),
        306,
        "i128::MAX overflow must refuse 306, never saturate"
    );

    // Every one of the seven bound epochs moving refuses 304 epoch_stale (exit 7, FixKind::Reanchor).
    let receipt_fresh = make_receipt("card-epoch", ledger.epochs);
    type EpochMutator = (&'static str, fn(&mut EpochSet));
    let epoch_mutators: [EpochMutator; 7] = [
        ("grant_epoch", |e| e.grant_epoch += 1),
        ("policy_epoch", |e| e.policy_epoch += 1),
        ("deployment_epoch", |e| e.deployment_epoch += 1),
        ("registry_epoch", |e| e.registry_epoch += 1),
        ("kill_epoch", |e| e.kill_epoch += 1),
        ("stop_work_epoch", |e| e.stop_work_epoch += 1),
        ("moc_epoch", |e| e.moc_epoch += 1),
    ];
    for (name, mutate) in epoch_mutators {
        let mut stale_ledger = ledger.clone();
        mutate(&mut stale_ledger.epochs);
        let req = ReserveRequest {
            request_id: format!("req-{name}"),
            receipt: receipt_fresh.clone(),
            token_id: None,
            limit_id: limit.clone(),
            requested_cents: 10,
            now: t3,
        };
        let err = stale_ledger.decide_reservation(&req).unwrap_err();
        assert_eq!(err.code(), 304, "{name}");
        assert_eq!(err.subcase(), Some("epoch_stale"), "{name}");
        assert_eq!(err.exit_code(), 7, "{name}");
        assert_eq!(err.primary.fix(), &FixKind::Reanchor, "{name}");
        assert!(err.primary.what().contains(name));
    }
}

#[test]
fn subcase_payload_goldens_validate_against_catalogue_with_exact_exit_6() {
    let cat = refusal_catalogue().unwrap();
    let epochs = base_epochs();
    let limit = LimitId("LIM-1".into());
    let mut ledger = ReservationLedger::new(epochs);
    ledger.insert_quota(LimitQuota::new("LIM-1", 100));
    let t = now();

    // 1. 306 reservation_conflict golden -> exit 6, registry_row refusals.toml#306/reservation_conflict.
    let r1 = ReserveRequest {
        request_id: "WIN-1".into(),
        receipt: make_receipt("card-w1", epochs),
        token_id: None,
        limit_id: limit.clone(),
        requested_cents: 60,
        now: t,
    };
    let r2 = ReserveRequest {
        request_id: "LOSE-2".into(),
        receipt: make_receipt("card-w2", epochs),
        token_id: None,
        limit_id: limit,
        requested_cents: 60,
        now: t,
    };
    ledger.authorize_and_reserve(&r1).unwrap();
    let conflict = ledger.authorize_and_reserve(&r2).unwrap_err();
    let payload_306 = build_reservation_conflict_payload(&conflict.primary, "WIN-1", t).unwrap();
    payload_306.check_registered(cat).unwrap();
    assert_eq!(payload_306.exit().value(), 6);
    assert_eq!(payload_306.subcase(), Some("reservation_conflict"));
    assert_eq!(
        payload_306.registry_row().to_string(),
        "refusals.toml#306/reservation_conflict"
    );
    assert_flags_false(&conflict.no_authority);

    // Planted defect: copying base row exit 7 into reservation_conflict fails check_registered!
    let bad_payload = RefusalPayload::new(PayloadParts {
        code: payload_306.code(),
        key: payload_306.key().to_owned(),
        subcase: Some(SubcaseKey::new("reservation_conflict").unwrap()),
        exit: 7,
        what: payload_306.what().to_owned(),
        fix: payload_306.fix().clone(),
        alternatives: Vec::new(),
        next_actions: Vec::new(),
    })
    .unwrap();
    assert!(
        bad_payload.check_registered(cat).is_err(),
        "copying row exit 7 into reservation_conflict must fail catalogue check"
    );

    // 2. 304 epoch_stale golden -> exit 7, registry_row refusals.toml#304/epoch_stale.
    let mut stale = ledger.clone();
    stale.epochs.policy_epoch += 1;
    let err_304 = stale
        .decide_reservation(&ReserveRequest {
            request_id: "STALE-1".into(),
            receipt: make_receipt("card-stale", epochs),
            token_id: None,
            limit_id: LimitId("LIM-1".into()),
            requested_cents: 10,
            now: t,
        })
        .unwrap_err();
    let payload_304 = build_epoch_stale_payload(&err_304.primary, "card-stale").unwrap();
    payload_304.check_registered(cat).unwrap();
    assert_eq!(payload_304.exit().value(), 7);
    assert_eq!(payload_304.subcase(), Some("epoch_stale"));
    assert_eq!(
        payload_304.registry_row().to_string(),
        "refusals.toml#304/epoch_stale"
    );

    // 3. 303 human_token_invalid golden -> exit 7.
    let r_dup = ledger
        .decide_reservation(&ReserveRequest {
            request_id: "BAD-TOK".into(),
            receipt: make_receipt("card-badtok", ledger.epochs),
            token_id: Some("".into()),
            limit_id: LimitId("LIM-1".into()),
            requested_cents: 10,
            now: t,
        })
        .unwrap_err();
    let payload_303 = build_303_payload(&r_dup.primary, "OpsManager").unwrap();
    payload_303.check_registered(cat).unwrap();
    assert_eq!(payload_303.exit().value(), 7);
}

#[test]
fn property_10k_single_use_tokens_and_cumulative_reservations() {
    let mut seed: u64 = 0xBD08_1000_9E37_79B9;
    let mut next_u64 = || -> u64 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };

    let limit = LimitId("LIM-PROP".into());
    let cap: i128 = 1_000;
    let mut ledger = ReservationLedger::new(base_epochs());
    ledger.insert_quota(LimitQuota::new("LIM-PROP", cap));
    let base_receipt = make_receipt("card-prop", base_epochs());
    let mut token_accept_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut pending_ids: Vec<String> = Vec::new();
    let t0 = now();

    for step in 0..10_000u64 {
        let roll = next_u64() % 10;
        if roll < 7 {
            let tok_idx = next_u64() % 200;
            let tok_id = format!("tok-pool-{tok_idx}");
            let amt = i128::from((next_u64() % 250) + 1);
            let req = ReserveRequest {
                request_id: format!("req-{step}"),
                receipt: base_receipt.clone(),
                token_id: Some(tok_id.clone()),
                limit_id: limit.clone(),
                requested_cents: amt,
                now: UtcInstant(t0.0 + (step as i64) * 1_000),
            };
            if ledger.authorize_and_reserve(&req).is_ok() {
                let c = token_accept_counts.entry(tok_id).or_insert(0);
                *c += 1;
                assert_eq!(*c, 1, "each token may be accepted at most once");
                pending_ids.push(req.request_id);
            }
        } else if !pending_ids.is_empty() {
            let idx = (next_u64() as usize) % pending_ids.len();
            let id = pending_ids.swap_remove(idx);
            if roll == 7 {
                let _ = ledger.release_reservation(&id, ReleaseBasis::DefinitiveNack);
            } else if roll == 8 {
                let _ = ledger.settle_committed(&id);
            } else {
                ledger.mark_indeterminate(&id);
            }
        }
        let q = ledger.quota(&limit).unwrap();
        assert!(q.held_cents >= 0 && q.consumed_cents >= 0);
        assert!(
            q.committed_exposure() <= cap,
            "held ({}) + consumed ({}) exceeded cap ({cap}) at step {step}",
            q.held_cents,
            q.consumed_cents
        );
    }
}
