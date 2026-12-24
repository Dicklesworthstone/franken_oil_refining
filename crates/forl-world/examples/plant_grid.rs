//! What a settled hour costs on plants of many sizes, and two models of it that are checked on larger plants (RC-12.2).
//!
//! `plant_grid run [SEED]` times 30 designed plants, 16 random ones and 5 larger ones, fits each model to the first, takes its interval from the
//! second and checks it on the third. It also says where an hour of the larger plants goes. One JSON object per line.
//! `plant_grid one COMPONENTS L0 L1 TANKS MONTH` does the same for one plant without a model.
//!
//! The plants are grown from the synthetic toy of `plant_dispatch`: more oil cuts, more units and more tanks. The units stand in three rows, behind
//! naphtha, diesel and residue, so each sees a third of the cuts. The loop basis of the plan has 180 bins of 5 °C up to 850 °C. A unit for naphtha or
//! diesel sees about 30 of them, one for vacuum residue 60, and only the crude unit sees all.
//!
//! What a real plant has and these do not: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a solver over the
//! whole plant, utilities, observations, events, deliveries and liftings, the books of a period, forks, claims, and a store for the records. Each
//! further unit has only one inlet and two outlets, and one of the units at L0 is the toy's gas buffer, which costs next to nothing.
//!
//! What makes these plants dearer than they need be: each cut holds five elements, or seven and ash; each further unit fills a tank of its own every
//! hour; and the units behind naphtha and diesel see twice as many cuts as in the loop basis. So the rates printed here are rates of these plants.
#[path = "plant_grid/causes.rs"]
pub mod causes;
#[path = "plant_grid/model.rs"]
pub mod model;
#[allow(dead_code)]
#[path = "plant_scaling.rs"]
mod scaling;

use causes::{Causes, WatchedPlant};
use forl_clock::{ClockSet, PriorityOrder, ScheduledEvent, SimTimeNs};
use forl_flowsheet::network::{Digest32, MaterialAmount, StreamInventory, WorkMeter};
use forl_tankage::TankService;
use forl_world::scheduling::{EventOutcome, OperationalDriver, OperationalSimulation};
use forl_world::{OperationalState, SettlementResult};
use model::{CostModel, FORMS};
use scaling::native::{Controls, HEAVY, Materials, Opening, StorageLimits, Tail, open_plant};
use scaling::{limits, release_products};
pub use scaling::{StandingPlant, hour};
use std::collections::BTreeMap;
use std::time::Instant;

/// Hydrogen, nitrogen and three cuts.
const TOY_COMPONENTS: usize = 5;
/// The plants of `plant_scaling` start with 8 mol of oil equivalents and settle grams an hour. Then a cut holds a few micromoles of its rare
/// elements, and rounding sends all of them to one outlet. These start with 8 kmol: 2.7 tonnes of oil.
const TIMES_THE_TOY: i64 = 1_000;
/// Hours timed on each plant. The cost of a plant is their mean, because a long run pays for its slow hours too.
const HOURS: usize = 240;
/// Hours of which the causes are taken.
const HOURS_OF_CAUSES: usize = 24;

/// The size of a plant in the five ways that its cost can depend on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlantShape {
    pub components: usize,
    /// Units of rung L0, at least the toy's three.
    pub l0: usize,
    /// Units of rung L1.
    pub l1: usize,
    /// At least the toy's four and one for each further unit.
    pub tanks: usize,
    /// 1 to 12. Before month 12 the product tank was released once a day for a year.
    pub month: usize,
}

/// The least and the most of each size, in the order of the fields. The interval of the model speaks for plants drawn from here.
pub const REGION: [[usize; 2]; 5] = [[30, 120], [3, 10], [0, 4], [15, 45], [1, 12]];

/// The plant of G-SP-03a has 180 components, 60 tanks and 6 units at L1. The plan does not say how many are at L0, so 14 is an assumption.
pub const GATE: PlantShape = PlantShape { components: 180, l0: 14, l1: 6, tanks: 60, month: 1 };

/// Larger than any plant that the models have seen. The second has as many units as the composed hour in section 13.9 of the plan: 12 process units
/// and 25 blends, less the 6 at L1.
pub const LARGE: [PlantShape; 5] = [
    GATE,
    PlantShape { l0: 31, ..GATE },
    PlantShape { month: 12, ..GATE },
    PlantShape { components: 150, l0: 12, l1: 5, tanks: 52, month: 6 },
    PlantShape { components: 220, l0: 18, l1: 8, tanks: 75, month: 9 },
];

/// The seed of the runs on record.
pub const SEED: u64 = 20_261_226;

/// Splitmix64: enough to draw plants, and the same on every host.
pub struct Random(pub u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// At least 0 and below 1.
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A whole number between the two, whose logarithm is spread evenly.
    fn size(&mut self, [least, most]: [usize; 2]) -> usize {
        let [low, high] = [least as f64, (most + 1) as f64].map(f64::ln);
        ((low + (high - low) * self.unit()).exp() as usize).clamp(least, most)
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            items.swap(last, (self.unit() * (last + 1) as f64) as usize);
        }
    }
}

impl PlantShape {
    fn of([components, l0, l1, tanks, month]: [usize; 5]) -> Self {
        Self { components, l0, l1, tanks, month }
    }

    /// Any plant of the region.
    pub fn drawn(random: &mut Random) -> Self {
        let [components, l0, [no_l1, most_l1], tanks, month] = REGION;
        let l1 = random.size([no_l1 + 1, most_l1 + 1]) - 1;
        Self { components: random.size(components), l0: random.size(l0), l1, tanks: random.size(tanks), month: random.size(month) }
    }

    /// The 16 plants from which the intervals come.
    pub fn unseen(random: &mut Random) -> Vec<Self> {
        (0..16).map(|_| Self::drawn(random)).collect()
    }

    /// 30 plants that tell all 16 coefficients apart: half of the region's 32 corners, the middles of its ten faces, and its centre four times.
    pub fn designed() -> Vec<Self> {
        let middle = |[least, most]: [usize; 2]| (((least + 1) as f64 * (most + 1) as f64).sqrt() - 1.0).round() as usize;
        let centre = REGION.map(middle);
        let corner = |bits: usize| {
            let odd = (bits.count_ones() % 2) as usize;
            Self::of(std::array::from_fn(|k| REGION[k][if k < 4 { bits >> k & 1 } else { odd }]))
        };
        let face = |n: usize| {
            let mut size = centre;
            size[n / 2] = REGION[n / 2][n % 2];
            Self::of(size)
        };
        (0..16).map(corner).chain((0..10).map(face)).chain([Self::of(centre); 4]).collect()
    }

    pub fn materials(self) -> Materials {
        Materials::with_extra_cuts(u32::try_from(self.components - TOY_COMPONENTS).unwrap())
    }

    /// With `three_rows` each unit of the tail sees a third of the cuts, otherwise all of them.
    pub fn plant(self, m: &Materials, three_rows: bool) -> StandingPlant<'_> {
        let units = (self.l0 + self.l1) as u64;
        let controls = Controls { heating_capacity_j: i128::from(i64::MAX), budget: units, ..Controls::default() };
        StandingPlant::new(m, controls).with_tail(Tail { three_rows, splitters: self.l0 - 3, drums: self.l1 })
    }

    /// The plant after its first hour and, in a later month, after the releases of the months before.
    pub fn open<'a>(self, plant: &StandingPlant<'a>) -> OperationalState<'a> {
        let m = plant.materials();
        let idle = (0..self.tanks as i64 - 4).map(|k| crude(m, (400_000 + 1_000 * k) * TIMES_THE_TOY)).collect();
        let opening = Opening { feed: crude(m, 8_000_000 * TIMES_THE_TOY), product_service: TankService::Product, idle };
        let StorageLimits { product_capacity_fg, residue_capacity_fg, hydrogen_umol } = limits();
        let limits = StorageLimits {
            product_capacity_fg: product_capacity_fg * TIMES_THE_TOY as u128,
            residue_capacity_fg: residue_capacity_fg * TIMES_THE_TOY as u128,
            hydrogen_umol: hydrogen_umol * TIMES_THE_TOY,
        };
        let mut state = open_plant(plant, limits, opening);
        hour(&mut state, plant).unwrap();
        release_products(&mut state, (self.month - 1) * 365 / 11);
        state
    }

    fn json(self) -> String {
        let Self { components, l0, l1, tanks, month } = self;
        format!("\"components\":{components},\"l0\":{l0},\"l1\":{l1},\"tanks\":{tanks},\"month\":{month}")
    }
}

/// Oil in which every cut has carbon, hydrogen, sulfur, nitrogen and oxygen, and the heaviest third nickel, vanadium and ash too: by mass 0.5%
/// sulfur, 0.2% each of nitrogen and oxygen, and in the heaviest third about 170 ppm each of nickel and vanadium. A split shares out every column
/// that holds something, so what an hour costs depends on them.
fn crude(m: &Materials, equivalents_umol: i64) -> StreamInventory {
    let cuts: Vec<_> = std::iter::once(HEAVY).chain(m.extra_cuts()).collect();
    let e = equivalents_umol / cuts.len() as i64;
    let rows = cuts.iter().enumerate().map(|(k, &cut)| {
        let metal = if 3 * k >= 2 * cuts.len() { e / 1_000 } else { 0 };
        (cut, MaterialAmount::Attributed { bulk_umol: [24 * e, 50 * e, e / 20, e / 20, e / 20, metal, metal], ash_ug: metal })
    });
    StreamInventory::new(&m.layout, rows, []).unwrap()
}

/// A simulation that never advances: it is only there to be saved and brought back.
#[derive(Clone)]
struct Parked;

impl<'w> OperationalDriver<'w> for Parked {
    type Event = ();
    type Error = ();

    fn digest(&self) -> Digest32 {
        Digest32::of("forl.plant-grid.parked", b"")
    }

    fn settle_interval(&mut self, _: &mut OperationalState<'w>, _: SimTimeNs, _: &mut dyn WorkMeter) -> Result<SettlementResult, ()> {
        Err(())
    }

    fn handle_event(&mut self, _: &mut OperationalState<'w>, _: &ScheduledEvent<()>, _: &mut dyn WorkMeter) -> Result<EventOutcome<()>, ()> {
        Err(())
    }
}

/// Microseconds.
struct Measured {
    mean: f64,
    median: f64,
    p95: f64,
    /// To save the world once and bring it back once, as a simulation does.
    checkpoint: f64,
}

fn measure(shape: PlantShape, three_rows: bool) -> Measured {
    let m = shape.materials();
    let plant = shape.plant(&m, three_rows);
    let mut state = shape.open(&plant);
    let mut took: Vec<f64> = (0..HOURS)
        .map(|_| {
            let start = Instant::now();
            hour(&mut state, &plant).unwrap();
            start.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    let mean = took.iter().sum::<f64>() / HOURS as f64;
    took.sort_by(f64::total_cmp);
    let (order, clocks) = (PriorityOrder::canonical(vec![]).unwrap(), ClockSet::new(vec![]).unwrap());
    let world = OperationalSimulation::new(state, Parked, order, clocks, vec![]).unwrap();
    let start = Instant::now();
    for _ in 0..HOURS {
        std::hint::black_box(world.snapshot().fork().unwrap());
    }
    let checkpoint = start.elapsed().as_secs_f64() * 1e6 / HOURS as f64;
    Measured { mean, median: took[HOURS / 2], p95: took[HOURS * 95 / 100], checkpoint }
}

fn years_per_core_hour(us: f64) -> f64 {
    3600e6 / (us * 8760.0)
}

/// Sums over some hours: the whole, and each cause. What the causes leave of the whole has no name.
pub fn causes(shape: PlantShape) -> Causes {
    let m = shape.materials();
    let plant = shape.plant(&m, true);
    let mut state = shape.open(&plant);
    let watched = WatchedPlant::new(&plant, None);
    let mut sum = Causes { whole: 0.0, parts: BTreeMap::new() };
    for _ in 0..HOURS_OF_CAUSES {
        let one = watched.hour(&mut state);
        sum.whole += one.whole;
        for (cause, us) in one.parts {
            *sum.parts.entry(cause).or_default() += us;
        }
    }
    sum
}

fn print_plant(role: &str, shape: PlantShape, cost: &Measured) {
    println!(
        "{{\"kind\":\"plant\",\"role\":\"{role}\",{},\"hours\":{HOURS},\"mean_us\":{:.1},\"median_us\":{:.1},\"p95_us\":{:.1},\
         \"checkpoint_us\":{:.2},\"refinery_years_per_core_hour\":{:.1}}}",
        shape.json(),
        cost.mean,
        cost.median,
        cost.p95,
        cost.checkpoint,
        years_per_core_hour(cost.mean)
    );
}

fn print_causes(shape: PlantShape) {
    let sum = causes(shape);
    let hours = HOURS_OF_CAUSES as f64;
    for (cause, us) in &sum.parts {
        let share = 100.0 * us / sum.whole;
        println!("{{\"kind\":\"cause\",{},\"cause\":\"{cause}\",\"us\":{:.1},\"share_pct\":{share:.1}}}", shape.json(), us / hours);
    }
    let named: f64 = sum.parts.values().sum();
    println!("{{\"kind\":\"causes\",{},\"whole_us\":{:.1},\"named_pct\":{:.1}}}", shape.json(), sum.whole / hours, 100.0 * named / sum.whole);
}

fn run(seed: u64) {
    let mut random = Random(seed);
    let mut jobs: Vec<(&str, PlantShape)> = PlantShape::designed().into_iter().map(|shape| ("design", shape)).collect();
    jobs.extend(PlantShape::unseen(&mut random).into_iter().map(|shape| ("calibration", shape)));
    jobs.extend(LARGE.map(|shape| ("large", shape)));
    // The gate's plant once more, with every unit of the tail behind the residue. No model sees it.
    jobs.push(("one row", GATE));
    // In a random order, so that a host that warms up or gets busy does not look like a property of the plants.
    random.shuffle(&mut jobs);
    // The first plant that a process times is several percent slower than the same plant later.
    measure(PlantShape::designed()[29], true);
    let measured: Vec<_> = jobs
        .into_iter()
        .map(|(role, shape)| {
            let cost = measure(shape, role != "one row");
            print_plant(role, shape, &cost);
            (role, shape, cost)
        })
        .collect();
    let costs = [("hour", (|cost| cost.mean) as fn(&Measured) -> f64), ("checkpoint", |cost| cost.checkpoint)];
    for (what, of) in costs {
        let plants: Vec<_> = measured.iter().map(|(role, shape, cost)| (*role, *shape, of(cost))).collect();
        for form in FORMS {
            let model = CostModel::of(form, &plants);
            let of_role = |wanted| plants.iter().filter(move |(role, ..)| *role == wanted).map(|&(_, shape, cost)| (shape, cost));
            println!(
                "{{\"kind\":\"model\",\"of\":\"{what}\",\"form\":\"{}\",\"seed\":{seed},\"coefficients\":[{}],\"largest_miss_in_the_fit\":{:.4},\
                 \"interval_factor\":{:.4}}}",
                form.name(),
                model.coefficients.iter().map(|c| format!("{c:.6}")).collect::<Vec<_>>().join(","),
                of_role("design").map(|plant| model.miss(&plant)).fold(0.0, f64::max).exp(),
                model.margin.exp()
            );
            for plant in of_role("large") {
                let (shape, cost) = plant;
                let [least, most] = model.interval(&shape);
                println!(
                    "{{\"kind\":\"check\",\"of\":\"{what}\",\"form\":\"{}\",{},\"predicted_us\":{:.2},\"least_us\":{least:.2},\"most_us\":{most:.2},\
                     \"measured_us\":{cost:.2},\"inside\":{}}}",
                    form.name(),
                    shape.json(),
                    model.predict(&shape),
                    model.holds(&plant)
                );
            }
        }
    }
    LARGE.into_iter().for_each(print_causes);
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let numbers: Vec<usize> = args.iter().skip(1).filter_map(|number| number.parse().ok()).collect();
    match (args.first().map(String::as_str), &numbers[..]) {
        (Some("run"), &[]) if args.len() == 1 => run(SEED),
        (Some("run"), &[seed]) => run(seed as u64),
        (Some("one"), &[components, l0, l1, tanks, month]) => {
            let shape = PlantShape { components, l0, l1, tanks, month };
            print_plant("one", shape, &measure(shape, true));
            print_causes(shape);
        }
        _ => return Err("expected run [SEED], or one COMPONENTS L0 L1 TANKS MONTH".into()),
    }
    Ok(())
}
