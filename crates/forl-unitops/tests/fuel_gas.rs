//! Independent synthetic heating-value and material-dispatch witnesses.
//! These supplied values qualify no real fuel, burner or emissions permit.
use forl_balance::ApportionmentError;
use forl_basis::LayoutError;
use forl_stream::energy::EnthalpyReferenceId;
use forl_stream::{
    ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, SplitError, StreamInventory,
    TraceAccount,
};
use forl_types::{DependencyRef, Digest32, HostScope, ReferenceKind, SpeciesToken};
use forl_unitops::fuel_gas::{
    FuelEnergy, FuelGasCard, FuelGasError, FuelGasProducts, FuelGasSpecification, FuelSupply,
    FuelSupplyStatus, HeatingValueConvention,
};
use std::collections::BTreeMap;

const CH4: ComponentIx = ComponentIx(0);
const H2: ComponentIx = ComponentIx(1);
const H2S: ComponentIx = ComponentIx(2);
const N2: ComponentIx = ComponentIx(3);
const CO2: ComponentIx = ComponentIx(4);
const O2: ComponentIx = ComponentIx(5);
const LUMP: ComponentIx = ComponentIx(6);

fn layout() -> ComponentLayout {
    layout_revision(b"v1")
}

fn layout_revision(revision: &[u8]) -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-fuel-gas").unwrap(),
        digest: Digest32::of("fuel-gas-fixture", revision),
    };
    let species = |name, atoms: Vec<_>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    ComponentLayout::new(
        revision.clone(),
        vec![
            (CH4, species("CH4", vec![(1, 4), (6, 1)])),
            (H2, species("H2", vec![(1, 2)])),
            (H2S, species("H2S", vec![(1, 2), (16, 1)])),
            (N2, species("N2", vec![(7, 2)])),
            (CO2, species("CO2", vec![(6, 1), (8, 2)])),
            (O2, species("O2", vec![(8, 2)])),
            (
                LUMP,
                ComponentKind::AttributedLump {
                    class: ReferenceKind::parse("fuel-lump").unwrap(),
                    card: revision,
                },
            ),
        ],
    )
    .unwrap()
}

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("fuel-gas-fixture", b"synthetic-lhv-reference"))
}

fn specification() -> FuelGasSpecification {
    FuelGasSpecification {
        reference: reference(),
        convention: HeatingValueConvention::Lower,
        heating_values_j_per_mol: BTreeMap::from([
            (CH4, 800_000),
            (H2, 240_000),
            (H2S, 500_000),
            (N2, 0),
            (CO2, 0),
        ]),
        split_denominator: 10,
        maximum_primary_nmol: None,
        maximum_makeup_nmol: None,
    }
}

fn demand(nanojoules: i128) -> FuelEnergy {
    FuelEnergy {
        reference: reference(),
        convention: HeatingValueConvention::Lower,
        nanojoules,
    }
}

fn inventory(layout: &ComponentLayout, rows: &[(ComponentIx, i64, i16)]) -> StreamInventory {
    StreamInventory::new(
        layout,
        rows.iter().map(|&(component, umol, carry_nmol)| {
            (component, MaterialAmount::Species { umol, carry_nmol })
        }),
        [],
    )
    .unwrap()
}

fn nmol(stream: &StreamInventory, component: ComponentIx) -> i128 {
    match stream.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("molecular fixture"),
    }
}

fn atoms(stream: &StreamInventory) -> [i128; 5] {
    [
        nmol(stream, CH4) + nmol(stream, CO2),
        4 * nmol(stream, CH4) + 2 * nmol(stream, H2) + 2 * nmol(stream, H2S),
        2 * nmol(stream, CO2) + 2 * nmol(stream, O2),
        2 * nmol(stream, N2),
        nmol(stream, H2S),
    ]
}

fn independent_energy(stream: &StreamInventory) -> i128 {
    nmol(stream, CH4) * 800_000 + nmol(stream, H2) * 240_000 + nmol(stream, H2S) * 500_000
}

fn assert_closed(primary: &StreamInventory, makeup: &StreamInventory, run: &FuelGasProducts) {
    let products = [&run.served_fuel, &run.primary_surplus, &run.unused_makeup];
    for component in [CH4, H2, H2S, N2, CO2, O2] {
        assert_eq!(
            nmol(primary, component) + nmol(makeup, component),
            products.iter().map(|p| nmol(p, component)).sum::<i128>(),
            "component {component:?}",
        );
        assert_eq!(
            nmol(&run.served_fuel, component),
            nmol(&run.primary_draw, component) + nmol(&run.makeup_draw, component),
            "draw constituents are not extra products",
        );
    }
    for column in 0..5 {
        assert_eq!(
            atoms(primary)[column] + atoms(makeup)[column],
            products.iter().map(|p| atoms(p)[column]).sum::<i128>(),
        );
    }
    assert_eq!(
        run.report.delivered_nanojoules,
        independent_energy(&run.served_fuel)
    );
    assert_eq!(
        independent_energy(primary) + independent_energy(makeup),
        products.iter().map(|p| independent_energy(p)).sum::<i128>(),
    );
    assert_eq!(
        run.report.delivered_nanojoules + run.report.unserved_nanojoules,
        run.report.requested_nanojoules + run.report.excess_nanojoules,
    );
    assert_eq!(
        run.report.primary.drawn_nanojoules + run.report.makeup.drawn_nanojoules,
        run.report.delivered_nanojoules,
    );
}

#[test]
fn mixed_molecular_heating_value_is_an_exact_supplied_molar_sum() {
    let layout = layout();
    let card = FuelGasCard::new(&layout, specification()).unwrap();
    let gas = inventory(
        &layout,
        &[
            (CH4, 2_000_000, 0),
            (H2, 1_000_000, 0),
            (H2S, 500_000, 0),
            (N2, 1_500_000, 0),
        ],
    );
    let value = card.heating_value(&layout, &gas).unwrap();
    // 2 mol * 800 kJ/mol + 1 mol * 240 kJ/mol + .5 mol * 500 kJ/mol.
    assert_eq!(value.nanojoules, 2_090_000_000_000_000);
    assert_eq!(value.reference, reference());
    assert_eq!(value.convention, HeatingValueConvention::Lower);
}

#[test]
fn primary_fuel_serves_demand_before_makeup_and_surplus_remains_real_material() {
    let layout = layout();
    let card = FuelGasCard::new(&layout, specification()).unwrap();
    let primary = inventory(&layout, &[(CH4, 10, 0), (N2, 10, 0)]);
    let makeup = inventory(&layout, &[(CH4, 20, 0)]);
    let run = card
        .run(&layout, &primary, &makeup, demand(4_000_000_000))
        .unwrap();
    assert_eq!(nmol(&run.served_fuel, CH4), 5_000);
    assert_eq!(nmol(&run.served_fuel, N2), 5_000);
    assert_eq!(nmol(&run.primary_surplus, CH4), 5_000);
    assert_eq!(run.unused_makeup, makeup);
    assert!(run.makeup_draw.rows().is_empty());
    assert_eq!(run.report.primary.selected_parts, 5);
    assert_eq!(run.report.makeup.selected_parts, 0);
    assert_eq!(run.report.status, FuelSupplyStatus::Met);
    assert_eq!(run.report.excess_nanojoules, 0);
    assert_closed(&primary, &makeup, &run);
}

#[test]
fn a_primary_deficit_draws_only_available_makeup_and_returns_the_remainder() {
    let layout = layout();
    let card = FuelGasCard::new(&layout, specification()).unwrap();
    let primary = inventory(&layout, &[(CH4, 4, 0)]);
    let makeup = inventory(&layout, &[(H2, 20, 0)]);
    // Primary contributes 3.2 J; 10 umol of H2 contributes the missing 2.4 J.
    let run = card
        .run(&layout, &primary, &makeup, demand(5_600_000_000))
        .unwrap();
    assert_eq!(run.primary_draw, primary);
    assert!(run.primary_surplus.rows().is_empty());
    assert_eq!(nmol(&run.makeup_draw, H2), 10_000);
    assert_eq!(nmol(&run.unused_makeup, H2), 10_000);
    assert_eq!(run.report.makeup.drawn_nmol, 10_000);
    assert_eq!(run.report.makeup.selected_parts, 5);
    assert_eq!(run.report.unserved_nanojoules, 0);
    assert_closed(&primary, &makeup, &run);
}

#[test]
fn scarce_and_empty_supplies_report_unmet_energy_without_creating_makeup() {
    let layout = layout();
    let card = FuelGasCard::new(&layout, specification()).unwrap();
    let primary = inventory(&layout, &[(CH4, 1, 0)]);
    let makeup = inventory(&layout, &[(H2, 1, 0)]);
    let run = card
        .run(&layout, &primary, &makeup, demand(2_000_000_000))
        .unwrap();
    assert_eq!(run.report.delivered_nanojoules, 1_040_000_000);
    assert_eq!(run.report.unserved_nanojoules, 960_000_000);
    assert_eq!(run.report.excess_nanojoules, 0);
    assert_eq!(run.report.status, FuelSupplyStatus::InsufficientSupply);
    assert!(run.primary_surplus.rows().is_empty());
    assert!(run.unused_makeup.rows().is_empty());
    assert_closed(&primary, &makeup, &run);

    let empty = inventory(&layout, &[]);
    let run = card.run(&layout, &empty, &empty, demand(1)).unwrap();
    assert_eq!(run.report.delivered_nanojoules, 0);
    assert_eq!(run.report.unserved_nanojoules, 1);
    assert!(run.served_fuel.rows().is_empty());
    assert_closed(&empty, &empty, &run);
}

#[test]
fn zero_demand_preserves_both_supplies_and_their_existing_signed_carries() {
    let layout = layout();
    let card = FuelGasCard::new(&layout, specification()).unwrap();
    let primary = inventory(&layout, &[(CH4, 10, -731)]);
    let makeup = inventory(&layout, &[(H2, 3, 171)]);
    let run = card.run(&layout, &primary, &makeup, demand(0)).unwrap();
    assert_eq!(run.primary_surplus, primary);
    assert_eq!(run.unused_makeup, makeup);
    assert!(run.served_fuel.rows().is_empty());
    assert_eq!(run.report.status, FuelSupplyStatus::NoDemand);
    assert_eq!(run.report.primary.search_steps, 0);
    assert_eq!(run.report.makeup.search_steps, 0);
    assert_closed(&primary, &makeup, &run);
}

#[test]
fn declared_inert_only_stock_is_not_drawn_as_if_it_supplied_heat() {
    let layout = layout();
    let card = FuelGasCard::new(&layout, specification()).unwrap();
    let primary = inventory(&layout, &[(N2, 100, 0)]);
    let makeup = inventory(&layout, &[(CO2, 200, 0)]);
    let run = card.run(&layout, &primary, &makeup, demand(10)).unwrap();
    assert_eq!(run.primary_surplus, primary);
    assert_eq!(run.unused_makeup, makeup);
    assert!(run.served_fuel.rows().is_empty());
    assert_eq!(run.report.status, FuelSupplyStatus::InsufficientSupply);
    assert_eq!(run.report.unserved_nanojoules, 10);
    assert_closed(&primary, &makeup, &run);
}

#[test]
fn whole_micromole_tie_reports_actual_oversupply_and_predecessor_resolution() {
    let layout = layout();
    let mut spec = specification();
    spec.split_denominator = 1000;
    let card = FuelGasCard::new(&layout, spec).unwrap();
    let primary = inventory(&layout, &[(CH4, 1, 0)]);
    let empty = inventory(&layout, &[]);
    let run = card.run(&layout, &primary, &empty, demand(1)).unwrap();
    // The first half-grain tie awards the only whole umol to recipient zero.
    assert_eq!(run.report.primary.selected_parts, 500);
    assert_eq!(run.report.primary.previous_grid_nanojoules, Some(0));
    assert_eq!(run.report.delivered_nanojoules, 800_000_000);
    assert_eq!(run.report.excess_nanojoules, 799_999_999);
    assert_eq!(
        run.report.primary.drawn_nmol,
        run.report.primary.available_nmol
    );
    assert!(run.primary_surplus.rows().is_empty());
    assert!(run.report.primary.search_steps <= 64);
    assert_closed(&primary, &empty, &run);
}

#[test]
fn both_signed_carry_polarities_use_actual_nanomoled_heating_and_exact_splits() {
    let layout = layout();
    let mut spec = specification();
    spec.split_denominator = 2;
    let card = FuelGasCard::new(&layout, spec).unwrap();
    let empty = inventory(&layout, &[]);
    for carry in [-731, 731] {
        let primary = inventory(&layout, &[(H2S, 2, carry)]);
        let stock = 2000 + i128::from(carry);
        let expected_draw = (stock + 1) / 2;
        let request = expected_draw * 500_000;
        let run = card
            .run(&layout, &primary, &empty, demand(request))
            .unwrap();
        assert_eq!(run.report.primary.available_nanojoules, stock * 500_000);
        assert_eq!(nmol(&run.primary_draw, H2S), expected_draw);
        assert_eq!(nmol(&run.primary_surplus, H2S), stock - expected_draw);
        assert_eq!(run.report.primary.selected_parts, 1);
        assert_eq!(run.report.excess_nanojoules, 0);
        assert_closed(&primary, &empty, &run);
    }
}

#[test]
fn supply_capacity_includes_carriers_and_one_nanomoled_boundary_excess() {
    let layout = layout();
    let mut spec = specification();
    spec.maximum_primary_nmol = Some(100_000);
    spec.maximum_makeup_nmol = Some(100_000);
    let card = FuelGasCard::new(&layout, spec).unwrap();
    let empty = inventory(&layout, &[]);
    let at_limit = inventory(&layout, &[(CH4, 50, 0), (N2, 50, 0)]);
    assert!(card.run(&layout, &at_limit, &empty, demand(0)).is_ok());
    let over = inventory(&layout, &[(CH4, 100, 1)]);
    for (primary, makeup, supply) in [
        (&over, &empty, FuelSupply::Primary),
        (&empty, &over, FuelSupply::Makeup),
    ] {
        let error = card.run(&layout, primary, makeup, demand(0)).unwrap_err();
        assert_eq!(
            error,
            FuelGasError::CapacityExceeded {
                supply,
                actual_nmol: 100_001,
                maximum_nmol: 100_000,
            }
        );
        assert_eq!(error.refusal_code(), Some(111));
    }
}

#[test]
fn unknown_components_trace_accounts_and_foreign_layouts_are_never_ignored() {
    let layout = layout();
    let card = FuelGasCard::new(&layout, specification()).unwrap();
    let empty = inventory(&layout, &[]);
    let oxygen = inventory(&layout, &[(O2, 1, 0)]);
    assert_eq!(
        card.run(&layout, &oxygen, &empty, demand(0)).unwrap_err(),
        FuelGasError::UnexpectedComponent(O2),
    );
    let traced = StreamInventory::new(
        &layout,
        [(
            CH4,
            MaterialAmount::Species {
                umol: 1,
                carry_nmol: 0,
            },
        )],
        [(TraceAccount::SodiumChloride, 1)],
    )
    .unwrap();
    assert_eq!(
        card.run(&layout, &empty, &traced, demand(0)).unwrap_err(),
        FuelGasError::TraceInventory,
    );
    let other = layout_revision(b"v2");
    let other_empty = inventory(&other, &[]);
    assert_eq!(
        card.run(&layout, &empty, &other_empty, demand(0))
            .unwrap_err(),
        FuelGasError::LayoutMismatch,
    );
}

#[test]
fn heating_convention_reference_and_negative_demand_refuse_before_dispatch() {
    let layout = layout();
    let card = FuelGasCard::new(&layout, specification()).unwrap();
    let wrong_convention = FuelEnergy {
        convention: HeatingValueConvention::Higher,
        ..demand(1)
    };
    let error = card.validate_demand(wrong_convention).unwrap_err();
    assert!(matches!(error, FuelGasError::ConventionMismatch { .. }));
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some("energy_reference_mismatch"));
    let wrong_reference = FuelEnergy {
        reference: EnthalpyReferenceId(Digest32::of("fuel-gas-fixture", b"another-reference")),
        ..demand(1)
    };
    let error = card.validate_demand(wrong_reference).unwrap_err();
    assert!(matches!(error, FuelGasError::Reference(_)));
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(
        card.validate_demand(demand(-1)),
        Err(FuelGasError::InvalidDemand)
    );
}

#[test]
fn heating_products_and_sums_refuse_checked_i128_overflow() {
    let layout = layout();
    let gas = inventory(&layout, &[(CH4, i64::MAX, 0)]);
    let mut spec = specification();
    spec.heating_values_j_per_mol.insert(CH4, u64::MAX);
    let card = FuelGasCard::new(&layout, spec).unwrap();
    let error = card.heating_value(&layout, &gas).unwrap_err();
    assert_eq!(error, FuelGasError::Overflow);
    assert_eq!(error.refusal_code(), Some(102));

    let gas = inventory(&layout, &[(CH4, i64::MAX, 0), (H2, i64::MAX, 0)]);
    let mut spec = specification();
    // Each product fits i128; their sum is greater than i128::MAX.
    spec.heating_values_j_per_mol
        .insert(CH4, 10_000_000_000_000_000);
    spec.heating_values_j_per_mol
        .insert(H2, 10_000_000_000_000_000);
    let card = FuelGasCard::new(&layout, spec).unwrap();
    assert_eq!(
        card.heating_value(&layout, &gas),
        Err(FuelGasError::Overflow)
    );
}

#[test]
fn shared_apportionment_domain_is_relayed_but_exclusive_routes_avoid_needless_overflow() {
    let layout = layout();
    let mut spec = specification();
    spec.split_denominator = u64::MAX;
    spec.heating_values_j_per_mol.insert(CH4, 1);
    let card = FuelGasCard::new(&layout, spec).unwrap();
    let primary = inventory(&layout, &[(CH4, i64::MAX, 1)]);
    let empty = inventory(&layout, &[]);
    let energy = nmol(&primary, CH4);
    let all = card.run(&layout, &primary, &empty, demand(energy)).unwrap();
    assert_eq!(all.served_fuel, primary);
    assert_eq!(all.report.delivered_nanojoules, energy);
    let error = card
        .run(&layout, &primary, &empty, demand(energy / 2))
        .unwrap_err();
    assert!(matches!(
        error,
        FuelGasError::Split(SplitError::Apportionment(
            ApportionmentError::ProductOutOfRange
        ))
    ));
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(error.subcase(), Some(ApportionmentError::SUBCASE));
    assert_eq!(error.raised_by(), "forl-balance");
}

#[test]
fn card_admission_rejects_bad_rosters_and_identity_binds_every_configuration_field() {
    let layout = layout();
    for mutate in [
        (|s: &mut FuelGasSpecification| s.split_denominator = 0) as fn(&mut FuelGasSpecification),
        |s| s.heating_values_j_per_mol.clear(),
        |s| s.heating_values_j_per_mol.values_mut().for_each(|v| *v = 0),
    ] {
        let mut spec = specification();
        mutate(&mut spec);
        assert_eq!(
            FuelGasCard::new(&layout, spec).unwrap_err(),
            FuelGasError::InvalidSpecification
        );
    }
    let mut spec = specification();
    spec.heating_values_j_per_mol.insert(ComponentIx(999), 1);
    assert_eq!(
        FuelGasCard::new(&layout, spec).unwrap_err(),
        FuelGasError::MolecularBinding(LayoutError::MissingComponent(ComponentIx(999))),
    );
    let mut spec = specification();
    spec.heating_values_j_per_mol.insert(LUMP, 1);
    let error = FuelGasCard::new(&layout, spec).unwrap_err();
    assert_eq!(error.refusal_code(), Some(917));
    assert_eq!(error.subcase(), Some("lump_bound_as_molecule"));
    assert_eq!(error.raised_by(), "forl-basis");

    let base = FuelGasCard::new(&layout, specification()).unwrap();
    for mutate in [
        (|s: &mut FuelGasSpecification| s.split_denominator += 1) as fn(&mut FuelGasSpecification),
        |s| s.maximum_primary_nmol = Some(1),
        |s| s.maximum_makeup_nmol = Some(1),
        |s| s.convention = HeatingValueConvention::Higher,
        |s| s.reference = EnthalpyReferenceId(Digest32::of("fixture", b"other")),
        |s| {
            s.heating_values_j_per_mol.insert(CH4, 800_001);
        },
        |s| {
            s.heating_values_j_per_mol.remove(&CO2);
        },
    ] {
        let mut spec = specification();
        mutate(&mut spec);
        assert_ne!(
            base.configuration_digest(),
            FuelGasCard::new(&layout, spec)
                .unwrap()
                .configuration_digest(),
        );
    }
    let other = layout_revision(b"v2");
    assert_ne!(
        base.configuration_digest(),
        FuelGasCard::new(&other, specification())
            .unwrap()
            .configuration_digest(),
    );
}

#[test]
fn grid_search_matches_independent_integer_known_answers_and_repeats_receipts() {
    let layout = layout();
    let mut spec = specification();
    spec.split_denominator = 17;
    let card = FuelGasCard::new(&layout, spec).unwrap();
    let primary = inventory(
        &layout,
        &[(CH4, 11, 0), (H2, 7, 0), (H2S, 3, 0), (N2, 19, 0)],
    );
    let empty = inventory(&layout, &[]);
    // Independent two-way nearest-grain formula, with half ties to the draw.
    // The brute-force grid is tiny and never calls the producer's apportioner.
    let energy_at = |parts: u64| {
        [(11_u64, 800_000_u64), (7, 240_000), (3, 500_000)]
            .into_iter()
            .map(|(umol, heat)| i128::from((2 * umol * parts + 17) / 34) * 1000 * i128::from(heat))
            .sum::<i128>()
    };
    for requested in [
        1,
        800_000_001,
        3_700_000_000,
        7_031_234_567,
        energy_at(17) - 1,
    ] {
        let expected = (0..=17).find(|&p| energy_at(p) >= requested).unwrap();
        let a = card
            .run(&layout, &primary, &empty, demand(requested))
            .unwrap();
        let b = card
            .run(&layout, &primary, &empty, demand(requested))
            .unwrap();
        assert_eq!(a.report.primary.selected_parts, expected);
        assert_eq!(a.report.delivered_nanojoules, energy_at(expected));
        assert_eq!(
            a.report.primary.previous_grid_nanojoules,
            Some(energy_at(expected - 1))
        );
        assert!(a.report.primary.previous_grid_nanojoules.unwrap() < requested);
        assert_eq!(a.report.generation_scope, HostScope::OneHost);
        assert_eq!(a.served_fuel, b.served_fuel);
        assert_eq!(a.report, b.report);
        assert_eq!(
            a.receipts.iter().map(|r| r.digest()).collect::<Vec<_>>(),
            b.receipts.iter().map(|r| r.digest()).collect::<Vec<_>>(),
        );
        assert_closed(&primary, &empty, &a);
    }
}
