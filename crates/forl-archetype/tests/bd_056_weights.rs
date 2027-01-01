//! BD-056: `registries/atomic_weights.toml` gives the mass that the plan works out, and the invented refinery weighs with the same table.
//!
//! numbers: published (registries/atomic_weights.toml, plan §14.5)

use forl_archetype::site;
use forl_flowsheet::network::AtomicWeights;
use forl_registry::schemas::AtomicWeightTable;
use forl_registry::{Milestone, hydrate};

const TABLE: &[u8] = include_bytes!("../../../registries/atomic_weights.toml");

fn table() -> Vec<(u8, i64)> {
    let rows = hydrate::<AtomicWeightTable>(Milestone::M0, TABLE);
    rows.unwrap().pg_per_umol()
}

/// The plan's worked bin (§14.5): what boils between 305 and 310 °C in an hour of diesel, to the last picogram.
#[test]
fn the_worked_bin_weighs_what_the_plan_says() {
    let umol = [
        (6, 403_170_347_321),
        (1, 703_890_596_166),
        (16, 2_283_227_217),
        (7, 401_998_257),
    ];
    let table = table();
    let weight = |z| table.iter().find(|row| row.0 == z).unwrap().1;
    let mass = umol.map(|(z, n): (u8, i128)| n * i128::from(weight(z)));
    assert_eq!(mass.iter().sum::<i128>(), 5_630_789_583_334_908_040);
}

/// Each weight of the refinery is the registry's, except for hydrogen's: 1.008, as the edition has it, and not LC-1's 1.00794. With LC-1's
/// every recorded mass would move, by up to 60 parts in a million of its hydrogen. So that is a new basis revision and no correction.
#[test]
fn the_refinery_weighs_with_the_same_table_except_for_hydrogen() {
    let basis = site::basis();
    let of = |hydrogen| {
        let of_the_oils = |row: &(u8, i64)| [1, 6, 7, 8, 16, 23, 28].contains(&row.0);
        let mut rows: Vec<_> = table().into_iter().filter(of_the_oils).collect();
        assert_eq!(rows[0], (1, 1_007_940));
        rows[0].1 = hydrogen;
        let weights = AtomicWeights::new(basis.weights.revision(), &rows);
        weights.unwrap().digest()
    };
    assert_eq!(of(1_008_000), basis.weights.digest());
    assert_ne!(of(1_007_940), basis.weights.digest());
}
