//! Composed numerical closure is independent of individual card accuracy bands.
use forl_balance::energy::{EnergyCard, EnergyStep};
use forl_balance::plant_energy::{
    EnergyBoundary, EnergyLink, EnergyPort, PlantEnergyBudget, PlantEnergyError,
    PlantEnergyReceipt, PlantEnergyStep, PlantEnergyUnit, PlantPortRole, audit_plant_energy,
};
use forl_stream::energy::{
    EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort, StoredEnergyPort,
};
use forl_types::{Digest32, SimTimeNs, UnitCardId, UnitCardRef, UnitId};

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("test.energy", b"formation-v1"))
}

fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("test/{name}-1")).unwrap()
}

fn port(name: &str, index: usize) -> EnergyPort {
    EnergyPort {
        unit: id(name),
        index,
    }
}

fn link(from: &str, to: &str) -> EnergyLink {
    EnergyLink {
        outlet: port(from, 0),
        inlet: port(to, 0),
    }
}

fn budget(max_abs_residual_j: i128, max_cumulative_abs_residual_j: i128) -> PlantEnergyBudget {
    PlantEnergyBudget {
        max_abs_residual_j,
        max_cumulative_abs_residual_j,
    }
}

#[derive(Clone)]
struct Reading(EnthalpyReferenceId, i64);

impl FlowEnthalpyPort for Reading {
    fn flow_enthalpy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        if reference == self.0 {
            Ok(self.1)
        } else {
            Err(EnergyReferenceMismatch {
                expected: reference,
                actual: self.0,
            })
        }
    }
}

impl StoredEnergyPort for Reading {
    fn stored_energy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        self.flow_enthalpy_on(reference)
    }
}

struct FixtureUnit {
    id: UnitId,
    card: EnergyCard,
    inlets: Vec<Reading>,
    outlets: Vec<Reading>,
    sinks: Vec<Reading>,
    opening: Vec<Reading>,
    closing: Vec<Reading>,
    heat: i64,
    work: i64,
}

fn card(reference: EnthalpyReferenceId, tolerance: i64) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:test:l1:energy@0.1.0").unwrap(),
            digest: Digest32::of("test.card", b"energy"),
        },
        reference,
        tolerance,
    )
    .unwrap()
}

fn unit(name: &str, inlet: i64, outlet: i64, heat: i64, tolerance: i64) -> FixtureUnit {
    FixtureUnit {
        id: id(name),
        card: card(reference(), tolerance),
        inlets: vec![Reading(reference(), inlet)],
        outlets: vec![Reading(reference(), outlet)],
        sinks: Vec::new(),
        opening: Vec::new(),
        closing: Vec::new(),
        heat,
        work: 0,
    }
}

struct PortLists<'a> {
    inlets: Vec<&'a dyn FlowEnthalpyPort>,
    outlets: Vec<&'a dyn FlowEnthalpyPort>,
    sinks: Vec<&'a dyn FlowEnthalpyPort>,
    opening: Vec<&'a dyn StoredEnergyPort>,
    closing: Vec<&'a dyn StoredEnergyPort>,
}

fn audit(
    expected: &[UnitId],
    fixtures: &[FixtureUnit],
    links: &[EnergyLink],
    boundary: EnergyBoundary<'_>,
    budget: PlantEnergyBudget,
) -> Result<PlantEnergyReceipt, PlantEnergyError> {
    let ports: Vec<_> = fixtures
        .iter()
        .map(|f| PortLists {
            inlets: f
                .inlets
                .iter()
                .map(|p| p as &dyn FlowEnthalpyPort)
                .collect(),
            outlets: f
                .outlets
                .iter()
                .map(|p| p as &dyn FlowEnthalpyPort)
                .collect(),
            sinks: f.sinks.iter().map(|p| p as &dyn FlowEnthalpyPort).collect(),
            opening: f
                .opening
                .iter()
                .map(|p| p as &dyn StoredEnergyPort)
                .collect(),
            closing: f
                .closing
                .iter()
                .map(|p| p as &dyn StoredEnergyPort)
                .collect(),
        })
        .collect();
    let units: Vec<_> = fixtures
        .iter()
        .zip(&ports)
        .map(|(f, p)| PlantEnergyUnit {
            unit: &f.id,
            card: &f.card,
            energy: EnergyStep {
                inlets: &p.inlets,
                outlets: &p.outlets,
                sinks: &p.sinks,
                opening_holdup: &p.opening,
                closing_holdup: &p.closing,
                heat_into_unit_j: f.heat,
                shaft_work_by_unit_j: f.work,
            },
        })
        .collect();
    audit_plant_energy(PlantEnergyStep {
        step: SimTimeNs(3600),
        reference: reference(),
        expected_units: expected,
        units: &units,
        links,
        boundary,
        budget,
    })
}

#[test]
fn individually_accepted_reaction_pair_cannot_create_28_kj_in_a_closed_loop() {
    // The common state change is -100 kJ and then +100 kJ. Both erroneous
    // duties pass their 15 kJ card bands, but the loop exports 28 kJ for free.
    let units = [
        unit("A", 0, -100_000, -114_000, 15_000),
        unit("B", -100_000, 0, 86_000, 15_000),
    ];
    let result = audit(
        &[id("A"), id("B")],
        &units,
        &[link("A", "B"), link("B", "A")],
        EnergyBoundary::default(),
        budget(1, 2),
    );
    assert_eq!(result.as_ref().unwrap_err().refusal_code(), Some(103));
    assert!(matches!(
        result,
        Err(PlantEnergyError::OutsideBudget {
            residual_j: -28_000,
            cumulative_abs_residual_j: 28_000,
            ..
        })
    ));
}

#[test]
fn consistent_reverse_pair_closes_on_the_common_formation_reference() {
    let units = [
        unit("A", 0, -105_000, -105_000, 15_000),
        unit("B", -105_000, 0, 105_000, 15_000),
    ];
    let receipt = audit(
        &[id("A"), id("B")],
        &units,
        &[link("A", "B"), link("B", "A")],
        EnergyBoundary::default(),
        budget(0, 0),
    )
    .unwrap();
    assert_eq!(receipt.heat_into_plant_j, 0);
    assert_eq!(receipt.residual_j, 0);
    assert_eq!(receipt.cumulative_abs_residual_j, 0);
    assert_eq!(receipt.units.len(), 2);
}

#[test]
fn opposite_errors_do_not_cancel_the_cumulative_budget() {
    let units = [unit("A", 0, 0, 5, 10), unit("B", 0, 0, -5, 10)];
    let links = [link("A", "B"), link("B", "A")];
    let result = audit(
        &[id("A"), id("B")],
        &units,
        &links,
        EnergyBoundary::default(),
        budget(0, 9),
    );
    assert!(matches!(
        result,
        Err(PlantEnergyError::OutsideBudget {
            residual_j: 0,
            cumulative_abs_residual_j: 10,
            ..
        })
    ));
    let receipt = audit(
        &[id("A"), id("B")],
        &units,
        &links,
        EnergyBoundary::default(),
        budget(0, 10),
    )
    .unwrap();
    assert_eq!(receipt.cumulative_abs_residual_j, 10);
}

#[test]
fn mixed_port_and_card_references_refuse_924() {
    let other = EnthalpyReferenceId(Digest32::of("test.energy", b"untransformed-if97"));
    let mut units = [unit("A", 0, 0, 0, 0)];
    units[0].inlets[0].0 = other;
    let error = audit(
        &[id("A")],
        &units,
        &[link("A", "A")],
        EnergyBoundary::default(),
        budget(0, 0),
    )
    .unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    units[0].inlets[0].0 = reference();
    units[0].card = card(other, 0);
    let error = audit(
        &[id("A")],
        &units,
        &[link("A", "A")],
        EnergyBoundary::default(),
        budget(0, 0),
    )
    .unwrap_err();
    assert!(matches!(error, PlantEnergyError::Reference { .. }));
    assert_eq!(error.refusal_code(), Some(924));
}

#[test]
fn connected_ports_must_match_even_when_each_unit_individually_closes() {
    let units = [unit("A", 0, 10, 10, 0), unit("B", 11, 0, -11, 0)];
    let error = audit(
        &[id("A"), id("B")],
        &units,
        &[link("A", "B"), link("B", "A")],
        EnergyBoundary::default(),
        budget(100, 100),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        PlantEnergyError::ConnectionMismatch {
            outlet_j: 10,
            inlet_j: 11,
            ..
        }
    ));
    assert_eq!(error.refusal_code(), Some(103));
}

#[test]
fn trusted_scope_rejects_missing_duplicate_and_unexpected_units() {
    let a = unit("A", 0, 0, 0, 0);
    let result = audit(
        &[id("A"), id("B")],
        &[a],
        &[],
        EnergyBoundary::default(),
        budget(0, 0),
    );
    assert_eq!(result.unwrap_err(), PlantEnergyError::MissingUnit(id("B")));
    let result = audit(
        &[id("A"), id("A")],
        &[],
        &[],
        EnergyBoundary::default(),
        budget(0, 0),
    );
    assert_eq!(
        result.unwrap_err(),
        PlantEnergyError::DuplicateExpectedUnit(id("A"))
    );
    let result = audit(
        &[id("A")],
        &[unit("A", 0, 0, 0, 0), unit("A", 0, 0, 0, 0)],
        &[],
        EnergyBoundary::default(),
        budget(0, 0),
    );
    assert_eq!(
        result.unwrap_err(),
        PlantEnergyError::DuplicateUnit(id("A"))
    );
    let result = audit(
        &[],
        &[unit("A", 0, 0, 0, 0)],
        &[],
        EnergyBoundary::default(),
        budget(0, 0),
    );
    assert_eq!(
        result.unwrap_err(),
        PlantEnergyError::UnexpectedUnit(id("A"))
    );
}

#[test]
fn no_port_can_be_lost_reused_or_invented() {
    let units = [unit("A", 0, 0, 0, 0)];
    let error = audit(
        &[id("A")],
        &units,
        &[],
        EnergyBoundary::default(),
        budget(0, 0),
    )
    .unwrap_err();
    assert_eq!(
        error,
        PlantEnergyError::UnaccountedPort {
            role: PlantPortRole::Inlet,
            port: port("A", 0),
        }
    );
    let error = audit(
        &[id("A")],
        &units,
        &[link("A", "A"), link("A", "A")],
        EnergyBoundary::default(),
        budget(0, 0),
    )
    .unwrap_err();
    assert!(matches!(error, PlantEnergyError::ReusedPort { .. }));
    let error = audit(
        &[id("A")],
        &units,
        &[link("A", "A")],
        EnergyBoundary {
            inlets: &[port("A", 0)],
            ..EnergyBoundary::default()
        },
        budget(0, 0),
    )
    .unwrap_err();
    assert!(matches!(error, PlantEnergyError::ReusedPort { .. }));
    let error = audit(
        &[id("A")],
        &units,
        &[],
        EnergyBoundary {
            inlets: &[port("A", 1)],
            ..EnergyBoundary::default()
        },
        budget(0, 0),
    )
    .unwrap_err();
    assert!(matches!(error, PlantEnergyError::UnknownPort { .. }));
}

#[test]
fn external_boundary_includes_sinks_heat_work_and_stored_internal_energy() {
    let mut a = unit("A", 100, 80, 10, 0);
    a.sinks = vec![Reading(reference(), 5)];
    a.opening = vec![Reading(reference(), 30)];
    a.closing = vec![Reading(reference(), 50)];
    a.work = 5;
    let units = [a];
    // The boundary is retained independently; missing sinks are never inferred.
    let inlets = [port("A", 0)];
    let outlets = [port("A", 0)];
    let sinks = [port("A", 0)];
    let error = audit(
        &[id("A")],
        &units,
        &[],
        EnergyBoundary {
            inlets: &inlets,
            outlets: &outlets,
            sinks: &[],
        },
        budget(0, 0),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        PlantEnergyError::UnaccountedPort {
            role: PlantPortRole::Sink,
            ..
        }
    ));
    let receipt = audit(
        &[id("A")],
        &units,
        &[],
        EnergyBoundary {
            inlets: &inlets,
            outlets: &outlets,
            sinks: &sinks,
        },
        budget(0, 0),
    )
    .unwrap();
    assert_eq!(
        (
            receipt.boundary_inlet_j,
            receipt.boundary_outlet_j,
            receipt.boundary_sink_j
        ),
        (100, 80, 5),
    );
    assert_eq!(
        (receipt.opening_holdup_j, receipt.closing_holdup_j),
        (30, 50)
    );
    assert_eq!(
        (receipt.heat_into_plant_j, receipt.shaft_work_by_plant_j),
        (10, 5)
    );
    assert_eq!(receipt.residual_j, 0);
}

#[test]
fn insertion_order_does_not_change_the_canonical_receipt() {
    let mut units = [unit("A", 0, -105, -105, 0), unit("B", -105, 0, 105, 0)];
    let first = audit(
        &[id("A"), id("B")],
        &units,
        &[link("A", "B"), link("B", "A")],
        EnergyBoundary::default(),
        budget(0, 0),
    )
    .unwrap();
    units.reverse();
    let second = audit(
        &[id("B"), id("A")],
        &units,
        &[link("B", "A"), link("A", "B")],
        EnergyBoundary::default(),
        budget(0, 0),
    )
    .unwrap();
    assert_eq!(first, second);
    let changed_budget = audit(
        &[id("A"), id("B")],
        &units,
        &[link("A", "B"), link("B", "A")],
        EnergyBoundary::default(),
        budget(1, 1),
    )
    .unwrap();
    assert_ne!(first.digest, changed_budget.digest);
}

#[test]
fn empty_plant_is_explicit_and_negative_budgets_are_rejected() {
    let receipt = audit(&[], &[], &[], EnergyBoundary::default(), budget(0, 0)).unwrap();
    assert_eq!(receipt.residual_j, 0);
    assert!(receipt.units.is_empty());
    assert_eq!(
        audit(&[], &[], &[], EnergyBoundary::default(), budget(-1, 0)).unwrap_err(),
        PlantEnergyError::InvalidBudget,
    );
    assert_eq!(
        audit(&[], &[], &[], EnergyBoundary::default(), budget(0, -1)).unwrap_err(),
        PlantEnergyError::InvalidBudget,
    );
}

#[test]
fn plant_budget_does_not_override_failed_individual_unit_audit() {
    let units = [unit("A", 0, 0, 1, 0)];
    let error = audit(
        &[id("A")],
        &units,
        &[link("A", "A")],
        EnergyBoundary::default(),
        budget(100, 100),
    )
    .unwrap_err();
    assert!(matches!(error, PlantEnergyError::Unit { .. }));
    assert_eq!(error.refusal_code(), Some(103));
}

#[test]
fn plant_energy_totals_widen_past_i64_without_overflow() {
    let mut units = [unit("A", 0, 0, i64::MAX, 0), unit("B", 0, 0, i64::MAX, 0)];
    for u in &mut units {
        u.work = i64::MAX;
    }
    let receipt = audit(
        &[id("A"), id("B")],
        &units,
        &[link("A", "B"), link("B", "A")],
        EnergyBoundary::default(),
        budget(0, 0),
    )
    .unwrap();
    assert_eq!(receipt.heat_into_plant_j, 2 * i128::from(i64::MAX));
    assert_eq!(receipt.shaft_work_by_plant_j, 2 * i128::from(i64::MAX));
    assert_eq!(receipt.residual_j, 0);
}

#[test]
fn port_adapters_are_sampled_once_for_connections_and_unit_audits() {
    use std::cell::Cell;
    struct Counted(Cell<u32>);
    impl FlowEnthalpyPort for Counted {
        fn flow_enthalpy_on(
            &self,
            requested: EnthalpyReferenceId,
        ) -> Result<i64, EnergyReferenceMismatch> {
            assert_eq!(requested, reference());
            let count = self.0.get();
            self.0.set(count + 1);
            Ok(i64::from(count))
        }
    }
    let inlet = Counted(Cell::new(0));
    let outlet = Counted(Cell::new(0));
    let name = id("A");
    let card = card(reference(), 0);
    let inlets: [&dyn FlowEnthalpyPort; 1] = [&inlet];
    let outlets: [&dyn FlowEnthalpyPort; 1] = [&outlet];
    let units = [PlantEnergyUnit {
        unit: &name,
        card: &card,
        energy: EnergyStep {
            inlets: &inlets,
            outlets: &outlets,
            ..EnergyStep::default()
        },
    }];
    let receipt = audit_plant_energy(PlantEnergyStep {
        step: SimTimeNs(0),
        reference: reference(),
        expected_units: std::slice::from_ref(&name),
        units: &units,
        links: &[link("A", "A")],
        boundary: EnergyBoundary::default(),
        budget: budget(0, 0),
    })
    .unwrap();
    assert_eq!(receipt.residual_j, 0);
    assert_eq!((inlet.0.get(), outlet.0.get()), (1, 1));
}
