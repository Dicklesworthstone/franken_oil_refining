//! BD-056: a month may tell its manager that the refinery cannot run like this. It may not say so of an hour in which FORL itself lost
//! matter or energy, because the manager would be scored by a defect.

use forl_archetype::site::refinery::{ExampleError, id};
use forl_arena::month::hours::{Answer, Hour, Works};
use forl_balance::closure::AuditError;
use forl_balance::molecular_balance::MolecularAuditError;
use forl_balance::unit_step::UnitStepError;
use forl_flowsheet::RunError;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{InventoryError, Stop};

fn answer(error: RunError<ExampleError>) -> Answer {
    Works::answer(Err::<Hour, _>(error))
}

fn lost() -> AuditError {
    AuditError::ElementResidual {
        atomic_number: 16,
        nmol: 1000,
    }
}

#[test]
fn what_a_unit_cannot_do_is_told_to_the_manager() {
    let hot = ModelError::OutsideRange {
        variable: "bed temperature",
        value: 700.0,
        supported: [600.0, 690.0],
    };
    let unit = id("HYDROTREATER");
    let source = ExampleError::Model(hot);
    let words = answer(RunError::Kernel { unit, source }).unwrap_err();
    assert!(words.contains("bed temperature rises above 690"), "{words}");
    let passes = RunError::Nonconverged {
        passes: 40,
        unmatched: vec![],
    };
    assert!(answer(passes).is_err());
}

#[test]
fn a_fault_names_its_law_and_its_unit() {
    let unit = || id("HYDROTREATER");
    let found = |error: RunError<ExampleError>| {
        let fault = error.integrity_fault();
        fault.map(|fault| (fault.code(), fault.unit().cloned()))
    };
    let weightless = RunError::Inventory {
        unit: unit(),
        source: InventoryError::MissingWeight(16),
    };
    assert_eq!(found(weightless), Some((101, Some(unit()))));
    let ghost = RunError::EmptyMaterialEnergy {
        unit: unit(),
        role: "outlet",
        joules: 7,
    };
    assert_eq!(found(ghost), Some((103, Some(unit()))));
    assert_eq!(found(RunError::SiteMaterial(lost())), Some((102, None)));
    assert_eq!(found(RunError::Stopped(Stop::Budget)), None);
}

#[test]
#[should_panic(expected = "HYDROTREATER-1 (FORL-REF-102)")]
fn a_unit_that_loses_sulfur_ends_the_month() {
    let unit = id("HYDROTREATER");
    let source = UnitStepError::Molecular(MolecularAuditError::Material(lost()));
    let _ = answer(RunError::UnitAudit { unit, source });
}

#[test]
#[should_panic(expected = "the site (FORL-REF-102)")]
fn so_does_a_site_that_loses_it() {
    let _ = answer(RunError::SiteMaterial(lost()));
}
