//! Every reading and every notice of a channel stays under its digest for good, whoever may see it (RC-18.4).
//!
//! In a build with debug assertions every record that comes makes the digests of these histories again from all their entries and
//! stops if they differ. The runs add that a refused record, one that comes twice and one on a copy that is dropped leave no
//! trace, and that a channel shows the same reading as a search through all of them.
#![forbid(unsafe_code)]

use forl_gym_contract::observation_types::{
    AccessClass, AsOf, Digest32, KnowledgeState, QuadTemporalStamp, Rational, SeatId, SimTimeNs,
    TimeAxis, WorldId,
};
use forl_gym_contract::{ChannelId, ChannelValue};
use forl_observe::{
    AdmissionError, ChannelDefinition, FreshnessPolicy, ObservationKey, ObservationRecord,
    ObservationTimeline, ScheduleNotice,
};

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

fn world() -> WorldId {
    WorldId::parse("world-history-test").unwrap()
}

fn channel() -> ChannelId {
    ChannelId::parse("lab-ron").unwrap()
}

fn timeline() -> ObservationTimeline {
    let definition = ChannelDefinition {
        channel: channel(),
        access: AccessClass::Actor,
        freshness: FreshnessPolicy::Unlimited,
    };
    ObservationTimeline::new(world(), SimTimeNs(0), vec![definition]).unwrap()
}

/// One sample, taken at one instant and released at a later one.
fn reading(sample: u64, taken: i64, released: i64, value: i128) -> ObservationRecord {
    let stamp = QuadTemporalStamp::new(
        TimeAxis::Sim(world()),
        (SimTimeNs(taken), SimTimeNs(taken + 1)),
        Some(SimTimeNs(taken)),
        SimTimeNs(released),
        SimTimeNs(released),
        None,
    )
    .unwrap();
    let key = ObservationKey {
        sample,
        revision: 0,
    };
    ObservationRecord::new(channel(), key, stamp, Rational::from_int(value), false)
}

fn notice(number: u64, recorded: i64) -> ScheduleNotice {
    let audience = AccessClass::Actor;
    let (at, until) = (SimTimeNs(recorded), SimTimeNs(recorded + 5));
    ScheduleNotice::new(
        world(),
        channel(),
        number,
        number,
        audience,
        at,
        until,
        None,
    )
    .unwrap()
}

fn read(timeline: &ObservationTimeline, at: i64) -> ChannelValue {
    let seat = SeatId::parse("seat-planner-1").unwrap();
    let query = AsOf::at(TimeAxis::Sim(world()), SimTimeNs(at)).unwrap();
    timeline.read_channel(&seat, &channel(), &query).unwrap()
}

/// Forty steps, each with a reading and now and then a notice.
fn run(seed: u64, detours: bool) -> Digest32 {
    let mut random = Random(seed);
    let mut timeline = timeline();
    // Taken, sample, released, value.
    let mut all: Vec<(i64, u64, i64, i128)> = Vec::new();
    for step in 0..40 {
        let now = 10 * step as i64;
        if detours {
            let before = timeline.evaluator_digest();
            let mut copy = timeline.clone();
            copy.queue_observation(reading(1_000, now, now + 1, 0))
                .unwrap();
            assert_ne!(copy.evaluator_digest(), before);
            if step > 0 {
                let known = random_known(seed, step);
                let refused = timeline.queue_observation(reading(known, now, now + 1, 7));
                assert_eq!(refused, Err(AdmissionError::DuplicateObservation));
            }
            assert_eq!(timeline.evaluator_digest(), before);
        }
        // Some samples are taken long before their release, so the newest record is not always the freshest one.
        let taken = now + 1 + random.below(8) as i64;
        let released = taken + 1 + random.below(60) as i64;
        let value = random.below(1_000) as i128;
        timeline
            .queue_observation(reading(step, taken, released, value))
            .unwrap();
        all.push((taken, step, released, value));
        if random.below(3) == 0 {
            timeline.queue_notice(notice(step, now + 1)).unwrap();
        }
        let sealed = now + 9;
        timeline.advance_to(SimTimeNs(sealed)).unwrap();
        let visible = all.iter().filter(|(_, _, released, _)| *released <= sealed);
        if let Some(&(_, _, _, value)) = visible.max() {
            let KnowledgeState::Known { value: shown, .. } = read(&timeline, sealed).state else {
                panic!("a reading has been released");
            };
            assert_eq!(shown, Rational::from_int(value));
        }
    }
    timeline.evaluator_digest()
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
    let mut timeline = timeline();
    timeline.queue_observation(reading(1, 1, 2, 5)).unwrap();
    timeline.queue_notice(notice(1, 1)).unwrap();
    let (kept, before) = (timeline.clone(), timeline.evaluator_digest());
    timeline.queue_observation(reading(2, 3, 4, 6)).unwrap();
    timeline.queue_notice(notice(2, 3)).unwrap();
    let after = timeline.evaluator_digest();
    assert_ne!(after, before);
    timeline = kept;
    assert_eq!(timeline.evaluator_digest(), before);
    timeline.queue_observation(reading(2, 3, 4, 6)).unwrap();
    timeline.queue_notice(notice(2, 3)).unwrap();
    assert_eq!(timeline.evaluator_digest(), after);
}

#[test]
fn any_change_changes_head() {
    let after = |values: [i128; 4], notices: [i64; 3]| {
        let mut timeline = timeline();
        for (sample, value) in (0..).zip(values) {
            let taken = 1 + sample as i64;
            timeline
                .queue_observation(reading(sample, taken, taken + 1, value))
                .unwrap();
        }
        for (number, recorded) in (0..).zip(notices) {
            timeline.queue_notice(notice(number, recorded)).unwrap();
        }
        timeline.evaluator_digest()
    };
    let whole = after([1, 2, 3, 4], [1, 2, 3]);
    for at in 0..4 {
        let mut values = [1, 2, 3, 4];
        values[at] = 9;
        assert_ne!(after(values, [1, 2, 3]), whole);
    }
    for at in 0..3 {
        let mut notices = [1, 2, 3];
        notices[at] = 9;
        assert_ne!(after([1, 2, 3, 4], notices), whole);
    }
}

/// The same readings came in another order. A seat reads the same, and the trusted digest still tells the two apart.
#[test]
fn history_order_matters() {
    let after = |samples: [u64; 2]| {
        let mut timeline = timeline();
        for sample in samples {
            timeline
                .queue_observation(reading(sample, 1 + sample as i64, 5, 7 + sample as i128))
                .unwrap();
        }
        timeline.advance_to(SimTimeNs(5)).unwrap();
        timeline
    };
    let (one, other) = (after([0, 1]), after([1, 0]));
    assert_eq!(read(&one, 5), read(&other, 5));
    assert_ne!(one.evaluator_digest(), other.evaluator_digest());
}
