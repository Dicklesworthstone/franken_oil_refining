use forl_balance::ApportionmentError;
use forl_stream::{
    ComponentIx, ComponentKind, ComponentLayout, InventoryError, MaterialAmount, SplitError,
    StreamInventory, TraceAccount,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind};
use forl_unitops::cdu::{CutCard, CutError, Draw, FeedAccount};

const LIGHT: ComponentIx = ComponentIx(2);
const HEAVY: ComponentIx = ComponentIx(9);

fn layout(tag: &[u8]) -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("fixture", tag),
    };
    let slot = |ix, cut| {
        (
            ix,
            ComponentKind::Pseudocomponent {
                cut: ReferenceKind::parse(cut).unwrap(),
                characterization: revision.clone(),
            },
        )
    };
    ComponentLayout::new(
        revision.clone(),
        vec![slot(LIGHT, "light"), slot(HEAVY, "heavy")],
    )
    .unwrap()
}

fn row(n: i64) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol: [n; 7],
        ash_ug: n,
    }
}

#[test]
fn differential_recoveries_close_across_all_ports_and_carry_attached_chlorine() {
    let basis = layout(b"a");
    let cl = TraceAccount::OrganicChlorine(HEAVY);
    let salt = TraceAccount::CalciumChloride;
    let feed = StreamInventory::new(
        &basis,
        [(LIGHT, row(100)), (HEAVY, row(80))],
        [(cl, 12), (salt, 13)],
    )
    .unwrap();
    let card = CutCard::new(
        &basis,
        [
            (FeedAccount::Component(HEAVY), [0, 0, 0, 1, 0, 3, 0]),
            (FeedAccount::FreeTrace(salt), Draw::SourWater.exclusive()),
            (FeedAccount::Component(LIGHT), Draw::Naphtha.exclusive()),
        ],
    )
    .unwrap();
    let products = card.run(&basis, &feed).unwrap();
    assert_eq!(products.stream(Draw::Naphtha).rows()[&LIGHT], row(100));
    assert_eq!(products.stream(Draw::Diesel).rows()[&HEAVY], row(20));
    assert_eq!(
        products.stream(Draw::AtmosphericResidue).rows()[&HEAVY],
        row(60)
    );
    assert_eq!(products.stream(Draw::Diesel).traces()[&cl], 3);
    assert_eq!(products.stream(Draw::AtmosphericResidue).traces()[&cl], 9);
    assert_eq!(products.stream(Draw::SourWater).traces()[&salt], 13);
    assert!(products.stream(Draw::OffGas).rows().is_empty());
    assert_eq!(products.receipts.len(), 18);
    assert_eq!(
        StreamInventory::mix(&basis, &products.streams).unwrap(),
        feed
    );
}

#[test]
fn trace_only_and_empty_feeds_obey_the_same_card() {
    let basis = layout(b"a");
    let cl = TraceAccount::OrganicChlorine(HEAVY);
    let trace_only = StreamInventory::new(&basis, [], [(cl, 5)]).unwrap();
    let card = CutCard::new(
        &basis,
        [(FeedAccount::Component(HEAVY), [0, 1, 1, 0, 0, 0, 0])],
    )
    .unwrap();
    let split = card.run(&basis, &trace_only).unwrap();
    assert_eq!(split.stream(Draw::Naphtha).traces()[&cl], 3);
    assert_eq!(split.stream(Draw::Kerosene).traces()[&cl], 2);
    let empty = StreamInventory::new(&basis, [], []).unwrap();
    let no_flow = card.run(&basis, &empty).unwrap();
    assert!(no_flow.receipts.is_empty());
    assert!(no_flow.streams.iter().all(|s| s == &empty));
}

#[test]
fn unaccounted_stock_and_wrong_layout_are_refused() {
    let basis = layout(b"a");
    let card = CutCard::new(&basis, []).unwrap();
    let cl = TraceAccount::OrganicChlorine(HEAVY);
    for (trace, expected) in [
        (cl, FeedAccount::Component(HEAVY)),
        (
            TraceAccount::Mercury,
            FeedAccount::FreeTrace(TraceAccount::Mercury),
        ),
    ] {
        let feed = StreamInventory::new(&basis, [], [(trace, 1)]).unwrap();
        assert_eq!(
            card.run(&basis, &feed).unwrap_err(),
            CutError::MissingRecovery(expected)
        );
    }
    let other = layout(b"changed");
    let feed = StreamInventory::new(&other, [], []).unwrap();
    for layout in [&other, &basis] {
        assert_eq!(
            card.run(layout, &feed).unwrap_err(),
            CutError::Inventory(InventoryError::LayoutMismatch)
        );
    }
}

#[test]
fn recovery_rows_must_be_unambiguous_and_admissible() {
    let basis = layout(b"a");
    let c = FeedAccount::Component(HEAVY);
    let full = Draw::Diesel.exclusive();
    assert_eq!(
        CutCard::new(&basis, [(c, full), (c, full)]).unwrap_err(),
        CutError::DuplicateRecovery(c)
    );
    assert_eq!(
        CutCard::new(&basis, [(c, [0; 7])]).unwrap_err(),
        CutError::Split(SplitError::Apportionment(
            ApportionmentError::ZeroDenominator
        ))
    );
    assert_eq!(
        CutCard::new(&basis, [(c, [u64::MAX; 7])]).unwrap_err(),
        CutError::Split(SplitError::Apportionment(
            ApportionmentError::DenominatorOverflow
        ))
    );
    let cl = FeedAccount::FreeTrace(TraceAccount::OrganicChlorine(HEAVY));
    assert_eq!(
        CutCard::new(&basis, [(cl, full)]).unwrap_err(),
        CutError::BoundOrganicChlorine(HEAVY)
    );
    let unknown = ComponentIx(43);
    assert_eq!(
        CutCard::new(&basis, [(FeedAccount::Component(unknown), full)]).unwrap_err(),
        CutError::UnknownComponent(unknown)
    );
}
