use forl_balance::{
    ReactionColumn, ReactionExtent, StoichMatrix,
    closure::{StepMaterials, audit_material_step},
    molecular_balance::{
        MolecularAuditError, MolecularClosure, MolecularModel, audit_molecular_step,
    },
    trace::{TraceReaction, TraceReactionError, apply_trace_extents},
};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, SimTimeNs, SpeciesToken, UnitCardId, UnitCardRef,
    UnitId,
};

const LIQ: ComponentIx = ComponentIx(1);
const VAP: ComponentIx = ComponentIx(2);
const CUT_A: ComponentIx = ComponentIx(3);
const CUT_B: ComponentIx = ComponentIx(4);

struct Case {
    basis: ComponentLayout,
    weights: AtomicWeights,
    unit: UnitId,
    card: UnitCardRef,
}

impl Case {
    fn new() -> Self {
        let kind = |s| ReferenceKind::parse(s).unwrap();
        let revision = DependencyRef {
            kind: kind("basis"),
            digest: Digest32::of("fixture", b"trace"),
        };
        let water = |state| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse("H2O").unwrap(),
            atoms: vec![(1, 2), (8, 1)].into(),
            standard_state: kind(state),
        };
        let cut = |name| ComponentKind::Pseudocomponent {
            cut: kind(name),
            characterization: revision.clone(),
        };
        let basis = ComponentLayout::new(
            revision.clone(),
            vec![
                (LIQ, water("liquid")),
                (VAP, water("vapour")),
                (CUT_A, cut("light")),
                (CUT_B, cut("heavy")),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            basis.digest(),
            &[
                (1, 1_000_000),
                (8, 16_000_000),
                (11, 23_000_000),
                (12, 24_000_000),
                (17, 35_000_000),
            ],
        )
        .unwrap();
        let card = UnitCardRef {
            id: UnitCardId::parse("card:test:l1:trace@0.1.0").unwrap(),
            digest: Digest32::of("fixture", b"trace-step"),
        };
        Self {
            basis,
            weights,
            unit: UnitId::parse("test/CDU-1").unwrap(),
            card,
        }
    }

    fn stock(
        &self,
        water: &[(ComponentIx, i64, i16)],
        traces: &[(TraceAccount, i64)],
    ) -> StreamInventory {
        StreamInventory::new(
            &self.basis,
            water
                .iter()
                .map(|&(ix, umol, carry_nmol)| (ix, MaterialAmount::Species { umol, carry_nmol })),
            traces.iter().copied(),
        )
        .unwrap()
    }

    fn audit(
        &self,
        materials: &StepMaterials<'_>,
        model: MolecularModel<'_>,
    ) -> Result<MolecularClosure, MolecularAuditError> {
        audit_molecular_step(
            &self.unit,
            SimTimeNs(1),
            &self.card,
            &self.basis,
            &self.weights,
            materials,
            model,
        )
    }
}

#[test]
fn one_nmol_of_cut_specific_chlorine_cannot_move_unreported() {
    let c = Case::new();
    let a = TraceAccount::OrganicChlorine(CUT_A);
    let b = TraceAccount::OrganicChlorine(CUT_B);
    let incoming = [c.stock(&[], &[(a, 1)])];
    let initial = [c.stock(&[], &[(b, 1)])];
    let outgoing = [c.stock(&[], &[(b, 1)])];
    let sink = [c.stock(&[], &[(a, 1)])];
    let moved = [c.stock(&[], &[(b, 1)])];
    let mut step = StepMaterials {
        inflows: &incoming,
        holdup_before: &initial,
        outflows: &outgoing,
        holdup_after: &[],
        sinks: &sink,
    };
    c.audit(&step, MolecularModel::Transfer).unwrap();
    step.sinks = &[];
    step.holdup_after = &moved;
    audit_material_step(&c.unit, SimTimeNs(1), &c.card, &c.basis, &c.weights, &step).unwrap();
    let error = c.audit(&step, MolecularModel::Transfer).unwrap_err();
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(
        error,
        MolecularAuditError::TraceResidual {
            account: a,
            nmol: -1
        }
    );
}

#[test]
fn hydrate_trace_and_move_bulk_water_on_one_card() {
    use TraceAccount::*;
    let c = Case::new();
    let matrix = StoichMatrix::admit_in_layout(
        c.card.clone(),
        &c.basis,
        &[LIQ, VAP],
        vec![ReactionColumn {
            index: 0,
            coefficients: vec![-1, 1].into(),
        }],
    )
    .unwrap();
    let feed = [c.stock(&[(LIQ, 5, 0)], &[(MagnesiumChloride, 300)])];
    let reaction = TraceReaction::MagnesiumChlorideHydrolysis { water: LIQ };
    let trace = [(reaction, 300)];
    let whole = [(0, ReactionExtent(2))];
    // Independently write the measured stocks, including the fractional water consumption.
    let hydrolysed = [c.stock(
        &[(LIQ, 5, -600)],
        &[(HydrogenChloride, 600), (MagnesiumHydroxide, 300)],
    )];
    assert_eq!(
        apply_trace_extents(&c.basis, &feed[0], &trace).unwrap(),
        hydrolysed[0]
    );
    let final_stock = [c.stock(
        &[(LIQ, 3, -600), (VAP, 2, 0)],
        &[(HydrogenChloride, 600), (MagnesiumHydroxide, 300)],
    )];
    let mut step = StepMaterials {
        inflows: &feed,
        outflows: &hydrolysed,
        ..Default::default()
    };
    c.audit(
        &step,
        MolecularModel::TraceReactions {
            extents_nmol: &trace,
        },
    )
    .unwrap();
    assert_eq!(
        c.audit(
            &step,
            MolecularModel::TraceReactions {
                extents_nmol: &[(reaction, 299)]
            }
        ),
        Err(MolecularAuditError::SpeciesResidual {
            component: LIQ,
            nmol: -2
        })
    );
    let negative = c
        .audit(
            &step,
            MolecularModel::TraceReactions {
                extents_nmol: &[(reaction, -1)],
            },
        )
        .unwrap_err();
    assert_eq!(negative.refusal_code(), None);
    assert_eq!(
        negative,
        MolecularAuditError::Trace(TraceReactionError::NegativeExtent)
    );
    step.outflows = &final_stock;
    c.audit(
        &step,
        MolecularModel::CoupledReactions {
            matrix: &matrix,
            extents: &whole,
            trace_extents_nmol: &trace,
        },
    )
    .unwrap();
    assert_eq!(
        c.audit(
            &step,
            MolecularModel::Reactions {
                matrix: &matrix,
                extents: &whole
            }
        ),
        Err(MolecularAuditError::SpeciesResidual {
            component: LIQ,
            nmol: -600
        })
    );
}

#[test]
fn atom_balanced_salt_claim_requires_observed_trace_conversion() {
    use TraceAccount::*;
    use TraceReaction::*;
    let c = Case::new();
    let feed = [c.stock(
        &[(LIQ, 1, 0)],
        &[(MagnesiumChloride, 1), (SodiumHydroxide, 2)],
    )];
    let expected = [c.stock(
        &[(LIQ, 1, 0)],
        &[(MagnesiumHydroxide, 1), (SodiumChloride, 2)],
    )];
    let mut step = StepMaterials {
        inflows: &feed,
        outflows: &feed,
        ..Default::default()
    };
    let direct = [(MagnesiumCausticExchange, 1)];
    assert!(matches!(
        c.audit(
            &step,
            MolecularModel::TraceReactions {
                extents_nmol: &direct
            }
        ),
        Err(MolecularAuditError::TraceResidual { .. })
    ));
    step.outflows = &expected;
    let direct_receipt = c
        .audit(
            &step,
            MolecularModel::TraceReactions {
                extents_nmol: &direct,
            },
        )
        .unwrap();
    let staged = [
        (MagnesiumChlorideHydrolysis { water: LIQ }, 1),
        (HydrogenChlorideNeutralization { water: LIQ }, 2),
    ];
    let staged_receipt = c
        .audit(
            &step,
            MolecularModel::TraceReactions {
                extents_nmol: &staged,
            },
        )
        .unwrap();
    assert_eq!(direct_receipt.material, staged_receipt.material);
    assert_ne!(direct_receipt.digest, staged_receipt.digest);
}
