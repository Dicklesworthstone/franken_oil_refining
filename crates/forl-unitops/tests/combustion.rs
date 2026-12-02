//! Supplied-characterization combustion witnesses; no physical qualification.
use forl_balance::ReactionExtent;
use forl_balance::closure::StepMaterials;
use forl_balance::molecular_balance::{MolecularModel, audit_molecular_step};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, SimTimeNs, SpeciesToken, UnitCardId, UnitCardRef,
    UnitId,
};
use forl_unitops::combustion::*;

// Sparse identities deliberately differ from target priority.
const H2: ComponentIx = ComponentIx(0);
const SO2: ComponentIx = ComponentIx(1);
const CO2: ComponentIx = ComponentIx(2);
const N2: ComponentIx = ComponentIx(3);
const O2: ComponentIx = ComponentIx(4);
const C3H8: ComponentIx = ComponentIx(5);
const WATER: ComponentIx = ComponentIx(6);
const NH3: ComponentIx = ComponentIx(8);
const CO: ComponentIx = ComponentIx(9);
const H2S: ComponentIx = ComponentIx(12);
const CH4: ComponentIx = ComponentIx(15);
const AR: ComponentIx = ComponentIx(20);
const COS: ComponentIx = ComponentIx(22);
const C2H6: ComponentIx = ComponentIx(23);
const C3H6: ComponentIx = ComponentIx(25);
const C4H10: ComponentIx = ComponentIx(31);

fn source() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:combustion:l1:synthetic@0.1.0").unwrap(),
        digest: Digest32::of("combustion-source", b"supplied-targets"),
    }
}

fn layout_with_version(version: &[u8]) -> ComponentLayout {
    let molecule = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("fixture").unwrap(),
    };
    ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("combustion-layout", version),
        },
        vec![
            (H2, molecule("H2", &[(1, 2)])),
            (SO2, molecule("SO2", &[(8, 2), (16, 1)])),
            (CO2, molecule("CO2", &[(6, 1), (8, 2)])),
            (N2, molecule("N2", &[(7, 2)])),
            (O2, molecule("O2", &[(8, 2)])),
            (C3H8, molecule("C3H8", &[(1, 8), (6, 3)])),
            (WATER, molecule("H2O", &[(1, 2), (8, 1)])),
            (NH3, molecule("NH3", &[(1, 3), (7, 1)])),
            (CO, molecule("CO", &[(6, 1), (8, 1)])),
            (H2S, molecule("H2S", &[(1, 2), (16, 1)])),
            (CH4, molecule("CH4", &[(1, 4), (6, 1)])),
            (AR, molecule("Ar", &[(18, 1)])),
            (COS, molecule("COS", &[(6, 1), (8, 1), (16, 1)])),
            (C2H6, molecule("C2H6", &[(1, 6), (6, 2)])),
            (C3H6, molecule("C3H6", &[(1, 6), (6, 3)])),
            (C4H10, molecule("C4H10", &[(1, 10), (6, 4)])),
        ],
    )
    .unwrap()
}

fn layout() -> ComponentLayout {
    layout_with_version(b"sparse-v1")
}

fn species() -> CombustionSpecies {
    CombustionSpecies {
        oxygen: O2,
        water: WATER,
        carbon_dioxide: CO2,
        sulfur_dioxide: SO2,
    }
}

fn hydrocarbon(component: ComponentIx, token: &str, carbon: u16, hydrogen: u16) -> CombustionFuel {
    CombustionFuel::Hydrocarbon {
        component,
        species: SpeciesToken::parse(token).unwrap(),
        carbon,
        hydrogen,
    }
}

fn fuels() -> Vec<CombustionFuel> {
    vec![
        CombustionFuel::Hydrogen(H2),
        CombustionFuel::CarbonMonoxide(CO),
        hydrocarbon(CH4, "CH4", 1, 4),
        hydrocarbon(C2H6, "C2H6", 2, 6),
        hydrocarbon(C3H8, "C3H8", 3, 8),
        hydrocarbon(C3H6, "C3H6", 3, 6),
        hydrocarbon(C4H10, "C4H10", 4, 10),
        CombustionFuel::HydrogenSulfide(H2S),
    ]
}

fn targets(numerator: u32, denominator: u32) -> Vec<CombustionTarget> {
    fuels()
        .iter()
        .map(|fuel| CombustionTarget {
            fuel: fuel.component(),
            numerator,
            denominator,
        })
        .collect()
}

fn domain() -> CombustionDomain {
    CombustionDomain {
        temperature_k: [500.0, 2200.0],
        maximum_feed_nmol: None,
    }
}

fn card(layout: &ComponentLayout) -> CombustionCard {
    CombustionCard::new(
        source(),
        layout,
        species(),
        fuels(),
        [N2, AR],
        targets(1, 1),
        domain(),
    )
    .unwrap()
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

fn nmol(stream: &StreamInventory, component: ComponentIx) -> i128 {
    match stream.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined species fixture"),
    }
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("combustion-weights", b"integer"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (16, 32_000_000),
            (18, 40_000_000),
        ],
    )
    .unwrap()
}

fn assert_closed(
    layout: &ComponentLayout,
    card: &CombustionCard,
    inlet: &StreamInventory,
    run: &CombustionProducts,
) {
    audit_molecular_step(
        &UnitId::parse("COMBUSTION-TEST/BURNER-1").unwrap(),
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
        run.report.inlet_carbon_nmol,
        run.report.outlet_carbon_dioxide_nmol + run.report.residual_carbon_nmol
    );
    assert_eq!(
        run.report.inlet_sulfur_nmol,
        run.report.outlet_sulfur_dioxide_nmol + run.report.residual_sulfur_nmol
    );
    assert_eq!(
        run.report.oxygen_consumed_nmol,
        nmol(inlet, O2) - nmol(&run.effluent, O2)
    );
    for fuel in &run.report.fuels {
        assert_eq!(fuel.residual_fuel_nmol, nmol(&run.effluent, fuel.fuel));
        assert_eq!(
            fuel.inlet_fuel_nmol,
            fuel.consumed_fuel_nmol + fuel.residual_fuel_nmol
        );
    }
}

#[test]
fn hydrocarbons_olefin_hydrogen_co_and_sulfur_have_known_products() {
    let layout = layout();
    let card = card(&layout);
    let inlet = feed(
        &layout,
        &[
            (H2, 8, 0),
            (CO, 10, 0),
            (H2S, 6, 0),
            (CH4, 3, 0),
            (C2H6, 4, 0),
            (C3H8, 2, 0),
            (C3H6, 4, 0),
            (C4H10, 2, 0),
            (O2, 90, 0),
            (WATER, 7, 0),
            (CO2, 11, 0),
            (SO2, 4, 0),
            (N2, 50, 0),
            (AR, 2, 17),
        ],
    );
    let run = card.run(&layout, &inlet, 1600.0).unwrap();
    for (component, amount) in [(O2, 11), (WATER, 69), (CO2, 58), (SO2, 10)] {
        assert_eq!(nmol(&run.effluent, component), 1000 * i128::from(amount));
    }
    for fuel in fuels() {
        assert_eq!(nmol(&run.effluent, fuel.component()), 0);
    }
    assert_eq!(nmol(&run.effluent, AR), 2017);
    assert_eq!(nmol(&run.effluent, N2), 50_000);
    assert_eq!(run.report.oxygen_consumed_nmol, 79_000);
    assert_eq!(
        run.extents,
        vec![
            (H2.0, ReactionExtent(4)),
            (C3H8.0, ReactionExtent(2)),
            (CO.0, ReactionExtent(5)),
            (H2S.0, ReactionExtent(3)),
            (CH4.0, ReactionExtent(3)),
            (C2H6.0, ReactionExtent(2)),
            (C3H6.0, ReactionExtent(2)),
            (C4H10.0, ReactionExtent(1)),
        ]
    );
    assert!(!run.report.oxygen_limited && !run.report.grain_limited);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn flare_eighty_ten_ten_mix_keeps_unburned_carbon_at_ninety_eight_percent() {
    let layout = layout();
    let card = CombustionCard::new(
        source(),
        &layout,
        species(),
        fuels(),
        [N2, AR],
        targets(98, 100),
        domain(),
    )
    .unwrap();
    let inlet = feed(
        &layout,
        &[
            (CH4, 800_000, 0),
            (C2H6, 100_000, 0),
            (H2, 100_000, 0),
            (O2, 2_000_000, 0),
        ],
    );
    let run = card.run(&layout, &inlet, 1600.0).unwrap();
    for (component, amount) in [
        (CO2, 980_000),
        (WATER, 1_960_000),
        (O2, 40_000),
        (CH4, 16_000),
        (C2H6, 2_000),
        (H2, 2_000),
    ] {
        assert_eq!(nmol(&run.effluent, component), 1000 * i128::from(amount));
    }
    assert_eq!(run.report.inlet_carbon_nmol, 1_000_000_000);
    assert_eq!(run.report.residual_carbon_nmol, 20_000_000);
    assert_eq!(run.report.oxygen_consumed_nmol, 1_960_000_000);
    assert!(!run.report.oxygen_limited && !run.report.grain_limited);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn partial_sulfur_conversion_keeps_h2s_and_counts_preexisting_so2_once() {
    let layout = layout();
    let card = CombustionCard::new(
        source(),
        &layout,
        species(),
        fuels(),
        [N2],
        targets(98, 100),
        domain(),
    )
    .unwrap();
    let inlet = feed(
        &layout,
        &[(H2S, 100_000, 0), (SO2, 3_000, 0), (O2, 150_000, 0)],
    );
    let run = card.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(nmol(&run.effluent, H2S), 2_000_000);
    assert_eq!(nmol(&run.effluent, SO2), 101_000_000);
    assert_eq!(nmol(&run.effluent, WATER), 98_000_000);
    assert_eq!(nmol(&run.effluent, O2), 3_000_000);
    assert_eq!(run.report.inlet_sulfur_nmol, 103_000_000);
    assert_eq!(run.report.residual_sulfur_nmol, 2_000_000);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn oxygen_scarcity_obeys_declared_priority_without_changing_reaction_ids() {
    let layout = layout();
    let hydrogen_first = card(&layout);
    let mut priority = targets(1, 1);
    priority.reverse();
    let sulfur_first = CombustionCard::new(
        source(),
        &layout,
        species(),
        fuels(),
        [N2, AR],
        priority,
        domain(),
    )
    .unwrap();
    let inlet = feed(&layout, &[(H2, 6, 0), (H2S, 4, 0), (O2, 3, 0)]);
    let a = hydrogen_first.run(&layout, &inlet, 1600.0).unwrap();
    let b = sulfur_first.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(nmol(&a.effluent, H2), 0);
    assert_eq!(nmol(&a.effluent, H2S), 4_000);
    assert_eq!(nmol(&b.effluent, H2), 6_000);
    assert_eq!(nmol(&b.effluent, H2S), 2_000);
    assert_eq!(nmol(&b.effluent, SO2), 2_000);
    assert_eq!(a.report.oxygen_demand_nmol, 9_000);
    assert_eq!(b.report.oxygen_demand_nmol, 9_000);
    assert!(a.report.oxygen_limited && b.report.oxygen_limited);
    assert_eq!(
        hydrogen_first.reactions().reactions(),
        sulfur_first.reactions().reactions()
    );
    assert_ne!(
        hydrogen_first.configuration_digest(),
        sulfur_first.configuration_digest()
    );
    assert_closed(&layout, &hydrogen_first, &inlet, &a);
    assert_closed(&layout, &sulfur_first, &inlet, &b);
}

#[test]
fn signed_carries_bound_primitive_ethane_extents_on_both_resource_edges() {
    let layout = layout();
    let card = card(&layout);
    // Ethane's primitive integer row is 2 C2H6 + 7 O2 -> 4 CO2 + 6 H2O.
    for fuel_umol in [2, 4, 9] {
        for fuel_carry in [-999, -731, 0, 731, 999] {
            for oxygen_carry in [-999, -731, 0, 731, 999] {
                let inlet = feed(
                    &layout,
                    &[
                        (C2H6, fuel_umol, fuel_carry),
                        (O2, 14, oxygen_carry),
                        (AR, 1, -9),
                    ],
                );
                let run = card.run(&layout, &inlet, 1600.0).unwrap();
                let fuel_nmol = i128::from(fuel_umol) * 1000 + i128::from(fuel_carry);
                let oxygen_nmol = 14_000 + i128::from(oxygen_carry);
                let extent = (fuel_nmol / 2_000).min(oxygen_nmol / 7_000);
                assert_eq!(nmol(&run.effluent, C2H6), fuel_nmol - 2_000 * extent);
                assert_eq!(nmol(&run.effluent, O2), oxygen_nmol - 7_000 * extent);
                assert_eq!(nmol(&run.effluent, CO2), 4_000 * extent);
                assert_eq!(nmol(&run.effluent, WATER), 6_000 * extent);
                assert_eq!(nmol(&run.effluent, AR), 991);
                assert_closed(&layout, &card, &inlet, &run);
            }
        }
    }
}

#[test]
fn no_oxygen_no_fuel_and_disabled_targets_are_real_pass_throughs() {
    let layout = layout();
    let card = card(&layout);
    for rows in [
        vec![],
        vec![
            (O2, 7, -3),
            (N2, 9, 999),
            (WATER, 2, -31),
            (CO2, 3, 5),
            (SO2, 1, 8),
        ],
        vec![(CH4, 3, 17), (H2S, 4, -9)],
    ] {
        let inlet = feed(&layout, &rows);
        let run = card.run(&layout, &inlet, 1600.0).unwrap();
        assert_eq!(run.effluent, inlet);
        assert_eq!(run.report.oxygen_consumed_nmol, 0);
        assert_closed(&layout, &card, &inlet, &run);
    }
    let disabled = CombustionCard::new(
        source(),
        &layout,
        species(),
        fuels(),
        [N2],
        targets(0, 17),
        domain(),
    )
    .unwrap();
    let inlet = feed(&layout, &[(CH4, 3, 17), (H2S, 4, -9), (O2, 30, 0)]);
    let run = disabled.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(run.effluent, inlet);
    assert_eq!(run.report.oxygen_demand_nmol, 0);
    assert!(!run.report.oxygen_limited && !run.report.grain_limited);
    assert_closed(&layout, &disabled, &inlet, &run);
}

#[test]
fn removing_optional_fuels_does_not_renumber_surviving_reaction_columns() {
    let layout = layout();
    let complete = card(&layout);
    let reduced_fuels: Vec<_> = fuels()
        .into_iter()
        .filter(|fuel| [CH4, C2H6].contains(&fuel.component()))
        .collect();
    let reduced_targets: Vec<_> = targets(1, 1)
        .into_iter()
        .filter(|target| [CH4, C2H6].contains(&target.fuel))
        .collect();
    let reduced = CombustionCard::new(
        source(),
        &layout,
        species(),
        reduced_fuels,
        [N2, AR],
        reduced_targets,
        domain(),
    )
    .unwrap();
    assert_eq!(
        reduced
            .reactions()
            .reactions()
            .iter()
            .map(|column| column.index)
            .collect::<Vec<_>>(),
        vec![CH4.0, C2H6.0]
    );
    let inlet = feed(&layout, &[(CH4, 7, 731), (C2H6, 9, -5), (O2, 60, 17)]);
    let a = complete.run(&layout, &inlet, 1600.0).unwrap();
    let b = reduced.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(a.effluent, b.effluent);
    assert_eq!(
        a.extents
            .into_iter()
            .filter(|(index, _)| [CH4.0, C2H6.0].contains(index))
            .collect::<Vec<_>>(),
        b.extents
    );
    assert_closed(&layout, &reduced, &inlet, &b);
    assert_eq!(
        reduced
            .run(&layout, &feed(&layout, &[(H2, 1, 0)]), 1600.0)
            .unwrap_err(),
        CombustionError::UnexpectedComponent(H2)
    );
}

#[test]
fn species_formula_targets_and_spectators_are_validated_before_running() {
    let layout = layout();
    let build = |species, fuels, spectators: Vec<ComponentIx>, targets| {
        CombustionCard::new(
            source(),
            &layout,
            species,
            fuels,
            spectators,
            targets,
            domain(),
        )
    };
    assert!(matches!(
        build(
            CombustionSpecies {
                carbon_dioxide: H2,
                ..species()
            },
            fuels(),
            vec![],
            targets(1, 1)
        ),
        Err(CombustionError::WrongSpecies(H2))
    ));
    assert!(matches!(
        build(
            CombustionSpecies {
                water: O2,
                ..species()
            },
            fuels(),
            vec![],
            targets(1, 1)
        ),
        Err(CombustionError::DuplicateComponent(O2))
    ));
    for bad_fuel in [
        hydrocarbon(CH4, "CH4", 2, 4),
        hydrocarbon(CH4, "wrong-token", 1, 4),
        hydrocarbon(CH4, "CH4", 0, 4),
    ] {
        let mut invalid = fuels();
        invalid[2] = bad_fuel;
        assert!(build(species(), invalid, vec![], targets(1, 1)).is_err());
    }
    let mut duplicate_fuel = fuels();
    duplicate_fuel.push(CombustionFuel::Hydrogen(H2));
    assert!(matches!(
        build(species(), duplicate_fuel, vec![], targets(1, 1)),
        Err(CombustionError::DuplicateComponent(H2))
    ));
    assert!(matches!(
        build(species(), vec![], vec![], vec![]),
        Err(CombustionError::InvalidCard)
    ));
    for (numerator, denominator) in [(1, 0), (2, 1)] {
        assert!(matches!(
            build(species(), fuels(), vec![], targets(numerator, denominator)),
            Err(CombustionError::InvalidCard)
        ));
    }
    let mut missing = targets(1, 1);
    missing.pop();
    assert!(matches!(
        build(species(), fuels(), vec![], missing),
        Err(CombustionError::InvalidCard)
    ));
    let mut duplicate_target = targets(1, 1);
    duplicate_target.push(duplicate_target[0]);
    assert!(matches!(
        build(species(), fuels(), vec![], duplicate_target),
        Err(CombustionError::InvalidCard)
    ));
    let mut unknown_target = targets(1, 1);
    unknown_target[0].fuel = NH3;
    assert!(matches!(
        build(species(), fuels(), vec![], unknown_target),
        Err(CombustionError::InvalidCard)
    ));
    for component in [COS, NH3] {
        assert!(
            matches!(build(species(), fuels(), vec![component], targets(1, 1)),
            Err(CombustionError::NonInertComponent(ix)) if ix == component)
        );
    }
    assert!(matches!(
        build(species(), fuels(), vec![N2, N2], targets(1, 1)),
        Err(CombustionError::DuplicateComponent(N2))
    ));
    assert!(matches!(
        build(species(), fuels(), vec![H2S], targets(1, 1)),
        Err(CombustionError::DuplicateComponent(H2S))
    ));
}

#[test]
fn unknown_sulfur_compounds_and_trace_inventory_cannot_disappear() {
    let layout = layout();
    let card = card(&layout);
    for component in [COS, NH3] {
        assert_eq!(
            card.run(&layout, &feed(&layout, &[(component, 1, 0)]), 1600.0)
                .unwrap_err(),
            CombustionError::UnexpectedComponent(component)
        );
    }
    let trace = StreamInventory::new(&layout, [], [(TraceAccount::SodiumChloride, 1)]).unwrap();
    assert_eq!(
        card.run(&layout, &trace, 1600.0).unwrap_err(),
        CombustionError::TraceInventory
    );
}

#[test]
fn wide_integer_targets_are_exact_and_product_overflow_refuses() {
    let layout = layout();
    let card = CombustionCard::new(
        source(),
        &layout,
        species(),
        fuels(),
        [N2],
        targets(3, 7),
        domain(),
    )
    .unwrap();
    let large_umol = (1_i64 << 53) + 123;
    let inlet = feed(&layout, &[(CH4, large_umol, -731), (O2, i64::MAX, 999)]);
    let run = card.run(&layout, &inlet, 1600.0).unwrap();
    let target_nmol = (i128::from(large_umol) * 1000 - 731) * 3 / 7;
    let burned_umol = target_nmol / 1000;
    assert_eq!(nmol(&run.effluent, CO2), 1000 * burned_umol);
    assert_eq!(nmol(&run.effluent, WATER), 2000 * burned_umol);
    let methane = run
        .report
        .fuels
        .iter()
        .find(|fuel| fuel.fuel == CH4)
        .unwrap();
    assert_eq!(methane.target_fuel_nmol, target_nmol);
    assert_eq!(methane.quantization_residual_nmol, target_nmol % 1000);
    assert_closed(&layout, &card, &inlet, &run);

    let full = CombustionCard::new(
        source(),
        &layout,
        species(),
        fuels(),
        [N2],
        targets(1, 1),
        domain(),
    )
    .unwrap();
    let saturated_product = feed(&layout, &[(CO2, i64::MAX, 0), (CH4, 1, 0), (O2, 2, 0)]);
    assert_eq!(
        full.run(&layout, &saturated_product, 1600.0)
            .unwrap_err()
            .refusal_code(),
        Some(102)
    );
    let disabled = CombustionCard::new(
        source(),
        &layout,
        species(),
        fuels(),
        [N2],
        targets(0, 1),
        domain(),
    )
    .unwrap();
    let maximum = feed(&layout, &[(CH4, i64::MAX, 999), (O2, i64::MAX, 999)]);
    let unchanged = disabled.run(&layout, &maximum, 1600.0).unwrap();
    assert_eq!(unchanged.effluent, maximum);
    assert_closed(&layout, &disabled, &maximum, &unchanged);
}

#[test]
fn capacities_operating_domain_and_foreign_layout_fail_explicitly() {
    let layout = layout();
    let domain = CombustionDomain {
        maximum_feed_nmol: Some(5_001),
        ..domain()
    };
    let card = CombustionCard::new(
        source(),
        &layout,
        species(),
        fuels(),
        [N2],
        targets(1, 1),
        domain,
    )
    .unwrap();
    assert_eq!(card.layout_digest(), layout.digest());
    assert_eq!(card.domain(), domain);
    let boundary = feed(&layout, &[(CH4, 1, 1), (O2, 4, 0)]);
    let run = card.run(&layout, &boundary, 500.0).unwrap();
    assert_closed(&layout, &card, &boundary, &run);
    let over = feed(&layout, &[(CH4, 1, 2), (O2, 4, 0)]);
    assert_eq!(
        card.run(&layout, &over, 1600.0).unwrap_err(),
        CombustionError::CapacityExceeded {
            actual_nmol: 5_002,
            maximum_nmol: 5_001
        }
    );
    let empty = feed(&layout, &[]);
    for temperature in [0.0, f64::NAN, f64::INFINITY, 499.0, 2201.0] {
        assert_eq!(
            card.run(&layout, &empty, temperature).unwrap_err(),
            CombustionError::OutsideDomain
        );
    }
    let foreign = layout_with_version(b"other");
    assert_eq!(
        card.run(&foreign, &feed(&foreign, &[]), 1600.0)
            .unwrap_err(),
        CombustionError::LayoutMismatch
    );
    assert_eq!(
        card.run(&layout, &feed(&foreign, &[]), 1600.0).unwrap_err(),
        CombustionError::LayoutMismatch
    );
    assert!(matches!(
        card.clone().rebind(&foreign, source()),
        Err(CombustionError::LayoutMismatch)
    ));
    for invalid in [[0.0, 1600.0], [1600.0, 500.0], [500.0, f64::NAN]] {
        assert!(matches!(
            CombustionCard::new(
                source(),
                &layout,
                species(),
                fuels(),
                [],
                targets(1, 1),
                CombustionDomain {
                    temperature_k: invalid,
                    maximum_feed_nmol: None
                }
            ),
            Err(CombustionError::InvalidCard)
        ));
    }
}

#[test]
fn canonical_fraction_fuel_order_and_rebinding_keep_deterministic_results() {
    let layout = layout();
    let card = card(&layout);
    let mut reversed_fuels = fuels();
    reversed_fuels.reverse();
    let equivalent = CombustionCard::new(
        source(),
        &layout,
        species(),
        reversed_fuels,
        [AR, N2],
        targets(9, 9),
        domain(),
    )
    .unwrap();
    assert_eq!(
        card.configuration_digest(),
        equivalent.configuration_digest()
    );
    assert_eq!(card.reactions(), equivalent.reactions());
    let replacement = UnitCardRef {
        digest: Digest32::of("combustion-rebound", b"thermal"),
        ..source()
    };
    let rebound = card.clone().rebind(&layout, replacement.clone()).unwrap();
    assert_eq!(rebound.reactions().card(), &replacement);
    assert_eq!(card.configuration_digest(), rebound.configuration_digest());
    let inlet = feed(&layout, &[(CH4, 7, -731), (H2S, 9, 13), (O2, 20, -1)]);
    let a = card.run(&layout, &inlet, 1600.0).unwrap();
    let b = rebound.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(a.effluent, b.effluent);
    assert_eq!(a.extents, b.extents);
    assert_eq!(a.report, b.report);
    assert_closed(&layout, &rebound, &inlet, &b);
}

#[test]
fn independent_replay_rejects_forged_extents_and_atom_balanced_wrong_species() {
    let layout = layout();
    let card = card(&layout);
    let inlet = feed(&layout, &[(CH4, 2, 0), (O2, 6, 0)]);
    let run = card.run(&layout, &inlet, 1600.0).unwrap();
    assert_closed(&layout, &card, &inlet, &run);
    // Replacing two CO2 by two CO and one O2 preserves every atom. It is still
    // not the admitted methane reaction's output for the executed extents.
    let forged = feed(&layout, &[(CO, 2, 0), (WATER, 4, 0), (O2, 3, 0)]);
    let audit = |outlet: &StreamInventory, extents: &[(u32, ReactionExtent)]| {
        audit_molecular_step(
            &UnitId::parse("COMBUSTION-TEST/BURNER-1").unwrap(),
            SimTimeNs(0),
            card.reactions().card(),
            &layout,
            &weights(),
            &StepMaterials {
                inflows: std::slice::from_ref(&inlet),
                outflows: std::slice::from_ref(outlet),
                ..Default::default()
            },
            MolecularModel::Reactions {
                matrix: card.reactions(),
                extents,
            },
        )
    };
    assert!(audit(&forged, &run.extents).is_err());
    let mut forged_extents = run.extents.clone();
    forged_extents
        .iter_mut()
        .find(|(index, _)| *index == CH4.0)
        .unwrap()
        .1
        .0 += 1;
    assert!(audit(&run.effluent, &forged_extents).is_err());
}
