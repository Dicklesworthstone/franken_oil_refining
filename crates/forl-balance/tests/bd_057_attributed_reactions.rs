#[path = "support/attributed_reaction.rs"]
mod fixture;

use fixture::*;
use forl_balance::attributed_reaction::{
    AttributedReactionCard, AttributedReactionError, ReactionCoordinate,
};
use forl_balance::closure::StepMaterials;
use forl_balance::{ReactionColumn, ReactionExtent};
use forl_basis::{ComponentIx, ComponentLayout};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind};

#[test]
fn hds_debits_cut_atoms_and_actual_molecules_with_every_other_account_preserved() {
    let f = Fixture::new();
    let card = f.hds(2);
    let feed = f.feed();
    let output = card
        .apply_to_stream(&f.layout, &feed, &[(7, ReactionExtent(31))])
        .unwrap();
    assert_eq!(output.rows()[&H2], species(38, 300));
    assert_eq!(output.rows()[&H2S], species(34, -250));
    assert_eq!(
        output.rows()[&OIL],
        MaterialAmount::Attributed {
            bulk_umol: [1_000, 2_062, 69, 11, 5, 2, 1],
            ash_ug: 7,
        }
    );
    for component in [NH3, OTHER, SOLID] {
        assert_eq!(output.rows()[&component], feed.rows()[&component]);
    }
    assert_eq!(output.traces(), feed.traces());
    assert_eq!(
        output.elements(&f.layout).unwrap(),
        feed.elements(&f.layout).unwrap()
    );
    assert_eq!(card.layout_digest(), f.layout.digest());
    assert_eq!(card.card(), &f.card);
    let materials = StepMaterials {
        inflows: std::slice::from_ref(&feed),
        outflows: std::slice::from_ref(&output),
        ..Default::default()
    };
    assert_eq!(
        card.audit_materials(&f.layout, &materials, &[(7, ReactionExtent(31))])
            .unwrap(),
        card.audit_materials(&f.layout, &materials, &[(7, ReactionExtent(31))])
            .unwrap(),
    );
    assert!(
        card.audit_materials(&f.layout, &materials, &[(7, ReactionExtent(30))])
            .is_err()
    );
}

#[test]
fn preparation_checks_actual_layout_formulas_and_rejects_ambiguous_coordinates() {
    let f = Fixture::new();
    let prepare = |coordinates, coefficients| {
        AttributedReactionCard::admit_in_layout(
            f.card.clone(),
            &f.layout,
            coordinates,
            vec![ReactionColumn {
                index: 7,
                coefficients,
            }],
        )
    };
    let error = prepare(f.coordinates(), vec![-1, 1, 2, -1].into()).unwrap_err();
    // Two hydrogens go in with H2, two come out with H2S, and the cut is given two more.
    let expected = AttributedReactionError::NonConserving {
        reaction: 7,
        residual: [(1, 2)].into(),
    };
    assert_eq!(error, expected);
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(error.subcase(), Some("reaction_matrix_not_conserving"));
    let duplicate = vec![
        ReactionCoordinate::Species(H2),
        ReactionCoordinate::Species(H2),
    ];
    assert_eq!(
        prepare(duplicate, vec![-1, 1].into()).unwrap_err(),
        AttributedReactionError::InvalidCoordinates
    );
    assert!(matches!(
        prepare(vec![atom(H2, 1)], vec![1].into()),
        Err(AttributedReactionError::SpeciesAsAttributed(H2))
    ));
    assert!(matches!(
        prepare(vec![atom(OIL, 17)], vec![1].into()),
        Err(AttributedReactionError::UnsupportedElement(_))
    ));
    let lump_as_species =
        prepare(vec![ReactionCoordinate::Species(SOLID)], vec![1].into()).unwrap_err();
    assert_eq!(lump_as_species.refusal_code(), Some(917));
    assert_eq!(lump_as_species.raised_by(), "forl-basis");
    assert!(matches!(
        prepare(vec![atom(ComponentIx(99), 1)], vec![1].into()),
        Err(AttributedReactionError::UnknownComponent(ComponentIx(99)))
    ));
    assert!(matches!(
        prepare(f.coordinates(), vec![0; 4].into()),
        Err(AttributedReactionError::InvalidReaction(7))
    ));
    assert!(matches!(
        prepare(f.coordinates(), vec![-1, 1].into()),
        Err(AttributedReactionError::InvalidReaction(7))
    ));
}

#[test]
fn availability_uses_signed_nanomole_carries_and_zero_crossings_are_exact() {
    let f = Fixture::new();
    let card = f.hds(1);
    let short = f.replace(&f.feed(), H2, species(1, -1));
    let before = short.digest();
    let error = card
        .apply_to_stream(&f.layout, &short, &[(7, ReactionExtent(1))])
        .unwrap_err();
    assert_eq!(
        error,
        AttributedReactionError::NegativeInventory(ReactionCoordinate::Species(H2))
    );
    assert_eq!(error.refusal_code(), Some(105));
    assert_eq!(error.subcase(), Some("extent_drives_species_negative"));
    assert_eq!(short.digest(), before);
    let enough = f.replace(&short, H2, species(1, 0));
    let output = card
        .apply_to_stream(&f.layout, &enough, &[(7, ReactionExtent(1))])
        .unwrap();
    assert!(!output.rows().contains_key(&H2));
    assert_eq!(output.rows()[&H2S], species(4, -250));
    let tiny_remainder = f.replace(&short, H2, species(1, 1));
    let output = card
        .apply_to_stream(&f.layout, &tiny_remainder, &[(7, ReactionExtent(1))])
        .unwrap();
    assert_eq!(output.rows()[&H2], species(0, 1));
    assert_eq!(
        output.elements(&f.layout).unwrap(),
        tiny_remainder.elements(&f.layout).unwrap()
    );
}

#[test]
fn upper_storage_boundary_is_settled_when_possible_and_other_overflows_refuse() {
    let f = Fixture::new();
    let card = f.hds(1);
    let at_edge = f.replace(&f.feed(), H2S, species(i64::MAX, -1));
    let output = card
        .apply_to_stream(&f.layout, &at_edge, &[(7, ReactionExtent(1))])
        .unwrap();
    assert_eq!(output.rows()[&H2S], species(i64::MAX, 999));
    assert_eq!(
        output.elements(&f.layout).unwrap(),
        at_edge.elements(&f.layout).unwrap()
    );
    let full = f.replace(&at_edge, H2S, species(i64::MAX, 0));
    let before = full.digest();
    assert_eq!(
        card.apply_to_stream(&f.layout, &full, &[(7, ReactionExtent(1))])
            .unwrap_err(),
        AttributedReactionError::AmountOutOfRange(ReactionCoordinate::Species(H2S))
    );
    assert_eq!(full.digest(), before);
    let excessive_h = f.replace(
        &f.feed(),
        OIL,
        MaterialAmount::Attributed {
            bulk_umol: [1_000, i64::MAX, 100, 0, 0, 0, 0],
            ash_ug: 0,
        },
    );
    assert_eq!(
        f.hds(2)
            .apply_to_stream(&f.layout, &excessive_h, &[(7, ReactionExtent(1))])
            .unwrap_err(),
        AttributedReactionError::AmountOutOfRange(atom(OIL, 1))
    );
    let no_sulfur = f.replace(
        &f.feed(),
        OIL,
        MaterialAmount::Attributed {
            bulk_umol: [1_000, 2_000, 0, 0, 0, 0, 0],
            ash_ug: 0,
        },
    );
    assert_eq!(
        card.apply_to_stream(&f.layout, &no_sulfur, &[(7, ReactionExtent(1))])
            .unwrap_err(),
        AttributedReactionError::NegativeInventory(atom(OIL, 16))
    );
}

#[test]
fn net_extents_are_coupled_and_reaction_direction_is_explicit() {
    let f = Fixture::new();
    let card = f.hds(2);
    let original = f.feed();
    let forward = card
        .apply_to_stream(&f.layout, &original, &[(7, ReactionExtent(31))])
        .unwrap();
    let inverse = card
        .apply_to_stream(&f.layout, &forward, &[(7, ReactionExtent(-31))])
        .unwrap();
    assert_eq!(inverse, original);
    let columns = vec![
        ReactionColumn {
            index: 1,
            coefficients: vec![-2, 1, 2, -1].into(),
        },
        ReactionColumn {
            index: 2,
            coefficients: vec![2, -1, -2, 1].into(),
        },
    ];
    let coupled = AttributedReactionCard::admit_in_layout(
        f.card.clone(),
        &f.layout,
        f.coordinates(),
        columns,
    )
    .unwrap();
    let empty = StreamInventory::new(&f.layout, [], []).unwrap();
    // The material primitive checks the coupled net; kinetic feasibility and
    // irreversible direction restrictions belong to the caller's unit model.
    let net_zero = coupled
        .apply_to_stream(
            &f.layout,
            &empty,
            &[(1, ReactionExtent(i64::MAX)), (2, ReactionExtent(i64::MAX))],
        )
        .unwrap();
    assert_eq!(net_zero, empty);
    for bad in [
        vec![],
        vec![(8, ReactionExtent(0))],
        vec![(7, ReactionExtent(0)), (8, ReactionExtent(0))],
    ] {
        assert_eq!(
            card.apply_to_stream(&f.layout, &original, &bad)
                .unwrap_err(),
            AttributedReactionError::ExtentMismatch
        );
    }
}

#[test]
fn card_identity_binds_coordinates_coefficients_and_layout_edition() {
    let f = Fixture::new();
    let first = f.hds(1);
    let other = f.hds(2);
    assert_ne!(first.digest(), other.digest());
    assert_eq!(first.digest(), f.hds(1).digest());
    let foreign = ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("basis").unwrap(),
            digest: Digest32::of("fixture", b"other-edition"),
        },
        f.layout.slots().to_vec(),
    )
    .unwrap();
    // Also when the stream holds too little for the extent: its amounts mean nothing in another layout (RC-17).
    for extent in [0, 1_000] {
        assert_eq!(
            first
                .apply_to_stream(&foreign, &f.feed(), &[(7, ReactionExtent(extent))])
                .unwrap_err(),
            AttributedReactionError::LayoutMismatch
        );
    }
    let foreign_card = AttributedReactionCard::admit_in_layout(
        f.card.clone(),
        &foreign,
        f.coordinates(),
        first.reactions().to_vec(),
    )
    .unwrap();
    assert_ne!(first.digest(), foreign_card.digest());
}

/// §14.5 works this transfer out by hand: n = 2,264,961,399 umol of sulfur leave a boiling range as H2S, and four hydrogens come for each.
#[test]
fn the_worked_desulfurization_closes_to_the_last_femtogram() {
    let f = Fixture::new();
    // With these weights the range weighs the 5,630,789,583,334,908,040 pg that the section gives.
    let weights = AtomicWeights::new(
        f.layout.digest(),
        &[
            (1, 1_007_940),
            (6, 12_011_000),
            (7, 14_007_000),
            (16, 32_060_000),
        ],
    )
    .unwrap();
    let n = 2_264_961_399;
    let oil = |hydrogen, sulfur| MaterialAmount::Attributed {
        bulk_umol: [403_170_347_321, hydrogen, sulfur, 401_998_257, 0, 0, 0],
        ash_ug: 0,
    };
    let feed = StreamInventory::new(
        &f.layout,
        [
            (H2, species(2 * n, 0)),
            (OIL, oil(703_890_596_166, 2_283_227_217)),
        ],
        [],
    )
    .unwrap();
    let product = f
        .hds(2)
        .apply_to_stream(&f.layout, &feed, &[(7, ReactionExtent(n))])
        .unwrap();
    // 2,283,227,217 - n of the sulfur stays, and the hydrogen grows by 2n.
    assert_eq!(product.rows()[&OIL], oil(708_420_518_964, 18_265_818));
    assert_eq!(product.rows()[&H2S], species(n, 0));
    assert!(!product.rows().contains_key(&H2));
    let mass = |stream: &StreamInventory, ix| stream.cut_mass_fg(&f.layout, &weights, ix).unwrap();
    assert_eq!(mass(&feed, OIL), 5_630_789_583_334_908_040_000);
    let change = |ix| mass(&product, ix) - mass(&feed, ix);
    // n(2 H - S), n(2 H + S) and -4n H, in fg.
    assert_eq!(change(OIL), -68_048_772_066_923_880_000);
    assert_eq!(change(H2S), 77_180_552_836_956_120_000);
    assert_eq!(change(H2), -9_131_780_770_032_240_000);
    assert_eq!(change(OIL) + change(H2S) + change(H2), 0);
    // A ledger of whole milligrams for the oil would be 66.92 ug off after this one transfer.
    const MILLIGRAM: i128 = 1_000_000_000_000;
    let oil_mg = change(OIL) / MILLIGRAM;
    assert_eq!(oil_mg, -68_048_772);
    assert_eq!(
        oil_mg * MILLIGRAM + change(H2S) + change(H2),
        66_923_880_000
    );
}
