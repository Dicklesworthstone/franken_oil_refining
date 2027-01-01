//! BD-158.3 (INV-WAR-19): the obligation queue over the real log. `forl-warrant` may not know `forl-store` and the other way round, so they meet
//! here, as they will in the daemon and in the host of a season.
//!
//! A process that is killed is a commit that unwinds after one of its steps. What the disk then lacks is cut from the log's end: everything that no
//! sync had confirmed, a part of it, or nothing.

use forl_registry::RegistrySchema;
use forl_registry::schemas::Crates;
use forl_store::{Body, Entry, INLINE_LIMIT, Journal, Metadata, Step};
use forl_types::{
    AxisStamp, Digest32, KeyToken, QuadTemporalStamp, RightsLabel, SchemaId, SeatScope, SimTimeNs,
    SiteUid, TimeAxis, UtcInstant, WorldId,
};
use forl_warrant::{
    ConstrainRule, Cursor, Escalation, EscalationRule, FallbackCheck, ObligationAxis, ObligationId,
    ObligationItem, ObligationKind, ObligationQueue, ObligationRecord, ObligationState, OwnerRef,
    Posture, Postures, QueueEffect, SafeFallbackRef, ScopeRule,
};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const SCHEMA: &str = "forl.warrant.obligation-record.v1";
const NOW: UtcInstant = UtcInstant(1_750_000_000_000_000_000);

/// A folder of its own, which goes with the test.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("forl-vv-obligations-{}-{n}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).expect("a new folder");
        Self(path)
    }

    fn log(&self) -> PathBuf {
        self.0.join("journal.provisional")
    }

    fn length(&self) -> u64 {
        fs::metadata(self.log()).expect("the log").len()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The stamp under which a host keeps a record of this axis.
trait Kept: ObligationAxis {
    fn stamp(self) -> AxisStamp;
}

impl Kept for UtcInstant {
    fn stamp(self) -> AxisStamp {
        let stamp = QuadTemporalStamp::new(TimeAxis::Utc, (self, self), None, self, self, None);
        AxisStamp::Utc(stamp.expect("one instant"))
    }
}

impl Kept for SimTimeNs {
    fn stamp(self) -> AxisStamp {
        let world = TimeAxis::Sim(WorldId::parse("WORLD-158").expect("a world"));
        let stamp = QuadTemporalStamp::new(world, (self, self), None, self, self, None);
        AxisStamp::Sim(stamp.expect("one instant"))
    }
}

/// What a daemon or the host of a season does: append the record, have it synced, and only then apply it.
struct Host<T: Kept> {
    journal: Journal,
    queue: ObligationQueue<T>,
}

impl<T: Kept> Host<T> {
    fn create(root: &Path, rules: Vec<(SeatScope, ScopeRule)>) -> Self {
        Self {
            journal: Journal::create(root).expect("a new log"),
            queue: ObligationQueue::new(rules).expect("each scope once"),
        }
    }

    /// Starts again from what the disk has.
    fn open(root: &Path, rules: Vec<(SeatScope, ScopeRule)>) -> (Self, Vec<QueueEffect>) {
        let mut journal = Journal::open(root).expect("a log that was cut opens");
        let mut records = Vec::new();
        for seq in 1..=journal.head().seq {
            let record = journal
                .read(seq)
                .expect("a whole record")
                .expect("it is there");
            let Entry::Data { meta, body } = record.entry else {
                continue;
            };
            assert_eq!(meta.schema.as_str(), SCHEMA);
            let bytes = match body {
                Body::Inline(bytes) => bytes,
                Body::Cas(blob) => journal.blobs().read(blob).expect("its blob"),
            };
            let record = ObligationRecord::decode(&bytes).expect("an obligation record");
            records.push((seq, record));
        }
        let pairs = records.iter().map(|(seq, record)| (*seq, record));
        let (queue, effects) = ObligationQueue::replay(rules, pairs).expect("it fits");
        (Self { journal, queue }, effects)
    }

    fn commit(&mut self, record: &ObligationRecord<T>, at: T) -> Vec<QueueEffect> {
        let meta = Metadata {
            schema: SchemaId::parse(SCHEMA).expect("a schema's name"),
            stamp: at.stamp(),
            rights: RightsLabel::default(),
            corrects: None,
        };
        let head = self.journal.head();
        let anchor = self
            .journal
            .append(head, meta, &record.encode())
            .expect("the log takes it");
        self.queue.apply(anchor.seq, record).expect("it fits")
    }

    fn admit(&mut self, item: &ObligationItem<T>, at: T) -> Vec<QueueEffect> {
        self.commit(&ObligationRecord::Admitted(item.clone()), at)
    }

    fn answer(&mut self, name: &str, by: &str, at: T) -> Vec<QueueEffect> {
        let record = self.queue.answer(&named(name), &role(by), at);
        self.commit(&record.expect("theirs to answer"), at)
    }

    /// Runs `action` and ends it once `last` has returned, as a kill ends a process. Nobody gets an answer.
    fn killed_after(mut self, last: Step, action: impl FnOnce(&mut Self)) {
        self.journal.watch_steps(move |step| {
            if step == last {
                resume_unwind(Box::new("killed"));
            }
        });
        let ended = catch_unwind(AssertUnwindSafe(|| action(&mut self)));
        assert!(ended.is_err(), "{last:?} was never taken");
    }

    fn states(&self) -> Vec<(String, ObligationState<T>)> {
        let open = self.queue.open();
        open.map(|item| {
            (
                item.id.to_string(),
                self.queue.state(&item.id).expect("open"),
            )
        })
        .collect()
    }
}

fn named(name: &str) -> ObligationId {
    ObligationId::parse(name).expect("a name")
}

fn role(name: &str) -> OwnerRef {
    OwnerRef::Role(KeyToken::parse(name).expect("a role"))
}

fn site(n: u32) -> SeatScope {
    SeatScope::Site(SiteUid::parse(&format!("SITE-{n:06}")).expect("a site"))
}

fn item<T: Kept>(name: &str, kind: ObligationKind, at: T) -> ObligationItem<T> {
    ObligationItem {
        id: named(name),
        kind,
        scope: site(1),
        owner: role("OpsManager"),
        deadline: at,
        cursor: Cursor::parse(&format!("forl obligation show {name}")).expect("one line"),
        escalation: EscalationRule {
            on_call: role("ShiftSupervisor"),
        },
        on_overflow: ConstrainRule {
            classes: BTreeSet::from(["DC-OPS".to_owned()]),
        },
        acked: None,
    }
}

/// An item whose record is too long to stand in the log itself.
fn long<T: Kept>(name: &str, at: T) -> ObligationItem<T> {
    let mut item = item(name, ObligationKind::PolicyRevoked, at);
    item.on_overflow.classes = (0..600).map(|n| format!("DC-LONG-{n:04}")).collect();
    let bytes = ObligationRecord::Admitted(item.clone()).encode();
    assert!(bytes.len() > INLINE_LIMIT);
    item
}

fn rules(bound: usize) -> Vec<(SeatScope, ScopeRule)> {
    let to = SafeFallbackRef::parse("SAFE-FEED-90").expect("a fallback");
    let rule = ScopeRule {
        bound,
        fallbacks: BTreeMap::from([("DC-OPS".to_owned(), to)]),
    };
    [1, 2].map(|n| (site(n), rule.clone())).into()
}

fn after(seconds: i64) -> UtcInstant {
    UtcInstant(NOW.0 + seconds * 1_000_000_000)
}

/// What is left of the log after the last sync: nothing, a part, or all of it.
const LEFT: [fn(u64) -> u64; 3] = [|_| 0, |rest| rest / 2, |rest| rest];

/// Cuts what the disk never got.
fn lose(scratch: &Scratch, synced: u64, left: fn(u64) -> u64) {
    let length = synced + left(scratch.length() - synced);
    let log = fs::OpenOptions::new().write(true).open(scratch.log());
    log.expect("the log").set_len(length).expect("it is cut");
}

#[test]
fn store_round_trip_crash_before_ack() {
    let stop = named("STOP-1");
    for last in [Step::RecordWritten, Step::LogSynced] {
        for (n, left) in LEFT.into_iter().enumerate() {
            let what = format!("{last:?}, {n}");
            let scratch = Scratch::new();
            let mut host = Host::create(&scratch.0, rules(9));
            let admitted = item("STOP-1", ObligationKind::StopWork, after(60));
            host.admit(&admitted, NOW);
            host.admit(&long("LONG-1", after(50)), NOW);
            host.queue.shown(&stop, after(1)).expect("it is there");
            let synced = scratch.length();
            host.killed_after(last, |host| {
                host.answer("STOP-1", "OpsManager", after(2));
            });
            // What was synced is there, whatever happens.
            let kept = match last {
                Step::LogSynced => scratch.length(),
                _ => synced,
            };
            lose(&scratch, kept, left);

            let (mut host, first) = Host::open(&scratch.0, rules(9));
            let survived = last == Step::LogSynced || n == 2;
            let state = host.queue.state(&stop).expect("no item is lost");
            let answered = matches!(state, ObligationState::Acknowledged(_));
            assert_eq!(answered, survived, "{what}");
            let mut pending = vec!["LONG-1"];
            if !survived {
                // It is pending and nothing more, and its owner sees it again.
                assert_eq!(state, ObligationState::Admitted, "{what}");
                assert_eq!(host.queue.item(&stop), Some(&admitted), "{what}");
                pending.push("STOP-1");
            }
            let show = |name: &&str| QueueEffect::Show {
                item: named(name),
                to: role("OpsManager"),
            };
            assert_eq!(first, pending.iter().map(show).collect::<Vec<_>>());

            // The same answer once more does no harm, and now it is durable.
            host.answer("STOP-1", "OpsManager", after(3));
            let state = host.queue.state(&stop);
            drop(host);
            let (host, _) = Host::<UtcInstant>::open(&scratch.0, rules(9));
            assert_eq!(host.queue.state(&stop), state, "{what}");
            assert!(matches!(state, Some(ObligationState::Acknowledged(_))));
        }
    }
}

/// An admission that was killed is there as a whole or not at all, and whoever got no answer admits the item again.
#[test]
fn an_admission_that_was_killed_can_be_made_again() {
    let short = item("ONE", ObligationKind::GrantRevoked, after(60));
    let big = long("ONE", after(60));
    let log = [Step::RecordWritten, Step::LogSynced];
    let blob = [
        Step::BlobWritten,
        Step::BlobSynced,
        Step::BlobNamed,
        Step::DirectorySynced,
    ];
    let cases = (log.map(|step| (&short, step)).into_iter())
        .chain(blob.into_iter().chain(log).map(|step| (&big, step)));
    for (one, last) in cases {
        for left in LEFT {
            let scratch = Scratch::new();
            let mut host = Host::create(&scratch.0, rules(9));
            host.admit(&item("FIRST", ObligationKind::StopWork, after(70)), NOW);
            let synced = scratch.length();
            host.killed_after(last, |host| {
                host.admit(one, NOW);
            });
            let kept = match last {
                Step::LogSynced => scratch.length(),
                _ => synced,
            };
            lose(&scratch, kept, left);
            let (mut host, _) = Host::open(&scratch.0, rules(9));
            let there = host.queue.item(&one.id).cloned();
            assert!(there.is_none() || there.as_ref() == Some(one), "{last:?}");
            assert!(there.is_some() || last != Step::LogSynced, "{last:?}");
            host.admit(one, after(1));
            assert_eq!(host.queue.item(&one.id), Some(one), "{last:?}");
            let states = host.states();
            assert_eq!(states.len(), 2, "{last:?}");
            drop(host);
            let (host, _) = Host::<UtcInstant>::open(&scratch.0, rules(9));
            assert_eq!(host.states(), states, "{last:?}");
        }
    }
}

#[test]
fn ack_after_log_fsync_only() {
    let scratch = Scratch::new();
    let mut host = Host::create(&scratch.0, rules(9));
    host.admit(&item("STOP-1", ObligationKind::StopWork, after(60)), NOW);
    let taken = Arc::new(Mutex::new(Vec::new()));
    let steps = Arc::clone(&taken);
    host.journal
        .watch_steps(move |step| steps.lock().expect("one thread").push(step));
    let id = named("STOP-1");
    let answer = host.queue.answer(&id, &role("OpsManager"), after(1));
    // The prepared answer has touched neither the log nor the queue.
    assert!(taken.lock().expect("one thread").is_empty());
    assert_eq!(host.queue.state(&id), Some(ObligationState::Admitted));
    let answer = answer.expect("theirs to answer");
    host.commit(&answer, after(1));
    let steps = taken.lock().expect("one thread").clone();
    assert_eq!(steps, [Step::RecordWritten, Step::LogSynced]);

    // What the queue names is the record at that place in the log.
    let Some(ObligationState::Acknowledged(ack)) = host.queue.state(&id) else {
        panic!("it is answered");
    };
    assert_eq!(ack.seq, host.journal.head().seq);
    let record = host.journal.read(ack.seq).expect("a whole record");
    let Entry::Data {
        body: Body::Inline(bytes),
        ..
    } = record.expect("it is there").entry
    else {
        panic!("a short record");
    };
    assert_eq!(ObligationRecord::<UtcInstant>::decode(&bytes), Ok(answer));
    assert_eq!(Digest32::of(SCHEMA, &bytes), ack.record);
}

/// An owner who is never woken sees the item all the same. Seen is not answered, before a crash and after it.
#[test]
fn delivery_vs_ack_states() {
    let (world, due) = (SimTimeNs(0), SimTimeNs(3_600_000_000_000));
    let scratch = Scratch::new();
    let id = named("CARD-7");
    let mut host = Host::create(&scratch.0, rules(9));
    let first = host.admit(&item("CARD-7", ObligationKind::CardInvalidated, due), world);
    let show = QueueEffect::Show {
        item: id.clone(),
        to: role("OpsManager"),
    };
    assert_eq!(first, std::slice::from_ref(&show));
    assert_eq!(host.queue.state(&id), Some(ObligationState::Admitted));
    host.queue.shown(&id, SimTimeNs(5)).expect("it is there");
    let since = SimTimeNs(5);
    let shown = ObligationState::Shown { since };
    assert_eq!(host.states(), [("CARD-7".to_owned(), shown)]);
    let escalate = QueueEffect::Escalate {
        item: id.clone(),
        to: role("ShiftSupervisor"),
        why: Escalation::Deadline,
    };
    let late = host.queue.tick(due).expect("time goes on");
    assert_eq!(late, std::slice::from_ref(&escalate));

    drop(host);
    let (mut host, again) = Host::open(&scratch.0, rules(9));
    assert_eq!(again, [show]);
    assert_eq!(host.queue.state(&id), Some(ObligationState::Admitted));
    let late = host.queue.tick(due).expect("time goes on");
    assert_eq!(late, [escalate]);
    host.answer("CARD-7", "ShiftSupervisor", due);

    drop(host);
    let (host, again) = Host::<SimTimeNs>::open(&scratch.0, rules(9));
    assert_eq!(again, []);
    let state = host.queue.state(&id);
    assert!(matches!(state, Some(ObligationState::Acknowledged(ack)) if ack.seq == 2));
}

/// The fallback holds the feed at 90 t/h, and the tank that takes the product has to have room for a day of it.
struct TankRoom(Cell<u32>);

impl FallbackCheck for TankRoom {
    fn passes(
        &self,
        scope: &SeatScope,
        class: &str,
        fallback: &SafeFallbackRef,
    ) -> Result<Digest32, String> {
        let feed: u32 = fallback
            .as_str()
            .strip_prefix("SAFE-FEED-")
            .and_then(|feed| feed.parse().ok())
            .ok_or("no feed rate")?;
        let (room, need) = (self.0.get(), feed * 24);
        if need > room {
            return Err(format!("{need} t a day do not fit into {room} t"));
        }
        let passed = format!("{scope:?} {class} {fallback} {room} {need}");
        Ok(Digest32::of("forl.test.fallback-check", passed.as_bytes()))
    }
}

#[test]
fn overflow_fallback_transition() {
    const BOUND: usize = 200;
    let scratch = Scratch::new();
    let mut host = Host::create(&scratch.0, rules(BOUND));
    let (tank, mut postures) = (TankRoom(Cell::new(5_000)), Postures::default());
    let follow = |postures: &mut Postures, effects: &[QueueEffect]| {
        for effect in effects {
            postures.follow(effect, &tank);
        }
    };
    for n in 0..=BOUND {
        assert_eq!(*postures.of(&site(1), "DC-OPS"), Posture::Policy, "{n}");
        let card = item(
            &format!("CARD-{n}"),
            ObligationKind::CardInvalidated,
            after(n as i64),
        );
        let effects = host.admit(&card, NOW);
        follow(&mut postures, &effects);
    }
    let to = SafeFallbackRef::parse("SAFE-FEED-90").expect("a fallback");
    let check = tank.passes(&site(1), "DC-OPS", &to).expect("there is room");
    let fallback = Posture::Fallback { to, check };
    let held_back = |host: &Host<UtcInstant>, postures: &Postures, posture: &Posture| {
        assert_eq!(postures.of(&site(1), "DC-OPS"), posture);
        // The other site keeps its policy and takes new work.
        assert_eq!(*postures.of(&site(2), "DC-OPS"), Posture::Policy);
        assert!(host.queue.admits_move(&site(2)).is_ok());
        let refusal = host.queue.admits_move(&site(1)).expect_err("too many");
        assert_eq!(
            (
                refusal.code().value(),
                refusal.subcase(),
                refusal.exit().value()
            ),
            (411, Some("obligation_queue_overflow"), 7)
        );
    };
    held_back(&host, &postures, &fallback);

    // After a crash the flood is there as before, and so is what it holds back. In the meantime the tank has filled, so the fallback fails its
    // check: the class stands still, and that is an obligation of its own, which the full queue takes.
    drop(host);
    let (mut host, first) = Host::open(&scratch.0, rules(BOUND));
    assert_eq!(host.queue.open().len(), BOUND + 1);
    tank.0.set(2_000);
    let mut postures = Postures::default();
    follow(&mut postures, &first);
    let held = postures.of(&site(1), "DC-OPS").clone();
    assert!(matches!(&held, Posture::Held { why } if why.contains("do not fit into 2000 t")));
    held_back(&host, &postures, &held);
    let fired = ObligationKind::OrderFallbackFired { infeasible: true };
    let fired = host.admit(&item("FIRED-1", fired, after(-1)), NOW);
    assert!(matches!(&fired[..], [QueueEffect::Show { item, .. }] if *item == named("FIRED-1")));
    assert_eq!(host.queue.open().next().expect("open").id, named("FIRED-1"));

    // Two answers, and the site is at its bound.
    let effects = host.answer("FIRED-1", "OpsManager", after(1));
    follow(&mut postures, &effects);
    held_back(&host, &postures, &held);
    let effects = host.answer("CARD-0", "OpsManager", after(1));
    follow(&mut postures, &effects);
    assert_eq!(postures, Postures::default());
    assert!(host.queue.admits_move(&site(1)).is_ok());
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
}

/// Random histories with a kill at a random step and a random loss each: whatever the host was told is done is there afterwards, and nothing is
/// answered of which nobody was told and no record is there.
#[test]
fn what_the_host_was_told_is_there_after_every_kill() {
    let mut random = Random(1_583);
    let (mut kept, mut gone) = (0, 0);
    for round in 0..60 {
        let scratch = Scratch::new();
        // Each item, and whether its answer was confirmed.
        let mut told: BTreeMap<String, bool> = BTreeMap::new();
        let mut host = Host::create(&scratch.0, rules(3));
        for _ in 0..4 {
            for _ in 0..random.below(5) {
                let name = format!("ITEM-{}", random.below(6));
                let known = told.contains_key(&name);
                match known {
                    true => host.answer(&name, "OpsManager", NOW),
                    false => {
                        let due = after(random.below(50) as i64);
                        host.admit(&item(&name, ObligationKind::WitnessExpired, due), NOW)
                    }
                };
                told.insert(name, known);
            }
            let synced = scratch.length();
            let name = format!("ITEM-{}", random.below(6));
            let known = told.contains_key(&name);
            let last = [Step::RecordWritten, Step::LogSynced][random.below(2) as usize];
            host.killed_after(last, |host| {
                match known {
                    true => host.answer(&name, "OpsManager", NOW),
                    false => host.admit(&long(&name, after(9)), NOW),
                };
            });
            let left = LEFT[random.below(3) as usize];
            let all = scratch.length();
            lose(
                &scratch,
                if last == Step::LogSynced { all } else { synced },
                left,
            );
            host = Host::open(&scratch.0, rules(3)).0;
            for (one, answered) in &told {
                let state = host.queue.state(&named(one)).expect("no item is lost");
                let is = matches!(state, ObligationState::Acknowledged(_));
                // Only the commit that was killed may have done more than anybody was told.
                let more = known && *one == name && !answered;
                assert!(is == *answered || more, "round {round}: {one}");
            }
            // What the killed commit wanted is there if its record is, and then it counts as done.
            let state = host.queue.state(&named(&name));
            let is = matches!(state, Some(ObligationState::Acknowledged(_)));
            let there = if known { is } else { state.is_some() };
            if there {
                kept += 1;
                let before = told.get(&name).copied().unwrap_or(false);
                told.insert(name, before || is);
            } else {
                gone += 1;
                assert_eq!(last, Step::RecordWritten, "round {round}");
            }
            let open = told.values().filter(|answered| !**answered).count();
            assert_eq!(host.queue.open().len(), open, "round {round}");
        }
    }
    println!("{kept} killed commits were kept, {gone} were not");
    assert!(kept > 20 && gone > 20);
}

/// Every crate that `package` is built with.
fn closure(package: &str, features: &[&str]) -> BTreeSet<String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = std::process::Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["tree", "--locked", "--offline", "-e", "normal"])
        .args(["--prefix", "none", "-p", package])
        .args(features)
        .output()
        .expect("run cargo tree");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "cargo tree -p {package}: {said}");
    let text = String::from_utf8(out.stdout).expect("utf-8");
    let names = text
        .lines()
        .filter_map(|line| line.split_whitespace().next());
    let names: BTreeSet<String> = names.map(str::to_owned).collect();
    assert!(names.contains(package), "{text}");
    names
}

#[test]
fn warrant_has_no_store_edge() {
    let crates = closure("forl-warrant", &["--features", "full"]);
    assert!(crates.contains("forl-registry"));
    assert!(!crates.contains("forl-store"), "{crates:?}");
    // The question can be answered with yes.
    let here = closure("forl-vv", &["--features", "vv-m1"]);
    assert!(here.contains("forl-store") && here.contains("forl-warrant"));
}

/// `forl-gym` is not written yet. Its row says what it may depend on, and none of that leads to the store.
#[test]
fn gym_has_no_store_edge() {
    let rows = Crates::parse(include_bytes!("../../../registries/crates.toml"));
    let rows = rows.expect("the crate register");
    let mut wanted = rows.crates["forl-gym"].deps.clone();
    wanted.push("forl-gym".into());
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (there, later): (Vec<_>, Vec<_>) = wanted
        .iter()
        .partition(|name| crates.join(name).join("Cargo.toml").is_file());
    assert!(there.len() >= 4, "{there:?}");
    for name in there {
        let features: &[&str] = match name.as_str() {
            "forl-warrant" => &["--features", "full"],
            _ => &[],
        };
        let built = closure(name, features);
        assert!(!built.contains("forl-store"), "{name}: {built:?}");
    }
    for name in later {
        let deps = &rows.crates[name].deps;
        assert!(!deps.contains(&"forl-store".to_owned()), "{name}");
    }
}
