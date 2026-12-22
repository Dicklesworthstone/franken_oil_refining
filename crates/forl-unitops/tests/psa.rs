//! Synthetic recovery tables test exact material semantics, not PSA calibration.
use forl_stream::{
    ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory, TraceAccount,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::psa::{PsaCard, PsaConditions, PsaError, PsaPurity, PsaRecoveryCurve};

const H2: ComponentIx = ComponentIx(0);
const CH4: ComponentIx = ComponentIx(1);
const CO: ComponentIx = ComponentIx(2);
const CO2: ComponentIx = ComponentIx(3);
const N2: ComponentIx = ComponentIx(4);
const OIL: ComponentIx = ComponentIx(5);

fn purity(n: u64, d: u64) -> PsaPurity {
    PsaPurity::new(n, d).unwrap()
}
fn amount(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("fixture").unwrap(),
        digest: Digest32::of("psa-fixture", b"layout"),
    };
    let molecule = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("fixture").unwrap(),
    };
    ComponentLayout::new(
        revision.clone(),
        vec![
            (H2, molecule("H2", &[(1, 2)])),
            (CH4, molecule("CH4", &[(1, 4), (6, 1)])),
            (CO, molecule("CO", &[(6, 1), (8, 1)])),
            (CO2, molecule("CO2", &[(6, 1), (8, 2)])),
            (N2, molecule("N2", &[(7, 2)])),
            (
                OIL,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("gas-oil").unwrap(),
                    characterization: revision,
                },
            ),
        ],
    )
    .unwrap()
}

fn curve() -> PsaRecoveryCurve {
    PsaRecoveryCurve::new(
        vec![1_000_000.0, 2_500_000.0],
        vec![purity(9, 10), purity(99, 100)],
        vec![800, 650, 900, 750],
        1000,
    )
    .unwrap()
}

fn card(layout: &ComponentLayout) -> PsaCard {
    PsaCard::new(
        layout,
        H2,
        curve(),
        [CH4, CO, CO2, N2].map(|ix| (ix, vec![200, 20, 100, 10])),
        None,
    )
    .unwrap()
}

fn conditions(requested_purity: PsaPurity) -> PsaConditions {
    PsaConditions {
        feed_pressure_pa: 2_500_000.0,
        requested_purity,
    }
}

fn feed(layout: &ComponentLayout) -> StreamInventory {
    StreamInventory::new(
        layout,
        [
            (H2, amount(2_400_000, 0)),
            (CH4, amount(300_000, 0)),
            (CO, amount(400_000, 0)),
            (CO2, amount(300_000, 0)),
        ],
        [],
    )
    .unwrap()
}

fn nmol(stock: &StreamInventory, ix: ComponentIx) -> i128 {
    match stock.rows().get(&ix) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined molecule expected"),
    }
}

#[test]
fn characterized_purity_cycle_trades_hydrogen_recovery_for_impurity_rejection() {
    let layout = layout();
    let feed = feed(&layout);
    let card = card(&layout);
    let loose = card.run(&layout, &feed, conditions(purity(9, 10))).unwrap();
    let tight = card
        .run(&layout, &feed, conditions(purity(99, 100)))
        .unwrap();
    assert_eq!(loose.product_hydrogen_nmol, 2_160_000_000);
    assert_eq!(loose.product_total_nmol, 2_260_000_000);
    assert_eq!(tight.product_hydrogen_nmol, 1_800_000_000);
    assert_eq!(tight.product_total_nmol, 1_810_000_000);
    assert_eq!(nmol(&tight.product, CH4), 3_000_000);
    assert_eq!(nmol(&tight.product, CO), 4_000_000);
    assert_eq!(nmol(&tight.product, CO2), 3_000_000);
    assert!(tight.product_purity().unwrap() > loose.product_purity().unwrap());
    assert!(tight.product_hydrogen_nmol < loose.product_hydrogen_nmol);
    for result in [loose, tight] {
        assert_eq!(
            StreamInventory::mix(&layout, &[result.product, result.tail_gas]).unwrap(),
            feed,
        );
        assert!(!result.receipts.is_empty());
    }
}

#[test]
fn pressure_changes_actual_recovery_and_does_not_guarantee_requested_purity() {
    let layout = layout();
    let card = card(&layout);
    let feed = feed(&layout);
    let low = PsaConditions {
        feed_pressure_pa: 1_000_000.0,
        requested_purity: purity(9, 10),
    };
    let low_result = card.run(&layout, &feed, low).unwrap();
    let high_result = card.run(&layout, &feed, conditions(purity(9, 10))).unwrap();
    assert_eq!(low_result.product_hydrogen_nmol, 1_920_000_000);
    assert!(low_result.product_hydrogen_nmol < high_result.product_hydrogen_nmol);
    assert!(low_result.product_purity().unwrap() < high_result.product_purity().unwrap());
    let error = card
        .run(
            &layout,
            &feed,
            PsaConditions {
                requested_purity: purity(99, 100),
                ..low
            },
        )
        .unwrap_err();
    assert!(matches!(
        error,
        PsaError::UnattainablePurity {
            hydrogen_nmol: 1_560_000_000,
            total_nmol: 1_580_000_000,
            ..
        }
    ));
    assert_eq!(error.refusal_code(), Some(110));
}

#[test]
fn interpolation_is_bounded_and_preserves_exact_knots() {
    let layout = layout();
    let card = card(&layout);
    let r = card
        .recoveries(PsaConditions {
            feed_pressure_pa: 1_750_000.0,
            requested_purity: purity(189, 200),
        })
        .unwrap();
    let hydrogen = r.iter().find(|r| r.component == H2).unwrap();
    assert!((773..=775).contains(&hydrogen.product_parts));
    assert_eq!(hydrogen.denominator, 1000);
    for (pressure, requested, expected) in [
        (1_000_000.0, purity(9, 10), 800),
        (1_000_000.0, purity(99, 100), 650),
        (2_500_000.0, purity(9, 10), 900),
        (2_500_000.0, purity(99, 100), 750),
    ] {
        let rows = card
            .recoveries(PsaConditions {
                feed_pressure_pa: pressure,
                requested_purity: requested,
            })
            .unwrap();
        assert_eq!(
            rows.iter()
                .find(|r| r.component == H2)
                .unwrap()
                .product_parts,
            expected,
        );
    }
}

#[test]
fn hydrogen_recovery_is_conservative_at_coarse_grain() {
    let layout = layout();
    let feed = StreamInventory::new(&layout, [(H2, amount(3, 0))], []).unwrap();
    let result = card(&layout)
        .run(&layout, &feed, conditions(purity(9, 10)))
        .unwrap();
    assert_eq!(nmol(&result.product, H2), 2_000);
    assert_eq!(nmol(&result.tail_gas, H2), 1_000);
    assert_eq!(result.product_purity(), Some(1.0));
}

#[allow(
    clippy::assertions_on_constants,
    reason = "the assertion states the arithmetic that this test relies on"
)]
#[test]
fn post_split_purity_rejects_a_coarse_product_that_continuous_recovery_would_pass() {
    let layout = layout();
    let curve = PsaRecoveryCurve::new(
        vec![1e6, 3e6],
        vec![purity(4, 5), purity(9, 10)],
        vec![900; 4],
        1000,
    )
    .unwrap();
    let card = PsaCard::new(&layout, H2, curve, [(N2, vec![500; 4])], None).unwrap();
    let feed = StreamInventory::new(&layout, [(H2, amount(3, 0)), (N2, amount(1, 0))], []).unwrap();
    // The continuous model passes 80%. H2 rounds conservatively to 2 umol;
    // the exact impurity split assigns its tied 1 umol to the product port.
    assert!(2.7 / 3.2 > 0.8);
    let error = card
        .run(&layout, &feed, conditions(purity(4, 5)))
        .unwrap_err();
    assert!(matches!(
        error,
        PsaError::UnattainablePurity {
            hydrogen_nmol: 2_000,
            total_nmol: 3_000,
            ..
        }
    ));
}

#[test]
fn signed_nanomole_carries_survive_product_and_tailgas_recombination() {
    let layout = layout();
    let card = PsaCard::new(&layout, H2, curve(), [(N2, vec![0; 4])], None).unwrap();
    let feed =
        StreamInventory::new(&layout, [(H2, amount(3, -1)), (N2, amount(1, 1))], []).unwrap();
    let result = card.run(&layout, &feed, conditions(purity(9, 10))).unwrap();
    assert_eq!(result.feed_total_nmol, 4000);
    assert_eq!(result.product_hydrogen_nmol, 2699);
    assert_eq!(nmol(&result.tail_gas, H2), 300);
    assert_eq!(nmol(&result.tail_gas, N2), 1001);
    assert_eq!(
        StreamInventory::mix(&layout, &[result.product, result.tail_gas]).unwrap(),
        feed,
    );
}

#[test]
fn purity_comparison_is_exact_beyond_float_and_multiplication_precision() {
    let maximum = u128::MAX;
    assert_eq!((maximum - 1) as f64 / maximum as f64, 1.0);
    assert!(!purity(1, 1).accepts(maximum - 1, maximum));
    assert!(purity(u64::MAX - 1, u64::MAX).accepts(maximum - 1, maximum));
    assert!(!purity(1, 2).accepts(0, 0));
    assert!(!purity(1, 2).accepts(maximum, maximum - 1));
    assert!(purity(2, 3).accepts(2, 3));
    assert!(!purity(2, 3).accepts(3, 5));
    assert_eq!(purity(900, 1000), purity(9, 10));
}

#[test]
fn capacity_counts_actual_signed_nanomoles() {
    let layout = layout();
    let card = PsaCard::new(&layout, H2, curve(), [], Some(10_000)).unwrap();
    let exact = StreamInventory::new(&layout, [(H2, amount(10, 0))], []).unwrap();
    card.run(&layout, &exact, conditions(purity(9, 10)))
        .unwrap();
    let over = StreamInventory::new(&layout, [(H2, amount(10, 1))], []).unwrap();
    let error = card
        .run(&layout, &over, conditions(purity(9, 10)))
        .unwrap_err();
    assert!(matches!(
        error,
        PsaError::CapacityExceeded {
            actual_nmol: 10_001,
            maximum_nmol: 10_000,
        }
    ));
    assert_eq!(error.refusal_code(), Some(111));
}

#[test]
fn zero_feed_is_not_certified_purity_and_no_hydrogen_cannot_make_product() {
    let layout = layout();
    let card = card(&layout);
    let zero = StreamInventory::new(&layout, [], []).unwrap();
    let result = card
        .run(&layout, &zero, conditions(purity(99, 100)))
        .unwrap();
    assert_eq!(result.product_purity(), None);
    assert!(result.product.rows().is_empty() && result.tail_gas.rows().is_empty());
    let inert = StreamInventory::new(&layout, [(N2, amount(1000, 0))], []).unwrap();
    assert_eq!(
        card.run(&layout, &inert, conditions(purity(99, 100)))
            .unwrap_err(),
        PsaError::EmptyHydrogenProduct,
    );
}

#[test]
fn unknown_species_traces_and_invalid_molecular_bindings_refuse() {
    let layout = layout();
    let card = PsaCard::new(&layout, H2, curve(), [], None).unwrap();
    let feed =
        StreamInventory::new(&layout, [(H2, amount(1000, 0)), (N2, amount(10, 0))], []).unwrap();
    assert_eq!(
        card.run(&layout, &feed, conditions(purity(9, 10)))
            .unwrap_err(),
        PsaError::MissingSpecies(N2),
    );
    let trace = StreamInventory::new(
        &layout,
        [(H2, amount(1000, 0))],
        [(TraceAccount::HydrogenChloride, 1)],
    )
    .unwrap();
    assert_eq!(
        card.run(&layout, &trace, conditions(purity(9, 10)))
            .unwrap_err(),
        PsaError::FeedContainsTraces,
    );
    assert_eq!(
        PsaCard::new(&layout, CH4, curve(), [], None).unwrap_err(),
        PsaError::InvalidHydrogenBinding(CH4),
    );
    assert_eq!(
        PsaCard::new(&layout, H2, curve(), [(OIL, vec![0; 4])], None).unwrap_err(),
        PsaError::InvalidSpeciesBinding(OIL),
    );
}

#[test]
fn invalid_grid_monotonicity_and_extrapolation_refuse() {
    assert!(PsaPurity::new(0, 1).is_err());
    assert!(PsaPurity::new(1, 0).is_err());
    assert!(
        PsaRecoveryCurve::new(
            vec![1e6, 3e6],
            vec![purity(9, 10), purity(99, 100)],
            vec![800, 850, 900, 950],
            1000,
        )
        .is_err()
    );
    let layout = layout();
    assert!(PsaCard::new(&layout, H2, curve(), [(N2, vec![100, 1, 200, 1])], None,).is_err());
    assert!(PsaCard::new(&layout, H2, curve(), [(N2, vec![100, 200, 1, 1])], None,).is_err());
    let card = card(&layout);
    assert_eq!(
        card.recoveries(conditions(purity(999, 1000))).unwrap_err(),
        PsaError::PurityOutsideEnvelope,
    );
    for pressure in [0.0, 999_999.0, 2_500_001.0, f64::NAN] {
        assert_eq!(
            card.recoveries(PsaConditions {
                feed_pressure_pa: pressure,
                ..conditions(purity(9, 10))
            })
            .unwrap_err(),
            PsaError::PressureOutsideDomain,
        );
    }
}

#[test]
fn identity_binds_actual_impurity_grid_and_capacity() {
    let layout = layout();
    let a = PsaCard::new(&layout, H2, curve(), [(N2, vec![100, 1, 100, 1])], None).unwrap();
    let b = PsaCard::new(&layout, H2, curve(), [(N2, vec![100, 2, 100, 2])], None).unwrap();
    let c = PsaCard::new(
        &layout,
        H2,
        curve(),
        [(N2, vec![100, 1, 100, 1])],
        Some(100_000),
    )
    .unwrap();
    assert_ne!(a.configuration_digest(), b.configuration_digest());
    assert_ne!(a.configuration_digest(), c.configuration_digest());
    assert_eq!(a.clone().configuration_digest(), a.configuration_digest());
}
