#[path = "support/attributed_reaction.rs"]
mod fixture;

use fixture::*;
use forl_balance::attributed_reaction::AttributedReactionError;
use forl_balance::closure::{StepMaterials, audit_material_step};
use forl_balance::energy::{EnergyCard, EnergyStep};
use forl_balance::guard::ScheduledStep;
use forl_balance::molecular_balance::{MolecularAuditError, MolecularModel, audit_molecular_step};
use forl_balance::unit_step::{UnitStep, audit_unit_step};
use forl_balance::{IntegerApportioner, ReactionExtent};
use forl_basis::{ComponentIx, RecipientWeight};
use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort};
use forl_stream::{MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{Digest32, Rung, SimTimeNs};

fn shift(f: &Fixture, input: &StreamInventory, column: Option<usize>) -> StreamInventory {
    let mut rows = input.rows().clone();
    for (ix, delta) in [(OIL, -1), (OTHER, 1)] {
        let MaterialAmount::Attributed { bulk_umol, ash_ug } = rows.get_mut(&ix).unwrap() else {
            panic!("attributed fixture stock");
        };
        match column {
            Some(column) => bulk_umol[column] += delta,
            None => *ash_ug += delta,
        }
    }
    StreamInventory::new(
        &f.layout,
        rows,
        input.traces().iter().map(|(&k, &v)| (k, v)),
    )
    .unwrap()
}

/// What a step leaves in the unit is a gain of its stock, in ash as in atoms.
#[test]
fn ash_that_stays_in_the_unit_is_a_gain_of_its_stock() {
    let f = Fixture::new();
    let feed = f.feed();
    let stock = feed.elements(&f.layout).unwrap();
    assert_eq!(stock.ash_ug, 29);
    let audit = |materials: &StepMaterials| {
        let at = SimTimeNs(9);
        audit_material_step(&f.unit, at, &f.card, &f.layout, &f.weights, materials).unwrap()
    };
    let filled = audit(&StepMaterials {
        inflows: std::slice::from_ref(&feed),
        holdup_after: std::slice::from_ref(&feed),
        ..Default::default()
    });
    assert_eq!(filled.holdup_delta, stock);
    let emptied = audit(&StepMaterials {
        holdup_before: std::slice::from_ref(&feed),
        outflows: std::slice::from_ref(&feed),
        ..Default::default()
    });
    assert_eq!(emptied.holdup_delta.ash_ug, -29);
}

#[test]
fn replay_rejects_unlisted_cut_transfers_even_when_global_elements_and_extents_are_zero() {
    let f = Fixture::new();
    let card = f.hds(2);
    let feed = f.feed();
    let carbon_moved = shift(&f, &feed, Some(0));
    let ash_moved = shift(&f, &feed, None);
    let mut traces = feed.traces().clone();
    *traces.get_mut(&TraceAccount::OrganicChlorine(OIL)).unwrap() -= 1;
    *traces
        .get_mut(&TraceAccount::OrganicChlorine(OTHER))
        .unwrap() += 1;
    let chlorine_moved = StreamInventory::new(&f.layout, feed.rows().clone(), traces).unwrap();
    // 101 is the refusal for ash, 102 the one for atoms and traces.
    for (output, code, expected) in [
        (
            carbon_moved,
            102,
            AttributedReactionError::CoordinateResidual {
                coordinate: atom(OIL, 6),
                amount: -1,
            },
        ),
        (
            ash_moved,
            101,
            AttributedReactionError::AshResidual {
                component: OIL,
                micrograms: -1,
            },
        ),
        (
            chlorine_moved,
            102,
            AttributedReactionError::TraceResidual {
                account: TraceAccount::OrganicChlorine(OIL),
                nmol: -1,
            },
        ),
    ] {
        let materials = StepMaterials {
            inflows: std::slice::from_ref(&feed),
            outflows: std::slice::from_ref(&output),
            ..Default::default()
        };
        // Each planted change conserves every global element and total ash.
        assert!(
            audit_material_step(
                &f.unit,
                SimTimeNs(9),
                &f.card,
                &f.layout,
                &f.weights,
                &materials
            )
            .is_ok()
        );
        assert_eq!(
            card.audit_materials(&f.layout, &materials, &[(7, ReactionExtent(0))])
                .unwrap_err(),
            expected
        );
        assert_eq!(expected.refusal_code(), Some(code));
        assert!(matches!(
            audit_molecular_step(
                &f.unit,
                SimTimeNs(9),
                &f.card,
                &f.layout,
                &f.weights,
                &materials,
                MolecularModel::AttributedReactions {
                    card: &card,
                    extents: &[(7, ReactionExtent(0))]
                }
            ),
            Err(MolecularAuditError::Attributed(_))
        ));
    }
}

#[test]
fn all_ports_holdups_and_sinks_replay_from_actual_inventories_with_bound_roles() {
    let f = Fixture::new();
    let card = f.hds(2);
    let feed = f.feed();
    let extents = [(7, ReactionExtent(31))];
    let output = card.apply_to_stream(&f.layout, &feed, &extents).unwrap();
    let recipients = [
        RecipientWeight {
            component: ComponentIx(0),
            weight: 3,
        },
        RecipientWeight {
            component: ComponentIx(1),
            weight: 2,
        },
        RecipientWeight {
            component: ComponentIx(2),
            weight: 1,
        },
    ];
    let inputs = feed
        .split(&IntegerApportioner, &recipients[..2])
        .unwrap()
        .children;
    let products = output
        .split(&IntegerApportioner, &recipients)
        .unwrap()
        .children;
    let inlet = [inputs[0].1.clone()];
    let opening = [inputs[1].1.clone()];
    let outlet = [products[0].1.clone()];
    let closing = [products[1].1.clone()];
    let sinks = [products[2].1.clone()];
    let materials = StepMaterials {
        inflows: &inlet,
        outflows: &outlet,
        holdup_before: &opening,
        holdup_after: &closing,
        sinks: &sinks,
    };
    let good = card
        .audit_materials(&f.layout, &materials, &extents)
        .unwrap();
    // Another marker for one of the five roles would leave everything else here as it is.
    assert_eq!(
        good.digest().to_string(),
        "ecfa5c40266c8a086b5b453ad4433e3ed89cb143dffb16f928d4087b96bc9ef1"
    );
    let model = || MolecularModel::AttributedReactions {
        card: &card,
        extents: &extents,
    };
    audit_molecular_step(
        &f.unit,
        SimTimeNs(9),
        &f.card,
        &f.layout,
        &f.weights,
        &materials,
        model(),
    )
    .unwrap();
    let swapped_roles = StepMaterials {
        outflows: &sinks,
        sinks: &outlet,
        ..materials
    };
    let alternate = card
        .audit_materials(&f.layout, &swapped_roles, &extents)
        .unwrap();
    assert_ne!(good.digest(), alternate.digest());
    let omitted_stock = StepMaterials {
        holdup_before: &[],
        ..swapped_roles
    };
    assert!(
        card.audit_materials(&f.layout, &omitted_stock, &extents)
            .is_err()
    );
}

#[test]
fn attributed_reactions_enter_the_existing_joint_material_and_energy_audit() {
    struct Reading(EnthalpyReferenceId);
    impl FlowEnthalpyPort for Reading {
        fn flow_enthalpy_on(
            &self,
            expected: EnthalpyReferenceId,
        ) -> Result<i64, EnergyReferenceMismatch> {
            if self.0 != expected {
                return Err(EnergyReferenceMismatch {
                    expected,
                    actual: self.0,
                });
            }
            Ok(0) // Synthetic zero-energy observations isolate the interface test.
        }
    }
    let f = Fixture::new();
    let card = f.hds(2);
    let extents = [(7, ReactionExtent(31))];
    let feed = [f.feed()];
    let product = [card.apply_to_stream(&f.layout, &feed[0], &extents).unwrap()];
    let reference = EnthalpyReferenceId(Digest32::of("fixture.ref", b"formation"));
    let energy = EnergyCard::new(f.card.clone(), reference, 0).unwrap();
    let reading = Reading(reference);
    let key = ScheduledStep {
        unit: f.unit.clone(),
        step: SimTimeNs(9),
    };
    let receipt = audit_unit_step(UnitStep {
        key: &key,
        rung: Rung::L1,
        card: &energy,
        layout: &f.layout,
        weights: &f.weights,
        materials: StepMaterials {
            inflows: &feed,
            outflows: &product,
            ..Default::default()
        },
        model: MolecularModel::AttributedReactions {
            card: &card,
            extents: &extents,
        },
        energy: EnergyStep {
            inlets: &[&reading],
            outlets: &[&reading],
            ..Default::default()
        },
    })
    .unwrap();
    assert_eq!(receipt.energy().residual_j, 0);
    let mut foreign = f.card.clone();
    foreign.digest = Digest32::of("fixture.card", b"changed-identity");
    assert_eq!(
        audit_molecular_step(
            &f.unit,
            SimTimeNs(9),
            &foreign,
            &f.layout,
            &f.weights,
            &StepMaterials {
                inflows: &feed,
                outflows: &product,
                ..Default::default()
            },
            MolecularModel::AttributedReactions {
                card: &card,
                extents: &extents
            }
        )
        .unwrap_err(),
        MolecularAuditError::CardMismatch
    );
}
