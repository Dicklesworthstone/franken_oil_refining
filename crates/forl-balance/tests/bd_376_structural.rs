use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::{ComponentIx, RecipientWeight, StructuralInventory, StructuralMapError};
use forl_types::Digest32;

fn column(name: &str) -> Digest32 {
    Digest32::of("fixture.layout-v1.column", name.as_bytes())
}

fn recipients(values: &[u64]) -> Vec<RecipientWeight> {
    values
        .iter()
        .enumerate()
        .map(|(i, &weight)| RecipientWeight {
            component: ComponentIx(i as u32),
            weight,
        })
        .collect()
}

#[test]
fn refractory_sulfur_stays_inside_the_child_sulfur_ledger() {
    let parent = StructuralInventory {
        total: 4,
        subaccounts: [3],
    };
    let split = parent
        .prolong(
            &IntegerApportioner,
            [column("refractory S")],
            column("other S"),
            &recipients(&[1, 3, 3, 0, 0]),
        )
        .unwrap();
    let expected = [(1, 1), (2, 1), (1, 1), (0, 0), (0, 0)];
    for ((_, child), (sulfur, refractory)) in split.children.iter().zip(expected) {
        assert_eq!(child.total, sulfur);
        assert_eq!(child.subaccounts, [refractory]);
    }
    assert_eq!(split.receipts[0].total, 3);
    assert_eq!(split.receipts[1].total, 1);
}

#[test]
fn multi_category_carbon_restricts_to_original_inventory() {
    let columns = ["aromatic", "olefinic", "naphthenic", "n-paraffinic"].map(column);
    let shape = recipients(&[1, 3, 3, 0, 0]);
    for total in [9, (1i64 << 54) - 1, i64::MAX] {
        let parent = StructuralInventory {
            total,
            subaccounts: [total / 4, total / 3, 1, 0],
        };
        let projection = parent
            .prolong(&IntegerApportioner, columns, column("other C"), &shape)
            .unwrap();
        let mut restored = StructuralInventory {
            total: 0,
            subaccounts: [0; 4],
        };
        for (_, child) in projection.children {
            assert!(child.subaccounts.iter().sum::<i64>() <= child.total);
            restored.total += child.total;
            for (saved, part) in restored.subaccounts.iter_mut().zip(child.subaccounts) {
                *saved += part;
            }
        }
        assert_eq!(restored, parent);
    }
}

#[test]
fn impossible_or_ambiguous_parents_fail_and_kernel_refusals_propagate() {
    let parts = [column("basic N")];
    let complement = column("other N");
    let outlets = recipients(&[1]);
    for (total, part) in [(-1, 0), (5, -1), (i64::MAX - 1, i64::MAX)] {
        let parent = StructuralInventory {
            total,
            subaccounts: [part],
        };
        assert_eq!(
            parent.prolong(&IntegerApportioner, parts, complement, &outlets),
            Err(StructuralMapError::InvalidParent)
        );
    }
    let parent = StructuralInventory {
        total: 1,
        subaccounts: [1],
    };
    assert_eq!(
        parent.prolong(&IntegerApportioner, parts, parts[0], &outlets),
        Err(StructuralMapError::RepeatedColumn)
    );
    assert_eq!(
        parent.prolong(&IntegerApportioner, parts, complement, &[]),
        Err(StructuralMapError::Apportionment(
            ApportionmentError::ZeroDenominator
        ))
    );
}
