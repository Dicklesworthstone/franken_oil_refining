//! BD-081 acceptance suite (`forl-warrant`, K1 pure, zero `std::fs`):
//! Single-use A2 human tokens bound atomically to one frozen effect digest, public-key-only
//! `root -> ApproverSessionCert -> HumanAuthorityToken` chain checks, revoked-device `307`,
//! `GymApproval` real-dispatcher `309` (INC0), K-side `AuthorizeAndReserve` (`§44.11`, `FE-39`,
//! `P2R R3 T7_2-PE1`, `FX-EDR-08`), §60.9 subcase golden payloads, and 10,000-trial property check.

use forl_registry::Milestone;
use forl_types::{
    Digest32, Fix, FixKind, NoAuthorityFlags, PayloadParts, RefusalPayload, SceFlags, SeatId,
    SeatScope, SiteUid, SubcaseKey, UtcInstant, WallId, refusal_catalogue,
};
use forl_warrant::{
    AgentPrincipal, ApproverSessionCert, AuthorityProof, AuthorityRoot, AuthorityUniverse,
    AutonomyLevel, CumulativeState, DelegationGrant, DeploymentOption, EffectIntent, EffectKind,
    Envelope, EpochSet, GymApproval, HumanAuthorityToken, Jurisdiction, KillState, LimitId,
    LimitQuota, MAX_A2_TOKEN_TTL_NS, MAX_SESSION_CERT_TTL_NS, PublicKeyVerifier, ReleaseBasis,
    ReleasedBy, ReservationLedger, ReservationState, ReserveRequest, StopWorkState, TargetKind,
    VerifiedEffect, WarrantCheckReceipt, WarrantRegistry, build_303_payload,
    build_epoch_stale_payload, build_reservation_conflict_payload,
    reject_gym_approval_on_real_dispatcher,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

mod common;
use common::{check, session_cert, shipped};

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
    // Each signature covers every field but itself.
    fn sign(&self, unsigned: impl std::fmt::Debug) -> Vec<u8> {
        let msg = format!("{:?} {unsigned:?}", self.root_pub);
        Digest32::of("forl.dev.sig", msg.as_bytes())
            .as_bytes()
            .to_vec()
    }

    fn expected_cert_sig(&self, cert: &ApproverSessionCert) -> Vec<u8> {
        let mut unsigned = cert.clone();
        unsigned.root_sig.clear();
        self.sign(unsigned)
    }

    fn expected_tok_sig(&self, cert: &ApproverSessionCert, tok: &HumanAuthorityToken) -> Vec<u8> {
        let mut unsigned = tok.clone();
        unsigned.sig.clear();
        self.sign((cert.device_key, unsigned))
    }

    fn expected_grant_sig(&self, grant: &DelegationGrant) -> Vec<u8> {
        let mut unsigned = grant.clone();
        unsigned.sig.clear();
        self.sign(unsigned)
    }
}

impl PublicKeyVerifier for DevMacVerifier {
    fn verify_session_cert(&self, cert: &ApproverSessionCert) -> bool {
        cert.root_sig == self.expected_cert_sig(cert)
    }

    fn verify_token(&self, cert: &ApproverSessionCert, token: &HumanAuthorityToken) -> bool {
        token.sig == self.expected_tok_sig(cert, token)
    }

    fn verify_grant(&self, grant: &DelegationGrant) -> bool {
        // The one signer whose device this verifier knows.
        (grant.signer.as_str(), grant.key) == ("vp.ops", d("vp-device"))
            && grant.sig == self.expected_grant_sig(grant)
    }
}

fn fixture_chain(
    verifier: &DevMacVerifier,
    token_id: &str,
    payload: Digest32,
    t: UtcInstant,
) -> (ApproverSessionCert, HumanAuthorityToken, CumulativeState) {
    let device_key = d("dev-key-ops-1");
    let mut cert = session_cert("cert-shift-1", scope(), device_key, t);
    cert.root_sig = verifier.expected_cert_sig(&cert);

    let (intent, effect) = ops_intent_effect(payload);
    let mut tok = HumanAuthorityToken {
        id: token_id.into(),
        human: "jane.approver".into(),
        role: "OpsManager".into(),
        scope: scope(),
        class: "DC-OPS".into(),
        effect: intent.digest(effect.per_action_loss_cents),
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
        scope: scope(),
        jurisdiction: Jurisdiction::UsFederal,
        reaches: BTreeSet::new(),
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
    let receipt = forl_warrant::check(
        &intent_a,
        &effect_a,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        t,
        &reg,
        &KillState::default(),
        &StopWorkState::default(),
        &v,
    )
    .expect("honest A2 token must pass");
    assert_flags_false(receipt.no_authority());
    let _proof: AuthorityProof = tok.clone().into();

    // Double spend: once spent in ledger/view, second presentation refuses FORL-REF-303 (exit 7).
    cum.spent_tokens.insert(tok.id.clone());
    let err = forl_warrant::check(
        &intent_a,
        &effect_a,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        t,
        &reg,
        &KillState::default(),
        &StopWorkState::default(),
        &v,
    )
    .unwrap_err();
    assert_eq!(err.code(), 303);
    assert_eq!(err.exit_code(), 7);
    assert_flags_false(&err.no_authority);

    // Digest swap: token bound to digest A presented for digest B refuses FORL-REF-303 naming BOTH digests.
    cum.spent_tokens.clear();
    let (intent_b, effect_b) = ops_intent_effect(d2);
    let swap_err = forl_warrant::check(
        &intent_b,
        &effect_b,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        t,
        &reg,
        &KillState::default(),
        &StopWorkState::default(),
        &v,
    )
    .unwrap_err();
    assert_eq!(swap_err.code(), 303);
    assert_eq!(swap_err.exit_code(), 7);
    let asked = intent_b.digest(effect_b.per_action_loss_cents);
    assert!(swap_err.primary.what().contains(&tok.effect.to_string()));
    assert!(swap_err.primary.what().contains(&asked.to_string()));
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
    let err = forl_warrant::check(
        &intent,
        &effect,
        AuthorityRoot::HumanToken(&tok_wrong_key),
        &cum,
        t,
        &reg,
        &KillState::default(),
        &StopWorkState::default(),
        &v,
    )
    .unwrap_err();
    assert_eq!(err.code(), 303);
    assert_eq!(err.exit_code(), 7);

    // 2. Expired session cert -> 303; >12h session cert -> 303.
    let mut cum_exp_cert = cum.clone();
    let mut bad_cert = cert.clone();
    bad_cert.expires_utc = UtcInstant(t.0 - 1_000_000_000);
    bad_cert.root_sig = v.expected_cert_sig(&bad_cert);
    cum_exp_cert
        .session_certs
        .insert(bad_cert.id.clone(), bad_cert);
    assert_eq!(
        forl_warrant::check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum_exp_cert,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
        .unwrap_err()
        .code(),
        303
    );

    let mut cum_long_cert = cum.clone();
    let mut long_cert = cert.clone();
    long_cert.expires_utc =
        UtcInstant(long_cert.issued_utc.0 + MAX_SESSION_CERT_TTL_NS + 1_000_000_000);
    long_cert.root_sig = v.expected_cert_sig(&long_cert);
    cum_long_cert
        .session_certs
        .insert(long_cert.id.clone(), long_cert);
    assert_eq!(
        forl_warrant::check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum_long_cert,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
        .unwrap_err()
        .code(),
        303
    );

    // 3. Expired token -> 303; missing/zero nonce -> 303; forged signature -> 303.
    let mut tok_exp = tok.clone();
    tok_exp.expires_utc = UtcInstant(t.0 - 1_000_000_000);
    tok_exp.sig = v.expected_tok_sig(&cert, &tok_exp);
    assert_eq!(
        forl_warrant::check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok_exp),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
        .unwrap_err()
        .code(),
        303
    );

    let mut tok_zero_nonce = tok.clone();
    tok_zero_nonce.nonce = [0u8; 32];
    tok_zero_nonce.sig = v.expected_tok_sig(&cert, &tok_zero_nonce);
    assert_eq!(
        forl_warrant::check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok_zero_nonce),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
        .unwrap_err()
        .code(),
        303
    );

    let mut tok_bad_sig = tok.clone();
    tok_bad_sig.sig[0] ^= 0xFF;
    assert_eq!(
        forl_warrant::check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok_bad_sig),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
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
        forl_warrant::check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok_padded),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
        .unwrap_err()
        .code(),
        303
    );

    // 4. Revoked device key -> 307 grant_suspended (kill precedes root step, even with valid sig!).
    let mut kill = KillState::default();
    kill.revoked_devices.insert(cert.device_key);
    kill.reason = Some("lost hardware token".into());
    let err_307 = forl_warrant::check(
        &intent,
        &effect,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        t,
        &reg,
        &kill,
        &StopWorkState::default(),
        &v,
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

/// The receipt of one released effect that can lose `cents`. Its token is `tok-` and the card.
fn make_receipt(card: &str, cents: i128, epochs: EpochSet) -> WarrantCheckReceipt {
    static REGISTRY: LazyLock<WarrantRegistry> =
        LazyLock::new(|| shipped(DeploymentOption::A, Milestone::M0));
    let v = DevMacVerifier {
        root_pub: d("z-signer-dev-root"),
    };
    let t = now();
    let payload = d(card);
    let (_cert, mut tok, mut cum) = fixture_chain(&v, &format!("tok-{card}"), payload, t);
    cum.epochs = epochs;
    let (mut intent, mut effect) = ops_intent_effect(payload);
    intent.card = card.into();
    effect.per_action_loss_cents = cents;
    tok.effect = intent.digest(cents);
    check(
        &intent,
        &effect,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        t,
        &REGISTRY,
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
        receipt: make_receipt("card-R1", 60, epochs),
        limits: [limit.clone()].into(),
    };
    let r2 = ReserveRequest {
        request_id: "R2".into(),
        receipt: make_receipt("card-R2", 60, epochs),
        limits: [limit.clone()].into(),
    };

    // Planted check-then-commit anti-pattern: reading stale ledger snapshot outside CAS reserves BOTH (120 > 100)!
    let stale_snapshot = ledger.clone();
    let planted_r1 = stale_snapshot.decide_reservation(&r1, t1).unwrap();
    let planted_r2 = stale_snapshot.decide_reservation(&r2, t2).unwrap();
    assert_eq!(
        planted_r1.reservation.amount_cents + planted_r2.reservation.amount_cents,
        120,
        "planted check-then-commit overspends 120 > 100"
    );

    // Honest atomic AuthorizeAndReserve: R1 commits, advancing cumulative_rev to 11.
    let p1 = ledger
        .authorize_and_reserve(&r1, t1)
        .expect("R1=60 must commit");
    assert_eq!(p1.next_cumulative_rev, 11);
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 60);
    assert_flags_false(&p1.no_authority);

    // R2's CAS sees cumulative_rev moved (10 -> 11): re-evaluates (60 + 60 = 120 > 100), refuses
    // 306 reservation_conflict (exit 6, FixKind::ReplanAfter), NEVER epoch_stale!
    let err_r2 = ledger.authorize_and_reserve(&r2, t2).unwrap_err();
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
        receipt: make_receipt("card-R-FIT", 30, epochs),
        limits: [limit.clone()].into(),
    };
    ledger
        .authorize_and_reserve(&r_small, t2)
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
        receipt: make_receipt("card-R1b", 60, ledger.epochs),
        limits: [limit.clone()].into(),
    };
    ledger.authorize_and_reserve(&r1b, t2).unwrap();
    ledger
        .release_reservation("R1b", ReleaseBasis::DefinitiveNack)
        .unwrap();
    assert_eq!(
        ledger.reservations.get("R1b").unwrap().state,
        ReservationState::Released(ReleaseBasis::DefinitiveNack)
    );

    let r3 = ReserveRequest {
        request_id: "R3".into(),
        receipt: make_receipt("card-R3", 60, ledger.epochs),
        limits: [limit.clone()].into(),
    };
    ledger
        .authorize_and_reserve(&r3, t3)
        .expect("R3=60 must reserve after definitive NACK of R1b");
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 60);

    // Double spend of already-spent token in AuthorizeAndReserve refuses 303 without mutating quota.
    let r_dup_tok = ReserveRequest {
        request_id: "R-DUP-TOK".into(),
        receipt: make_receipt("card-R3", 10, ledger.epochs),
        limits: [limit.clone()].into(),
    };
    let err_dup = ledger.authorize_and_reserve(&r_dup_tok, t3).unwrap_err();
    assert_eq!(err_dup.code(), 303);
    assert_eq!(err_dup.exit_code(), 7);
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 60);

    // Blanks around a request_id do not make another request of it. (A padded token never passes `check()`.)
    let r_pad_id = ReserveRequest {
        request_id: " R3 ".into(),
        receipt: make_receipt("card-R-PAD-ID", 10, ledger.epochs),
        limits: [limit.clone()].into(),
    };
    assert_eq!(
        ledger
            .authorize_and_reserve(&r_pad_id, t3)
            .unwrap_err()
            .code(),
        306
    );

    // Per-limit last_winner isolation: a commit on LIM-B must never be blamed for contention on LIM-A.
    let limit_b = LimitId("LIM-OTHER-1H".into());
    ledger.insert_quota(LimitQuota::new("LIM-OTHER-1H", 500));
    let epochs_before_b = ledger.epochs;
    let r_other = ReserveRequest {
        request_id: "WIN-OTHER-B".into(),
        receipt: make_receipt("card-other-b", 50, epochs_before_b),
        limits: [limit_b].into(),
    };
    ledger.authorize_and_reserve(&r_other, t3).unwrap();
    let r_over_a = ReserveRequest {
        request_id: "LOSE-ON-A".into(),
        receipt: make_receipt("card-lose-a", 50, epochs_before_b),
        limits: [limit.clone()].into(),
    };
    let conflict_a = ledger.authorize_and_reserve(&r_over_a, t3).unwrap_err();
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
        receipt: make_receipt("card-ovf", 1, ledger.epochs),
        limits: [limit_ovf].into(),
    };
    assert_eq!(
        ledger.decide_reservation(&r_ovf, t3).unwrap_err().code(),
        306,
        "i128::MAX overflow must refuse 306, never saturate"
    );

    // Every one of the seven bound epochs moving refuses 304 epoch_stale (exit 7, FixKind::Reanchor).
    let receipt_fresh = make_receipt("card-epoch", 10, ledger.epochs);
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
            limits: [limit.clone()].into(),
        };
        let err = stale_ledger.decide_reservation(&req, t3).unwrap_err();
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
        receipt: make_receipt("card-w1", 60, epochs),
        limits: [limit.clone()].into(),
    };
    let r2 = ReserveRequest {
        request_id: "LOSE-2".into(),
        receipt: make_receipt("card-w2", 60, epochs),
        limits: [limit].into(),
    };
    ledger.authorize_and_reserve(&r1, t).unwrap();
    let conflict = ledger.authorize_and_reserve(&r2, t).unwrap_err();
    let payload_306 = build_reservation_conflict_payload(&conflict.primary, "WIN-1").unwrap();
    let when = format!("winner `WIN-1` committed at utc_ns={}", t.0);
    assert!(payload_306.what().contains(&when), "{}", payload_306.what());
    payload_306.check_registered(cat).unwrap();
    assert_eq!(payload_306.exit().value(), 6);
    assert_eq!(payload_306.subcase(), Some("reservation_conflict"));
    let command = |payload: &RefusalPayload| match payload.fix() {
        Fix::Verb(call) => [
            call.verb().to_owned(),
            call.args().render(),
            call.cli().to_owned(),
        ],
        other => panic!("a command, not {other:?}"),
    };
    assert_eq!(
        command(&payload_306),
        [
            "state_query",
            r#"{"kind":"reservation","filter":"WIN-1"}"#,
            "forl observe state-query --kind reservation --filter WIN-1",
        ]
    );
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
    let stale_receipt = make_receipt("card-stale", 10, epochs);
    let err_304 = stale
        .decide_reservation(
            &ReserveRequest {
                request_id: "STALE-1".into(),
                receipt: stale_receipt.clone(),
                limits: [LimitId("LIM-1".into())].into(),
            },
            t,
        )
        .unwrap_err();
    let payload_304 = build_epoch_stale_payload(&err_304.primary, stale_receipt.intent()).unwrap();
    payload_304.check_registered(cat).unwrap();
    assert_eq!(payload_304.exit().value(), 7);
    assert_eq!(payload_304.subcase(), Some("epoch_stale"));
    assert_eq!(
        command(&payload_304),
        [
            "warrant_release".to_owned(),
            format!(r#"{{"intent":"b3:{}"}}"#, stale_receipt.intent()),
            format!(
                "forl warrant release --intent b3:{}",
                stale_receipt.intent()
            ),
        ]
    );
    assert_eq!(
        payload_304.registry_row().to_string(),
        "refusals.toml#304/epoch_stale"
    );

    // 3. 303 human_token_invalid golden -> exit 7: the token of WIN-1 a second time.
    let r_dup = ledger
        .decide_reservation(
            &ReserveRequest {
                request_id: "BAD-TOK".into(),
                receipt: make_receipt("card-w1", 10, ledger.epochs),
                limits: [LimitId("LIM-1".into())].into(),
            },
            t,
        )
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
    let pool: Vec<WarrantCheckReceipt> = (0..200)
        .map(|i| {
            let cents = i128::from((next_u64() % 250) + 1);
            make_receipt(&format!("pool-{i}"), cents, base_epochs())
        })
        .collect();
    let mut token_accept_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut spent_twice = 0;
    let mut pending_ids: Vec<String> = Vec::new();
    let t0 = now();

    for step in 0..10_000u64 {
        let roll = next_u64() % 10;
        if roll < 7 {
            let receipt = &pool[(next_u64() % 200) as usize];
            let req = ReserveRequest {
                request_id: format!("req-{step}"),
                receipt: receipt.clone(),
                limits: [limit.clone()].into(),
            };
            match ledger.authorize_and_reserve(&req, UtcInstant(t0.0 + (step as i64) * 1_000)) {
                Ok(plan) => {
                    assert_eq!(plan.reservation.amount_cents, receipt.loss_cents());
                    let c = token_accept_counts
                        .entry(plan.spent_token.expect("an A2 effect spends its token"))
                        .or_insert(0);
                    *c += 1;
                    assert_eq!(*c, 1, "each token may be accepted at most once");
                    pending_ids.push(req.request_id);
                }
                Err(refusal) => spent_twice += usize::from(refusal.code() == 303),
            }
        } else if !pending_ids.is_empty() {
            let idx = (next_u64() as usize) % pending_ids.len();
            let id = pending_ids.swap_remove(idx);
            if roll == 7 {
                let _ = ledger.release_reservation(&id, ReleaseBasis::DefinitiveNack);
            } else if roll == 8 {
                let _ = ledger.settle_committed(&id, t0);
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
    assert!(token_accept_counts.len() > 4 && spent_twice > 0);
}

/// Whoever asks for a reservation chooses neither the amount nor the token: both stand in the receipt.
#[test]
fn a_reservation_spends_exactly_what_was_checked() {
    let limit = LimitId("LIM-1".into());
    let t = now();
    let mut ledger = ReservationLedger::new(base_epochs());
    ledger.insert_quota(LimitQuota::new("LIM-1", 1_000));
    let receipt = make_receipt("card-once", 70, base_epochs());
    // The digest that names a decision in a log differs with the loss, the card and each epoch. `bd_080` has the rest of it.
    let mut digests = vec![
        receipt.digest(),
        make_receipt("card-once", 71, base_epochs()).digest(),
        make_receipt("card-other", 70, base_epochs()).digest(),
    ];
    let later: [fn(&mut EpochSet); 8] = [
        |e| e.grant_epoch += 1,
        |e| e.policy_epoch += 1,
        |e| e.deployment_epoch += 1,
        |e| e.registry_epoch += 1,
        |e| e.kill_epoch += 1,
        |e| e.stop_work_epoch += 1,
        |e| e.moc_epoch += 1,
        |e| e.cumulative_rev += 1,
    ];
    for change in later {
        let mut epochs = base_epochs();
        change(&mut epochs);
        digests.push(make_receipt("card-once", 70, epochs).digest());
    }
    let different: BTreeSet<Digest32> = digests.iter().copied().collect();
    assert_eq!(different.len(), digests.len());
    let ask = |id: &str, receipt: &WarrantCheckReceipt| ReserveRequest {
        request_id: id.into(),
        receipt: receipt.clone(),
        limits: [limit.clone()].into(),
    };

    // The token lives for 300 seconds after `t`. Checked in time and reserved too late is too late.
    for secs in [300, 86_400] {
        let late = UtcInstant(t.0 + secs * 1_000_000_000);
        let refusal = ledger
            .authorize_and_reserve(&ask("LATE", &receipt), late)
            .unwrap_err();
        assert_eq!(refusal.code(), 303, "{secs} s later");
    }

    let plan = ledger
        .authorize_and_reserve(&ask("FIRST", &receipt), t)
        .unwrap();
    assert_eq!(plan.spent_token.as_deref(), Some("tok-card-once"));
    assert_eq!(plan.reservation.amount_cents, 70);
    assert_eq!(plan.outbox.not_before, t);
    // Reservation and outbox name the very intent that was checked (§44.11), not only its payload.
    let (mut intent, _) = ops_intent_effect(d("card-once"));
    intent.card = "card-once".into();
    assert_eq!(receipt.intent(), intent.digest(70));
    assert_eq!(plan.reservation.intent, receipt.intent());
    assert_eq!(plan.outbox.intent, receipt.intent());

    // The same receipt under another name, before and after the other side has refused the first.
    let refusal = ledger
        .authorize_and_reserve(&ask("SECOND", &receipt), t)
        .unwrap_err();
    assert_eq!(refusal.code(), 303);
    ledger
        .release_reservation("FIRST", ReleaseBasis::DefinitiveNack)
        .unwrap();
    let refusal = ledger
        .authorize_and_reserve(&ask("THIRD", &receipt), t)
        .unwrap_err();
    assert_eq!(refusal.code(), 303);
    assert_eq!(ledger.quota(&limit).unwrap().held_cents, 0);
}

/// §44.4: a person performs what a draft prepares. Neither an A1 draft nor one with a token reserves anything.
#[test]
fn a_draft_reserves_nothing() {
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let v = DevMacVerifier {
        root_pub: d("z-signer-dev-root"),
    };
    let t = now();
    let payload = d("journal");
    let (cert, mut tok, cum) = fixture_chain(&v, "tok-journal", payload, t);
    let (mut intent, mut effect) = ops_intent_effect(payload);
    intent.class = "DC-FIN-CLOSE".into();
    intent.verb = "journal_draft".into();
    tok.class = intent.class.clone();
    tok.effect = intent.digest(effect.per_action_loss_cents);
    tok.sig = v.expected_tok_sig(&cert, &tok);
    effect.dry_run_digest = Some(d("dry-run"));
    let mut ledger = ReservationLedger::new(base_epochs());
    ledger.insert_quota(LimitQuota::new("LIM-1", 1_000));
    for (level, root) in [
        (AutonomyLevel::A1, AuthorityRoot::None),
        (AutonomyLevel::A2, AuthorityRoot::HumanToken(&tok)),
    ] {
        intent.requested_level = level;
        let receipt = forl_warrant::check(
            &intent,
            &effect,
            root,
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
        .expect("a draft with its dry run passes");
        assert_eq!(receipt.released_by(), &ReleasedBy::Draft);
        let request = ReserveRequest {
            request_id: "DRAFT".into(),
            receipt,
            limits: [LimitId("LIM-1".into())].into(),
        };
        let refusal = ledger.authorize_and_reserve(&request, t).unwrap_err();
        assert_eq!(refusal.code(), 303, "{level:?}");
    }
}

/// A signature covers whole seconds, so a token or a session certificate that states a fraction is not the one that was signed.
#[test]
fn a_time_with_a_fraction_of_a_second_is_refused() {
    type Change = fn(&mut ApproverSessionCert, &mut HumanAuthorityToken);
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let v = DevMacVerifier {
        root_pub: d("z-signer-dev-root"),
    };
    let t = now();
    let payload = d("whole-seconds");
    let (intent, effect) = ops_intent_effect(payload);
    let release = |change: Change| {
        let (mut cert, mut tok, mut cum) = fixture_chain(&v, "tok-seconds", payload, t);
        change(&mut cert, &mut tok);
        cert.root_sig = v.expected_cert_sig(&cert);
        tok.sig = v.expected_tok_sig(&cert, &tok);
        cum.session_certs.insert(cert.id.clone(), cert);
        forl_warrant::check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
    };
    release(|_, tok| tok.expires_utc.0 = tok.issued_utc.0 + MAX_A2_TOKEN_TTL_NS)
        .expect("a token may run for 15 minutes");
    release(|cert, _| cert.expires_utc.0 = cert.issued_utc.0 + MAX_SESSION_CERT_TTL_NS)
        .expect("a session certificate may run for 12 hours");
    let faults: [(&str, Change); 6] = [
        ("token's start", |_, tok| tok.issued_utc.0 -= 1),
        ("token's end", |_, tok| tok.expires_utc.0 -= 1),
        ("a second over 15 minutes", |_, tok| {
            tok.expires_utc.0 = tok.issued_utc.0 + MAX_A2_TOKEN_TTL_NS + 1_000_000_000;
        }),
        ("certificate's start", |cert, _| cert.issued_utc.0 -= 1),
        ("certificate's end", |cert, _| cert.expires_utc.0 -= 1),
        ("a second over 12 hours", |cert, _| {
            cert.expires_utc.0 = cert.issued_utc.0 + MAX_SESSION_CERT_TTL_NS + 1_000_000_000;
        }),
    ];
    for (what, change) in faults {
        let refusal = release(change).expect_err(what);
        assert_eq!(refusal.code(), 303, "{what}");
        assert!(refusal.primary.what().contains("TTL"), "{what}");
    }
}

/// INV-WAR-14: a token releases what its approver was shown and nothing else. Every change to the intent or to its loss needs another
/// token. The digest's value was calculated without this crate (every field by hand, BLAKE3 by `b3sum`).
#[test]
fn a_token_releases_only_what_its_approver_saw() {
    type Change = (&'static str, fn(&mut EffectIntent, &mut i128));
    let (mut intent, effect) = ops_intent_effect(Digest32::from_bytes([0x33; 32]));
    intent.prepared_by.version_digest = Digest32::from_bytes([0x11; 32]);
    intent.prepared_by.harness_digest = Digest32::from_bytes([0x22; 32]);
    intent.witness_ref = Some(Digest32::from_bytes([0x44; 32]));
    intent.active_walls = [WallId::parse("WALL-TRADE").unwrap()].into();
    assert_eq!(
        intent.digest(effect.per_action_loss_cents).to_string(),
        "2fb89651c08e3cff1c338f579e5235a94b1a3103cf0588ba87abcd43fe2c022c"
    );

    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let v = DevMacVerifier {
        root_pub: d("z-signer-dev-root"),
    };
    let t = now();
    let (cert, mut tok, cum) = fixture_chain(&v, "tok-seen", intent.payload_digest, t);
    tok.effect = intent.digest(effect.per_action_loss_cents);
    tok.sig = v.expected_tok_sig(&cert, &tok);
    let release = |intent: &EffectIntent, loss_cents: i128| {
        let mut effect = effect.clone();
        effect.payload_digest = intent.payload_digest;
        effect.per_action_loss_cents = loss_cents;
        forl_warrant::check(
            intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
    };
    release(&intent, effect.per_action_loss_cents).expect("what the approver saw goes out");

    let changes: [Change; 18] = [
        ("another card", |i, _| i.card = "card-a2-2".into()),
        ("another site", |i, _| {
            i.scope = SeatScope::Site(SiteUid::parse("SITE-000413").unwrap());
        }),
        ("the company", |i, _| i.scope = SeatScope::Company),
        ("another law", |i, _| i.jurisdiction = Jurisdiction::UsCa),
        ("a province", |i, _| {
            i.jurisdiction = Jurisdiction::CaProvince("AB".into());
        }),
        ("another class", |i, _| i.class = "DC-WO".into()),
        ("another verb", |i, _| i.verb = "card_draft".into()),
        ("another payload", |i, _| i.payload_digest = d("other")),
        ("another target", |i, _| {
            i.target = "UNIT-CDU-1/OPTIMIZER".into();
        }),
        ("another agent", |i, _| i.prepared_by.agent.push('2')),
        ("another model", |i, _| i.prepared_by.model.push('2')),
        ("another version", |i, _| {
            i.prepared_by.version_digest = d("v2");
        }),
        ("another harness", |i, _| {
            i.prepared_by.harness_digest = d("h2");
        }),
        ("another operator", |i, _| i.prepared_by.operator.push('2')),
        ("no witness", |i, _| i.witness_ref = None),
        ("a wall taken down", |i, _| i.active_walls.clear()),
        ("one cent more to lose", |_, loss| *loss += 1),
        ("one cent less to lose", |_, loss| *loss -= 1),
    ];
    for (what, change) in changes {
        let (mut other, mut loss) = (intent.clone(), effect.per_action_loss_cents);
        change(&mut other, &mut loss);
        let refusal = release(&other, loss).expect_err(what);
        let step = refusal
            .all_failures
            .iter()
            .find(|f| f.step == "authority_root")
            .unwrap_or_else(|| panic!("{what}: {:?}", refusal.all_failures));
        assert_eq!(step.code, 303, "{what}");
        assert!(
            step.detail.contains("digest swap"),
            "{what}: {}",
            step.detail
        );
    }
    // The level and the universe decide earlier which root is asked for at all, so only the digest can tell here.
    let seen = intent.digest(effect.per_action_loss_cents);
    for (level, universe) in [
        (AutonomyLevel::A1, AuthorityUniverse::Real),
        (AutonomyLevel::A2, AuthorityUniverse::Gym),
    ] {
        intent.requested_level = level;
        intent.universe = universe;
        assert_ne!(intent.digest(effect.per_action_loss_cents), seen);
    }
}

/// §44.11: an effect stays within each of its limits, or reserves nothing at all.
#[test]
fn a_reservation_counts_against_every_limit_or_none() {
    let t = now();
    let wide = LimitId("LIM-DAY".into());
    let narrow = LimitId("LIM-HOUR".into());
    let mut ledger = ReservationLedger::new(base_epochs());
    ledger.insert_quota(LimitQuota::new("LIM-DAY", 1_000));
    ledger.insert_quota(LimitQuota::new("LIM-HOUR", 100));
    let request = |card: &str, limits: &[&LimitId]| ReserveRequest {
        request_id: card.into(),
        receipt: make_receipt(card, 70, base_epochs()),
        limits: limits.iter().map(|&l| l.clone()).collect(),
    };
    let amounts = |ledger: &ReservationLedger| {
        [&wide, &narrow].map(|l| {
            let quota = ledger.quota(l).unwrap();
            (quota.held_cents, quota.consumed_cents)
        })
    };

    ledger
        .authorize_and_reserve(&request("card-1", &[&wide, &narrow]), t)
        .unwrap();
    assert_eq!(amounts(&ledger), [(70, 0), (70, 0)]);

    let unknown = LimitId("LIM-YEAR".into());
    for limits in [&[&wide, &narrow][..], &[&wide, &unknown], &[]] {
        let refusal = ledger
            .authorize_and_reserve(&request("card-2", limits), t)
            .unwrap_err();
        assert_eq!(refusal.code(), 306, "{limits:?}");
        assert_eq!(amounts(&ledger), [(70, 0), (70, 0)], "{limits:?}");
    }

    // The answer comes after all: the money is spent, not free again.
    assert!(ledger.mark_indeterminate("card-1"));
    assert!(ledger.settle_committed("card-1", now()));
    assert_eq!(amounts(&ledger), [(0, 70), (0, 70)]);
}

/// A key that its owner made cannot stand in for the root: the token is in order, the certificate is not.
#[test]
fn a_certificate_needs_the_signature_of_the_root() {
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let v = DevMacVerifier {
        root_pub: d("z-signer-dev-root"),
    };
    let t = now();
    let payload = d("own-key");
    let (mut cert, mut tok, mut cum) = fixture_chain(&v, "tok-own-key", payload, t);
    let (intent, effect) = ops_intent_effect(payload);
    cert.device_key = d("own-key");
    tok.key = cert.device_key;
    tok.sig = v.expected_tok_sig(&cert, &tok);
    let mut decide = |cert: &ApproverSessionCert| {
        cum.session_certs.insert(cert.id.clone(), cert.clone());
        forl_warrant::check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
    };
    assert_eq!(decide(&cert).unwrap_err().code(), 303);
    cert.root_sig = v.expected_cert_sig(&cert);
    decide(&cert).expect("with the root's signature the same token passes");
}

/// §44.3 and §44.11 at A3: only a grant with its signer's signature releases, its own limit holds over several effects, and one
/// effect is reserved once.
#[test]
fn a_grant_needs_its_signature_and_keeps_its_own_limit() {
    type Change = (&'static str, fn(&mut DelegationGrant));
    type Ending = (&'static str, fn(&mut ReservationLedger), bool);
    const HOUR_NS: i64 = 3_600_000_000_000;
    let reg = shipped(DeploymentOption::C, Milestone::M5);
    let v = DevMacVerifier {
        root_pub: d("z-signer-dev-root"),
    };
    let t = now();
    let mut grant = DelegationGrant {
        id: "grant-sched".into(),
        class: "DC-SCHED".into(),
        scope: scope(),
        level: AutonomyLevel::A3,
        principal: principal(),
        envelope: Envelope {
            per_action_cents: 500_000,
            cumulative_cents: 1_000_000,
            window_secs: 3_600,
            detection_secs: 3_600,
            counterparties: BTreeSet::new(),
            regime_ok: true,
            walls: BTreeSet::new(),
            post_detection_obligation_cents: 0,
            reversal_cost_cents: 0,
            margin_call_cents: 0,
            correlation_bps: 10_000,
        },
        doa_ref: "DOA-2026-01".into(),
        veto_window_secs: Some(3_600),
        issued: t,
        expires: UtcInstant(t.0 + 24 * HOUR_NS),
        nonce: [0x5Au8; 32],
        signer: "vp.ops".into(),
        sod_witness: "risk.officer".into(),
        key: d("vp-device"),
        sig: Vec::new(),
    };
    grant.sig = v.expected_grant_sig(&grant);
    let cumulative = CumulativeState {
        epochs: base_epochs(),
        ..CumulativeState::default()
    };
    let decide_with = |card: &str, payload: &str, grant: &DelegationGrant| {
        let (mut intent, mut effect) = ops_intent_effect(d(payload));
        intent.card = card.into();
        intent.class = "DC-SCHED".into();
        intent.verb = "schedule_release".into();
        intent.requested_level = AutonomyLevel::A3;
        intent.witness_ref = Some(d("witness"));
        effect.kind = EffectKind::ScheduleRelease;
        effect.has_verified_witness = true;
        effect.per_action_loss_cents = 400_000;
        forl_warrant::check(
            &intent,
            &effect,
            AuthorityRoot::Grant(grant),
            &cumulative,
            t,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
            &v,
        )
    };
    let decide = |card: &str, grant: &DelegationGrant| decide_with(card, card, grant);
    let receipt = decide("card-1", &grant).expect("a signed grant releases a schedule");

    let refused = |what: &str, forged: &DelegationGrant| {
        let refusal = decide("card-1", forged).expect_err(what);
        assert_eq!(refusal.code(), 304, "{what}");
        assert!(refusal.primary.what().contains("signature"), "{what}");
    };
    let changes: [Change; 5] = [
        ("any bytes for a signature", |g| g.sig = vec![9, 8, 7]),
        ("more money for one action", |g| {
            g.envelope.per_action_cents += 1;
        }),
        ("a later end", |g| g.expires.0 += 1_000_000_000),
        ("a shorter veto window", |g| g.veto_window_secs = Some(1)),
        ("another signer", |g| g.signer = "vp.sales".into()),
    ];
    for (what, change) in changes {
        let mut forged = grant.clone();
        change(&mut forged);
        refused(what, &forged);
    }
    let mut stranger = grant.clone();
    stranger.key = d("a key of my own");
    stranger.sig = v.expected_grant_sig(&stranger);
    refused("signed with a key that nobody knows", &stranger);

    let mut ledger = ReservationLedger::new(base_epochs());
    ledger.insert_quota(LimitQuota::new("LIM-SCHED", 10_000_000));
    let ask = |id: &str, receipt: &WarrantCheckReceipt| ReserveRequest {
        request_id: id.into(),
        receipt: receipt.clone(),
        limits: [LimitId("LIM-SCHED".into())].into(),
    };
    // Half an hour before the grant ends there is no time left for a veto of one hour.
    let too_late = UtcInstant(t.0 + 24 * HOUR_NS - HOUR_NS / 2);
    let refusal = ledger
        .decide_reservation(&ask("LATE", &receipt), too_late)
        .unwrap_err();
    assert_eq!((refusal.code(), refusal.subcase()), (304, None));

    let plan = ledger
        .authorize_and_reserve(&ask("FIRST", &receipt), t)
        .unwrap();
    assert_eq!(plan.spent_token, None);
    assert_eq!(plan.outbox.not_before, UtcInstant(t.0 + HOUR_NS));

    // Another payload under the card, or the payload under another card, is another effect.
    for (card, payload) in [("card-1", "card-9"), ("card-9", "card-1")] {
        let other = decide_with(card, payload, &grant).unwrap();
        ledger
            .decide_reservation(&ask("OTHER", &other), t)
            .unwrap_or_else(|e| panic!("{card}, {payload}: {}", e.primary.what()));
    }

    // The same receipt again, after each end that the first reservation can have.
    let endings: [Ending; 6] = [
        ("on its way", |_| (), false),
        (
            "nobody knows",
            |l| assert!(l.mark_indeterminate("FIRST")),
            false,
        ),
        (
            "done",
            |l| assert!(l.settle_committed("FIRST", now())),
            false,
        ),
        (
            "stopped before it was sent",
            |l| {
                l.release_reservation("FIRST", ReleaseBasis::CancelledBeforeSend)
                    .unwrap();
            },
            false,
        ),
        (
            "a person has settled it",
            |l| {
                let actor = "ops.director".into();
                l.release_reservation("FIRST", ReleaseBasis::HumanReconciliation { actor })
                    .unwrap();
            },
            false,
        ),
        (
            "the other side has refused it",
            |l| {
                l.release_reservation("FIRST", ReleaseBasis::DefinitiveNack)
                    .unwrap();
            },
            true,
        ),
    ];
    for (what, end, may_try_again) in endings {
        let mut ledger = ledger.clone();
        end(&mut ledger);
        match ledger.decide_reservation(&ask("AGAIN", &receipt), t) {
            Ok(_) => assert!(may_try_again, "{what}"),
            Err(refusal) => {
                assert!(!may_try_again, "{what}");
                assert_eq!(refusal.code(), 306, "{what}");
                assert!(refusal.primary.what().contains("`FIRST`"), "{what}");
            }
        }
    }

    // All three were checked against the same state, and together they are more than the grant allows in an hour.
    let [second, third] = ["card-2", "card-3"].map(|card| decide(card, &grant).unwrap());
    ledger
        .authorize_and_reserve(&ask("SECOND", &second), t)
        .unwrap();
    let refusal = ledger
        .decide_reservation(&ask("THIRD", &third), t)
        .unwrap_err();
    assert_eq!(refusal.code(), 306);
    assert!(refusal.primary.what().contains("`grant-sched`"));
    let mut freed = ledger.clone();
    freed
        .release_reservation("FIRST", ReleaseBasis::DefinitiveNack)
        .unwrap();
    freed
        .decide_reservation(&ask("THIRD", &third), t)
        .expect("money that the other side refused counts no more");
    // Money on its way stays held, however long it takes. Once it is spent it counts for a whole window more, not a moment less.
    let hour_later = UtcInstant(t.0 + HOUR_NS);
    let too_much = |ledger: &ReservationLedger, at: UtcInstant| {
        ledger
            .decide_reservation(&ask("THIRD", &third), at)
            .is_err_and(|refusal| refusal.code() == 306)
    };
    assert!(too_much(&ledger, hour_later), "both are pending");
    assert!(ledger.mark_indeterminate("FIRST") && ledger.mark_indeterminate("SECOND"));
    assert!(too_much(&ledger, hour_later), "nobody knows how they ended");
    let mut dated_back = ledger.clone();
    for id in ["FIRST", "SECOND"] {
        assert!(dated_back.settle_committed(id, UtcInstant(t.0 - HOUR_NS)));
        assert!(!dated_back.settle_committed(id, hour_later), "{id} twice");
    }
    assert!(too_much(&dated_back, UtcInstant(hour_later.0 - 1)));
    assert!(!too_much(&dated_back, hour_later));
    for id in ["FIRST", "SECOND"] {
        assert!(ledger.settle_committed(id, hour_later));
    }
    assert!(too_much(&ledger, hour_later), "both were just spent");
    let two_hours_later = UtcInstant(hour_later.0 + HOUR_NS);
    assert!(too_much(&ledger, UtcInstant(two_hours_later.0 - 1)));
    ledger
        .decide_reservation(&ask("THIRD", &third), two_hours_later)
        .expect("an hour after the money was spent the window is free again");
}
