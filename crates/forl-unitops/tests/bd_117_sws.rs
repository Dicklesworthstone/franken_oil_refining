//! Independently specified synthetic witnesses for the characterized SWS model.
//! These do not establish SWEQ fidelity or calibrated refinery performance.
use forl_balance::ApportionmentError;
use forl_stream::{
    ComponentIx, ComponentKind, ComponentLayout, InventoryError, MaterialAmount, SplitError,
    StreamInventory, TraceAccount,
};
use forl_types::{DependencyRef, Digest32, HostScope, ReferenceKind, SpeciesToken};
use forl_unitops::cdu::CutError;
use forl_unitops::sws::{
    SwsCard, SwsContact, SwsError, SwsProducts, SwsRecoveryPoint, SwsSpecies, SwsSpecification,
};
use std::collections::BTreeSet;

const WATER: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);
const NH3: ComponentIx = ComponentIx(2);
const SALT: ComponentIx = ComponentIx(3);
const OXYGEN: ComponentIx = ComponentIx(4);

fn layout() -> ComponentLayout {
    layout_revision(b"molecular-v1")
}

fn layout_revision(revision: &[u8]) -> ComponentLayout {
    let species = |name, atoms: Vec<_>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic-sws-state").unwrap(),
    };
    ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("synthetic-sws-layout").unwrap(),
            digest: Digest32::of("sws-fixture", revision),
        },
        vec![
            (WATER, species("H2O", vec![(1, 2), (8, 1)])),
            (H2S, species("H2S", vec![(1, 2), (16, 1)])),
            (NH3, species("NH3", vec![(1, 3), (7, 1)])),
            (SALT, species("NaCl", vec![(11, 1), (17, 1)])),
            (OXYGEN, species("O2", vec![(8, 2)])),
        ],
    )
    .unwrap()
}

fn specification() -> SwsSpecification {
    SwsSpecification {
        species: SwsSpecies {
            water: WATER,
            hydrogen_sulfide: H2S,
            ammonia: NH3,
        },
        liquid_inerts: BTreeSet::from([SALT]),
        temperature_k: 390.0,
        pressure_pa: 150_000.0,
        recovery_points: vec![
            SwsRecoveryPoint {
                steam_to_water_molar_ratio: 0.0,
                hydrogen_sulfide_recovery: 0.0,
                ammonia_recovery: 0.0,
            },
            SwsRecoveryPoint {
                steam_to_water_molar_ratio: 0.5,
                hydrogen_sulfide_recovery: 0.75,
                ammonia_recovery: 0.5,
            },
            SwsRecoveryPoint {
                steam_to_water_molar_ratio: 1.0,
                hydrogen_sulfide_recovery: 1.0,
                ammonia_recovery: 0.75,
            },
        ],
        recovery_denominator: 1_000_000,
        maximum_sour_feed_nmol: None,
        maximum_steam_nmol: None,
    }
}

fn amount(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

fn inventory(
    layout: &ComponentLayout,
    rows: impl IntoIterator<Item = (ComponentIx, MaterialAmount)>,
) -> StreamInventory {
    StreamInventory::new(layout, rows, []).unwrap()
}

fn nmol(input: &StreamInventory, component: ComponentIx) -> i128 {
    match input.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        _ => panic!("fixture admits only defined species"),
    }
}

// Independent molecular formulas: H, O, S, N, Na, Cl. This checker never reads
// a producer's claimed removal, transfer total, or element-closure receipt.
fn atoms(input: &StreamInventory) -> [i128; 6] {
    let water = nmol(input, WATER);
    let sulfide = nmol(input, H2S);
    let ammonia = nmol(input, NH3);
    let salt = nmol(input, SALT);
    [
        2 * water + 2 * sulfide + 3 * ammonia,
        water + 2 * nmol(input, OXYGEN),
        sulfide,
        ammonia,
        salt,
        salt,
    ]
}

fn assert_closed(sour: &StreamInventory, steam: &StreamInventory, run: &SwsProducts) {
    for component in [WATER, H2S, NH3, SALT, OXYGEN] {
        assert_eq!(
            nmol(sour, component) + nmol(steam, component),
            nmol(&run.stripped_water, component) + nmol(&run.acid_gas, component),
            "species {component:?}"
        );
    }
    let input = atoms(sour)
        .into_iter()
        .zip(atoms(steam))
        .map(|(a, b)| a + b)
        .collect::<Vec<_>>();
    let output = atoms(&run.stripped_water)
        .into_iter()
        .zip(atoms(&run.acid_gas))
        .map(|(a, b)| a + b)
        .collect::<Vec<_>>();
    assert_eq!(input, output, "independent H/O/S/N/Na/Cl closure");
    for (component, report) in [
        (H2S, run.report.hydrogen_sulfide),
        (NH3, run.report.ammonia),
    ] {
        assert_eq!(report.inlet_nmol, nmol(sour, component) as u128);
        assert_eq!(report.stripped_nmol, nmol(&run.acid_gas, component) as u128);
        assert_eq!(
            report.residual_nmol,
            nmol(&run.stripped_water, component) as u128
        );
        assert_eq!(
            report.inlet_nmol,
            report.stripped_nmol + report.residual_nmol
        );
    }
}

fn nominal_feed(layout: &ComponentLayout) -> StreamInventory {
    inventory(
        layout,
        [
            (WATER, amount(10_000, 0)),
            (H2S, amount(1_000, 0)),
            (NH3, amount(2_000, 0)),
            (SALT, amount(100, 0)),
        ],
    )
}

#[test]
fn supplied_knot_removes_exact_acids_and_accounts_for_real_overhead_steam() {
    let layout = layout();
    let card = SwsCard::new(&layout, specification()).unwrap();
    let sour = nominal_feed(&layout);
    let steam = inventory(&layout, [(WATER, amount(5_000, 0))]);
    let run = card.run(&layout, &sour, &steam).unwrap();

    // Independent recipe: 3/4 of 1000 umol H2S and 1/2 of 2000 umol NH3.
    assert_eq!(nmol(&run.acid_gas, H2S), 750_000);
    assert_eq!(nmol(&run.stripped_water, H2S), 250_000);
    assert_eq!(nmol(&run.acid_gas, NH3), 1_000_000);
    assert_eq!(nmol(&run.stripped_water, NH3), 1_000_000);
    assert_eq!(nmol(&run.stripped_water, WATER), 10_000_000);
    assert_eq!(nmol(&run.acid_gas, WATER), 5_000_000);
    assert_eq!(nmol(&run.stripped_water, SALT), 100_000);
    assert_eq!(nmol(&run.acid_gas, SALT), 0);
    assert_eq!(run.report.steam_to_water_molar_ratio, Some(0.5));
    assert_eq!(run.report.contact, SwsContact::Characterized);
    assert_eq!(run.report.generation_scope, HostScope::OneHost);
    assert_eq!(run.report.hydrogen_sulfide.actual_recovery, Some(0.75));
    assert_eq!(run.report.ammonia.actual_recovery, Some(0.5));
    assert!(!run.receipts.is_empty());
    assert_closed(&sour, &steam, &run);
}

#[test]
fn steam_availability_moves_both_residuals_at_interior_points() {
    let layout = layout();
    let card = SwsCard::new(&layout, specification()).unwrap();
    let sour = nominal_feed(&layout);
    for (steam_umol, h2s_removed_nmol, nh3_removed_nmol) in [
        (2_500, 375_000, 500_000),
        (5_000, 750_000, 1_000_000),
        (7_500, 875_000, 1_250_000),
        (10_000, 1_000_000, 1_500_000),
    ] {
        let steam = inventory(&layout, [(WATER, amount(steam_umol, 0))]);
        let run = card.run(&layout, &sour, &steam).unwrap();
        assert_eq!(nmol(&run.acid_gas, H2S), h2s_removed_nmol);
        assert_eq!(nmol(&run.acid_gas, NH3), nh3_removed_nmol);
        assert_closed(&sour, &steam, &run);
    }
}

#[test]
fn zero_steam_preserves_sour_material_and_empty_feed_does_not_invent_acid() {
    let layout = layout();
    let card = SwsCard::new(&layout, specification()).unwrap();
    let empty = inventory(&layout, []);
    let sour = inventory(
        &layout,
        [
            (WATER, amount(10_000, -500)),
            (H2S, amount(100, -1)),
            (NH3, amount(2, 999)),
        ],
    );
    let run = card.run(&layout, &sour, &empty).unwrap();
    assert_eq!(run.stripped_water, sour);
    assert_eq!(run.acid_gas, empty);
    assert_eq!(run.report.contact, SwsContact::NoSteam);
    assert_eq!(run.report.steam_to_water_molar_ratio, Some(0.0));
    assert_eq!(run.report.hydrogen_sulfide.actual_recovery, Some(0.0));
    assert_closed(&sour, &empty, &run);

    for steam in [empty.clone(), inventory(&layout, [(WATER, amount(5, 250))])] {
        let run = card.run(&layout, &empty, &steam).unwrap();
        assert_eq!(run.stripped_water, empty);
        assert_eq!(run.acid_gas, steam);
        assert_eq!(run.report.contact, SwsContact::NoSourWater);
        assert_eq!(run.report.steam_to_water_molar_ratio, None);
        assert_eq!(run.report.hydrogen_sulfide.actual_recovery, None);
        assert_eq!(run.report.ammonia.actual_recovery, None);
        assert_closed(&empty, &steam, &run);
    }
}

#[test]
fn signed_carries_determine_contact_ratio_and_remain_material_at_split_grain() {
    let layout = layout();
    let mut spec = specification();
    spec.recovery_points[1].hydrogen_sulfide_recovery = 0.5;
    let card = SwsCard::new(&layout, spec).unwrap();
    let sour = inventory(
        &layout,
        [
            (WATER, amount(10, 500)),
            (H2S, amount(1, -1)),
            (NH3, amount(1, 1)),
        ],
    );
    let steam = inventory(&layout, [(WATER, amount(5, 250))]);
    let run = card.run(&layout, &sour, &steam).unwrap();
    // 5250 / 10500 = 1/2. Retained liquid wins both odd-nmol half ties.
    assert_eq!(run.report.steam_to_water_molar_ratio, Some(0.5));
    assert_eq!(nmol(&run.acid_gas, H2S), 499);
    assert_eq!(nmol(&run.stripped_water, H2S), 500);
    assert_eq!(nmol(&run.acid_gas, NH3), 500);
    assert_eq!(nmol(&run.stripped_water, NH3), 501);
    assert_eq!(nmol(&run.acid_gas, WATER), 5250);
    assert_eq!(nmol(&run.stripped_water, WATER), 10500);
    assert_ne!(run.report.hydrogen_sulfide.actual_recovery, Some(0.5));
    assert_closed(&sour, &steam, &run);

    // The whole columns alone also have ratio 1/2, but the physical
    // nanomoles do not: increasing the steam carry must change the model.
    let more_steam = inventory(&layout, [(WATER, amount(5, 500))]);
    let more = card.run(&layout, &sour, &more_steam).unwrap();
    assert!(more.report.hydrogen_sulfide.requested_recovery > 0.5);
    assert!(nmol(&more.acid_gas, H2S) > nmol(&run.acid_gas, H2S));
    assert_closed(&sour, &more_steam, &more);
}

#[test]
fn water_and_steam_capacity_include_actual_carries_and_accept_exact_equality() {
    let layout = layout();
    let sour = nominal_feed(&layout);
    let steam = inventory(&layout, [(WATER, amount(5_000, 0))]);
    let mut spec = specification();
    spec.maximum_sour_feed_nmol = Some(13_100_000);
    spec.maximum_steam_nmol = Some(5_000_000);
    let card = SwsCard::new(&layout, spec).unwrap();
    assert_closed(&sour, &steam, &card.run(&layout, &sour, &steam).unwrap());

    let more_sour = inventory(
        &layout,
        [
            (WATER, amount(10_000, 1)),
            (H2S, amount(1_000, 0)),
            (NH3, amount(2_000, 0)),
            (SALT, amount(100, 0)),
        ],
    );
    let error = card.run(&layout, &more_sour, &steam).unwrap_err();
    assert_eq!(
        error,
        SwsError::SourFeedCapacityExceeded {
            actual_nmol: 13_100_001,
            maximum_nmol: 13_100_000,
        }
    );
    assert_eq!(error.refusal_code(), Some(111));

    let more_steam = inventory(&layout, [(WATER, amount(5_000, 1))]);
    let error = card.run(&layout, &sour, &more_steam).unwrap_err();
    assert_eq!(
        error,
        SwsError::SteamCapacityExceeded {
            actual_nmol: 5_000_001,
            maximum_nmol: 5_000_000,
        }
    );
    assert_eq!(error.refusal_code(), Some(111));
}

#[test]
fn exact_domain_boundary_refuses_a_one_nmol_excess_above_float_resolution() {
    let layout = layout();
    let card = SwsCard::new(&layout, specification()).unwrap();
    let huge = 1_i64 << 54;
    let sour = inventory(&layout, [(WATER, amount(huge, 0)), (H2S, amount(100, 0))]);
    let on_boundary = inventory(&layout, [(WATER, amount(huge, 0))]);
    let run = card.run(&layout, &sour, &on_boundary).unwrap();
    assert_eq!(run.report.steam_to_water_molar_ratio, Some(1.0));
    assert_eq!(run.report.hydrogen_sulfide.residual_nmol, 0);
    assert_closed(&sour, &on_boundary, &run);

    let just_outside = inventory(&layout, [(WATER, amount(huge, 1))]);
    assert_eq!(
        nmol(&just_outside, WATER) as f64 / nmol(&sour, WATER) as f64,
        1.0,
        "the displayed float loses the one-nmol excess"
    );
    let error = card.run(&layout, &sour, &just_outside).unwrap_err();
    assert!(matches!(error, SwsError::SteamRatioOutsideDomain { .. }));
    assert_eq!(error.refusal_code(), Some(106));
}

#[test]
fn uncharacterized_feed_impure_steam_missing_water_and_traces_refuse() {
    let layout = layout();
    let card = SwsCard::new(&layout, specification()).unwrap();
    let sour = nominal_feed(&layout);
    let steam = inventory(&layout, [(WATER, amount(5_000, 0))]);
    let bad_sour = inventory(
        &layout,
        [(WATER, amount(10_000, 0)), (OXYGEN, amount(1, 0))],
    );
    assert_eq!(
        card.run(&layout, &bad_sour, &steam).unwrap_err(),
        SwsError::UnexpectedSourComponent(OXYGEN)
    );
    let impure = inventory(&layout, [(WATER, amount(5_000, 0)), (NH3, amount(1, 0))]);
    assert_eq!(
        card.run(&layout, &sour, &impure).unwrap_err(),
        SwsError::ImpureSteam(NH3)
    );
    let no_water = inventory(&layout, [(H2S, amount(1, 0))]);
    assert_eq!(
        card.run(&layout, &no_water, &steam).unwrap_err(),
        SwsError::MissingWater
    );
    let trace_water = StreamInventory::new(
        &layout,
        [(WATER, amount(10_000, 0))],
        [(TraceAccount::SodiumChloride, 1)],
    )
    .unwrap();
    assert_eq!(
        card.run(&layout, &trace_water, &steam).unwrap_err(),
        SwsError::TraceInventory
    );
    assert_eq!(
        card.run(&layout, &sour, &trace_water).unwrap_err(),
        SwsError::TraceInventory
    );
    let another_layout = layout_revision(b"molecular-v2");
    let wrong_edition = inventory(&another_layout, [(WATER, amount(5_000, 0))]);
    let error = card.run(&layout, &sour, &wrong_edition).unwrap_err();
    assert_eq!(error, SwsError::Inventory(InventoryError::LayoutMismatch));
    assert_eq!(error.raised_by(), "forl-stream");
}

#[test]
fn malformed_and_nonmonotone_characterization_never_enters_a_card() {
    let layout = layout();
    let changes: [fn(&mut SwsSpecification); 12] = [
        |s| s.recovery_denominator = 0,
        |s| s.temperature_k = 0.0,
        |s| s.pressure_pa = f64::NAN,
        |s| s.recovery_points.clear(),
        |s| s.recovery_points[0].hydrogen_sulfide_recovery = 0.1,
        |s| s.recovery_points[0].steam_to_water_molar_ratio = 0.1,
        |s| s.recovery_points[1].steam_to_water_molar_ratio = 1.0,
        |s| s.recovery_points[1].steam_to_water_molar_ratio = f64::INFINITY,
        |s| s.recovery_points[1].ammonia_recovery = -0.1,
        |s| s.recovery_points[1].hydrogen_sulfide_recovery = f64::NAN,
        |s| s.recovery_points[2].hydrogen_sulfide_recovery = 0.5,
        |s| s.recovery_points[2].ammonia_recovery = 0.1,
    ];
    for mutate in changes {
        let mut spec = specification();
        mutate(&mut spec);
        let error = SwsCard::new(&layout, spec).unwrap_err();
        assert_eq!(error, SwsError::InvalidSpecification);
        assert_eq!(error.refusal_code(), Some(902));
    }
    let mut spec = specification();
    spec.species.water = OXYGEN;
    assert_eq!(
        SwsCard::new(&layout, spec).unwrap_err(),
        SwsError::WrongSpecies(OXYGEN)
    );
    let mut spec = specification();
    spec.liquid_inerts.insert(H2S);
    assert_eq!(
        SwsCard::new(&layout, spec).unwrap_err(),
        SwsError::DuplicateRole(H2S)
    );
}

#[test]
fn operating_point_inputs_and_curve_are_bound_into_identity_and_replay() {
    let layout = layout();
    let spec = specification();
    let card = SwsCard::new(&layout, spec.clone()).unwrap();
    assert_eq!(card.layout_digest(), layout.digest());
    assert_eq!(card.operating_point(), (390.0, 150_000.0));
    assert_eq!(card.specification().recovery_denominator, 1_000_000);
    let changes: [fn(&mut SwsSpecification); 6] = [
        |s| s.temperature_k += 1.0,
        |s| s.pressure_pa += 1.0,
        |s| s.maximum_sour_feed_nmol = Some(1_000_000_000),
        |s| s.maximum_steam_nmol = Some(1_000_000_000),
        |s| s.recovery_denominator = 100_000,
        |s| s.recovery_points[1].ammonia_recovery = 0.6,
    ];
    for mutate in changes {
        let mut altered = spec.clone();
        mutate(&mut altered);
        let changed = SwsCard::new(&layout, altered).unwrap();
        assert_ne!(card.configuration_digest(), changed.configuration_digest());
    }
    let mut negative_zero = spec;
    negative_zero.recovery_points[0].steam_to_water_molar_ratio = -0.0;
    negative_zero.recovery_points[0].hydrogen_sulfide_recovery = -0.0;
    assert_eq!(
        card.configuration_digest(),
        SwsCard::new(&layout, negative_zero)
            .unwrap()
            .configuration_digest()
    );
    let sour = nominal_feed(&layout);
    let steam = inventory(&layout, [(WATER, amount(5_000, -1))]);
    let first = card.run(&layout, &sour, &steam).unwrap();
    let second = card.run(&layout, &sour, &steam).unwrap();
    assert_eq!(first.stripped_water, second.stripped_water);
    assert_eq!(first.acid_gas, second.acid_gas);
    assert_eq!(first.report, second.report);
    assert_eq!(first.receipts, second.receipts);
    assert_closed(&sour, &steam, &first);
}

#[test]
fn bounded_apportionment_failure_keeps_its_original_refusal_and_owner() {
    let layout = layout();
    let mut spec = specification();
    spec.recovery_denominator = u64::MAX;
    let card = SwsCard::new(&layout, spec).unwrap();
    let sour = inventory(
        &layout,
        [(WATER, amount(2, 0)), (H2S, amount(i64::MAX, -1))],
    );
    let steam = inventory(&layout, [(WATER, amount(1, 0))]);
    let error = card.run(&layout, &sour, &steam).unwrap_err();
    assert_eq!(
        error,
        SwsError::Route(CutError::Split(SplitError::Apportionment(
            ApportionmentError::ProductOutOfRange
        )))
    );
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(error.subcase(), Some("apportionment_domain_exceeded"));
    assert_eq!(error.raised_by(), "forl-balance");
}
