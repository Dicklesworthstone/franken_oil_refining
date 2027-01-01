//! BD-158.4, INV-WAR-20: every check leaves one whole record in the log, and its caller sees only what it may inspect. Two worlds that differ in
//! nothing but hidden records give the same answer, byte for byte and at the same moment. That a caller cannot get at the record stands in
//! `src/audit.rs`, where it does not compile.

use forl_claim::{
    Additivity, Claim, ClaimId, ClaimKind, ClaimOrigin, EpistemicTag, EvidenceLane, IntervalKind,
    LaneSet, Representation, Statement, SubjectWorld, Vouch,
};
use forl_registry::Milestone;
use forl_types::{
    AxisStamp, Digest32, FixKind, QuadTemporalStamp, Refusal, RightsLabel, SceFlagId, SceFlags,
    SeatId, SeatScope, SimTimeNs, SiteUid, TimeAxis, UtcInstant, WallId, WoCriticality,
};
use forl_warrant::*;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

mod common;
use common::{AnySignature, check, register, session_cert, shipped, unchanged};

const HOUR: i64 = 3_600_000_000_000;
const NOW: UtcInstant = UtcInstant(1_750_000_000_000_000_000);
const IN_THE_SEASON: SimTimeNs = SimTimeNs(100 * HOUR);
const BEAT: u64 = 50_000_000;

static AT_THE_SITE: LazyLock<WarrantRegistry> =
    LazyLock::new(|| shipped(DeploymentOption::C, Milestone::M5));
static IN_LANE_G: LazyLock<WarrantRegistry> =
    LazyLock::new(|| shipped(DeploymentOption::A, Milestone::M1));

/// The steps of §44.3, and the records that each one reads beside what the caller brings along. The second writing of that table.
const READS: [(&str, &[Fact]); 16] = {
    use Fact::{Equipment, Grants, Moc, StopWork};
    [
        ("universe", &[]),
        ("kill_and_suspension", &[Grants]),
        ("stop_work", &[StopWork, Equipment]),
        ("ot_target", &[Equipment]),
        ("attestation", &[]),
        ("principal_digest", &[Grants]),
        ("class_in_scope", &[Equipment, Grants, Moc]),
        ("deployment_cap_and_doa", &[Equipment, Grants]),
        ("authority_root", &[Equipment, Grants]),
        ("per_action_envelope", &[Grants]),
        ("cumulative_envelope", &[Grants]),
        ("walls", &[Grants]),
        ("imported_text", &[]),
        ("moc_window", &[Equipment, Moc]),
        ("feasibility_witness", &[]),
        ("irreversible_dry_run", &[]),
    ]
};

fn d(text: &str) -> Digest32 {
    Digest32::of("forl.test.bd158-4", text.as_bytes())
}

fn site(n: u32) -> SeatScope {
    SeatScope::Site(SiteUid::parse(&format!("SITE-{n:06}")).unwrap())
}

/// A forecast without a calibration of its own. From A3 on it decides nothing (213, forl-claim's).
static FORECAST: LazyLock<DecisiveClaim> = LazyLock::new(|| {
    struct Everything;
    impl Vouch for Everything {
        fn has_record(&self, _: Digest32, _: &str) -> bool {
            true
        }
        fn issued(&self, _: ClaimId) -> bool {
            true
        }
    }
    let origin = ClaimOrigin::ModelKernel {
        inputs: Vec::new(),
        subject: SubjectWorld::Real("SITE-000001".into()),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        kind: ClaimKind::Forecast,
        pilot_tenant: None,
    };
    let hour = (UtcInstant(NOW.0 - HOUR), NOW);
    let time = QuadTemporalStamp::new(TimeAxis::Utc, hour, None, NOW, NOW, None).unwrap();
    let says = Statement {
        subject: "SITE-000001/UNIT-CDU-1".into(),
        prop_key: "feed_rate".into(),
        support: "hour".into(),
        additivity: Additivity::Refuse,
        value: Representation::Interval {
            lo: 100_i64,
            hi: 100,
            kind: IntervalKind::Enclosure,
        },
        epistemic: EpistemicTag::Known,
        validity_box: "none".into(),
        rights: RightsLabel::default(),
        authority: "none".into(),
        time: AxisStamp::Utc(time),
        supersedes: None,
    };
    DecisiveClaim::of(&Claim::from_origin(origin, says, None, &Everything).unwrap())
});

/// A change that takes a variable past what this register allows.
fn over_a_limit(rev: Digest32) -> MocScreen {
    let hot = SiteChange::Variable {
        tag: "REACTOR-INLET".into(),
        value: 1_001,
    };
    MocScreen::of(&[hot], &register(rev))
}

/// SplitMix64: a fixed seed gives the same worlds on every machine.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }

    fn rare(&mut self) -> bool {
        self.below(12) == 0
    }

    /// The first one mostly.
    fn of<T: Clone>(&mut self, all: &[T]) -> T {
        let n = if self.below(4) > 0 {
            0
        } else {
            self.below(all.len() as u64)
        };
        all[n as usize].clone()
    }

    fn facts(&mut self) -> Vec<Fact> {
        let mut facts = Fact::ALL.to_vec();
        facts.retain(|_| self.below(3) > 0);
        facts
    }

    fn set(&mut self, one: &str) -> BTreeSet<String> {
        let taken = self.rare().then(|| one.to_owned());
        taken.into_iter().collect()
    }
}

/// What a caller brings along, and all records that its request is held against, for both lanes.
#[derive(Clone)]
struct World {
    intent: EffectIntent,
    effect: VerifiedEffect<UtcInstant>,
    /// 0: nothing releases it. 1: the token, or the principal of the season. 2: the grant.
    release: u64,
    token: HumanAuthorityToken,
    grant: DelegationGrant,
    known: CumulativeState,
    kill: KillState,
    stop: StopWorkState,
    mandate: GymMandate,
    used: GymUse,
}

impl World {
    /// An ordinary change at site 1 that every step lets pass: at A2 with a person's release, otherwise by the grant.
    fn plain(universe: AuthorityUniverse, level: AutonomyLevel) -> Self {
        let payload = d("raise the feed by 3 m3/h");
        let prepared_by = AgentPrincipal {
            agent: "agent-7".into(),
            model: "m".into(),
            version_digest: d("v1"),
            harness_digest: d("h1"),
            operator: "op".into(),
        };
        let intent = EffectIntent {
            card: "CARD-1".into(),
            scope: site(1),
            jurisdiction: Jurisdiction::UsFederal,
            class: "DC-SCHED".into(),
            verb: "schedule_release".into(),
            requested_level: level,
            payload_digest: payload,
            target: "UNIT-CDU-1/OPTIMIZER".into(),
            prepared_by: prepared_by.clone(),
            witness_ref: Some(d("witness")),
            universe,
            active_walls: BTreeSet::new(),
        };
        let effect = VerifiedEffect {
            payload_digest: payload,
            scope: site(1),
            jurisdiction: Jurisdiction::UsFederal,
            reaches: ["AREA-1/UNIT-CDU-1".to_owned()].into(),
            kind: EffectKind::ScheduleRelease,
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
            has_verified_witness: true,
        };
        let envelope = Envelope {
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
        };
        let token = HumanAuthorityToken {
            id: "token-1".into(),
            human: "jane".into(),
            role: "OpsManager".into(),
            scope: site(1),
            class: "DC-SCHED".into(),
            effect: intent.digest(60),
            nonce: [7; 32],
            issued_utc: UtcInstant(NOW.0 - 30_000_000_000),
            expires_utc: UtcInstant(NOW.0 + 300_000_000_000),
            session_cert: "cert-1".into(),
            key: d("device"),
            sig: vec![1],
        };
        let grant = DelegationGrant {
            id: "grant-1".into(),
            class: "DC-SCHED".into(),
            scope: site(1),
            level: AutonomyLevel::A3,
            principal: prepared_by,
            envelope: envelope.clone(),
            doa_ref: "DOA-1".into(),
            veto_window_secs: Some(600),
            issued: UtcInstant(NOW.0 - 1_000_000_000),
            expires: UtcInstant(NOW.0 + 24 * HOUR),
            nonce: [9; 32],
            signer: "signer".into(),
            sod_witness: "witness".into(),
            key: d("grant key"),
            sig: vec![1],
        };
        let cert = session_cert("cert-1", site(1), d("device"), NOW);
        let limit = GymLimit {
            level: AutonomyLevel::A4,
            envelope: Some(envelope),
            veto_window_secs: Some(600),
        };
        let manager = SimPrincipal::cast("sim-manager", &[RELEASE_ACT], &IN_LANE_G).unwrap();
        Self {
            intent,
            effect,
            release: if level > AutonomyLevel::A2 { 2 } else { 1 },
            token,
            grant,
            known: CumulativeState {
                used_cents: 0,
                spent_tokens: BTreeSet::new(),
                session_certs: [(cert.id.clone(), cert)].into(),
                epochs: EpochBindings::default(),
            },
            kill: KillState::default(),
            stop: StopWorkState::default(),
            mandate: GymMandate {
                season: "S-2026-07".into(),
                seat: SeatId::parse("operations").unwrap(),
                scope: site(1),
                from: SimTimeNs(0),
                until: SimTimeNs(720 * HOUR),
                classes: [("DC-SCHED".to_owned(), limit)].into(),
                cast: vec![manager],
            },
            used: GymUse::default(),
        }
    }

    fn random(r: &mut Random) -> Self {
        let universe = [AuthorityUniverse::Real, AuthorityUniverse::Gym][r.below(2) as usize];
        let level = r.of(&[AutonomyLevel::A2, AutonomyLevel::A3, AutonomyLevel::A1]);
        let mut world = Self::plain(universe, level);
        let (intent, effect) = (&mut world.intent, &mut world.effect);
        let attested = EffectKind::RegulatedAttestation {
            human_act: "HA-COA-RELEASE".into(),
        };
        let (class, verb, kind) = r.of(&[
            ("DC-SCHED", "schedule_release", EffectKind::ScheduleRelease),
            ("DC-WO", "wo_reprioritize", EffectKind::RoutineWorkOrder),
            ("DC-OPS", "ops_target", EffectKind::OperatingChange),
            ("DC-LAB", "lab_retest", EffectKind::LabRequest),
            ("DC-NOM", "nomination_revise", EffectKind::CommercialOrder),
            ("DC-BLEND", "card_draft", attested),
        ]);
        (intent.class, intent.verb, effect.kind) = (class.into(), verb.into(), kind);
        intent.target = r
            .of(&["UNIT-CDU-1/OPTIMIZER", "null", "UNIT-1/ESD-1"])
            .into();
        if r.rare() {
            intent.prepared_by.agent = String::new();
        }
        if r.rare() {
            intent.payload_digest = d("another payload");
        }
        if r.rare() {
            intent.witness_ref = None;
        }
        if r.rare() {
            effect.decisive_claims = vec![FORECAST.clone()];
        }
        effect.has_unadjudicated_import = r.rare();
        effect.has_verified_witness = r.below(3) > 0;
        effect.requires_dry_run = r.rare();
        if r.rare() {
            effect.dry_run_digest = None;
        }
        effect.per_action_loss_cents = r.of(&[60, 60, 1_001]);
        if r.below(3) == 0 {
            effect.touched_walls = [WallId::parse("WALL-1").unwrap()].into();
        }
        let limit = world.mandate.classes.pop_first().unwrap().1;
        world.mandate.classes.insert(class.into(), limit);
        for fact in Fact::ALL {
            world.draw(fact, r, true);
        }
        world.draw_dates(r);
        world
    }

    /// Draws all records of one kind. `moves`: the register may also say that the target stands somewhere else.
    fn draw(&mut self, fact: Fact, r: &mut Random, moves: bool) {
        let effect = &mut self.effect;
        match fact {
            Fact::StopWork => {
                let halted: &[&str] = r.of(&[&[][..], &["UNIT-CDU-1"], &["UNIT-FCC-9"]]);
                self.stop = StopWorkState {
                    site_shutdown: r.rare(),
                    halted_targets: halted.iter().map(|name| (*name).to_owned()).collect(),
                    notice: r.rare().then(|| "a leak at the flange".into()),
                    overflowing: if r.rare() { vec![site(1)] } else { Vec::new() },
                };
            }
            Fact::Equipment => {
                if moves {
                    effect.scope = r.of(&[site(1), site(1), site(2)]);
                }
                let unit = r.of(&["AREA-1/UNIT-CDU-1", "AREA-2/UNIT-FCC-9"]);
                effect.reaches = [unit.to_owned()].into();
                effect.criticality = r.of(&[
                    Some(WoCriticality::Routine),
                    None,
                    Some(WoCriticality::SafetyCritical),
                    Some(WoCriticality::IndependentLayer),
                ]);
                let flags = r.set("SCE-RELIEF");
                let flags = flags.iter().map(|id| SceFlagId::parse(id).unwrap());
                effect.sce_flags = SceFlags::new(flags.collect());
                effect.target_kind = r.of(&[
                    TargetKind::NullAdapter,
                    TargetKind::FileExport,
                    TargetKind::IsaL1,
                    TargetKind::Sis,
                ]);
                effect.classification_verified = !r.rare();
                let register = d(r.of(&["site register", "a later one"]));
                effect.moc_screen = if r.rare() {
                    over_a_limit(register)
                } else {
                    unchanged(register)
                };
            }
            Fact::Moc => {
                effect.moc_triggers = r.set("MOC-TRG-IOW").into_iter().collect();
                effect.moc_approval = (r.below(3) == 0).then(|| MocApprovalRef {
                    act_id: "HA-MOC-APPROVE".into(),
                    approver: "board".into(),
                    approver_role: "MOC".into(),
                    package_digest: effect.payload_digest,
                });
            }
            Fact::Grants => self.draw_grants(r),
        }
    }

    /// No step reads these dates. One that does has to rest on a fact of its own.
    fn draw_dates(&mut self, r: &mut Random) {
        let mut date = || {
            let days = r.below(60) as i64 - 30;
            (days != 0).then(|| UtcInstant(NOW.0 + days * 24 * HOUR))
        };
        (self.effect.due, self.effect.proposed_at) = (date(), date());
    }

    fn draw_grants(&mut self, r: &mut Random) {
        let class = self.intent.class.clone();
        let alone = self.intent.requested_level > AutonomyLevel::A2;
        let fitting = if alone { 2 } else { 1 };
        self.release = r.of(&[fitting, 0, 1, 2]);
        self.token.id = r.of(&["token-1", "token-2"]).into();
        self.token.class = r.of(&[class.as_str(), "DC-CRUDE"]).into();
        self.token.effect = self.intent.digest(self.effect.per_action_loss_cents);
        let grant = &mut self.grant;
        grant.class = self.token.class.clone();
        grant.level = r.of(&[AutonomyLevel::A3, AutonomyLevel::A4, AutonomyLevel::A2]);
        grant.principal.model = r.of(&["m", "another model"]).into();
        grant.envelope.per_action_cents = r.of(&[1_000, 50]);
        grant.envelope.cumulative_cents = r.of(&[5_000, 50]);
        let wall = (r.below(3) == 0).then(|| WallId::parse("WALL-1").unwrap());
        grant.envelope.walls = wall.into_iter().collect();
        self.known.used_cents = r.of(&[0, 4_990, -1]);
        self.known.spent_tokens = r.set("token-1");
        self.known.epochs = EpochBindings {
            grant_epoch: r.below(9),
            stop_work_epoch: r.below(9),
            moc_epoch: r.below(9),
            ..EpochBindings::default()
        };
        let revoked = r.rare().then(|| d("device"));
        self.kill = KillState {
            global_kill: r.rare(),
            suspended_classes: r.set(&class),
            revoked_devices: revoked.into_iter().collect(),
            reason: r.rare().then(|| "an open case".into()),
        };
        let limit = self.mandate.classes.values_mut().next().unwrap();
        limit.level = r.of(&[AutonomyLevel::A4, AutonomyLevel::A1]);
        limit.envelope = (!r.rare()).then(|| self.grant.envelope.clone());
        self.used = GymUse {
            used_cents: [(class, self.known.used_cents)].into(),
            released_cards: r.set("CARD-1"),
            epochs: self.known.epochs,
        };
    }

    fn root(&self) -> AuthorityRoot<'_> {
        match self.release {
            0 => AuthorityRoot::None,
            1 => AuthorityRoot::HumanToken(&self.token),
            _ => AuthorityRoot::Grant(&self.grant),
        }
    }

    fn approval(&self) -> Option<GymApproval> {
        let manager = &self.mandate.cast[0];
        let act = || manager.act(RELEASE_ACT, &self.mandate, "CARD-1");
        (self.release == 1).then(act).flatten()
    }

    fn desk(&self) -> SeasonDesk<'_> {
        SeasonDesk {
            mandate: &self.mandate,
            used: &self.used,
            classes: &IN_LANE_G,
            kill: &self.kill,
            stop: &self.stop,
        }
    }

    fn real(&self) -> RealCheck<'_> {
        RealCheck {
            intent: &self.intent,
            effect: &self.effect,
            root: self.root(),
            cumulative: &self.known,
            now: NOW,
            classes: &AT_THE_SITE,
            kill: &self.kill,
            stop: &self.stop,
            verifier: &AnySignature,
        }
    }

    /// The effect on the clock of the season.
    fn simulated(&self) -> VerifiedEffect<SimTimeNs> {
        let e = self.effect.clone();
        let then = |t: UtcInstant| SimTimeNs(t.0 - NOW.0 + IN_THE_SEASON.0);
        VerifiedEffect {
            payload_digest: e.payload_digest,
            scope: e.scope,
            jurisdiction: e.jurisdiction,
            reaches: e.reaches,
            kind: e.kind,
            criticality: e.criticality,
            sce_flags: e.sce_flags,
            due: e.due.map(then),
            proposed_at: e.proposed_at.map(then),
            moc_triggers: e.moc_triggers,
            target_kind: e.target_kind,
            classification_verified: e.classification_verified,
            moc_screen: e.moc_screen,
            moc_approval: e.moc_approval,
            requires_dry_run: e.requires_dry_run,
            dry_run_digest: e.dry_run_digest,
            per_action_loss_cents: e.per_action_loss_cents,
            counterparty: e.counterparty,
            regime_ok: e.regime_ok,
            touched_walls: e.touched_walls,
            has_unadjudicated_import: e.has_unadjudicated_import,
            decisive_claims: e.decisive_claims,
            has_verified_witness: e.has_verified_witness,
        }
    }

    /// What the check itself says, which no caller is told: the digest of a pass, or the refusal.
    fn whole(&self) -> Result<Digest32, Box<WarrantRefusal>> {
        let (intent, kill, stop) = (&self.intent, &self.kill, &self.stop);
        if intent.universe == AuthorityUniverse::Gym {
            let approval = self.approval();
            let (effect, desk) = (self.simulated(), self.desk());
            let outcome = check_gym(intent, &effect, approval.as_ref(), &desk, IN_THE_SEASON);
            return outcome.map(|receipt| receipt.digest());
        }
        let (effect, root, known) = (&self.effect, self.root(), &self.known);
        let outcome = check(intent, effect, root, known, NOW, &AT_THE_SITE, kill, stop);
        outcome.map(|receipt| receipt.digest())
    }

    /// The same question through the log, in the lane that the intent names.
    fn ask(&self, scope: InspectionScope, host: &Host) -> Result<Answer, &'static str> {
        let from = asking(scope);
        let request = host.request(&from);
        if self.intent.universe == AuthorityUniverse::Real {
            let seen = request.check(&self.real())?;
            return Ok(Answer::of(&seen, WarrantCheckReceipt::digest));
        }
        let (intent, approval) = (&self.intent, self.approval());
        let (effect, desk) = (self.simulated(), self.desk());
        let seen = request.check_gym(intent, &effect, approval.as_ref(), &desk, IN_THE_SEASON)?;
        Ok(Answer::of(&seen, GymCheckReceipt::digest))
    }
}

fn asking(scope: InspectionScope) -> Requester {
    Requester {
        name: "agent-7".into(),
        scope,
    }
}

/// Everything that a caller can see of an answer.
#[derive(Debug, Eq, PartialEq)]
struct Answer {
    bytes: Vec<u8>,
    passed: Option<Digest32>,
    refusals: Vec<Refusal>,
    collapsed: bool,
    alternatives: Vec<String>,
}

impl Answer {
    fn of<R>(seen: &CallerProjection<R>, receipt: impl Fn(&R) -> Digest32) -> Self {
        assert_eq!(seen.refusal(), seen.refusals().first());
        assert_eq!(seen.passed().is_some(), seen.refusals().is_empty());
        assert_eq!(seen.quantum().ns(), BEAT);
        Self {
            passed: seen.passed().map(&receipt),
            bytes: seen.encode(receipt),
            refusals: seen.refusals().to_vec(),
            collapsed: seen.collapsed(),
            alternatives: seen.alternatives().to_vec(),
        }
    }
}

/// A host whose clock moves only while it works or waits. Its log takes `work` to write a record, or is full.
#[derive(Default)]
struct Host {
    clock: Cell<u64>,
    left: Cell<Option<u64>>,
    rows: RefCell<Vec<Vec<u8>>>,
    work: u64,
    full: bool,
}

impl Host {
    fn busy(work: u64) -> Self {
        Self {
            work,
            ..Self::default()
        }
    }

    fn request<'a>(&'a self, from: &'a Requester) -> Request<'a, Self, Self> {
        Request {
            from,
            log: self,
            clock: self,
            quantum: ResponseQuantum::from_ns(BEAT).unwrap(),
        }
    }

    fn only_row(self) -> Vec<u8> {
        let mut rows = self.rows.into_inner();
        assert_eq!(rows.len(), 1);
        rows.remove(0)
    }
}

impl<T: ObligationAxis> CheckerLog<T> for Host {
    type Error = &'static str;

    fn append(&self, receipt: &AuditReceipt<T>) -> Result<(), Self::Error> {
        assert_eq!(self.left.get(), None, "an answer left before its record");
        self.clock.set(self.clock.get() + self.work);
        if self.full {
            return Err("the log is full");
        }
        self.rows.borrow_mut().push(receipt.encode());
        Ok(())
    }
}

impl ResponseClock for Host {
    fn elapsed_ns(&self) -> u64 {
        self.clock.get()
    }

    fn wait_until_ns(&self, elapsed: u64) {
        assert!(elapsed >= self.clock.get(), "nobody can wait for the past");
        self.clock.set(elapsed);
        assert_eq!(self.left.replace(Some(elapsed)), None);
    }
}

fn all_of(places: &[SeatScope]) -> InspectionScope {
    let add = |scope: InspectionScope, place: &SeatScope| scope.with(place.clone(), &Fact::ALL);
    places.iter().fold(InspectionScope::default(), add)
}

/// The failed steps of a record, whichever clock it is on.
fn failed(bytes: &[u8]) -> Vec<(&'static str, Refusal)> {
    let rows = |rows: &[CheckerRow]| {
        let row = |row: &CheckerRow| (row.step(), row.refusal().clone());
        rows.iter().map(row).collect()
    };
    match AuditReceipt::<UtcInstant>::decode(bytes) {
        Ok(receipt) => rows(receipt.failures()),
        Err(_) => rows(AuditReceipt::<SimTimeNs>::decode(bytes).unwrap().failures()),
    }
}

#[test]
fn each_check_leaves_one_receipt_with_every_failing_step() {
    let mut r = Random(1_584);
    let (mut passed, mut refused) = ([0; 2], [0; 2]);
    for round in 0..4_000 {
        let world = match round % 8 {
            0 => World::plain(AuthorityUniverse::Gym, AutonomyLevel::A2),
            1 => World::plain(AuthorityUniverse::Real, AutonomyLevel::A3),
            _ => World::random(&mut r),
        };
        let lane = usize::from(world.intent.universe == AuthorityUniverse::Gym);
        let host = Host::busy(7);
        // Whoever asks, the record is the whole one.
        let scopes = [InspectionScope::default(), all_of(&[site(1), site(2)])];
        world.ask(scopes[round % 3 / 2].clone(), &host).unwrap();
        let found = failed(&host.only_row());
        match &world.whole() {
            Ok(_) => {
                assert!(found.is_empty());
                passed[lane] += 1;
            }
            Err(why) => {
                let all = why.all_failures.iter();
                let all = all.map(|f| (f.step, f.code, f.subcase, f.raised_by, f.detail.as_str()));
                let found = found.iter().map(|(step, why)| {
                    let code = why.code().value();
                    (*step, code, why.subcase(), why.raised_by(), why.what())
                });
                assert!(all.eq(found));
                refused[lane] += 1;
            }
        }
    }
    assert!(passed.iter().all(|n| *n >= 500), "{passed:?}");
    assert!(refused.iter().all(|n| *n > 500), "{refused:?}");
}

/// Who asked, when, about what, and what was read.
#[test]
fn a_receipt_names_the_request_and_its_inputs() {
    let world = World::plain(AuthorityUniverse::Real, AutonomyLevel::A3);
    let read_back = |world: &World| {
        let host = Host::default();
        world.ask(all_of(&[site(1)]), &host).unwrap();
        host.only_row()
    };
    let receipt = AuditReceipt::<UtcInstant>::decode(&read_back(&world)).unwrap();
    assert_eq!((receipt.requester(), receipt.at()), ("agent-7", NOW));
    assert_eq!((receipt.card(), receipt.season()), ("CARD-1", None));
    assert_eq!(receipt.passed(), world.whole().ok());
    assert_eq!(*receipt.epochs(), world.known.epochs);
    let names = receipt.inputs().iter().map(|(name, _)| *name);
    let all = [
        "intent",
        "payload",
        "site_register",
        "release",
        "witness",
        "dry_run",
    ];
    assert!(names.eq(all));
    let read = receipt.inputs();
    assert_eq!(read[0].1, world.intent.digest(60));
    assert_eq!(read[1].1, world.effect.payload_digest);
    assert_eq!(read[2].1, d("site register"));
    assert_eq!((read[4].1, read[5].1), (d("witness"), d("dry run")));
    // Each release has a name of its own in the log.
    let changes: [fn(&mut World); 5] = [
        |w| w.grant.id = "grant-2".into(),
        |w| w.grant.envelope.cumulative_cents += 1,
        |w| w.grant.sig = vec![2],
        |w| w.release = 1,
        |w| (w.release, w.token.sig) = (1, vec![2]),
    ];
    let mut releases = BTreeSet::from([read[3].1]);
    for change in changes {
        let mut other = world.clone();
        change(&mut other);
        let receipt = AuditReceipt::<UtcInstant>::decode(&read_back(&other)).unwrap();
        assert!(releases.insert(receipt.inputs()[3].1));
    }
    let mut bare = world.clone();
    bare.release = 0;
    let receipt = AuditReceipt::<UtcInstant>::decode(&read_back(&bare)).unwrap();
    assert_eq!(receipt.inputs()[3].0, "witness");

    let season = World::plain(AuthorityUniverse::Gym, AutonomyLevel::A2);
    let receipt = AuditReceipt::<SimTimeNs>::decode(&read_back(&season)).unwrap();
    let seat = &season.mandate.seat;
    assert_eq!(receipt.season(), Some(("S-2026-07", seat)));
    assert_eq!(receipt.at(), IN_THE_SEASON);
    assert_eq!(receipt.passed(), season.whole().ok());
    assert!(releases.insert(receipt.inputs()[3].1));
}

/// INV-WAR-20. Every record that the caller may not see is drawn again, and with it how long the check took. The answer stays what it was.
#[test]
fn inv_war_20_twin_worlds_give_one_answer() {
    let mut r = Random(20);
    let mut told_apart = 0;
    for _ in 0..12_000 {
        let world = World::random(&mut r);
        let (here, there) = (r.facts(), r.facts());
        // Whoever may read the register of the equipment here knows if the target stands elsewhere. It then sees what it may see at both places.
        let elsewhere = here.contains(&Fact::Equipment) && world.effect.scope != world.intent.scope;
        let seen = |fact: &Fact| here.contains(fact) && (!elsewhere || there.contains(fact));
        let hidden: Vec<_> = Fact::ALL.into_iter().filter(|fact| !seen(fact)).collect();
        let mut twin = world.clone();
        for fact in &hidden {
            twin.draw(*fact, &mut r, !elsewhere);
        }
        twin.draw_dates(&mut r);

        let scope = InspectionScope::default()
            .with(site(1), &here)
            .with(site(2), &there);
        let hosts = [(); 2].map(|()| Host::busy(r.below(BEAT)));
        let one = world.ask(scope.clone(), &hosts[0]).unwrap();
        let other = twin.ask(scope, &hosts[1]).unwrap();
        assert_eq!(one, other, "hidden: {hidden:?}");
        assert_eq!(hosts[0].left.get(), Some(BEAT));
        assert_eq!(hosts[0].left, hosts[1].left);
        assert_eq!(one.collapsed, !hidden.is_empty());

        // The records do differ, and an owner sees it.
        let owner = all_of(&[site(1), site(2)]);
        let answers = [&world, &twin].map(|w| w.ask(owner.clone(), &Host::default()).unwrap());
        told_apart += u32::from(answers[0] != answers[1]);
    }
    assert!(told_apart > 5_000, "{told_apart}");
}

/// Each kind of record is drawn again alone. It moves the steps that the table names for it, and no other.
#[test]
fn each_step_rests_on_what_the_table_says() {
    let mut r = Random(16);
    let mut moves: BTreeMap<&str, BTreeSet<Fact>> = BTreeMap::new();
    let found = |world: &World| {
        let host = Host::default();
        world.ask(InspectionScope::default(), &host).unwrap();
        failed(&host.only_row())
    };
    for _ in 0..3_000 {
        let world = World::random(&mut r);
        let before = found(&world);
        for fact in Fact::ALL {
            let mut other = world.clone();
            other.draw(fact, &mut r, true);
            let after = found(&other);
            for (step, _) in READS {
                let of = |rows: &[(&str, Refusal)]| {
                    let row = rows.iter().find(|(name, _)| *name == step);
                    row.map(|(_, refusal)| refusal.encode())
                };
                if of(&before) != of(&after) {
                    moves.entry(step).or_default().insert(fact);
                }
            }
        }
    }
    for (step, facts) in READS {
        let moved = moves.remove(step).unwrap_or_default();
        assert_eq!(moved, facts.iter().copied().collect(), "{step}");
    }
}

/// A step is shown if the caller may see all that it rests on, and only then. With everything in sight that is every step, in the order of §44.3.
#[test]
fn each_caller_sees_the_steps_of_its_scope() {
    let plain = World::plain(AuthorityUniverse::Real, AutonomyLevel::A3);
    let (known, kill, stop) = (&plain.known, &plain.kill, &plain.stop);
    let (intent, effect, root) = (&plain.intent, &plain.effect, plain.root());
    let receipt = check(intent, effect, root, known, NOW, &AT_THE_SITE, kill, stop).unwrap();
    let evaluated = receipt.evaluated_steps().iter().map(|step| step.step);
    assert!(evaluated.eq(READS.into_iter().map(|(step, _)| step)));
    for (step, facts) in READS {
        let behind: BTreeSet<_> = facts_behind(step).iter().copied().collect();
        assert_eq!(behind, facts.iter().copied().collect(), "{step}");
    }
    assert_eq!(facts_behind("a step of tomorrow"), Fact::ALL);

    let mut r = Random(44);
    let mut shown = BTreeMap::new();
    for round in 0..6_000 {
        let world = World::random(&mut r);
        let facts = match round % 2 {
            0 => Fact::ALL.to_vec(),
            _ => r.facts(),
        };
        let both = InspectionScope::default()
            .with(site(1), &facts)
            .with(site(2), &facts);
        let host = Host::default();
        let answer = world.ask(both, &host).unwrap();
        let mut may_see = failed(&host.only_row());
        may_see.retain(|(step, _)| {
            let (_, reads) = READS.into_iter().find(|(name, _)| name == step).unwrap();
            reads.iter().all(|fact| facts.contains(fact))
        });
        let hidden = usize::from(facts.len() < Fact::ALL.len());
        let n = answer.refusals.len() - hidden;
        let expected = may_see.iter().map(|(_, refusal)| refusal);
        assert!(answer.refusals[..n].iter().eq(expected));
        for (step, _) in may_see {
            *shown.entry(step).or_insert(0) += 1;
        }
        // Whoever sees everything is told everything, with the remedies, and gets the receipt of a pass.
        if hidden == 0 {
            match world.whole() {
                Ok(receipt) => assert_eq!(answer.passed, Some(receipt)),
                Err(why) => {
                    assert_eq!(answer.refusals[0], why.primary);
                    assert_eq!(answer.alternatives, why.alternatives);
                }
            }
        }
    }
    // No world here crosses from one lane to the other, so the first step never fails.
    assert_eq!(shown.len(), READS.len() - 1, "{shown:?}");
    assert!(shown.values().all(|times| *times > 40), "{shown:?}");
}

/// What a caller may not see is one refusal with the same words in every world. It names nothing, counts nothing, and is there as well if the
/// check passed.
#[test]
fn what_is_hidden_is_one_refusal_with_fixed_words() {
    let mut fixed = BTreeSet::new();
    for universe in [AuthorityUniverse::Real, AuthorityUniverse::Gym] {
        let plain = World::plain(universe, AutonomyLevel::A2);
        assert!(plain.whole().is_ok());
        let mut halted = plain.clone();
        halted.stop.halted_targets.insert("UNIT-CDU-1".into());
        halted.stop.notice = Some("a leak at the flange".into());
        let mut everything = halted.clone();
        everything.kill.global_kill = true;
        everything.effect.classification_verified = false;
        everything.effect.moc_triggers = vec!["MOC-TRG-IOW".into()];
        for world in [&plain, &halted, &everything] {
            // Nothing in sight, and everything but the stop-works.
            for facts in [&[][..], &Fact::ALL[1..]] {
                let scope = InspectionScope::default().with(site(1), facts);
                let answer = world.ask(scope, &Host::default()).unwrap();
                assert!(answer.collapsed && answer.passed.is_none());
                assert!(answer.alternatives.is_empty());
                let last = answer.refusals.last().unwrap();
                fixed.insert(last.encode());
                let said = (last.code().value(), last.subcase(), last.exit().value());
                assert_eq!(said, (301, Some(VISIBILITY_DENIED), 7));
                assert_eq!(*last.fix(), FixKind::ObtainGrant);
                assert_eq!(last.raised_by(), "forl-warrant");
                for name in ["CDU", "CARD", "SITE", "leak", "stop"] {
                    assert!(!last.what().contains(name), "{}", last.what());
                }
                assert!(!last.what().contains(|c: char| c.is_ascii_digit()));
                if facts.is_empty() {
                    assert_eq!(answer.refusals.len(), 1);
                }
            }
        }
    }
    assert_eq!(fixed.len(), 1);
    // A scope for one site shows nothing of another, and one for the company shows no site.
    let plain = World::plain(AuthorityUniverse::Real, AutonomyLevel::A2);
    let hides = |places: &[SeatScope]| {
        let answer = plain.ask(all_of(places), &Host::default());
        answer.unwrap().collapsed
    };
    assert!(hides(&[]) && hides(&[site(2)]) && hides(&[SeatScope::Company]));
    assert!(!hides(&[site(1)]));
    // An intent of the other universe is refused as such before anything else, whatever its sender may see.
    let mut crossed = plain.clone();
    crossed.intent.universe = AuthorityUniverse::Gym;
    crossed.token.effect = crossed.intent.digest(60);
    let (from, host) = (asking(InspectionScope::default()), Host::default());
    let answer = host.request(&from).check(&crossed.real()).unwrap();
    let codes = answer.refusals().iter().map(|why| why.code().value());
    assert!(codes.eq([309, 301]));
    assert!(answer.into_passed().is_none());
    // Whoever may see everything gets the receipt itself.
    let from = asking(all_of(&[site(1)]));
    let host = Host::default();
    let answer = host.request(&from).check(&plain.real()).unwrap();
    let receipt = answer.into_passed().unwrap();
    assert_eq!(receipt.digest(), plain.whole().unwrap());
}

#[test]
fn no_answer_leaves_without_its_record_or_off_the_beat() {
    let plain = World::plain(AuthorityUniverse::Real, AutonomyLevel::A2);
    let beats = [
        (0, 1),
        (1, 1),
        (BEAT - 1, 1),
        (BEAT, 1),
        (BEAT + 1, 2),
        (5 * BEAT, 5),
        (5 * BEAT + 1, 6),
    ];
    for (work, beat) in beats {
        for full in [false, true] {
            let host = Host {
                full,
                ..Host::busy(work)
            };
            let answer = plain.ask(all_of(&[site(1)]), &host);
            assert_eq!(answer.err(), full.then_some("the log is full"));
            assert_eq!(host.left.get(), Some(beat * BEAT), "{work} ns of work");
            assert_eq!(host.rows.borrow().len(), usize::from(!full));
        }
    }
    assert_eq!(ResponseQuantum::from_ns(0), None);
}

/// The contract of the log: whoever reads a row needs no prose to know what was refused, how it ends, what helps, and who said so.
#[test]
fn every_row_names_code_subcase_exit_fix_and_raiser() {
    let mut r = Random(609);
    let mut seen = BTreeSet::new();
    for _ in 0..6_000 {
        let host = Host::default();
        let world = World::random(&mut r);
        world.ask(InspectionScope::default(), &host).unwrap();
        for (step, row) in failed(&host.only_row()) {
            let (code, subcase, by) = (row.code().value(), row.subcase(), row.raised_by());
            let registered = Refusal::new(code, subcase, by, "x".into()).unwrap();
            assert_eq!(row.exit(), registered.exit());
            assert_eq!(row.fix(), registered.fix());
            seen.insert((step, code, subcase, by));
        }
    }
    for row in [
        ("stop_work", 411, None, "forl-warrant"),
        ("stop_work", 411, Some(OBLIGATION_OVERFLOW), "forl-warrant"),
        ("ot_target", 401, Some(GYM_SIS_MOVE), "forl-warrant"),
        (
            "class_in_scope",
            302,
            Some("class_misdeclared"),
            "forl-warrant",
        ),
        ("imported_text", 313, None, "forl-warrant"),
        // The claim refused this one, and not the checker.
        ("imported_text", 213, None, "forl-claim"),
    ] {
        assert!(seen.contains(&row), "{row:?} is none of {seen:?}");
    }
}

/// forl-gym turns a move on a safety system away before any check runs. That goes to the same log, and nothing else that it might say does.
#[test]
fn the_look_before_the_check_writes_to_the_same_log() {
    let world = World::plain(AuthorityUniverse::Gym, AutonomyLevel::A2);
    let from = asking(InspectionScope::default());
    let row = |code, subcase, raised_by| {
        let why = Refusal::new(code, subcase, raised_by, "a move on ESD-1".into()).unwrap();
        AuditReceipt::of_precheck(&from, &world.intent, &world.desk(), IN_THE_SEASON, why)
    };
    let receipt = row(401, Some(GYM_SIS_MOVE), "forl-gym").unwrap();
    let host = Host::default();
    host.append(&receipt).unwrap();
    let read = AuditReceipt::<SimTimeNs>::decode(&host.only_row()).unwrap();
    assert_eq!(read, receipt);
    let [only] = read.failures() else {
        panic!("{read:?}")
    };
    assert_eq!(only.step(), "ot_target");
    assert_eq!(only.refusal().raised_by(), "forl-gym");
    assert!(matches!(only.refusal().fix(), FixKind::None { .. }));
    assert_eq!(read.season().unwrap().0, "S-2026-07");
    assert_eq!(read.inputs(), [("payload", world.intent.payload_digest)]);
    assert_eq!(read.passed(), None);
    assert!(row(401, Some(GYM_SIS_MOVE), "forl-warrant").is_none());
    assert!(row(401, None, "forl-warrant").is_none());
    assert!(row(702, None, "forl-gym").is_none());
}

#[test]
fn a_damaged_receipt_is_none() {
    let mut r = Random(5);
    let mut ids = BTreeSet::new();
    let read = AuditReceipt::<UtcInstant>::decode;
    for round in 0..40 {
        let world = World::random(&mut r);
        let host = Host::default();
        world.ask(InspectionScope::default(), &host).unwrap();
        let bytes = host.only_row();
        if world.intent.universe == AuthorityUniverse::Gym {
            let receipt = AuditReceipt::<SimTimeNs>::decode(&bytes).unwrap();
            assert_eq!(receipt.encode(), bytes);
            assert!(read(&bytes).is_err(), "it is on the other clock");
            continue;
        }
        let whole = read(&bytes).unwrap();
        assert_eq!(whole.encode(), bytes);
        ids.insert(whole.id());
        for end in 0..bytes.len() {
            assert!(read(&bytes[..end]).is_err());
        }
        assert!(read(&[&bytes[..], &[0]].concat()).is_err());
        if round < 8 {
            // Every other sequence of bytes is refused or is another receipt.
            for at in 0..bytes.len() {
                let mut other = bytes.clone();
                other[at] ^= 1;
                if let Ok(another) = read(&other) {
                    assert_ne!(another, whole);
                    assert_eq!(another.encode(), other);
                }
            }
        }
    }
    assert!(ids.len() > 10);
}
