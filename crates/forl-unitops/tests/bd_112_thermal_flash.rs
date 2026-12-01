//! The material split sets the latent duty, including unequal molecular masses.
use forl_balance::energy::{EnergyCard, EnergyError};
use forl_stream::energy::{EnthalpyReferenceId, FlowEnthalpyPort};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_thermo_bridge::flash::Phase;
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken, UnitCardId, UnitCardRef};
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
use forl_unitops::thermal_flash::{ThermalFlashError, flash_inventory_with_energy};
use std::collections::BTreeMap;

fn fixture() -> (
    ComponentLayout,
    AtomicWeights,
    StreamInventory,
    BTreeMap<ComponentIx, FlashBinding>,
    CaloricPackage,
) {
    let source = DependencyRef {
        kind: ReferenceKind::parse("fixture").unwrap(),
        digest: Digest32::of("fixture", b"thermal-flash"),
    };
    let layout = ComponentLayout::new(
        source.clone(),
        [(14, 6), (22, 10)]
            .into_iter()
            .enumerate()
            .map(|(i, (h, c))| {
                (
                    ComponentIx(i as u32),
                    ComponentKind::DefinedSpecies {
                        species: SpeciesToken::parse(if i == 0 {
                            "fixture.light"
                        } else {
                            "fixture.heavy"
                        })
                        .unwrap(),
                        atoms: vec![(1, h), (6, c)].into(),
                        standard_state: ReferenceKind::parse("liquid").unwrap(),
                    },
                )
            })
            .collect(),
    )
    .unwrap();
    let weights = AtomicWeights::new(source.digest, &[(1, 1_000_000), (6, 12_000_000)]).unwrap();
    let feed = StreamInventory::new(
        &layout,
        [0, 1].map(|i| {
            (
                ComponentIx(i),
                MaterialAmount::Species {
                    umol: 1_000_000,
                    carry_nmol: 0,
                },
            )
        }),
        [],
    )
    .unwrap();
    let bindings = BTreeMap::from([
        (
            ComponentIx(0),
            FlashBinding::Defined(LeeKeslerCard::new(510.0, 3.0e6, 0.30, 300.0, 495.0).unwrap()),
        ),
        (
            ComponentIx(1),
            FlashBinding::Defined(LeeKeslerCard::new(620.0, 2.1e6, 0.49, 300.0, 495.0).unwrap()),
        ),
    ]);
    let reference = EnthalpyReferenceId(Digest32::of("fixture", b"enthalpy-reference"));
    let card = CaloricCard::new(
        reference,
        CaloricCoefficients {
            reference_temperature_k: 300.0,
            liquid_reference_j_per_kg: -2_000_000.0,
            vaporization_at_reference_j_per_kg: 300_000.0,
            liquid_cp_j_per_kg_k: 2500.0,
            vapor_cp_j_per_kg_k: 2500.0,
        },
        CaloricDomain {
            minimum_temperature_k: 300.0,
            maximum_temperature_k: 495.0,
            minimum_pressure_pa: 1000.0,
            maximum_pressure_pa: 1.0e6,
        },
    )
    .unwrap();
    let caloric = CaloricPackage::new(
        &layout,
        reference,
        BTreeMap::from([(ComponentIx(0), card), (ComponentIx(1), card)]),
        BTreeMap::new(),
    )
    .unwrap();
    (layout, weights, feed, bindings, caloric)
}

fn conditions() -> FlashConditions {
    FlashConditions {
        temperature_k: 390.0,
        pressure_pa: 100_000.0,
        beta_tolerance: 1e-12,
        iterations: 48,
        recovery_denominator: 1_000_000,
    }
}

fn audit_card(reference: EnthalpyReferenceId) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:test:l1:thermal-flash@0.1.0").unwrap(),
            digest: Digest32::of("fixture", b"thermal-flash-audit"),
        },
        reference,
        0,
    )
    .unwrap()
}

#[test]
fn actual_vapor_mass_sets_heat_duty_and_both_ledgers_close() {
    let (layout, weights, feed, bindings, caloric) = fixture();
    let flash = flash_inventory_with_energy(
        &layout,
        &feed,
        &weights,
        &bindings,
        &BTreeMap::new(),
        &caloric,
        conditions(),
    )
    .unwrap();
    assert_eq!(flash.material.equilibrium.phase, Phase::TwoPhase);
    let vapor_mass = weights
        .mass_fg(&flash.material.vapor.elements(&layout).unwrap())
        .unwrap() as f64
        / 1e18;
    assert!((vapor_mass / 0.228 - flash.material.equilibrium.vapor_fraction).abs() > 0.03);
    let inlet = caloric
        .evaluate(
            &layout,
            &feed,
            &weights,
            300.0,
            100_000.0,
            CaloricPhase::Liquid,
        )
        .unwrap();
    let duty = flash.required_heat_from(&inlet.enthalpy).unwrap();
    assert!((duty as f64 - (0.228 * 2500.0 * 90.0 + vapor_mass * 300_000.0)).abs() <= 1.0);
    let card = audit_card(caloric.reference());
    assert_eq!(
        flash
            .audit_heat(&card, &inlet.enthalpy, duty)
            .unwrap()
            .residual_j,
        0
    );
    assert!(matches!(
        flash.audit_heat(&card, &inlet.enthalpy, duty + 100),
        Err(ThermalFlashError::Energy(EnergyError::OutsideBand { .. }))
    ));
    let mixed =
        StreamInventory::mix(&layout, &[flash.material.liquid, flash.material.vapor]).unwrap();
    assert_eq!(mixed, feed);
}

#[test]
fn cooling_and_zero_flow_are_explicit_and_reference_mismatch_refuses() {
    let (layout, weights, feed, bindings, caloric) = fixture();
    let flash = flash_inventory_with_energy(
        &layout,
        &feed,
        &weights,
        &bindings,
        &BTreeMap::new(),
        &caloric,
        conditions(),
    )
    .unwrap();
    let hot = caloric
        .evaluate(
            &layout,
            &feed,
            &weights,
            450.0,
            100_000.0,
            CaloricPhase::Vapor,
        )
        .unwrap();
    assert!(flash.required_heat_from(&hot.enthalpy).unwrap() < 0);
    let foreign = audit_card(EnthalpyReferenceId(Digest32::of("fixture", b"foreign")));
    assert!(matches!(
        flash.audit_heat(&foreign, &hot.enthalpy, 0),
        Err(ThermalFlashError::Energy(EnergyError::Reference { .. }))
    ));
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let no_flow = flash_inventory_with_energy(
        &layout,
        &empty,
        &weights,
        &bindings,
        &BTreeMap::new(),
        &caloric,
        conditions(),
    )
    .unwrap();
    assert_eq!(no_flow.material.equilibrium.phase, Phase::NoFlow);
    assert_eq!(
        no_flow
            .total_enthalpy
            .flow_enthalpy_on(caloric.reference())
            .unwrap(),
        0
    );
}

#[test]
fn bypass_material_has_heat_duty_when_equilibrium_has_no_participating_moles() {
    let (layout, weights, feed, _, caloric) = fixture();
    let bypass = [0, 1]
        .map(|i| (ComponentIx(i), FlashBinding::Bypass(PhaseOutlet::Liquid)))
        .into();
    let flash = flash_inventory_with_energy(
        &layout,
        &feed,
        &weights,
        &bypass,
        &BTreeMap::new(),
        &caloric,
        conditions(),
    )
    .unwrap();
    let inlet = caloric
        .evaluate(
            &layout,
            &feed,
            &weights,
            300.0,
            100_000.0,
            CaloricPhase::Liquid,
        )
        .unwrap();
    assert_eq!(flash.material.equilibrium.phase, Phase::NoFlow);
    assert_eq!(flash.material.liquid, feed);
    assert_eq!(flash.required_heat_from(&inlet.enthalpy).unwrap(), 51_300);
    assert_eq!(
        flash
            .audit_heat(&audit_card(caloric.reference()), &inlet.enthalpy, 51_300)
            .unwrap()
            .residual_j,
        0
    );
}
