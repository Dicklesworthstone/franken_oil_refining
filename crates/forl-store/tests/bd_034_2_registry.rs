//! BD-034.2, registry file loading: the S1 side of forl-registry's bytes-in parsers.
//!
//! Inputs: the live `registries/` directory, and `tests/fixtures/bd_034_2/` (a directory holding only a planted
//! `premise_attribution.toml`, BD-032's `planted_premise_unpadded_id.toml`; and one holding BD-032's honest tenant
//! rows). Nothing is written.

use forl_registry::schemas::{OwnerRulings, Tenants};
use forl_registry::{Milestone, RegistrySchema};
use forl_store::{
    RegistryLoad, RegistryLoadError, installed_phase, load_all, load_named, load_registry,
    read_registry_file,
};
use forl_types::Digest32;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn registries() -> PathBuf {
    repo().join("registries")
}

fn fixtures(sub: &str) -> PathBuf {
    repo().join("tests/fixtures/bd_034_2").join(sub)
}

#[test]
fn every_live_registry_loads_through_the_store() {
    let dir = registries();
    let installed = installed_phase(&dir).expect("milestones.toml");
    assert_eq!(installed, Milestone::Wk0);
    let mut loaded = 0;
    for (name, outcome) in load_all(&dir, installed) {
        let schema = forl_registry::schema(name).expect("a schema");
        match outcome.unwrap_or_else(|e| panic!("{name}: {e}")) {
            RegistryLoad::Loaded(l) => {
                let bytes = std::fs::read(&l.path).expect("the file the loader read");
                assert_eq!(l.content, Digest32::of_content(&bytes), "{name}");
                assert_eq!(l.rows, (schema.check)(&bytes).expect("parses"), "{name}");
                assert_eq!(l.path, dir.join(format!("{name}.toml")));
                loaded += 1;
            }
            RegistryLoad::NotInstalled { phase, .. } => {
                assert!(
                    !phase.reached(installed),
                    "{name} is installed at {installed:?}"
                );
                assert!(
                    matches!(
                        name,
                        "tenants"
                            | "decision_classes"
                            | "human_acts"
                            | "oracles"
                            | "calendars"
                            | "atomic_weights"
                            | "priority"
                            | "lifts"
                            | "test_methods"
                            | "unit_cards"
                            | "units"
                    ),
                    "only the M2-PILOT tenant rows, the M1 registries of BD-111, BD-176.1 and BD-354 and the M0 registries of BD-043, BD-056, BD-060, BD-079 and BD-093 wait at WK0, not {name}"
                );
            }
        }
    }
    assert_eq!(loaded, forl_registry::SCHEMAS.len() - 11);
}

#[test]
fn a_typed_load_returns_the_typed_rows() {
    let RegistryLoad::Loaded(l) =
        load_registry::<OwnerRulings>(&registries(), Milestone::Wk0).expect("owner_rulings")
    else {
        panic!("owner_rulings is a WK0 registry")
    };
    assert_eq!(l.name, OwnerRulings::NAME);
    assert_eq!(l.rows.rulings.len(), 27);
    assert!(l.rows.durable_output_blockers().count() > 0);
}

#[test]
fn a_parser_rejection_is_relayed_as_902_with_file_row_and_lint_id() {
    let dir = fixtures("rejected");
    let err = load_named(&dir, "premise_attribution", Milestone::Wk0).expect_err("planted");
    let RegistryLoadError::Rejected { path, error } = &err else {
        panic!("{err}")
    };
    assert_eq!(*path, dir.join("premise_attribution.toml"));
    // The same parse `xtask lint registries` runs: the same lint id and row.
    let bytes = std::fs::read(path).expect("fixture");
    let direct =
        forl_registry::load("premise_attribution", Milestone::Wk0, &bytes).expect_err("planted");
    assert_eq!(
        (error.lint_id(), &error.row),
        (direct.lint_id(), &direct.row)
    );
    assert_eq!(error.lint_id(), "registry/bad-id");

    let r = err.to_refusal().expect("a registered refusal");
    assert_eq!(r.code().value(), 902);
    assert_eq!(r.subcase(), Some("registry_load_rejected"));
    assert_eq!(r.exit().value(), 5);
    assert_eq!(r.raised_by(), "forl-registry", "relayed, not re-raised");
    for part in ["premise_attribution.toml", "row ", "registry/bad-id"] {
        assert!(r.what().contains(part), "{part} in {}", r.what());
    }
    // The typed entry point relays the same rejection.
    let typed = load_registry::<forl_registry::schemas::PremiseAttribution>(&dir, Milestone::Wk0)
        .expect_err("planted");
    assert_eq!(typed.to_string(), err.to_string());
}

#[test]
fn a_missing_file_is_506_raised_by_the_store() {
    let dir = fixtures("rejected");
    let err = load_named(&dir, "aliases", Milestone::Wk0).expect_err("no aliases.toml there");
    let RegistryLoadError::Unreadable { name, path, source } = &err else {
        panic!("{err}")
    };
    assert_eq!(
        (name.as_str(), path),
        ("aliases", &dir.join("aliases.toml"))
    );
    assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
    let r = err.to_refusal().expect("a registered refusal");
    assert_eq!(r.code().value(), 506);
    assert_eq!(r.key(), "input_missing_or_unreadable");
    assert_eq!(r.subcase(), None);
    assert_eq!(r.exit().value(), 5);
    assert_eq!(r.raised_by(), "forl-store");
    assert!(r.what().contains("aliases"), "{}", r.what());
}

#[test]
fn an_explicit_path_reads_through_the_same_506() {
    // `xtask lint registries --file NAME=PATH` reads through this function, so a missing file there is the same
    // refusal the directory loader raises.
    let dir = fixtures("rejected");
    let direct = read_registry_file("aliases", &dir.join("aliases.toml"))
        .expect_err("no aliases.toml there");
    let loaded = load_named(&dir, "aliases", Milestone::Wk0).expect_err("no aliases.toml there");
    assert_eq!(
        direct.to_refusal().expect("a registered refusal"),
        loaded.to_refusal().expect("a registered refusal")
    );
    let live = registries().join("aliases.toml");
    assert_eq!(
        read_registry_file("aliases", &live).expect("the live aliases.toml"),
        std::fs::read(&live).expect("the live aliases.toml")
    );
}

#[test]
fn a_registry_not_installed_is_never_opened() {
    // No tenants.toml exists here. At WK0 the M2-PILOT registry is NotInstalled, not 506: the file is not opened.
    let dir = fixtures("rejected");
    assert_eq!(
        load_registry::<Tenants>(&dir, Milestone::Wk0).expect("not a refusal"),
        RegistryLoad::NotInstalled {
            name: "tenants",
            phase: Milestone::M2Pilot,
            installed: Milestone::Wk0,
        }
    );
    for installed in [Milestone::M1, Milestone::M2Public] {
        assert!(matches!(
            load_named(&dir, "tenants", installed),
            Ok(RegistryLoad::NotInstalled { .. })
        ));
    }
    // Once installed, the same directory's missing file is a 506.
    assert!(matches!(
        load_registry::<Tenants>(&dir, Milestone::M2Pilot),
        Err(RegistryLoadError::Unreadable { .. })
    ));
    // And a present file loads its typed rows.
    let RegistryLoad::Loaded(l) =
        load_registry::<Tenants>(&fixtures("tenants"), Milestone::M3).expect("honest rows")
    else {
        panic!("tenants is installed at M3")
    };
    // Three distinct (tenant, region) rows.
    assert_eq!(Tenants::count(&l.rows), 3);
}

#[test]
fn an_unknown_registry_name_is_rejected_without_reading() {
    let err = load_named(&fixtures("rejected"), "no_such_registry", Milestone::Wk0)
        .expect_err("no schema");
    assert!(matches!(err, RegistryLoadError::Rejected { .. }), "{err}");
    assert_eq!(err.to_refusal().expect("registered").code().value(), 902);
}
