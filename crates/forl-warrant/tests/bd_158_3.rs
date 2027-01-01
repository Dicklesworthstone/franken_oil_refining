//! BD-158.3 (INV-WAR-19): what has to reach its owner is never ranked, never left out and never silently late, and too much of it holds back the
//! work and not the items. That the axes do not mix stands in `src/obligation.rs`, where it does not compile. The round trip through a real log is
//! `forl-vv`'s `bd_158_3_store`.

use forl_registry::Milestone;
use forl_types::{
    DecodeErrorKind, Digest32, FixKind, KeyToken, SceFlags, SeatId, SeatScope, SimTimeNs, SiteUid,
    UtcInstant,
};
use forl_warrant::*;
use std::collections::{BTreeMap, BTreeSet};

mod common;
use common::{check, session_cert, shipped, unchanged};

const NOW: UtcInstant = UtcInstant(1_750_000_000_000_000_000);

fn d(text: &str) -> Digest32 {
    Digest32::of("forl.test.bd158-3", text.as_bytes())
}

fn site(n: u32) -> SeatScope {
    SeatScope::Site(SiteUid::parse(&format!("SITE-{n:06}")).unwrap())
}

fn role(name: &str) -> OwnerRef {
    OwnerRef::Role(KeyToken::parse(name).unwrap())
}

fn named(name: &str) -> ObligationId {
    ObligationId::parse(name).unwrap()
}

fn classes(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn item<T: ObligationAxis>(
    name: &str,
    kind: ObligationKind,
    scope: SeatScope,
    at: T,
) -> ObligationItem<T> {
    ObligationItem {
        id: named(name),
        kind,
        scope,
        owner: role("OpsManager"),
        deadline: at,
        cursor: Cursor::parse(&format!("forl obligation show {name}")).unwrap(),
        escalation: EscalationRule {
            on_call: role("ShiftSupervisor"),
        },
        on_overflow: ConstrainRule {
            classes: classes(&["DC-OPS"]),
        },
        acked: None,
    }
}

fn card(n: usize, scope: SeatScope, at: i64) -> ObligationItem<SimTimeNs> {
    item(
        &format!("CARD-{n}"),
        ObligationKind::CardInvalidated,
        scope,
        SimTimeNs(at),
    )
}

fn rule(bound: usize) -> ScopeRule {
    let fallback = |class: &str| {
        let to = SafeFallbackRef::parse(&format!("SAFE-{class}")).unwrap();
        (class.to_owned(), to)
    };
    ScopeRule {
        bound,
        fallbacks: ["DC-OPS", "DC-SCHED"].map(fallback).into(),
    }
}

/// Sites 1 and 2 and the company, each with this bound.
fn queue<T: ObligationAxis>(bound: usize) -> ObligationQueue<T> {
    let scopes = [site(1), site(2), SeatScope::Company];
    ObligationQueue::new(scopes.map(|scope| (scope, rule(bound)))).unwrap()
}

/// The host's log: each record gets the next place, and the queue takes it.
struct Log<T: ObligationAxis> {
    queue: ObligationQueue<T>,
    records: Vec<ObligationRecord<T>>,
}

impl<T: ObligationAxis + std::fmt::Debug> Log<T> {
    fn new(queue: ObligationQueue<T>) -> Self {
        Self {
            queue,
            records: Vec::new(),
        }
    }

    fn append(&mut self, record: ObligationRecord<T>) -> Vec<QueueEffect> {
        self.records.push(record.clone());
        let seq = self.records.len() as u64;
        self.queue.apply(seq, &record).unwrap()
    }

    fn admit(&mut self, item: ObligationItem<T>) -> Vec<QueueEffect> {
        self.append(ObligationRecord::Admitted(item))
    }

    fn answer(&mut self, id: &str, by: &str, at: T) -> Vec<QueueEffect> {
        let record = self.queue.answer(&named(id), &role(by), at).unwrap();
        self.append(record)
    }
}

fn names<'a, T: ObligationAxis + 'a>(
    items: impl IntoIterator<Item = &'a ObligationItem<T>>,
) -> Vec<String> {
    items.into_iter().map(|item| item.id.to_string()).collect()
}

/// `check()` of an ordinary change of how a unit runs, which a person has released, at a site whose host hands on what overflows.
fn move_at(
    scope: SeatScope,
    stop: &StopWorkState,
) -> Result<WarrantCheckReceipt, Box<WarrantRefusal>> {
    move_from(scope.clone(), scope, stop)
}

/// The same with an intent that names one scope, for an effect in another.
fn move_from(
    said: SeatScope,
    scope: SeatScope,
    stop: &StopWorkState,
) -> Result<WarrantCheckReceipt, Box<WarrantRefusal>> {
    let payload = d("raise the feed by 3 m3/h");
    let intent = EffectIntent {
        card: "CARD-OPS-1".into(),
        scope: said,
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
        scope: scope.clone(),
        jurisdiction: Jurisdiction::UsFederal,
        reaches: BTreeSet::from(["UNIT-FCC-1".to_owned()]),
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
    let key = d("device");
    let cert = session_cert("cert-1", scope.clone(), key, NOW);
    let token = HumanAuthorityToken {
        id: "token-1".into(),
        human: "jane.approver".into(),
        role: "OpsManager".into(),
        scope,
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
        &intent,
        &effect,
        AuthorityRoot::HumanToken(&token),
        &known,
        NOW,
        &shipped(DeploymentOption::A, Milestone::M1),
        &KillState::default(),
        stop,
    )
}

fn stop_state<T: ObligationAxis>(queue: &ObligationQueue<T>) -> StopWorkState {
    StopWorkState {
        overflowing: queue.overflowing(),
        ..StopWorkState::default()
    }
}

#[test]
fn inv_war_19_obligation_flood_never_truncated() {
    const FLOOD: usize = 10_000;
    let mut log = Log::new(queue::<UtcInstant>(100));
    let hour = 3_600_000_000_000;
    for n in 0..FLOOD {
        // All of them are more urgent than the stop-work that comes last.
        let due = UtcInstant(NOW.0 + (n as i64 * 7_919) % hour);
        log.admit(item(
            &format!("CARD-{n}"),
            ObligationKind::CardInvalidated,
            site(1),
            due,
        ));
    }
    let deadline = UtcInstant(NOW.0 + hour);
    let stop = item("STOP-1", ObligationKind::StopWork, site(1), deadline);
    // It is put before its owner however many there are.
    let told = log.admit(stop);
    let shown = QueueEffect::Show {
        item: named("STOP-1"),
        to: role("OpsManager"),
    };
    assert_eq!(told, [shown]);
    assert_eq!(log.queue.open().len(), FLOOD + 1);

    // Whoever pages through the queue meets every item once and the stop-work as well.
    let (mut met, mut from, mut pages) = (Vec::new(), None, 0);
    loop {
        let (page, next) = log.queue.page(from.as_ref(), 16);
        assert!(!page.is_empty() && page.len() <= 16);
        met.extend(names(page));
        pages += 1;
        let Some(next) = next else { break };
        from = Some(next);
    }
    assert_eq!(pages, (FLOOD + 1).div_ceil(16));
    assert_eq!(met, names(log.queue.open()));
    assert_eq!(met.last().unwrap(), "STOP-1");

    // At its deadline it goes to the on-call role.
    let before = log.queue.tick(UtcInstant(deadline.0 - 1)).unwrap();
    assert_eq!(before.len(), FLOOD);
    let escalated = QueueEffect::Escalate {
        item: named("STOP-1"),
        to: role("ShiftSupervisor"),
        why: Escalation::Deadline,
    };
    assert_eq!(log.queue.tick(deadline).unwrap(), [escalated]);

    // A new ordinary move at that site is refused, and one at the other site is not.
    let stop = stop_state(&log.queue);
    let refusal = move_at(site(1), &stop).unwrap_err();
    assert_eq!(
        (refusal.code(), refusal.subcase(), refusal.exit_code()),
        (411, Some(OBLIGATION_OVERFLOW), 7)
    );
    assert_eq!(*refusal.primary.fix(), FixKind::ResolveEffectFirst);
    assert!(move_at(site(2), &stop).is_ok());
    let refusal = log.queue.admits_move(&site(1)).unwrap_err();
    assert_eq!(
        (refusal.code().value(), refusal.subcase()),
        (411, Some(OBLIGATION_OVERFLOW))
    );
    assert!(
        refusal.what().contains("10001 open") && refusal.what().contains("bears 100"),
        "{}",
        refusal.what()
    );

    // Each answer discharges one. At the bound the site works again, and the stop-work is still open.
    for id in &met[..FLOOD - 99] {
        assert!(log.queue.admits_move(&site(1)).is_err());
        log.answer(id, "OpsManager", deadline);
    }
    assert_eq!(log.queue.open().len(), 100);
    assert!(move_at(site(1), &stop_state(&log.queue)).is_ok());
    assert!(names(log.queue.open()).contains(&"STOP-1".to_owned()));
}

#[test]
fn obligation_deadline_escalates() {
    let mut log = Log::new(queue(9));
    log.admit(card(1, site(1), 100));
    log.admit(card(2, site(1), 200));
    let to_on_call = |name: &str, why| QueueEffect::Escalate {
        item: named(name),
        to: role("ShiftSupervisor"),
        why,
    };
    assert_eq!(log.queue.tick(SimTimeNs(99)).unwrap(), []);
    let at = log.queue.tick(SimTimeNs(100)).unwrap();
    assert_eq!(at, [to_on_call("CARD-1", Escalation::Deadline)]);
    // Once, and not again at every look.
    assert_eq!(log.queue.tick(SimTimeNs(100)).unwrap(), []);
    assert_eq!(log.queue.tick(SimTimeNs(199)).unwrap(), []);
    // That somebody has seen it is no answer.
    log.queue.shown(&named("CARD-2"), SimTimeNs(199)).unwrap();
    let at = log.queue.tick(SimTimeNs(5_000)).unwrap();
    assert_eq!(at, [to_on_call("CARD-2", Escalation::Deadline)]);

    // One that comes late goes there with its admission.
    let late = log.admit(card(3, site(1), 300));
    assert_eq!(late[1..], [to_on_call("CARD-3", Escalation::Deadline)]);
    // The deadline itself is late, and the moment before it is not.
    let now = log.admit(card(7, site(1), 5_000));
    assert_eq!(now[1..], [to_on_call("CARD-7", Escalation::Deadline)]);
    assert_eq!(log.admit(card(8, site(1), 5_001)).len(), 1);
    // So does one whose owner's role nobody holds, long before its deadline.
    log.admit(card(4, site(1), 9_000));
    let vacant = log.queue.vacate(&role("OpsManager"));
    let both = ["CARD-8", "CARD-4"].map(|name| to_on_call(name, Escalation::Vacant));
    assert_eq!(vacant, both);
    let next = log.admit(card(5, site(1), 9_000));
    assert_eq!(next[1..], [to_on_call("CARD-5", Escalation::Vacant)]);
    log.queue.fill(&role("OpsManager"));
    assert_eq!(log.admit(card(6, site(1), 9_000)).len(), 1);
    // Whoever is on call may answer what went there and nothing else.
    log.answer("CARD-4", "ShiftSupervisor", SimTimeNs(5_001));
    let by = role("ShiftSupervisor");
    let other = log
        .queue
        .answer(&named("CARD-6"), &by, SimTimeNs(5_001))
        .unwrap_err();
    assert_eq!(other, QueueError::NotTheirs(named("CARD-6"), by));
}

#[test]
fn obligation_never_ranked() {
    // Every field there is. A value, a rank or a chance to change a decision would not compile here.
    let ObligationItem {
        id: _,
        kind: _,
        scope: _,
        owner: _,
        deadline: _,
        cursor: _,
        escalation: _,
        on_overflow: _,
        acked: _,
    } = card(0, site(1), 0);

    let items: Vec<_> = [(3, 50), (1, 70), (4, 50), (2, 10), (5, 70)]
        .map(|(n, at)| card(n, site(1), at))
        .into();
    let order = |items: &mut dyn Iterator<Item = &ObligationItem<SimTimeNs>>| {
        let mut log = Log::new(queue(1));
        for item in items {
            log.admit(item.clone());
        }
        names(log.queue.open())
    };
    let sorted = ["CARD-2", "CARD-3", "CARD-4", "CARD-1", "CARD-5"];
    assert_eq!(order(&mut items.iter()), sorted);
    assert_eq!(order(&mut items.iter().rev()), sorted);
}

#[test]
fn ack_required_for_delivered() {
    let mut log = Log::new(queue(0));
    let id = named("CARD-1");
    log.admit(card(1, site(1), 100));
    assert_eq!(log.queue.state(&id), Some(ObligationState::Admitted));
    log.queue.shown(&id, SimTimeNs(5)).unwrap();
    log.queue.shown(&id, SimTimeNs(6)).unwrap();
    let since = SimTimeNs(5);
    let shown = Some(ObligationState::Shown { since });
    assert_eq!(log.queue.state(&id), shown);
    // It is as open as before: it counts, and it is in the list.
    assert!(log.queue.admits_move(&site(1)).is_err());
    assert_eq!(names(log.queue.open()), ["CARD-1"]);

    // The prepared answer changes nothing either. Only its record does, once it has a place in the log.
    let answer = log
        .queue
        .answer(&id, &role("OpsManager"), SimTimeNs(7))
        .unwrap();
    assert_eq!(log.queue.state(&id), shown);
    assert_eq!(log.queue.item(&id).unwrap().acked, None);
    log.append(answer.clone());
    let ack = AckRef {
        seq: 2,
        record: answer.digest(),
    };
    assert_eq!(
        log.queue.state(&id),
        Some(ObligationState::Acknowledged(ack))
    );
    assert_eq!(log.queue.item(&id).unwrap().acked, Some(ack));
    assert!(log.queue.admits_move(&site(1)).is_ok());
    assert_eq!(log.queue.open().len(), 0);

    // A second answer changes nothing, nor does the same admission again.
    assert_eq!(log.append(answer), []);
    assert_eq!(log.admit(card(1, site(1), 100)), []);
    log.queue.shown(&id, SimTimeNs(9)).unwrap();
    assert_eq!(
        log.queue.state(&id),
        Some(ObligationState::Acknowledged(ack))
    );
    assert_eq!(log.queue.tick(SimTimeNs(1_000)).unwrap(), []);
}

/// Lets every fallback pass but those of one class.
struct Refuses(&'static str);

impl FallbackCheck for Refuses {
    fn passes(
        &self,
        scope: &SeatScope,
        class: &str,
        fallback: &SafeFallbackRef,
    ) -> Result<Digest32, String> {
        match class == self.0 {
            true => Err(format!("{fallback} needs a unit that is down")),
            false => Ok(d(&format!("{scope:?} {class} {fallback}"))),
        }
    }
}

#[test]
fn overflow_admits_obligations() {
    let mut log = Log::new(queue(2));
    let mut postures = Postures::default();
    let check = Refuses("DC-SCHED");
    log.admit(card(1, site(1), 1));
    assert_eq!(log.admit(card(2, site(1), 2)).len(), 1);
    assert!(log.queue.overflowing().is_empty());

    // The third is one too many. It is admitted, and the class that the items name falls back.
    let third = log.admit(card(3, site(1), 3));
    let constrain = |class: &str| QueueEffect::Constrain {
        scope: site(1),
        class: class.into(),
        fallback: SafeFallbackRef::parse(&format!("SAFE-{class}")),
    };
    assert_eq!(third[1..], [constrain("DC-OPS")]);
    assert_eq!(log.queue.overflowing(), [site(1)]);
    let to = SafeFallbackRef::parse("SAFE-DC-OPS").unwrap();
    let receipt = check.passes(&site(1), "DC-OPS", &to).unwrap();
    assert_eq!(postures.follow(&third[0], &check), None);
    postures.follow(&third[1], &check).unwrap();
    let fallback = Posture::Fallback { to, check: receipt };
    assert_eq!(*postures.of(&site(1), "DC-OPS"), fallback);
    // Another site keeps its policy, and so does a class that no item names.
    assert_eq!(*postures.of(&site(2), "DC-OPS"), Posture::Policy);
    assert_eq!(*postures.of(&site(1), "DC-SCHED"), Posture::Policy);
    for (scope, free) in [
        (site(1), false),
        (site(2), true),
        (SeatScope::Company, false),
    ] {
        assert_eq!(log.queue.admits_move(&scope).is_ok(), free, "{scope:?}");
    }

    // More of them are still admitted. One that names no class means them all, and a class whose fallback fails its check stands still.
    let mut all = card(4, site(1), 4);
    all.on_overflow.classes.clear();
    let fourth = log.admit(all);
    assert_eq!(fourth[1..], [constrain("DC-SCHED")]);
    let (_, _, held) = postures.follow(&fourth[1], &check).unwrap();
    assert!(matches!(&held, Posture::Held { why } if why.contains("is down")));
    assert_eq!(*postures.of(&site(1), "DC-SCHED"), held);

    // At the bound everything is as it was.
    assert_eq!(log.answer("CARD-1", "OpsManager", SimTimeNs(9)), []);
    let last = log.answer("CARD-2", "OpsManager", SimTimeNs(9));
    let release = |class: &str| QueueEffect::Release {
        scope: site(1),
        class: class.into(),
    };
    assert_eq!(last, [release("DC-OPS"), release("DC-SCHED")]);
    for effect in &last {
        postures.follow(effect, &check).unwrap();
    }
    assert_eq!(postures, Postures::default());
    assert!(log.queue.admits_move(&site(1)).is_ok());
}

/// A class falls back as long as an open item names it, and not until the whole scope is back at its bound.
#[test]
fn a_class_is_free_when_no_open_item_names_it() {
    let mut log = Log::new(queue(2));
    for n in 1..=3 {
        log.admit(card(n, site(1), 1));
    }
    let mut other = card(4, site(1), 1);
    other.on_overflow.classes = BTreeSet::from(["DC-SCHED".to_owned()]);
    let constrain = QueueEffect::Constrain {
        scope: site(1),
        class: "DC-SCHED".into(),
        fallback: SafeFallbackRef::parse("SAFE-DC-SCHED"),
    };
    assert_eq!(log.admit(other)[1..], [constrain]);
    let release = QueueEffect::Release {
        scope: site(1),
        class: "DC-SCHED".into(),
    };
    let answered = log.answer("CARD-4", "OpsManager", SimTimeNs(2));
    assert_eq!(answered, [release]);
    assert_eq!(log.queue.overflowing(), [site(1)]);
}

/// A scope that declared nothing bears nothing, and its classes have nothing to fall back to.
#[test]
fn an_undeclared_scope_bears_none() {
    let mut log = Log::new(queue(5));
    assert!(log.queue.admits_move(&site(7)).is_ok());
    let first = log.admit(card(1, site(7), 1));
    let constrain = QueueEffect::Constrain {
        scope: site(7),
        class: "DC-OPS".into(),
        fallback: None,
    };
    assert_eq!(first[1..], [constrain]);
    let refusal = log.queue.admits_move(&site(7)).unwrap_err();
    assert!(
        refusal.what().contains("declares no bound"),
        "{}",
        refusal.what()
    );
    assert!(log.queue.admits_move(&site(1)).is_ok());
    let mut postures = Postures::default();
    postures.follow(&first[1], &Refuses("")).unwrap();
    let held = postures.of(&site(7), "DC-OPS");
    assert!(matches!(held, Posture::Held { why } if why.contains("no fallback")));
}

/// A flood at the company holds back every site, and one at a site holds back what acts for the whole company. `check()` reads it in its third step.
#[test]
fn an_overflow_reaches_what_it_overlaps() {
    let over = |scope: SeatScope| StopWorkState {
        overflowing: vec![scope],
        ..StopWorkState::default()
    };
    let subcase = |scope, stop: &StopWorkState| match move_at(scope, stop) {
        Ok(_) => None,
        Err(refusal) => {
            assert_eq!(refusal.code(), 411, "{refusal:?}");
            Some(refusal.subcase())
        }
    };
    let overflow = Some(Some(OBLIGATION_OVERFLOW));
    assert_eq!(subcase(site(1), &StopWorkState::default()), None);
    assert_eq!(subcase(site(1), &over(site(1))), overflow);
    assert_eq!(subcase(site(1), &over(SeatScope::Company)), overflow);
    assert_eq!(subcase(site(1), &over(site(2))), None);
    // An intent that names another site does not get around it, and neither does one whose effect lies elsewhere.
    for (said, real) in [(2, 1), (1, 2)] {
        let refusal = move_from(site(said), site(real), &over(site(1))).unwrap_err();
        let first = (refusal.code(), refusal.subcase());
        assert_eq!(first, (411, Some(OBLIGATION_OVERFLOW)), "{said} {real}");
    }
    // A stop-work is the graver reason and has no remedy.
    let mut both = over(site(1));
    both.halted_targets.insert("UNIT-FCC-1".into());
    assert_eq!(subcase(site(1), &both), Some(None));
    let mut elsewhere = over(site(1));
    elsewhere.halted_targets.insert("UNIT-CDU-9".into());
    assert_eq!(subcase(site(1), &elsewhere), overflow);
}

/// Whatever is refused leaves the queue as it was.
#[test]
fn what_does_not_fit_changes_nothing() {
    let mut log = Log::new(queue(9));
    log.admit(card(1, site(1), 100));
    log.queue.tick(SimTimeNs(50)).unwrap();
    let before = format!("{:?}", log.queue);
    let admitted = ObligationRecord::Admitted(card(2, site(1), 100));
    let last = QueueError::OutOfOrder { last: 1, seq: 1 };
    assert_eq!(log.queue.apply(1, &admitted).unwrap_err(), last);

    let mut other = card(1, site(1), 100);
    other.deadline = SimTimeNs(101);
    let taken = log.queue.apply(2, &ObligationRecord::Admitted(other));
    assert_eq!(taken.unwrap_err(), QueueError::NameTaken(named("CARD-1")));

    let mut answered = card(2, site(1), 100);
    answered.acked = Some(AckRef {
        seq: 1,
        record: d("an answer"),
    });
    let answered = log.queue.apply(2, &ObligationRecord::Admitted(answered));
    assert_eq!(answered.unwrap_err(), QueueError::Answered(named("CARD-2")));

    let by = role("OpsManager");
    let unknown = log.queue.answer(&named("CARD-9"), &by, SimTimeNs(51));
    assert_eq!(unknown.unwrap_err(), QueueError::Unknown(named("CARD-9")));
    let unknown = log.queue.shown(&named("CARD-9"), SimTimeNs(51));
    assert_eq!(unknown.unwrap_err(), QueueError::Unknown(named("CARD-9")));

    let ObligationRecord::Acknowledged(good) = log
        .queue
        .answer(&named("CARD-1"), &by, SimTimeNs(51))
        .unwrap()
    else {
        panic!("an answer");
    };
    let on_call = role("ShiftSupervisor");
    let forged = [
        (
            Acknowledgment {
                content: d("something else"),
                ..good.clone()
            },
            QueueError::OtherContent(named("CARD-1")),
        ),
        (
            Acknowledgment {
                item: named("CARD-9"),
                ..good.clone()
            },
            QueueError::Unknown(named("CARD-9")),
        ),
        (
            Acknowledgment {
                by: role("Trader"),
                ..good.clone()
            },
            QueueError::NotTheirs(named("CARD-1"), role("Trader")),
        ),
        (
            Acknowledgment {
                by: on_call.clone(),
                ..good.clone()
            },
            QueueError::NotTheirs(named("CARD-1"), on_call.clone()),
        ),
        // Before the deadline it cannot have gone to the on-call role for that.
        (
            Acknowledgment {
                by: on_call.clone(),
                after: Some(Escalation::Deadline),
                at: SimTimeNs(99),
                ..good.clone()
            },
            QueueError::NotTheirs(named("CARD-1"), on_call),
        ),
        (
            Acknowledgment {
                after: Some(Escalation::Vacant),
                ..good
            },
            QueueError::NotTheirs(named("CARD-1"), by),
        ),
    ];
    for (answer, why) in forged {
        let refused = log.queue.apply(2, &ObligationRecord::Acknowledged(answer));
        assert_eq!(refused.unwrap_err(), why);
    }
    assert_eq!(
        log.queue.tick(SimTimeNs(49)).unwrap_err(),
        QueueError::TimeRunsBack
    );
    assert_eq!(format!("{:?}", log.queue), before);

    let twice = ObligationQueue::<SimTimeNs>::new([(site(1), rule(1)), (site(1), rule(2))]);
    assert_eq!(twice.unwrap_err(), QueueError::DeclaredTwice(site(1)));
    for name in ["", " ", "two words", "line\nbreak"] {
        assert_eq!(ObligationId::parse(name), None, "{name:?}");
        assert_eq!(SafeFallbackRef::parse(name), None, "{name:?}");
    }
    for line in ["", "  ", "two\nlines", &"x".repeat(513)] {
        assert_eq!(Cursor::parse(line), None, "{line:?}");
        assert_eq!(StatuteRef::parse(line), None, "{line:?}");
    }
}

/// The records as a script without this crate writes them, `tests/fixtures/bd_158_3/records.py`.
#[test]
fn records_are_the_bytes_that_another_program_writes() {
    let due = ObligationItem {
        id: named("DUE-2027-Q1"),
        kind: ObligationKind::ObligationDue(StatuteRef::parse("40 CFR 63.655(g)").unwrap()),
        scope: site(412),
        owner: role("EnvManager"),
        deadline: UtcInstant(1_785_542_399_000_000_000),
        cursor: Cursor::parse("forl obligation show DUE-2027-Q1").unwrap(),
        escalation: EscalationRule {
            on_call: role("ShiftSupervisor"),
        },
        on_overflow: ConstrainRule {
            classes: classes(&["DC-SCHED", "DC-OPS"]),
        },
        acked: None,
    };
    let seat = |name: &str| OwnerRef::Seat(SeatId::parse(name).unwrap());
    let fallback = ObligationItem {
        id: named("FB-1"),
        kind: ObligationKind::OrderFallbackFired { infeasible: true },
        scope: SeatScope::Company,
        owner: seat("blending"),
        deadline: SimTimeNs(-1),
        cursor: Cursor::parse("forl obligation show FB-1 → blend 7").unwrap(),
        escalation: EscalationRule {
            on_call: seat("operations"),
        },
        on_overflow: ConstrainRule::default(),
        acked: None,
    };
    let due = ObligationRecord::Admitted(due);
    let answer = ObligationRecord::Acknowledged(Acknowledgment {
        item: named("DUE-2027-Q1"),
        content: due.digest(),
        by: role("ShiftSupervisor"),
        after: Some(Escalation::Deadline),
        at: UtcInstant(1_785_542_400_000_000_000),
    });
    let hex = |bytes: &[u8]| -> String { bytes.iter().map(|byte| format!("{byte:02x}")).collect() };
    let row = |name: &str, bytes: Vec<u8>, digest: Digest32| {
        format!("{name}\t{}\t{}\n", hex(&bytes), hex(digest.as_bytes()))
    };
    let fallback = ObligationRecord::Admitted(fallback);
    let ours = [
        row("due", due.encode(), due.digest()),
        row("fallback", fallback.encode(), fallback.digest()),
        row("answer", answer.encode(), answer.digest()),
    ];
    let theirs = include_str!("../../../tests/fixtures/bd_158_3/records.tsv");
    assert_eq!(ours.concat(), theirs);
    assert_eq!(ObligationRecord::decode(&due.encode()), Ok(due.clone()));
    assert_eq!(ObligationRecord::decode(&answer.encode()), Ok(answer));
    assert_eq!(
        ObligationRecord::decode(&fallback.encode()),
        Ok(fallback.clone())
    );
    // A record of one axis is none of the other.
    let wrong = ObligationRecord::<SimTimeNs>::decode(&due.encode());
    assert_eq!(wrong, Err(RecordError::Field("axis")));
    let wrong = ObligationRecord::<UtcInstant>::decode(&fallback.encode());
    assert_eq!(wrong, Err(RecordError::Field("axis")));
}

#[test]
fn a_damaged_record_is_none() {
    let kinds = [
        ObligationKind::StopWork,
        ObligationKind::GrantRevoked,
        ObligationKind::PolicyRevoked,
        ObligationKind::DeploymentSuperseded,
        ObligationKind::WitnessExpired,
        ObligationKind::OrderExpiring,
        ObligationKind::OrderExpired,
        ObligationKind::OrderFallbackFired { infeasible: false },
        ObligationKind::OrderFallbackFired { infeasible: true },
        ObligationKind::CardInvalidated,
        ObligationKind::ObligationDue(StatuteRef::parse("40 CFR 80.1451").unwrap()),
    ];
    let mut seen = BTreeSet::new();
    for kind in kinds {
        let mut one = item("ONE", kind, site(1), SimTimeNs(5));
        one.on_overflow.classes = classes(&["DC-A", "DC-B"]);
        let record = ObligationRecord::Admitted(one);
        let bytes = record.encode();
        assert!(seen.insert(bytes.clone()), "two kinds have one record");
        assert_eq!(ObligationRecord::decode(&bytes), Ok(record.clone()));
        for end in 0..bytes.len() {
            assert!(ObligationRecord::<SimTimeNs>::decode(&bytes[..end]).is_err());
        }
        let longer = [&bytes[..], &[0]].concat();
        let longer = ObligationRecord::<SimTimeNs>::decode(&longer);
        assert!(
            matches!(&longer, Err(RecordError::Encoding(why)) if why.kind == DecodeErrorKind::TrailingBytes),
            "{longer:?}"
        );
        // Every other sequence of bytes is refused or is another record.
        for at in 0..bytes.len() {
            let mut other = bytes.clone();
            other[at] ^= 1;
            if let Ok(read) = ObligationRecord::<SimTimeNs>::decode(&other) {
                assert_ne!(read, record);
                assert_eq!(read.encode(), other);
            }
        }
        // The two classes the other way round would read the same.
        let text = bytes.windows(4).position(|four| four == b"DC-A").unwrap();
        let mut swapped = bytes.clone();
        swapped[text + 3] = b'B';
        *swapped.last_mut().unwrap() = b'A';
        let swapped = ObligationRecord::<SimTimeNs>::decode(&swapped);
        assert_eq!(swapped, Err(RecordError::Field("classes")));
    }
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

/// 10,000 random histories against a list that is searched anew each time: no item is gone before its answer, each late one has gone to the on-call
/// role, and whoever replays the log has the same queue.
#[test]
fn no_item_is_lost_and_no_late_one_is_silent() {
    let mut random = Random(158_003);
    let (mut answers, mut late, mut overflows) = (0, 0, 0);
    for round in 0..10_000 {
        let bound = random.below(4) as usize;
        let mut log = Log::new(queue(bound));
        // What was admitted, and whether it is answered.
        let mut model: BTreeMap<String, (ObligationItem<SimTimeNs>, bool)> = BTreeMap::new();
        let mut gone = BTreeSet::new();
        let mut now = 0;
        for _ in 0..12 {
            let n = random.below(8) as usize;
            let name = format!("CARD-{n}");
            let effects = match random.below(3) {
                0 => {
                    let scope = [site(1), site(2), SeatScope::Company, site(3)];
                    let scope = scope[random.below(4) as usize].clone();
                    let one = match model.get(&name) {
                        Some((one, _)) => one.clone(),
                        None => card(n, scope, random.below(60) as i64),
                    };
                    let known = model.contains_key(&name);
                    model.entry(name).or_insert((one.clone(), false));
                    let effects = log.admit(one);
                    assert_eq!(effects.is_empty(), known, "round {round}");
                    effects
                }
                1 => match model.get_mut(&name) {
                    Some((_, answered)) => {
                        *answered = true;
                        answers += 1;
                        log.answer(&name, "OpsManager", SimTimeNs(now))
                    }
                    None => Vec::new(),
                },
                _ => {
                    now += random.below(20) as i64;
                    log.queue.tick(SimTimeNs(now)).unwrap()
                }
            };
            for effect in effects {
                if let QueueEffect::Escalate { item, .. } = effect {
                    assert!(gone.insert(item.to_string()), "round {round}: twice");
                }
            }

            let mut open: Vec<_> = model.values().filter(|(_, answered)| !answered).collect();
            open.sort_by_key(|(one, _)| (one.deadline, one.id.clone()));
            let wanted = names(open.iter().map(|(one, _)| one));
            assert_eq!(names(log.queue.open()), wanted, "round {round}");
            for (one, _) in &open {
                // A time that nobody has told the queue yet is no time.
                let ticked = log.queue.escalated(&one.id).is_some();
                assert_eq!(ticked, gone.contains(one.id.as_str()), "round {round}");
                late += usize::from(ticked);
            }
            for scope in [site(1), site(2), site(3), SeatScope::Company] {
                let count = open.iter().filter(|(one, _)| one.scope == scope).count();
                let bears = if scope == site(3) { 0 } else { bound };
                let over = log.queue.overflowing().contains(&scope);
                assert_eq!(over, count > bears, "round {round}");
                overflows += usize::from(over);
            }
        }
        let due = log.queue.tick(SimTimeNs(now)).unwrap();
        for effect in &due {
            if let QueueEffect::Escalate { item, .. } = effect {
                gone.insert(item.to_string());
            }
        }
        for one in log.queue.open() {
            let is_late = one.deadline.0 <= now;
            assert_eq!(gone.contains(one.id.as_str()), is_late, "round {round}");
        }

        let scopes = [site(1), site(2), SeatScope::Company];
        let rules = scopes.map(|scope| (scope, rule(bound)));
        let records = (1..).zip(&log.records);
        let (mut again, first) = ObligationQueue::replay(rules, records).unwrap();
        assert_eq!(names(again.open()), names(log.queue.open()));
        assert_eq!(again.overflowing(), log.queue.overflowing());
        for (one, _) in model.values() {
            assert_eq!(again.item(&one.id), log.queue.item(&one.id));
        }
        // It shows all that is open once more, and the late ones go out again.
        let show = |effect: &&QueueEffect| matches!(effect, QueueEffect::Show { .. });
        assert_eq!(first.iter().filter(show).count(), again.open().len());
        let is_late = |one: &&ObligationItem<SimTimeNs>| one.deadline.0 <= now;
        let late = log.queue.open().filter(is_late).count();
        let ticked = again.tick(SimTimeNs(now)).unwrap();
        // What is admitted again in a replay knows no time yet, so each late one waits for this tick.
        assert_eq!(ticked.len(), late, "round {round}");
    }
    println!("{answers} answers, {late} late and {overflows} overflowing at a look");
    assert!(answers > 1_000 && late > 1_000 && overflows > 1_000);
}
