use forl_balance::IntegerApportioner;
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, RecipientWeight};
use forl_stream::{InventoryError, MaterialAmount, SplitError, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};

fn layout(tag: &[u8]) -> ComponentLayout {
    let revision = DependencyRef { kind: ReferenceKind::parse("basis").unwrap(), digest: Digest32::of("fixture", tag) };
    ComponentLayout::new(revision.clone(), vec![
        (ComponentIx(3), ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse("H2O").unwrap(), standard_state: ReferenceKind::parse("liquid").unwrap(),
            atoms: vec![(1, 2), (8, 1)].into(),
        }),
        (ComponentIx(8), ComponentKind::Pseudocomponent {
            cut: ReferenceKind::parse("resid").unwrap(), characterization: revision,
        }),
    ]).unwrap()
}

fn cuts() -> [RecipientWeight; 3] {
    [
        RecipientWeight { component: ComponentIx(10), weight: 1 },
        RecipientWeight { component: ComponentIx(11), weight: 1 },
        RecipientWeight { component: ComponentIx(12), weight: 0 },
    ]
}

#[test]
fn a_full_material_split_and_remix_recover_every_account() {
    let basis = layout(b"one");
    let crude = MaterialAmount::Attributed { bulk_umol: [(1_i64 << 54) - 1, 7, 3, 2, 0, 0, 0], ash_ug: 9 };
    for carry_nmol in [-600, 0, 999] {
        let feed = StreamInventory::new(&basis, [
            (ComponentIx(3), MaterialAmount::Species { umol: 1, carry_nmol }),
            (ComponentIx(8), crude),
        ], [(TraceAccount::OrganicChlorine(ComponentIx(8)), 3), (TraceAccount::MagnesiumChloride, 1)]).unwrap();
        let split = feed.split(&IntegerApportioner, &cuts()).unwrap();
        assert_eq!(split.receipts.len(), 8);
        assert_eq!(split.children[0].0, ComponentIx(10));
        assert!(split.children[2].1.rows().is_empty());
        assert!(split.children[2].1.traces().is_empty());
        let first = &split.children[0].1;
        let MaterialAmount::Attributed { bulk_umol, .. } = first.rows()[&ComponentIx(8)] else { panic!() };
        assert_eq!(bulk_umol[0], 1_i64 << 53);
        if carry_nmol == -600 {
            assert_eq!(first.rows()[&ComponentIx(3)], MaterialAmount::Species { umol: 1, carry_nmol: -800 });
        }
        let legs = split.children.into_iter().map(|(_, material)| material).collect::<Vec<_>>();
        assert_eq!(StreamInventory::mix(&basis, &legs).unwrap(), feed);
    }
}

#[test]
fn blend_refuses_overflow_and_cross_revision_stock() {
    let basis = layout(b"one");
    let water = |umol| StreamInventory::new(&basis,
        [(ComponentIx(3), MaterialAmount::Species { umol, carry_nmol: 0 })], []).unwrap();
    let feeds = [water(i64::MAX), water(1)];
    assert_eq!(StreamInventory::mix(&basis, &feeds), Err(InventoryError::Overflow));
    assert_eq!(StreamInventory::mix(&layout(b"revised"), &feeds), Err(InventoryError::LayoutMismatch));
    assert!(matches!(feeds[0].split(&IntegerApportioner, &[]), Err(SplitError::InvalidRecipients)));
}
