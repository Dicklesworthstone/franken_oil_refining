use forl_balance::IntegerApportioner;
use forl_stream::energy::FlowEnthalpyPort;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, RecipientWeight,
    StreamInventory, TraceAccount,
};
use forl_thermo_bridge::EnthalpyReferenceId;
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricError, CaloricPackage, CaloricPhase,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use std::collections::BTreeMap;

const ETHANE: ComponentIx = ComponentIx(0);
const CUT: ComponentIx = ComponentIx(1);

fn reference(tag: &[u8]) -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("caloric-test", tag))
}

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("fixture").unwrap(),
        digest: reference(b"layout").0,
    };
    ComponentLayout::new(
        revision.clone(),
        vec![
            (
                ETHANE,
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("C2H6").unwrap(),
                    atoms: vec![(1, 6), (6, 2)].into(),
                    standard_state: ReferenceKind::parse("fixture-phase").unwrap(),
                },
            ),
            (
                CUT,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("cut").unwrap(),
                    characterization: revision,
                },
            ),
        ],
    )
    .unwrap()
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        reference(b"synthetic-integral-weights").0,
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (11, 23_000_000),
            (17, 35_000_000),
        ],
    )
    .unwrap()
}

fn domain() -> CaloricDomain {
    CaloricDomain {
        minimum_temperature_k: 250.0,
        maximum_temperature_k: 500.0,
        minimum_pressure_pa: 50_000.0,
        maximum_pressure_pa: 1_000_000.0,
    }
}

// Explicit synthetic coefficients exercise the §16.4 accounting example.
fn coefficients() -> CaloricCoefficients {
    CaloricCoefficients {
        reference_temperature_k: 300.0,
        liquid_reference_j_per_kg: -2_000_000.0,
        vaporization_at_reference_j_per_kg: 300_000.0,
        liquid_cp_j_per_kg_k: 2500.0,
        vapor_cp_j_per_kg_k: 2500.0,
    }
}

fn card() -> CaloricCard {
    CaloricCard::new(reference(b"network"), coefficients(), domain()).unwrap()
}

fn package(layout: &ComponentLayout) -> CaloricPackage {
    CaloricPackage::new(
        layout,
        reference(b"network"),
        BTreeMap::from([(ETHANE, card()), (CUT, card())]),
        BTreeMap::new(),
    )
    .unwrap()
}

fn ethane(layout: &ComponentLayout, umol: i64) -> StreamInventory {
    StreamInventory::new(
        layout,
        [(
            ETHANE,
            MaterialAmount::Species {
                umol,
                carry_nmol: 0,
            },
        )],
        [],
    )
    .unwrap()
}

#[test]
fn actual_phase_amounts_reproduce_sensible_plus_latent_once() {
    let layout = layout();
    let weights = weights();
    let package = package(&layout);
    let reference = package.reference();
    // 100 mol × 30 g/mol is exactly 3 kg, with a 40% vapor outlet.
    let feed = ethane(&layout, 100_000_000);
    let split = feed
        .split(
            &IntegerApportioner,
            &[
                RecipientWeight {
                    component: ComponentIx(10),
                    weight: 2,
                },
                RecipientWeight {
                    component: ComponentIx(11),
                    weight: 3,
                },
            ],
        )
        .unwrap();
    let (vapor, liquid) = (&split.children[0].1, &split.children[1].1);
    let cold = package
        .evaluate(
            &layout,
            &feed,
            &weights,
            300.0,
            100_000.0,
            CaloricPhase::Liquid,
        )
        .unwrap();
    let hot_vapor = package
        .evaluate(
            &layout,
            vapor,
            &weights,
            400.0,
            100_000.0,
            CaloricPhase::Vapor,
        )
        .unwrap();
    let hot_liquid = package
        .evaluate(
            &layout,
            liquid,
            &weights,
            400.0,
            100_000.0,
            CaloricPhase::Liquid,
        )
        .unwrap();
    let duty = hot_vapor.enthalpy.flow_enthalpy_on(reference).unwrap()
        + hot_liquid.enthalpy.flow_enthalpy_on(reference).unwrap()
        - cold.enthalpy.flow_enthalpy_on(reference).unwrap();
    assert_eq!(duty, 1_110_000); // 3 kg × (250 kJ/kg sensible + 120 kJ/kg latent)
    assert_eq!(cold.heat_capacity_j_per_k, 7500.0);
    assert_eq!(
        hot_vapor.heat_capacity_j_per_k + hot_liquid.heat_capacity_j_per_k,
        7500.0
    );
    assert_eq!(
        StreamInventory::mix(&layout, &[vapor.clone(), liquid.clone()]).unwrap(),
        feed
    );
    assert_eq!(cold.rounding_residual_j, 0.0);
    assert_eq!(hot_liquid.rounding_residual_j, 0.0);
}

#[test]
fn phase_heat_capacities_define_one_closed_caloric_cycle() {
    let c = CaloricCoefficients {
        liquid_reference_j_per_kg: -1000.0,
        liquid_cp_j_per_kg_k: 10.0,
        vapor_cp_j_per_kg_k: 5.0,
        vaporization_at_reference_j_per_kg: 300.0,
        ..coefficients()
    };
    let card = CaloricCard::new(
        reference(b"network"),
        c,
        CaloricDomain {
            maximum_temperature_k: 350.0,
            ..domain()
        },
    )
    .unwrap();
    let h = |temperature, phase| {
        card.evaluate(temperature, 100_000.0, phase)
            .unwrap()
            .total_j_per_kg
    };
    let l0 = h(300.0, CaloricPhase::Liquid);
    let v0 = h(300.0, CaloricPhase::Vapor);
    let v1 = h(350.0, CaloricPhase::Vapor);
    let l1 = h(350.0, CaloricPhase::Liquid);
    assert_eq!((l0, v0, v1, l1), (-1000.0, -700.0, -450.0, -500.0));
    assert_eq!(v1 - l1, 50.0);
    assert_eq!((v0 - l0) + (v1 - v0) + (l1 - v1) + (l0 - l1), 0.0);
    assert_eq!(
        card.evaluate(350.0, 100_000.0, CaloricPhase::Vapor)
            .unwrap()
            .heat_capacity_j_per_kg_k,
        5.0
    );
}

#[test]
fn ash_bound_chlorine_and_free_traces_are_evaluated_once() {
    let layout = layout();
    let w = weights();
    let organic = TraceAccount::OrganicChlorine(CUT);
    let salt = TraceAccount::SodiumChloride;
    let feed = StreamInventory::new(
        &layout,
        [
            (
                ETHANE,
                MaterialAmount::Species {
                    umol: 7,
                    carry_nmol: -1,
                },
            ),
            (
                CUT,
                MaterialAmount::Attributed {
                    bulk_umol: [3, 4, 0, 0, 0, 0, 0],
                    ash_ug: 5,
                },
            ),
        ],
        [(organic, 13), (salt, 11)],
    )
    .unwrap();
    let mut package = package(&layout);
    assert_eq!(
        package
            .evaluate(&layout, &feed, &w, 350.0, 100_000.0, CaloricPhase::Liquid)
            .unwrap_err(),
        CaloricError::MissingTrace(salt)
    );
    package = CaloricPackage::new(
        &layout,
        reference(b"network"),
        BTreeMap::from([(ETHANE, card()), (CUT, card())]),
        BTreeMap::from([(salt, card())]),
    )
    .unwrap();
    let result = package
        .evaluate(&layout, &feed, &w, 350.0, 100_000.0, CaloricPhase::Liquid)
        .unwrap();
    // Independent elemental mass projection includes defined molecular carry,
    // all attributed atoms, ash, organic chlorine and the free salt formula.
    let mass = w.mass_fg(&feed.elements(&layout).unwrap()).unwrap() as f64 / 1e18;
    assert!((result.unrounded_j - mass * -1_875_000.0).abs() < 1e-15);
    assert!((result.heat_capacity_j_per_k - mass * 2500.0).abs() < 1e-18);
    let organic_only = StreamInventory::new(&layout, [], [(organic, 13)]).unwrap();
    let result = package
        .evaluate(
            &layout,
            &organic_only,
            &w,
            350.0,
            100_000.0,
            CaloricPhase::Liquid,
        )
        .unwrap();
    assert!((result.unrounded_j - 13.0 * 35_000_000.0 / 1e18 * -1_875_000.0).abs() < 1e-16);
}

#[test]
fn reference_layout_and_component_coverage_are_checked() {
    let layout = layout();
    let other = reference(b"other-reference");
    let foreign = CaloricCard::new(other, coefficients(), domain()).unwrap();
    assert!(matches!(
        CaloricPackage::new(
            &layout,
            reference(b"network"),
            BTreeMap::from([(ETHANE, foreign)]),
            BTreeMap::new()
        ),
        Err(CaloricError::Reference(_))
    ));
    let package = CaloricPackage::new(
        &layout,
        reference(b"network"),
        BTreeMap::new(),
        BTreeMap::new(),
    )
    .unwrap();
    let feed = ethane(&layout, 10);
    assert_eq!(
        package
            .evaluate(
                &layout,
                &feed,
                &weights(),
                300.0,
                100_000.0,
                CaloricPhase::Liquid
            )
            .unwrap_err(),
        CaloricError::MissingComponent(ETHANE)
    );
    assert_eq!(
        CaloricPackage::new(
            &layout,
            reference(b"network"),
            BTreeMap::new(),
            BTreeMap::from([(TraceAccount::OrganicChlorine(CUT), card())])
        )
        .unwrap_err(),
        CaloricError::BoundTraceCard(CUT)
    );
    let package = crate::package(&layout);
    let e = package
        .evaluate(
            &layout,
            &feed,
            &weights(),
            300.0,
            100_000.0,
            CaloricPhase::Liquid,
        )
        .unwrap();
    assert_eq!(
        e.enthalpy.flow_enthalpy_on(other).unwrap_err().expected,
        other
    );
    let replacement = ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("fixture").unwrap(),
            digest: reference(b"changed").0,
        },
        layout.slots().to_vec(),
    )
    .unwrap();
    assert!(matches!(
        package.evaluate(
            &replacement,
            &feed,
            &weights(),
            300.0,
            100_000.0,
            CaloricPhase::Liquid
        ),
        Err(CaloricError::Inventory(_))
    ));
}

#[test]
fn card_domains_and_latent_heat_envelopes_refuse_extrapolation() {
    let c = card();
    assert!(c.evaluate(250.0, 50_000.0, CaloricPhase::Liquid).is_ok());
    for (temperature, pressure) in [
        (249.99, 100_000.0),
        (500.01, 100_000.0),
        (300.0, 49_999.0),
        (300.0, 1_000_001.0),
        (f64::NAN, 100_000.0),
        (300.0, f64::INFINITY),
    ] {
        assert_eq!(
            c.evaluate(temperature, pressure, CaloricPhase::Liquid)
                .unwrap_err(),
            CaloricError::OutsideDomain
        );
    }
    let bad = CaloricCoefficients {
        vapor_cp_j_per_kg_k: 1.0,
        ..coefficients()
    };
    assert_eq!(
        CaloricCard::new(reference(b"network"), bad, domain()).unwrap_err(),
        CaloricError::InvalidCoefficients
    );
    let bad = CaloricDomain {
        maximum_pressure_pa: f64::INFINITY,
        ..domain()
    };
    assert_eq!(
        CaloricCard::new(reference(b"network"), coefficients(), bad).unwrap_err(),
        CaloricError::InvalidDomain
    );
}

#[test]
fn energy_quantization_is_once_per_port_and_ties_to_even() {
    let layout = layout();
    let make = |formation| {
        let c = CaloricCard::new(
            reference(b"network"),
            CaloricCoefficients {
                liquid_reference_j_per_kg: formation,
                liquid_cp_j_per_kg_k: 0.25,
                vapor_cp_j_per_kg_k: 0.25,
                vaporization_at_reference_j_per_kg: 0.75,
                ..coefficients()
            },
            domain(),
        )
        .unwrap();
        CaloricPackage::new(
            &layout,
            reference(b"network"),
            BTreeMap::from([(ETHANE, c)]),
            BTreeMap::new(),
        )
        .unwrap()
    };
    let feed = ethane(&layout, 100_000_000); // 3 kg
    // 3 × (0.25 + 0.25 × 1) = 1.5 J, rounds to 2 once.
    let evaluation = make(0.25)
        .evaluate(
            &layout,
            &feed,
            &weights(),
            301.0,
            100_000.0,
            CaloricPhase::Liquid,
        )
        .unwrap();
    assert_eq!(evaluation.unrounded_j, 1.5);
    assert_eq!(
        evaluation
            .enthalpy
            .flow_enthalpy_on(reference(b"network"))
            .unwrap(),
        2
    );
    assert_eq!(evaluation.rounding_residual_j, 0.5);
    // Different formation, sensible and residual terms together give 2.25 J.
    let evaluation = make(-0.25)
        .evaluate(
            &layout,
            &feed,
            &weights(),
            301.0,
            100_000.0,
            CaloricPhase::Vapor,
        )
        .unwrap();
    assert_eq!(evaluation.unrounded_j, 2.25);
    assert_eq!(
        evaluation
            .enthalpy
            .flow_enthalpy_on(reference(b"network"))
            .unwrap(),
        2
    );
    assert_eq!(evaluation.rounding_residual_j, -0.25);
    assert_eq!(
        make(1e20)
            .evaluate(
                &layout,
                &feed,
                &weights(),
                300.0,
                100_000.0,
                CaloricPhase::Liquid
            )
            .unwrap_err(),
        CaloricError::ArithmeticOverflow
    );
}

#[test]
fn empty_inventory_has_zero_energy_capacity_and_refuses_invalid_state() {
    let layout = layout();
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let package = CaloricPackage::new(
        &layout,
        reference(b"network"),
        BTreeMap::new(),
        BTreeMap::new(),
    )
    .unwrap();
    let result = package
        .evaluate(
            &layout,
            &empty,
            &weights(),
            300.0,
            100_000.0,
            CaloricPhase::Liquid,
        )
        .unwrap();
    assert_eq!(
        (
            result.heat_capacity_j_per_k,
            result.unrounded_j,
            result.rounding_residual_j
        ),
        (0.0, 0.0, 0.0)
    );
    assert_eq!(
        result
            .enthalpy
            .flow_enthalpy_on(reference(b"network"))
            .unwrap(),
        0
    );
    assert_eq!(
        package
            .evaluate(
                &layout,
                &empty,
                &weights(),
                0.0,
                100_000.0,
                CaloricPhase::Liquid
            )
            .unwrap_err(),
        CaloricError::InvalidState
    );
}
