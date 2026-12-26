//! Ninety days of slow change around the refinery of `published_refinery.rs` (RC-33.6).
//!
//! Three things change from day to day:
//!
//! - **The hydrotreater's catalyst ages inside the refinery.** Each day the heater before the bed is set so that the diesel keeps the
//!   sulfur of day 0, and once a week the whole refinery is solved again with that bed. The rate of ageing is that of another
//!   refinery's unit, which had to warm its bed by 1.1 °F a month at 10 ppm of sulfur.
//! - **Two preheat exchangers of a real crude unit foul.** They stand beside the refinery, which has no crude unit yet, and get the
//!   inlets that the plant recorded. One constant is set on the first of them.
//! - **A pair of coke drums** fills, is quenched and cut, every 34 hours. They stand beside the refinery too. What touches the wall
//!   from the inside in each phase is invented, except that the coke stands still after about three hours and a half: that, the loss
//!   to the air and the coke's own conduction are the medians of six fills of a real drum.
//!
//! Standard output has one line per day, unit and state: `day unit state value of`. `plant_ninety_days 2` takes half steps; the two
//! runs have to agree. Every step's balance is checked on the way, and the last line says how many were.
//!
//! numbers: published (tests/fixtures/plant/figures.tsv and preheat_fouling.tsv), fitted (slow_reference.tsv: the ageing rate, the
//! exchangers' area and rate, the drum's three constants) and invented (the insides of the drum in each phase, in `touching`)

#[allow(dead_code)]
#[path = "published_refinery.rs"]
mod refinery;

use forl_flowsheet::network::det;
use forl_flowsheet::network::published::hydrotreater::BedOperation;
use forl_types::{SimDurationNs, SimTimeNs};
use forl_unitops::coker::cycle::{DrumBankCycle, DrumTiming};
use forl_unitops::coker::wall::{DrumWall, WallLayer, WallSide};
use forl_unitops::coker::{DrumCycleSchedule, DrumPhase};
use forl_unitops::fouling::preheat::{OilFlow, PreheatExchanger};
use forl_unitops::fouling::{FoulingCard, FoulingForm, FoulingState};
use forl_unitops::hydrotreater::catalyst::{BedTemperature, CatalystLaw, weighted_bed_temperature};
use refinery::{Basis, Case, Outcome, Units, bed_operation, run};

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/slow_reference.tsv");
const INLETS: &str = include_str!("../../../tests/fixtures/plant/preheat_fouling.tsv");
const DAYS: i64 = 90;
const DAY_NS: i64 = 86_400_000_000_000;

fn set(case: &str, quantity: &str) -> f64 {
    REFERENCE
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|row| row[..3] == [case, "set", quantity])
        .unwrap_or_else(|| panic!("no {case} {quantity}"))[3]
        .parse()
        .unwrap()
}

/// Prints the states and counts the balances.
#[derive(Default)]
struct Log {
    balances: u32,
}

impl Log {
    fn line(&self, day: i64, unit: &str, state: &str, value: f64, of: &str) {
        println!("{day}\t{unit}\t{state}\t{value:.6}\t{of}");
    }

    fn closes(&mut self, leftover: f64, of: f64) {
        assert!(leftover.abs() <= 1e-9 * of.abs(), "{leftover} of {of}");
        self.balances += 1;
    }
}

// ---- The hydrotreater

struct Bed {
    outlet_k: f64,
    sulfur_ppmw: f64,
}

/// The bed alone, on what came to it in the refinery's last run.
fn bed(basis: &Basis, operation: BedOperation, last: &Outcome) -> Bed {
    let units = Units::with_bed(basis, operation);
    let kernel = units.hydrotreater.inner();
    let inlets = last.inlets("HYDROTREATER");
    let run = kernel
        .evaluate_with_report(&basis.layout, &inlets, &[])
        .unwrap();
    Bed {
        outlet_k: run.outlet_k,
        sulfur_ppmw: run.products.product_sulfur_ppmw,
    }
}

fn catalyst(log: &mut Log, parts: i64) {
    let basis = Basis::new();
    let fresh = bed_operation();
    let mut cycle = CatalystLaw {
        fresh_activity: 1.0,
        minimum_activity: 0.2,
        reference_wabt_k: 640.0,
        deactivation_per_hour: set("hydrotreater", "ageing_per_hour"),
        deactivation_temperature_k: 0.0,
        maximum_wabt_k: 680.0,
    }
    .start()
    .unwrap();
    let solve = |operation| {
        let units = Units::with_bed(&basis, operation);
        run(&basis, &units, &Case::default()).unwrap_or_else(|error| panic!("{error:?}"))
    };
    let mut last = solve(fresh);
    let goal = bed(&basis, fresh, &last).sulfur_ppmw;
    let mut inlet_k = fresh.inlet_k;
    for day in 0..=DAYS {
        let at = |inlet_k| BedOperation {
            activity: fresh.activity * cycle.activity(),
            inlet_k,
            ..fresh
        };
        // Newton's rule with a slope from two beds, on the logarithm of the sulfur.
        let miss = |inlet_k| det::ln(bed(&basis, at(inlet_k), &last).sulfur_ppmw / goal);
        for _ in 0..4 {
            let here = miss(inlet_k);
            inlet_k -= here * 0.1 / (miss(inlet_k + 0.1) - here);
        }
        if day % 7 == 0 || day == DAYS {
            last = solve(at(inlet_k));
            log.closes(last.result.receipt.energy.residual_j as f64, 1.0);
        }
        let made = bed(&basis, at(inlet_k), &last);
        let wabt = weighted_bed_temperature(&[BedTemperature {
            inlet_k,
            outlet_k: made.outlet_k,
            weight: 1,
        }])
        .unwrap();
        log.line(day, "HYDROTREATER", "activity", cycle.activity(), "new");
        log.line(day, "HYDROTREATER", "inlet", inlet_k - 273.15, "degC");
        log.line(day, "HYDROTREATER", "bed_average", wabt - 273.15, "degC");
        log.line(day, "HYDROTREATER", "sulfur_left", made.sulfur_ppmw, "ppmw");
        for _ in 0..parts {
            let before = cycle.activity().recip();
            cycle = cycle.project(SimDurationNs(DAY_NS / parts), wabt).unwrap();
            let grown = cycle.law().deactivation_per_hour * 24.0 / parts as f64;
            log.closes(cycle.activity().recip() - before - grown, 1e-4);
        }
    }
}

// ---- The preheat exchangers

struct Preheat {
    unit: &'static str,
    /// From this day on, residue and crude.
    inlets: Vec<(f64, OilFlow, OilFlow)>,
    deposit: FoulingState,
}

fn oil(celsius: f64, m3_h: f64, api: f64) -> OilFlow {
    let gravity = 141.5 / (131.5 + api);
    OilFlow {
        kelvin: celsius + 273.15,
        kg_s: m3_h * 999.016 * gravity / 3_600.0,
        gravity,
    }
}

fn preheat(log: &mut Log, parts: i64) {
    let exchanger = PreheatExchanger {
        area_m2: set("preheat", "area_m2"),
        clean_w_m2_k: 436.0,
        tubes_per_pass: 220.0,
        inner_m: 0.019_86,
        outer_m: 0.025_4,
        density_kg_m3: set("preheat", "density_kg_m3"),
        viscosity_m2_s: 0.7e-6,
    };
    let form = FoulingForm::Panchal1999 {
        re_exp: -0.66,
        pr_exp: -0.33,
    };
    let card = FoulingCard::new(form, set("preheat", "alpha"), 48_000.0, 4.03e-11, 0.0, 0.0)
        .and_then(|card| card.within([465.0, 530.0]))
        .unwrap();
    // Both begin clean here. The plant's own periods begin with what the cleaning left.
    let mut units = [("PREHEAT-E05", "E05-P1"), ("PREHEAT-E02", "E02-P2")].map(|(unit, period)| {
        let rows = INLETS
            .lines()
            .map(|line| line.split('\t').collect::<Vec<_>>());
        let inlets = rows
            .filter(|row| row[0] == period)
            .map(|row| {
                let v: Vec<f64> = row[1..].iter().map(|x| x.parse().unwrap()).collect();
                (v[1] - v[0], oil(v[2], v[6], 18.4), oil(v[4], v[7], 35.0))
            })
            .collect();
        Preheat {
            unit,
            inlets,
            deposit: card.state(0.0).unwrap(),
        }
    });
    for step in 0..=DAYS * parts {
        let day = step as f64 / parts as f64;
        for Preheat {
            unit,
            inlets,
            deposit,
        } in &mut units
        {
            let &(_, residue, crude) = inlets.iter().rfind(|(from, ..)| *from <= day).unwrap();
            let there = deposit.resistance_m2_k_per_w();
            let now = exchanger.exchange(residue, crude, there).unwrap();
            log.closes(now.leftover_w, now.duty_w);
            if step % parts == 0 {
                let clean = exchanger.exchange(residue, crude, 0.0).unwrap();
                let day = step / parts;
                log.line(day, unit, "deposit", there * 1e3, "m2 K/kW");
                log.line(day, unit, "duty", now.duty_w / 1e6, "MW");
                log.line(
                    day,
                    unit,
                    "lost_duty",
                    (clean.duty_w - now.duty_w) / 1e6,
                    "MW",
                );
                log.line(day, unit, "crude_out", now.crude_out_k - 273.15, "degC");
            }
            let interval = SimDurationNs(DAY_NS / parts);
            let grown = card.advance(deposit, &now.conditions, interval).unwrap();
            let added = grown.rates.net_m2_k_per_w_s * interval.0 as f64 / 1e9;
            log.closes(
                grown.after_m2_k_per_w - grown.before_m2_k_per_w - added,
                1e-6,
            );
        }
    }
}

// ---- The coke drums

const STEEL: WallLayer = WallLayer {
    thickness_m: 0.031_75,
    density_kg_m3: 7_850.0,
    heat_j_kg_k: 620.0,
    conductivity_w_m_k: 36.0,
    cells: 4,
};
const FEED_K: f64 = 678.0;

/// What touches the wall from the inside, K and W/(m² K). Nothing passes a face behind coke that stands still.
fn touching(phase: DrumPhase, coked: bool) -> Option<WallSide> {
    let (temperature_k, film) = match phase {
        DrumPhase::Fill | DrumPhase::SteamOut if coked => return None,
        DrumPhase::Fill | DrumPhase::SteamOut => (FEED_K, 300.0),
        DrumPhase::Quench | DrumPhase::Drain => (373.0, 500.0),
        DrumPhase::Unhead | DrumPhase::Cut | DrumPhase::Head => (305.0, 10.0),
        DrumPhase::Test => (400.0, 50.0),
        DrumPhase::WarmUp => (450.0, 50.0),
    };
    Some(WallSide {
        temperature_k,
        resistance_m2_k_w: 1.0 / film,
    })
}

fn middle(quantity: &str) -> f64 {
    let mut found = [1, 2, 3, 4, 5, 6].map(|n| set(&format!("fill-{n}"), quantity));
    found.sort_by(f64::total_cmp);
    f64::midpoint(found[2], found[3])
}

fn drums(log: &mut Log, parts: i64) {
    let schedule = DrumCycleSchedule::new(1, 17).unwrap();
    let timing = DrumTiming::from_schedule(&schedule).unwrap();
    let half = SimDurationNs(timing.period().0 / 2);
    let bank = DrumBankCycle::new(SimTimeNs(0), timing, vec![SimDurationNs(0), half]).unwrap();
    let air = Some(WallSide {
        temperature_k: 305.37,
        resistance_m2_k_w: 1.0 / middle("loss_w_m2_k"),
    });
    let settled_ns = (middle("settled_h") * 60.0).round() as i64 * 60_000_000_000;
    let (heat, effusivity) = (1.35e6, middle("effusivity"));
    let coke = WallLayer {
        thickness_m: 1.2,
        density_kg_m3: 900.0,
        heat_j_kg_k: heat / 900.0,
        conductivity_w_m_k: effusivity * effusivity / heat,
        cells: 60,
    };
    // A minute at a time: every phase and the hour at which the coke stands still begin on a whole one.
    let step = SimDurationNs(60_000_000_000 / parts);
    for (n, unit) in ["COKE-DRUM-A", "COKE-DRUM-B"].into_iter().enumerate() {
        let mut wall = DrumWall::new(&[STEEL], 450.0).unwrap();
        let mut coked = false;
        let (mut low, mut high) = (f64::MAX, f64::MIN);
        // Heat to the air, heat taken by the quench water out of the coke, and the fastest cooling of a day.
        let (mut lost, mut quenched, mut fastest) = (0.0, 0.0, 0.0_f64);
        for at in 0..=DAYS * DAY_NS / step.0 {
            let now = SimTimeNs(at * step.0);
            if at > 0 && now.0 % DAY_NS == 0 {
                let day = now.0 / DAY_NS;
                log.line(day, unit, "wall_lowest", low - 273.15, "degC");
                log.line(day, unit, "wall_highest", high - 273.15, "degC");
                log.line(day, unit, "fastest_cooling", fastest, "K/min");
                log.line(day, unit, "heat_to_air", lost / 1e6, "MJ/m2");
                log.line(day, unit, "coke_heat_to_quench", quenched / 1e6, "MJ/m2");
                (low, high) = (f64::MAX, f64::MIN);
                (lost, quenched, fastest) = (0.0, 0.0, 0.0);
            }
            let place = bank.position_at(n, now).unwrap();
            let still = match place.phase {
                DrumPhase::Fill => place.elapsed.0 >= settled_ns,
                DrumPhase::SteamOut => true,
                _ => false,
            };
            if still && !coked {
                let before = wall.stored();
                let brought = wall.settle(coke, FEED_K).unwrap();
                log.closes(wall.stored() - before - brought, before);
            } else if coked && !still {
                // The quench water runs down between coke and steel, so the coke's heat goes to the water.
                let before = wall.stored();
                let taken = wall.cut();
                log.closes(before - taken - wall.stored(), before);
                let cold = coke.thickness_m * heat * 373.0;
                quenched += taken - cold;
            }
            coked = still;
            let before = wall.outer_face_k(air);
            let done = wall.step(step, touching(place.phase, coked), air).unwrap();
            log.closes(done.leftover, wall.stored());
            lost -= done.from_outside;
            let face = wall.outer_face_k(air);
            fastest = fastest.max((before - face) * 60e9 / step.0 as f64);
            (low, high) = (low.min(face), high.max(face));
        }
    }
}

fn main() {
    let parts = std::env::args()
        .nth(1)
        .map_or(1, |arg| arg.parse().unwrap());
    let mut log = Log::default();
    println!("day\tunit\tstate\tvalue\tof");
    preheat(&mut log, parts);
    drums(&mut log, parts);
    catalyst(&mut log, parts);
    println!("{DAYS}\tSITE\tbalances_closed\t{}\tsteps", log.balances);
}
