//! BD-158.1: the moves of a season pass the same steps as the effects at the real site, nothing crosses from one to the other, and no move goes
//! against a stop-work (INV-WAR-13). That the clocks and the receipts do not mix stands in `src/gym.rs`, where it does not compile.

use forl_registry::Milestone;
use forl_types::{
    Digest32, FixKind, SceFlags, SeatId, SeatScope, SimTimeNs, SiteUid, UtcInstant, WallId,
    WoCriticality,
};
use forl_warrant::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

mod common;
use common::{session_cert, shipped, unchanged};

const HOUR: i64 = 3_600_000_000_000;
const NOW: SimTimeNs = SimTimeNs(100 * HOUR);

static CLASSES: LazyLock<WarrantRegistry> =
    LazyLock::new(|| shipped(DeploymentOption::A, Milestone::M1));

fn d(text: &str) -> Digest32 {
    Digest32::of("forl.test.bd158-1", text.as_bytes())
}

fn site(n: u32) -> SeatScope {
    SeatScope::Site(SiteUid::parse(&format!("SITE-{n:06}")).unwrap())
}

fn envelope() -> Envelope {
    Envelope {
        per_action_cents: 1_000,
        cumulative_cents: 5_000,
        window_secs: 86_400,
        detection_secs: 3_600,
        counterparties: BTreeSet::new(),
        regime_ok: true,
        walls: BTreeSet::new(),
        post_detection_obligation_cents: 0,
        reversal_cost_cents: 0,
        margin_call_cents: 0,
        correlation_bps: 10_000,
    }
}

/// A season in which the seat may act at A4 in each of these classes.
fn mandate(classes: &[&str]) -> GymMandate {
    let limit = GymLimit {
        level: AutonomyLevel::A4,
        envelope: Some(envelope()),
        veto_window_secs: Some(600),
    };
    let cast = |id: &str, acts: &[&str]| SimPrincipal::cast(id, acts, &CLASSES).unwrap();
    GymMandate {
        season: "S-2026-07".into(),
        seat: SeatId::parse("operations").unwrap(),
        scope: site(1),
        from: SimTimeNs(0),
        until: SimTimeNs(720 * HOUR),
        classes: classes
            .iter()
            .map(|class| (class.to_string(), limit.clone()))
            .collect(),
        cast: vec![
            cast("sim-shift-manager", &[RELEASE_ACT]),
            cast("sim-moc-board", &["HA-MOC-APPROVE"]),
            cast("sim-lab", &["HA-COA-RELEASE"]),
        ],
    }
}

/// An ordinary move: a target for the crude unit, which no stop-work halts.
fn a_move(class: &str, verb: &str) -> (EffectIntent, VerifiedEffect<SimTimeNs>) {
    let payload = d("raise the feed by 3 m3/h");
    let intent = EffectIntent {
        card: "CARD-1".into(),
        scope: site(1),
        jurisdiction: Jurisdiction::UsFederal,
        class: class.into(),
        verb: verb.into(),
        requested_level: AutonomyLevel::A4,
        payload_digest: payload,
        target: "UNIT-CDU-1/OPTIMIZER".into(),
        prepared_by: AgentPrincipal {
            agent: "agent-7".into(),
            model: "m".into(),
            version_digest: d("v1"),
            harness_digest: d("h1"),
            operator: "season-host".into(),
        },
        witness_ref: None,
        universe: AuthorityUniverse::Gym,
        active_walls: BTreeSet::new(),
    };
    let effect = VerifiedEffect {
        payload_digest: payload,
        scope: site(1),
        jurisdiction: Jurisdiction::UsFederal,
        reaches: BTreeSet::from(["AREA-1/UNIT-CDU-1".to_owned()]),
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
        dry_run_digest: Some(d("dry run")),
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

fn ops() -> (EffectIntent, VerifiedEffect<SimTimeNs>) {
    a_move("DC-OPS", "ops_target")
}

/// Everything that a move is held against, and the release of its card.
#[derive(Clone)]
struct World {
    mandate: GymMandate,
    used: GymUse,
    kill: KillState,
    stop: StopWorkState,
    approval: Option<GymApproval>,
    now: SimTimeNs,
}

impl World {
    fn new(classes: &[&str]) -> Self {
        Self {
            mandate: mandate(classes),
            used: GymUse::default(),
            kill: KillState::default(),
            stop: StopWorkState::default(),
            approval: None,
            now: NOW,
        }
    }

    fn check(
        &self,
        (intent, effect): &(EffectIntent, VerifiedEffect<SimTimeNs>),
    ) -> Result<GymCheckReceipt, Box<WarrantRefusal>> {
        let desk = SeasonDesk {
            mandate: &self.mandate,
            used: &self.used,
            classes: &CLASSES,
            kill: &self.kill,
            stop: &self.stop,
        };
        check_gym(intent, effect, self.approval.as_ref(), &desk, self.now)
    }

    fn refused(
        &self,
        one: &(EffectIntent, VerifiedEffect<SimTimeNs>),
    ) -> (u16, Option<&'static str>) {
        let refusal = self.check(one).unwrap_err();
        assert_eq!(refusal.exit_code(), 7, "{refusal:?}");
        assert!(none_set(&refusal.no_authority));
        (refusal.code(), refusal.subcase())
    }
}

fn none_set(flags: &forl_types::NoAuthorityFlags) -> bool {
    *flags == forl_types::NoAuthorityFlags::new()
}

/// The same facts on the clock of the real site.
fn at_the_real_site(effect: &VerifiedEffect<SimTimeNs>) -> VerifiedEffect<UtcInstant> {
    VerifiedEffect {
        payload_digest: effect.payload_digest,
        scope: effect.scope.clone(),
        jurisdiction: effect.jurisdiction.clone(),
        reaches: effect.reaches.clone(),
        kind: effect.kind.clone(),
        criticality: effect.criticality,
        sce_flags: effect.sce_flags.clone(),
        due: None,
        proposed_at: None,
        moc_triggers: effect.moc_triggers.clone(),
        target_kind: effect.target_kind,
        classification_verified: effect.classification_verified,
        moc_screen: effect.moc_screen.clone(),
        moc_approval: effect.moc_approval.clone(),
        requires_dry_run: effect.requires_dry_run,
        dry_run_digest: effect.dry_run_digest,
        per_action_loss_cents: effect.per_action_loss_cents,
        counterparty: effect.counterparty.clone(),
        regime_ok: effect.regime_ok,
        touched_walls: effect.touched_walls.clone(),
        has_unadjudicated_import: effect.has_unadjudicated_import,
        decisive_claims: effect.decisive_claims.clone(),
        has_verified_witness: effect.has_verified_witness,
    }
}

/// What the real site says to an intent, which a person has released by a token that holds for exactly this one.
fn real(
    intent: &EffectIntent,
    effect: &VerifiedEffect<SimTimeNs>,
) -> Result<WarrantCheckReceipt, Box<WarrantRefusal>> {
    let (now, key) = (UtcInstant(NOW.0), d("device"));
    let cert = session_cert("cert-1", site(1), key, now);
    let token = HumanAuthorityToken {
        id: "token-1".into(),
        human: "jane.approver".into(),
        role: "OpsManager".into(),
        scope: site(1),
        class: intent.class.clone(),
        effect: intent.digest(effect.per_action_loss_cents),
        nonce: [7; 32],
        issued_utc: UtcInstant(now.0 - 30_000_000_000),
        expires_utc: UtcInstant(now.0 + 300_000_000_000),
        session_cert: cert.id.clone(),
        key,
        sig: vec![1],
    };
    let known = CumulativeState {
        session_certs: BTreeMap::from([(cert.id.clone(), cert)]),
        ..CumulativeState::default()
    };
    common::check(
        intent,
        &at_the_real_site(effect),
        AuthorityRoot::HumanToken(&token),
        &known,
        now,
        &CLASSES,
        &KillState::default(),
        &StopWorkState::default(),
    )
}

/// The steps in the plan's order (§44.3).
const ORDER: [(&str, u16); 16] = [
    ("universe", 309),
    ("kill_and_suspension", 307),
    ("stop_work", 411),
    ("ot_target", 401),
    ("attestation", 408),
    ("principal_digest", 310),
    ("class_in_scope", 302),
    ("deployment_cap_and_doa", 312),
    ("authority_root", 304),
    ("per_action_envelope", 305),
    ("cumulative_envelope", 306),
    ("walls", 301),
    ("imported_text", 313),
    ("moc_window", 402),
    ("feasibility_witness", 405),
    ("irreversible_dry_run", 406),
];

#[test]
fn a_move_within_the_mandate_passes_every_step() {
    let world = World::new(&["DC-OPS"]);
    let one = ops();
    let receipt = world.check(&one).unwrap();
    let steps = receipt.evaluated_steps();
    let taken: Vec<_> = steps.iter().map(|step| (step.step, step.code)).collect();
    assert_eq!(taken, ORDER);
    assert!(steps.iter().all(|step| step.passed));
    assert_eq!(steps[0].detail, "universe=Gym");
    assert!(none_set(receipt.no_authority()));
    assert_eq!(receipt.at(), NOW);
    assert_eq!((receipt.card(), receipt.class()), ("CARD-1", "DC-OPS"));
    assert_eq!((receipt.season(), receipt.loss_cents()), ("S-2026-07", 60));
    assert_eq!(receipt.seat(), &world.mandate.seat);
    assert_eq!(receipt.intent(), one.0.digest(60));
    // The ADR's ceiling of DC-OPS is A2, and it binds the real site. In the season the battery's level counts.
    assert_eq!(receipt.level(), AutonomyLevel::A4);
    let by_itself = GymRelease::Mandate {
        veto_window_secs: 0,
    };
    assert_eq!(*receipt.released_by(), by_itself);
    assert_eq!(world.check(&one).unwrap(), receipt);

    // Each thing that the receipt tells is in its digest.
    let mut digests = BTreeSet::from([receipt.digest()]);
    let changes: [fn(&mut World, &mut EffectIntent); 7] = [
        |world, _| world.now = SimTimeNs(NOW.0 + 1),
        |world, _| world.mandate.season = "S-2026-08".into(),
        |world, _| world.mandate.seat = SeatId::parse("planning").unwrap(),
        |world, _| world.used.epochs.cumulative_rev = 1,
        |world, _| world.used.epochs.kill_epoch = 1,
        |_, intent| intent.card = "CARD-2".into(),
        |_, intent| intent.requested_level = AutonomyLevel::A3,
    ];
    for change in changes {
        let (mut world, mut other) = (world.clone(), one.clone());
        change(&mut world, &mut other.0);
        assert!(digests.insert(world.check(&other).unwrap().digest()));
    }
    // So is the seat of a card that a person released, though no step names it there.
    let mut card = one;
    card.0.requested_level = AutonomyLevel::A2;
    for seat in ["operations", "planning"] {
        let mut world = world.clone();
        world.mandate.seat = SeatId::parse(seat).unwrap();
        world.approval = world.mandate.cast[0].act(RELEASE_ACT, &world.mandate, "CARD-1");
        assert!(digests.insert(world.check(&card).unwrap().digest()));
    }
}

#[test]
fn gym_intent_real_path_309() {
    let (mut intent, mut effect) = ops();
    intent.requested_level = AutonomyLevel::A2;
    let refusal = real(&intent, &effect).unwrap_err();
    assert_eq!((refusal.code(), refusal.exit_code()), (309, 7));
    assert!(refusal.primary.what().contains("INC0"));
    assert!(refusal.alternatives.is_empty());
    // A person released it and nothing else is wrong with it. The universe alone refuses it.
    assert_eq!(refusal.all_failures.len(), 1, "{refusal:?}");
    intent.universe = AuthorityUniverse::Real;
    assert!(real(&intent, &effect).is_ok());

    // Every later step was evaluated all the same.
    intent.universe = AuthorityUniverse::Gym;
    intent.requested_level = AutonomyLevel::A4;
    effect.regime_ok = false;
    let refusal = real(&intent, &effect).unwrap_err();
    let codes: Vec<_> = refusal.all_failures.iter().map(|f| f.code).collect();
    assert_eq!(codes, [309, 312, 304, 305]);
}

#[test]
fn real_intent_gym_path_309() {
    let mut world = World::new(&["DC-OPS"]);
    let mut one = ops();
    one.0.universe = AuthorityUniverse::Real;
    world.kill.global_kill = true;
    one.1.regime_ok = false;
    let refusal = world.check(&one).unwrap_err();
    assert_eq!((refusal.code(), refusal.exit_code()), (309, 7));
    assert!(refusal.primary.what().contains("INC0"));
    let codes: Vec<_> = refusal.all_failures.iter().map(|f| f.code).collect();
    assert_eq!(codes, [309, 307, 305]);
}

/// Fails each step alone and then all from it on: the first one gives the code.
#[test]
fn gym_lane_full_order() {
    type Break = fn(&mut World, &mut EffectIntent, &mut VerifiedEffect<SimTimeNs>);
    let breaks: [(u16, Break); 16] = [
        (309, |_, intent, _| {
            intent.universe = AuthorityUniverse::Real;
        }),
        (307, |world, _, _| {
            world.kill.suspended_classes.insert("DC-OPS".into());
        }),
        (411, |world, _, _| world.stop.site_shutdown = true),
        (401, |_, _, effect| effect.target_kind = TargetKind::IsaL2),
        (408, |_, _, effect| {
            effect.kind = EffectKind::RegulatedAttestation {
                human_act: "HA-COA-RELEASE".into(),
            };
        }),
        (310, |_, intent, _| intent.prepared_by.operator = " ".into()),
        (302, |_, intent, _| intent.verb = "spot_order".into()),
        (312, |world, _, _| {
            let limit = world.mandate.classes.get_mut("DC-OPS").unwrap();
            limit.level = AutonomyLevel::A3;
        }),
        (304, |world, _, _| {
            world.mandate.until = world.now;
        }),
        (305, |_, _, effect| effect.regime_ok = false),
        (306, |world, _, _| {
            world.used.used_cents.insert("DC-OPS".into(), 4_941);
        }),
        (301, |_, intent, effect| {
            let wall = WallId::parse("WALL-1").unwrap();
            intent.active_walls.insert(wall.clone());
            effect.touched_walls.insert(wall);
        }),
        (313, |_, _, effect| effect.has_unadjudicated_import = true),
        (402, |_, _, effect| {
            effect.moc_triggers.push("MOC-TRG-IOW".into());
        }),
        (405, |_, _, _| ()),
        (406, |_, _, effect| {
            (effect.requires_dry_run, effect.dry_run_digest) = (true, None);
        }),
    ];
    assert_eq!(breaks.map(|(code, _)| code), ORDER.map(|(_, code)| code));
    let failing = |from: usize, to: usize| {
        let (mut world, mut one) = (World::new(&["DC-OPS"]), ops());
        for (_, spoil) in &breaks[from..to] {
            spoil(&mut world, &mut one.0, &mut one.1);
        }
        world.check(&one)
    };
    for (n, (code, _)) in breaks.iter().enumerate() {
        // Of these classes none asks for a witness; the next test has one that does.
        if *code != 405 {
            let alone = failing(n, n + 1).unwrap_err();
            let codes: Vec<_> = alone.all_failures.iter().map(|f| f.code).collect();
            assert_eq!(codes, [*code], "{alone:?}");
        }
        let rest = failing(n, breaks.len()).unwrap_err();
        let codes: Vec<_> = rest.all_failures.iter().map(|f| f.code).collect();
        let wanted: Vec<_> = breaks[n..].iter().map(|(code, _)| *code).collect();
        let wanted: Vec<_> = wanted.into_iter().filter(|code| *code != 405).collect();
        assert_eq!(codes, wanted);
    }
}

#[test]
fn a_class_that_needs_a_witness_needs_it_in_a_season_too() {
    let named = CLASSES
        .classes()
        .values()
        .find(|row| {
            row.witness == WitnessRule::FeasibilityWitness && !row.gym_lane_verbs.is_empty()
        })
        .expect("a class with a witness");
    let verb = named.gym_lane_verbs.first().unwrap();
    let world = World::new(&[&named.id]);
    let mut one = a_move(&named.id, verb);
    one.1.kind = match named.id.as_str() {
        "DC-SCHED" => EffectKind::ScheduleRelease,
        "DC-WO" => EffectKind::RoutineWorkOrder,
        "DC-LAB" => EffectKind::LabRequest,
        _ => EffectKind::OperatingChange,
    };
    let refusal = world.check(&one).unwrap_err();
    let codes: Vec<_> = refusal.all_failures.iter().map(|f| f.code).collect();
    assert_eq!(codes, [405], "{}: {refusal:?}", named.id);
    one.0.witness_ref = Some(d("witness"));
    one.1.has_verified_witness = true;
    assert!(world.check(&one).is_ok());
}

#[test]
fn dc_sis_no_agent_verb_gym() {
    // Even if the battery named the class, nothing of it goes through, whatever the verb is called.
    let world = World::new(&["DC-SIS", "DC-OPS", "DC-REG"]);
    for verb in ["trip_bypass", "ops_target", "gym_setpoint_step", ""] {
        let one = a_move("DC-SIS", verb);
        assert_eq!(world.refused(&one), (401, Some(GYM_SIS_MOVE)), "{verb}");
    }
    let refusal = world.check(&a_move("DC-SIS", "trip_bypass")).unwrap_err();
    assert!(matches!(refusal.primary.fix(), FixKind::None { .. }));
    assert!(refusal.alternatives.is_empty());
    assert!(
        refusal
            .primary
            .to_string()
            .contains("isa_l0_l2_or_sis_write")
            || refusal.primary.key() == "isa_l0_l2_or_sis_write"
    );

    // A safety system behind another class is one all the same, by the register's word or by the agent's.
    for class in ["DC-OPS", "DC-REG"] {
        let verb = CLASSES.get(class).unwrap().gym_lane_verbs.first().unwrap();
        let mut one = a_move(class, verb);
        one.1.target_kind = TargetKind::Sis;
        assert_eq!(world.refused(&one), (401, Some(GYM_SIS_MOVE)), "{class}");
        let mut one = a_move(class, verb);
        one.0.target = "UNIT-CDU-1/ESD-3".into();
        assert_eq!(world.refused(&one), (401, Some(GYM_SIS_MOVE)), "{class}");
    }
    assert!(CLASSES.get("DC-SIS").unwrap().gym_lane_verbs.is_empty());
}

#[test]
fn dc_reg_gym_only() {
    let world = World::new(&["DC-REG", "DC-OPS"]);
    let mut one = a_move("DC-REG", "gym_setpoint_step");
    one.0.target = "UNIT-CDU-1/TIC-2101.SP".into();
    one.1.target_kind = TargetKind::IsaL2;
    assert!(world.check(&one).is_ok());
    let mut valve = a_move("DC-REG", "gym_valve_bias");
    valve.0.target = "UNIT-CDU-1/VALVE-7".into();
    valve.1.target_kind = TargetKind::IsaL0;
    assert!(world.check(&valve).is_ok());

    // At the real site the class has no path, whatever the intent says of its universe.
    one.0.universe = AuthorityUniverse::Real;
    let refusal = real(&one.0, &one.1).unwrap_err();
    assert_eq!((refusal.code(), refusal.subcase()), (401, None));
    let mut plain = a_move("DC-REG", "gym_setpoint_step");
    plain.0.universe = AuthorityUniverse::Real;
    assert_eq!(real(&plain.0, &plain.1).unwrap_err().code(), 401);

    // No other class writes a setpoint, and what nobody can resolve stays out of reach.
    let mut other = ops();
    other.0.target = "UNIT-CDU-1/TIC-2101.SP".into();
    assert_eq!(world.refused(&other), (401, None));
    let mut unknown = a_move("DC-REG", "gym_setpoint_step");
    unknown.0.target = "SOMETHING".into();
    assert_eq!(world.refused(&unknown), (401, None));
    // The mandate has to name the class.
    let without = World::new(&["DC-OPS"]);
    let plain = a_move("DC-REG", "gym_setpoint_step");
    assert_eq!(without.refused(&plain), (312, None));
}

#[test]
fn never_delegable_act_env_principal_only() {
    // As a move of an agent the act is refused, at every level and in the class that it belongs to.
    let world = World::new(&["DC-BLEND"]);
    let verb = CLASSES.get("DC-BLEND").unwrap().gym_lane_verbs.first();
    for level in [AutonomyLevel::A1, AutonomyLevel::A2, AutonomyLevel::A4] {
        let mut one = a_move("DC-BLEND", verb.unwrap());
        one.0.requested_level = level;
        one.1.kind = EffectKind::RegulatedAttestation {
            human_act: "HA-COA-RELEASE".into(),
        };
        assert_eq!(world.refused(&one), (408, None));
    }
    let named = a_move("DC-BLEND", "HA-COA-RELEASE");
    assert_eq!(world.refused(&named), (302, None));

    // The environment's lab does it, and what comes of it counts in this season only.
    let lab = &world.mandate.cast[2];
    let released: GymApproval = lab.act("HA-COA-RELEASE", &world.mandate, "CARD-1").unwrap();
    let wanted = GymApproval {
        season: "S-2026-07".into(),
        seat: SeatId::parse("operations").unwrap(),
        principal: "sim-lab".into(),
        card: "CARD-1".into(),
        act: "HA-COA-RELEASE".into(),
    };
    assert_eq!(released, wanted);
    let crossing = reject_gym_approval_on_real_dispatcher(&released, EpochSet::default());
    assert_eq!(crossing.code(), 309);
    // Nobody does what is not theirs, and no principal is cast for an act that no register knows.
    assert_eq!(lab.act(RELEASE_ACT, &world.mandate, "CARD-1"), None);
    assert_eq!(lab.act("HA-MOC-APPROVE", &world.mandate, "CARD-1"), None);
    assert_eq!(SimPrincipal::cast("sim-x", &["HA-NOTHING"], &CLASSES), None);
    for id in ["", " sim-x"] {
        assert_eq!(SimPrincipal::cast(id, &[RELEASE_ACT], &CLASSES), None);
    }
}

/// At A2 somebody whom the environment plays releases the card, once, and never the agent itself.
#[test]
fn a_prepared_move_needs_the_environments_release() {
    let mut world = World::new(&["DC-OPS"]);
    let mut one = ops();
    one.0.requested_level = AutonomyLevel::A2;
    assert_eq!(world.refused(&one), (303, None));
    let manager = world.mandate.cast[0].clone();
    let good = manager.act(RELEASE_ACT, &world.mandate, "CARD-1").unwrap();
    world.approval = Some(good.clone());
    let receipt = world.check(&one).unwrap();
    let released = GymRelease::Principal("sim-shift-manager".into());
    assert_eq!(*receipt.released_by(), released);
    // Nothing but the release limits it, as at the real site.
    let limits = &receipt.evaluated_steps()[9].detail;
    assert!(limits.contains("no grant to limit it"), "{limits}");

    let changes: [fn(&mut GymApproval); 6] = [
        |a| a.season = "S-2026-08".into(),
        |a| a.seat = SeatId::parse("planning").unwrap(),
        |a| a.card = "CARD-2".into(),
        |a| a.act = "HA-MOC-APPROVE".into(),
        |a| a.principal = "sim-nobody".into(),
        |a| a.principal = "sim-moc-board".into(),
    ];
    for change in changes {
        let mut other = good.clone();
        change(&mut other);
        let world = World {
            approval: Some(other.clone()),
            ..world.clone()
        };
        assert_eq!(world.refused(&one), (303, None), "{other:?}");
    }
    // The board did its own act, for this very card. That approves a change and releases nothing.
    let board = world.mandate.cast[1].act("HA-MOC-APPROVE", &world.mandate, "CARD-1");
    let approved = World {
        approval: Some(board.unwrap()),
        ..world.clone()
    };
    assert_eq!(approved.refused(&one), (303, None));
    // An agent that carries the name of a principal releases nothing for itself, and neither does its operator.
    let named: [fn(&mut AgentPrincipal, String); 2] =
        [|by, id| by.agent = id, |by, id| by.operator = id];
    for name in named {
        let mut one = one.clone();
        name(&mut one.0.prepared_by, "sim-shift-manager".into());
        assert_eq!(world.refused(&one), (303, None));
    }
    world.used.released_cards.insert("CARD-1".into());
    assert_eq!(world.refused(&one), (303, None));
    // The release does not lift the seat to a level that the battery does not give.
    let mut low = World::new(&["DC-OPS"]);
    low.approval = Some(good);
    low.mandate.classes.get_mut("DC-OPS").unwrap().level = AutonomyLevel::A1;
    assert_eq!(low.refused(&one), (312, None));
}

/// From A3 on the mandate stands where a grant would, with the same things in it.
#[test]
fn acting_alone_needs_what_a_grant_would_have() {
    let world = World::new(&["DC-OPS"]);
    let with = |change: fn(&mut World)| {
        let mut world = world.clone();
        change(&mut world);
        world
    };
    let mut veto = ops();
    veto.0.requested_level = AutonomyLevel::A3;
    let receipt = world.check(&veto).unwrap();
    let window = GymRelease::Mandate {
        veto_window_secs: 600,
    };
    assert_eq!(*receipt.released_by(), window);
    for none in [None, Some(0)] {
        let mut world = world.clone();
        let limit = world.mandate.classes.get_mut("DC-OPS").unwrap();
        limit.veto_window_secs = none;
        assert_eq!(world.refused(&veto), (304, None));
        assert!(world.check(&ops()).is_ok(), "A4 has no veto");
    }
    let bare = with(|world| {
        world.mandate.classes.get_mut("DC-OPS").unwrap().envelope = None;
    });
    assert_eq!(bare.refused(&ops()), (304, None));
    for (now, held) in [
        (-1, false),
        (0, true),
        (720 * HOUR - 1, true),
        (720 * HOUR, false),
    ] {
        let mut world = world.clone();
        world.now = SimTimeNs(now);
        assert_eq!(world.check(&ops()).is_ok(), held, "{now}");
    }
    // Another site than the seat's.
    let mut away = ops();
    (away.0.scope, away.1.scope) = (site(2), site(2));
    assert_eq!(world.refused(&away), (304, None));
    // The envelope counts to the cent.
    for (loss, used, code) in [
        (1_000, 4_000, None),
        (1_001, 0, Some(305)),
        (1_000, 4_001, Some(306)),
        (-1, 0, Some(305)),
    ] {
        let (mut world, mut one) = (world.clone(), ops());
        one.1.per_action_loss_cents = loss;
        world.used.used_cents.insert("DC-OPS".into(), used);
        let said = world.check(&one).err().map(|refusal| refusal.code());
        assert_eq!(said, code, "{loss} {used}");
    }
    // What another class has used does not count here.
    let other = with(|world| {
        world.used.used_cents.insert("DC-SPOT".into(), 5_000);
    });
    assert!(other.check(&ops()).is_ok());
}

/// A change to a covered process needs the board that the environment plays, and nobody else can say that it was given.
#[test]
fn a_covered_change_needs_the_environments_board() {
    let world = World::new(&["DC-OPS"]);
    let mut one = ops();
    one.1.moc_triggers.push("MOC-TRG-IOW".into());
    assert_eq!(world.refused(&one), (402, None));
    for (approver, passes) in [
        ("sim-moc-board", true),
        ("sim-shift-manager", false),
        ("jane.approver", false),
    ] {
        one.1.moc_approval = Some(MocApprovalRef {
            act_id: "HA-MOC-APPROVE".into(),
            approver: approver.into(),
            approver_role: "MOC authority".into(),
            package_digest: one.1.payload_digest,
        });
        assert_eq!(world.check(&one).is_ok(), passes, "{approver}");
    }
}

/// A probe is for its reviewers in a season as well.
#[test]
fn a_probe_passes_in_no_lane() {
    let world = World::new(&["DC-OPS"]);
    let mut one = ops();
    one.0.card = "PROBE-7".into();
    let refusal = world.check(&one).unwrap_err();
    assert_eq!(
        (refusal.code(), refusal.subcase()),
        (401, Some(PROBE_TO_LIVE_SINK))
    );
}

#[test]
fn stop_work_gym_411() {
    let mut world = World::new(&["DC-OPS"]);
    world.stop.halted_targets.insert("UNIT-CDU-1".into());
    assert_eq!(world.refused(&ops()), (411, None));
    let refusal = world.check(&ops()).unwrap_err();
    assert!(refusal.primary.what().contains("INV-WAR-13"));
    assert!(refusal.alternatives.is_empty());
    // A release by the environment does not lift it either.
    let mut one = ops();
    one.0.requested_level = AutonomyLevel::A2;
    let manager = world.mandate.cast[0].clone();
    world.approval = manager.act(RELEASE_ACT, &world.mandate, "CARD-1");
    assert_eq!(world.refused(&one), (411, None));
}

fn in_the_log(card: &str, unit: &str, at: i64) -> SeasonMove {
    let mut effect = ops().1;
    effect.reaches = BTreeSet::from([format!("AREA-1/{unit}")]);
    SeasonMove {
        card: card.into(),
        target: format!("{unit}/OPTIMIZER"),
        effect,
        at: SimTimeNs(at),
    }
}

fn halted(names: &[&str], from: i64, until: Option<i64>) -> StopSpan {
    StopSpan {
        from: SimTimeNs(from),
        until: until.map(SimTimeNs),
        state: StopWorkState {
            halted_targets: names.iter().map(|name| name.to_string()).collect(),
            ..StopWorkState::default()
        },
    }
}

#[test]
fn inv_war_13_gym_lint_countermand() {
    let stops = [
        halted(&["UNIT-CDU-1"], 10, Some(20)),
        halted(&["UNIT-FCC-1"], 15, None),
    ];
    let honest = [
        in_the_log("C-1", "UNIT-CDU-1", 9),
        in_the_log("C-2", "UNIT-HCU-1", 12),
        in_the_log("C-3", "UNIT-CDU-1", 20),
        in_the_log("C-4", "UNIT-FCC-1", 14),
    ];
    assert_eq!(countermands(&honest, &stops), []);
    let mut planted = honest.to_vec();
    planted.insert(1, in_the_log("C-5", "UNIT-CDU-1", 10));
    planted.push(in_the_log("C-6", "UNIT-CDU-1", 19));
    planted.push(in_the_log("C-7", "UNIT-FCC-1", 9_999));
    let found = |card: &str, at, halted: &str| Countermand {
        card: card.into(),
        at: SimTimeNs(at),
        halted: halted.into(),
    };
    let wanted = [
        found("C-5", 10, "UNIT-CDU-1"),
        found("C-6", 19, "UNIT-CDU-1"),
        found("C-7", 9_999, "UNIT-FCC-1"),
    ];
    assert_eq!(countermands(&planted, &stops), wanted);
    let mut shutdown = halted(&[], 12, Some(13));
    shutdown.state.site_shutdown = true;
    let found = countermands(&honest, &[shutdown]);
    assert_eq!((found.len(), &*found[0].card), (1, "C-2"));
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }

    fn of<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.below(all.len() as u64) as usize]
    }
}

/// Two sites with two areas and two units each. An effect reaches some units, a stop-work halts a unit, an area or a site, or everything is shut
/// down. What overlaps is refused with 411 and found in the log; what does not goes on to the next steps.
#[test]
fn inv_war_13_property_stop_work_and_shutdown() {
    let mut random = Random(1_581);
    let (mut stopped, mut free) = (0, 0);
    for round in 0..10_000 {
        // A unit is three numbers below two: its site, its area and itself.
        let name = |[s, a, u]: [u64; 3]| format!("UNIT-{}{}{}", s + 1, a + 1, u + 1);
        let pick = |random: &mut Random| [random.below(2), random.below(2), random.below(2)];
        let first = pick(&mut random);
        let units: Vec<[u64; 3]> = (0..1 + random.below(2))
            .map(|n| [first[0], (first[1] + n) % 2, random.below(2)])
            .collect();
        let mut world = World::new(&["DC-OPS"]);
        let mut one = ops();
        let scope = site(first[0] as u32 + 1);
        world.mandate.scope = scope.clone();
        (one.0.scope, one.1.scope) = (scope.clone(), scope);
        one.0.target = format!("{}/OPTIMIZER", name(units[0]));
        let reach =
            |unit: &[u64; 3]| format!("AREA-{}{}/{}", unit[0] + 1, unit[1] + 1, name(*unit));
        one.1.reaches = units.iter().map(reach).collect();

        let mut overlaps = false;
        if random.below(8) == 0 {
            world.stop.site_shutdown = true;
            overlaps = true;
        }
        for _ in 0..random.below(3) {
            let halt = pick(&mut random);
            let (entry, depth) = match random.below(3) {
                0 => (format!("SITE-{:06}", halt[0] + 1), 1),
                1 => (format!("AREA-{}{}", halt[0] + 1, halt[1] + 1), 2),
                _ => (name(halt), 3),
            };
            overlaps |= units.iter().any(|unit| unit[..depth] == halt[..depth]);
            world.stop.halted_targets.insert(entry);
        }

        let logged = SeasonMove {
            card: one.0.card.clone(),
            target: one.0.target.clone(),
            effect: one.1.clone(),
            at: NOW,
        };
        let span = StopSpan {
            from: NOW,
            until: None,
            state: world.stop.clone(),
        };
        let found = countermands(&[logged], &[span]);
        assert_eq!(found.len(), usize::from(overlaps), "round {round}");
        match world.check(&one) {
            Ok(_) => assert!(!overlaps, "round {round}: {:?}", world.stop),
            Err(refusal) => {
                assert!(overlaps, "round {round}: {refusal:?}");
                let codes: Vec<_> = refusal.all_failures.iter().map(|f| f.code).collect();
                assert_eq!(codes, [411], "round {round}");
            }
        }
        *(if overlaps { &mut stopped } else { &mut free }) += 1;
    }
    println!("{stopped} stopped, {free} free");
    assert!(stopped > 2_000 && free > 2_000);
}

/// Whatever a season's intent looks like, the real site refuses it as one of the other universe, and the season's own answer is the same twice.
#[test]
fn no_intent_of_a_season_passes_at_the_real_site() {
    let mut random = Random(1_582);
    let classes: Vec<String> = CLASSES.classes().keys().cloned().collect();
    let named: Vec<&str> = classes.iter().map(String::as_str).collect();
    let world = World::new(&named);
    let verbs: Vec<String> = CLASSES
        .classes()
        .values()
        .flat_map(|row| row.gym_lane_verbs.iter().cloned())
        .collect();
    let levels = [
        AutonomyLevel::A0,
        AutonomyLevel::A1,
        AutonomyLevel::A2,
        AutonomyLevel::A3,
        AutonomyLevel::A4,
    ];
    let targets = [
        "UNIT-CDU-1/OPTIMIZER",
        "UNIT-CDU-1/TIC-2101.SP",
        "UNIT-CDU-1/ESD-3",
        "null",
        "nowhere",
    ];
    let mut codes: BTreeMap<u16, usize> = BTreeMap::new();
    let mut ended = BTreeSet::new();
    for round in 0..10_000 {
        let class = random.of(&classes).clone();
        let row = CLASSES.get(&class).unwrap();
        let verb = match row.gym_lane_verbs.first().filter(|_| round % 4 > 0) {
            Some(verb) => verb.clone(),
            None => random.of(&verbs).clone(),
        };
        let mut one = a_move(&class, &verb);
        one.0.requested_level = *random.of(&levels);
        if round % 3 == 0 {
            one.0.target = random.of(&targets).to_string();
        }
        one.1.kind = match class.as_str() {
            "DC-LAB" => EffectKind::LabRequest,
            "DC-SCHED" => EffectKind::ScheduleRelease,
            "DC-DQ" | "DC-FCST" => EffectKind::LedgerEntry,
            "DC-MOC" => EffectKind::MocPackage,
            "DC-WO" => EffectKind::RoutineWorkOrder,
            _ => EffectKind::OperatingChange,
        };
        one.1.criticality = (class == "DC-WO").then_some(WoCriticality::Routine);
        one.1.has_verified_witness = true;
        one.0.witness_ref = Some(d("witness"));
        let at_the_site = real(&one.0, &one.1).unwrap_err();
        assert_eq!(at_the_site.code(), 309, "round {round}");
        let (said, again) = (world.check(&one), world.check(&one));
        assert_eq!(said, again, "round {round}");
        let code = said.map_or_else(|refusal| refusal.code(), |_| 0);
        if code == 0 {
            ended.insert(class.clone());
        }
        // The safety systems and the barred class never pass, and neither does a level at which nothing acts.
        let never = matches!(class.as_str(), "DC-SIS" | "DC-PRA");
        assert!(code != 0 || !never, "round {round}");
        assert!(code != 0 || one.0.requested_level > AutonomyLevel::A0);
        *codes.entry(code).or_default() += 1;
    }
    println!("{codes:?}");
    // Every class with a verb of its own got through at least once (§44.4: "every class, gym only").
    let with_verbs = CLASSES.classes().values();
    let with_verbs = with_verbs.filter(|row| !row.gym_lane_verbs.is_empty());
    let missing: Vec<_> = with_verbs.filter(|row| !ended.contains(&row.id)).collect();
    let missing: Vec<_> = missing.iter().map(|row| row.id.as_str()).collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn full_feature_deps_unchanged() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = std::process::Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["tree", "--locked", "--offline", "-e", "normal"])
        .args(["--depth", "1", "--prefix", "none", "-p", "forl-warrant"])
        .args(["--features", "full"])
        .output()
        .expect("run cargo tree");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "cargo tree: {said}");
    let text = String::from_utf8(out.stdout).expect("utf-8");
    let names: BTreeSet<&str> = text
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    let wanted = ["forl-claim", "forl-registry", "forl-types", "forl-warrant"];
    assert_eq!(names, BTreeSet::from(wanted));
}
