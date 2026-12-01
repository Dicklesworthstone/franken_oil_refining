use super::*;

#[test]
fn refractory_metadata_is_required_bound_to_material_and_carried_for_the_next_pass() {
    let (layout, weights) = context();
    let input = feed(&layout);
    let c = card(&layout, coefficients(), 1_000_000);
    let missing = RefractorySulfur::new(&layout, &input, [(OIL_A, 0)]).unwrap();
    assert_eq!(
        c.run(&layout, &input, &missing, &weights, conditions())
            .unwrap_err(),
        HydrotreaterError::MissingRefractorySulfur(OIL_B)
    );
    assert_eq!(
        RefractorySulfur::new(&layout, &input, [(OIL_A, 100_001)]).unwrap_err(),
        HydrotreaterError::InvalidRefractorySulfur(OIL_A)
    );
    assert!(RefractorySulfur::new(&layout, &input, [(OIL_A, 0), (OIL_A, 0)]).is_err());
    let initial_hard = sulfur_state(&layout, &input);
    let first = c
        .run(&layout, &input, &initial_hard, &weights, conditions())
        .unwrap();
    assert_eq!(
        c.run(
            &layout,
            &first.effluent,
            &initial_hard,
            &weights,
            conditions()
        )
        .unwrap_err(),
        HydrotreaterError::StaleRefractorySulfur
    );
    let second = c
        .run(
            &layout,
            &first.effluent,
            &first.refractory,
            &weights,
            conditions(),
        )
        .unwrap();
    assert_eq!(second.refractory.amounts_umol()[&OIL_A], 15_000);
    assert_eq!(second.refractory.amounts_umol()[&OIL_B], 62_500);
    assert_eq!(
        input.elements(&layout).unwrap(),
        second.effluent.elements(&layout).unwrap()
    );
}

#[test]
fn bad_cards_uncharacterized_material_and_product_hc_refuse() {
    let (layout, weights) = context();
    let build = |entries: Vec<_>, stoich, bounds, denominator| {
        HydrotreaterCard::new(
            card_ref(),
            &layout,
            entries,
            stoich,
            HdsKinetics::new(coefficients(), domain()).unwrap(),
            bounds,
            denominator,
        )
    };
    let stoich = HdsStoichiometry {
        hydrogen: H2,
        hydrogen_sulfide: H2S,
        hydrogen_per_sulfur: 2,
    };
    assert!(build(roles().into(), stoich, [0.2, 4.0], 0).is_err());
    assert!(
        build(
            roles().into(),
            HdsStoichiometry {
                hydrogen_per_sulfur: 0,
                ..stoich
            },
            [0.2, 4.0],
            1000
        )
        .is_err()
    );
    assert!(
        build(
            roles().into(),
            HdsStoichiometry {
                hydrogen_sulfide: WATER,
                ..stoich
            },
            [0.2, 4.0],
            1000
        )
        .is_err()
    );
    assert!(
        build(
            vec![(METHANE, HydrotreaterComponent::Oil)],
            stoich,
            [0.2, 4.0],
            1000
        )
        .is_err()
    );
    let pseudo_gas = build(
        roles().into(),
        HdsStoichiometry {
            hydrogen: OIL_A,
            ..stoich
        },
        [0.2, 4.0],
        1000,
    )
    .unwrap_err();
    assert_eq!(pseudo_gas.refusal_code(), Some(917));
    // PseudoBoundAsSpecies has no subcase; preserve the basis error verbatim.
    assert_eq!(pseudo_gas.subcase(), None);
    assert_eq!(pseudo_gas.raised_by(), "forl-basis");
    let input = feed(&layout);
    let hard = sulfur_state(&layout, &input);
    let incomplete = build(
        vec![
            (OIL_A, HydrotreaterComponent::Oil),
            (OIL_B, HydrotreaterComponent::Oil),
        ],
        stoich,
        [0.2, 4.0],
        1000,
    )
    .unwrap();
    assert_eq!(
        incomplete
            .run(&layout, &input, &hard, &weights, conditions())
            .unwrap_err(),
        HydrotreaterError::MissingComponent(WATER)
    );
    let tight = build(roles().into(), stoich, [0.2, 2.0], 1000).unwrap();
    assert_eq!(
        tight
            .run(&layout, &input, &hard, &weights, conditions())
            .unwrap_err(),
        HydrotreaterError::ProductHydrogenCarbon(OIL_A)
    );
}
