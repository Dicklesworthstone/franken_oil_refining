use forl_stream::energy::{FlowEnthalpyPort, StoredEnergyPort};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, InventoryError, MaterialAmount,
    StreamInventory, TraceAccount,
};
use forl_thermo_bridge::EnthalpyReferenceId;
use forl_thermo_bridge::caloric::{CaloricDomain, CaloricError};
use forl_thermo_bridge::solid::{SolidCaloricCard, SolidCaloricCoefficients};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};

const CARBON: ComponentIx = ComponentIx(0);
const RESIDUE: ComponentIx = ComponentIx(1);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("solid-fixture", b"common-reference"))
}

fn context() -> (ComponentLayout, AtomicWeights) {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-solid").unwrap(),
        digest: Digest32::of("solid-fixture", b"basis"),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (
                CARBON,
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("C").unwrap(),
                    standard_state: ReferenceKind::parse("solid").unwrap(),
                    atoms: vec![(6, 1)].into(),
                },
            ),
            (
                RESIDUE,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("solid-residue").unwrap(),
                    characterization: revision,
                },
            ),
        ],
    )
    .unwrap();
    let weights = AtomicWeights::new(
        Digest32::of("solid-fixture", b"weights"),
        &[(6, 12_000_000), (80, 200_000_000)],
    )
    .unwrap();
    (layout, weights)
}

fn coefficients() -> SolidCaloricCoefficients {
    SolidCaloricCoefficients {
        reference_temperature_k: 300.0,
        reference_pressure_pa: 100_000.0,
        reference_enthalpy_j_per_kg: 1_000.0,
        heat_capacity_j_per_kg_k: 1_000.0,
        density_kg_per_m3: 2_000.0,
    }
}

fn domain() -> CaloricDomain {
    CaloricDomain {
        minimum_temperature_k: 250.0,
        maximum_temperature_k: 1_000.0,
        minimum_pressure_pa: 100_000.0,
        maximum_pressure_pa: 5_000_000.0,
    }
}

fn card() -> SolidCaloricCard {
    SolidCaloricCard::new(reference(), coefficients(), domain()).unwrap()
}

fn carbon(layout: &ComponentLayout) -> StreamInventory {
    // 500 mol C at the explicitly supplied 12 g/mol = exactly 6 kg.
    StreamInventory::new(
        layout,
        [(
            CARBON,
            MaterialAmount::Species {
                umol: 500_000_000,
                carry_nmol: 0,
            },
        )],
        [],
    )
    .unwrap()
}

#[test]
fn actual_mass_produces_distinct_consistent_enthalpy_and_internal_energy() {
    let (layout, weights) = context();
    let result = card()
        .evaluate(&layout, &carbon(&layout), &weights, 400.0, 1_000_000.0)
        .unwrap();
    assert_eq!(result.mass_fg, 6_000_000_000_000_000_000);
    assert_eq!(result.heat_capacity_j_per_k, 6_000.0);
    assert_eq!(result.pressure_volume_j, 3_000);
    // H = 6*1000 + 6*1000*100 + (1e6-1e5)*(6/2000).
    assert_eq!(
        result.enthalpy.flow_enthalpy_on(reference()).unwrap(),
        608_700
    );
    assert_eq!(
        result
            .internal_energy
            .stored_energy_on(reference())
            .unwrap(),
        605_700
    );
    assert_eq!(result.unrounded_internal_energy_j, 605_700.0);
    assert_eq!(result.rounding_residual_j, 0.0);
}

#[test]
fn pressure_changes_flow_work_but_not_incompressible_stored_energy() {
    let (layout, weights) = context();
    let stock = carbon(&layout);
    let a = card()
        .evaluate(&layout, &stock, &weights, 400.0, 1_000_000.0)
        .unwrap();
    let b = card()
        .evaluate(&layout, &stock, &weights, 400.0, 2_000_000.0)
        .unwrap();
    assert_eq!(a.internal_energy, b.internal_energy);
    assert_eq!(b.pressure_volume_j - a.pressure_volume_j, 3_000);
    assert_eq!(
        b.enthalpy.flow_enthalpy_on(reference()).unwrap()
            - a.enthalpy.flow_enthalpy_on(reference()).unwrap(),
        3_000
    );
    let hot = card()
        .evaluate(&layout, &stock, &weights, 500.0, 2_000_000.0)
        .unwrap();
    assert_eq!(
        hot.internal_energy.stored_energy_on(reference()).unwrap()
            - b.internal_energy.stored_energy_on(reference()).unwrap(),
        600_000
    );
}

#[test]
fn empty_solid_carries_no_energy_volume_or_heat_capacity() {
    let (layout, weights) = context();
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let result = card()
        .evaluate(&layout, &empty, &weights, 400.0, 1_000_000.0)
        .unwrap();
    assert_eq!(result.mass_fg, 0);
    assert_eq!(result.enthalpy.flow_enthalpy_on(reference()).unwrap(), 0);
    assert_eq!(
        result
            .internal_energy
            .stored_energy_on(reference())
            .unwrap(),
        0
    );
    assert_eq!(result.pressure_volume_j, 0);
    assert_eq!(result.heat_capacity_j_per_k, 0.0);
}

#[test]
fn complete_material_mass_includes_carry_trace_and_ash() {
    let (layout, weights) = context();
    let stock = StreamInventory::new(
        &layout,
        [
            (
                CARBON,
                MaterialAmount::Species {
                    umol: 500_000_000,
                    carry_nmol: -1,
                },
            ),
            (
                RESIDUE,
                MaterialAmount::Attributed {
                    bulk_umol: [0; 7],
                    ash_ug: 9,
                },
            ),
        ],
        [(TraceAccount::Mercury, 17)],
    )
    .unwrap();
    let result = card()
        .evaluate(&layout, &stock, &weights, 400.0, 1_000_000.0)
        .unwrap();
    assert_eq!(result.mass_fg, 6_000_000_012_388_000_000);
    assert!(result.heat_capacity_j_per_k > 6_000.0);
    assert_eq!(
        result.enthalpy.flow_enthalpy_on(reference()).unwrap()
            - result
                .internal_energy
                .stored_energy_on(reference())
                .unwrap(),
        result.pressure_volume_j as i64
    );
}

#[test]
fn extrapolation_and_invalid_solid_laws_refuse() {
    let (layout, weights) = context();
    for (t, p) in [
        (249.0, 1e6),
        (1001.0, 1e6),
        (400.0, 99_999.0),
        (400.0, 5_000_001.0),
        (f64::NAN, 1e6),
        (400.0, f64::INFINITY),
    ] {
        assert!(matches!(
            card().evaluate(&layout, &carbon(&layout), &weights, t, p),
            Err(CaloricError::OutsideDomain)
        ));
    }
    for bad in [
        SolidCaloricCoefficients {
            density_kg_per_m3: 0.0,
            ..coefficients()
        },
        SolidCaloricCoefficients {
            heat_capacity_j_per_kg_k: -1.0,
            ..coefficients()
        },
        SolidCaloricCoefficients {
            reference_temperature_k: 200.0,
            ..coefficients()
        },
        SolidCaloricCoefficients {
            reference_pressure_pa: 1.0,
            ..coefficients()
        },
        SolidCaloricCoefficients {
            reference_enthalpy_j_per_kg: f64::NAN,
            ..coefficients()
        },
    ] {
        assert!(matches!(
            SolidCaloricCard::new(reference(), bad, domain()),
            Err(CaloricError::InvalidCoefficients)
        ));
    }
}

#[test]
fn huge_finite_energy_never_saturates_into_an_admitted_port() {
    let (layout, weights) = context();
    let law = SolidCaloricCard::new(
        reference(),
        SolidCaloricCoefficients {
            heat_capacity_j_per_kg_k: 1e17,
            ..coefficients()
        },
        domain(),
    )
    .unwrap();
    assert!(matches!(
        law.evaluate(&layout, &carbon(&layout), &weights, 400.0, 1e6),
        Err(CaloricError::ArithmeticOverflow)
    ));
}

#[test]
fn occupied_element_weights_and_energy_reference_are_enforced() {
    let (layout, _) = context();
    let missing = AtomicWeights::new(Digest32::of("solid-fixture", b"missing"), &[]).unwrap();
    assert!(matches!(
        card().evaluate(&layout, &carbon(&layout), &missing, 400.0, 1e6),
        Err(CaloricError::Inventory(InventoryError::MissingWeight(6)))
    ));
    let (layout, weights) = context();
    let result = card()
        .evaluate(&layout, &carbon(&layout), &weights, 400.0, 1e6)
        .unwrap();
    let foreign = EnthalpyReferenceId(Digest32::of("solid-fixture", b"foreign"));
    assert!(result.enthalpy.flow_enthalpy_on(foreign).is_err());
    assert!(result.internal_energy.stored_energy_on(foreign).is_err());
}
