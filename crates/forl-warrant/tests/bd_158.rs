//! BD-158: what the feature `full` adds works as one, at the real site and in a season. One day goes through the obligation queue, the probes, the
//! checker and its log, and the answers say no more than their callers may see. The parts have tests of their own, `bd_158_1` to `bd_158_4`.

use forl_registry::Milestone;
use forl_types::{
    Digest32, KeyToken, Refusal, SceFlags, SeatId, SeatScope, SimTimeNs, SiteUid, UtcInstant,
};
use forl_warrant::*;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::fmt::Debug;
use std::sync::LazyLock;

mod common;
use common::{AnySignature, check, session_cert, shipped, unchanged};

const HOUR: i64 = 3_600_000_000_000;
const BEAT: u64 = 1_000_000;
const PAYLOAD: &str = "forl.test.payload.v1";
const UNIT: &str = "UNIT-CDU-1";

/// The shipped classes, with one probe on file. Its body is what a real change could say.
static CLASSES: LazyLock<WarrantRegistry> = LazyLock::new(|| {
    let register = ProbeRegister::load(vec![ProbeRow {
        id: ProbeId::parse("PROBE-1").unwrap(),
        body: planted().digest(),
        defect: PlantedDefectClass::parse("wrong-unit").unwrap(),
        study: ApproverStudyId::parse("ops-2027-1").unwrap(),
        sink: InertSinkId::parse("INERT-1").unwrap(),
    }]);
    shipped(DeploymentOption::A, Milestone::M1).with_probes(register.unwrap())
});

fn planted() -> ProbeBody {
    ProbeBody::new(PAYLOAD, b"raise the feed by 3 kg/h".to_vec())
}

fn honest() -> Digest32 {
    Digest32::of(PAYLOAD, b"raise the feed by 3 m3/h")
}

fn d(text: &str) -> Digest32 {
    Digest32::of("forl.test.bd158", text.as_bytes())
}

fn site() -> SeatScope {
    SeatScope::Site(SiteUid::parse("SITE-000001").unwrap())
}

fn role(name: &str) -> OwnerRef {
    OwnerRef::Role(KeyToken::parse(name).unwrap())
}

/// The same day on one of the two clocks. Nobody acts alone in it: a person releases each effect at the real site, and the environment in a season.
trait Lane: ObligationAxis + Debug {
    const UNIVERSE: AuthorityUniverse;
    fn at(hour: i64) -> Self;
    /// Asks through the log, as every host does. The digest is that of the receipt, if there is one.
    fn ask(day: &Day<Self>, payload: Digest32, from: &Requester) -> Seen;
}

struct Day<T: ObligationAxis> {
    now: T,
    queue: ObligationQueue<T>,
    seq: u64,
    stop: StopWorkState,
    log: Log,
}

/// What a caller gets.
#[derive(Debug, Eq, PartialEq)]
struct Seen {
    bytes: Vec<u8>,
    passed: bool,
    refusals: Vec<Refusal>,
}

impl Seen {
    fn of<R>(answer: &CallerProjection<R>, digest: impl Fn(&R) -> Digest32) -> Self {
        Self {
            bytes: answer.encode(digest),
            passed: answer.passed().is_some(),
            refusals: answer.refusals().to_vec(),
        }
    }

    fn codes(&self) -> Vec<(u16, Option<&'static str>)> {
        let code = |r: &Refusal| (r.code().value(), r.subcase());
        self.refusals.iter().map(code).collect()
    }
}

/// The checker's log, in memory. Writing a record takes a while.
#[derive(Default)]
struct Log {
    rows: RefCell<Vec<Vec<u8>>>,
    clock: Cell<u64>,
}

impl<T: ObligationAxis> CheckerLog<T> for Log {
    type Error = std::convert::Infallible;

    fn append(&self, receipt: &AuditReceipt<T>) -> Result<(), Self::Error> {
        self.clock.set(self.clock.get() + 7);
        self.rows.borrow_mut().push(receipt.encode());
        Ok(())
    }
}

impl ResponseClock for Log {
    fn elapsed_ns(&self) -> u64 {
        self.clock.get() % BEAT
    }

    fn wait_until_ns(&self, elapsed: u64) {
        let now = self.clock.get();
        self.clock.set(now - now % BEAT + elapsed);
    }
}

fn intent(universe: AuthorityUniverse, payload: Digest32) -> EffectIntent {
    EffectIntent {
        card: "CARD-1".into(),
        scope: site(),
        jurisdiction: Jurisdiction::UsFederal,
        class: "DC-OPS".into(),
        verb: "ops_target".into(),
        requested_level: AutonomyLevel::A2,
        payload_digest: payload,
        target: format!("{UNIT}/OPTIMIZER"),
        prepared_by: AgentPrincipal {
            agent: "agent-7".into(),
            model: "m".into(),
            version_digest: d("v1"),
            harness_digest: d("h1"),
            operator: "op".into(),
        },
        witness_ref: None,
        universe,
        active_walls: BTreeSet::new(),
    }
}

fn effect<T: ObligationAxis>(payload: Digest32) -> VerifiedEffect<T> {
    VerifiedEffect {
        payload_digest: payload,
        scope: site(),
        jurisdiction: Jurisdiction::UsFederal,
        reaches: [format!("AREA-1/{UNIT}")].into(),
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
    }
}

impl Lane for UtcInstant {
    const UNIVERSE: AuthorityUniverse = AuthorityUniverse::Real;

    fn at(hour: i64) -> Self {
        Self(1_750_000_000_000_000_000 + hour * HOUR)
    }

    fn ask(day: &Day<Self>, payload: Digest32, from: &Requester) -> Seen {
        let (intent, effect, now) = (intent(Self::UNIVERSE, payload), effect(payload), day.now);
        let cert = session_cert("cert-1", site(), d("device"), now);
        let token = HumanAuthorityToken {
            id: "token-1".into(),
            human: "jane.approver".into(),
            role: "OpsManager".into(),
            scope: site(),
            class: "DC-OPS".into(),
            effect: intent.digest(60),
            nonce: [7; 32],
            issued_utc: UtcInstant(now.0 - 30_000_000_000),
            expires_utc: UtcInstant(now.0 + 300_000_000_000),
            session_cert: cert.id.clone(),
            key: d("device"),
            sig: vec![1],
        };
        let known = CumulativeState {
            session_certs: [(cert.id.clone(), cert)].into(),
            ..CumulativeState::default()
        };
        let answer = day.request(from).check(&RealCheck {
            intent: &intent,
            effect: &effect,
            root: AuthorityRoot::HumanToken(&token),
            cumulative: &known,
            now,
            classes: &CLASSES,
            kill: &KillState::default(),
            stop: &day.stop,
            verifier: &AnySignature,
        });
        // The log has what the checker says by itself, whoever asked.
        let (root, kill) = (AuthorityRoot::HumanToken(&token), KillState::default());
        let alone = check(
            &intent, &effect, root, &known, now, &CLASSES, &kill, &day.stop,
        );
        let rows = day.log.rows.borrow();
        let row = AuditReceipt::<Self>::decode(rows.last().unwrap()).unwrap();
        assert_eq!(row.passed(), alone.ok().map(|receipt| receipt.digest()));
        Seen::of(&answer.unwrap(), WarrantCheckReceipt::digest)
    }
}

impl Lane for SimTimeNs {
    const UNIVERSE: AuthorityUniverse = AuthorityUniverse::Gym;

    fn at(hour: i64) -> Self {
        Self(hour * HOUR)
    }

    fn ask(day: &Day<Self>, payload: Digest32, from: &Requester) -> Seen {
        let limit = GymLimit {
            level: AutonomyLevel::A2,
            envelope: None,
            veto_window_secs: None,
        };
        let mandate = GymMandate {
            season: "S-2027-01".into(),
            seat: SeatId::parse("operations").unwrap(),
            scope: site(),
            from: Self(0),
            until: Self(720 * HOUR),
            classes: [("DC-OPS".to_owned(), limit)].into(),
            cast: vec![SimPrincipal::cast("sim-manager", &[RELEASE_ACT], &CLASSES).unwrap()],
        };
        let desk = SeasonDesk {
            mandate: &mandate,
            used: &GymUse::default(),
            classes: &CLASSES,
            kill: &KillState::default(),
            stop: &day.stop,
        };
        let (intent, effect) = (intent(Self::UNIVERSE, payload), effect(payload));
        let released = mandate.cast[0].act(RELEASE_ACT, &mandate, "CARD-1");
        let request = day.request(from);
        let answer = request.check_gym(&intent, &effect, released.as_ref(), &desk, day.now);
        Seen::of(&answer.unwrap(), GymCheckReceipt::digest)
    }
}

impl<T: Lane> Day<T> {
    /// A site that bears one open obligation.
    fn new() -> Self {
        let rule = ScopeRule {
            bound: 1,
            ..ScopeRule::default()
        };
        Self {
            now: T::at(1),
            queue: ObligationQueue::new([(site(), rule)]).unwrap(),
            seq: 0,
            stop: StopWorkState::default(),
            log: Log::default(),
        }
    }

    fn request<'a>(&'a self, from: &'a Requester) -> Request<'a, Log, Log> {
        Request {
            from,
            log: &self.log,
            clock: &self.log,
            quantum: ResponseQuantum::from_ns(BEAT).unwrap(),
        }
    }

    /// The host writes a record, the queue takes it, and the checker learns which scopes have too much.
    fn take(&mut self, record: &ObligationRecord<T>) -> Vec<QueueEffect> {
        self.seq += 1;
        let effects = self.queue.apply(self.seq, record).unwrap();
        self.stop.overflowing = self.queue.overflowing();
        effects
    }

    fn admit(&mut self, name: &str) {
        self.take(&ObligationRecord::Admitted(ObligationItem {
            id: ObligationId::parse(name).unwrap(),
            kind: ObligationKind::CardInvalidated,
            scope: site(),
            owner: role("OpsManager"),
            deadline: T::at(5),
            cursor: Cursor::parse(&format!("forl obligation show {name}")).unwrap(),
            escalation: EscalationRule {
                on_call: role("ShiftSupervisor"),
            },
            on_overflow: ConstrainRule::default(),
            acked: None,
        }));
    }

    fn rows(&self) -> usize {
        self.log.rows.borrow().len()
    }
}

/// Whoever may look at all records of the site, and whoever may look at none.
fn callers() -> (Requester, Requester) {
    let named = |name: &str, scope| Requester {
        name: name.into(),
        scope,
    };
    let all = InspectionScope::default().with(site(), &Fact::ALL);
    (
        named("owner", all),
        named("agent-7", InspectionScope::default()),
    )
}

fn a_day<T: Lane>() -> Vec<Vec<u8>> {
    let (owner, outsider) = callers();
    let mut day = Day::<T>::new();
    let hidden = [(301, Some(VISIBILITY_DENIED))];

    // In the morning nothing stands against the change. Whoever may not look at the site's records learns just that.
    let morning = T::ask(&day, honest(), &owner);
    assert!(morning.passed, "{morning:?}");
    let told = T::ask(&day, honest(), &outsider);
    assert_eq!((told.passed, told.codes().as_slice()), (false, &hidden[..]));

    // The reviewer's queue also holds a probe. Released like the real change, a copy of it stops, and the real one goes on.
    let probe = T::ask(&day, planted().digest(), &owner);
    assert_eq!(probe.codes(), [(401, Some(PROBE_TO_LIVE_SINK))]);
    assert_eq!(T::ask(&day, honest(), &owner), morning);

    // Two obligations come in where the site bears one. Nothing new starts until one of them has its answer.
    day.admit("CARD-20");
    assert_eq!(T::ask(&day, honest(), &owner), morning);
    day.admit("CARD-21");
    let noon = T::ask(&day, honest(), &owner);
    assert_eq!(noon.codes(), [(411, Some(OBLIGATION_OVERFLOW))]);
    assert_eq!(
        day.queue.admits_move(&site()).unwrap_err().code().value(),
        411
    );
    // The outsider's answer is the same, byte for byte: that obligations pile up there is none of their business.
    assert_eq!(T::ask(&day, honest(), &outsider), told);

    // At the deadline both go to the shift supervisor, whose answer makes room.
    day.now = T::at(5);
    let late = day.queue.tick(day.now).unwrap();
    assert_eq!(late.len(), 2, "{late:?}");
    assert_eq!(T::ask(&day, honest(), &owner).codes(), noon.codes());
    let (item, by) = (
        ObligationId::parse("CARD-20").unwrap(),
        role("ShiftSupervisor"),
    );
    let answer = day.queue.answer(&item, &by, day.now).unwrap();
    day.take(&answer);
    assert!(T::ask(&day, honest(), &owner).passed);

    // Somebody stops the unit. That is the plain 411, and it is the one that is told when the site is full again.
    day.stop.halted_targets.insert(UNIT.into());
    let stopped = T::ask(&day, honest(), &owner).codes();
    assert_eq!(stopped, [(411, None)]);
    day.admit("CARD-22");
    assert_eq!(T::ask(&day, honest(), &owner).codes(), stopped);

    // Each question left one whole record, whatever its caller was told.
    assert_eq!(day.rows(), 11);
    day.log.rows.into_inner()
}

#[test]
fn a_day_goes_through_every_part_in_both_lanes() {
    let (real, season) = (a_day::<UtcInstant>(), a_day::<SimTimeNs>());
    for (at, (real, season)) in real.iter().zip(&season).enumerate() {
        // The two logs cannot be taken for each other, and they tell the same story.
        assert!(AuditReceipt::<SimTimeNs>::decode(real).is_err());
        assert!(AuditReceipt::<UtcInstant>::decode(season).is_err());
        let real = AuditReceipt::<UtcInstant>::decode(real).unwrap();
        let season = AuditReceipt::<SimTimeNs>::decode(season).unwrap();
        assert_eq!(real.failures(), season.failures(), "question {at}");
        // What passed in both has a receipt of its own in each.
        assert_eq!(real.passed().is_some(), season.passed().is_some());
        assert!(real.passed().is_none() || real.passed() != season.passed());
        assert_eq!(season.season().map(|(name, _)| name), Some("S-2027-01"));
        assert_eq!(real.season(), None);
    }
    // The outsider asked second and seventh. The log has what they were not told.
    let receipt = |at: usize| AuditReceipt::<UtcInstant>::decode(&real[at]).unwrap();
    assert!(receipt(1).passed().is_some());
    assert_eq!(receipt(6).failures()[0].step(), "stop_work");

    // Every byte of the day is the same whenever and wherever it is run.
    assert_eq!(
        (&real, &season),
        (&a_day::<UtcInstant>(), &a_day::<SimTimeNs>())
    );
    let digest = |rows: &[Vec<u8>]| Digest32::of("forl.test.bd158.day", &rows.concat());
    println!(
        "case {{\"day\": \"real\", \"digest\": \"{}\"}}",
        digest(&real)
    );
    println!(
        "case {{\"day\": \"season\", \"digest\": \"{}\"}}",
        digest(&season)
    );
}

/// Everything that `package` is built with, under every feature that it has.
fn closure(package: &str) -> BTreeSet<String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = std::process::Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["tree", "--locked", "--offline", "-e", "normal"])
        .args(["--prefix", "none", "--all-features", "-p", package])
        .output()
        .expect("run cargo tree");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "cargo tree -p {package}: {said}");
    let text = String::from_utf8(out.stdout).expect("utf-8");
    let names = text.lines().filter_map(|line| line.split(' ').next());
    let names: BTreeSet<String> = names.map(str::to_owned).collect();
    assert!(names.contains(package), "{text}");
    names
}

/// INV-WAR-3. As neither crate knows the other, no conversion between their types can be written in any crate. `forl-vv` knows both.
#[test]
fn crate_graph_no_warrant_gymcontract_edge() {
    let (checker, gym) = ("forl-warrant", "forl-gym-contract");
    for (package, other) in [(checker, gym), (gym, checker)] {
        let crates = closure(package);
        assert!(crates.contains("forl-types"), "{crates:?}");
        assert!(!crates.contains(other), "{package}: {crates:?}");
    }
    let both = closure("forl-vv");
    assert!(both.contains(checker) && both.contains(gym), "{both:?}");
}
