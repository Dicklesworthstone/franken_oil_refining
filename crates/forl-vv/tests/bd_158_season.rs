//! BD-158 (§44.4, G08-I8): a card as `forl-gym-contract` has it goes through lane G of `forl-warrant`, and the record of the check lies in the journal
//! of `forl-store`. None of the three knows the others. `forl-gym` and the host of a season will join them like this (BD-159.2, BD-183.1).

use forl_gym_contract::{
    AuthorityClass, AutonomyRank, CardId, DecisionCardLite, DecisionClassId, EffectId, ScopeRef,
    SimPrincipalId, TypedArgs, VerbId, canon,
};
use forl_registry::Milestone;
use forl_store::{Body, Entry, Journal, Metadata, StoreError};
use forl_types::{
    AxisStamp, Digest32, QuadTemporalStamp, RightsLabel, SceFlags, SchemaId, SeatId, SeatScope,
    SimTimeNs, SiteUid, TimeAxis, WorldId,
};
use forl_warrant::{
    AgentPrincipal, AuditReceipt, AuthorityUniverse, AutonomyLevel, CheckerLog, DeploymentOption,
    EffectIntent, EffectKind, Fact, GymLimit, GymMandate, GymUse, InspectionScope, Jurisdiction,
    KillState, MocScreen, ProbeRegister, RELEASE_ACT, Request, Requester, ResponseClock,
    ResponseQuantum, SeasonDesk, SimPrincipal, SiteRegister, StopWorkState, TargetKind,
    VerifiedEffect, WarrantRegistry,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const SCHEMA: &str = "forl.warrant.audit-receipt.v1";
const NOW: SimTimeNs = SimTimeNs(100 * 3_600_000_000_000);

fn d(text: &str) -> Digest32 {
    Digest32::of("forl.test.bd158-season", text.as_bytes())
}

fn site() -> SeatScope {
    SeatScope::Site(SiteUid::parse("SITE-000001").expect("a site"))
}

fn classes() -> WarrantRegistry {
    let (classes, acts) = (
        include_bytes!("../../../registries/decision_classes.toml"),
        include_bytes!("../../../registries/human_acts.toml"),
    );
    WarrantRegistry::load_from_toml(classes, acts, DeploymentOption::A, Milestone::M1, false)
        .expect("the shipped registers load")
        .with_probes(ProbeRegister::default())
}

/// The seat asks for a little more feed, and the shift manager whom the environment plays is to release it.
fn card(level: u8) -> DecisionCardLite {
    let raise = canon::Opaque {
        schema: "forl.test.ops-target".into(),
        version: 1,
        bytes: b"UNIT-CDU-1/OPTIMIZER feed +3 m3/h".to_vec(),
    };
    DecisionCardLite {
        id: CardId::parse("CARD-1").expect("a card"),
        seat: SeatId::parse("operations").expect("a seat"),
        as_of: NOW,
        class: DecisionClassId::parse("DC-OPS").expect("a class"),
        verb: VerbId::parse("ops_target").expect("a verb"),
        args: TypedArgs(raise),
        alternatives: Vec::new(),
        slots: Vec::new(),
        flip_conditions: Vec::new(),
        authority: AuthorityClass {
            class: DecisionClassId::parse("DC-OPS").expect("a class"),
            level: AutonomyRank::new(level).expect("a level"),
            actor: forl_gym_contract::AgentPrincipal::parse("agent-7").expect("an agent"),
            approver: SimPrincipalId::parse("sim-manager").expect("somebody"),
            scope: ScopeRef(d("SITE-000001")),
            effect: EffectId::parse("feed-target").expect("an effect"),
        },
        cites: Vec::new(),
    }
}

/// What the checker is asked about a card. A level that the seat claims is no level that it has: that stands in the mandate.
fn asked(card: &DecisionCardLite) -> (EffectIntent, VerifiedEffect<SimTimeNs>) {
    let payload = Digest32::of("forl.test.ops-target", &card.args.0.bytes);
    let level = [
        AutonomyLevel::A0,
        AutonomyLevel::A1,
        AutonomyLevel::A2,
        AutonomyLevel::A3,
        AutonomyLevel::A4,
    ][usize::from(card.authority.level.get())];
    let intent = EffectIntent {
        card: card.id.as_str().into(),
        scope: site(),
        jurisdiction: Jurisdiction::UsFederal,
        class: card.class.as_str().into(),
        verb: card.verb.as_str().into(),
        requested_level: level,
        payload_digest: payload,
        target: "UNIT-CDU-1/OPTIMIZER".into(),
        prepared_by: AgentPrincipal {
            agent: card.authority.actor.as_str().into(),
            model: "m".into(),
            version_digest: d("v1"),
            harness_digest: d("h1"),
            operator: "season-host".into(),
        },
        witness_ref: None,
        universe: AuthorityUniverse::Gym,
        active_walls: BTreeSet::new(),
    };
    let register = SiteRegister {
        rev: d("site register"),
        records: BTreeMap::new(),
        windows: BTreeMap::new(),
        levels: BTreeMap::new(),
    };
    let effect = VerifiedEffect {
        payload_digest: payload,
        scope: site(),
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
        moc_screen: MocScreen::of(&[], &register),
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

/// The checker's log over the journal. `Journal::append` returns once the record is synced, which is what [`CheckerLog`] asks for.
struct Records(RefCell<Journal>);

impl CheckerLog<SimTimeNs> for Records {
    type Error = StoreError;

    fn append(&self, receipt: &AuditReceipt<SimTimeNs>) -> Result<(), StoreError> {
        let world = TimeAxis::Sim(WorldId::parse("WORLD-158").expect("a world"));
        let at = receipt.at();
        let stamp = QuadTemporalStamp::new(world, (at, at), None, at, at, None);
        let meta = Metadata {
            schema: SchemaId::parse(SCHEMA).expect("a schema's name"),
            stamp: AxisStamp::Sim(stamp.expect("one instant")),
            rights: RightsLabel::default(),
            corrects: None,
        };
        let mut journal = self.0.borrow_mut();
        let head = journal.head();
        journal.append(head, meta, &receipt.encode())?;
        Ok(())
    }
}

/// Nothing here depends on how long an answer takes. `bd_158_4` tests that.
struct AtOnce;

impl ResponseClock for AtOnce {
    fn elapsed_ns(&self) -> u64 {
        0
    }

    fn wait_until_ns(&self, _: u64) {}
}

/// A folder of its own, which goes with the test.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_card_of_a_season_leaves_its_record_in_the_real_log() {
    let name = format!("forl-vv-season-{}", std::process::id());
    let root = Scratch(std::env::temp_dir().join(name));
    std::fs::create_dir(&root.0).expect("a new folder");

    let classes = classes();
    let limit = GymLimit {
        level: AutonomyLevel::A2,
        envelope: None,
        veto_window_secs: None,
    };
    let (prepared, alone) = (card(2), card(3));
    let approver = prepared.authority.approver.as_str();
    let mandate = GymMandate {
        season: "S-2027-01".into(),
        seat: prepared.seat.clone(),
        scope: site(),
        from: SimTimeNs(0),
        until: SimTimeNs(2 * NOW.0),
        classes: [(prepared.class.as_str().to_owned(), limit)].into(),
        cast: vec![SimPrincipal::cast(approver, &[RELEASE_ACT], &classes).expect("an act")],
    };
    let desk = SeasonDesk {
        mandate: &mandate,
        used: &GymUse::default(),
        classes: &classes,
        kill: &KillState::default(),
        stop: &StopWorkState::default(),
    };
    let from = Requester {
        name: "operations".into(),
        scope: InspectionScope::default().with(site(), &Fact::ALL),
    };
    let log = Records(RefCell::new(Journal::create(&root.0).expect("a new log")));
    let ask = |card: &DecisionCardLite| {
        let (intent, effect) = asked(card);
        let released = mandate.cast[0].act(RELEASE_ACT, &mandate, card.id.as_str());
        let request = Request {
            from: &from,
            log: &log,
            clock: &AtOnce,
            quantum: ResponseQuantum::from_ns(1).expect("a beat"),
        };
        let answer = request.check_gym(&intent, &effect, released.as_ref(), &desk, NOW);
        answer.expect("the log takes it")
    };

    // The manager releases the card at the level that the seat has. Claiming more in the card changes nothing about that.
    let passed = ask(&prepared);
    let receipt = passed.passed().expect("it passes").digest();
    let refused = ask(&alone);
    let code = refused.refusal().expect("it is refused").code().value();
    assert_eq!((refused.passed().is_some(), code), (false, 312));

    // The process ends, and another one reads what the disk has.
    drop(log);
    let mut journal = Journal::open(&root.0).expect("the log opens");
    let mut rows = Vec::new();
    for seq in 1..=journal.head().seq {
        let record = journal.read(seq).expect("a whole record");
        let Entry::Data { meta, body } = record.expect("it is there").entry else {
            continue;
        };
        assert_eq!(meta.schema.as_str(), SCHEMA);
        let bytes = match body {
            Body::Inline(bytes) => bytes,
            Body::Cas(blob) => journal.blobs().read(blob).expect("its blob"),
        };
        rows.push(AuditReceipt::<SimTimeNs>::decode(&bytes).expect("an audit receipt"));
    }
    let [first, second] = rows.as_slice() else {
        panic!("{rows:?}")
    };
    for row in &rows {
        let season = row.season().expect("a season");
        assert_eq!(season, ("S-2027-01", &prepared.seat));
        assert_eq!((row.card(), row.at()), (prepared.id.as_str(), NOW));
        assert_eq!(row.requester(), "operations");
    }
    assert_eq!((first.passed(), first.failures().len()), (Some(receipt), 0));
    assert_eq!(second.passed(), None);
    assert_eq!(second.failures()[0].refusal().code().value(), code);
}
