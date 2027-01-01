//! BD-080 acceptance suite (`forl-warrant`, K1 pure, zero `std::fs`).
//!
//! Verifies INV-WAR-1 (`NoAuthorityFlags`; who may name a flag is tested in `xtask/tests/bd_080_flags.rs`), INV-WAR-7
//! (verification-only surface and SoD at commit), INV-WAR-12 (B4 unamended rejection, DC-SIS/DC-REG
//! verb rules, OPEN-OWN-11 default control), all 16 `check()` steps in §44.3 fundamental-reason
//! order, EDR GA-19 envelope bounds, FE-39 epoch & reservation guards, and every M0 Warrant §60.9
//! refusal row and subcase.

use forl_claim::{
    Additivity, Claim, ClaimId, ClaimKind, ClaimOrigin, ClaimWire, EpistemicTag, EvidenceClass,
    EvidenceFloor, EvidenceLane, IntervalKind, LaneSet, Representation, Statement, SubjectWorld,
    Vouch,
};
use forl_registry::schemas::{
    Authority, AutonomyLevel as RegistryLevel, Ceiling, DecisionClass as RegistryClass, INV_WAR_12,
    LegalBand as RegistryBand,
};
use forl_registry::{Milestone, RegistryError};
use forl_types::{
    ActionCall, AxisStamp, Digest32, Fix, FixKind, JsonValue, NoAuthorityFlags, QuadTemporalStamp,
    Refusal, RefusalClass, RefusalPayload, RightsLabel, SceFlagId, SceFlags, SeatScope, SiteUid,
    TimeAxis, UtcInstant, WallId, WoCriticality, refusal_catalogue,
};
use forl_warrant::{
    AgentPrincipal, ApproverSessionCert, AuthorityRoot, AuthorityUniverse, AutonomyLevel,
    CumulativeState, DecisiveClaim, DelegationGrant, DeploymentOption, EffectIntent, EffectKind,
    Envelope, EpochBindings, EpochCheckOutcome, HumanAuthorityToken, Jurisdiction, KillState,
    MAX_A2_TOKEN_TTL_NS, MocScreen, SevLevel, SiteChange, StopWorkState, TargetKind,
    VerifiedEffect, WarrantCheckReceipt, WarrantRefusal, WarrantRegistry, check_sod_at_commit,
    refuse_reservation_conflict, verify_commit_epochs,
};
use std::collections::{BTreeMap, BTreeSet};

mod common;
use common::{check, register, session_cert, shipped, unchanged};

/// What the loader says to the shipped registries once `edit` has changed them.
fn load_with(edit: impl FnOnce(&mut Authority)) -> Result<WarrantRegistry, RegistryError> {
    let shipped = shipped(DeploymentOption::A, Milestone::M0);
    let mut authority = shipped.authority().clone();
    edit(&mut authority);
    WarrantRegistry::load_from_authority(authority, DeploymentOption::A, Milestone::M0, false)
}

fn row<'a>(authority: &'a mut Authority, id: &str) -> &'a mut RegistryClass {
    let rows = &mut authority.classes.classes;
    rows.iter_mut().find(|r| r.id == id).unwrap()
}

/// The registry's own refusal reaches the caller as it is.
fn assert_902(error: &RegistryError, rows: &str) {
    assert_eq!((error.lint_id(), error.row.as_str()), (INV_WAR_12, rows));
    let refusal = error.refusal().unwrap().unwrap();
    assert_eq!(refusal.code().value(), 902);
    assert_eq!(refusal.subcase(), Some("registry_load_rejected"));
    assert_eq!(refusal.exit().value(), 5);
    assert_eq!(refusal.raised_by(), "forl-registry");
    assert_eq!(refusal.what(), error.diagnostic());
    for part in ["registries/decision_classes.toml", "INV-WAR-12"]
        .into_iter()
        .chain(rows.split(','))
    {
        assert!(refusal.what().contains(part), "{}", refusal.what());
    }
}

fn assert_all_no_authority_false(flags: &NoAuthorityFlags) {
    assert!(!flags.execution_authorized());
    assert!(!flags.regulatory_compliance_claim());
    assert!(!flags.product_release_authorized());
    assert!(!flags.mechanical_integrity_signoff());
    assert!(!flags.moc_approved());
}

/// The typed payload (§41.8) of a refusal, read back from its JSON. The role and the verb are made up. Which kind of remedy belongs to
/// the refusal is the registry's word: a payload with another kind, or with none where the registry asks for a route, is refused.
fn payload_of(refusal: &Refusal) -> RefusalPayload {
    let code = refusal.code().value();
    let call = || ActionCall::new("some_verb", JsonValue::Object(Vec::new()), "forl some verb");
    let verb = || Fix::Verb(call().expect("a well-formed call"));
    let person = |act: &str| Fix::HumanAct {
        act: act.into(),
        role: "OpsManager".into(),
    };
    let (fix, wrong) = match *refusal.fix() {
        FixKind::None { .. } => (None, verb()),
        FixKind::HumanAct { act } => (Some(person(act)), person("some other act")),
        _ => (Some(verb()), person("some act")),
    };
    let make = |fix| RefusalPayload::from_refusal(refusal, fix, Vec::new(), Vec::new());
    assert!(make(Some(wrong)).is_err(), "{code}: another remedy");
    assert_eq!(make(None).is_err(), fix.is_some(), "{code}: no remedy");
    let payload = make(fix).unwrap_or_else(|e| panic!("{code}: {e}"));
    payload
        .check_registered(refusal_catalogue().expect("catalogue must validate"))
        .unwrap_or_else(|e| panic!("{code}: {e}"));
    let read = RefusalPayload::from_json(&payload.to_json());
    assert_eq!(
        read.unwrap_or_else(|e| panic!("{code}: {e}")),
        payload,
        "{code}"
    );
    assert_eq!(
        (payload.key(), payload.subcase(), payload.what()),
        (refusal.key(), refusal.subcase(), refusal.what()),
        "{code}"
    );
    payload
}

fn d(label: &str) -> Digest32 {
    Digest32::of("forl.test.bd080", label.as_bytes())
}

fn principal() -> AgentPrincipal {
    AgentPrincipal {
        agent: "agent-ops-1".into(),
        model: "forl-model-v1".into(),
        version_digest: d("model-v1"),
        harness_digest: d("harness-v1"),
        operator: "op-shift-lead".into(),
    }
}

fn scope() -> SeatScope {
    SeatScope::Site(SiteUid::parse("SITE-000412").unwrap())
}

fn base_epochs() -> EpochBindings {
    EpochBindings {
        grant_epoch: 11,
        policy_epoch: 22,
        deployment_epoch: 33,
        registry_epoch: 44,
        kill_epoch: 55,
        stop_work_epoch: 66,
        moc_epoch: 77,
        cumulative_rev: 88,
    }
}

fn base_now() -> UtcInstant {
    UtcInstant(1_700_000_000_000_000_000)
}

fn base_cumulative() -> CumulativeState {
    let cert = session_cert("cert-ops-01", scope(), d("approver-key-1"), base_now());
    CumulativeState {
        used_cents: 25_000,
        spent_tokens: BTreeSet::new(),
        session_certs: BTreeMap::from([(cert.id.clone(), cert)]),
        epochs: base_epochs(),
    }
}

fn valid_a2_token(
    intent: &EffectIntent,
    effect: &VerifiedEffect<UtcInstant>,
    now: UtcInstant,
) -> HumanAuthorityToken {
    HumanAuthorityToken {
        id: "tok-a2-001".into(),
        human: "jane.approver".into(),
        role: "OpsManager".into(),
        scope: scope(),
        class: intent.class.clone(),
        effect: intent.digest(effect.per_action_loss_cents),
        nonce: [7u8; 32],
        issued_utc: UtcInstant(now.0 - 60_000_000_000),
        expires_utc: UtcInstant(now.0 + 300_000_000_000),
        session_cert: "cert-ops-01".into(),
        key: d("approver-key-1"),
        sig: vec![1, 2, 3, 4],
    }
}

fn base_envelope() -> Envelope {
    let mut counterparties = BTreeSet::new();
    counterparties.insert("CP-ALPHA".into());
    Envelope {
        per_action_cents: 500_000,
        cumulative_cents: 1_000_000,
        window_secs: 3600,
        detection_secs: 3600,
        counterparties,
        regime_ok: true,
        walls: BTreeSet::new(),
        post_detection_obligation_cents: 0,
        reversal_cost_cents: 0,
        margin_call_cents: 0,
        correlation_bps: 10_000,
    }
}

fn valid_grant(class: &str, level: AutonomyLevel, now: UtcInstant) -> DelegationGrant {
    DelegationGrant {
        id: "grant-001".into(),
        class: class.into(),
        scope: scope(),
        level,
        principal: principal(),
        envelope: base_envelope(),
        doa_ref: "DOA-2026-01".into(),
        veto_window_secs: Some(3600),
        issued: UtcInstant(now.0 - 3_600_000_000_000),
        expires: UtcInstant(now.0 + 86_400_000_000_000),
        nonce: [3u8; 32],
        signer: "vp.ops".into(),
        sod_witness: "risk.officer".into(),
        key: d("grant-key-1"),
        sig: vec![9, 8, 7, 6],
    }
}

/// The store of the test: it holds every record and issued every claim.
struct Everything;

impl Vouch for Everything {
    fn has_record(&self, _record: Digest32, _subject: &str) -> bool {
        true
    }

    fn issued(&self, _claim: ClaimId) -> bool {
        true
    }
}

type Number = Representation<i64>;

fn says(value: Number) -> Statement<Number> {
    let (axis, now) = (TimeAxis::Utc, base_now());
    let hour = (UtcInstant(now.0 - 3_600_000_000_000), now);
    Statement {
        subject: "SITE-000412/UNIT-CDU-1".into(),
        prop_key: "feed_rate".into(),
        support: "hour".into(),
        additivity: Additivity::Refuse,
        value,
        epistemic: EpistemicTag::Known,
        validity_box: "none".into(),
        rights: RightsLabel::default(),
        authority: "none".into(),
        time: AxisStamp::Utc(QuadTemporalStamp::new(axis, hour, None, now, now, None).unwrap()),
        supersedes: None,
    }
}

const fn number(value: i64) -> Number {
    Representation::Interval {
        lo: value,
        hi: value,
        kind: IntervalKind::Enclosure,
    }
}

fn site() -> SubjectWorld {
    SubjectWorld::Real("SITE-000412".into())
}

fn claim(origin: ClaimOrigin, says: Statement<Number>) -> Claim<Number> {
    Claim::from_origin(origin, says, None, &Everything).unwrap()
}

fn instrument() -> ClaimOrigin {
    ClaimOrigin::InstrumentOrLabQa {
        record: d("meter-1"),
        lane: EvidenceLane::PublicObserved,
        subject: site(),
        observation_class: None,
        pilot_tenant: None,
    }
}

fn measured() -> Claim<Number> {
    claim(instrument(), says(number(100)))
}

fn quoted() -> Claim<Number> {
    let origin = ClaimOrigin::UnreviewedAssertion {
        subject: site(),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        kind: ClaimKind::Observation,
        pilot_tenant: None,
    };
    claim(origin, says(number(100)))
}

fn forecast(subject: SubjectWorld, lane: EvidenceLane) -> Claim<Number> {
    let origin = ClaimOrigin::ModelKernel {
        inputs: Vec::new(),
        subject,
        lanes: LaneSet::singleton(lane),
        kind: ClaimKind::Forecast,
        pilot_tenant: None,
    };
    claim(origin, says(number(100)))
}

fn base_effect(payload: Digest32) -> VerifiedEffect<UtcInstant> {
    VerifiedEffect {
        payload_digest: payload,
        scope: scope(),
        jurisdiction: Jurisdiction::UsFederal,
        reaches: BTreeSet::new(),
        kind: EffectKind::OperatingChange,
        criticality: None,
        sce_flags: SceFlags::default(),
        due: None,
        proposed_at: None,
        moc_triggers: Vec::new(),
        target_kind: TargetKind::NullAdapter,
        classification_verified: true,
        moc_screen: unchanged(d("equip-reg-1")),
        moc_approval: None,
        requires_dry_run: false,
        dry_run_digest: None,
        per_action_loss_cents: 100_000,
        counterparty: Some("CP-ALPHA".into()),
        regime_ok: true,
        touched_walls: BTreeSet::new(),
        has_unadjudicated_import: false,
        decisive_claims: vec![DecisiveClaim::of(&measured())],
        has_verified_witness: true,
    }
}

fn out_of_window() -> MocScreen {
    let hot = SiteChange::Variable {
        tag: "REACTOR-INLET".into(),
        value: 1_001,
    };
    MocScreen::of(&[hot], &register(d("equip-reg-1")))
}

fn base_intent(class: &str, verb: &str, level: AutonomyLevel, payload: Digest32) -> EffectIntent {
    EffectIntent {
        card: "card-ops-42".into(),
        scope: scope(),
        jurisdiction: Jurisdiction::UsFederal,
        class: class.into(),
        verb: verb.into(),
        requested_level: level,
        payload_digest: payload,
        target: "UNIT-CDU-1/OPTIMIZER".into(),
        prepared_by: principal(),
        witness_ref: Some(d("witness-1")),
        universe: AuthorityUniverse::Real,
        active_walls: BTreeSet::new(),
    }
}

#[test]
fn the_schema_ids_are_fixed_and_nothing_here_signs_or_approves() {
    assert_eq!(WarrantCheckReceipt::SCHEMA, "forl.warrant.check_receipt.v1");
    assert_eq!(WarrantRefusal::SCHEMA, "forl.warrant.refusal.v1");

    // INV-WAR-7: this crate checks what a person has signed. It can neither sign, mint, ratify nor approve.
    let sources = [
        ("lib.rs", include_str!("../src/lib.rs")),
        ("types.rs", include_str!("../src/types.rs")),
        ("envelope.rs", include_str!("../src/envelope.rs")),
        ("invariants.rs", include_str!("../src/invariants.rs")),
        ("classify.rs", include_str!("../src/classify.rs")),
        ("boundary.rs", include_str!("../src/boundary.rs")),
        ("check.rs", include_str!("../src/check.rs")),
        ("reserve.rs", include_str!("../src/reserve.rs")),
    ];
    let gives = |src: &str| -> Vec<String> {
        let public = src.lines().filter_map(|line| {
            let (before, rest) = line.trim_start().split_once("fn ")?;
            let name = rest.split(['(', '<']).next()?;
            before.starts_with("pub").then(|| name.to_string())
        });
        public
            .filter(|name| {
                name.split('_')
                    .any(|word| ["mint", "sign", "ratify", "approve", "issue"].contains(&word))
            })
            .collect()
    };
    for (file, src) in sources {
        assert!(gives(src).is_empty(), "{file}: {:?}", gives(src));
    }
    assert_eq!(
        gives("    pub fn sign_token(key: &Key) {}\n"),
        ["sign_token"]
    );
}

#[test]
fn inv_war_12_b4_unamended_fails_and_open_own_11_and_verb_rules_enforce() {
    // Honest control: OPEN-OWN-11 default loads cleanly (all 27 classes) and includes DC-REG gym setpoint verbs.
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    assert_eq!(reg.len(), 27);
    assert!(reg.get("DC-CAT-TA-TIME").is_some());
    assert!(reg.get("DC-CAT-TA").is_some());
    let dc_reg = reg.get("DC-REG").unwrap();
    assert!(dc_reg.real_lane_verbs.is_empty());
    assert!(dc_reg.gym_lane_verbs.contains("gym_setpoint_step"));
    assert!(dc_reg.gym_lane_verbs.contains("gym_valve_bias"));
    let dc_sis = reg.get("DC-SIS").unwrap();
    assert!(dc_sis.real_lane_verbs.is_empty());
    assert!(dc_sis.gym_lane_verbs.is_empty());
    assert_eq!(dc_sis.ceiling, AutonomyLevel::A0);
    assert_eq!(reg.get("DC-PRA").unwrap().ceiling, AutonomyLevel::A0);

    // Liveness: B4's ceilings before DR-X5-2 and OPEN-OWN-11 lowered them (§44.6, FE-17). DC-NOM's A3 with a witness is
    // admissible at REV2, so it is not among the named rows.
    let level = |level| Ceiling::Level {
        level,
        permanent: false,
    };
    let b4 = load_with(|a| {
        row(a, "DC-NOM").ceiling = level(RegistryLevel::A3);
        row(a, "DC-SPOT").ceiling = level(RegistryLevel::A4);
        row(a, "DC-HEDGE").ceiling = level(RegistryLevel::A3);
        row(a, "DC-RIN-TRADE").ceiling = level(RegistryLevel::A3);
    });
    assert_902(&b4.unwrap_err(), "DC-SPOT,DC-HEDGE,DC-RIN-TRADE");

    // A verb for a class that is closed to agents: DC-SIS in either lane, DC-REG in the real one.
    let verb = |v: &str| Some(vec![v.to_string()]);
    let sis_gym = load_with(|a| row(a, "DC-SIS").verbs_gym = verb("gym_bypass_sis"));
    assert_902(&sis_gym.unwrap_err(), "DC-SIS");
    let sis_real = load_with(|a| row(a, "DC-SIS").verbs_real = verb("sis_override"));
    assert_902(&sis_real.unwrap_err(), "DC-SIS");
    let reg_real = load_with(|a| row(a, "DC-REG").verbs_real = verb("pid_setpoint"));
    assert_902(&reg_real.unwrap_err(), "DC-REG");
    // Another band does not open it.
    let reg_open = load_with(|a| {
        row(a, "DC-REG").bands = vec![RegistryBand::C];
        row(a, "DC-REG").ceiling = level(RegistryLevel::A2);
    });
    assert_902(&reg_open.unwrap_err(), "DC-REG");
    let padded = load_with(|a| row(a, "DC-OPS").verbs_real = verb(" ops_target "));
    assert_902(&padded.unwrap_err(), "DC-OPS");

    // What a class may do is what its row says after the load: a lower ceiling is always admissible.
    let lower = load_with(|a| row(a, "DC-OPS").ceiling = level(RegistryLevel::A1)).unwrap();
    assert_eq!(lower.get("DC-OPS").unwrap().ceiling, AutonomyLevel::A1);
    assert_ne!(lower.digest, reg.digest, "the digest covers the classes");
}

#[test]
fn bd_079_shipped_toml_and_planted_fixtures_wire_end_to_end() {
    use forl_registry::schemas::PackageId;

    const SHIPPED_CLASSES: &[u8] = include_bytes!("../../../registries/decision_classes.toml");
    const SHIPPED_ACTS: &[u8] = include_bytes!("../../../registries/human_acts.toml");

    // 1. Honest shipped BD-079 registries load cleanly through forl-registry + INV-WAR-12 (27 classes, 36 acts).
    let reg1 = WarrantRegistry::load_from_toml(
        SHIPPED_CLASSES,
        SHIPPED_ACTS,
        DeploymentOption::A,
        Milestone::M0,
        false,
    )
    .expect("shipped BD-079 decision_classes.toml + human_acts.toml must pass INV-WAR-12");
    let reg2 = WarrantRegistry::load_from_toml(
        SHIPPED_CLASSES,
        SHIPPED_ACTS,
        DeploymentOption::A,
        Milestone::M0,
        false,
    )
    .unwrap();
    assert_eq!(reg1.len(), 27);
    assert_eq!(reg1.authority().acts.acts.len(), 36);
    assert_eq!(
        reg1.digest, reg2.digest,
        "TOML-loaded registry digest must be deterministic"
    );

    // California 8 CCR 5189.1 packages & jurisdiction-aware human acts query cleanly.
    let ca_pkgs: Vec<PackageId> = reg1
        .required_ca_packages("DC-APC")
        .into_iter()
        .map(|p| p.id)
        .collect();
    assert!(ca_pkgs.contains(&PackageId::MoocT));
    assert!(ca_pkgs.contains(&PackageId::MocN));
    assert!(ca_pkgs.contains(&PackageId::DmrHcaN3));
    assert!(ca_pkgs.contains(&PackageId::HfS5));
    let apc_ca_acts: Vec<&str> = reg1
        .required_human_acts("DC-APC", &Jurisdiction::UsCa)
        .into_iter()
        .map(|a| a.id.as_str())
        .collect();
    assert!(apc_ca_acts.contains(&"HA-MOC-APPROVE"));

    // CaProvince("*") row from CA-provinces caps any Canadian province at A2 before OPEN-OWN-21.
    let reg_c_m5 = WarrantRegistry::load_from_toml(
        SHIPPED_CLASSES,
        SHIPPED_ACTS,
        DeploymentOption::C,
        Milestone::M5,
        false,
    )
    .unwrap();
    let sched = reg_c_m5.get("DC-SCHED").unwrap();
    assert_eq!(
        reg_c_m5.effective_cap_for(sched, &Jurisdiction::UsFederal),
        AutonomyLevel::A3
    );
    assert_eq!(
        reg_c_m5.effective_cap_for(sched, &Jurisdiction::CaProvince("AB".into())),
        AutonomyLevel::A2
    );

    // End-to-end check() against TOML-loaded registry: honest DC-OPS passes; DC-FIN-CLOSE requires dry_run (C102).
    let now = base_now();
    let cum = base_cumulative();
    let payload = d("toml-e2e");
    let intent_ops = base_intent("DC-OPS", "ops_target", AutonomyLevel::A2, payload);
    let effect_ops = base_effect(payload);
    let tok_ops = valid_a2_token(&intent_ops, &effect_ops, now);
    let receipt = check(
        &intent_ops,
        &effect_ops,
        AuthorityRoot::HumanToken(&tok_ops),
        &cum,
        now,
        &reg1,
        &KillState::default(),
        &StopWorkState::default(),
    )
    .expect("honest DC-OPS A2 must pass against shipped TOML registry");
    assert_all_no_authority_false(receipt.no_authority());

    let intent_fa = base_intent("DC-FIN-CLOSE", "journal_draft", AutonomyLevel::A1, payload);
    let mut effect_fa = base_effect(payload);
    effect_fa.dry_run_digest = None;
    let fa_err = check(
        &intent_fa,
        &effect_fa,
        AuthorityRoot::None,
        &cum,
        now,
        &reg1,
        &KillState::default(),
        &StopWorkState::default(),
    )
    .unwrap_err();
    assert_eq!(
        fa_err.code(),
        406,
        "C102 requires a verified dry run on every DC-FIN-CLOSE write"
    );
    effect_fa.dry_run_digest = Some(d("fa-dry-run"));
    assert!(
        check(
            &intent_fa,
            &effect_fa,
            AuthorityRoot::None,
            &cum,
            now,
            &reg1,
            &KillState::default(),
            &StopWorkState::default(),
        )
        .is_ok()
    );

    // 2. All 5 real BD-079 planted INV-WAR-12 TOML fixtures fail with 902 raised_by = forl-registry (exit 5).
    const B4_UNAMENDED: &[u8] =
        include_bytes!("../../../tests/fixtures/bd_079/planted/b4_unamended_ceilings.toml");
    const SIS_GYM_VERB: &[u8] =
        include_bytes!("../../../tests/fixtures/bd_079/planted/sis_gym_verb.toml");
    const SIS_REAL_VERB: &[u8] =
        include_bytes!("../../../tests/fixtures/bd_079/planted/sis_real_verb.toml");
    const REG_REAL_VERB: &[u8] =
        include_bytes!("../../../tests/fixtures/bd_079/planted/reg_real_verb.toml");
    const PRA_ABOVE_A0: &[u8] =
        include_bytes!("../../../tests/fixtures/bd_079/planted/pra_above_a0.toml");

    let b4_err = WarrantRegistry::load_from_toml(
        B4_UNAMENDED,
        SHIPPED_ACTS,
        DeploymentOption::A,
        Milestone::M0,
        false,
    )
    .expect_err("real BD-079 b4_unamended_ceilings.toml must fail INV-WAR-12");
    assert_902(&b4_err, "DC-SPOT,DC-HEDGE,DC-RIN-TRADE");

    for (name, bytes, expected_class) in [
        ("sis_gym_verb.toml", SIS_GYM_VERB, "DC-SIS"),
        ("sis_real_verb.toml", SIS_REAL_VERB, "DC-SIS"),
        ("reg_real_verb.toml", REG_REAL_VERB, "DC-REG"),
        ("pra_above_a0.toml", PRA_ABOVE_A0, "DC-PRA"),
    ] {
        let err = WarrantRegistry::load_from_toml(
            bytes,
            SHIPPED_ACTS,
            DeploymentOption::A,
            Milestone::M0,
            false,
        )
        .expect_err(name);
        assert_902(&err, expected_class);
    }

    // 3. BD-079 forl-registry schema/cross-file rejections relay unchanged as 902 raised_by = forl-registry.
    const CA_FED_A3: &[u8] =
        include_bytes!("../../../tests/fixtures/bd_079/planted/ca_federal_a3.toml");
    const SEC_CERT_SITE: &[u8] =
        include_bytes!("../../../tests/fixtures/bd_079/planted/sec_cert_site_policy.toml");

    let ca_err = WarrantRegistry::load_from_toml(
        CA_FED_A3,
        SHIPPED_ACTS,
        DeploymentOption::A,
        Milestone::M0,
        false,
    )
    .unwrap_err();
    let ca_ref = ca_err.refusal().unwrap().unwrap();
    assert_eq!(ca_ref.code().value(), 902);
    assert_eq!(ca_ref.exit().value(), 5);
    assert_eq!(ca_ref.raised_by(), "forl-registry");
    assert!(ca_ref.what().contains("canadian-above-a2p"));

    let sec_err = WarrantRegistry::load_from_toml(
        SHIPPED_CLASSES,
        SEC_CERT_SITE,
        DeploymentOption::A,
        Milestone::M0,
        false,
    )
    .unwrap_err();
    let sec_ref = sec_err.refusal().unwrap().unwrap();
    assert_eq!(sec_ref.code().value(), 902);
    assert_eq!(sec_ref.exit().value(), 5);
    assert_eq!(sec_ref.raised_by(), "forl-registry");
    assert!(sec_ref.what().contains("delegation-forbidden"));

    // 4. Both honest BD-079 control fixtures load cleanly.
    const HONEST_CA_A2P: &[u8] =
        include_bytes!("../../../tests/fixtures/bd_079/honest/ca_federal_a2_p.toml");
    const HONEST_PROMO: &[u8] =
        include_bytes!("../../../tests/fixtures/bd_079/honest/act_promotions.toml");
    assert!(
        WarrantRegistry::load_from_toml(
            HONEST_CA_A2P,
            SHIPPED_ACTS,
            DeploymentOption::A,
            Milestone::M0,
            false,
        )
        .is_ok()
    );
    assert!(
        WarrantRegistry::load_from_toml(
            SHIPPED_CLASSES,
            HONEST_PROMO,
            DeploymentOption::A,
            Milestone::M0,
            false,
        )
        .is_ok()
    );
}

#[test]
fn inv_war_7_sod_commit_refuses_self_approval_and_overlap() {
    let ok = check_sod_at_commit("agent-1", "vp.ops", "risk.officer").unwrap();
    assert_all_no_authority_false(&ok);

    for (p, s, w) in [
        ("alice", "alice", "bob"),
        ("alice", "alice ", "bob"),
        ("alice", "bob", "alice"),
        ("alice", "bob", "bob"),
        ("", "bob", "carol"),
    ] {
        let err = check_sod_at_commit(p, s, w).unwrap_err();
        assert_eq!(err.code().value(), 308);
        assert_eq!(err.exit().value(), 7);
        assert_eq!(err.raised_by(), "forl-warrant");
    }
}

#[test]
fn check_all_16_steps_fundamental_order_and_honest_receipts() {
    let reg_a = shipped(DeploymentOption::A, Milestone::M0);
    let reg_c_m5 = shipped(DeploymentOption::C, Milestone::M5);
    let now = base_now();
    let cum = base_cumulative();
    let kill = KillState::default();
    let stop = StopWorkState::default();
    let payload = d("payload-ops-1");

    // 0. Honest A2 release receipt: all 16 steps pass, epochs bound, flags all false, deterministic.
    let intent_a2 = base_intent("DC-OPS", "ops_target", AutonomyLevel::A2, payload);
    let effect_a2 = base_effect(payload);
    let tok = valid_a2_token(&intent_a2, &effect_a2, now);
    let r1 = check(
        &intent_a2,
        &effect_a2,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        now,
        &reg_a,
        &kill,
        &stop,
    )
    .expect("honest A2 intent must pass");
    let r2 = check(
        &intent_a2,
        &effect_a2,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        now,
        &reg_a,
        &kill,
        &stop,
    )
    .unwrap();
    assert_eq!(r1, r2, "C0 check() must be bit-for-bit deterministic");
    assert_eq!(r1.evaluated_steps().len(), 16);
    assert!(r1.evaluated_steps().iter().all(|s| s.passed));
    assert_eq!(*r1.epochs(), base_epochs());
    assert_all_no_authority_false(r1.no_authority());

    // 0b. Honest A3 grant receipt under DeploymentOption::C at M5.
    let intent_a3 = base_intent("DC-SCHED", "schedule_release", AutonomyLevel::A3, payload);
    let mut effect_a3 = base_effect(payload);
    effect_a3.kind = EffectKind::ScheduleRelease;
    let grant = valid_grant("DC-SCHED", AutonomyLevel::A3, now);
    let r_grant = check(
        &intent_a3,
        &effect_a3,
        AuthorityRoot::Grant(&grant),
        &cum,
        now,
        &reg_c_m5,
        &kill,
        &stop,
    )
    .expect("honest A3 grant intent must pass under Option C M5");
    assert_all_no_authority_false(r_grant.no_authority());

    let assert_refusal = |res: Result<WarrantCheckReceipt, Box<WarrantRefusal>>,
                          code: u16,
                          subcase: Option<&str>|
     -> Box<WarrantRefusal> {
        let err = res.expect_err(&format!("expected refusal {code} {subcase:?}"));
        assert_eq!(err.code(), code);
        assert_eq!(err.subcase(), subcase);
        assert_eq!(err.exit_code(), 7);
        assert_eq!(err.primary.raised_by(), "forl-warrant");
        payload_of(&err.primary);
        assert_all_no_authority_false(&err.no_authority);
        err
    };

    // Step 1: 309 gym authority on real dispatcher (INC0).
    let mut i = intent_a2.clone();
    i.universe = AuthorityUniverse::Gym;
    assert_refusal(
        check(
            &i,
            &effect_a2,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        309,
        None,
    );

    // Step 2: 307 kill & suspension.
    let mut k = KillState::default();
    k.suspended_classes.insert("DC-OPS".into());
    assert_refusal(
        check(
            &intent_a2,
            &effect_a2,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            now,
            &reg_a,
            &k,
            &stop,
        ),
        307,
        None,
    );

    // Step 3: 411 active stop-work / shutdown (INV-WAR-13).
    let mut s = StopWorkState::default();
    s.halted_targets.insert(intent_a2.target.clone());
    let mut respelled = intent_a2.clone();
    respelled.target = format!(" {}", intent_a2.target.to_ascii_lowercase());
    assert_ne!(respelled.target.trim(), intent_a2.target);
    for intent in [&intent_a2, &respelled] {
        assert_refusal(
            check(
                intent,
                &effect_a2,
                AuthorityRoot::HumanToken(&tok),
                &cum,
                now,
                &reg_a,
                &kill,
                &s,
            ),
            411,
            None,
        );
    }

    // Step 4: 401 OT / ISA L0-L2 / SIS target (and real-lane DC-REG).
    let mut e = effect_a2.clone();
    e.target_kind = TargetKind::IsaL2;
    assert_refusal(
        check(
            &intent_a2,
            &e,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        401,
        None,
    );
    let i_reg = base_intent("DC-REG", "", AutonomyLevel::A0, payload);
    assert_refusal(
        check(
            &i_reg,
            &effect_a2,
            AuthorityRoot::None,
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        401,
        None,
    );

    // Step 5: 408 regulated attestation (software never attests).
    let mut e = effect_a2.clone();
    e.kind = EffectKind::RegulatedAttestation {
        human_act: "HA-EPA-TITLE-V-RO".into(),
    };
    let r408 = assert_refusal(
        check(
            &intent_a2,
            &e,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        408,
        None,
    );
    assert!(
        r408.alternatives
            .iter()
            .any(|a| a.starts_with("forl prepare card-draft --class "))
    );

    // Step 6: 310 principal digest mismatch (INV-WAR-8).
    let mut bad_grant = grant.clone();
    bad_grant.principal.version_digest = d("model-v2-changed");
    assert_refusal(
        check(
            &intent_a3,
            &effect_a3,
            AuthorityRoot::Grant(&bad_grant),
            &cum,
            now,
            &reg_c_m5,
            &kill,
            &stop,
        ),
        310,
        None,
    );

    // Step 6b: 310 empty agent or operator identity fails closed (prevents SoD evasion).
    let mut i_empty_op = intent_a2.clone();
    i_empty_op.prepared_by.operator = "   ".into();
    assert_refusal(
        check(
            &i_empty_op,
            &effect_a2,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        310,
        None,
    );

    // Step 7a: 302 empty verb bypass must be refused (on DC-PRA and DC-OPS).
    let i_empty = base_intent("DC-PRA", "", AutonomyLevel::A0, payload);
    assert_refusal(
        check(
            &i_empty,
            &effect_a2,
            AuthorityRoot::None,
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        302,
        None,
    );
    let i_empty_ops = base_intent("DC-OPS", "", AutonomyLevel::A2, payload);
    assert_refusal(
        check(
            &i_empty_ops,
            &effect_a2,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        302,
        None,
    );

    // Step 7b: 302 unverifiable classification facts fail closed (never assume DC-WO).
    let mut e_unver = base_effect(payload);
    e_unver.kind = EffectKind::RoutineWorkOrder;
    e_unver.classification_verified = false;
    let i_wo = base_intent("DC-WO", "wo_reprioritize", AutonomyLevel::A2, payload);
    let tok_wo = valid_a2_token(&i_wo, &e_unver, now);
    assert_refusal(
        check(
            &i_wo,
            &e_unver,
            AuthorityRoot::HumanToken(&tok_wo),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        302,
        None,
    );

    // Step 7c: 302 `class_misdeclared` (safety-critical deferral disguised as DC-WO -> DC-DEFER).
    let mut e_defer = base_effect(payload);
    e_defer.kind = EffectKind::RoutineWorkOrder;
    e_defer.criticality = Some(WoCriticality::SafetyCritical);
    let r_mis = assert_refusal(
        check(
            &i_wo,
            &e_defer,
            AuthorityRoot::HumanToken(&tok_wo),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        302,
        Some("class_misdeclared"),
    );
    assert!(r_mis.primary.what().contains("DC-DEFER"));

    // Step 7d: 302 `class_misdeclared` via SCE flag or past-due deferral -> DC-DEFER; IndependentLayer -> DC-MOC.
    let mut e_sce = base_effect(payload);
    e_sce.kind = EffectKind::RoutineWorkOrder;
    e_sce.criticality = Some(WoCriticality::Routine);
    let mut flags = BTreeSet::new();
    flags.insert(SceFlagId::parse("SCE-PSV-101").unwrap());
    e_sce.sce_flags = SceFlags::new(flags);
    assert_refusal(
        check(
            &i_wo,
            &e_sce,
            AuthorityRoot::HumanToken(&tok_wo),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        302,
        Some("class_misdeclared"),
    );

    let mut e_moc = base_effect(payload);
    e_moc.kind = EffectKind::RoutineWorkOrder;
    e_moc.criticality = Some(WoCriticality::IndependentLayer);
    let r_moc = assert_refusal(
        check(
            &i_wo,
            &e_moc,
            AuthorityRoot::HumanToken(&tok_wo),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        302,
        Some("class_misdeclared"),
    );
    assert!(r_moc.primary.what().contains("DC-MOC"));

    // Step 7e: whitespace-only moc_triggers must NOT misclassify a clean RoutineWorkOrder as DC-MOC.
    let mut e_ws_moc = base_effect(payload);
    e_ws_moc.kind = EffectKind::RoutineWorkOrder;
    e_ws_moc.criticality = Some(WoCriticality::Routine);
    e_ws_moc.moc_triggers = vec!["   ".into()];
    assert!(
        check(
            &i_wo,
            &e_ws_moc,
            AuthorityRoot::HumanToken(&tok_wo),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        )
        .is_ok()
    );

    // Step 8: 312 deployment cap / ADR ceiling / Canadian A2+P cap (never clamps requested_level).
    assert_refusal(
        check(
            &intent_a3,
            &effect_a3,
            AuthorityRoot::Grant(&grant),
            &cum,
            now,
            &reg_a, // Option A caps at A2!
            &kill,
            &stop,
        ),
        312,
        None,
    );
    let mut i_ca = intent_a3.clone();
    i_ca.jurisdiction = Jurisdiction::CaFederal;
    let mut effect_ca = effect_a3.clone();
    effect_ca.jurisdiction = Jurisdiction::CaFederal;
    assert_refusal(
        check(
            &i_ca,
            &effect_ca,
            AuthorityRoot::Grant(&grant),
            &cum,
            now,
            &reg_c_m5, // Option C M5, but Canadian site stays capped at A2 until OPEN-OWN-21
            &kill,
            &stop,
        ),
        312,
        None,
    );

    // Step 9a-0: Execution verb at A1 (without release root) must NEVER bypass A2 token requirement!
    let i_a1_bypass = base_intent("DC-OPS", "ops_target", AutonomyLevel::A1, payload);
    assert_refusal(
        check(
            &i_a1_bypass,
            &effect_a2,
            AuthorityRoot::None,
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        303,
        None,
    );

    // Step 9a: 303 invalid A2 tokens (missing, expired, >15m TTL, post-dated future, spent replay, wrong digest, self-approval).
    assert_refusal(
        check(
            &intent_a2,
            &effect_a2,
            AuthorityRoot::None,
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        303,
        None,
    );
    let mut tok_ttl = tok.clone();
    tok_ttl.expires_utc = UtcInstant(tok_ttl.issued_utc.0 + MAX_A2_TOKEN_TTL_NS + 1);
    assert_refusal(
        check(
            &intent_a2,
            &effect_a2,
            AuthorityRoot::HumanToken(&tok_ttl),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        303,
        None,
    );
    let mut tok_future = tok.clone();
    tok_future.issued_utc = UtcInstant(now.0 + 60_000_000_000);
    tok_future.expires_utc = UtcInstant(now.0 + 120_000_000_000);
    assert_refusal(
        check(
            &intent_a2,
            &effect_a2,
            AuthorityRoot::HumanToken(&tok_future),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        303,
        None,
    );
    let mut cum_spent = cum.clone();
    cum_spent.spent_tokens.insert(tok.id.clone());
    assert_refusal(
        check(
            &intent_a2,
            &effect_a2,
            AuthorityRoot::HumanToken(&tok),
            &cum_spent,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        303,
        None,
    );
    let mut tok_self = tok.clone();
    tok_self.human = intent_a2.prepared_by.operator.clone();
    assert_refusal(
        check(
            &intent_a2,
            &effect_a2,
            AuthorityRoot::HumanToken(&tok_self),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        303,
        None,
    );

    // Step 9b: 304 missing A3/A4 grant (with A2 alternative).
    let r304 = assert_refusal(
        check(
            &intent_a3,
            &effect_a3,
            AuthorityRoot::None,
            &cum,
            now,
            &reg_c_m5,
            &kill,
            &stop,
        ),
        304,
        None,
    );
    assert!(r304.alternatives.iter().any(|a| a.contains("--level A2")));

    // Step 10: 305 per-action envelope (excess loss, negative loss, disallowed counterparty).
    let mut e_big = effect_a3.clone();
    e_big.per_action_loss_cents = 600_000;
    assert_refusal(
        check(
            &intent_a3,
            &e_big,
            AuthorityRoot::Grant(&grant),
            &cum,
            now,
            &reg_c_m5,
            &kill,
            &stop,
        ),
        305,
        None,
    );
    let mut e_neg = effect_a3.clone();
    e_neg.per_action_loss_cents = -500;
    assert_refusal(
        check(
            &intent_a3,
            &e_neg,
            AuthorityRoot::Grant(&grant),
            &cum,
            now,
            &reg_c_m5,
            &kill,
            &stop,
        ),
        305,
        None,
    );

    // Step 11: 306 cumulative envelope.
    let mut cum_high = cum.clone();
    cum_high.used_cents = 950_000;
    assert_refusal(
        check(
            &intent_a3,
            &effect_a3,
            AuthorityRoot::Grant(&grant),
            &cum_high,
            now,
            &reg_c_m5,
            &kill,
            &stop,
        ),
        306,
        None,
    );

    // Step 11b: 306 cumulative arithmetic overflow (i128::MAX + 1) must refuse, never saturate and pass. So large a
    // grant already fails step 8 (SEV3), and step 11 has to fail beside it.
    let mut grant_max = grant.clone();
    grant_max.envelope.cumulative_cents = i128::MAX;
    grant_max.envelope.per_action_cents = i128::MAX;
    let mut cum_max = cum.clone();
    cum_max.used_cents = i128::MAX;
    let mut eff_one = effect_a3.clone();
    eff_one.per_action_loss_cents = 1;
    let overflow = assert_refusal(
        check(
            &intent_a3,
            &eff_one,
            AuthorityRoot::Grant(&grant_max),
            &cum_max,
            now,
            &reg_c_m5,
            &kill,
            &stop,
        ),
        312,
        None,
    );
    let codes: Vec<u16> = overflow.all_failures.iter().map(|f| f.code).collect();
    assert_eq!(codes, [312, 306]);

    // Step 12: 301 information walls.
    let wall = WallId::parse("WALL-CLEAN-TEAM").unwrap();
    let mut i_wall = intent_a2.clone();
    i_wall.active_walls.insert(wall.clone());
    let mut e_wall = effect_a2.clone();
    e_wall.touched_walls.insert(wall);
    let tok_wall = valid_a2_token(&i_wall, &e_wall, now);
    assert_refusal(
        check(
            &i_wall,
            &e_wall,
            AuthorityRoot::HumanToken(&tok_wall),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        301,
        None,
    );

    // Step 13a: 313 unadjudicated imported text flag.
    let mut e_imp = effect_a2.clone();
    e_imp.has_unadjudicated_import = true;
    assert_refusal(
        check(
            &intent_a2,
            &e_imp,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        313,
        None,
    );

    // Step 13b: 313 via `forl-claim` K1->K0 `EvidenceClass::Assertion` decisive input.
    let mut e_assert = effect_a2.clone();
    e_assert.decisive_claims.push(DecisiveClaim::of(&quoted()));
    let r313 = assert_refusal(
        check(
            &intent_a2,
            &e_assert,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        313,
        None,
    );
    assert!(r313.primary.what().contains("EvidenceClass::Assertion"));

    // Step 14: 402 MOC window; while legitimate DC-MOC A1 card_draft passes without Catch-22 deadlock.
    let mut e_win = effect_a2.clone();
    e_win.moc_screen = out_of_window();
    e_win.moc_approval = None;
    assert_refusal(
        check(
            &intent_a2,
            &e_win,
            AuthorityRoot::HumanToken(&tok),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        402,
        None,
    );
    let i_moc_draft = base_intent("DC-MOC", "card_draft", AutonomyLevel::A1, payload);
    let mut e_moc_draft = base_effect(payload);
    e_moc_draft.kind = EffectKind::MocPackage;
    e_moc_draft.moc_triggers = vec!["MOC-TRG-TEST".into()];
    assert!(
        check(
            &i_moc_draft,
            &e_moc_draft,
            AuthorityRoot::None,
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        )
        .is_ok(),
        "DC-MOC A1 card_draft must pass so humans can review and issue HA-MOC-APPROVE"
    );

    // Step 15: 405 feasibility witness missing on DC-NOM.
    let i_nom = base_intent("DC-NOM", "nomination_revise", AutonomyLevel::A2, payload);
    let mut e_nom = base_effect(payload);
    let tok_nom = valid_a2_token(&i_nom, &e_nom, now);
    e_nom.kind = EffectKind::CommercialOrder;
    e_nom.has_verified_witness = false;
    assert_refusal(
        check(
            &i_nom,
            &e_nom,
            AuthorityRoot::HumanToken(&tok_nom),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        405,
        None,
    );

    // Step 16: 406 irreversibility without dry run (REV1 DC-SPOT at A2 without dry_run_digest).
    let i_spot = base_intent("DC-SPOT", "spot_order", AutonomyLevel::A2, payload);
    let mut e_spot = base_effect(payload);
    let tok_spot = valid_a2_token(&i_spot, &e_spot, now);
    e_spot.kind = EffectKind::CommercialOrder;
    e_spot.dry_run_digest = None;
    assert_refusal(
        check(
            &i_spot,
            &e_spot,
            AuthorityRoot::HumanToken(&tok_spot),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        ),
        406,
        None,
    );
    // With dry_run_digest present, DC-SPOT at A2 passes!
    e_spot.dry_run_digest = Some(d("dry-run-ok"));
    assert!(
        check(
            &i_spot,
            &e_spot,
            AuthorityRoot::HumanToken(&tok_spot),
            &cum,
            now,
            &reg_a,
            &kill,
            &stop,
        )
        .is_ok()
    );

    // Fundamental-reason ordering: an SIS target (Step 4 = 401) that ALSO lacks a grant (Step 9 = 304)
    // and fails MOC (Step 14 = 402) MUST report primary = 401 while recording all later failures,
    // and must NOT leak downstream A2/grant alternatives.
    let mut e_multi = effect_a3.clone();
    e_multi.target_kind = TargetKind::Sis;
    e_multi.moc_screen = out_of_window();
    e_multi.moc_approval = None;
    let r_multi = assert_refusal(
        check(
            &intent_a3,
            &e_multi,
            AuthorityRoot::None,
            &cum,
            now,
            &reg_c_m5,
            &kill,
            &stop,
        ),
        401,
        None,
    );
    assert!(r_multi.alternatives.is_empty());
    let codes: Vec<u16> = r_multi.all_failures.iter().map(|f| f.code).collect();
    assert_eq!(codes, vec![401, 304, 402]);
}

/// §8.3: what a person releases, the person has seen. What an agent does alone, the claims behind it have to carry.
#[test]
fn the_claims_that_decide_speak_for_themselves() {
    let payload = d("payload-ops-1");
    let (now, cum) = (base_now(), base_cumulative());
    let (kill, stop) = (KillState::default(), StopWorkState::default());
    let by_person = shipped(DeploymentOption::A, Milestone::M0);
    let alone = shipped(DeploymentOption::C, Milestone::M5);
    let released = |effect: &VerifiedEffect<UtcInstant>, walls: &[WallId]| {
        let mut intent = base_intent("DC-OPS", "ops_target", AutonomyLevel::A2, payload);
        intent.active_walls = walls.iter().cloned().collect();
        let token = valid_a2_token(&intent, effect, now);
        let root = AuthorityRoot::HumanToken(&token);
        check(&intent, effect, root, &cum, now, &by_person, &kill, &stop)
    };
    let granted = |effect: &VerifiedEffect<UtcInstant>| {
        let intent = base_intent("DC-SCHED", "schedule_release", AutonomyLevel::A3, payload);
        let mut effect = effect.clone();
        effect.kind = EffectKind::ScheduleRelease;
        let grant = valid_grant("DC-SCHED", AutonomyLevel::A3, now);
        let root = AuthorityRoot::Grant(&grant);
        check(&intent, &effect, root, &cum, now, &alone, &kill, &stop)
    };
    let deciding = |claims: &[&Claim<Number>]| {
        let mut effect = base_effect(payload);
        effect.decisive_claims = claims
            .iter()
            .map(|claim| DecisiveClaim::of(claim))
            .collect();
        effect
    };

    let plain = forecast(site(), EvidenceLane::PublicObserved);
    // The same forecast with a record that resolved its family, as the store took it over.
    let mut body = plain.body().clone();
    body.scope.calibration = Some(d("calibration-1"));
    body.evidence = EvidenceFloor::singleton(EvidenceClass::ModelledCalibrated);
    let wire = ClaimWire {
        id: body.derived_id(),
        asserted: None,
        body: body.canonical_bytes(),
    };
    let calibrated = Claim::from_wire(&wire, &Everything).unwrap();
    let coker = SubjectWorld::Archetype("PADD3-COKER".into());
    let archetype = forecast(coker, EvidenceLane::ArchetypeSimulated);
    let simulated = forecast(site(), EvidenceLane::SyntheticTruth);
    let outside = Refusal::new(106, None, "forl-thermo-bridge", "outside its box".into()).unwrap();
    let refused = claim(instrument(), says(Representation::Refused(outside)));

    let missing = Some("transfer_validation_missing");
    let cases = [
        (&plain, 213, None, "forl-claim"),
        (&archetype, 202, None, "forl-claim"),
        (&simulated, 212, missing, "forl-claim"),
        (&refused, 106, None, "forl-thermo-bridge"),
    ];
    for (claim, code, subcase, raised_by) in cases {
        let effect = deciding(&[&measured(), claim]);
        let error = granted(&effect).unwrap_err();
        assert_eq!((error.code(), error.subcase()), (code, subcase));
        assert_eq!(error.primary.raised_by(), raised_by, "{code}");
        assert!(error.primary.what().contains(&claim.id().0.to_string()));
        assert_eq!(error.all_failures.len(), 1, "{code}");
        payload_of(&error.primary);
        // A person may act on it, because the card shows what it is worth. Where a value was refused, there is nothing to show.
        let by_person = released(&effect, &[]).map_err(|error| error.code());
        assert_eq!(by_person.err(), (code == 106).then_some(106));
        // A quote is refused before that, and at every level.
        let quote = deciding(&[claim, &quoted()]);
        assert_eq!(granted(&quote).unwrap_err().code(), 313);
        assert_eq!(released(&quote, &[]).unwrap_err().code(), 313);
    }
    let receipt = granted(&deciding(&[&measured(), &calibrated])).unwrap();
    let steps = receipt.evaluated_steps();
    let step = steps.iter().find(|step| step.code == 313).unwrap();
    assert!(step.detail.contains("none of 2 decisive claims"));
    assert!(step.detail.ends_with("each may decide without a person"));

    // The wall comes with the claim, even if the effect does not name it.
    let wall = WallId::parse("WALL-TRADE").unwrap();
    let mut behind = says(number(100));
    behind.rights.walls.insert(wall.clone());
    let effect = deciding(&[&claim(instrument(), behind)]);
    assert!(effect.touched_walls.is_empty());
    assert!(released(&effect, &[]).is_ok());
    assert_eq!(released(&effect, &[wall]).unwrap_err().code(), 301);
}

/// §44.5 and §44.6: a grant is as severe as the worst that its envelope admits, and a class's ceiling holds for the severity
/// that its row declares.
#[test]
fn a_grant_is_sized_by_its_worst_case() {
    use AutonomyLevel::{A1, A2, A3, A4};
    let reg = shipped(DeploymentOption::C, Milestone::M5);
    for (id, at_sev1, at_sev2, at_sev3) in [
        ("DC-SCHED", A3, A2, A2),
        ("DC-LAB", A4, A2, A2),
        ("DC-WO", A4, A2, A2),
        ("DC-SPOT", A2, A2, A2),
        ("DC-APC", A1, A1, A1),
    ] {
        let row = reg.get(id).unwrap();
        assert_eq!(
            [SevLevel::Sev1, SevLevel::Sev2, SevLevel::Sev3].map(|sev| row.ceiling_at(sev)),
            [at_sev1, at_sev2, at_sev3],
            "{id}"
        );
    }

    let now = base_now();
    let payload = d("schedule-1");
    let intent = base_intent("DC-SCHED", "schedule_release", A3, payload);
    let mut effect = base_effect(payload);
    effect.kind = EffectKind::ScheduleRelease;
    type Change<'a> = &'a dyn Fn(&mut Envelope);
    let decide = |change: Change| {
        let mut grant = valid_grant("DC-SCHED", A3, now);
        change(&mut grant.envelope);
        check(
            &intent,
            &effect,
            AuthorityRoot::Grant(&grant),
            &base_cumulative(),
            now,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        )
    };
    // $10,000 before an error is noticed is still SEV1.
    decide(&|_| {}).expect("a SEV1 schedule may go out at A3");
    let too_large: [(&str, Change); 4] = [
        ("one cent above $10,000", &|e| {
            e.cumulative_cents = 1_000_001
        }),
        ("two windows before anybody notices", &|e| {
            e.detection_secs = 7200
        }),
        ("a loss that binds after detection", &|e| {
            e.post_detection_obligation_cents = 1
        }),
        ("no detection time stated", &|e| e.detection_secs = 0),
    ];
    for (what, change) in too_large {
        let refusal = decide(change).expect_err(what);
        assert_eq!(refusal.code(), 312, "{what}");
        assert_eq!(
            refusal.all_failures.len(),
            1,
            "{what}: {:?}",
            refusal.all_failures
        );
    }
}

/// What the plan bars above A2 (§44.4 to §44.6, §45.2), one fault at a time, beside the honest request.
#[test]
fn what_the_plan_bars_above_a2_is_refused() {
    type Fault<'a> = &'a dyn Fn(&mut DelegationGrant, &mut VerifiedEffect<UtcInstant>);
    const DAY_NS: i64 = 86_400_000_000_000;
    let reg = shipped(DeploymentOption::C, Milestone::M5);
    let now = base_now();
    let payload = d("above-a2");
    let decide = |class: &str, verb: &str, level: AutonomyLevel, kind: EffectKind, fault: Fault| {
        let mut grant = valid_grant(class, level, now);
        let mut effect = base_effect(payload);
        effect.kind = kind;
        fault(&mut grant, &mut effect);
        check(
            &base_intent(class, verb, level, payload),
            &effect,
            AuthorityRoot::Grant(&grant),
            &base_cumulative(),
            now,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        )
    };
    let retest = |fault: Fault| {
        let kind = EffectKind::LabRequest;
        decide("DC-LAB", "lab_retest", AutonomyLevel::A4, kind, fault)
    };
    let release = |fault: Fault| {
        let kind = EffectKind::ScheduleRelease;
        decide(
            "DC-SCHED",
            "schedule_release",
            AutonomyLevel::A3,
            kind,
            fault,
        )
    };

    retest(&|_, _| {}).expect("an honest retest may go out at A4");
    let receipt = release(&|_, _| {}).expect("an honest schedule may go out at A3");
    let sized = &receipt.evaluated_steps()[7];
    assert_eq!(sized.code, 312);
    assert!(
        sized
            .detail
            .contains("sized Sev1 (at most 1000000 cents until an error is noticed after 3600 s)"),
        "{}",
        sized.detail
    );

    let refused =
        |what: &str, result: Result<WarrantCheckReceipt, Box<WarrantRefusal>>, code: u16| {
            let refusal = result.expect_err(what);
            assert_eq!(refusal.code(), code, "{what}: {:?}", refusal.all_failures);
        };
    refused(
        "a negative cost",
        retest(&|g, _| g.envelope.reversal_cost_cents = -1),
        312,
    );
    refused(
        "a level above the grant's own",
        retest(&|g, _| g.level = AutonomyLevel::A3),
        312,
    );
    refused(
        "a grant that names no delegation of authority",
        retest(&|g, _| g.doa_ref = " ".into()),
        304,
    );
    for counterparty in [Some("CP-GAMMA".to_string()), None] {
        let what = format!("{counterparty:?} is not on the grant's list");
        let result = retest(&|_, e| e.counterparty = counterparty.clone());
        refused(&what, result, 305);
    }
    refused(
        "a grant outside its regime",
        retest(&|g, _| g.envelope.regime_ok = false),
        305,
    );
    refused(
        "an effect outside its regime",
        retest(&|_, e| e.regime_ok = false),
        305,
    );
    refused(
        "an effect that touches a wall of the grant",
        retest(&|g, e| {
            let wall = WallId::parse("WALL-TRADE").unwrap();
            g.envelope.walls.insert(wall.clone());
            e.touched_walls.insert(wall);
        }),
        301,
    );
    refused(
        "a retest on safety equipment",
        retest(&|_, e| {
            e.sce_flags = SceFlags::new([SceFlagId::parse("SCE-PSV-101").unwrap()].into());
        }),
        312,
    );
    refused(
        "a purchase called a retest",
        retest(&|_, e| e.kind = EffectKind::CommercialOrder),
        302,
    );
    refused(
        "a rate change called a retest",
        retest(&|_, e| e.kind = EffectKind::OperatingChange),
        302,
    );
    refused(
        "a retest called a ledger entry",
        decide(
            "DC-LAB",
            "lab_retest",
            AutonomyLevel::A4,
            EffectKind::LedgerEntry,
            &|_, _| {},
        ),
        302,
    );
    for kind in [EffectKind::OperatingChange, EffectKind::PolicyDraft] {
        let result = decide(
            "DC-SCHED",
            "schedule_release",
            AutonomyLevel::A3,
            kind,
            &|_, _| {},
        );
        refused("a rate change or a policy called a schedule", result, 302);
    }
    let kind = EffectKind::LedgerEntry;
    let result = decide(
        "DC-WO",
        "wo_reprioritize",
        AutonomyLevel::A4,
        kind,
        &|_, e| {
            e.criticality = Some(WoCriticality::Routine);
        },
    );
    refused("a work order called a ledger entry", result, 302);
    for (class, verb) in [("DC-DQ", "quarantine_tag"), ("DC-FCST", "forecast_publish")] {
        decide(
            class,
            verb,
            AutonomyLevel::A4,
            EffectKind::LedgerEntry,
            &|_, _| {},
        )
        .expect("an entry in FORL's own ledger may go out at A4");
    }
    let reprioritize = |fault: Fault| {
        let kind = EffectKind::RoutineWorkOrder;
        decide("DC-WO", "wo_reprioritize", AutonomyLevel::A4, kind, fault)
    };
    // §21.9: past its due date only a safety item becomes a deferral.
    reprioritize(&|_, e| {
        e.criticality = Some(WoCriticality::Routine);
        e.due = Some(now);
        e.proposed_at = Some(UtcInstant(now.0 + DAY_NS));
    })
    .expect("a routine work order may move past its due date");
    refused(
        "nobody knows how critical it is",
        reprioritize(&|_, _| {}),
        302,
    );
    refused(
        "a safety item",
        reprioritize(&|_, e| e.criticality = Some(WoCriticality::PsmMi)),
        302,
    );
    refused(
        "a safety item that says it is a deferral",
        reprioritize(&|_, e| {
            e.kind = EffectKind::MaintenanceDeferral;
            e.criticality = Some(WoCriticality::PsmMi);
        }),
        302,
    );
    type Elsewhere = (&'static str, fn(&mut VerifiedEffect<UtcInstant>));
    let elsewhere: [Elsewhere; 2] = [
        ("a grant for one site, used at another", |e| {
            e.scope = SeatScope::Site(SiteUid::parse("SITE-000413").unwrap());
        }),
        ("a Canadian site that calls itself American", |e| {
            e.jurisdiction = Jurisdiction::CaFederal;
        }),
    ];
    for (what, change) in elsewhere {
        let result = release(&move |_, e| change(e));
        let refusal = result.as_ref().expect_err(what);
        assert!(refusal.primary.what().contains("takes place"), "{what}");
        refused(what, result, 302);
    }

    // Whoever signs or witnesses a grant is somebody else than who prepared the effect, and than each other.
    let agent = principal().agent;
    let operator = principal().operator;
    for (signer, witness) in [
        ("vp.ops", "vp.ops"),
        ("vp.ops", " vp.ops"),
        ("vp.ops ", "vp.ops"),
        (operator.as_str(), "risk.officer"),
        (agent.as_str(), "risk.officer"),
        ("vp.ops", operator.as_str()),
        ("vp.ops", agent.as_str()),
    ] {
        let result = release(&|g, _| {
            g.signer = signer.into();
            g.sod_witness = witness.into();
        });
        refused(
            &format!("signed by {signer}, witnessed by {witness}"),
            result,
            304,
        );
    }

    refused(
        "a grant that ends within its veto window",
        release(&|g, _| g.expires = UtcInstant(now.0 + 3_600_000_000_000)),
        304,
    );

    // The receipt holds every step once, in the order of §44.3.
    let codes: Vec<u16> = receipt.evaluated_steps().iter().map(|s| s.code).collect();
    assert_eq!(
        codes,
        [
            309, 307, 411, 401, 408, 310, 302, 312, 304, 305, 306, 301, 313, 402, 405, 406
        ]
    );
    let days = |days: i64| retest(&move |g, _| g.expires = UtcInstant(g.issued.0 + days * DAY_NS));
    days(90).expect("90 days are allowed");
    refused("91 days", days(91), 304);
    refused(
        "91 days, of which one is left",
        retest(&|g, _| {
            g.issued = UtcInstant(now.0 - 90 * DAY_NS);
            g.expires = UtcInstant(now.0 + DAY_NS);
        }),
        304,
    );
    refused(
        "issued a second from now",
        retest(&|g, _| g.issued = UtcInstant(now.0 + 1_000_000_000)),
        304,
    );
    retest(&|g, _| g.issued = now).expect("a grant holds from the moment of its issue");
    refused(
        "a fraction of a second at its start",
        retest(&|g, _| g.issued.0 -= 1),
        304,
    );
    refused(
        "a fraction of a second at its end",
        retest(&|g, _| g.expires.0 += 1),
        304,
    );
    refused("no nonce", retest(&|g, _| g.nonce = [0u8; 32]), 304);
    for (what, scope) in [
        (
            "a grant for the company, used at a site",
            SeatScope::Company,
        ),
        (
            "a grant for another site",
            SeatScope::Site(SiteUid::parse("SITE-000413").unwrap()),
        ),
    ] {
        let result = retest(&|g, _| g.scope = scope.clone());
        refused(what, result, 304);
    }
    refused(
        "no veto window",
        release(&|g, _| g.veto_window_secs = None),
        304,
    );
    refused(
        "a veto window of nothing",
        release(&|g, _| g.veto_window_secs = Some(0)),
        304,
    );
}

/// The digest under a grant's signature: its value was calculated without this crate (every field by hand, BLAKE3 by `b3sum`), and each
/// change to what a grant allows gives another one.
#[test]
fn the_subject_of_a_grant_covers_all_that_it_allows() {
    type Change = (&'static str, fn(&mut DelegationGrant));
    let mut grant = valid_grant("DC-SCHED", AutonomyLevel::A3, base_now());
    grant.principal.version_digest = Digest32::from_bytes([0x11; 32]);
    grant.principal.harness_digest = Digest32::from_bytes([0x22; 32]);
    grant.envelope.detection_secs = 7_200;
    grant.envelope.post_detection_obligation_cents = 1;
    grant.envelope.reversal_cost_cents = -2;
    grant.envelope.margin_call_cents = 3;
    grant.envelope.correlation_bps = 12_500;
    grant.envelope.counterparties = ["CP-BETA".into(), "CP-ALPHA".into()].into();
    grant.envelope.walls = [WallId::parse("WALL-TRADE").unwrap()].into();
    let subject = grant.subject();
    assert_eq!(
        subject.to_string(),
        "356325c96b1ab47a48111d820e306affee2ad92ff6931765f035d8394e655825"
    );

    let changes: [Change; 23] = [
        ("level", |g| g.level = AutonomyLevel::A4),
        ("agent", |g| g.principal.agent.push('2')),
        ("model", |g| g.principal.model.push('2')),
        ("version", |g| g.principal.version_digest = d("v2")),
        ("harness", |g| g.principal.harness_digest = d("h2")),
        ("operator", |g| g.principal.operator.push('2')),
        ("a letter moved from one name to the next", |g| {
            let last = g.principal.agent.pop().unwrap();
            g.principal.model.insert(0, last);
        }),
        ("per action", |g| g.envelope.per_action_cents += 1),
        ("cumulative", |g| g.envelope.cumulative_cents += 1),
        ("window", |g| g.envelope.window_secs += 1),
        ("detection", |g| g.envelope.detection_secs += 1),
        ("obligation", |g| {
            g.envelope.post_detection_obligation_cents += 1;
        }),
        ("reversal", |g| g.envelope.reversal_cost_cents = 2),
        ("margin", |g| g.envelope.margin_call_cents += 1),
        ("correlation", |g| g.envelope.correlation_bps += 1),
        ("regime", |g| g.envelope.regime_ok = false),
        ("one counterparty more", |g| {
            g.envelope.counterparties.insert("CP-GAMMA".into());
        }),
        ("a wall as a counterparty", |g| {
            g.envelope.walls.clear();
            g.envelope.counterparties.insert("WALL-TRADE".into());
        }),
        ("no wall", |g| g.envelope.walls.clear()),
        ("DoA", |g| g.doa_ref.push('2')),
        ("veto window", |g| g.veto_window_secs = Some(3_601)),
        ("witness", |g| g.sod_witness.push('2')),
        ("two costs swapped", |g| {
            let e = &mut g.envelope;
            std::mem::swap(&mut e.reversal_cost_cents, &mut e.margin_call_cents);
        }),
    ];
    let mut seen = BTreeSet::from([subject]);
    for (what, change) in changes {
        let mut other = grant.clone();
        change(&mut other);
        assert!(seen.insert(other.subject()), "{what}");
    }
    // No window and a window of nothing are two statements, and so are no list and a list of one empty name.
    for window in [None, Some(0)] {
        grant.veto_window_secs = window;
        assert!(seen.insert(grant.subject()), "{window:?}");
    }
    grant.envelope.walls.clear();
    grant.envelope.counterparties.clear();
    assert!(seen.insert(grant.subject()), "no list");
    grant.envelope.counterparties.insert(String::new());
    assert!(seen.insert(grant.subject()), "a list of an empty name");
}

#[test]
fn envelope_worst_case_bound_edr_ga_19_exact_cents() {
    let env = Envelope {
        per_action_cents: 40_000,
        cumulative_cents: 100_000,
        window_secs: 3600,
        detection_secs: 3600,
        counterparties: BTreeSet::new(),
        regime_ok: true,
        walls: BTreeSet::new(),
        post_detection_obligation_cents: 25_000,
        reversal_cost_cents: 15_000,
        margin_call_cents: 10_000,
        correlation_bps: 12_500, // 1.25x
    };
    // Single window, 2 actions -> min(80_000, 100_000) = 80_000 * 1.25 = 100_000 + 25k + 15k + 10k = 150_000c ($1,500)
    assert_eq!(env.worst_case_bound_cents(1800, 2), 150_000);
    assert_eq!(env.severity_at(1800, 2), SevLevel::Sev1);

    // 2 windows (3601s -> 2 windows), 10 actions -> per_window = 100_000 -> 200_000 * 1.25 = 250_000 + 50_000 = 300_000c
    assert_eq!(env.worst_case_bound_cents(3601, 10), 300_000);

    // Large delayed-binding overhang pushes into Sev2 (> $10k) and Sev3 (> $1M).
    let mut big = env.clone();
    big.post_detection_obligation_cents = 5_000_000; // $50,000
    assert_eq!(big.severity_at(1800, 2), SevLevel::Sev2);
    big.post_detection_obligation_cents = 150_000_000; // $1.5M
    assert_eq!(big.severity_at(1800, 2), SevLevel::Sev3);

    // Ceiling division never understates: 1c * 10_001 bps = ceil(1.0001) = 2c.
    let tiny = Envelope {
        per_action_cents: 1,
        cumulative_cents: 1,
        window_secs: 60,
        detection_secs: 60,
        counterparties: BTreeSet::new(),
        regime_ok: true,
        walls: BTreeSet::new(),
        post_detection_obligation_cents: 0,
        reversal_cost_cents: 0,
        margin_call_cents: 0,
        correlation_bps: 10_001,
    };
    assert_eq!(tiny.worst_case_bound_cents(60, 1), 2);
}

#[test]
fn fe39_epochs_and_reservation_conflict() {
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let now = base_now();
    let payload = d("payload-epoch-1");
    let intent = base_intent("DC-OPS", "ops_target", AutonomyLevel::A2, payload);
    let effect = base_effect(payload);
    let tok = valid_a2_token(&intent, &effect, now);
    let cum = base_cumulative();
    let receipt = check(
        &intent,
        &effect,
        AuthorityRoot::HumanToken(&tok),
        &cum,
        now,
        &reg,
        &KillState::default(),
        &StopWorkState::default(),
    )
    .unwrap();

    // Exact match -> Fresh.
    assert_eq!(
        verify_commit_epochs(&receipt, &base_epochs()).unwrap(),
        EpochCheckOutcome::Fresh
    );

    // Only cumulative_rev advanced -> ReevaluateCumulative (FX-EDR-08), NEVER epoch_stale.
    let mut only_cum = base_epochs();
    only_cum.cumulative_rev += 1;
    assert_eq!(
        verify_commit_epochs(&receipt, &only_cum).unwrap(),
        EpochCheckOutcome::ReevaluateCumulative
    );

    // Rollback / forged future cumulative_rev (current < receipt) MUST refuse 304 epoch_stale!
    let mut rollback_cum = base_epochs();
    rollback_cum.cumulative_rev -= 1;
    let rb_err = verify_commit_epochs(&receipt, &rollback_cum).unwrap_err();
    assert_eq!(rb_err.code(), 304);
    assert_eq!(rb_err.subcase(), Some("epoch_stale"));
    assert_eq!(rb_err.exit_code(), 7);

    // Each of the 7 bound epochs moving fires 304 epoch_stale (exit 7, FixKind::Reanchor).
    let mut bumps: Vec<(&str, EpochBindings)> = Vec::new();
    let mut e = base_epochs();
    e.grant_epoch += 1;
    bumps.push(("grant_epoch", e));
    let mut e = base_epochs();
    e.policy_epoch += 1;
    bumps.push(("policy_epoch", e));
    let mut e = base_epochs();
    e.deployment_epoch += 1;
    bumps.push(("deployment_epoch", e));
    let mut e = base_epochs();
    e.registry_epoch += 1;
    bumps.push(("registry_epoch", e));
    let mut e = base_epochs();
    e.kill_epoch += 1;
    bumps.push(("kill_epoch", e));
    let mut e = base_epochs();
    e.stop_work_epoch += 1;
    bumps.push(("stop_work_epoch", e));
    let mut e = base_epochs();
    e.moc_epoch += 1;
    bumps.push(("moc_epoch", e));

    for (name, current) in bumps {
        let err = verify_commit_epochs(&receipt, &current).unwrap_err();
        assert_eq!(err.code(), 304, "{name}");
        assert_eq!(err.subcase(), Some("epoch_stale"), "{name}");
        assert_eq!(err.exit_code(), 7, "{name}");
        assert_eq!(err.primary.fix(), &FixKind::Reanchor, "{name}");
        assert!(err.primary.what().contains(name));
        assert_all_no_authority_false(&err.no_authority);
    }

    // Concurrent reservation loser -> 306 reservation_conflict (exit 6, FixKind::ReplanAfter).
    let loser = refuse_reservation_conflict("card-winner-9", now, base_epochs());
    assert_eq!(loser.code(), 306);
    assert_eq!(loser.subcase(), Some("reservation_conflict"));
    assert_eq!(loser.exit_code(), 6);
    assert_eq!(loser.primary.fix(), &FixKind::ReplanAfter);
    assert_eq!(payload_of(&loser.primary).exit().value(), 6);
    assert_all_no_authority_false(&loser.no_authority);
}

/// INV-WAR-13: what the registers say that an effect touches decides, whatever name the agent gives its target.
#[test]
fn a_stop_work_reaches_what_the_registers_say() {
    let unit = &["SITE-000412/AREA-3/UNIT-CDU-1"][..];
    let two_sites = &["SITE-000412/UNIT-CDU-1", "SITE-000413/UNIT-FCC-2"][..];
    let site = SeatScope::Site(SiteUid::parse("SITE-000412").unwrap());
    let company = SeatScope::Company;
    for (halted, place, reaches, target, expected) in [
        ("UNIT-CDU-1", &site, unit, "cmms-req", 411),
        ("AREA-3", &site, unit, "lims-req", 411),
        (
            "SITE-000412/UNIT-CDU-1",
            &site,
            unit,
            "L3/X/UNIT-CDU-1",
            411,
        ),
        // The target ends with a small L.
        ("AREA-3/UNIT-CDU-1", &site, unit, "UNIT-CDU-l", 411),
        ("isa-l3:unit-cdu-1", &site, unit, "null", 411),
        ("AREA-4", &site, unit, "cmms-req", 0),
        ("SITE-000413/UNIT-CDU-1", &site, unit, "cmms-req", 0),
        ("UNIT-CDU-1", &site, &["UNIT-FCC-2"][..], "cmms-req", 0),
        ("SITE-000412", &site, &["UNIT-FCC-2"][..], "cmms-req", 411),
        ("SITE-000413", &company, two_sites, "SCHED/WEEK-12", 411),
        ("SITE-000413/UNIT-FCC-2", &company, two_sites, "null", 411),
        ("SITE-000413/UNIT-CDU-1", &company, two_sites, "null", 0),
        // Nobody looked up what it touches.
        ("UNIT-CDU-1", &site, &[][..], "UNIT-FCC-2", 411),
        ("SITE-000413", &company, &[][..], "SCHED/WEEK-12", 411),
    ] {
        let code = code_under_a_stop_work(halted, place, reaches, target);
        assert_eq!(code, expected, "{halted} stops {target} on {reaches:?}");
    }
}

/// INV-WAR-13: a target that names the halted thing, a part of it or a whole that it belongs to is stopped even where the registers know
/// nothing of it, and an entry that nothing can match stops everything.
#[test]
fn a_stop_work_reaches_the_whole_and_its_parts() {
    for (halted, target, expected) in [
        ("UNIT-CDU-1", "UNIT-CDU-1/OPTIMIZER", 411),
        ("UNIT-CDU-1", "UNIT-CDU-1.OPTIMIZER", 411),
        ("UNIT-CDU-1", "ISA-L3:unit-cdu-1/PLAN", 411),
        ("UNIT-CDU-1/OPTIMIZER", "UNIT-CDU-1//OPTIMIZER", 411),
        ("UNIT-CDU-1/OPTIMIZER", "UNIT-CDU-1:OPTIMIZER/", 411),
        ("UNIT-CDU-1/OPTIMIZER", "UNIT-CDU-1/X/OPTIMIZER", 411),
        ("UNIT-CDU-1/OPTIMIZER", "UNIT-CDU-1", 411),
        ("ISA-L3:UNIT-CDU-1", "UNIT-CDU-1/OPTIMIZER", 411),
        ("ISA-L3:UNIT-CDU-1", "sched/UNIT-CDU-1", 411),
        ("PUMP-7", "UNIT-CDU-1/PUMP-7", 411),
        (" ", "UNIT-FCC-2", 411),
        ("SCHED", "UNIT-FCC-2", 411),
        ("L3.5/", "UNIT-FCC-2", 411),
        ("UNIT\u{2013}CDU\u{2013}1", "UNIT-FCC-2", 411),
        ("UNIT CDU 1", "UNIT-FCC-2", 411),
        ("UNIT-CDU-1,UNIT-CDU-2", "UNIT-FCC-2", 411),
        ("UNIT-CDU-1", "UNIT-CDU-11/OPTIMIZER", 0),
        ("UNIT-CDU-1/OPTIMIZER", "UNIT-CDU-1/PUMP-7", 0),
        ("UNIT-CDU-1/OPTIMIZER", "UNIT-CDU-2/OPTIMIZER", 0),
        ("SCHED/UNIT-CDU-1", "SCHED/UNIT-CDU-2", 0),
        // The C is a letter of the Cyrillic alphabet.
        ("UNIT-CDU-1", "UNIT-\u{421}DU-1", 401),
        ("UNIT-CDU-1", "UNIT-CDU\u{7f}-1", 401),
        ("UNIT-CDU-1", "UNIT-CDU -1", 401),
    ] {
        let code = code_under_a_stop_work(halted, &scope(), &["UNIT-VDU-9"], target);
        assert_eq!(code, expected, "{halted} stops {target}");
    }
    // What stands in front of a name says only which system or level is meant, however often it is written.
    for prefix in [
        "ISA-L3:",
        "ISA-L4:",
        "L3/",
        "L3.5/",
        "L4/",
        "PLAN/",
        "SCHED/",
        "ERP/",
        "FORL-LEDGER:",
        "LEDGER/",
        "NULL:",
        "NULL/",
        "CD5-FILE:",
        "FILE/",
    ] {
        for halted in [
            format!("{prefix}UNIT-CDU-1"),
            format!("{prefix}L3/UNIT-CDU-1"),
        ] {
            let code = code_under_a_stop_work(&halted, &scope(), &["UNIT-CDU-1"], "null");
            assert_eq!(code, 411, "{halted}");
        }
    }
}

/// What `check()` says to an A2 effect at `place` on the things `reaches`, with one stop-work.
fn code_under_a_stop_work(halted: &str, place: &SeatScope, reaches: &[&str], target: &str) -> u16 {
    let mut stop = StopWorkState::default();
    stop.halted_targets.insert(halted.into());
    let mut effect = base_effect(d("payload-stop-work"));
    effect.scope = place.clone();
    effect.reaches = reaches.iter().map(|name| name.to_string()).collect();
    code_of_an_act_by(place, effect, target, &stop)
}

/// What `check()` says when a seat releases an effect with a token and a certificate of its own scope.
fn code_of_an_act_by(
    seat: &SeatScope,
    effect: VerifiedEffect<UtcInstant>,
    target: &str,
    stop: &StopWorkState,
) -> u16 {
    let now = base_now();
    let mut intent = base_intent(
        "DC-OPS",
        "ops_target",
        AutonomyLevel::A2,
        effect.payload_digest,
    );
    intent.scope = seat.clone();
    intent.target = target.into();
    let mut token = valid_a2_token(&intent, &effect, now);
    token.scope = seat.clone();
    let cert = session_cert("cert-ops-01", seat.clone(), d("approver-key-1"), now);
    let mut cumulative = base_cumulative();
    cumulative.session_certs.insert(cert.id.clone(), cert);
    check(
        &intent,
        &effect,
        AuthorityRoot::HumanToken(&token),
        &cumulative,
        now,
        &shipped(DeploymentOption::A, Milestone::M0),
        &KillState::default(),
        stop,
    )
    .map_or_else(|refusal| refusal.code(), |_| 0)
}

/// A seat acts for its own scope: one at a site neither at another site nor for the company, and one for the company not at a single site.
#[test]
fn a_seat_acts_for_its_own_scope_only() {
    let site = |name| SeatScope::Site(SiteUid::parse(name).unwrap());
    let (here, there) = (site("SITE-000412"), site("SITE-000413"));
    let company = SeatScope::Company;
    for (seat, place, expected) in [
        (&here, &here, 0),
        (&company, &company, 0),
        (&here, &there, 302),
        (&here, &company, 302),
        (&company, &here, 302),
    ] {
        let mut effect = base_effect(d("payload-seat"));
        effect.scope = place.clone();
        let code = code_of_an_act_by(seat, effect, "UNIT-CDU-1", &StopWorkState::default());
        assert_eq!(code, expected, "{seat:?} acts at {place:?}");
    }
}

/// A shutdown (411), a suspension of everything, of a class or of a key (307): each stops the token and the grant that it names.
#[test]
fn a_suspension_stops_every_root_that_it_names() {
    type Change = fn(&mut KillState, &mut StopWorkState);
    let reg = shipped(DeploymentOption::C, Milestone::M5);
    let now = base_now();
    let payload = d("payload-suspension");
    let rates = base_effect(payload);
    let by_person = base_intent("DC-OPS", "ops_target", AutonomyLevel::A2, payload);
    let token = valid_a2_token(&by_person, &rates, now);
    let mut retest = base_effect(payload);
    retest.kind = EffectKind::LabRequest;
    let by_grant = base_intent("DC-LAB", "lab_retest", AutonomyLevel::A4, payload);
    let grant = valid_grant("DC-LAB", AutonomyLevel::A4, now);
    let cases: [(&str, Change, [u16; 2]); 7] = [
        ("nothing", |_, _| (), [0, 0]),
        ("the site", |_, s| s.site_shutdown = true, [411, 411]),
        ("everything", |k, _| k.global_kill = true, [307, 307]),
        (
            "the class of the token",
            |k, _| k.suspended_classes.extend(["DC-OPS".into()]),
            [307, 0],
        ),
        (
            "the class of the grant",
            |k, _| k.suspended_classes.extend(["DC-LAB".into()]),
            [0, 307],
        ),
        (
            "the approver's key",
            |k, _| k.revoked_devices.extend([d("approver-key-1")]),
            [307, 0],
        ),
        (
            "the key under the grant",
            |k, _| k.revoked_devices.extend([d("grant-key-1")]),
            [0, 307],
        ),
    ];
    for (what, change, expected) in cases {
        let mut suspended = KillState::default();
        let mut stop = StopWorkState::default();
        change(&mut suspended, &mut stop);
        let codes = [
            (&by_person, &rates, AuthorityRoot::HumanToken(&token)),
            (&by_grant, &retest, AuthorityRoot::Grant(&grant)),
        ]
        .map(|(intent, effect, root)| {
            check(
                intent,
                effect,
                root,
                &base_cumulative(),
                now,
                &reg,
                &suspended,
                &stop,
            )
            .map_or_else(|refusal| refusal.code(), |_| 0)
        });
        assert_eq!(codes, expected, "{what}");
    }
}

/// A token, the certificate behind it and the intent speak of one place, one role and one device (303), whatever the signatures say.
#[test]
fn a_token_fits_its_certificate_and_its_intent() {
    type Change = fn(&mut HumanAuthorityToken, &mut ApproverSessionCert);
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let now = base_now();
    let effect = base_effect(d("payload-chain"));
    let intent = base_intent(
        "DC-OPS",
        "ops_target",
        AutonomyLevel::A2,
        effect.payload_digest,
    );
    let changes: [(&str, Change, &str); 4] = [
        (
            "token and certificate of another place",
            |t, c| {
                t.scope = SeatScope::Company;
                c.scope = SeatScope::Company;
            },
            "does not match intent scope",
        ),
        (
            "a certificate of another place",
            |_, c| c.scope = SeatScope::Company,
            "role/scope disagrees",
        ),
        (
            "a certificate of another role",
            |_, c| c.role = "ShiftLead".into(),
            "role/scope disagrees",
        ),
        (
            "a token of another device",
            |t, _| t.key = d("another-key"),
            "does not match session cert",
        ),
    ];
    for (what, change, says) in changes {
        let mut token = valid_a2_token(&intent, &effect, now);
        let mut cert = session_cert("cert-ops-01", scope(), d("approver-key-1"), now);
        change(&mut token, &mut cert);
        let mut cumulative = base_cumulative();
        cumulative.session_certs.insert(cert.id.clone(), cert);
        let refusal = check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&token),
            &cumulative,
            now,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        )
        .expect_err(what);
        assert_eq!(refusal.code(), 303, "{what}");
        assert!(refusal.primary.what().contains(says), "{what}");
    }
}

/// Nothing vouches for a token but the certificate that it names, while that one is in force. And an approver releases the whole intent,
/// not a payload alone.
#[test]
fn a_token_needs_its_own_certificate_in_force() {
    type Change = fn(&mut HumanAuthorityToken, &mut CumulativeState);
    const CERT: &str = "cert-ops-01";
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let now = base_now();
    let effect = base_effect(d("payload-vouched"));
    let intent = base_intent(
        "DC-OPS",
        "ops_target",
        AutonomyLevel::A2,
        effect.payload_digest,
    );
    let release = |change: Change| {
        let mut token = valid_a2_token(&intent, &effect, now);
        let mut cumulative = base_cumulative();
        change(&mut token, &mut cumulative);
        check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&token),
            &cumulative,
            now,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        )
    };
    release(|_, _| ()).expect("the honest token");
    release(|_, c| c.session_certs.get_mut(CERT).unwrap().issued_utc = base_now())
        .expect("a certificate holds from the moment of its issue");

    let changes: [(&str, Change, &str); 4] = [
        (
            "a certificate that starts a second from now",
            |_, c| c.session_certs.get_mut(CERT).unwrap().issued_utc.0 += 3_601_000_000_000,
            "post-dated",
        ),
        (
            "a certificate kept under another one's name",
            |_, c| c.session_certs.get_mut(CERT).unwrap().id = "cert-ops-02".into(),
            "canonical id mismatch",
        ),
        (
            "a certificate that nobody has",
            |_, c| c.session_certs.clear(),
            "nothing vouches for the token",
        ),
        (
            "a token for the payload alone",
            |t, _| t.effect = d("payload-vouched"),
            "digest swap",
        ),
    ];
    for (what, change, says) in changes {
        let refusal = release(change).expect_err(what);
        assert_eq!(refusal.code(), 303, "{what}");
        assert!(
            refusal.primary.what().contains(says),
            "{what}: {}",
            refusal.primary.what()
        );
    }
}

/// The digest that names a decision in a log tells what released it, at which level and under which registry, though the intent is the same.
#[test]
fn the_digest_of_a_receipt_covers_its_release_level_and_registry() {
    type ByGrant = fn(&mut DelegationGrant);
    type ByToken = (fn(&mut HumanAuthorityToken), Milestone);
    let now = base_now();
    let payload = d("payload-digest");
    let mut effect = base_effect(payload);
    effect.kind = EffectKind::LabRequest;
    let intent = base_intent("DC-LAB", "lab_retest", AutonomyLevel::A3, payload);
    let reg = shipped(DeploymentOption::C, Milestone::M5);
    // Each one after the first changes one thing. The fifth admits the same worst case, so step 8 says the same about its size.
    let grants: [ByGrant; 8] = [
        |_| (),
        |g| g.level = AutonomyLevel::A4,
        |g| g.id = "grant-002".into(),
        |g| g.expires.0 -= 1_000_000_000,
        |g| {
            g.envelope.cumulative_cents = 900_000;
            g.envelope.post_detection_obligation_cents = 100_000;
        },
        |g| g.veto_window_secs = Some(7_200),
        |g| g.envelope.window_secs = 7_200,
        |g| g.envelope.detection_secs = 3_599,
    ];
    let granted = grants.map(|change| {
        let mut grant = valid_grant("DC-LAB", AutonomyLevel::A3, now);
        change(&mut grant);
        check(
            &intent,
            &effect,
            AuthorityRoot::Grant(&grant),
            &base_cumulative(),
            now,
            &reg,
            &KillState::default(),
            &StopWorkState::default(),
        )
        .unwrap_or_else(|refusal| panic!("{:?}", refusal.all_failures))
    });
    let size = |at: usize| &granted[at].evaluated_steps()[7].detail;
    assert_eq!(size(0), size(4));

    let effect = base_effect(payload);
    let intent = base_intent("DC-OPS", "ops_target", AutonomyLevel::A2, payload);
    let tokens: [ByToken; 4] = [
        (|_| (), Milestone::M0),
        (|t| t.id = "tok-a2-002".into(), Milestone::M0),
        (|t| t.expires_utc.0 -= 1_000_000_000, Milestone::M0),
        (|_| (), Milestone::M1),
    ];
    let released = tokens.map(|(change, phase)| {
        let mut token = valid_a2_token(&intent, &effect, now);
        change(&mut token);
        check(
            &intent,
            &effect,
            AuthorityRoot::HumanToken(&token),
            &base_cumulative(),
            now,
            &shipped(DeploymentOption::A, phase),
            &KillState::default(),
            &StopWorkState::default(),
        )
        .unwrap_or_else(|refusal| panic!("{:?}", refusal.all_failures))
    });
    assert_eq!(released[0].effective_level(), released[3].effective_level());

    // A draft needs nobody's release, so none of its steps reads the time. Only the digest tells two of them apart.
    let intent = base_intent("DC-FIN-CLOSE", "journal_draft", AutonomyLevel::A1, payload);
    let mut effect = base_effect(payload);
    effect.dry_run_digest = Some(d("fa-dry-run"));
    let drafted = [now, UtcInstant(now.0 + 1)].map(|at| {
        check(
            &intent,
            &effect,
            AuthorityRoot::None,
            &base_cumulative(),
            at,
            &shipped(DeploymentOption::A, Milestone::M1),
            &KillState::default(),
            &StopWorkState::default(),
        )
        .unwrap_or_else(|refusal| panic!("{:?}", refusal.all_failures))
    });
    assert_eq!(drafted[0].evaluated_steps(), drafted[1].evaluated_steps());

    for receipts in [&granted[..], &released[..], &drafted[..]] {
        let different: BTreeSet<Digest32> = receipts.iter().map(|r| r.digest()).collect();
        assert_eq!(different.len(), receipts.len());
    }
}

/// Criterion 10. One fact changes at a time, and with it exactly the steps that read it.
#[test]
fn a_receipt_names_what_each_check_read() {
    struct Facts {
        intent: EffectIntent,
        effect: VerifiedEffect<UtcInstant>,
        cumulative: CumulativeState,
        kill: KillState,
        stop: StopWorkState,
        now: UtcInstant,
    }
    let issued = base_now();
    let payload = d("payload-digest");
    let reg = shipped(DeploymentOption::A, Milestone::M0);
    let receipt = |change: &dyn Fn(&mut Facts)| {
        let mut effect = base_effect(payload);
        effect.reaches = ["SITE-000412/AREA-3/UNIT-CDU-1".to_string()].into();
        let mut facts = Facts {
            intent: base_intent("DC-OPS", "ops_target", AutonomyLevel::A2, payload),
            effect,
            cumulative: base_cumulative(),
            kill: KillState::default(),
            stop: StopWorkState::default(),
            now: issued,
        };
        change(&mut facts);
        let token = valid_a2_token(&facts.intent, &facts.effect, issued);
        check(
            &facts.intent,
            &facts.effect,
            AuthorityRoot::HumanToken(&token),
            &facts.cumulative,
            facts.now,
            &reg,
            &facts.kill,
            &facts.stop,
        )
        .unwrap_or_else(|refusal| panic!("{:?}", refusal.all_failures))
    };
    let plain = receipt(&|_| ());
    let read = |code: u16| {
        let mut steps = plain.evaluated_steps().iter();
        &steps.find(|s| s.code == code).unwrap().detail
    };
    let key = d("approver-key-1").to_string();
    let (digest, register) = (payload.to_string(), d("equip-reg-1").to_string());
    let harness = d("harness-v1").to_string();
    let until = (issued.0 + 300_000_000_000).to_string();
    let expected: [(u16, &[&str]); 16] = [
        (309, &["Real"]),
        (307, &["`DC-OPS`", &key]),
        (
            411,
            &["`UNIT-CDU-1/OPTIMIZER`", "SITE-000412/AREA-3/UNIT-CDU-1"],
        ),
        (401, &["`UNIT-CDU-1/OPTIMIZER`", "NullAdapter"]),
        (408, &["OperatingChange"]),
        (
            310,
            &[
                "`agent-ops-1`",
                "`forl-model-v1`",
                &harness,
                "`op-shift-lead`",
            ],
        ),
        (
            302,
            &[
                "`ops_target`",
                "`DC-OPS`",
                "SITE-000412",
                "UsFederal",
                &digest,
            ],
        ),
        (312, &["A2 <= effective A2"]),
        (
            303,
            &["`tok-a2-001`", "`OpsManager`", "`cert-ops-01`", &until],
        ),
        (305, &["100000c", "CP-ALPHA"]),
        (306, &["25000c used + 100000c"]),
        (301, &["none of 0", "0 active"]),
        (313, &["none of 1 decisive"]),
        (402, &["no covered change", &register]),
        (405, &["no feasibility witness is asked for"]),
        (406, &["no dry run is asked for"]),
    ];
    for (code, parts) in expected {
        for part in parts {
            assert!(
                read(code).contains(part),
                "{code}: {} lacks {part}",
                read(code)
            );
        }
    }

    type Case = (&'static str, fn(&mut Facts), &'static [u16]);
    let cases: [Case; 13] = [
        (
            "another device is revoked",
            |f| f.kill.revoked_devices = [d("another-device")].into(),
            &[307],
        ),
        (
            "work stops in another area",
            |f| f.stop.halted_targets = ["SITE-000412/AREA-9/UNIT-FCC-2".to_string()].into(),
            &[411],
        ),
        (
            "the effect goes to a file",
            |f| f.effect.target_kind = TargetKind::FileExport,
            &[401],
        ),
        (
            "another harness prepared it",
            |f| f.intent.prepared_by.harness_digest = d("harness-v2"),
            &[310],
        ),
        (
            "it can cost more",
            |f| f.effect.per_action_loss_cents = 200_000,
            &[305, 306],
        ),
        (
            "somebody else is on the other side",
            |f| f.effect.counterparty = Some("CP-BETA".into()),
            &[305],
        ),
        (
            "more is spent already",
            |f| f.cumulative.used_cents = 30_000,
            &[306],
        ),
        (
            "it touches a wall that is not active",
            |f| f.effect.touched_walls = [WallId::parse("WALL-TRADE").unwrap()].into(),
            &[301],
        ),
        (
            "it rests on one claim more",
            |f| {
                let first = f.effect.decisive_claims[0].clone();
                f.effect.decisive_claims.push(first);
            },
            &[313],
        ),
        (
            "the register has moved on",
            |f| f.effect.moc_screen = unchanged(d("equip-reg-2")),
            &[402],
        ),
        (
            "a dry run was made",
            |f| f.effect.dry_run_digest = Some(d("dry-run-1")),
            &[406],
        ),
        ("a second later", |f| f.now.0 += 1_000_000_000, &[303]),
        ("nothing", |_| (), &[]),
    ];
    for (what, change, codes) in cases {
        let changed = receipt(&change);
        let steps = plain
            .evaluated_steps()
            .iter()
            .zip(changed.evaluated_steps());
        let differ: Vec<u16> = steps.filter(|(a, b)| a != b).map(|(a, _)| a.code).collect();
        assert_eq!(differ, codes, "{what}");
        assert_eq!(
            changed.digest() == plain.digest(),
            codes.is_empty(),
            "{what}"
        );
    }
    // A wall is counted and never named: its name can be what one side must not learn.
    let touched =
        receipt(&|f| f.effect.touched_walls = [WallId::parse("WALL-TRADE").unwrap()].into());
    assert!(!format!("{:?}", touched.evaluated_steps()).contains("WALL-TRADE"));
}

/// Criterion 11. Codes, keys, classes and exits are §60.9's. The remedies are the registry's as they stood on 2026-12-30, and who
/// changes one changes it here too: §60.9 words one for 215 and 403 only, and the plan's examples for 304 (§44.8) and 405 (§43.6) offer
/// other ones than the registry does.
///
/// The rows that `check()` raises have their payload tested where it raises them; six of these rows have no raiser in this crate yet.
#[test]
fn every_warrant_row_has_its_owner_remedy_exit_and_payload() {
    let act = |act| FixKind::HumanAct { act };
    let none = |why| FixKind::None { why };
    let field = "feasibility_witness";
    let rows = [
        (206, "promotion_underpowered", FixKind::RegisterStudy),
        (
            215,
            "pack_unacknowledged_gap",
            FixKind::ResolveOrAcknowledgeGap,
        ),
        (
            301,
            "info_wall",
            none("a wall is never crossed by a retry; remove the walled input"),
        ),
        (302, "scope_lacks_class", FixKind::ObtainGrant),
        (
            303,
            "human_token_invalid",
            act("present a valid human token"),
        ),
        (304, "no_grant", FixKind::ObtainGrant),
        (305, "per_action_envelope", FixKind::NarrowDomain),
        (306, "cumulative_envelope", FixKind::NarrowDomain),
        (
            307,
            "grant_suspended",
            act("lift kill or suspension or obtain human release"),
        ),
        (
            308,
            "sod_violation",
            act("present an independent SoD witness"),
        ),
        (
            309,
            "gym_authority_on_real_dispatcher",
            none("gym authority never crosses into the real universe (INC0)"),
        ),
        (310, "principal_digest_mismatch", FixKind::ObtainGrant),
        (311, "approver_budget_exhausted", act("HA-APPROVER-BUDGET")),
        (312, "grant_exceeds_doa", FixKind::NarrowDomain),
        (313, "unadjudicated_imported_text", FixKind::OpenReconCase),
        (401, "isa_l0_l2_or_sis_write", FixKind::NarrowDomain),
        (402, "moc_required", act("HA-MOC-APPROVE")),
        (403, "release_without_coa", FixKind::AddMeasurement),
        (404, "stale_mi_evidence", FixKind::AddMeasurement),
        (
            405,
            "feasibility_witness_missing",
            FixKind::SupplyInput { field },
        ),
        (406, "irreversible_without_dry_run", FixKind::RunSimulation),
        (407, "whatif_outside_validity", FixKind::NarrowDomain),
        (
            408,
            "regulated_attestation",
            act("named human signatory performs the regulated act"),
        ),
        (
            411,
            "stop_work_active",
            none("stop-work or shutdown is never countermanded (INV-WAR-13)"),
        ),
    ];
    for (code, key, fix) in rows {
        let (class, exit) = match code {
            200..300 => (RefusalClass::Evidence, 3),
            300..400 => (RefusalClass::Authority, 7),
            _ => (RefusalClass::Safety, 7),
        };
        let what = format!("the reason for {code}");
        let refusal = Refusal::new(code, None, "forl-warrant", what.clone())
            .unwrap_or_else(|e| panic!("{code}: {e}"));
        assert_eq!((refusal.key(), refusal.class()), (key, class), "{code}");
        assert_eq!(refusal.exit().value(), exit, "{code}");
        assert_eq!(refusal.owner(), "forl-warrant", "{code}");
        assert_eq!(refusal.raised_by(), "forl-warrant", "{code}");
        assert_eq!(refusal.fix(), &fix, "{code}");
        payload_of(&refusal);
        // A crate that is no raiser of the row cannot raise it.
        assert!(
            Refusal::new(code, None, "forl-signer", what).is_err(),
            "{code}"
        );
    }
    let catalogue = refusal_catalogue().expect("catalogue must validate");
    let registered: BTreeSet<u16> = catalogue
        .rows()
        .filter(|row| row.raised_by.contains(&"forl-warrant"))
        .map(|row| row.code)
        .collect();
    let listed = BTreeSet::from(rows.map(|(code, _, _)| code));
    assert_eq!(listed, registered, "no row of this crate is missing here");
}

/// Criterion 12, first half: raiser, exit and remedy are the subcase's own.
#[test]
fn every_warrant_subcase_due_at_m0_resolves_with_its_own_raiser_exit_and_remedy() {
    let act = |act| FixKind::HumanAct { act };
    let none = |why| FixKind::None { why };
    let durable = "a dev-key record never becomes durable; durable keys await OPEN-OWN-19";
    for (code, subcase, raiser, exit, fix) in [
        (
            302,
            "class_misdeclared",
            "forl-warrant",
            7,
            FixKind::SupplyInput { field: "class" },
        ),
        (
            303,
            "presence_step_missing",
            "forl-signer",
            7,
            none("perform the presence step on Z-SIGNER"),
        ),
        (304, "epoch_stale", "forl-warrant", 7, FixKind::Reanchor),
        (
            304,
            "custody_adr_missing",
            "forl-signer",
            7,
            act("owner ruling OPEN-OWN-19"),
        ),
        (304, "key_class_not_durable", "forl-store", 7, none(durable)),
        (
            304,
            "freeze_without_ruling",
            "forl-store",
            7,
            act("owner ruling"),
        ),
        (
            306,
            "reservation_conflict",
            "forl-warrant",
            6,
            FixKind::ReplanAfter,
        ),
        (
            311,
            "planned_card_rate_over_budget",
            "forl-cli",
            7,
            act("HA-APPROVER-BUDGET"),
        ),
    ] {
        let raise = |raiser| Refusal::new(code, Some(subcase), raiser, "why".to_owned());
        let refusal = raise(raiser).unwrap_or_else(|e| panic!("{code}/{subcase}: {e}"));
        assert_eq!(refusal.subcase(), Some(subcase));
        assert_eq!(refusal.exit().value(), exit, "{subcase}");
        assert_eq!(refusal.fix(), &fix, "{subcase}");
        payload_of(&refusal);
        if raiser != "forl-warrant" {
            assert!(raise("forl-warrant").is_err(), "{subcase} is {raiser}'s");
        }
    }
}

/// Criterion 12, second half: at M0 this crate runs without the feature `full`, and no source of that build names a subcase of a later phase.
#[test]
fn no_source_file_names_a_subcase_of_a_later_phase() {
    const LATER: [&str; 11] = [
        "diagnostic_visibility_denied",
        "gym_sis_move",
        "probe_effect_to_live_sink",
        "obligation_queue_overflow",
        "simulate_skipped_with_effect",
        "loss_matrix_unsimulated",
        "board_not_public",
        "policy_not_deployed",
        "class_served_by_other_verifier",
        "competing_tenant_shared_digest",
        "authority_row_not_current",
    ];
    let named = |source: &str| LATER.iter().filter(|key| source.contains(**key)).count();
    let root = include_str!("../src/lib.rs");
    let modules = [
        ("boundary", include_str!("../src/boundary.rs")),
        ("check", include_str!("../src/check.rs")),
        ("classify", include_str!("../src/classify.rs")),
        ("envelope", include_str!("../src/envelope.rs")),
        ("invariants", include_str!("../src/invariants.rs")),
        ("reserve", include_str!("../src/reserve.rs")),
        ("types", include_str!("../src/types.rs")),
    ];
    let declared = |source: &'static str| -> BTreeSet<&'static str> {
        let module = |line: &'static str| {
            let (before, name) = line.trim().split_once("mod ")?;
            let visible = before.is_empty() || before.starts_with("pub");
            name.strip_suffix(';').filter(|_| visible)
        };
        source.lines().filter_map(module).collect()
    };
    // The modules of M1 (BD-158.1 to BD-158.4) are not in that build.
    let mut read = BTreeSet::from(modules.map(|(name, _)| name));
    for later in ["audit", "gym", "obligation", "probe"] {
        assert!(root.contains(&format!("#[cfg(feature = \"full\")]\npub mod {later};\n")));
        read.insert(later);
    }
    assert_eq!(declared(root), read, "each module is read here");
    for (name, source) in modules {
        assert!(declared(source).is_empty(), "{name} has a file of its own");
        assert_eq!(named(source), 0, "{name}");
    }
    assert_eq!(named(root), 0);
    // The question can be answered with yes, and each key is a real one.
    assert_eq!(named("Some(\"gym_sis_move\")"), 1);
    let catalogue = refusal_catalogue().expect("catalogue must validate");
    let registered: BTreeSet<&str> = catalogue
        .rows()
        .flat_map(|row| row.subcases.iter().map(|subcase| subcase.key))
        .collect();
    assert!(LATER.iter().all(|key| registered.contains(key)));
}
