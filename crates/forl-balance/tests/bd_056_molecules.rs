use forl_balance::{
    ReactionColumn, ReactionError, ReactionExtent, StoichMatrix,
    closure::{StepMaterials, audit_material_step},
    molecular_balance::{MolecularAuditError, MolecularModel, audit_molecular_step},
};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, SimTimeNs, SpeciesToken, UnitCardId, UnitCardRef,
    UnitId,
};

struct Fixture {
    basis: ComponentLayout,
    weights: AtomicWeights,
    unit: UnitId,
    card: UnitCardRef,
}

impl Fixture {
    fn new() -> Self {
        let kind = |s| ReferenceKind::parse(s).unwrap();
        let species = |token| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(token).unwrap(),
            standard_state: kind("gas"),
            atoms: vec![(1, 10), (6, 4)].into(),
        };
        let source = DependencyRef {
            kind: kind("basis"),
            digest: Digest32::of("test", b"isomers"),
        };
        let basis = ComponentLayout::new(
            source,
            vec![
                (ComponentIx(0), species("nC4H10")),
                (ComponentIx(1), species("iC4H10")),
            ],
        )
        .unwrap();
        let weights =
            AtomicWeights::new(basis.digest(), &[(1, 1_007_940), (6, 12_011_000)]).unwrap();
        let unit = UnitId::parse("test/ISOM-1").unwrap();
        let card = UnitCardRef {
            id: UnitCardId::parse("card:test:l1:isomerization@0.1.0").unwrap(),
            digest: Digest32::of("test.card", b"isom"),
        };
        Self {
            basis,
            weights,
            unit,
            card,
        }
    }

    fn stream(&self, index: u32, umol: i64, carry_nmol: i16) -> StreamInventory {
        StreamInventory::new(
            &self.basis,
            [(
                ComponentIx(index),
                MaterialAmount::Species { umol, carry_nmol },
            )],
            [],
        )
        .unwrap()
    }

    fn matrix(&self) -> StoichMatrix {
        StoichMatrix::admit_in_layout(
            self.card.clone(),
            &self.basis,
            &[ComponentIx(0), ComponentIx(1)],
            vec![ReactionColumn {
                index: 9,
                coefficients: vec![-1, 1].into(),
            }],
        )
        .unwrap()
    }
}

#[test]
fn swapping_isomers_closes_atoms_but_requires_the_matching_admitted_extent() {
    let f = Fixture::new();
    let feed = [f.stream(0, 5, 0)];
    let products = [f.stream(1, 5, 0)];
    let streams = StepMaterials {
        inflows: &feed,
        outflows: &products,
        ..Default::default()
    };
    let run = |model| {
        audit_molecular_step(
            &f.unit,
            SimTimeNs(7),
            &f.card,
            &f.basis,
            &f.weights,
            &streams,
            model,
        )
    };
    assert!(
        audit_material_step(
            &f.unit,
            SimTimeNs(7),
            &f.card,
            &f.basis,
            &f.weights,
            &streams
        )
        .is_ok()
    );
    assert_eq!(
        run(MolecularModel::Transfer).unwrap_err(),
        MolecularAuditError::SpeciesResidual {
            component: ComponentIx(0),
            nmol: -5000
        }
    );
    let matrix = f.matrix();
    let correct = [(9, ReactionExtent(5))];
    let wrong = [(9, ReactionExtent(4))];
    let bad_index = [(8, ReactionExtent(5))];
    let receipt = run(MolecularModel::Reactions {
        matrix: &matrix,
        extents: &correct,
    })
    .unwrap();
    assert_eq!(
        receipt,
        run(MolecularModel::Reactions {
            matrix: &matrix,
            extents: &correct
        })
        .unwrap()
    );
    assert_eq!(
        run(MolecularModel::Reactions {
            matrix: &matrix,
            extents: &wrong
        })
        .unwrap_err(),
        MolecularAuditError::SpeciesResidual {
            component: ComponentIx(0),
            nmol: -1000
        }
    );
    assert_eq!(
        run(MolecularModel::Reactions {
            matrix: &matrix,
            extents: &bad_index
        })
        .unwrap_err(),
        MolecularAuditError::Reaction(ReactionError::ExtentMismatch)
    );
    let mut foreign_card = f.card.clone();
    foreign_card.digest = Digest32::of("test.card", b"another edition");
    assert_eq!(
        audit_molecular_step(
            &f.unit,
            SimTimeNs(7),
            &foreign_card,
            &f.basis,
            &f.weights,
            &streams,
            MolecularModel::Reactions {
                matrix: &matrix,
                extents: &correct
            }
        )
        .unwrap_err(),
        MolecularAuditError::CardMismatch
    );
}

#[test]
fn transfers_include_holdup_and_sinks_down_to_one_nanomole() {
    let f = Fixture::new();
    let feed = [f.stream(0, 2, -250)];
    let opening = [f.stream(0, 0, 500)];
    let closing = [f.stream(0, 1, 0)];
    let products = [f.stream(0, 1, 249)];
    let good_sink = [f.stream(0, 0, 1)];
    let wrong_sink = [f.stream(1, 0, 1)];
    let mut streams = StepMaterials {
        inflows: &feed,
        outflows: &products,
        holdup_before: &opening,
        holdup_after: &closing,
        sinks: &good_sink,
    };
    let run = |s: &StepMaterials| {
        audit_molecular_step(
            &f.unit,
            SimTimeNs(11),
            &f.card,
            &f.basis,
            &f.weights,
            s,
            MolecularModel::Transfer,
        )
    };
    assert!(run(&streams).is_ok());
    streams.sinks = &wrong_sink;
    assert_eq!(
        run(&streams).unwrap_err(),
        MolecularAuditError::SpeciesResidual {
            component: ComponentIx(0),
            nmol: -1
        }
    );
}
