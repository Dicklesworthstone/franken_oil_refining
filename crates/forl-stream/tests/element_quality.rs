use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ElementMassFractionLimit,
    ElementQualitySpec, InventoryError, MaterialAmount, QualityError, StreamInventory,
    TraceAccount,
};
use forl_types::{DependencyRef, Digest32, PassportId, ReferenceKind, SpeciesToken};

const OIL: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);

fn digest(name: &str) -> Digest32 {
    Digest32::of("element-quality-fixture", name.as_bytes())
}
fn passport(name: &str) -> PassportId {
    PassportId::parse(&format!("PP-SITE-000001-BLEND-1-{name}")).unwrap()
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
}
impl Fixture {
    fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: digest("layout"),
        };
        let layout = ComponentLayout::new(
            revision.clone(),
            vec![
                (
                    OIL,
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("diesel").unwrap(),
                        characterization: revision,
                    },
                ),
                (
                    H2S,
                    ComponentKind::DefinedSpecies {
                        species: SpeciesToken::parse("H2S").unwrap(),
                        standard_state: ReferenceKind::parse("gas").unwrap(),
                        atoms: vec![(1, 2), (16, 1)].into(),
                    },
                ),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            digest("weights"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (12, 24_000_000),
                (16, 32_000_000),
                (17, 35_000_000),
            ],
        )
        .unwrap();
        Self { layout, weights }
    }

    fn oil(&self, carbon: i64, hydrogen: i64, sulfur: i64) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [(
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: [carbon, hydrogen, sulfur, 0, 0, 0, 0],
                    ash_ug: 0,
                },
            )],
            [],
        )
        .unwrap()
    }
}

fn limit(name: &str, element: u8, numerator: u64, denominator: u64) -> ElementMassFractionLimit {
    ElementMassFractionLimit {
        passport: passport(name),
        element,
        maximum_numerator: numerator,
        maximum_denominator: denominator,
    }
}
fn spec(numerator: u64, denominator: u64) -> ElementQualitySpec {
    ElementQualitySpec::new(vec![limit("sulfur", 16, numerator, denominator)]).unwrap()
}

#[test]
fn exact_sulfur_boundary_passes_and_one_element_grain_over_it_fails() {
    let f = Fixture::new();
    let quality = spec(4, 179); // 32 / (1200 + 200 + 32).
    let passing = quality
        .evaluate(&f.layout, &f.weights, &f.oil(100, 200, 1))
        .unwrap();
    assert!(passing.passed());
    assert_eq!(passing.total_mass_fg(), 1_432_000_000_000);
    assert_eq!(passing.checks()[0].element_mass_fg, 32_000_000_000);
    assert_eq!(passing.checks()[0].passport, passport("sulfur"));
    let failing = quality
        .evaluate(&f.layout, &f.weights, &f.oil(100, 200, 2))
        .unwrap();
    assert!(!failing.passed());
    assert_eq!(failing.total_mass_fg(), 1_464_000_000_000);
    assert_eq!(failing.checks()[0].element_mass_fg, 64_000_000_000);
}

/// Sulfur is far below its limit, carbon is above its own.
#[test]
fn one_limit_out_of_two_is_enough_to_fail() {
    let f = Fixture::new();
    let oil = f.oil(100, 200, 1);
    for (carbon, passes) in [(9, true), (1, false)] {
        let limits = vec![limit("carbon", 6, carbon, 10), limit("sulfur", 16, 1, 10)];
        let quality = ElementQualitySpec::new(limits).unwrap();
        let report = quality.evaluate(&f.layout, &f.weights, &oil).unwrap();
        let checks = report.checks();
        assert_eq!(
            checks.iter().filter(|check| !check.passed).count(),
            usize::from(!passes)
        );
        assert_eq!(report.passed(), passes);
    }
}

#[allow(
    clippy::assertions_on_constants,
    reason = "the assertion states the arithmetic that this test relies on"
)]
#[test]
fn blend_quality_uses_actual_mass_instead_of_averaging_input_quality() {
    let f = Fixture::new();
    let sour = f.oil(100, 200, 1); // 1,432 mass units, of which 32 are S.
    let clean = f.oil(1000, 2000, 0); // 14,000 mass units, no S.
    let blend = StreamInventory::mix(&f.layout, &[sour, clean]).unwrap();
    let report = spec(1, 100)
        .evaluate(&f.layout, &f.weights, &blend)
        .unwrap();
    assert!(report.passed()); // 32 / 15432 is below one percent.
    assert_eq!(report.total_mass_fg(), 15_432_000_000_000);
    assert_eq!(report.checks()[0].element_mass_fg, 32_000_000_000);
    // Treating these as equal-weight/volume observations would average the
    // first sulfur fraction with zero and incorrectly put it above one percent.
    assert!(32 * 100 > 2 * 1432);
}

#[test]
fn all_species_carries_trace_atoms_and_ash_enter_the_physical_ratio() {
    let f = Fixture::new();
    let inventory = StreamInventory::new(
        &f.layout,
        [
            (
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: [11, 23, 3, 5, 7, 0, 0],
                    ash_ug: 9,
                },
            ),
            (
                H2S,
                MaterialAmount::Species {
                    umol: 1,
                    carry_nmol: -600,
                },
            ),
        ],
        [
            (TraceAccount::OrganicChlorine(OIL), 3),
            (TraceAccount::MagnesiumChloride, 1),
        ],
    )
    .unwrap();
    let quality = ElementQualitySpec::new(vec![
        limit("sulfur", 16, 108_800, 455_799),
        limit("chlorine", 17, 175, 455_799),
    ])
    .unwrap();
    let report = quality.evaluate(&f.layout, &f.weights, &inventory).unwrap();
    assert!(report.passed());
    assert_eq!(report.total_mass_fg(), 455_799_000_000);
    assert_eq!(report.checks()[0].element, 17);
    assert_eq!(report.checks()[0].element_mass_fg, 175_000_000);
    assert_eq!(report.checks()[1].element_mass_fg, 108_800_000_000);
    assert_eq!(report.inventory_digest(), inventory.digest());
}

#[test]
fn an_empty_inventory_cannot_pass_even_an_unlimited_specification() {
    let f = Fixture::new();
    let empty = StreamInventory::new(&f.layout, [], []).unwrap();
    assert_eq!(
        spec(1, 1).evaluate(&f.layout, &f.weights, &empty),
        Err(QualityError::EmptyProduct)
    );
    let ash = StreamInventory::new(
        &f.layout,
        [(
            OIL,
            MaterialAmount::Attributed {
                bulk_umol: [0; 7],
                ash_ug: 1,
            },
        )],
        [],
    )
    .unwrap();
    let report = spec(0, 1).evaluate(&f.layout, &f.weights, &ash).unwrap();
    assert!(report.passed());
    assert_eq!(report.total_mass_fg(), 1_000_000_000);
}

#[test]
fn invalid_and_ambiguous_specifications_fail_admission() {
    assert_eq!(
        ElementQualitySpec::new(vec![]),
        Err(QualityError::EmptySpecification)
    );
    for element in [0, 119, 255] {
        assert_eq!(
            ElementQualitySpec::new(vec![limit("bad", element, 1, 2)]),
            Err(QualityError::InvalidElement(element))
        );
    }
    for (numerator, denominator) in [(1, 0), (2, 1)] {
        assert_eq!(
            ElementQualitySpec::new(vec![limit("bad", 16, numerator, denominator)]),
            Err(QualityError::InvalidFraction(passport("bad")))
        );
    }
    assert_eq!(
        ElementQualitySpec::new(vec![limit("same", 16, 1, 2), limit("same", 7, 1, 2)]),
        Err(QualityError::DuplicatePassport(passport("same")))
    );
}

#[test]
fn canonical_limits_and_equivalent_ratios_have_the_same_complete_identity() {
    let f = Fixture::new();
    let a = ElementQualitySpec::new(vec![
        limit("sulfur", 16, 1, 10),
        limit("nitrogen", 7, 1, 20),
    ])
    .unwrap();
    let b = ElementQualitySpec::new(vec![
        limit("nitrogen", 7, 2, 40),
        limit("sulfur", 16, 3, 30),
    ])
    .unwrap();
    assert_eq!(a, b);
    let inventory = f.oil(100, 200, 1);
    let report = a.evaluate(&f.layout, &f.weights, &inventory).unwrap();
    assert_eq!(
        report,
        b.evaluate(&f.layout, &f.weights, &inventory).unwrap()
    );
    assert_eq!(report.specification_digest(), a.digest());
    let changed = ElementQualitySpec::new(vec![
        limit("sulfur", 16, 1, 11),
        limit("nitrogen", 7, 1, 20),
    ])
    .unwrap();
    assert_ne!(
        report.digest(),
        changed
            .evaluate(&f.layout, &f.weights, &inventory)
            .unwrap()
            .digest()
    );
}

#[test]
fn missing_weights_refuse_and_actual_weight_contents_bind_the_report() {
    let f = Fixture::new();
    let inventory = f.oil(100, 200, 1);
    let absent = AtomicWeights::new(digest("weights"), &[(1, 1_000_000), (6, 12_000_000)]).unwrap();
    assert_eq!(
        spec(1, 1).evaluate(&f.layout, &absent, &inventory),
        Err(QualityError::Inventory(InventoryError::MissingWeight(16)))
    );
    let changed = AtomicWeights::new(
        digest("weights"),
        &[(1, 1_000_000), (6, 12_000_000), (16, 33_000_000)],
    )
    .unwrap();
    let a = spec(1, 1)
        .evaluate(&f.layout, &f.weights, &inventory)
        .unwrap();
    let b = spec(1, 1)
        .evaluate(&f.layout, &changed, &inventory)
        .unwrap();
    assert_ne!(a.digest(), b.digest());
    assert_eq!(b.checks()[0].element_mass_fg, 33_000_000_000);
    assert_eq!(b.total_mass_fg(), 1_433_000_000_000);
    let other = Fixture::new();
    let different_layout = ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: digest("other-layout"),
        },
        other.layout.slots().to_vec(),
    )
    .unwrap();
    assert_eq!(
        spec(1, 1).evaluate(&different_layout, &f.weights, &inventory),
        Err(QualityError::Inventory(InventoryError::LayoutMismatch))
    );
}

#[test]
fn unsupported_exact_products_fail_with_checked_arithmetic_errors() {
    let f = Fixture::new();
    let inventory = f.oil(i64::MAX, 0, 0);
    let tiny_weights = AtomicWeights::new(digest("tiny"), &[(6, 1)]).unwrap();
    let quality = ElementQualitySpec::new(vec![limit("carbon", 6, 1, u64::MAX)]).unwrap();
    assert_eq!(
        quality.evaluate(&f.layout, &tiny_weights, &inventory),
        Err(QualityError::ArithmeticOverflow)
    );
    let huge_weights = AtomicWeights::new(digest("huge"), &[(6, i64::MAX)]).unwrap();
    assert_eq!(
        quality.evaluate(&f.layout, &huge_weights, &inventory),
        Err(QualityError::Inventory(InventoryError::Overflow))
    );
}
