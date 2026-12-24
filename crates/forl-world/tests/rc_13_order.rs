//! RC-13.3: the clock's queue and the world's simulation run one set of same-instant events in the same order.
#[allow(dead_code)]
#[path = "../examples/scheduled_dispatch.rs"]
mod fixture;

use fixture::{Action, HOUR_NS, Materials, Meter, StorageLimits};
use forl_clock::{Digest32, EventKey, EventQueue, PriorityClass, PriorityOrder, ScheduledEvent, SeatId, SimTimeNs, StableId, WithinClass};
use forl_world::scheduling::OperationalSimulation;

const AT: SimTimeNs = SimTimeNs(HOUR_NS / 2);

fn order() -> PriorityOrder {
    PriorityOrder::canonical(["Hse", "Reliability", "planner"].map(String::from).to_vec()).unwrap()
}

fn seat(name: &str) -> SeatId {
    SeatId::parse(name).unwrap()
}

/// In the order that §25.4 of the plan asks for: by class, then by id, and for wakes and moves by role, seat and place in the seat's batch.
/// The ids count down, so that whoever sorts by id alone gets the opposite.
fn in_order() -> Vec<ScheduledEvent<Action>> {
    let wake = |role: &str, name| (PriorityClass::Wake, WithinClass::Wake { role: role.into(), seat: seat(name) });
    let mv = |role: &str, name, move_index| (PriorityClass::ApplyMove, WithinClass::ApplyMove { role: role.into(), seat: seat(name), move_index });
    let mut kinds: Vec<_> = PriorityClass::ALL[..8].iter().map(|&class| (class, WithinClass::Stable)).collect();
    kinds.extend([wake("Hse", "z-1"), wake("Reliability", "y-1"), wake("planner", "a-1"), wake("planner", "b-1")]);
    kinds.extend([mv("Hse", "z-1", 0), mv("Hse", "z-1", 1), mv("Reliability", "y-1", 0), mv("planner", "a-1", 0), mv("planner", "a-1", 1), mv("planner", "b-1", 0)]);
    let count = kinds.len();
    let mut events: Vec<_> = kinds.into_iter().enumerate().map(|(place, (class, within))| event(count - place, class, within)).collect();
    // Two events that differ in nothing but their id go by the id.
    events.insert(1, event(count + 1, PriorityClass::Close, WithinClass::Stable));
    events
}

fn event(id: usize, class: PriorityClass, within: WithinClass) -> ScheduledEvent<Action> {
    let mut bytes = [0; 32];
    bytes[24..].copy_from_slice(&(id as u64).to_be_bytes());
    let action = Action::Observe { label: format!("event {id}") };
    ScheduledEvent::new(EventKey { t: AT, class, id: StableId(Digest32::from_bytes(bytes)) }, within, action.digest(), action)
}

fn by_the_queue(events: Vec<ScheduledEvent<Action>>) -> Vec<EventKey> {
    let mut queue = EventQueue::new(SimTimeNs(0), order());
    for event in events {
        queue.push(event).unwrap();
    }
    queue.advance_to(AT).unwrap();
    let mut keys = Vec::new();
    while let Some((key, payload)) = queue.peek().map(|event| (event.key(), event.payload_digest())) {
        queue.acknowledge(key, payload).unwrap();
        keys.push(key);
    }
    keys
}

/// What the simulation's receipt says that it ran, and what its driver was given.
fn by_the_world(m: &Materials, events: Vec<ScheduledEvent<Action>>) -> (Vec<EventKey>, Vec<StableId>) {
    let base = fixture::simulation(m, StorageLimits::default(), Vec::new());
    let mut world = OperationalSimulation::new(base.state().clone(), base.driver().clone(), order(), base.clocks().clone(), events).unwrap();
    let report = world.advance_until(AT, fixture::generous_budget(), &mut Meter(1_000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let [boundary] = &report.boundaries[..] else { panic!("one instant, one boundary") };
    (boundary.receipt.events().to_vec(), world.driver().handled.clone())
}

#[test]
fn both_schedulers_run_one_instant_in_the_plans_order() {
    let m = Materials::new();
    let events = in_order();
    let expected: Vec<_> = events.iter().map(ScheduledEvent::key).collect();
    assert_eq!(expected.len(), 19);
    for turn in 0..events.len() {
        for backwards in [false, true] {
            let mut arrived = events.clone();
            arrived.rotate_left(turn);
            if backwards {
                arrived.reverse();
            }
            assert_eq!(by_the_queue(arrived.clone()), expected, "the queue, turned by {turn}, backwards: {backwards}");
            let (receipt, handled) = by_the_world(&m, arrived);
            assert_eq!(receipt, expected, "the world, turned by {turn}, backwards: {backwards}");
            assert_eq!(handled, expected.iter().map(|key| key.id).collect::<Vec<_>>());
        }
    }
}
