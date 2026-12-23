//! The three plants of the speed benchmark close exactly, repeat, and make exactly the digests on record (RC-12.1).
#[allow(dead_code)]
#[path = "../examples/plant_scaling.rs"]
mod scaling;

use forl_flowsheet::network::{ElementInventory, StreamInventory};
use forl_world::OperationalState;
use scaling::{Materials, PlantSize, fixed_run, tallied};

/// Every distinct digest of the fixed run, as a count and one digest per schema tag. A change that only makes the world
/// faster leaves it alone, unless it remembers a digest from before the run, as the atomic weights do. The balances still
/// hold that digest. When a schema or the physics changes on purpose, write it again with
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
