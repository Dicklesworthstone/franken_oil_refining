//! Synthetic reaction witnesses; no furnace kinetics or emissions qualification.
use forl_balance::closure::StepMaterials;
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
use forl_unitops::oxidation::*;

// Deliberately sparse, with chemical roles out of component-index order.
const H2S: ComponentIx = ComponentIx(12);
const SO2: ComponentIx = ComponentIx(1);
const S: ComponentIx = ComponentIx(19);
const O2: ComponentIx = ComponentIx(4);
const WATER: ComponentIx = ComponentIx(6);
const H2: ComponentIx = ComponentIx(0);
const CO: ComponentIx = ComponentIx(9);
const CO2: ComponentIx = ComponentIx(2);
const CH4: ComponentIx = ComponentIx(15);
const N2: ComponentIx = ComponentIx(3);
const NH3: ComponentIx = ComponentIx(8);
const AR: ComponentIx = ComponentIx(20);
const COS: ComponentIx = ComponentIx(22);

fn source() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:oxidation:l1:synthetic@0.1.0").unwrap(),
        digest: Digest32::of("oxidation-source", b"explicit-priority"),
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
            digest: Digest32::of("oxidation-layout", b"sparse"),
        },
        vec![
            (H2, molecule("H2", &[(1, 2)])),
            (SO2, molecule("SO2", &[(8, 2), (16, 1)])),
            (CO2, molecule("CO2", &[(6, 1), (8, 2)])),
            (N2, molecule("N2", &[(7, 2)])),
            (O2, molecule("O2", &[(8, 2)])),
            (WATER, molecule("H2O", &[(1, 2), (8, 1)])),
            (NH3, molecule("NH3", &[(1, 3), (7, 1)])),
            (CO, molecule("CO", &[(6, 1), (8, 1)])),
            (H2S, molecule("H2S", &[(1, 2), (16, 1)])),
            (CH4, molecule("CH4", &[(1, 4), (6, 1)])),
            (S, molecule("S", &[(16, 1)])),
            (AR, molecule("Ar", &[(18, 1)])),
            (COS, molecule("COS", &[(6, 1), (8, 1), (16, 1)])),
        ],
    )
    .unwrap()
}

fn species() -> OxidationSpecies {
    OxidationSpecies {
        hydrogen_sulfide: H2S,
        sulfur_dioxide: SO2,
        sulfur: S,
        oxygen: O2,
        water: WATER,
        hydrogen: H2,
        carbon_monoxide: CO,
        carbon_dioxide: CO2,
        methane: CH4,
        nitrogen: N2,
        ammonia: Some(NH3),
    }
}

fn targets() -> Vec<OxidationTarget> {
    use OxidationFuel::*;
    [
        Ammonia,
        Hydrogen,
        CarbonMonoxide,
        Methane,
        HydrogenSulfide,
        Sulfur,
    ]
    .map(|fuel| OxidationTarget {
        fuel,
        numerator: 1,
        denominator: 1,
    })
    .into()
}

fn domain() -> OxidationDomain {
    OxidationDomain {
        temperature_k: [500.0, 2200.0],
        ammonia_destruction_temperature_k: 1523.15,
        maximum_feed_nmol: None,
    }
}

fn card(layout: &ComponentLayout) -> OxidationCard {
    OxidationCard::new(source(), layout, species(), [AR], targets(), domain()).unwrap()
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
        Digest32::of("oxidation-weights", b"integer"),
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
    card: &OxidationCard,
    inlet: &StreamInventory,
    run: &OxidationProducts,
) {
    audit_molecular_step(
        &UnitId::parse("OXIDATION-TEST/REACTOR-1").unwrap(),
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
        run.report.inlet_sulfur_nmol,
        run.report.outlet_sulfur_dioxide_nmol + run.report.residual_sulfur_nmol
    );
    assert_eq!(
        run.report.oxygen_consumed_nmol,
        nmol(inlet, O2) - nmol(&run.effluent, O2)
    );
}

#[test]
fn all_six_reactions_have_independently_known_products() {
    let layout = layout();
    let card = card(&layout);
    let inlet = feed(
        &layout,
        &[
            (H2S, 6, 0),
            (S, 5, 0),
            (H2, 8, 0),
            (CO, 10, 0),
            (CH4, 3, 0),
            (NH3, 12, 0),
            (O2, 40, 0),
            (WATER, 7, 0),
            (SO2, 4, 0),
            (CO2, 11, 0),
            (N2, 50, 0),
            (AR, 2, 17),
        ],
    );
    let run = card.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(
        run.extents,
        [
            (0, ReactionExtent(3)),
            (1, ReactionExtent(5)),
            (2, ReactionExtent(4)),
            (3, ReactionExtent(5)),
            (4, ReactionExtent(3)),
            (5, ReactionExtent(3)),
        ]
    );
    for (ix, expected) in [(SO2, 15), (WATER, 45), (CO2, 24), (N2, 56), (O2, 2)] {
        assert_eq!(nmol(&run.effluent, ix), i128::from(expected) * 1000);
    }
    for ix in [H2S, S, H2, CO, CH4, NH3] {
        assert_eq!(nmol(&run.effluent, ix), 0);
    }
    assert_eq!(nmol(&run.effluent, AR), 2017);
    assert_eq!(run.report.oxygen_consumed_nmol, 38_000);
    assert_eq!(run.report.residual_sulfur_nmol, 0);
    assert!(!run.report.oxygen_limited);
    assert!(!run.report.grain_limited);
    assert!(!run.report.ammonia_temperature_limited);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn furnace_air_stocks_control_the_claus_feed_ratio() {
    let layout = layout();
    let card = card(&layout);
    for (oxygen, burned) in [
        (1_590_000, 1_000_000),
        (3_090_000, 2_000_000),
        (4_590_000, 3_000_000),
    ] {
        let inlet = feed(
            &layout,
            &[(H2S, 6_000_000, 0), (NH3, 120_000, 0), (O2, oxygen, 0)],
        );
        let run = card.run(&layout, &inlet, 1600.0).unwrap();
        assert_eq!(nmol(&run.effluent, NH3), 0);
        assert_eq!(
            nmol(&run.effluent, H2S),
            i128::from(6_000_000 - burned) * 1000
        );
        assert_eq!(nmol(&run.effluent, SO2), i128::from(burned) * 1000);
        assert_eq!(nmol(&run.effluent, O2), 0);
        assert_eq!(nmol(&run.effluent, N2), 60_000_000);
        assert!(run.report.oxygen_limited);
        assert_closed(&layout, &card, &inlet, &run);
    }
}

#[test]
fn declared_fuel_priority_changes_real_oxygen_allocation() {
    let layout = layout();
    let hydrogen_first = card(&layout);
    let mut order = targets();
    order.swap(1, 4);
    let sulfur_first =
        OxidationCard::new(source(), &layout, species(), [AR], order, domain()).unwrap();
    let inlet = feed(&layout, &[(H2, 8, 0), (H2S, 6, 0), (O2, 3, 0)]);
    let a = hydrogen_first.run(&layout, &inlet, 1600.0).unwrap();
    let b = sulfur_first.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(
        (nmol(&a.effluent, H2), nmol(&a.effluent, H2S)),
        (2000, 6000)
    );
    assert_eq!(
        (nmol(&b.effluent, H2), nmol(&b.effluent, H2S)),
        (8000, 4000)
    );
    assert_eq!(nmol(&b.effluent, SO2), 2000);
    assert!(a.report.oxygen_limited && b.report.oxygen_limited);
    assert_ne!(
        hydrogen_first.configuration_digest(),
        sulfur_first.configuration_digest()
    );
    assert_closed(&layout, &hydrogen_first, &inlet, &a);
    assert_closed(&layout, &sulfur_first, &inlet, &b);
}

#[test]
fn low_temperature_ammonia_slip_is_distinct_from_oxygen_shortfall() {
    let layout = layout();
    let card = card(&layout);
    let inlet = feed(&layout, &[(NH3, 12, 0), (H2S, 6, 0), (O2, 18, 0)]);
    let cold = card.run(&layout, &inlet, 1523.14).unwrap();
    let hot = card.run(&layout, &inlet, 1523.15).unwrap();
    assert_eq!(nmol(&cold.effluent, NH3), 12_000);
    assert_eq!(nmol(&cold.effluent, O2), 9000);
    assert!(cold.report.ammonia_temperature_limited);
    assert!(!cold.report.oxygen_limited);
    assert_eq!(cold.report.oxygen_demand_nmol, 9000);
    assert_eq!(cold.report.fuels[0].temperature_withheld_extent_umol, 3);
    assert_eq!(cold.report.fuels[0].oxygen_shortfall_extent_umol, 0);
    assert_eq!(nmol(&hot.effluent, NH3), 0);
    assert_eq!(nmol(&hot.effluent, O2), 0);
    assert!(!hot.report.ammonia_temperature_limited);
    assert_closed(&layout, &card, &inlet, &cold);
    assert_closed(&layout, &card, &inlet, &hot);
    let small = feed(&layout, &[(NH3, 0, 1)]);
    let small_run = card.run(&layout, &small, 1000.0).unwrap();
    assert!(small_run.report.ammonia_temperature_limited);
    assert!(small_run.report.grain_limited);
    assert!(!small_run.report.oxygen_limited);
    assert_eq!(small_run.effluent, small);
}

#[test]
fn signed_carries_leave_exact_reported_sulfur_instead_of_inventing_so2() {
    let layout = layout();
    let card = card(&layout);
    let inlet = feed(
        &layout,
        &[(H2S, 5, -1), (S, 3, 751), (SO2, 1, -50), (O2, 11, -1)],
    );
    let run = card.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(run.report.inlet_sulfur_nmol, 9700);
    assert_eq!(run.report.outlet_sulfur_dioxide_nmol, 7950);
    assert_eq!(run.report.residual_sulfur_nmol, 1750);
    assert_eq!(run.report.oxygen_consumed_nmol, 9000);
    assert!(run.report.grain_limited);
    assert!(!run.report.oxygen_limited);
    for (ix, carry) in [(H2S, -1), (S, 751), (SO2, -50), (O2, -1)] {
        let MaterialAmount::Species { carry_nmol, .. } = run.effluent.rows()[&ix] else {
            panic!("species");
        };
        assert_eq!(carry_nmol, carry);
    }
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn a_negative_oxygen_carry_cannot_be_spent_as_a_whole_reaction_quantum() {
    let layout = layout();
    let card = card(&layout);
    for (oxygen_umol, carry) in [(3, -1), (2, 999), (0, 0)] {
        let inlet = feed(&layout, &[(H2S, 2, 0), (O2, oxygen_umol, carry)]);
        let run = card.run(&layout, &inlet, 1600.0).unwrap();
        assert_eq!(run.extents[0].1.0, 0);
        assert_eq!(run.effluent, inlet);
        assert!(run.report.oxygen_limited);
        assert!(!run.report.grain_limited);
        assert_closed(&layout, &card, &inlet, &run);
    }
}

#[test]
fn rational_targets_bound_conversion_even_with_excess_oxygen() {
    let layout = layout();
    let mut limits = targets();
    for target in &mut limits {
        if target.fuel == OxidationFuel::HydrogenSulfide {
            target.denominator = 3;
        }
        if target.fuel == OxidationFuel::Sulfur {
            target.numerator = 0;
        }
    }
    let card = OxidationCard::new(source(), &layout, species(), [AR], limits, domain()).unwrap();
    let inlet = feed(&layout, &[(H2S, 300, 0), (S, 100, 0), (O2, 1000, 0)]);
    let run = card.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(nmol(&run.effluent, H2S), 200_000);
    assert_eq!(nmol(&run.effluent, S), 100_000);
    assert_eq!(nmol(&run.effluent, SO2), 100_000);
    assert_eq!(nmol(&run.effluent, O2), 850_000);
    assert!(!run.report.oxygen_limited);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn maximum_stock_and_conversion_fraction_use_exact_integer_bounds() {
    let layout = layout();
    let mut limits = targets();
    limits
        .iter_mut()
        .find(|target| target.fuel == OxidationFuel::Sulfur)
        .unwrap()
        .denominator = u32::MAX;
    limits
        .iter_mut()
        .find(|target| target.fuel == OxidationFuel::Sulfur)
        .unwrap()
        .numerator = u32::MAX - 1;
    let card = OxidationCard::new(source(), &layout, species(), [AR], limits, domain()).unwrap();
    let inlet = feed(&layout, &[(S, i64::MAX, -1), (O2, i64::MAX, -1)]);
    let run = card.run(&layout, &inlet, 1600.0).unwrap();
    let actual = i128::from(i64::MAX) * 1000 - 1;
    let expected = actual * i128::from(u32::MAX - 1) / i128::from(u32::MAX) / 1000;
    assert_eq!(i128::from(run.extents[1].1.0), expected);
    assert_eq!(nmol(&run.effluent, SO2), expected * 1000);
    assert_eq!(nmol(&run.effluent, S), actual - expected * 1000);
    assert_closed(&layout, &card, &inlet, &run);
}

#[test]
fn product_overflow_refuses_instead_of_wrapping_or_saturating() {
    let layout = layout();
    let card = card(&layout);
    let inlet = feed(&layout, &[(S, 1, 0), (O2, 1, 0), (SO2, i64::MAX, 0)]);
    let error = card.run(&layout, &inlet, 1600.0).unwrap_err();
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(error.raised_by(), "forl-balance");
    assert!(matches!(
        error,
        OxidationError::StreamReaction(forl_balance::closure::StreamReactionError::Reaction(
            ReactionError::AmountOutOfRange(SO2)
        ))
    ));
}

#[test]
fn physical_feed_capacity_includes_signed_carries() {
    let layout = layout();
    let card = OxidationCard::new(
        source(),
        &layout,
        species(),
        [AR],
        targets(),
        OxidationDomain {
            maximum_feed_nmol: Some(5000),
            ..domain()
        },
    )
    .unwrap();
    let exact = feed(&layout, &[(H2S, 2, 0), (O2, 3, 0)]);
    let admitted = card.run(&layout, &exact, 1600.0).unwrap();
    assert_closed(&layout, &card, &exact, &admitted);
    let over = feed(&layout, &[(H2S, 2, 0), (O2, 3, 1)]);
    let error = card.run(&layout, &over, 1600.0).unwrap_err();
    assert_eq!(
        error,
        OxidationError::CapacityExceeded {
            actual_nmol: 5001,
            maximum_nmol: 5000
        }
    );
    assert_eq!(error.refusal_code(), Some(111));
}

#[test]
fn unknown_chemistry_and_traces_cannot_hide_in_the_inert_roster() {
    let layout = layout();
    let card = card(&layout);
    let cos = feed(&layout, &[(COS, 1, 0)]);
    assert_eq!(
        card.run(&layout, &cos, 1600.0).unwrap_err(),
        OxidationError::UnexpectedComponent(COS)
    );
    assert!(matches!(
        OxidationCard::new(source(), &layout, species(), [COS], targets(), domain()),
        Err(OxidationError::NonInertComponent(COS))
    ));
    let traces = StreamInventory::new(&layout, [], [(TraceAccount::SodiumChloride, 1)]).unwrap();
    assert_eq!(
        card.run(&layout, &traces, 1600.0).unwrap_err(),
        OxidationError::TraceInventory
    );
    let without_ammonia = OxidationSpecies {
        ammonia: None,
        ..species()
    };
    let targets = targets()
        .into_iter()
        .filter(|target| target.fuel != OxidationFuel::Ammonia)
        .collect();
    let no_ammonia =
        OxidationCard::new(source(), &layout, without_ammonia, [AR], targets, domain()).unwrap();
    assert_eq!(no_ammonia.reactions().reactions().len(), 5);
    let ammonia = feed(&layout, &[(NH3, 1, 0)]);
    assert_eq!(
        no_ammonia.run(&layout, &ammonia, 1600.0).unwrap_err(),
        OxidationError::UnexpectedComponent(NH3)
    );
}

#[test]
fn invalid_bindings_targets_and_temperature_do_not_bypass_validation() {
    let layout = layout();
    let wrong = OxidationSpecies {
        hydrogen_sulfide: CO,
        ..species()
    };
    assert!(matches!(
        OxidationCard::new(source(), &layout, wrong, [AR], targets(), domain()),
        Err(OxidationError::WrongSpecies(CO))
    ));
    let duplicate = OxidationSpecies {
        ammonia: Some(H2S),
        ..species()
    };
    assert!(matches!(
        OxidationCard::new(source(), &layout, duplicate, [AR], targets(), domain()),
        Err(OxidationError::DuplicateComponent(H2S))
    ));
    let mut incomplete = targets();
    incomplete.pop();
    assert!(matches!(
        OxidationCard::new(source(), &layout, species(), [AR], incomplete, domain()),
        Err(OxidationError::InvalidCard)
    ));
    for (numerator, denominator) in [(1, 0), (2, 1)] {
        let mut invalid = targets();
        invalid[0].numerator = numerator;
        invalid[0].denominator = denominator;
        assert!(matches!(
            OxidationCard::new(source(), &layout, species(), [AR], invalid, domain()),
            Err(OxidationError::InvalidCard)
        ));
    }
    let card = card(&layout);
    let empty = feed(&layout, &[]);
    for temperature in [f64::NAN, 0.0, 499.0, 2201.0] {
        assert_eq!(
            card.run(&layout, &empty, temperature).unwrap_err(),
            OxidationError::OutsideDomain
        );
    }
    let run = card.run(&layout, &empty, 1600.0).unwrap();
    assert_eq!(run.effluent, empty);
    assert_eq!(run.report.oxygen_demand_nmol, 0);
    assert!(!run.report.oxygen_limited && !run.report.ammonia_temperature_limited);
    assert_closed(&layout, &card, &empty, &run);
}

#[test]
fn canonical_targets_rebind_and_repeated_execution_preserve_the_model() {
    let layout = layout();
    let card = card(&layout);
    let mut equivalent = targets();
    for target in &mut equivalent {
        target.numerator = 9;
        target.denominator = 9;
    }
    let equivalent =
        OxidationCard::new(source(), &layout, species(), [AR], equivalent, domain()).unwrap();
    assert_eq!(
        card.configuration_digest(),
        equivalent.configuration_digest()
    );
    let replacement = UnitCardRef {
        digest: Digest32::of("oxidation-rebound", b"network"),
        ..source()
    };
    let rebound = card.clone().rebind(&layout, replacement.clone()).unwrap();
    assert_eq!(rebound.reactions().card(), &replacement);
    assert_eq!(card.configuration_digest(), rebound.configuration_digest());
    let inlet = feed(&layout, &[(H2S, 7, -5), (NH3, 9, 23), (O2, 15, -1)]);
    let first = card.run(&layout, &inlet, 1600.0).unwrap();
    let second = rebound.run(&layout, &inlet, 1600.0).unwrap();
    assert_eq!(first.extents, second.extents);
    assert_eq!(first.effluent, second.effluent);
    assert_eq!(first.report, second.report);
    assert_closed(&layout, &rebound, &inlet, &second);
    let mut invented = second.extents.clone();
    invented[0].1.0 += 1;
    assert!(
        audit_molecular_step(
            &UnitId::parse("OXIDATION-TEST/REACTOR-1").unwrap(),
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
