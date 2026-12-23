//! Synthetic disclosed-L0 reactions, checked against independent atom ledgers.
//!
//! These are declared development transformations, not calibrated refinery
//! yield cards. Attributed hydrocarbons retain their atoms and uncertainty.

use std::collections::BTreeMap;

use forl_balance::attributed_reaction::{
    AttributedReactionCard, AttributedReactionError, ReactionCoordinate,
};
use forl_balance::{ReactionColumn, ReactionExtent};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, Rung, SpeciesToken, UnitCardId, UnitCardRef,
};
use forl_unitops::l0::{
    ConversionChannel, DeltaBaseFraction, L0ConversionCard, L0ConversionError, L0Credit, L0Mode,
    L0Variable, L0VectorBasis,
};

const H2: ComponentIx = ComponentIx(0);
const WATER: ComponentIx = ComponentIx(1);
const HEAVY: ComponentIx = ComponentIx(2);
const LIGHT: ComponentIx = ComponentIx(3);

fn context() -> (ComponentLayout, AtomicWeights) {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-l0-conversion").unwrap(),
        digest: Digest32::of("synthetic-l0", b"layout-v1"),
    };
    let molecule = |name: &str, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    let pseudo = |name| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(),
        characterization: revision.clone(),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (H2, molecule("H2", vec![(1, 2)])),
            (WATER, molecule("H2O", vec![(1, 2), (8, 1)])),
            (HEAVY, pseudo("heavy-hydrocarbon")),
            (LIGHT, pseudo("light-hydrocarbon")),
        ],
    )
    .unwrap();
    let weights = AtomicWeights::new(
        Digest32::of("synthetic-l0", b"integer-atomic-weights"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (16, 32_000_000),
            (17, 35_000_000),
            (23, 51_000_000),
            (28, 59_000_000),
            (80, 200_000_000),
        ],
    )
    .unwrap();
    (layout, weights)
}

fn identity(kind: &str, rung: &str, bytes: &[u8]) -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse(&format!("card:{kind}:{rung}:synthetic-conversion@0.1.0")).unwrap(),
        digest: Digest32::of("synthetic-l0.card", bytes),
    }
}

fn attributed(component: ComponentIx, atomic_number: u8) -> ReactionCoordinate {
    ReactionCoordinate::AttributedElement {
        component,
        atomic_number,
    }
}

fn coordinates() -> Vec<ReactionCoordinate> {
    vec![
        ReactionCoordinate::Species(H2),
        attributed(HEAVY, 1),
        attributed(HEAVY, 6),
        attributed(LIGHT, 1),
        attributed(LIGHT, 6),
    ]
}

fn hydrocracking_reactions(layout: &ComponentLayout) -> AttributedReactionCard {
    // One C10H22-like attributed quantity + H2 -> two C5H12-like quantities.
    // C10H24 on LIGHT is a carried atom vector, not a fictitious molecule.
    AttributedReactionCard::admit_in_layout(
        identity("hcu", "l0", b"hydrocracking"),
        layout,
        coordinates(),
        vec![ReactionColumn {
            index: 0,
            coefficients: vec![-1, -22, -10, 24, 10].into(),
        }],
    )
    .unwrap()
}

fn fixed_mode(name: &str, fraction: f64) -> L0Mode {
    L0Mode {
        name: name.into(),
        conversions: BTreeMap::from([(
            0,
            DeltaBaseFraction {
                base: fraction,
                slopes: BTreeMap::new(),
            },
        )]),
    }
}

fn hydrocracker(layout: &ComponentLayout, fraction: f64) -> L0ConversionCard {
    L0ConversionCard::new(
        layout,
        hydrocracking_reactions(layout),
        vec![],
        vec![fixed_mode("distillate", fraction)],
        vec![ConversionChannel {
            reaction: 0,
            driver: attributed(HEAVY, 6),
        }],
        vec![(HEAVY, [2.15, 2.25]), (LIGHT, [2.35, 2.45])],
        1000,
    )
    .unwrap()
}

fn feed(layout: &ComponentLayout, hydrogen: i64, carry_nmol: i16) -> StreamInventory {
    StreamInventory::new(
        layout,
        [
            (
                H2,
                MaterialAmount::Species {
                    umol: hydrogen,
                    carry_nmol,
                },
            ),
            (
                WATER,
                MaterialAmount::Species {
                    umol: 1,
                    carry_nmol: -100,
                },
            ),
            (
                HEAVY,
                MaterialAmount::Attributed {
                    bulk_umol: [1000, 2200, 20, 10, 30, 2, 3],
                    ash_ug: 7,
                },
            ),
        ],
        [
            (TraceAccount::OrganicChlorine(HEAVY), 17),
            (TraceAccount::SodiumChloride, 11),
            (TraceAccount::Mercury, 3),
        ],
    )
    .unwrap()
}

fn species_nmol(stream: &StreamInventory, component: ComponentIx) -> i128 {
    match stream.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        _ => panic!("expected a defined species"),
    }
}

fn bulk(stream: &StreamInventory, component: ComponentIx) -> ([i64; 7], i64) {
    match stream.rows().get(&component) {
        None => ([0; 7], 0),
        Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) => (*bulk_umol, *ash_ug),
        _ => panic!("expected attributed material"),
    }
}

/// Formula projection independent of StreamInventory::elements and the
/// reaction-card implementation. This fixture defines only H2 and H2O species.
fn atoms(stream: &StreamInventory) -> ([i128; 119], i128) {
    let mut atoms = [0; 119];
    let mut ash = 0;
    for (&component, &amount) in stream.rows() {
        match amount {
            MaterialAmount::Species { umol, carry_nmol } => {
                let quantity = i128::from(umol) * 1000 + i128::from(carry_nmol);
                assert!(quantity >= 0);
                assert!(component == H2 || component == WATER);
                atoms[1] += 2 * quantity;
                if component == WATER {
                    atoms[8] += quantity;
                }
            }
            MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                for (z, amount) in [6, 1, 16, 7, 8, 28, 23].into_iter().zip(bulk_umol) {
                    assert!(amount >= 0);
                    atoms[z] += i128::from(amount) * 1000;
                }
                assert!(ash_ug >= 0);
                ash += i128::from(ash_ug);
            }
        }
    }
    for (&trace, &amount) in stream.traces() {
        assert!(amount >= 0);
        let amount = i128::from(amount);
        match trace {
            TraceAccount::OrganicChlorine(_) => atoms[17] += amount,
            TraceAccount::SodiumChloride => {
                atoms[11] += amount;
                atoms[17] += amount;
            }
            TraceAccount::Mercury => atoms[80] += amount,
            _ => panic!("unexpected fixture trace"),
        }
    }
    (atoms, ash)
}

fn assert_closes(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    before: &StreamInventory,
    after: &StreamInventory,
) {
    assert_eq!(atoms(before), atoms(after));
    assert_eq!(before.traces(), after.traces());
    assert_eq!(
        weights.mass_fg(&before.elements(layout).unwrap()).unwrap(),
        weights.mass_fg(&after.elements(layout).unwrap()).unwrap(),
    );
}

#[test]
fn hydrocracking_changes_attributed_products_and_consumes_actual_molecular_hydrogen() {
    let (layout, weights) = context();
    let inlet = feed(&layout, 200, 123);
    for (fraction, extent) in [(0.0, 0), (0.25, 25), (0.5, 50), (0.75, 75), (1.0, 100)] {
        let card = hydrocracker(&layout, fraction);
        let output = card
            .run(&layout, &inlet, "distillate", &BTreeMap::new())
            .unwrap();
        assert_eq!(output.extents, vec![(0, ReactionExtent(extent))]);
        assert_eq!(
            bulk(&output.effluent, HEAVY),
            (
                [1000 - 10 * extent, 2200 - 22 * extent, 20, 10, 30, 2, 3],
                7
            )
        );
        assert_eq!(
            bulk(&output.effluent, LIGHT),
            ([10 * extent, 24 * extent, 0, 0, 0, 0, 0], 0)
        );
        assert_eq!(
            species_nmol(&output.effluent, H2),
            200_123 - i128::from(extent) * 1000
        );
        assert_eq!(species_nmol(&output.effluent, WATER), 900);
        assert!(matches!(output.rung, Rung::L0));
        assert!(matches!(output.credit, L0Credit::DecisionOnly));
        assert!(matches!(
            output.basis,
            L0VectorBasis::ReactantConversionFraction
        ));
        assert!(!output.receipts.is_empty());
        assert_eq!(output.channels[0].maximum_extent_umol, 100);
        assert_closes(&layout, &weights, &inlet, &output.effluent);
    }
}

#[test]
fn reformer_dehydrogenation_makes_hydrogen_from_the_actual_attributed_feed() {
    let (layout, weights) = context();
    let reactions = AttributedReactionCard::admit_in_layout(
        identity("reformer", "l0", b"dehydrogenation"),
        &layout,
        coordinates(),
        vec![ReactionColumn {
            index: 0,
            coefficients: vec![3, -12, -6, 6, 6].into(),
        }],
    )
    .unwrap();
    let card = L0ConversionCard::new(
        &layout,
        reactions,
        vec![],
        vec![fixed_mode("aromatic", 0.5)],
        vec![ConversionChannel {
            reaction: 0,
            driver: attributed(HEAVY, 6),
        }],
        vec![(HEAVY, [1.9, 2.1]), (LIGHT, [0.9, 1.1])],
        1000,
    )
    .unwrap();
    let inlet = StreamInventory::new(
        &layout,
        [
            (
                H2,
                MaterialAmount::Species {
                    umol: 2,
                    carry_nmol: -321,
                },
            ),
            (
                HEAVY,
                MaterialAmount::Attributed {
                    bulk_umol: [600, 1200, 0, 0, 0, 0, 0],
                    ash_ug: 3,
                },
            ),
        ],
        [(TraceAccount::OrganicChlorine(HEAVY), 7)],
    )
    .unwrap();
    let output = card
        .run(&layout, &inlet, "aromatic", &BTreeMap::new())
        .unwrap();
    assert_eq!(output.extents, vec![(0, ReactionExtent(50))]);
    assert_eq!(
        bulk(&output.effluent, HEAVY),
        ([300, 600, 0, 0, 0, 0, 0], 3)
    );
    assert_eq!(
        bulk(&output.effluent, LIGHT),
        ([300, 300, 0, 0, 0, 0, 0], 0)
    );
    assert_eq!(species_nmol(&output.effluent, H2), 151_679);
    assert_closes(&layout, &weights, &inlet, &output.effluent);
}

fn delta_card(layout: &ComponentLayout) -> L0ConversionCard {
    L0ConversionCard::new(
        layout,
        hydrocracking_reactions(layout),
        vec![
            L0Variable {
                name: "watson".into(),
                reference: 12.0,
                bounds: [11.0, 13.0],
            },
            L0Variable {
                name: "api".into(),
                reference: 30.0,
                bounds: [29.0, 31.0],
            },
        ],
        vec![
            L0Mode {
                name: "delta".into(),
                conversions: BTreeMap::from([(
                    0,
                    DeltaBaseFraction {
                        base: 0.081,
                        slopes: BTreeMap::from([("watson".into(), 0.010), ("api".into(), 0.036)]),
                    },
                )]),
            },
            fixed_mode("maximum", 0.8),
        ],
        vec![ConversionChannel {
            reaction: 0,
            driver: attributed(HEAVY, 6),
        }],
        vec![(HEAVY, [2.15, 2.25]), (LIGHT, [2.35, 2.45])],
        1000,
    )
    .unwrap()
}

#[test]
fn delta_base_o10_arithmetic_and_operating_modes_drive_different_real_conversion() {
    let (layout, weights) = context();
    let card = delta_card(&layout);
    let inlet = feed(&layout, 200, 123);
    let inputs = BTreeMap::from([("watson".into(), 13.0), ("api".into(), 30.5)]);
    let fractions = card.evaluate_mode("delta", &inputs).unwrap();
    // O-10's 8.1 + 1.0 + 3.6*0.5 = 10.9, stated as a conversion fraction.
    assert!((fractions[&0] - 0.109).abs() < 1e-15);
    let delta = card.run(&layout, &inlet, "delta", &inputs).unwrap();
    let maximum = card.run(&layout, &inlet, "maximum", &inputs).unwrap();
    assert_eq!(delta.channels[0].reacted_parts, 109);
    assert_eq!(delta.channels[0].total_parts, 1000);
    assert_eq!(delta.extents, vec![(0, ReactionExtent(11))]);
    assert_eq!(maximum.extents, vec![(0, ReactionExtent(80))]);
    assert_ne!(delta.effluent, maximum.effluent);
    assert_closes(&layout, &weights, &inlet, &delta.effluent);
    assert_closes(&layout, &weights, &inlet, &maximum.effluent);
}

#[test]
fn domain_modes_and_control_names_never_silently_extrapolate() {
    let (layout, _) = context();
    let card = delta_card(&layout);
    let controls = BTreeMap::from([("watson".into(), 12.0), ("api".into(), 30.0)]);
    assert!(matches!(
        card.evaluate_mode("unregistered", &controls),
        Err(L0ConversionError::UnknownMode(_))
    ));
    let mut missing = controls.clone();
    missing.remove("api");
    assert!(matches!(
        card.evaluate_mode("delta", &missing),
        Err(L0ConversionError::MissingInput(_))
    ));
    let mut extra = controls.clone();
    extra.insert("temperature".into(), 400.0);
    assert!(matches!(
        card.evaluate_mode("delta", &extra),
        Err(L0ConversionError::UnexpectedInput(_))
    ));
    for value in [28.999, 31.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut outside = controls.clone();
        outside.insert("api".into(), value);
        let error = card.evaluate_mode("delta", &outside).unwrap_err();
        assert_eq!(error.refusal_code(), Some(106));
    }
    for endpoint in [29.0, 31.0] {
        let mut boundary = controls.clone();
        boundary.insert("api".into(), endpoint);
        card.evaluate_mode("delta", &boundary).unwrap();
    }
}

#[test]
fn a_one_nanomole_hydrogen_shortage_refuses_without_changing_feed() {
    let (layout, _) = context();
    let card = hydrocracker(&layout, 0.5);
    let inlet = feed(&layout, 50, -1); // 49.999 µmol available, 50 µmol required.
    let original = inlet.clone();
    let error = card
        .run(&layout, &inlet, "distillate", &BTreeMap::new())
        .err()
        .unwrap();
    assert!(matches!(
        error,
        L0ConversionError::Reaction(AttributedReactionError::NegativeInventory(
            ReactionCoordinate::Species(H2)
        ))
    ));
    assert_eq!(error.refusal_code(), Some(105));
    assert_eq!(error.subcase(), Some("extent_drives_species_negative"));
    assert_eq!(error.raised_by(), "forl-balance");
    assert_eq!(inlet, original);
}

#[test]
fn coupled_channels_cannot_each_spend_the_same_feed_atoms() {
    let (layout, _) = context();
    let reactions = AttributedReactionCard::admit_in_layout(
        identity("hcu", "l0", b"competing-reactions"),
        &layout,
        coordinates(),
        vec![
            ReactionColumn {
                index: 0,
                coefficients: vec![-1, -22, -10, 24, 10].into(),
            },
            ReactionColumn {
                index: 1,
                coefficients: vec![-1, -22, -10, 24, 10].into(),
            },
        ],
    )
    .unwrap();
    let channel = |reaction| ConversionChannel {
        reaction,
        driver: attributed(HEAVY, 6),
    };
    let target = || DeltaBaseFraction {
        base: 0.75,
        slopes: BTreeMap::new(),
    };
    let card = L0ConversionCard::new(
        &layout,
        reactions,
        vec![],
        vec![L0Mode {
            name: "competing".into(),
            conversions: BTreeMap::from([(0, target()), (1, target())]),
        }],
        vec![channel(0), channel(1)],
        vec![(HEAVY, [2.15, 2.25]), (LIGHT, [2.35, 2.45])],
        1000,
    )
    .unwrap();
    let inlet = feed(&layout, 200, 0);
    let before = inlet.digest();
    let error = card
        .run(&layout, &inlet, "competing", &BTreeMap::new())
        .err()
        .unwrap();
    assert!(matches!(
        &error,
        L0ConversionError::Reaction(AttributedReactionError::NegativeInventory(_))
    ));
    assert_eq!(error.refusal_code(), Some(105));
    assert_eq!(error.raised_by(), "forl-balance");
    assert_eq!(inlet.digest(), before);
}

fn hydrogenation(layout: &ComponentLayout, fraction: f64) -> L0ConversionCard {
    let reactions = AttributedReactionCard::admit_in_layout(
        identity("hcu", "l0", b"hydrogenation"),
        layout,
        vec![ReactionCoordinate::Species(H2), attributed(LIGHT, 1)],
        vec![ReactionColumn {
            index: 0,
            coefficients: vec![-1, 2].into(),
        }],
    )
    .unwrap();
    L0ConversionCard::new(
        layout,
        reactions,
        vec![],
        vec![fixed_mode("saturate", fraction)],
        vec![ConversionChannel {
            reaction: 0,
            driver: ReactionCoordinate::Species(H2),
        }],
        vec![(LIGHT, [0.0, 2.0])],
        1000,
    )
    .unwrap()
}

#[test]
fn a_negative_molecular_carry_does_not_create_a_fifth_whole_extent() {
    let (layout, weights) = context();
    let card = hydrogenation(&layout, 1.0);
    let inlet = StreamInventory::new(
        &layout,
        [
            (
                H2,
                MaterialAmount::Species {
                    umol: 5,
                    carry_nmol: -1,
                },
            ),
            (
                LIGHT,
                MaterialAmount::Attributed {
                    bulk_umol: [10, 10, 0, 0, 0, 0, 0],
                    ash_ug: 0,
                },
            ),
        ],
        [],
    )
    .unwrap();
    let output = card
        .run(&layout, &inlet, "saturate", &BTreeMap::new())
        .unwrap();
    assert_eq!(output.channels[0].available_driver_umol, 4);
    assert_eq!(output.channels[0].maximum_extent_umol, 4);
    assert_eq!(output.extents, vec![(0, ReactionExtent(4))]);
    assert_eq!(species_nmol(&output.effluent, H2), 999);
    assert_eq!(bulk(&output.effluent, LIGHT).0[1], 18);
    assert_closes(&layout, &weights, &inlet, &output.effluent);
}

#[test]
fn extents_above_f64_exact_integer_range_still_close_at_single_grain() {
    let (layout, weights) = context();
    let card = hydrogenation(&layout, 0.5);
    let x: i64 = (1 << 54) - 1;
    let inlet = StreamInventory::new(
        &layout,
        [
            (
                H2,
                MaterialAmount::Species {
                    umol: x,
                    carry_nmol: 0,
                },
            ),
            (
                LIGHT,
                MaterialAmount::Attributed {
                    bulk_umol: [x, 0, 0, 0, 0, 0, 0],
                    ash_ug: 0,
                },
            ),
        ],
        [],
    )
    .unwrap();
    let output = card
        .run(&layout, &inlet, "saturate", &BTreeMap::new())
        .unwrap();
    // The retained recipient has the lower ComponentIx and wins the exact tie.
    assert_eq!(
        output.extents,
        vec![(0, ReactionExtent(9_007_199_254_740_991))]
    );
    assert_eq!(
        species_nmol(&output.effluent, H2),
        9_007_199_254_740_992_000
    );
    assert_eq!(bulk(&output.effluent, LIGHT).0[1], 18_014_398_509_481_982);
    assert_closes(&layout, &weights, &inlet, &output.effluent);
}

#[test]
fn a_nonconserving_closing_hydrogen_row_is_refused_at_card_admission() {
    let (layout, _) = context();
    let error = AttributedReactionCard::admit_in_layout(
        identity("hcu", "l0", b"planted-free-hydrogen"),
        &layout,
        coordinates(),
        vec![ReactionColumn {
            index: 0,
            coefficients: vec![0, -22, -10, 24, 10].into(),
        }],
    )
    .unwrap_err();
    assert_eq!(
        error,
        AttributedReactionError::NonConserving {
            reaction: 0,
            atomic_number: 1,
            residual: 2,
        }
    );
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(error.subcase(), Some("reaction_matrix_not_conserving"));
    assert_eq!(error.raised_by(), "forl-balance");
}

#[test]
fn elemental_conservation_does_not_override_the_product_hydrogen_carbon_band() {
    let (layout, _) = context();
    let card = L0ConversionCard::new(
        &layout,
        hydrocracking_reactions(&layout),
        vec![],
        vec![fixed_mode("bad-domain", 0.5)],
        vec![ConversionChannel {
            reaction: 0,
            driver: attributed(HEAVY, 6),
        }],
        vec![(HEAVY, [2.15, 2.25]), (LIGHT, [1.5, 2.3])],
        1000,
    )
    .unwrap();
    let inlet = feed(&layout, 200, 0);
    let before = inlet.digest();
    let error = card
        .run(&layout, &inlet, "bad-domain", &BTreeMap::new())
        .err()
        .unwrap();
    assert!(matches!(
        error,
        L0ConversionError::ProductHydrogenCarbon(LIGHT)
    ));
    assert_eq!(error.refusal_code(), Some(105));
    assert_eq!(inlet.digest(), before);
}

#[test]
fn zero_feed_has_zero_extents_without_manufacturing_products() {
    let (layout, _) = context();
    let card = hydrocracker(&layout, 1.0);
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let output = card
        .run(&layout, &empty, "distillate", &BTreeMap::new())
        .unwrap();
    assert_eq!(output.effluent, empty);
    assert_eq!(output.extents, vec![(0, ReactionExtent(0))]);
    assert_eq!(output.channels[0].maximum_extent_umol, 0);
    assert!(matches!(output.rung, Rung::L0));
}

#[test]
fn changed_carbon_or_hydrogen_accounts_require_explicit_feasibility_bands() {
    let (layout, _) = context();
    let error = L0ConversionCard::new(
        &layout,
        hydrocracking_reactions(&layout),
        vec![],
        vec![fixed_mode("missing-band", 0.5)],
        vec![ConversionChannel {
            reaction: 0,
            driver: attributed(HEAVY, 6),
        }],
        vec![(HEAVY, [2.15, 2.25])],
        1000,
    )
    .err()
    .unwrap();
    assert!(matches!(
        error,
        L0ConversionError::MissingHydrogenCarbonBand(LIGHT)
    ));
}

#[test]
fn a_non_l0_source_identity_cannot_be_silently_relabeled() {
    let (layout, _) = context();
    let reactions = AttributedReactionCard::admit_in_layout(
        identity("hcu", "l1", b"wrong-rung"),
        &layout,
        coordinates(),
        vec![ReactionColumn {
            index: 0,
            coefficients: vec![-1, -22, -10, 24, 10].into(),
        }],
    )
    .unwrap();
    let error = L0ConversionCard::new(
        &layout,
        reactions,
        vec![],
        vec![fixed_mode("pretend-l0", 0.5)],
        vec![ConversionChannel {
            reaction: 0,
            driver: attributed(HEAVY, 6),
        }],
        vec![(HEAVY, [2.15, 2.25]), (LIGHT, [2.35, 2.45])],
        1000,
    )
    .err()
    .unwrap();
    assert!(matches!(error, L0ConversionError::NonL0Card));
}

#[test]
fn configuration_binds_mode_parameters_domain_and_integer_denominator() {
    let (layout, _) = context();
    let first = hydrocracker(&layout, 0.5);
    assert_eq!(
        first.configuration_digest(),
        hydrocracker(&layout, 0.5).configuration_digest()
    );
    assert_ne!(
        first.configuration_digest(),
        hydrocracker(&layout, 0.51).configuration_digest()
    );
    let renamed = L0ConversionCard::new(
        &layout,
        hydrocracking_reactions(&layout),
        vec![],
        vec![fixed_mode("renamed", 0.5)],
        vec![ConversionChannel {
            reaction: 0,
            driver: attributed(HEAVY, 6),
        }],
        vec![(HEAVY, [2.15, 2.25]), (LIGHT, [2.35, 2.45])],
        1000,
    )
    .unwrap();
    assert_ne!(first.configuration_digest(), renamed.configuration_digest());
    let denominator = L0ConversionCard::new(
        &layout,
        hydrocracking_reactions(&layout),
        vec![],
        vec![fixed_mode("distillate", 0.5)],
        vec![ConversionChannel {
            reaction: 0,
            driver: attributed(HEAVY, 6),
        }],
        vec![(HEAVY, [2.15, 2.25]), (LIGHT, [2.35, 2.45])],
        2000,
    )
    .unwrap();
    assert_ne!(
        first.configuration_digest(),
        denominator.configuration_digest()
    );
    let inlet = feed(&layout, 200, 0);
    let a = first
        .run(&layout, &inlet, "distillate", &BTreeMap::new())
        .unwrap();
    let b = denominator
        .run(&layout, &inlet, "distillate", &BTreeMap::new())
        .unwrap();
    assert_eq!(a.effluent, b.effluent);
    assert_ne!(a.receipts[0].digest(), b.receipts[0].digest());

    let delta = delta_card(&layout);
    let mut variables: Vec<_> = delta.variables().values().cloned().collect();
    variables
        .iter_mut()
        .find(|v| v.name == "api")
        .unwrap()
        .bounds = [28.0, 32.0];
    let wider = L0ConversionCard::new(
        &layout,
        delta.reactions().clone(),
        variables,
        delta.modes().values().cloned().collect(),
        delta.channels().to_vec(),
        delta
            .hydrogen_to_carbon()
            .iter()
            .map(|(&ix, &band)| (ix, band))
            .collect(),
        delta.denominator(),
    )
    .unwrap();
    assert_ne!(delta.configuration_digest(), wider.configuration_digest());
    let controls_a = BTreeMap::from([("watson".into(), 12.0), ("api".into(), 30.0)]);
    let controls_b = BTreeMap::from([("watson".into(), 12.0), ("api".into(), 30.5)]);
    // This mode is constant, but the two declared requests remain distinguishable.
    let a = delta.run(&layout, &inlet, "maximum", &controls_a).unwrap();
    let b = delta.run(&layout, &inlet, "maximum", &controls_b).unwrap();
    assert_eq!(a.effluent, b.effluent);
    assert_ne!(a.request_digest, b.request_digest);

    let rebound = first
        .clone()
        .rebind(&layout, identity("hcu", "l0", b"new-source-revision"))
        .unwrap();
    assert_eq!(first.configuration_digest(), rebound.configuration_digest());
    let original = first
        .run(&layout, &inlet, "distillate", &BTreeMap::new())
        .unwrap();
    let revised = rebound
        .run(&layout, &inlet, "distillate", &BTreeMap::new())
        .unwrap();
    assert_eq!(original.effluent, revised.effluent);
    assert_ne!(original.request_digest, revised.request_digest);
    assert_ne!(original.receipts[0].digest(), revised.receipts[0].digest());
}

#[test]
fn a_valid_control_that_predicts_an_impossible_fraction_refuses_without_clipping() {
    let (layout, _) = context();
    let card = L0ConversionCard::new(
        &layout,
        hydrocracking_reactions(&layout),
        vec![L0Variable {
            name: "severity".into(),
            reference: 0.0,
            bounds: [-1.0, 1.0],
        }],
        vec![L0Mode {
            name: "delta".into(),
            conversions: BTreeMap::from([(
                0,
                DeltaBaseFraction {
                    base: 0.5,
                    slopes: BTreeMap::from([("severity".into(), 1.0)]),
                },
            )]),
        }],
        vec![ConversionChannel {
            reaction: 0,
            driver: attributed(HEAVY, 6),
        }],
        vec![(HEAVY, [2.15, 2.25]), (LIGHT, [2.35, 2.45])],
        1000,
    )
    .unwrap();
    for value in [-0.75, 0.75] {
        let error = card
            .evaluate_mode("delta", &BTreeMap::from([("severity".into(), value)]))
            .unwrap_err();
        assert!(matches!(
            error,
            L0ConversionError::InvalidFraction { reaction: 0, .. }
        ));
        assert_eq!(error.refusal_code(), Some(106));
    }
}

#[test]
fn the_fraction_is_quantized_to_declared_parts_before_extents_are_apportioned() {
    let (layout, _) = context();
    let inlet = feed(&layout, 200, 0);
    for (fraction, parts, extent) in [(0.25, 0, 0), (0.75, 2, 100)] {
        let card = L0ConversionCard::new(
            &layout,
            hydrocracking_reactions(&layout),
            vec![],
            vec![fixed_mode("coarse", fraction)],
            vec![ConversionChannel {
                reaction: 0,
                driver: attributed(HEAVY, 6),
            }],
            vec![(HEAVY, [2.15, 2.25]), (LIGHT, [2.35, 2.45])],
            2,
        )
        .unwrap();
        let output = card
            .run(&layout, &inlet, "coarse", &BTreeMap::new())
            .unwrap();
        assert_eq!(output.channels[0].reacted_parts, parts);
        assert_eq!(output.channels[0].total_parts, 2);
        assert_eq!(output.extents, vec![(0, ReactionExtent(extent))]);
    }
}

#[test]
fn a_single_atom_outside_the_hydrogen_carbon_band_is_not_hidden_by_float_rounding() {
    let (layout, _) = context();
    let base = hydrogenation(&layout, 1.0);
    let card = L0ConversionCard::new(
        &layout,
        base.reactions().clone(),
        vec![],
        vec![fixed_mode("saturate", 1.0)],
        base.channels().to_vec(),
        vec![(LIGHT, [0.0, 1.0])],
        1000,
    )
    .unwrap();
    let carbon: i64 = 1 << 54;
    let make_feed = |hydrogen| {
        StreamInventory::new(
            &layout,
            [
                (
                    H2,
                    MaterialAmount::Species {
                        umol: 1,
                        carry_nmol: 0,
                    },
                ),
                (
                    LIGHT,
                    MaterialAmount::Attributed {
                        bulk_umol: [carbon, hydrogen, 0, 0, 0, 0, 0],
                        ash_ug: 0,
                    },
                ),
            ],
            [],
        )
        .unwrap()
    };
    let impossible = make_feed(carbon - 1);
    // The exact final ratio is (2^54+1)/2^54 > 1. A floating inventory
    // conversion would erase that final hydrogen atom before the comparison.
    assert_eq!(((carbon + 1) as f64) / (carbon as f64), 1.0);
    let error = card
        .run(&layout, &impossible, "saturate", &BTreeMap::new())
        .err()
        .unwrap();
    assert!(matches!(
        error,
        L0ConversionError::ProductHydrogenCarbon(LIGHT)
    ));
    assert_eq!(error.refusal_code(), Some(105));
    let exact = card
        .run(
            &layout,
            &make_feed(carbon - 2),
            "saturate",
            &BTreeMap::new(),
        )
        .unwrap();
    assert_eq!(bulk(&exact.effluent, LIGHT).0[1], carbon);
    assert_eq!(species_nmol(&exact.effluent, H2), 0);
}

#[test]
fn hydrogen_carbon_bounds_handle_subnormal_extreme_and_adjacent_binary64_values() {
    let (layout, _) = context();
    let base = hydrogenation(&layout, 1.0);
    let least = f64::from_bits(1);
    let below_one = f64::from_bits(1.0f64.to_bits() - 1);
    let above_one = f64::from_bits(1.0f64.to_bits() + 1);
    let cases = [
        (true, [0.0, least], false),
        (true, [0.0, f64::MAX], true),
        (true, [f64::MAX, f64::MAX], false),
        (true, [least, 1.0], true),
        (true, [1.0, 1.0], true),
        (true, [0.0, below_one], false),
        (true, [above_one, f64::MAX], false),
        (true, [0.0, 0.0], false),
        (false, [0.0, least], true),
        (false, [least, f64::MAX], false),
        (false, [0.0, 0.0], true),
    ];
    for (react, band, accepted) in cases {
        let card = L0ConversionCard::new(
            &layout,
            base.reactions().clone(),
            vec![],
            vec![fixed_mode("saturate", 1.0)],
            base.channels().to_vec(),
            vec![(LIGHT, band)],
            1000,
        )
        .unwrap();
        let inlet = StreamInventory::new(
            &layout,
            [
                (
                    H2,
                    MaterialAmount::Species {
                        umol: i64::from(react),
                        carry_nmol: 0,
                    },
                ),
                (
                    LIGHT,
                    MaterialAmount::Attributed {
                        bulk_umol: [4, if react { 2 } else { 0 }, 0, 0, 0, 0, 0],
                        ash_ug: 0,
                    },
                ),
            ],
            [],
        )
        .unwrap();
        let result = card.run(&layout, &inlet, "saturate", &BTreeMap::new());
        assert_eq!(result.is_ok(), accepted, "react={react}; H/C band={band:?}");
        if let Ok(output) = result {
            assert_eq!(
                bulk(&output.effluent, LIGHT).0[1],
                if react { 4 } else { 0 }
            );
        } else {
            assert_eq!(result.unwrap_err().refusal_code(), Some(105));
        }
    }
}

/// RC-19: the bare plant stopped at hour 4,338, when the charge held 9 umol of carbon and one reaction takes 24.
#[test]
fn a_charge_of_less_than_one_reaction_says_that_the_reactant_has_run_out() {
    let (layout, _) = context();
    let card = hydrocracker(&layout, 0.5);
    let oil = |carbon, hydrogen| {
        let amount = MaterialAmount::Attributed {
            bulk_umol: [carbon, hydrogen, 0, 0, 0, 0, 0],
            ash_ug: 0,
        };
        let hydrogen = MaterialAmount::Species {
            umol: 1_000,
            carry_nmol: 0,
        };
        StreamInventory::new(&layout, [(H2, hydrogen), (HEAVY, amount)], []).unwrap()
    };
    let run = |inlet: &StreamInventory| {
        card.run(&layout, inlet, "distillate", &BTreeMap::new())
            .err()
    };
    // Oil that is too rich in hydrogen reacts away and leaves hydrogen without carbon. That is no empty tank.
    let all = hydrocracker(&layout, 1.0);
    let gas = MaterialAmount::Species {
        umol: 100_000,
        carry_nmol: 0,
    };
    let rich = MaterialAmount::Attributed {
        bulk_umol: [2_400, 5_500, 0, 0, 0, 0, 0],
        ash_ug: 0,
    };
    let rich = StreamInventory::new(&layout, [(H2, gas), (HEAVY, rich)], []).unwrap();
    assert_eq!(
        all.run(&layout, &rich, "distillate", &BTreeMap::new())
            .err(),
        Some(L0ConversionError::ProductHydrogenCarbon(HEAVY))
    );
    // One reaction of this card takes ten carbon atoms.
    let empty = run(&oil(9, 19)).unwrap();
    assert_eq!(
        empty,
        L0ConversionError::LessThanOneReaction {
            component: HEAVY,
            carbon_umol: 9,
            needs_umol: 10
        }
    );
    assert_eq!(empty.refusal_code(), Some(105));
    // One reaction's worth is not too little, and oil that is wrong is still called wrong.
    assert_eq!(
        run(&oil(10, 23)),
        Some(L0ConversionError::ProductHydrogenCarbon(HEAVY))
    );
    assert_eq!(
        run(&oil(2_400, 5_500)),
        Some(L0ConversionError::ProductHydrogenCarbon(HEAVY))
    );
    assert_eq!(run(&oil(2_400, 5_280)), None);
}
