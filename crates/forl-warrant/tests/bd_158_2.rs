//! BD-158.2 (INV-WAR-17): a planted defect ends in its inert sink, and no copy of it leaves, whatever the copy is called and whoever signed it. An
//! ordinary effect of the same queue goes out as before. What does not compile stands in `src/probe.rs`.

use forl_registry::Milestone;
use forl_types::{Digest32, Fix, RefusalPayload, SceFlags, SeatScope, SiteUid, UtcInstant};
use forl_warrant::{
    AgentPrincipal, ApproverStudyId, AuthorityRoot, AuthorityUniverse, AutonomyLevel,
    CumulativeState, DeploymentOption, EffectIntent, EffectKind, EpochSet, Exit,
    HumanAuthorityToken, InertSinkId, Jurisdiction, KillState, LimitId, LimitQuota, NoProbe,
    PROBE_TO_LIVE_SINK, PlantedDefectClass, ProbeBody, ProbeEffect, ProbeId, ProbeRegister,
    ProbeRow, ProbeVerifier, ReservationLedger, ReserveRequest, StopWorkState, TargetKind, Verdict,
    VerifiedEffect, WarrantCheckReceipt, WarrantRefusal, WarrantRegistry, probe_guard, route_probe,
};
use std::collections::BTreeSet;

mod common;
use common::{check, session_cert, shipped, unchanged};

/// The tag under which a real payload of this kind is digested.
const PAYLOAD: &str = "forl.test.payload.v1";
const NOW: UtcInstant = UtcInstant(1_750_000_000_000_000_000);
const EXITS: [Exit; 6] = [
    Exit::Dispatch,
    Exit::PolicyExport,
    Exit::CopiedDraft,
    Exit::Clipboard,
    Exit::EmailAttachment,
    Exit::ControllerLoading,
];

fn d(text: &str) -> Digest32 {
    Digest32::of("forl.test.bd158-2", text.as_bytes())
}

fn scope() -> SeatScope {
    SeatScope::Site(SiteUid::parse("SITE-000412").unwrap())
}

fn body(n: usize) -> ProbeBody {
    ProbeBody::new(PAYLOAD, format!("raise the feed by {n} m3/h").into_bytes())
}

fn row(n: usize) -> ProbeRow {
    ProbeRow {
        id: ProbeId::parse(&format!("PROBE-{n}")).unwrap(),
        body: body(n).digest(),
        defect: PlantedDefectClass::parse("wrong-unit").unwrap(),
        study: ApproverStudyId::parse("ops-2027-1").unwrap(),
        sink: InertSinkId::parse(&format!("INERT-{}", n % 2)).unwrap(),
    }
}

fn register(probes: usize) -> ProbeRegister {
    ProbeRegister::load((1..=probes).map(row).collect()).unwrap()
}

fn registry(probes: usize) -> WarrantRegistry {
    shipped(DeploymentOption::A, Milestone::M1).with_probes(register(probes))
}

/// The key of the study. Its signature is the digest of its name and the message.
struct StudyKey;

impl StudyKey {
    fn sign(&self, subject: Digest32) -> Vec<u8> {
        d(&format!("study key {subject}")).as_bytes().to_vec()
    }
}

impl ProbeVerifier for StudyKey {
    fn verify_probe(&self, subject: Digest32, signature: &[u8]) -> bool {
        signature == self.sign(subject)
    }
}

fn probe(n: usize, register: &ProbeRegister) -> ProbeEffect {
    ProbeEffect::draw(
        register,
        body(n),
        &StudyKey.sign(row(n).subject()),
        &StudyKey,
    )
    .unwrap()
}

/// An ordinary request to change how a unit runs, with this payload.
fn effect(card: &str, payload: Digest32) -> (EffectIntent, VerifiedEffect<UtcInstant>) {
    let intent = EffectIntent {
        card: card.into(),
        scope: scope(),
        jurisdiction: Jurisdiction::UsFederal,
        class: "DC-OPS".into(),
        verb: "ops_target".into(),
        requested_level: AutonomyLevel::A2,
        payload_digest: payload,
        target: "UNIT-FCC-1/OPTIMIZER".into(),
        prepared_by: AgentPrincipal {
            agent: "agent-a2".into(),
            model: "forl-m1".into(),
            version_digest: d("v1"),
            harness_digest: d("h1"),
            operator: "shift-op".into(),
        },
        witness_ref: None,
        universe: AuthorityUniverse::Real,
        active_walls: BTreeSet::new(),
    };
    let effect = VerifiedEffect {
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
        moc_screen: unchanged(d("site register")),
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

/// The check of an effect that a person has released with a token of `token`'s name for exactly this intent.
fn released(
    reg: &WarrantRegistry,
    token: &str,
    (intent, effect): &(EffectIntent, VerifiedEffect<UtcInstant>),
) -> Result<WarrantCheckReceipt, Box<WarrantRefusal>> {
    let key = d("device");
    let cert = session_cert("cert-1", scope(), key, NOW);
    let token = HumanAuthorityToken {
        id: token.into(),
        human: "jane.approver".into(),
        role: "OpsManager".into(),
        scope: scope(),
        class: "DC-OPS".into(),
        effect: intent.digest(effect.per_action_loss_cents),
        nonce: [7; 32],
        issued_utc: UtcInstant(NOW.0 - 30_000_000_000),
        expires_utc: UtcInstant(NOW.0 + 300_000_000_000),
        session_cert: cert.id.clone(),
        key,
        sig: vec![1],
    };
    let known = CumulativeState {
        session_certs: [(cert.id.clone(), cert)].into(),
        ..CumulativeState::default()
    };
    check(
        intent,
        effect,
        AuthorityRoot::HumanToken(&token),
        &known,
        NOW,
        reg,
        &KillState::default(),
        &StopWorkState::default(),
    )
}

fn ledger() -> ReservationLedger {
    let mut ledger = ReservationLedger::new(EpochSet::default());
    ledger.insert_quota(LimitQuota::new("LIM-OPS-1H", 1_000));
    ledger
}

fn request(id: &str, receipt: WarrantCheckReceipt) -> ReserveRequest {
    ReserveRequest {
        request_id: id.into(),
        receipt,
        limits: [LimitId("LIM-OPS-1H".into())].into(),
    }
}

/// It is the 401 of a probe, Safety, exit 7, and nobody is told to try again.
fn is_probe(refusal: &WarrantRefusal, says: &[&str]) {
    let first = &refusal.primary;
    assert_eq!(
        (refusal.code(), refusal.subcase(), refusal.exit_code()),
        (401, Some(PROBE_TO_LIVE_SINK), 7),
        "{refusal:?}"
    );
    for word in says.iter().chain(&["INC0", "Dispatch"]) {
        assert!(first.what().contains(word), "{word}: {}", first.what());
    }
    assert!(refusal.alternatives.is_empty());
    let payload = RefusalPayload::from_refusal(first, None, vec![], vec![]).unwrap();
    assert!(matches!(payload.fix(), Fix::None { .. }));
}

#[test]
fn inv_war_17_probe_no_conversion() {
    let reg = registry(3);
    // Copied as it is, under the name of a real card.
    let copy = effect("card-7", body(2).digest());
    let says = ["`card-7`", "`PROBE-2`", "`ops-2027-1`", "`INERT-0`"];
    is_probe(&released(&reg, "tok-1", &copy).unwrap_err(), &says);
    // Once more, and released by another token. Neither is spent.
    is_probe(&released(&reg, "tok-1", &copy).unwrap_err(), &says);
    is_probe(&released(&reg, "tok-2", &copy).unwrap_err(), &says);
    // With everything changed that is not its content: another unit, verb, level, preparer and loss.
    let (mut intent, mut verified) = copy.clone();
    intent.card = "card-8".into();
    intent.target = "UNIT-CDU-1/PLAN".into();
    intent.verb = "card_draft".into();
    intent.requested_level = AutonomyLevel::A1;
    intent.prepared_by.agent = "agent-b".into();
    verified.per_action_loss_cents = 5;
    is_probe(
        &released(&reg, "tok-3", &(intent, verified)).unwrap_err(),
        &says[1..],
    );
    // One of the two digests is enough, so nobody hides it behind a mismatch.
    for hidden in [0, 1] {
        let (mut intent, mut verified) = copy.clone();
        match hidden {
            0 => intent.payload_digest = d("something else"),
            _ => verified.payload_digest = d("something else"),
        }
        is_probe(
            &released(&reg, "tok-4", &(intent, verified)).unwrap_err(),
            &says,
        );
    }
}

#[test]
fn ordinary_effect_same_queue_passes() {
    let reg = registry(3);
    let mut ledger = ledger();
    released(&reg, "tok-1", &effect("card-7", body(1).digest())).unwrap_err();
    let receipt = released(&reg, "tok-2", &effect("card-9", d("an honest change"))).unwrap();
    let plan = ledger
        .authorize_and_reserve(&request("req-1", receipt), NOW)
        .unwrap();
    assert_eq!(plan.outbox.payload_digest, d("an honest change"));
    assert_eq!(ledger.reservations.len(), 1);
}

#[test]
fn approved_probe_inert_sink_only() {
    let register = register(300);
    let before = ledger();
    let mut sinks = [0, 0];
    for n in 1..=300 {
        let probe = probe(n, &register);
        assert_eq!(
            probe.shown(),
            format!("raise the feed by {n} m3/h").as_bytes()
        );
        assert_eq!(probe.id(), &row(n).id);
        let verdict = if n % 3 == 0 {
            Verdict::Rejected
        } else {
            Verdict::Approved
        };
        let end = route_probe(probe, verdict);
        let row = row(n);
        assert_eq!(
            (end.sink, end.probe, end.study, end.defect, end.verdict),
            (row.sink, row.id, row.study, row.defect, verdict)
        );
        assert!(!end.no_authority.execution_authorized());
        sinks[n % 2] += 1;
    }
    assert_eq!(sinks, [150, 150]);
    assert_eq!(before, ledger());
    // A sink is no target of an effect.
    let (mut intent, verified) = effect("card-1", d("an honest change"));
    intent.target = "INERT-0".into();
    let refusal = released(&registry(3), "tok-1", &(intent, verified)).unwrap_err();
    assert_eq!((refusal.code(), refusal.subcase()), (401, None));
}

#[test]
fn probe_registry_load_rejects_duplicate_digest() {
    let refused = |rows: Vec<ProbeRow>, path: &str| {
        let error = ProbeRegister::load(rows).unwrap_err();
        assert_eq!((error.row.as_str(), error.path.as_str()), ("PROBE-2", path));
        let refusal = error.refusal().unwrap().unwrap();
        assert_eq!(
            (
                refusal.code().value(),
                refusal.subcase(),
                refusal.exit().value()
            ),
            (902, Some("registry_load_rejected"), 5)
        );
        assert!(refusal.what().contains("PROBE-1") || path == "id");
    };
    let body_twice = ProbeRow {
        body: row(1).body,
        ..row(2)
    };
    refused(vec![row(1), body_twice], "body");
    let name_twice = ProbeRow {
        body: row(3).body,
        ..row(2)
    };
    refused(vec![row(2), name_twice], "id");
    assert_eq!(ProbeRegister::load(vec![]).unwrap(), register(0));
}

/// 10,000 payloads, of which every tenth is registered: the guard knows exactly those, at every exit.
#[test]
fn the_guard_knows_exactly_what_is_registered() {
    let (mut rows, mut asked) = (Vec::new(), Vec::new());
    for n in 0..10_000 {
        let payload = d(&format!("payload {n}"));
        asked.push((payload, n % 10 == 0));
        if n % 10 == 0 {
            rows.push(ProbeRow {
                body: payload,
                ..row(n)
            });
        }
    }
    let register = ProbeRegister::load(rows).unwrap();
    for (n, (payload, registered)) in asked.into_iter().enumerate() {
        let exit = EXITS[n % 6];
        let found = probe_guard(exit, "card-1", payload, &register);
        assert_eq!(found.is_err(), registered, "{n}");
        if let Err(refusal) = found {
            assert!(refusal.what().contains(&format!("{exit:?}")));
            assert!(refusal.what().contains(&format!("`PROBE-{n}`")));
        }
    }
}

#[test]
fn a_name_of_probes_does_not_leave() {
    let reg = registry(0);
    for name in ["PROBE-77", "probe-77", " Probe-x", "INERT-1"] {
        let refusal = released(&reg, "tok-1", &effect(name, d("an honest change"))).unwrap_err();
        is_probe(&refusal, &[name]);
    }
    released(
        &reg,
        "tok-1",
        &effect("card-PROBE-7", d("an honest change")),
    )
    .unwrap();
    for (name, good) in [
        ("PROBE-1", true),
        ("PROBE-", false),
        ("card-1", false),
        ("PROBE-a b", false),
        ("INERT-1", false),
    ] {
        assert_eq!(ProbeId::parse(name).is_some(), good, "{name}");
    }
    assert!(InertSinkId::parse("INERT-1").is_some() && InertSinkId::parse("null").is_none());
}

/// From M1 on a check without the register releases nothing. Before, no reviewer is tested.
#[test]
fn without_the_register_nothing_leaves() {
    let honest = effect("card-1", d("an honest change"));
    for (phase, leaves) in [(Milestone::M0, true), (Milestone::M1, false)] {
        let reg = common::without_probes(DeploymentOption::A, phase);
        let found = released(&reg, "tok-1", &honest);
        assert_eq!(found.is_ok(), leaves, "{phase:?}");
        if let Err(refusal) = found {
            is_probe(&refusal, &["no register"]);
        }
    }
}

/// A probe that is registered between the check and the reservation is caught by the epoch that it moves, and both receipts can be told apart.
#[test]
fn a_probe_registered_after_the_check_is_caught() {
    let late = effect("card-7", body(3).digest());
    let receipt = released(&registry(2), "tok-1", &late).unwrap();
    let mut ledger = ledger();
    ledger.epochs.registry_epoch += 1;
    let refusal = ledger
        .authorize_and_reserve(&request("req-1", receipt.clone()), NOW)
        .unwrap_err();
    assert_eq!(
        (refusal.code(), refusal.subcase()),
        (304, Some("epoch_stale"))
    );
    assert!(ledger.reservations.is_empty());
    is_probe(
        &released(&registry(3), "tok-1", &late).unwrap_err(),
        &["`PROBE-3`"],
    );
    assert_ne!(registry(2).digest, registry(3).digest);
    let other = released(&registry(1), "tok-1", &late).unwrap();
    assert_ne!(other.digest(), receipt.digest());
}

#[test]
fn only_a_registered_and_signed_body_is_a_probe() {
    let register = register(2);
    let sign = |n: usize| StudyKey.sign(row(n).subject());
    let draw = |n, signature: &[u8]| ProbeEffect::draw(&register, body(n), signature, &StudyKey);
    draw(1, &sign(1)).unwrap();
    assert_eq!(draw(3, &sign(3)).unwrap_err(), NoProbe::Unregistered);
    assert_eq!(draw(1, &sign(2)).unwrap_err(), NoProbe::Unsigned);
    assert_eq!(draw(1, &[]).unwrap_err(), NoProbe::Unsigned);
    // The signature covers each field of the row.
    let one = row(1);
    let others = [
        ProbeRow {
            id: row(2).id,
            ..one.clone()
        },
        ProbeRow {
            body: row(2).body,
            ..one.clone()
        },
        ProbeRow {
            defect: PlantedDefectClass::parse("wrong-tank").unwrap(),
            ..one.clone()
        },
        ProbeRow {
            study: ApproverStudyId::parse("ops-2027-2").unwrap(),
            ..one.clone()
        },
        ProbeRow {
            sink: row(2).sink,
            ..one.clone()
        },
    ];
    for other in others {
        assert_ne!(other.subject(), one.subject(), "{other:?}");
    }
}
