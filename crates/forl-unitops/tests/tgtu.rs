//! Independent synthetic reaction witnesses, not calibrated TGTU performance.
use forl_balance::closure::{StepMaterials, StreamReactionError};
use forl_balance::molecular_balance::{MolecularModel, audit_molecular_step};
use forl_balance::{ReactionError, ReactionExtent};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, SimTimeNs, SpeciesToken, UnitCardId, UnitCardRef,
    UnitId,
};
use forl_unitops::tgtu::*;

// Sparse and deliberately unrelated to reaction order.
const H2: ComponentIx = ComponentIx(0);
const SO2: ComponentIx = ComponentIx(1);
const CO2: ComponentIx = ComponentIx(2);
const N2: ComponentIx = ComponentIx(3);
const WATER: ComponentIx = ComponentIx(6);
const H2S: ComponentIx = ComponentIx(12);
const S: ComponentIx = ComponentIx(19);
const COS: ComponentIx = ComponentIx(22);
const CS2: ComponentIx = ComponentIx(27);
const SO3: ComponentIx = ComponentIx(31);

fn source() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:tgtu:l1:synthetic@0.1.0").unwrap(),
        digest: Digest32::of("tgtu-source", b"explicit-reagent-priority"),
    }
}

fn layout() -> ComponentLayout {
    let molecule = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("fixture").unwrap(),
    };
    ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("tgtu-layout", b"sparse"),
        },
        vec![
            (H2, molecule("H2", &[(1, 2)])),
            (SO2, molecule("SO2", &[(8, 2), (16, 1)])),
            (CO2, molecule("CO2", &[(6, 1), (8, 2)])),
            (N2, molecule("N2", &[(7, 2)])),
            (WATER, molecule("H2O", &[(1, 2), (8, 1)])),
            (H2S, molecule("H2S", &[(1, 2), (16, 1)])),
            (S, molecule("S", &[(16, 1)])),
            (COS, molecule("COS", &[(6, 1), (8, 1), (16, 1)])),
            (CS2, molecule("CS2", &[(6, 1), (16, 2)])),
            (SO3, molecule("SO3", &[(8, 3), (16, 1)])),
        ],
    )
    .unwrap()
}

fn species() -> TgtuSpecies {
    TgtuSpecies {
        hydrogen_sulfide: H2S,
        sulfur_dioxide: SO2,
        sulfur: S,
        hydrogen: H2,
        water: WATER,
        carbon_dioxide: CO2,
        carbonyl_sulfide: Some(COS),
        carbon_disulfide: Some(CS2),
    }
}

fn targets() -> Vec<TgtuTarget> {
    use TgtuReaction::*;
    [
        SulfurDioxideHydrogenation,
        SulfurHydrogenation,
        CarbonylSulfideHydrolysis,
        CarbonDisulfideHydrolysis,
    ]
    .map(|reaction| TgtuTarget {
        reaction,
        numerator: 1,
        denominator: 1,
    })
    .into()
}

fn domain() -> TgtuDomain {
    TgtuDomain {
        temperature_k: [500.0, 750.0],
        maximum_feed_nmol: None,
    }
}

fn card(layout: &ComponentLayout) -> TgtuCard {
    TgtuCard::new(source(), layout, species(), [N2], targets(), domain()).unwrap()
}

fn feed(layout: &ComponentLayout, rows: &[(ComponentIx, i64, i16)]) -> StreamInventory {
    StreamInventory::new(
        layout,
        rows.iter()
            .map(|&(ix, umol, carry_nmol)| (ix, MaterialAmount::Species { umol, carry_nmol })),
        [],
    )
    .unwrap()
}

fn nmol(stream: &StreamInventory, ix: ComponentIx) -> i128 {
    match stream.rows().get(&ix) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("molecular fixture"),
    }
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("tgtu-weights", b"integer"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (16, 32_000_000),
        ],
    )
    .unwrap()
}

fn assert_closed(
    layout: &ComponentLayout,
    card: &TgtuCard,
    inlet: &StreamInventory,
    run: &TgtuProducts,
) {
    audit_molecular_step(
        &UnitId::parse("TGTU-TEST/REACTOR-1").unwrap(),
        SimTimeNs(0),
        card.reactions().card(),
        layout,
        &weights(),
        &StepMaterials {
            inflows: std::slice::from_ref(inlet),
            outflows: std::slice::from_ref(&run.effluent),
            ..Default::default()
        },
        MolecularModel::Reactions {
            matrix: card.reactions(),
            extents: &run.extents,
        },
    )
    .unwrap();
    assert_eq!(
        inlet.elements(layout).unwrap(),
        run.effluent.elements(layout).unwrap()
    );
    assert_eq!(
        run.report.inlet_sulfur_nmol,
        run.report.outlet_hydrogen_sulfide_nmol + run.report.residual_sulfur_nmol
    );
    assert_eq!(
        run.report.hydrogen_consumed_nmol,
        nmol(inlet, H2) - nmol(&run.effluent, H2)
    );
    assert_eq!(
        nmol(&run.effluent, WATER),
        run.report.water_available_nmol + run.report.water_generated_nmol
            - run.report.water_consumed_nmol
    );
    for row in &run.report.reactions {
        assert!(row.executed_extent_umol <= row.requested_extent_umol);
        assert!(row.reagent_consumed_nmol <= row.reagent_available_nmol);
    }
}

#[test]
fn all_four_reactions_have_independently_known_products() {
    let layout = layout();
    let card = card(&layout);
    let inlet = feed(
        &layout,
        &[
            (SO2, 10, 0),
            (S, 4, 0),
            (COS, 7, 0),
            (CS2, 3, 0),
            (H2, 40, 0),
            (WATER, 20, 0),
            (H2S, 5, 0),
            (CO2, 11, 0),
            (N2, 100, 17),
        ],
    );
    let run = card.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(
        run.extents,
        [
            (0, ReactionExtent(10)),
            (1, ReactionExtent(4)),
            (2, ReactionExtent(7)),
            (3, ReactionExtent(3)),
        ]
    );
    for (ix, expected) in [(H2S, 32), (WATER, 27), (H2, 6), (CO2, 21)] {
        assert_eq!(nmol(&run.effluent, ix), i128::from(expected) * 1000);
    }
    for ix in [SO2, S, COS, CS2] {
        assert_eq!(nmol(&run.effluent, ix), 0);
    }
    assert_eq!(nmol(&run.effluent, N2), 100_017);
    assert_eq!(run.report.inlet_sulfur_nmol, 32_000);
    assert_eq!(run.report.hydrogen_consumed_nmol, 34_000);
    assert_eq!(run.report.water_generated_nmol, 20_000);
    assert_eq!(run.report.water_consumed_nmol, 13_000);
    assert!(!run.report.hydrogen_limited);
    assert!(!run.report.water_limited);
    assert!(!run.report.grain_limited);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn hydrogen_shortage_leaves_real_sulfur_and_priority_changes_allocation() {
    let layout = layout();
    let so2_first = card(&layout);
    let mut order = targets();
    order.swap(0, 1);
    let sulfur_first = TgtuCard::new(source(), &layout, species(), [N2], order, domain()).unwrap();
    let inlet = feed(&layout, &[(SO2, 5, 0), (S, 5, 0), (H2, 6, 0)]);
    let a = so2_first.run(&layout, &inlet, 600.0).unwrap();
    let b = sulfur_first.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(nmol(&a.effluent, H2S), 2000);
    assert_eq!(nmol(&a.effluent, SO2), 3000);
    assert_eq!(nmol(&a.effluent, S), 5000);
    assert_eq!(nmol(&a.effluent, H2), 0);
    assert_eq!(nmol(&b.effluent, H2S), 5000);
    assert_eq!(nmol(&b.effluent, SO2), 5000);
    assert_eq!(nmol(&b.effluent, S), 0);
    assert_eq!(nmol(&b.effluent, H2), 1000);
    assert!(a.report.hydrogen_limited && b.report.hydrogen_limited);
    assert_eq!(a.report.hydrogen_demand_nmol, 20_000);
    assert_eq!(b.report.hydrogen_demand_nmol, 20_000);
    assert_ne!(
        so2_first.configuration_digest(),
        sulfur_first.configuration_digest()
    );
    assert_closed(&layout, &so2_first, &inlet, &a);
    assert_closed(&layout, &sulfur_first, &inlet, &b);
}

#[test]
fn generated_water_is_available_only_to_later_hydrolysis() {
    let layout = layout();
    let hydrogenation_first = card(&layout);
    let mut order = targets();
    order.rotate_left(2);
    let hydrolysis_first =
        TgtuCard::new(source(), &layout, species(), [N2], order, domain()).unwrap();
    let inlet = feed(
        &layout,
        &[(SO2, 2, 0), (COS, 3, 0), (CS2, 1, 0), (H2, 6, 0)],
    );
    let a = hydrogenation_first.run(&layout, &inlet, 600.0).unwrap();
    let b = hydrolysis_first.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(nmol(&a.effluent, H2S), 5000);
    assert_eq!(nmol(&a.effluent, COS), 0);
    assert_eq!(nmol(&a.effluent, CS2), 1000);
    assert_eq!(nmol(&a.effluent, WATER), 1000);
    assert_eq!(a.report.reactions[2].reagent_available_nmol, 4000);
    assert_eq!(a.report.reactions[3].reagent_available_nmol, 1000);
    assert_eq!(nmol(&b.effluent, H2S), 2000);
    assert_eq!(nmol(&b.effluent, COS), 3000);
    assert_eq!(nmol(&b.effluent, CS2), 1000);
    assert_eq!(nmol(&b.effluent, WATER), 4000);
    assert!(a.report.water_limited && b.report.water_limited);
    assert!(!a.report.hydrogen_limited && !b.report.hydrogen_limited);
    assert_eq!(a.report.water_available_nmol, 0);
    assert_eq!(a.report.water_generated_nmol, 4000);
    assert_eq!(a.report.water_demand_nmol, 5000);
    assert_eq!(a.report.water_consumed_nmol, 3000);
    assert_eq!(b.report.water_consumed_nmol, 0);
    assert_closed(&layout, &hydrogenation_first, &inlet, &a);
    assert_closed(&layout, &hydrolysis_first, &inlet, &b);
}

#[test]
fn water_priority_controls_competing_hydrolysis_without_a_hidden_steam_feed() {
    let layout = layout();
    let cos_first = card(&layout);
    let mut order = targets();
    order.swap(2, 3);
    let cs2_first = TgtuCard::new(source(), &layout, species(), [N2], order, domain()).unwrap();
    let inlet = feed(&layout, &[(COS, 4, 0), (CS2, 3, 0), (WATER, 5, 0)]);
    let a = cos_first.run(&layout, &inlet, 600.0).unwrap();
    let b = cs2_first.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(nmol(&a.effluent, H2S), 4000);
    assert_eq!(nmol(&a.effluent, COS), 0);
    assert_eq!(nmol(&a.effluent, CS2), 3000);
    assert_eq!(nmol(&a.effluent, WATER), 1000);
    assert_eq!(nmol(&b.effluent, H2S), 5000);
    assert_eq!(nmol(&b.effluent, COS), 3000);
    assert_eq!(nmol(&b.effluent, CS2), 1000);
    assert_eq!(nmol(&b.effluent, WATER), 0);
    assert_eq!(a.report.hydrogen_consumed_nmol, 0);
    assert_eq!(a.report.water_generated_nmol, 0);
    assert!(a.report.water_limited && b.report.water_limited);
    assert_closed(&layout, &cos_first, &inlet, &a);
    assert_closed(&layout, &cs2_first, &inlet, &b);
}

#[test]
fn absent_reagents_return_no_conversion_without_losing_sulfur() {
    let layout = layout();
    let card = card(&layout);
    let inlet = feed(&layout, &[(SO2, 5, 0), (S, 3, 0), (COS, 2, 0), (CS2, 1, 0)]);
    let run = card.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(run.effluent, inlet);
    assert!(run.extents.iter().all(|(_, extent)| extent.0 == 0));
    assert!(run.report.hydrogen_limited && run.report.water_limited);
    assert!(!run.report.grain_limited);
    assert_eq!(run.report.inlet_sulfur_nmol, 12_000);
    assert_eq!(run.report.residual_sulfur_nmol, 12_000);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn negative_reagent_carries_cannot_be_spent_as_whole_extents() {
    let layout = layout();
    let card = card(&layout);
    for (reactant, reagent, amount) in [(SO2, H2, 3), (S, H2, 1), (COS, WATER, 1), (CS2, WATER, 2)]
    {
        let inlet = feed(&layout, &[(reactant, 1, 0), (reagent, amount, -1)]);
        let run = card.run(&layout, &inlet, 600.0).unwrap();
        assert_eq!(run.effluent, inlet);
        assert!(run.extents.iter().all(|(_, extent)| extent.0 == 0));
        assert!(run.report.hydrogen_limited || run.report.water_limited);
        assert!(!run.report.grain_limited);
        assert_closed(&layout, &card, &inlet, &run);
    }
}

#[test]
fn signed_carries_are_preserved_and_every_residual_sulfur_atom_is_reported() {
    let layout = layout();
    let card = card(&layout);
    let inlet = feed(
        &layout,
        &[
            (SO2, 5, -1),
            (S, 3, 751),
            (COS, 2, -1),
            (CS2, 1, 999),
            (H2, 20, -50),
            (WATER, 3, 59),
            (H2S, 1, -100),
            (CO2, 1, 1),
        ],
    );
    let run = card.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(
        run.extents,
        [
            (0, ReactionExtent(4)),
            (1, ReactionExtent(3)),
            (2, ReactionExtent(1)),
            (3, ReactionExtent(1))
        ]
    );
    assert_eq!(run.report.inlet_sulfur_nmol, 15_647);
    assert_eq!(run.report.outlet_hydrogen_sulfide_nmol, 10_900);
    assert_eq!(run.report.residual_sulfur_nmol, 4747);
    assert!(run.report.grain_limited);
    assert!(!run.report.hydrogen_limited && !run.report.water_limited);
    for &(ix, _, carry) in &[
        (SO2, 5, -1),
        (S, 3, 751),
        (COS, 2, -1),
        (CS2, 1, 999),
        (H2, 20, -50),
        (WATER, 3, 59),
        (H2S, 1, -100),
        (CO2, 1, 1),
    ] {
        let MaterialAmount::Species { carry_nmol, .. } = run.effluent.rows()[&ix] else {
            panic!("species");
        };
        assert_eq!(carry_nmol, carry);
    }
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn rational_targets_and_zero_targets_remain_binding_with_excess_reagent() {
    let layout = layout();
    let mut limits = targets();
    limits[0].numerator = 2;
    limits[0].denominator = 3;
    limits[1].numerator = 0;
    let card = TgtuCard::new(source(), &layout, species(), [N2], limits, domain()).unwrap();
    let inlet = feed(&layout, &[(SO2, 10, -1), (S, 100, 0), (H2, 1000, 0)]);
    let run = card.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(run.extents[0].1, ReactionExtent(6));
    assert_eq!(run.extents[1].1, ReactionExtent(0));
    assert_eq!(nmol(&run.effluent, SO2), 3999);
    assert_eq!(nmol(&run.effluent, S), 100_000);
    assert_eq!(nmol(&run.effluent, H2S), 6000);
    assert_eq!(run.report.reactions[0].target_reactant_nmol, 6666);
    assert_eq!(run.report.reactions[0].quantization_residual_nmol, 666);
    assert!(!run.report.hydrogen_limited);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn maximum_stock_conversion_uses_integer_fraction_arithmetic() {
    let layout = layout();
    let mut limits = targets();
    limits[1].numerator = u32::MAX - 1;
    limits[1].denominator = u32::MAX;
    let card = TgtuCard::new(source(), &layout, species(), [N2], limits, domain()).unwrap();
    let inlet = feed(&layout, &[(S, i64::MAX, -1), (H2, i64::MAX, -1)]);
    let run = card.run(&layout, &inlet, 600.0).unwrap();
    let actual = i128::from(i64::MAX) * 1000 - 1;
    let expected = actual * i128::from(u32::MAX - 1) / i128::from(u32::MAX) / 1000;
    assert_eq!(i128::from(run.extents[1].1.0), expected);
    assert_eq!(nmol(&run.effluent, H2S), expected * 1000);
    assert_eq!(nmol(&run.effluent, S), actual - expected * 1000);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn product_overflow_refuses_atomically_and_relays_the_balance_error() {
    let layout = layout();
    let card = card(&layout);
    for (rows, component) in [
        (vec![(S, 1, 0), (H2, 1, 0), (H2S, i64::MAX, 0)], H2S),
        (vec![(SO2, 1, 0), (H2, 3, 0), (WATER, i64::MAX, 0)], WATER),
        (vec![(COS, 1, 0), (WATER, 1, 0), (CO2, i64::MAX, 0)], CO2),
    ] {
        let inlet = feed(&layout, &rows);
        let original = inlet.clone();
        let error = card.run(&layout, &inlet, 600.0).unwrap_err();
        assert_eq!(error.refusal_code(), Some(102));
        assert_eq!(error.raised_by(), "forl-balance");
        assert_eq!(
            error,
            TgtuError::StreamReaction(StreamReactionError::Reaction(
                ReactionError::AmountOutOfRange(component)
            ))
        );
        assert_eq!(inlet, original);
    }
}

#[test]
fn physical_feed_capacity_includes_signed_carries_and_inert_stock() {
    let layout = layout();
    let card = TgtuCard::new(
        source(),
        &layout,
        species(),
        [N2],
        targets(),
        TgtuDomain {
            maximum_feed_nmol: Some(5000),
            ..domain()
        },
    )
    .unwrap();
    let exact = feed(&layout, &[(SO2, 1, 0), (H2, 3, -1), (N2, 1, 1)]);
    let run = card.run(&layout, &exact, 600.0).unwrap();
    assert_closed(&layout, &card, &exact, &run);
    let over = feed(&layout, &[(SO2, 1, 0), (H2, 3, 0), (N2, 1, 1)]);
    let error = card.run(&layout, &over, 600.0).unwrap_err();
    assert_eq!(
        error,
        TgtuError::CapacityExceeded {
            actual_nmol: 5001,
            maximum_nmol: 5000
        }
    );
    assert_eq!(error.refusal_code(), Some(111));
}

#[test]
fn optional_reactions_keep_stable_indices_and_excluded_species_refuse() {
    let layout = layout();
    let partial_species = TgtuSpecies {
        carbonyl_sulfide: None,
        ..species()
    };
    let partial_targets: Vec<_> = targets()
        .into_iter()
        .filter(|target| target.reaction != TgtuReaction::CarbonylSulfideHydrolysis)
        .collect();
    let card = TgtuCard::new(
        source(),
        &layout,
        partial_species,
        [N2],
        partial_targets,
        domain(),
    )
    .unwrap();
    let inlet = feed(&layout, &[(CS2, 3, 0), (WATER, 6, 0)]);
    let run = card.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(
        run.extents,
        [
            (0, ReactionExtent(0)),
            (1, ReactionExtent(0)),
            (3, ReactionExtent(3))
        ]
    );
    assert_eq!(nmol(&run.effluent, H2S), 6000);
    assert_eq!(nmol(&run.effluent, CO2), 3000);
    assert_closed(&layout, &card, &inlet, &run);
    let excluded = feed(&layout, &[(COS, 1, 0)]);
    assert_eq!(
        card.run(&layout, &excluded, 600.0).unwrap_err(),
        TgtuError::UnexpectedComponent(COS)
    );

    let simple_species = TgtuSpecies {
        carbonyl_sulfide: None,
        carbon_disulfide: None,
        ..species()
    };
    let simple_targets = targets().into_iter().take(2).collect();
    let simple = TgtuCard::new(
        source(),
        &layout,
        simple_species,
        [N2],
        simple_targets,
        domain(),
    )
    .unwrap();
    let inlet = feed(&layout, &[(SO2, 2, 0), (H2, 6, 0)]);
    let run = simple.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(run.extents.len(), 2);
    assert_eq!(nmol(&run.effluent, H2S), 2000);
    assert_closed(&layout, &simple, &inlet, &run);
}

#[test]
fn unsupported_sulfur_and_traces_cannot_disappear_through_inert_roles() {
    let layout = layout();
    let card = card(&layout);
    let unsupported = feed(&layout, &[(SO3, 1, 0)]);
    assert_eq!(
        card.run(&layout, &unsupported, 600.0).unwrap_err(),
        TgtuError::UnexpectedComponent(SO3)
    );
    assert!(matches!(
        TgtuCard::new(source(), &layout, species(), [SO3], targets(), domain()),
        Err(TgtuError::NonInertComponent(SO3))
    ));
    let traces = StreamInventory::new(&layout, [], [(TraceAccount::SodiumChloride, 1)]).unwrap();
    assert_eq!(
        card.run(&layout, &traces, 600.0).unwrap_err(),
        TgtuError::TraceInventory
    );
    assert!(matches!(
        TgtuCard::new(source(), &layout, species(), [N2, N2], targets(), domain()),
        Err(TgtuError::DuplicateComponent(N2))
    ));
}

#[test]
fn invalid_species_targets_and_domains_refuse_at_admission() {
    let layout = layout();
    let wrong = TgtuSpecies {
        hydrogen_sulfide: N2,
        ..species()
    };
    assert!(matches!(
        TgtuCard::new(source(), &layout, wrong, [], targets(), domain()),
        Err(TgtuError::WrongSpecies(N2))
    ));
    let duplicate = TgtuSpecies {
        carbonyl_sulfide: Some(H2S),
        ..species()
    };
    assert!(matches!(
        TgtuCard::new(source(), &layout, duplicate, [], targets(), domain()),
        Err(TgtuError::DuplicateComponent(H2S))
    ));
    let mut incomplete = targets();
    incomplete.pop();
    assert!(matches!(
        TgtuCard::new(source(), &layout, species(), [], incomplete, domain()),
        Err(TgtuError::InvalidCard)
    ));
    let mut repeated = targets();
    repeated[1] = repeated[0];
    assert!(matches!(
        TgtuCard::new(source(), &layout, species(), [], repeated, domain()),
        Err(TgtuError::InvalidCard)
    ));
    for (numerator, denominator) in [(1, 0), (2, 1)] {
        let mut invalid = targets();
        invalid[0].numerator = numerator;
        invalid[0].denominator = denominator;
        assert!(matches!(
            TgtuCard::new(source(), &layout, species(), [], invalid, domain()),
            Err(TgtuError::InvalidCard)
        ));
    }
    for temperature_k in [
        [750.0, 500.0],
        [f64::NAN, 700.0],
        [500.0, f64::INFINITY],
        [0.0, 500.0],
    ] {
        assert!(matches!(
            TgtuCard::new(
                source(),
                &layout,
                species(),
                [],
                targets(),
                TgtuDomain {
                    temperature_k,
                    ..domain()
                }
            ),
            Err(TgtuError::InvalidCard)
        ));
    }
}

#[test]
fn empty_and_sulfur_free_feeds_preserve_inventory_but_still_check_temperature() {
    let layout = layout();
    let card = card(&layout);
    for inlet in [
        feed(&layout, &[]),
        feed(&layout, &[(H2, 5, -1), (WATER, 7, 27), (N2, 2, 91)]),
    ] {
        for temperature in [f64::NAN, f64::INFINITY, 0.0, 499.99, 750.01] {
            assert_eq!(
                card.run(&layout, &inlet, temperature).unwrap_err(),
                TgtuError::OutsideDomain
            );
        }
        for temperature in [500.0, 750.0] {
            let run = card.run(&layout, &inlet, temperature).unwrap();
            assert_eq!(run.effluent, inlet);
            assert_eq!(run.report.inlet_sulfur_nmol, 0);
            assert_eq!(run.report.hydrogen_demand_nmol, 0);
            assert_eq!(run.report.water_demand_nmol, 0);
            assert!(
                !run.report.hydrogen_limited
                    && !run.report.water_limited
                    && !run.report.grain_limited
            );
            assert_closed(&layout, &card, &inlet, &run);
        }
    }
}

#[test]
fn canonical_targets_rebind_and_replay_preserve_complete_results() {
    let layout = layout();
    let card = card(&layout);
    let mut equivalent = targets();
    for target in &mut equivalent {
        target.numerator = 17;
        target.denominator = 17;
    }
    let equivalent =
        TgtuCard::new(source(), &layout, species(), [N2], equivalent, domain()).unwrap();
    assert_eq!(
        card.configuration_digest(),
        equivalent.configuration_digest()
    );
    let replacement = UnitCardRef {
        digest: Digest32::of("tgtu-rebound", b"network"),
        ..source()
    };
    let rebound = card.clone().rebind(&layout, replacement.clone()).unwrap();
    assert_eq!(rebound.reactions().card(), &replacement);
    assert_eq!(card.configuration_digest(), rebound.configuration_digest());
    let inlet = feed(
        &layout,
        &[(SO2, 7, -5), (CS2, 9, 23), (H2, 15, -1), (WATER, 3, 0)],
    );
    let first = card.run(&layout, &inlet, 600.0).unwrap();
    let second = rebound.run(&layout, &inlet, 600.0).unwrap();
    assert_eq!(first.extents, second.extents);
    assert_eq!(first.effluent, second.effluent);
    assert_eq!(first.report, second.report);
    assert_closed(&layout, &rebound, &inlet, &second);
    let mut invented = second.extents.clone();
    invented[0].1.0 += 1;
    assert!(
        audit_molecular_step(
            &UnitId::parse("TGTU-TEST/REACTOR-1").unwrap(),
            SimTimeNs(0),
            rebound.reactions().card(),
            &layout,
            &weights(),
            &StepMaterials {
                inflows: std::slice::from_ref(&inlet),
                outflows: std::slice::from_ref(&second.effluent),
                ..Default::default()
            },
            MolecularModel::Reactions {
                matrix: rebound.reactions(),
                extents: &invented
            },
        )
        .is_err()
    );
}

#[test]
fn signed_resource_boundary_grid_closes_with_both_hydrolysis_reactions() {
    let layout = layout();
    let card = card(&layout);
    for hydrogen in [0, 1, 3, 5, 12] {
        for water in [0, 1, 2, 5] {
            for carry in [-999, -1, 0, 1, 999] {
                let inlet = feed(
                    &layout,
                    &[
                        (SO2, 3, carry),
                        (S, 1, carry),
                        (COS, 2, carry),
                        (CS2, 2, carry),
                        (H2, hydrogen + 1, carry),
                        (WATER, water + 1, carry),
                        (H2S, 1, carry),
                    ],
                );
                let run = card.run(&layout, &inlet, 600.0).unwrap();
                assert_closed(&layout, &card, &inlet, &run);
            }
        }
    }
}
