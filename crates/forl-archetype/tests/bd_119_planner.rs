//! The planner's vectors against the refinery from which they were taken: in the two hours of the table, between them, and with a lever moved (BD-119).
//!
//! numbers: derived (four hours of the refinery)

use forl_archetype::choice::{Built, hour, refusal};
use forl_archetype::planner::{
    Atoms, BLOCKS, CARDS, HOURS, Is, MEREY, Plan, RATES, Seen, Tonnes, basis, plan, tonnes,
};
use forl_archetype::site::{self, refinery};
use forl_flowsheet::network::{Rung, UnitKernel};
use forl_registry::schemas::LeverCredit;
use std::fmt::Write;
use std::sync::OnceLock;

/// An hour of the refinery itself.
fn truth(merey: u32, setting: [u32; 3]) -> Seen {
    static BUILT: OnceLock<Built> = OnceLock::new();
    let built = BUILT.get_or_init(|| Built::for_leona().expect("the usual hour settles"));
    let (basis, site) = built.takes(merey).expect("a mixture within the laws");
    let whole = site::run_in(&basis, hour(setting), &site).map_err(refusal);
    Seen::of(&basis, &whole.expect("the hour settles")).expect("its gas burns")
}

fn weight(held: &Tonnes) -> f64 {
    held.iter().sum()
}

fn atoms(held: &Tonnes) -> Atoms {
    let one = tonnes(&[1; 7]);
    std::array::from_fn(|i| (held[i] / one[i]).round() as i64)
}

fn planned(seen: &Seen) -> Plan {
    plan(&basis(), atoms(&seen.streams["crude"])).unwrap()
}

/// What a unit makes that no other unit takes.
fn leaves(name: &str) -> bool {
    BLOCKS.iter().all(|block| !block.feeds.contains(&name))
}

/// Streams that come of naphtha, whose units have one vector for all crudes.
fn of_naphtha(name: &str) -> bool {
    let fixed = BLOCKS[1..3].iter().flat_map(|block| block.parts);
    fixed.map(|part| part.name).any(|one| one == name)
}

fn written(hours: &[Seen; 2]) -> String {
    let mut text = String::from(
        "# Two hours of FORL's refinery, as its planner has them (src/planner.rs). Metric tons of carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and\n\
         # vanadium in each stream, and then the rates. The second column is the share of Merey in the crude, in thousandths.\n\
         # tests/bd_119_planner.rs holds this table against the refinery and prints it anew where it is old.\n",
    );
    for (merey, hour) in MEREY.iter().zip(hours) {
        let parts = BLOCKS.iter().flat_map(|block| block.parts);
        for name in std::iter::once("crude").chain(parts.map(|part| part.name)) {
            let held = hour.streams[name].map(|one| format!("{one:.9}"));
            writeln!(text, "{name}\t{merey}\t{}", held.join("\t")).unwrap();
        }
        for (name, _) in RATES {
            writeln!(text, "{name}\t{merey}\t{:.9}", hour.rates[name]).unwrap();
        }
    }
    text
}

#[test]
fn the_table_is_what_the_refinery_does() {
    let hours = std::thread::scope(|scope| {
        let runs = MEREY.map(|merey| scope.spawn(move || truth(merey, [1000; 3])));
        runs.map(|run| run.join().unwrap())
    });
    let near = |found: f64, told: f64| (found - told).abs() <= 1e-6 * told.abs() + 2e-9;
    let fresh = hours.iter().zip(HOURS.iter()).all(|(hour, table)| {
        let streams = hour.streams.iter().all(|(name, held)| {
            let told = table.streams.get(name);
            told.is_some_and(|told| held.iter().zip(told).all(|(a, b)| near(*a, *b)))
        });
        let mut rates = hour.rates.iter();
        let same = |(name, rate): (&&str, &f64)| {
            let told = table.rates.get(name);
            told.is_some_and(|told| near(*rate, *told))
        };
        streams && rates.all(same)
    });
    assert!(
        fresh,
        "planner.tsv is old. It has to be:\n{}",
        written(&hours)
    );
}

/// On the crudes of the table every unit gives back what was written down, though each gets its feed from the vector before it.
#[test]
fn both_hours_come_back_through_the_whole_chain() {
    for (at, seen) in HOURS.iter().enumerate() {
        let told = planned(seen);
        for (name, held) in &seen.streams {
            if at == 1 && of_naphtha(name) {
                continue;
            }
            let found = tonnes(&told.streams[name]);
            for (found, held) in found.iter().zip(held) {
                assert!((found - held).abs() < 2e-3, "{name} {found} {held}");
            }
        }
        let treated = ["diesel", "sulfide of the diesel"].map(|name| weight(&seen.streams[name]));
        let taken = treated.iter().sum::<f64>() - weight(&seen.streams["raw diesel"]);
        let found = weight(&tonnes(&[0, 2 * told.taken_up, 0, 0, 0, 0, 0]));
        assert!((found - taken).abs() < 2e-3, "{found} {taken}");
        for (found, name) in told.uses.iter().zip(&RATES[6..]) {
            assert!((found - seen.rates[name.0]).abs() < 1e-3, "{found}");
        }
        // Three molecules of hydrogen come with one of the monoxide, and four with one of the dioxide. The purifier keeps its part.
        let rate = |name: &str| HOURS[0].rates[name];
        let made = 3.0 * rate("methane to monoxide") + 4.0 * rate("methane to dioxide");
        let made = rate("methane") * made / 100.0 * rate("hydrogen kept") / 100.0;
        let found = told.hydrogen_plant as f64 / 1e9;
        assert!((found - made).abs() < 1e-3, "{found} {made}");
    }
}

#[test]
fn every_atom_of_the_crude_leaves_somewhere() {
    let ends = HOURS.each_ref().map(|hour| hour.streams["crude"]);
    let crude = atoms(&std::array::from_fn(|i| (ends[0][i] + ends[1][i]) / 2.0));
    let told = plan(&basis(), crude).unwrap();
    let mut came = crude;
    came[1] += 2 * told.taken_up;
    let mut left = [0; 7];
    for (_, held) in told.streams.iter().filter(|one| leaves(one.0)) {
        for (sum, held) in left.iter_mut().zip(held) {
            *sum += held;
        }
    }
    assert_eq!(left, came);
    // The sulfur plant gets the sulfide of the gas and of the diesel.
    let sulfide = BLOCKS.iter().flat_map(|block| block.parts);
    let sulfide = sulfide.filter(|part| part.is == Is::Sulfide);
    let came: f64 = sulfide
        .map(|part| tonnes(&told.streams[part.name])[2])
        .sum();
    let share = told.sulfur / came * 100.0;
    assert!((share - HOURS[0].rates["sulfide to sulfur"]).abs() < 1e-6);
}

/// Half way between its two hours the planner is off by the bend of each unit, and with Leona's yields alone it would be off by thirty times as much.
#[test]
fn between_the_two_hours_the_planner_is_nearly_right() {
    let seen = truth(100, [1000; 3]);
    let told = planned(&seen);
    let crude = weight(&seen.streams["crude"]);
    let usual = &HOURS[0].streams;
    let mut worst = [0.0_f64; 3];
    for (name, held) in &seen.streams {
        let held = weight(held);
        let lined = weight(&tonnes(&told.streams[name])) - held;
        let fixed = weight(&usual[name]) / weight(&usual["crude"]) * crude - held;
        println!("verdict {name}: {held:.2} t, a planner {lined:+.2}, Leona's yields {fixed:+.2}");
        if of_naphtha(name) {
            worst[2] = worst[2].max((lined / held).abs());
        } else {
            worst[0] = worst[0].max((lined / held).abs());
            worst[1] = worst[1].max((fixed / held).abs());
        }
    }
    let treated = ["diesel", "sulfide of the diesel"].map(|name| weight(&seen.streams[name]));
    let taken = treated.iter().sum::<f64>() - weight(&seen.streams["raw diesel"]);
    let found = weight(&tonnes(&[0, 2 * told.taken_up, 0, 0, 0, 0, 0]));
    println!("verdict hydrogen taken up: {taken:.4} t, a planner {found:.4}");
    for (found, name) in told.uses.iter().zip(&RATES[6..]) {
        println!(
            "verdict {}: {:.2} MW, a planner {found:.2}",
            name.0, seen.rates[name.0]
        );
    }
    let [lined, fixed, naphthas] = worst.map(|off| 100.0 * off);
    println!("verdict worst: {lined:.2} and {fixed:.2} %, of the naphthas {naphthas:.2} %");
    assert!(lined < 1.0 && fixed > 4.0 && naphthas < 5.0, "{worst:?}");
}

/// The crude tower draws 85% of its usual kerosene. No planner's table has that, so it still counts on all of it.
#[test]
fn a_lever_is_not_in_the_table() {
    let seen = truth(0, [850, 1000, 1000]);
    let told = planned(&seen);
    let gap = |name: &str| weight(&tonnes(&told.streams[name])) - weight(&seen.streams[name]);
    for name in ["kerosene", "raw diesel", "vacuum residue", "coke"] {
        println!("verdict {name}: a planner is {:+.2} t off", gap(name));
    }
    let drawn = weight(&HOURS[0].streams["kerosene"]);
    assert!((gap("kerosene") - 0.15 * drawn).abs() < 0.01);
    assert!(gap("vacuum residue") < -5.0);
}

#[test]
fn a_crude_beyond_the_table_has_no_plan() {
    let basis = basis();
    for (hour, change) in [(0, 0.99), (1, 1.01)] {
        let mut crude = HOURS[hour].streams["crude"];
        crude[2] *= change;
        let (code, said) = plan(&basis, atoms(&crude)).expect_err("no such crude in the table");
        assert_eq!(code, Some(106), "{said}");
    }
}

/// A lever on a unit of the planner's can earn what its deeper model knows. The eight families that run by a vector themselves earn nothing by that.
#[test]
fn a_row_says_by_what_its_unit_runs() {
    let rows = refinery::cards().all().iter().map(|card| card.row());
    let (vectors, deeper): (Vec<_>, Vec<_>) =
        rows.partition(|row| row.id.as_str().contains(":l0:"));
    assert!(
        deeper
            .iter()
            .all(|row| row.truth.is_none() && row.credit() == LeverCredit::Full)
    );
    for row in vectors {
        let id = row.id.as_str();
        let of_the_planner = CARDS.contains(&id);
        assert_eq!(row.truth.is_some(), of_the_planner, "{id}");
        let credit = if of_the_planner {
            assert!(["l1", "l2"].contains(&row.truth_rung()), "{id}");
            LeverCredit::Full
        } else {
            assert_eq!(row.truth_rung(), "l0");
            LeverCredit::DecisionOnly
        };
        assert_eq!(row.credit(), credit, "{id}");
    }
    let basis = basis();
    for block in &BLOCKS {
        let feeds = block.feeds.iter().map(|name| &HOURS[0].streams[name]);
        let (sulfur, whole) = feeds.fold((0.0, 0.0), |(s, all), held| {
            (s + held[2], all + weight(held))
        });
        let unit = block.kernel(&basis, 100.0 * sulfur / whole).unwrap();
        assert_eq!(unit.spec().rung, Rung::L0);
        assert_eq!(unit.spec().card.unit_card().id.as_str(), block.card);
    }
}
