//! No single fact about an observation timeline can change without a change of its digest (RC-28).
//!
//! A [`Plan`] holds the channels, the readings and the notices as data. The test changes one fact after the other and
//! runs the whole plan again, in forty random plans. `let Self { .. }` lists the facts, so a new one does not compile
//! until it is among them.
#![forbid(unsafe_code)]

use forl_gym_contract::ChannelId;
use forl_gym_contract::observation_types::{
    AccessClass, Digest32, QuadTemporalStamp, Rational, SeatId, SimTimeNs, TimeAxis, WorldId,
};
use forl_observe::{
    ChannelDefinition, FreshnessPolicy, ObservationKey, ObservationRecord, ObservationTimeline,
    ScheduleNotice,
};
use std::num::NonZeroU128;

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
    Flag(&'a mut bool),
}
type Facts<'a> = Vec<(&'static str, Fact<'a>)>;

impl Fact<'_> {
    fn change(self) {
        match self {
            Self::Number(number) => *number += 1,
            Self::Name(name) => name.push('x'),
            Self::Flag(flag) => *flag = !*flag,
        }
    }
}

/// Times are lengths here, each from the one before, so that a longer one never breaks their order.
#[derive(Clone)]
struct Reading {
    sample: i64,
    revision: i64,
    collected: i64,
    valid_until: i64,
    available: i64,
    recorded: i64,
    collected_is_known: bool,
    value: i64,
    parts: i64,
    estimated: bool,
}

#[derive(Clone)]
struct Notice {
    number: i64,
    sample: i64,
    audience: String,
    published: i64,
    recorded: i64,
    expected: i64,
    expected_is_known: bool,
}

#[derive(Clone)]
struct Channel {
    name: String,
    seat: String,
    /// Fresh for so long, or for ever.
    fresh: i64,
    ages: bool,
    readings: Vec<Reading>,
    notices: Vec<Notice>,
}

#[derive(Clone)]
struct Plan {
    world: String,
    start: i64,
    channels: Vec<Channel>,
    end: i64,
}

impl Plan {
    fn random(seed: u64) -> Self {
        let mut random = Random(seed);
        let random = &mut random;
        let reading = |random: &mut Random, at: i64| Reading {
            sample: 10 * at,
            revision: random.from(0, 5),
            collected: random.from(1, 100),
            valid_until: random.from(1, 100),
            available: random.from(1, 100),
            recorded: random.from(1, 100),
            collected_is_known: random.from(0, 2) == 0,
            value: random.from(1, 1000),
            parts: 1009, // A prime, so that no change of the value is a change of the parts.
            estimated: random.from(0, 2) == 0,
        };
        let notice = |random: &mut Random, at: i64| Notice {
            number: 10 * at,
            sample: random.from(0, 100),
            audience: "seat-planner".into(),
            published: random.from(1, 100),
            recorded: random.from(1, 100),
            expected: random.from(1, 100),
            expected_is_known: random.from(0, 2) == 0,
        };
        let channel = |random: &mut Random, at: i64| Channel {
            name: format!("channel-{at}"),
            seat: "seat-planner".into(),
            fresh: random.from(1, 1000),
            ages: random.from(0, 2) == 0,
            readings: (0..random.from(1, 5)).map(|n| reading(random, n)).collect(),
            notices: (0..random.from(1, 4)).map(|n| notice(random, n)).collect(),
        };
        Self {
            world: "world-1".into(),
            start: random.from(0, 1000),
            channels: (0..random.from(1, 4)).map(|n| channel(random, n)).collect(),
            end: random.from(1000, 2000),
        }
    }

    fn facts(&mut self) -> Facts<'_> {
        let Self {
            world,
            start,
            channels,
            end,
        } = self;
        let mut facts = vec![
            ("world", Fact::Name(world)),
            ("start", Fact::Number(start)),
            ("end", Fact::Number(end)),
        ];
        for channel in channels {
            let Channel {
                name,
                seat,
                fresh,
                ages,
                readings,
                notices,
            } = channel;
            if *ages {
                facts.push(("greatest age", Fact::Number(fresh)));
            }
            facts.push(("channel's name", Fact::Name(name)));
            facts.push(("channel's seat", Fact::Name(seat)));
            facts.push(("whether a value ages", Fact::Flag(ages)));
            for reading in readings {
                let Reading {
                    sample,
                    revision,
                    collected,
                    valid_until,
                    available,
                    recorded,
                    collected_is_known,
                    value,
                    parts,
                    estimated,
                } = reading;
                facts.push(("sample", Fact::Number(sample)));
                facts.push(("revision", Fact::Number(revision)));
                facts.push(("collected", Fact::Number(collected)));
                facts.push(("valid until", Fact::Number(valid_until)));
                facts.push(("available", Fact::Number(available)));
                facts.push(("recorded", Fact::Number(recorded)));
                facts.push(("whether collected", Fact::Flag(collected_is_known)));
                facts.push(("value", Fact::Number(value)));
                facts.push(("value's denominator", Fact::Number(parts)));
                facts.push(("whether estimated", Fact::Flag(estimated)));
            }
            for notice in notices {
                let Notice {
                    number,
                    sample,
                    audience,
                    published,
                    recorded,
                    expected,
                    expected_is_known,
                } = notice;
                if *expected_is_known {
                    facts.push(("expected", Fact::Number(expected)));
                }
                facts.push(("notice", Fact::Number(number)));
                facts.push(("notice's sample", Fact::Number(sample)));
                facts.push(("notice's audience", Fact::Name(audience)));
                facts.push(("published", Fact::Number(published)));
                facts.push(("notice recorded", Fact::Number(recorded)));
                facts.push(("whether expected", Fact::Flag(expected_is_known)));
            }
        }
        facts
    }

    /// The digest when everything has been queued, and the one after the timeline has been read up to its end.
    fn run(&self) -> [Digest32; 2] {
        let world = WorldId::parse(&self.world).unwrap();
        let only = |seat: &str| AccessClass::SeatRestricted([SeatId::parse(seat).unwrap()].into());
        let definitions = self.channels.iter().map(|channel| ChannelDefinition {
            channel: ChannelId::parse(&channel.name).unwrap(),
            access: only(&channel.seat),
            freshness: if channel.ages {
                FreshnessPolicy::MaxAgeNs(channel.fresh as u64)
            } else {
                FreshnessPolicy::Unlimited
            },
        });
        let start = SimTimeNs(self.start);
        let mut timeline =
            ObservationTimeline::new(world.clone(), start, definitions.collect()).unwrap();
        let after = |start: SimTimeNs, length: i64| SimTimeNs(start.0 + length);
        for channel in &self.channels {
            let name = ChannelId::parse(&channel.name).unwrap();
            for reading in &channel.readings {
                let collected = after(start, reading.collected);
                let available = after(collected, reading.available);
                let stamp = QuadTemporalStamp::new(
                    TimeAxis::Sim(world.clone()),
                    (collected, after(collected, reading.valid_until)),
                    reading.collected_is_known.then_some(collected),
                    available,
                    after(available, reading.recorded),
                    None,
                )
                .unwrap();
                let key = ObservationKey {
                    sample: reading.sample as u64,
                    revision: reading.revision as u32,
                };
                let value = Rational::new(
                    reading.value.into(),
                    NonZeroU128::new(reading.parts as u128).unwrap(),
                );
                let record =
                    ObservationRecord::new(name.clone(), key, stamp, value, reading.estimated);
                timeline.queue_observation(record).unwrap();
            }
            for notice in &channel.notices {
                let published = after(start, notice.published);
                let expected = after(published, notice.expected);
                let notice = ScheduleNotice::new(
                    world.clone(),
                    name.clone(),
                    notice.number as u64,
                    notice.sample as u64,
                    only(&notice.audience),
                    published,
                    after(published, notice.recorded),
                    notice.expected_is_known.then_some(expected),
                )
                .unwrap();
                timeline.queue_notice(notice).unwrap();
            }
        }
        let queued = timeline.evaluator_digest();
        timeline.advance_to(after(start, self.end)).unwrap();
        [queued, timeline.evaluator_digest()]
    }
}

#[test]
fn one_field_changes_digest() {
    let mut tried = 0;
    let mut names = std::collections::BTreeMap::<_, std::collections::BTreeSet<_>>::new();
    for seed in 1..=40 {
        let mut plan = Plan::random(seed);
        let digests = plan.run();
        assert_eq!(plan.run(), digests);
        assert_ne!(digests[0], digests[1]);
        for at in 0..plan.facts().len() {
            let mut other = plan.clone();
            let (name, fact) = other.facts().swap_remove(at);
            fact.change();
            let changed = other.run();
            // How far it has been read is not known before it is read.
            let first = usize::from(name == "end");
            for step in first..2 {
                assert_ne!(
                    changed[step], digests[step],
                    "plan {seed}, fact {at}: {name}"
                );
            }
            names.entry(name).or_default().insert(seed);
            tried += 1;
        }
    }
    println!("{} kinds of facts, {tried} changes", names.len());
    assert!(tried > 40 * 30, "{tried}");
    assert!(names.values().all(|plans| plans.len() >= 20), "{names:?}");
}

/// Reading a timeline at its start releases what stands there. That is a different state, though no time has passed.
#[test]
fn a_boundary_that_is_released_counts() {
    let world = WorldId::parse("world-1").unwrap();
    let mut timeline = ObservationTimeline::new(world, SimTimeNs(5), vec![]).unwrap();
    let before = timeline.evaluator_digest();
    timeline.advance_to(SimTimeNs(5)).unwrap();
    assert_ne!(timeline.evaluator_digest(), before);
}
