//! The three plants of the speed benchmark close exactly, repeat, and make exactly the digests on record (RC-12.1).
#[allow(dead_code)]
#[path = "../examples/plant_scaling.rs"]
mod scaling;

use forl_flowsheet::network::{ElementInventory, StreamInventory};
use forl_world::OperationalState;
use scaling::{Controls, Materials, PlantSize, RELEASES, StandingPlant, fixed_run, hour, hours_tally, tallied};

/// Every distinct digest of the fixed run, as a count and one digest per schema tag. The run begins before the plant is
/// built, so that a digest that is made once and kept is on the list too. A change that only makes the world faster leaves
/// the list alone, with one exception: a digest that is made with every new value comes in addition, also if nobody asks for
/// it, as with the tanks, the farm and the columns of a layout. When a schema or the physics changes on purpose, write the list again with
/// `cargo run --release -p forl-world --example plant_scaling list`, and say in the commit which tags moved and why.
const ON_RECORD: &str = include_str!("rc_12_scaling/digest_list.txt");

/// A balance by plain addition, apart from the audits the world runs on itself.
fn total<'a>(
    m: &Materials,
    stocks: impl IntoIterator<Item = &'a StreamInventory>,
) -> (ElementInventory, i128) {
    let mut sum = ElementInventory::default();
    let mut mass = 0;
    for stock in stocks {
        let elements = stock.elements(&m.layout).unwrap();
        mass += m.weights.mass_fg(&elements).unwrap();
        sum.ash_ug += elements.ash_ug;
        for (total, atoms) in sum.atoms_nmol.iter_mut().zip(elements.atoms_nmol) {
            *total += atoms;
        }
    }
    (sum, mass)
}

fn held<'a>(state: &'a OperationalState<'_>) -> impl Iterator<Item = &'a StreamInventory> {
    let tanks = state.farm().tanks().values().map(|tank| tank.inventory());
    tanks.chain(
        state
            .process()
            .holdups
            .values()
            .flatten()
            .map(|holdup| &holdup.inventory),
    )
}

fn closes_repeats_and_matches(size: PlantSize) {
    let m = size.materials();
    let mut state = size.open(&m);
    let opening: Vec<_> = held(&state).cloned().collect();
    let (crossed, _) = tallied(|| fixed_run(&mut state, &m));
    assert_eq!(
        total(&m, opening.iter().chain(&crossed.inflows)),
        total(&m, held(&state).chain(&crossed.outflows)),
        "{size:?}: atoms, ash and mass"
    );
    let energy = &state.process_sequence().totals().energy;
    assert_eq!(
        (energy.residual_j, energy.cumulative_abs_residual_j),
        (0, 0),
        "{size:?}: energy"
    );

    let mut unwatched = size.open(&m);
    fixed_run(&mut unwatched, &m);
    assert_eq!(
        (state.digest(), state.head()),
        (unwatched.digest(), unwatched.head()),
        "{size:?}: counting changed the run"
    );

    let made = scaling::digest_list(size);
    let prefix = format!("{} ", size.name());
    let expected: Vec<_> = ON_RECORD
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .collect();
    let moved: Vec<_> = made
        .lines()
        .filter(|line| !expected.contains(line))
        .chain(
            expected
                .iter()
                .copied()
                .filter(|line| !made.lines().any(|now| now == *line)),
        )
        .collect();
    assert!(
        moved.is_empty() && !expected.is_empty(),
        "these rows of the digest list moved:\n{}",
        moved.join("\n")
    );
}

#[test]
fn small_plant_closes_and_makes_the_digests_on_record() {
    closes_repeats_and_matches(PlantSize::Small);
}

#[test]
fn middle_plant_closes_and_makes_the_digests_on_record() {
    closes_repeats_and_matches(PlantSize::Middle);
}

#[test]
fn large_plant_closes_and_makes_the_digests_on_record() {
    closes_repeats_and_matches(PlantSize::Large);
}

/// What 20 hours digest at the start and at the end of a year, one line for each: size, releases, digests, bytes, and why it is that much.
const COST_ON_RECORD: &str = include_str!("rc_12_scaling/hour_cost.txt");

/// The digest list above holds distinct digests, so it cannot see one that is made twice, nor a longer record behind the same count. This does.
/// It does not depend on the host. The nightly run times the hours, which does (RC-18).
#[test]
fn an_hour_digests_as_much_as_is_on_record_and_the_record_says_why() {
    let rows: Vec<Vec<&str>> = COST_ON_RECORD.lines().filter(|line| !line.starts_with('#')).map(|line| line.splitn(5, ' ').collect()).collect();
    let mut now = Vec::new();
    for size in PlantSize::ALL {
        for releases in RELEASES {
            let tally = hours_tally(size, releases, 20);
            now.push([size.name().to_owned(), releases.to_string(), tally.sum(|t| t.made).to_string(), tally.sum(|t| t.bytes).to_string()]);
        }
    }
    let record: Vec<_> = rows.iter().map(|row| &row[..row.len().min(4)]).collect();
    let said: Vec<_> = now.iter().map(|row| row.join(" ")).collect();
    assert_eq!(record, now, "write the rows that moved again, each with the reason at its end:\n{}", said.join("\n"));
    assert!(rows.iter().all(|row| row.get(4).is_some_and(|why| why.split_whitespace().count() > 2)), "a row does not say why");
}

/// Four tanks change in an hour, and only they are digested. Fifty-six more that stand idle add nothing (RC-18.3).
#[test]
fn an_idle_tank_is_not_digested_again() {
    for size in [PlantSize::Small, PlantSize::Middle, PlantSize::Large] {
        let m = size.materials();
        let mut state = size.open(&m);
        let plant = StandingPlant::new(&m, Controls::default());
        hour(&mut state, &plant).unwrap();
        let before: Vec<_> = state.farm().tanks().values().cloned().collect();
        let (settled, tally) = tallied(|| hour(&mut state, &plant));
        settled.unwrap();
        let changed = before.iter().zip(state.farm().tanks().values()).filter(|(old, new)| old != new).count();
        let made = |tag| tally.by_tag.get(tag).map_or(0, |of| of.made);
        assert_eq!(changed, 4, "{size:?}");
        assert_eq!(made("forl.tankage.tank-state.provisional.v3"), 4, "{size:?}");
        assert_eq!(made("forl.tankage.farm-state.provisional.v3"), 4, "{size:?}: one after each move");
    }
}

/// What is digested with the materials is not digested again in the whole fixed run: not the atomic weights, the formulas, the
/// layout and the converter's data, and none of the names of the layout's columns. Nor does an hour digest the plant's kernels or
/// a tank's specification again (RC-18.1, RC-18.3).
#[test]
fn a_constant_is_digested_once() {
    for size in [PlantSize::Small, PlantSize::Middle, PlantSize::Large] {
        let (m, first) = tallied(|| size.materials());
        assert_eq!(first.by_tag.len(), 6, "{size:?}: {:?}", first.by_tag.keys());
        let (_, run) = tallied(|| fixed_run(&mut size.open(&m), &m));
        for (tag, made) in &first.by_tag {
            let again = run.by_tag.get(tag).map_or(0, |of| made.distinct.intersection(&of.distinct).count());
            assert_eq!(again, 0, "{size:?}: {tag}");
        }
        let mut state = size.open(&m);
        let plant = StandingPlant::new(&m, Controls::default());
        let (settled, tally) = tallied(|| hour(&mut state, &plant));
        settled.unwrap();
        for tag in ["forl.flowsheet.kernels.provisional.v1", "forl.tankage.specification.provisional.v1"] {
            assert!(tally.by_tag.get(tag).is_none_or(|of| of.made == 0), "{size:?}: {tag}");
        }
    }
}

#[test]
fn a_probe_ends_with_the_work_it_watched() {
    use forl_types::{Digest32, probe_digests};
    use std::{cell::Cell, rc::Rc};
    let seen = Rc::new(Cell::new((0, 0)));
    let sink = Rc::clone(&seen);
    let watched = move |record: forl_types::HashedRecord<'_>| {
        let (made, verified) = sink.get();
        sink.set(if record.verification {
            (made, verified + 1)
        } else {
            (made + 1, verified)
        });
        // A probe may hash too; its own digests are not reported to it.
        Digest32::of_content(record.canonical);
    };
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        probe_digests(watched, || {
            let digest = Digest32::of("probe", b"one");
            digest.verify("probe", b"one").unwrap();
            Digest32::of_content(b"two");
            panic!("work failed");
        })
    }));
    assert!(failed.is_err());
    Digest32::of("probe", b"after");
    assert_eq!(seen.get(), (2, 1));
}
