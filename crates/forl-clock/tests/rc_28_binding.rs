//! No single fact about an event queue can change without a change of its digest (RC-28).
//!
//! A [`Plan`] holds the order, the events and what happens to them as data. The test changes one fact after the other
//! and runs the whole plan again, in forty random plans. `let Self { .. }` lists the facts, so a new one does not
//! compile until it is among them.
use forl_clock::*;

/// A fixed sequence of numbers without a pattern (xorshift).
struct Random(u64);
impl Random {
    fn from(&mut self, low: i64, high: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        low + (self.0 % (high - low) as u64) as i64
    }
}

enum Fact<'a> {
    Number(&'a mut i64),
    Name(&'a mut String),
}
type Facts<'a> = Vec<(&'static str, Fact<'a>)>;

impl Fact<'_> {
    fn change(self) {
        match self {
            Self::Number(number) => *number += 1,
            Self::Name(name) => name.push('x'),
        }
    }
}

/// An event of a seat, which has more facts than the others. Even ones wake it, odd ones apply its move.
#[derive(Clone)]
struct Event {
    wait: i64,
    number: i64,
    role: usize,
    seat: String,
    moved: i64,
    payload: i64,
}

#[derive(Clone)]
struct Plan {
    start: i64,
    /// How far the order of the classes is turned.
    turned: i64,
    roles: [String; 3],
    events: Vec<Event>,
    /// So many of the events are done, and then so much time goes by without another.
    done: usize,
    idle: i64,
}

fn numbered(number: i64) -> Digest32 {
    Digest32::of("test.rc-28", &number.to_le_bytes())
}

impl Plan {
    fn random(seed: u64) -> Self {
        let mut random = Random(seed);
        let events = random.from(4, 12);
        Self {
            start: random.from(0, 1000),
            turned: random.from(0, 9),
            roles: ["planner", "blender", "trader"].map(String::from),
            events: (0..events)
                .map(|at| Event {
                    wait: random.from(10, 1000),
                    number: 10 * at,
                    role: random.from(0, 3) as usize,
                    seat: format!("seat-{at}"),
                    moved: random.from(0, 1000),
                    payload: random.from(0, 1000),
                })
                .collect(),
            done: random.from(1, events - 1) as usize,
            idle: random.from(1, 8),
        }
    }

    fn facts(&mut self) -> Facts<'_> {
        let Self {
            start,
            turned,
            roles,
            events,
            done: _, // `what_has_been_done_counts`
            idle,
        } = self;
        let mut facts = vec![
            ("start", Fact::Number(start)),
            ("order of the classes", Fact::Number(turned)),
            ("time without an event", Fact::Number(idle)),
        ];
        facts.extend(roles.iter_mut().map(|role| ("role", Fact::Name(role))));
        for (at, event) in events.iter_mut().enumerate() {
            let Event {
                wait,
                number,
                role: _, // It names one of `roles`.
                seat,
                moved,
                payload,
            } = event;
            facts.push(("time of an event", Fact::Number(wait)));
            facts.push(("identity of an event", Fact::Number(number)));
            facts.push(("seat", Fact::Name(seat)));
            facts.push(("payload", Fact::Number(payload)));
            if at % 2 == 1 {
                facts.push(("index of a move", Fact::Number(moved)));
            }
        }
        facts
    }

    fn event(&self, at: usize, now: &mut i64) -> ScheduledEvent<i64> {
        let event = &self.events[at];
        *now += event.wait;
        let (role, seat) = (
            self.roles[event.role].clone(),
            SeatId::parse(&event.seat).unwrap(),
        );
        let (class, within) = if at.is_multiple_of(2) {
            (PriorityClass::Wake, WithinClass::Wake { role, seat })
        } else {
            let move_index = event.moved as u32;
            let within = WithinClass::ApplyMove {
                role,
                seat,
                move_index,
            };
            (PriorityClass::ApplyMove, within)
        };
        let key = EventKey {
            t: SimTimeNs(*now),
            class,
            id: StableId(numbered(event.number)),
        };
        ScheduledEvent::new(key, within, numbered(event.payload), event.payload)
    }

    fn run(&self) -> Digest32 {
        let mut classes = PriorityClass::ALL.to_vec();
        classes.rotate_left(self.turned as usize);
        let order = PriorityOrder::new(classes, self.roles.to_vec()).unwrap();
        let mut queue = EventQueue::new(SimTimeNs(self.start), order);
        let mut now = self.start;
        for at in 0..self.events.len() {
            let event = self.event(at, &mut now);
            queue.push(event).unwrap();
        }
        for _ in 0..self.done {
            let head = queue.peek().unwrap();
            let (key, payload) = (head.key(), head.payload_digest());
            queue.acknowledge(key, payload).unwrap();
        }
        let later = SimTimeNs(queue.now().0 + self.idle);
        queue.advance_to(later).unwrap();
        queue.digest()
    }
}

#[test]
fn one_field_changes_digest() {
    let mut tried = 0;
    let mut names = std::collections::BTreeMap::<_, std::collections::BTreeSet<_>>::new();
    for seed in 1..=40 {
        let mut plan = Plan::random(seed);
        let digest = plan.run();
        assert_eq!(plan.run(), digest);
        for at in 0..plan.facts().len() {
            let mut other = plan.clone();
            let (name, fact) = other.facts().swap_remove(at);
            fact.change();
            assert_ne!(other.run(), digest, "plan {seed}, fact {at}: {name}");
            names.entry(name).or_default().insert(seed);
            tried += 1;
        }
    }
    println!("{} kinds of facts, {tried} changes", names.len());
    assert!(tried > 40 * 20, "{tried}");
    assert!(names.values().all(|plans| plans.len() >= 20), "{names:?}");
}

/// A queue that waits for an event, one that has done it and one at the same instant where it never was all differ.
#[test]
fn what_has_been_done_counts() {
    for seed in 1..=40 {
        let plan = Plan::random(seed);
        let after = |done: usize| {
            Plan {
                done,
                ..plan.clone()
            }
            .run()
        };
        let digests: std::collections::BTreeSet<_> = (0..plan.events.len())
            .map(|n| *after(n).as_bytes())
            .collect();
        assert_eq!(digests.len(), plan.events.len(), "plan {seed}");
    }
}

/// Between two instants a queue still knows what it did last: a later event may not come before that one.
#[test]
fn the_last_event_of_an_instant_counts() {
    let event = |number: i64| {
        let key = EventKey {
            t: SimTimeNs(5),
            class: PriorityClass::ALL[0],
            id: StableId(numbered(number)),
        };
        ScheduledEvent::new(key, WithinClass::Stable, numbered(0), 0)
    };
    let mut queue = EventQueue::new(SimTimeNs(5), PriorityOrder::canonical(vec![]).unwrap());
    queue.push(event(1)).unwrap();
    let head = queue.peek().unwrap().key();
    queue.acknowledge(head, numbered(0)).unwrap();
    let at_once = queue.digest();
    queue.advance_to(SimTimeNs(6)).unwrap();
    let later = queue.digest();
    let mut other = queue.clone();
    other.advance_to(SimTimeNs(7)).unwrap();
    assert!(at_once != later && later != other.digest());
}
