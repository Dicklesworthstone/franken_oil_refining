#![allow(
    clippy::excessive_precision,
    reason = "the reference values keep every digit of their source"
)]

use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, InventoryError, MaterialAmount,
    StreamInventory, TraceAccount,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::desalter::{
    DesalterCard, DesalterComponent, DesalterConditions, DesalterDomain, DesalterError,
    DesalterProducts, DesalterTraceRoute,
};

const WATER: ComponentIx = ComponentIx(0);
const OIL: ComponentIx = ComponentIx(1);
const SEDIMENT: ComponentIx = ComponentIx(2);
const METHANE: ComponentIx = ComponentIx(3);

fn reference() -> DependencyRef {
    DependencyRef {
        kind: ReferenceKind::parse("synthetic-desalter").unwrap(),
        digest: Digest32::of("fixture", b"desalter-mass-basis"),
    }
}

fn context() -> (ComponentLayout, AtomicWeights) {
    let species = |name: &str, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("fixture-phase").unwrap(),
    };
    let layout = ComponentLayout::new(
        reference(),
        vec![
            (WATER, species("H2O", vec![(1, 2), (8, 1)])),
            (
                OIL,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("oil-cut").unwrap(),
                    characterization: reference(),
                },
            ),
            (
                SEDIMENT,
                ComponentKind::AttributedLump {
                    class: ReferenceKind::parse("solids").unwrap(),
                    card: reference(),
                },
            ),
            (METHANE, species("CH4", vec![(1, 4), (6, 1)])),
        ],
    )
    .unwrap();
    // Integer atomic masses are synthetic fixture data, not an atomic-weight edition.
    let weights = AtomicWeights::new(
        reference().digest,
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (12, 24_000_000),
            (17, 35_000_000),
            (20, 40_000_000),
            (33, 75_000_000),
            (80, 200_000_000),
        ],
    )
    .unwrap();
    (layout, weights)
}

fn components() -> [(ComponentIx, DesalterComponent); 4] {
    [
        (WATER, DesalterComponent::Water),
        (OIL, DesalterComponent::Oil),
        (SEDIMENT, DesalterComponent::Brine),
        (METHANE, DesalterComponent::Oil),
    ]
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

fn card(layout: &ComponentLayout, coefficient: f64, denominator: u64) -> DesalterCard {
    DesalterCard::new(
        layout,
        components(),
        [],
        [],
        0.95,
        coefficient,
        denominator,
        domain(),
    )
    .unwrap()
}

fn water(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

fn oil(carbon_umol: i64, hydrogen_umol: i64) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol: [carbon_umol, hydrogen_umol, 0, 0, 0, 0, 0],
        ash_ug: 0,
    }
}

fn feed(layout: &ComponentLayout) -> StreamInventory {
    // 126 mg with the fixture's atomic weights; 700 µmol wash water is 0.1 kg/kg.
    StreamInventory::new(layout, [(OIL, oil(9_000, 18_000))], []).unwrap()
}

fn wash(layout: &ComponentLayout, amount: i64) -> StreamInventory {
    StreamInventory::new(layout, [(WATER, water(amount, 0))], []).unwrap()
}

fn assert_closes(layout: &ComponentLayout, inputs: &[StreamInventory], result: &DesalterProducts) {
    let incoming = StreamInventory::mix(layout, inputs).unwrap();
    let outgoing = StreamInventory::mix(
        layout,
        &[result.desalted_crude.clone(), result.brine.clone()],
    )
    .unwrap();
    assert_eq!(outgoing, incoming);
    assert_eq!(
        outgoing.elements(layout).unwrap(),
        incoming.elements(layout).unwrap()
    );
    assert_eq!(outgoing.traces(), incoming.traces());
}

#[test]
fn actual_wash_mass_drives_the_nonlinear_law_and_corrections_are_explicit() {
    let (layout, weights) = context();
    let c = card(&layout, 8.0, 1_000_000_000);
    let crude = feed(&layout);
    let mut last = 0.0;
    // Independent 65-digit decimal evaluation of 0.95*(1-exp(-8*w)).
    for (amount, ratio, expected) in [
        (0, 0.0, 0.0),
        (70, 0.01, 0.07303947093269600623),
        (700, 0.1, 0.52313748408863948814),
    ] {
        let wash = wash(&layout, amount);
        let result = c
            .run(&layout, &weights, &crude, &wash, conditions())
            .unwrap();
        let point = result.point.unwrap();
        assert_eq!(point.wash_mass_ratio, ratio);
        assert!((point.salt_efficiency - expected).abs() < 2e-16);
        assert!(!point.efficiency_clipped);
        assert!(point.salt_efficiency >= last);
        last = point.salt_efficiency;
        assert_eq!(result.desalted_crude, crude);
        assert_eq!(result.brine, wash);
        assert_closes(&layout, &[crude.clone(), wash], &result);
    }
    let mut changed = conditions();
    changed.temperature_factor = 0.8;
    changed.mixing_factor = 0.9;
    changed.compatibility_factor = 0.5;
    let point = c
        .run(&layout, &weights, &crude, &wash(&layout, 700), changed)
        .unwrap()
        .point
        .unwrap();
    assert!((point.salt_efficiency - last * 0.36).abs() < 2e-16);
    assert!(point.salt_efficiency < last);
}

#[test]
fn inorganic_salts_and_oil_soluble_chlorine_have_distinct_closed_routes() {
    let (layout, weights) = context();
    let c = DesalterCard::new(
        &layout,
        components(),
        [TraceAccount::SodiumHydroxide],
        [
            (TraceAccount::Mercury, DesalterTraceRoute::Brine),
            (TraceAccount::Arsenic, DesalterTraceRoute::Oil),
        ],
        1.0,
        10_000.0,
        1_000_000,
        domain(),
    )
    .unwrap();
    let crude = StreamInventory::new(
        &layout,
        [
            (OIL, oil(9_000, 18_000)),
            (WATER, water(20, -333)),
            (
                SEDIMENT,
                MaterialAmount::Attributed {
                    bulk_umol: [0; 7],
                    ash_ug: 19,
                },
            ),
        ],
        [
            (TraceAccount::SodiumChloride, 1_000),
            (TraceAccount::MagnesiumChloride, 500),
            (TraceAccount::CalciumChloride, 300),
            (TraceAccount::SodiumHydroxide, 100),
            (TraceAccount::OrganicChlorine(OIL), 1_000),
            (TraceAccount::Mercury, 7),
            (TraceAccount::Arsenic, 100),
        ],
    )
    .unwrap();
    let wash = wash(&layout, 700);
    let mut operating = conditions();
    operating.water_carryover = 0.2;
    operating.oil_undercarry = 0.1;
    let result = c.run(&layout, &weights, &crude, &wash, operating).unwrap();
    let point = result.point.unwrap();
    assert_eq!(point.raw_salt_efficiency, 1.0);
    assert_eq!(point.salt_efficiency, 0.99);
    assert!(point.efficiency_clipped);
    for (salt, input) in [
        (TraceAccount::SodiumChloride, 1_000),
        (TraceAccount::MagnesiumChloride, 500),
        (TraceAccount::CalciumChloride, 300),
        (TraceAccount::SodiumHydroxide, 100),
    ] {
        assert_eq!(result.brine.traces()[&salt], input * 99 / 100);
        assert_eq!(result.desalted_crude.traces()[&salt], input / 100);
    }
    assert_eq!(
        result.desalted_crude.traces()[&TraceAccount::OrganicChlorine(OIL)],
        900
    );
    assert_eq!(
        result.brine.traces()[&TraceAccount::OrganicChlorine(OIL)],
        100
    );
    assert_eq!(result.brine.rows()[&OIL], oil(900, 1_800));
    assert_eq!(result.desalted_crude.rows()[&OIL], oil(8_100, 16_200));
    assert_eq!(result.brine.traces()[&TraceAccount::Mercury], 7);
    assert_eq!(result.brine.traces()[&TraceAccount::Arsenic], 10);
    assert!(!result.desalted_crude.rows().contains_key(&SEDIMENT));
    assert!(!result.receipts.is_empty());
    assert_closes(&layout, &[crude, wash], &result);
}

#[test]
fn water_carryover_and_oil_undercarry_are_independent_including_endpoints() {
    let (layout, weights) = context();
    let c = card(&layout, 8.0, 1_000_000);
    let crude = StreamInventory::new(
        &layout,
        [(OIL, oil(100, 200))],
        [(TraceAccount::OrganicChlorine(OIL), 100)],
    )
    .unwrap();
    let wash = wash(&layout, 10);
    for (water_carryover, oil_undercarry) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)] {
        let result = c
            .run(
                &layout,
                &weights,
                &crude,
                &wash,
                DesalterConditions {
                    water_carryover,
                    oil_undercarry,
                    ..conditions()
                },
            )
            .unwrap();
        assert_eq!(
            result.desalted_crude.rows().contains_key(&WATER),
            water_carryover == 1.0
        );
        assert_eq!(
            result.brine.rows().contains_key(&WATER),
            water_carryover == 0.0
        );
        assert_eq!(
            result.desalted_crude.rows().contains_key(&OIL),
            oil_undercarry == 0.0
        );
        assert_eq!(
            result.brine.rows().contains_key(&OIL),
            oil_undercarry == 1.0
        );
        assert_eq!(
            result
                .brine
                .traces()
                .contains_key(&TraceAccount::OrganicChlorine(OIL)),
            oil_undercarry == 1.0
        );
        assert_closes(&layout, &[crude.clone(), wash.clone()], &result);
    }
}

#[test]
fn salt_weights_respect_the_exact_cap_even_on_a_coarse_or_maximum_denominator() {
    let (layout, weights) = context();
    for denominator in [1, 3, 100, u64::MAX] {
        let c = DesalterCard::new(
            &layout,
            components(),
            [],
            [],
            1.0,
            10_000.0,
            denominator,
            domain(),
        )
        .unwrap();
        let result = c
            .run(
                &layout,
                &weights,
                &feed(&layout),
                &wash(&layout, 700),
                conditions(),
            )
            .unwrap();
        let point = result.point.unwrap();
        assert!(u128::from(point.salt_to_brine_parts) * 100 <= u128::from(denominator) * 99);
        if denominator < 100 {
            assert!(point.recovery_cap_applied);
        }
        assert_closes(&layout, &[feed(&layout), wash(&layout, 700)], &result);
    }
}

#[test]
fn invalid_bindings_and_unknown_traces_are_refused_instead_of_guessed() {
    let (layout, weights) = context();
    let make = |components: Vec<_>, salts: Vec<_>, traces: Vec<_>| {
        DesalterCard::new(
            &layout,
            components,
            salts,
            traces,
            0.95,
            8.0,
            1_000_000,
            domain(),
        )
    };
    assert!(matches!(
        make(vec![(OIL, DesalterComponent::Water)], vec![], vec![]),
        Err(DesalterError::NotWater(OIL))
    ));
    assert!(matches!(
        make(vec![(METHANE, DesalterComponent::Water)], vec![], vec![]),
        Err(DesalterError::NotWater(METHANE))
    ));
    for trace in [
        TraceAccount::OrganicChlorine(OIL),
        TraceAccount::HydrogenChloride,
        TraceAccount::Mercury,
    ] {
        assert!(matches!(
            make(components().to_vec(), vec![trace], vec![]),
            Err(DesalterError::InvalidAqueousSalt(_))
        ));
    }
    for trace in [
        TraceAccount::OrganicChlorine(OIL),
        TraceAccount::SodiumChloride,
    ] {
        assert!(matches!(
            make(
                components().to_vec(),
                vec![],
                vec![(trace, DesalterTraceRoute::Brine)]
            ),
            Err(DesalterError::ConflictingTraceRoute(_))
        ));
    }
    let c = card(&layout, 8.0, 1_000_000);
    for trace in [
        TraceAccount::SodiumHydroxide,
        TraceAccount::HydrogenChloride,
        TraceAccount::Mercury,
    ] {
        let crude = StreamInventory::new(&layout, [(OIL, oil(100, 200))], [(trace, 1)]).unwrap();
        assert_eq!(
            c.run(&layout, &weights, &crude, &wash(&layout, 10), conditions())
                .unwrap_err(),
            DesalterError::MissingTraceRoute(trace)
        );
    }
    let missing = make(vec![(WATER, DesalterComponent::Water)], vec![], vec![]).unwrap();
    assert_eq!(
        missing
            .run(
                &layout,
                &weights,
                &feed(&layout),
                &wash(&layout, 70),
                conditions()
            )
            .unwrap_err(),
        DesalterError::MissingComponent(OIL)
    );
    let bad = make(
        vec![
            (WATER, DesalterComponent::Water),
            (OIL, DesalterComponent::Brine),
        ],
        vec![],
        vec![],
    )
    .unwrap();
    let trace_only =
        StreamInventory::new(&layout, [], [(TraceAccount::OrganicChlorine(OIL), 100)]).unwrap();
    assert_eq!(
        bad.run(
            &layout,
            &weights,
            &trace_only,
            &wash(&layout, 0),
            conditions()
        )
        .unwrap_err(),
        DesalterError::OrganicChlorineNotOil(OIL)
    );
}

#[test]
fn pure_water_admission_and_declared_domains_are_checked_before_material_changes() {
    let (layout, weights) = context();
    let c = card(&layout, 8.0, 1_000_000);
    let crude = feed(&layout);
    let original = crude.digest();
    let contaminated = StreamInventory::new(
        &layout,
        [(WATER, water(700, 0))],
        [(TraceAccount::SodiumChloride, 1)],
    )
    .unwrap();
    for invalid in [contaminated, crude.clone()] {
        assert_eq!(
            c.run(&layout, &weights, &crude, &invalid, conditions())
                .unwrap_err(),
            DesalterError::InvalidWashFeed
        );
    }
    for invalid in [
        DesalterConditions {
            water_carryover: -0.01,
            ..conditions()
        },
        DesalterConditions {
            oil_undercarry: 1.01,
            ..conditions()
        },
        DesalterConditions {
            temperature_factor: f64::NAN,
            ..conditions()
        },
        DesalterConditions {
            compatibility_factor: 2.01,
            ..conditions()
        },
    ] {
        assert_eq!(
            c.run(&layout, &weights, &crude, &wash(&layout, 700), invalid)
                .unwrap_err(),
            DesalterError::OutsideDomain
        );
    }
    assert_eq!(
        c.run(
            &layout,
            &weights,
            &crude,
            &wash(&layout, 700_001),
            conditions()
        )
        .unwrap_err(),
        DesalterError::OutsideDomain
    );
    assert_eq!(crude.digest(), original);
    // Without admitted wash water the law removes no salts, even from dry crude.
    let salty = StreamInventory::new(
        &layout,
        [(OIL, oil(100, 200))],
        [(TraceAccount::SodiumChloride, 1_000)],
    )
    .unwrap();
    let result = c
        .run(&layout, &weights, &salty, &wash(&layout, 0), conditions())
        .unwrap();
    assert_eq!(result.point.unwrap().salt_efficiency, 0.0);
    assert_eq!(result.desalted_crude, salty);
}

#[test]
fn no_flow_is_explicit_and_overflow_refusals_leave_the_inputs_unchanged() {
    let (layout, weights) = context();
    let c = card(&layout, 8.0, 1_000_000);
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let no_flow = c
        .run(&layout, &weights, &empty, &empty, conditions())
        .unwrap();
    assert_eq!(no_flow.point, None);
    assert_eq!(no_flow.desalted_crude, empty);
    assert_eq!(no_flow.brine, empty);
    assert!(no_flow.receipts.is_empty());
    assert_eq!(
        c.run(&layout, &weights, &empty, &wash(&layout, 1), conditions())
            .unwrap_err(),
        DesalterError::WashWithoutCrude
    );
    let enormous = wash(&layout, i64::MAX);
    let before = enormous.digest();
    assert_eq!(
        c.run(&layout, &weights, &enormous, &enormous, conditions())
            .unwrap_err(),
        DesalterError::Inventory(InventoryError::Overflow)
    );
    assert_eq!(enormous.digest(), before);
    let grain_card = card(&layout, 8.0, u64::MAX);
    let grain_limit = StreamInventory::new(&layout, [(WATER, water(i64::MAX - 2, 1))], []).unwrap();
    assert_eq!(
        grain_card
            .run(
                &layout,
                &weights,
                &grain_limit,
                &wash(&layout, 1),
                DesalterConditions {
                    water_carryover: 0.5,
                    ..conditions()
                }
            )
            .unwrap_err()
            .refusal_code(),
        Some(102),
    );
    let mut broad = domain();
    broad.temperature_factor = [0.0, f64::MAX];
    broad.mixing_factor = [0.0, f64::MAX];
    let numeric = DesalterCard::new(
        &layout,
        components(),
        [],
        [],
        1.0,
        10_000.0,
        1_000_000,
        broad,
    )
    .unwrap();
    assert_eq!(
        numeric
            .run(
                &layout,
                &weights,
                &feed(&layout),
                &wash(&layout, 700),
                DesalterConditions {
                    temperature_factor: f64::MAX,
                    mixing_factor: f64::MAX,
                    ..conditions()
                }
            )
            .unwrap_err(),
        DesalterError::NumericalRange
    );
}

#[test]
fn odd_trace_counts_and_signed_water_carries_close_at_the_stored_grains() {
    let (layout, weights) = context();
    let c = card(&layout, 8.0, 7);
    for seed in 1..128 {
        let crude = StreamInventory::new(
            &layout,
            [
                (OIL, oil(101 * seed, 199 * seed)),
                (WATER, water(5 * seed, -(seed as i16))),
            ],
            [
                (TraceAccount::OrganicChlorine(OIL), 1009 * seed),
                (TraceAccount::SodiumChloride, 2017 * seed),
            ],
        )
        .unwrap();
        let wash =
            StreamInventory::new(&layout, [(WATER, water(seed, (2 * seed) as i16))], []).unwrap();
        let result = c
            .run(
                &layout,
                &weights,
                &crude,
                &wash,
                DesalterConditions {
                    water_carryover: 0.13,
                    oil_undercarry: 0.29,
                    ..conditions()
                },
            )
            .unwrap();
        assert_closes(&layout, &[crude, wash], &result);
    }
}
