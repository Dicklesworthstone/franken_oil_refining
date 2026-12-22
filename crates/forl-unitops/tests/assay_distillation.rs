//! Independent draw and inventory checks against the measured example.
#[allow(dead_code)]
#[path = "../examples/assay_distillation.rs"]
mod example;

use forl_assay::{AsOf, Digest32, ReferenceKind, SimTimeNs};
use forl_balance::IntegerApportioner;
use forl_basis::{ComponentIx, ComponentKind, RecipientWeight, TbpBasisPair};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::SpeciesToken;
use forl_unitops::cdu::{
    CutError, Draw, FeedAccount,
    assay::{AssayChargeError, AssayedCharge, AtmosphericCutpoints},
};

fn bounds(last: i16) -> AtmosphericCutpoints {
    AtmosphericCutpoints::new([-50, 150, 150, 200, last]).unwrap()
}

#[test]
fn operating_cutpoints_recover_known_mass_yields_and_preserve_the_open_ended_bottoms() {
    let (book, batch, basis, axis) = example::fixture();
    let cutoff = AsOf::at(axis, SimTimeNs(7)).unwrap();
    let revision = book
        .select("grade:synthetic-medium", &batch, SimTimeNs(0), &cutoff)
        .unwrap();
    let cut = revision
        .cut_at(SimTimeNs(0), &cutoff, &basis, &IntegerApportioner)
        .unwrap();
    let empty = StreamInventory::new(cut.layout(), [], []).unwrap();
    let charge = AssayedCharge::from_cut(&cut, &empty).unwrap();
    assert_eq!(charge.revision_digest(), revision.digest());
    assert_eq!(charge.projection_digest(), cut.digest());

    let weights = AtomicWeights::new(
        Digest32::from_bytes([1; 32]),
        &[(1, 1_000_000), (6, 12_000_000)],
    )
    .unwrap();
    for (last, expected) in [
        (250, [0, 20, 0, 25, 30, 25, 0]),
        (200, [0, 20, 0, 25, 0, 55, 0]),
    ] {
        let products = charge.distill(bounds(last), []).unwrap();
        for (draw, units) in Draw::ALL.into_iter().zip(expected) {
            let elements = products.stream(draw).elements(cut.layout()).unwrap();
            assert_eq!(
                weights.mass_fg(&elements).unwrap(),
                i128::from(units) * 14_000_000_000,
                "{draw:?}"
            );
        }
        let residue = cut.residue_slot().unwrap();
        assert_eq!(
            products.stream(Draw::AtmosphericResidue).rows()[&residue],
            charge.inventory().rows()[&residue]
        );
        assert_eq!(
            &StreamInventory::mix(cut.layout(), &products.streams).unwrap(),
            charge.inventory()
        );
    }
    assert_eq!(
        charge.distill(bounds(255), []).unwrap_err(),
        AssayChargeError::BeyondMeasuredEndpoint {
            requested_c: 255,
            endpoint_c: 250
        }
    );
    for unsupported in [
        [-50, 151, 155, 200, 250],
        [-50, 160, 150, 200, 250],
        [-55, 150, 150, 200, 250],
    ] {
        assert_eq!(
            AtmosphericCutpoints::new(unsupported),
            Err(AssayChargeError::InvalidCutpoints)
        );
    }
}

#[test]
fn measured_hydrocarbon_is_protected_and_named_material_has_its_own_draw_recovery() {
    let (book, batch, _, axis) = example::fixture();
    let cutoff = AsOf::at(axis, SimTimeNs(7)).unwrap();
    let revision = book
        .select("grade:synthetic-medium", &batch, SimTimeNs(0), &cutoff)
        .unwrap();
    let basis = TbpBasisPair::new(
        &revision.evidence().method,
        &[ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse("H2O").unwrap(),
            atoms: vec![(1, 2), (8, 1)].into(),
            standard_state: ReferenceKind::parse("liquid").unwrap(),
        }],
    )
    .unwrap();
    let cut = revision
        .cut_at(SimTimeNs(0), &cutoff, &basis, &IntegerApportioner)
        .unwrap();
    let layout = cut.layout();
    let water = basis.coarse().slots().last().unwrap().0;
    let companion = StreamInventory::new(
        layout,
        [(
            water,
            MaterialAmount::Species {
                umol: 3,
                carry_nmol: -37,
            },
        )],
        [(TraceAccount::SodiumChloride, 5)],
    )
    .unwrap();
    let charge = AssayedCharge::from_cut(&cut, &companion).unwrap();
    let residue = cut.residue_slot().unwrap();
    let bound = TraceAccount::OrganicChlorine(residue);
    let forbidden = StreamInventory::new(layout, [], [(bound, 1)]).unwrap();
    assert_eq!(
        AssayedCharge::from_cut(&cut, &forbidden).unwrap_err(),
        AssayChargeError::AssayAccountOverride(residue)
    );
    let forbidden =
        StreamInventory::new(layout, [(residue, charge.inventory().rows()[&residue])], []).unwrap();
    assert_eq!(
        AssayedCharge::from_cut(&cut, &forbidden).unwrap_err(),
        AssayChargeError::AssayAccountOverride(residue)
    );
    assert_eq!(
        charge
            .cut_card(
                bounds(250),
                [(FeedAccount::Component(residue), Draw::Naphtha.exclusive())]
            )
            .unwrap_err(),
        AssayChargeError::AssayAccountOverride(residue)
    );
    assert_eq!(
        charge.distill(bounds(250), []).unwrap_err(),
        AssayChargeError::Cut(CutError::MissingRecovery(FeedAccount::Component(water)))
    );

    let card = charge
        .cut_card(
            bounds(250),
            [
                (FeedAccount::Component(water), Draw::SourWater.exclusive()),
                (
                    FeedAccount::FreeTrace(TraceAccount::SodiumChloride),
                    Draw::SourWater.exclusive(),
                ),
            ],
        )
        .unwrap();
    let products = card.run(layout, charge.inventory()).unwrap();
    let aqueous = products.stream(Draw::SourWater);
    assert_eq!(
        aqueous.elements(layout).unwrap(),
        companion.elements(layout).unwrap()
    );
    assert_eq!(aqueous.traces()[&TraceAccount::SodiumChloride], 5);
    let recipients = [
        RecipientWeight {
            component: ComponentIx(0),
            weight: 1,
        },
        RecipientWeight {
            component: ComponentIx(1),
            weight: 3,
        },
    ];
    let divided = charge
        .inventory()
        .split(&IntegerApportioner, &recipients)
        .unwrap();
    for (_, parcel) in divided.children {
        let products = card.run(layout, &parcel).unwrap();
        let recovered = StreamInventory::mix(layout, &products.streams).unwrap();
        assert_eq!(
            recovered.elements(layout).unwrap(),
            parcel.elements(layout).unwrap()
        );
        assert_eq!(recovered.traces(), parcel.traces());
    }
}
