use forl_balance::IntegerApportioner;
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, RecipientWeight};
use forl_stream::{InventoryError, MaterialAmount, SplitError, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};

fn layout(tag: &[u8]) -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("fixture", tag),
    };
    ComponentLayout::new(
        revision.clone(),
        vec![
            (
                ComponentIx(3),
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("H2O").unwrap(),
                    standard_state: ReferenceKind::parse("liquid").unwrap(),
                    atoms: vec![(1, 2), (8, 1)].into(),
                },
            ),
            (
                ComponentIx(8),
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("resid").unwrap(),
                    characterization: revision,
                },
            ),
        ],
    )
    .unwrap()
}

fn cuts() -> [RecipientWeight; 3] {
    [
        RecipientWeight {
            component: ComponentIx(10),
            weight: 1,
        },
        RecipientWeight {
            component: ComponentIx(11),
            weight: 1,
        },
        RecipientWeight {
            component: ComponentIx(12),
            weight: 0,
        },
    ]
}

#[test]
fn a_full_material_split_and_remix_recover_every_account() {
    let basis = layout(b"one");
    let crude = MaterialAmount::Attributed {
        bulk_umol: [(1_i64 << 54) - 1, 7, 3, 2, 0, 0, 0],
        ash_ug: 9,
    };
    for carry_nmol in [-600, 0, 999] {
        let feed = StreamInventory::new(
            &basis,
            [
                (
                    ComponentIx(3),
                    MaterialAmount::Species {
                        umol: 1,
                        carry_nmol,
                    },
                ),
                (ComponentIx(8), crude),
            ],
            [
                (TraceAccount::OrganicChlorine(ComponentIx(8)), 3),
                (TraceAccount::MagnesiumChloride, 1),
            ],
        )
        .unwrap();
        let split = feed.split(&IntegerApportioner, &cuts()).unwrap();
        assert_eq!(split.receipts.len(), 8);
        assert_eq!(split.children[0].0, ComponentIx(10));
        assert!(split.children[2].1.rows().is_empty());
        assert!(split.children[2].1.traces().is_empty());
        let first = &split.children[0].1;
        let MaterialAmount::Attributed { bulk_umol, .. } = first.rows()[&ComponentIx(8)] else {
            panic!()
        };
        assert_eq!(bulk_umol[0], 1_i64 << 53);
        if carry_nmol == -600 {
            assert_eq!(
                first.rows()[&ComponentIx(3)],
                MaterialAmount::Species {
                    umol: 1,
                    carry_nmol: -800
                }
            );
        }
        let legs = split
            .children
            .into_iter()
            .map(|(_, material)| material)
            .collect::<Vec<_>>();
        assert_eq!(StreamInventory::mix(&basis, &legs).unwrap(), feed);
    }
}

#[test]
fn blend_refuses_overflow_and_cross_revision_stock() {
    let basis = layout(b"one");
    let water = |umol| {
        StreamInventory::new(
            &basis,
            [(
                ComponentIx(3),
                MaterialAmount::Species {
                    umol,
                    carry_nmol: 0,
                },
            )],
            [],
        )
        .unwrap()
    };
    let feeds = [water(i64::MAX), water(1)];
    assert_eq!(
        StreamInventory::mix(&basis, &feeds),
        Err(InventoryError::Overflow)
    );
    assert_eq!(
        StreamInventory::mix(&layout(b"revised"), &feeds),
        Err(InventoryError::LayoutMismatch)
    );
    assert!(matches!(
        feeds[0].split(&IntegerApportioner, &[]),
        Err(SplitError::InvalidRecipients)
    ));
}

#[test]
fn fine_splits_conserve_stored_grains_and_each_recipients_physical_share() {
    let basis = layout(b"grain-settlement");
    let ix = ComponentIx(3);
    let legs = [
        RecipientWeight {
            component: ComponentIx(10),
            weight: 1,
        },
        RecipientWeight {
            component: ComponentIx(11),
            weight: 1,
        },
        RecipientWeight {
            component: ComponentIx(12),
            weight: 0,
        },
        RecipientWeight {
            component: ComponentIx(13),
            weight: 1,
        },
    ];
    let inventories = [
        (0, 1),
        (0, 400),
        (1, -600),
        (2, 400),
        (2, -1),
        (17, -999),
        (i64::MAX, -999),
        (i64::MAX, 999),
    ];
    let mut identical_physical_total = Vec::new();
    for (parent_whole, parent_carry) in inventories {
        let parent = StreamInventory::new(
            &basis,
            [(
                ix,
                MaterialAmount::Species {
                    umol: parent_whole,
                    carry_nmol: parent_carry,
                },
            )],
            [],
        )
        .unwrap();
        let split = parent.split(&IntegerApportioner, &legs).unwrap();
        assert_eq!(split.receipts.len(), 1);
        let total = i128::from(parent_whole) * 1000 + i128::from(parent_carry);
        assert_eq!(split.receipts[0].total, total);
        if total == 400 {
            identical_physical_total.push(split.receipts[0].digest());
        }
        let mut sum = (0_i128, 0_i128);
        for (i, (_, child)) in split.children.iter().enumerate() {
            let (whole, carry) = match child.rows().get(&ix) {
                Some(MaterialAmount::Species { umol, carry_nmol }) => (*umol, *carry_nmol),
                None => (0, 0),
                _ => panic!("not a species"),
            };
            let position = [0_i128, 1, -1, 2][i];
            let physical = i128::from(whole) * 1000 + i128::from(carry);
            let expected = if position < 0 {
                0
            } else {
                total / 3 + i128::from(position < total % 3)
            };
            assert_eq!(physical, expected);
            assert!(carry.unsigned_abs() < 1000);
            if i == 2 {
                assert!(child.rows().is_empty());
            }
            sum.0 += i128::from(whole);
            sum.1 += i128::from(carry);
        }
        assert_eq!(sum, (i128::from(parent_whole), i128::from(parent_carry)));
        let children = split
            .children
            .into_iter()
            .map(|(_, child)| child)
            .collect::<Vec<_>>();
        assert_eq!(StreamInventory::mix(&basis, &children).unwrap(), parent);
    }
    // Same total nmol and recipient weights, different whole/carry columns.
    assert_eq!(identical_physical_total.len(), 2);
    assert_ne!(identical_physical_total[0], identical_physical_total[1]);
}
