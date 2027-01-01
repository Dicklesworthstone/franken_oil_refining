//! Attributed accounts must retain their cut/lump identity without an admitted transformation.
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_balance::closure::{AuditError, StepMaterials, audit_material_step};
use forl_balance::energy::{EnergyCard, EnergyStep, audit_energy};
use forl_balance::molecular_balance::{
    MolecularAuditError, MolecularClosure, MolecularModel, audit_molecular_step,
};
use forl_balance::trace::{TraceReaction, apply_trace_extents};
use forl_balance::{IntegerApportioner, ReactionColumn, ReactionExtent, StoichMatrix};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, RecipientWeight};
use forl_stream::energy::EnthalpyReferenceId;
use forl_stream::{AtomicWeights, BULK_ELEMENTS, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{
    DependencyRef, Digest32, FixKind, ReferenceKind, Refusal, RefusalClass, SimTimeNs,
    SpeciesToken, UnitCardId, UnitCardRef, UnitId,
};

const CUT_A: ComponentIx = ComponentIx(0);
const CUT_B: ComponentIx = ComponentIx(1);
const LUMP_A: ComponentIx = ComponentIx(2);
const LUMP_B: ComponentIx = ComponentIx(3);
const LIQUID: ComponentIx = ComponentIx(4);
const VAPOR: ComponentIx = ComponentIx(5);

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    card: UnitCardRef,
    unit: UnitId,
}

impl Fixture {
    fn new() -> Self {
        let source = DependencyRef {
            kind: ReferenceKind::parse("basis").unwrap(),
            digest: Digest32::of("fixture", b"attributed-transfer"),
        };
        let cut = |name| ComponentKind::Pseudocomponent {
            cut: ReferenceKind::parse(name).unwrap(),
            characterization: source.clone(),
        };
        let lump = |name| ComponentKind::AttributedLump {
            class: ReferenceKind::parse(name).unwrap(),
            card: source.clone(),
        };
        let water = |state| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse("H2O").unwrap(),
            atoms: vec![(1, 2), (8, 1)].into(),
            standard_state: ReferenceKind::parse(state).unwrap(),
        };
        let layout = ComponentLayout::new(
            source.clone(),
            vec![
                (CUT_A, cut("light")),
                (CUT_B, cut("heavy")),
                (LUMP_A, lump("coke")),
                (LUMP_B, lump("asphalt")),
                (LIQUID, water("liquid")),
                (VAPOR, water("vapor")),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            layout.digest(),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (11, 23_000_000),
                (12, 24_000_000),
                (16, 32_000_000),
                (17, 35_000_000),
                (23, 51_000_000),
                (28, 59_000_000),
            ],
        )
        .unwrap();
        Self {
            layout,
            weights,
            card: UnitCardRef {
                id: UnitCardId::parse("card:test:l0:attributed-transfer@0.1.0").unwrap(),
                digest: Digest32::of("fixture.card", b"attributed-transfer"),
            },
            unit: UnitId::parse("test/TRANSFER-1").unwrap(),
        }
    }

    fn feed(&self) -> StreamInventory {
        let row = |bulk_umol, ash_ug| MaterialAmount::Attributed { bulk_umol, ash_ug };
        StreamInventory::new(
            &self.layout,
            [
                (CUT_A, row([100, 200, 30, 40, 50, 60, 70], 80)),
                (CUT_B, row([11, 22, 33, 44, 55, 66, 77], 88)),
                (LUMP_A, row([10, 20, 3, 4, 5, 6, 7], 8)),
                (LUMP_B, row([1, 2, 3, 4, 5, 6, 7], 9)),
                (
                    LIQUID,
                    MaterialAmount::Species {
                        umol: 20,
                        carry_nmol: 250,
                    },
                ),
                (
                    VAPOR,
                    MaterialAmount::Species {
                        umol: 2,
                        carry_nmol: -100,
                    },
                ),
            ],
            [
                (TraceAccount::OrganicChlorine(CUT_A), 12),
                (TraceAccount::OrganicChlorine(CUT_B), 15),
                (TraceAccount::MagnesiumChloride, 10),
                (TraceAccount::SodiumHydroxide, 30),
                (TraceAccount::MagnesiumHydroxide, 1),
                (TraceAccount::SodiumChloride, 2),
            ],
        )
        .unwrap()
    }

    fn shift(
        &self,
        input: &StreamInventory,
        from: ComponentIx,
        to: ComponentIx,
        column: Option<usize>,
    ) -> StreamInventory {
        let mut rows = input.rows().to_map();
        for (component, delta) in [(from, -1), (to, 1)] {
            let MaterialAmount::Attributed { bulk_umol, ash_ug } =
                rows.get_mut(&component).unwrap()
            else {
                panic!("attributed fixture row");
            };
            match column {
                Some(index) => bulk_umol[index] += delta,
                None => *ash_ug += delta,
            }
        }
        StreamInventory::new(&self.layout, rows, input.traces().clone()).unwrap()
    }

    fn global_closes(&self, materials: &StepMaterials<'_>) {
        audit_material_step(
            &self.unit,
            SimTimeNs(42),
            &self.card,
            &self.layout,
            &self.weights,
            materials,
        )
        .unwrap();
    }

    fn audit(
        &self,
        materials: &StepMaterials<'_>,
        model: MolecularModel<'_>,
    ) -> Result<MolecularClosure, MolecularAuditError> {
        audit_molecular_step(
            &self.unit,
            SimTimeNs(42),
            &self.card,
            &self.layout,
            &self.weights,
            materials,
            model,
        )
    }

    fn matrix(&self) -> StoichMatrix {
        StoichMatrix::admit_in_layout(
            self.card.clone(),
            &self.layout,
            &[LIQUID, VAPOR],
            vec![ReactionColumn {
                index: 7,
                coefficients: vec![-1, 1].into(),
            }],
        )
        .unwrap()
    }
}

#[test]
fn each_attributed_element_and_ash_stays_bound_to_its_cut_or_lump() {
    let f = Fixture::new();
    let feed = f.feed();
    for (from, to) in [(CUT_A, CUT_B), (LUMP_A, LUMP_B)] {
        for (column, atomic_number) in BULK_ELEMENTS.into_iter().enumerate() {
            let moved = f.shift(&feed, from, to, Some(column));
            let materials = StepMaterials {
                inflows: std::slice::from_ref(&feed),
                outflows: std::slice::from_ref(&moved),
                ..Default::default()
            };
            f.global_closes(&materials);
            let error = f.audit(&materials, MolecularModel::Transfer).unwrap_err();
            assert_eq!(
                error,
                MolecularAuditError::AttributedElementResidual {
                    component: from,
                    atomic_number,
                    umol: -1,
                }
            );
            assert_eq!(error.refusal_code(), Some(102));
        }
        let moved = f.shift(&feed, from, to, None);
        let materials = StepMaterials {
            inflows: std::slice::from_ref(&feed),
            outflows: std::slice::from_ref(&moved),
            ..Default::default()
        };
        f.global_closes(&materials);
        let error = f.audit(&materials, MolecularModel::Transfer).unwrap_err();
        assert_eq!(
            error,
            MolecularAuditError::AttributedAshResidual {
                component: from,
                micrograms: -1
            }
        );
        assert_eq!(error.refusal_code(), Some(101));
    }
}

#[test]
fn legitimate_splits_cover_inlets_outlets_opening_closing_and_sinks() {
    let f = Fixture::new();
    let feed = f.feed();
    let recipients = [
        RecipientWeight {
            component: ComponentIx(0),
            weight: 3,
        },
        RecipientWeight {
            component: ComponentIx(1),
            weight: 1,
        },
        RecipientWeight {
            component: ComponentIx(2),
            weight: 1,
        },
    ];
    let incoming = feed
        .split(&IntegerApportioner, &recipients[..2])
        .unwrap()
        .children;
    let outgoing = feed
        .split(&IntegerApportioner, &recipients)
        .unwrap()
        .children;
    let inlet = [incoming[0].1.clone()];
    let opening = [incoming[1].1.clone()];
    let outlet = [outgoing[0].1.clone()];
    let closing = [outgoing[1].1.clone()];
    let sink = [outgoing[2].1.clone()];
    let materials = StepMaterials {
        inflows: &inlet,
        outflows: &outlet,
        holdup_before: &opening,
        holdup_after: &closing,
        sinks: &sink,
    };
    f.audit(&materials, MolecularModel::Transfer).unwrap();
    let wrong_closing = [f.shift(&closing[0], CUT_A, CUT_B, Some(0))];
    let changed = StepMaterials {
        holdup_after: &wrong_closing,
        ..materials
    };
    f.global_closes(&changed);
    assert_eq!(
        f.audit(&changed, MolecularModel::Transfer).unwrap_err(),
        MolecularAuditError::AttributedElementResidual {
            component: CUT_A,
            atomic_number: 6,
            umol: -1,
        }
    );
    let wrong_sink = [f.shift(&sink[0], LUMP_A, LUMP_B, None)];
    let changed = StepMaterials {
        sinks: &wrong_sink,
        ..materials
    };
    f.global_closes(&changed);
    assert_eq!(
        f.audit(&changed, MolecularModel::Transfer).unwrap_err(),
        MolecularAuditError::AttributedAshResidual {
            component: LUMP_A,
            micrograms: -1,
        }
    );
}

/// Of several residuals the refusal names one: the first cut or lump with an element that moved, there the lightest element, and ash only when no
/// element moved anywhere.
#[test]
fn of_several_residuals_the_refusal_names_the_same_one() {
    let f = Fixture::new();
    let feed = f.feed();
    let refused = |moves: &[(ComponentIx, ComponentIx, Option<usize>)]| {
        let moved = moves
            .iter()
            .fold(feed.clone(), |stream, &(from, to, column)| {
                f.shift(&stream, from, to, column)
            });
        let materials = StepMaterials {
            inflows: std::slice::from_ref(&feed),
            outflows: std::slice::from_ref(&moved),
            ..Default::default()
        };
        f.global_closes(&materials);
        f.audit(&materials, MolecularModel::Transfer).unwrap_err()
    };
    let element = |component, atomic_number| MolecularAuditError::AttributedElementResidual {
        component,
        atomic_number,
        umol: -1,
    };
    let all: Vec<_> = (0..7).map(|k| (CUT_A, CUT_B, Some(k))).collect();
    for first in 0..7 {
        let lightest = BULK_ELEMENTS[first..].iter().min().unwrap();
        assert_eq!(refused(&all[first..]), element(CUT_A, *lightest));
    }
    let (ash, carbon) = ((CUT_A, CUT_B, None), (LUMP_A, LUMP_B, Some(0)));
    assert_eq!(refused(&[ash, carbon]), element(LUMP_A, 6));
    let sulfur = (CUT_A, CUT_B, Some(2));
    assert_eq!(refused(&[carbon, sulfur]), element(CUT_A, 16));
}

#[test]
fn species_and_trace_reactions_cannot_hide_an_unlisted_attributed_change() {
    let f = Fixture::new();
    let feed = f.feed();
    let matrix = f.matrix();
    let extents = [(7, ReactionExtent(3))];
    let trace_extents = [(TraceReaction::MagnesiumCausticExchange, 3)];
    for mode in 0..3 {
        let mut product = feed.clone();
        if mode != 1 {
            product = matrix
                .apply_to_stream(&f.layout, &product, &extents)
                .unwrap();
        }
        if mode != 0 {
            product = apply_trace_extents(&f.layout, &product, &trace_extents).unwrap();
        }
        let model = || match mode {
            0 => MolecularModel::Reactions {
                matrix: &matrix,
                extents: &extents,
            },
            1 => MolecularModel::TraceReactions {
                extents_nmol: &trace_extents,
            },
            _ => MolecularModel::CoupledReactions {
                matrix: &matrix,
                extents: &extents,
                trace_extents_nmol: &trace_extents,
            },
        };
        let materials = StepMaterials {
            inflows: std::slice::from_ref(&feed),
            outflows: std::slice::from_ref(&product),
            ..Default::default()
        };
        f.audit(&materials, model()).unwrap();
        for column in [Some(0), None] {
            let moved = f.shift(&product, CUT_A, CUT_B, column);
            let changed = StepMaterials {
                inflows: std::slice::from_ref(&feed),
                outflows: std::slice::from_ref(&moved),
                ..Default::default()
            };
            f.global_closes(&changed);
            let expected = match column {
                Some(_) => MolecularAuditError::AttributedElementResidual {
                    component: CUT_A,
                    atomic_number: 6,
                    umol: -1,
                },
                None => MolecularAuditError::AttributedAshResidual {
                    component: CUT_A,
                    micrograms: -1,
                },
            };
            assert_eq!(f.audit(&changed, model()).unwrap_err(), expected);
        }
    }
}

#[test]
fn an_explicit_attributed_reaction_can_change_its_admitted_component_coordinates() {
    let f = Fixture::new();
    let feed = f.feed();
    let card = AttributedReactionCard::admit_in_layout(
        f.card.clone(),
        &f.layout,
        [CUT_A, LUMP_A]
            .map(|component| ReactionCoordinate::AttributedElement {
                component,
                atomic_number: 6,
            })
            .to_vec(),
        vec![ReactionColumn {
            index: 9,
            coefficients: vec![-1, 1].into(),
        }],
    )
    .unwrap();
    let extents = [(9, ReactionExtent(3))];
    let product = card.apply_to_stream(&f.layout, &feed, &extents).unwrap();
    let materials = StepMaterials {
        inflows: std::slice::from_ref(&feed),
        outflows: std::slice::from_ref(&product),
        ..Default::default()
    };
    f.audit(
        &materials,
        MolecularModel::AttributedReactions {
            card: &card,
            extents: &extents,
        },
    )
    .unwrap();
    assert_eq!(
        f.audit(&materials, MolecularModel::Transfer).unwrap_err(),
        MolecularAuditError::AttributedElementResidual {
            component: CUT_A,
            atomic_number: 6,
            umol: -3,
        }
    );
}

#[test]
fn attributed_totals_use_i128_across_multiple_valid_large_ports() {
    let f = Fixture::new();
    let row = MaterialAmount::Attributed {
        bulk_umol: [i64::MAX; 7],
        ash_ug: i64::MAX,
    };
    let large = StreamInventory::new(&f.layout, [(CUT_A, row)], []).unwrap();
    let inputs = [large.clone(), large.clone()];
    let outputs = [large.clone()];
    let closing = [large];
    let materials = StepMaterials {
        inflows: &inputs,
        outflows: &outputs,
        holdup_after: &closing,
        ..Default::default()
    };
    f.audit(&materials, MolecularModel::Transfer).unwrap();
    let relabeled = [StreamInventory::new(&f.layout, [(CUT_B, row)], []).unwrap()];
    let changed = StepMaterials {
        holdup_after: &relabeled,
        ..materials
    };
    f.global_closes(&changed);
    assert!(matches!(
        f.audit(&changed, MolecularModel::Transfer),
        Err(MolecularAuditError::AttributedElementResidual { component: CUT_A, umol, .. })
            if umol == -i128::from(i64::MAX)
    ));
}

/// What a step can lose is ash, an element or energy. Each loss is a law with exit 3 of the crate that audits, and each has its own remedy in §13.11.
#[test]
fn every_residual_is_a_law_with_exit_three_and_its_own_remedy() {
    let f = Fixture::new();
    let feed = [f.feed()];
    let lose = |column: Option<usize>| {
        let mut rows = feed[0].rows().to_map();
        let MaterialAmount::Attributed { bulk_umol, ash_ug } = rows.get_mut(&CUT_A).unwrap() else {
            panic!("a cut holds atoms and ash");
        };
        match column {
            Some(element) => bulk_umol[element] -= 1,
            None => *ash_ug -= 1,
        }
        let traces = feed[0].traces().iter().map(|(&account, &n)| (account, n));
        let product = [StreamInventory::new(&f.layout, rows, traces).unwrap()];
        let streams = StepMaterials {
            inflows: &feed,
            outflows: &product,
            ..Default::default()
        };
        audit_material_step(
            &f.unit,
            SimTimeNs(1),
            &f.card,
            &f.layout,
            &f.weights,
            &streams,
        )
        .unwrap_err()
    };
    let ash = lose(None);
    assert_eq!(ash, AuditError::AshResidual { micrograms: 1 });
    let carbon = lose(Some(0));
    assert_eq!(
        carbon,
        AuditError::ElementResidual {
            atomic_number: 6,
            nmol: 1000
        }
    );
    let reference = EnthalpyReferenceId(Digest32::of("test.reference", b"formation"));
    let joule = audit_energy(
        &EnergyCard::new(f.card.clone(), reference, 0).unwrap(),
        &EnergyStep {
            heat_into_unit_j: 1,
            ..Default::default()
        },
    )
    .unwrap_err();
    for (raised, code, key, remedy) in [
        (
            ash.refusal_code(),
            101,
            "mass_closure",
            "inspect the weight table and the other/ash column",
        ),
        (
            carbon.refusal_code(),
            102,
            "element_closure",
            "fix the kernel's apportionment or closing-species step; repair the card's stoichiometry",
        ),
        (
            joule.refusal_code(),
            103,
            "energy_residual",
            "widen only through a new card version with evidence",
        ),
    ] {
        assert_eq!(raised, Some(code), "{key}");
        let refusal = Refusal::new(code, None, "forl-balance", key.into()).unwrap();
        assert_eq!(refusal.key(), key);
        assert_eq!(refusal.class(), RefusalClass::Law);
        assert_eq!(refusal.exit().value(), 3);
        assert_eq!(refusal.owner(), "forl-balance");
        assert_eq!(refusal.fix(), &FixKind::None { why: remedy });
    }
}
