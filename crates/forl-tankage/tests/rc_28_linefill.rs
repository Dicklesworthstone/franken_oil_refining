//! No single fact about what stands in a line can change without a change of its digest (RC-28).
//!
//! The same test as `rc_28_binding` has for a farm. A [`Plan`] holds how the line is set up and everything that goes in and out of it. One fact after
//! the other changes, and the whole plan runs again, in forty random plans. Each plan has three grades, a cut between each pair of them, four batches
//! and two deliveries.
mod support;

use forl_balance::IntegerApportioner;
use forl_tankage::linefill::{
    GradeToken, LinefillBatch, LinefillGrade, LinefillPosition, LinefillSpec, MaterialInterfaceCard,
};
use forl_tankage::{
    ComponentKind, ComponentLayout, DrawFraction, OriginId, OriginPolicy, OriginVec,
    SegregationRegistry, TankContents,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SimTimeNs, SpeciesToken};
use support::{Fixture, WATER, class};

const CLASSES: [&str; 2] = ["clean", "dirty"];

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
    /// One of this many.
    Choice(&'a mut usize, usize),
}
type Facts<'a> = Vec<(&'static str, Fact<'a>)>;

impl Fact<'_> {
    fn change(self) {
        match self {
            Self::Number(number) => *number += 1,
            Self::Name(name) => name.push('1'),
            Self::Choice(at, of) => *at = (*at + 1) % of,
        }
    }
}

#[derive(Clone)]
struct Card {
    name: String,
    tail: [i64; 2],
    head: [i64; 2],
    product: usize,
}

#[derive(Clone)]
struct Batch {
    operation: String,
    name: String,
    cycle: String,
    grade: usize,
    umol: i64,
    source: i64,
    card: i64,
    at: i64,
    ready_after: i64,
    between: String,
}

#[derive(Clone)]
struct Delivery {
    operation: String,
    after: i64,
    part: [i64; 2],
}

#[derive(Clone)]
struct Plan {
    tracked: bool,
    line: String,
    shipper: String,
    start: i64,
    capacity: i64,
    lots: i64,
    operations: i64,
    names: i64,
    retention: [i64; 2],
    origins: i64,
    class: usize,
    grades: Vec<(String, usize)>,
    cards: Vec<Card>,
    batches: Vec<Batch>,
    deliveries: Vec<Delivery>,
}

fn id(name: &str) -> ReferenceKind {
    ReferenceKind::parse(name).unwrap()
}

fn part([withdrawn, retained]: [i64; 2]) -> DrawFraction {
    DrawFraction::new(withdrawn as u64, retained as u64).unwrap()
}

fn numbered(number: i64) -> Digest32 {
    Digest32::of("test.rc-28", &number.to_le_bytes())
}

impl Plan {
    fn random(seed: u64) -> Self {
        let mut random = Random(seed);
        let random = &mut random;
        let share = |random: &mut Random| [random.from(1, 40), random.from(50, 99)];
        Self {
            tracked: seed.is_multiple_of(2),
            line: format!("line-{seed}"),
            shipper: format!("shipper-{}", random.from(0, 100)),
            start: random.from(0, 1000),
            capacity: random.from(2, 9) * 1_000_000_000_000_000,
            lots: random.from(10, 20),
            operations: random.from(10, 20),
            names: random.from(20, 40),
            // One part in a hundred is the most that a line may lump together.
            retention: [random.from(1, 4), random.from(500, 900)],
            origins: random.from(8, 16),
            class: random.from(0, 2) as usize,
            grades: (0..3)
                .map(|k| (format!("grade-{k}"), random.from(0, 2) as usize))
                .collect(),
            cards: (0..9)
                .map(|k| Card {
                    name: format!("card-{k}"),
                    tail: share(random),
                    head: share(random),
                    product: random.from(0, 3) as usize,
                })
                .collect(),
            batches: (0..4)
                .map(|k| Batch {
                    operation: format!("pump-{k}"),
                    name: format!("batch-{k}"),
                    cycle: format!("cycle-{}", random.from(0, 9)),
                    grade: random.from(0, 3) as usize,
                    umol: random.from(1000, 9000),
                    source: random.from(0, 1000),
                    card: random.from(0, 1000),
                    at: 1000 * (k + 1) + random.from(0, 900),
                    ready_after: random.from(10, 900),
                    between: format!("between-{k}"),
                })
                .collect(),
            deliveries: (0..2)
                .map(|k| Delivery {
                    operation: format!("deliver-{k}"),
                    after: random.from(1000, 9000),
                    part: share(random),
                })
                .collect(),
        }
    }

    /// Whether the line keeps origins is no fact of this list, since the batches have to fit; see `the_frame_counts_too`.
    fn facts(&mut self) -> Facts<'_> {
        let Self {
            tracked,
            line,
            shipper,
            start,
            capacity,
            lots,
            operations,
            names,
            retention: [kept, of],
            origins,
            class,
            grades,
            cards,
            batches,
            deliveries,
        } = self;
        let mut facts = vec![
            ("line", Fact::Name(line)),
            ("shipper", Fact::Name(shipper)),
            ("start", Fact::Number(start)),
            ("capacity", Fact::Number(capacity)),
            ("most lots", Fact::Number(lots)),
            ("most operations", Fact::Number(operations)),
            ("most names", Fact::Number(names)),
            ("retention", Fact::Number(kept)),
            ("retention", Fact::Number(of)),
            ("most origins", Fact::Number(origins)),
            ("line's class", Fact::Choice(class, 2)),
        ];
        for (name, class) in grades {
            facts.push(("grade", Fact::Name(name)));
            facts.push(("grade's class", Fact::Choice(class, 2)));
        }
        for card in cards {
            let Card {
                name,
                tail,
                head,
                product,
            } = card;
            facts.push(("card", Fact::Name(name)));
            facts.extend(tail.iter_mut().map(|n| ("card's tail", Fact::Number(n))));
            facts.extend(head.iter_mut().map(|n| ("card's head", Fact::Number(n))));
            facts.push(("card's product", Fact::Choice(product, 3)));
        }
        for (index, batch) in batches.iter_mut().enumerate() {
            let Batch {
                operation,
                name,
                cycle,
                grade,
                umol,
                source,
                card,
                at,
                ready_after,
                between,
            } = batch;
            facts.extend([
                ("operation", Fact::Name(operation)),
                ("batch", Fact::Name(name)),
                ("cycle", Fact::Name(cycle)),
                ("batch's grade", Fact::Choice(grade, 3)),
                ("material", Fact::Number(umol)),
                ("time of a batch", Fact::Number(at)),
                ("when a batch is ready", Fact::Number(ready_after)),
            ]);
            // Nothing stands before the first batch, and only a line that keeps origins knows them.
            if index > 0 {
                facts.push(("lot between two batches", Fact::Name(between)));
            }
            if *tracked {
                facts.push(("origin's source", Fact::Number(source)));
                facts.push(("origin's card", Fact::Number(card)));
            }
        }
        for delivery in deliveries {
            let Delivery {
                operation,
                after,
                part,
            } = delivery;
            facts.push(("operation", Fact::Name(operation)));
            facts.push(("time of a delivery", Fact::Number(after)));
            facts.extend(part.iter_mut().map(|n| ("part delivered", Fact::Number(n))));
        }
        facts
    }

    fn grade(&self, at: usize) -> GradeToken {
        GradeToken::parse(&format!("grade:{}", self.grades[at].0)).unwrap()
    }

    fn spec(&self) -> LinefillSpec {
        LinefillSpec {
            line: id(&self.line),
            shipper: id(&self.shipper),
            capacity_fg: self.capacity as u128,
            max_lots: self.lots as usize,
            max_operations: self.operations as usize,
            max_lot_ids: self.names as usize,
            track_origins: self.tracked,
            origin_policy: OriginPolicy {
                retention_numerator: self.retention[0] as u32,
                retention_denominator: self.retention[1] as u32,
                max_entries: self.origins as usize,
            },
            line_class: class(CLASSES[self.class]),
            grades: (0..3)
                .map(|at| LinefillGrade {
                    grade: self.grade(at),
                    segregation: class(CLASSES[self.grades[at].1]),
                })
                .collect(),
            interfaces: (0..9)
                .map(|at| {
                    let card = &self.cards[at];
                    MaterialInterfaceCard {
                        id: id(&card.name),
                        from: self.grade(at / 3),
                        to: self.grade(at % 3),
                        tail_fraction: part(card.tail),
                        head_fraction: part(card.head),
                        transmix_grade: self.grade(card.product),
                    }
                })
                .collect(),
        }
    }

    fn open<'a>(&self, fixture: &'a Fixture, spec: LinefillSpec) -> LinefillPosition<'a> {
        LinefillPosition::new(
            &fixture.layout,
            &fixture.weights,
            registry(&CLASSES),
            spec,
            SimTimeNs(self.start),
        )
        .unwrap()
    }

    fn run(&self, fixture: &Fixture) -> Digest32 {
        let mut line = self.open(fixture, self.spec());
        for (index, batch) in self.batches.iter().enumerate() {
            let inventory = fixture.water(batch.umol, 0);
            let contents = if self.tracked {
                let elements = inventory.elements(&fixture.layout).unwrap();
                let mass = fixture.weights.mass_fg(&elements).unwrap();
                let origin = OriginId {
                    source: numbered(batch.source),
                    card: numbered(batch.card),
                };
                TankContents::tracked(inventory, OriginVec::single(origin, mass).unwrap())
            } else {
                TankContents::plain(inventory)
            };
            line.receive(
                SimTimeNs(batch.at),
                &id(&batch.operation),
                LinefillBatch {
                    id: id(&batch.name),
                    cycle: id(&batch.cycle),
                    grade: self.grade(batch.grade),
                    contents,
                    eligible_at: SimTimeNs(batch.at + batch.ready_after),
                },
                (index > 0).then(|| id(&batch.between)),
                &IntegerApportioner,
                |receipt| receipt.digest(),
            )
            .unwrap();
        }
        let mut now = 10_000;
        for delivery in &self.deliveries {
            now += delivery.after;
            let front = line.front().unwrap().id().clone();
            line.drain_front(
                SimTimeNs(now),
                &id(&delivery.operation),
                &front,
                part(delivery.part),
                &IntegerApportioner,
                |receipt| receipt.digest(),
            )
            .unwrap();
        }
        line.digest()
    }
}

/// Everything may follow everything.
fn registry(classes: &[&str]) -> SegregationRegistry {
    let pairs = classes
        .iter()
        .flat_map(|a| classes.iter().map(|b| (class(a), class(b))));
    SegregationRegistry::new(classes.iter().map(|name| class(name)), pairs).unwrap()
}

/// Forty plans over eight threads.
fn each_plan<T: Send>(one: impl Fn(u64) -> T + Sync) -> Vec<T> {
    std::thread::scope(|scope| {
        let one = &one;
        let some = |first| move || (first..=40).step_by(8).map(one).collect::<Vec<_>>();
        let threads: Vec<_> = (1..=8).map(|first| scope.spawn(some(first))).collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().unwrap())
            .collect()
    })
}

#[test]
fn one_field_changes_digest() {
    let fixture = Fixture::new();
    let tried = each_plan(|seed| {
        let mut tried = Vec::new();
        let mut plan = Plan::random(seed);
        let digest = plan.run(&fixture);
        assert_eq!(plan.run(&fixture), digest);
        for at in 0..plan.facts().len() {
            let mut other = plan.clone();
            let (name, fact) = other.facts().swap_remove(at);
            fact.change();
            assert_ne!(
                other.run(&fixture),
                digest,
                "plan {seed}, fact {at}: {name}"
            );
            tried.push(name);
        }
        tried
    });
    let mut names = std::collections::BTreeMap::<_, usize>::new();
    for plan in &tried {
        for name in plan.iter().collect::<std::collections::BTreeSet<_>>() {
            *names.entry(*name).or_default() += 1;
        }
    }
    let changes = tried.iter().map(Vec::len).sum::<usize>();
    println!("{} kinds of facts, {changes} changes", names.len());
    assert!(names.values().all(|&plans| plans >= 20), "{names:?}");
    assert_eq!(names.len(), 28);
}

/// The same water as in the fixture, in a basis of its own.
fn water_alone(digest: Digest32) -> ComponentLayout {
    let water = ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse("H2O").unwrap(),
        standard_state: id("liquid"),
        atoms: vec![(1, 2), (8, 1)].into(),
    };
    let kind = id("basis");
    ComponentLayout::new(DependencyRef { kind, digest }, vec![(WATER, water)]).unwrap()
}

/// What an empty line stands on: its layout, its weights, its classes, and whether it keeps origins.
#[test]
fn the_frame_counts_too() {
    let (fixture, light) = (Fixture::new(), Fixture::with_the_lightest_grain());
    let narrow = Fixture {
        layout: water_alone(numbered(0)),
        ..Fixture::new()
    };
    for seed in 1..=40 {
        let plan = Plan::random(seed);
        let digest = plan.open(&fixture, plan.spec()).digest();
        assert_eq!(plan.open(&fixture, plan.spec()).digest(), digest);
        let mut kept = plan.spec();
        kept.track_origins = !kept.track_origins;
        assert_ne!(plan.open(&fixture, kept).digest(), digest);
        assert_ne!(plan.open(&light, plan.spec()).digest(), digest);
        assert_ne!(plan.open(&narrow, plan.spec()).digest(), digest);
        let more = LinefillPosition::new(
            &fixture.layout,
            &fixture.weights,
            registry(&["clean", "dirty", "third"]),
            plan.spec(),
            SimTimeNs(plan.start),
        );
        assert_ne!(more.unwrap().digest(), digest);
    }
}

/// The order in which the catalogue lists its grades and its cards says nothing about the line. CONTRACT.md gives the reasons.
#[test]
fn the_order_of_the_catalogue_leaves_the_digest_alone() {
    let fixture = Fixture::new();
    for seed in 1..=40 {
        let plan = Plan::random(seed);
        let mut turned = plan.spec();
        turned.grades.reverse();
        turned.interfaces.reverse();
        assert_eq!(
            plan.open(&fixture, turned).digest(),
            plan.open(&fixture, plan.spec()).digest()
        );
    }
}
