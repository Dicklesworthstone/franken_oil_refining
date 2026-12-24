//! Every event that a queue has admitted stays known to it, and what it has retired stays under its digest (RC-18.4).
use forl_clock::*;
use forl_types::Encoder;
use std::collections::BTreeMap;

/// A fixed sequence of numbers without a pattern (xorshift).
struct Random(u64);
impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn event(at: i64, number: u64, payload: u64) -> ScheduledEvent<u64> {
    let key = EventKey {
        t: SimTimeNs(at),
        class: PriorityClass::ALL[0],
        id: StableId(Digest32::of("test.event", &number.to_le_bytes())),
    };
    let digest = Digest32::of("test.payload", &payload.to_le_bytes());
    ScheduledEvent::new(key, WithinClass::Stable, digest, payload)
}

fn queue() -> EventQueue<u64> {
    EventQueue::new(SimTimeNs(0), PriorityOrder::canonical(vec![]).unwrap())
}

fn acknowledge(queue: &mut EventQueue<u64>) -> ScheduledEvent<u64> {
    let head = queue.peek().unwrap();
    let (key, payload) = (head.key(), head.payload_digest());
    queue.acknowledge(key, payload).unwrap()
}

/// What the digest of a queue must be that has retired these events and stands at a later instant with nothing left in it, made from the
/// whole list. This is the format of `EventQueue::digest`, written a second time.
fn from_the_whole_list(now: SimTimeNs, retired: &[ScheduledEvent<u64>]) -> Digest32 {
    let of = |tag, fields: &[&[u8]]| {
        let mut out = Encoder::new();
        fields.iter().for_each(|field| out.field(field));
        Digest32::of(tag, &out.into_bytes())
    };
    const CHAIN: &str = "forl.event_queue.retired.v1";
    let chain = retired
        .iter()
        .fold(Digest32::of(CHAIN, &[]), |chain, event| {
            of(CHAIN, &[chain.as_bytes(), event.digest().as_bytes()])
        });
    let order = PriorityOrder::canonical(vec![]).unwrap().digest();
    let [waiting, admitted] = [0, retired.len() as u64].map(u64::to_le_bytes);
    of(
        "forl.event_queue.v2",
        &[
            &now.0.to_le_bytes(),
            order.as_bytes(),
            &[0],
            &waiting,
            &admitted,
            chain.as_bytes(),
        ],
    )
}

/// Let a copy retire all that waits, in its order, and compare it with the whole list.
fn check(queue: &EventQueue<u64>, retired: &[ScheduledEvent<u64>]) {
    let (mut queue, mut retired) = (queue.clone(), retired.to_vec());
    while !queue.is_empty() {
        retired.push(acknowledge(&mut queue));
    }
    let later = SimTimeNs(queue.now().0 + 1);
    queue.advance_to(later).unwrap();
    assert_eq!(queue.digest(), from_the_whole_list(later, &retired));
}

/// Sixty steps. With detours, each comes after an event that is refused and one on a copy that is dropped, and after each the digest is
/// made again from the whole list.
fn run(seed: u64, detours: bool) -> (Digest32, Vec<ScheduledEvent<u64>>) {
    let mut random = Random(seed);
    let mut queue = queue();
    let mut done = Vec::new();
    for number in 0..60 {
        if detours {
            let before = queue.digest();
            let mut copy = queue.clone();
            copy.push(event(copy.now().0 + 1, 1_000, 0)).unwrap();
            assert_ne!(copy.digest(), before);
            if number > 0 {
                // Whether it waits or is long done: a known event does not come in again.
                let known = event(queue.now().0 + 1, random_known(seed, number), 7);
                let refused = queue.push(known);
                assert!(matches!(refused, Err(QueueError::DuplicateId(_))));
            }
            assert_eq!(queue.digest(), before);
        }
        let at = queue.now().0 + 1 + random.below(20) as i64;
        queue.push(event(at, number, random.below(9))).unwrap();
        if random.below(2) == 0 {
            done.push(acknowledge(&mut queue));
        }
        if detours {
            check(&queue, &done);
        }
    }
    (queue.digest(), done)
}

fn random_known(seed: u64, below: u64) -> u64 {
    Random(seed * 1_000 + below).below(below)
}

#[test]
fn incremental_equals_full() {
    for seed in 1..=1000 {
        assert_eq!(run(seed, true), run(seed, false));
    }
}

#[test]
fn rollback_restores_head() {
    let mut queue = queue();
    for number in 0..10 {
        queue
            .push(event(1 + number as i64, number, number))
            .unwrap();
    }
    acknowledge(&mut queue);
    let (kept, before) = (queue.clone(), queue.digest());
    acknowledge(&mut queue);
    queue.push(event(50, 50, 0)).unwrap();
    let after = queue.digest();
    assert_ne!(after, before);
    queue = kept;
    assert_eq!(queue.digest(), before);
    acknowledge(&mut queue);
    queue.push(event(50, 50, 0)).unwrap();
    assert_eq!(queue.digest(), after);
}

/// All events are retired at the end, and the last one is always the same.
#[test]
fn any_change_changes_head() {
    let after = |payloads: BTreeMap<u64, u64>| {
        let mut queue = queue();
        for (&number, &payload) in &payloads {
            queue
                .push(event(1 + number as i64, number, payload))
                .unwrap();
        }
        queue.push(event(99, 99, 0)).unwrap();
        while !queue.is_empty() {
            acknowledge(&mut queue);
        }
        queue.digest()
    };
    let payloads: BTreeMap<u64, u64> = (0..20).map(|number| (number, number)).collect();
    let whole = after(payloads.clone());
    for number in 0..20 {
        let mut changed = payloads.clone();
        changed.insert(number, 100);
        assert_ne!(after(changed), whole);
        let mut missing = payloads.clone();
        missing.remove(&number);
        assert_ne!(after(missing), whole);
    }
}

/// Two events change places. The queue's time, its length and its last event are the same.
#[test]
fn history_order_matters() {
    let after = |numbers: [u64; 3]| {
        let mut queue = queue();
        for (at, number) in (1..).zip(numbers) {
            queue.push(event(at, number, 0)).unwrap();
            acknowledge(&mut queue);
        }
        queue.digest()
    };
    assert_ne!(after([1, 2, 3]), after([2, 1, 3]));
}

/// The place of a wake in the queue names its seat and not its id. The digest of a queue in which it waits must still tell two ids apart.
#[test]
fn the_id_of_a_waiting_wake_counts() {
    let waiting = |number: u64| {
        let order = PriorityOrder::canonical(vec!["Planner".into()]).unwrap();
        let mut queue = EventQueue::new(SimTimeNs(0), order);
        let key = EventKey {
            class: PriorityClass::Wake,
            ..event(1, number, 0).key()
        };
        let within = WithinClass::Wake {
            role: "Planner".into(),
            seat: SeatId::parse("seat-1").unwrap(),
        };
        let payload = Digest32::of("test.payload", &[0]);
        queue
            .push(ScheduledEvent::new(key, within, payload, 0u64))
            .unwrap();
        queue.digest()
    };
    assert_eq!(waiting(1), waiting(1));
    assert_ne!(waiting(1), waiting(2));
}
