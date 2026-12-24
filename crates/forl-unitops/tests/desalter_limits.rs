//! The desalter's salt efficiency stays between 0 and 0.99, and the clip is reported only where it happens.

use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::desalter::{
    DesalterCard, DesalterComponent, DesalterConditions, DesalterDomain, DesalterError,
    DesalterEvaluation, DesalterProducts,
};

const WATER: ComponentIx = ComponentIx(0);
const OIL: ComponentIx = ComponentIx(1);
const SALT_NMOL: i64 = 1_000;

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    crude: StreamInventory,
}

fn reference() -> DependencyRef {
    DependencyRef {
        kind: ReferenceKind::parse("synthetic-desalter").unwrap(),
        digest: Digest32::of("fixture", b"desalter-limits"),
    }
}

fn domain() -> DesalterDomain {
    DesalterDomain {
        wash_mass_ratio: [0.0, 10.0],
        temperature_factor: [0.0, 2.0],
        mixing_factor: [0.0, 2.0],
        compatibility_factor: [0.0, 2.0],
        water_carryover: [0.0, 1.0],
        oil_undercarry: [0.0, 1.0],
    }
}

fn conditions() -> DesalterConditions {
    DesalterConditions {
        temperature_factor: 1.0,
        mixing_factor: 1.0,
        compatibility_factor: 1.0,
        water_carryover: 0.0,
        oil_undercarry: 0.0,
    }
}

impl Fixture {
    fn new() -> Self {
        let layout = ComponentLayout::new(
            reference(),
            vec![
                (
                    WATER,
                    ComponentKind::DefinedSpecies {
                        species: SpeciesToken::parse("H2O").unwrap(),
                        atoms: vec![(1, 2), (8, 1)].into(),
                        standard_state: ReferenceKind::parse("fixture-phase").unwrap(),
                    },
                ),
                (
                    OIL,
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("oil-cut").unwrap(),
                        characterization: reference(),
                    },
                ),
            ],
        )
        .unwrap();
        // Whole atomic weights are fixture data, not an edition of the real ones.
        let weights = AtomicWeights::new(
            reference().digest,
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (8, 16_000_000),
                (11, 23_000_000),
                (17, 35_000_000),
            ],
        )
        .unwrap();
        let oil = MaterialAmount::Attributed {
            bulk_umol: [9_000, 18_000, 0, 0, 0, 0, 0],
            ash_ug: 0,
        };
        let crude = StreamInventory::new(
            &layout,
            [(OIL, oil)],
            [(TraceAccount::SodiumChloride, SALT_NMOL)],
        )
        .unwrap();
        Self {
            layout,
            weights,
            crude,
        }
    }

    /// The wash coefficient is so large that any wash at all reaches the card's best efficiency.
    fn card(
        &self,
        maximum_efficiency: f64,
        domain: DesalterDomain,
    ) -> Result<DesalterCard, DesalterError> {
        DesalterCard::new(
            &self.layout,
            [
                (WATER, DesalterComponent::Water),
                (OIL, DesalterComponent::Oil),
            ],
            [],
            [],
            maximum_efficiency,
            10_000.0,
            1_000_000,
            domain,
        )
    }

    fn run(
        &self,
        maximum_efficiency: f64,
        wash_umol: i64,
        conditions: DesalterConditions,
    ) -> Result<DesalterProducts, DesalterError> {
        let water = MaterialAmount::Species {
            umol: wash_umol,
            carry_nmol: 0,
        };
        let wash = StreamInventory::new(&self.layout, [(WATER, water)], []).unwrap();
        self.card(maximum_efficiency, domain())?.run(
            &self.layout,
            &self.weights,
            &self.crude,
            &wash,
            conditions,
        )
    }
}

fn salt(stream: &StreamInventory) -> i64 {
    stream
        .traces()
        .get(&TraceAccount::SodiumChloride)
        .copied()
        .unwrap_or(0)
}

fn evaluation(products: &DesalterProducts) -> DesalterEvaluation {
    products.point.expect("the crude has mass")
}

#[test]
fn an_efficiency_of_zero_moves_no_salt_and_reports_no_clip() {
    let f = Fixture::new();
    let normal = conditions();
    // One factor of the product at a time is zero: the card's best efficiency, the wash and each correction.
    for (maximum_efficiency, wash_umol, conditions) in [
        (0.0, 700, normal),
        (0.95, 0, normal),
        (
            0.95,
            700,
            DesalterConditions {
                temperature_factor: 0.0,
                ..normal
            },
        ),
        (
            0.95,
            700,
            DesalterConditions {
                mixing_factor: 0.0,
                ..normal
            },
        ),
        (
            0.95,
            700,
            DesalterConditions {
                compatibility_factor: 0.0,
                ..normal
            },
        ),
    ] {
        let products = f.run(maximum_efficiency, wash_umol, conditions).unwrap();
        let point = evaluation(&products);
        assert_eq!(point.raw_salt_efficiency, 0.0);
        assert_eq!(point.salt_efficiency, 0.0);
        assert!(!point.efficiency_clipped);
        assert!(!point.recovery_cap_applied);
        assert_eq!(point.salt_to_brine_parts, 0);
        assert_eq!(salt(&products.desalted_crude), SALT_NMOL);
        assert_eq!(salt(&products.brine), 0);
    }
    // The same crude and wash with every factor in place do move salt: 950 of 1000 nmol.
    let washed = f.run(0.95, 700, normal).unwrap();
    assert_eq!(salt(&washed.brine), 950);
}

#[test]
fn a_negative_factor_is_refused_before_it_can_reach_the_clip() {
    let f = Fixture::new();
    let normal = conditions();
    for conditions in [
        DesalterConditions {
            temperature_factor: -0.1,
            ..normal
        },
        DesalterConditions {
            mixing_factor: -0.1,
            ..normal
        },
        DesalterConditions {
            compatibility_factor: -0.1,
            ..normal
        },
        // Two negative factors have a positive product, which no clip at zero would stop.
        DesalterConditions {
            temperature_factor: -1.0,
            mixing_factor: -1.0,
            ..normal
        },
    ] {
        let error = f.run(0.95, 700, conditions).unwrap_err();
        assert_eq!(error, DesalterError::OutsideDomain);
        assert_eq!(error.refusal_code(), Some(106));
    }
    // No card can admit such factors either.
    let below_zero = [-1.0, 2.0];
    for domain in [
        DesalterDomain {
            temperature_factor: below_zero,
            ..domain()
        },
        DesalterDomain {
            mixing_factor: below_zero,
            ..domain()
        },
        DesalterDomain {
            compatibility_factor: below_zero,
            ..domain()
        },
    ] {
        let error = f.card(0.95, domain).unwrap_err();
        assert_eq!(error, DesalterError::InvalidCard);
        assert_eq!(error.refusal_code(), Some(902));
    }
    assert_eq!(
        f.card(-0.1, domain()).unwrap_err(),
        DesalterError::InvalidCard
    );
}

#[test]
fn the_upper_limit_itself_is_not_a_clip_and_anything_above_it_is() {
    let f = Fixture::new();
    for (maximum_efficiency, clipped) in [(0.99, false), (0.995, true), (1.0, true)] {
        let products = f.run(maximum_efficiency, 700, conditions()).unwrap();
        let point = evaluation(&products);
        assert_eq!(point.raw_salt_efficiency, maximum_efficiency);
        assert_eq!(point.salt_efficiency, 0.99);
        assert_eq!(point.efficiency_clipped, clipped);
        assert_eq!(salt(&products.brine), 990);
        assert_eq!(salt(&products.desalted_crude), 10);
    }
}
