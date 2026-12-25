//! What one settled hour costs at three plant sizes (RC-12.1).
//!
//! `plant_scaling time`  times single hours, at the start and at the end of a year of product releases.
//! `plant_scaling count` counts the digests of an hour, by schema tag. Counts do not depend on the host.
//! `plant_scaling list`  prints the digest list of a short fixed run, one line per size and tag. A change that only makes
//!                       the world faster leaves this list as it is.
//! `plant_scaling pairs` prints every distinct tag and digest behind that list, to find the ones that moved.
//!
//! The chemistry is the synthetic toy of `plant_dispatch`. The time covers digests and receipts only, so it is an upper
//! bound for G-SP-03a: no content store, checkpoints, forks or claim expansion, and three units instead of six.
#[allow(dead_code)]
#[path = "plant_dispatch.rs"]
pub mod native;

use forl_flowsheet::network::{PassportId, ReferenceKind, SimTimeNs, StreamInventory};
use forl_tankage::{
    DrawFraction, ElementMassFractionLimit, ElementQualitySpec, SegClassId, TankAvailability,
    TankContents, TankService,
};
use forl_types::{Digest32, HashedRecord, probe_digests};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryOperation, BoundaryResult,
    ModeledReleaseOperation, OperatingTankAvailabilityTransition, OperationalState,
    SettlementResult, TankArrival,
};
pub use native::{Controls, Materials, StandingPlant};
use native::{
    FG_PER_GRAM, HOUR_NS, Opening, StorageLimits, idle_tank, load_opening, settle_on, tank, transition, with_plant,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::rc::Rc;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlantSize {
    /// The toy of `plant_dispatch`: 4 tanks, 5 components.
    Small,
    /// 56 idle tanks beside the toy's four. Each holds all 176 oil cuts; the working streams stay narrow.
    Middle,
    /// The same 60 tanks, with every cut in the working stocks and the moving streams too.
    Large,
}

impl PlantSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Middle, Self::Large];

    pub fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Middle => "middle",
            Self::Large => "large",
        }
    }

    pub fn materials(self) -> Materials {
        Materials::with_extra_cuts(if self == Self::Small { 0 } else { 175 })
    }

    pub fn open(self, m: &Materials) -> OperationalState<'_> {
        let idle = if self == Self::Small { 0 } else { 56 };
        load_opening(
            m,
            limits(),
            Controls::default(),
            Opening {
                feed: if self == Self::Large {
                    m.wide_oil(8_000_000 / 176)
                } else {
                    m.oil(8_000_000)
                },
                product_service: TankService::Product,
                idle: (0..idle).map(|k| m.wide_oil(2_000 + k)).collect(),
            },
        )
    }
}

pub fn limits() -> StorageLimits {
    StorageLimits {
        product_capacity_fg: 4000 * FG_PER_GRAM,
        residue_capacity_fg: 4000 * FG_PER_GRAM,
        hydrogen_umol: 30_000_000,
    }
}

fn hours(n: i64) -> SimTimeNs {
    SimTimeNs(n * HOUR_NS)
}

fn decision(label: &str) -> Digest32 {
    Digest32::of("forl.plant-scaling.decision", label.as_bytes())
}

pub fn hourly_draw() -> DrawFraction {
    DrawFraction::new(1, 400).unwrap()
}

/// Settle the next hour, drawing 1/401 of the feed and hydrogen tanks.
pub fn hour(state: &mut OperationalState<'_>, plant: &StandingPlant<'_>) -> Result<SettlementResult, String> {
    let start = state.now();
    let end = SimTimeNs(start.0 + HOUR_NS);
    settle_on(state, plant, start, end, hourly_draw(), |_| {}).map_err(|error| format!("{error:?}"))
}

fn sulfur_limit() -> ElementQualitySpec {
    ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000002-TK-3-sulfur").unwrap(),
        element: 16,
        maximum_numerator: 1,
        maximum_denominator: 100,
    }])
    .unwrap()
}

/// Sample and release the product tank `count` times, as a season of daily releases leaves it. The farm keeps every
/// sample's identity, so its digest grows with them.
pub fn release_products(state: &mut OperationalState<'_>, count: usize) {
    let limit = sulfur_limit();
    let product = tank(3);
    for k in 0..count {
        let id = ReferenceKind::parse(&format!("plant-scaling-sample-{k:06}")).unwrap();
        let sample = state
            .sample_modeled_product(&product, state.now(), id, &limit)
            .unwrap();
        let release = ModeledReleaseOperation {
            at: state.now(),
            expected_head: state.head(),
            covered_fg: state.farm().tank(&product).unwrap().mass_fg(),
            decision: decision("release"),
        };
        state
            .release_modeled_product(release, &sample.complete(state.now()).unwrap(), &limit)
            .unwrap();
    }
}

fn set_availability(state: &mut OperationalState<'_>, availability: TankAvailability) {
    let change = OperatingTankAvailabilityTransition {
        at: state.now(),
        expected_head: state.head(),
        tank: tank(4),
        availability,
        decision: decision("residue-tank"),
    };
    state.transition_tank_availability(change).unwrap();
}

/// A hydrogen delivery, a covered product lift and a residue lift without a specification.
fn deliver_and_lift(
    state: &mut OperationalState<'_>,
    m: &Materials,
    control: Controls,
) -> BoundaryResult {
    let id = |label| ReferenceKind::parse(label).unwrap();
    let export = |label, number, required_spec| BoundaryDraw {
        id: id(label),
        source: tank(number),
        fraction: DrawFraction::new(1, 1).unwrap(),
        required_spec,
        destination: BoundaryDestination::Export,
    };
    let operation = BoundaryOperation {
        at: state.now(),
        expected_head: state.head(),
        receipts: vec![TankArrival {
            id: id("hydrogen-delivery"),
            tank: tank(2),
            segregation: SegClassId::parse("hydrogen").unwrap(),
            contents: TankContents::plain(m.gas(1_000_000)),
        }],
        draws: vec![
            export("product-lift", 3, Some(sulfur_limit().digest())),
            export("residue-lift", 4, None),
        ],
    };
    let settled = with_plant(m, control, |graph, _| {
        Ok(state.settle_boundary(
            BoundaryContext {
                graph,
                layout: &m.layout,
                weights: &m.weights,
            },
            operation,
        ))
    });
    settled.unwrap().unwrap()
}

/// What the fixed run took in and sent out, for a balance that does not use the world's own.
#[derive(Default)]
pub struct Crossed {
    pub inflows: Vec<StreamInventory>,
    pub outflows: Vec<StreamInventory>,
}

/// Six settled hours, a release, a delivery with two lifts, an outage that refuses an hour, a recovery and a change of
/// mode. The digest list sees only what this run does.
pub fn fixed_run(state: &mut OperationalState<'_>, m: &Materials) -> Crossed {
    let mut crossed = Crossed::default();
    let control = Controls::default();
    let mut plant = StandingPlant::new(m, control);
    let step = |state: &mut OperationalState<'_>, plant: &StandingPlant<'_>, crossed: &mut Crossed| {
        let settled = hour(state, plant).unwrap();
        assert_eq!(settled.flowsheet.receipt.energy.residual_j, 0);
        crossed
            .outflows
            .extend(settled.exports.into_values().map(|stream| stream.inventory));
    };
    step(state, &plant, &mut crossed);
    step(state, &plant, &mut crossed);
    release_products(state, 1);
    let boundary = deliver_and_lift(state, m, control);
    crossed.inflows.push(m.gas(1_000_000));
    crossed.outflows.extend(
        boundary
            .exports
            .into_values()
            .map(|contents| contents.inventory().clone()),
    );
    set_availability(state, TankAvailability::OutOfService);
    let before = state.digest();
    let refused = hour(state, &plant).expect_err("residue has nowhere to go");
    assert!(refused.contains("OutOfService"), "{refused}");
    assert_eq!(state.digest(), before);
    set_availability(state, TankAvailability::InService);
    step(state, &plant, &mut crossed);
    let distillate = Controls {
        mode: "distillate",
        ..control
    };
    transition(state, m, control, distillate, decision("distillate")).unwrap();
    plant = StandingPlant::new(m, distillate);
    for _ in 0..3 {
        step(state, &plant, &mut crossed);
    }
    assert_eq!(state.now(), hours(6));
    if state.farm().tank(&idle_tank(1)).is_some() {
        // The world moves tank to tank by a draw and a fill. The farm's own transfer has a receipt of its own.
        let mut farm = state.farm().clone();
        let half = DrawFraction::new(1, 1).unwrap();
        let moved = farm
            .transfer(
                &idle_tank(0),
                &idle_tank(1),
                state.now(),
                half,
                &forl_flowsheet::settlement::IntegerApportioner,
            )
            .unwrap();
        moved.receipt.digest();
    }
    crossed
}

/// Digests by schema tag, over one run.
#[derive(Default)]
pub struct Tally {
    pub by_tag: BTreeMap<&'static str, TagTally>,
}

#[derive(Default)]
pub struct TagTally {
    /// Digests computed, and the bytes they cover.
    pub made: u64,
    pub bytes: u64,
    /// How many of them had been computed before in the same run.
    pub repeats: u64,
    pub repeat_bytes: u64,
    /// Hashes that only checked a digest already held.
    pub verified: u64,
    pub distinct: BTreeSet<Digest32>,
}

impl Tally {
    fn note(&mut self, record: HashedRecord<'_>) {
        let tag = self
            .by_tag
            .entry(record.tag.unwrap_or("(content)"))
            .or_default();
        if record.verification {
            tag.verified += 1;
            return;
        }
        let bytes = record.canonical.len() as u64;
        tag.made += 1;
        tag.bytes += bytes;
        if !tag.distinct.insert(record.digest) {
            tag.repeats += 1;
            tag.repeat_bytes += bytes;
        }
    }

    pub fn sum(&self, of: fn(&TagTally) -> u64) -> u64 {
        self.by_tag.values().map(of).sum()
    }

    /// One line per tag: how many distinct digests, and one digest over all of them in order.
    pub fn list(&self, size: &str) -> String {
        let mut lines = String::new();
        for (tag, tally) in &self.by_tag {
            if tally.distinct.is_empty() {
                continue;
            }
            let all: Vec<u8> = tally
                .distinct
                .iter()
                .flat_map(|digest| *digest.as_bytes())
                .collect();
            let set = Digest32::of("forl.plant-scaling.digest-set", &all);
            lines += &format!("{size} {tag} {} {set}\n", tally.distinct.len());
        }
        lines
    }
}

/// Run `work` and count every digest it makes.
pub fn tallied<T>(work: impl FnOnce() -> T) -> (T, Tally) {
    let tally = Rc::new(RefCell::new(Tally::default()));
    let sink = Rc::clone(&tally);
    let result = probe_digests(move |record| sink.borrow_mut().note(record), work);
    (result, tally.take())
}

/// The digests of the fixed run. The count begins before the plant is built, so that a digest that is made once and kept is in it too.
fn fixed_tally(size: PlantSize) -> Tally {
    tallied(|| {
        let m = size.materials();
        fixed_run(&mut size.open(&m), &m)
    })
    .1
}

/// The digest list of the fixed run at one size.
pub fn digest_list(size: PlantSize) -> String {
    fixed_tally(size).list(size.name())
}

/// A plant that has run one hour and has this many product releases on record.
fn settled_plant(size: PlantSize, m: &Materials, releases: usize) -> OperationalState<'_> {
    let mut state = size.open(m);
    hour(&mut state, &StandingPlant::new(m, Controls::default())).unwrap();
    release_products(&mut state, releases);
    state
}

/// The start of a season's first month and the end of its twelfth, at one product release a day.
pub const RELEASES: [usize; 2] = [0, 365];

/// The digests of this many settled hours, after this many product releases.
pub fn hours_tally(size: PlantSize, releases: usize, hours: u64) -> Tally {
    let m = size.materials();
    let plant = StandingPlant::new(&m, Controls::default());
    let mut state = settled_plant(size, &m, releases);
    tallied(|| {
        for _ in 0..hours {
            hour(&mut state, &plant).unwrap();
        }
    })
    .1
}

fn count(size: PlantSize, hours: u64, by_tag: bool) {
    for releases in RELEASES {
        let tally = hours_tally(size, releases, hours);
        let (made, bytes) = (tally.sum(|t| t.made), tally.sum(|t| t.bytes));
        let per_hour = |n: u64| n as f64 / hours as f64;
        println!(
            "{{\"kind\":\"count\",\"size\":\"{}\",\"releases\":{releases},\"hours\":{hours},\"digests_per_hour\":{:.2},\
             \"bytes_per_hour\":{:.0},\"repeat_digests_pct\":{:.1},\"repeat_bytes_pct\":{:.1},\"rechecks_per_hour\":{:.2},\
             \"stream_inventories_per_hour\":{:.2}}}",
            size.name(),
            per_hour(made),
            per_hour(bytes),
            100.0 * tally.sum(|t| t.repeats) as f64 / made as f64,
            100.0 * tally.sum(|t| t.repeat_bytes) as f64 / bytes as f64,
            per_hour(tally.sum(|t| t.verified)),
            tally
                .by_tag
                .get("forl.stream-inventory.provisional.v1")
                .map_or(0.0, |t| per_hour(t.made)),
        );
        if by_tag {
            let mut rows: Vec<_> = tally.by_tag.iter().collect();
            rows.sort_by_key(|(_, t)| std::cmp::Reverse(t.bytes));
            for (tag, t) in rows {
                eprintln!(
                    "  {tag:<58} {:>8.2} digests {:>10.0} bytes, {:>5.1}% repeats",
                    per_hour(t.made),
                    per_hour(t.bytes),
                    100.0 * t.repeats as f64 / t.made.max(1) as f64
                );
            }
        }
    }
}

/// The time to hash one hour's records again, without encoding them: the least that its digests can cost.
fn hashing_us(state: &OperationalState<'_>, plant: &StandingPlant<'_>) -> f64 {
    let records = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&records);
    let mut state = state.clone();
    probe_digests(
        move |r| {
            sink.borrow_mut()
                .push((r.tag.unwrap_or("(content)"), r.canonical.to_vec()))
        },
        || hour(&mut state, plant).unwrap(),
    );
    let records = records.take();
    let mut runs: Vec<f64> = (0..101)
        .map(|_| {
            let start = Instant::now();
            for (tag, bytes) in &records {
                std::hint::black_box(Digest32::of(tag, bytes));
            }
            start.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    runs.sort_by(f64::total_cmp);
    runs[50]
}

fn time(size: PlantSize, repeats: usize) {
    let m = size.materials();
    let plant = StandingPlant::new(&m, Controls::default());
    for releases in RELEASES {
        let mut state = settled_plant(size, &m, releases);
        for _ in 0..3 {
            hour(&mut state, &plant).unwrap();
        }
        let mut us: Vec<f64> = (0..repeats)
            .map(|_| {
                let start = Instant::now();
                std::hint::black_box(hour(&mut state, &plant).unwrap());
                start.elapsed().as_secs_f64() * 1e6
            })
            .collect();
        // After the hours, not before them: at the program's start a core can be slow for some milliseconds.
        let hashing = hashing_us(&state, &plant);
        us.sort_by(f64::total_cmp);
        let median = us[repeats / 2];
        println!(
            "{{\"kind\":\"time\",\"size\":\"{}\",\"releases\":{releases},\"repeats\":{repeats},\"median_us\":{median:.1},\
             \"p95_us\":{:.1},\"min_us\":{:.1},\"hashing_pct\":{:.1},\"refinery_years_per_core_hour\":{:.0},\
             \"final_state\":\"{}\"}}",
            size.name(),
            us[repeats * 95 / 100],
            us[0],
            100.0 * hashing / median,
            3600e6 / (median * 8760.0),
            state.digest(),
        );
    }
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let wanted: HashSet<&str> = args.iter().skip(1).map(String::as_str).collect();
    let sizes = PlantSize::ALL
        .into_iter()
        .filter(|size| wanted.is_empty() || wanted.contains(size.name()));
    for size in sizes {
        match args.first().map(String::as_str) {
            Some("time") => time(size, if size == PlantSize::Small { 600 } else { 100 }),
            Some("count") => count(size, 20, true),
            Some("list") => print!("{}", digest_list(size)),
            Some("pairs") => {
                for (tag, tally) in fixed_tally(size).by_tag {
                    for digest in tally.distinct {
                        println!("{} {tag} {digest}", size.name());
                    }
                }
            }
            _ => {
                return Err(
                    "expected time, count, list or pairs, and optionally small, middle or large"
                        .into(),
                );
            }
        }
    }
    Ok(())
}
