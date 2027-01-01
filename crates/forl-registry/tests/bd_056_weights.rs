//! BD-056: a weight that nobody pinned is refused when the table is loaded, and not when somebody weighs with it.

use forl_registry::schemas::{AtomicWeightRows, AtomicWeightTable};
use forl_registry::{Milestone, REGISTRY_LOAD_REJECTED, RegistryError, hydrate};

const TABLE: &str = include_str!("../../../registries/atomic_weights.toml");

fn load(text: &str) -> Result<AtomicWeightRows, RegistryError> {
    hydrate::<AtomicWeightTable>(Milestone::M0, text.as_bytes())
}

#[test]
fn one_edition_weighs_every_element_that_lc1_does_not_pin() {
    let table = load(TABLE).unwrap();
    assert!(table.edition.contains("2021"), "{}", table.edition);
    let of_lc1 = |lc1| {
        let rows = table.elements.iter().filter(|e| e.pinned_by_lc1 == lc1);
        rows.map(|e| (e.symbol, e.pg_per_umol)).collect::<Vec<_>>()
    };
    assert_eq!(of_lc1(true), [("H", 1_007_940), ("S", 32_060_000)]);
    let of_the_edition = [
        ("C", 12_011_000),
        ("N", 14_007_000),
        ("O", 15_999_000),
        ("Na", 22_990_000),
        ("Mg", 24_305_000),
        ("Cl", 35_450_000),
        ("Ca", 40_078_000),
        ("V", 50_942_000),
        ("Ni", 58_693_000),
    ];
    assert_eq!(of_lc1(false), of_the_edition);
}

#[test]
fn a_weight_that_nobody_pinned_is_refused_at_load() {
    let oxygen = "[[element]]\nz = 8\nsymbol = \"O\"\nweight = \"15.999\"\nfrom = \"edition\"\n";
    let edition = TABLE
        .lines()
        .find(|line| line.starts_with("edition = "))
        .unwrap();
    for (old, new, lint, row) in [
        // An element without a row, without a weight, and a table that does not say where it is from.
        (oxygen, "", "atomic_weights/unpinned", "O"),
        ("weight = \"15.999\"\n", "", "registry/missing-field", "O"),
        (edition, "", "registry/missing-field", "-"),
        // The pins of LC-1 are no matter of the edition.
        ("\"1.00794\"", "\"1.0080\"", "atomic_weights/lc-1", "H"),
        ("\"32.06\"", "\"32.065\"", "atomic_weights/lc-1", "S"),
        (
            "\"12.011\"\nfrom = \"edition\"",
            "\"12.011\"\nfrom = \"LC-1\"",
            "atomic_weights/lc-1",
            "C",
        ),
        // Seven decimals are no whole picograms. Neither is a number of another kind.
        ("\"58.693\"", "\"58.6934001\"", "atomic_weights/exact", "Ni"),
        ("\"58.693\"", "\"-8.693\"", "atomic_weights/exact", "Ni"),
        ("\"58.693\"", "\"0.0\"", "atomic_weights/exact", "Ni"),
        ("\"58.693\"", "\"58\"", "atomic_weights/exact", "Ni"),
        ("z = 23", "z = 28", "atomic_weights/element", "V"),
        ("z = 17", "z = 273", "atomic_weights/element", "Cl"),
        (
            oxygen,
            &format!("{oxygen}{oxygen}"),
            "atomic_weights/element",
            "O",
        ),
    ] {
        assert_eq!(TABLE.matches(old).count(), 1, "{old}");
        let error = load(&TABLE.replace(old, new)).unwrap_err();
        assert_eq!((error.lint_id(), error.row.as_str()), (lint, row), "{new}");
        let refusal = error.refusal().unwrap().unwrap();
        assert_eq!((refusal.code().value(), refusal.exit().value()), (902, 5));
        assert_eq!(refusal.subcase(), Some(REGISTRY_LOAD_REJECTED), "{new}");
    }
}
