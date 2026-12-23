//! Inventory-bound Refutas blending composed with the existing exact quality owner.
use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_stream::blend::{
    BlendError, BlendGrade, BlendInput, BlendResult, CharacterizedSplitError, CharacterizedStock,
    GradeFailure, RefutasCard,
};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ElementMassFractionLimit,
    ElementQualitySpec, MaterialAmount, RecipientWeight, SplitError, StreamInventory, TraceAccount,
};
use forl_types::{DependencyRef, Digest32, PassportId, ReferenceKind, SpeciesToken};

const WATER: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);
const OIL_A: ComponentIx = ComponentIx(2);
const OIL_B: ComponentIx = ComponentIx(3);
const T40: u32 = 313_150;

fn source(tag: &str) -> DependencyRef {
    DependencyRef {
        kind: ReferenceKind::parse("synthetic-viscosity").unwrap(),
        digest: Digest32::of("blend.fixture", tag.as_bytes()),
    }
}

fn make_context(tag: &str, hydrogen_weight: i64) -> (ComponentLayout, AtomicWeights) {
    let revision = source(tag);
    let molecule = |name: &str, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    let oil = |name| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(),
        characterization: revision.clone(),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (WATER, molecule("H2O", vec![(1, 2), (8, 1)])),
            (H2S, molecule("H2S", vec![(1, 2), (16, 1)])),
            (OIL_A, oil("oil-a")),
            (OIL_B, oil("oil-b")),
        ],
    )
    .unwrap();
    let weights = AtomicWeights::new(
        source("integer-weights").digest,
        &[
            (1, hydrogen_weight),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (16, 32_000_000),
            (17, 35_000_000),
            (23, 51_000_000),
            (28, 58_000_000),
            (80, 200_000_000),
        ],
    )
    .unwrap();
    (layout, weights)
}

fn context() -> (ComponentLayout, AtomicWeights) {
    make_context("layout", 1_000_000)
}

fn material(
    layout: &ComponentLayout,
    component: ComponentIx,
    carbon: i64,
    hydrogen: i64,
) -> StreamInventory {
    StreamInventory::new(
        layout,
        [(
            component,
            MaterialAmount::Attributed {
                bulk_umol: [carbon, hydrogen, 0, 0, 0, 0, 0],
                ash_ug: 0,
            },
        )],
        [],
    )
    .unwrap()
}

fn profile(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    inventory: StreamInventory,
    viscosity: f64,
    tag: &str,
) -> CharacterizedStock {
    CharacterizedStock::new(layout, weights, inventory, source(tag), T40, viscosity).unwrap()
}

fn card() -> RefutasCard {
    RefutasCard::new(source("refutas"), T40, [1.0, 1000.0]).unwrap()
}

fn pair<'a>(a: &'a CharacterizedStock, b: &'a CharacterizedStock) -> [BlendInput<'a>; 2] {
    [
        BlendInput {
            id: ReferenceKind::parse("a").unwrap(),
            stock: a,
        },
        BlendInput {
            id: ReferenceKind::parse("b").unwrap(),
            stock: b,
        },
    ]
}

fn evaluate(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    stock: &CharacterizedStock,
) -> BlendResult {
    card()
        .blend(
            layout,
            weights,
            &[BlendInput {
                id: ReferenceKind::parse("one").unwrap(),
                stock,
            }],
        )
        .unwrap()
}

fn element_limit(element: u8, numerator: u64, denominator: u64) -> ElementMassFractionLimit {
    ElementMassFractionLimit {
        passport: PassportId::parse(&format!("PP-SITE-000001-BLEND-1-element-{element}")).unwrap(),
        element,
        maximum_numerator: numerator,
        maximum_denominator: denominator,
    }
}

fn sulfur_limit(numerator: u64, denominator: u64) -> ElementMassFractionLimit {
    element_limit(16, numerator, denominator)
}

#[test]
fn refutas_known_answer_uses_equal_actual_masses_and_is_not_an_arithmetic_mean() {
    let (layout, weights) = context();
    let a = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 1000, 2000),
        10.0,
        "a",
    );
    let b = profile(
        &layout,
        &weights,
        material(&layout, OIL_B, 1000, 2000),
        380.0,
        "b",
    );
    let result = card().blend(&layout, &weights, &pair(&a, &b)).unwrap();
    assert_eq!(a.mass_fg(), b.mass_fg());
    assert!((result.quality.viscosity_cst() - 42.16165379250549).abs() < 1e-10);
    assert!((result.quality.viscosity_cst() - 195.0).abs() > 150.0);
    assert_eq!(result.quality.total_mass_fg(), 28_000_000_000_000);
    assert_eq!(result.stock.mass_fg(), result.quality.total_mass_fg());
    assert_eq!(
        result.quality.inventory_digest(),
        result.stock.inventory().digest()
    );
    assert_eq!(result.stock.source().digest, result.receipt.digest());
    assert_eq!(
        result.stock.inventory().elements(&layout).unwrap(),
        StreamInventory::mix(&layout, &[a.inventory().clone(), b.inventory().clone()])
            .unwrap()
            .elements(&layout)
            .unwrap()
    );
}

/// Two hundred equal stocks are as good as one. Each of them rounds the sum the same way. Without its correction the sum would be off by 3e-13
/// here, and with the correction turned round by 6e-13.
#[test]
fn a_blend_of_many_stocks_does_not_collect_rounding_errors() {
    let (layout, weights) = context();
    let stock = |amount, viscosity| {
        let inventory = material(&layout, OIL_A, amount, 0);
        profile(&layout, &weights, inventory, viscosity, "part")
    };
    let (large, small, together) = (stock(1000, 900.0), stock(1, 40.0), stock(200, 40.0));
    let inputs: Vec<_> = (0..=200)
        .map(|k| BlendInput {
            id: ReferenceKind::parse(&format!("part-{k:03}")).unwrap(),
            stock: if k == 0 { &large } else { &small },
        })
        .collect();
    let viscosity = |inputs: &[BlendInput<'_>]| {
        let blend = card().blend(&layout, &weights, inputs).unwrap();
        blend.quality.viscosity_cst()
    };
    let off = (viscosity(&inputs) / viscosity(&pair(&large, &together)) - 1.0).abs();
    assert!(off < 1e-14, "{off:e}");
}

#[test]
fn homogeneous_draws_carry_profiles_but_blend_weights_use_the_actual_integer_children() {
    let (layout, weights) = context();
    let a = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 1001, 2001),
        10.0,
        "a",
    );
    let before = a.digest();
    let split = a
        .split(
            &layout,
            &weights,
            &IntegerApportioner,
            &[
                RecipientWeight {
                    component: ComponentIx(0),
                    weight: 1,
                },
                RecipientWeight {
                    component: ComponentIx(1),
                    weight: 1,
                },
            ],
        )
        .unwrap();
    assert_eq!(a.digest(), before);
    assert_eq!(a.mass_fg(), 14_013_000_000_000);
    assert_eq!(split.children[0].1.mass_fg(), 7_013_000_000_000);
    assert_eq!(split.children[1].1.mass_fg(), 7_000_000_000_000);
    assert_ne!(split.children[1].1.mass_fg() * 2, a.mass_fg());
    for (_, child) in &split.children {
        assert_eq!(child.viscosity_cst(), a.viscosity_cst());
        assert_eq!(child.temperature_mk(), T40);
        child
            .check_binding(&layout, &weights, child.inventory())
            .unwrap();
        assert_ne!(child.source().digest, a.source().digest);
    }
    assert!(!split.receipts.is_empty());
    let b = profile(
        &layout,
        &weights,
        material(&layout, OIL_B, 1000, 2000),
        380.0,
        "b",
    );
    let result = card()
        .blend(&layout, &weights, &pair(&split.children[1].1, &b))
        .unwrap();
    assert_eq!(result.quality.total_mass_fg(), 21_000_000_000_000);
    // Actual masses are exactly 1:2, despite the nominal one-half draw request.
    assert!((result.quality.viscosity_cst() - 79.0319112098633).abs() < 1e-10);
}

#[test]
fn every_trace_ash_and_signed_molecular_carry_enters_actual_mass_and_native_quality() {
    let (layout, weights) = context();
    let a = StreamInventory::new(
        &layout,
        [
            (
                WATER,
                MaterialAmount::Species {
                    umol: 1,
                    carry_nmol: -100,
                },
            ),
            (
                OIL_A,
                MaterialAmount::Attributed {
                    bulk_umol: [8, 16, 1, 1, 1, 1, 1],
                    ash_ug: 7,
                },
            ),
        ],
        [
            (TraceAccount::OrganicChlorine(OIL_A), 11),
            (TraceAccount::SodiumChloride, 13),
            (TraceAccount::Mercury, 17),
        ],
    )
    .unwrap();
    let b = StreamInventory::new(
        &layout,
        [
            (
                H2S,
                MaterialAmount::Species {
                    umol: 1,
                    carry_nmol: -37,
                },
            ),
            (
                OIL_B,
                MaterialAmount::Attributed {
                    bulk_umol: [1, 2, 0, 0, 0, 0, 0],
                    ash_ug: 1,
                },
            ),
        ],
        [(TraceAccount::SodiumChloride, 7)],
    )
    .unwrap();
    let a = profile(&layout, &weights, a, 10.0, "a");
    let b = profile(&layout, &weights, b, 100.0, "b");
    let result = card().blend(&layout, &weights, &pair(&a, &b)).unwrap();
    // Independent formulas: 900 nmol H2O; 963 nmol H2S; 9 umol C,
    // 18 umol H, 1 umol each S/N/O/Ni/V; 8 ug ash; 11 nmol Cl;
    // 20 nmol NaCl and 17 nmol Hg.
    assert_eq!(a.mass_fg(), 310_739_000_000);
    assert_eq!(b.mass_fg(), 48_148_000_000);
    assert_eq!(result.quality.total_mass_fg(), 358_887_000_000);
    let expected = [
        (6, 108_000_000_000_u128),
        (1, 21_726_000_000),
        (16, 62_816_000_000),
        (7, 14_000_000_000),
        (8, 30_400_000_000),
        (28, 58_000_000_000),
        (23, 51_000_000_000),
        (17, 1_085_000_000),
        (11, 460_000_000),
        (80, 3_400_000_000),
    ];
    let specification = ElementQualitySpec::new(
        expected
            .iter()
            .map(|&(z, _)| element_limit(z, 1, 1))
            .collect(),
    )
    .unwrap();
    let quality = specification
        .evaluate(&layout, &weights, result.stock.inventory())
        .unwrap();
    assert!(quality.passed());
    assert_eq!(
        quality.inventory_digest(),
        result.quality.inventory_digest()
    );
    assert_eq!(quality.total_mass_fg(), result.quality.total_mass_fg());
    for (z, mass) in expected {
        let check = quality
            .checks()
            .iter()
            .find(|check| check.element == z)
            .unwrap();
        assert_eq!(check.element_mass_fg, mass, "element {z}");
    }
    assert_eq!(
        result.stock.inventory().traces()[&TraceAccount::SodiumChloride],
        20
    );
    let elements = result.stock.inventory().elements(&layout).unwrap();
    assert_eq!(elements.ash_ug, 8);
    let elemental_mass: u128 = quality
        .checks()
        .iter()
        .map(|check| check.element_mass_fg)
        .sum();
    assert_eq!(
        elemental_mass + 8_000_000_000,
        result.quality.total_mass_fg()
    );
}

#[test]
fn native_sulfur_constraints_use_the_actual_blend_and_an_exact_one_fg_boundary() {
    let (layout, weights) = context();
    let inventory = StreamInventory::new(
        &layout,
        [(
            OIL_A,
            MaterialAmount::Attributed {
                bulk_umol: [8, 0, 1, 0, 0, 0, 0],
                ash_ug: 0,
            },
        )],
        [],
    )
    .unwrap();
    let stock = profile(&layout, &weights, inventory, 20.0, "sulfur");
    let result = evaluate(&layout, &weights, &stock);
    assert_eq!(result.quality.total_mass_fg(), 128_000_000_000);
    let exact = ElementQualitySpec::new(vec![sulfur_limit(1, 4)]).unwrap();
    let report = exact
        .evaluate(&layout, &weights, result.stock.inventory())
        .unwrap();
    assert!(report.passed());
    assert_eq!(report.checks()[0].element_mass_fg, 32_000_000_000);
    assert_eq!(report.inventory_digest(), result.quality.inventory_digest());
    let stricter =
        ElementQualitySpec::new(vec![sulfur_limit(31_999_999_999, 128_000_000_000)]).unwrap();
    let refused = stricter
        .evaluate(&layout, &weights, result.stock.inventory())
        .unwrap();
    assert!(!refused.passed());
    assert_eq!(refused.checks()[0].maximum_numerator, 31_999_999_999);
    assert_eq!(refused.checks()[0].maximum_denominator, 128_000_000_000);
    // The independent viscosity condition can pass while sulfur refuses.
    assert!(
        BlendGrade::new(T40, [20.0, 20.0])
            .unwrap()
            .evaluate(&result.quality)
            .unwrap()
            .passed()
    );
}

#[test]
fn large_integer_masses_remain_exact_while_only_property_weights_use_binary64() {
    let (layout, weights) = context();
    let a = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, i64::MAX, i64::MAX),
        10.0,
        "large-a",
    );
    let b = profile(
        &layout,
        &weights,
        material(&layout, OIL_B, i64::MAX, i64::MAX),
        380.0,
        "large-b",
    );
    assert_eq!(a.mass_fg(), 119_903_836_479_112_085_491_000_000_000);
    assert_eq!(b.mass_fg(), a.mass_fg());
    let result = card().blend(&layout, &weights, &pair(&a, &b)).unwrap();
    assert_eq!(
        result.quality.total_mass_fg(),
        239_807_672_958_224_170_982_000_000_000
    );
    let elements = result.stock.inventory().elements(&layout).unwrap();
    assert_eq!(elements.atoms_nmol[6], i128::from(i64::MAX) * 2000);
    assert_eq!(elements.atoms_nmol[1], i128::from(i64::MAX) * 2000);
    assert!((result.quality.viscosity_cst() - 42.16165379250549).abs() < 1e-10);
}

#[test]
fn changing_material_in_the_same_slot_invalidates_the_old_characterization() {
    let (layout, weights) = context();
    let inventory = material(&layout, OIL_A, 1000, 2000);
    let stock = profile(&layout, &weights, inventory.clone(), 10.0, "opening");
    stock.check_binding(&layout, &weights, &inventory).unwrap();
    let reacted = material(&layout, OIL_A, 1000, 2002);
    let error = stock
        .check_binding(&layout, &weights, &reacted)
        .unwrap_err();
    assert!(matches!(error, BlendError::StaleInventory { .. }));
    let topped_up = StreamInventory::mix(&layout, &[inventory.clone(), inventory]).unwrap();
    assert!(matches!(
        stock.check_binding(&layout, &weights, &topped_up),
        Err(BlendError::StaleInventory { .. })
    ));
}

#[test]
fn layout_and_actual_atomic_weights_are_both_part_of_the_binding() {
    let (layout, weights) = context();
    let stock = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 1000, 2000),
        10.0,
        "a",
    );
    let (foreign_layout, foreign_weights) = make_context("foreign-layout", 1_000_000);
    assert!(matches!(
        stock.check_binding(&foreign_layout, &foreign_weights, stock.inventory()),
        Err(BlendError::LayoutMismatch)
    ));
    let (_, changed_weights) = make_context("layout", 1_000_001);
    assert_eq!(weights.revision(), changed_weights.revision());
    assert!(matches!(
        stock.check_binding(&layout, &changed_weights, stock.inventory()),
        Err(BlendError::WeightMismatch)
    ));
    assert!(matches!(
        stock.split(
            &layout,
            &changed_weights,
            &IntegerApportioner,
            &[RecipientWeight {
                component: ComponentIx(0),
                weight: 1,
            }]
        ),
        Err(CharacterizedSplitError::Blend(BlendError::WeightMismatch))
    ));
}

#[test]
fn invalid_characterizations_and_model_domains_never_become_default_properties() {
    let (layout, weights) = context();
    for viscosity in [0.0, 0.1, 0.2, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            CharacterizedStock::new(
                &layout,
                &weights,
                material(&layout, OIL_A, 1, 2),
                source("bad"),
                T40,
                viscosity
            ),
            Err(BlendError::InvalidCharacterization)
        ));
    }
    for bounds in [[380.0, 10.0], [0.2, 100.0], [1.0, f64::INFINITY]] {
        assert!(matches!(
            RefutasCard::new(source("bad"), T40, bounds),
            Err(BlendError::InvalidCard)
        ));
    }
    assert!(
        CharacterizedStock::new(
            &layout,
            &weights,
            material(&layout, OIL_A, 1, 2),
            source("bad"),
            0,
            10.0
        )
        .is_err()
    );
    assert!(RefutasCard::new(source("bad"), 0, [1.0, 1000.0]).is_err());
    let too_viscous = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 1, 2),
        2000.0,
        "outside",
    );
    assert!(matches!(
        card().blend(
            &layout,
            &weights,
            &[BlendInput {
                id: ReferenceKind::parse("outside").unwrap(),
                stock: &too_viscous,
            }]
        ),
        Err(BlendError::OutsideViscosityDomain { .. })
    ));
}

#[test]
fn a_viscosity_at_another_temperature_cannot_satisfy_the_model_or_grade() {
    let (layout, weights) = context();
    let stock = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 1000, 2000),
        10.0,
        "a",
    );
    let other = CharacterizedStock::new(
        &layout,
        &weights,
        stock.inventory().clone(),
        source("hot"),
        373_150,
        10.0,
    )
    .unwrap();
    assert!(matches!(
        card().blend(&layout, &weights, &pair(&stock, &other)),
        Err(BlendError::TemperatureMismatch {
            expected_mk: T40,
            actual_mk: 373_150
        })
    ));
    let result = evaluate(&layout, &weights, &stock);
    let grade = BlendGrade::new(373_150, [1.0, 100.0]).unwrap();
    assert!(matches!(
        grade.evaluate(&result.quality),
        Err(BlendError::TemperatureMismatch {
            expected_mk: 373_150,
            actual_mk: T40
        })
    ));
}

#[test]
fn empty_material_and_duplicate_input_ids_cannot_publish_a_blend_quality() {
    let (layout, weights) = context();
    let empty = profile(
        &layout,
        &weights,
        StreamInventory::new(&layout, [], []).unwrap(),
        10.0,
        "empty",
    );
    assert!(matches!(
        card().blend(&layout, &weights, &[]),
        Err(BlendError::EmptyBlend)
    ));
    assert!(matches!(
        card().blend(
            &layout,
            &weights,
            &[BlendInput {
                id: ReferenceKind::parse("empty").unwrap(),
                stock: &empty,
            }]
        ),
        Err(BlendError::EmptyBlend)
    ));
    let stock = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 1000, 2000),
        380.0,
        "real",
    );
    let mut repeated = pair(&stock, &stock);
    repeated[1].id = repeated[0].id.clone();
    assert!(matches!(
        card().blend(&layout, &weights, &repeated),
        Err(BlendError::DuplicateInput(_))
    ));
    let real = card()
        .blend(&layout, &weights, &pair(&empty, &stock))
        .unwrap();
    assert_eq!(real.stock.inventory(), stock.inventory());
    assert_eq!(real.quality.viscosity_cst(), 380.0);
}

#[test]
fn zero_children_still_bind_their_actual_empty_inventory_and_preserve_native_receipts() {
    let (layout, weights) = context();
    let stock = profile(&layout, &weights, material(&layout, OIL_A, 1, 2), 10.0, "a");
    let split = stock
        .split(
            &layout,
            &weights,
            &IntegerApportioner,
            &[
                RecipientWeight {
                    component: ComponentIx(0),
                    weight: 1,
                },
                RecipientWeight {
                    component: ComponentIx(1),
                    weight: 0,
                },
            ],
        )
        .unwrap();
    assert_eq!(split.children[0].1.inventory(), stock.inventory());
    assert_eq!(split.children[1].1.mass_fg(), 0);
    assert!(split.children[1].1.inventory().rows().is_empty());
    assert!(!split.receipts.is_empty());
}

/// 990 nmol count as one micromole less ten. The child with the larger part takes the micromole, wherever it stands.
#[test]
fn the_larger_remainder_takes_the_whole_micromole() {
    let (layout, _) = context();
    let species = |umol, carry_nmol| MaterialAmount::Species { umol, carry_nmol };
    let water = StreamInventory::new(&layout, [(WATER, species(1, -10))], []).unwrap();
    let (small, large) = (species(0, 396), species(1, -406));
    for (weights, expected) in [([4, 6], [small, large]), ([6, 4], [large, small])] {
        let recipients = [0, 1].map(|k| RecipientWeight {
            component: ComponentIx(k),
            weight: weights[k as usize],
        });
        let split = water.split(&IntegerApportioner, &recipients).unwrap();
        let rows: Vec<_> = split
            .children
            .iter()
            .map(|(_, c)| c.rows()[&WATER])
            .collect();
        assert_eq!(rows, expected);
    }
}

#[test]
fn allocator_refusals_remain_the_native_error_and_leave_the_characterized_stock_unchanged() {
    let (layout, weights) = context();
    let stock = profile(&layout, &weights, material(&layout, OIL_A, 1, 2), 10.0, "a");
    let before = stock.digest();
    let error = stock
        .split(
            &layout,
            &weights,
            &IntegerApportioner,
            &[
                RecipientWeight {
                    component: ComponentIx(0),
                    weight: u64::MAX,
                },
                RecipientWeight {
                    component: ComponentIx(1),
                    weight: 1,
                },
            ],
        )
        .unwrap_err();
    assert!(matches!(
        error,
        CharacterizedSplitError::Split(SplitError::Apportionment(
            ApportionmentError::DenominatorOverflow
        ))
    ));
    assert_eq!(stock.digest(), before);
}

#[test]
fn simultaneous_input_permutation_replays_identically_and_scaling_preserves_viscosity() {
    let (layout, weights) = context();
    let a = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 1000, 2000),
        10.0,
        "a",
    );
    let b = profile(
        &layout,
        &weights,
        material(&layout, OIL_B, 1000, 2000),
        380.0,
        "b",
    );
    let inputs = pair(&a, &b);
    let first = card().blend(&layout, &weights, &inputs).unwrap();
    let mut reversed = inputs.clone();
    reversed.reverse();
    let second = card().blend(&layout, &weights, &reversed).unwrap();
    assert_eq!(first, second);
    let doubled_a = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 2000, 4000),
        10.0,
        "a",
    );
    let doubled_b = profile(
        &layout,
        &weights,
        material(&layout, OIL_B, 2000, 4000),
        380.0,
        "b",
    );
    let doubled = card()
        .blend(&layout, &weights, &pair(&doubled_a, &doubled_b))
        .unwrap();
    assert_eq!(
        doubled.quality.total_mass_fg(),
        first.quality.total_mass_fg() * 2
    );
    assert_eq!(
        doubled.quality.viscosity_cst(),
        first.quality.viscosity_cst()
    );
    assert_ne!(doubled.receipt.digest(), first.receipt.digest());
}

#[test]
fn derived_blend_characterization_can_supply_the_next_actual_blend() {
    let (layout, weights) = context();
    let a = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 1000, 2000),
        10.0,
        "a",
    );
    let b = profile(
        &layout,
        &weights,
        material(&layout, OIL_B, 1000, 2000),
        380.0,
        "b",
    );
    let first = card().blend(&layout, &weights, &pair(&a, &b)).unwrap();
    let staged = card()
        .blend(&layout, &weights, &pair(&first.stock, &a))
        .unwrap();
    let direct = card()
        .blend(
            &layout,
            &weights,
            &[
                BlendInput {
                    id: ReferenceKind::parse("a1").unwrap(),
                    stock: &a,
                },
                BlendInput {
                    id: ReferenceKind::parse("a2").unwrap(),
                    stock: &a,
                },
                BlendInput {
                    id: ReferenceKind::parse("b").unwrap(),
                    stock: &b,
                },
            ],
        )
        .unwrap();
    assert_eq!(staged.stock.inventory(), direct.stock.inventory());
    assert!((staged.quality.viscosity_cst() - direct.quality.viscosity_cst()).abs() < 1e-10);
    assert_ne!(staged.receipt.digest(), direct.receipt.digest());
    first
        .stock
        .check_binding(&layout, &weights, first.stock.inventory())
        .unwrap();
}

#[test]
fn grades_have_inclusive_viscosity_bounds_and_refuse_the_adjacent_float() {
    let (layout, weights) = context();
    let stock = profile(
        &layout,
        &weights,
        material(&layout, OIL_A, 1000, 2000),
        10.0,
        "a",
    );
    let result = evaluate(&layout, &weights, &stock);
    let exact = BlendGrade::new(T40, [10.0, 10.0]).unwrap();
    assert!(exact.evaluate(&result.quality).unwrap().passed());
    let maximum_cst = f64::from_bits(10.0f64.to_bits() - 1);
    let below = BlendGrade::new(T40, [1.0, maximum_cst]).unwrap();
    assert_eq!(
        below.evaluate(&result.quality).unwrap().failures(),
        [GradeFailure::ViscosityAbove {
            actual_cst: 10.0,
            maximum_cst,
        }]
    );
    let minimum_cst = f64::from_bits(10.0f64.to_bits() + 1);
    let above = BlendGrade::new(T40, [minimum_cst, 100.0]).unwrap();
    assert_eq!(
        above.evaluate(&result.quality).unwrap().failures(),
        [GradeFailure::ViscosityBelow {
            actual_cst: 10.0,
            minimum_cst,
        }]
    );
    for bounds in [
        [-1.0, 10.0],
        [10.0, 1.0],
        [1.0, f64::NAN],
        [1.0, f64::INFINITY],
    ] {
        assert!(BlendGrade::new(T40, bounds).is_err());
    }
    assert!(BlendGrade::new(0, [1.0, 100.0]).is_err());
    assert_eq!(
        BlendGrade::new(T40, [-0.0, 100.0]).unwrap().digest(),
        BlendGrade::new(T40, [0.0, 100.0]).unwrap().digest()
    );
}

#[test]
fn source_revision_model_domain_and_grade_changes_are_bound_into_evidence() {
    let (layout, weights) = context();
    let inventory = material(&layout, OIL_A, 1000, 2000);
    let a = profile(&layout, &weights, inventory.clone(), 10.0, "assay-a");
    let revised = profile(&layout, &weights, inventory, 10.0, "assay-b");
    assert_ne!(a.digest(), revised.digest());
    let first = evaluate(&layout, &weights, &a);
    let second = evaluate(&layout, &weights, &revised);
    assert_eq!(first.stock.inventory(), second.stock.inventory());
    assert_eq!(first.quality, second.quality);
    assert_ne!(first.receipt.digest(), second.receipt.digest());
    assert_ne!(first.stock.digest(), second.stock.digest());
    let wide = RefutasCard::new(source("refutas"), T40, [1.0, 2000.0]).unwrap();
    assert_ne!(wide.digest(), card().digest());
    let narrow = RefutasCard::new(source("refutas"), T40, [2.0, 1000.0]).unwrap();
    assert_ne!(narrow.digest(), card().digest());
    let changed = wide
        .blend(
            &layout,
            &weights,
            &[BlendInput {
                id: ReferenceKind::parse("one").unwrap(),
                stock: &a,
            }],
        )
        .unwrap();
    assert_eq!(first.stock.inventory(), changed.stock.inventory());
    assert_ne!(first.quality.digest(), changed.quality.digest());
    let grade_a = BlendGrade::new(T40, [1.0, 100.0]).unwrap();
    let grade_b = BlendGrade::new(T40, [1.0, 200.0]).unwrap();
    assert!(grade_a.evaluate(&first.quality).unwrap().passed());
    assert!(grade_b.evaluate(&first.quality).unwrap().passed());
    assert_ne!(
        grade_a.evaluate(&first.quality).unwrap().digest(),
        grade_b.evaluate(&first.quality).unwrap().digest()
    );
}
