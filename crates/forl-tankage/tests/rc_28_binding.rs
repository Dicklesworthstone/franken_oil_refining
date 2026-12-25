//! No single fact about a farm can change without a change of its digest (RC-28).
//!
//! A [`Plan`] holds everything that a farm is made of and everything that is done to it, as numbers and names. The test
//! changes one of them after the other and runs the whole plan again, in forty random plans. `let Self { .. }` lists
//! the facts of a plan, so a new one does not compile until it is among them. The digests in `src` list the fields of
//! the state in the same way.
use forl_balance::IntegerApportioner;
use forl_tankage::{
    AtomicWeights, BlendDraw, ComponentIx, ComponentKind, ComponentLayout, DrawFraction,
    ElementMassFractionLimit, ElementQualitySpec, MassEnvelope, MaterialAmount, OriginId,
    OriginPolicy, OriginVec, ReceiptInput, SegregationRegistry, StreamInventory, TankAvailability,
    TankAvailabilityTransition, TankContents, TankFarm, TankSeed, TankService, TankSpec,
    TraceAccount,
};
use forl_types::{
    DependencyRef, Digest32, PassportId, ReferenceKind, SegClassId, SimTimeNs, SpeciesToken, TankId,
};

const WATER: ComponentIx = ComponentIx(3);
const RESIDUE: ComponentIx = ComponentIx(8);
const TRACES: [TraceAccount; 13] = [
    TraceAccount::HydrogenChloride,
    TraceAccount::Mercury,
    TraceAccount::Arsenic,
    TraceAccount::Silicon,
    TraceAccount::Sodium,
    TraceAccount::Iron,
    TraceAccount::SodiumChloride,
    TraceAccount::MagnesiumChloride,
    TraceAccount::CalciumChloride,
    TraceAccount::SodiumHydroxide,
    TraceAccount::MagnesiumHydroxide,
    TraceAccount::CalciumHydroxide,
    TraceAccount::AmmoniumChloride,
];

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
    Service(&'a mut TankService),
}
type Facts<'a> = Vec<(&'static str, Fact<'a>)>;

impl Fact<'_> {
    fn change(self) {
        match self {
            Self::Number(number) => *number += 1,
            Self::Name(name) => name.push('1'),
            // Both of a pair keep the same books.
            Self::Service(service) => {
                *service = match *service {
                    TankService::Crude => TankService::Slop,
                    TankService::Slop => TankService::Crude,
                    TankService::Blend => TankService::Product,
                    TankService::Product | TankService::Intermediate => TankService::Blend,
                }
            }
        }
    }
}

#[derive(Clone)]
struct Material {
    umol: i64,
    carry_nmol: i64,
    bulk_umol: [i64; 7],
    ash_ug: i64,
    chlorine: i64,
    traces: [i64; TRACES.len()],
    source: i64,
    card: i64,
}

impl Material {
    fn random(random: &mut Random) -> Self {
        Self {
            umol: random.from(1_000_000, 9_000_000),
            carry_nmol: random.from(1, 900),
            bulk_umol: std::array::from_fn(|_| random.from(1_000_000, 9_000_000)),
            ash_ug: random.from(1_000_000, 9_000_000),
            chlorine: random.from(1_000_000, 9_000_000),
            traces: std::array::from_fn(|_| random.from(1_000_000, 9_000_000)),
            source: random.from(0, 1000),
            card: random.from(0, 1000),
        }
    }

    /// Only a tracked tank knows the source and the card.
    fn facts(&mut self, tracked: bool) -> Facts<'_> {
        let Self {
            umol,
            carry_nmol,
            bulk_umol,
            ash_ug,
            chlorine,
            traces,
            source,
            card,
        } = self;
        let mut facts = vec![
            ("species", Fact::Number(umol)),
            ("carry", Fact::Number(carry_nmol)),
            ("ash", Fact::Number(ash_ug)),
            ("organic chlorine", Fact::Number(chlorine)),
        ];
        facts.extend(bulk_umol.iter_mut().map(|n| ("element", Fact::Number(n))));
        facts.extend(traces.iter_mut().map(|n| ("trace", Fact::Number(n))));
        if tracked {
            facts.push(("origin's source", Fact::Number(source)));
            facts.push(("origin's card", Fact::Number(card)));
        }
        facts
    }

    fn contents(&self, tracked: bool, basis: &Basis) -> TankContents {
        let water = MaterialAmount::Species {
            umol: self.umol,
            carry_nmol: self.carry_nmol as i16,
        };
        let residue = MaterialAmount::Attributed {
            bulk_umol: self.bulk_umol,
            ash_ug: self.ash_ug,
        };
        let traces = TRACES.into_iter().zip(self.traces);
        let inventory = StreamInventory::new(
            &basis.layout,
            [(WATER, water), (RESIDUE, residue)],
            traces.chain([(TraceAccount::OrganicChlorine(RESIDUE), self.chlorine)]),
        )
        .unwrap();
        if !tracked {
            return TankContents::plain(inventory);
        }
        let elements = inventory.elements(&basis.layout).unwrap();
        let mass = basis.weights.mass_fg(&elements).unwrap();
        let origin = OriginId {
            source: numbered(self.source),
            card: numbered(self.card),
        };
        TankContents::tracked(inventory, OriginVec::single(origin, mass).unwrap())
    }
}

#[derive(Clone)]
struct Place {
    name: String,
    service: TankService,
    class: String,
    heel: i64,
    minimum: i64,
    maximum: i64,
    stock: Material,
}

impl Place {
    fn random(random: &mut Random, name: &str, service: TankService) -> Self {
        Self {
            name: name.into(),
            service,
            class: "clean".into(),
            heel: random.from(1, 1000),
            minimum: random.from(1, 1000),
            maximum: random.from(i64::MAX / 2, i64::MAX),
            stock: Material::random(random),
        }
    }

    fn facts(&mut self) -> Facts<'_> {
        let Self {
            name,
            service,
            class: _, // Another class needs another registry: `Plan::classes`.
            heel,
            minimum,
            maximum,
            stock,
        } = self;
        let tracked = service.tracks_origins();
        let mut facts = vec![
            ("tank's name", Fact::Name(name)),
            ("tank's service", Fact::Service(service)),
            ("heel", Fact::Number(heel)),
            ("least stock", Fact::Number(minimum)),
            ("greatest stock", Fact::Number(maximum)),
        ];
        facts.extend(stock.facts(tracked));
        facts
    }

    fn id(&self) -> TankId {
        TankId::parse(&self.name).unwrap()
    }
}

/// What happens to the farm in one round, in this order.
#[derive(Clone)]
struct Round {
    pause: i64,
    receipt: String,
    crude: Material,
    drawn: [i64; 2],
    moved: [i64; 2],
    outage: i64,
    repair: i64,
    repaired_after: i64,
    component: Material,
    blended: [i64; 2],
    sample: String,
    result_after: i64,
    passport: String,
    limit: [i64; 2],
    /// Of the product in the tank, so much stays outside the release.
    uncovered: i64,
    decision: i64,
    lifted: [i64; 2],
}

impl Round {
    fn random(random: &mut Random, number: usize) -> Self {
        let mut part = || [random.from(100, 200), random.from(1000, 2000)];
        let [drawn, moved, blended, lifted] = [part(), part(), part(), part()];
        Self {
            pause: random.from(1, 1000),
            receipt: format!("receipt-{number}"),
            crude: Material::random(random),
            drawn,
            moved,
            outage: random.from(0, 1000),
            repair: random.from(0, 1000),
            repaired_after: random.from(1, 1000),
            component: Material::random(random),
            blended,
            sample: format!("sample-{number}"),
            result_after: random.from(1, 1000),
            passport: format!("PP-SITE-000001-TK-4-oxygen-{number}"),
            limit: [random.from(900, 950), random.from(960, 1000)],
            uncovered: random.from(1_000, 1_000_000),
            decision: random.from(0, 1000),
            lifted,
        }
    }

    fn facts(&mut self) -> Facts<'_> {
        let Self {
            pause,
            receipt: _, // `NOT_IN_THE_STATE`
            crude,
            drawn,
            moved,
            outage,
            repair,
            repaired_after,
            component,
            blended,
            sample,
            result_after,
            passport,
            limit,
            uncovered,
            decision,
            lifted,
        } = self;
        let mut facts = vec![
            ("time", Fact::Number(pause)),
            ("decision of an outage", Fact::Number(outage)),
            ("decision of a repair", Fact::Number(repair)),
            ("length of an outage", Fact::Number(repaired_after)),
            ("sample's name", Fact::Name(sample)),
            ("wait for a result", Fact::Number(result_after)),
            ("limit's passport", Fact::Name(passport)),
            ("mass outside the release", Fact::Number(uncovered)),
            ("decision of a release", Fact::Number(decision)),
        ];
        for (name, ratio) in [
            ("part drawn", drawn),
            ("part moved", moved),
            ("part blended", blended),
            ("limit", limit),
            ("part lifted", lifted),
        ] {
            facts.extend(ratio.iter_mut().map(|n| (name, Fact::Number(n))));
        }
        facts.extend(crude.facts(true));
        facts.extend(component.facts(false));
        facts
    }
}

struct Basis {
    layout: ComponentLayout,
    weights: AtomicWeights,
}

#[derive(Clone)]
struct Plan {
    revision: i64,
    edition: i64,
    classes: i64,
    tau: i64,
    entries: i64,
    crude: Place,
    slop: Place,
    component: Place,
    product: Place,
    rounds: Vec<Round>,
}

fn numbered(number: i64) -> Digest32 {
    Digest32::of("test.rc-28", &number.to_le_bytes())
}

fn id(name: &str) -> ReferenceKind {
    ReferenceKind::parse(name).unwrap()
}

fn part([withdrawn, retained]: [i64; 2]) -> DrawFraction {
    DrawFraction::new(withdrawn as u64, retained as u64).unwrap()
}

impl Plan {
    fn random(seed: u64) -> Self {
        let mut random = Random(seed);
        let random = &mut random;
        Self {
            revision: random.from(0, 1000),
            edition: random.from(0, 1000),
            classes: random.from(0, 5),
            tau: random.from(200, 300),
            entries: random.from(20, 30),
            crude: Place::random(random, "site/TK-1", TankService::Crude),
            slop: Place::random(random, "site/TK-2", TankService::Slop),
            component: Place::random(random, "site/TK-3", TankService::Intermediate),
            product: Place::random(random, "site/TK-4", TankService::Product),
            rounds: (0..random.from(1, 4))
                .map(|number| Round::random(random, number as usize))
                .collect(),
        }
    }

    fn facts(&mut self) -> Facts<'_> {
        let Self {
            revision,
            edition,
            classes,
            tau,
            entries,
            crude,
            slop,
            component,
            product,
            rounds,
        } = self;
        let mut facts = vec![
            ("revision of the components", Fact::Number(revision)),
            ("edition of the atomic weights", Fact::Number(edition)),
            ("classes that may mix", Fact::Number(classes)),
            ("least kept share", Fact::Number(tau)),
            ("most kept origins", Fact::Number(entries)),
        ];
        for place in [crude, slop, component, product] {
            facts.extend(place.facts());
        }
        facts.extend(rounds.iter_mut().flat_map(Round::facts));
        facts
    }

    fn basis(&self) -> Basis {
        let revision = DependencyRef {
            kind: id("basis"),
            digest: numbered(self.revision),
        };
        let water = ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse("H2O").unwrap(),
            standard_state: id("liquid"),
            atoms: vec![(1, 2), (8, 1)].into(),
        };
        let residue = ComponentKind::Pseudocomponent {
            cut: id("resid"),
            characterization: revision.clone(),
        };
        let kinds = vec![(WATER, water), (RESIDUE, residue)];
        // Round numbers in place of real atomic weights; only their identity matters here.
        let elements = [1, 6, 7, 8, 11, 12, 14, 16, 17, 20, 23, 26, 28, 33, 80];
        Basis {
            layout: ComponentLayout::new(revision, kinds).unwrap(),
            weights: AtomicWeights::new(
                numbered(self.edition),
                &elements.map(|z| (z, 2_000_000 * i64::from(z))),
            )
            .unwrap(),
        }
    }

    /// The digest of the farm at the end. Every step must be taken: a plan with a refused one would prove nothing.
    fn run(&self) -> Digest32 {
        let basis = self.basis();
        let class = |name: &str| SegClassId::parse(name).unwrap();
        let others = (0..self.classes).map(|n| class(&format!("class-{n}")));
        let classes: Vec<_> = others.chain([class("clean")]).collect();
        let pairs = classes.iter().map(|c| (c.clone(), c.clone()));
        let registry = SegregationRegistry::new(classes.clone(), pairs).unwrap();
        let policy = OriginPolicy {
            retention_numerator: 1,
            retention_denominator: self.tau as u32,
            max_entries: self.entries as usize,
        };
        let places = [&self.crude, &self.slop, &self.component, &self.product];
        let seeds = places.map(|place| TankSeed {
            spec: TankSpec {
                id: place.id(),
                service: place.service,
                segregation: class(&place.class),
                envelope: MassEnvelope {
                    heel_fg: place.heel as u128,
                    minimum_stock_fg: place.minimum as u128,
                    maximum_fg: 1000 * place.maximum as u128,
                },
            },
            contents: place.stock.contents(place.service.tracks_origins(), &basis),
        });
        let (layout, weights) = (&basis.layout, &basis.weights);
        let mut farm = TankFarm::new(layout, weights, registry, policy, seeds.into()).unwrap();
        let mut now = 0;
        for round in &self.rounds {
            self.play(&mut farm, &basis, round, &mut now);
        }
        farm.digest()
    }

    fn play(&self, farm: &mut TankFarm<'_>, basis: &Basis, round: &Round, now: &mut i64) {
        let [crude, slop, component, product] =
            [&self.crude, &self.slop, &self.component, &self.product].map(Place::id);
        *now += round.pause;
        let at = SimTimeNs(*now);
        for (tank, material, tracked) in [
            (&crude, &round.crude, true),
            (&component, &round.component, false),
        ] {
            let input = ReceiptInput {
                id: id(&round.receipt),
                segregation: SegClassId::parse("clean").unwrap(),
                contents: material.contents(tracked, basis),
            };
            farm.receive(tank, at, vec![input]).unwrap();
        }
        farm.withdraw(&crude, at, part(round.drawn), &IntegerApportioner)
            .unwrap();
        farm.transfer(&crude, &slop, at, part(round.moved), &IntegerApportioner)
            .unwrap();
        for (after, availability, decision) in [
            (0, TankAvailability::OutOfService, round.outage),
            (
                round.repaired_after,
                TankAvailability::InService,
                round.repair,
            ),
        ] {
            *now += after;
            farm.transition_availability(TankAvailabilityTransition {
                tank: slop.clone(),
                at: SimTimeNs(*now),
                expected_farm: farm.digest(),
                availability,
                decision: numbered(decision),
            })
            .unwrap();
        }
        let limit = ElementMassFractionLimit {
            passport: PassportId::parse(&round.passport).unwrap(),
            element: 8,
            maximum_numerator: round.limit[0] as u64,
            maximum_denominator: round.limit[1] as u64,
        };
        let limits = ElementQualitySpec::new(vec![limit]).unwrap();
        let draw = BlendDraw {
            source: component,
            fraction: part(round.blended),
        };
        let at = SimTimeNs(*now);
        farm.blend(&product, at, vec![draw], &limits, &IntegerApportioner)
            .unwrap();
        *now += round.result_after;
        let ready = SimTimeNs(*now);
        let result = farm
            .sample_modeled_quality(&product, at, ready, id(&round.sample), &limits)
            .and_then(|sample| sample.complete(ready))
            .unwrap();
        let (covered, decision) = (
            farm.tank(&product).unwrap().mass_fg() - round.uncovered as u128,
            numbered(round.decision),
        );
        farm.release_modeled_quality(&result, ready, &limits, covered, decision)
            .unwrap();
        farm.withdraw(&product, ready, part(round.lifted), &IntegerApportioner)
            .unwrap();
    }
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
    let tried = each_plan(|seed| {
        let mut tried = Vec::new();
        let mut plan = Plan::random(seed);
        let digest = plan.run();
        assert_eq!(plan.run(), digest);
        for at in 0..plan.facts().len() {
            let mut other = plan.clone();
            let (name, fact) = other.facts().swap_remove(at);
            fact.change();
            assert_ne!(other.run(), digest, "plan {seed}, fact {at}: {name}");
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
    assert!(changes > 40 * 250, "{changes}");
}

/// What a farm forgets on purpose. CONTRACT.md gives the reasons.
#[test]
fn what_is_not_in_the_state_leaves_the_digest_alone() {
    for seed in 1..=40 {
        let mut plan = Plan::random(seed);
        let digest = plan.run();
        for round in &mut plan.rounds {
            round.receipt.push('x');
        }
        assert_eq!(plan.run(), digest);
    }
}
