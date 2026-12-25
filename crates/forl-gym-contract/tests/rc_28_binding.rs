//! No single fact about a book of standing orders can change without a change of its digest (RC-28).
//!
//! A [`Plan`] holds the orders and what happens to them as data. The test changes one fact after the other and applies
//! the whole plan again, in forty random plans. Each `let Self { .. }` lists the facts, and `order` builds the record of
//! the crate from all of its fields, so a new one does not compile until it stands here.
#![forbid(unsafe_code)]

use forl_gym_contract::canon::Opaque;
use forl_gym_contract::*;
use forl_qty::Rational;
use forl_types::{Digest32, SeatId, SimDurationNs, SimTimeNs};

/// A fixed sequence of numbers without a pattern (xorshift).
struct Random(u64);
impl Random {
    fn below(&mut self, n: u64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n) as i64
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

/// One standing order with one rule, one counter and one trigger.
#[derive(Clone)]
struct Order {
    number: i64,
    scope: String,
    channel: String,
    actuator: String,
    coefficient: i64,
    comparison: i64,
    bound: i64,
    kind: i64,
    body: String,
    counter: String,
    counter_max: i64,
    envelope: String,
    series: String,
    price: i64,
    critical: String,
    expires: i64,
    renew_lead: i64,
    fallback: String,
    cost_bound: i64,
}

#[derive(Clone)]
struct Plan {
    seat: String,
    orders: Vec<Order>,
    /// The last order takes the place of the first, and the second is withdrawn for this reason.
    reason: String,
}

impl Order {
    fn random(number: i64, random: &mut Random) -> Self {
        let mut name = |word: &str| format!("{word}-{}", random.below(1_000));
        Self {
            number,
            scope: name("scope"),
            channel: name("flow"),
            actuator: name("valve"),
            body: name("body"),
            counter: name("counter"),
            envelope: name("envelope"),
            critical: name("critical"),
            series: name("series"),
            fallback: name("fallback"),
            coefficient: 1 + random.below(50),
            comparison: random.below(5),
            bound: random.below(1_000),
            kind: random.below(4),
            counter_max: 1 + random.below(9),
            price: 1 + random.below(1_000),
            expires: 1 + random.below(1_000),
            renew_lead: random.below(100),
            cost_bound: 10 + random.below(100),
        }
    }

    fn facts(&mut self) -> Facts<'_> {
        use Fact::{Name, Number};
        let Self {
            number,
            scope,
            channel,
            actuator,
            coefficient,
            comparison,
            bound,
            kind,
            body,
            counter,
            counter_max,
            envelope,
            series,
            price,
            critical,
            expires,
            renew_lead,
            fallback,
            cost_bound,
        } = self;
        vec![
            ("order.number", Number(number)),
            ("order.scope", Name(scope)),
            ("order.channel", Name(channel)),
            ("order.actuator", Name(actuator)),
            ("order.coefficient", Number(coefficient)),
            ("order.comparison", Number(comparison)),
            ("order.bound", Number(bound)),
            ("order.kind", Number(kind)),
            ("order.body", Name(body)),
            ("order.counter", Name(counter)),
            ("order.counter_max", Number(counter_max)),
            ("order.envelope", Name(envelope)),
            ("order.series", Name(series)),
            ("order.price", Number(price)),
            ("order.critical", Name(critical)),
            ("order.expires", Number(expires)),
            ("order.renew_lead", Number(renew_lead)),
            ("order.fallback", Name(fallback)),
            ("order.cost_bound", Number(cost_bound)),
        ]
    }

    fn build(&self, seat: &SeatId) -> StandingOrder {
        let digest = |text: &str| Digest32::of_content(text.as_bytes());
        let channel = ChannelRef::parse(&self.channel).unwrap();
        let actuator = ActuatorRef::parse(&self.actuator).unwrap();
        let comparisons = [CmpOp::Lt, CmpOp::Le, CmpOp::Gt, CmpOp::Ge, CmpOp::Eq];
        let kinds = [
            ActionKind::Setpoint,
            ActionKind::Limit,
            ActionKind::Recipe,
            ActionKind::CaseEdit,
        ];
        let guard = Guard {
            comparisons: vec![Comparison {
                terms: vec![(channel.clone(), Rational::from_int(self.coefficient.into()))],
                op: comparisons[self.comparison as usize % comparisons.len()],
                rhs: Rational::from_int(self.bound.into()),
            }],
        };
        let action = BoundedAction {
            kind: kinds[self.kind as usize % kinds.len()],
            actuator: actuator.clone(),
            body: Opaque {
                schema: "setpoint".into(),
                version: 1,
                bytes: self.body.clone().into_bytes(),
            },
        };
        StandingOrder {
            id: name(self.number),
            seat: seat.clone(),
            scope: OrderScope(digest(&self.scope)),
            rule: PolicyIr {
                inputs: vec![channel],
                outputs: vec![actuator],
                rules: vec![GuardAction { guard, action }],
                counters: vec![BoundedCounter {
                    id: CounterId::parse(&self.counter).unwrap(),
                    max: self.counter_max as u32,
                }],
            },
            limits: EnvelopeRef(digest(&self.envelope)),
            escalate_when: vec![WakeTrigger::MarketBand {
                series: SeriesId::parse(&self.series).unwrap(),
                band: Band {
                    bounds: vec![(CmpOp::Gt, Rational::from_int(self.price.into()))],
                },
            }],
            critical: vec![CriticalTriggerRef(digest(&self.critical))],
            expires: SimTimeNs(self.expires),
            renew_lead_ns: SimDurationNs(self.renew_lead),
            fallback: SafeFallbackRef(digest(&self.fallback)),
            cost_bound: IrCost(self.cost_bound as u64),
        }
    }
}

fn name(number: i64) -> StandingOrderId {
    StandingOrderId::parse(&format!("SO-{number}")).unwrap()
}

impl Plan {
    /// Order numbers lie ten apart, so that the next one is always free.
    fn random(seed: u64) -> Self {
        let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let count = 3 + random.below(4);
        Self {
            seat: format!("seat-planner-{seed}"),
            orders: (0..count)
                .map(|number| Order::random(10 * number, &mut random))
                .collect(),
            reason: "no longer needed".into(),
        }
    }

    fn facts(&mut self) -> Facts<'_> {
        let Self {
            seat,
            orders,
            reason,
        } = self;
        let mut facts = vec![("seat", Fact::Name(seat)), ("reason", Fact::Name(reason))];
        facts.extend(orders.iter_mut().flat_map(Order::facts));
        facts
    }

    fn receipts(&self) -> Vec<OrderReceipt> {
        let seat = SeatId::parse(&self.seat).unwrap();
        let receipt = |op| OrderReceipt {
            seat: seat.clone(),
            op,
        };
        let [first, second, .., last] = &self.orders[..] else {
            panic!("three orders at least")
        };
        let standing = &self.orders[..self.orders.len() - 1];
        let mut receipts: Vec<_> = standing
            .iter()
            .map(|order| receipt(StandingOrderOp::Install(order.build(&seat))))
            .collect();
        receipts.push(receipt(StandingOrderOp::Replace {
            supersedes: name(first.number),
            next: last.build(&seat),
        }));
        receipts.push(receipt(StandingOrderOp::Revoke {
            id: name(second.number),
            reason: self.reason.clone(),
        }));
        receipts
    }

    fn digest(&self) -> Digest32 {
        let mut book = OrderBook::default();
        for receipt in self.receipts() {
            assert_eq!(book.apply(&receipt), Ok(true));
        }
        book.digest()
    }
}

#[test]
fn one_field_changes_digest() {
    let mut names = std::collections::BTreeMap::<_, std::collections::BTreeSet<_>>::new();
    let mut changes = 0;
    for seed in 1..=40 {
        let mut plan = Plan::random(seed);
        let before = plan.digest();
        assert_eq!(before, plan.digest(), "the same plan twice");
        for index in 0..plan.facts().len() {
            let mut changed = plan.clone();
            let (name, fact) = changed.facts().swap_remove(index);
            fact.change();
            assert_ne!(changed.digest(), before, "plan {seed}: {name} is free");
            names.entry(name).or_default().insert(seed);
            changes += 1;
        }
    }
    println!("{} facts, {changes} changes", names.len());
    assert_eq!(names.len(), 21);
    assert!(names.values().all(|plans| plans.len() >= 20), "{names:?}");
}

/// The same orders in another order of arrival are another book, although the same ones stand.
#[test]
fn the_order_of_arrival_counts() {
    for seed in 1..=40 {
        let receipts = Plan::random(seed).receipts();
        let run = |order: [usize; 2]| {
            let mut book = OrderBook::default();
            for index in order {
                assert_eq!(book.apply(&receipts[index]), Ok(true));
            }
            book.digest()
        };
        assert_ne!(run([0, 1]), run([1, 0]));
    }
}

/// An order that came and went leaves its trace.
#[test]
fn a_withdrawn_order_counts() {
    let plan = Plan::random(7);
    let seat = SeatId::parse(&plan.seat).unwrap();
    let mut book = OrderBook::default();
    let empty = book.digest();
    let [install, revoke] = [
        StandingOrderOp::Install(plan.orders[0].build(&seat)),
        StandingOrderOp::Revoke {
            id: name(plan.orders[0].number),
            reason: String::new(),
        },
    ]
    .map(|op| OrderReceipt {
        seat: seat.clone(),
        op,
    });
    assert_eq!(book.apply(&install), Ok(true));
    assert_eq!(book.apply(&revoke), Ok(true));
    assert!(book.get(&name(plan.orders[0].number)).is_none());
    assert_ne!(book.digest(), empty);
}
