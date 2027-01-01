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
    let mut rows = input.rows().to_map();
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
    let chlorine_moved = StreamInventory::new(&f.layout, feed.rows().to_map(), traces).unwrap();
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

/// A fixed seed gives the same accounts on every machine.
struct Random(u64);
impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }

    /// Move an account up or down by a few units. Something always stays in it.
    fn moved(&mut self, account: &mut i64) -> i128 {
        let by = 1 + self.below(5) as i64;
        let down = *account > by && self.below(2) == 0;
        let by = if down { -by } else { by };
        *account += by;
        by.into()
    }

    /// The same stock on some streams. All but the first may be empty.
    fn spread(&mut self, stock: &StreamInventory, streams: u32) -> Vec<StreamInventory> {
        let recipients: Vec<_> = (0..streams)
            .map(|k| RecipientWeight {
                component: ComponentIx(k),
                weight: self.below(4) + u64::from(k == 0),
            })
            .collect();
        let split = stock.split(&IntegerApportioner, &recipients).unwrap();
        split.children.into_iter().map(|child| child.1).collect()
    }
}

/// Of several accounts that do not close, the refusal names the first: of the species, then of the elements of the cuts, then of the
/// ash, then of the traces. A reaction runs, random accounts of its product are moved and listed in that order, and feed and product
/// are spread over the ports, the holdup and the sinks (RC-18.7).
#[test]
fn of_several_residuals_the_refusal_names_the_first() {
    use AttributedReactionError::{AshResidual, CoordinateResidual, TraceResidual};
    use forl_balance::attributed_reaction::ReactionCoordinate;

    let f = Fixture::new();
    let (card, feed) = (f.hds(2), f.feed());
    let mut random = Random(187);
    let mut first_of = [0; 5];
    for _ in 0..6_000 {
        let extents = [(7, ReactionExtent(random.below(40) as i64))];
        let product = card.apply_to_stream(&f.layout, &feed, &extents).unwrap();
        let (mut rows, mut traces) = (product.rows().to_map(), product.traces().clone());
        let mut gained = Vec::new();
        // In most rounds the early accounts stay as they are, because they would hide the late ones.
        let early = random.below(4);
        for (&ix, row) in rows.iter_mut() {
            match row {
                MaterialAmount::Species { umol, .. } => {
                    if early == 0 && random.below(6) == 0 {
                        let coordinate = ReactionCoordinate::Species(ix);
                        let amount = 1_000 * random.moved(umol);
                        gained.push(((0, ix, 0), CoordinateResidual { coordinate, amount }));
                    }
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    for (z, account) in forl_stream::BULK_ELEMENTS.into_iter().zip(bulk_umol) {
                        if early <= 1 && random.below(8) == 0 {
                            let (coordinate, amount) = (atom(ix, z), random.moved(account));
                            gained.push(((1, ix, z), CoordinateResidual { coordinate, amount }));
                        }
                    }
                    if early <= 2 && random.below(3) == 0 {
                        let (component, micrograms) = (ix, random.moved(ash_ug));
                        gained.push((
                            (2, ix, 0),
                            AshResidual {
                                component,
                                micrograms,
                            },
                        ));
                    }
                }
            }
        }
        for (rank, (&account, amount)) in (0..).zip(traces.iter_mut()) {
            if random.below(4) == 0 {
                let nmol = random.moved(amount);
                gained.push(((3, ComponentIx(rank), 0), TraceResidual { account, nmol }));
            }
        }
        let product = StreamInventory::new(&f.layout, rows, traces).unwrap();
        let before = random.spread(&feed, 3);
        let after = random.spread(&product, 5);
        let materials = StepMaterials {
            inflows: &before[..2],
            holdup_before: &before[2..],
            outflows: &after[..2],
            holdup_after: &after[2..3],
            sinks: &after[3..],
        };
        let audit = card.audit_materials(&f.layout, &materials, &extents);
        gained.sort_by_key(|(place, _)| *place);
        first_of[gained.first().map_or(4, |(place, _)| place.0)] += 1;
        match gained.into_iter().next() {
            Some((_, expected)) => assert_eq!(audit.unwrap_err(), expected),
            None => assert!(audit.is_ok()),
        }
    }
    println!("first of species, elements, ash, traces, none: {first_of:?}");
    assert!(first_of.iter().all(|cases| *cases > 200), "{first_of:?}");
}

/// A stream on another layout is refused in every role, also where the streams before it leave something over.
#[test]
fn a_stream_on_another_layout_is_refused_before_any_residual() {
    let f = Fixture::new();
    let (card, feed) = (f.hds(2), f.feed());
    let revision = forl_types::DependencyRef {
        kind: forl_types::ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("fixture", b"another-revision"),
    };
    let other = forl_basis::ComponentLayout::new(revision, f.layout.slots().to_vec()).unwrap();
    let foreign =
        [StreamInventory::new(&other, feed.rows().to_map(), feed.traces().clone()).unwrap()];
    let (inflows, feeds) = ([feed.clone()], [feed.clone(), foreign[0].clone()]);
    let with = StepMaterials {
        inflows: &inflows,
        ..Default::default()
    };
    let extents = [(7, ReactionExtent(0))];
    for materials in [
        StepMaterials {
            inflows: &feeds,
            ..with
        },
        StepMaterials {
            outflows: &foreign,
            ..with
        },
        StepMaterials {
            holdup_before: &foreign,
            ..with
        },
        StepMaterials {
            holdup_after: &foreign,
            ..with
        },
        StepMaterials {
            sinks: &foreign,
            ..with
        },
    ] {
        let refusal = card
            .audit_materials(&f.layout, &materials, &extents)
            .unwrap_err();
        assert_eq!(refusal, AttributedReactionError::LayoutMismatch);
    }
    let refusal = card.audit_materials(&other, &with, &extents).unwrap_err();
    assert_eq!(refusal, AttributedReactionError::LayoutMismatch);
    // Without the foreign stream the first account of the feed is left over.
    let refusal = card
        .audit_materials(&f.layout, &with, &extents)
        .unwrap_err();
    assert!(matches!(
        refusal,
        AttributedReactionError::CoordinateResidual { .. }
    ));
}
