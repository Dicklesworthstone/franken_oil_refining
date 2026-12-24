//! A map between bases that loses one unit of any column is refused as nonconservative: 104, exit 3.
use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_basis::{
    ColumnSplit, ComponentIx, ExactApportioner, RecipientWeight, StructuralInventory,
    StructuralMapError,
};
use forl_types::{Digest32, FixKind, Refusal};
use forl_unitops::hydrotreater::HydrotreaterError;

/// The integer rule, except that one unit of this column gets lost.
struct Leak(Option<Digest32>);

impl ExactApportioner for Leak {
    type Receipt = ApportionmentReceipt;
    type Error = ApportionmentError;
    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<Self::Receipt>, Self::Error> {
        let mut split = IntegerApportioner.apportion(column, total, recipients)?;
        if self.0 == Some(column) {
            *split.amounts.iter_mut().max().unwrap() -= 1;
        }
        Ok(split)
    }
}

/// Sulfur in three parts: refractory, easy, and the rest that has no name.
#[test]
fn a_map_that_drops_one_unit_of_any_part_is_nonconservative() {
    let parent = StructuralInventory {
        total: 100,
        subaccounts: [31, 22],
    };
    let named = [b"refractory".as_slice(), b"easy"].map(|part| Digest32::of("test.sulfur", part));
    let rest = Digest32::of("test.sulfur", b"rest");
    let recipients = [(1, 1), (2, 3), (3, 3)].map(|(component, weight)| RecipientWeight {
        component: ComponentIx(component),
        weight,
    });
    let prolong = |leak| parent.prolong(&Leak(leak), named, rest, &recipients);
    let children = prolong(None).unwrap().children;
    let sum = |amount: fn(&StructuralInventory<2>) -> i64| {
        children.iter().map(|(_, child)| amount(child)).sum::<i64>()
    };
    assert_eq!(
        [
            sum(|child| child.total),
            sum(|child| child.subaccounts[0]),
            sum(|child| child.subaccounts[1])
        ],
        [100, 31, 22]
    );
    for column in [named[0], named[1], rest] {
        let error = prolong(Some(column)).unwrap_err();
        assert_eq!(error, StructuralMapError::InvalidSplit);
        // The basis crate gives its error no number. The hydrotreater, which uses the map, does.
        let error = HydrotreaterError::Structural(error);
        assert_eq!(error.refusal_code(), Some(104));
        let refusal = Refusal::new(
            104,
            error.subcase(),
            error.raised_by(),
            format!("{error:?}"),
        )
        .unwrap();
        assert_eq!(refusal.key(), "nonconservative_basis_map");
        assert_eq!(refusal.raised_by(), "forl-basis");
        assert_eq!(refusal.exit().value(), 3);
        assert_eq!(refusal.fix(), &FixKind::FixBasisMap);
    }
}
