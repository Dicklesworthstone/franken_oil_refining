//! A mixer hands on what forl-stream refuses, with its code and its crate, and does not wrap or saturate.

use forl_unitops::network::*;

const METHANE: ComponentIx = ComponentIx(0);
const OIL: ComponentIx = ComponentIx(1);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("relay-test-reference", b"one"))
}

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("relay-test-layout", b"two-slots"),
    };
    ComponentLayout::new(
        revision.clone(),
        vec![
            (
                METHANE,
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("CH4").unwrap(),
                    atoms: vec![(1, 4), (6, 1)].into(),
                    standard_state: ReferenceKind::parse("gas").unwrap(),
                },
            ),
            (
                OIL,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("synthetic-cut").unwrap(),
                    characterization: revision,
                },
            ),
        ],
    )
    .unwrap()
}

fn two_way_mixer() -> Mixer {
    let card = EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:header:l0:relay-fixture@1.0.0").unwrap(),
            digest: Digest32::of("relay-test-card", b"mixer"),
        },
        reference(),
        0,
    )
    .unwrap();
    Mixer::new(card, 2).unwrap()
}

fn stream(
    layout: &ComponentLayout,
    row: (ComponentIx, MaterialAmount),
    salt_nmol: i64,
) -> ProcessStream {
    ProcessStream {
        inventory: StreamInventory::new(layout, [row], [(TraceAccount::SodiumChloride, salt_nmol)])
            .unwrap(),
        enthalpy: TotalEnthalpy::sum(reference(), &[]).unwrap(),
    }
}

fn methane(umol: i64) -> (ComponentIx, MaterialAmount) {
    let amount = MaterialAmount::Species {
        umol,
        carry_nmol: 0,
    };
    (METHANE, amount)
}

fn oil(carbon_umol: i64) -> (ComponentIx, MaterialAmount) {
    let amount = MaterialAmount::Attributed {
        bulk_umol: [carbon_umol, 0, 0, 0, 0, 0, 0],
        ash_ug: 0,
    };
    (OIL, amount)
}

#[test]
fn an_amount_too_large_for_a_stream_keeps_the_streams_refusal() {
    let layout = layout();
    let mixer = two_way_mixer();
    // One grain more than an account can hold: of a molecule, of an element of a cut, and of a salt.
    for (first, second) in [
        (
            stream(&layout, methane(i64::MAX), 1),
            stream(&layout, methane(1), 1),
        ),
        (
            stream(&layout, oil(i64::MAX), 1),
            stream(&layout, oil(1), 1),
        ),
        (
            stream(&layout, methane(1), i64::MAX),
            stream(&layout, methane(1), 1),
        ),
    ] {
        let feeds = [first, second];
        let native =
            StreamInventory::mix(&layout, &feeds.clone().map(|feed| feed.inventory)).unwrap_err();
        assert_eq!(native, InventoryError::Overflow);
        let relayed = mixer.evaluate(&layout, &feeds, &[]).unwrap_err();
        assert_eq!(relayed.refusal_code(), Some(102));
        assert_eq!(relayed.raised_by(), "forl-stream");
        assert_eq!(relayed, NetworkKernelError::Inventory(native));
    }
    // One grain less fits, so the refusal comes from the amount and from nothing else.
    let feeds = [
        stream(&layout, methane(i64::MAX - 1), 1),
        stream(&layout, methane(1), 1),
    ];
    let mixed = mixer.evaluate(&layout, &feeds, &[]).unwrap();
    assert_eq!(
        mixed.outlets[0].inventory.rows()[&METHANE],
        methane(i64::MAX).1
    );
}
